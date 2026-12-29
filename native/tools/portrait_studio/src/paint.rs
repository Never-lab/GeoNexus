//! Oil finish: the render is repainted with layered, oriented brush strokes,
//! coarse to fine, then lit as thick paint on canvas.
use crate::math::*;
use crate::par;

pub struct Canvas {
    pub w: usize,
    /// Display-space colour, 0..1.
    pub px: Vec<V3>,
    /// 0 = loose background, 1 = features that must stay readable.
    pub focus: Vec<f32>,
}

const LUMA: V3 = v3(0.30, 0.59, 0.11);

/// Rich but low-key palette: deep umber shadows, glowing mid-tones.
pub fn grade(c: V3) -> V3 {
    let l = sat(c.dot(LUMA));
    let curve = l.powf(1.06);
    let curve = mix(curve, curve * curve * (3.0 - 2.0 * curve), 0.60) * 0.95;
    let c = c * (curve / l.max(1e-3));
    let l = c.dot(LUMA);
    // colour is strongest in the half-lights
    let boost = 1.16 + 0.44 * bell(l - 0.32, 0.30);
    let c = v3(l, l, l) + (c - v3(l, l, l)) * boost;
    let umber = v3(0.060, 0.040, 0.030);
    let c = c + umber * (1.0 - smooth(0.0, 0.35, l));
    // aged varnish
    let c = c * v3(1.03, 0.985, 0.91);
    v3(sat(c.x), sat(c.y), sat(c.z))
}

fn blur(src: &[V3], w: usize, sigma: f32) -> Vec<V3> {
    let reach = (sigma * 2.5).ceil() as isize;
    let k: Vec<f32> = (0..=reach)
        .map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp())
        .collect();
    let pass = |src: &[V3], along_x: bool| {
        par(w * w, |i| {
            let (x, y) = ((i % w) as isize, (i / w) as isize);
            let (mut s, mut t) = (V3::default(), 0.0);
            for d in -reach..=reach {
                let (a, b) = if along_x { (x + d, y) } else { (x, y + d) };
                if a >= 0 && b >= 0 && a < w as isize && b < w as isize {
                    let g = k[d.unsigned_abs()];
                    s = s + src[b as usize * w + a as usize] * g;
                    t += g;
                }
            }
            s * (1.0 / t)
        })
    };
    pass(&pass(src, true), false)
}

/// Brush direction at every pixel: along edges, from the structure tensor.
fn flow(img: &[V3], w: usize, sigma: f32) -> Vec<(f32, f32)> {
    let tensor = par(w * w, |i| {
        let (x, y) = (i % w, i / w);
        let at = |x: usize, y: usize| img[y.min(w - 1) * w + x.min(w - 1)].dot(LUMA);
        let gx = at(x + 1, y) - at(x.saturating_sub(1), y);
        let gy = at(x, y + 1) - at(x, y.saturating_sub(1));
        v3(gx * gx, gy * gy, gx * gy)
    });
    let t = blur(&tensor, w, sigma);
    par(w * w, |i| {
        let (e, g, f) = (t[i].x, t[i].y, t[i].z);
        let (x, y) = ((i % w) as f32 / w as f32, (i / w) as f32 / w as f32);
        // flat areas fall back to a lazy diagonal hatch
        let lazy = 0.9 + 1.1 * noise(v3(x * 3.0, y * 3.0, 4.0));
        let weight = 2.0e-6;
        let (c, s) = ((2.0 * lazy).cos() * weight, (2.0 * lazy).sin() * weight);
        // doubled angle of the edge direction
        let (dc, ds) = (g - e + c, -2.0 * f + s);
        let a = 0.5 * ds.atan2(dc);
        (a.cos(), a.sin())
    })
}

struct Layer {
    radius: f32,
    length: f32,
    spacing: f32,
    /// Colour error that calls for a stroke, for loose and focused areas.
    error: (f32, f32),
    opacity: f32,
    jitter: f32,
    body: f32,
}

