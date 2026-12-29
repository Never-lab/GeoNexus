//! Camera, studio lights, skin/eye/cloth shading, hair drawing and grading.
use crate::body::{Mat, Person};
use crate::hair::{self, Grid, Strand};
use crate::math::*;
use crate::paint::{self, Canvas};
use crate::par;

const DIST: f32 = 150.0;
const FRAME: f32 = 38.5; // cm covered by the picture height at z = 0
const CENTRE: f32 = -3.6;

struct Light {
    dir: V3,
    color: V3,
    size: f32,
    shadow: bool,
}

struct Stage<'a> {
    who: &'a Person,
    grid: Grid,
    lights: Vec<Light>,
    eye: V3, // camera position in subject space
    up: V3,
}

#[derive(Clone, Copy)]
struct Px {
    /// Light arriving on skin, blurred later; or final colour elsewhere.
    base: V3,
    albedo: V3,
    spec: V3,
    depth: f32,
    skin: bool,
}

fn ggx(n: V3, v: V3, l: V3, rough: f32, f0: f32) -> f32 {
    let h = (v + l).unit();
    let (nl, nv, nh, vh) = (
        n.dot(l).max(0.0),
        n.dot(v).max(0.05),
        n.dot(h).max(0.0),
        v.dot(h).max(0.0),
    );
    let a2 = rough.powi(4);
    let d = a2 / (std::f32::consts::PI * (nh * nh * (a2 - 1.0) + 1.0).powi(2));
    let k = (rough + 1.0).powi(2) / 8.0;
    let g = 1.0 / ((nl * (1.0 - k) + k) * (nv * (1.0 - k) + k) * 4.0);
    let f = f0 + (1.0 - f0) * (1.0 - vh).powi(5);
    d * g * f * nl
}

