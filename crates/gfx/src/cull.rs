//! What is seen, how finely, and in what order: turns a frame's copies into one stream and a short list of draws.
use crate::scene::{Copies, Lod, ModelInfo, PIECE, Range, Scene, spare};
use fas_draw::{DrawList, GHOST, Instance, NO_SHADOW, REFUSED};
use glam::{Affine3A, Mat4, Vec3, Vec4};

pub const MAX_LODS: usize = 6;
pub const CLUSTER: usize = 48;
/// A handful of neighbouring copies in a static set: the sphere round their origins, what they reach past it, and their scales.
#[derive(Clone, Copy, Debug)]
pub struct Cluster { pub centre: Vec3, pub spread: f32, pub reach: f32, pub small: f32, pub large: f32, pub first: u32, pub count: u32, pub shades: bool }

pub fn scale(i: &Instance) -> f32 {
    let r = &i.rows; let c = |k: usize| r[0][k] * r[0][k] + r[1][k] * r[1][k] + r[2][k] * r[2][k];
    c(0).max(c(1)).max(c(2)).sqrt()
}
/// Turned inside out (one axis backward, say): its corners run the other way round.
pub fn mirrored(i: &Instance) -> bool { let r = i.rows.map(|r| Vec3::new(r[0], r[1], r[2])); r[0].dot(r[1].cross(r[2])) < 0.0 }
/// A sphere that holds a copy, however its corners move.
pub fn sphere(i: &Instance, m: &ModelInfo) -> (Vec3, f32) { sphere_at(i, m, scale(i)) }
#[inline]
fn sphere_at(i: &Instance, m: &ModelInfo, s: f32) -> (Vec3, f32) {
    if i.anim[0] != 0 { return (i.pos(), (m.centre.length() + m.radius) * s * 1.1); }
    let c = m.centre; let at = |k: usize| i.rows[k][0] * c.x + i.rows[k][1] * c.y + i.rows[k][2] * c.z + i.rows[k][3];
    (Vec3::new(at(0), at(1), at(2)), m.radius * s + 0.1)
}
/// Sorts the copies along a Z curve and cuts them into clusters.
pub fn cluster(list: &mut [Instance], m: &ModelInfo) -> Vec<Cluster> {
    let (lo, hi) = list.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), i| (a.min(i.pos()), b.max(i.pos())));
    let k = 1023.0 / (hi - lo).max_element().max(1e-3);
    let spread = |v: f32| { let mut x = v as u32 & 1023; x = (x | x << 16) & 0x30000ff; x = (x | x << 8) & 0x300f00f; x = (x | x << 4) & 0x30c30c3; (x | x << 2) & 0x9249249 };
    list.sort_by_cached_key(|i| { let p = (i.pos() - lo) * k; spread(p.x) | spread(p.z) << 1 | spread(p.y) << 2 });
    list.chunks(CLUSTER).enumerate().map(|(n, c)| {
        let (a, b) = c.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), i| (a.min(i.pos()), b.max(i.pos())));
        let centre = (a + b) * 0.5;
        let mut out = Cluster { centre, spread: 0.0, reach: 0.0, small: f32::MAX, large: 1e-4, first: (n * CLUSTER) as u32, count: c.len() as u32, shades: false };
        for i in c {
            let s = scale(i).max(1e-4); let (p, r) = sphere(i, m);
            out.spread = out.spread.max(centre.distance(i.pos())); out.reach = out.reach.max(centre.distance(p) + r);
            out.small = out.small.min(s); out.large = out.large.max(s); out.shades |= i.anim[2] & NO_SHADOW == 0;
        }
        out
    }).collect()
}

/// One shadow map's box: takes a world point to (u, v, depth).
#[derive(Clone, Copy, Debug)]
pub struct Box3 { pub m: Mat4, /// A metre in u, and in depth.
    pub per: f32, pub deep: f32, /// Smaller than this (metres) casts nothing worth drawing here.
    pub least: f32, /// Toward the sun; and how far from the eye the map is looked up at all.
    pub dir: Vec3, pub reach: f32 }
