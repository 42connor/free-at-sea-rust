//! What grows and stands on the land, chunk by chunk, as sets the renderer keeps. Small things only near; trees and rocks
//! further; landmarks from as far as they can be made out.
use fas_core::{ids::Scatter, land::{CHUNK, Dig, Land}};
use fas_draw::{Instance, ModelId, SetKey, Upload};
use fas_models::{Library, Name, flora};
use glam::{Vec3, vec2};
use std::collections::HashMap;

const SMALL: f32 = 130.0;
const BIG: f32 = 720.0;
const MARKS: f32 = 2300.0;
/// How many chunks' worth is worked out in a frame.
const A_FRAME: usize = 1;

/// 0 small, 1 big, 2 a landmark.
fn class(s: Scatter) -> u8 {
    use Scatter::*;
    match s {
        Grass | Fern | Pebbles | Shrub | Driftwood | FlowerPatch | Seagrass | Anemone | Mussels | Barnacles | TubeSponge | FanCoral | BrainCoral | Staghorn | TableCoral => 0,
        Lighthouse | Camp | Column | BrokenColumn | Statue | Colossus | Temple | HulkBow | HulkMid | LinerBow | MastWreck | Barge | IceSpire | IceArch => 2,
        _ => 1,
    }
}
fn key(x: i32, z: i32, class: u8) -> SetKey { SetKey(1 << 56 | (class as u64) << 48 | (x as u64 & 0xff_ffff) << 24 | (z as u64 & 0xff_ffff)) }
/// Put one copy with the others of its model.
pub fn gather(list: &mut Vec<(ModelId, Vec<Instance>)>, m: ModelId, i: Instance) { match list.iter_mut().find(|l| l.0 == m) { Some(l) => l.1.push(i), None => list.push((m, vec![i])) } }

