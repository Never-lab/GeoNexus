//! Sea routing for trade ships and trade route lines.
//!
//! Ships used to sail the great circle between two capitals, which cuts
//! across land (e.g. Rome -> Berlin over the Alps/France). Instead, the
//! country polygons are rasterised once into a 0.5° land/ocean grid and a
//! path is found with A* over ocean cells, then shortcut-smoothed with a
//! line-of-sight test against the same grid. Paths are cached per
//! (start cell, goal cell) pair, so the search runs once per port pair.
//!
//! Limitations: the grid is coarse (0.5° ≈ 55 km), holes (lakes) are
//! ignored, and a handful of straits/canals narrower than a cell are
//! carved open by hand (`STRAITS`). A capital with no ocean cell within
//! ~6° (landlocked) gets no sea path: no ship is spawned for it.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    sync::{Arc, Mutex, OnceLock},
};

use bevy::prelude::*;

use crate::countries::{lat_lon_to_vec3, load_countries};

const NX: usize = 720; // 360° / 0.5°
const NY: usize = 360; // 180° / 0.5°
const CELL: f32 = 0.5; // degrees

/// Ocean candidates are searched within this many cells of the capital.
const CANDIDATE_RADIUS: i32 = 12; // 12 * 0.5° = 6°
/// Max candidates kept per endpoint, mutually at least this many cells apart.
const MAX_CANDIDATES: usize = 4;
const MIN_CANDIDATE_SEPARATION: i32 = 3;
/// Cap on A* expansions per attempt, so a sealed basin (e.g. the Caspian
/// read as land, an enclosed sea behind a too-narrow strait) fails fast
/// instead of exploring the whole ocean.
const MAX_EXPANSIONS: usize = 120_000;
/// Line-of-sight sampling step on the sphere, in radians (~0.09°).
const LOS_STEP: f32 = 0.0015;

/// (lat, lon) of water passages narrower than one grid cell, carved open
/// as a plus-shaped corridor: Gibraltar, Suez with its gulf and the southern
/// Red Sea, Panama, Dover,
/// the Danish straits, Bosphorus, Dardanelles, Messina, Kerch, Tsugaru,
/// Bab el-Mandeb, Magellan.
const STRAITS: [(f32, f32); 16] = [
    (35.97, -5.61),
    (31.26, 32.34),
    (30.3, 32.4),
    (29.25, 32.75),
    (28.25, 33.25),
    (13.25, 42.75),
    (9.08, -79.68),
    (51.0, 1.45),
    (56.0, 11.0),
    (41.12, 29.06),
    (40.05, 26.4),
    (38.24, 15.64),
    (45.35, 36.6),
    (41.6, 140.9),
    (12.59, 43.35),
    (-53.5, -70.5),
];

/// Pack ice: no trade route sails beyond this latitude.
const ICE_LAT: f32 = 72.0;

pub(crate) struct LandGrid {
    land: Vec<bool>,
}

impl LandGrid {
    fn idx(ix: usize, iy: usize) -> usize {
        iy * NX + ix
    }

    fn cell_of_latlon(lat: f32, lon: f32) -> (usize, usize) {
        let ix = (((lon + 180.0) / CELL).floor() as i32).rem_euclid(NX as i32) as usize;
        let iy = (((90.0 - lat) / CELL).floor() as i32).clamp(0, NY as i32 - 1) as usize;
        (ix, iy)
    }

    fn center_latlon(ix: usize, iy: usize) -> (f32, f32) {
        let lat = 90.0 - (iy as f32 + 0.5) * CELL;
        let lon = -180.0 + (ix as f32 + 0.5) * CELL;
        (lat, lon)
    }

    fn center_dir(ix: usize, iy: usize) -> Vec3 {
        let (lat, lon) = Self::center_latlon(ix, iy);
        lat_lon_to_vec3(lat, lon, 1.0)
    }

    #[cfg(test)]
    fn is_land_latlon(&self, lat: f32, lon: f32) -> bool {
        let (ix, iy) = Self::cell_of_latlon(lat, lon);
        self.land[Self::idx(ix, iy)]
    }