pub struct View { pub eye: Vec3, pub fwd: Vec3, /// The four side planes by parts: x's, y's, z's of their normals (pointing in).
    pub planes: [Vec4; 3], /// Distances are multiplied by this to choose a LOD.
    pub lod: f32, /// A radius over a distance smaller than this is under a pixel.
    pub speck: f32, pub shadows: [Option<Box3>; 3], /// The sine of the sun's height.
    pub sun_y: f32, /// Ground wholly below these heights is hidden by the water over it; or nearly, and needs no care.
    pub hidden: f32, pub dim: f32, /// The side planes again, opened wider: a shadow that falls outside these is not seen before its map is drawn again.
    pub cast: [Vec4; 3], /// Whether small models may be drawn as pieces (their pipelines are made).
    pub fold: bool, /// Nothing that can be shaded lies lower than this.
    pub floor: f32 }
pub const SEEN: u8 = 1;
/// Metres the eye may go before a far shadow map is drawn again.
const ROOM: f32 = 10.0;
/// The four side planes (their normals pointing in, by parts) of an eye looking along `fwd` with these tans of its half angles.
pub fn planes(fwd: Vec3, right: Vec3, up: Vec3, tan_x: f32, tan_y: f32) -> [Vec4; 3] {
    let side = |v: Vec3, t: f32| (fwd * t + v).normalize_or(fwd);
    let (a, b, c, d) = (side(right, tan_x), side(-right, tan_x), side(up, tan_y), side(-up, tan_y));
    [Vec4::new(a.x, b.x, c.x, d.x), Vec4::new(a.y, b.y, c.y, d.y), Vec4::new(a.z, b.z, c.z, d.z)]
}
impl View {
    /// Bit 0: in the picture. Bits 1 to 3: in those shadow maps.
    #[inline]
    pub fn mask(&self, c: Vec3, r: f32) -> u8 {
        let d = c - self.eye;
        let side = self.planes[0] * d.x + self.planes[1] * d.y + self.planes[2] * d.z;
        let mut m = (side.cmpge(Vec4::splat(-r)).all() && d.dot(self.fwd) > -r) as u8;
        for (i, b) in self.shadows.iter().enumerate() {
            if let Some(b) = b && r > b.least {
                let p = b.m.transform_point3(c); let k = r * b.per; let z = r * b.deep;
                if (p.x - 0.5).abs() < 0.5 + k && (p.y - 0.5).abs() < 0.5 + k && p.z - z < 1.0 && p.z + z > 0.0 {
                    // Its shadow runs from it away from the sun to the box's far side: is any of that where the eye looks?
                    // No farther than to the lowest ground there is.
                    let end = d - b.dir * (((1.0 - p.z).max(0.0) / b.deep).min((c.y + r - self.floor).max(0.0) / b.dir.y.max(0.05)) + r); let r = r + ROOM;
                    let (s0, s1) = (self.cast[0] * d.x + self.cast[1] * d.y + self.cast[2] * d.z, self.cast[0] * end.x + self.cast[1] * end.y + self.cast[2] * end.z);
                    let (a0, a1) = (d.dot(self.fwd), end.dot(self.fwd));
                    if s0.max(s1).cmpge(Vec4::splat(-r)).all() && a0.max(a1) > -r && a0.min(a1) < b.reach * 1.1 + r { m |= 2 << i; }
                }
            }
        }
        m
    }
    /// The same for an upright box.
    pub fn mask_box(&self, c: Vec3, e: Vec3) -> u8 {
        let mut m = self.mask(c, e.length());
        let d = c - self.eye; let a = self.planes.map(|p| p.abs());
        let side = self.planes[0] * d.x + self.planes[1] * d.y + self.planes[2] * d.z + a[0] * e.x + a[1] * e.y + a[2] * e.z;
        if !side.cmpge(Vec4::ZERO).all() { m &= !SEEN; }
        m
    }
}