impl Stage<'_> {
    /// Subject space to picture: x, y in pixels and distance from the camera.
    fn project(&self, p: V3, w: usize, per_cm: f32) -> (f32, f32, f32) {
        let q = p.yaw(-self.who.yaw);
        let k = DIST / (DIST - q.z) * per_cm;
        let (s, c) = self.who.roll.sin_cos();
        let (x, y) = (q.x, q.y - CENTRE);
        let half = w as f32 * 0.5;
        (
            half + (x * c - y * s) * k,
            half - (x * s + y * c) * k,
            DIST - q.z,
        )
    }

    fn lit(&self, p: V3, n: V3, dir: V3, jitter: f32) -> f32 {
        if n.dot(dir) < -0.35 {
            return 0.0;
        }
        let start = p + n * 0.10;
        let (mut t, mut vis) = (0.08 + 0.12 * jitter, 1.0f32);
        for _ in 0..34 {
            let d = self.who.map(start + dir * t).0;
            vis = vis.min(0.5 + 5.0 * d / t);
            if vis < 0.02 || t > 24.0 {
                break;
            }
            t += d.clamp(0.10, 2.5);
        }
        smooth(0.0, 1.0, vis.max(0.0))
    }
    fn ao(&self, p: V3, n: V3) -> f32 {
        let mut occ = 0.0;
        for (k, h) in [0.18f32, 0.5, 1.2, 2.6].iter().enumerate() {
            let d = self.who.map(p + n * *h).0;
            occ += (h - d).max(0.0) / h * [0.30, 0.30, 0.24, 0.16][k];
        }
        sat(1.0 - occ * 1.05)
    }

    /// Diffuse light and specular at a surface point.
    #[allow(clippy::too_many_arguments)]
    fn light(
        &self,
        p: V3,
        n: V3,
        fine: V3,
        v: V3,
        wrap: f32,
        lobes: &[(f32, f32, f32)],
        r: &mut Rng,
    ) -> (V3, V3) {
        let (mut e, mut s) = (V3::default(), V3::default());
        let ao = self.ao(p, n);
        for l in &self.lights {
            let dir = (l.dir + r.dir() * l.size).unit();
            let mut vis = if l.shadow {
                let more = if wrap == 0.12 { 3 } else { 1 };
                (0..more)
                    .map(|_| self.lit(p, n, (l.dir + r.dir() * l.size).unit(), r.f()))
                    .sum::<f32>()
                    / more as f32
            } else {
                ao
            };
            if vis > 0.0 {
                vis *= self.grid.through(p, dir, r.f(), 0.35);
            }
            let nl = sat((n.dot(dir) + wrap) / (1.0 + wrap));
            e = e + l.color * (nl * vis);
            for (rough, f0, k) in lobes {
                s = s + l.color * (ggx(fine, v, dir, *rough, *f0) * vis * k * std::f32::consts::PI);
            }
        }
        let sky = 0.5 + 0.5 * n.dot(self.up);
        let hair = 0.35
            + 0.65
                * self
                    .grid
                    .through(p, (n + self.up * 0.5).unit(), r.f(), 0.35);
        e = e + v3(0.14, 0.15, 0.18).lerp(v3(0.27, 0.29, 0.33), sky) * (ao * ao.sqrt() * hair);
        (e, s)
    }

    fn skin(&self, p: V3, v: V3, r: &mut Rng) -> Px {
        let who = self.who;
        let n = Person::grad(|q| who.skin_sdf(q), p, 0.05);
        // pores and fine lines perturb the highlight more than the diffuse
        let bump = |q: V3| {
            0.007 * noise(q * 5.0)
                + 0.009 * noise(q * 11.0)
                + 0.009 * noise(q * v3(21.0, 25.0, 21.0))
        };
        let g = V3 {
            x: bump(p + v3(0.03, 0., 0.)) - bump(p - v3(0.03, 0., 0.)),
            y: bump(p + v3(0., 0.03, 0.)) - bump(p - v3(0., 0.03, 0.)),
            z: bump(p + v3(0., 0., 0.03)) - bump(p - v3(0., 0., 0.03)),
        } * (1.0 / 0.06);
        let rough_age = 0.8 + 0.6 * who.age;
        let fine = (n - g * rough_age).unit();
        let soft = (n - g * (0.35 * rough_age)).unit();

        let x = p.x.abs();
        let s = v3(who.seed, 0.0, 0.0);
        let mut a = who.skin;
        let dark = 1.0 - sat(a.x * 1.6);
        // blood: cheeks, nose, ears, chin
        let ml = who.long * 0.65;
        let blood = 0.55 * bell((x - 4.2).hypot(p.y + 3.4), 2.3)
            + 0.65 * bell(p.x.hypot((p.y + 4.2) * 0.9), 1.4) * smooth(1.5, 3.0, p.z)
            + 0.6 * smooth(6.6, 7.6, x) * smooth(3.0, 0.0, (p.y + 1.7).abs() - 1.5)
            + 0.25 * bell((p.y + 10.2 + ml).hypot(p.x), 1.6);
        let blotch = 0.5 + 0.5 * fbm(p * 0.9 + s, 4) * 1.8;
        let red = sat(blood * (0.65 + 0.7 * blotch) + 0.30 * blotch) * (1.0 - 0.45 * dark);
        a = a * v3(1.0, 1.0, 1.0).lerp(v3(1.06, 0.74, 0.70), red);
        // melanin: soft mottling, spots with age
        let mel = fbm(p * 2.6 + s * 2.0, 4);
        a = a * (1.0 + 0.17 * mel);
        let spot = smooth(
            0.42,
            0.62,
            noise(p * 2.1 + s * 5.0) * 0.6 + noise(p * 5.0 + s) * 0.4,
        );
        a = a * v3(1.0, 1.0, 1.0).lerp(v3(0.80, 0.70, 0.62), spot * (0.12 + 0.55 * who.age));
        // thin skin around the eyes
        let ring = bell((x - 3.1).hypot((p.y + 0.55) * 1.25), 1.65) * smooth(-1.0, 0.5, p.z);
        a = a * v3(1.0, 1.0, 1.0).lerp(v3(0.80, 0.70, 0.74), ring * (0.42 + 0.35 * who.age));
        // lips
        let lips = who.lip_mask(p);
        let lines = 0.92 + 0.10 * noise(v3(p.x * 9.0, p.y * 1.5, 3.0));
        let tone = if who.female {
            v3(0.92, 0.50, 0.50)
        } else {
            v3(0.90, 0.64, 0.62)
        };
        a = a * v3(1.0, 1.0, 1.0).lerp(tone * lines, lips * 0.88);
        // hair roots seen through the skin
        let roots = hair::scalp(p, who) * if who.style == "bald" { 0.35 } else { 0.93 };
        a = a.lerp(who.hair * 0.5 + a * 0.12, roots * smooth(-9.0, -7.0, p.y));
        let (b, blen) = hair::beard(p, who);
        let shade = who.hair * 0.55 + a * 0.35;
        a = a.lerp(shade, b * if blen < 0.3 { 0.42 } else { 0.55 });
        if !who.female && who.beard.is_empty() {
            // shaved shadow
            let jaw = smooth(-5.6, -7.4, p.y) * smooth(-13.5, -11.0, p.y) * smooth(-7.5, -4.5, p.z);
            a = a.lerp(
                a * v3(0.76, 0.80, 0.85),
                jaw * 0.55 * (1.0 - lips) * (1.0 - who.age * 0.4),
            );
        }

        // oilier T-zone, wet lips
        let oil = 0.35 * bell(p.x, 2.6) * smooth(-6.0, -2.0, p.y) + 0.45 * lips;
        let rough = 0.50 - 0.12 * oil + 0.05 * mel;
        let k = (0.46 + 0.5 * oil) * (1.0 - 0.35 * dark);
        let lobes = [(rough, 0.028, 0.75 * k), (rough * 0.62, 0.028, 0.22 * k)];
        let (e, spec) = self.light(p, soft, fine, v, 0.10, &lobes, r);
        Px {
            base: e,
            albedo: a,
            spec: spec * (1.0 - 0.7 * roots),
            depth: 0.0,
            skin: true,
        }
    }

    fn eyeball(&self, p: V3, v: V3, r: &mut Rng) -> V3 {
        let who = self.who;
        let mut c = who.eye();
        c.x *= p.x.signum();
        let n = (p - c).unit();
        // both eyes look at the same point, slightly past the camera
        let gaze = (self.eye + v3(who.gaze * DIST, 0.0, 0.0) - c).unit();
        let ang = n.dot(gaze).clamp(-1.0, 1.0).acos() / 0.50;
        let (ax, ay) = (gaze.cross(self.up).unit(), self.up);
        let th = n.dot(ay).atan2(n.dot(ax));
        // iris: radial fibres, dark limbus, lighter collarette
        let fib = noise(v3(th.cos() * 9.0, th.sin() * 9.0, ang * 1.6 + who.seed))
            + 0.6 * noise(v3(th.cos() * 22.0, th.sin() * 22.0, ang * 2.5));
        let mut iris = who.iris * (0.95 + 0.55 * fib);
        iris = iris.lerp(iris * 1.7 + v3(0.02, 0.012, 0.0), bell(ang - 0.52, 0.16));
        iris = iris * (1.0 - 0.80 * smooth(0.78, 1.0, ang));
        iris = iris * smooth(0.34, 0.42, ang);
        let ex = p.x.abs() - c.x.abs();
        let vein = smooth(0.25, 0.6, noise(v3(p.x * 3.0, p.y * 9.0, who.seed)))
            * smooth(0.5, 1.2, ex.abs());
        let mut white = v3(0.50, 0.455, 0.425);
        white = white.lerp(
            v3(0.50, 0.28, 0.25),
            0.30 * smooth(0.6, 1.3, ex.abs()) + 0.22 * vein,
        );
        let a = iris.lerp(white, smooth(0.93, 1.07, ang));
        let (e, _) = self.light(p, n, n, v, 0.25, &[], r);
        let (up, lo) = who.lids(ex);
        let lid = smooth(-0.02, 0.42, up - p.y) * mix(0.55, 1.0, smooth(-0.05, 0.22, p.y - lo));
        let mut col = a * e * mix(0.22, 0.95, lid);
        // cornea: sharp studio reflections
        let bulge = smooth(1.25, 0.2, ang);
        let cn = (n + (n - gaze * n.dot(gaze)) * (0.55 * bulge)).unit();
        let refl = cn * (2.0 * cn.dot(v)) - v;
        let key = &self.lights[0];
        let side = key.dir.cross(self.up).unit();
        let top = side.cross(key.dir);
        let (bx, by) = (refl.dot(side), refl.dot(top));
        let boxed = smooth(0.20, 0.15, bx.abs()) * smooth(0.27, 0.22, by.abs());
        let hit = if refl.dot(key.dir) > 0.0 { boxed } else { 0.0 };
        let fres = 0.03 + 0.5 * (1.0 - cn.dot(v).max(0.0)).powi(5);
        let shade = smooth(0.0, 0.10, up - p.y);
        col = col + key.color * (hit * 0.30 * shade);
        col + v3(0.5, 0.55, 0.62) * (fres * shade * (0.4 + 0.6 * smooth(-0.2, 0.8, refl.y)))
    }

    fn cloth(&self, p: V3, v: V3, m: Mat, r: &mut Rng) -> V3 {
        let who = self.who;
        let mut n = Person::grad(|q| who.map(q).0, p, 0.06);
        let weave = noise(p * v3(15.0, 15.0, 15.0));
        let thread = (p.x * 26.0 + p.y * 26.0).sin() * 0.5;
        let w = v3(noise(p * 13.0), noise(p * 13.0 + v3(9., 9., 9.)), 0.0);
        n = (n + w * 0.07).unit();
        let (a, lobes): (V3, Vec<(f32, f32, f32)>) = match m {
            Mat::Shirt if who.outfit == "turtleneck" => (
                v3(0.030, 0.032, 0.036) * (1.0 + 0.2 * weave),
                vec![(0.8, 0.03, 0.5)],
            ),
            Mat::Shirt if who.female => (
                v3(0.60, 0.57, 0.53) * (1.0 + 0.03 * weave),
                vec![(0.55, 0.03, 0.4)],
            ),
            Mat::Shirt => (
                v3(0.66, 0.68, 0.71) * (1.0 + 0.03 * weave),
                vec![(0.7, 0.03, 0.4)],
            ),
            Mat::Tie => {
                let s = ((p.x.abs() * 0.0 + p.x) * 0.8 + p.y).rem_euclid(1.9);
                let stripe = smooth(0.0, 0.08, s) * smooth(0.42, 0.34, s);
                let c = if who.outfit == "suit" {
                    who.tie * 0.62
                } else {
                    who.cloth * 1.9
                };
                (
                    c.lerp(c * 2.0 + v3(0.02, 0.02, 0.02), stripe * 0.5) * (1.0 + 0.10 * thread),
                    vec![(0.42, 0.045, 0.9)],
                )
            }
            _ => {
                let c = who.cloth * if m == Mat::Lapel { 0.98 } else { 0.92 };
                (
                    c * (0.92 + 0.16 * weave + 0.07 * thread),
                    vec![(0.75, 0.035, 0.6)],
                )
            }
        };
        let (e, s) = self.light(p, n, n, v, 0.12, &lobes, r);
        let fuzz = (1.0 - n.dot(v).max(0.0)).powi(4) * 0.10;
        a * e + s + e * fuzz * (a + v3(0.03, 0.03, 0.03))
    }

    fn shade(&self, p: V3, v: V3, m: Mat, r: &mut Rng) -> Px {
        let who = self.who;
        let color = match m {
            Mat::Skin => return self.skin(p, v, r),
            Mat::Caruncle => {
                let n = Person::grad(|q| who.map(q).0, p, 0.04);
                let (e, s) = self.light(p, n, n, v, 0.3, &[(0.25, 0.04, 0.8)], r);
                who.skin * v3(0.95, 0.52, 0.50) * e * 0.8 + s
            }
            Mat::Eye => self.eyeball(p, v, r),
            Mat::Pearl => {
                let n = Person::grad(|q| who.map(q).0, p, 0.03);
                let (e, s) = self.light(p, n, n, v, 0.3, &[(0.18, 0.06, 1.0)], r);
                v3(0.68, 0.63, 0.57) * e + s
            }
            Mat::Frame => {
                let n = Person::grad(|q| who.map(q).0, p, 0.03);
                let (e, s) = self.light(p, n, n, v, 0.0, &[(0.28, 0.06, 1.2)], r);
                let c = if who.glasses == "round" {
                    v3(0.16, 0.12, 0.07)
                } else {
                    v3(0.016, 0.014, 0.014)
                };
                c * e + s
            }
            _ => self.cloth(p, v, m, r),
        };
        Px {
            base: color,
            albedo: V3::default(),
            spec: V3::default(),
            depth: 0.0,
            skin: false,
        }
    }
}