    #[cfg(test)]
    fn is_land_dir(&self, dir: Vec3) -> bool {
        let Some((lat, lon)) = dir_to_latlon(dir) else {
            return false;
        };
        self.is_land_latlon(lat, lon)
    }

    fn build() -> Self {
        let mut land = vec![false; NX * NY];
        if let Ok(countries) = load_countries() {
            for country in &countries {
                for polygon in &country.polygons {
                    fill_polygon(&polygon.exterior().0, &mut land);
                }
            }
        }
        for iy in 0..NY {
            if Self::center_latlon(0, iy).0.abs() > ICE_LAT {
                land[iy * NX..(iy + 1) * NX].fill(true);
            }
        }
        // Carve the hand-picked straits/canals back to ocean.
        for &(lat, lon) in &STRAITS {
            let (cx, cy) = Self::cell_of_latlon(lat, lon);
            for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let ix = (cx as i32 + dx).rem_euclid(NX as i32) as usize;
                let iy = (cy as i32 + dy).clamp(0, NY as i32 - 1) as usize;
                land[Self::idx(ix, iy)] = false;
            }
        }
        Self { land }
    }

    /// Ocean cells near `dir`, nearest first, mutually separated so the
    /// alternatives span different coasts (e.g. both sides of a peninsula).
    fn ocean_candidates(&self, dir: Vec3) -> Vec<(usize, usize)> {
        let Some((lat, lon)) = dir_to_latlon(dir) else {
            return Vec::new();
        };
        let (cx, cy) = Self::cell_of_latlon(lat, lon);
        let mut found: Vec<(f32, usize, usize)> = Vec::new();
        for dy in -CANDIDATE_RADIUS..=CANDIDATE_RADIUS {
            for dx in -CANDIDATE_RADIUS..=CANDIDATE_RADIUS {
                let ix = (cx as i32 + dx).rem_euclid(NX as i32) as usize;
                let iy = cy as i32 + dy;
                if !(0..NY as i32).contains(&iy) {
                    continue;
                }
                let iy = iy as usize;
                if self.land[Self::idx(ix, iy)] {
                    continue;
                }
                let score = Self::center_dir(ix, iy).dot(dir.normalize_or_zero());
                found.push((score, ix, iy));
            }
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut kept: Vec<(usize, usize)> = Vec::new();
        for (_, ix, iy) in found {
            let separated = kept.iter().all(|&(kx, ky)| {
                let dx = (ix as i32 - kx as i32)
                    .abs()
                    .min(NX as i32 - (ix as i32 - kx as i32).abs());
                let dy = (iy as i32 - ky as i32).abs();
                dx.max(dy) >= MIN_CANDIDATE_SEPARATION
            });
            if separated {
                kept.push((ix, iy));
                if kept.len() == MAX_CANDIDATES {
                    break;
                }
            }
        }
        kept
    }

    /// A* over ocean cells from `start` to `goal`. Returns cell centres
    /// (including both endpoints) or `None` if unreachable.
    fn astar(&self, start: (usize, usize), goal: (usize, usize)) -> Option<Vec<(usize, usize)>> {
        let start_id = Self::idx(start.0, start.1);
        let goal_id = Self::idx(goal.0, goal.1);
        if start_id == goal_id {
            return Some(vec![start]);
        }
        let heuristic = |ix: usize, iy: usize| -> f32 {
            let dx = (ix as i32 - goal.0 as i32)
                .abs()
                .min(NX as i32 - (ix as i32 - goal.0 as i32).abs()) as f32;
            let dy = (iy as i32 - goal.1 as i32).abs() as f32;
            let lat = self.cos_lat_center(iy).min(self.cos_lat_center(goal.1));
            (dx * lat * CELL).hypot(dy * CELL) * 1000.0 // arbitrary units, monotonic enough
        };
        let mut g_score = vec![f32::INFINITY; NX * NY];
        let mut came_from = vec![i32::MIN; NX * NY];
        let mut heap: BinaryHeap<Reverse<(i64, usize)>> = BinaryHeap::new();
        g_score[start_id] = 0.0;
        heap.push(Reverse((heuristic(start.0, start.1) as i64, start_id)));
        let mut expansions = 0usize;
        while let Some(Reverse((_, current))) = heap.pop() {
            if current == goal_id {
                break;
            }
            expansions += 1;
            if expansions > MAX_EXPANSIONS {
                return None;
            }
            let (cx, cy) = (current % NX, current / NX);
            let lat_cos = self.cos_lat_center(cy);
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let ix = (cx as i32 + dx).rem_euclid(NX as i32) as usize;
                let iy = cy as i32 + dy;
                if !(0..NY as i32).contains(&iy) {
                    continue;
                }
                let iy = iy as usize;
                let next = Self::idx(ix, iy);
                if self.land[next] {
                    continue;
                }
                if dx != 0 && dy != 0 {
                    // No corner cutting: both orthogonal neighbours that
                    // the diagonal passes between must be ocean too.
                    let side_x = Self::idx(ix, cy);
                    let side_y = Self::idx(cx, iy);
                    if self.land[side_x] || self.land[side_y] {
                        continue;
                    }
                }
                let step = ((dx as f32 * lat_cos).powi(2) + (dy as f32).powi(2)).sqrt() * 1000.0;
                let tentative = g_score[current] + step;
                if tentative < g_score[next] {
                    g_score[next] = tentative;
                    came_from[next] = current as i32;
                    let f = tentative + heuristic(ix, iy);
                    heap.push(Reverse((f as i64, next)));
                }
            }
        }
        if came_from[goal_id] == i32::MIN && goal_id != start_id {
            return None;
        }
        let mut cells = vec![goal];
        let mut current = goal_id;
        while current != start_id {
            let prev = came_from[current];
            if prev < 0 {
                return None;
            }
            current = prev as usize;
            cells.push((current % NX, current / NX));
        }
        cells.reverse();
        Some(cells)
    }

    fn cos_lat_center(&self, iy: usize) -> f32 {
        let (lat, _) = Self::center_latlon(0, iy);
        lat.to_radians().cos().abs().max(0.05)
    }

    /// True if the great-circle segment `a` -> `b` (unit dirs) stays over
    /// ocean cells the whole way, with a one-cell margin: the N/S/E/W
    /// neighbour cells of every sample must also be ocean. Diagonals are
    /// not checked, so the one-cell-wide carved strait corridors stay
    /// traversable. The margin stops smoothed shortcuts from grazing
    /// cell corners along a coast (a real-ocean sample can still fall in
    /// a land-*centred* cell where the coastline bends inside the cell).
    fn line_of_sight(&self, a: Vec3, b: Vec3) -> bool {
        let angle = a.normalize_or_zero().angle_between(b.normalize_or_zero());
        let steps = ((angle / LOS_STEP).ceil() as usize).max(1);
        for i in 1..steps {
            let t = i as f32 / steps as f32;
            let dir = a.slerp(b, t).normalize_or_zero();
            if dir == Vec3::ZERO || self.is_land_or_coastal_dir(dir) {
                return false;
            }
        }
        true
    }

    fn is_land_or_coastal_dir(&self, dir: Vec3) -> bool {
        let Some((lat, lon)) = dir_to_latlon(dir) else {
            return false;
        };
        self.is_land_or_coastal_latlon(lat, lon)
    }

    fn is_land_or_coastal_latlon(&self, lat: f32, lon: f32) -> bool {
        let (cx, cy) = Self::cell_of_latlon(lat, lon);
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            let ix = (cx as i32 + dx).rem_euclid(NX as i32) as usize;
            let iy = cy as i32 + dy;
            if !(0..NY as i32).contains(&iy) {
                continue;
            }
            if self.land[Self::idx(ix, iy as usize)] {
                return true;
            }
        }
        false
    }

    /// Greedy shortcut smoothing: from each anchor keep the furthest cell
    /// reachable by a straight (great-circle) sightline over ocean.
    fn smooth(&self, cells: &[(usize, usize)]) -> Vec<Vec3> {
        if cells.is_empty() {
            return Vec::new();
        }
        let dirs: Vec<Vec3> = cells
            .iter()
            .map(|&(ix, iy)| Self::center_dir(ix, iy))
            .collect();
        let mut out = vec![dirs[0]];
        let mut anchor = 0usize;
        while anchor + 1 < dirs.len() {
            let mut next = anchor + 1;
            for j in (anchor + 2..dirs.len()).rev() {
                if self.line_of_sight(dirs[anchor], dirs[j]) {
                    next = j;
                    break;
                }
            }
            out.push(dirs[next]);
            anchor = next;
        }
        out
    }
}

