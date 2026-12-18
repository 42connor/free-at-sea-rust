//! What growing things and stones are made with: leaves gathered into crowns, fronds, blades, bark and cut stone.
use crate::shapes::{Build, Ink};
use fas_draw::{Mat, MeshData, hex};
use glam::{Mat4, Quat, Vec2, Vec3, vec2, vec3};
pub const TAU: f32 = std::f32::consts::TAU;

/// Small repeatable luck.
pub struct Luck(u32);
impl Luck {
    pub fn new(seed: u32) -> Self { Self(seed.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995) }
    pub fn f(&mut self) -> f32 { self.0 = self.0.wrapping_add(0x6d2b_79f5); let mut t = self.0; t = (t ^ (t >> 15)).wrapping_mul(t | 1); t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61)); ((t ^ (t >> 14)) >> 8) as f32 / 16_777_216.0 }
    pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn dir(&mut self) -> Vec3 { let y = self.r(-1.0, 1.0); let (s, c) = self.r(0.0, TAU).sin_cos(); let r = (1.0 - y * y).max(0.0).sqrt(); vec3(r * c, y, r * s) }
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// A cheap smooth wobble in space, -1 to 1.
pub fn wob(p: Vec3, s: f32) -> f32 { ((p.x * 1.7 + p.y * 0.9 + s).sin() + (p.y * 1.9 - p.z * 1.3 + s * 2.3).sin() + (p.z * 1.6 + p.x * 0.7 + s * 3.7).sin()) / 3.0 }
pub fn round(a: f32) -> Vec3 { let (s, c) = a.sin_cos(); vec3(c, 0.0, s) }
pub fn put(at: Vec3) -> Mat4 { Mat4::from_translation(at) }
pub fn set(at: Vec3, yaw: f32, s: f32) -> Mat4 { Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_y(-yaw), at) }

/// Three tones of one thing: in the shade, its face, and its lit tips.
#[derive(Clone, Copy)]
pub struct Tones { pub deep: Vec3, pub face: Vec3, pub tip: Vec3 }
impl Tones {
    pub fn new(deep: u32, face: u32, tip: u32) -> Self { Self { deep: hex(deep), face: hex(face), tip: hex(tip) } }
    /// 0 deep, 0.5 face, 1 tip.
    pub fn at(&self, t: f32) -> Vec3 { let t = t.clamp(0.0, 1.0); if t < 0.5 { self.deep.lerp(self.face, t * 2.0) } else { self.face.lerp(self.tip, t * 2.0 - 1.0) } }
}
/// Puts baked light in: how open each corner is to the sky, 0 to 1.
pub fn open(mut m: MeshData, f: impl Fn(Vec3, Vec3) -> f32) -> MeshData {
    for v in &mut m.verts { let n = vec3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32) / 127.0; v.color[3] = (f(v.pos.into(), n).clamp(0.0, 1.0) * 255.0) as u8; }
    m
}
/// Open to the sky by height from the ground and by which way it looks.
pub fn grounded(m: MeshData, dark: f32, high: f32) -> MeshData { open(m, |p, n| (dark + (1.0 - dark) * smooth(-0.05 * high, high, p.y)) * (0.8 + 0.2 * smooth(-0.8, 0.3, n.y))) }

/// One pointed leaf: two triangles, every corner lit as `n` says.
#[allow(clippy::too_many_arguments)]
pub fn leaf(b: &mut Build, foot: Vec3, along: Vec3, half: Vec3, n: Vec3, foot_c: Ink, tip_c: Ink) {
    let mid = foot + along * 0.45; let c = Ink { color: foot_c.color.lerp(tip_c.color, 0.5), mat: foot_c.mat, sway: (foot_c.sway + tip_c.sway) * 0.5 };
    let (half, _) = if half.cross(along).dot(n) < 0.0 { (-half, 0) } else { (half, 0) };
    let v = [b.vert(foot, n, foot_c), b.vert(mid + half, n, c), b.vert(foot + along, n, tip_c), b.vert(mid - half, n, c)];
    b.index(v[0], v[1], v[2]); b.index(v[0], v[2], v[3]);
}
/// A mass of leaves about `mid`: a dark heart and pointed leaves all over it, lit as one soft round with the whole crown.
pub struct Clump<'a> { pub mid: Vec3, pub r: Vec3, pub leaves: u32, pub size: f32, pub tones: Tones, /// The whole crown's middle and reach: what the light rounds on.
    pub crown: Vec3, pub reach: f32, pub sway: &'a dyn Fn(Vec3) -> f32, pub mat: Mat, pub heart: u32 }
