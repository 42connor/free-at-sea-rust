//! The weather: clear, windy or storm, held for a while and eased from one to the next.
use crate::math::{Rng, ease, lerp, wrap};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind { Clear, Windy, Storm }
impl Kind { pub fn name(self) -> &'static str { match self { Kind::Clear => "Clear", Kind::Windy => "Windy", Kind::Storm => "Storm" } } }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Weather {
    pub kind: Kind,
    /// Seconds left of it.
    pub left: f32,
    /// 0 calm to 1 a storm's heart, eased.
    pub rough: f32,
    pub overcast: f32,
    pub rain: f32,
    /// Where the wind blows TO, radians.
    pub wind_yaw: f32,
    /// Lightning: how bright now, and seconds to the next.
    pub flash: f32,
    pub next_flash: f32,
    /// Set the frame lightning strikes: how far off, metres.
    #[serde(skip)]
    pub struck: Option<f32>,
    pub rng: Rng,
    /// How fast the wind is veering, radians a second, and how it gusts about its strength (-1 to 1 or so).
    #[serde(default)]
    pub veer: f32,
    #[serde(default)]
    pub gust: f32,
    /// Seconds to the second pulse of a strike; 0 for none.
    #[serde(default)]
    pub again: f32,
}
impl Weather {
    pub fn new(seed: u64) -> Self { Self { kind: Kind::Clear, left: 420.0, rough: 0.0, overcast: 0.0, rain: 0.0, wind_yaw: 0.34, flash: 0.0, next_flash: 8.0, struck: None, rng: Rng::new(seed ^ 0x57ea), veer: 0.0, gust: 0.0, again: 0.0 } }
    pub fn set(&mut self, kind: Kind, seconds: f32) { self.kind = kind; self.left = seconds; }
    /// `storms`: how stormy the sea here is: about the share of the time it storms (0..1), none at all at 0. `held`: the
    /// weather a sea keeps whatever the sky does; `kind` is that while it lasts, and goes over into the sky's own after.
    pub fn tick(&mut self, dt: f32, storms: f32, held: Option<Kind>) {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let storms = if storms.is_finite() { storms.clamp(0.0, 1.0) } else { 0.0 };
        self.left = if self.left.is_finite() { self.left - dt } else { 0.0 };
        match held {
            Some(kind) => { self.kind = kind; self.left = self.left.max(30.0); }
            // A storm does not follow a traveller far into a sea that has none.
            None if self.kind == Kind::Storm && storms < 0.02 => self.left = self.left.min(15.0),
            None => {}
        }
        if self.left <= 0.0 { self.turn(storms); }
        let (rough, over, rain) = match self.kind { Kind::Clear => (0.0, 0.0, 0.0), Kind::Windy => (0.4, 0.35, 0.0), Kind::Storm => (1.0, 1.0, 1.0) };
        self.rough += (rough - self.rough) * ease(dt, 14.0);
        self.overcast += (over - self.overcast) * ease(dt, 12.0);
        self.rain += (rain * ((self.overcast - 0.6) / 0.4).clamp(0.0, 1.0) - self.rain) * ease(dt, 6.0);
        // The wind wanders: the same however finely time is cut.
        let kick = dt.min(1.0).sqrt();
        self.veer += (self.rng.f() - 0.5) * 0.0035 * kick - self.veer * ease(dt, 60.0);
        self.gust += (self.rng.f() - 0.5) * 1.6 * kick - self.gust * ease(dt, 5.0);
        self.wind_yaw = wrap(self.wind_yaw + self.veer * dt);
        self.flash = (self.flash - dt * 3.5).max(0.0);
        self.struck = None;
        if self.again > 0.0 { self.again -= dt; if self.again <= 0.0 { self.again = 0.0; self.flash = self.flash.max(0.7); } }
        if self.rough > 0.7 {
            self.next_flash -= dt;
            if self.next_flash <= 0.0 {
                self.flash = 1.0;
                self.next_flash = self.rng.range(4.0, 16.0);
                self.struck = Some(self.rng.range(200.0, 4000.0));
                // Most flicker.
                if self.rng.chance(0.6) { self.again = self.rng.range(0.12, 0.3); }
            }
        }
    }
    /// What comes next, and for how long. Wind always comes before a storm and after it: there is time to see it coming.
    fn turn(&mut self, storms: f32) {
        let (wind, storm) = (lerp(130.0, 40.0, storms), lerp(110.0, 200.0, storms));
        // The chance that a windy spell breaks into a storm, and so how many storms come one after another.
        let come = if storms > 0.0 { 0.3 + 0.6 * storms } else { 0.0 };
        let many = come / (1.0 - come);
        // The clear spells are as long as makes storms their share of the time.
        let clear = if storms > 0.0 { (many * storm * (1.0 / storms - 1.0) - wind * (1.0 + many)).clamp(20.0, 1200.0) } else { 600.0 };
        let (next, about) = match self.kind {
            Kind::Windy if self.rng.chance(come) => (Kind::Storm, storm),
            Kind::Windy => (Kind::Clear, clear),
            Kind::Clear | Kind::Storm => (Kind::Windy, wind),
        };
        let left = about * self.rng.range(0.7, 1.3);
        self.set(next, left);
    }
    /// Metres a second over the sea, gusts and all.
    pub fn wind(&self) -> Vec2 { vec2(self.wind_yaw.cos(), self.wind_yaw.sin()) * (3.0 + 17.0 * self.rough) * (1.0 + 0.15 * self.gust.clamp(-1.0, 1.0)) }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// The share of a long time that it storms.
    fn stormy(storms: f32, held: Option<Kind>) -> f32 {
        let mut n = 0;
        for seed in 0..8 { let mut w = Weather::new(seed); for _ in 0..200_000 { w.tick(0.25, storms, held); if w.kind == Kind::Storm { n += 1; } } }
        n as f32 / 1_600_000.0
    }
    #[test]
    fn it_storms_as_often_as_the_sea_is_stormy() {
        assert_eq!(stormy(0.0, None), 0.0);
        for s in [0.08, 0.15, 0.25, 0.45] { let got = stormy(s, None); assert!((got / s - 1.0).abs() < 0.3, "{s}: {got}"); }
        assert!(stormy(0.9, None) > 0.5);
        assert_eq!(stormy(0.9, Some(Kind::Clear)), 0.0);
        assert_eq!(stormy(0.0, Some(Kind::Storm)), 1.0);
    }
    #[test]
    fn everything_stays_in_range_and_nothing_jumps() {
        for dt in [1.0 / 60.0, 0.25, 30.0] {
            let mut w = Weather::new(3);
            let mut struck = 0;
            for n in 0..120_000 {
                let (rough, over, rain, kind) = (w.rough, w.overcast, w.rain, w.kind);
                let held = match n / 20_000 { 2 => Some(Kind::Storm), 4 => Some(Kind::Clear), _ => None };
                w.tick(dt, 0.6, held);
                for v in [w.rough, w.overcast, w.rain, w.flash] { assert!((0.0..=1.0).contains(&v)); }
                if dt < 0.1 { for (a, b) in [(rough, w.rough), (over, w.overcast), (rain, w.rain)] { assert!((a - b).abs() < 0.005); } }
                if held.is_none() && n % 20_000 != 0 { assert!(kind == w.kind || kind == Kind::Windy || w.kind == Kind::Windy, "{kind:?} straight to {:?}", w.kind); }
                assert!(w.wind_yaw.abs() <= 3.15 && (2.0..24.0).contains(&w.wind().length()) && w.veer.abs() < 0.05);
                if let Some(far) = w.struck { struck += 1; assert!(w.rough > 0.7 && (200.0..4000.0).contains(&far)); }
            }
            assert!(struck > 5);
        }
    }
    #[test]
    fn a_storm_is_left_behind_in_a_quiet_sea() {
        let mut w = Weather::new(1);
        w.set(Kind::Storm, 500.0);
        for _ in 0..400 { w.tick(0.25, 0.0, None); }
        assert!(w.kind != Kind::Storm && w.rain < 0.05, "{w:?}");
        w.tick(f32::NAN, f32::NAN, None);
        assert!(w.rough.is_finite() && w.left.is_finite());
    }
}
