//! Strand hair: scalp, beard, brows and lashes, grown from the skin surface.
use crate::body::Person;
use crate::math::*;
use crate::par;

pub struct Strand {
    pub pts: Vec<V3>,
    pub color: V3,
    pub width: f32,
    /// Counts towards the density grid (lashes and brows do not).
    pub dense: bool,
}

struct Style {
    count: usize,
    top: f32,
    side: f32,
    lift: f32,
    gravity: f32,
    curl: f32,
    turns: f32,
    clump: f32,
    volume: f32,
}

fn style(name: &str) -> Style {
    let s = |count, top, side, lift, gravity, curl, turns, clump, volume| Style {
        count,
        top,
        side,
        lift,
        gravity,
        curl,
        turns,
        clump,
        volume,
    };
    match name {
        "bald" => s(9000, 0.10, 0.14, 1.0, 0.0, 0.0, 0.0, 0.0, 0.02),
        "buzz" => s(42000, 0.55, 0.35, 1.0, 0.0, 0.0, 0.0, 0.0, 0.05),
        "crew" => s(52000, 2.6, 0.9, 0.75, 0.0, 0.05, 0.5, 0.45, 0.5),
        "receding" => s(38000, 4.0, 1.3, 0.35, 0.08, 0.08, 0.6, 0.5, 0.5),
        "slick" => s(50000, 8.0, 2.6, 0.45, 0.05, 0.04, 0.5, 0.55, 0.9),
        "part" => s(50000, 7.0, 1.8, 0.55, 0.12, 0.07, 0.6, 0.55, 1.1),
        "wavy" => s(50000, 8.0, 3.4, 0.65, 0.10, 0.32, 1.6, 0.65, 1.5),
        "curly" => s(80000, 3.6, 2.0, 1.2, 0.0, 0.36, 2.6, 0.60, 2.0),
        "afro" => s(95000, 4.7, 3.8, 1.6, 0.0, 0.42, 5.0, 0.35, 0.3),
        "pixie" => s(52000, 7.0, 4.2, 0.5, 0.16, 0.08, 0.7, 0.55, 1.2),
        "bangs" => s(62000, 21.0, 17.0, 0.35, 0.42, 0.05, 0.6, 0.45, 1.2),
        "bob" => s(62000, 20.0, 15.0, 0.4, 0.42, 0.08, 0.7, 0.5, 1.5),
        "long" => s(66000, 29.0, 23.0, 0.4, 0.42, 0.16, 1.4, 0.5, 1.5),
        "curlylong" => s(62000, 29.0, 23.0, 0.7, 0.36, 0.65, 5.0, 0.75, 2.6),
        "ponytail" | "bun" => s(60000, 15.0, 13.0, 0.25, 0.0, 0.05, 0.5, 0.4, 0.9),
        other => panic!("unknown hair style {other}"),
    }
}

fn hairline(z: f32) -> f32 {
    const L: [(f32, f32); 13] = [
        (3.0, 6.7),
        (1.0, 6.5),
        (-1.5, 5.9),
        (-2.8, 4.6),
        (-3.8, 1.8),
        (-4.8, -1.2),
        (-6.0, -1.7),
        (-6.6, 1.3),
        (-9.9, 1.0),
        (-10.5, -3.5),
        (-12.0, -6.5),
        (-14.0, -8.0),
        (-40.0, -8.5),
    ];
    for w in L.windows(2) {
        if z >= w[1].0 {
            return mix(w[1].1, w[0].1, sat((z - w[1].0) / (w[0].0 - w[1].0)));
        }
    }
    -8.5
}

