//! What lies and grows low: grass, ferns, flowers, stones, ice, and what the tide leaves.
use super::tools::*;
use crate::shapes::{Build, Ink};
use fas_draw::{Mat, MeshData, hex};
use glam::{EulerRot, Mat4, Quat, Vec3, vec3};

/// Picks by coarseness, the last for any past it.
fn by<T: Copy>(lod: u8, of: [T; 3]) -> T { of[lod.min(2) as usize] }
/// A tuft. Thousands are drawn: 27 triangles near, 8 mid, 4 far. 0 and 1 meadow, 2 broad and lush, 3 marram with seed heads, 4 dry.
pub fn grass(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(1000 + v as u32);
    let v = v as usize % 5;
    let (tall, wide, spread) = [(0.42, 0.016, 0.16), (0.6, 0.017, 0.2), (0.38, 0.03, 0.17), (0.78, 0.013, 0.2), (0.5, 0.013, 0.2)][v];
    let t = [Tones::new(0x2f5a26, 0x558a35, 0xa9b956), Tones::new(0x35602a, 0x639639, 0xbcc363), Tones::new(0x235a28, 0x43853a, 0x8fb24e), Tones::new(0x52603a, 0x8a965a, 0xd6c387), Tones::new(0x6e6436, 0xa8985a, 0xdcca8c)][v];
    let (n, fat) = (by(lod, [9, 8, 4]), by(lod, [1.0, 1.9, 4.0]));
    let mut b = Build::new();
    for k in 0..n {
        let a = k as f32 * 2.4 + l.r(-0.3, 0.3);
        let o = round(a);
        let h = tall * l.r(0.7, 1.15);
        let lean = h * l.r(0.22, 0.6);
        let foot = o * spread * l.r(0.05, 0.75);
        let side = round(a + 1.57 + l.r(-0.6, 0.6));
        let n = (Vec3::Y + o * 0.35).normalize();
        let ink = |q: f32| Ink::lin(t.at(0.08 + 0.92 * q) * (0.92 + 0.16 * ((k * 7 % 5) as f32 / 4.0)), Mat::Leaf).sway(q * q);
        if lod == 0 {
            ribbon(&mut b, &[foot - Vec3::Y * 0.03, foot + o * lean * 0.3 + Vec3::Y * h * 0.62, foot + o * lean + Vec3::Y * h], side, |q| wide * (1.0 - 0.35 * q), |_| n, ink);
        } else {
            ribbon(&mut b, &[foot, foot + o * lean * 0.8 + Vec3::Y * h], side, |_| wide * fat, |_| n, ink);
        }
    }
    if v == 3 && lod == 0 {
        for k in 0..2 {
            let a = k as f32 * 2.9 + 0.6;
            let p = round(a) * 0.12 + Vec3::Y * 0.5;
            ribbon(&mut b, &[p, p + round(a) * 0.1 + Vec3::Y * 0.4], round(a + 1.57), |_| 0.02, |_| Vec3::Y, |_| Ink::new(0xe2cf93, Mat::Leaf).sway(1.0));
        }
    }
    open(b.mesh(), |p, _| 0.5 + 0.5 * smooth(0.0, tall * 0.6, p.y))
}
/// Ferns: 0 and 1 shuttlecocks, 2 bracken, 3 a small tree fern.
pub fn fern(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(1100 + v as u32);
    let v = v as usize % 4;
    let (n, long, up, stem) = [(11, 0.85, 1.1, 0.0), (9, 1.15, 0.95, 0.0), (7, 1.0, 0.85, 0.03), (13, 1.5, 0.9, 1.5)][v];
    let t = [Tones::new(0x23521f, 0x4a8a34, 0x9dbb50), Tones::new(0x1f5226, 0x3d8238, 0x8bb04a), Tones::new(0x41602a, 0x759443, 0xc2b65e), Tones::new(0x1f4f25, 0x3f8036, 0x90b24a)][v];
    let n = by(lod, [n, n * 2 / 3, 4]);
    let mut b = Build::new();
    if stem > 0.5 {
        let s = Tones::new(0x3a2a1e, 0x58402e, 0x7a5e45);
        let m = by(lod, [6, 2, 1]);
        b = pipe(b, &(0..=m).map(|k| Vec3::Y * ((stem + 0.11) * k as f32 / m as f32 - 0.05)).collect::<Vec<_>>(), by(lod, [7, 4, 3]), |t, _| 0.13 - 0.04 * t, |r, k| Ink::lin(s.at(if (r + k) % 2 == 0 { 0.2 } else { 0.8 }), Mat::Matte));
    }
    for k in 0..n {
        let a = k as f32 * 2.4 + l.r(-0.2, 0.2);
        let q = k as f32 / n as f32;
        let size = long * l.r(0.85, 1.12) * (1.0 - 0.35 * q);
        frond(&mut b, &mut l, &Frond { from: Vec3::Y * stem + round(a) * 0.04, a, up: up - 0.35 + 0.5 * q, bow: 1.35, long: size, wide: size * [0.23, 0.23, 0.36, 0.23][v], pairs: by(lod, [9, 4, 2]), fold: 0.3, rake: 0.35, tones: t, mat: Mat::Leaf, sway: (0.0, 0.7), rib: 0 });
    }
    if lod == 0 {
        for k in 0..3 {
            let a = k as f32 * 2.1;
            let p = Vec3::Y * stem;
            ribbon(&mut b, &[p, p + Vec3::Y * long * 0.3 + round(a) * 0.05, p + Vec3::Y * long * 0.42 + round(a) * 0.12, p + Vec3::Y * long * 0.36 + round(a) * 0.16], round(a + 1.57), |_| 0.014, |_| Vec3::Y, |q| Ink::lin(t.tip * (0.8 + 0.2 * q), Mat::Leaf).sway(0.3 * q));
        }
    }
    open(b.mesh(), |p, _| 0.4 + 0.6 * smooth(0.0, long * 0.8, vec3(p.x, (p.y - stem).max(0.0), p.z).length()))
}
/// Flowers over a low mat of leaves: 0 daisies and buttercups, 1 thrift, 2 bluebells, 3 poppies.
pub fn flowers(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(1200 + v as u32);
    let v = v as usize % 4;
    let t = [Tones::new(0x2f5f2a, 0x5a9038, 0xa3b956), Tones::new(0x3a5a34, 0x5f8446, 0x99ac68), Tones::new(0x255a2c, 0x468538, 0x86ad4c), Tones::new(0x3f6030, 0x72904a, 0xb2b565)][v];
    let h = [0.3, 0.2, 0.36, 0.42][v];
    let mut b = Build::new();
    let mats = by(lod, [18, 9, 5]);
    for k in 0..mats {
        let a = k as f32 * 2.4;
        let p = round(a) * 0.5 * (k as f32 / mats as f32).sqrt();
        let d = round(a + l.r(-1.0, 1.0));
        let s = l.r(0.16, 0.26) * by(lod, [1.0, 1.5, 2.3]);
        leaf(&mut b, p, d * s * 0.6 + Vec3::Y * s, round(a + 1.5) * s * 0.17, (Vec3::Y + d * 0.3).normalize(), Ink::lin(t.at(0.15), Mat::Leaf), Ink::lin(t.at(l.r(0.5, 0.95)), Mat::Leaf).sway(0.35));
    }
    let heads = [[0xf5f2e6u32, 0xf6cf3c], [0xe7709f, 0xf2a2bf], [0x5a62c9, 0x8a86e0], [0xe23c22, 0xf2683a]][v];
    let eye = hex([0xf0b429, 0xd2507f, 0x5a62c9, 0x2b1d1a][v]);
    for k in 0..by(lod, [13, 9, 5]) {
        let a = k as f32 * 2.4 + 1.1;
        let p = round(a) * 0.48 * ((k as f32 + 0.3) / 13.0).sqrt() * by(lod, [1.0, 1.15, 1.5]);
        let top = p + round(a + 0.5) * 0.04 + Vec3::Y * h * l.r(0.75, 1.15);
        let c = hex(heads[if k % 3 == 0 { 1 } else { 0 }]);
        let n = (Vec3::Y + round(a) * 0.35).normalize();
        let r = [0.045, 0.034, 0.03, 0.05][v] * by(lod, [1.0, 1.45, 2.1]);
        if lod == 0 { ribbon(&mut b, &[p, top], round(a + 1.0), |_| 0.005, |_| Vec3::Y, |q| Ink::lin(t.face, Mat::Leaf).sway(0.5 * q)); }
        if v == 2 && lod == 0 {
            for j in 0..3 {
                let q = top - Vec3::Y * 0.055 * j as f32 + round(a + j as f32 * 2.0) * 0.022;
                leaf(&mut b, q, -Vec3::Y * 0.05 + round(a) * 0.01, round(a + 1.3) * 0.02, round(a + j as f32 * 2.0), Ink::lin(c * 0.75, Mat::Leaf).sway(0.5), Ink::lin(c, Mat::Leaf).sway(0.5));
            }
            continue;
        }
        let sides = by(lod, [6, 4, 3]);
        let side = n.any_orthonormal_vector();
        let up = n.cross(side);
        let ce = b.vert(top + n * 0.004, n, Ink::lin(if lod == 0 { eye } else { c }, Mat::Leaf).sway(0.5));
        let rim: Vec<u32> = (0..sides).map(|j| { let (s, q) = (j as f32 / sides as f32 * TAU).sin_cos(); b.vert(top + (side * q + up * s) * r + n * r * 0.35, n, Ink::lin(c * if j % 2 == 0 { 1.0 } else { 0.86 }, Mat::Leaf).sway(0.5)) }).collect();
        for j in 0..sides { b.index(ce, rim[j], rim[(j + 1) % sides]); }
    }
    open(b.mesh(), |p, _| 0.55 + 0.45 * smooth(0.0, 0.2, p.y))
}

