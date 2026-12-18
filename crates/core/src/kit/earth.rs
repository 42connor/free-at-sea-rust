//! What building does to the land it is set on, and what is set on what is built there.
use super::{index::foot, shape::unturned, *};
use crate::land::CHUNK;

/// Growth cleared for a build never comes back of itself.
const NEVER: f32 = 1e12;
/// How a thing that grows is known to the land: its chunk, and its place in the chunk's growth (land/reap.rs `id_of`).
fn growth_id(cx: i32, cz: i32, n: usize) -> u64 { ((cx + (1 << 19)) as u64 & 0xf_ffff) << 44 | ((cz + (1 << 19)) as u64 & 0xf_ffff) << 24 | (n as u64 & 0xff_ffff) }

/// Clears what grows where a part has just been set on the land: a bush or a tree under a deck would stand up through its
/// boards. `g` is the ghost that was placed. Says how many things were cleared.
pub fn clear_growth(land: &mut Land, g: &Ghost) -> u32 {
    if !g.grounded || !g.root.is_finite() { return 0; }
    let half = CELL / 2.0;
    // In the part's own cell, facing +x: a deck and what stands in a cell take the whole of it, an edge part its line.
    let (lo, hi) = match spec(g.part.id).slot { Slot::Edge => (vec3(half - 0.2, -2.6, -half), vec3(half + 0.2, 0.7, half)), _ => (vec3(-half, -2.6, -half), vec3(half, 0.7, half)) };
    let (f, back) = (foot(g.part.cell), g.root.inverse());
    let mid = g.root.transform_point3(f);
    let chunk = |v: f32| (v / CHUNK).floor() as i32;
    let mut cleared = vec![];
    for cz in chunk(mid.z - 4.0)..=chunk(mid.z + 4.0) { for cx in chunk(mid.x - 4.0)..=chunk(mid.x + 4.0) {
        for (n, p) in land.scatter(cx, cz).iter().enumerate() {
            if !p.pos.is_finite() || (p.pos - mid).with_y(0.0).length_squared() > 16.0 || land.gone(cx, cz, n) { continue; }
            let l = unturned(g.part.turn, back.transform_point3(p.pos) - f);
            // As wide as its trunk, or a bush's middle.
            let r = p.solid.clamp(0.0, 0.8).max(0.15);
            if l.x > lo.x - r && l.x < hi.x + r && l.z > lo.z - r && l.z < hi.z + r && l.y > lo.y && l.y < hi.y { cleared.push(growth_id(cx, cz, n)); }
        }
    } }
    for &id in &cleared { land.reap(id, NEVER); }
    cleared.len() as u32
}

impl Works {
    /// The top of what is built on the land at a point, if it is over the ground there: where a thing set down at `p` comes to rest.
    pub fn top(&self, p: Vec3, ground: f32) -> f32 {
        if !p.is_finite() || !ground.is_finite() { return ground; }
        self.floor(p + Vec3::Y * 0.6, 1.8).filter(|f| f.y > ground && self.get(f.of).is_some_and(|s| s.grounded)).map_or(ground, |f| f.y)
    }
}
