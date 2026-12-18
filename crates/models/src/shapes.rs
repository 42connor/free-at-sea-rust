//! The shapes everything is made of. Shared by all model files: add to it, do not change what is here.
use fas_draw::{Mat, MeshData, Vertex, hex};
use glam::{Affine3A, Mat3, Mat4, Vec2, Vec3, vec2, vec3};
#[derive(Clone, Copy, Debug)]
pub struct Ink { pub color: Vec3, pub mat: Mat, pub sway: f32 }
impl Ink {
    pub fn new(h: u32, mat: Mat) -> Self { Self { color: hex(h), mat, sway: 0.0 } }
    pub fn matte(h: u32) -> Self { Self::new(h, Mat::Matte) }
    pub fn metal(h: u32) -> Self { Self::new(h, Mat::Metal) }
    pub fn sheen(h: u32) -> Self { Self::new(h, Mat::Sheen) }
    pub fn lin(color: Vec3, mat: Mat) -> Self { Self { color, mat, sway: 0.0 } }
    pub fn sway(mut self, s: f32) -> Self { self.sway = s; self }
    /// Lighter (over 1) or darker.
    pub fn tone(mut self, k: f32) -> Self { self.color *= k; self }
}
/// Gathers shapes into one mesh. Every method adds and gives itself back, so they chain.
#[derive(Clone, Default)]
pub struct Build { m: MeshData, at: Affine3A, /// What turns normals at `at`, and whether it mirrors: worked out once for a place, not at every corner.
    nm: Mat3, flip: bool }
