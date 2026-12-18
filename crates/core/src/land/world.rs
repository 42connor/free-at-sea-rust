//! Every sea's ground as one: the open floor between them, and the one lattice (a metre apart) that the near mesh, the
//! feet and the rays all read, kept in small tiles as they are first asked for.
use super::{field::*, hash::*, plan::*};
use crate::{ids::SeaId, seas::Atlas};
use glam::{Vec2, vec2};
use std::sync::{Mutex, MutexGuard, OnceLock, atomic::{AtomicU32, Ordering::{Acquire, Relaxed, Release}}};

const BLOCK: i32 = 256;
const TILE: i32 = 8;
const ROW: i32 = BLOCK / TILE;
const N: usize = TILE as usize + 1;
/// A patch of the lattice. Each corner is worked out when it is first asked for, so no one question costs more than its
/// own few corners. Height, top and underside as bits; a height that is not a number is not worked out yet.
pub struct Tile { n: [[AtomicU32; 3]; N * N] }
/// Something solid that stands: its foot, radius, height, and which of its chunk's growth it is.
pub type Post = (glam::Vec3, f32, f32, u32);
struct Block { tiles: Vec<OnceLock<Box<Tile>>>, posts: Vec<OnceLock<Vec<Post>>> }
pub struct World { seed: u64, mids: Vec<(SeaId, Vec2)>, dials: Vec<Dial>, seas: Vec<OnceLock<Box<Sea>>>, x0: i32, z0: i32, nx: i32, nz: i32, close: Vec<[u8; 4]>, blocks: Vec<OnceLock<Box<Block>>>, slow: Vec<OnceLock<Vec<OnceLock<Box<Slow>>>>>, ahead: Mutex<super::grow::Ahead>, pub sites: OnceLock<Vec<super::Site>> }
/// The broad floor at points four metres apart over 64 m: its height and its roll, as `Tile` keeps them.
type Slow = [[AtomicU32; 2]; 256];
/// One corner of the lattice: the ground's height, and the top and underside of what floats over it.
#[derive(Clone, Copy, Debug)]
pub struct Node { pub h: f32, pub top: f32, pub under: f32 }
/// The ground under and over one point of the map.
#[derive(Clone, Copy, Debug)]
pub struct Column { pub h: f32, pub top: f32, pub under: f32, /// The rise of each along x and z.
    pub gh: Vec2, pub gt: Vec2, pub gu: Vec2 }
