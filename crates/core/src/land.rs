//! The ground: islands, seabed, cliffs, stacks, arches, caves and whatever has been dug, as one solid asked of in one way.
//! Pure from the seed plus the list of digs, so a worker can build the same ground.
//!
//! How it is made (land/): `plan` draws each sea's islands, towers and landmarks; `field` is the height at a point by rule;
//! `caves` is what is hollow; `world` lays all seas on one lattice a metre apart, which the near mesh, the feet and the rays
//! all read; `mesh` draws it, as a height field with true holes cut only where something is hollow; `paint` colours it;
//! `grow` puts out what stands, grows and lies about; `sites` finds where to begin. Ground that floats (floes, pumice)
//! is a second layer over the floor. Everything hollow or dug is taken out of both.
use crate::{ids::*, items::Item, seas::Atlas};
use glam::{Vec2, Vec3, vec3};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
mod caves;
mod field;
mod grow;
mod hash;
mod mesh;
mod paint;
mod plan;
mod sites;
#[cfg(test)]
mod tests;
mod world;
use hash::{Map, fl, vn, vn3};
use world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ground { Sand, Soil, Grass, Mud, Clay, Stone, OreRock, Bedrock, Ice, Snow, Lava, Coral, Marble }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dig { pub at: [f32; 3], pub r: f32 }
#[derive(Clone, Copy, Debug)]
pub struct Placed { pub kind: Scatter, pub pos: Vec3, pub yaw: f32, pub scale: f32, /// Multiplies the model's colour.
    pub tint: Vec3, /// A circle in the way of a body (metres; 0 none) and how high it stands.
    pub solid: f32, pub tall: f32 }
#[derive(Clone, Copy, Debug)]
pub struct Find { pub id: u64, pub kind: FindKind, pub pos: Vec3, pub yaw: f32, /// Afloat: rides the water.
    pub afloat: bool }
/// One vertex of ground: position about the chunk's origin, normal, linear colour, and sheen (0 dull, 1 wet or icy).
#[derive(Clone, Copy, Debug)]
pub struct GroundVertex { pub pos: Vec3, pub normal: Vec3, pub color: Vec3, pub sheen: f32, pub ao: f32 }
#[derive(Clone, Debug, Default)]
pub struct GroundMesh { pub origin: Vec3, pub verts: Vec<GroundVertex>, pub indices: Vec<u32> }
/// Chunks: lod 0 is CHUNK metres a side, each lod doubles it. x, z count chunks of that lod.
pub const CHUNK: f32 = 64.0;
pub const LODS: u8 = 6;
/// The layers under loose ground, metres down: clay, stone, ore rock. Bedrock lies about fifty down (dig.ts LAYERS).
const CLAY: f32 = 1.8;
const STONE: f32 = 8.4;
const ORE: f32 = 24.0;
/// The digs by the squares they reach, for asking near a point.
const DIG_CELL: f32 = 8.0;
#[derive(Clone, Default)]
struct Index { cells: Map<(i32, i32), Vec<u32>>, n: usize }
#[derive(Clone)]
pub struct Land { pub atlas: Arc<Atlas>, pub digs: Vec<Dig>, /// Goes up with every dig: what is meshed from an older one is stale.
    pub rev: u32, world: Arc<World>, index: Arc<Index> }
#[derive(Clone, Debug)]
pub struct Site { pub pos: Vec3, pub name: String, pub about: String }

/// What could be hollow under one point of the map, found once for a whole look up or down.
struct Near<'a> { sea: Option<(&'a plan::Sea, Vec2)>, list: [u16; 12], n: usize, dug: bool }
fn sane(p: Vec3) -> bool { p.x.abs() + p.z.abs() < 4e5 && p.y.abs() < 1e7 }
/// The ground's own normal where it rises by `g` along x and z.
fn up(g: Vec2) -> Vec3 { vec3(-g.x, 1.0, -g.y).normalize() }