fn grid() -> &'static LandGrid {
    static GRID: OnceLock<LandGrid> = OnceLock::new();
    GRID.get_or_init(LandGrid::build)
}

/// Scanline fill of one exterior ring into the land grid. Ring coords are
/// (lon, lat), lon possibly unwrapped outside [-180, 180]; cell indices
/// wrap around the antimeridian when written. Holes are ignored (lakes
/// read as land — harmless for sea routing).
fn fill_polygon(ring: &[geo::Coord<f64>], land: &mut [bool]) {
    if ring.len() < 3 {
        return;
    }
    let lat_min = ring.iter().map(|c| c.y).fold(f64::INFINITY, f64::min);
    let lat_max = ring.iter().map(|c| c.y).fold(f64::NEG_INFINITY, f64::max);
    let iy_lo = (((90.0 - lat_max) / CELL as f64).floor() as i32).max(0);
    let iy_hi = (((90.0 - lat_min) / CELL as f64).floor() as i32).min(NY as i32 - 1);
    let mut crossings: Vec<f64> = Vec::new();
    for iy in iy_lo..=iy_hi {
        let lat_c = 90.0 - (iy as f64 + 0.5) * CELL as f64;
        crossings.clear();
        for pair in ring.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if (a.y > lat_c) != (b.y > lat_c) {
                crossings.push(a.x + (lat_c - a.y) * (b.x - a.x) / (b.y - a.y));
            }
        }
        crossings.sort_by(|x, y| x.total_cmp(y));
        for span in crossings.chunks(2) {
            if span.len() < 2 {
                break;
            }
            // Cells whose centre lon lies in [span[0], span[1]] (unwrapped).
            let ix_lo = ((span[0] + 180.0) / CELL as f64 - 0.5).ceil() as i32;
            let ix_hi = ((span[1] + 180.0) / CELL as f64 - 0.5).floor() as i32;
            for ix in ix_lo..=ix_hi {
                let wrapped = ix.rem_euclid(NX as i32) as usize;
                land[LandGrid::idx(wrapped, iy as usize)] = true;
            }
        }
    }
}

