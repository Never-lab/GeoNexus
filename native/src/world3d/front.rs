//! Live war fronts: one contour per war, shared by the 2.5D map and the globe.
//!
//! The losing country is triangulated and measured once, off the main thread.
//! Every two points of advance then add (or drop) one thin band of ground, so a
//! step costs the same at 10% and at 90% (#207).

use std::collections::HashSet;
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::tasks::{futures::check_ready, AsyncComputeTaskPool, Task, TaskPool};
use geo::Area;

use crate::countries::{
    globe_uv, largest_exterior_centroid, lat_lon_to_vec3, political_base_color,
    ribbon_mesh_from_segments, GlobeSurface, MapSurface,
};
use crate::economy::PlayerNation;
use crate::game::{GlobePresentation, MapView};
use crate::globe::{GlobeTextures, GLOBE_RADIUS};
use crate::map::{
    flat_project, flat_y_range, inverse_miller_y, projected_triangles, MapLandBorders,
    MapTerrainPbrAssets,
};
use crate::sea::{dir_to_latlon, sea_path, SeaPath};
use crate::terrain::{InlandMask, PoliticalReliefSurface};
use crate::war::{ActiveWars, WarPhase};

/// `(lat, lon)` in degrees.
pub(crate) type LatLon = (f32, f32);

/// Points of advance covered by one band.
const STEP: f64 = 2.0;
const STEPS: usize = 50;
/// Without a land border the war stays at sea until this advance, on either side.
pub(crate) const LANDING: f64 = 10.0;

/// On the globe the fill lies between countries (+0.009) and coasts (+0.0124),
/// the line just above the borders (+0.013).
const GLOBE_FILL: f32 = GLOBE_RADIUS + 0.0108;
const GLOBE_LINE: f32 = GLOBE_RADIUS + 0.0145;
const GLOBE_LINE_HALF_WIDTH: f32 = 0.0022;
const MAP_LINE_HALF_WIDTH: f32 = 0.068;

#[derive(Component)]
pub(crate) struct WarOccupationEntity;

/// Share of the losing country painted at `advance` (0..=1). Below the advance on
/// purpose: 10% of Russia would already reach Moscow and Saint Petersburg (#199).
fn painted_share(advance: f64) -> f64 {
    advance.clamp(0.0, 1.0).powf(1.5)
}

fn to_geo(p: Vec2) -> LatLon {
    (inverse_miller_y(f64::from(p.y)) as f32, p.x)
}

pub(crate) fn to_flat((lat, lon): LatLon) -> Vec2 {
    flat_project(f64::from(lon), f64::from(lat))
}

fn unit(p: LatLon) -> Vec3 {
    lat_lon_to_vec3(p.0, p.1, 1.0)
}

/// A map point with its distance from where the invasion started.
type Measured = (Vec2, f32);

/// The losing country cut into small triangles, each corner measured from the
/// shared border (or from the landing beach).
pub(crate) struct OccupationField {
    origin: Vec<(Vec3, Vec3)>,
    triangles: Vec<[Measured; 3]>,
    /// Distance reached by the front after each step.
    levels: Vec<f32>,
}

/// Distance in radians, bent a little so that the front is not a ruler line.
fn distance_from(origin: &[(Vec3, Vec3)], p: Vec2) -> f32 {
    let at = unit(to_geo(p));
    let nearest = origin
        .iter()
        .map(|&(a, b)| {
            let ab = b - a;
            let t = ((at - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
            at.distance_squared(a + ab * t)
        })
        .fold(f32::INFINITY, f32::min)
        .sqrt();
    let wave = (p.x * 0.72 + p.y * 0.44).sin() * 0.6 + (p.x * 1.25 - p.y * 0.92).cos() * 0.4;
    nearest * (1.0 + 0.08 * wave)
}

struct Refiner<'a> {
    origin: &'a [(Vec3, Vec3)],
    inland: &'a InlandMask,
    max_edge: f32,
    out: Vec<[Measured; 3]>,
}

impl Refiner<'_> {
    /// Midpoint of an edge that is still too long. It depends on the edge alone,
    /// so two neighbours always agree and leave no crack.
    fn split(&self, (p, dp): Measured, (q, dq): Measured) -> Option<Measured> {
        let m = p.midpoint(q);
        let dm = distance_from(self.origin, m);
        // Finer near the border, where the first bands are only a few km deep.
        let near = dp.min(dq).min(dm).to_degrees() * 0.5;
        let mut limit = near.clamp(self.max_edge * 0.2, self.max_edge);
        if [p, q, m]
            .iter()
            .any(|v| self.inland.has_mountain_xy(v.x, v.y))
        {
            limit = limit.min(0.22);
        }
        (p.distance(q) > limit).then_some((m, dm))
    }

    fn refine(&mut self, a: Measured, b: Measured, c: Measured, depth: u8) {
        let cuts = if depth < 14 {
            [self.split(a, b), self.split(b, c), self.split(c, a)]
        } else {
            [None; 3]
        };
        let next = depth + 1;
        match cuts {
            [None, None, None] => self.out.push([a, b, c]),
            [Some(ab), Some(bc), Some(ca)] => {
                self.refine(a, ab, ca, next);
                self.refine(ab, b, bc, next);
                self.refine(ca, bc, c, next);
                self.refine(ab, bc, ca, next);
            }
            // One or two long edges: cut one, the recursion takes care of the rest.
            [Some(ab), ..] => {
                self.refine(a, ab, c, next);
                self.refine(ab, b, c, next);
            }
            [_, Some(bc), _] => {
                self.refine(b, bc, a, next);
                self.refine(bc, c, a, next);
            }
            [.., Some(ca)] => {
                self.refine(c, ca, b, next);
                self.refine(ca, a, b, next);
            }
        }
    }
}