impl Land {
    pub fn new(atlas: Arc<Atlas>, mut digs: Vec<Dig>) -> Self {
        digs.retain(sound);
        let mut l = Self { world: Arc::new(World::new(&atlas).plan()), atlas, digs: vec![], rev: 0, index: Arc::new(Index::default()) };
        for d in digs { l.take(d); }
        l
    }
    /// Adds a dig made elsewhere (a worker keeping up with the game): the ground as it would be had it been dug here.
    pub fn take(&mut self, d: Dig) {
        if !sound(&d) { return; }
        if self.index.n == self.digs.len() {
            let ix = Arc::make_mut(&mut self.index); let m = d.r + 2.0; let g = |v: f32| fl(v / DIG_CELL);
            for j in g(d.at[2] - m)..=g(d.at[2] + m) { for i in g(d.at[0] - m)..=g(d.at[0] + m) { ix.cells.entry((i, j)).or_default().push(self.digs.len() as u32); } }
            ix.n += 1;
        }
        self.digs.push(d); self.rev += 1;
    }
    /// The digs that could reach a point. (Those pushed past `take` are gone through one by one.)
    #[inline] fn digs_by(&self, x: f32, z: f32) -> impl Iterator<Item = &Dig> {
        let n = if self.index.n <= self.digs.len() { self.index.n } else { 0 };
        let list: &[u32] = if n == 0 { &[] } else { self.index.cells.get(&(fl(x / DIG_CELL), fl(z / DIG_CELL))).map_or(&[], |v| v.as_slice()) };
        list.iter().filter_map(|&i| self.digs.get(i as usize)).chain(self.digs[n..].iter())
    }
    /// Whether anything could be hollow under a point.
    #[inline] fn holed(&self, x: f32, z: f32) -> bool {
        if !self.digs.is_empty() && self.digs_by(x, z).next().is_some() { return true; }
        self.world.which(x, z).is_some_and(|(i, l)| { let s = self.world.sea(i); s.cell(l.x, l.y).carves.iter().any(|&k| { let (a, b) = &s.boxes[k as usize]; l.x > a.x && l.x < b.x && l.y > a.z && l.y < b.z }) })
    }
    #[inline] fn near(&self, x: f32, z: f32) -> Near<'_> {
        let mut out = Near { sea: None, list: [0; 12], n: 0, dug: !self.digs.is_empty() && self.digs_by(x, z).next().is_some() };
        if let Some((i, l)) = self.world.which(x, z) { let s = self.world.sea(i); for &k in &s.cell(l.x, l.y).carves { let (a, b) = &s.boxes[k as usize]; if l.x > a.x && l.x < b.x && l.y > a.z && l.y < b.z { if out.n < 12 { out.list[out.n] = k; } out.n += 1; out.sea = Some((s, l)); } } }
        out
    }
    /// Whether the ground has been taken away at a height over the point `near` was found for.
    #[inline] fn open(&self, near: &Near, p: Vec3) -> bool {
        if near.n > 12 { return self.hollow(p) < 0.0; }
        if let Some((s, l)) = near.sea { let q = vec3(l.x, p.y, l.y); if near.list[..near.n].iter().any(|&k| { let (a, b) = &s.boxes[k as usize]; q.y >= a.y && q.y <= b.y && s.carves[k as usize].open(s, q) }) { return true; } }
        near.dug && self.dug(p) < 0.0
    }
    /// How far from being hollow a point is: under 0 where the ground has been taken away. Never over 2.
    fn hollow(&self, p: Vec3) -> f32 { let c = self.cut(p); if self.digs.is_empty() { c } else { c.min(self.dug(p)) } }
    /// The same for the caves, arches and undercuts the world was made with.
    fn cut(&self, p: Vec3) -> f32 {
        let mut c = 2.0f32;
        if let Some((i, l)) = self.world.which(p.x, p.z) { let s = self.world.sea(i); let q = vec3(l.x, p.y, l.y); for &k in &s.cell(l.x, l.y).carves { let (a, b) = &s.boxes[k as usize]; if q.cmplt(*a).any() || q.cmpgt(*b).any() { continue; } c = c.min(s.carves[k as usize].far(s, q)); } }
        c
    }
    /// The same world with nothing dug.
    fn bare(&self) -> Self { Self { digs: vec![], index: Arc::new(Index::default()), ..self.clone() } }
    /// The same for what has been dug alone.
    fn dug(&self, p: Vec3) -> f32 {
        let mut c = f32::INFINITY; for d in self.digs_by(p.x, p.z) { c = soft(c, p.distance(d.at.into()) - d.r); } let mut c = c.min(2.0);
        // Nothing cuts bedrock.
        if c < 1.0 { let deep = self.world.high(p.x, p.z) - p.y; if deep > 40.0 { c = c.max(deep - bedrock(p.x, p.z)); } }
        c
    }
    fn away(&self, p: Vec3) -> Vec3 { let e = 0.12; let f = |d: Vec3| self.hollow(p + d) - self.hollow(p - d); -vec3(f(Vec3::X * e), f(Vec3::Y * e), f(Vec3::Z * e)).normalize_or(Vec3::NEG_Y) }

    /// The ground's height from above (no caves): land above 0, seabed below. Must be fast: thousands of calls a frame.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        if !(x.abs() + z.abs() < 4e5) { return -60.0; }
        let h = self.world.high(x, z);
        let near = self.near(x, z);
        if (near.n > 0 || near.dug) && self.open(&near, vec3(x, h - 0.004, z)) { self.floor_under(vec3(x, h + 1.0, z), 1e4).unwrap_or(h) } else { h }
    }
    pub fn normal(&self, x: f32, z: f32) -> Vec3 { let e = 0.5; vec3(self.height(x - e, z) - self.height(x + e, z), 2.0 * e, self.height(x, z - e) - self.height(x, z + e)).normalize() }
    /// Whether a point is inside the ground (caves and digs are not).
    pub fn solid(&self, p: Vec3) -> bool { sane(p) && self.world.column(p.x, p.z).within(p.y) && !self.open(&self.near(p.x, p.z), p) }
    /// The first floor at or under `p` (within `down` metres), in a cave or out of it.
    pub fn floor_under(&self, p: Vec3, down: f32) -> Option<f32> {
        if !sane(p) { return None; }
        let col = self.world.column(p.x, p.z); let near = self.near(p.x, p.z); let holed = near.n > 0 || near.dug; let least = p.y - down; let mut y = p.y;
        for _ in 0..400 {
            if y < least { return None; }
            if col.within(y) {
                let c = if holed { self.hollow(p.with_y(y)) } else { 1.0 };
                if c >= 0.0 { return None; }
                let next = y - (-c * 0.8).max(0.06);
                if col.within(next) && !self.open(&near, p.with_y(next)) { let f = self.level(&col, &near, p, y, next); return (f >= least).then_some(f); }
                y = next;
            } else {
                let s = if col.slab() && y >= col.top { col.top.max(col.h) } else { col.h };
                if s < least || y < s { return None; }
                if !holed || !self.open(&near, p.with_y(s - 0.004)) { return Some(s); }
                y = s - 0.005;
            }
        }
        None
    }
    /// The first roof over `p` within `up` metres.
    pub fn roof_over(&self, p: Vec3, up: f32) -> Option<f32> {
        if !sane(p) { return None; }
        let col = self.world.column(p.x, p.z); if p.y >= col.high() { return None; }
        let near = self.near(p.x, p.z); let holed = near.n > 0 || near.dug; let most = p.y + up; let mut y = p.y;
        for _ in 0..400 {
            if y > most { return None; }
            if col.within(y) {
                let c = if holed { self.hollow(p.with_y(y)) } else { 1.0 };
                if c >= 0.0 { return if y > p.y { Some(y) } else { None }; }
                let next = y + (-c * 0.8).max(0.06);
                if col.within(next) && !self.open(&near, p.with_y(next)) { let f = self.level(&col, &near, p, y, next); return (f <= most).then_some(f); }
                y = next;
            } else {
                if !col.slab() || y > col.under { return None; }
                y = col.under + 0.004;
            }
        }
        None
    }
    /// Where the ground begins between an open point and one inside it.
    fn between(&self, mut open: Vec3, mut shut: Vec3) -> Vec3 { for _ in 0..12 { let m = (open + shut) * 0.5; if self.solid(m) { shut = m; } else { open = m; } } open }
    /// The same straight up or down, with what is known of the column.
    fn level(&self, col: &world::Column, near: &Near, p: Vec3, mut open: f32, mut shut: f32) -> f32 { for _ in 0..12 { let m = (open + shut) * 0.5; if col.within(m) && !self.open(near, p.with_y(m)) { shut = m; } else { open = m; } } open }
    /// Pushes a ball out of the ground: how to move it.
    pub fn push(&self, p: Vec3, r: f32) -> Vec3 {
        if !sane(p) || !(r > 0.0) { return Vec3::ZERO; }
        let mut q = p; for _ in 0..3 { let d = self.shove(q, r.min(60.0)); if d.length_squared() < 1e-8 { break; } q += d; }
        q - p
    }
    /// One move out of whatever the ball is deepest in.
    fn shove(&self, p: Vec3, r: f32) -> Vec3 {
        let col = self.world.column(p.x, p.z); let holed = self.holed(p.x, p.z);
        if col.within(p.y) {
            let c = if holed { self.hollow(p) } else { 2.0 };
            // In a passage: off its wall, if there is rock behind it.
            if c < 0.0 { let n = self.away(p); return if -c < r && self.solid(p - n * (0.1 - c)) { n * (r + c) } else { Vec3::ZERO }; }
            let (mut n, mut deep) = (up(col.gh), 0.0); deep += (col.h - p.y) * n.y;
            if p.y >= col.h { let (a, b) = (up(col.gt), -up(col.gu)); let (da, db) = ((col.top - p.y) * a.y, (p.y - col.under) * -b.y); (n, deep) = if da <= db { (a, da) } else { (b, db) }; }
            if c < deep && c < 1.9 { return self.away(p) * (c + r); }
            return n * (deep + r);
        }
        if p.y - r > col.high() + r * 12.0 + 4.0 { return Vec3::ZERO; }
        if r > 2.6 { let n = up(col.gh); let s = (p.y - col.h) * n.y; return if s < r { n * (r - s) } else { Vec3::ZERO }; }
        // The nearest point of the ground's own triangles.
        let (mut best, mut out) = (r * r, Vec3::ZERO);
        for j in fl(p.z - r)..=fl(p.z + r) { for i in fl(p.x - r)..=fl(p.x + r) {
            let q = self.world.quad(i, j).n; let floats = q.iter().any(|n| n.top - n.under > 0.0);
            let mut skin = |v: [f32; 4]| {
                let (lo, hi) = (v[0].min(v[1]).min(v[2]).min(v[3]), v[0].max(v[1]).max(v[2]).max(v[3])); if p.y - r > hi || p.y + r < lo { return; }
                let c = |k: usize| vec3((i + (k as i32 & 1)) as f32, v[k], (j + (k as i32 >> 1)) as f32);
                for t in [[c(0), c(2), c(1)], [c(1), c(2), c(3)]] { let near = closest(p, t); let d = p - near; let l = d.length_squared(); if l < best && l > 1e-10 && !(holed && self.hollow(near - d.normalize() * 0.04) < 0.0) { best = l; let l = l.sqrt(); out = d / l * (r - l); } }
            };
            skin(q.map(|n| n.h)); if floats { skin(q.map(|n| n.top)); skin(q.map(|n| n.under)); }
        } }
        out
    }
    /// The first ground along a ray: how far, and its normal.
    pub fn raycast(&self, from: Vec3, dir: Vec3, far: f32) -> Option<(f32, Vec3)> {
        let dir = dir.normalize_or_zero(); if !sane(from) || dir == Vec3::ZERO || !(far > 0.0) { return None; }
        let far = far.min(6000.0); if self.solid(from) { return Some((0.0, -dir)); }
        let mut t = 0.0f32; let mut inside = self.world.column(from.x, from.z).within(from.y);
        for _ in 0..20_000 {
            if t >= far { return None; }
            let p = from + dir * t; if !sane(p) { return None; }
            if inside {
                let c = self.hollow(p); let step = (-c * 0.8).max(0.05); let q = from + dir * (t + step); t += step;
                if !self.world.column(q.x, q.z).within(q.y) { inside = false; continue; }
                if self.hollow(q) >= 0.0 { let h = self.between(p, q); let t = (h - from).dot(dir); return (t <= far).then(|| (t, self.away(h))); }
                continue;
            }
            let (i, j) = (fl(p.x), fl(p.z));
            // Over open water, with nothing standing about: on to the edge of the square at once.
            if p.y > -3.9 && (t == 0.0 || (i | j) & 15 == 0 || i & 15 == 15 || j & 15 == 15) { let (a, b) = ((i & !15) as f32, (j & !15) as f32); let out = leave(p, dir, a, b, 16.0); if p.y.min(p.y + dir.y * out.min(far)) > -3.9 && self.world.bare(a + 8.0, b + 8.0, 10.0) { t += out + 1e-3; continue; } }
            let (x, z) = (i as f32, j as f32); let out = leave(p, dir, x, z, 1.0).min(far - t + 0.01); let q = self.world.quad(i, j).n; let floats = q.iter().any(|n| n.top - n.under > 0.0);
            // Straight over each triangle, so the ground is crossed where two looks at it disagree.
            let turn = { let (s, d) = (p.x - x + p.z - z - 1.0, dir.x + dir.z); let k = if d.abs() > 1e-9 { -s / d } else { -1.0 }; if k > 0.0 && k < out { k } else { out } };
            let mut hit: Option<(f32, Vec3)> = None;
            for (a, b) in [(0.0, turn), (turn, out)] {
                if b - a < 1e-7 || hit.is_some() { continue; }
                let (m, u, v) = (p + dir * ((a + b) * 0.5), p + dir * a, p + dir * b); let second = m.x - x + m.z - z > 1.0;
                let flat = |c: [f32; 4]| { let g = if second { glam::vec2(c[3] - c[2], c[3] - c[1]) } else { glam::vec2(c[1] - c[0], c[2] - c[0]) }; let o = if second { c[3] - g.x - g.y } else { c[0] }; move |p: Vec3| (o + g.x * (p.x - x) + g.y * (p.z - z), g) };
                let mut cross = |c: [f32; 4], s: f32, thick: Option<[f32; 4]>| { let f = flat(c); let (d0, d1) = (s * (u.y - f(u).0), s * (v.y - f(v).0)); if d0 >= -1e-3 && d1 < 0.0 { let k = a + (b - a) * (d0.max(0.0) / (d0.max(0.0) - d1)); let w = p + dir * k; if thick.is_none_or(|o| (f(w).0 - flat(o)(w).0).abs() > 0.02) && hit.is_none_or(|h| k < h.0) { hit = Some((k, up(f(w).1) * s)); } } };
                cross(q.map(|n| n.h), 1.0, None); if floats { cross(q.map(|n| n.top), 1.0, Some(q.map(|n| n.under))); cross(q.map(|n| n.under), -1.0, Some(q.map(|n| n.top))); }
            }
            match hit {
                Some((k, n)) => { let w = p + dir * k; if self.holed(w.x, w.z) && self.hollow(w - n * 0.01) < 0.0 { t += k + 0.015; let w = from + dir * t; inside = self.world.column(w.x, w.z).within(w.y); if inside && self.hollow(w) >= 0.0 { return Some((t, n)); } } else { return (t + k <= far).then_some((t + k, n)); } }
                None => t += out + 1e-4,
            }
        }
        None
    }
    /// What the ground is of at a point: its cover at the top, the layers under it further in.
    pub fn ground_at(&self, p: Vec3) -> Ground {
        if !sane(p) { return Ground::Bedrock; }
        let (x, z) = (p.x, p.z); let col = self.world.column(x, z); let floats = col.slab() && p.y > col.under - 0.5; let g = if floats { col.gt } else { col.gh };
        let deep = (if floats { col.top } else { col.h }) - p.y; let (pr, i) = self.world.probe(x, z); if self.world.count() == 0 { return Ground::Sand; }
        let sea = self.world.sea(i); let top = paint::cover(sea, &pr, floats, x, z, up(g).y, col.high());
        if floats && top == Ground::Ice { return Ground::Ice; }
        layer(top, deep, sea, p)
    }
    /// How deep under the untouched ground a point is.
    pub fn depth_in(&self, p: Vec3) -> f32 { if !sane(p) { return 0.0; } let c = self.world.column(p.x, p.z); if c.slab() && p.y > c.under { (c.top - p.y).max(0.0) } else { (c.h - p.y).max(0.0) } }
    /// In a cave or a tunnel: ground over the head, open here. (Under an arch is not in a cave.)
    pub fn in_cave(&self, p: Vec3) -> bool {
        if !sane(p) || !self.holed(p.x, p.z) || !self.world.column(p.x, p.z).within(p.y) { return false; }
        let cut = self.dug(p) < 0.0 || self.world.which(p.x, p.z).is_some_and(|(i, l)| { let s = self.world.sea(i); let q = vec3(l.x, p.y, l.y); s.cell(l.x, l.y).carves.iter().any(|&k| { let c = &s.carves[k as usize]; c.cave() && c.far(s, q) < 0.0 }) });
        cut && self.roof_over(p, 60.0).is_some()
    }
    /// Takes a ball out of the ground if the tool can; what came up. `power` 0 shovel, 1 pick, 2 drill, 3 dredge.
    pub fn dig(&mut self, at: Vec3, r: f32, power: u8, rng: &mut crate::math::Rng) -> Result<Vec<(Item, u16)>, &'static str> {
        if !sane(at) || !r.is_finite() { return Err("Nothing to dig there"); }
        let r = r.clamp(0.3, 6.0); let of = self.ground_at(at);
        if of == Ground::Bedrock { return Err("Bedrock. Nothing cuts that"); }
        if matches!(power, 0 | 3) { match of {
            Ground::Stone | Ground::Lava | Ground::Marble => return Err("That is stone. It wants the pick or the drill"),
            Ground::OreRock => return Err("That is deep rock. It wants the pick or the drill"),
            Ground::Ice => return Err("Solid ice. The pick will start it"),
            _ => {}
        } }
        // A pick takes the hardest rock in smaller bites.
        let r = if power == 1 && of == Ground::OreRock { r * 0.75 } else { r };
        let mut solid = 0u32; let mut all = 0u32;
        for k in 0..216 { let q = vec3((k % 6) as f32 - 2.5, (k / 6 % 6) as f32 - 2.5, (k / 36) as f32 - 2.5) / 2.5; if q.length_squared() > 1.0 { continue; } all += 1; solid += self.solid(at + q * r) as u32; }
        if solid == 0 { return Err("Nothing left to dig there"); }
        let m3 = 4.19 * r * r * r * solid as f32 / all.max(1) as f32;
        let d = Dig { at: at.to_array(), r }; self.take(d);
        let mut out: Vec<(Item, u16)> = vec![];
        let mut give = |i: Item, n: f32, rng: &mut crate::math::Rng| { let k = n.floor() as u16 + rng.chance(n.fract()) as u16; if k > 0 { out.push((i, k)); } };
        match of {
            Ground::Sand | Ground::Mud => { give(Item::Shell, m3 * 0.16, rng); give(Item::Pearl, m3 * 0.0035, rng); give(Item::Scrap, m3 * 0.012, rng); }
            Ground::Soil | Ground::Grass => { give(Item::Seed, m3 * 0.06, rng); give(Item::Stone, m3 * 0.08, rng); }
            Ground::Clay => { give(Item::Scrap, m3 * 0.025, rng); give(Item::Stone, m3 * 0.1, rng); }
            Ground::Coral => { give(Item::Shell, m3 * 0.4, rng); give(Item::Pearl, m3 * 0.008, rng); }
            Ground::Stone | Ground::Marble => { give(Item::Stone, m3 * 0.4, rng); give(Item::Ore, m3 * 0.04, rng); }
            Ground::Lava => { give(Item::Stone, m3 * 0.35, rng); give(Item::Ore, m3 * 0.1, rng); }
            Ground::OreRock => { give(Item::Ore, m3 * 0.35, rng); give(Item::Stone, m3 * 0.2, rng); let deep = self.depth_in(at); if deep > 15.0 { give(Item::Gem, m3 * 0.02 * (deep / ORE).min(1.8), rng); } }
            Ground::Ice | Ground::Snow | Ground::Bedrock => {}
        }
        Ok(out)
    }
    /// The ground's mesh for one chunk. Runs in a worker.
    pub fn mesh(&self, lod: u8, x: i32, z: i32) -> GroundMesh { mesh::chunk(self, lod.min(LODS - 1), x, z) }
    /// Chunks whose mesh a dig changed (lod 0..LODS).
    pub fn touched(&self, d: &Dig) -> Vec<(u8, i32, i32)> { if sound(d) { mesh::touched(self, d) } else { vec![] } }
    /// What grows and stands on a chunk of lod 0. The same every time.
    pub fn scatter(&self, x: i32, z: i32) -> Vec<Placed> { if x.abs().max(z.abs()) > 6000 { return vec![]; } grow::scatter(self, x, z) }
    /// What is there to take on a chunk of lod 0: ids are stable, so what is taken can be remembered.
    pub fn finds(&self, x: i32, z: i32) -> Vec<Find> { if x.abs().max(z.abs()) > 6000 { return vec![]; } grow::finds(self, x, z) }
    /// Solid scatter (trunks, boulders, ruins) near a point: (pos, radius, height).
    pub fn posts(&self, p: Vec3, r: f32) -> Vec<(Vec3, f32, f32)> {
        let mut out = vec![]; if !sane(p) { return out; }
        // The widest thing that stands is a ship's hull, some 20 m to its side.
        let r = if r.is_finite() { r.clamp(0.0, 400.0) } else { 0.0 }; let m = r + 20.0; let g = |v: f32| fl(v / CHUNK);
        for cz in g(p.z - m)..=g(p.z + m) { for cx in g(p.x - m)..=g(p.x + m) {
            let near = |q: &&world::Post| { let d = (q.0 - p).with_y(0.0).length_squared(); let l = r + q.1; d < l * l };
            // Nothing but a landmark reaches far out of its own chunk.
            let (x0, z0) = (cx as f32 * CHUNK, cz as f32 * CHUNK); let (dx, dz) = (p.x - p.x.clamp(x0, x0 + CHUNK), p.z - p.z.clamp(z0, z0 + CHUNK)); if dx * dx + dz * dz > (r + 4.0) * (r + 4.0) && !grow::landmark(self, cx, cz) { continue; }
            if let Some(list) = self.world.posts(cx, cz, || grow::standing(self, cx, cz)) { out.extend(list.iter().filter(near).filter(|q| self.digs.is_empty() || self.dug(q.0 - Vec3::Y * 0.1) > 0.0)); }
        } }
        out
    }
    /// Gets `posts` ready about a point, at most one chunk a call and the nearest first, so that a later call finds it done.
    /// Says whether there was anything to do. Call it once a step with a reach a chunk or two over what will be asked.
    pub fn ready(&self, p: Vec3, r: f32) -> bool {
        if !sane(p) { return false; } let m = if r.is_finite() { r.clamp(0.0, 400.0) } else { 0.0 }; let g = |v: f32| fl(v / CHUNK);
        let off = |c: (i32, i32)| { let q = vec3((c.0 as f32 + 0.5) * CHUNK, 0.0, (c.1 as f32 + 0.5) * CHUNK); (q - p.with_y(0.0)).length_squared() }; let mut best: Option<(i32, i32)> = None;
        for cz in g(p.z - m)..=g(p.z + m) { for cx in g(p.x - m)..=g(p.x + m) { if !self.world.known(cx, cz) && best.is_none_or(|b| off((cx, cz)) < off(b)) { best = Some((cx, cz)); } } }
        best.is_some_and(|(cx, cz)| { self.world.posts(cx, cz, || grow::standing(self, cx, cz)); true })
    }
    /// Call this once a step with where the player is. It lays a little of the ground's growth ahead, the nearest first, so that
    /// `scatter` within 64 m and `posts` within 112 m find it done. The same small amount of work each time, and none once all is done.
    pub fn tick(&self, p: Vec3) { if sane(p) { grow::tick(self, Vec2::new(p.x, p.z)); } }
    /// Six places a raft may be founded in the home sea, each unlike the others, with a line on each.
    pub fn sites(&self) -> Vec<Site> { self.world.sites.get_or_init(|| sites::six(self)).clone() }
    /// Heights over a square for the chart: n by n from (x0, z0), `step` apart.
    pub fn chart(&self, x0: f32, z0: f32, step: f32, n: usize) -> Vec<f32> {
        (0..n * n).map(|k| { let (x, z) = (x0 + (k % n) as f32 * step, z0 + (k / n) as f32 * step); if step < 3.0 { self.height(x, z) } else if x.abs() + z.abs() < 4e5 { let p = self.world.probe(x, z).0; if p.slab { p.top.max(p.h) } else { p.h } } else { -60.0 } }).collect()
    }
}
/// The nearer of two digs' walls, run softly together where both are near, so no knife edge is left between two bites.
#[inline] fn soft(a: f32, b: f32) -> f32 { let k = 0.3; let h = k - (a - b).abs(); if h > 0.0 { a.min(b) - h * h / (4.0 * k) } else { a.min(b) } }
fn sound(d: &Dig) -> bool { sane(d.at.into()) && d.r > 0.0 && d.r < 50.0 }
/// How far under the ground's own height bedrock lies: some fifty metres, a few more or less from place to place.
fn bedrock(x: f32, z: f32) -> f32 { 49.0 + 4.2 * vn(x * 0.018, z * 0.018, 77) + 1.8 * vn(x * 0.05, z * 0.05, 78) }
/// How far along a ray leaves a square.
fn leave(p: Vec3, d: Vec3, x: f32, z: f32, side: f32) -> f32 {
    let f = |p: f32, d: f32, a: f32| if d > 1e-9 { (a + side - p) / d } else if d < -1e-9 { (a - p) / d } else { f32::INFINITY };
    f(p.x, d.x, x).min(f(p.z, d.z, z)).max(0.0)
}
/// The point of a triangle nearest another (after Ericson).
fn closest(p: Vec3, [a, b, c]: [Vec3; 3]) -> Vec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a); let (d1, d2) = (ab.dot(ap), ac.dot(ap)); if d1 <= 0.0 && d2 <= 0.0 { return a; }
    let bp = p - b; let (d3, d4) = (ab.dot(bp), ac.dot(bp)); if d3 >= 0.0 && d4 <= d3 { return b; }
    let vc = d1 * d4 - d3 * d2; if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 { return a + ab * (d1 / (d1 - d3)); }
    let cp = p - c; let (d5, d6) = (ab.dot(cp), ac.dot(cp)); if d6 >= 0.0 && d5 <= d6 { return c; }
    let vb = d5 * d2 - d1 * d6; if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 { return a + ac * (d2 / (d2 - d6)); }
    let va = d3 * d6 - d5 * d4; if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 { return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6))); }
    let k = 1.0 / (va + vb + vc); a + ab * (vb * k) + ac * (vc * k)
}
/// What lies `deep` metres under a top of some kind: soil or sand, clay, stone, ore rock, bedrock.
fn layer(top: Ground, deep: f32, sea: &plan::Sea, p: Vec3) -> Ground {
    if deep >= bedrock(p.x, p.z) - 0.3 { return Ground::Bedrock; }
    let hard = matches!(top, Ground::Stone | Ground::Lava | Ground::Marble | Ground::Ice);
    // The ore rock lies deep, with veins of it running up through the stone, more where there has been fire.
    let vein = if sea.id == SeaId::Volcano { 0.6 } else { 0.72 };
    if deep >= ORE || (deep > 3.0 && (hard || deep > STONE) && vn3(p.x * 0.09, p.y * 0.12, p.z * 0.09, sea.seed + 301) > vein) { Ground::OreRock }
    else if deep < if hard { 4.0 } else { 0.5 } { top }
    else if hard || deep >= STONE { Ground::Stone }
    else if deep >= CLAY { Ground::Clay }
    else { match top { Ground::Grass => Ground::Soil, Ground::Coral => Ground::Sand, g => g } }
}