impl Build {
    pub fn new() -> Self { Self { m: MeshData::default(), at: Affine3A::IDENTITY, nm: Mat3::IDENTITY, flip: false } }
    pub fn mesh(self) -> MeshData { self.m }
    /// What is added by `f` is placed by `t`, inside whatever is in force already.
    pub fn within(mut self, t: Mat4, f: impl FnOnce(Self) -> Self) -> Self { let old = (self.at, self.nm, self.flip); self.at = old.0 * Affine3A::from_mat4(t); self.nm = Mat3::from(self.at.matrix3).inverse().transpose(); self.flip = self.at.matrix3.determinant() < 0.0; let mut b = f(self); (b.at, b.nm, b.flip) = old; b }
    pub fn join(mut self, o: &MeshData, t: Mat4) -> Self { let a = self.at * Affine3A::from_mat4(t); let n = Mat3::from(a.matrix3).inverse().transpose(); let k = self.m.verts.len() as u32; let flip = a.matrix3.determinant() < 0.0;
        self.m.verts.extend(o.verts.iter().map(|v| { let q = n * vec3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32); let q = q.normalize_or_zero() * 127.0; Vertex { pos: a.transform_point3(v.pos.into()).to_array(), normal: [q.x as i8, q.y as i8, q.z as i8, 0], ..*v } }));
        for t in o.indices.chunks_exact(3) { self.m.indices.extend(if flip { [t[0] + k, t[2] + k, t[1] + k] } else { [t[0] + k, t[1] + k, t[2] + k] }); } self }
    pub fn vert(&mut self, p: Vec3, n: Vec3, i: Ink) -> u32 { let nn = self.nm * n; self.m.verts.push(Vertex::new(self.at.transform_point3(p), nn, i.color, i.mat).sway(i.sway)); self.m.verts.len() as u32 - 1 }
    /// A triangle, its corners counter-clockwise from outside.
    pub fn tri(mut self, a: Vec3, b: Vec3, c: Vec3, i: Ink) -> Self { self.put_tri(a, b, c, i); self }
    pub fn put_tri(&mut self, a: Vec3, b: Vec3, c: Vec3, i: Ink) { let n = (b - a).cross(c - a).normalize_or_zero(); let v = [a, b, c].map(|p| self.vert(p, n, i)); self.index(v[0], v[1], v[2]); }
    pub fn put_quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, i: Ink) { let n = (c - a).cross(d - b).normalize_or_zero(); let v = [a, b, c, d].map(|p| self.vert(p, n, i)); self.index(v[0], v[1], v[2]); self.index(v[0], v[2], v[3]); }
    pub fn quad(mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, i: Ink) -> Self { self.put_quad(a, b, c, d, i); self }
    pub fn index(&mut self, a: u32, b: u32, c: u32) { if self.flip { self.m.indices.extend([a, c, b]) } else { self.m.indices.extend([a, b, c]) } }
    /// A box by its middle and whole size, its edges cut back by `bevel` metres (0: sharp). 44 triangles bevelled, 12 sharp.
    pub fn cube(mut self, mid: Vec3, size: Vec3, bevel: f32, i: Ink) -> Self {
        let h = size * 0.5; let b = bevel.min(h.min_element() * 0.95); let ax = [Vec3::X, Vec3::Y, Vec3::Z];
        for a in 0..3 { let (u, v) = ((a + 1) % 3, (a + 2) % 3); for s in [1.0f32, -1.0] { let o = mid + ax[a] * h[a] * s; let (p, q) = (ax[u] * (h[u] - b) * s, ax[v] * (h[v] - b)); self.put_quad(o - p - q, o + p - q, o + p + q, o - p + q, i); } }
        if b > 0.0 {
            for a in 0..3 { let (u, v) = ((a + 1) % 3, (a + 2) % 3); for su in [1.0f32, -1.0] { for sv in [1.0f32, -1.0] {
                let l = ax[a] * (h[a] - b) * su * sv; let p = mid + ax[u] * h[u] * su + ax[v] * (h[v] - b) * sv; let q = mid + ax[u] * (h[u] - b) * su + ax[v] * h[v] * sv; self.put_quad(p + l, p - l, q - l, q + l, i.tone(1.06)); } } }
            for sx in [1.0f32, -1.0] { for sy in [1.0f32, -1.0] { for sz in [1.0f32, -1.0] { let s = vec3(sx, sy, sz); let c = mid + (h - b) * s; let (p, q, r) = (c + Vec3::X * b * sx, c + Vec3::Y * b * sy, c + Vec3::Z * b * sz); if sx * sy * sz > 0.0 { self.put_tri(p, q, r, i) } else { self.put_tri(p, r, q, i) } } } }
        } self }
    /// Turned about y: (radius, height) from the bottom up. Smooth round, and smooth up where the line bends less than 40°.
    pub fn lathe(mut self, line: &[Vec2], sides: u32, i: Ink) -> Self { for w in 0..line.len().saturating_sub(1) {
            let d = (line[w + 1] - line[w]).normalize_or_zero(); let flat = vec2(d.y, -d.x);
            let blend = |o: Option<Vec2>| o.filter(|o| o.dot(flat) > 0.766).map_or(flat, |o| (o + flat).normalize());
            let nd = |a: Vec2, b: Vec2| { let d = (b - a).normalize_or_zero(); vec2(d.y, -d.x) };
            let n0 = blend((w > 0).then(|| nd(line[w - 1], line[w]))); let n1 = blend((w + 2 < line.len()).then(|| nd(line[w + 1], line[w + 2])));
            let base = self.m.verts.len() as u32;
            for k in 0..=sides { let (s, c) = (k as f32 / sides as f32 * std::f32::consts::TAU).sin_cos(); for (p, n) in [(line[w], n0), (line[w + 1], n1)] { self.vert(vec3(p.x * c, p.y, p.x * s), vec3(n.x * c, n.y, n.x * s), i); } }
            for k in 0..sides { let a = base + k * 2; if line[w].x > 1e-5 { self.index(a, a + 1, a + 2); } if line[w + 1].x > 1e-5 { self.index(a + 1, a + 3, a + 2); } } } self }
    /// An upright drum, its foot at `foot`, capped.
    pub fn drum(self, foot: Vec3, r: f32, h: f32, sides: u32, i: Ink) -> Self { let b = (r * 0.12).min(h * 0.2); self.within(Mat4::from_translation(foot), |s| s.lathe(&[vec2(0.0, 0.0), vec2(r - b, 0.0), vec2(r, b), vec2(r, h - b), vec2(r - b, h), vec2(0.0, h)], sides, i)) }
    /// A round bar from a to b, tapering.
    pub fn bar(self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: u32, i: Ink) -> Self { let d = b - a; let q = glam::Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y)); self.within(Mat4::from_rotation_translation(q, a), |s| s.lathe(&[vec2(0.0, 0.0), vec2(ra, 0.0), vec2(rb, d.length()), vec2(0.0, d.length())], sides, i)) }
    pub fn ball(self, mid: Vec3, r: Vec3, rings: u32, sides: u32, i: Ink) -> Self { let line: Vec<Vec2> = (0..=rings).map(|k| { let a = (k as f32 / rings as f32 - 0.5) * std::f32::consts::PI; vec2(a.cos().max(0.0), a.sin()) }).collect(); self.within(Mat4::from_scale_rotation_translation(r, glam::Quat::IDENTITY, mid), |s| s.lathe(&line, sides, i)) }
    /// A skin over rings of points (all the same count, each counter-clockwise seen from the far end looking back at the first), smooth all over; ends closed if asked. `ink(ring, point)`.
    pub fn loft(mut self, rings: &[Vec<Vec3>], close: bool, ink: impl Fn(usize, usize) -> Ink) -> Self {
        let n = rings.first().map_or(0, Vec::len); if n < 3 || rings.len() < 2 { return self; }
        let get = |r: usize, k: usize| rings[r][k % n]; let base = self.m.verts.len() as u32;
        for r in 0..rings.len() { for k in 0..=n { let k1 = k % n; let a = get(r, k1 + 1) - get(r, k1 + n - 1); let b = get((r + 1).min(rings.len() - 1), k1) - get(r.saturating_sub(1), k1); let nn = a.cross(b).normalize_or(Vec3::Y); self.vert(get(r, k1), nn, ink(r, k1)); } }
        let w = n as u32 + 1; for r in 0..rings.len() as u32 - 1 { for k in 0..n as u32 { let a = base + r * w + k; self.index(a, a + 1, a + w); self.index(a + 1, a + w + 1, a + w); } }
        if close { for (r, flip) in [(0, true), (rings.len() - 1, false)] { let mid = rings[r].iter().copied().sum::<Vec3>() / n as f32; for k in 0..n { let (a, b) = (get(r, k), get(r, k + 1)); if flip { self.put_tri(mid, b, a, ink(r, k)) } else { self.put_tri(mid, a, b, ink(r, k)) } } } }
        self }
    /// A tube along a path, radius by how far along (0..1).
    pub fn tube(self, path: &[Vec3], sides: u32, r: impl Fn(f32) -> f32, i: Ink) -> Self {
        let l = path.len(); if l < 2 { return self; } let mut up = Vec3::Y; let rings: Vec<Vec<Vec3>> = (0..l).map(|k| { let d = (path[(k + 1).min(l - 1)] - path[k.saturating_sub(1)]).normalize_or(Vec3::X); let s = d.cross(up).try_normalize().unwrap_or_else(|| d.any_orthonormal_vector()); up = s.cross(d); let rr = r(k as f32 / (l - 1) as f32); (0..sides).map(|j| { let (sn, cs) = (j as f32 / sides as f32 * std::f32::consts::TAU).sin_cos(); path[k] + (up * cs + s * sn) * rr }).collect() }).collect();
        self.loft(&rings, true, |_, _| i) }
    /// Moves every vertex made so far.
    pub fn bend(mut self, f: impl Fn(Vec3) -> Vec3) -> Self { for v in &mut self.m.verts { v.pos = f(v.pos.into()).to_array(); } self.renormal(50.0) }
    pub fn paint(mut self, f: impl Fn(Vec3, Vec3, Vec3) -> Vec3) -> Self { for v in &mut self.m.verts { let c = fas_draw::hex((v.color[0] as u32) << 16 | (v.color[1] as u32) << 8 | v.color[2] as u32); let n = vec3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32) / 127.0; let c = f(v.pos.into(), n, c); v.color[0] = fas_draw::srgb8(c.x); v.color[1] = fas_draw::srgb8(c.y); v.color[2] = fas_draw::srgb8(c.z); } self }
    /// Works the normals out again from the faces, smooth where they meet at less than `deg`.
    pub fn renormal(mut self, deg: f32) -> Self {
        use std::collections::HashMap; let lim = deg.to_radians().cos(); let key = |p: [f32; 3]| p.map(|v| (v * 2000.0).round() as i32); let mut at: HashMap<[i32; 3], Vec<Vec3>> = HashMap::new(); let mut own = vec![Vec3::ZERO; self.m.verts.len()];
        for t in self.m.indices.chunks_exact(3) { let p = [0, 1, 2].map(|k| Vec3::from(self.m.verts[t[k] as usize].pos)); let n = (p[1] - p[0]).cross(p[2] - p[0]); for (k, q) in t.iter().zip(p) { own[*k as usize] += n; at.entry(key(q.to_array())).or_default().push(n); } }
        for (v, o) in self.m.verts.iter_mut().zip(own) { let o = o.normalize_or(Vec3::Y); let n = at.get(&key(v.pos)).map_or(o, |l| l.iter().filter(|n| n.normalize_or_zero().dot(o) > lim).copied().sum::<Vec3>().normalize_or(o)) * 127.0; v.normal = [n.x as i8, n.y as i8, n.z as i8, 0]; } self }
    /// Darkens by how shut in a point is from the sky: cheap rays against the mesh itself. Call last.
    pub fn shade(mut self, strength: f32) -> Self {
        let tris: Vec<[Vec3; 3]> = self.m.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| Vec3::from(self.m.verts[t[k] as usize].pos))).collect(); if tris.len() > 1500 { return self; }
        let (lo, hi) = self.m.bounds(); let far = (hi - lo).length() * 0.5; let dirs: Vec<Vec3> = (0..10).map(|k| { let y = 0.1 + 0.85 * k as f32 / 9.0; let (s, c) = (k as f32 * 2.399).sin_cos(); let r = (1.0 - y * y).sqrt(); vec3(r * c, y, r * s) }).collect();
        for v in &mut self.m.verts { let n = vec3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32) / 127.0; let o = Vec3::from(v.pos) + n * far * 0.01; let (mut open, mut all) = (0.0, 0.0);
            for d in &dirs { let d = if d.dot(n) < 0.0 { *d - 2.0 * d.dot(n) * n } else { *d }; let w = 0.2 + d.dot(n); all += w; if !tris.iter().any(|t| hit(o, d, t, far)) { open += w; } } v.color[3] = ((1.0 - strength * (1.0 - open / all)) * 255.0) as u8; } self }
}
fn hit(o: Vec3, d: Vec3, t: &[Vec3; 3], far: f32) -> bool { let (e1, e2) = (t[1] - t[0], t[2] - t[0]); let p = d.cross(e2); let det = e1.dot(p); if det.abs() < 1e-9 { return false; } let inv = 1.0 / det; let s = o - t[0]; let u = s.dot(p) * inv; if !(0.0..=1.0).contains(&u) { return false; } let q = s.cross(e1); let v = d.dot(q) * inv; if v < 0.0 || u + v > 1.0 { return false; } let l = e2.dot(q) * inv; l > 1e-4 && l < far }
#[cfg(test)]
mod tests { use super::*;
    /// Every face of a closed shape about the origin looks outward, and so do its normals.
    fn outward(m: &MeshData) { for t in m.indices.chunks_exact(3) { let p = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos)); let n = (p[1] - p[0]).cross(p[2] - p[0]); if n.length() < 1e-7 { continue; } let mid = (p[0] + p[1] + p[2]) / 3.0; assert!(n.dot(mid) > 0.0, "inward face at {mid}"); for k in t { let v = &m.verts[*k as usize]; assert!(vec3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32).dot(n) > 0.0, "normal against face at {mid}"); } } }
    #[test] fn cubes() { let i = Ink::matte(0xffffff); outward(&Build::new().cube(Vec3::ZERO, vec3(1.0, 2.0, 3.0), 0.0, i).mesh()); outward(&Build::new().cube(Vec3::ZERO, vec3(1.0, 2.0, 3.0), 0.1, i).mesh()); }
    #[test] fn rounds() { let i = Ink::matte(0xffffff); outward(&Build::new().ball(Vec3::ZERO, Vec3::ONE, 8, 12, i).mesh()); outward(&Build::new().drum(vec3(0.0, -0.5, 0.0), 1.0, 1.0, 12, i).mesh()); outward(&Build::new().bar(vec3(-1.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), 0.3, 0.3, 8, i).mesh()); }
    #[test] fn tubes() { outward(&Build::new().tube(&[vec3(-1.0, 0.0, 0.0), Vec3::ZERO, vec3(1.0, 0.0, 0.0)], 8, |_| 0.3, Ink::matte(0xffffff)).mesh()); }
    #[test] fn mirrored() { outward(&Build::new().within(Mat4::from_scale(vec3(1.0, 1.0, -1.0)), |b| b.cube(Vec3::ZERO, Vec3::ONE, 0.1, Ink::matte(0xffffff))).mesh()); }
}