pub fn clump(mut b: Build, l: &mut Luck, c: &Clump) -> Build {
    if c.heart > 0 { let h = Puff { mid: c.mid, r: c.r * 0.84, sub: c.heart - 1, tones: Tones { deep: c.tones.deep * 0.7, face: c.tones.deep.lerp(c.tones.face, 0.2), tip: c.tones.face * 0.9 }, crown: c.crown, sway: c.sway, mat: c.mat, rough: 0.16 }; b = puff(b, l, &h); }
    let low = -0.62f32;
    for k in 0..c.leaves {
        let y = low + (1.0 - low) * (k as f32 + l.f()) / c.leaves as f32; let (s, o) = (k as f32 * 2.399_96 + l.r(-0.4, 0.4)).sin_cos(); let q = (1.0 - y * y).max(0.0).sqrt(); let d = vec3(q * o, y, q * s);
        let p = c.mid + c.r * d * l.r(0.8, 1.02); let out = (d / c.r).normalize_or(Vec3::Y); let t = l.dir(); let t = (t - out * t.dot(out)).normalize_or(Vec3::X);
        let along = (t * 0.75 + out * l.r(0.15, 0.75) - Vec3::Y * l.r(0.1, 0.55)).normalize_or(Vec3::X); let size = c.size * l.r(0.72, 1.25);
        let n = (out * 0.65 + (p - c.crown).normalize_or(Vec3::Y) * 0.75 + Vec3::Y * 0.25).normalize_or(Vec3::Y);
        let face = (out - along * out.dot(along) + t.cross(out) * l.r(-0.35, 0.35)).normalize_or(Vec3::Y); let half = along.cross(face).normalize_or(Vec3::X) * size * 0.27;
        let lit = 0.24 + 0.3 * (0.5 + 0.5 * d.y) + 0.26 * ((p - c.crown).y / c.reach.max(0.1)).clamp(-1.0, 1.0) + l.r(-0.13, 0.13);
        let col = c.tones.at(lit) * l.r(0.9, 1.1); let sw = (c.sway)(p);
        // One triangle each, broad at the foot: twice the leaves for the cost of a kite.
        let (foot, w) = (p - along * size * 0.42, half * 1.12); let dark = Ink::lin(col * 0.84, c.mat).sway(sw); let w = if w.cross(along).dot(n) < 0.0 { -w } else { w };
        let v = [b.vert(foot + w, n, dark), b.vert(foot + along * size, n, Ink::lin(c.tones.at(lit + 0.2), c.mat).sway((sw + 0.06).min(1.0))), b.vert(foot - w, n, dark)]; b.index(v[0], v[1], v[2]);
    }
    b
}
/// A mass of leaves as one lumpy round: what a clump is from further off.
pub struct Puff<'a> { pub mid: Vec3, pub r: Vec3, pub sub: u32, pub tones: Tones, pub crown: Vec3, pub sway: &'a dyn Fn(Vec3) -> f32, pub mat: Mat, pub rough: f32 }
pub fn puff(mut b: Build, l: &mut Luck, c: &Puff) -> Build {
    let (pts, tris) = ico(c.sub); let s = l.r(0.0, 99.0);
    let at: Vec<u32> = pts.iter().map(|d| { let k = 1.0 + c.rough * wob(*d * 2.6, s) * 1.6; let p = c.mid + c.r * *d * k; let n = ((*d / c.r).normalize_or(Vec3::Y) * 0.65 + (p - c.crown).normalize_or(Vec3::Y) * 0.6 + Vec3::Y * 0.15).normalize_or(Vec3::Y);
        let col = c.tones.at(0.36 + 0.36 * d.y + 0.16 * wob(*d * 5.0, s + 4.0)); b.vert(p, n, Ink::lin(col, c.mat).sway((c.sway)(p))) }).collect();
    for t in tris { b.index(at[t[0]], at[t[1]], at[t[2]]); } b
}
/// A frond: a rib that rises and bows over, with leaflets down both sides, lit as the top of a bent sheet.
#[derive(Clone, Copy)]
pub struct Frond { pub from: Vec3, pub a: f32, /// How steeply it starts, and how far it has bowed by its tip (radians).
    pub up: f32, pub bow: f32, pub long: f32, /// The longest leaflet.
    pub wide: f32, pub pairs: u32, /// How far the leaflets are folded down, and how far they lean to the tip, 0 to 1.
    pub fold: f32, pub rake: f32, pub tones: Tones, pub mat: Mat, pub sway: (f32, f32), pub rib: u32 }