/// 0..1 density of scalp hair at a point of the skin.
pub fn scalp(p: V3, who: &Person) -> f32 {
    let x = p.x.abs();
    let mut line = hairline(p.z) + 0.35 * noise(p * 0.9 + v3(who.seed, 0.0, 0.0));
    let front = smooth(-5.5, -2.0, p.z);
    if who.female {
        line -= 0.35 * front;
        if p.z < -4.0 && p.z > -6.6 {
            line += 1.8;
        }
    } else {
        line += 0.5 * bell(x - 3.6, 1.2) * front;
    }
    match who.style.as_str() {
        "receding" => line += (0.9 + 2.6 * bell(x - 3.4, 1.7)) * smooth(-8.0, -2.0, p.z),
        // horseshoe: only the sides and the back keep a shadow
        "bald" => {
            return smooth(-0.5, 0.5, p.y - line) * smooth(5.0, 2.0, p.y) * smooth(-4.5, -6.5, p.z)
        }
        _ => {}
    }
    smooth(-0.25, 0.45, p.y - line)
}

/// 0..1 density of the beard and its length in cm.
pub fn beard(p: V3, who: &Person) -> (f32, f32) {
    if who.beard.is_empty() || p.z < -8.0 {
        return (0.0, 0.0);
    }
    let x = p.x.abs();
    let ml = who.long * 0.65;
    let my = -7.0 - ml;
    let n = 0.3 * noise(p * 1.1 + v3(who.seed, 4.0, 0.0));
    let nose = -5.25 - who.nose_long;
    let upper = smooth(nose + 0.05, nose - 0.35, p.y)
        * smooth(my - 0.4, my + 0.1, p.y)
        * smooth(3.3, 2.7, x + n * 0.6);
    let chin = smooth(my - 0.9, my - 1.7, p.y + n + 0.5 * bell(x, 0.5))
        * smooth(2.9, 2.2, x + n)
        * smooth(-13.0 - ml, -11.8 - ml, p.y);
    let bridge =
        bell(x - 2.95, 0.42) * smooth(nose, nose - 0.7, p.y) * smooth(-10.0 - ml, -9.0 - ml, p.y);
    // cheek line: from the sideburn to the corner of the mouth
    let cheek_y = mix(-5.9 - ml, -1.0, smooth(2.6, 7.2, x + sat(-p.z) * 0.35));
    let cheek = smooth(cheek_y + 0.5, cheek_y - 0.6, p.y + n)
        * smooth(2.4, 3.2, x)
        * smooth(-13.5 - ml, -12.0 - ml, p.y);
    let lips = 1.0 - who.lip_mask(p);
    let full = upper.max(chin).max(bridge).max(cheek);
    let (m, l) = match who.beard.as_str() {
        "full" => (full, 0.95),
        "stubble" => (full * 0.8, 0.13),
        "goatee" => (upper.max(chin).max(bridge), 0.75),
        "moustache" => (upper, 0.95),
        other => panic!("unknown beard {other}"),
    };
    (m * lips, l)
}

fn surface(who: &Person, from: V3, dir: V3, reach: f32) -> Option<V3> {
    let mut t = 0.0;
    for _ in 0..90 {
        let p = from + dir * t;
        let d = who.skin_sdf(p);
        if d < 0.01 {
            return Some(p);
        }
        t += d * 0.85;
        if t > reach {
            return None;
        }
    }
    None
}

fn comb(p: V3, name: &str, seed: f32) -> V3 {
    let top = smooth(2.5, 6.5, p.y);
    let side = if p.x < 0.0 { -1.0 } else { 1.0 };
    let part_x = if (seed as i32) % 2 == 0 { 2.6 } else { -2.6 };
    let from_part = ((p.x - part_x) * 1.6).clamp(-1.0, 1.0);
    if matches!(name, "curly" | "afro") {
        return (p - v3(0.0, 1.5, -7.0)).unit();
    }
    let down = v3(side * 0.12, -1.0, -0.45);
    let on_top = match name {
        "crew" | "buzz" | "bald" => v3(0.03 * p.x, 0.35, 0.75),
        "slick" | "receding" => v3(0.10 * side, 0.15, -1.0),
        "part" | "wavy" => v3(from_part, 0.10, -0.35),
        "pixie" => v3(from_part * 0.95, -0.1, 0.45),
        "bangs" => {
            if p.z > -3.5 {
                v3(p.x * 0.05, -0.15, 1.0)
            } else {
                v3(side, -0.2, -0.1)
            }
        }
        "ponytail" | "bun" => return (v3(0.0, 4.5, -18.5) - p).unit(),
        _ => v3(from_part, -0.05, -0.45),
    };
    down.lerp(on_top, top).unit()
}

