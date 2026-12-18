//! The joiner's bench of the kit, the props and the finds: like `shapes::Build`, but it knows which version (LOD) of a
//! thing it is making, and leaves out by itself what would not be seen from there: bevels, small pieces, sides of
//! rounds. So each model is said once. Edges come out paler, as worn ones are, and `bake` darkens what is shut in.
use crate::{Library, Name, shapes::{Build, Ink}};
use fas_draw::{Mat, MeshData, Vertex, srgb8};
use glam::{Affine3A, Mat3, Mat4, Quat, Vec2, Vec3, Vec3A, vec2, vec3};
pub const TAU: f32 = std::f32::consts::TAU;
pub const PI: f32 = std::f32::consts::PI;
/// The materials, sRGB (docs/art-direction.md).
pub mod c {
    pub const LARCH: u32 = 0xB58A58; pub const LARCH_DK: u32 = 0x7A5A38; pub const LARCH_LT: u32 = 0xCDA572; pub const DRIFT: u32 = 0xC7BDA8; pub const DRIFT_DK: u32 = 0x998C78;
    pub const ROPE: u32 = 0xD1B885; pub const GALV: u32 = 0x8E99A3; pub const GALV_DK: u32 = 0x5A636C; pub const GALV_LT: u32 = 0xB4BDC4; pub const DARK: u32 = 0x33373D; pub const RUBBER: u32 = 0x26282C;
    pub const BRASS: u32 = 0xD6A842; pub const TRIM: u32 = 0xEDE8DB; pub const CREAM: u32 = 0xE9DFC8; pub const STONE: u32 = 0xA8A297; pub const CONCRETE: u32 = 0xB9B5AB; pub const SOIL: u32 = 0x4E3827;
    pub const LEAF: u32 = 0x6DA345; pub const LEAF_DK: u32 = 0x477A37; pub const LEAF_LT: u32 = 0x9CBF55; pub const RED: u32 = 0xC24435; pub const YELLOW: u32 = 0xEDB42C; pub const ORANGE: u32 = 0xEB7A2C; pub const BLUE: u32 = 0x3F719F;
    pub const TEAL: u32 = 0x2F7C82; pub const CANVAS: u32 = 0xE8E1CC; pub const RUST: u32 = 0x8C4F2E; pub const CELLS: u32 = 0x24407A; pub const LAMP: u32 = 0xFFD58A; pub const PANE: u32 = 0xDDB877; pub const GLASS: u32 = 0xC4E6E6; pub const CLAY: u32 = 0xC07650;
}
pub fn wood(h: u32) -> Ink { Ink::matte(h) }
pub fn lamp(h: u32) -> Ink { Ink::new(h, Mat::Lamp) }
pub fn glass(h: u32) -> Ink { Ink::new(h, Mat::Glass) }
pub fn glow(h: u32) -> Ink { Ink::new(h, Mat::Glow) }
pub fn leaf(h: u32) -> Ink { Ink::new(h, Mat::Leaf).sway(0.25) }
pub fn cloth(h: u32) -> Ink { Ink::new(h, Mat::Cloth) }
/// A tone for the `n`th of a run, so that no two side by side are alike.
pub fn grain(n: usize, from: f32, to: f32) -> f32 { from + (to - from) * (0.5 + 0.5 * (n as f32 * 2.7 + 1.3).sin()) }
/// A repeatable number 0..1 for a place in a list.
pub fn chance(n: usize, salt: u32) -> f32 { let mut h = (n as u32).wrapping_mul(0x9E37_79B1) ^ salt.wrapping_mul(0x85EB_CA6B); h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D); h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39); ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0 }
pub fn blend(a: Ink, b: Ink, t: f32) -> Ink { Ink { color: a.color.lerp(b.color, t), ..a } }
pub fn around(n: usize, of: usize, r: f32) -> Vec3 { let (s, co) = (n as f32 / of as f32 * TAU).sin_cos(); vec3(co * r, 0.0, s * r) }
pub fn spin(deg: f32) -> Mat4 { Mat4::from_rotation_y(deg.to_radians()) }
pub fn put(v: Vec3) -> Mat4 { Mat4::from_translation(v) }