pub(crate) fn dir_to_latlon(dir: Vec3) -> Option<(f32, f32)> {
    let d = dir.normalize_or_zero();
    if d == Vec3::ZERO {
        return None;
    }
    let lat = 90.0 - d.y.clamp(-1.0, 1.0).acos().to_degrees();
    let mut lon = d.z.atan2(-d.x).to_degrees() - 180.0;
    lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
    Some((lat, lon))
}

/// A smoothed sea path: unit-direction waypoints plus cumulative angles.
#[derive(Debug)]
pub(crate) struct SeaPath {
    points: Vec<Vec3>,
    cum: Vec<f32>,
    total: f32,
}

impl SeaPath {
    fn new(points: Vec<Vec3>) -> Self {
        let mut cum = vec![0.0];
        let mut total = 0.0;
        for pair in points.windows(2) {
            total += pair[0].angle_between(pair[1]);
            cum.push(total);
        }
        Self { points, cum, total }
    }

    pub(crate) fn points(&self) -> &[Vec3] {
        &self.points
    }

    pub(crate) fn total_angle(&self) -> f32 {
        self.total
    }

    /// Point at arc distance `dist` (radians of great-circle angle from the
    /// start): (unit dir, ahead tangent, radial up). `dist` is clamped.
    pub(crate) fn point_at(&self, dist: f32) -> (Vec3, Vec3, Vec3) {
        if self.points.is_empty() {
            return (Vec3::Y, Vec3::X, Vec3::Y);
        }
        if self.points.len() == 1 || self.total <= f32::EPSILON {
            let p = self.points[0];
            return (p, p.any_orthonormal_vector(), p);
        }
        let d = dist.clamp(0.0, self.total);
        let seg = self
            .cum
            .windows(2)
            .position(|w| d <= w[1])
            .unwrap_or(self.cum.len() - 2);
        let seg_len = (self.cum[seg + 1] - self.cum[seg]).max(f32::EPSILON);
        let t = ((d - self.cum[seg]) / seg_len).clamp(0.0, 1.0);
        let a = self.points[seg];
        let b = self.points[seg + 1];
        let dir = a.slerp(b, t).normalize_or_zero();
        // Segment direction projected onto the tangent plane at the
        // *current* point: perpendicular to the radial everywhere,
        // including the endpoints (where `b - dir*(dir.b)` degenerates
        // to zero because dir == b).
        let seg_dir = b - a;
        let ahead = (seg_dir - dir * seg_dir.dot(dir)).normalize_or_zero();
        let ahead = if ahead.length_squared() > 1e-8 {
            ahead
        } else {
            dir.any_orthonormal_vector()
        };
        (dir, ahead, dir)
    }
}

