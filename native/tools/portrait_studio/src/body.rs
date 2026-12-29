//! The subject as signed distance fields, in centimetres.
//! Origin between the eyes, x to the subject's left, y up, z towards camera.
use crate::math::*;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mat {
    Skin,
    Eye,
    Caruncle,
    Shirt,
    Jacket,
    Lapel,
    Tie,
    Pearl,
    Frame,
}

pub struct Person {
    pub seed: f32,
    pub female: bool,
    pub age: f32,
    pub skull: f32,
    pub jaw: f32,
    pub chin: f32,
    pub long: f32,
    pub nose: f32,
    pub nose_long: f32,
    pub hump: f32,
    pub lip: f32,
    pub fold: bool,
    pub eye_open: f32,
    pub tilt: f32,
    pub brow: f32,
    pub full: f32,
    pub smile: f32,
    pub yaw: f32,
    pub roll: f32,
    pub eye_gap: f32,
    pub brow_y: f32,
    pub mouth: f32,
    pub cheek: f32,
    pub gaze: f32,
    pub style: String,
    pub beard: String,
    pub outfit: String,
    pub glasses: String,
    pub skin: V3,
    pub hair: V3,
    pub cloth: V3,
    pub tie: V3,
    pub iris: V3,
    pub back: V3,
}

