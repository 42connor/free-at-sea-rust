//! The pieces of a body, each about its own joint: limbs hang down -y from theirs, their front toward +x. Pieces that take a
//! tint are near white, shaded with greys; the rest carry their own colours.
use crate::flora::tools::{open, pipe, round, smooth};
use crate::shapes::{Build, Ink};
use fas_draw::{Mat, MeshData};
use glam::{Mat4, Vec3, vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Part { Pelvis, TorsoM, TorsoF, Head, Eyes, Brows, Short, Crop, Bun, Long, Braid, Curls, UnderCapM, UnderCapF, Cap, Beard, Arm, Fore, HandR, HandL, Thigh, Shin, Boot, Belt, FistR, FistL }
use Part::*;
fn grey(c: f32) -> Ink { Ink::lin(Vec3::splat(c), Mat::Matte) }
/// A round of cloth or flesh: sections (height, its middle's x, half depth, half width), squarer as `square` goes from 0 to 1.
fn body(b: Build, at: &[(f32, f32, f32, f32)], sides: usize, square: f32, ink: impl Fn(usize, usize) -> Ink) -> Build {
    let p = 1.0 - 0.38 * square;
    let f = |v: f32| v.signum() * v.abs().powf(p);
    // From far off every other section will do.
    let kept: Vec<usize> = (0..at.len()).filter(|k| sides > 6 || at.len() < 4 || k % 2 == 0 || k + 1 == at.len()).collect();
    let rings: Vec<Vec<Vec3>> = kept.iter().map(|&k| at[k]).map(|(y, x, rx, rz)| (0..sides).map(|k| { let (s, c) = (k as f32 / sides as f32 * TAU).sin_cos(); vec3(x + rx * f(c), y, -rz * f(s)) }).collect()).collect();
    b.loft(&rings, true, |r, k| ink(kept[r.min(kept.len() - 1)], k))
}
/// The head's middle over the root of the neck, and the skin of it in a direction: full at the crown, narrowing to a soft chin.
const MID: Vec3 = Vec3::new(0.018, 0.148, 0.0);
fn skull(d: Vec3) -> Vec3 {
    let low = (-d.y).max(0.0);
    let jaw = 1.0 - 0.2 * low.powf(1.5);
    let deep = if d.x > 0.0 { 0.118 } else { 0.125 * (1.0 - 0.1 * low) };
    let round = 1.0 + 0.085 * (d.y.max(0.0) * PI).sin();
    MID + vec3(d.x * deep * round + 0.02 * low * low, d.y * if d.y > 0.0 { 0.15 } else { 0.148 }, d.z * 0.108 * jaw * round)
}
fn dir(az: f32, th: f32) -> Vec3 { vec3(th.sin() * az.cos(), th.cos(), th.sin() * az.sin()) }
/// A shell over the skull from the crown down to `line(az)` (radians from straight up, az 0 in front), standing `thick` off it and tucked under at its edge.
fn shell(b: Build, rows: usize, sides: usize, line: impl Fn(f32) -> f32, thick: impl Fn(f32, f32) -> f32, ink: impl Fn(usize, usize) -> Ink) -> Build {
    let rings: Vec<Vec<Vec3>> = (0..=rows + 1).rev().map(|r| (0..sides).map(|k| {
        let az = -(k as f32) / sides as f32 * TAU;
        let q = (r as f32 / rows as f32).min(1.0);
        let d = dir(az, (line(az) * q + if r > rows { 0.02 } else { 0.0 }).max(0.02));
        let p = skull(d);
        if r > rows { MID + (p - MID) * 0.94 } else { p + (p - MID).normalize_or(Vec3::Y) * thick(az, q) }
    }).collect()).collect();
    b.loft(&rings, true, |r, k| ink(rows + 1 - r.min(rows + 1), k))
}
impl Part {
    pub const ALL: [Part; 26] = [Pelvis, TorsoM, TorsoF, Head, Eyes, Brows, Short, Crop, Bun, Long, Braid, Curls, UnderCapM, UnderCapF, Cap, Beard, Arm, Fore, HandR, HandL, Thigh, Shin, Boot, Belt, FistR, FistL];
    pub fn build(self, lod: u8) -> MeshData {
        match self {
            TorsoM | TorsoF => torso(self == TorsoF, lod),
            Head => head(lod),
            Eyes => eyes(lod),
            Brows => brows(lod),
            Short | Crop | UnderCapM | UnderCapF | Bun | Long | Braid | Curls => hair(self, lod),
            Cap => cap(lod),
            Beard => beard(lod),
            HandR => hand(1.0, lod),
            HandL => hand(-1.0, lod),
            FistR => fist(1.0, lod),
            FistL => fist(-1.0, lod),
            Boot => boot(lod),
            _ => limb(self, lod),
        }
    }
}
fn pick(lod: u8, of: [usize; 3]) -> usize { of[lod.min(2) as usize] }
/// Strands: every other line down the hair a shade darker.
fn strand(lod: u8) -> impl Fn(usize, usize) -> Ink { move |r, k| grey(if lod == 0 && k % 2 == 0 { 0.72 } else { 0.95 } + 0.05 * (r % 2) as f32) }

fn limb(p: Part, lod: u8) -> MeshData {
    let b = Build::new();
    let (n, few) = (pick(lod, [16, 9, 6]), pick(lod, [11, 7, 5]));
    match p {
        Pelvis => body(b, &[(-0.1, 0.0, 0.075, 0.12), (-0.05, -0.004, 0.11, 0.165), (0.02, -0.006, 0.116, 0.17), (0.09, 0.0, 0.102, 0.152), (0.13, 0.0, 0.095, 0.145)], n, 0.3, |r, _| grey([0.6, 0.85, 0.95, 1.0, 1.0][r.min(4)])),
        Belt => {
            let b = body(b, &[(0.028, -0.004, 0.1, 0.15), (0.03, -0.004, 0.12, 0.175), (0.068, -0.003, 0.116, 0.17), (0.07, -0.003, 0.09, 0.14)], n, 0.3, |_, _| Ink::matte(0x5d3f28));
            if lod == 0 { b.cube(vec3(0.114, 0.05, 0.0), vec3(0.014, 0.046, 0.054), 0.005, Ink::metal(0xd8b25a)).cube(vec3(0.121, 0.05, 0.0), vec3(0.006, 0.026, 0.03), 0.0, Ink::matte(0x4a3120)) } else { b }
        }
        Arm => body(b, &[(-0.285, 0.0, 0.044, 0.044), (-0.25, 0.0, 0.05, 0.05), (-0.13, 0.0, 0.056, 0.055), (-0.04, 0.0, 0.063, 0.06), (0.005, 0.0, 0.061, 0.058), (0.034, 0.0, 0.048, 0.045), (0.05, 0.0, 0.026, 0.024)], few, 0.1, |_, _| grey(0.97)),
        Fore => body(b, &[(-0.242, 0.0, 0.034, 0.034), (-0.24, 0.0, 0.046, 0.046), (-0.2, 0.0, 0.046, 0.046), (-0.196, 0.0, 0.042, 0.042), (-0.1, 0.0, 0.047, 0.046), (0.01, 0.0, 0.051, 0.05), (0.04, 0.0, 0.032, 0.032)], few, 0.1, |r, _| grey(if r < 3 { 0.74 } else { 0.97 })),
        Thigh => body(b, &[(-0.435, 0.002, 0.05, 0.05), (-0.38, 0.002, 0.061, 0.059), (-0.2, 0.0, 0.074, 0.073), (-0.06, -0.002, 0.087, 0.084), (0.02, -0.002, 0.084, 0.076), (0.06, 0.0, 0.05, 0.045)], few, 0.15, |_, _| grey(0.97)),
        _ => body(b, &[(-0.34, 0.0, 0.044, 0.044), (-0.335, 0.0, 0.06, 0.059), (-0.27, -0.002, 0.057, 0.056), (-0.12, -0.006, 0.062, 0.059), (0.0, 0.002, 0.061, 0.058), (0.045, 0.0, 0.04, 0.038)], few, 0.15, |r, _| grey(if r < 2 { 0.76 } else { 0.97 })),
    }.mesh()
}
/// A jacket, the waist at 0: its hem hangs a little below, over the belt.
fn torso(woman: bool, lod: u8) -> MeshData {
    let man: &[(f32, f32, f32, f32)] = &[(-0.035, 0.0, 0.118, 0.168), (-0.03, 0.0, 0.126, 0.176), (0.02, 0.0, 0.12, 0.17), (0.13, 0.006, 0.126, 0.178), (0.24, 0.01, 0.134, 0.196), (0.315, 0.004, 0.126, 0.206), (0.355, -0.002, 0.108, 0.194), (0.388, -0.002, 0.084, 0.145), (0.425, 0.0, 0.066, 0.08)];
    let hers: &[(f32, f32, f32, f32)] = &[(-0.05, 0.0, 0.122, 0.172), (-0.045, 0.0, 0.13, 0.18), (0.025, 0.0, 0.114, 0.164), (0.09, 0.0, 0.1, 0.145), (0.17, 0.012, 0.116, 0.156), (0.235, 0.022, 0.134, 0.168), (0.3, 0.01, 0.12, 0.178), (0.345, -0.002, 0.1, 0.168), (0.382, -0.002, 0.078, 0.124), (0.42, 0.0, 0.062, 0.072)];
    let at = if woman { hers } else { man };
    let mut b = body(Build::new(), at, pick(lod, [18, 10, 6]), 0.28, |r, _| grey(if r < 2 { 0.74 } else { 0.96 }));
    // The collar stands up round the neck, open in front.
    let (c, m) = (if woman { 0.07 } else { 0.076 }, pick(lod, [12, 7, 3]));
    let p = |k: usize, y: f32, r: f32| { let a = 0.42 + (TAU - 0.84) * k as f32 / m as f32; vec3(a.cos() * r - 0.004, y + 0.01 * (1.0 - a.cos()), a.sin() * r) };
    for k in 0..m {
        let [lo, hi, inn] = [(0.405, c + 0.004), (0.458, c + 0.012), (0.45, c - 0.004)].map(|(y, r)| (p(k, y, r), p(k + 1, y, r)));
        b.put_quad(lo.1, lo.0, hi.0, hi.1, grey(0.84));
        b.put_quad(hi.1, hi.0, inn.0, inn.1, grey(0.9));
        b.put_quad(inn.1, inn.0, lo.0, lo.1, grey(0.6));
    }
    if lod == 0 {
        let face = |y: f32| { let w = at[1..].windows(2).find(|w| y <= w[1].0).unwrap_or(&at[1..3]); let q = ((y - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0); let (u, v) = (w[0].1 + w[0].2, w[1].1 + w[1].2); u + (v - u) * q };
        // The front's edge and its buttons, two pockets with flaps.
        for k in 0..8 {
            let y = |k: usize| -0.03 + 0.051 * k as f32;
            let (a, e) = (vec3(face(y(k)), y(k), 0.0), vec3(face(y(k + 1)), y(k + 1), 0.0));
            b = b.bar(a, e, 0.007, 0.007, 4, grey(0.66));
            if k % 2 == 0 { b = b.ball(a + vec3(0.005, 0.026, 0.021), vec3(0.005, 0.01, 0.01), 4, 6, grey(0.5)); }
        }
        let y = if woman { 0.0 } else { 0.05 };
        for s in [1.0f32, -1.0] { b = b.within(Mat4::from_translation(vec3(face(y) - 0.022, y, 0.092 * s)) * Mat4::from_rotation_y(-0.42 * s), |b| b.cube(Vec3::ZERO, vec3(0.018, 0.075, 0.078), 0.006, grey(0.9)).cube(vec3(0.005, 0.035, 0.0), vec3(0.018, 0.024, 0.084), 0.005, grey(0.78))); }
    }
    open(b.mesh(), |p, n| (0.72 + 0.28 * smooth(-0.04, 0.12, p.y)) * (0.9 + 0.1 * n.y))
}
fn head(lod: u8) -> MeshData {
    let (rows, sides) = (pick(lod, [13, 7, 4]), pick(lod, [18, 10, 6]));
    let rings: Vec<Vec<Vec3>> = (0..=rows).rev().map(|r| (0..sides).map(|k| skull(dir(-(k as f32) / sides as f32 * TAU, (r as f32 / rows as f32 * PI).clamp(0.02, PI - 0.02)))).collect()).collect();
    // Warm cheeks.
    let spots = [0.5f32, -0.5].map(|z| skull(vec3(0.82, -0.26, z).normalize()));
    let cheek = |p: Vec3| { let w = spots.iter().map(|s| 1.0 - (p - *s).length() / 0.045).fold(0.0, f32::max); Ink::lin(vec3(1.0, 1.0 - 0.2 * w, 1.0 - 0.22 * w), Mat::Matte) };
    let mut b = body(Build::new(), &[(-0.06, -0.012, 0.062, 0.06), (0.0, -0.006, 0.053, 0.053), (0.07, 0.0, 0.052, 0.052)], pick(lod, [10, 6, 4]), 0.0, |_, _| grey(0.9));
    b = b.loft(&rings, true, |r, k| cheek(rings[r][k % sides]));
    let (r, s6) = (pick(lod, [6, 3, 2]) as u32, pick(lod, [8, 5, 4]) as u32);
    if lod < 2 {
        let tip = skull(vec3(1.0, -0.12, 0.0).normalize());
        b = b.ball(tip + Vec3::X * 0.003, vec3(0.021, 0.018, 0.017), r, s6, Ink::lin(vec3(1.0, 0.92, 0.9), Mat::Matte)).bar(tip + vec3(-0.012, 0.045, 0.0), tip + vec3(0.002, 0.004, 0.0), 0.009, 0.013, s6, grey(1.0));
        for s in [1.0f32, -1.0] {
            let p = MID + vec3(-0.008, -0.012, 0.106 * s);
            b = b.ball(p, vec3(0.02, 0.03, 0.014), r, s6, Ink::lin(vec3(0.98, 0.9, 0.88), Mat::Matte));
            if lod == 0 { b = b.ball(p + vec3(0.004, 0.001, 0.008 * s), vec3(0.01, 0.017, 0.008), 4, 6, grey(0.7)); }
        }
    }
    // A small smile.
    if lod == 0 {
        let line: Vec<Vec3> = (0..=8).map(|k| { let t = k as f32 / 4.0 - 1.0; skull(vec3(1.0, -0.5 + 0.075 * t * t, 0.34 * t).normalize()) }).collect();
        b = pipe(b, &line, 5, |t, _| 0.0025 + 0.0038 * (t * PI).sin(), |_, _| Ink::lin(vec3(0.62, 0.3, 0.28), Mat::Matte));
    }
    open(b.mesh(), |p, _| 0.68 + 0.32 * smooth(0.0, 0.05, p.y.max(p.x * 0.9)))
}
fn eyes(lod: u8) -> MeshData {
    let mut b = Build::new();
    for s in [1.0f32, -1.0] {
        b = b.within(Mat4::from_translation(skull(vec3(0.9, 0.07, 0.4 * s).normalize())) * Mat4::from_rotation_y(-0.42 * s), |mut b| {
            if lod == 0 { b = b.ball(Vec3::X * -0.004, vec3(0.0085, 0.017, 0.0185), 6, 10, Ink::sheen(0xf7f4ee)); }
            b = b.ball(vec3(-0.0015, -0.001, -0.002 * s), vec3(0.0088, 0.0145, 0.0115), pick(lod, [6, 3, 2]) as u32, pick(lod, [10, 5, 4]) as u32, Ink::sheen(0x2b1d16));
            if lod == 0 { b = b.ball(vec3(0.0065, 0.005, 0.002), vec3(0.0022, 0.0034, 0.0034), 3, 5, Ink::matte(0xffffff)); }
            b
        });
    }
    b.mesh()
}
fn brows(lod: u8) -> MeshData {
    let mut b = Build::new();
    let m = pick(lod, [5, 2, 1]);
    for s in [1.0f32, -1.0] {
        let line: Vec<Vec3> = (0..=m).map(|k| { let t = k as f32 / m as f32; skull(vec3(0.9, 0.27 + 0.07 * (t * 2.4).sin() - 0.05 * t, (0.2 + 0.4 * t) * s).normalize()) }).collect();
        b = pipe(b, &line, pick(lod, [5, 4, 3]) as u32, |t, _| 0.0068 - 0.003 * t, |_, _| grey(0.9));
    }
    b.mesh()
}
fn hair(p: Part, lod: u8) -> MeshData {
    let near = lod == 0;
    let back = |az: f32| (1.0 - az.cos()) * 0.5;
    // The hairline: high on the brow, in front of the ears, down to the nape.
    let line = |az: f32| {
        let w = back(az);
        let front = match p { Crop => 0.95, Curls => 0.9, _ => 0.98 };
        // Down before the ear a little, up over it, down behind.
        let side = 0.3 * smooth(0.18, 0.3, w) * (1.0 - smooth(0.37, 0.44, w)) * if p == Crop { 0.6 } else { 1.0 };
        front + (1.4 - front) * smooth(0.04, 0.34, w) + side + 0.6 * smooth(0.57, 0.68, w)
    };
    let wave = |az: f32, k: f32| if near { k * (az * 12.0).cos() } else { 0.0 };
    let thick = |az: f32, q: f32| match p {
        Crop => 0.007,
        UnderCapM | UnderCapF => 0.008 + 0.008 * back(az) * q,
        // Swept over from a parting, higher in front.
        Short => 0.016 + 0.016 * (1.0 - back(az)) * (1.0 - (q - 0.65).abs()) + 0.007 * (az + 0.8).sin() * q + wave(az, 0.0035),
        Curls => 0.03 + 0.012 * (1.0 - q),
        _ => 0.015 + 0.006 * (1.0 - q) + wave(az, 0.002),
    };
    let mut b = shell(Build::new(), pick(lod, [8, 5, 2]), pick(lod, [24, 12, 6]), line, thick, strand(lod));
    match p {
        Bun => {
            let p = MID + vec3(-0.135, 0.075, 0.0);
            b = b.ball(p, vec3(0.05, 0.05, 0.055), pick(lod, [8, 5, 3]) as u32, pick(lod, [10, 6, 4]) as u32, grey(0.92));
            if near { b = b.bar(p + vec3(0.03, -0.016, 0.0), p + vec3(0.014, -0.008, 0.0), 0.05, 0.051, 12, grey(0.6)); }
        }
        // Down the back to the shoulder blades.
        Long | UnderCapF => {
            let drop = if p == Long { 1.0 } else { 0.8 };
            let at = [(-0.16f32, -0.118f32, 0.012f32, 0.055f32), (-0.12, -0.112, 0.026, 0.085), (-0.03, -0.095, 0.034, 0.102), (0.06, -0.068, 0.044, 0.112), (0.15, -0.05, 0.06, 0.106), (0.21, -0.04, 0.05, 0.09)].map(|(y, x, rx, rz)| (0.2 + (y - 0.2) * drop, x, rx, rz));
            b = body(b, &at, pick(lod, [18, 9, 6]), 0.2, |r, k| grey(if near && k % 2 == 0 { 0.74 } else { 0.95 } * if r == 0 { 0.8 } else { 1.0 }));
        }
        Braid => {
            let (top, end) = (MID + vec3(-0.118, -0.045, 0.0), vec3(-0.155, -0.2, 0.0));
            let m = pick(lod, [7, 4, 3]);
            for k in 0..m { let t = k as f32 / (m - 1) as f32; b = b.ball(top.lerp(end, t) - Vec3::X * 0.02 * (t * PI).sin(), vec3(0.026, 0.2 / m as f32, 0.034 - 0.012 * t), pick(lod, [5, 3, 2]) as u32, pick(lod, [8, 5, 4]) as u32, grey(if k % 2 == 0 { 0.95 } else { 0.78 })); }
            b = b.bar(end, end - Vec3::Y * 0.035, 0.019, 0.02, pick(lod, [7, 4, 3]) as u32, Ink::lin(vec3(1.0, 0.5, 0.35), Mat::Matte)).bar(end - Vec3::Y * 0.033, end - Vec3::Y * 0.08, 0.018, 0.003, pick(lod, [6, 4, 3]) as u32, grey(0.9));
        }
        Curls => {
            let m = pick(lod, [44, 14, 0]);
            for k in 0..m {
                let az = k as f32 * 2.399_96;
                let th = (1.0 - 1.35 * (k as f32 + 0.5) / m as f32).clamp(-1.0, 1.0).acos();
                if th > line(az) - 0.08 { continue; }
                let d = dir(az, th);
                let r = if near { 0.031 } else { 0.052 } * (0.88 + 0.06 * (k * 7 % 5) as f32);
                b = b.ball(skull(d) + d * 0.026, Vec3::splat(r), pick(lod, [5, 3, 2]) as u32, pick(lod, [7, 5, 4]) as u32, grey(0.78 + 0.055 * (k % 5) as f32));
            }
        }
        _ => {}
    }
    open(b.mesh(), |p, _| 0.72 + 0.28 * smooth(0.0, 0.18, p.y))
}
/// A sailor's cap: a soft crown, a band and a peak.
fn cap(lod: u8) -> MeshData {
    let rows = pick(lod, [7, 4, 2]);
    let mut b = shell(Build::new(), rows, pick(lod, [20, 10, 6]), |az| 1.12 + 0.14 * (1.0 - az.cos()), |_, q| 0.018 + 0.02 * (1.0 - q) + 0.012 * (q * PI).sin(), |r, _| grey(if r + 1 >= rows { 0.7 } else { 0.97 }));
    let m = pick(lod, [8, 5, 2]);
    let rim = |k: usize, far: f32| { let a = -1.02 + 2.04 * k as f32 / m as f32; let (p, out, c) = (skull(dir(a, 1.12)), round(a), a.cos().max(0.0)); p + vec3(out.x * (0.012 + far * c), 0.007 - far * 0.34 * c, out.z * 0.014) };
    for k in 0..m {
        let (a, e, f, g) = (rim(k, 0.0), rim(k + 1, 0.0), rim(k + 1, 0.085), rim(k, 0.085));
        let d = Vec3::Y * -0.011;
        b.put_quad(e, f, g, a, grey(0.6));
        b.put_quad(a + d, g + d, f + d, e + d, grey(0.35));
        b.put_quad(f, f + d, g + d, g, grey(0.5));
    }
    if lod == 0 { b = b.ball(skull(Vec3::Y) + Vec3::Y * 0.038, vec3(0.012, 0.008, 0.012), 4, 8, grey(0.7)); }
    b.mesh()
}
fn beard(lod: u8) -> MeshData {
    let (w, h) = (pick(lod, [16, 8, 5]), pick(lod, [6, 4, 3]));
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f32 / w as f32 * 2.0 - 1.0, j as f32 / h as f32);
        let top = 1.86 - 0.36 * u.abs().powf(2.2) + 0.1 * (1.0 - (u * 3.2).abs()).max(0.0);
        let p = skull(dir(u * 1.62, top + (2.72 - 0.35 * u.abs() - top) * v));
        let full = (1.0 - u.abs().powi(6)) * (v * PI).sin().max(0.0).powf(0.45);
        p + (p - MID).normalize_or(Vec3::X) * (0.024 * full * (1.0 + 0.5 * v) - 0.006)
    };
    let (mut b, ink) = (Build::new(), strand(lod));
    let mut ids = vec![];
    for j in 0..=h { for i in 0..=w {
        let n = (at(i, (j + 1).min(h)) - at(i, j.saturating_sub(1))).cross(at((i + 1).min(w), j) - at(i.saturating_sub(1), j)).normalize_or(Vec3::X);
        ids.push(b.vert(at(i, j), if n.dot(at(i, j) - MID) < 0.0 { -n } else { n }, ink(j, i)));
    } }
    for j in 0..h { for i in 0..w { let k = |i: usize, j: usize| ids[j * (w + 1) + i]; b.index(k(i, j), k(i + 1, j), k(i + 1, j + 1)); b.index(k(i, j), k(i + 1, j + 1), k(i, j + 1)); } }
    // The moustache, parted over the smile.
    if lod < 2 { for s in [1.0f32, -1.0] {
        let line: Vec<Vec3> = (0..=4).map(|k| { let t = k as f32 / 4.0; skull(vec3(1.0, -0.34 - 0.16 * t * t, 0.4 * t * s).normalize()) + Vec3::X * 0.006 }).collect();
        b = pipe(b, &line, pick(lod, [6, 4, 3]) as u32, |t, _| 0.0105 - 0.006 * t, |_, _| grey(0.9));
    } }
    b.mesh()
}
/// A hand from its wrist, fingers easy: the right one's thumb in front and its palm inward. The left is its mirror.
fn hand(s: f32, lod: u8) -> MeshData {
    let i = grey(1.0);
    let t = pick(lod, [6, 4, 3]) as u32;
    Build::new().within(Mat4::from_scale(vec3(1.0, 1.0, s)), |b| {
        let mut b = body(b, &[(-0.098, 0.004, 0.036, 0.015), (-0.05, 0.004, 0.041, 0.019), (-0.015, 0.0, 0.029, 0.021), (0.02, 0.0, 0.025, 0.023)], pick(lod, [10, 6, 4]), 0.3, |_, _| i);
        if lod == 0 { for k in 0..4 {
            let (x, l) = (0.031 - 0.0185 * k as f32, [0.034, 0.04, 0.037, 0.028][k]);
            let mid = vec3(x * 0.97, -0.092 - l, -0.008);
            b = b.bar(vec3(x, -0.09, 0.0), mid, 0.0105, 0.0098, 6, i).bar(mid, vec3(x * 0.92, -0.094 - l * 1.72, -0.025), 0.0098, 0.0075, 6, i);
        } } else { b = b.bar(vec3(0.003, -0.085, -0.002), vec3(0.003, -0.155, -0.014), 0.03, 0.02, t + 1, i); }
        let knuckle = vec3(0.052, -0.075, -0.014);
        b.bar(vec3(0.03, -0.035, -0.004), knuckle, 0.013, 0.0115, t, i).bar(knuckle, vec3(0.053, -0.103, -0.018), 0.0115, 0.008, t, i)
    }).mesh()
}
/// The same hand shut round something: a handle, a spoke, a rung.
fn fist(s: f32, lod: u8) -> MeshData {
    let i = grey(1.0);
    let t = pick(lod, [6, 4, 3]) as u32;
    Build::new().within(Mat4::from_scale(vec3(1.0, 1.0, s)), |b| {
        let mut b = body(b, &[(-0.092, 0.004, 0.036, 0.015), (-0.05, 0.004, 0.041, 0.02), (-0.015, 0.0, 0.029, 0.021), (0.02, 0.0, 0.025, 0.023)], pick(lod, [10, 6, 4]), 0.3, |_, _| i);
        if lod == 0 { for k in 0..4 {
            let x = 0.033 - 0.0192 * k as f32;
            let p = [vec3(x, -0.086, 0.004), vec3(x, -0.108, -0.018), vec3(x, -0.094, -0.044), vec3(x, -0.066, -0.04)];
            for w in p.windows(2) { b = b.bar(w[0], w[1], 0.0112, 0.0108, 6, i); }
        } } else { b = b.ball(vec3(0.004, -0.085, -0.02), vec3(0.04, 0.032, 0.032), t, t + 2, i); }
        let knuckle = vec3(0.05, -0.062, -0.026);
        b.bar(vec3(0.03, -0.035, -0.004), knuckle, 0.013, 0.0115, t, i).bar(knuckle, vec3(0.026, -0.08, -0.052), 0.0115, 0.0095, t, i)
    }).mesh()
}
/// A boot about its ankle, 0.09 over the ground.
fn boot(lod: u8) -> MeshData {
    let n = pick(lod, [16, 9, 6]);
    let (sole, hide, dark) = (Ink::matte(0x2c2825), Ink::matte(0x7d5535), Ink::matte(0x5c3d26));
    let mut b = body(Build::new(), &[(-0.09, 0.056, 0.134, 0.047), (-0.084, 0.056, 0.141, 0.052), (-0.062, 0.056, 0.141, 0.052)], n, 0.25, |_, _| sole);
    b = body(b, &[(-0.064, 0.054, 0.134, 0.048), (-0.04, 0.05, 0.128, 0.049), (-0.012, 0.024, 0.094, 0.046), (0.018, 0.0, 0.062, 0.046), (0.07, -0.004, 0.054, 0.049), (0.12, -0.004, 0.06, 0.056), (0.122, -0.004, 0.05, 0.046)], n, 0.12, |r, _| if r >= 5 { dark } else { hide });
    if lod == 0 { for k in 0..4 { let (x, y) = (0.112 - 0.022 * k as f32, -0.012 + 0.021 * k as f32); b = b.bar(vec3(x, y, -0.024), vec3(x, y, 0.024), 0.0042, 0.0042, 4, Ink::matte(0xe0d3b8)); } }
    open(b.mesh(), |p, _| 0.7 + 0.3 * smooth(-0.09, 0.0, p.y))
}