type PathCache = HashMap<(usize, usize), Option<Arc<SeaPath>>>;

fn path_cache() -> &'static Mutex<PathCache> {
    static CACHE: OnceLock<Mutex<PathCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Sea path between two unit directions, or `None` when no ocean route
/// exists (landlocked endpoint, or enclosed basin). Cached per endpoint
/// cell pair. Direction matters: `sea_path(a, b)` and `sea_path(b, a)`
/// are separate entries (callers reverse a path instead of re-searching).
pub(crate) fn sea_path(from: Vec3, to: Vec3) -> Option<Arc<SeaPath>> {
    let grid = grid();
    let starts = grid.ocean_candidates(from);
    let goals = grid.ocean_candidates(to);
    if starts.is_empty() || goals.is_empty() {
        return None;
    }
    for &start in &starts {
        for &goal in &goals {
            let key = (
                LandGrid::idx(start.0, start.1),
                LandGrid::idx(goal.0, goal.1),
            );
            if let Some(cached) = path_cache()
                .lock()
                .ok()
                .and_then(|cache| cache.get(&key).cloned())
            {
                if cached.is_some() {
                    // Smoothing is deterministic per cell pair only through
                    // the A* result; a cached hit is the final path.
                    return cached;
                }
                continue;
            }
            let found = grid
                .astar(start, goal)
                .map(|cells| Arc::new(SeaPath::new(grid.smooth(&cells))));
            path_cache()
                .lock()
                .ok()
                .map(|mut cache| cache.insert(key, found.clone()));
            if found.is_some() {
                return found;
            }
        }
    }
    None
}