fn backdrop(who: &Person, u: f32, w: f32) -> V3 {
    let d = ((u + 0.18) * 1.0).hypot((w - 0.10) * 0.9);
    let glow = 0.27 + 0.95 * bell(d, 0.40);
    let cloud = 1.0 + 0.10 * fbm(v3(u * 2.2, w * 2.2, who.seed), 3);
    who.back * (glow * cloud)
}

/// Subsurface scattering: skin light bleeds sideways, red the furthest.
fn scatter(px: &[Px], w: usize, per_cm: f32) -> Vec<V3> {
    let sigma = v3(0.24, 0.105, 0.065) * per_cm;
    let reach = (sigma.x * 2.4).ceil() as isize;
    let table: Vec<V3> = (0..=reach)
        .map(|i| {
            let g = |s: f32| {
                (-(i as f32).powi(2) / (2.0 * s * s)).exp() + 0.02 * (-(i as f32) / (2.2 * s)).exp()
            };
            v3(g(sigma.x), g(sigma.y), g(sigma.z))
        })
        .collect();
    let pass = |src: &[V3], step: isize, horizontal: bool| -> Vec<V3> {
        par(w * w, |i| {
            if !px[i].skin {
                return src[i];
            }
            let (mut sum, mut tot) = (V3::default(), V3::default());
            let (x, y) = ((i % w) as isize, (i / w) as isize);
            for k in -reach..=reach {
                let c = if horizontal { x + k } else { y + k };
                if c < 0 || c >= w as isize {
                    continue;
                }
                let j = (i as isize + k * step) as usize;
                if !px[j].skin {
                    continue;
                }
                let dz = (px[j].depth - px[i].depth) / 0.35;
                let g = table[k.unsigned_abs()] * (-dz * dz).exp();
                sum = sum + src[j] * g;
                tot = tot + g;
            }
            sum / tot
        })
    };
    let src: Vec<V3> = px.iter().map(|p| p.base).collect();
    pass(&pass(&src, 1, true), w as isize, false)
}