/// One draw call: some triangles of one mesh, many copies.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Draw { pub key: u64, /// 0 closed shapes, 1 seen from both sides, 2 where some are fading (or mirrored); plus 3 for pieces, which the
    /// vertex shader looks up for itself: there a "copy" is a piece of a copy.
    pub pipe: u8, /// Copies' buffer: 0 the frame's stream, else a page of the static ones, plus 1.
    pub from: u16, /// Corners and triangles: 0 the models, else the ground's page, plus 1.
    pub verts: u16, pub indices: u16, pub root: u16, pub first: u32, pub count: u32, pub tri: Range }
#[derive(Default)]
pub struct Draws {
    pub stream: Vec<Instance>, pub solid: Vec<Draw>, pub glass: Vec<Draw>, pub ghost: Vec<Draw>, pub shadow: [Vec<Draw>; 3], pub hand: Vec<Draw>, pub hand_glass: Vec<Draw>,
    /// By LOD, then: plain, fading, ghosts, the three shadow maps. Kept from frame to frame, always left empty.
    sort: Vec<[Vec<Instance>; 6]>, near: Vec<[f32; 6]>, sets: Vec<u8>,
    /// Pieces for the picture and the three shadow maps, by pipeline. Left empty too.
    fold: [[Vec<Instance>; 3]; 4],
}
/// Models before the ground, then by pipeline, then near to far.
fn key(pipe: u8, verts: u16, d: f32) -> u64 { (verts.min(1) as u64) << 62 | (pipe as u64) << 56 | (verts as u64) << 40 | (d.max(0.0) * 64.0).min(4e9) as u64 }
/// A shadow map takes a coarser level than the picture: what is so many times as far off has.
const COARSE: [f32; 3] = [1.0, 1.7, 3.0];
/// In a copy's flags: its level was chosen here, and the shadow shader is not to ask again.
const CHOSEN: u8 = 128;
/// Up to so many pieces of one mesh are folded in with others; more are worth a draw of their own.
const FOLD: usize = 224;
const PLAIN: usize = 0; const FADING: usize = 1; const GHOSTS: usize = 2; const CAST: usize = 3;
fn solid(to: &mut Vec<Draw>, l: &Lod, fading: bool, near: f32, d: Draw) {
    if l.solid.count == 0 || d.count == 0 { return; }
    let pipe = if fading { 2 } else { l.two as u8 };
    to.push(Draw { key: key(pipe, d.verts, near), pipe, tri: l.solid, ..d });
}
/// Adds a draw, or lengthens one of the last few if it goes straight on from it.
fn join(to: &mut Vec<Draw>, l: &Lod, fading: bool, near: f32, d: Draw) {
    let pipe = if fading { 2 } else { l.two as u8 };
    for e in to.iter_mut().rev().take(3) {
        if e.pipe == pipe && e.from == d.from && e.root == d.root && e.tri == l.solid && e.first + e.count == d.first { e.count += d.count; e.key = e.key.min(key(pipe, 0, near)); return; }
    }
    solid(to, l, fading, near, d);
}
impl Draws {
    fn clear(&mut self) {
        self.stream.clear(); self.solid.clear(); self.glass.clear(); self.ghost.clear(); self.hand.clear(); self.hand_glass.clear();
        for s in &mut self.shadow { s.clear(); }
        if self.sort.is_empty() { self.sort.resize_with(MAX_LODS, Default::default); self.near.resize(MAX_LODS, [f32::MAX; 6]); }
    }
    #[inline]
    fn add(&mut self, v: &View, m: &ModelInfo, far: f32, i: &Instance, root: Option<&Affine3A>) {
        let moved;
        let i = match root {
            None => i,
            Some(a) => { moved = Instance { tint: i.tint, anim: i.anim, phase: i.phase, ..Instance::new(Mat4::from(*a * Affine3A::from_mat4(i.mat()))) }; &moved }
        };
        let s = scale(i);
        let away = i.pos().distance(v.eye);
        let d = away * v.lod / s.max(1e-4);
        // Written so that what is not a number goes no further either.
        if d.is_nan() || d >= far { return; }
        let (c, r) = sphere_at(i, m, s);
        let mut mask = v.mask(c, r);
        let ghost = i.anim[2] & (GHOST | REFUSED) != 0;
        if r < away * v.speck { mask &= !SEEN; }
        if ghost || i.anim[2] & NO_SHADOW != 0 { mask &= SEEN; }
        if mask == 0 { return; }
        let copy = Instance { spare: spare(m.measure(i.anim[0]), 0), ..*i };
        for (n, l) in m.lods.iter().enumerate() {
            if d >= l.far || d <= l.near * 0.9 { continue; }
            if mask & SEEN != 0 {
                let b = if ghost { GHOSTS } else if i.tint[3] < 255 || d > l.far * 0.9 || d < l.near || mirrored(i) { FADING } else { PLAIN };
                self.sort[n][b].push(copy); self.near[n][b] = self.near[n][b].min(away);
            }
        }
        if mask > SEEN && let Some(last) = m.lods.last() {
            let cast = Instance { anim: [i.anim[0], i.anim[1], i.anim[2] | CHOSEN, i.anim[3]], ..copy };
            for k in 0..3 { if mask & 2 << k != 0 {
                let at = (d * COARSE[k]).min(last.near).max(d);
                if let Some(n) = m.lods.iter().position(|l| at < l.far * 0.95).or((d < last.far).then_some(m.lods.len() - 1)) { self.sort[n][CAST + k].push(cast); }
            } }
        }
    }
    fn flush(&mut self, m: &ModelInfo, fold: bool) {
        for (n, l) in m.lods.iter().enumerate() {
            for b in 0..6 {
                let list = &mut self.sort[n][b];
                if list.is_empty() { continue; }
                let thin = b >= CAST && list.iter().any(|i| i.tint[3] < 255);
                if fold && b != GHOSTS && l.glass.count == 0 && l.pieces > 0 && (l.pieces == 1 || l.pieces as usize * list.len() <= FOLD) {
                    let to = &mut self.fold[if b >= CAST { b - CAST + 1 } else { 0 }][if b == FADING || thin { 2 } else { l.two as usize }];
                    for i in list.drain(..) { let own = i.spare.to_bits() & 0xffff; for p in l.piece..l.piece + l.pieces { to.push(Instance { spare: f32::from_bits(p << 16 | own), ..i }); } }
                    self.near[n][b] = f32::MAX;
                    continue;
                }
                let d = Draw { first: self.stream.len() as u32, count: list.len() as u32, ..Draw::default() };
                self.stream.append(list);
                let near = std::mem::replace(&mut self.near[n][b], f32::MAX);
                match b {
                    PLAIN | FADING => { solid(&mut self.solid, l, b == FADING, near, d); if l.glass.count > 0 { self.glass.push(Draw { key: !key(0, 0, near), tri: l.glass, ..d }); } }
                    GHOSTS => for t in [l.solid, l.glass] { if t.count > 0 { self.ghost.push(Draw { key: !key(0, 0, near), tri: t, ..d }); } },
                    _ => solid(&mut self.shadow[b - CAST], l, thin, 0.0, d),
                }
            }
        }
    }
    pub fn gather(&mut self, scene: &Scene, v: &View, list: &DrawList, hand: &DrawList) {
        self.clear();
        let mut masks = std::mem::take(&mut self.sets);
        masks.clear();
        masks.extend(scene.sets.iter().map(|s| s.as_ref().map_or(0, |s| if s.moving { v.mask(s.root.transform_point3(s.centre), s.radius * 1.01) } else { v.mask(s.centre, s.radius) })));
        for (n, m) in scene.models.iter().enumerate() {
            let far = m.far();
            if let Some(l) = list.by_model.get(n) { for i in l { self.add(v, m, far, i, None); } }
            for &(s, g) in &scene.few[n] {
                if masks[s as usize] == 0 { continue; }
                if let Some(set) = &scene.sets[s as usize] && let Some(Copies::Few(l)) = set.groups.get(g as usize).map(|g| &g.copies) { for i in l { self.add(v, m, far, i, set.moving.then_some(&set.root)); } }
            }
            self.flush(m, v.fold);
        }
        for (s, &mask) in scene.sets.iter().zip(&masks) {
            let Some(s) = s else { continue };
            if mask == 0 { continue; }
            for g in &s.groups {
                if let Copies::Many(spot, clusters) = &g.copies {
                    let d = Draw { from: spot.page + 1, root: s.slot, first: spot.first, ..Draw::default() };
                    self.many(v, &scene.models[g.model as usize], s.moving.then_some(&s.root), d, clusters);
                }
            }
        }
        self.sets = masks;
        for c in scene.chunks.values() {
            let mask = v.mask_box(c.centre, c.ext);
            if mask == 0 { continue; }
            let top = c.centre.y + c.ext.y;
            if top < v.hidden { continue; }
            let near = ((c.centre - v.eye).abs() - c.ext).max(Vec3::ZERO).length();
            let tri = if top < v.dim { c.rough } else if near < c.thin { c.full } else { c.fair };
            let casts = c.casts(v.sun_y);
            if mask & SEEN == 0 && casts.count == 0 { continue; }
            let d = Draw { first: self.stream.len() as u32, count: 1, verts: c.verts.page + 1, indices: c.indices.page + 1, ..Draw::default() };
            self.stream.push(Instance::new(Mat4::from_translation(c.origin)));
            if mask & SEEN != 0 { solid(&mut self.solid, &Lod { solid: tri, two: c.two, ..Lod::default() }, false, near, d); }
            // From both sides: those that count are turned from the sun.
            // The far map is too coarse to tell the thinned ground from the whole: there whichever is fewer triangles.
            for k in 0..3 { if mask & 2 << k != 0 { solid(&mut self.shadow[k], &Lod { solid: if k == 2 && c.fair.count < casts.count { c.fair } else { casts }, two: true, ..Lod::default() }, false, 0.0, d); } }
        }
        for (l, m) in hand.by_model.iter().zip(&scene.models) {
            let Some(lod) = m.lods.first() else { continue };
            if l.is_empty() { continue; }
            let d = Draw { first: self.stream.len() as u32, count: l.len() as u32, root: 1, ..Draw::default() };
            self.stream.extend(l.iter().map(|i| Instance { spare: spare(m.measure(i.anim[0]), 0), ..*i }));
            solid(&mut self.hand, lod, l.iter().any(|i| i.tint[3] < 255), 0.0, d);
            if lod.glass.count > 0 { self.hand_glass.push(Draw { tri: lod.glass, ..d }); }
        }
        for (t, pipes) in self.fold.iter_mut().enumerate() { for (p, list) in pipes.iter_mut().enumerate() {
            if list.is_empty() { continue; }
            let d = Draw { key: key(p as u8, 0, 0.0), pipe: p as u8 + 3, first: self.stream.len() as u32, count: list.len() as u32, tri: Range { first: 0, count: 3 * PIECE as u32 }, ..Draw::default() };
            self.stream.append(list);
            if t == 0 { self.solid.push(d); } else { self.shadow[t - 1].push(d); }
        } }
        for l in [&mut self.solid, &mut self.glass, &mut self.ghost].into_iter().chain(&mut self.shadow) { l.sort_unstable_by_key(|d| d.key); }
    }
    fn many(&mut self, v: &View, m: &ModelInfo, root: Option<&Affine3A>, base: Draw, clusters: &[Cluster]) {
        let grow = root.map_or(1.0, |r| r.matrix3.x_axis.length());
        for c in clusters {
            let centre = root.map_or(c.centre, |r| r.transform_point3(c.centre));
            let away = centre.distance(v.eye); let close = (away - c.spread * grow).max(0.0);
            let near = close * v.lod / (c.large * grow);
            if near >= m.far() { continue; }
            let mut mask = v.mask(centre, c.reach * grow);
            if !c.shades { mask &= SEEN; }
            if m.radius * c.large * grow < close * v.speck { mask &= !SEEN; }
            if mask == 0 { continue; }
            let far = (away + c.spread * grow) * v.lod / (c.small * grow);
            let d = Draw { first: base.first + c.first, count: c.count, ..base };
            for l in &m.lods {
                if near >= l.far || far <= l.near * 0.9 { continue; }
                if mask & SEEN != 0 {
                    join(&mut self.solid, l, near < l.near || far > l.far * 0.9, close, d);
                    if l.glass.count > 0 { self.glass.push(Draw { key: !key(0, 0, away), tri: l.glass, ..d }); }
                }
                for k in 0..3 { if mask & 2 << k != 0 { join(&mut self.shadow[k], l, false, 0.0, d); } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::pack;
    use fas_draw::{Mat, MeshData, Model, ModelId, Vertex};
    fn tri() -> MeshData { MeshData { verts: [Vec3::ZERO, Vec3::X, Vec3::Y].map(|p| Vertex::new(p, Vec3::Z, Vec3::ONE, Mat::Matte)).to_vec(), indices: vec![0, 1, 2] } }
    fn view() -> View {
        // Looking along +x from the origin, 90 degrees each way.
        let s = std::f32::consts::FRAC_1_SQRT_2;
        View { eye: Vec3::ZERO, fwd: Vec3::X, planes: [Vec4::splat(s), Vec4::new(0.0, 0.0, s, -s), Vec4::new(s, -s, 0.0, 0.0)], lod: 1.0, speck: 0.0, shadows: [None; 3], sun_y: 0.5, hidden: f32::MIN, dim: f32::MIN, cast: planes(Vec3::X, Vec3::Z, Vec3::Y, 2.0, 2.0), fold: true, floor: -1e4 }
    }
    #[test]
    fn only_what_is_ahead_and_near_enough_is_drawn_and_at_its_level() {
        let (infos, ..) = pack(&[Model { lods: vec![(tri(), 20.0), (tri(), 100.0)] }]);
        let scene = Scene::new(infos);
        let mut l = DrawList::default(); let mut d = Draws::default();
        for x in [5.0, -5.0, 50.0, 500.0, f32::NAN] { l.push(ModelId(0), Instance::at(Vec3::new(x, 0.0, 0.0), 0.0, 1.0)); }
        d.gather(&scene, &view(), &l, &DrawList::default());
        assert_eq!(d.stream.len(), 2);
        // Both are small: folded into one call, each with the piece of its own level.
        assert_eq!(d.solid.iter().map(|d| (d.pipe, d.count)).collect::<Vec<_>>(), [(3, 2)]);
        assert_eq!(d.stream.iter().map(|i| i.spare.to_bits() >> 16).collect::<Vec<_>>(), [0, 1]);
        // In the band between two levels it is drawn at both, each with its own half of the dots.
        l.clear(); l.push(ModelId(0), Instance::at(Vec3::new(19.0, 0.0, 0.0), 0.0, 1.0));
        d.gather(&scene, &view(), &l, &DrawList::default());
        assert_eq!(d.solid.iter().map(|d| (d.pipe, d.count)).collect::<Vec<_>>(), [(5, 2)]);
    }
    #[test]
    fn what_shades_nothing_seen_is_not_drawn_into_a_map() {
        // The sun in the east (+x) and low; the eye at the origin looks north (+z), 45 degrees each way.
        let dir = Vec3::new(0.94, 0.34, 0.0).normalize(); let right = Vec3::Y.cross(dir).normalize(); let up = dir.cross(right);
        let (per, deep) = (0.5 / 400.0, 1.0 / 1200.0);
        let row = |v: Vec3, w: f32| Vec4::new(v.x, v.y, v.z, w);
        let m = Mat4::from_cols(row(right * per, 0.5), row(-up * per, 0.5), row(-dir * deep, 0.6), Vec4::W).transpose();
        let b = Box3 { m, per, deep, least: 0.5, dir, reach: 340.0 };
        let v = View { fwd: Vec3::Z, planes: planes(Vec3::Z, Vec3::X, Vec3::Y, 1.0, 0.6), cast: planes(Vec3::Z, Vec3::X, Vec3::Y, 1.4, 1.0), shadows: [None, None, Some(b)], ..view() };
        let casts = |p: Vec3| v.mask(p, 5.0) & 8 != 0;
        // Ahead; east of the view (its shadow falls west, into it); west of it (falls away); behind; and far beyond the map's reach.
        assert!(casts(Vec3::new(0.0, 5.0, 100.0)) && casts(Vec3::new(250.0, 5.0, 100.0)));
        assert!(!casts(Vec3::new(-250.0, 5.0, 60.0)) && !casts(Vec3::new(0.0, 5.0, -80.0)) && !casts(Vec3::new(-30.0, 5.0, 395.0)));
        // Far to the east it still shades what is seen when the ground may lie deep, but not when it lies just under it.
        let flat = View { floor: 0.0, ..v };
        assert!(casts(Vec3::new(700.0, 5.0, 100.0)) && flat.mask(Vec3::new(160.0, 5.0, 100.0), 5.0) & 8 != 0 && flat.mask(Vec3::new(700.0, 5.0, 100.0), 5.0) & 8 == 0);
    }
    #[test]
    fn a_length_survives_its_half() {
        for h in [0.02f32, 0.4, 1.0, 13.7, 900.0] {
            let b = spare(h, 40000).to_bits(); assert_eq!(b >> 16, 40000);
            let back = f32::from_bits((b & 0xffff) << 13).to_bits() as u64 + (112u64 << 23);
            assert!((f32::from_bits(back as u32) / h - 1.0).abs() < 0.002, "{h}");
        }
        assert_eq!(spare(f32::NAN, 1).to_bits(), 1 << 16); assert_eq!(spare(-1.0, 0).to_bits(), 0);
    }
    #[test]
    fn clusters_hold_every_copy_once() {
        let (infos, ..) = pack(&[Model::single(tri(), 100.0)]);
        let mut l: Vec<_> = (0..500).map(|i| Instance::at(Vec3::new((i * 37 % 101) as f32, 0.0, (i * 53 % 97) as f32), 0.0, 1.0 + (i % 3) as f32)).collect();
        let c = cluster(&mut l, &infos[0]);
        assert_eq!(c.iter().map(|c| c.count).sum::<u32>(), 500);
        for k in &c { for i in &l[k.first as usize..(k.first + k.count) as usize] { let (p, r) = sphere(i, &infos[0]); assert!(p.distance(k.centre) + r <= k.reach + 1e-3); } }
    }
    /// `cargo test --profile fast -p fas_gfx twenty -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn twenty_thousand_are_sorted_fast() {
        let (infos, ..) = pack(&vec![Model { lods: vec![(tri(), 40.0), (tri(), 120.0), (tri(), 400.0)] }; 40]);
        let scene = Scene::new(infos);
        let mut l = DrawList::default(); let mut d = Draws::default();
        for i in 0..20000 { let a = i as f32 * 0.77; let r = 5.0 + (i % 300) as f32; l.push(ModelId((i % 40) as u16), Instance::at(Vec3::new(a.cos() * r, 0.0, a.sin() * r), a, 1.0)); }
        let b = |w: f32| Some(Box3 { m: Mat4::from_scale_rotation_translation(Vec3::splat(0.5 / w), glam::Quat::IDENTITY, Vec3::splat(0.5)), per: 0.5 / w, deep: 0.5 / w, least: 0.0, dir: Vec3::Y, reach: w });
        let v = View { shadows: [b(20.0), b(90.0), b(380.0)], ..view() };
        let mut best = f32::MAX;
        for _ in 0..200 { let t = std::time::Instant::now(); d.gather(&scene, &v, &l, &DrawList::default()); best = best.min(t.elapsed().as_secs_f32() * 1e3); }
        println!("20k copies, all three shadow maps: {best:.3} ms, {} sent", d.stream.len());
    }
}
