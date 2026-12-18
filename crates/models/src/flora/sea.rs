//! What grows on the bottom: weed, corals, sponges, anemones.
use super::tools::*;
use crate::shapes::{Build, Ink};
use fas_draw::{Mat, MeshData, hex};
use glam::{Mat4, Quat, Vec3, vec3};

fn by<T: Copy>(lod: u8, of: [T; 3]) -> T { of[lod.min(2) as usize] }
/// How tall each giant kelp is, foot to tip, for whoever fits them to the water's depth.
pub const KELP_TALL: [f32; 3] = [8.0, 11.5, 15.0];
/// Giant kelp: stalks from one holdfast, a float and a long blade at every joint, trailing over at the top.
pub fn kelp(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(3000 + v as u32);
    let v = v as usize % 3;
    let tall = KELP_TALL[v];
    let (st, bl) = (Tones::new(0x4a4418, 0x6f6624, 0x9b8c38), Tones::new(0x3a4416, 0x77792a, 0xc2ac48));
    let stalks = by(lod, [3, 2, 2]);
    let nodes = by(lod, [[27, 30, 32][v], [13, 13, 14][v], 4]);
    let sway = |y: f32| (y / tall).clamp(0.0, 1.0).powf(1.5);
    let mut b = Build::new();
    for k in 0..stalks {
        let a = k as f32 * TAU / stalks as f32 + l.r(-0.3, 0.3);
        let h = tall * if k == 0 { 1.06 } else { l.r(0.78, 1.0) };
        let (s1, s2) = (l.r(0.0, 6.0), l.r(0.35, 0.6));
        let o = round(a);
        let at = |t: f32| { let y = h * t; o * (0.12 + 0.09 * y) + vec3((y * s2 + s1).sin(), 0.0, (y * s2 * 0.8 + s1 * 1.7).cos()) * 0.64 * t.min(0.5) + Vec3::Y * (y - h * 0.06 * t * t * t) + o * 0.9 * smooth(0.8, 1.0, t) };
        let seg = by(lod, [5, 3, 1]);
        let line: Vec<Vec3> = (0..=seg).map(|s| at(s as f32 / seg as f32)).collect();
        b = tube(b, &line, 3, |_, _| by(lod, [0.036, 0.045, 0.07]), |q, k| Ink::lin(if k == 0 { st.tip } else { st.at(0.15 + 0.3 * k as f32) }, Mat::Weed).sway(sway(line[q].y)));
        for j in 0..nodes {
            let t = 0.1 + 0.9 * (j as f32 + l.f() * 0.5) / nodes as f32;
            let p = at(t);
            let an = j as f32 * 2.4 + a + l.r(-0.4, 0.4);
            let d = round(an);
            let long = l.r(1.05, 1.6) * (0.8 + 0.5 * t) * by(lod, [1.4, 1.8, 2.7]);
            let side = (round(an + 1.57) * (0.5 + 0.5 * l.f()) + Vec3::Y * 0.35).normalize();
            let lift = l.r(0.1, 0.55) + 0.35 * t;
            let tone = l.r(0.25, 0.7) + 0.2 * t;
            let up = |q: f32| p + d * (0.1 + long * q * 0.85) + Vec3::Y * long * (lift * q - 0.75 * q * q);
            // Its float is the swelling at its foot.
            let pts = [up(0.0), up(0.45), up(1.0)];
            let far = [pts[0], pts[2]];
            ribbon(&mut b, if lod >= 2 { &far } else { &pts }, side, |q| long * if q < 0.1 { by(lod, [0.07, 0.07, 0.11]) } else { 0.125 }, |q| (Vec3::Y + d * (q - 0.2) + side * 0.2).normalize(), |q| Ink::lin(bl.at(tone + 0.25 * q), Mat::Weed).sway((sway(p.y) + 0.12 * q).min(1.0)));
        }
    }
    if lod == 0 { for k in 0..6 { b = spur(b, &[Vec3::Y * 0.25, round(k as f32 * 1.05) * 0.42 - Vec3::Y * 0.1], 3, |_, _| 0.07, |_, _| Ink::lin(st.deep, Mat::Matte)); } }
    open(b.mesh(), |p, _| 0.5 + 0.5 * smooth(0.0, tall * 0.8, p.y))
}
/// Ribbons of seagrass: 24 triangles near, 4 far. 0.5 to 1 m.
pub fn seagrass(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(3100 + v as u32);
    let v = v as usize % 3;
    let tall = [0.6, 0.95, 0.45][v];
    let t = [Tones::new(0x1f5a36, 0x3c8a48, 0x8fb85a), Tones::new(0x2a6236, 0x4f9448, 0xa9be5e), Tones::new(0x20604a, 0x3f9268, 0x8cc08a)][v];
    let w = by(lod, [0.017, 0.03, 0.055]);
    let mut b = Build::new();
    for k in 0..by(lod, [8, 6, 4]) {
        let a = k as f32 * 2.4 + l.r(-0.3, 0.3);
        let o = round(a);
        let h = tall * l.r(0.7, 1.15);
        let lean = h * l.r(0.1, 0.4);
        let f = o * l.r(0.02, 0.16);
        let pts = [f - Vec3::Y * 0.02, f + o * lean * 0.25 + Vec3::Y * h * 0.6, f + o * lean + Vec3::Y * h];
        let far = [pts[0], pts[2]];
        ribbon(&mut b, if lod == 0 { &pts } else { &far }, round(a + 1.57 + l.r(-0.7, 0.7)), |q| w * (1.0 - 0.2 * q), |_| (Vec3::Y * 0.8 + o * 0.5).normalize(), |q| Ink::lin(t.at(0.1 + 0.8 * q), Mat::Weed).sway(q * q * 0.9));
    }
    open(b.mesh(), |p, _| 0.5 + 0.5 * smooth(0.0, tall * 0.6, p.y))
}
/// A thicket of antlers, 1.3 m across, its growing tips pale.
pub fn staghorn(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(3200 + v as u32);
    let t = [Tones::new(0x8f5a2c, 0xd08a45, 0xfbe3b4), Tones::new(0x5a3f8f, 0x9168cc, 0xe6d4fb), Tones::new(0x2f6d8c, 0x4fa3c4, 0xdaf4f7), Tones::new(0x8f3f55, 0xe0687a, 0xfdd9cf)][v as usize % 4];
    let ink = |n: usize| move |r: usize, _: usize| Ink::lin(if r + 1 >= n { t.tip } else { t.at(0.15 + 0.5 * r as f32 / n as f32) }, Mat::Matte);
    let mut b = Build::new();
    for k in 0..by(lod, [10, 8, 7]) {
        let a = k as f32 * 2.4 + v as f32;
        let q = (k as f32 / 10.0).sqrt();
        let d = (round(a) * (0.25 + q) + Vec3::Y * (1.15 - 0.5 * q)).normalize();
        let foot = round(a) * 0.12 * q - Vec3::Y * 0.05;
        let h = l.r(0.6, 0.9);
        let mid = foot + d * h * 0.55;
        let end = mid + (d + Vec3::Y * 0.5).normalize() * h * 0.45;
        b = match lod { 0 => spur(b, &[foot, mid, mid.lerp(end, 0.8), end], 4, |t, _| 0.056 * (1.0 - 0.45 * t), ink(4)), 1 => spur(b, &[foot, mid, end], 3, |t, _| 0.066 * (1.0 - 0.45 * t), ink(3)), _ => spur(b, &[foot, end], 4, |_, _| 0.085, ink(2)) };
        for j in 0..by(lod, [if k % 5 == 0 { 3 } else { 2 }, if k % 2 == 0 { 1 } else { 2 }, 0]) {
            let from = foot.lerp(mid, 0.5).lerp(end, 0.3 * j as f32);
            let e = from + (round(a + 1.9 * j as f32 - 1.6) * 0.8 + Vec3::Y * 0.7 + d * 0.3).normalize() * l.r(0.24, 0.4);
            b = if lod == 0 { spur(b, &[from, from.lerp(e, 0.72), e], 3, |t, _| 0.04 * (1.0 - 0.45 * t), ink(3)) } else { spur(b, &[from, e], 3, |_, _| 0.048, ink(2)) };
        }
    }
    open(b.mesh(), |p, _| 0.35 + 0.65 * smooth(0.0, 0.75, p.length()))
}
/// A dome grown in winding folds, 1.2 m across.
pub fn brain(v: u8, lod: u8) -> MeshData {
    let v = v as usize % 3;
    let t = [Tones::new(0x5f5a24, 0xa39a48, 0xe0d890), Tones::new(0x2f5f4a, 0x5f9f78, 0xbfe0b0), Tones::new(0x7a4a3a, 0xc07f5f, 0xf1cfa4)][v];
    let size = [vec3(0.62, 0.5, 0.62), vec3(0.75, 0.42, 0.68), vec3(0.5, 0.52, 0.5)][v];
    let s = v as f32 * 7.0;
    let fold = |d: Vec3| { let q = (d * 3.1 + vec3(wob(d * 3.0, s), wob(d * 3.0, s + 3.0), wob(d * 3.0, s + 6.0)) * 1.5) * 1.6; (q.x.sin() + q.y.sin() * 0.9 + q.z.sin()).abs() };
    let (pts, tris) = ico(by(lod, [OF_500, OF_180, 0]));
    let mut b = Build::new();
    let at: Vec<Option<u32>> = pts.iter().map(|d| {
        if d.y < -0.45 { return None; }
        let f = if lod == 0 { smooth(0.15, 0.8, fold(*d)) } else { 0.6 };
        let p = *d * size * (0.88 + 0.13 * f + 0.04 * wob(*d * 2.0, s)) + Vec3::Y * size.y * 0.32;
        Some(b.vert(p, (*d / size).normalize(), Ink::lin(t.at(0.05 + 0.75 * f) * (0.7 + 0.3 * smooth(-0.4, 0.4, d.y)), Mat::Matte)))
    }).collect();
    for q in tris { if let (Some(x), Some(y), Some(z)) = (at[q[0]], at[q[1]], at[q[2]]) { b.index(x, y, z); } }
    open(b.mesh(), |p, _| 0.55 + 0.45 * smooth(0.0, 0.4, p.y))
}
/// Flat plates on a short trunk, paling to their growing edge: 2.2 m across.
pub fn table(v: u8, lod: u8) -> MeshData {
    let v = v as usize % 3;
    let t = [Tones::new(0x4f4a24, 0x8c8240, 0xe0d48a), Tones::new(0x4a2c73, 0x7c54a8, 0xd7b2ec), Tones::new(0x8f3440, 0xd8606a, 0xfcc07a)][v];
    let (sides, rings) = (by(lod, [[18usize, 14, 24], [10, 8, 16], [6, 5, 10]])[v], by(lod, [[2usize, 2, 3][v], 1, 1]));
    let tiers: &[(f32, f32, f32, f32)] = [&[(0.05, 0.72, 0.0, 1.1), (-0.5, 0.4, 0.4, 0.55)][..], &[(0.0, 0.85, 0.05, 0.95), (0.45, 0.58, -0.35, 0.6), (-0.4, 0.36, 0.3, 0.6)][..], &[(0.0, 0.6, 0.0, 1.25)][..]][v];
    let mut b = Build::new();
    for (n, &(x, y, z, r)) in tiers.iter().enumerate() {
        if lod == 2 && n == 2 { break; }
        let s = n as f32 * 4.0 + v as f32;
        let rim = |a: f32| 0.1 * (a * 5.0 + s).sin() + 0.06 * (a * 11.0 + s * 2.0).sin();
        let foot = vec3(x * 0.25, -0.06, z * 0.25);
        let point = |q: f32, a: f32, under: bool| { let rr = r * q * (1.0 + rim(a) * q); vec3(x + rr * a.cos(), y + r * (0.05 * q + 0.09 * q.powi(4)) - if under { r * (0.2 * (1.0 - q).powf(1.5) + 0.025) } else { 0.0 }, z + rr * a.sin()) };
        for under in [false, true] {
            let rings = if under { 1 } else { rings };
            let grid: Vec<Vec<u32>> = (0..=rings).map(|i| (0..=sides).map(|k| {
                let (q, a) = (i as f32 / rings as f32, (k % sides) as f32 / sides as f32 * TAU);
                let nn = if under { (round(a) * 0.35 - Vec3::Y).normalize() } else { (Vec3::Y - round(a) * 0.35 * q * q).normalize() };
                let c = if under { t.deep * (0.45 + 0.3 * q) } else { t.at(0.25 + 0.75 * q * q + if k % 2 == 0 { 0.08 } else { -0.08 }) };
                b.vert(point(q, a, under), nn, Ink::lin(c, Mat::Matte))
            }).collect()).collect();
            for i in 0..rings { for k in 0..sides {
                let (p, q, r, u) = (grid[i][k], grid[i][k + 1], grid[i + 1][k + 1], grid[i + 1][k]);
                if under { b.index(p, u, r); if i > 0 { b.index(p, r, q); } } else { b.index(p, r, u); if i > 0 { b.index(p, q, r); } }
            } }
        }
        if lod < 2 { for k in 0..sides { let (a, e) = (k as f32 / sides as f32 * TAU, ((k + 1) % sides) as f32 / sides as f32 * TAU); b.put_quad(point(1.0, e, true), point(1.0, a, true), point(1.0, a, false), point(1.0, e, false), Ink::lin(t.tip, Mat::Matte)); } }
        if lod == 0 {
            let n = [8, 7, 38][v];
            for k in 0..n {
                let a = k as f32 * 2.4;
                let q = 0.2 + 0.74 * (k as f32 / n as f32).sqrt();
                let p = point(q, a, false);
                let c = [0, 1, 2].map(|j| p + round(a - j as f32 * TAU / 3.0) * r * 0.026);
                for j in 0..3 { b.put_tri(c[j], c[(j + 1) % 3], p + Vec3::Y * r * 0.06, Ink::lin(t.at(0.6 + 0.4 * q), Mat::Matte)); }
            }
        }
        if lod < 2 || n == 0 { b = tube(b, &[foot, vec3(x, y - r * 0.08, z)], by(lod, [6, 4, 3]), |q, _| r * (0.17 - 0.06 * q + 0.12 * q * q), |_, k| Ink::lin(t.deep * (0.6 + 0.1 * (k % 2) as f32), Mat::Matte)); }
    }
    open(b.mesh(), |p, n| if n.y < -0.2 { 0.4 } else { 0.65 + 0.35 * smooth(0.0, 0.5, p.y) })
}
/// A sea fan: one flat net of branches across the current (it faces +x), 1.4 m.
pub fn fan(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(3500 + v as u32);
    let v = v as usize % 3;
    let t = [Tones::new(0x5d2a7a, 0x9a4fc0, 0xe0a6f2), Tones::new(0x9a3a1e, 0xe06a32, 0xfdbb72), Tones::new(0x9c7a1e, 0xe0b83a, 0xfbe89a)][v];
    let r = [0.75, 0.6, 0.85][v];
    let sway = |p: Vec3| 0.55 * smooth(0.0, r * 1.9, p.y);
    let (n, w) = (by(lod, [9, 6, 4]), by(lod, [0.21, 0.3, 0.42]));
    let mut b = Build::new();
    // The web between, as ragged leaves of net; then the branches standing proud of it on both sides.
    for k in 0..n {
        let a = 0.28 + (std::f32::consts::PI - 0.56) * (k as f32 + 0.5) / n as f32 + l.r(-0.05, 0.05);
        let d = vec3(0.0, a.sin(), a.cos());
        let across = d.cross(Vec3::X);
        let h = r * 1.75 * (0.72 + 0.28 * a.sin()) * l.r(0.9, 1.08);
        let bulge = 0.1 * ((k * 5 % 3) as f32 - 1.0);
        let p = |q: f32, o: f32| Vec3::Y * 0.1 + d * h * q + across * o * h + Vec3::X * bulge * q;
        let nn = (Vec3::X + d * 0.3).normalize();
        let o = [(0.0, 0.0, 0.1), (0.55, w * 0.62, 0.35), (0.9, w * 0.55, 0.55), (1.0, 0.0, 0.7), (0.88, -w * 0.6, 0.55), (0.5, -w * 0.62, 0.35)].map(|(q, o, c)| b.vert(p(q, o), nn, Ink::lin(t.at(c), Mat::Weed).sway(sway(p(q, 0.0)))));
        for j in 1..5 { b.index(o[0], o[j], o[j + 1]); }
        if lod >= 2 { continue; }
        for side in [1.0f32, -1.0] {
            let up = Vec3::X * side * 0.016;
            let i = |q: f32| Ink::lin(t.at(0.75 + 0.25 * q), Mat::Weed).sway(sway(p(q, 0.0)));
            ribbon(&mut b, &[p(0.0, 0.0) + up, p(0.5, 0.012) + up, p(1.04, 0.0) + up], across * side, |q| 0.03 * (1.1 - q), |_| Vec3::X * side, i);
            if lod == 0 {
                for j in 0..8 {
                    let q = 0.25 + 0.085 * j as f32;
                    let s = if j % 2 == 0 { 1.0 } else { -1.0 };
                    ribbon(&mut b, &[p(q, 0.0) + up, p(q + 0.2, s * 0.13 * (0.6 + q)) + up], across * 0.8 + d * 0.3, |_| 0.012, |_| Vec3::X * side, i);
                }
            }
        }
    }
    tube(b, &[-Vec3::Y * 0.05, Vec3::Y * 0.16], by(lod, [6, 4, 3]), |q, _| 0.085 - 0.04 * q, |_, _| Ink::lin(t.deep, Mat::Matte)).mesh()
}
/// Tubes of sponge open at the top: 0 yellow, 1 violet vases, 2 a great ribbed barrel.
pub fn sponge(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(3600 + v as u32);
    let v = v as usize % 3;
    let t = [Tones::new(0x8f5a10, 0xe0a220, 0xfbe07a), Tones::new(0x5c3a86, 0x9a68cc, 0xe3bdf4), Tones::new(0x5a2418, 0x9c4a32, 0xd99270)][v];
    let tubes: &[(f32, f32, f32, f32)] = [&[(0.0, 0.0, 1.05, 0.12), (0.2, 0.1, 0.8, 0.11), (-0.17, 0.14, 0.66, 0.11), (0.02, -0.22, 0.5, 0.1), (-0.24, -0.12, 0.36, 0.09), (0.3, -0.16, 0.3, 0.08)][..], &[(0.08, 0.0, 1.1, 0.16), (-0.28, 0.16, 0.7, 0.12), (0.1, 0.36, 0.45, 0.09)][..], &[(0.0, 0.0, 1.05, 0.48)][..]][v];
    let (sides, n) = (by(lod, [[7u32, 11, 12], [4, 5, 6], [3, 3, 4]])[v], by(lod, [[2usize, 3, 5], [1, 2, 3], [1, 1, 1]])[v]);
    let prof = |q: f32| match v { 0 => 0.85 + 0.25 * q * q, 1 => 0.55 + 1.1 * q.powf(1.6), _ => 0.78 + 0.5 * (q * 2.4).sin() };
    let mut b = Build::new();
    for (k, &(x, z, h, r)) in tubes.iter().enumerate() {
        if lod >= 2 && k > 2 { break; }
        let line: Vec<_> = (0..=n).map(|j| { let q = j as f32 / n as f32; v2(r * prof(q), -0.04 + (h + 0.04) * q) }).chain(by(lod, [&[(0.76f32, 1.01f32), (0.6, 0.6), (0.0, 0.55)][..], &[(0.7, 0.96), (0.0, 0.7)][..], &[(0.0, 0.8)][..]]).iter().map(|&(x, y)| v2(r * prof(1.0) * x, h * y))).collect();
        let deep = line.len() - by(lod, [2, 1, 1]);
        let (s, c) = (l.r(0.0, 9.0), l.r(-0.08, 0.08));
        let ribbed = v == 2;
        let m = turned(Build::new(), &line, if ribbed { sides * 2 } else { sides }, |a, y| if ribbed { 1.0 + if lod == 0 { 0.07 * (a * sides as f32).cos() } else { 0.0 } } else { 1.0 + 0.05 * (a * 3.0 + y * 6.0 + s).sin() }, |q, k| {
            Ink::lin(if q >= deep { t.deep * 0.35 } else if q >= n { t.tip } else { t.at(0.22 + 0.45 * q as f32 / n as f32 + c - if ribbed && k % 2 == 1 { 0.25 } else { 0.0 }) }, Mat::Matte)
        }).mesh();
        let turn = Quat::from_rotation_arc(Vec3::Y, (vec3(x, 0.0, z) * 0.35 + Vec3::Y).normalize());
        b = b.join(&m, Mat4::from_rotation_translation(turn, vec3(x, 0.0, z) * 0.8));
    }
    grounded(b.mesh(), 0.5, 0.5)
}
/// An anemone: 0 magenta with green-gold arms, 1 violet-tipped, 2 the plumose kind, white, of cold water. 0.7 m.
pub fn anemone(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(3700 + v as u32);
    let v = v as usize % 3;
    let body = [Tones::new(0x7a1c40, 0xc83a6a, 0xf08aa8), Tones::new(0x7a4a2c, 0xc07a4a, 0xe8b48a), Tones::new(0xb0a48e, 0xe8dfcc, 0xfbf7ec)][v];
    let arm = [Tones::new(0x5f7030, 0xa8b45c, 0xf0f0b0), Tones::new(0x7f8a50, 0xc3c88a, 0xc86ae0), Tones::new(0xc9bfa8, 0xf4eee0, 0xffffff)][v];
    let (h, r) = ([0.22, 0.18, 0.5][v], [0.2, 0.22, 0.13][v]);
    let mut b = turned(Build::new(), &[v2(r * 1.15, -0.03), v2(r * 0.88, h * 0.4), v2(r * 1.1, h), v2(0.0, h * 1.04)], by(lod, [10, 6, 4]), |a, _| 1.0 + 0.04 * (a * 6.0).cos(), |q, k| Ink::lin(body.at(0.25 + 0.2 * q as f32 + 0.1 * (k % 2) as f32), Mat::Weed).sway([0.0, 0.05, 0.12, 0.12][q.min(3)]));
    let n = by(lod, [44, 18, 6]);
    let w = by(lod, [0.019, 0.034, 0.06]);
    for k in 0..n {
        let q = ((k as f32 + 0.5) / n as f32).sqrt();
        let a = k as f32 * 2.4;
        let o = round(a);
        let foot = o * r * q + Vec3::Y * h;
        let long = [0.34, 0.4, 0.2][v] * l.r(0.8, 1.15);
        let d = (o * (0.25 + 0.95 * q) + Vec3::Y * (1.1 - 0.6 * q)).normalize();
        let mid = foot + d * long * 0.55;
        let tip = mid + (d + Vec3::Y * 0.5 + o * l.r(-0.3, 0.2)).normalize() * long * 0.5;
        let near = [foot, mid, tip, tip + (tip - mid) * 0.12];
        let far = [foot, tip];
        ribbon(&mut b, if lod == 0 { &near } else { &far }, round(a + 1.57), |q| w * (1.0 - 0.25 * q), |_| (d + Vec3::Y).normalize(), |q| Ink::lin(arm.at(0.15 + 0.9 * q * q), Mat::Weed).sway(0.12 + 0.6 * q));
    }
    open(b.mesh(), |p, _| 0.45 + 0.55 * smooth(0.05, h + 0.2, p.y))
}
/// What a player plants on a reef: a finger of staghorn wired to a small round of stone.
pub fn frag() -> MeshData {
    let t = Tones::new(0xa8483f, 0xf2737f, 0xfde0c8);
    let mut b = Build::new().drum(-Vec3::Y * 0.01, 0.11, 0.05, 10, Ink::matte(0xa9a294));
    for (a, d, h) in [(0.0f32, 0.0f32, 0.3f32), (0.6, 0.5, 0.2), (2.6, 0.6, 0.17), (4.4, 0.55, 0.22)] {
        let p = Vec3::Y * (0.04 + d * 0.12);
        let e = p + (round(a) * d * 1.2 + Vec3::Y).normalize() * h;
        b = pipe(b, &[p, p.lerp(e, 0.8), e], 6, |q, _| 0.024 * (1.0 - 0.4 * q), |r, _| Ink::lin([t.deep, t.face, t.tip][r.min(2)], Mat::Matte));
    }
    for a in 0..8 { let w = |a: i32| round(a as f32 * 0.785) * 0.04 + Vec3::Y * 0.062; b = b.bar(w(a), w(a + 1), 0.005, 0.005, 3, Ink::lin(hex(0xd9d4c4), Mat::Metal)); }
    grounded(b.mesh(), 0.7, 0.15)
}
