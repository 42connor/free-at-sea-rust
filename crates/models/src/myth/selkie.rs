//! The selkie in both her shapes; and St Elmo's fire.
use super::metres;
use crate::life::clay::*;
use fas_draw::{Mat, Model};
use glam::{Mat4, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const COAT: Vec3 = Vec3::new(0.24, 0.26, 0.28);
const DARK: Vec3 = Vec3::new(0.06, 0.07, 0.08);
const THROAT: Vec3 = Vec3::new(0.56, 0.55, 0.5);
const INK: Vec3 = Vec3::new(0.01, 0.01, 0.014);
fn dapple(p: Vec3) -> f32 { sm(0.5, 0.62, noise(p)) * 0.85 }

/// A grey seal, 2.3 m, whose eyes are a little too knowing.
pub fn seal() -> Model {
    metres([25.0, 80.0, 700.0], |c| {
        let r = [[-1.14, 0.06], [-1.0, 0.14], [-0.66, 0.26], [-0.24, 0.385], [0.06, 0.41], [0.32, 0.39], [0.54, 0.335], [0.69, 0.285], [0.8, 0.272], [0.91, 0.25], [1.01, 0.2], [1.08, 0.155], [1.125, 0.09]];
        let s = Shape::new(&r.map(|[x, w]| { let m = sm(0.8, 1.08, x); [x, w * (1.0 - 0.12 * m), -w * (1.0 - 0.16 * m), w * (1.0 + 0.06 * m)] }));
        c.hull(&s, &match c.q { 0 => { let mut v = even(-1.12, 0.76, 18); v.extend([0.85, 0.92, 0.98, 1.04, 1.08, 1.11, 1.13]); v } 1 => even(-1.1, 1.11, 10), _ => vec![-1.0, -0.3, 0.3, 0.95] }, &[&|_| -0.5], &c.n([3, 8], [1, 4], [1, 2]), (-1.16, 1.14), &|x, e| { if x > 1.112 && e > -0.2 { return INK * 2.0; } let b = mix(THROAT, COAT, sm(-0.7, -0.3, e)); let b = mix(b, DARK, 0.55 * sm(0.1, 0.95, e)); if x > 1.02 && e < 0.45 { mix(b, rgb(0.45, 0.44, 0.4), 0.6) } else { b } });
        // Her dapples, thick along the back and thinning toward the belly.
        if c.q < 2 { for k in 0..c.n(46, 16, 0) { let x = -0.95 + 1.7 * ((k as f32 * 0.618) % 1.0); let a = 1.35 - 1.7 * hash(k * 3 + 1).powf(1.3); let w = if k % 2 == 0 { 1.0 } else { -1.0 }; let r = (0.035 + 0.06 * hash(k * 5)) * c.n(1.0, 1.5, 1.0); c.mark1(&s, x, a, w, r * 1.35, r, hash(k * 7) * 2.0 - 1.0, c.n(9, 6, 4), mix(DARK, COAT, 0.3 * hash(k * 11))); } }
        // Large, dark, wet eyes, with a light in them.
        let (p, o) = (s.at(0.955, 0.62, 1.0), (s.out(0.955, 0.5, 1.0) + Vec3::X * 0.5).normalize()); c.both(|c| if c.q < 2 { c.dome(p, o, c.n(14, 7, 4), &[(0.0, 0.028), (0.035, 0.022), (0.052, 0.004), (0.066, -0.015)], &[INK, INK, DARK]); if c.q == 0 { c.dome(p + o * 0.0265 + vec3(0.0, 0.016, 0.004), o, 5, &[(0.0, 0.001), (0.008, 0.0)], &[rgb(0.9, 0.95, 1.0)]); } });
        if c.q < 2 { c.line(&s, &[[1.135, -0.35], [1.1, -0.55], [1.03, -0.5]], 0.014, 6, INK); c.line(&s, &[[1.13, 0.65], [1.105, 0.35]], 0.014, 3, INK); }
        if c.q == 0 { c.both(|c| for k in 0..7 { let a = -0.35 + 0.1 * k as f32; let p = s.at(1.07, a, 1.0); c.spike(p, p + vec3(0.02, -0.06 + a * 0.12, 0.2 + 0.01 * k as f32), 0.0035, 3, rgb(0.75, 0.75, 0.7)); }); }
        let skin = |u: f32, v: f32, _: bool| mix(COAT, DARK, 0.4 + 0.5 * dapple(vec3(u * 5.0, v * 3.0, 1.0)));
        c.flipper(vec3(0.34, -0.2, 0.3), 0.95, 0.75, &[[0.12, 0.0], [0.13, 0.12], [0.05, 0.29], [-0.06, 0.36], [-0.13, 0.33], [-0.14, 0.2], [-0.11, 0.0]], Foil::new(c.n(6, 3, 1), c.n(4, 2, 1), 0.05), &skin);
        c.flipper(vec3(-1.06, 0.0, 0.02), 1.0, 0.1, &[[0.07, 0.0], [0.06, 0.14], [-0.02, 0.3], [-0.12, 0.36], [-0.16, 0.26], [-0.12, 0.1], [-0.07, 0.0]], Foil::new(c.n(5, 3, 1), c.n(4, 2, 1), 0.035), &skin);
    })
}

/// Rings standing on one another: (height, half depth, half breadth, how far forward).
fn stack(c: &mut Clay, rows: &[[f32; 4]], sides: usize, arc: Option<(f32, f32)>, flip: bool, col: &dyn Fn(f32, f32) -> Vec3) {
    let n = if arc.is_some() { sides + 1 } else { sides }; let (a0, a1) = arc.unwrap_or((0.0, TAU));
    let p: Vec<Vec<Vec3>> = rows.iter().map(|[y, d, w, x]| (0..n).map(|k| { let (s, co) = (a0 + (a1 - a0) * k as f32 / sides as f32).sin_cos(); vec3(x + co * d, *y, -s * w) }).collect()).collect();
    c.grid(&p, arc.is_none(), flip, &|r, k| { let i = (r as usize).min(rows.len() - 2); let y = rows[i][0] + (rows[i + 1][0] - rows[i][0]) * (r - i as f32); col(y, a0 + (a1 - a0) * k / sides as f32) });
}
/// A woman of 1.7 m, wet from the sea, with her skin about her shoulders.
pub fn woman() -> Model {
    let (skin, lip, hair, shift) = (rgb(0.62, 0.42, 0.33), rgb(0.5, 0.17, 0.15), rgb(0.03, 0.022, 0.02), rgb(0.42, 0.47, 0.46));
    metres([22.0, 70.0, 500.0], |c| {
        let n = c.n(18, 10, 6);
        // A plain wet shift, close about her, to the ankles; bare feet.
        c.of(Mat::Cloth, |c| stack(c, &[[0.06, 0.0, 0.0, 0.0], [0.06, 0.14, 0.17, -0.01], [0.3, 0.115, 0.145, 0.0], [0.5, 0.105, 0.14, 0.01], [0.75, 0.118, 0.165, 0.0], [0.9, 0.122, 0.175, -0.012], [1.02, 0.1, 0.138, 0.0], [1.1, 0.092, 0.122, 0.005], [1.22, 0.112, 0.14, 0.012], [1.29, 0.106, 0.152, 0.004], [1.36, 0.08, 0.165, -0.008], [1.4, 0.06, 0.12, -0.01], [1.405, 0.0, 0.0, -0.01]], n, None, false, &|y, a| if y > 1.335 { skin } else { shift * (0.85 + 0.2 * (a * 9.0 + y * 4.0).sin() * sm(1.0, 0.4, y)) * if y < 1.0 { 0.9 } else { 1.0 } }));
        c.both(|c| if c.q < 2 { c.blob(vec3(0.04, 0.03, 0.065), vec3(0.11, 0.032, 0.042), 4, 8, &|_| skin); c.blob(vec3(0.07, 1.235, 0.062), vec3(0.055, 0.052, 0.054), 5, 8, &|_| shift); });
        c.of(Mat::Sheen, |c| {
            c.tube(&[vec3(-0.015, 1.36, 0.0), vec3(-0.005, 1.43, 0.0), vec3(0.01, 1.5, 0.0)], c.n(10, 6, 4), &|t| 0.056 - 0.01 * t, &|_, _| skin);
            // The face: narrow at the chin.
            let face = [[1.452, 0.0, 0.0, 0.05], [1.456, 0.026, 0.022, 0.05], [1.475, 0.05, 0.042, 0.032], [1.505, 0.076, 0.06, 0.018], [1.54, 0.089, 0.07, 0.011], [1.58, 0.094, 0.0745, 0.004], [1.62, 0.094, 0.075, -0.002], [1.66, 0.083, 0.067, -0.01], [1.69, 0.05, 0.042, -0.015], [1.7, 0.0, 0.0, -0.015]];
            if c.q == 2 { c.blob(vec3(0.005, 1.575, 0.0), vec3(0.092, 0.122, 0.074), 4, 6, &|_| skin); } else { stack(c, &face, n, None, false, &|_, _| skin); }
            if c.q < 2 {
                let fx = |y: f32, z: f32| { let d = curve(&face.map(|f| [f[0], f[1]]), y); let w = curve(&face.map(|f| [f[0], f[2]]), y); curve(&face.map(|f| [f[0], f[3]]), y) + d * (1.0 - (z / w.max(1e-3)).powi(2)).max(0.0).sqrt() };
                c.both(|c| { let p = vec3(fx(1.575, 0.03) - 0.001, 1.575, 0.03); let o = vec3(0.93, 0.02, 0.36).normalize(); c.within(Mat4::from_translation(p) * Mat4::from_scale(vec3(1.0, 0.72, 1.0)), |c| c.dome(Vec3::ZERO, o, c.n(12, 6, 3), &[(0.0, 0.0042), (0.0095, 0.0038), (0.0165, 0.0005), (0.019, -0.004)], &[INK, rgb(0.8, 0.78, 0.74), skin * 0.4])); if c.q == 0 { let b: Vec<(Vec3, Vec3)> = [(1.596, 0.013), (1.602, 0.03), (1.595, 0.05)].iter().map(|(y, z)| (vec3(fx(*y, *z) + 0.001, *y, *z), o)).collect(); c.ribbon(&b, 0.0055, hair); } });
                c.tube(&[vec3(fx(1.585, 0.0) - 0.006, 1.585, 0.0), vec3(fx(1.555, 0.0) + 0.004, 1.553, 0.0), vec3(fx(1.54, 0.0) + 0.009, 1.541, 0.0), vec3(fx(1.532, 0.0) - 0.002, 1.533, 0.0)], 6, &|t| 0.006 + 0.006 * t, &|_, _| skin * 1.03);
                c.blob(vec3(fx(1.505, 0.0) - 0.002, 1.508, 0.0), vec3(0.006, 0.0042, 0.018), 3, 8, &|_| lip); c.blob(vec3(fx(1.498, 0.0) - 0.002, 1.5005, 0.0), vec3(0.0065, 0.005, 0.015), 3, 8, &|_| lip * 1.15);
            }
            // Hair, wet and long, down her back and over one shoulder.
            c.blob(vec3(-0.018, 1.6, 0.0), vec3(0.102, 0.112, 0.088), c.n(8, 5, 3), n, &|d| hair * (1.0 + 0.5 * (d.z * 30.0).sin().abs()));
        });
        c.of(Mat::Sheen, |c| {
            let locks = c.n(13, 7, 4);
            for k in 0..locks { let t = k as f32 / (locks - 1) as f32 * 2.0 - 1.0; let a = t * 1.75; let o = vec3(-a.cos(), 0.0, a.sin()); let l = 0.62 + 0.12 * hash(k as i32); let top = vec3(-0.02, 1.64, 0.0) + o * vec3(0.085, 0.0, 0.078); let w = 0.15 + 0.02 * hash(k as i32 + 5);
                c.tube(&[top, top + o * 0.018 - Vec3::Y * 0.13, vec3(-0.035, 1.39, 0.0) + o * vec3(0.125, 0.0, w), vec3(-0.04, 1.64 - l * 0.75, 0.0) + o * vec3(0.165, 0.0, w * 1.05), vec3(-0.035, 1.64 - l, 0.0) + o * vec3(0.16, 0.0, w)], c.n(6, 4, 3), &|s| 0.03 * (1.0 - 0.1 * s) * (1.02 - s).powf(0.35), &|s, r| hair * (1.0 + 0.7 * ((r * 12.0 + s * 3.0).sin().abs()))); }
        });
        // The sealskin, a cloak open before her, dappled without and pale within.
        let rows = [[1.385, 0.1, 0.15, -0.02], [1.35, 0.155, 0.215, -0.022], [1.25, 0.19, 0.255, -0.02], [1.05, 0.205, 0.27, -0.02], [0.8, 0.225, 0.29, -0.025], [0.5, 0.25, 0.31, -0.03], [0.28, 0.27, 0.325, -0.035]]; let gap = 0.62;
        c.of(Mat::Sheen, |c| { let pelt = |y: f32, a: f32| mix(COAT, DARK, dapple(vec3(y * 9.0, a * 2.2, 4.0))) * 1.1; stack(c, &rows, c.n(22, 12, 6), Some((gap, TAU - gap)), true, &pelt); let inner = rows.map(|[y, d, w, x]| [y, d - 0.012, w - 0.012, x]); stack(c, &inner, c.n(22, 12, 6), Some((gap, TAU - gap)), false, &|_, _| THROAT * 0.8);
            c.both(|c| { let edge: Vec<Vec3> = rows.iter().map(|[y, d, w, x]| vec3(x + gap.cos() * (d - 0.006), *y, gap.sin() * (w - 0.006))).collect(); c.tube(&edge, c.n(6, 4, 3), &|_| 0.014, &|_, _| THROAT * 0.7); }); let ring: Vec<Vec3> = (0..=10).map(|k| { let a = gap + (TAU - 2.0 * gap) * k as f32 / 10.0; vec3(-0.02 + a.cos() * 0.1, 1.387, -a.sin() * 0.15) }).collect(); c.tube(&ring, c.n(6, 4, 3), &|_| 0.022, &|_, _| THROAT * 0.75); });
        // A hand holding it closed.
        c.tube(&[vec3(0.06, 1.1, 0.19), vec3(0.15, 1.07, 0.13), vec3(0.17, 1.15, 0.05), vec3(0.165, 1.18, 0.02)], c.n(8, 5, 3), &|t| 0.03 - 0.008 * t, &|_, _| skin); if c.q < 2 { for k in 0..4 { let y = 1.205 - 0.016 * k as f32; c.tube(&[vec3(0.175, y, 0.03), vec3(0.188, y, 0.005), vec3(0.17, y - 0.002, -0.022)], 5, &|t| 0.0085 - 0.002 * t, &|_, _| skin); } }
    })
}

/// A brush of cold fire standing on a point: a pale heart, violet tongues forking from it.
pub fn flame() -> Model {
    let (heart, blue, violet) = (rgb(0.85, 0.95, 1.0), rgb(0.25, 0.5, 1.0), rgb(0.35, 0.16, 0.95));
    metres([60.0, 200.0, 1500.0], |c| c.of(Mat::Glow, |c| {
        let n = c.n(12, 7, 4); let line = [[0.0f32, 0.0f32], [0.0, 0.035], [0.16, 0.085], [0.32, 0.095], [0.55, 0.07], [0.85, 0.035], [1.2, 0.0]];
        let p: Vec<Vec<Vec3>> = line.iter().map(|[y, r]| (0..n).map(|k| { let (s, co) = (k as f32 / n as f32 * TAU).sin_cos(); vec3(co * r + 0.03 * (y * 5.0).sin(), *y, -s * r) }).collect()).collect(); c.grid(&p, true, false, &|r, _| if r < 3.4 { heart } else { mix(heart, blue, (r - 3.4) / 2.0) });
        for k in 0..c.n(9, 6, 3) { let a = k as f32 * 2.4; let o = vec3(a.cos(), 0.0, a.sin()); let l = 0.8 + 0.8 * hash(k + 4); let w = 0.07 + 0.11 * hash(k + 30); let m = c.n(7, 4, 2);
            let path: Vec<Vec3> = (0..=m).map(|i| { let t = i as f32 / m as f32; o * (0.06 + w * (t * PI * 0.8).sin()) + vec3(0.03 * (t * 9.0 + a).sin(), 0.06 + l * t * 0.96, 0.03 * (t * 8.0 + a * 2.0).cos()) * vec3(t, 1.0, t) }).collect();
            c.tube(&path, c.n(5, 4, 3), &|t| 0.026 * (1.0 - t).powf(0.7) * (0.4 + (t * 5.0).min(0.6)), &|t, _| mix(blue, violet, t)); }
    }))
}