pub fn frond(b: &mut Build, l: &mut Luck, f: &Frond) {
    let out = round(f.a); let side = vec3(-out.z, 0.0, out.x); let n = f.pairs.max(2) as usize; let step = f.long / n as f32; let turn = l.r(-0.25, 0.25);
    let (mut p, mut line) = (f.from, Vec::with_capacity(n + 1));
    for k in 0..=n { let t = k as f32 / n as f32; let e = f.up - f.bow * t.powf(1.35); let (s, c) = e.sin_cos(); let d = out * c + Vec3::Y * s + side * turn * t * 0.5; let up = Vec3::Y * c - out * s; line.push((p, d.normalize_or(out), up)); p += d * step; }
    let sw = |t: f32| f.sway.0 + (f.sway.1 - f.sway.0) * t * t;
    // Down each side one row of corners along the rib, which neighbouring leaflets share, and a tip to each leaflet.
    for s in [-1.0f32, 1.0] {
        let nn = |up: Vec3| (up + side * s * 0.45 + out * 0.15).normalize_or(Vec3::Y);
        let mut last = b.vert(line[0].0, nn(line[0].2), Ink::lin(f.tones.at(0.3) * 0.82, f.mat).sway(sw(0.0)));
        for k in 0..n { let t = (k as f32 + 0.5) / n as f32; let (p0, d, up) = line[k]; let (p1, _, up1) = line[k + 1]; let t1 = (k + 1) as f32 / n as f32;
            let len = f.wide * (smooth(-0.12, 0.3, t) * (1.0 - smooth(0.42, 1.12, t) * 0.86)).max(0.1) * l.r(0.86, 1.12); let rake = f.rake + 0.5 * t;
            let tip = p0.lerp(p1, 0.6) + (side * s * (1.0 - f.fold * 0.5) + d * rake - up * f.fold * l.r(0.8, 1.2) - Vec3::Y * 0.12 * f.fold).normalize_or(side) * len;
            let q = b.vert(p1, nn(up1), Ink::lin(f.tones.at(0.3 + 0.35 * t1 + l.r(-0.1, 0.1)) * 0.86, f.mat).sway(sw(t1))); let e = b.vert(tip, nn(up), Ink::lin(f.tones.at(0.55 + 0.45 * t), f.mat).sway(sw((t + 0.12).min(1.0))));
            if s > 0.0 { b.index(last, e, q) } else { b.index(last, q, e) } last = q;
        } }
    if f.rib > 0 { let m = f.rib as usize; let w = f.long * 0.011; for k in 0..m { let (i, j) = (k * n / m, (k + 1) * n / m); let (t0, t1) = (i as f32 / n as f32, j as f32 / n as f32); let c = |t: f32| Ink::lin(f.tones.tip.lerp(hex(0xb9a866), 0.5), f.mat).sway(sw(t)); let (a, q) = (line[i], line[j]); let (wa, wq) = (w * (1.2 - t0), w * (1.2 - t1)); let lift = f.long * 0.006;
        let v = [b.vert(a.0 + a.2 * lift - side * wa, a.2, c(t0)), b.vert(a.0 + a.2 * lift + side * wa, a.2, c(t0)), b.vert(q.0 + q.2 * lift + side * wq, q.2, c(t1)), b.vert(q.0 + q.2 * lift - side * wq, q.2, c(t1))]; b.index(v[0], v[1], v[2]); b.index(v[0], v[2], v[3]); } }
}
/// A blade or ribbon through points, `w(t)` half wide across `side`, ending in a point: 2n - 1 triangles for n pieces.
pub fn ribbon(b: &mut Build, line: &[Vec3], side: Vec3, w: impl Fn(f32) -> f32, n: impl Fn(f32) -> Vec3, ink: impl Fn(f32) -> Ink) {
    let m = line.len() - 1; let mut last: Option<(u32, u32)> = None;
    for (k, p) in line.iter().enumerate() { let t = k as f32 / m as f32; let (nn, i) = (n(t), ink(t)); if k == m { let e = b.vert(*p, nn, i); if let Some((x, y)) = last { b.index(x, y, e); } return; }
        let h = side * w(t); let v = (b.vert(*p - h, nn, i), b.vert(*p + h, nn, i)); if let Some((x, y)) = last { b.index(x, y, v.1); b.index(x, v.1, v.0); } last = Some(v); }
}
/// A round stem along a path, its own colour and breadth at every ring and corner; closed at both ends. `r(t, angle)`.
pub fn pipe(b: Build, path: &[Vec3], sides: u32, r: impl Fn(f32, f32) -> f32, ink: impl Fn(usize, usize) -> Ink) -> Build {
    if path.len() < 2 { return b; } b.loft(&rings(path, sides, r), true, ink)
}
fn rings(path: &[Vec3], sides: u32, r: impl Fn(f32, f32) -> f32) -> Vec<Vec<Vec3>> {
    let l = path.len(); let mut up = Vec3::X;
    (0..l).map(|k| { let d = (path[(k + 1).min(l - 1)] - path[k.saturating_sub(1)]).normalize_or(Vec3::Y); let s = d.cross(up).try_normalize().unwrap_or_else(|| d.any_orthonormal_vector()); up = s.cross(d); let t = k as f32 / (l - 1) as f32; (0..sides).map(|j| { let a = j as f32 / sides as f32 * TAU; let (sn, cs) = a.sin_cos(); path[k] + (up * cs + s * sn) * r(t, a) }).collect() }).collect()
}
/// The same, open at its foot, which is hidden in something, and drawn to a point at its tip.
pub fn spur(b: Build, path: &[Vec3], sides: u32, r: impl Fn(f32, f32) -> f32, ink: impl Fn(usize, usize) -> Ink) -> Build {
    if path.len() < 2 || sides < 3 { return b; }
    let mut m = tube(Build::new(), path, sides, |t, a| if t > 0.999 { 0.0 } else { r(t, a) }, |q, k| ink(q, if q + 1 == path.len() { 0 } else { k })).mesh();
    // The point has no round of its own to take a way to face from: it looks the way the spur goes.
    let on = (path[path.len() - 1] - path[path.len() - 2]).normalize_or(Vec3::Y) * 127.0; let tip = m.verts.len().saturating_sub(sides as usize + 1);
    for v in &mut m.verts[tip..] { v.normal = [on.x as i8, on.y as i8, on.z as i8, 0]; }
    b.join(&m, Mat4::IDENTITY)
}
/// The same, open at both ends: for what starts and ends inside other things.
pub fn tube(b: Build, path: &[Vec3], sides: u32, r: impl Fn(f32, f32) -> f32, ink: impl Fn(usize, usize) -> Ink) -> Build { if path.len() < 2 { return b; } b.loft(&rings(path, sides, r), false, ink) }
/// A thin straight bar, open at both ends.
pub fn rod(b: Build, a: Vec3, e: Vec3, r: f32, sides: u32, i: Ink) -> Build { tube(b, &[a, e], sides, |_, _| r, |_, _| i) }
/// One pointed leaf of a single triangle, broad at its foot.
pub fn dart(b: &mut Build, foot: Vec3, along: Vec3, half: Vec3, n: Vec3, foot_c: Ink, tip_c: Ink) {
    let w = if half.cross(along).dot(n) < 0.0 { -half } else { half };
    let v = [b.vert(foot + w, n, foot_c), b.vert(foot + along, n, tip_c), b.vert(foot - w, n, foot_c)]; b.index(v[0], v[1], v[2]);
}
/// A smooth line through points: `n` steps between each two.
pub fn curve(p: &[Vec3], n: usize) -> Vec<Vec3> {
    let g = |k: isize| p[k.clamp(0, p.len() as isize - 1) as usize]; let mut o = vec![]; 
    for k in 0..p.len() as isize - 1 { let (a, b, c, d) = (g(k - 1), g(k), g(k + 1), g(k + 2)); for s in 0..n { let t = s as f32 / n as f32; o.push(0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)); } } o.push(g(p.len() as isize)); o
}
pub type Solid = (Vec<Vec3>, Vec<[usize; 3]>);
/// A round ball of even triangles: 20, 80, 320…
pub fn ico(sub: u32) -> &'static Solid {
    static MADE: [std::sync::OnceLock<Solid>; 7] = [const { std::sync::OnceLock::new() }; 7];
    let k = sub.min(6); MADE[k as usize].get_or_init(|| match k { EIGHT => eight(), DOME => dome(), OF_500 => even(5), OF_180 => even(3), k => ico_of(k) })
}
/// In place of a count of halvings: a ball of 8 faces, of 180, of 500, and a dome.
pub const EIGHT: u32 = 3;
pub const OF_180: u32 = 4;
pub const OF_500: u32 = 5;
/// The ball of 20 stood on its point and open underneath: 15 faces, for a crown from far off.
pub const DOME: u32 = 6;
fn dome() -> Solid {
    let ring = |y: f32, o: f32| (0..5).map(move |k| round((k as f32 + o) * TAU / 5.0) * 0.894 + Vec3::Y * y);
    let p = std::iter::once(Vec3::Y).chain(ring(0.447, 0.0)).chain(ring(-0.447, 0.5)).collect();
    (p, (0..5).flat_map(|k| { let (a, b, c, d) = (1 + k, 1 + (k + 1) % 5, 6 + k, 6 + (k + 1) % 5); [[0, b, a], [a, b, c], [b, d, c]] }).collect())
}
fn eight() -> Solid { (vec![Vec3::Y, Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z, -Vec3::Y], vec![[0, 2, 1], [0, 3, 2], [0, 4, 3], [0, 1, 4], [5, 1, 2], [5, 2, 3], [5, 3, 4], [5, 4, 1]]) }
/// The ball of 20 with each face cut `n` by `n`.
fn even(n: usize) -> Solid {
    let (q, f) = ico_of(0); let mut p: Vec<Vec3> = vec![]; let mut t = vec![];
    for [a, b, c] in f {
        let mut at = |i: usize, j: usize| { let d = (q[a] * (n - i - j) as f32 + q[b] * i as f32 + q[c] * j as f32).normalize_or(Vec3::Y); p.iter().position(|o| o.distance_squared(d) < 1e-6).unwrap_or_else(|| { p.push(d); p.len() - 1 }) };
        for i in 0..n { for j in 0..n - i { t.push([at(i, j), at(i + 1, j), at(i, j + 1)]); if i + j + 1 < n { t.push([at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]); } } }
    }
    (p, t)
}
fn ico_of(sub: u32) -> Solid {
    let g = 1.618_034f32; let mut p: Vec<Vec3> = [(-1.0, g, 0.0), (1.0, g, 0.0), (-1.0, -g, 0.0), (1.0, -g, 0.0), (0.0, -1.0, g), (0.0, 1.0, g), (0.0, -1.0, -g), (0.0, 1.0, -g), (g, 0.0, -1.0), (g, 0.0, 1.0), (-g, 0.0, -1.0), (-g, 0.0, 1.0)].iter().map(|&(x, y, z)| vec3(x, y, z).normalize()).collect();
    let mut t: Vec<[usize; 3]> = vec![[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
    for _ in 0..sub { let mut mids = std::collections::HashMap::new(); let mut o = Vec::with_capacity(t.len() * 4);
        for [a, b, c] in t { let mut m = |a: usize, b: usize| *mids.entry((a.min(b), a.max(b))).or_insert_with(|| { p.push(((p[a] + p[b]) * 0.5).normalize()); p.len() - 1 }); let (x, y, z) = (m(a, b), m(b, c), m(c, a)); o.extend([[a, x, z], [b, y, x], [c, z, y], [x, y, z]]); } t = o; }
    (p, t)
}
/// A round ball with flat faces knocked off it, as stone breaks: about 1 in reach before `size`. `rough` is its grain.
pub fn stone(l: &mut Luck, sub: u32, cuts: u32, near: f32, rough: f32, size: Vec3) -> Solid {
    let (mut p, t) = ico(sub).clone(); let planes: Vec<(Vec3, f32)> = (0..cuts).map(|_| (l.dir(), l.r(near, near + 0.28))).collect(); let s = l.r(0.0, 99.0);
    for v in &mut p { let d = *v; *v *= 1.0 + rough * wob(d * 3.1, s) + rough * 0.6 * wob(d * 7.3, s + 9.0); for (n, k) in &planes { let o = v.dot(*n) - k; if o > 0.0 { *v -= *n * o * 0.94; } } *v *= size; }
    (p, t)
}
/// Adds a solid: smooth where its faces meet at less than `deg`, each corner painted by `ink(place, normal)`. Faces that meet smoothly share their corners.
pub fn solid(mut b: Build, s: &Solid, deg: f32, ink: impl Fn(Vec3, Vec3) -> Ink) -> Build {
    let (p, t) = s; let lim = deg.to_radians().cos();
    let fs: Vec<(Vec3, Vec3)> = t.iter().map(|t| { let f = (p[t[1]] - p[t[0]]).cross(p[t[2]] - p[t[0]]); (f, f.normalize_or_zero()) }).collect();
    let mut at: Vec<Vec<(usize, u32)>> = vec![Vec::with_capacity(7); p.len()]; for (k, t) in t.iter().enumerate() { if fs[k].1 != Vec3::ZERO { for v in t { at[*v].push((k, u32::MAX)); } } }
    for (v, here) in at.iter_mut().enumerate() {
        let mut had: Vec<(Vec3, u32)> = Vec::with_capacity(4);
        for k in 0..here.len() { let n = fs[here[k].0].1; let m = here.iter().filter(|o| fs[o.0].1.dot(n) > lim).map(|o| fs[o.0].0).sum::<Vec3>().normalize_or(n);
            here[k].1 = match had.iter().find(|h| h.0.dot(m) > 0.985) { Some(h) => h.1, None => { let i = b.vert(p[v], m, ink(p[v], m)); had.push((m, i)); i } }; }
    }
    for (k, t) in t.iter().enumerate() { let c = t.map(|v| at[v].iter().find(|a| a.0 == k).map_or(u32::MAX, |a| a.1)); if !c.contains(&u32::MAX) { b.index(c[0], c[1], c[2]); } }
    b
}
/// Makes one corner of any that are the same to the eye, and drops faces that come to nothing and corners no face uses.
pub fn weld(m: MeshData) -> MeshData {
    let (lo, hi) = m.bounds(); let fine = 4000.0 / (hi - lo).max_element().max(1e-3);
    let size = (m.verts.len() * 2).next_power_of_two().max(16); let mut table = vec![(0u64, u32::MAX); size];
    let mut verts = Vec::with_capacity(m.verts.len()); let mut to = vec![u32::MAX; m.verts.len()];
    let mut place = |k: u32, verts: &mut Vec<fas_draw::Vertex>| -> Option<u32> { let had = to.get_mut(k as usize)?; if *had != u32::MAX { return Some(*had); } let v = m.verts[k as usize];
        let q = [0, 1, 2].map(|i| ((v.pos[i] - lo[i]) * fine + 0.5) as u64); let n = [0, 1, 2].map(|i| ((v.normal[i] as i32 + 132) / 8) as u64); let c = v.color.map(|c| (c as u64 + 3) / 6);
        let a = q[0] | q[1] << 13 | q[2] << 26 | n[0] << 39 | n[1] << 44 | n[2] << 49 | (v.kind[0] as u64) << 54; let d = c[0] | c[1] << 8 | c[2] << 16 | c[3] << 24 | (v.kind[1] as u64 / 6) << 32;
        // Two halves mixed to one 64-bit name: a clash among a few thousand corners is not to be met with.
        let mut h = a.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ d.wrapping_mul(0xc2b2_ae3d_27d4_eb4f); h ^= h >> 29; h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9); h ^= h >> 32;
        let mut i = h as usize & (size - 1); while table[i].1 != u32::MAX && table[i].0 != h { i = (i + 1) & (size - 1); }
        if table[i].1 == u32::MAX { table[i] = (h, verts.len() as u32); verts.push(v); } *had = table[i].1; Some(*had) };
    let mut indices = Vec::with_capacity(m.indices.len());
    for t in m.indices.chunks_exact(3) { let (Some(a), Some(b), Some(c)) = (place(t[0], &mut verts), place(t[1], &mut verts), place(t[2], &mut verts)) else { continue }; if a != b && b != c && a != c { indices.extend([a, b, c]); } }
    MeshData { verts, indices }
}
/// The paint of weathered rock: pale worn tops with lichen, a darker foot, every face its own shade.
pub fn rocky(t: Tones, lichen: Option<Vec3>, seed: f32, high: f32, mat: Mat) -> impl Fn(Vec3, Vec3) -> Ink {
    move |p, n| { let q = p / high.max(0.01); let lit = 0.42 + 0.34 * n.y + 0.14 * wob(q * 4.0, seed) + 0.1 * wob(q * 23.0, seed + 5.0); let mut c = t.at(lit) * (0.72 + 0.28 * smooth(-0.05, 0.35, q.y));
        if let Some(l) = lichen && n.y > 0.25 && wob(q * 5.2, seed + 11.0) > 0.18 { c = c.lerp(l, 0.3 + 0.3 * n.y); } Ink::lin(c, mat) }
}
/// A line turned about y whose breadth changes with the angle: fluted columns, ribs, buttresses, cactus. `r(angle)` multiplies. Open at the ends unless the line closes itself.
pub fn turned(b: Build, line: &[Vec2], sides: u32, r: impl Fn(f32, f32) -> f32, ink: impl Fn(usize, usize) -> Ink) -> Build {
    let rings: Vec<Vec<Vec3>> = line.iter().map(|p| (0..sides).map(|k| { let a = -(k as f32) / sides as f32 * TAU; let q = p.x * r(a, p.y); let (s, c) = a.sin_cos(); vec3(q * c, p.y, q * s) }).collect()).collect(); b.loft(&rings, false, ink)
}
pub fn v2(x: f32, y: f32) -> Vec2 { vec2(x, y) }