pub fn oil(src: &Canvas, seed: u64) -> Vec<V3> {
    let w = src.w;
    let u = w as f32 / 1024.0;
    let img: Vec<V3> = src.px.iter().map(|c| grade(*c)).collect();
    let mut paint = vec![v3(0.125, 0.088, 0.060); w * w]; // toned ground
    let mut height = vec![0.0f32; w * w];
    let mut r = Rng(seed ^ 0x0011_c01a);
    let layers = [
        Layer {
            radius: 30.0,
            length: 190.0,
            spacing: 0.75,
            error: (0.0, 0.0),
            opacity: 0.95,
            jitter: 0.050,
            body: 0.7,
        },
        Layer {
            radius: 15.0,
            length: 110.0,
            spacing: 0.80,
            error: (0.055, 0.030),
            opacity: 0.90,
            jitter: 0.045,
            body: 0.9,
        },
        Layer {
            radius: 7.5,
            length: 60.0,
            spacing: 0.85,
            error: (0.060, 0.020),
            opacity: 0.85,
            jitter: 0.035,
            body: 1.0,
        },
        Layer {
            radius: 3.8,
            length: 34.0,
            spacing: 0.95,
            error: (0.075, 0.016),
            opacity: 0.80,
            jitter: 0.022,
            body: 0.8,
        },
        Layer {
            radius: 2.0,
            length: 18.0,
            spacing: 1.05,
            error: (0.130, 0.014),
            opacity: 0.80,
            jitter: 0.010,
            body: 0.45,
        },
    ];
    for l in &layers {
        let rad = l.radius * u;
        let guide = blur(&img, w, (rad * 0.45).max(0.6));
        let dirs = flow(&guide, w, (rad * 1.1).max(2.5 * u));
        let step = (rad * l.spacing).max(1.0);
        let n = (w as f32 / step) as usize + 1;
        let mut spots: Vec<(f32, f32, f32)> = (0..n * n)
            .map(|i| {
                let x = ((i % n) as f32 + 0.5 + 0.45 * r.s()) * step;
                let y = ((i / n) as f32 + 0.5 + 0.45 * r.s()) * step;
                (x, y, r.f())
            })
            .collect();
        spots.sort_unstable_by(|a, b| a.2.total_cmp(&b.2));
        for (x, y, _) in spots {
            let (ix, iy) = ((x as usize).min(w - 1), (y as usize).min(w - 1));
            let i = iy * w + ix;
            let focus = src.focus[i];
            let c0 = guide[i];
            if (paint[i] - c0).len() < mix(l.error.0, l.error.1, focus) {
                continue;
            }
            // grow both ways while the colour still holds
            let seg = rad.max(1.5);
            let reach = l.length * u * mix(1.0, 0.55, focus) * (0.6 + 0.8 * r.f());
            let mut pts = vec![(x, y)];
            for way in [1.0f32, -1.0] {
                let (mut px, mut py) = (x, y);
                let (mut dx, mut dy) = (dirs[i].0 * way, dirs[i].1 * way);
                let mut run = 0.0;
                while run < reach * 0.5 {
                    px += dx * seg;
                    py += dy * seg;
                    if px < 0.0 || py < 0.0 || px >= w as f32 || py >= w as f32 {
                        break;
                    }
                    let j = py as usize * w + px as usize;
                    if (guide[j] - c0).len() > 0.10 {
                        break;
                    }
                    let (mut nx, mut ny) = dirs[j];
                    if nx * dx + ny * dy < 0.0 {
                        (nx, ny) = (-nx, -ny);
                    }
                    (dx, dy) = (dx * 0.4 + nx * 0.6, dy * 0.4 + ny * 0.6);
                    let m = dx.hypot(dy).max(1e-4);
                    (dx, dy) = (dx / m, dy / m);
                    if way > 0.0 {
                        pts.push((px, py));
                    } else {
                        pts.insert(0, (px, py));
                    }
                    run += seg;
                }
            }
            if pts.len() == 1 {
                let (dx, dy) = dirs[i];
                pts = vec![
                    (x - dx * rad * 0.6, y - dy * rad * 0.6),
                    (x + dx * rad * 0.6, y + dy * rad * 0.6),
                ];
            }
            // each load of the brush is mixed slightly differently
            let k = l.jitter * mix(1.0, 0.45, focus);
            let shift = 1.0 + 1.6 * k * r.s();
            let color =
                c0 * shift + v3(r.s(), r.s() * 0.6, r.s()) * (k * 0.45 * (0.25 + c0.dot(LUMA)));
            stroke(&mut paint, &mut height, w, &pts, rad, color, l, &mut r);
        }
    }
    finish(&paint, &height, w, u)
}