pub fn grow(who: &Person) -> Vec<Strand> {
    let st = style(&who.style);
    let long = st.side > 10.0 && !matches!(who.style.as_str(), "ponytail" | "bun");
    let tied = matches!(who.style.as_str(), "ponytail" | "bun");
    let centre = v3(0.0, 2.6, -7.0);
    let base = (who.seed * 7919.0) as u64;
    let steps: usize = if st.top < 1.0 {
        3
    } else if long {
        34
    } else {
        16
    };

    let grow_one = |i: usize| -> Option<(V3, Vec<V3>)> {
        let mut r = Rng(base ^ (i as u64).wrapping_mul(0x9e37_79b9));
        let mut dir = r.dir();
        if dir.y < -0.75 {
            dir.y = -dir.y;
        }
        let root = surface(who, centre + dir * 19.0, -dir, 19.0)?;
        if root.y < -9.0 || r.f() > scalp(root, who) {
            return None;
        }
        let normal = Person::grad(|p| who.skin_sdf(p), root, 0.25);
        let top = smooth(2.0, 6.5, root.y);
        let mut len = mix(st.side, st.top, top) * (0.80 + 0.25 * r.f());
        let fringe = who.style == "bangs" && root.z > -3.5 && root.y > 4.0;
        if fringe {
            len = 5.7 + 0.5 * r.f();
        }
        if !long && root.y < 1.0 {
            len *= mix(0.45, 1.0, smooth(-6.0, 1.0, root.y));
        }
        let layer = 0.04 + st.volume * r.f().powf(0.7) * mix(0.35, 1.0, top);
        let ds = len / steps as f32;
        let mut dirn = (normal * st.lift + comb(root, &who.style, who.seed)).unit();
        let mut p = root;
        let mut pts = vec![root - normal * 0.05];
        let gravity = if tied { 0.0 } else { st.gravity };
        for k in 0..steps {
            let t = (k + 1) as f32 / steps as f32;
            let flow = noise(p * 0.22 + v3(who.seed, 0.0, 9.0));
            let flow2 = noise(p * 0.22 + v3(who.seed, 50.0, 9.0));
            let mut want = comb(p, &who.style, who.seed);
            if long && p.y < 5.5 {
                want = v3(0.05 * p.x.signum(), -1.0, -0.05);
            }
            // follow the skull instead of flying off where it curves away
            if k > 0 && st.lift < 0.8 && p.y > -7.0 {
                let g = Person::grad(|q| who.skin_sdf(q), p, 0.3);
                want = want - g * (want.dot(g).max(0.0) * 0.95);
                dirn = (dirn - g * (dirn.dot(g).max(0.0) * 0.45)).unit();
            }
            dirn = (dirn * 0.62
                + want * if st.curl > 0.3 && !long { 0.16 } else { 0.30 }
                + v3(0.0, -gravity, 0.0)
                + v3(flow, flow2 * 0.5, flow - flow2) * 0.10)
                .unit();
            p = p + dirn * ds;
            // stay above the skin, thicker away from the root
            let gap = layer * smooth(0.0, 0.25, t * len / 3.0);
            let s = who.skin_sdf(p);
            if s < gap {
                let g = Person::grad(|q| who.skin_sdf(q), p, 0.2);
                p = p + g * (gap - s);
                dirn = (dirn - g * dirn.dot(g).min(0.0)).unit();
            } else if s > gap * 1.15 && s < 6.0 && st.lift < 0.8 && !(long && p.y < -6.0) {
                // hair lies down: draw it back to its layer
                let g = Person::grad(|q| who.skin_sdf(q), p, 0.3);
                p = p - g * ((s - gap * 1.15) * 0.55);
                dirn = (dirn - g * (dirn.dot(g).max(0.0) * 0.6)).unit();
            }
            if long {
                if p.y < -12.5 {
                    let s = who.torso(p) - 2.0;
                    if s < gap * 0.5 {
                        let g = Person::grad(|q| who.torso(q), p, 0.3);
                        p = p + g * (gap * 0.5 - s);
                    }
                }
                // keep the face open
                if !fringe && p.y < 5.8 && p.z > -10.5 {
                    let clear = 6.5 - 0.5 * smooth(-2.0, -8.0, p.y) + layer * 0.5;
                    let clear = clear * smooth(6.2, 3.4, p.y);
                    let sx = if p.x < 0.0 { -1.0 } else { 1.0 };
                    let neck = p.y < -7.0;
                    if neck && p.x.abs() < 5.9 && p.z > -10.5 {
                        p.x = sx * mix(p.x.abs(), 6.0, 0.6);
                    }
                    if p.z > -4.5 && p.x.abs() < clear {
                        p.x = sx * mix(p.x.abs(), clear, 0.55);
                        p.z = p.z.min(1.0);
                    }
                }
            }
            pts.push(p);
        }
        if long {
            // iron out the kinks left by the collisions
            for _ in 0..3 {
                for k in 2..pts.len() - 1 {
                    pts[k] = (pts[k - 1] + pts[k] * 2.0 + pts[k + 1]) * 0.25;
                }
            }
        }
        if st.curl > 0.0 {
            // coherent phase inside a lock, so curls read as curls
            let cell = root * 1.1;
            let phase = 9.0 * noise(cell + v3(3.0, 0.0, 0.0)) + 0.5 * r.s();
            let amp = st.curl * (0.7 + 0.5 * noise(cell * 0.7));
            for (k, q) in pts.iter_mut().enumerate().skip(1) {
                let t = k as f32 / steps as f32;
                let a = phase + t * st.turns * std::f32::consts::TAU;
                let grow = smooth(0.0, 0.35, t) * amp;
                *q = *q + v3(a.cos(), 0.35 * (a * 1.3).sin(), a.sin()) * grow;
            }
        }
        Some((root, pts))
    };

    let guides: Vec<_> = par(900, |i| grow_one(i + 5_000_000))
        .into_iter()
        .flatten()
        .collect();
    let mut out: Vec<Strand> = par(st.count, |i| {
        let (root, mut pts) = grow_one(i)?;
        let mut r = Rng(base ^ (i as u64) << 20 ^ 77);
        if st.clump > 0.0 {
            let near = guides.iter().min_by(|a, b| {
                let (da, db) = ((a.0 - root).len(), (b.0 - root).len());
                da.total_cmp(&db)
            });
            if let Some((groot, gpts)) = near {
                let off = root - *groot;
                if off.len() < 2.2 {
                    let hold = st.clump * (0.55 + 0.45 * r.f());
                    for (k, q) in pts.iter_mut().enumerate() {
                        let t = k as f32 / steps as f32;
                        let target = gpts[k] + off * (1.0 - 0.72 * t);
                        *q = q.lerp(target, hold * smooth(0.0, 0.7, t));
                    }
                }
            }
        }
        if long && across_throat(&pts) {
            return None;
        }
        // stray hairs break the outline
        if st.top > 2.0 && !long && r.f() < 0.018 {
            let push = v3(r.s(), r.s() * 0.5 + 0.4, r.s()) * 0.9;
            let n = pts.len() as f32;
            for (k, q) in pts.iter_mut().enumerate() {
                *q = *q + push * (k as f32 / n).powi(2);
            }
        }
        Some(Strand {
            pts,
            color: tint(who.hair, &mut r),
            width: 0.016,
            dense: true,
        })
    })
    .into_iter()
    .flatten()
    .collect();

    face_hair(who, base, &mut out);
    out
}