/// Real area of a map triangle, up to a constant (Miller stretches the poles).
fn real_area(a: Vec2, b: Vec2, c: Vec2) -> f64 {
    let lat = inverse_miller_y(f64::from((a.y + b.y + c.y) / 3.0)).to_radians();
    f64::from((b - a).perp_dot(c - a).abs()) * lat.cos() * (0.8 * lat).cos()
}

impl OccupationField {
    fn new(polygons: &[geo::Polygon<f64>], inland: &InlandMask, origin: Vec<(Vec3, Vec3)>) -> Self {
        let raw = projected_triangles(polygons);
        let flat_area: f32 = raw
            .iter()
            .map(|[a, b, c]| (*b - *a).perp_dot(*c - *a).abs() * 0.5)
            .sum();
        let mut refiner = Refiner {
            origin: &origin,
            inland,
            max_edge: (flat_area.sqrt() / 25.0).clamp(0.02, 0.52),
            out: Vec::with_capacity(raw.len() * 8),
        };
        for corners in raw {
            let [a, b, c] = corners.map(|p| (p, distance_from(&origin, p)));
            refiner.refine(a, b, c, 0);
        }
        let triangles = refiner.out;

        // Four samples per triangle, then the distances that enclose each share.
        let mut samples: Vec<(f32, f64)> = Vec::with_capacity(triangles.len() * 4);
        for [(a, da), (b, db), (c, dc)] in &triangles {
            let quarter = real_area(*a, *b, *c) * 0.25;
            let sum = da + db + dc;
            samples.push((sum / 3.0, quarter));
            samples.extend([da, db, dc].map(|d| ((sum + 3.0 * d) / 6.0, quarter)));
        }
        samples.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let total: f64 = samples.iter().map(|s| s.1).sum();
        let mut levels = vec![f32::NEG_INFINITY];
        let (mut taken, mut next) = (0.0, 0);
        for step in 1..STEPS {
            let wanted = total * painted_share(step as f64 / STEPS as f64);
            while next < samples.len() && taken < wanted {
                taken += samples[next].1;
                next += 1;
            }
            levels.push(samples.get(next).map_or(f32::INFINITY, |s| s.0));
        }
        levels.push(f32::INFINITY);
        Self {
            origin,
            triangles,
            levels,
        }
    }

    fn holds(&self, step: usize, at: LatLon) -> bool {
        step > 0 && distance_from(&self.origin, to_flat(at)) <= self.levels[step]
    }

    /// Direction `(lon, lat)` in which the front moves on from `at`.
    fn outward(&self, at: LatLon) -> Vec2 {
        let p = to_flat(at);
        let d = |x: f32, y: f32| distance_from(&self.origin, p + Vec2::new(x, y));
        Vec2::new(d(0.1, 0.0) - d(-0.1, 0.0), d(0.0, 0.1) - d(0.0, -0.1)).normalize_or_zero()
    }

    /// Triangles of the ground taken by `step` alone.
    fn band(&self, step: usize) -> Vec<[Vec2; 3]> {
        let (low, high) = (self.levels[step - 1], self.levels[step]);
        let mut out = Vec::new();
        for corners in &self.triangles {
            let (near, far) = reach(corners);
            if far <= low || near > high {
                continue;
            }
            let mut shape = corners.to_vec();
            if far > high {
                shape = clip(&shape, |d| high - d);
            }
            if near < low {
                shape = clip(&shape, |d| d - low);
            }
            for i in 2..shape.len() {
                out.push([shape[0].0, shape[i - 1].0, shape[i].0]);
            }
        }
        out
    }

    /// The front line after `step`.
    fn contour(&self, step: usize) -> Vec<(Vec2, Vec2)> {
        let level = self.levels[step];
        self.triangles
            .iter()
            .filter(|corners| {
                let (near, far) = reach(corners);
                near <= level && far > level
            })
            .filter_map(|corners| {
                let mut cut = (0..3).filter_map(|i| {
                    let ((p, dp), (q, dq)) = (corners[i], corners[(i + 1) % 3]);
                    ((dp <= level) != (dq <= level)).then(|| p.lerp(q, (level - dp) / (dq - dp)))
                });
                Some((cut.next()?, cut.next()?))
            })
            .collect()
    }
}

fn reach(corners: &[Measured; 3]) -> (f32, f32) {
    let [a, b, c] = corners.map(|corner| corner.1);
    (a.min(b).min(c), a.max(b).max(c))
}

/// Part of a convex shape where `keep` is not negative.
fn clip(shape: &[Measured], keep: impl Fn(f32) -> f32) -> Vec<Measured> {
    let mut out = Vec::with_capacity(shape.len() + 1);
    for (i, &(q, dq)) in shape.iter().enumerate() {
        let (p, dp) = shape[(i + shape.len() - 1) % shape.len()];
        let (kp, kq) = (keep(dp), keep(dq));
        if (kp >= 0.0) != (kq >= 0.0) {
            let t = kp / (kp - kq);
            out.push((p.lerp(q, t), dp + (dq - dp) * t));
        }
        if kq >= 0.0 {
            out.push((q, dq));
        }
    }
    out
}

