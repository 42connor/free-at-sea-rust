//! Where the sun looks from: three boxes round what the eye sees. Each is a ball of one size whatever the eye does, and
//! moves by whole texels of its own, so that shade does not crawl; and as the sun turns the texels turn about a point in
//! the middle of the box, not about the far-off origin of the world. The near one is drawn every frame; the far two in
//! turn, when the eye has left what they hold, and as often as the sun has moved their shadows a part of a texel (at
//! dawn and dusk, when shadows are long and quick, that is every frame or two: drawn less often they would hop).
use crate::cull::Box3;
use crate::globals::Eye;
use glam::{DVec3, Mat4, Vec3, Vec4};

/// How far from the eye each reaches, metres.
pub const REACH: [f32; 3] = [20.0, 80.0, 340.0];
/// Room round the far two, as a share, for the eye to move in before they must be drawn again.
const SLACK: [f32; 3] = [1.0, 1.15, 1.2];
/// Every so many frames, and on which of them: never both on one.
const TURN: [(u32, u32); 3] = [(1, 0), (3, 1), (6, 2)];
/// What is smaller than so many texels casts nothing worth drawing.
const LEAST: [f32; 3] = [1.2, 1.8, 2.2];
/// The shadow of a thing so high (metres) may slip this share of a texel before its map is drawn again.
const HIGH: f32 = 10.0;
const SLIP: f32 = 0.3;

/// Where the maps are drawn from: the sun, but never so low that shade has no end.
pub fn toward(sun: Vec3) -> Vec3 { Vec3::new(sun.x, sun.y.max(0.09), sun.z).normalize_or(Vec3::Y) }
/// The eye's angle (its two tans, squared and summed) rounded up a step of a ladder.
fn rung(k2: f32) -> f32 { let k = k2.clamp(0.02, 40.0); 1.15f32.powf((k.ln() / 1.15f32.ln() - 0.02).ceil()) }
#[derive(Clone, Copy, Debug, Default)]
struct Cascade { centre: Vec3, radius: f32, dir: Vec3, uv: Mat4, /// A point of the world that lies on a corner of four texels.
    node: DVec3 }
#[derive(Default)]
pub struct Shadows { now: [Cascade; 3], made: bool, /// The angle the balls are sized for, and for how many frames a narrower one would have done: a ball keeps its
    /// size (and so its texels) while the angle breathes with speed. It grows at once and shrinks only after a long calm.
    wide: f32, calm: u32 }