/// Long hair falls beside or behind the neck, never in front of it.
fn across_throat(pts: &[V3]) -> bool {
    pts.iter()
        .any(|q| q.y < -7.0 && q.z > -10.5 && q.x.abs() < 5.5)
}

/// Per-strand variation; grey heads are a blend of dark and white hairs.
fn tint(c: V3, r: &mut Rng) -> V3 {
    let lum = c.dot(v3(0.3, 0.6, 0.1));
    let max = c.x.max(c.y).max(c.z);
    let grey = max - c.x.min(c.y).min(c.z) < 0.12 * max.max(0.2) && lum > 0.12;
    if grey {
        c * if r.f() < 0.35 {
            0.25 + 0.4 * r.f()
        } else {
            0.65 + 0.55 * r.f()
        }
    } else {
        c * (0.65 + 0.75 * r.f())
    }
}

fn face_hair(who: &Person, base: u64, out: &mut Vec<Strand>) {
    if !who.beard.is_empty() {
        let c = v3(0.0, -7.0, -6.0);
        let made = par(52000, |i| {
            let mut r = Rng(base ^ (i as u64).wrapping_mul(0x51ed_270b) ^ 0xbeef);
            let mut d = r.dir();
            d.z = d.z.abs();
            let root = surface(who, c + d * 16.0, -d, 16.0)?;
            let (m, len) = beard(root, who);
            if r.f() > m {
                return None;
            }
            let n = Person::grad(|p| who.skin_sdf(p), root, 0.2);
            let len = len * (0.55 + 0.75 * r.f()) * mix(0.55, 1.0, smooth(0.1, 0.8, m));
            let side = if root.x < 0.0 { -1.0 } else { 1.0 };
            let lie = v3(side * 0.35 + 0.25 * r.s(), -1.0 + 0.2 * r.s(), 0.15 * r.s());
            let mut dir = (n * 0.75 + lie).unit();
            let mut p = root;
            let mut pts = vec![p];
            for _ in 0..5 {
                p = p + dir * (len / 5.0);
                dir = (dir + v3(0.12 * r.s(), -0.10, 0.08 * r.s()) - n * 0.10).unit();
                pts.push(p);
            }
            let mut color = tint(who.hair, &mut r);
            if who.age > 0.5 && r.f() < (who.age - 0.45) * 1.1 {
                color = v3(0.30, 0.29, 0.28);
            }
            if len < 0.3 {
                color = color.lerp(who.skin * 0.25, 0.45) * 0.55;
            }
            Some(Strand {
                pts,
                color,
                width: 0.014,
                dense: len > 0.3,
            })
        });
        out.extend(made.into_iter().flatten());
    }

    let mut r = Rng(base ^ 0xe7e);
    let front = |x: f32, y: f32| surface(who, v3(x, y, 9.0), v3(0.0, 0.0, -1.0), 16.0);
    // brows never go fully white
    let lum = who.hair.dot(v3(0.3, 0.6, 0.1));
    let brow_color = if lum > 0.12 {
        who.hair.lerp(v3(0.05, 0.04, 0.035), 0.62)
    } else {
        who.hair * 0.8
    };
    let arch = if who.female { 0.16 } else { 0.03 };
    let half = 0.42 * who.brow * if who.female { 0.68 } else { 1.0 };
    let count = (900.0 * who.brow * if who.female { 0.75 } else { 1.05 }) as usize;
    for side in [-1.0f32, 1.0] {
        let lift = 0.12 * r.s();
        for _ in 0..count {
            let t = r.f();
            let x = mix(1.15, 5.35, t);
            let mid =
                1.52 + who.brow_y + lift + 0.52 * (t * 2.6).sin() + arch * bell(t - 0.62, 0.25)
                    - 0.55 * t * t * t;
            let w = half * smooth(-0.12, 0.16, t) * mix(1.0, 0.25, smooth(0.45, 1.0, t));
            let v = r.s() * r.f().sqrt();
            let Some(root) = front(side * x, mid + v * w) else {
                continue;
            };
            let up = mix(0.60, -0.30, smooth(0.0, 0.55, t)) - v * 0.35 + 0.15 * r.s();
            let dir = v3(side * mix(0.45, 1.0, smooth(0.0, 0.3, t)), up, 0.12).unit();
            let len = mix(0.55, 0.75, r.f()) * mix(1.0, 0.7, t);
            let pts = (0..5)
                .map(|k| {
                    let s = k as f32 / 4.0;
                    let q = root + dir * (len * s);
                    let lift = who.skin_sdf(q);
                    let g = v3(side * 0.15, 0.1, 1.0).unit();
                    q + g * (0.03 + 0.07 * s - lift)
                })
                .collect();
            out.push(Strand {
                pts,
                color: brow_color * (0.6 + 0.7 * r.f()),
                width: 0.021,
                dense: false,
            });
        }
        let e = who.eye();
        let (n, len) = if who.female { (120, 0.78) } else { (85, 0.52) };
        for i in 0..n * 3 / 2 {
            let upper = i < n;
            let x = mix(-1.15, 1.36, r.f());
            let (up, lo) = who.lids(x);
            let y = if upper { up } else { lo };
            let z = (1.44f32 * 1.44 - x * x - y * y).max(0.1).sqrt();
            let root = v3(side * (e.x + x), e.y + y, e.z + z);
            let len = len
                * if upper { 1.0 } else { 0.45 }
                * (0.7 + 0.4 * r.f())
                * mix(0.7, 1.1, sat((x + 1.2) / 2.4));
            let out_dir = v3(
                side * (0.30 * x + 0.12 + 0.12 * r.s()),
                if upper { -0.22 } else { -0.45 },
                1.0,
            )
            .unit();
            let curl = if upper {
                v3(0.0, 1.0, 0.1)
            } else {
                v3(0.0, -0.5, 0.0)
            };
            let pts = (0..6)
                .map(|k| {
                    let s = k as f32 / 5.0;
                    root + out_dir * (len * s) + curl * (len * 0.45 * s * s)
                })
                .collect();
            out.push(Strand {
                pts,
                color: v3(0.012, 0.010, 0.009),
                width: if upper { 0.018 } else { 0.010 },
                dense: false,
            });
        }
    }
}