/// Fill draped on the terrain, `+0.011` above the country and below its borders.
fn map_fill_mesh(triangles: &[[Vec2; 3]], inland: &InlandMask) -> Mesh {
    let (y_min, y_max) = flat_y_range();
    let y_span = (y_max - y_min).max(1.0);
    let count = triangles.len() * 3;
    let mut positions = Vec::with_capacity(count);
    let mut normals = Vec::with_capacity(count);
    let mut uvs = Vec::with_capacity(count);
    let mut tangents = Vec::with_capacity(count);
    for corners in triangles {
        let raised =
            corners.map(|p| p.extend(crate::terrain::flat_terrain_z_xy(p.x, p.y, inland) + 0.011));
        let peak = raised[0].z.max(raised[1].z).max(raised[2].z);
        let facet = ((peak - 0.03) / 0.28).clamp(0.0, 1.0) * 0.44;
        let mut face = (raised[1] - raised[0])
            .cross(raised[2] - raised[0])
            .normalize_or(Vec3::Z);
        if face.z < 0.0 {
            face = -face;
        }
        for p in raised {
            let n = if p.z > 0.03 {
                crate::terrain::flat_terrain_normal_xy(p.x, p.y, inland)
                    .lerp(face, facet)
                    .normalize_or(Vec3::Z)
            } else {
                Vec3::Z
            };
            let t = (Vec3::X - n * n.x).normalize_or(Vec3::X);
            positions.push(p.to_array());
            normals.push(n.to_array());
            uvs.push([
                ((p.x + 180.0) / 360.0).clamp(0.0, 1.0),
                ((y_max - p.y) / y_span).clamp(0.0, 1.0),
            ]);
            tangents.push([t.x, t.y, t.z, -1.0]);
        }
    }
    surface_mesh(positions, normals, uvs).with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
}

/// The same triangles on the sphere.
fn globe_fill_mesh(triangles: &[[Vec2; 3]]) -> Mesh {
    let corners = || triangles.iter().flatten().map(|&p| to_geo(p));
    surface_mesh(
        corners()
            .map(|(lat, lon)| lat_lon_to_vec3(lat, lon, GLOBE_FILL).to_array())
            .collect(),
        corners().map(|at| unit(at).to_array()).collect(),
        corners()
            .map(|(lat, lon)| globe_uv(f64::from(lon), f64::from(lat)))
            .collect(),
    )
}

