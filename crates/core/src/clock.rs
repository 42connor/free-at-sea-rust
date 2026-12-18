//! The turning day: real seconds each part takes, and how far through it is. 0 dawn, 0.6 dusk, 0.72 night, 0.93 first light.
use serde::{Deserialize, Serialize};
pub const DUSK: f32 = 0.6;
pub const NIGHT: f32 = 0.72;
pub const DAWN: f32 = 0.93;
/// from, to, real seconds. Longer than the TypeScript game's 326 s day: there is more to do in each now.
pub const DAY_PARTS: [(f32, f32, f32); 4] = [(0.0, DUSK, 300.0), (DUSK, NIGHT, 70.0), (NIGHT, DAWN, 150.0), (DAWN, 1.0, 30.0)];
pub fn day_length() -> f32 { DAY_PARTS.iter().map(|p| p.2).sum() }
pub const MOON_EVERY: u32 = 4;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Clock { pub day: u32, /// 0 up to 1 through the day.
    pub at: f32 }
impl Default for Clock { fn default() -> Self { Self { day: 1, at: 0.04 } } }
impl Clock {
    /// Moves on by `dt` real seconds; true if a new day began.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !(self.at >= 0.0 && self.at < 1.0) { self.at = 0.0; }
        let mut left = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let days = (left / day_length()).floor();
        let mut turned = days > 0.0;
        self.day = self.day.saturating_add(days as u32);
        left -= days * day_length();
        while left > 0.0 {
            let p = DAY_PARTS.iter().find(|p| self.at >= p.0 && self.at < p.1).unwrap_or(&DAY_PARTS[0]);
            let rate = (p.1 - p.0) / p.2;
            let room = (p.1 - self.at) / rate;
            if left < room { self.at += left * rate; break; }
            self.at = p.1; left -= room;
            if self.at >= 1.0 - 1e-6 { self.at = 0.0; self.day = self.day.saturating_add(1); turned = true; }
        }
        turned
    }
    pub fn is_night(&self) -> bool { self.at >= NIGHT && self.at < DAWN }
    pub fn is_dark(&self) -> bool { self.at >= 0.68 && self.at < DAWN }
    /// 0 by day to 1 in the dark.
    pub fn night(&self) -> f32 { use crate::math::smoothstep as s; s(DUSK + 0.04, NIGHT, self.at) * (1.0 - s(DAWN - 0.03, 0.97, self.at)) }
    pub fn full_moon(&self) -> bool { self.day % MOON_EVERY == 0 }
    pub fn phase(&self) -> &'static str { match self.at { a if a < 0.12 => "Morning", a if a < 0.4 => "Day", a if a < DUSK => "Afternoon", a if a < NIGHT => "Dusk", a if a < DAWN => "Night", _ => "Dawn" } }
    /// Real seconds until a point of the day next comes round.
    pub fn until(&self, to: f32) -> f32 { let into = |c: f32| DAY_PARTS.iter().map(|p| p.2 * ((c.min(p.1) - p.0).max(0.0) / (p.1 - p.0))).sum::<f32>(); let d = into(to) - into(self.at); if d >= 0.0 { d } else { d + day_length() } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_day_takes_its_length_however_it_is_stepped() {
        for dt in [1.0 / 60.0, 0.25, 7.0, 130.0] {
            let mut c = Clock { day: 1, at: 0.0 };
            let (mut spent, mut was) = (0.0, 0.0);
            while !c.tick(dt) { assert!(c.at >= was && c.at < 1.0); was = c.at; spent += dt; }
            assert!((spent + dt - day_length()).abs() < dt + 2.0, "{dt}: {spent}");
            assert_eq!(c.day, 2);
        }
        let mut c = Clock::default();
        assert!(c.tick(day_length() * 10.0) && c.day == 11 && (c.at - 0.04).abs() < 1e-3);
    }
    #[test]
    fn strange_times_do_no_harm() {
        for at in [1.0, 5.0, -1.0, f32::NAN] { for dt in [f32::NAN, f32::INFINITY, -4.0, 0.1, 1e12] { let mut c = Clock { day: u32::MAX, at }; c.tick(dt); assert!(c.at >= 0.0 && c.at < 1.0); } }
    }
    #[test]
    fn until_says_when_it_comes() {
        for (from, to) in [(0.1, NIGHT), (0.8, 0.0), (0.5, 0.4), (0.95, DAWN)] {
            let mut c = Clock { day: 3, at: from };
            c.tick(c.until(to));
            let off = (c.at - to).abs();
            assert!(off.min(1.0 - off) < 1e-3, "{from} to {to}: {}", c.at);
        }
    }
    #[test]
    fn it_is_dark_at_night_only() {
        let night = |at| Clock { day: 1, at }.night();
        assert_eq!((night(0.0), night(0.3), night(DUSK), night(NIGHT), night(0.89), night(0.99)), (0.0, 0.0, 0.0, 1.0, 1.0, 0.0));
        for n in 0..10_000 { assert!((night(n as f32 / 1e4) - night((n + 1) as f32 / 1e4)).abs() < 0.005); }
    }
}