pub fn linear(hex: &str) -> V3 {
    let h = hex.trim_start_matches('#');
    let c = |i: usize| {
        let v = u8::from_str_radix(&h[i..i + 2], 16).expect("hex colour") as f32 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    v3(c(0), c(2), c(4))
}

impl Person {
    pub fn parse(a: &HashMap<String, String>) -> Person {
        let s = |k: &str, d: &str| a.get(k).cloned().unwrap_or_else(|| d.to_string());
        let n = |k: &str, d: f32| a.get(k).map_or(d, |v| v.parse().expect("number"));
        let female = s("sex", "m") == "f";
        Person {
            seed: n("seed", 1.0),
            female,
            age: sat((n("age", 50.0) - 35.0) / 32.0),
            skull: n("skull", 1.0),
            jaw: n("jaw", 1.0),
            chin: n("chin", 1.0),
            long: n("long", 0.0),
            nose: n("nose", 1.0),
            nose_long: n("nose_long", 0.0),
            hump: n("hump", 0.0),
            lip: n("lip", 1.0),
            fold: s("lid", "") == "fold",
            eye_open: n("eye_open", 1.0),
            tilt: n("tilt", 0.05),
            brow: n("brow", 1.0),
            full: n("full", 0.0),
            smile: n("smile", 0.3),
            yaw: n("yaw", 0.0),
            roll: n("roll", 0.0),
            eye_gap: n("eye_gap", 0.0),
            brow_y: n("brow_y", 0.0),
            mouth: n("mouth", 1.0),
            cheek: n("cheek", 1.0),
            gaze: n("gaze", 0.0),
            style: s("style", "crew"),
            beard: s("beard", ""),
            outfit: s("outfit", "suit"),
            glasses: s("glasses", ""),
            skin: linear(&s("skin", "#d3a283")),
            hair: linear(&s("hair", "#33251f")),
            cloth: linear(&s("cloth", "#22304a")),
            tie: linear(&s("tie", "#6484a0")),
            iris: linear(&s("iris", "#5a3d28")),
            back: linear(&s("back", "#2f3b45")),
        }
    }

    pub fn eye(&self) -> V3 {
        v3(3.15 + self.eye_gap, 0.0, -0.05)
    }
    /// Eyelid opening: (upper, lower) heights at lateral offset `x`.
    pub fn lids(&self, x: f32) -> (f32, f32) {
        let t = sat(1.0 - (x / 1.52) * (x / 1.52));
        let inner = (x + 0.25) / 1.52;
        let up = 0.66 * self.eye_open * t.powf(0.70) * (1.0 - 0.10 * inner);
        let lo = -0.47 * t.powf(0.75) * (1.0 + 0.16 * inner);
        let base = self.tilt * x;
        (base + up, base + lo)
    }
    pub fn mouth_y(&self, x: f32) -> f32 {
        let c = 0.07 * bell(x, 0.35) - 0.07 * bell(x.abs() - 0.75, 0.55);
        -7.0 - self.long * 0.65 + c + self.smile * 0.030 * x * x
    }
    fn mouth_w(&self) -> f32 {
        if self.female {
            2.7 * self.mouth
        } else {
            3.0 * self.mouth
        }
    }
    /// 0..1 coverage of the red of the lips.
    pub fn lip_mask(&self, p: V3) -> f32 {
        let x = p.x.abs();
        let w = self.mouth_w();
        let y = p.y - self.mouth_y(x);
        let t = sat(1.0 - (x / w).powi(2));
        let bow = 1.0 - 0.28 * bell(x, 0.28) + 0.10 * bell(x - 0.65, 0.4);
        let up = 0.74 * self.lip * t.powf(0.95) * bow;
        let lo = -0.98 * self.lip * t.powf(0.95);
        if p.z < 0.0 {
            return 0.0;
        }
        smooth(0.09, -0.07, y - up) * smooth(0.12, -0.10, lo - y)
    }

    fn wrinkles(&self, x: f32, y: f32, z: f32) -> f32 {
        // Positive = groove. Front-projected, so it fades out on the sides.
        let a = self.age;
        let front = smooth(-3.5, -0.5, z);
        if front <= 0.0 {
            return 0.0;
        }
        let ml = self.long * 0.65;
        let mut g = 0.0;
        // nasolabial fold with the cheek bulging just outside it
        let nl = [
            (1.95, -3.9),
            (2.35, -5.0 - ml * 0.5),
            (3.0, -6.3 - ml),
            (3.55, -7.2 - ml),
        ];
        let d = polyline(x, y, &nl);
        g += (0.03 + 0.16 * a) * bell(d, 0.32);
        g -= (0.03 + 0.12 * a) * bell(polyline(x - 0.75, y, &nl), 0.7);
        // marionette line
        let d = polyline(x, y, &[(3.2, -7.6 - ml), (3.3, -8.9 - ml)]);
        g += 0.07 * a * bell(d, 0.28);
        // tear trough and bag
        let d = polyline(
            x,
            y,
            &[(1.75, -0.85), (2.4, -1.45), (3.5, -1.65), (4.5, -1.2)],
        );
        g += (0.03 + 0.11 * a) * bell(d, 0.24);
        g -= (0.02 + 0.10 * a)
            * bell(
                polyline(x, y - 0.5, &[(2.2, -1.4), (3.4, -1.6), (4.3, -1.2)]),
                0.32,
            );
        // crow's feet
        for k in 0..3 {
            let k = k as f32 - 1.0;
            let d = polyline(x, y, &[(4.95, 0.05 + k * 0.28), (6.1, 0.15 + k * 0.75)]);
            g += 0.05 * a * bell(d, 0.10);
        }
        // forehead and glabella
        if y > 1.6 {
            let w = 0.16 * noise(v3(x * 0.55, self.seed, 1.0));
            for k in 0..4 {
                let yy = 3.5 + k as f32 * 0.95 + w + 0.10 * (x * 0.9 + k as f32).sin();
                let edge = smooth(4.9, 2.6, x + k as f32 * 0.25);
                g += 0.055 * a * bell(y - yy, 0.12) * edge;
            }
            g += (0.02 + 0.09 * a) * bell(x - 0.62, 0.13) * bell(y - 2.0, 0.65);
        }
        g * front
    }

    /// Bare head, neck and shoulders.
    pub fn skin_sdf(&self, q: V3) -> f32 {
        let far = ellipsoid(q, v3(0.0, -0.5, -6.0), v3(10.5, 14.5, 13.0));
        let body = self.torso(q);
        if far > 2.5 && body > 2.5 {
            return far.min(body) - 0.5;
        }
        // Low-frequency warp: nobody is symmetric.
        let w = q * 0.16 + v3(self.seed * 3.1, self.seed * 1.7, 0.0);
        let mut p = q;
        // The lids must still wrap the eyeballs, so the warp fades there.
        let near = bell((v3(q.x.abs(), q.y, q.z) - self.eye()).len(), 2.6);
        p.x += 0.22 * noise(w) * (1.0 - near);
        p.y += 0.20 * noise(w + v3(31.0, 0.0, 0.0)) * (1.0 - near);
        p.x = p.x.abs();
        let (x, y, z) = (p.x, p.y, p.z);
        let lo = self.long;
        let sk = self.skull;
        let f = if self.female { 1.0 } else { 0.0 };
        let el = |c: V3, r: V3| ellipsoid(p, c, r);

        let mut d = el(v3(0.0, 3.4, -7.0), v3(7.55 * sk, 8.3, 9.5));
        d = smin(d, el(v3(0.0, 4.2, -2.6), v3(5.9 * sk, 5.0, 4.95)), 2.5);
        d = smin(
            d,
            el(
                v3(0.0, -3.4 - lo * 0.4, -3.8),
                v3(5.75 * mix(sk, self.jaw, 0.5), 8.1 + lo * 0.5, 5.9),
            ),
            2.5,
        );
        let jy = -7.4 - lo * 0.6;
        d = smin(
            d,
            cone(
                p,
                v3(4.35 * self.jaw, jy, -5.4),
                v3(1.0 * self.chin, -10.3 - lo, 0.6),
                1.55 - 0.35 * f,
                1.40 - 0.15 * f,
            ),
            1.9,
        );
        d = smin(
            d,
            el(
                v3(0.0, -10.2 - lo, 1.15),
                v3(2.0 * self.chin, 1.35, 1.50 - 0.15 * f),
            ),
            2.0,
        );
        d = smin(
            d,
            el(
                v3(4.5 * sk, -2.3, -0.7),
                v3(1.55 * self.cheek, 1.15, 1.85 * self.cheek),
            ),
            2.6,
        );
        d = smin(
            d,
            el(
                v3(2.9, -5.4 - lo * 0.4, -0.8),
                v3(2.2 + self.full, 3.0, 2.25 + 0.6 * self.full),
            ),
            2.4,
        );
        // side of the face, from the temple to the jaw
        d = smin(
            d,
            el(v3(3.9 * sk, -2.6 - lo * 0.3, -4.2), v3(2.35, 5.6, 3.4)),
            1.8,
        );
        // brow ridge
        d = smin(
            d,
            cone(
                p,
                v3(1.0, 1.75, 1.75),
                v3(4.8 * sk, 1.95, -0.45),
                0.88 - 0.26 * f,
                0.78 - 0.18 * f,
            ),
            1.2,
        );
        // muzzle
        d = smin(
            d,
            el(v3(0.0, -6.9 - lo * 0.65, 0.35), v3(3.2, 2.6, 2.55)),
            1.9,
        );
        // eye sockets
        d = smax(d, -el(v3(2.95, 0.15, 2.95), v3(2.0, 1.2, 1.95)), 1.3);
        // nose
        let nl = self.nose_long;
        let nw = self.nose;
        let tip = v3(0.0, -4.05 - nl, 3.35);
        let mut nose = cone(
            p,
            v3(0.0, 0.7, 1.45),
            v3(0.0, -3.3 - nl, 3.2),
            0.62,
            0.72 * nw.sqrt(),
        );
        nose = smin(
            nose,
            el(v3(0.0, -1.1, 1.95 + self.hump), v3(0.62, 1.4, 0.75)),
            0.7,
        );
        nose = smin(nose, el(tip, v3(0.92 * nw, 0.82, 0.98)), 0.55);
        nose = smin(
            nose,
            el(v3(1.06 * nw, -4.38 - nl, 2.30), v3(0.60, 0.62, 0.95)),
            0.55,
        );
        nose = smin(nose, el(v3(0.0, -4.75 - nl, 2.7), v3(0.36, 0.42, 1.0)), 0.4);
        nose = smax(
            nose,
            -el(v3(0.62 * nw, -5.02 - nl, 2.72), v3(0.34 * nw, 0.42, 0.62)),
            0.22,
        );
        d = smin(d, nose, 0.95);
        // eyelids: a shell over the eyeball, then the opening
        let e = self.eye();
        let ex = x - e.x;
        if z > -1.5 && y.abs() < 3.0 && ex.abs() < 3.0 {
            let lid = (p - e).len() - 1.40;
            d = smin(d, lid, 0.55);
            let (up, dn) = self.lids(ex);
            let crease = up.max(self.tilt * ex) + if self.fold { 0.30 } else { 0.40 };
            let span = smooth(1.75, 1.0, ex.abs());
            let depth = if self.fold { 0.05 } else { 0.13 };
            d += depth * bell(y - crease, 0.11) * span;
            // hooded skin above the crease, heavier with age
            d -= (0.05 + 0.10 * self.age) * bell(y - crease - 0.42, 0.34) * span;
            let open = (y - up).max(dn - y).max(ex.abs() - 1.52).max(0.74 - z);
            d = smax(d, -open, 0.09);
        }
        // mouth
        let ml = lo * 0.65;
        if z > -1.0 && y < -4.8 && y > -10.5 - ml {
            let my = self.mouth_y(x);
            let yy = y - my;
            let q = v3(x, yy, z);
            let l = self.lip;
            let w = self.mouth_w();
            d += 0.10 * bell(x, 0.28) * smooth(0.45, 0.8, yy) * smooth(2.0, 1.3, yy);
            let mut lips = ellipsoid(q, v3(0.70, 0.27 * l, 2.42), v3(1.55, 0.38 * l, 0.80));
            lips = smin(
                lips,
                ellipsoid(q, v3(1.5, 0.12, 2.12), v3(w - 1.25, 0.20 * l, 0.62)),
                0.45,
            );
            let mut low = ellipsoid(q, v3(0.6, -0.42 * l, 2.34), v3(1.50, 0.46 * l, 0.82));
            low = smin(
                low,
                ellipsoid(q, v3(1.35, -0.24, 2.1), v3(w - 1.2, 0.24 * l, 0.62)),
                0.45,
            );
            d = smin(d, lips.min(low) + 1.5 * (x - w).max(0.0), 0.32);
            let part =
                ellipsoid(q, v3(0.0, 0.0, 3.3), v3(w, 0.035, 1.35)) + 2.0 * (x - w * 0.92).max(0.0);
            d = smax(d, -part, 0.16);
            // corner of the mouth and the hollow under the lower lip
            d += 0.035 * bell((x - w).hypot(yy), 0.35);
            d += 0.13 * bell(x, 1.5) * bell(yy + 1.55, 0.42);
        }
        // ears
        if x > 5.0 && z < -4.0 {
            // local frame: u outwards, y up, v towards the face; tilted back and flared
            let c = v3(6.85 * sk, -1.35, -8.1);
            let r = p - c;
            let v = r.z + 0.22 * r.y;
            let u = r.x + 0.42 * v;
            let q = v3(u, r.y, v);
            let taper = 1.0 - 0.30 * smooth(0.3, -3.0, r.y);
            let (ry, rz) = (2.85, 1.65 * taper);
            let rim = ((q.y / ry).hypot(q.z / rz) - 1.0) * 1.9;
            let plate = smax((q.x - 0.45 + 0.10 * rim.min(0.0)).abs() - 0.13, rim, 0.2);
            let mut ear = plate;
            // helix, antihelix, tragus, lobe
            let helix = (rim + 0.18).hypot(q.x - 0.60) - 0.21;
            ear = smin(ear, if q.z > 0.9 && q.y < 1.0 { 1.0 } else { helix }, 0.12);
            let anti = (((q.y + 0.1) / 1.9).hypot((q.z - 0.15) / 0.95) - 1.0) * 1.2;
            ear = smin(
                ear,
                (if q.z < 0.35 { anti } else { 1.0 }).hypot(q.x - 0.62) - 0.17,
                0.2,
            );
            ear = smin(
                ear,
                ellipsoid(q, v3(0.55, -0.45, 1.15), v3(0.30, 0.42, 0.28)),
                0.2,
            );
            ear = smin(
                ear,
                ellipsoid(q, v3(0.50, -2.35, 0.35), v3(0.30, 0.62, 0.62)),
                0.35,
            );
            // the bowl behind, joining the head
            ear = smin(
                ear,
                ellipsoid(q, v3(-0.35, -0.3, 0.35), v3(0.85, 1.7, 0.85)),
                0.25,
            );
            ear = smax(
                ear,
                -ellipsoid(q, v3(0.75, -0.35, 0.40), v3(0.62, 0.95, 0.60)),
                0.15,
            );
            d = smin(d, ear, 0.45);
        }
        d += self.wrinkles(x, y, z);
        smin(d, body, 1.3)
    }

    /// Neck and shoulders, shared by skin and clothes.
    pub fn torso(&self, q: V3) -> f32 {
        let p = v3(q.x.abs(), q.y, q.z);
        let f = if self.female { 0.86 } else { 1.0 };
        let mut n = cone(
            p,
            v3(0.0, -6.0, -8.8),
            v3(0.0, -20.0, -9.6),
            4.4 * f,
            5.7 * f,
        );
        // sternomastoid, larynx
        n = smin(
            n,
            cone(p, v3(3.9 * f, -8.0, -8.0), v3(1.5, -17.4, -4.4), 0.7, 0.5),
            2.4,
        );
        if !self.female {
            n = smin(
                n,
                ellipsoid(p, v3(0.0, -13.8, -4.3), v3(0.8, 1.2, 0.9)),
                1.6,
            );
        }
        let w = 17.6 * f;
        let mut t = cone(
            p,
            v3(0.0, -16.2, -10.0),
            v3(w - 1.5, -23.6, -10.0),
            3.4,
            4.4,
        );
        t = smin(t, ellipsoid(p, v3(0.0, -31.8, -8.5), v3(w, 14.0, 9.0)), 5.0);
        t = smin(
            t,
            ellipsoid(p, v3(w - 0.5, -26.8, -10.0), v3(5.4, 6.5, 6.0)),
            3.0,
        );
        smin(n, t, 3.0)
    }

    /// Clothes layer: a sheet at `off` from the body, limited to `region`.
    fn sheet(body: f32, off: f32, thick: f32, region: f32) -> f32 {
        smax((body - off).abs() - thick, region, 0.18)
    }

    fn clothes(&self, q: V3) -> (f32, Mat) {
        let body = self.torso(q);
        if body > 4.0 {
            return (body - 2.2, Mat::Jacket);
        }
        let folds = 0.10 * noise(q * 0.32 + v3(self.seed, 0.0, 0.0)) + 0.05 * noise(q * 0.8);
        let b = body + folds;
        let (x, y) = (q.x.abs(), q.y);
        let front = -6.0 - q.z; // negative on the chest side
        let kind = self.outfit.as_str();
        let mut best = (f32::MAX, Mat::Shirt);
        let mut put = |d: f32, m: Mat| {
            if d < best.0 {
                best = (d, m);
            }
        };
        // height of the neckline all around the neck: higher at the back
        let nape = mix(-14.6, -12.2, smooth(-4.0, -11.0, q.z));
        match kind {
            "turtleneck" => {
                let rib = 0.05 * (q.x.atan2(q.z + 8.0) * 60.0).sin();
                put(Self::sheet(body + rib, 0.55, 0.45, y + 11.6), Mat::Shirt);
                put(
                    Self::sheet(b, 1.0, 0.35, (y + 14.8).max(9.0 - x - (y + 14.8) * 0.35)),
                    Mat::Jacket,
                );
            }
            "mandarin" => {
                put(Self::sheet(b, 0.8, 0.5, y + 14.8), Mat::Jacket);
                let gap = if q.z < -6.0 { -1.0 } else { 0.35 - x };
                put(
                    Self::sheet(
                        body,
                        0.75,
                        0.3,
                        (y - nape - 1.6).max(nape - 1.2 - y).max(gap),
                    ),
                    Mat::Lapel,
                );
                for k in 0..3 {
                    let c = v3(0.0, -16.6 - k as f32 * 2.9, 0.0);
                    let on = (q.x - c.x).hypot(q.y - c.y);
                    put(
                        smax((b - 1.4).abs() - 0.22, on - 0.55, 0.15).max(front),
                        Mat::Tie,
                    );
                }
            }
            "drape" => {
                put(Self::sheet(b, 0.25, 0.22, y + 17.8), Mat::Shirt);
                let s = q.x * 0.62 + (y + 18.0) * 0.78;
                let pleat = 0.22 * (s * 3.6 + noise(q * 0.3) * 1.2).sin();
                put(
                    Self::sheet(
                        body + pleat,
                        1.0,
                        0.4,
                        (-(q.x + 3.6) - (y + 18.0) * 0.85).max(y + 15.2),
                    ),
                    Mat::Jacket,
                );
                put(
                    Self::sheet(
                        body,
                        1.35,
                        0.3,
                        ((-(q.x + 3.6) - (y + 18.0) * 0.85).abs() - 0.5).max(y + 15.0),
                    ),
                    Mat::Tie,
                );
            }
            "blazer" | "pearls" => {
                // round-neck top under an open jacket
                let neck = y + 19.6 - 0.12 * x * x * 0.55;
                put(Self::sheet(b, 0.22, 0.2, neck.max(y + 16.0)), Mat::Shirt);
                self.jacket(q, b, x, y, front, &mut put);
            }
            _ => {
                // shirt, collar band and the two collar leaves
                let open = kind == "open";
                let v = if open {
                    2.6 - x + (y + 14.0) * 0.36
                } else {
                    -1.0
                };
                let v = if q.z > -6.0 { v } else { -1.0 };
                put(Self::sheet(b, 0.3, 0.25, (y + 14.2).max(v)), Mat::Shirt);
                let band = (y - nape - 1.2).max(nape - 1.5 - y).max(v);
                put(Self::sheet(body, 0.42, 0.22, band), Mat::Shirt);
                let leaf: [(f32, f32); 4] = if open {
                    [(2.9, -13.2), (5.4, -12.3), (7.2, -15.4), (4.6, -18.4)]
                } else {
                    [(0.55, -14.6), (5.1, -12.4), (6.0, -15.0), (3.1, -18.2)]
                };
                put(
                    Self::sheet(body, 0.98, 0.17, polygon(x, y, &leaf).max(front)),
                    Mat::Shirt,
                );
                if !open {
                    let knot = [(-0.05, -14.7), (1.5, -14.8), (0.95, -17.7), (-0.05, -17.9)];
                    let bulge = 0.55 * sat(1.0 - (x / 1.6).powi(2));
                    put(
                        Self::sheet(body - bulge, 0.9, 0.3, polygon(x, y, &knot).max(front)),
                        Mat::Tie,
                    );
                    let blade = [(-0.05, -17.6), (0.95, -17.7), (2.9, -34.0), (-0.05, -34.0)];
                    let bulge = 0.45 * sat(1.0 - (x / 2.4).powi(2));
                    put(
                        Self::sheet(body - bulge, 0.6, 0.25, polygon(x, y, &blade).max(front)),
                        Mat::Tie,
                    );
                }
                self.jacket(q, b, x, y, front, &mut put);
                if kind == "uniform" {
                    let board = (x - 12.8).abs() - 3.6;
                    let board = board.max((q.z + 9.5).abs() - 2.1);
                    put(Self::sheet(b, 1.75, 0.35, board.max(-24.0 - y)), Mat::Lapel);
                }
            }
        }
        best
    }

    fn jacket(&self, _q: V3, b: f32, x: f32, y: f32, front: f32, put: &mut impl FnMut(f32, Mat)) {
        let v = (5.7 + (y + 14.0) * 0.27).max(0.0) - x; // opening
        let v = if front < 0.0 { v } else { -1.0 };
        put(Self::sheet(b, 1.05, 0.42, (y + 13.9).max(v)), Mat::Jacket);
        let lapel = [
            (5.75, -13.6),
            (7.4, -14.4),
            (9.6, -18.9),
            (7.6, -19.7),
            (10.4, -20.9),
            (6.0, -34.0),
            (0.4, -34.0),
        ];
        // the lapel rolls: thickest along the fold
        let roll = 0.30 * sat(1.0 - (v.abs() / 2.2));
        put(
            Self::sheet(b - roll, 1.6, 0.20, polygon(x, y, &lapel).max(front)),
            Mat::Lapel,
        );
    }

    fn specs(&self, q: V3) -> f32 {
        let p = v3(q.x.abs(), q.y, q.z);
        if p.y.abs() > 5.0 || p.z < -11.0 || p.z > 6.0 {
            return p.y.abs().max(1.5);
        }
        let (x, y) = (p.x - 3.35, p.y + 0.35);
        let plane = p.z - (2.62 - 0.05 * p.x * p.x);
        let ring = if self.glasses == "round" {
            (x.hypot(y * 1.04) - 2.35).abs()
        } else {
            let (hx, hy, r) = (2.55, 1.72, 0.85);
            let (dx, dy) = (x.abs() - hx + r, y.abs() - hy + r);
            (dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r).abs()
        };
        let th = if self.glasses == "round" { 0.11 } else { 0.15 };
        let mut d = ring.hypot(plane) - th;
        d = d.min(cone(p, v3(0.0, 0.35, 3.0), v3(1.05, 0.05, 2.7), 0.13, 0.12));
        let out = if self.glasses == "round" { 5.7 } else { 5.95 };
        let side = 7.0 * self.skull;
        d = d.min(cone(p, v3(out, 0.35, 1.2), v3(side, 0.35, 0.2), 0.14, 0.13));
        d.min(cone(
            p,
            v3(side, 0.35, 0.2),
            v3(side, 0.6, -8.5),
            0.13,
            0.13,
        ))
    }

    fn pearls(&self, q: V3) -> f32 {
        let mut best = f32::MAX;
        for k in 0..31 {
            let a = (k as f32 - 15.0) / 15.0 * 2.0;
            let c = v3(7.3 * a.sin(), -17.9 + 2.9 * (1.0 - a.cos()), 0.0);
            let dx = (q.x - c.x).hypot(q.y - c.y);
            if dx < 1.0 {
                let s = self.torso(q) - 0.35;
                best = best.min(dx.hypot(s) - 0.40);
            }
        }
        if q.z < -9.0 {
            f32::MAX
        } else {
            best
        }
    }

    pub fn map(&self, q: V3) -> (f32, Mat) {
        let mut best = (self.skin_sdf(q), Mat::Skin);
        let e = self.eye();
        let p = v3(q.x.abs(), q.y, q.z);
        let ball = (p - e).len() - 1.27;
        if ball < best.0 {
            best = (ball, Mat::Eye);
        }
        if ball < 1.0 {
            let c = (p - v3(e.x - 1.25, -0.08 - self.tilt * 1.2, 0.66)).len() - 0.25;
            if c < best.0 {
                best = (c, Mat::Caruncle);
            }
        }
        if q.y < -9.0 {
            let c = self.clothes(q);
            if c.0 < best.0 {
                best = c;
            }
            if self.outfit == "pearls" {
                let d = self.pearls(q);
                if d < best.0 {
                    best = (d, Mat::Pearl);
                }
            }
        }
        if !self.glasses.is_empty() {
            let d = self.specs(q);
            if d < best.0 {
                best = (d, Mat::Frame);
            }
        }
        best
    }
    pub fn grad(f: impl Fn(V3) -> f32, p: V3, e: f32) -> V3 {
        let k = [
            v3(1., -1., -1.),
            v3(-1., -1., 1.),
            v3(-1., 1., -1.),
            v3(1., 1., 1.),
        ];
        k.iter()
            .fold(V3::default(), |s, d| s + *d * f(p + *d * e))
            .unit()
    }
}