#[derive(Clone, Copy)]
struct Px { c: [u8; 4], k: [u8; 4] }
fn px(i: Ink) -> Px { Px { c: [srgb8(i.color.x), srgb8(i.color.y), srgb8(i.color.z), 255], k: [i.mat as u8, (i.sway.clamp(0.0, 1.0) * 255.0) as u8, 0, 0] } }
/// How closely a thing is drawn: which of the drawing's own versions, whether its close-up touches are in, the smallest thing and the smallest bevel worth having (metres), and whether what must be kept still must.
#[derive(Clone, Copy)]
struct Step { lod: u8, near: bool, fine: f32, bevel: f32, keep: bool }
const fn step(lod: u8, near: bool, fine: f32, bevel: f32, keep: bool) -> Step { Step { lod, near, fine, bevel, keep } }
/// From the richest to the plainest. Each model takes, at each distance, the first that its budget bears.
const LADDER: [Step; 13] = [
    step(0, true, 0.012, 0.008, true), step(0, true, 0.025, 0.012, true), step(0, false, 0.025, 0.012, true), step(0, false, 0.035, 0.02, true),
    step(1, true, 0.02, 0.012, true), step(1, true, 0.035, 0.02, true), step(1, false, 0.03, 0.012, true), step(1, false, 0.04, 0.03, true), step(1, false, 0.05, 9.0, true),
    step(2, false, 0.05, 0.03, true), step(2, false, 0.07, 9.0, true), step(2, false, 0.12, 9.0, false), step(2, false, 0.2, 9.0, false),
];
/// `cuts`: where in the indices each shape begins. `solid`: the boxes, as (their shape, into their own frame, half their size).
pub struct P { m: MeshData, at: Affine3A, nm: Mat3, flip: bool, pub lod: u8, keep: bool, step: Step, unit: f32, cuts: Vec<(u32, bool)>, one: bool, bare: Vec<(usize, usize)>, solid: Vec<(u32, Affine3A, Vec3)> }
impl P {
    fn new(step: usize, unit: f32) -> Self { let step = LADDER[step.min(LADDER.len() - 1)]; let room = [4096, 1024, 512][step.lod.min(2) as usize]; Self { m: MeshData { verts: Vec::with_capacity(room), indices: Vec::with_capacity(room * 2) }, at: Affine3A::IDENTITY, nm: Mat3::IDENTITY, flip: false, lod: step.lod, keep: false, step, unit, cuts: vec![], one: false, bare: vec![], solid: vec![] } }
    /// A new shape begins.
    fn cut(&mut self) { if !self.one { self.cuts.push((self.m.indices.len() as u32, self.keep)); } }
    /// Faces laid on something solid (`lay`, `pipe`), as one shape. Their backs are never seen, so they need not be shut.
    pub fn veneer(&mut self, f: impl FnOnce(&mut Self)) { self.cut(); let from = self.m.indices.len(); let was = std::mem::replace(&mut self.one, true); f(self); self.one = was; self.bare.push((from, self.m.indices.len())); }
    /// One flat face that looks along `n`.
    pub fn lay(&mut self, at: &[Vec3], n: Vec3, i: Ink) { self.face(at, n.normalize_or(Vec3::Y), px(i)); }
    /// An upright face that looks along z (`s` +1 or -1).
    pub fn wide(&mut self, x: (f32, f32), y: (f32, f32), z: f32, s: f32, i: Ink) { self.lay(&[vec3(x.0, y.0, z), vec3(x.1, y.0, z), vec3(x.1, y.1, z), vec3(x.0, y.1, z)], Vec3::Z * s, i); }
    /// A level face that looks up.
    pub fn flat(&mut self, x: (f32, f32), z: (f32, f32), y: f32, i: Ink) { self.lay(&[vec3(x.0, y, z.0), vec3(x.1, y, z.0), vec3(x.1, y, z.1), vec3(x.0, y, z.1)], Vec3::Y, i); }
    /// A round bar from a to b, open at its ends.
    pub fn pipe(&mut self, a: Vec3, b: Vec3, r: f32, sides: u32, i: Ink) { let d = b - a; let l = d.length(); if l < 1e-5 { return; } self.veneer(|p| p.at(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, d / l), a), |p| p.lathe_by(&[vec2(r, 0.0), vec2(r, l)], sides, |_| i))); }
    /// A cord of a net, flat, seen from both sides of `n`.
    pub fn cord(&mut self, a: Vec3, b: Vec3, n: Vec3, w: f32, i: Ink) { let o = (b - a).cross(n).normalize_or_zero() * w * 0.5; for s in [1.0, -1.0] { self.lay(&[a - o, b - o, b + o, a + o], n * s, i); } }
    pub fn at(&mut self, t: Mat4, f: impl FnOnce(&mut Self)) { let old = (self.at, self.nm, self.flip); self.at = old.0 * Affine3A::from_mat4(t); self.nm = Mat3::from(self.at.matrix3).inverse().transpose(); self.flip = self.at.matrix3.determinant() < 0.0; f(self); (self.at, self.nm, self.flip) = old; }
    /// What is said here stays in every version, however small.
    pub fn keep(&mut self, f: impl FnOnce(&mut Self)) { let old = self.keep; self.keep = true; f(self); self.keep = old; }
    /// Only close by.
    pub fn near(&mut self, f: impl FnOnce(&mut Self)) { if self.step.near { f(self) } }
    /// On both sides of x = 0: `f` is given +1 and -1.
    pub fn both(&mut self, mut f: impl FnMut(&mut Self, f32)) { f(self, 1.0); f(self, -1.0); }
    pub fn four(&mut self, x: f32, z: f32, mut f: impl FnMut(&mut Self, Vec3)) { for sx in [1.0, -1.0] { for sz in [1.0, -1.0] { f(self, vec3(x * sx, 0.0, z * sz)); } } }
    fn small(&self, a: f32, b: f32, c: f32) -> bool { if self.keep && self.step.keep { return false; } let k = self.at.matrix3.x_axis.length() / self.unit; let mid = (a + b + c - a.max(b).max(c) - a.min(b).min(c)) * k; let long = a.max(b).max(c) * k; mid < self.step.fine || long < self.step.fine * 2.3 }
    fn sides(&self, n: u32) -> u32 { match self.lod { 0 => n, 1 => (n * 2 / 3).clamp(n.min(4), n), _ if self.step.keep => (n / 2).clamp(n.min(4), n), _ => (n / 2).clamp(n.min(4), 6) } }
    fn vert(&mut self, p: Vec3, n: Vec3, i: Px) -> u32 { let q = (self.nm * n).normalize_or_zero() * 127.0; self.m.verts.push(Vertex { pos: self.at.transform_point3(p).to_array(), normal: [q.x as i8, q.y as i8, q.z as i8, 0], color: i.c, kind: i.k }); self.m.verts.len() as u32 - 1 }
    fn index(&mut self, a: u32, b: u32, c: u32) { if self.flip { self.m.indices.extend([a, c, b]) } else { self.m.indices.extend([a, b, c]) } }
    /// A flat face with the corners in order round it, turned to look along `n`.
    fn face(&mut self, at: &[Vec3], n: Vec3, i: Px) { if at.len() < 3 { return; } let turned = (at[1] - at[0]).cross(at[2] - at[0]).dot(n) < 0.0; let k = self.m.verts.len() as u32; let q = (self.nm * n).normalize_or_zero() * 127.0; let normal = [q.x as i8, q.y as i8, q.z as i8, 0]; for q in at { self.m.verts.push(Vertex { pos: self.at.transform_point3(*q).to_array(), normal, color: i.c, kind: i.k }); } for j in 1..at.len() as u32 - 1 { if turned { self.index(k, k + j + 1, k + j) } else { self.index(k, k + j, k + j + 1) } } }
    /// Another mesh, put here.
    pub fn join(&mut self, o: &MeshData) { self.cut(); let k = self.m.verts.len() as u32; for v in &o.verts { self.vert(v.pos.into(), vec3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32), Px { c: v.color, k: v.kind }); } for t in o.indices.chunks_exact(3) { self.index(t[0] + k, t[1] + k, t[2] + k); } }
    /// A box by its middle and size, the edges that catch the light cut back and worn pale: those round its top, or, on a post, those that run up it.
    pub fn block(&mut self, mid: Vec3, size: Vec3, bevel: f32, i: Ink) {
        if self.small(size.x, size.y, size.z) { return; } self.cut();
        let h = size * 0.5; let b = if bevel / self.unit < self.step.bevel { 0.0 } else { bevel.min(h.min_element() * 0.8) };
        let (f, w) = (px(i), px(i.tone(1.28))); let ax = [Vec3::X, Vec3::Y, Vec3::Z];
        if i.mat != Mat::Glass { self.solid.push((self.cuts.len() as u32 - 1, (self.at * Affine3A::from_translation(mid)).inverse(), h - b * 0.7)); }
        let slim = |a: usize| self.lod > 0 && h[a] > 5.0 * h[(a + 1) % 3].max(h[(a + 2) % 3]); let slim = [slim(0), slim(1), slim(2)]; let from = self.m.indices.len();
        if b <= 0.0 { for a in 0..3 { if slim[a] { continue; } let (p, q) = (ax[(a + 1) % 3] * h[(a + 1) % 3], ax[(a + 2) % 3] * h[(a + 2) % 3]); for s in [1.0f32, -1.0] { let o = mid + ax[a] * h[a] * s; self.face(&[o - p - q, o + p - q, o + p + q, o - p + q], ax[a] * s, f); } } if slim.contains(&true) { self.bare.push((from, self.m.indices.len())); } return; }
        // Which of its own ways is up.
        let lift = [self.at.matrix3.x_axis, self.at.matrix3.y_axis, self.at.matrix3.z_axis].map(|c| c.y / c.length().max(1e-6)); let a = if lift[1].abs() > 0.6 { 1 } else if lift[0].abs() > lift[2].abs() { 0 } else { 2 };
        let up = ax[a] * if lift[a] < 0.0 { -1.0 } else { 1.0 }; let (u, v) = ((a + 1) % 3, (a + 2) % 3); let (hu, hv, ha) = (h[u], h[v], h[a]);
        let at = |x: f32, z: f32, y: f32| mid + ax[u] * x + ax[v] * z + up * y;
        if ha > hu.max(hv) * 1.3 {
            let ring = [(hu, b - hv), (hu, hv - b), (hu - b, hv), (b - hu, hv), (-hu, hv - b), (-hu, b - hv), (b - hu, -hv), (hu - b, -hv)];
            for k in 0..8 { let (p, q) = (ring[k], ring[(k + 1) % 8]); let n = ax[u] * (p.0 + q.0) / hu * if k % 4 == 2 { 0.0 } else { 1.0 } + ax[v] * (p.1 + q.1) / hv * if k % 4 == 0 { 0.0 } else { 1.0 }; let d = (at(q.0, q.1, 0.0) - at(p.0, p.1, 0.0)).cross(up); let n = if d.dot(n) < 0.0 { -d } else { d }; self.face(&[at(p.0, p.1, -ha), at(q.0, q.1, -ha), at(q.0, q.1, ha), at(p.0, p.1, ha)], n.normalize_or_zero(), if k % 2 == 1 { w } else { f }); }
            for s in [1.0f32, -1.0] { self.face(&ring.map(|p| at(p.0, p.1, ha * s)), up * s, f); }
        } else {
            let sq = |x: f32, z: f32, y: f32| [at(x, -z, y), at(x, z, y), at(-x, z, y), at(-x, -z, y)]; let (lo, mi, hi) = (sq(hu, hv, -ha), sq(hu, hv, ha - b), sq(hu - b, hv - b, ha));
            for k in 0..4 { let e = (k + 1) % 4; let n = [ax[u], ax[v], -ax[u], -ax[v]][k]; self.face(&[lo[k], lo[e], mi[e], mi[k]], n, f); self.face(&[mi[k], mi[e], hi[e], hi[k]], (n + up).normalize(), w); }
            self.face(&lo, -up, f); self.face(&hi, up, f);
        }
    }
    /// A block by two corners.
    pub fn span(&mut self, a: Vec3, b: Vec3, bevel: f32, i: Ink) { self.block((a + b) * 0.5, (b - a).abs(), bevel, i); }
    /// A convex outline (z, y) pushed along x from `x0` to `x1`: each side its own ink.
    pub fn prism_by(&mut self, line: &[Vec2], x0: f32, x1: f32, side: impl Fn(usize) -> Ink, end: Ink) {
        let n = line.len(); if n < 3 { return; } let (lo, hi) = line.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p))); if self.small(x1 - x0, hi.x - lo.x, hi.y - lo.y) { return; } self.cut();
        let mid = line.iter().copied().sum::<Vec2>() / n as f32; let v = |p: Vec2, x: f32| vec3(x, p.y, p.x); let e = px(end);
        for k in 0..n { let (a, b) = (line[k], line[(k + 1) % n]); let d = b - a; if d.length_squared() < 1e-10 { continue; } let mut o = vec2(d.y, -d.x); if o.dot((a + b) * 0.5 - mid) < 0.0 { o = -o; } self.face(&[v(a, x0), v(b, x0), v(b, x1), v(a, x1)], vec3(0.0, o.y, o.x), px(side(k))); }
        let ring = |x: f32| line.iter().map(|p| v(*p, x)).collect::<Vec<_>>(); self.face(&ring(x0), -Vec3::X, e); self.face(&ring(x1), Vec3::X, e);
    }
    pub fn prism(&mut self, line: &[Vec2], x0: f32, x1: f32, i: Ink) { self.prism_by(line, x0, x1, |_| i, i.tone(0.92)); }
    /// A board lying along x, its top corners eased: what decks and shelves are laid of. Its ends are square, to butt.
    pub fn plank(&mut self, mid: Vec3, size: Vec3, ease: f32, i: Ink) {
        let h = size * 0.5; if ease / self.unit < self.step.bevel { return self.block(mid, size, 0.0, i); }
        let l = [vec2(-h.z, -h.y), vec2(-h.z, h.y - ease), vec2(-h.z + ease, h.y), vec2(h.z - ease, h.y), vec2(h.z, h.y - ease), vec2(h.z, -h.y)]; let w = i.tone(1.25);
        self.at(put(mid), |p| p.prism_by(&l, -h.x, h.x, |k| if k == 1 || k == 3 { w } else { i }, i.tone(0.85)));
    }
    /// A squared bar from a to b: `w` across (level), `h` deep.
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, bevel: f32, i: Ink) { let d = b - a; let l = d.length(); if l < 1e-5 { return; } let x = d / l; let z = x.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::Z); let y = z.cross(x); self.at(Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), ((a + b) * 0.5).extend(1.0)), |p| p.block(Vec3::ZERO, vec3(l, h, w), bevel, i)); }
    /// Turned about y, (radius, height) from the bottom up; each step of the line its own ink. Smooth where it bends little.
    pub fn lathe_by(&mut self, line: &[Vec2], sides: u32, ink: impl Fn(usize) -> Ink) {
        let n = line.len(); if n < 2 { return; } self.cut(); let sides = self.sides(sides); let nd = |w: usize| { let d = (line[w + 1] - line[w]).normalize_or_zero(); vec2(d.y, -d.x) }; let cs: Vec<(f32, f32)> = (0..=sides).map(|k| (k as f32 / sides as f32 * TAU).sin_cos()).collect();
        for w in 0..n - 1 { let flat = nd(w); if flat == Vec2::ZERO { continue; } let join = |o: Option<Vec2>| o.filter(|o| o.dot(flat) > 0.72).map_or(flat, |o| (o + flat).normalize());
            let n0 = join((w > 0).then(|| nd(w - 1))); let n1 = join((w + 2 < n).then(|| nd(w + 1))); let i = px(ink(w)); let base = self.m.verts.len() as u32; let (a, b) = (line[w], line[w + 1]);
            for (s, co) in &cs { self.vert(vec3(a.x * co, a.y, a.x * s), vec3(n0.x * co, n0.y, n0.x * s), i); self.vert(vec3(b.x * co, b.y, b.x * s), vec3(n1.x * co, n1.y, n1.x * s), i); }
            for k in 0..sides { let q = base + k * 2; if a.x > 1e-5 { self.index(q, q + 1, q + 2); } if b.x > 1e-5 { self.index(q + 1, q + 3, q + 2); } } } }
    /// The same, shut at both ends.
    pub fn lathe(&mut self, line: &[(f32, f32)], sides: u32, i: Ink) { let l = shut(line); let (lo, hi) = l.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y))); let r = l.iter().fold(0.0f32, |r, p| r.max(p.x)) * 2.0; if self.small(r, r, hi - lo) { return; } self.lathe_by(&l, sides, |_| i); }
    /// A turned thing standing at `foot`.
    pub fn lathe_at(&mut self, foot: Vec3, line: &[(f32, f32)], sides: u32, i: Ink) { self.at(put(foot), |p| p.lathe(line, sides, i)); }
    /// An upright drum on `foot`, its rims eased.
    pub fn drum(&mut self, foot: Vec3, r: f32, h: f32, sides: u32, i: Ink) { if self.small(r * 2.0, r * 2.0, h) { return; } let b = (r * 0.14).min(h * 0.25).min(0.05); let w = i.tone(1.2); let fine = self.step.bevel < 0.015 && r / self.unit > 0.07; self.at(put(foot), |p| if fine { p.lathe_by(&shut(&[(r - b, 0.0), (r, b), (r, h - b), (r - b, h)]), sides, |k| if k == 1 || k == 3 { w } else { i }) } else { p.lathe_by(&shut(&[(r, 0.0), (r, h)]), sides, |_| i) }); }
    /// A round bar from a to b.
    pub fn rod(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: u32, i: Ink) { let d = b - a; let l = d.length(); let r = ra.max(rb); if l < 1e-5 || self.small(r * 2.0, r * 2.0, l) { return; } if self.lod > 0 && l > r * 14.0 { let n = if r / self.unit < 0.032 { 3 } else if self.lod > 1 || r / self.unit < 0.06 { 4 } else { 7 }; return self.veneer(|p| p.at(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, d / l), a), |p| p.lathe_by(&[vec2(ra, 0.0), vec2(rb, l)], n, |_| i))); } let sides = sides.min(thin(r)); self.at(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, d / l), a), |p| p.lathe_by(&[vec2(0.0, 0.0), vec2(ra, 0.0), vec2(rb, l), vec2(0.0, l)], sides, |_| i)); }
    pub fn ball(&mut self, mid: Vec3, r: Vec3, rings: u32, sides: u32, i: Ink) { if self.small(r.x * 2.0, r.y * 2.0, r.z * 2.0) { return; } let (rings, sides) = if r.max_element() < 0.07 { (rings.min(4), sides.min(6)) } else { (rings, sides) }; let rings = self.sides(rings).max(2); let l: Vec<Vec2> = (0..=rings).map(|k| { let a = (k as f32 / rings as f32 - 0.5) * PI; vec2(if k == 0 || k == rings { 0.0 } else { a.cos() }, a.sin()) }).collect(); self.at(Mat4::from_scale_rotation_translation(r, Quat::IDENTITY, mid), |p| p.lathe_by(&l, sides, |_| i)); }
    /// A lump: a ball with its points shifted, each face flat. Stones, clods, heaps.
    pub fn lump(&mut self, mid: Vec3, r: Vec3, rings: u32, sides: u32, rough: f32, salt: u32, i: Ink) {
        if self.small(r.x * 2.0, r.y * 2.0, r.z * 2.0) { return; } self.cut(); let rings = self.sides(rings).max(3) as usize; let sides = self.sides(sides).max(5) as usize;
        let at = |j: usize, k: usize| { let k = if j == 0 || j == rings { 0 } else { k % sides }; let a = (j as f32 / rings as f32 - 0.5) * PI; let t = (k as f32 + 0.5 * (j % 2) as f32) / sides as f32 * TAU; let d = 1.0 + rough * (chance(j * 31 + k, salt) - 0.5) * 2.0; mid + vec3(a.cos() * t.cos(), a.sin(), a.cos() * t.sin()) * r * d };
        for j in 0..rings { for k in 0..sides { let (a, b, d, e) = (at(j, k), at(j + 1, k), at(j + 1, k + 1), at(j, k + 1)); let tri: &[[Vec3; 3]] = if j == 0 { &[[a, b, d]] } else if j == rings - 1 { &[[a, b, e]] } else if j % 2 == 1 { &[[a, b, e], [b, d, e]] } else { &[[a, b, d], [a, d, e]] };
            for (q, t) in tri.iter().enumerate() { let n = (t[1] - t[0]).cross(t[2] - t[0]); let up = n.normalize_or_zero().y; self.face(t, n, px(i.tone(0.9 + 0.16 * up + 0.16 * chance(j * 57 + k * 2 + q, salt + 9)))); } } } }
    /// A hoop about y.
    pub fn hoop(&mut self, mid: Vec3, r: f32, t: f32, round: u32, i: Ink) { self.hoop_of(mid, r, t, t, round, 6, i); }
    pub fn hoop_of(&mut self, mid: Vec3, r: f32, t: f32, high: f32, round: u32, sides: u32, i: Ink) {
        if self.small(t * 2.0, t.max(high) * 2.0, r * 2.0) { return; } self.cut(); let sides = if t / self.unit < 0.04 { sides.min(4) } else { sides }; let (n, m) = (self.sides(round), self.sides(sides).max(4)); let i = px(i); let k = self.m.verts.len() as u32;
        for a in 0..=n { let (s, co) = (a as f32 / n as f32 * TAU).sin_cos(); for b in 0..=m { let (u, v) = (b as f32 / m as f32 * TAU).sin_cos(); let q = r + t * v; self.vert(mid + vec3(q * co, high * u, q * s), vec3(v * co / t, u / high, v * s / t), i); } }
        for a in 0..n { for b in 0..m { let q = k + a * (m + 1) + b; let w = q + m + 1; self.index(q, q + 1, w); self.index(q + 1, w + 1, w); } } }
    /// A tube along a path.
    pub fn tube(&mut self, path: &[Vec3], sides: u32, r: impl Fn(f32) -> f32, i: Ink) { let w = r(0.5) * 2.0; if path.len() < 2 || self.small(w, w, 9.0) { return; } let s = self.sides(sides.min(thin(w * 0.5).max(5))); let path = eased(path); self.cut(); let o = Build::new().tube(&path, s, r, i).mesh(); self.join(&o); }
    /// Skinned over rings of as many corners each, every face flat, shut at both ends. For thin things, whose edges should be edges.
    pub fn skinned(&mut self, rings: &[Vec<Vec3>], ink: impl Fn(usize, usize) -> Ink) {
        let n = rings.first().map_or(0, Vec::len); if n < 3 || rings.len() < 2 || rings.iter().any(|r| r.len() != n) { return; }
        self.cut(); let mid = |r: usize| rings[r].iter().copied().sum::<Vec3>() / n as f32;
        for r in 0..rings.len() - 1 { let c = (mid(r) + mid(r + 1)) * 0.5; for k in 0..n { let q = [rings[r][k], rings[r][(k + 1) % n], rings[r + 1][(k + 1) % n], rings[r + 1][k]]; let out = (q[0] + q[1] + q[2] + q[3]) * 0.25 - c; let fl = (q[2] - q[0]).cross(q[3] - q[1]); let out = if fl.dot(out) < 0.0 { -fl } else { fl }; let i = px(ink(r, k)); for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] { let f = (t[1] - t[0]).cross(t[2] - t[0]); self.face(&t, if f.dot(out) < 0.0 { -f } else { f }, i); } } }
        for (r, s) in [(0, 1), (rings.len() - 1, rings.len() - 2)] { let out = mid(r) - mid(s); let i = px(ink(r.min(rings.len() - 2), 0)); for k in 1..n - 1 { let t = [rings[r][0], rings[r][k], rings[r][k + 1]]; let f = (t[1] - t[0]).cross(t[2] - t[0]); self.face(&t, if f.dot(out) < 0.0 { -f } else { f }, i); } }
    }
    /// A rope hung from a to b.
    pub fn rope(&mut self, a: Vec3, b: Vec3, sag: f32, r: f32, i: Ink) { let n = if self.lod == 0 { 6 } else { 3 }; let path: Vec<Vec3> = (0..=n).map(|k| { let t = k as f32 / n as f32; a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t) }).collect(); self.tube(&path, 5, |_| r, i); }
    /// A blade: stations (where, half as wide) along it; `across` is its width's way; folded up its sides by `fold`. Two skins, so it is shut. Sways more toward its tip.
    pub fn blade(&mut self, line: &[(Vec3, f32)], across: Vec3, fold: f32, root: Ink, tip: Ink) {
        let n = line.len(); if n < 2 { return; } let long: f32 = line.windows(2).map(|w| w[0].0.distance(w[1].0)).sum(); let wide = line.iter().fold(0.0f32, |a, s| a.max(s.1)) * 2.0; if self.small(long, wide, 0.0_f32.max(wide * 0.5)) { return; } self.cut();
        let line: Vec<(Vec3, f32)> = if self.lod > 0 && n > 3 { vec![line[0], line[n / 2], line[n - 1]] } else { line.to_vec() }; let n = line.len();
        let tint = |k: usize| { let t = k as f32 / (n - 1) as f32; px(Ink { color: root.color.lerp(tip.color, t), mat: tip.mat, sway: tip.sway * t }) };
        let ring = |k: usize| { let d = (line[(k + 1).min(n - 1)].0 - line[k.saturating_sub(1)].0).normalize_or(Vec3::X); let s = (across - d * across.dot(d)).normalize_or(Vec3::Z); let up = s.cross(d); let up = if up.y < 0.0 { -up } else { up }; let (o, w) = line[k]; (o + s * w + up * w * fold, o, o - s * w + up * w * fold, up, o - up * (w * 0.08 + 0.001)) };
        if self.lod > 0 { for k in 0..n - 1 { let (a, b) = (ring(k), ring(k + 1)); let (i, j) = (tint(k), tint(k + 1)); let up = (a.3 + b.3).normalize_or(Vec3::Y); for s in [1.0, -1.0] { self.skin([a.0, a.2, b.2, b.0], up * s, [i, i, j, j]); } } return; }
        for k in 0..n - 1 { let (a, b) = (ring(k), ring(k + 1)); let (i, j) = (tint(k), tint(k + 1));
            for (p, q) in [((a.0, a.1), (b.0, b.1)), ((a.1, a.2), (b.1, b.2))] { self.skin([p.0, p.1, q.1, q.0], (a.3 + b.3).normalize_or(Vec3::Y), [i, i, j, j]); }
            for (p, q) in [((a.0, a.4), (b.0, b.4)), ((a.4, a.2), (b.4, b.2))] { self.skin([p.0, p.1, q.1, q.0], -(a.3 + b.3).normalize_or(Vec3::Y), [i, i, j, j]); } } }
    /// A four-cornered patch turned to look along `n`, its own tint at each corner; a corner doubled makes it a triangle.
    fn skin(&mut self, at: [Vec3; 4], n: Vec3, i: [Px; 4]) { let fl = (at[2] - at[0]).cross(at[3] - at[1]); if fl.length_squared() < 1e-14 { return; } let turned = fl.dot(n) < 0.0; let nn = if turned { -fl } else { fl }.normalize(); let k = self.m.verts.len() as u32; for j in 0..4 { self.vert(at[j], nn, i[j]); }
        for (a, b, c) in [(0, 1, 2), (0, 2, 3)] { if (at[b] - at[a]).cross(at[c] - at[a]).length_squared() < 1e-14 { continue; } if turned { self.index(k + a as u32, k + c as u32, k + b as u32) } else { self.index(k + a as u32, k + b as u32, k + c as u32) } } }
    /// A sheet of cloth hung between rows of points, two skins `thick` apart along `n`; `ink(across)` so it can be striped.
    pub fn sheet(&mut self, rows: &[Vec<Vec3>], n: Vec3, thick: f32, ink: impl Fn(usize) -> Ink) {
        let (h, w) = (rows.len(), rows.first().map_or(0, Vec::len)); if h < 2 || w < 2 { return; } self.cut(); let t = n * thick * 0.5; let p = |r: usize, k: usize, s: f32| rows[r][k.min(rows[r].len() - 1)] + t * s;
        for r in 0..h - 1 { for k in 0..w - 1 { let i = px(ink(k)); for s in [1.0, -1.0] { self.skin([p(r, k, s), p(r, k + 1, s), p(r + 1, k + 1, s), p(r + 1, k, s)], n * s, [i; 4]); } } }
        // Cloth is thin enough to need no edge.
        if self.lod > 0 && ink(0).mat == Mat::Cloth { return; }
        for k in 0..w - 1 { let i = px(ink(k).tone(0.9)); for (r, s) in [(0, 1.0), (h - 1, -1.0)] { let up = (p(0, k, 0.0) - p(h - 1, k, 0.0)) * s; self.skin([p(r, k, 1.0), p(r, k + 1, 1.0), p(r, k + 1, -1.0), p(r, k, -1.0)], up, [i; 4]); } }
        for r in 0..h - 1 { for (k, s) in [(0, 1.0), (w - 1, -1.0)] { let i = px(ink(k.min(w - 2)).tone(0.9)); let out = (p(r, 0, 0.0) - p(r, w - 1, 0.0)) * s; self.skin([p(r, k, 1.0), p(r + 1, k, 1.0), p(r + 1, k, -1.0), p(r, k, -1.0)], out, [i; 4]); } } }
    /// A nail's head on a face that looks along `n`. Close by only.
    pub fn nail(&mut self, at: Vec3, n: Vec3, r: f32, i: Ink) { if self.step.fine > 0.012 || r / self.unit < 0.03 { return; } self.cut(); let u = n.any_orthonormal_vector(); let v = n.cross(u); let c = [u, v, -u, -v].map(|d| at + d * r); let top = at + n * r * 0.45; let i = px(i); for k in 0..4 { let (a, b) = (c[k], c[(k + 1) % 4]); self.face(&[a, b, top], (b - a).cross(top - a) * (b - a).cross(top - a).dot(n).signum(), i); } self.face(&c, -n, i); }
    /// Takes out what is never seen (faces against or inside a box, undersides on the floor), then the least of its shapes until no more than `most` triangles are left, and makes one of corners that are the same.
    fn lighten(&mut self, ground: bool, most: usize) {
        let n = self.cuts.len(); if n == 0 { return; } let end = self.m.indices.len() as u32; let span = |k: usize| self.cuts[k].0 as usize / 3..self.cuts.get(k + 1).map_or(end, |c| c.0) as usize / 3;
        let tris: Vec<[u32; 3]> = self.m.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(); let at = |k: u32| Vec3A::from(self.m.verts[k as usize].pos);
        // Each box's bounds, to pass most over quickly.
        let boxes: Vec<(u32, Affine3A, Vec3A, Vec3A, Vec3A)> = self.solid.iter().map(|(k, into, h)| { let o = into.inverse(); let m = o.matrix3; let e = m.x_axis.abs() * h.x + m.y_axis.abs() * h.y + m.z_axis.abs() * h.z + Vec3A::splat(0.004); let c = o.translation; (*k, *into, Vec3A::from(*h) + 0.0015, c - e, c + e) }).collect();
        let mut alive = vec![true; n]; let mut kept: Vec<[u32; 3]>;
        loop {
            kept = Vec::with_capacity(tris.len()); let mut shapes: Vec<(f32, usize, usize)> = vec![];
            for k in 0..n { if !alive[k] { continue; } let was = kept.len(); let mut area = 0.0; let (mut a, mut z) = (Vec3A::MAX, Vec3A::MIN);
                for t in &tris[span(k)] { let q = [at(t[0]), at(t[1]), at(t[2])]; let f = (q[1] - q[0]).cross(q[2] - q[0]); let l = f.length(); if l < 1e-9 { continue; } let out = f / l * 0.003;
                    if ground && f.y < -0.9 * l && q[0].y.max(q[1].y).max(q[2].y) < 0.006 { continue; }
                    let (lo, hi) = (q[0].min(q[1]).min(q[2]), q[0].max(q[1]).max(q[2]));
                    if boxes.iter().any(|b| b.0 != k as u32 && alive[b.0 as usize] && lo.cmpge(b.3).all() && hi.cmple(b.4).all() && q.iter().all(|q| b.1.transform_point3a(*q + out).abs().cmple(b.2).all())) { continue; }
                    area += l; a = a.min(lo); z = z.max(hi); kept.push(*t); }
                let many = kept.len() - was; if many > 0 { let lit = matches!(self.m.verts[kept[was][0] as usize].kind[0], 4 | 5); shapes.push(((z - a).length() * (area / many as f32).sqrt() * if lit { 20.0 } else { 1.0 } * if self.cuts[k].1 { 6.0 } else { 1.0 }, k, many)); } }
            let mut all = kept.len(); if all <= most { break; }
            shapes.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))); shapes.pop(); if shapes.is_empty() { break; } for (_, k, many) in shapes { if all <= most { break; } alive[k] = false; all -= many; }
        }
        // One of each corner.
        let size = (kept.len() * 6).next_power_of_two().max(16); let mut seat = vec![u32::MAX; size]; let mut verts: Vec<Vertex> = Vec::with_capacity(kept.len() * 2); let mut now = vec![u32::MAX; self.m.verts.len()];
        let mut indices = Vec::with_capacity(kept.len() * 3);
        for k in kept.into_iter().flatten() { let w = &mut now[k as usize]; if *w == u32::MAX { let mut v = self.m.verts[k as usize]; v.pos = v.pos.map(|x| x + 0.0); let word = |b: [u8; 4]| u32::from_le_bytes(b); let h = [v.pos[0].to_bits(), v.pos[1].to_bits(), v.pos[2].to_bits(), word(v.normal.map(|b| b as u8)), word(v.color), word(v.kind)].iter().fold(0u32, |h, x| (h.rotate_left(5) ^ x).wrapping_mul(0x9E37_79B1)); let mut s = (h ^ (h >> 15)) as usize & (size - 1);
                loop { match seat[s] { u32::MAX => { seat[s] = verts.len() as u32; *w = verts.len() as u32; verts.push(v); break; } o if verts[o as usize] == v => { *w = o; break; } _ => s = (s + 1) & (size - 1) } } }
            indices.push(*w); }
        self.m.verts = verts; self.m.indices = indices;
    }
    /// Darkens each corner by how much stands about it, and the undersides: the thing is put in a grid of little boxes and looked out from. `ground`: it stands on something at y = 0.
    pub fn bake(&mut self, ground: bool) {
        if self.m.verts.is_empty() { return; } let (lo, hi) = self.m.bounds(); let ext = hi - lo;
        // The model is 18 cells long, with ten empty ones all round: more than a ray can cross, so none can leave the grid. A row along x is one word.
        const N: usize = 40; const PAD: f32 = 10.0; let step = (ext.max_element() / 18.0).max(1e-4); let o = lo - Vec3::splat(step * PAD); let inv = 1.0 / step; let mut g = vec![0u64; N * N];
        let at: Vec<Vec3> = self.m.verts.iter().map(|v| (Vec3::from(v.pos) - o) * inv).collect();
        for t in self.m.indices.chunks_exact(3) {
            let p = at[t[0] as usize]; let (u, v) = (at[t[1] as usize] - p, at[t[2] as usize] - p); let (nu, nv) = (u.length().ceil().max(1.0), v.length().ceil().max(1.0)); let (du, dv) = (u / nu, v / nv); let slope = nv / nu;
            let fine = |v: Vec3| (v * 65536.0).as_ivec3(); let (p, du, dv) = (fine(p), fine(du), fine(dv));
            for a in 0..=nu as i32 { let (mut x, mut y, mut z) = (p + du * a).into(); for _ in 0..=(nv - a as f32 * slope + 0.01) as i32 { if let Some(r) = g.get_mut((y >> 16) as usize * N + (z >> 16) as usize) { *r |= 1 << ((x >> 16) & 63); } x += dv.x; y += dv.y; z += dv.z; } }
        }
        // What it stands on stops a ray as well as it does itself.
        if ground { let deep = ((-o.y * inv) as usize).min(N); g[..deep * N].fill(u64::MAX); }
        // Where each ray looks, from its start, in 256ths of a cell.
        let dirs = [vec3(0.0, 1.0, 0.0), vec3(0.75, 0.5, 0.43), vec3(-0.75, 0.5, 0.43), vec3(0.0, 0.5, -0.87), vec3(0.9, -0.25, -0.35), vec3(-0.9, -0.25, -0.35), vec3(0.0, -0.25, 0.97), vec3(0.0, -1.0, 0.0)];
        let far = if self.lod == 0 { 5 } else { 3 }; let looks = dirs.map(|d| [0, 1, 2, 3, 4].map(|s| (d * (0.6 + 1.35 * s as f32) * 256.0).round().as_ivec3()));
        let (mut turned, mut ways, mut all) = ([0i8; 4], [(0usize, 0.0f32); 8], 1e-3f32); let mut ways_n = 0; let mut n = Vec3::ZERO; let mut last: Option<([f32; 3], u8)> = None;
        for (v, at) in self.m.verts.iter_mut().zip(&at) {
            if v.normal != turned || ways_n == 0 { turned = v.normal; last = None; n = vec3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32) / 127.0; ways_n = 0; all = 1e-3; for (k, d) in dirs.iter().enumerate() { let w = d.dot(n); if w >= 0.12 { let w = w * (0.75 + 0.25 * d.y); all += w; ways[ways_n] = (k, w); ways_n += 1; } } }
            if let Some(l) = last { if l.0 == v.pos { v.color[3] = l.1; continue; } }
            let q = ((*at + n * 1.6) * 256.0).as_ivec3(); let mut open = 0.0;
            for &(k, w) in &ways[..ways_n] {
                let met = looks[k][..far].iter().position(|l| { let r = q + *l; g.get((r.y >> 8) as usize * N + (r.z >> 8) as usize).is_some_and(|g| g >> ((r.x >> 8) & 63) & 1 == 1) });
                open += w * met.map_or(1.0, |s| s as f32 / far as f32 * 0.8); }
            let a = ((0.34 + 0.66 * open / all) * (0.9 + 0.1 * n.y) * 255.0) as u8; v.color[3] = a; last = Some((v.pos, a)); } }
}
/// How many sides a bar so thin is worth.
fn thin(r: f32) -> u32 { if r < 0.015 { 4 } else if r < 0.03 { 5 } else if r < 0.045 { 6 } else if r < 0.07 { 8 } else { 99 } }
/// A bent path with its corners cut, so that a pipe goes round them and is not pinched.
fn eased(p: &[Vec3]) -> Vec<Vec3> {
    let mut o = vec![p[0]];
    for w in p.windows(3) { let (a, b) = ((w[1] - w[0]).normalize_or_zero(), (w[2] - w[1]).normalize_or_zero()); if a.dot(b) > 0.86 { o.push(w[1]); } else { o.extend([w[1].lerp(w[0], 0.3), w[1].lerp(w[2], 0.3)]); } }
    o.push(p[p.len() - 1]); o
}
fn shut(l: &[(f32, f32)]) -> Vec<Vec2> { let mut o: Vec<Vec2> = Vec::with_capacity(l.len() + 2); if let Some(a) = l.first() { if a.0 > 0.0 { o.push(vec2(0.0, a.1)); } } o.extend(l.iter().map(|p| vec2(p.0, p.1))); if let Some(b) = l.last() { if b.0 > 0.0 { o.push(vec2(0.0, b.1)); } } o }
/// A model said once, made in as many versions as there are distances; one that comes out hardly lighter than the one before is left out.
/// A model still to be made: every name it goes by, how far each version is drawn, the most triangles each may have, how big a thing it is
/// (1 for what is looked at from a pace or two, less for what is held), whether it stands on something at y = 0, and the drawing.
pub struct Job { pub names: Vec<Name>, pub far: [f32; 3], pub most: [usize; 3], pub unit: f32, pub ground: bool, pub draw: Box<dyn Fn(&mut P) + Send + Sync> }
/// Which step of the ladder each model takes at each distance; 255 for no such version. Worked out beforehand (`steps` in the tests prints it), or here if it is wanting.
pub type Steps = [[u8; 3]];
impl Job {
    fn at(&self, step: usize) -> P {
        let mut p = P::new(step, self.unit); (self.draw)(&mut p);
        p
    }
    /// What is wrong with the versions it is made in, before their hidden faces are taken out. Only `sound` asks, so that timings are of the making alone.
    #[cfg(test)]
    pub fn faults(&self, steps: Option<&[u8; 3]>) -> Vec<String> {
        steps.copied().unwrap_or_else(|| self.seek()).iter().filter(|s| **s != 255).filter_map(|s| { let p = self.at(*s as usize); let mut m = p.m; m.indices = m.indices.iter().enumerate().filter(|(k, _)| !p.bare.iter().any(|b| *k >= b.0 && *k < b.1)).map(|(_, i)| *i).collect(); if m.indices.is_empty() { return None; } super::look::fault(&m).map(|f| format!("{:?} step {s}: {f}", self.names[0])) }).collect()
    }
    /// The best of `n` goes at drawing it, at taking out what is hidden, and at shading it, in milliseconds.
    #[cfg(test)]
    pub fn clock(&self, steps: &[u8; 3], n: usize) -> [f64; 3] {
        let mut best = [f64::MAX; 3];
        for _ in 0..n { let mut t = [0.0; 3]; for k in 0..3 { if steps[k] == 255 { continue; } let a = std::time::Instant::now(); let mut p = self.at(steps[k] as usize); let b = std::time::Instant::now(); p.lighten(self.ground, self.most[k]); let c = std::time::Instant::now(); p.bake(self.ground); let d = std::time::Instant::now(); for (t, w) in t.iter_mut().zip([b - a, c - b, d - c]) { *t += w.as_secs_f64() * 1e3; } } for (b, t) in best.iter_mut().zip(t) { *b = b.min(t); } }
        best
    }
    /// The first step that its budget bears, for each distance.
    pub fn seek(&self) -> [u8; 3] {
        let mut out = [255u8; 3]; let mut from = 0; let mut last = usize::MAX;
        for k in 0..3 {
            if self.most[k] == 0 || (k == 1 && last <= self.most[1].min(75)) { continue; } let spare = [self.most[0], self.most[1] * 3 / 2, self.most[2] * 3 / 2][k]; let mut best = None; if k == 2 { from = from.max(9); }
            for s in from..LADDER.len() { let mut p = self.at(s); p.lighten(self.ground, self.most[k]); let left = p.m.triangles(); let mut p = self.at(s); p.lighten(self.ground, usize::MAX); let all = p.m.triangles(); if left == 0 || left > self.most[k] || left * 10 >= last.saturating_mul(8) { continue; } best = Some((s, left)); if all <= spare { break; } }
            if let Some((s, t)) = best { out[k] = s as u8; last = t; from = (s + 1).min(LADDER.len() - 1); }
        }
        out
    }
    fn make(&self, steps: Option<&[u8; 3]>) -> fas_draw::Model {
        let steps = steps.copied().unwrap_or_else(|| self.seek()); let mut lods: Vec<(MeshData, f32)> = vec![];
        for k in 0..3 { if steps[k] == 255 { if let Some(l) = lods.last_mut() { l.1 = self.far[k]; } continue; } let mut p = self.at(steps[k] as usize); p.lighten(self.ground, self.most[k]); p.bake(self.ground); lods.push((p.m, self.far[k])); }
        fas_draw::Model { lods }
    }
}
/// Makes them all; they go into the library in the order given, so it comes out the same every time.
pub fn make(l: &mut Library, jobs: Vec<Job>, steps: &'static Steps) {
    let done = made(&jobs, if steps.len() == jobs.len() { steps } else { &[] });
    for (Job { names, .. }, m) in jobs.iter().zip(done) { let Some(first) = names.first() else { continue; }; let id = l.add(*first, m); for n in &names[1..] { l.names.insert(*n, id); } }
}
/// One by one: a browser has no threads to give.
#[cfg(target_arch = "wasm32")]
fn made(jobs: &[Job], steps: &Steps) -> Vec<fas_draw::Model> { jobs.iter().enumerate().map(|(k, j)| j.make(steps.get(k))).collect() }
/// On as many threads as there are.
#[cfg(not(target_arch = "wasm32"))]
fn made(jobs: &[Job], steps: &Steps) -> Vec<fas_draw::Model> {
    let n = std::thread::available_parallelism().map_or(1, |n| n.get()).min(16);
    // For timing what the browser gets: `CREW=1 cargo test quick`.
    #[cfg(test)]
    let n = std::env::var("CREW").ok().and_then(|c| c.parse().ok()).unwrap_or(n);
    if n < 2 { return jobs.iter().enumerate().map(|(k, j)| j.make(steps.get(k))).collect(); }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || { let mut o = vec![]; loop { let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); let Some(j) = jobs.get(k) else { return o; }; o.push((k, j.make(steps.get(k)))); } };
    let mut done: Vec<(usize, fas_draw::Model)> = std::thread::scope(|s| { let t: Vec<_> = (1..n).map(|_| s.spawn(work)).collect(); let mut o = work(); for t in t { match t.join() { Ok(d) => o.extend(d), Err(e) => std::panic::resume_unwind(e) } } o });
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}
