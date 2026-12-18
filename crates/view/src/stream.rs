//! The ground about the eye as a quadtree of chunks: fine near, coarse far. What is shown always covers the ground whole:
//! a chunk goes only in the same frame its four children come, and the children only when it is back.
use fas_core::land::{CHUNK, LODS, Land};
use fas_draw::{ChunkKey, ChunkMesh, Upload};
use glam::{Vec3, vec3};
use std::collections::{HashMap, HashSet};

/// A chunk is cut in four when the eye is nearer than this many of its own sides.
const NEAR: f32 = 1.5;
/// And made one again only past this much more, so the edge does not flicker back and forth.
const SLACK: f32 = 1.2;
/// How far off the coarsest chunks reach, metres.
pub const FAR: f32 = 3600.0;
/// What the loading screen waits on, metres.
const CLOSE: f32 = 260.0;

pub fn side(lod: u8) -> f32 { CHUNK * (1u32 << lod.min(20)) as f32 }
pub fn kids(k: ChunkKey) -> [ChunkKey; 4] {
    let (l, x, z) = (k.lod.saturating_sub(1), k.x * 2, k.z * 2);
    [(x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1)].map(|(x, z)| ChunkKey { lod: l, x, z })
}

#[derive(Default)]
pub struct Ground {
    /// Drawn now; cut into its children; come but waiting for its sisters; asked for, with the land's rev then.
    shown: HashSet<ChunkKey>,
    split: HashSet<ChunkKey>,
    ready: HashMap<ChunkKey, ChunkMesh>,
    asked: HashMap<ChunkKey, u32>,
    /// The land's rev at the last dig that changed it; and drawn from before that dig.
    touched: HashMap<ChunkKey, u32>,
    stale: HashSet<ChunkKey>,
    needed: HashSet<ChunkKey>,
    roots: Vec<ChunkKey>,
    /// Farthest first, so the next is popped off the end.
    queue: Vec<(f32, ChunkKey)>,
    digs: usize,
    eye: Vec3,
    fwd: Vec3,
    reach: f32,
    dirty: bool,
    begun: bool,
    near: (u32, u32),
}