fn surface_mesh(positions: Vec<[f32; 3]>, normals: Vec<[f32; 3]>, uvs: Vec<[f32; 2]>) -> Mesh {
    let indices = (0..positions.len() as u32).collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

fn map_line_mesh(line: &[(Vec2, Vec2)], inland: &InlandMask) -> Mesh {
    let mut positions = Vec::with_capacity(line.len() * 4);
    let mut indices = Vec::with_capacity(line.len() * 6);
    for &(a, b) in line {
        let side = (b - a).normalize_or_zero().perp() * MAP_LINE_HALF_WIDTH;
        let base = positions.len() as u32;
        for (p, offset) in [(a, -side), (a, side), (b, side), (b, -side)] {
            let z = crate::terrain::flat_terrain_z_xy(p.x, p.y, inland) + 0.029;
            positions.push((p + offset).extend(z).to_array());
        }
        indices.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
    }
    let normals = vec![[0.0, 0.0, 1.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(indices))
}

/// Mesh of one band, `None` when it is empty.
fn fill_mesh(view: Side, band: &[[Vec2; 3]], inland: &InlandMask) -> Option<Mesh> {
    (!band.is_empty()).then(|| match view {
        Side::Map => map_fill_mesh(band, inland),
        Side::Globe => globe_fill_mesh(band),
    })
}

/// Mesh of the front line, `None` when nothing is left to divide.
fn line_mesh(view: Side, cut: &[(Vec2, Vec2)], inland: &InlandMask) -> Option<Mesh> {
    (!cut.is_empty()).then(|| match view {
        Side::Map => map_line_mesh(cut, inland),
        Side::Globe => {
            let segments: Vec<(Vec3, Vec3)> = cut
                .iter()
                .map(|&(a, b)| (unit(to_geo(a)) * GLOBE_LINE, unit(to_geo(b)) * GLOBE_LINE))
                .collect();
            ribbon_mesh_from_segments(&segments, GLOBE_LINE, GLOBE_LINE_HALF_WIDTH)
        }
    })
}

/// The shortest crossing between two countries that share no land border.
pub(crate) struct SeaCrossing {
    attacker_beach: LatLon,
    defender_beach: LatLon,
    /// `None` when either side has no coast.
    path: Option<Arc<SeaPath>>,
}

/// Outline of a country without its specks, split into coast and everything.
fn shores(polygons: &[geo::Polygon<f64>], frontier: &HashSet<(i64, i64)>) -> [Vec<LatLon>; 2] {
    let largest = polygons.iter().map(Area::unsigned_area).fold(0.0, f64::max);
    let all: Vec<LatLon> = polygons
        .iter()
        .filter(|polygon| polygon.unsigned_area() >= largest * 0.05)
        .flat_map(|polygon| &polygon.exterior().0)
        .map(|c| (c.y as f32, ((c.x + 180.0).rem_euclid(360.0) - 180.0) as f32))
        .collect();
    let coast: Vec<LatLon> = all
        .iter()
        .copied()
        .filter(|&at| !frontier.contains(&corner_key(to_flat(at))))
        .collect();
    // A few hundred points find the crossing as well as all of them.
    [coast, all].map(|points| {
        let every = points.len().div_ceil(400).max(1);
        points.into_iter().step_by(every).collect()
    })
}

fn corner_key(p: Vec2) -> (i64, i64) {
    ((p.x * 1e3).round() as i64, (p.y * 1e3).round() as i64)
}

impl SeaCrossing {
    fn find(attacker: [Vec<LatLon>; 2], defender: [Vec<LatLon>; 2]) -> Option<Self> {
        let by_sea = !attacker[0].is_empty() && !defender[0].is_empty();
        let [from, to] = [attacker, defender].map(|[coast, all]| if by_sea { coast } else { all });
        let targets: Vec<Vec3> = to.iter().map(|&at| unit(at)).collect();
        let (mut best, mut pair) = (f32::INFINITY, None);
        for &a in &from {
            let dir = unit(a);
            for (&b, target) in to.iter().zip(&targets) {
                let d = dir.distance_squared(*target);
                if d < best {
                    (best, pair) = (d, Some((a, b)));
                }
            }
        }
        let (attacker_beach, defender_beach) = pair?;
        let path = by_sea
            .then(|| sea_path(unit(attacker_beach), unit(defender_beach)))
            .flatten();
        Some(Self {
            attacker_beach,
            defender_beach,
            path,
        })
    }

    /// Where the fleets meet: the side that is losing is pushed back to its coast.
    fn battle(&self, progress: f64) -> Option<LatLon> {
        let path = self.path.as_ref()?;
        let along = 0.5 + 0.3 * (progress / LANDING).clamp(-1.0, 1.0) as f32;
        dir_to_latlon(path.point_at(path.total_angle() * along).0)
    }
}

/// Work prepared off the main thread.
enum Job<T> {
    Running(Task<T>),
    Done(T),
}

impl<T: Send + 'static> Job<T> {
    fn start(work: impl FnOnce() -> T + Send + 'static) -> Self {
        let pool = AsyncComputeTaskPool::get_or_init(TaskPool::new);
        Self::Running(pool.spawn(async move { work() }))
    }

    fn poll(&mut self) -> Option<&T> {
        if let Self::Running(task) = self {
            if !task.is_finished() {
                return None;
            }
            *self = Self::Done(check_ready(task)?);
        }
        self.get()
    }

    /// The result of work that is needed only once.
    fn take(&mut self) -> Option<T> {
        match self {
            Self::Running(task) if task.is_finished() => check_ready(task),
            _ => None,
        }
    }

    fn get(&self) -> Option<&T> {
        match self {
            Self::Done(value) => Some(value),
            Self::Running(_) => None,
        }
    }
}

/// Part of a painted front: its step, and whether it is the line or a band.
type Piece = (usize, bool);

/// What one view currently shows of a front. The hidden view keeps its bands and
/// catches up when it comes back.
#[derive(Default)]
struct Painted {
    attacker_wins: bool,
    bands: Vec<Option<Entity>>,
    line: Option<Entity>,
    line_step: i32,
    fill: Option<Handle<StandardMaterial>>,
    /// Mesh being built off the main thread.
    work: Option<(Piece, Job<Option<Mesh>>)>,
}

impl Painted {
    fn clear(&mut self, commands: &mut Commands) {
        for entity in self.bands.drain(..).chain([self.line.take()]).flatten() {
            commands.entity(entity).despawn();
        }
        self.line_step = 0;
        self.fill = None;
        self.work = None;
    }
}

pub(crate) struct LiveFront {
    pub attacker: String,
    pub defender: String,
    /// Bands taken: positive inside the defender, negative inside the attacker.
    step: i32,
    /// Shared land border on the flat map; empty for wars across the sea.
    border: Vec<(Vec2, Vec2)>,
    crossing: Option<Job<Option<SeaCrossing>>>,
    /// Losing country of the side that is winning now (`true`: the attacker).
    field: Option<(bool, Job<Arc<OccupationField>>)>,
    /// Points along the front line, or along the old border before any advance.
    pub line: Vec<LatLon>,
    cut: Vec<(Vec2, Vec2)>,
    /// Middle of the front, where its badge points; `None` while a sea crossing is
    /// being searched.
    pub center: Option<LatLon>,
    /// Middle of the larger country at war: the badge leans there, where it covers
    /// no neighbour (#181).
    pub home: LatLon,
    /// Point where the fleets fight, until somebody lands.
    pub battle: Option<LatLon>,
    state: Option<(i32, i32)>,
    waiting: bool,
    painted: [Painted; 2],
}

/// Fronts of the wars being fought, in the order they were opened.
#[derive(Resource, Default)]
pub(crate) struct WarFronts {
    live: Vec<LiveFront>,
    line_material: Option<Handle<StandardMaterial>>,
    /// Changes whenever a front moves: what stands on it follows.
    pub revision: u32,
}

impl WarFronts {
    pub(crate) fn get(&self, attacker: &str, defender: &str) -> Option<&LiveFront> {
        self.live
            .iter()
            .find(|front| front.attacker == attacker && front.defender == defender)
    }

    /// Who holds a point of a country that is losing ground.
    pub(crate) fn controller<'a>(&'a self, iso: &str, at: LatLon) -> Option<&'a str> {
        let mut losing = self
            .live
            .iter()
            .filter(|front| front.step != 0 && front.sides().1 == iso)
            .peekable();
        let first = *losing.peek()?;
        let holder = losing.find(|front| front.occupied(at));
        Some(holder.map_or(first.sides().1, |front| front.sides().0))
    }

    /// Nothing left to prepare or to paint for `view`.
    #[cfg(test)]
    pub(crate) fn settled(&self, view: MapView) -> bool {
        self.live.iter().all(|front| {
            let painted = &front.painted[usize::from(view == MapView::Globe)];
            !front.waiting
                && painted.bands.len() == front.step.unsigned_abs() as usize
                && painted.line_step == front.step
        })
    }
}

