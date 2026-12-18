//! The sea's surface: three long trains, the same sums the water is drawn by (gfx's WGSL must match this file exactly).
//! Anything afloat asks here how high the water stands.
use glam::{Vec2, Vec3, vec2, vec3};
/// direction (not normalised), length m, height m, speed rad/s, and whether it is chop (left off what is moored).
pub const TRAINS: [(Vec2, f32, f32, f32, bool); 4] = [
    (Vec2::new(1.0, 0.35), 88.0, 0.62, 0.84, false),
    (Vec2::new(0.8, -0.6), 47.0, 0.30, 1.14, false),
    (Vec2::new(-0.2, 1.0), 23.0, 0.12, 1.64, true),
    (Vec2::new(1.0, 0.9), 12.5, 0.055, 2.22, true),
];
/// Height, and slope along x and z, of the water at a point. `calm` multiplies the heights, `chop` the short trains.
pub fn swell(x: f32, z: f32, t: f32, calm: f32, chop: f32) -> (f32, Vec2) {
    let (mut h, mut g) = (0.0, vec2(0.0, 0.0));
    for (dir, len, amp, speed, short) in TRAINS {
        let d = dir.normalize();
        let k = crate::math::TAU / len;
        let a = amp * calm * if short { chop } else { 1.0 };
        let (s, c) = (k * (d.x * x + d.y * z) - speed * t).sin_cos();
        h += a * s; g += d * (a * k * c);
    }
    (h, g)
}
pub fn normal(slope: Vec2) -> Vec3 { vec3(-slope.x, 1.0, -slope.y).normalize() }
/// The sea as it stands this moment.
#[derive(Clone, Copy, Debug)]
pub struct Water { pub t: f32, pub calm: f32 }
impl Water {
    pub fn height(&self, x: f32, z: f32) -> f32 { swell(x, z, self.t, self.calm, 1.0).0 }
    pub fn at(&self, x: f32, z: f32) -> (f32, Vec2) { swell(x, z, self.t, self.calm, 1.0) }
    /// What something big and moored rides: the long trains only, until the sea is rough.
    pub fn moored(&self, x: f32, z: f32) -> (f32, Vec2) { swell(x, z, self.t, self.calm, crate::math::smoothstep(1.0, 4.0, self.calm)) }
}
