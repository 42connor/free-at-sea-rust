//! One solid world: what is solid here, and what is it? Land, what is built, hulls and villages, asked in one way by
//! whoever walks, swims, sails or is dropped (direction.md, realignment 1).
use crate::{kit::Works, land::Land, swell::Water, vessel::Fleet, village::Villages};
use glam::Vec3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On { Ground, Deck, Stair, Hull, Village, Rock }
#[derive(Clone, Copy, Debug)]
pub struct Floor { pub y: f32, pub on: On, /// How the floor itself moves, m/s: whoever stands on it goes with it.
    pub vel: Vec3, /// Which structure or vessel, if one.
    pub of: u32 }
#[derive(Clone, Copy)]
pub struct Solid<'a> { pub land: &'a Land, pub works: &'a Works, pub fleet: &'a Fleet, pub villages: &'a Villages, pub water: Water, /// The island fish, if its back may be stood on just now.
    pub isle: Option<&'a crate::myth::Myths> }
impl Solid<'_> {
    /// The highest floor at or under `p.y + step`, no more than `down` under it.
    pub fn floor(&self, p: Vec3, step: f32, down: f32) -> Option<Floor> {
        let top = Vec3::new(p.x, p.y + step, p.z);
        let g = self.land.floor_under(top, step + down).map(|y| Floor { y, on: On::Ground, vel: Vec3::ZERO, of: 0 });
        [g, self.works.floor(top, step + down), self.fleet.floor(top, step + down), self.villages.floor(top, step + down, self.water), self.isle.and_then(|m| m.floor(top, step + down))].into_iter().flatten().filter(|f| f.y.is_finite()).max_by(|a, b| a.y.total_cmp(&b.y))
    }
    /// How to move a body (an upright capsule, its foot at `p`, radius `r`, height `h`) so it stands in nothing.
    pub fn push(&self, p: Vec3, r: f32, h: f32) -> Vec3 {
        let mut out = self.works.push(p, r, h);
        out += self.fleet.push(p + out, r, h);
        out += self.villages.push(p + out, r, h);
        for (c, cr, ch) in self.land.posts(p + out, r + 4.0) {
            let q = p + out; let d = (q - c).with_y(0.0); let l = d.length();
            if l < cr + r && q.y < c.y + ch && q.y + h > c.y { out += if l > 1e-3 { d / l * (cr + r - l) } else { Vec3::X * (cr + r) }; }
        }
        // Knees, chest and head: three balls up a body, so neither a low ledge nor a cave's roof is walked into.
        let balls = if h > 1.0 { [0.5 + r, h * 0.6, h - r] } else { [h * 0.6; 3] };
        for (n, &y) in balls.iter().enumerate() {
            if n > 0 && y <= balls[n - 1] { continue; }
            out += self.land.push(p + out + Vec3::Y * y, r);
        }
        if out.is_finite() { out } else { Vec3::ZERO }
    }
    /// Whether a point is inside anything.
    pub fn inside(&self, p: Vec3) -> bool { self.land.solid(p) || self.works.inside(p) }
    /// The first solid thing along a ray.
    pub fn raycast(&self, from: Vec3, dir: Vec3, far: f32) -> Option<f32> {
        let a = self.land.raycast(from, dir, far).map(|h| h.0);
        let b = self.works.raycast(from, dir, far).map(|h| h.t);
        match (a, b) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) }
    }
    /// Whether the sea is at a point: under the surface, and not in a dry room.
    pub fn wet(&self, p: Vec3) -> bool { p.y < self.water.height(p.x, p.z) && !self.works.dry(p) && !self.land.solid(p) && self.land.sea_at(p) }
}
