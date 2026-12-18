//! A game pad: sticks as pushes, buttons as presses. Plain numbers only, so it can be tested anywhere. Port of pad.ts.
use glam::{Vec2, vec2};
/// A stick does nothing inside this of its middle, and is right over from `OUTER` on.
pub const DEAD: f32 = 0.15;
pub const OUTER: f32 = 0.95;
pub const TRIGGER: f32 = 0.08;
/// The left stick runs from this far out.
pub const RUN: f32 = 0.86;
/// Four axes, seventeen buttons.
pub const RAW: usize = 21;
pub mod button { pub const SOUTH: usize = 0; pub const EAST: usize = 1; pub const WEST: usize = 2; pub const NORTH: usize = 3; pub const LB: usize = 4; pub const RB: usize = 5; pub const LT: usize = 6; pub const RT: usize = 7; pub const BACK: usize = 8; pub const START: usize = 9; pub const L3: usize = 10; pub const R3: usize = 11; pub const UP: usize = 12; pub const DOWN: usize = 13; pub const LEFT: usize = 14; pub const RIGHT: usize = 15; }
/// A push with the slack taken out of the middle, round the whole circle, so nothing snaps to an axis.
pub fn radial(x: f32, y: f32) -> Vec2 { let v = vec2(x, y); let far = v.length(); if !far.is_finite() || far <= DEAD { return Vec2::ZERO; } v / far * ((far - DEAD) / (OUTER - DEAD)).min(1.0) }
fn squeeze(v: f32) -> f32 { if v > TRIGGER { ((v - TRIGGER) / (1.0 - TRIGGER)).min(1.0) } else { 0.0 } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Read { /// Right and ahead.
    pub walk: Vec2, pub run: bool, /// Right and up, -1 to 1, curved: fine near the middle.
    pub look: Vec2, pub left: f32, pub right: f32, /// Bits by button.
    pub held: u32, pub pressed: u32 }
#[derive(Default)]
pub struct Pad { pub raw: [f32; RAW], held: u32 }
impl Pad {
    pub fn read(&mut self) -> Read {
        let a = &self.raw; let l = radial(a[0], -a[1]); let r = radial(a[2], -a[3]);
        let held = (0..17).fold(0u32, |h, n| h | (((a[4 + n] > 0.5) as u32) << n));
        let pressed = held & !self.held; self.held = held;
        Read { walk: l, run: vec2(a[0], a[1]).length() >= RUN, look: r * r.length().powf(0.7), left: squeeze(a[4 + button::LT]), right: squeeze(a[4 + button::RT]), held, pressed }
    }
    pub fn gone(&mut self) { self.held = 0; self.raw = [0.0; RAW]; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slack_is_still_and_the_rim_is_full() { assert_eq!(radial(0.1, 0.1), Vec2::ZERO); assert!((radial(0.0, 0.96).y - 1.0).abs() < 1e-5); assert_eq!(radial(f32::NAN, 0.0), Vec2::ZERO); let v = radial(0.5, 0.5); assert!((v.x - v.y).abs() < 1e-6 && v.x > 0.0); }
    #[test]
    fn a_press_is_told_once() { let mut p = Pad::default(); p.raw[4] = 1.0; assert_eq!(p.read().pressed, 1); assert_eq!(p.read().pressed, 0); assert_eq!(p.read().held, 1); p.raw[4] = 0.0; p.read(); p.raw[4] = 1.0; assert_eq!(p.read().pressed, 1); }
}