impl Shadows {
    /// Everything must be drawn anew (a new map, a jump).
    pub fn forget(&mut self) { self.made = false; }
    /// Moves the boxes; gives back which are to be drawn now.
    pub fn aim(&mut self, e: &Eye, sun: Vec3, texels: u32, frame: u32) -> [Option<Box3>; 3] {
        let dir = toward(sun);
        let mut out = [None; 3];
        let seen = e.tan.length_squared();
        self.calm = if rung(seen) < self.wide { self.calm + 1 } else { 0 };
        if !self.made || seen > self.wide || self.calm > 600 || !self.wide.is_finite() { self.wide = rung(seen); self.calm = 0; }
        let k2 = self.wide;
        for i in 0..3 {
            let (a, b) = (if i == 0 { 0.0 } else { REACH[i - 1] * 0.85 }, REACH[i]);
            // The smallest ball round that slice of what is seen.
            let mid = (0.5 * (a + b) * (1.0 + k2)).min(b);
            let edge = |d: f32| ((d - mid) * (d - mid) + d * d * k2).sqrt();
            let tight = (edge(a).max(edge(b)) * 8.0).ceil() / 8.0;
            let radius = tight * SLACK[i];
            let step = 2.0 * radius / texels.max(1) as f32;
            let centre = e.pos + e.fwd * mid;
            let was = self.now[i];
            let (every, at) = TURN[i];
            let same = self.made && was.radius == radius;
            // How far the sun has carried a shadow since this map was drawn.
            let slip = (was.dir - dir).length() * HIGH / (dir.y * dir.y).max(0.008);
            let held = same && was.centre.distance(centre) + tight <= was.radius * 1.001 && slip < SLIP * step;
            if held && frame % every != at % every { continue; }
            let right = Vec3::Y.cross(dir).normalize_or(Vec3::X); let up = dir.cross(right);
            // The texels keep their places in the world: the middle goes to the corner nearest it, counted from the last.
            let (r, u, c) = (right.as_dvec3(), up.as_dvec3(), centre.as_dvec3());
            let off = c - if same && was.node.is_finite() { was.node } else { DVec3::ZERO };
            let part = |v: f64| v - (v / step as f64).floor() * step as f64;
            let node = c - r * part(off.dot(r)) - u * part(off.dot(u));
            let (x, y) = (node.dot(r) as f32, node.dot(u) as f32);
            // Casters well toward the sun of the ball still throw into it.
            let (back, front) = (radius + 60.0 + radius * 0.8, radius);
            let z0 = centre.dot(dir) + back; let deep = 1.0 / (back + front); let per = 0.5 / radius;
            let row = |v: Vec3, w: f32| Vec4::new(v.x, v.y, v.z, w);
            let uv = Mat4::from_cols(row(right * per, 0.5 - x * per), row(-up * per, 0.5 + y * per), row(-dir * deep, z0 * deep), Vec4::W).transpose();
            self.now[i] = Cascade { centre, radius, dir, uv, node };
            out[i] = Some(Box3 { m: uv, per, deep, least: step * LEAST[i], dir, reach: REACH[i] });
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
    /// Where a world point falls in a map, in texels.
    fn texel(s: &Shadows, i: usize, p: Vec3) -> glam::DVec2 { let m = s.uv(i).as_dmat4(); let q = m.transform_point3(p.as_dvec3()); glam::DVec2::new(q.x, q.y) * 2048.0 }
    #[test]
    fn texels_keep_their_places_as_the_eye_flies_and_widens() {
        let mut s = Shadows::default(); let sun = Vec3::new(0.6, 0.12, 0.8);
        let mark = Vec3::new(5020.0, 4.0, -2990.0); let mut last = [(glam::DVec2::ZERO, 0.0f32); 3]; let mut changes = [0; 3];
        for n in 0..400u32 {
            // 75 m/s, banking, the angle widening with speed as a plane's does, then narrowing again.
            let c = Camera { eye: Vec3::new(4900.0 + n as f32 * 1.25, 70.0 + (n as f32 * 0.05).sin() * 9.0, -3000.0 + n as f32 * 0.4), yaw: 0.2 + n as f32 * 0.004, pitch: -0.3, roll: 0.1, fov: 1.2 + 0.2 * (n as f32 / 100.0).min(1.0) - 0.2 * ((n as f32 - 250.0) / 100.0).clamp(0.0, 1.0), near: 0.1 };
            let drawn = s.aim(&Eye::new(&c, 1.78), sun, 2048, n);
            assert!(drawn[0].is_some());
            for i in 0..3 {
                let (t, r) = (texel(&s, i, mark), s.now[i].radius);
                if n > 0 && r == last[i].1 {
                    // Whole texels only, to within what a f32 matrix can say this far out.
                    let d = t - last[i].0; let off = (d - d.round()).abs().max_element();
                    assert!(off < 0.02, "map {i} slid {off} of a texel at frame {n}");
                } else if n > 0 { changes[i] += 1; assert!(n <= 100, "map {i} changed its size at {n}"); }
                last[i] = (t, r);
            }
        }
        assert!(changes.iter().all(|c| *c <= 4), "{changes:?}");
    }
    #[test]
    fn a_low_sun_has_the_far_maps_drawn_often_and_a_high_one_seldom() {
        let c = Camera { eye: Vec3::new(5000.0, 60.0, -2000.0), yaw: 0.7, pitch: -0.3, roll: 0.0, fov: 1.2, near: 0.1 };
        let e = Eye::new(&c, 1.78);
        let count = |up: f32| {
            let mut s = Shadows::default(); let mut n = [0; 3];
            // The game's sun: half a turn in 300 s.
            for f in 0..120u32 { let a = up + 0.0105 * f as f32 / 60.0; for (i, m) in s.aim(&e, Vec3::new(a.cos() * 0.6, a.sin(), a.cos() * 0.8), 2048, f).iter().enumerate() { n[i] += m.is_some() as u32; } }
            n
        };
        let (low, high) = (count(0.1), count(1.2));
        assert!(low[1] >= 100 && low[2] >= 40, "{low:?}");
        assert!(high[1] <= 45 && high[2] <= 25 && high[0] == 120, "{high:?}");
        // And as the sun turns, the texels at the middle of a map hardly slide: they turn about it.
        let mut s = Shadows::default(); let mut worst: f64 = 0.0;
        for f in 0..60u32 {
            let a = 0.1 + 0.0105 * f as f32 / 60.0; let sun = Vec3::new(a.cos() * 0.6, a.sin(), a.cos() * 0.8);
            let before = s.now[2];
            if s.aim(&e, sun, 2048, f)[2].is_some() && f > 0 {
                // A point at the middle, on the plane the old map's shade was laid on for it.
                let p = before.centre; let old = before.uv.as_dmat4().transform_point3(p.as_dvec3()); let new = s.uv(2).as_dmat4().transform_point3(p.as_dvec3());
                let d = (glam::DVec2::new(new.x - old.x, new.y - old.y) * 2048.0).abs(); worst = worst.max((d - d.round()).abs().max_element());
            }
        }
        assert!(worst < 0.05, "{worst}");
    }
}