impl Ground {
    pub fn shown(&self) -> impl Iterator<Item = &ChunkKey> { self.shown.iter() }
    /// How far the eye is from a chunk's box. High up, all of it is far.
    fn far(&self, k: ChunkKey) -> f32 {
        let s = side(k.lod);
        let d = |e: f32, c: i32| { let a = c as f32 * s; (a - e).max(e - a - s).max(0.0) };
        vec3(d(self.eye.x, k.x), (self.eye.y - 60.0).max(0.0), d(self.eye.z, k.z)).length()
    }
    fn wants_cut(&self, k: ChunkKey) -> bool { k.lod > 0 && self.far(k) < side(k.lod) * NEAR * self.reach * if self.split.contains(&k) { SLACK } else { 1.0 } }
    fn ask(&mut self, k: ChunkKey, weight: f32) {
        self.needed.insert(k);
        if self.asked.contains_key(&k) || self.ready.contains_key(&k) { return; }
        let s = side(k.lod);
        let to = vec3((k.x as f32 + 0.5) * s, 0.0, (k.z as f32 + 0.5) * s) - self.eye.with_y(0.0);
        self.queue.push(((self.far(k) + 8.0) * (1.35 - 0.35 * to.normalize_or_zero().dot(self.fwd)) * weight, k));
    }
    /// Asks early for what will be wanted once this one is in.
    fn foresee(&mut self, k: ChunkKey, weight: f32) { if self.wants_cut(k) { for c in kids(k) { self.ask(c, weight); self.foresee(c, weight * 1.3); } } }
    fn show(&mut self, k: ChunkKey, up: &mut Vec<Upload>) {
        if let Some(m) = self.ready.remove(&k) { if !m.mesh.is_empty() { up.push(Upload::Chunk(k, m)); } self.shown.insert(k); }
    }
    fn clear(&mut self, k: ChunkKey, up: &mut Vec<Upload>) {
        if self.shown.remove(&k) { self.stale.remove(&k); up.push(Upload::DropChunk(k)); }
        else if self.split.remove(&k) { for c in kids(k) { self.clear(c, up); } }
    }
    fn visit(&mut self, k: ChunkKey, up: &mut Vec<Upload>) {
        let cut = self.wants_cut(k);
        if self.split.contains(&k) {
            if cut { for c in kids(k) { self.visit(c, up); } return; }
            if self.ready.contains_key(&k) { for c in kids(k) { self.clear(c, up); } self.split.remove(&k); self.show(k, up); } else { self.ask(k, 1.5); }
            return;
        }
        let close = self.far(k) < CLOSE;
        if !self.shown.contains(&k) {
            if !self.ready.contains_key(&k) { if close { self.near.1 += 1; } self.ask(k, 0.01); self.foresee(k, 1.0); return; }
            self.show(k, up);
        }
        if !cut { if close { self.near.0 += 1; self.near.1 += 1; } return; }
        let four = kids(k);
        if four.iter().all(|c| self.ready.contains_key(c)) {
            for c in four { self.show(c, up); }
            self.clear(k, up);
            self.split.insert(k);
            for c in four { self.visit(c, up); }
        } else {
            if close { self.near.1 += 4; }
            for c in four { self.ask(c, 1.0); self.foresee(c, 1.3); }
        }
    }
    /// Looks again at what should be shown, if anything that matters to it changed.
    pub fn update(&mut self, land: &Land, eye: Vec3, fwd: Vec3, reach: f32, up: &mut Vec<Upload>) {
        if !eye.is_finite() { return; }
        if land.digs.len() < self.digs { self.forget(up); }
        if !self.begun { self.begun = true; self.digs = land.digs.len(); self.dirty = true; }
        for d in land.digs.get(self.digs..).unwrap_or(&[]) {
            for (lod, x, z) in land.touched(d) {
                let k = ChunkKey { lod, x, z };
                self.ready.remove(&k);
                let (shown, asked) = (self.shown.contains(&k), self.asked.contains_key(&k));
                if shown { self.stale.insert(k); }
                if shown || asked { self.touched.insert(k, land.rev); }
            }
            self.dirty = true;
        }
        self.digs = land.digs.len();
        let fwd = fwd.with_y(0.0).normalize_or_zero();
        if !self.dirty && eye.distance_squared(self.eye) < 16.0 && fwd.dot(self.fwd) > 0.85 && reach == self.reach { return; }
        (self.eye, self.fwd, self.reach, self.dirty, self.near) = (eye, fwd, reach.clamp(0.3, 2.5), false, (0, 0));
        self.queue.clear();
        self.needed.clear();
        let top = LODS - 1;
        let s = side(top);
        let cell = |v: f32| (v / s).floor() as i32;
        let mut roots = std::mem::take(&mut self.roots);
        roots.retain(|&k| { let keep = self.far_flat(k) < FAR * 1.15; if !keep { self.clear(k, up); } keep });
        for x in cell(eye.x - FAR)..=cell(eye.x + FAR) { for z in cell(eye.z - FAR)..=cell(eye.z + FAR) {
            let k = ChunkKey { lod: top, x, z };
            if self.far_flat(k) < FAR && !roots.contains(&k) { roots.push(k); }
        } }
        for &k in &roots { self.visit(k, up); }
        self.roots = roots;
        let old: Vec<ChunkKey> = self.stale.iter().copied().filter(|k| !self.asked.contains_key(k)).collect();
        for k in old { let f = self.far(k); self.needed.insert(k); self.queue.push((f * 0.1, k)); }
        let needed = &self.needed;
        self.ready.retain(|k, _| needed.contains(k));
        self.queue.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    }
    fn far_flat(&self, k: ChunkKey) -> f32 {
        let s = side(k.lod);
        let d = |e: f32, c: i32| { let a = c as f32 * s; (a - e).max(e - a - s).max(0.0) };
        d(self.eye.x, k.x).hypot(d(self.eye.z, k.z))
    }
    pub fn next(&mut self, rev: u32) -> Option<ChunkKey> { let k = self.queue.pop()?.1; self.asked.insert(k, rev); Some(k) }
    pub fn come(&mut self, k: ChunkKey, rev: u32, m: ChunkMesh, up: &mut Vec<Upload>) {
        // Not asked for since the world was changed under it: let it go.
        if self.asked.remove(&k).is_none() { return; }
        self.dirty = true;
        let late = self.touched.get(&k).is_some_and(|&r| r > rev);
        if late { self.stale.insert(k); } else { self.stale.remove(&k); self.touched.remove(&k); }
        if self.shown.contains(&k) { up.push(if m.mesh.is_empty() { Upload::DropChunk(k) } else { Upload::Chunk(k, m) }); }
        else if !self.needed.contains(&k) || late { self.stale.remove(&k); self.touched.remove(&k); }
        else { self.ready.insert(k, m); }
    }
    pub fn part_in(&self) -> f32 { if !self.begun || self.near.1 == 0 { 0.0 } else { self.near.0 as f32 / self.near.1 as f32 } }
    /// Nothing more to come for where the eye is.
    pub fn settled(&self) -> bool { self.begun && !self.dirty && self.queue.is_empty() && self.asked.is_empty() }
    /// Lets everything go, to be asked for again.
    pub fn forget(&mut self, up: &mut Vec<Upload>) { for k in self.shown.drain() { up.push(Upload::DropChunk(k)); } *self = Self::default(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fas_core::seas::Atlas;
    use fas_draw::{Mat, MeshData, Vertex};
    use std::sync::Arc;
    fn land() -> Land { Land::new(Arc::new(Atlas::new(1, fas_core::ids::SeaId::Isles)), vec![]) }
    fn mesh() -> ChunkMesh { let v = Vertex::new(Vec3::ZERO, Vec3::Y, Vec3::ONE, Mat::Matte); ChunkMesh { origin: Vec3::ZERO, mesh: MeshData { verts: vec![v; 3], indices: vec![0, 1, 2] } } }
    /// What the renderer holds.
    #[derive(Default)]
    struct Held(HashSet<ChunkKey>);
    impl Held {
        fn take(&mut self, up: &mut Vec<Upload>) { for u in up.drain(..) { match u { Upload::Chunk(k, _) => { self.0.insert(k); } Upload::DropChunk(k) => { self.0.remove(&k); } _ => {} } } }
        /// How many held chunks lie over a point: one, always.
        fn over(&self, x: f32, z: f32) -> usize { (0..LODS).filter(|&l| self.0.contains(&ChunkKey { lod: l, x: (x / side(l)).floor() as i32, z: (z / side(l)).floor() as i32 })).count() }
    }
    fn run(g: &mut Ground, l: &Land, h: &mut Held, up: &mut Vec<Upload>, eye: Vec3, rounds: usize) { for _ in 0..rounds { g.update(l, eye, Vec3::X, 1.0, up); h.take(up); let w: Vec<_> = (0..4).filter_map(|_| g.next(l.rev)).collect(); for k in w { g.come(k, l.rev, mesh(), up); } h.take(up); } }
    #[test]
    fn never_a_hole_and_never_two() {
        let (l, mut g, mut h, mut up) = (land(), Ground::default(), Held::default(), vec![]);
        run(&mut g, &l, &mut h, &mut up, vec3(10.0, 2.0, 10.0), 600);
        assert!(g.settled());
        assert_eq!(g.part_in(), 1.0);
        for n in 0..900 {
            let eye = vec3(10.0 + n as f32 * 7.0, 2.0, 10.0 + (n as f32 * 0.05).sin() * 300.0);
            run(&mut g, &l, &mut h, &mut up, eye, 1);
            for a in 0..40 { let (s, c) = (a as f32 * 0.7).sin_cos(); let r = a as f32 * 40.0; assert_eq!(h.over(eye.x + c * r + 0.3, eye.z + s * r + 0.3), 1, "step {n}, {r} m off"); }
        }
        run(&mut g, &l, &mut h, &mut up, vec3(6300.0, 2.0, 0.0), 800);
        assert!(g.settled() && h.0.contains(&ChunkKey { lod: 0, x: 98, z: 0 }));
        assert!(h.0.len() < 260, "{} held", h.0.len());
    }
    #[test]
    fn each_is_asked_for_once() {
        let (l, mut g, mut up) = (land(), Ground::default(), vec![]);
        let mut seen = HashSet::new();
        for n in 0..50 { g.update(&l, vec3(n as f32 * 5.0, 0.0, 0.0), Vec3::X, 1.0, &mut up); for _ in 0..8 { if let Some(k) = g.next(0) { assert!(seen.insert(k), "{k:?} twice"); } } }
    }
    #[test]
    fn a_small_wander_does_not_thrash() {
        let (l, mut g, mut h, mut up) = (land(), Ground::default(), Held::default(), vec![]);
        run(&mut g, &l, &mut h, &mut up, vec3(0.0, 2.0, 0.0), 600);
        run(&mut g, &l, &mut h, &mut up, vec3(8.0, 2.0, 0.0), 200);
        for n in 0..40 { g.update(&l, vec3(if n % 2 == 0 { 0.0 } else { 8.0 }, 2.0, 0.0), Vec3::X, 1.0, &mut up); assert!(up.is_empty() && g.next(0).is_none()); }
    }
}