#[allow(clippy::too_many_arguments)]
fn stroke(
    paint: &mut [V3],
    height: &mut [f32],
    w: usize,
    pts: &[(f32, f32)],
    rad: f32,
    color: V3,
    l: &Layer,
    r: &mut Rng,
) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    let mut at = vec![0.0f32];
    for (k, p) in pts.iter().enumerate() {
        x0 = x0.min(p.0);
        y0 = y0.min(p.1);
        x1 = x1.max(p.0);
        y1 = y1.max(p.1);
        if k > 0 {
            at.push(at[k - 1] + (p.0 - pts[k - 1].0).hypot(p.1 - pts[k - 1].1));
        }
    }
    let total = at[at.len() - 1].max(1e-3);
    let lim = |v: f32| v.clamp(0.0, w as f32 - 1.0) as usize;
    let id = r.f() * 900.0;
    let hairs = (rad * 0.9).clamp(2.0, 13.0);
    for y in lim(y0 - rad)..=lim(y1 + rad) {
        for x in lim(x0 - rad)..=lim(x1 + rad) {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let (mut best, mut across, mut along) = (f32::MAX, 0.0, 0.0);
            for k in 1..pts.len() {
                let (a, b) = (pts[k - 1], pts[k]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let len = (at[k] - at[k - 1]).max(1e-3);
                let t = sat(((fx - a.0) * dx + (fy - a.1) * dy) / (len * len));
                let (ex, ey) = (fx - a.0 - dx * t, fy - a.1 - dy * t);
                let d = ex.hypot(ey);
                if d < best {
                    best = d;
                    across = d * (dx * ey - dy * ex).signum();
                    along = at[k - 1] + len * t;
                }
            }
            if best >= rad {
                continue;
            }
            let v = across / rad;
            let s = along / total;
            // bristles run along the stroke and dry out towards its end
            let bristle = noise(v3(v * hairs + 40.0, along / (rad * 5.0), id));
            let dry = smooth(0.45, 1.0, s) * 0.75;
            let edge = smooth(1.0, 0.72, v.abs() + 0.16 * bristle);
            let a = l.opacity * edge * (1.0 - dry * smooth(-0.1, 0.5, bristle));
            if a <= 0.004 {
                continue;
            }
            let i = y * w + x;
            // streaks of slightly unmixed colour
            paint[i] = paint[i].lerp(color * (1.0 + 0.07 * bristle), a);
            let ridge = 0.55 + 0.45 * bristle + 0.55 * smooth(0.55, 0.92, v.abs());
            height[i] = mix(height[i], ridge * l.body, a * 0.85);
        }
    }
}

/// Raking light over the relief of paint and canvas, then varnish.
fn finish(paint: &[V3], height: &[f32], w: usize, u: f32) -> Vec<V3> {
    let relief = par(w * w, |i| {
        let (x, y) = ((i % w) as f32 / u, (i / w) as f32 / u);
        // plain weave, a little irregular
        let wob = 0.7 * noise(v3(x * 0.02, y * 0.02, 7.0));
        let (a, b) = ((x * 1.05 + wob).sin(), (y * 1.05 + wob).sin());
        let thread = if ((x * 0.334) as i32 + (y * 0.334) as i32) % 2 == 0 {
            a.abs()
        } else {
            b.abs()
        };
        let bare = smooth(1.0, 0.25, height[i]);
        height[i] + thread * (0.10 + 0.16 * bare)
    });
    par(w * w, |i| {
        let (x, y) = (i % w, i / w);
        let at = |x: usize, y: usize| relief[y.min(w - 1) * w + x.min(w - 1)];
        let gx = at(x + 1, y) - at(x.saturating_sub(1), y);
        let gy = at(x, y + 1) - at(x, y.saturating_sub(1));
        let slope = (gx * 0.62 + gy * 0.78).clamp(-0.5, 0.5);
        let c = paint[i];
        let l = c.dot(LUMA);
        let lit = c * (1.0 + 0.34 * slope);
        let gloss = smooth(0.12, 0.45, slope) * (0.035 + 0.05 * l);
        lit + v3(1.0, 0.97, 0.90) * gloss
    })
}