#[derive(Default)]
pub struct Growth {
    /// How much of each chunk is in: 1 landmarks, 2 and trees, 3 and grass.
    have: HashMap<(i32, i32), u8>,
    todo: Vec<(f32, i32, i32, u8)>,
    at: Option<(i32, i32)>,
    reach: f32,
    digs: usize,
    /// The land's count of growth taken and grown back, as last drawn.
    crop: u32,
}
impl Growth {
    pub fn settled(&self) -> bool { self.at.is_some() && self.todo.is_empty() }
    pub fn chunks(&self) -> usize { self.have.len() }
    fn plan(&mut self, eye: Vec3, reach: f32, up: &mut Vec<Upload>) {
        let mid = vec2(eye.x, eye.z);
        let far = |x: i32, z: i32| ((vec2(x as f32, z as f32) + 0.5) * CHUNK).distance(mid);
        let tier = |d: f32, more: f32| if d < SMALL * reach * more { 3 } else if d < BIG * reach * more { 2 } else if d < MARKS * more { 1 } else { 0u8 };
        // Let go only a little past where it was brought in.
        self.have.retain(|&(x, z), have| {
            let keep = tier(far(x, z), 1.15).max(tier(far(x, z) - CHUNK * 0.5, 1.0));
            if *have > keep { for c in 0..3u8 { let of = 3 - c; if *have >= of && keep < of { up.push(Upload::DropSet(key(x, z, c))); } } *have = keep; }
            *have > 0
        });
        self.todo.clear();
        let n = (MARKS / CHUNK) as i32 + 1;
        let (cx, cz) = ((eye.x / CHUNK).floor() as i32, (eye.z / CHUNK).floor() as i32);
        for x in cx - n..=cx + n { for z in cz - n..=cz + n {
            let d = far(x, z);
            let t = tier(d, 1.0);
            if t > self.have.get(&(x, z)).copied().unwrap_or(0) { self.todo.push((d, x, z, t)); }
        } }
        self.todo.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    }
    pub fn update(&mut self, land: &Land, lib: &Library, eye: Vec3, reach: f32, up: &mut Vec<Upload>) {
        if !eye.is_finite() { return; }
        let reach = reach.clamp(0.3, 2.5);
        // Digging takes what stood there: those chunks again.
        if land.digs.len() < self.digs { self.digs = 0; }
        if self.at.is_none() { self.digs = land.digs.len(); }
        for d in land.digs.get(self.digs..).unwrap_or(&[]) {
            let (lo, hi) = d.bounds(); let g = |v: f32| (v / CHUNK).floor() as i32;
            for cz in g(lo.z)..=g(hi.z).min(g(lo.z) + 8) { for cx in g(lo.x)..=g(hi.x).min(g(lo.x) + 8) { if let Some(&t) = self.have.get(&(cx, cz)) { self.make(land, lib, cx, cz, 0, t, reach, up); } } }
        }
        self.digs = land.digs.len();
        // What has been felled or gathered, or has grown back: those chunks again too.
        if self.at.is_none() { self.crop = land.crop; }
        if land.crop != self.crop {
            let all = || self.have.keys().copied().filter(|c| ((glam::vec2(c.0 as f32, c.1 as f32) + 0.5) * CHUNK).distance(vec2(eye.x, eye.z)) < BIG).collect();
            let list: Vec<(i32, i32)> = land.cropped(self.crop).unwrap_or_else(all);
            for c in list { if let Some(&t) = self.have.get(&c) { self.make(land, lib, c.0, c.1, 0, t, reach, up); } }
            self.crop = land.crop;
        }
        let c = ((eye.x / CHUNK).floor() as i32, (eye.z / CHUNK).floor() as i32);
        if reach != self.reach { for c in std::mem::take(&mut self.have).into_keys() { for k in 0..3 { up.push(Upload::DropSet(key(c.0, c.1, k))); } } }
        if self.at != Some(c) || reach != self.reach { self.at = Some(c); self.reach = reach; self.plan(eye, reach, up); }
        let mut left = A_FRAME;
        for _ in 0..12 {
            if left == 0 { break; }
            let Some((_, x, z, t)) = self.todo.pop() else { break };
            // Far off and deep: no landmark of it can be seen.
            let had = self.have.insert((x, z), t).unwrap_or(0);
            let m = |a: f32, b: f32| land.height((x as f32 + a) * CHUNK, (z as f32 + b) * CHUNK);
            if t == 1 && eye.y > 0.0 && m(0.5, 0.5).max(m(0.1, 0.1)).max(m(0.9, 0.9)).max(m(0.1, 0.9)).max(m(0.9, 0.1)) < -25.0 { continue; }
            self.make(land, lib, x, z, had, t, reach, up);
            left -= 1;
        }
    }
    /// Uploads the classes between `had` and `want`.
    #[allow(clippy::too_many_arguments)]
    fn make(&self, land: &Land, lib: &Library, x: i32, z: i32, had: u8, want: u8, reach: f32, up: &mut Vec<Upload>) {
        let mut sets: [Vec<(ModelId, Vec<Instance>)>; 3] = Default::default();
        let mid = (vec2(x as f32, z as f32) + 0.5) * CHUNK;
        let near: Vec<&Dig> = land.digs.iter().filter(|d| { let (lo, hi) = d.bounds(); lo.x < mid.x + CHUNK && hi.x > mid.x - CHUNK && lo.z < mid.y + CHUNK && hi.z > mid.y - CHUNK }).collect();
        for (n, p) in land.scatter(x, z).iter().enumerate() {
            let c = class(p.kind);
            let of = 3 - c;
            if of <= had || of > want || !p.pos.is_finite() { continue; }
            let h = fas_core::noise::hash2(n as i32, x ^ z.rotate_left(12), p.kind as u32);
            if c == 0 && reach < 1.0 && (h >> 16) as f32 / 65536.0 > reach { continue; }
            if land.gone(x, z, n) || near.iter().any(|d| d.far(p.pos) < 0.15) { continue; }
            let m = lib.get(Name::Scatter(p.kind, (h % flora::variants(p.kind).max(1) as u32) as u8));
            let mut i = Instance::at(p.pos, p.yaw, p.scale).tinted(p.tint);
            i.phase = (h & 1023) as f32 / 163.0;
            gather(&mut sets[c as usize], m, i);
        }
        for (c, s) in sets.into_iter().enumerate() {
            let of = 3 - c as u8;
            // On a fresh look at a dug chunk an empty set must still take the old one's place.
            if of > had && of <= want && (!s.is_empty() || !near.is_empty() || land.crop != 0) { up.push(if s.is_empty() { Upload::DropSet(key(x, z, c as u8)) } else { Upload::Set(key(x, z, c as u8), s) }); }
        }
    }
    pub fn forget(&mut self, up: &mut Vec<Upload>) { for c in self.have.keys() { for k in 0..3 { up.push(Upload::DropSet(key(c.0, c.1, k))); } } *self = Self::default(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys_do_not_meet() { let mut s = std::collections::HashSet::new(); for x in -40..40 { for z in -40..40 { for c in 0..3 { assert!(s.insert(key(x, z, c))); } } } }
    #[test]
    fn fills_then_rests() {
        let land = Land::new(std::sync::Arc::new(fas_core::seas::Atlas::new(1, fas_core::ids::SeaId::Isles)), vec![]);
        let (lib, mut g, mut up) = (Library::default(), Growth::default(), vec![]);
        for _ in 0..20_000 { g.update(&land, &lib, Vec3::ZERO, 1.0, &mut up); if g.settled() { break; } }
        assert!(g.settled());
        up.clear();
        g.update(&land, &lib, vec2(3.0, 3.0).extend(0.0).xzy(), 1.0, &mut up);
        assert!(up.is_empty());
        use glam::Vec3Swizzles;
    }
}
