//! Where the sun looks from: three boxes round what the eye sees, each snapped to its own texels so that shade does not
//! crawl. The near one is drawn every frame, the far two in turn and when the eye has left what they hold.
use crate::cull::Box3;
use crate::globals::Eye;
use glam::{Mat4, Vec3, Vec4};

/// How far from the eye each reaches, metres.
pub const REACH: [f32; 3] = [20.0, 80.0, 340.0];
/// Room round the far two, as a share, for the eye to move in before they must be drawn again.
const SLACK: [f32; 3] = [1.0, 1.15, 1.2];
/// Every so many frames, and on which of them: never both on one.
const TURN: [(u32, u32); 3] = [(1, 0), (3, 1), (6, 2)];
/// What is smaller than so many texels casts nothing worth drawing.
const LEAST: [f32; 3] = [1.2, 1.8, 2.2];

/// Where the maps are drawn from: the sun, but never so low that shade has no end.
pub fn toward(sun: Vec3) -> Vec3 { Vec3::new(sun.x, sun.y.max(0.09), sun.z).normalize_or(Vec3::Y) }
#[derive(Clone, Copy, Debug, Default)]
struct Cascade { centre: Vec3, radius: f32, dir: Vec3, uv: Mat4 }
#[derive(Default)]
pub struct Shadows { now: [Cascade; 3], made: bool }
impl Shadows {
    /// Everything must be drawn anew (a new map, a jump).
    pub fn forget(&mut self) { self.made = false; }
    /// Moves the boxes; gives back which are to be drawn now.
    pub fn aim(&mut self, e: &Eye, sun: Vec3, texels: u32, frame: u32) -> [Option<Box3>; 3] {
        let dir = toward(sun);
        let mut out = [None; 3];
        let k2 = e.tan.length_squared();
        for i in 0..3 {
            let (a, b) = (if i == 0 { 0.0 } else { REACH[i - 1] * 0.85 }, REACH[i]);
            // The smallest ball round that slice of what is seen.
            let mid = (0.5 * (a + b) * (1.0 + k2)).min(b);
            let edge = |d: f32| ((d - mid) * (d - mid) + d * d * k2).sqrt();
            let tight = (edge(a).max(edge(b)) * 8.0).ceil() / 8.0;
            let centre = e.pos + e.fwd * mid;
            let was = self.now[i];
            let (every, at) = TURN[i];
            let held = self.made && was.centre.distance(centre) + tight <= was.radius * 1.001 && was.dir.dot(dir) > 0.9998;
            if held && frame % every != at % every { continue; }
            let radius = tight * SLACK[i];
            let right = Vec3::Y.cross(dir).normalize_or(Vec3::X); let up = dir.cross(right);
            let step = 2.0 * radius / texels as f32;
            let snap = |v: f32| (v as f64 / step as f64).floor() * step as f64;
            let (x, y) = (snap(centre.dot(right)) as f32, snap(centre.dot(up)) as f32);
            // Casters well toward the sun of the ball still throw into it.
            let (back, front) = (radius + 60.0 + radius * 0.8, radius);
            let z0 = centre.dot(dir) + back; let deep = 1.0 / (back + front); let per = 0.5 / radius;
            let row = |v: Vec3, w: f32| Vec4::new(v.x, v.y, v.z, w);
            let uv = Mat4::from_cols(row(right * per, 0.5 - x * per), row(-up * per, 0.5 + y * per), row(-dir * deep, z0 * deep), Vec4::W).transpose();
            self.now[i] = Cascade { centre, radius, dir, uv };
            out[i] = Some(Box3 { m: uv, per, deep, least: step * LEAST[i] });
        }
        self.made = true;
        out
    }
    /// World to (u, v, depth).
    pub fn uv(&self, i: usize) -> Mat4 { self.now[i].uv }
    /// World to the map's own clip space.
    pub fn clip(&self, i: usize) -> Mat4 { Mat4::from_cols(Vec4::new(2.0, 0.0, 0.0, 0.0), Vec4::new(0.0, -2.0, 0.0, 0.0), Vec4::Z, Vec4::new(-1.0, 1.0, 0.0, 1.0)) * self.now[i].uv }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fas_draw::Camera;
    #[test]
    fn what_is_seen_lies_in_a_box_and_boxes_rest_between_turns() {
        let mut c = Camera { eye: Vec3::new(5000.0, 3.0, -2000.0), yaw: 0.7, pitch: -0.2, roll: 0.0, fov: 1.1, near: 0.1 };
        let mut s = Shadows::default(); let sun = Vec3::new(0.4, 0.6, 0.2);
        assert!(s.aim(&Eye::new(&c, 1.7), sun, 2048, 10).iter().all(Option::is_some));
        let e = Eye::new(&c, 1.7);
        for (i, r) in REACH.iter().enumerate() { for (x, y) in [(-1.0, -1.0), (1.0, 1.0), (1.0, -1.0)] {
            let p = e.pos + (e.fwd + e.right * e.tan.x * x + e.up * e.tan.y * y) * *r;
            let q = s.uv(i).transform_point3(p);
            assert!(q.cmpge(Vec3::splat(-0.002)).all() && q.cmple(Vec3::splat(1.002)).all(), "{i} {q}");
        } }
        // A step on, the far map of a still eye is kept; a turn of the head draws it again.
        let n = s.aim(&Eye::new(&c, 1.7), sun, 2048, 11); assert!(n[0].is_some() && n[2].is_none());
        c.yaw += 1.5; assert!(s.aim(&Eye::new(&c, 1.7), sun, 2048, 11)[2].is_some());
    }
}