const GRANITE: [(u32, u32, u32); 5] = [(0x4f4a44, 0x807a70, 0xb3ada3), (0x55504c, 0x8c847a, 0xbdb4a6), (0x4a4a48, 0x777873, 0xa9aaa2), (0x5d5145, 0x93836f, 0xc2b196), (0x474b50, 0x747a7e, 0xa5abae)];
const LICHEN: u32 = 0xc7cc99;
fn shifted(mut s: Solid, o: Vec3) -> Solid { for p in &mut s.0 { *p += o; } s }
/// About 1.6 m across and 1.1 m high, set a little into the ground.
pub fn boulder(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(1300 + v as u32 * 13);
    let size = [vec3(0.95, 0.75, 0.8), vec3(0.8, 0.95, 0.75), vec3(1.15, 0.55, 0.9), vec3(0.85, 0.7, 0.85), vec3(0.75, 0.8, 0.95)][v as usize % 5];
    let g = GRANITE[v as usize % 5];
    let t = Tones::new(g.0, g.1, g.2);
    let s = shifted(stone(&mut l, by(lod, [2, 1, 0]), 10, 0.6, 0.07, size), Vec3::Y * size.y * 0.5);
    let mut b = solid(Build::new(), &s, 24.0, rocky(t, Some(hex(LICHEN)), v as f32 * 3.0, size.y * 1.5, Mat::Matte));
    if v % 2 == 1 && lod < 2 {
        let s = shifted(stone(&mut l, 1 - lod as u32, 7, 0.6, 0.06, size * 0.42), vec3(size.x * 0.95, size.y * 0.16, size.z * 0.4));
        b = solid(b, &s, 24.0, rocky(t, Some(hex(LICHEN)), v as f32 * 3.0 + 1.0, size.y, Mat::Matte));
    }
    grounded(b.mesh(), 0.5, 0.4)
}
pub fn pebbles(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(1400 + v as u32);
    let mut b = Build::new();
    let hues = [0x8b8478, 0xa79c8a, 0x6c6a68, 0xc3b8a2, 0x7d6a5c, 0x9aa0a0];
    for k in 0..by(lod, [7, 4, 4]) {
        let r = l.r(0.05, 0.12) * by(lod, [1.0, 1.2, 1.2]);
        let p = round(k as f32 * 2.4) * 0.4 * (k as f32 / 7.0).sqrt();
        let mut s = stone(&mut l, 0, 3, 0.75, 0.05, vec3(r, r * 0.55, r * 0.8));
        for q in &mut s.0 { *q = Quat::from_rotation_y(k as f32) * *q + p + Vec3::Y * r * 0.25; }
        let c = hex(hues[(k as usize + v as usize * 2) % 6]);
        b = solid(b, &s, 40.0, |_, n| Ink::lin(c * (0.8 + 0.25 * n.y), Mat::Matte));
    }
    grounded(b.mesh(), 0.5, 0.06)
}
/// A bleached trunk the sea has thrown up, 2 to 3 m, its roots or the stump of a bough still on it.
pub fn driftwood(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(1500 + v as u32);
    let v = v as usize % 3;
    let (long, r) = ([2.6, 1.9, 3.2][v], [0.14, 0.1, 0.17][v]);
    let t = Tones::new(0x998c78, 0xc7bda8, 0xe9e2d4);
    let h = long * 0.5;
    let ink = |s: f32| move |q: usize, k: usize| Ink::lin(t.at(0.5 + 0.35 * wob(vec3(q as f32 * 0.4, k as f32 * 2.6, 0.0), s) + if k % 2 == 0 { 0.12 } else { -0.14 }), Mat::Matte);
    let line = curve(&[vec3(-h, r * 0.8, 0.1), vec3(-h * 0.3, r * 0.85, -0.12), vec3(h * 0.4, r * 1.1, 0.08), vec3(h, r * [1.0, 2.6, 1.4][v], 0.3)], by(lod, [4, 1, 1]));
    let mut b = pipe(Build::new(), &line, by(lod, [8, 4, 4]), |t, a| r * (1.05 - 0.6 * t) * (1.0 + 0.1 * (a * 3.0).sin()), ink(v as f32));
    for k in 0..by(lod, [5usize, 2, 2]) {
        let root = v != 1 && k < 3;
        let from = if root { vec3(-h + 0.08, r * 0.8, 0.1) } else { line[(line.len() * (2 + k % 2) / 4).min(line.len() - 1)] };
        let a = k as f32 * 2.0 + 0.5;
        let d = if root { vec3(-0.5, 0.45 + 0.4 * a.sin(), a.cos()) } else { vec3(0.5, 0.75, a.cos() * 0.8) }.normalize();
        let q = l.r(0.28, 0.55);
        b = spur(b, &[from, from + d * q * 0.55, from + d * q + vec3(0.0, 0.07, 0.05)], by(lod, [5, 3, 3]), |t, _| r * 0.42 * (1.0 - 0.6 * t), ink(a));
    }
    grounded(b.mesh(), 0.55, 0.15)
}
/// Rocks standing in the sea's edge: dark and wet below, a tide line of weed, pale above. 3 to 7 m; they go 1.5 m or more under the origin.
pub fn sea_rock(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(1600 + v as u32 * 7);
    let v = v as usize % 4;
    let size = [vec3(2.2, 2.0, 1.8), vec3(1.7, 3.6, 1.5), vec3(3.4, 1.5, 2.3), vec3(1.3, 4.6, 1.6)][v];
    let t = Tones::new(0x45423f, 0x78736b, 0xb0a99d);
    let masses = [(Vec3::ZERO, 1.0f32), (vec3(size.x * 0.85, -size.y * 0.35, size.z * 0.4), 0.55), (vec3(-size.x * 0.6, -size.y * 0.3, -size.z * 0.65), 0.5)];
    let mut b = Build::new();
    for (k, (o, q)) in masses.into_iter().enumerate() {
        if k > 0 && lod >= 2 { break; }
        let s = shifted(stone(&mut l, if k == 0 { by(lod, [2, 1, 1]) } else { by(lod, [1, 1, 0]) }, 11, 0.58, 0.1, size * q), o + Vec3::Y * (size.y * 0.8 - 1.2));
        let dry = rocky(t, Some(hex(LICHEN)), k as f32 * 4.0 + v as f32, size.y * 1.5, Mat::Matte);
        b = solid(b, &s, 24.0, |p, n| {
            let tide = p.y + 0.25 * wob(p * 1.1, 2.0);
            if tide < 0.15 { Ink::lin(hex(0x2f3a2c).lerp(hex(0x4a4a33), 0.5 + 0.5 * wob(p * 2.0, 5.0)), Mat::Sheen) } else if tide < 0.6 { Ink::lin(dry(p, n).color * 0.5, Mat::Sheen) } else { dry(p, n) }
        });
    }
    open(b.mesh(), |p, n| 0.72 + 0.28 * smooth(-0.5, 1.5, p.y + n.y))
}
/// Six-sided columns standing shoulder to shoulder, broken at different heights: up to 3.4 m.
pub fn basalt(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(1700 + v as u32);
    let (rings, r) = (by(lod, [2i32, 1, 1]), by(lod, [0.42, 0.7, 0.75]));
    let sides = by(lod, [6usize, 6, 4]);
    let t = Tones::new(0x2c2c30, 0x4a4a4e, 0x7d7c7a);
    let tall = [3.4, 2.0, 2.7][v as usize % 3];
    let cut = if lod == 0 { 0.05 } else { 0.0 };
    let rim = if lod == 0 { 0.9 } else { 1.0 };
    let mut b = Build::new();
    for q in -rings..=rings {
        for s in -rings..=rings {
            if (q + s).abs() > rings { continue; }
            let c = vec3(r * 1.72 * (q as f32 + s as f32 * 0.5), 0.0, r * 1.5 * s as f32);
            let far = c.length() / (r * 1.75 * rings as f32);
            let h = tall * (1.05 - 0.7 * far * far) * l.r(0.72, 1.1);
            if h < 0.25 { continue; }
            let lean = vec3(l.r(-0.04, 0.04), 0.0, l.r(-0.04, 0.04)) * h;
            let (top, face) = (t.at(l.r(0.65, 1.0)), l.r(0.2, 0.55));
            let p = |k: usize, y: f32, f: f32| c + round((k as f32 + 0.5) / sides as f32 * TAU) * r * f + Vec3::Y * y + lean * (y / h);
            for k in 0..sides {
                let i = |m: f32| Ink::lin(t.at(face + 0.12 * (k % 3) as f32) * m, Mat::Matte);
                let (d, e) = (k + 1, k);
                // A face no taller neighbour hides: those turned to the middle of the stack are mostly shut in.
                b.put_quad(p(d, -0.3, 1.0), p(e, -0.3, 1.0), p(e, h - cut, 1.0), p(d, h - cut, 1.0), i(1.03));
                if cut > 0.0 { b.put_quad(p(d, h - cut, 1.0), p(e, h - cut, 1.0), p(e, h, rim), p(d, h, rim), Ink::lin(t.tip * 1.1, Mat::Matte)); }
                b.put_tri(c + lean + Vec3::Y * h, p(d, h, rim), p(e, h, rim), Ink::lin(top, Mat::Matte));
            }
        }
    }
    grounded(b.mesh(), 0.45, 1.3)
}
/// A smoker on the deep floor: crusted chimneys, dark, with sulphur at their mouths and a glow within, and tube worms at their feet. 2 to 5 m.
pub fn vent(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(1800 + v as u32);
    let t = Tones::new(0x241f20, 0x4a3f3b, 0x8d7a5e);
    let stacks: &[(f32, f32, f32, f32)] = [&[(0.0, 0.0, 4.6, 0.55), (0.9, 0.4, 2.6, 0.4), (-0.6, 0.8, 1.7, 0.35)][..], &[(0.0, 0.0, 3.0, 0.7), (-0.9, -0.3, 2.2, 0.42)][..], &[(0.8, 0.1, 3.4, 0.45), (0.0, 0.0, 2.2, 0.45), (0.2, -0.9, 1.4, 0.35), (-0.7, 0.4, 1.1, 0.3)][..]][v as usize % 3];
    let (n, sides) = (by(lod, [5usize, 2, 1]), by(lod, [8, 5, 4]));
    let mut b = Build::new();
    for (k, &(x, z, h, r)) in stacks.iter().enumerate() {
        if lod >= 2 && k > 1 { break; }
        let s = k as f32 * 5.0 + v as f32;
        let wide = l.r(0.7, 1.2);
        let line: Vec<_> = (0..=n).map(|j| { let q = j as f32 / n as f32; v2(r * (wide * (1.0 - q).powi(3) + 1.0 - 0.45 * q) * if j % 2 == 1 && lod == 0 { 1.14 } else { 1.0 }, -0.2 + (h + 0.2) * q) }).chain([v2(r * 0.38, h + 0.02), v2(0.0, h - r * 0.7)]).collect();
        let m = line.len();
        b = b.within(put(vec3(x, 0.0, z)), |b| turned(b, &line, sides, |a, y| if y > h - 0.1 { 1.0 } else { 1.0 + 0.16 * wob(vec3(a.cos() * 2.0, y * 1.7, a.sin() * 2.0), s) }, |q, k| {
            if q + 1 >= m { return Ink::new(0xff6a1e, Mat::Glow); }
            let up = (q as f32 / n as f32).min(1.0);
            Ink::lin(t.at(0.25 + 0.3 * wob(vec3(k as f32 * 1.3, q as f32 * 1.1, s), 2.0)).lerp(hex(0xd9b84a), smooth(0.72, 1.0, up) * 0.75), Mat::Matte)
        }));
    }
    if lod == 0 {
        for k in 0..7 {
            let a = k as f32 * 2.4;
            let p = round(a) * l.r(1.1, 1.9);
            let h = l.r(0.35, 0.8);
            b = rod(b, p - Vec3::Y * 0.05, p + Vec3::Y * h + round(a) * 0.08, 0.042, 3, Ink::matte(0xe8e0d0));
            b = b.ball(p + Vec3::Y * (h + 0.06) + round(a) * 0.08, vec3(0.06, 0.12, 0.06), 2, 4, Ink::new(0xc9302a, Mat::Weed).sway(0.15));
        }
    }
    grounded(b.mesh(), 0.55, 1.0)
}
/// One squared, tapering, weathered slab of the old stones, its middle at `m`. With `glow`, two carved bands that light.
fn slab(b: Build, l: &mut Luck, m: Mat4, half: Vec3, glow: bool, seed: f32, sub: u32) -> Build {
    let t = Tones::new(0x565a62, 0x80858f, 0xb0b5ba);
    let mut s = stone(l, sub, 0, 1.0, 0.0, Vec3::ONE);
    for p in &mut s.0 {
        let c = *p / p.abs().max_element();
        *p = c.lerp(p.normalize(), 0.18) * half * (1.0 + 0.05 * wob(c * 2.0, seed));
        if p.y > 0.0 { let k = 1.0 - 0.24 * p.y / half.y; p.x *= k; p.z *= k; }
    }
    b.within(m, |b| {
        let mut b = solid(b, &s, 30.0, |p, n| { let q = (p.y / half.y + 1.0) * 0.5; let i = rocky(t, Some(hex(LICHEN)), seed, half.y, Mat::Matte)(p + Vec3::Y * half.y, n); Ink { color: i.color * (0.75 + 0.25 * q), ..i } });
        if glow {
            for y in [0.3f32, -0.36] {
                let k = if y > 0.0 { 1.0 - 0.24 * y } else { 1.0 };
                let (w, d, c) = (half.x * k * 0.97, half.z * k * 0.97, half.y * 0.018);
                let (x, z, up) = (Vec3::X, Vec3::Z, Vec3::Y * c);
                for (out, side, far, wide) in [(z, x, d, w), (-z, -x, d, w), (x, -z, w, d), (-x, z, w, d)] { let (m, s) = (out * (far + 0.07) + Vec3::Y * half.y * y, side * wide * 0.5); b.put_quad(m - s - up, m + s - up, m + s + up, m - s + up, Ink::new(0x4ff0d2, Mat::Glow)); }
            }
        }
        b
    })
}
/// The old stones: 0 whole, cut with two bands that glow, 1 leaning and broken, 2 a pair with a lintel. Whole, 5.6 m.
pub fn standing(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(1900 + v as u32);
    let sub = by(lod, [2, 1, 0]);
    let mut b = Build::new();
    match v % 3 {
        0 => b = slab(b, &mut l, put(Vec3::Y * 2.5), vec3(0.75, 3.1, 0.5), true, 1.0, sub),
        1 => {
            b = slab(b, &mut l, Mat4::from_rotation_translation(Quat::from_rotation_z(0.16), vec3(-0.2, 1.5, 0.0)), vec3(0.8, 2.0, 0.52), false, 4.0, sub);
            b = slab(b, &mut l, Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YZX, 0.5, 1.5, 0.1), vec3(-2.0, 0.35, 0.7)), vec3(0.6, 1.1, 0.45), false, 6.0, sub);
        }
        _ => {
            for x in [-1.45f32, 1.45] { b = slab(b, &mut l, put(vec3(0.0, 2.3, x)), vec3(0.55, 2.8, 0.7), true, 8.0 + x, sub); }
            b = slab(b, &mut l, Mat4::from_rotation_translation(Quat::from_rotation_x(1.57), vec3(0.0, 5.35, 0.1)), vec3(0.6, 2.35, 0.42), false, 11.0, sub);
        }
    }
    grounded(b.mesh(), 0.55, 1.2)
}

