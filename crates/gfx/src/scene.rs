//! What the renderer keeps on the GPU: the models in one pair of buffers, the ground and the static sets in pooled pages.
use crate::cull::{Cluster, MAX_LODS};
use crate::ground::{self, Part};
use fas_draw::{Anim, ChunkKey, ChunkMesh, Instance, Mat, Model, ModelId, SetKey, Vertex};
use glam::{Affine3A, Mat4, Vec3};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Range { pub first: u32, pub count: u32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Lod { pub solid: Range, pub glass: Range, pub near: f32, pub far: f32, /// Has leaves, cloth or weed: seen from both sides.
    pub two: bool, /// Where its pieces for folding begin, and how many (0: it has none).
    pub piece: u32, pub pieces: u32 }
#[derive(Clone, Debug, Default)]
pub struct ModelInfo { pub lods: Vec<Lod>, pub centre: Vec3, pub radius: f32, /// How far it reaches from the origin along each axis.
    pub half: Vec3 }
impl ModelInfo {
    pub fn far(&self) -> f32 { self.lods.last().map_or(0.0, |l| l.far) }
    /// The length the vertex animation measures a body by.
    pub fn measure(&self, anim: u8) -> f32 {
        match anim { a if a == Anim::Flap as u8 => self.half.z, a if a == Anim::Pulse as u8 => self.half.y, _ => self.half.x }
    }
}

/// Distances as the shader reads them from a corner's two spare bytes: sixteen steps to a doubling.
pub fn code(d: f32) -> u8 { if d > 0.0 { (16.0 * (4.0 * d).log2()).round().clamp(1.0, 255.0) as u8 } else { 1 } }
pub fn decode(c: u8) -> f32 { if c == 0 { 0.0 } else { 0.25 * (c as f32 / 16.0).exp2() } }
pub fn two_sided(v: &Vertex) -> bool { v.kind[0] >= Mat::Leaf as u8 && v.kind[0] <= Mat::Weed as u8 }

/// Triangles in a piece. The shader's `PIECE` corners are three times this.
pub const PIECE: usize = 32;
/// Meshes of more triangles than this are never folded.
const FOLDED: usize = 1024;
/// The small meshes once more, for drawing many different ones in one call: the vertex shader looks its corner up here.
/// `ends` holds three numbers of `points` and `looks` a triangle, each mesh beginning on a new piece.
#[derive(Default)]
pub struct Folds { pub points: Vec<[u32; 4]>, pub looks: Vec<[u32; 2]>, pub ends: Vec<u32> }
/// A copy's last word: the length its movement is measured by (a half float), and which piece of a fold it is.
pub fn spare(half: f32, piece: u32) -> f32 {
    let b = half.max(0.0).to_bits(); let e = (b >> 23) as i32 - 112;
    let h = if !half.is_finite() || e <= 0 { 0 } else if e >= 31 { 0x7bff } else { (e as u32) << 10 | (b >> 13 & 0x3ff) };
    f32::from_bits(piece << 16 | h)
}

/// Every model's corners and triangles in two lists, the indices already counted from the lists' start (WebGL2 has no base vertex).
pub fn pack(models: &[Model]) -> (Vec<ModelInfo>, Vec<Vertex>, Vec<u32>, Folds) {
    let mut folds = Folds::default();
    let (mut infos, mut verts, mut indices) = (Vec::with_capacity(models.len()), Vec::new(), Vec::new());
    for m in models {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        let mut info = ModelInfo::default();
        let mut near = 0u8;
        for (mesh, far) in m.lods.iter().take(MAX_LODS) {
            let far = code(*far).max(near.saturating_add(1));
            let base = verts.len() as u32;
            let (a, b) = mesh.bounds();
            if !mesh.verts.is_empty() { lo = lo.min(a); hi = hi.max(b); }
            verts.extend(mesh.verts.iter().map(|v| { let mut v = *v; v.kind[2] = near; v.kind[3] = far; v }));
            let whole = |t: &&[u32]| t.len() == 3 && t.iter().all(|&i| (i as usize) < mesh.verts.len());
            let clear = |t: &[u32]| mesh.verts[t[0] as usize].kind[0] == Mat::Glass as u8;
            let mut put = |glass: bool| {
                let first = indices.len() as u32;
                for t in mesh.indices.chunks(3).filter(whole).filter(|t| clear(t) == glass) { indices.extend(t.iter().map(|i| i + base)); }
                Range { first, count: indices.len() as u32 - first }
            };
            let (solid, glass) = (put(false), put(true));
            let (piece, pieces) = ((folds.ends.len() / (3 * PIECE)) as u32, (solid.count as usize / 3).div_ceil(PIECE) as u32);
            let fits = solid.count > 0 && solid.count as usize <= 3 * FOLDED && piece + pieces < 1 << 16;
            if fits {
                let at = folds.points.len() as u32;
                for v in &verts[base as usize..] { let w: &[u32; 6] = bytemuck::cast_ref(v); folds.points.push([w[0], w[1], w[2], w[3]]); folds.looks.push([w[4], w[5]]); }
                folds.ends.extend(indices[solid.first as usize..(solid.first + solid.count) as usize].iter().map(|i| i - base + at));
                // Filled up with triangles of no size.
                folds.ends.resize((piece + pieces) as usize * 3 * PIECE, at);
            }
            info.lods.push(Lod { solid, glass, near: decode(near), far: decode(far), two: mesh.verts.iter().any(two_sided), piece, pieces: if fits { pieces } else { 0 } });
            near = far;
        }
        if lo.x <= hi.x { info.centre = (lo + hi) * 0.5; info.radius = (hi - lo).length() * 0.5; info.half = lo.abs().max(hi.abs()); }
        infos.push(info);
    }
    (infos, verts, indices, folds)
}

/// Where something was put: a page and where in it, in units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot { pub page: u16, pub first: u32, pub count: u32 }
/// What is free in one page: (first, count), in order, never touching.
#[derive(Debug, Default)]
pub struct Free(Vec<(u32, u32)>);
impl Free {
    pub fn new(n: u32) -> Self { Self(vec![(0, n)]) }
    pub fn take(&mut self, n: u32) -> Option<u32> {
        // The tightest gap that holds it, to keep the big ones big.
        let i = self.0.iter().enumerate().filter(|(_, g)| g.1 >= n).min_by_key(|(_, g)| g.1)?.0;
        let at = self.0[i].0;
        if self.0[i].1 == n { self.0.remove(i); } else { self.0[i].0 += n; self.0[i].1 -= n; }
        Some(at)
    }
    pub fn give(&mut self, first: u32, n: u32) {
        let i = self.0.partition_point(|g| g.0 < first);
        self.0.insert(i, (first, n));
        if i + 1 < self.0.len() && self.0[i].0 + self.0[i].1 == self.0[i + 1].0 { self.0[i].1 += self.0[i + 1].1; self.0.remove(i + 1); }
        if i > 0 && self.0[i - 1].0 + self.0[i - 1].1 == self.0[i].0 { self.0[i - 1].1 += self.0[i].1; self.0.remove(i); }
    }
}
/// Fixed pages that things are put in and taken out of: never copied or grown, which WebGL2's index buffers could not be.
pub struct Pool { pub pages: Vec<(wgpu::Buffer, Free)>, unit: u32, per_page: u32, usage: wgpu::BufferUsages, label: &'static str }
impl Pool {
    pub fn new(label: &'static str, unit: usize, page_bytes: u32, usage: wgpu::BufferUsages) -> Self { Self { pages: vec![], unit: unit as u32, per_page: page_bytes / unit as u32, usage: usage | wgpu::BufferUsages::COPY_DST, label } }
    pub fn take(&mut self, d: &wgpu::Device, n: u32) -> Spot {
        for (p, (_, free)) in self.pages.iter_mut().enumerate() { if let Some(first) = free.take(n) { return Spot { page: p as u16, first, count: n }; } }
        let size = self.per_page.max(n);
        let buf = d.create_buffer(&wgpu::BufferDescriptor { label: Some(self.label), size: size as u64 * self.unit as u64, usage: self.usage, mapped_at_creation: false });
        let mut free = Free::new(size); let first = free.take(n).unwrap_or(0);
        self.pages.push((buf, free));
        Spot { page: (self.pages.len() - 1) as u16, first, count: n }
    }
    pub fn write(&self, q: &wgpu::Queue, s: Spot, bytes: &[u8]) { if !bytes.is_empty() { q.write_buffer(&self.pages[s.page as usize].0, s.first as u64 * self.unit as u64, bytes); } }
    pub fn give(&mut self, s: Spot) { if s.count > 0 { self.pages[s.page as usize].1.give(s.first, s.count); } }
    pub fn bytes(&self) -> u64 { self.pages.iter().map(|p| p.0.size()).sum() }
}

pub struct Chunk { pub verts: Spot, pub indices: Spot, pub origin: Vec3, pub centre: Vec3, pub ext: Vec3, pub two: bool, /// Metres from which the thinned ground does for it.
    pub thin: f32, pub full: Range, pub fair: Range, pub rough: Range, steep: Part, steeps: [u32; 33] }
impl Chunk {
    pub fn casts(&self, sun_y: f32) -> Range { let p = ground::Lists::casts(self.steep, &self.steeps, sun_y); Range { first: p.first, count: p.count } }
}
pub enum Copies { /// Few: kept here, and sent each frame with what else is drawn of the same model.
    Few(Vec<Instance>), /// Many: kept on the GPU in clusters.
    Many(Spot, Vec<Cluster>) }
pub struct Group { pub model: u16, pub copies: Copies }
pub struct Set { pub centre: Vec3, pub radius: f32, pub groups: Vec<Group>, pub root: Affine3A, pub moving: bool, pub stamp: u32, /// Which root uniform (0: none, the world).
    pub slot: u16 }

/// Above this many copies of one model in a set they stay on the GPU; below, sending them costs less than a draw call.
/// (And sent, they are folded together with other models, and each is drawn at its own level only.)
pub const FEW: usize = 400;
pub struct Scene {
    pub models: Vec<ModelInfo>, pub verts: Pool, pub indices: Pool, pub copies: Pool,
    pub chunks: HashMap<ChunkKey, Chunk>, pub sets: Vec<Option<Set>>, pub by_key: HashMap<SetKey, u32>, vacant: Vec<u32>,
    /// By model: the small groups of the sets, (set, group).
    pub few: Vec<Vec<(u32, u32)>>,
}
impl Scene {
    pub fn new(models: Vec<ModelInfo>) -> Self {
        use wgpu::BufferUsages as U;
        Self { few: vec![vec![]; models.len()], models, verts: Pool::new("ground corners", size_of::<Vertex>(), 6 << 20, U::VERTEX), indices: Pool::new("ground triangles", 4, 4 << 20, U::INDEX), copies: Pool::new("static copies", size_of::<Instance>(), 2 << 20, U::VERTEX), chunks: HashMap::new(), sets: vec![], by_key: HashMap::new(), vacant: vec![] }
    }
    pub fn put_chunk(&mut self, d: &wgpu::Device, q: &wgpu::Queue, k: ChunkKey, c: ChunkMesh) {
        self.drop_chunk(k);
        let n = c.mesh.verts.len() as u32;
        if c.mesh.is_empty() || n == 0 || !c.origin.is_finite() || c.mesh.indices.iter().any(|&i| i >= n) { return; }
        let (lo, hi) = c.mesh.bounds();
        if !(lo.is_finite() && hi.is_finite()) { return; }
        let mut l = ground::lists(&c.mesh, k.lod == 0, c.origin.y + lo.y < -4.0);
        let verts = self.verts.take(d, n); let indices = self.indices.take(d, l.indices.len() as u32);
        for i in &mut l.indices { *i += verts.first; }
        let range = |p: Part| Range { first: indices.first + p.first, count: p.count };
        self.verts.write(q, verts, bytemuck::cast_slice(&c.mesh.verts)); self.indices.write(q, indices, bytemuck::cast_slice(&l.indices));
        self.chunks.insert(k, Chunk { verts, indices, origin: c.origin, centre: c.origin + (lo + hi) * 0.5, ext: (hi - lo) * 0.5, two: c.mesh.verts.iter().any(two_sided),
            thin: if k.lod == 0 { 90.0 } else { 0.0 }, full: range(l.full), fair: range(l.fair), rough: range(l.rough), steep: Part { first: indices.first + l.steep.first, ..l.steep }, steeps: l.steeps });
    }
    pub fn drop_chunk(&mut self, k: ChunkKey) { if let Some(c) = self.chunks.remove(&k) { self.verts.give(c.verts); self.indices.give(c.indices); } }
    pub fn put_set(&mut self, d: &wgpu::Device, q: &wgpu::Queue, k: SetKey, groups: Vec<(ModelId, Vec<Instance>)>) {
        self.drop_set(k);
        let id = self.vacant.pop().unwrap_or_else(|| { self.sets.push(None); self.sets.len() as u32 - 1 });
        let mut out = Vec::with_capacity(groups.len());
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for (m, mut list) in groups {
            let Some(info) = self.models.get(m.0 as usize) else { continue };
            list.retain(|i| i.rows.iter().flatten().all(|v| v.is_finite()));
            if list.is_empty() || info.lods.is_empty() { continue; }
            for i in &mut list {
                i.spare = spare(info.measure(i.anim[0]), 0);
                let (c, r) = crate::cull::sphere(i, info);
                lo = lo.min(c - r); hi = hi.max(c + r);
            }
            // Ghosts, thinned and mirrored copies are sorted out one by one, so they are always sent.
            let plain = list.iter().all(|i| i.tint[3] == 255 && i.anim[2] & (fas_draw::GHOST | fas_draw::REFUSED) == 0 && !crate::cull::mirrored(i));
            let copies = if list.len() <= FEW || !plain { self.few[m.0 as usize].push((id, out.len() as u32)); Copies::Few(list) } else {
                let clusters = crate::cull::cluster(&mut list, info);
                let spot = self.copies.take(d, list.len() as u32);
                self.copies.write(q, spot, bytemuck::cast_slice(&list));
                Copies::Many(spot, clusters)
            };
            out.push(Group { model: m.0, copies });
        }
        if lo.x > hi.x { lo = Vec3::ZERO; hi = Vec3::ZERO; }
        self.sets[id as usize] = Some(Set { centre: (lo + hi) * 0.5, radius: (hi - lo).length() * 0.5, groups: out, root: Affine3A::IDENTITY, moving: false, stamp: 0, slot: 0 });
        self.by_key.insert(k, id);
    }
    pub fn drop_set(&mut self, k: SetKey) {
        let Some(id) = self.by_key.remove(&k) else { return };
        if let Some(s) = self.sets[id as usize].take() {
            for g in s.groups { match g.copies { Copies::Few(_) => self.few[g.model as usize].retain(|e| e.0 != id), Copies::Many(spot, _) => self.copies.give(spot) } }
        }
        self.vacant.push(id);
    }
    /// Puts the moving sets where they are now; the others at the origin. Adds the root uniforms they need.
    pub fn place(&mut self, roots: &[(SetKey, Mat4)], stamp: u32, out: &mut Vec<Root>) {
        for (k, m) in roots {
            if !m.is_finite() { continue; }
            if let Some(s) = self.by_key.get(k).and_then(|&i| self.sets[i as usize].as_mut()) { s.root = Affine3A::from_mat4(*m); s.stamp = stamp; }
        }
        for s in self.sets.iter_mut().flatten() {
            s.moving = s.stamp == stamp; s.slot = 0;
            if !s.moving { s.root = Affine3A::IDENTITY; }
            else if out.len() < u16::MAX as usize && s.groups.iter().any(|g| matches!(g.copies, Copies::Many(..))) { s.slot = out.len() as u16; out.push(Root::new(Mat4::from(s.root))); }
        }
    }
}

/// The uniform of group 1: where a set stands. As solid.wgsl has it, padded to what an offset may be.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Root { pub rows: [[f32; 4]; 3], pub extra: [f32; 4], pad: [[f32; 4]; 12] }
impl Root {
    pub fn new(m: Mat4) -> Self { let r = m.transpose(); Self { rows: [r.x_axis.into(), r.y_axis.into(), r.z_axis.into()], extra: [1.0, 1.0, 0.0, 0.0], pad: [[0.0; 4]; 12] } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn room_is_given_back_whole() {
        let mut f = Free::new(100);
        let a = f.take(10).unwrap(); let b = f.take(20).unwrap(); let c = f.take(30).unwrap();
        f.give(b, 20); assert_eq!(f.take(20), Some(b)); f.give(b, 20);
        f.give(a, 10); f.give(c, 30);
        assert_eq!(f.0, vec![(0, 100)]); assert_eq!(f.take(101), None);
    }
    #[test]
    fn distances_survive_their_byte() {
        for d in [1.0f32, 7.0, 40.0, 300.0, 5000.0] { let e = decode(code(d)); assert!((e / d - 1.0).abs() < 0.03, "{d} {e}"); }
        assert_eq!(code(f32::NAN), 1); assert_eq!(code(f32::INFINITY), 255);
    }
}