impl LiveFront {
    fn open(
        attacker: &str,
        defender: &str,
        terrain: &MapTerrainPbrAssets,
        borders: Option<&MapLandBorders>,
    ) -> Self {
        let border = borders.map_or_else(Vec::new, |b| b.shared_border(attacker, defender));
        let crossing = border.is_empty().then(|| {
            let sides = [attacker, defender].map(|iso| {
                let polygons = terrain
                    .country_polygons
                    .get(iso)
                    .cloned()
                    .unwrap_or_default();
                let frontier: HashSet<(i64, i64)> = borders
                    .iter()
                    .flat_map(|b| &b.raw)
                    .filter(|edge| edge.iso_a == iso || edge.iso_b == iso)
                    .flat_map(|edge| [corner_key(edge.a), corner_key(edge.b)])
                    .collect();
                (polygons, frontier)
            });
            Job::start(move || {
                let [from, to] = sides.map(|(polygons, frontier)| shores(&polygons, &frontier));
                SeaCrossing::find(from, to)
            })
        });
        let largest = |iso: &str| {
            let polygons = terrain.country_polygons.get(iso)?;
            let area = polygons.iter().map(Area::unsigned_area).sum::<f64>();
            Some((area, largest_exterior_centroid(polygons)))
        };
        let home = [attacker, defender]
            .into_iter()
            .filter_map(largest)
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map_or((0.0, 0.0), |(_, middle)| middle);
        Self {
            attacker: attacker.to_string(),
            defender: defender.to_string(),
            step: 0,
            border,
            crossing,
            field: None,
            line: Vec::new(),
            cut: Vec::new(),
            center: None,
            home,
            battle: None,
            state: None,
            waiting: true,
            painted: Default::default(),
        }
    }

    /// `(winning, losing)` for the current front.
    pub(crate) fn sides(&self) -> (&str, &str) {
        if self.step < 0 {
            (&self.defender, &self.attacker)
        } else {
            (&self.attacker, &self.defender)
        }
    }

    fn ready_field(&self) -> Option<&Arc<OccupationField>> {
        let (attacker_wins, job) = self.field.as_ref()?;
        (*attacker_wins == (self.step > 0))
            .then(|| job.get())
            .flatten()
    }

    /// Whether `at`, in the losing country, is behind the front line.
    pub(crate) fn occupied(&self, at: LatLon) -> bool {
        self.step != 0
            && self
                .ready_field()
                .is_some_and(|field| field.holds(self.step.unsigned_abs() as usize, at))
    }

    /// The losing side has no ground left to stand on.
    pub(crate) fn overrun(&self) -> bool {
        self.step.unsigned_abs() as usize == STEPS
    }

    /// Unit vector `(lon, lat)` from the winning to the losing side of the line.
    pub(crate) fn push_direction(&self, at: LatLon) -> Option<Vec2> {
        let field = self.ready_field().filter(|_| self.step != 0)?;
        Some(field.outward(at)).filter(|dir| *dir != Vec2::ZERO)
    }

    /// Unit vector `(lon, lat)` from the attacker's coast to the defender's.
    pub(crate) fn sea_direction(&self) -> Vec2 {
        let crossing = self.crossing.as_ref().and_then(Job::get);
        crossing.and_then(Option::as_ref).map_or(Vec2::X, |c| {
            let (from, to) = (c.attacker_beach, c.defender_beach);
            let lon = (to.1 - from.1 + 540.0).rem_euclid(360.0) - 180.0;
            Vec2::new(lon * from.0.to_radians().cos(), to.0 - from.0).normalize_or(Vec2::X)
        })
    }

    fn start_field(
        &self,
        attacker_wins: bool,
        terrain: &MapTerrainPbrAssets,
    ) -> Job<Arc<OccupationField>> {
        let losing = if attacker_wins {
            &self.defender
        } else {
            &self.attacker
        };
        let polygons = terrain
            .country_polygons
            .get(losing)
            .cloned()
            .unwrap_or_default();
        let inland = terrain.inland.clone();
        let mut origin: Vec<(Vec3, Vec3)> = self
            .border
            .iter()
            .map(|&(a, b)| (unit(to_geo(a)), unit(to_geo(b))))
            .collect();
        if let Some(Some(crossing)) = self.crossing.as_ref().and_then(Job::get) {
            let beach = if attacker_wins {
                crossing.defender_beach
            } else {
                crossing.attacker_beach
            };
            origin.push((unit(beach), unit(beach)));
        }
        Job::start(move || Arc::new(OccupationField::new(&polygons, &inland, origin)))
    }