fn draw_hair(img: &mut [V3], px: &[Px], w: usize, stage: &Stage, strands: &[Strand], per_cm: f32) {
    struct Seg {
        a: (f32, f32),
        b: (f32, f32),
        z: f32,
        c0: V3,
        c1: V3,
        alpha: f32,
    }
    let project = |p: V3| stage.project(p, w, per_cm);
    let shade = |s: &Strand, k: usize, r: &mut Rng| -> V3 {
        let p = s.pts[k];
        let t = (s.pts[(k + 1).min(s.pts.len() - 1)] - s.pts[k.saturating_sub(1)]).unit();
        let v = (stage.eye - p).unit();
        let tip = k as f32 / s.pts.len() as f32;
        let albedo = s.color * (0.75 + 0.45 * tip);
        let lum = albedo.dot(v3(0.33, 0.34, 0.33));
        let mut c = V3::default();
        for l in &stage.lights {
            let sh = if s.dense {
                stage.grid.through(p, l.dir, r.f(), 0.12)
            } else {
                0.8
            };
            let tl = t.dot(l.dir);
            let tv = t.dot(v);
            let diff = (1.0 - tl * tl).max(0.0).sqrt();
            // primary (white) and secondary (tinted) highlights, shifted along the strand
            let lobe = |shift: f32, width: f32| {
                let a = tl.asin() + tv.asin() - shift;
                (-(a * a) / (2.0 * width * width)).exp()
            };
            let r1 = lobe(-0.11, 0.13) * if s.dense { 0.034 } else { 0.008 };
            let r2 = lobe(0.16, 0.24) * 0.55;
            let back = lobe(0.05, 0.22) * sat(-l.dir.dot(v)) * 1.4;
            c = c + l.color * sh * (albedo * (0.55 * diff) + v3(r1, r1, r1) + albedo * (r2 + back));
        }
        let open = if s.dense {
            stage
                .grid
                .through(p, (v + stage.up * 0.7).unit(), r.f(), 0.12)
        } else {
            0.8
        };
        c + albedo * v3(0.36, 0.38, 0.42) * (0.10 + 0.90 * open)
            + v3(0.0022, 0.0021, 0.0021) * open * (1.0 - lum)
    };
    let nested = par(strands.len(), |i| {
        let s = &strands[i];
        let mut r = Rng(i as u64 * 31 + 5);
        let n = s.pts.len();
        let cols: Vec<V3> = (0..n).map(|k| shade(s, k, &mut r)).collect();
        (0..n - 1)
            .map(|k| {
                let (a, b) = (project(s.pts[k]), project(s.pts[k + 1]));
                let taper = 1.0 - 0.6 * ((k as f32 + 0.5) / (n as f32 - 1.0)).powi(2);
                Seg {
                    a: (a.0, a.1),
                    b: (b.0, b.1),
                    z: (a.2 + b.2) * 0.5,
                    c0: cols[k],
                    c1: cols[k + 1],
                    alpha: s.width * per_cm * taper * 1.5,
                }
            })
            .collect::<Vec<_>>()
    });
    let mut segs: Vec<Seg> = nested.into_iter().flatten().collect();
    segs.sort_unstable_by(|a, b| b.z.total_cmp(&a.z));
    for s in &segs {
        let (dx, dy) = (s.b.0 - s.a.0, s.b.1 - s.a.1);
        let steep = dy.abs() > dx.abs();
        let n = dx.abs().max(dy.abs()).max(1e-3);
        let count = n.ceil() as i32;
        // short segments still contribute their own length
        let gain = n / count as f32;
        for k in 0..count {
            let t = (k as f32 + 0.5) / count as f32;
            let (x, y) = (s.a.0 + dx * t - 0.5, s.a.1 + dy * t - 0.5);
            let c = s.c0.lerp(s.c1, t);
            let (m, f) = if steep {
                (y.round(), x)
            } else {
                (x.round(), y)
            };
            let lo = f.floor();
            for (cell, cover) in [(lo, 1.0 - (f - lo)), (lo + 1.0, f - lo)] {
                let (ix, iy) = if steep { (cell, m) } else { (m, cell) };
                if ix < 0.0 || iy < 0.0 || ix >= w as f32 || iy >= w as f32 {
                    continue;
                }
                let i = iy as usize * w + ix as usize;
                if s.z > px[i].depth + 0.06 {
                    continue;
                }
                img[i] = img[i].lerp(c, sat(cover * s.alpha * gain));
            }
        }
    }
}

