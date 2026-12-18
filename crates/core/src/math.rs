//! Small sums used everywhere.
use glam::{Vec3, vec3};
pub const TAU: f32 = std::f32::consts::TAU;
pub const PI: f32 = std::f32::consts::PI;
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// The share of the way to go in `dt` for something that settles in about `seconds`.
pub fn ease(dt: f32, seconds: f32) -> f32 { 1.0 - (-dt / seconds.max(1e-5)).exp() }
/// An angle in -PI..PI.
pub fn wrap(a: f32) -> f32 { let t = (a + PI).rem_euclid(TAU); t - PI }
pub fn ahead(yaw: f32) -> Vec3 { vec3(yaw.cos(), 0.0, yaw.sin()) }
pub fn look(yaw: f32, pitch: f32) -> Vec3 { let (s, c) = pitch.sin_cos(); vec3(yaw.cos() * c, s, yaw.sin() * c) }
pub fn yaw_of(d: Vec3) -> f32 { d.z.atan2(d.x) }
/// Compass degrees and point of a heading: north is -z.
pub fn bearing(d: Vec3) -> (u32, &'static str) {
    let deg = (d.x.atan2(-d.z).to_degrees().round() as i32).rem_euclid(360) as u32;
    (deg, ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][((deg as f32 / 45.0).round() as usize) % 8])
}
/// A repeatable source of chance (PCG32).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self { let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x853c_49e6_748f_ea9b); r.next(); r.next(); r }
    pub fn next(&mut self) -> u32 {
        let s = self.0;
        self.0 = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((((s >> 18) ^ s) >> 27) as u32).rotate_right((s >> 59) as u32)
    }
    /// 0 up to 1.
    pub fn f(&mut self) -> f32 { (self.next() >> 8) as f32 / 16_777_216.0 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn below(&mut self, n: usize) -> usize { if n == 0 { 0 } else { (self.next() as usize) % n } }
    pub fn chance(&mut self, p: f32) -> bool { self.f() < p }
    pub fn pick<'a, T>(&mut self, list: &'a [T]) -> &'a T { &list[self.below(list.len())] }
}
pub fn hash_str(s: &str) -> u64 { s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)) }