    /// Follows the war; true when the front moved.
    fn advance(&mut self, progress: f64, terrain: &MapTerrainPbrAssets) -> bool {
        self.waiting = true;
        let overseas = match &mut self.crossing {
            Some(job) => match job.poll() {
                Some(crossing) => Some(crossing.as_ref()),
                None => return false,
            },
            None => None,
        };
        let step = ((progress / STEP).round() as i32).clamp(-(STEPS as i32), STEPS as i32);
        let at_sea = overseas.is_some() && progress.abs() < LANDING;
        let state = if at_sea { (0, step) } else { (step, 0) };
        let battle = overseas
            .flatten()
            .filter(|_| at_sea)
            .and_then(|crossing| crossing.battle(progress));
        let beach = overseas.flatten().map(|crossing| crossing.defender_beach);

        if state.0 != 0 {
            let attacker_wins = state.0 > 0;
            if self
                .field
                .as_ref()
                .is_none_or(|(winner, _)| *winner != attacker_wins)
            {
                self.field = Some((attacker_wins, self.start_field(attacker_wins, terrain)));
            }
            if self
                .field
                .as_mut()
                .is_some_and(|(_, job)| job.poll().is_none())
            {
                // The border stands in for the line while the country is measured.
                let first = self.line.is_empty() && !self.border.is_empty();
                if first {
                    self.follow_border();
                }
                return first;
            }
        }
        self.waiting = false;
        if self.state == Some(state) {
            return false;
        }
        self.state = Some(state);
        self.step = state.0;
        self.battle = battle;
        if self.step == 0 {
            self.follow_border();
        } else if let Some(field) = self.ready_field() {
            let cut = field.contour(self.step.unsigned_abs() as usize);
            // At 100% there is no line left: keep the last one.
            if !cut.is_empty() {
                self.line = cut.iter().map(|(a, b)| to_geo(a.midpoint(*b))).collect();
                self.cut = cut;
            }
        }
        self.center = battle
            .or_else(|| super::military::sample_ordered_chain_points(&self.line, 1).pop())
            .or(beach);
        true
    }

    fn follow_border(&mut self) {
        self.line = self
            .border
            .iter()
            .map(|(a, b)| to_geo(a.midpoint(*b)))
            .collect();
        self.cut.clear();
        self.center = super::military::sample_ordered_chain_points(&self.line, 1).pop();
    }

    /// Brings one view up to date, one band at a time, with the meshes built off the
    /// main thread. False when idle.
    fn paint(&mut self, painter: &mut Painter) -> bool {
        let target = self.step.unsigned_abs() as usize;
        let attacker_wins = self.step > 0;
        let stale = {
            let painted = &self.painted[painter.view as usize];
            painted.bands.len() != target || painted.line_step != self.step
        };
        if !stale {
            return false;
        }
        let mut painted = std::mem::take(&mut self.painted[painter.view as usize]);
        if painted.attacker_wins != attacker_wins {
            painted.clear(&mut painter.commands);
            painted.attacker_wins = attacker_wins;
        }
        while painted.bands.len() > target {
            if let Some(entity) = painted.bands.pop().flatten() {
                painter.commands.entity(entity).despawn();
            }
        }
        // Next piece to build: the missing bands in order, then the line.
        let line = painted.bands.len() == target;
        let piece = (
            if line {
                target
            } else {
                painted.bands.len() + 1
            },
            line,
        );
        if painted.work.as_ref().is_none_or(|(of, _)| *of != piece) {
            painted.work = self.ready_field().map(|field| {
                let (field, cut) = (field.clone(), self.cut.clone());
                let (view, inland) = (painter.view, painter.terrain.inland.clone());
                let job = Job::start(move || {
                    if line {
                        line_mesh(view, &cut, &inland)
                    } else {
                        fill_mesh(view, &field.band(piece.0), &inland)
                    }
                });
                (piece, job)
            });
        }
        let mesh = if target == 0 {
            Some(None)
        } else {
            painted.work.as_mut().and_then(|(_, job)| job.take())
        };
        if let Some(mesh) = mesh {
            painted.work = None;
            if line {
                if let Some(entity) = painted.line.take() {
                    painter.commands.entity(entity).despawn();
                }
                painted.line = mesh.map(|mesh| painter.spawn_line(mesh));
                painted.line_step = self.step;
            } else {
                let fill = painted
                    .fill
                    .get_or_insert_with(|| painter.fill_material(self.sides().0))
                    .clone();
                painted
                    .bands
                    .push(mesh.map(|mesh| painter.spawn("WarOccupationBand", mesh, fill)));
            }
        }
        self.painted[painter.view as usize] = painted;
        true
    }
}

#[derive(Clone, Copy)]
enum Side {
    Map = 0,
    Globe = 1,
}