pub fn portrait(who: &Person, size: usize, ss: usize, oil: bool) -> Vec<u8> {
    let w = size * ss;
    let per_cm = w as f32 / FRAME;
    let strands = hair::grow(who);
    let yaw = who.yaw;
    let l = |x, y, z, r, g, b, size, shadow| Light {
        dir: v3(x, y, z).unit().yaw(yaw),
        color: v3(r, g, b),
        size,
        shadow,
    };
    let stage = Stage {
        who,
        grid: Grid::new(&strands),
        lights: vec![
            l(-0.70, 0.52, 0.62, 1.66, 1.52, 1.34, 0.15, true),
            l(0.75, 0.05, 0.75, 0.15, 0.18, 0.23, 0.30, false),
            l(0.80, 0.42, -0.62, 1.55, 1.62, 1.75, 0.12, true),
        ],
        eye: v3(0.0, CENTRE, DIST).yaw(yaw),
        up: v3(0.0, 1.0, 0.0),
    };
    let px: Vec<Px> = par(w * w, |i| {
        let mut r = Rng(i as u64 * 7 + 3);
        let (sx, sy) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
        let (u, h) = (
            (sx - w as f32 * 0.5) / per_cm,
            CENTRE - (sy - w as f32 * 0.5) / per_cm,
        );
        let (rs, rc) = who.roll.sin_cos();
        let (tx, ty) = (u * rc + (h - CENTRE) * rs, (h - CENTRE) * rc - u * rs);
        let dir = v3(tx, ty, -DIST).yaw(yaw).unit();
        let mut t = DIST - 14.0;
        for _ in 0..140 {
            let p = stage.eye + dir * t;
            let (d, m) = who.map(p);
            if d < 0.006 {
                let mut out = stage.shade(p, -dir, m, &mut r);
                out.depth = DIST - p.yaw(-yaw).z;
                return out;
            }
            t += d * 0.80;
            if t > DIST + 24.0 {
                break;
            }
        }
        let base = backdrop(who, u / FRAME, (h - CENTRE) / FRAME);
        Px {
            base,
            albedo: V3::default(),
            spec: V3::default(),
            depth: 1e9,
            skin: false,
        }
    });
    let soft = scatter(&px, w, per_cm);
    let mut img: Vec<V3> = px
        .iter()
        .zip(&soft)
        .map(|(p, e)| {
            if p.skin {
                p.albedo * *e + p.spec
            } else {
                p.base
            }
        })
        .collect();
    draw_hair(&mut img, &px, w, &stage, &strands, per_cm);

    let mut shown: Vec<V3> = par(w * w, |i| {
        let c = img[i];
        // tame fireflies, darken the corners, then the film curve
        let c = c * (1.0 / (1.0 + 0.25 * c.x.max(c.y).max(c.z)));
        let (u, v) = (
            (i % w) as f32 / w as f32 - 0.5,
            (i / w) as f32 / w as f32 - 0.5,
        );
        let c = c * (0.92 * (1.0 - 0.55 * (u * u + v * v)));
        let film = |k: f32| {
            let k = k.max(0.0);
            sat((k * (2.51 * k + 0.03)) / (k * (2.43 * k + 0.59) + 0.14)).powf(1.0 / 2.2)
        };
        v3(film(c.x), film(c.y), film(c.z))
    });
    if oil {
        let spot = |p: V3| stage.project(p, w, per_cm);
        let e = who.eye();
        let mouth = who.mouth_y(0.0);
        // x, y, radius in cm of what must stay readable
        let marks: Vec<((f32, f32, f32), f32)> = vec![
            (spot(v3(e.x, 0.4, 1.0)), 2.1),
            (spot(v3(-e.x, 0.4, 1.0)), 2.1),
            (spot(v3(0.0, -3.9, 3.8)), 1.9),
            (spot(v3(-1.3, mouth, 2.8)), 1.8),
            (spot(v3(1.3, mouth, 2.8)), 1.8),
        ];
        let focus = par(w * w, |i| {
            let (x, y) = ((i % w) as f32, (i / w) as f32);
            let near = marks
                .iter()
                .map(|(m, r)| bell((x - m.0).hypot(y - m.1) / per_cm, *r));
            let base = if px[i].skin && px[i].depth < DIST + 8.0 {
                0.30
            } else {
                0.0
            };
            near.fold(base, f32::max)
        });
        shown = paint::oil(
            &Canvas {
                w,
                px: shown,
                focus,
            },
            who.seed as u64,
        );
    }

    let mut out = Vec::with_capacity(size * size * 3);
    let mut r = Rng(99);
    for y in 0..size {
        for x in 0..size {
            let mut c = V3::default();
            for j in 0..ss {
                for i in 0..ss {
                    c = c + shown[(y * ss + j) * w + x * ss + i];
                }
            }
            c = c * (1.0 / (ss * ss) as f32);
            let grain = if oil {
                0.0
            } else {
                0.012 * (r.f() + r.f() - 1.0)
            };
            out.extend(
                [c.x, c.y, c.z].map(|k| ((k + grain) * 255.0 + 0.5).clamp(0.0, 255.0) as u8),
            );
        }
    }
    out
}