/// Land test against the shared grid.
#[cfg(test)]
pub(crate) fn is_land_dir(dir: Vec3) -> bool {
    grid().is_land_dir(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(lat: f32, lon: f32) -> Vec3 {
        lat_lon_to_vec3(lat, lon, 1.0)
    }

    fn samples(path: &SeaPath) -> Vec<Vec3> {
        let steps = ((path.total_angle() / 0.01).ceil() as usize).max(1);
        (0..=steps)
            .map(|i| {
                path.point_at(path.total_angle() * i as f32 / steps as f32)
                    .0
            })
            .collect()
    }

    #[test]
    fn known_land_and_ocean() {
        // Paris is land, the mid-Atlantic is ocean.
        assert!(is_land_dir(dir(48.85, 2.35)), "Paris must be land");
        assert!(!is_land_dir(dir(30.0, -30.0)), "mid-Atlantic must be ocean");
        // Open water south of the Med, on the way out of Italy westward.
        assert!(!is_land_dir(dir(38.0, 8.0)), "Tyrrhenian must be ocean");
    }

    #[test]
    fn rome_to_berlin_never_crosses_land() {
        // The reported bug: a ship Italy -> Germany sailed over France/Alps.
        let path = sea_path(dir(41.9, 12.5), dir(52.5, 13.4))
            .expect("Rome->Berlin must have a sea path (via Gibraltar/Danish straits)");
        for point in samples(&path) {
            assert!(!is_land_dir(point), "sea path crosses land at {point:?}");
        }
        // Great-circle midpoint of Rome->Berlin sits over Austria/France
        // borderland (~47.2N, 13E is land); the sea path must not pass
        // anywhere near it. The closest legitimate water is the Ligurian
        // Sea (~5° away); a path crossing the Alps would pass ~0° away.
        let land_mid = dir(47.2, 13.0);
        let nearest = samples(&path)
            .iter()
            .map(|p| p.angle_between(land_mid))
            .fold(f32::INFINITY, f32::min);
        assert!(
            nearest > 0.05,
            "path hugs the alpine great circle: {nearest}"
        );
    }

    #[test]
    fn rome_to_new_york_stays_at_sea() {
        let path = sea_path(dir(41.9, 12.5), dir(40.7, -74.0)).expect("transatlantic path");
        for point in samples(&path) {
            assert!(!is_land_dir(point), "path crosses land at {point:?}");
        }
    }

    #[test]
    fn rome_to_shanghai_goes_through_suez_not_over_the_pole() {
        let path = sea_path(dir(41.9, 12.5), dir(31.2, 121.5)).expect("path");
        let near = |lat: f32, lon: f32| {
            let steps = 2000;
            (0..=steps).any(|i| {
                let at = path
                    .point_at(path.total_angle() * i as f32 / steps as f32)
                    .0;
                at.angle_between(dir(lat, lon)).to_degrees() < 2.0
            })
        };
        assert!(near(30.3, 32.4), "Suez");
        assert!(near(12.6, 43.4), "Bab el-Mandeb");
    }

    #[test]
    fn landlocked_capitals_have_no_sea_path() {
        // N'Djamena, Chad: ~1,000 km from the nearest coast.
        assert!(sea_path(dir(12.1, 15.0), dir(41.9, 12.5)).is_none());
        // Kabul, Afghanistan.
        assert!(sea_path(dir(34.5, 69.2), dir(41.9, 12.5)).is_none());
    }

    #[test]
    fn path_point_at_endpoints_and_tangent() {
        let path = sea_path(dir(41.9, 12.5), dir(52.5, 13.4)).unwrap();
        let (start, ahead0, up0) = path.point_at(0.0);
        let (end, ahead1, up1) = path.point_at(path.total_angle());
        assert!(ahead0.dot(up0).abs() < 1e-4);
        assert!(ahead1.dot(up1).abs() < 1e-4);
        assert!((ahead0.length() - 1.0).abs() < 1e-3);
        // Start/end are the ocean candidate cells nearest the capitals:
        // ocean, and within candidate range of the capital direction.
        assert!(!is_land_dir(start));
        assert!(!is_land_dir(end));
        assert!(start.angle_between(dir(41.9, 12.5)) < 0.2);
        assert!(end.angle_between(dir(52.5, 13.4)) < 0.2);
        // Mid-path point stays finite and unit.
        let (mid, _, _) = path.point_at(path.total_angle() * 0.5);
        assert!(mid.is_finite());
        assert!((mid.length() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn dir_roundtrip() {
        for (lat, lon) in [
            (41.9, 12.5),
            (-33.9, 18.4),
            (52.5, 13.4),
            (0.0, -179.0),
            (0.0, 179.0),
        ] {
            let (la, lo) = dir_to_latlon(dir(lat, lon)).unwrap();
            assert!((la - lat).abs() < 1e-3, "{lat} -> {la}");
            assert!((lo - lon).abs() < 1e-3, "{lon} -> {lo}");
        }
    }
}