struct Painter<'a, 'w, 's> {
    commands: Commands<'w, 's>,
    view: Side,
    player: &'a str,
    terrain: &'a MapTerrainPbrAssets,
    globe: Option<&'a GlobeTextures>,
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<StandardMaterial>,
    line_material: &'a mut Option<Handle<StandardMaterial>>,
}

impl Painter<'_, '_, '_> {
    /// Same finish as the country meshes of the view, in the winner's colour.
    fn fill_material(&mut self, winner: &str) -> Handle<StandardMaterial> {
        let base_color = political_base_color(winner, "", self.player);
        self.materials.add(match self.view {
            Side::Map => StandardMaterial {
                base_color,
                base_color_texture: Some(self.terrain.land_relief_tex.clone()),
                normal_map_texture: Some(self.terrain.land_normal_tex.clone()),
                flip_normal_map_y: true,
                occlusion_texture: Some(self.terrain.land_orm_tex.clone()),
                metallic_roughness_texture: Some(self.terrain.land_orm_tex.clone()),
                perceptual_roughness: 1.0,
                metallic: 1.0,
                ..default()
            },
            Side::Globe => StandardMaterial {
                base_color,
                base_color_texture: self.globe.map(|textures| textures.relief.clone()),
                unlit: true,
                ..default()
            },
        })
    }

    fn spawn_line(&mut self, mesh: Mesh) -> Entity {
        let materials = &mut *self.materials;
        let material = self
            .line_material
            .get_or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::srgba(0.92, 0.24, 0.18, 0.90),
                    unlit: true,
                    alpha_mode: AlphaMode::Blend,
                    ..default()
                })
            })
            .clone();
        self.spawn("WarFrontLine", mesh, material)
    }

    fn spawn(
        &mut self,
        name: &'static str,
        mesh: Mesh,
        material: Handle<StandardMaterial>,
    ) -> Entity {
        let mut entity = self.commands.spawn((
            Name::new(name),
            PoliticalReliefSurface,
            WarOccupationEntity,
            Pickable::IGNORE,
            Mesh3d(self.meshes.add(mesh)),
            MeshMaterial3d(material),
        ));
        match self.view {
            Side::Map => entity.insert(MapSurface),
            Side::Globe => entity.insert(GlobeSurface),
        };
        entity.id()
    }
}