/// Coarse hair density, for self-shadowing and shadows cast on the skin.
pub struct Grid {
    cells: Vec<f32>,
}
const G: (usize, usize, usize) = (80, 110, 80);
const CELL: f32 = 0.45;
const ORIGIN: V3 = v3(-18.0, -31.0, -26.0);

impl Grid {
    pub fn new(strands: &[Strand]) -> Grid {
        let mut cells = vec![0.0; G.0 * G.1 * G.2];
        for s in strands.iter().filter(|s| s.dense) {
            for w in s.pts.windows(2) {
                if let Some(i) = Self::index((w[0] + w[1]) * 0.5) {
                    cells[i] += (w[1] - w[0]).len() * s.width;
                }
            }
        }
        // per cm: projected area over volume, tuned for soft transmission
        for c in &mut cells {
            *c *= 0.42 / (CELL * CELL * CELL);
        }
        Grid { cells }
    }
    fn index(p: V3) -> Option<usize> {
        let q = (p - ORIGIN) * (1.0 / CELL);
        if q.x < 0.0 || q.y < 0.0 || q.z < 0.0 {
            return None;
        }
        let (x, y, z) = (q.x as usize, q.y as usize, q.z as usize);
        (x < G.0 && y < G.1 && z < G.2).then(|| x + G.0 * (y + G.1 * z))
    }
    /// Light left after crossing the hair from `p` towards `dir`.
    pub fn through(&self, p: V3, dir: V3, jitter: f32, skip: f32) -> f32 {
        let mut sum = 0.0;
        for k in 0..26 {
            let t = skip + (k as f32 + jitter) * CELL;
            match Self::index(p + dir * t) {
                Some(i) => sum += self.cells[i],
                None => break,
            }
        }
        (-sum * CELL).exp()
    }
}
