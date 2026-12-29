//! Vectors, distance primitives and noise.
use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul for V3 {
    type Output = V3;
    fn mul(self, o: V3) -> V3 {
        v3(self.x * o.x, self.y * o.y, self.z * o.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, k: f32) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}
impl Div for V3 {
    type Output = V3;
    fn div(self, o: V3) -> V3 {
        v3(self.x / o.x, self.y / o.y, self.z / o.z)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        self * -1.0
    }
}
impl V3 {
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> V3 {
        self * (1.0 / self.len().max(1e-9))
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn lerp(self, o: V3, t: f32) -> V3 {
        self * (1.0 - t) + o * t
    }
    /// Rotate around the vertical axis.
    pub fn yaw(self, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        v3(c * self.x + s * self.z, self.y, c * self.z - s * self.x)
    }
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn sat(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = sat((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
pub fn bell(d: f32, s: f32) -> f32 {
    (-(d / s) * (d / s)).exp()
}
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    -smin(-a, -b, k)
}

pub fn ellipsoid(p: V3, c: V3, r: V3) -> f32 {
    let q = p - c;
    let k0 = (q / r).len();
    let k1 = (q / (r * r)).len();
    k0 * (k0 - 1.0) / k1.max(1e-6)
}
/// Capsule whose radius goes from `ra` to `rb`.
pub fn cone(p: V3, a: V3, b: V3, ra: f32, rb: f32) -> f32 {
    let ab = b - a;
    let t = sat((p - a).dot(ab) / ab.dot(ab));
    (p - a - ab * t).len() - mix(ra, rb, t)
}
/// Distance from (x, y) to a polyline.
pub fn polyline(x: f32, y: f32, pts: &[(f32, f32)]) -> f32 {
    let mut best = f32::MAX;
    for s in pts.windows(2) {
        let (ax, ay, bx, by) = (s[0].0, s[0].1, s[1].0, s[1].1);
        let (dx, dy) = (bx - ax, by - ay);
        let t = sat(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy));
        best = best.min((x - ax - dx * t).hypot(y - ay - dy * t));
    }
    best
}
/// Signed distance to a closed polygon.
pub fn polygon(x: f32, y: f32, pts: &[(f32, f32)]) -> f32 {
    let mut best = f32::MAX;
    let mut inside = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let ((ax, ay), (bx, by)) = (pts[j], pts[i]);
        let (dx, dy) = (bx - ax, by - ay);
        let t = sat(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy));
        best = best.min((x - ax - dx * t).hypot(y - ay - dy * t));
        if (ay > y) != (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax {
            inside = !inside;
        }
        j = i;
    }
    if inside {
        -best
    } else {
        best
    }
}

fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(0x8da6_b343)
        .wrapping_add((y as u32).wrapping_mul(0xd816_3841))
        .wrapping_add((z as u32).wrapping_mul(0xcb1a_b31f));
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0x00ff_ffff) as f32 / 16_777_215.0
}
/// Smooth value noise in -1..1.
pub fn noise(p: V3) -> f32 {
    let (fx, fy, fz) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v, w) = (s(p.x - fx), s(p.y - fy), s(p.z - fz));
    let l = |dy, dz| {
        mix(
            hash(ix, iy + dy, iz + dz),
            hash(ix + 1, iy + dy, iz + dz),
            u,
        )
    };
    mix(mix(l(0, 0), l(1, 0), v), mix(l(0, 1), l(1, 1), v), w) * 2.0 - 1.0
}
pub fn fbm(p: V3, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut q) = (0.0, 0.5, p);
    for _ in 0..octaves {
        sum += amp * noise(q);
        q = q * 2.03 + v3(17.1, 9.2, 5.7);
        amp *= 0.5;
    }
    sum
}

#[derive(Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / 16_777_216.0
    }
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    pub fn dir(&mut self) -> V3 {
        loop {
            let v = v3(self.s(), self.s(), self.s());
            let l = v.len();
            if l > 0.05 && l < 1.0 {
                return v * (1.0 / l);
            }
        }
    }
}