/// Keeps every front in step with its war and paints the conquered ground on the
/// view the player is looking at.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_war_occupation_overlays(
    mut commands: Commands,
    view: Res<State<MapView>>,
    presentation: Res<GlobePresentation>,
    player: Res<PlayerNation>,
    wars: Res<ActiveWars>,
    terrain: Option<Res<MapTerrainPbrAssets>>,
    globe: Option<Res<GlobeTextures>>,
    borders: Option<Res<MapLandBorders>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut fronts: ResMut<WarFronts>,
) {
    let Some(terrain) = terrain else {
        return;
    };
    let WarFronts {
        live,
        line_material,
        revision,
    } = &mut *fronts;
    live.retain_mut(|front| {
        let fighting = wars.fronts.iter().any(|war| {
            war.phase == WarPhase::Fighting
                && war.attacker == front.attacker
                && war.defender == front.defender
        });
        if !fighting {
            for painted in &mut front.painted {
                painted.clear(&mut commands);
            }
            *revision = revision.wrapping_add(1);
        }
        fighting
    });

    let mut painter = Painter {
        commands,
        view: if *view == MapView::Map {
            Side::Map
        } else {
            Side::Globe
        },
        player: player.iso(),
        terrain: &terrain,
        globe: globe.as_deref(),
        meshes: &mut meshes,
        materials: &mut materials,
        line_material,
    };
    // One front per frame: a loaded war appears over a few frames, never in one.
    let mut idle = *presentation == GlobePresentation::Political;
    for war in wars.fronts.iter().filter(|w| w.phase == WarPhase::Fighting) {
        let index = live
            .iter()
            .position(|front| front.attacker == war.attacker && front.defender == war.defender)
            .unwrap_or_else(|| {
                live.push(LiveFront::open(
                    &war.attacker,
                    &war.defender,
                    &terrain,
                    borders.as_deref(),
                ));
                live.len() - 1
            });
        let front = &mut live[index];
        if front.advance(war.attacker_progress, &terrain) {
            *revision = revision.wrapping_add(1);
        }
        if idle {
            idle = !front.paint(&mut painter);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::countries::{load_countries, CountryLandIndex};
    use crate::world3d::military::{resolve_frontline_tank_pairs, resolve_naval_pairs};

    pub(crate) struct Theatre {
        pub terrain: MapTerrainPbrAssets,
        pub borders: MapLandBorders,
        pub land: CountryLandIndex,
    }

    impl Theatre {
        pub(crate) fn load() -> Self {
            let shapes = load_countries().expect("countries");
            Self {
                borders: crate::map::build_map_land_borders_for_test(&shapes),
                land: CountryLandIndex::from_shapes(&shapes),
                terrain: MapTerrainPbrAssets {
                    land_relief_tex: Handle::default(),
                    land_normal_tex: Handle::default(),
                    land_orm_tex: Handle::default(),
                    inland: Arc::new(InlandMask::from_land_mask(&[true; 64 * 32], 64, 32)),
                    country_polygons: shapes
                        .into_iter()
                        .map(|shape| (shape.iso_num, shape.polygons))
                        .collect(),
                },
            }
        }

        pub(crate) fn open(&self, attacker: &str, defender: &str) -> LiveFront {
            LiveFront::open(attacker, defender, &self.terrain, Some(&self.borders))
        }

        pub(crate) fn at(&self, front: &mut LiveFront, progress: f64) {
            for _ in 0..6000 {
                front.advance(progress, &self.terrain);
                if !front.waiting {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            panic!("the front was never ready");
        }
    }

    const MOSCOW: LatLon = (55.75, 37.62);
    const SAINT_PETERSBURG: LatLon = (59.94, 30.31);
    const KYIV: LatLon = (50.45, 30.52);

    fn area(triangles: &[[Vec2; 3]]) -> f64 {
        triangles
            .iter()
            .map(|[a, b, c]| real_area(*a, *b, *c))
            .sum()
    }

    /// Share of the losing country painted at 10%, 50% and 100% (#199).
    #[test]
    fn painted_ground_follows_the_advance_in_large_and_small_countries() {
        let theatre = Theatre::load();
        for (attacker, defender) in [("804", "643"), ("380", "705"), ("643", "804")] {
            let mut front = theatre.open(attacker, defender);
            let whole = area(&projected_triangles(
                &theatre.terrain.country_polygons[defender],
            ));
            for (progress, expected) in [(10.0, 0.032), (50.0, 0.354), (100.0, 1.0)] {
                theatre.at(&mut front, progress);
                let field = front.ready_field().expect("field");
                let painted: f64 = (1..=front.step as usize)
                    .map(|step| area(&field.band(step)))
                    .sum();
                let share = painted / whole;
                println!("{attacker} in {defender} at {progress}%: {share:.4}");
                assert!(
                    (share - expected).abs() < 0.012,
                    "{attacker} in {defender} at {progress}%: {share:.4}, expected {expected}"
                );
            }
        }
    }

    #[test]
    fn capitals_far_from_the_front_keep_their_flag() {
        let theatre = Theatre::load();
        let mut front = theatre.open("804", "643");
        theatre.at(&mut front, 10.0);
        assert!(front.occupied((50.6, 36.9)), "the Belgorod border strip");
        assert!(!front.occupied(MOSCOW) && !front.occupied(SAINT_PETERSBURG));
        theatre.at(&mut front, 90.0);
        assert!(front.occupied(MOSCOW) && front.occupied(SAINT_PETERSBURG));

        let mut front = theatre.open("643", "804");
        theatre.at(&mut front, 46.0);
        assert!(!front.occupied(KYIV));
        // The same war turned around: the ground lost is Russian now.
        theatre.at(&mut front, -10.0);
        assert_eq!(front.sides(), ("804", "643"));
        assert!(!front.occupied(MOSCOW));
    }

    #[test]
    fn badge_point_and_control_follow_the_line() {
        let theatre = Theatre::load();
        let mut fronts = WarFronts::default();
        let mut front = theatre.open("643", "804");
        theatre.at(&mut front, 4.0);
        let start = front.center.expect("center");
        theatre.at(&mut front, 60.0);
        let center = front.center.expect("center");
        assert!(center.1 < start.1 - 1.0, "from {start:?} to {center:?}");
        assert!(front.line.contains(&center), "the badge points at the line");
        // Poltava was reported under Ukraine while painted as Russian (#181).
        fronts.live.push(front);
        assert_eq!(fronts.controller("804", (49.59, 34.55)), Some("643"));
        assert_eq!(fronts.controller("804", (49.84, 24.03)), Some("804"));
        assert_eq!(fronts.controller("643", MOSCOW), None);
    }

    /// Italy and Libya fight at sea first; tanks appear after a landing and only on
    /// land, whoever is winning (#246).
    #[test]
    fn wars_across_the_sea_start_with_fleets_and_never_float_a_tank() {
        let theatre = Theatre::load();
        let mut front = theatre.open("380", "434");
        for progress in [0.0, 4.0, -6.0, 9.0, -9.9] {
            theatre.at(&mut front, progress);
            assert!(
                resolve_frontline_tank_pairs(&front, Some(&theatre.borders), &theatre.land)
                    .is_empty()
            );
            let ships = resolve_naval_pairs(&front, &theatre.land);
            assert!(!ships.is_empty(), "no fleet at {progress}");
            for (lat, lon) in ships.iter().flat_map(|p| [p.att_pos, p.def_pos]) {
                assert!(!theatre.land.is_any_land(f64::from(lon), f64::from(lat)));
            }
        }
        for progress in [10.0, 30.0, 70.0, -10.0, -40.0] {
            theatre.at(&mut front, progress);
            assert!(resolve_naval_pairs(&front, &theatre.land).is_empty());
            let tanks = resolve_frontline_tank_pairs(&front, Some(&theatre.borders), &theatre.land);
            assert!(!tanks.is_empty(), "no tank at {progress}");
            let losing = front.sides().1.to_string();
            for (lat, lon) in tanks.iter().flat_map(|p| [p.att_pos, p.def_pos]) {
                assert!(
                    theatre
                        .land
                        .contains_point(&losing, f64::from(lon), f64::from(lat)),
                    "tank at {lat}, {lon} at {progress}"
                );
            }
        }
    }
}