fn icy() -> Tones { Tones::new(0x5fa3cf, 0xbfe0f0, 0xf4fafd) }
/// Ice: clear blue in its hollows and at its foot, white where it faces the sky.
pub fn frozen(blue: f32, high: f32, seed: f32) -> impl Fn(Vec3, Vec3) -> Ink {
    let t = icy();
    move |p, n| Ink::lin(t.at(0.5 + 0.35 * n.y + 0.3 * (p.y / high - blue) + 0.1 * wob(p * 3.0 / high, seed)), Mat::Sheen)
}
/// One crystal of ice: flat sides, a chisel point.
pub fn spike(b: &mut Build, a: Vec3, e: Vec3, r: f32, sides: usize, seed: f32) {
    let d = (e - a).normalize_or(Vec3::Y);
    let s = d.any_orthonormal_vector();
    let u = d.cross(s);
    let t = icy();
    let long = (e - a).length();
    // Corners go round counter-clockwise seen from the point.
    let p = |k: usize, q: f32, f: f32| { let (sn, cs) = (k as f32 / sides as f32 * TAU + seed).sin_cos(); a + d * long * q + (s * cs + u * sn) * r * f * (1.0 + 0.16 * ((k % sides) as f32 * 2.3 + seed).sin()) };
    let knee = |k: usize| 0.68 + 0.08 * ((k % sides) as f32 * 1.9 + seed).sin();
    for k in 0..sides {
        let c = 0.1 * ((k % 3) as f32 - 1.0);
        let (x, y) = (Ink::lin(t.at(0.16 + c), Mat::Sheen), Ink::lin(t.at(0.62 + c), Mat::Sheen));
        let (f0, f1, g0, g1) = (p(k, 0.0, 1.0), p(k + 1, 0.0, 1.0), p(k, knee(k), 0.8), p(k + 1, knee(k + 1), 0.8));
        let n = (f1 - f0).cross(g0 - f0).normalize_or(d);
        let v = [b.vert(f0, n, x), b.vert(f1, n, x), b.vert(g1, n, y), b.vert(g0, n, y)];
        b.index(v[0], v[1], v[2]);
        b.index(v[0], v[2], v[3]);
        b.put_tri(g0, g1, e, Ink::lin(t.at(0.9 + c), Mat::Sheen));
    }
}
/// A sheaf of ice blades, up to 3.2 m.
pub fn shard(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(2000 + v as u32);
    let mut b = Build::new();
    let tall = [2.4, 1.6, 3.2][v as usize % 3];
    for k in 0..by(lod, [6, 4, 2]) {
        let a = k as f32 * 2.4;
        let (h, foot, tilt) = if k == 0 { (tall, Vec3::ZERO, 0.08) } else { (tall * l.r(0.35, 0.75), round(a) * l.r(0.1, 0.2) * tall, 0.32) };
        spike(&mut b, foot - Vec3::Y * 0.2, foot + round(a) * h * tilt + Vec3::Y * h, h * l.r(0.11, 0.16), by(lod, [6, 4, 4]), a);
    }
    grounded(b.mesh(), 0.75, 0.5)
}
/// A block of ice aground, 1.8 m.
pub fn ice_block(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(2100 + v as u32);
    let size = [vec3(1.1, 0.75, 0.9), vec3(0.8, 1.1, 0.75), vec3(1.5, 0.5, 1.1)][v as usize % 3];
    let s = shifted(stone(&mut l, by(lod, [2, 1, 0]), 13, 0.5, 0.03, size * 1.25), Vec3::Y * size.y * 0.55);
    let mut b = solid(Build::new(), &s, 16.0, frozen(0.35, size.y * 1.4, v as f32));
    if lod < 2 {
        let s = shifted(stone(&mut l, 1, 9, 0.5, 0.03, size * 0.5), vec3(size.x * 1.1, size.y * 0.15, size.z * 0.5));
        b = solid(b, &s, 16.0, frozen(0.35, size.y, 3.0));
    }
    grounded(b.mesh(), 0.75, 0.4)
}
/// Blue-black shells in a tight bed, 0.8 m across.
pub fn mussels(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(2200 + v as u32);
    let mut b = Build::new();
    let n = by(lod, [20usize, 12, 4]);
    for k in 0..n {
        let p = round(k as f32 * 2.4 + v as f32) * 0.38 * (k as f32 / n as f32).sqrt();
        let s = l.r(0.85, 1.2) * by(lod, [1.0, 1.3, 2.2]);
        let q = Quat::from_euler(EulerRot::YZX, l.r(0.0, TAU), l.r(0.5, 1.3), l.r(-0.4, 0.4));
        let c = [0x1d2340u32, 0x2a3458, 0x3b4468, 0x23283a][k % 4];
        b = b.within(Mat4::from_rotation_translation(q, p + Vec3::Y * 0.05), |b| b.ball(Vec3::ZERO, vec3(0.1, 0.034, 0.05) * s, by(lod, [3, 2, 2]), by(lod, [5, 4, 4]), Ink::new(c, Mat::Sheen)));
    }
    grounded(b.mesh(), 0.45, 0.14)
}
/// Little volcanoes of shell, dark in the mouth.
pub fn barnacles(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(2300 + v as u32);
    let mut b = Build::new();
    let t = Tones::new(0x7c7768, 0xbdb7a6, 0xece7da);
    let n = by(lod, [14, 8, 5]);
    for k in 0..n {
        let p = round(k as f32 * 2.4 + v as f32) * 0.32 * (k as f32 / n as f32).sqrt();
        let r = l.r(0.045, 0.085) * by(lod, [1.0, 1.25, 1.7]);
        let h = r * l.r(1.0, 1.5);
        let c = l.r(0.3, 0.6);
        let line = [v2(r, -0.01), v2(r * 0.58, h), v2(r * 0.46, h * 0.82), v2(0.0, h * 0.7)]; let low = [v2(r, -0.01), v2(r * 0.5, h), v2(0.0, h * 0.8)]; let far = [v2(r, -0.01), v2(0.0, h)];
        b = b.within(put(p), |b| turned(b, by(lod, [&line[..], &low[..], &far[..]]), by(lod, [6, 5, 4]), |a, _| if lod == 0 { 1.0 + 0.09 * (a * 3.0).cos() } else { 1.0 }, |q, k| if q > 1 { Ink::matte(0x2b2824) } else { Ink::lin(t.at(c + 0.2 * q as f32 - 0.25 * (k % 2) as f32), Mat::Matte) }));
    }
    grounded(b.mesh(), 0.5, 0.08)
}