impl Column { #[inline] pub fn slab(&self) -> bool { self.top - self.under > 0.02 } #[inline] pub fn high(&self) -> f32 { if self.slab() { self.h.max(self.top) } else { self.h } }
    /// Inside the ground as it was made, hollows not counted.
    #[inline] pub fn within(&self, y: f32) -> bool { y < self.h || (self.slab() && y < self.top && y > self.under) } }
/// A value over a square of the lattice, flat over each of its two triangles (cut from +x to +z), with its rise.
#[inline(always)] pub fn over(a: f32, b: f32, c: f32, d: f32, fx: f32, fz: f32) -> (f32, Vec2) { if fx + fz <= 1.0 { (a + (b - a) * fx + (c - a) * fz, vec2(b - a, c - a)) } else { (d + (c - d) * (1.0 - fx) + (b - d) * (1.0 - fz), vec2(d - c, d - b)) } }
pub struct Quad { pub n: [Node; 4] }

impl World {
    pub fn new(atlas: &Atlas) -> Self {
        let mids: Vec<(SeaId, Vec2)> = atlas.seas.iter().take(250).copied().collect();
        let fold = |f: fn(f32, f32) -> f32, g: fn(&Vec2) -> f32, s: f32| mids.iter().fold(None, |a: Option<f32>, m| Some(a.map_or(g(&m.1), |a| f(a, g(&m.1))))).unwrap_or(0.0) + s;
        let reach = 2300.0; let b = BLOCK as f32;
        let (x0, x1) = ((fold(f32::min, |v| v.x, -reach) / b).floor() as i32, (fold(f32::max, |v| v.x, reach) / b).ceil() as i32);
        let (z0, z1) = ((fold(f32::min, |v| v.y, -reach) / b).floor() as i32, (fold(f32::max, |v| v.y, reach) / b).ceil() as i32);
        let (nx, nz) = ((x1 - x0).clamp(1, 600), (z1 - z0).clamp(1, 600));
        let mut close = Vec::with_capacity((nx * nz) as usize);
        for j in 0..nz { for i in 0..nx { let p = vec2((x0 + i) as f32 + 0.5, (z0 + j) as f32 + 0.5) * b; close.push(nearest(&mids, p)); } }
        let dials = mids.iter().map(|m| dial(m.0)).collect();
        Self { seed: atlas.seed, seas: mids.iter().map(|_| OnceLock::new()).collect(), mids, dials, x0, z0, nx, nz, close, blocks: (0..nx * nz).map(|_| OnceLock::new()).collect(), slow: (0..nx * nz).map(|_| OnceLock::new()).collect(), ahead: Mutex::default(), sites: OnceLock::new() }
    }
    /// Plans every sea now, so that nobody waits for one on reaching it.
    pub fn plan(self) -> Self { for i in 0..self.mids.len() { self.sea(i); } self }
    /// Open water with nothing standing in it for `m` metres about a point: the ground there is nowhere over -4.
    pub fn bare(&self, x: f32, z: f32, m: f32) -> bool {
        [(-m, -m), (m, -m), (-m, m), (m, m)].iter().all(|&(a, b)| self.which(x + a, z + b).is_none_or(|(i, l)| { let s = self.sea(i); let c = s.cell(l.x, l.y); s.id != SeaId::Drowned && c.isles.is_empty() && c.towers.is_empty() }))
    }
    pub fn sea(&self, i: usize) -> &Sea { self.seas[i].get_or_init(|| Box::new(sea(self.mids[i].0, self.mids[i].1, self.seed, i))) }
    pub fn count(&self) -> usize { self.mids.len() }
    #[inline] fn block(&self, x: f32, z: f32) -> Option<usize> { let (i, j) = (fl(x * (1.0 / BLOCK as f32)) - self.x0, fl(z * (1.0 / BLOCK as f32)) - self.z0); (i >= 0 && j >= 0 && i < self.nx && j < self.nz).then(|| (j * self.nx + i) as usize) }
    /// The sea a point is in: its number, and the point in its own metres.
    #[inline] pub fn which(&self, x: f32, z: f32) -> Option<(usize, Vec2)> {
        let p = vec2(x, z); let list = match self.block(x, z) { Some(b) => self.close[b], None => nearest(&self.mids, p) };
        let mut best = (f32::INFINITY, 255usize); for i in list { if i == 255 { break; } let d = self.mids[i as usize].1.distance_squared(p); if d < best.0 { best = (d, i as usize); } }
        (best.1 < 255).then(|| (best.1, p - self.mids[best.1].1))
    }
    /// The open floor at a point: its broad shape straight between points four metres apart, which are kept, and the small swells on it.
    fn floor(&self, x: f32, z: f32) -> (f32, usize, Vec2) {
        let Some((own, l)) = self.which(x, z) else { return (-60.0, 255, vec2(x, z)) };
        let (u, v) = (x * 0.25, z * 0.25); let (i, j) = (fl(u), fl(v)); let (fx, fz) = (u - i as f32, v - j as f32); let at = |a: i32, b: i32| self.broad(i + a, j + b);
        let (h, roll) = if fx == 0.0 && fz == 0.0 { at(0, 0) } else { let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1)); let f = |a: f32, b: f32, c: f32, d: f32| mix(mix(a, b, fx), mix(c, d, fx), fz); (f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)) };
        let s = self.seed as u32 & 0xfffff; let h = h + vn(x * 0.021, z * 0.021, s + 12) * (roll * 0.12).min(2.4) + vn(x * 0.073, z * 0.073, s + 14) * 0.45;
        (h.min(-4.0), own, l)
    }
    fn broad(&self, i: i32, j: i32) -> (f32, f32) {
        let (bi, bj) = (i.div_euclid(64) - self.x0, j.div_euclid(64) - self.z0); let fresh = || { let f = self.depth(i as f32 * 4.0, j as f32 * 4.0); (f.0, f.1) }; if bi < 0 || bj < 0 || bi >= self.nx || bj >= self.nz { return fresh(); }
        let b = self.slow[(bj * self.nx + bi) as usize].get_or_init(|| (0..16).map(|_| OnceLock::new()).collect()); let (a, c) = (i.rem_euclid(64), j.rem_euclid(64));
        let t = b[(c / 16 * 4 + a / 16) as usize].get_or_init(|| Box::new(std::array::from_fn(|_| [AtomicU32::new(f32::NAN.to_bits()), AtomicU32::new(0)]))); let n = &t[(c % 16 * 16 + a % 16) as usize];
        let h = f32::from_bits(n[0].load(Acquire)); if !h.is_nan() { return (h, f32::from_bits(n[1].load(Relaxed))); }
        let v = fresh(); n[1].store(v.1.to_bits(), Relaxed); n[0].store(v.0.to_bits(), Release); v
    }
    /// The broad shape itself, the depths of neighbouring seas run together across their border, and how much it rolls.
    fn depth(&self, x: f32, z: f32) -> (f32, f32) {
        let p = vec2(x, z); let list = match self.block(x, z) { Some(b) => self.close[b], None => nearest(&self.mids, p) };
        let mut d = [f32::INFINITY; 4]; let (mut near, mut own) = (f32::INFINITY, 255usize);
        for (k, i) in list.iter().enumerate() { if *i == 255 { break; } d[k] = self.mids[*i as usize].1.distance(p); if d[k] < near { near = d[k]; own = *i as usize; } }
        if own == 255 { return (-60.0, 0.0); }
        let (mut sum, mut deep, mut roll) = (0.0, 0.0, 0.0);
        for (k, i) in list.iter().enumerate() { if *i == 255 { break; } let w = 1.0 - (d[k] - near) * (1.0 / crate::seas::BORDER); if w > 0.0 { let w = w * w; let s = &self.dials[*i as usize]; sum += w; deep += w * s.depth; roll += w * s.depth * s.roll; } }
        deep /= sum; roll /= sum; let s = self.seed as u32 & 0xfffff;
        let mut h = -deep + fbm(x * 0.0024, z * 0.0024, s + 11, 3) * roll * 1.6;
        let run = crease(x * 0.0031 + 13.1, z * 0.0031 - 7.7, s + 13); h -= smooth(0.88, 0.99, run) * deep * 0.14;
        // Trenches, far from any land.
        if near > 1000.0 && deep > 40.0 { let t = vn(x * 0.0007 + vn(z * 0.0017, x * 0.0017, s + 17) * 0.35, z * 0.0007, s + 19).abs(); h -= (1.0 - smooth(0.0, 0.06, t)) * deep * 0.7 * smooth(1000.0, 1300.0, near); }
        (h, roll)
    }
    /// All about the ground at a point, worked out afresh.
    pub fn probe(&self, x: f32, z: f32) -> (Probe, usize) {
        let (f, own, l) = self.floor(x, z);
        if own == 255 { return (Probe { h: f, e: -1e3, isle: -1, cliff: 0.0, reef: 0.0, still: 0.0, beach: 0.0, stuff: Stuff::Plain, much: 0.0, slab: false, top: PINCH, under: PINCH }, 0); }
        (self.sea(own).probe(l.x, l.y, f), own)
    }
    fn raw(&self, i: i32, j: i32) -> Node { let p = self.probe(i as f32, j as f32).0; Node { h: p.h, top: p.top, under: p.under } }
    fn block_at(&self, i: i32, j: i32) -> Option<&Block> {
        let (bi, bj) = (i.div_euclid(BLOCK) - self.x0, j.div_euclid(BLOCK) - self.z0); if bi < 0 || bj < 0 || bi >= self.nx || bj >= self.nz { return None; }
        Some(self.blocks[(bj * self.nx + bi) as usize].get_or_init(|| Box::new(Block { tiles: (0..ROW * ROW).map(|_| OnceLock::new()).collect(), posts: (0..16).map(|_| OnceLock::new()).collect() })))
    }
    /// The four corners of a square of the lattice: 00, +x, +z, both.
    #[inline] pub fn quad(&self, i: i32, j: i32) -> Quad {
        let Some(b) = self.block_at(i, j) else { return Quad { n: [self.raw(i, j), self.raw(i + 1, j), self.raw(i, j + 1), self.raw(i + 1, j + 1)] } };
        let (ti, tj) = (i.rem_euclid(BLOCK) / TILE, j.rem_euclid(BLOCK) / TILE); let (a, c) = (i.rem_euclid(TILE) as usize, j.rem_euclid(TILE) as usize);
        let t = b.tiles[(tj * ROW + ti) as usize].get_or_init(|| Box::new(Tile { n: std::array::from_fn(|_| [AtomicU32::new(f32::NAN.to_bits()), AtomicU32::new(0), AtomicU32::new(0)]) }));
        let f = |a2: usize, c2: usize| {
            let n = &t.n[(c + c2) * N + a + a2]; let h = f32::from_bits(n[0].load(Acquire));
            if !h.is_nan() { return Node { h, top: f32::from_bits(n[1].load(Relaxed)), under: f32::from_bits(n[2].load(Relaxed)) }; }
            let v = self.raw(i + a2 as i32, j + c2 as i32); n[1].store(v.top.to_bits(), Relaxed); n[2].store(v.under.to_bits(), Relaxed); n[0].store(v.h.to_bits(), Release); v
        };
        Quad { n: [f(0, 0), f(1, 0), f(0, 1), f(1, 1)] }
    }
    /// The height alone, from the lattice.
    #[inline] pub fn high(&self, x: f32, z: f32) -> f32 { self.column(x, z).high() }
    #[inline] pub fn column(&self, x: f32, z: f32) -> Column {
        let (i, j) = (fl(x), fl(z)); let q = self.quad(i, j).n; let (fx, fz) = (x - i as f32, z - j as f32);
        let (h, gh) = over(q[0].h, q[1].h, q[2].h, q[3].h, fx, fz); let (top, gt) = over(q[0].top, q[1].top, q[2].top, q[3].top, fx, fz); let (under, gu) = over(q[0].under, q[1].under, q[2].under, q[3].under, fx, fz);
        Column { h, top, under, gh, gt, gu }
    }
    /// The same without keeping it: for looking over ground nobody is on yet.
    pub fn fresh(&self, x: f32, z: f32) -> Column {
        let (i, j) = (fl(x), fl(z)); let (fx, fz) = (x - i as f32, z - j as f32); let (b, c) = (self.raw(i + 1, j), self.raw(i, j + 1));
        // Only the corners of the triangle it is over.
        let q = if fx + fz <= 1.0 { [self.raw(i, j), b, c, b] } else { [b, b, c, self.raw(i + 1, j + 1)] };
        let f = |v: [f32; 4]| over(v[0], v[1], v[2], v[3], fx, fz); let ((h, gh), (top, gt), (under, gu)) = (f(q.map(|n| n.h)), f(q.map(|n| n.top)), f(q.map(|n| n.under))); Column { h, top, under, gh, gt, gu }
    }
    /// Whether what stands on a chunk is known already (or never will be, off the map).
    /// What is laid ahead of being asked for.
    pub fn ahead(&self) -> MutexGuard<'_, super::grow::Ahead> { self.ahead.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn known(&self, cx: i32, cz: i32) -> bool { self.block_at(cx * 64, cz * 64).is_none_or(|b| b.posts[(cz.rem_euclid(4) * 4 + cx.rem_euclid(4)) as usize].get().is_some()) }
    /// What stands on a chunk (64 m), worked out once.
    pub fn posts(&self, cx: i32, cz: i32, make: impl FnOnce() -> Vec<Post>) -> Option<&[Post]> { let b = self.block_at(cx * 64, cz * 64)?; Some(b.posts[(cz.rem_euclid(4) * 4 + cx.rem_euclid(4)) as usize].get_or_init(make)) }
}
fn nearest(mids: &[(SeaId, Vec2)], p: Vec2) -> [u8; 4] {
    let mut best = [(f32::INFINITY, 255u8); 4];
    for (i, m) in mids.iter().enumerate() { let mut e = (m.1.distance_squared(p), i as u8); for b in best.iter_mut() { if e.0 < b.0 { std::mem::swap(b, &mut e); } } }
    best.map(|b| b.1)
}
