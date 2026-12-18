//! The atlas: every sea, its land, light, water, weather and life, laid out from a seed.
//! Port of biomes.ts + atlas.ts, with distances in metres on a tighter map: seas are SEA_APART apart, land within LAND_REACH of a middle.
//! What each sea is, is in `seas/spec.rs`; where they lie, `seas/layout.rs`; the turning day's light, `seas/light.rs`.
use crate::{ids::*, math::*, weather::Kind};
use glam::{Vec2, Vec3, vec2};
mod layout;
mod light;
mod spec;
#[cfg(test)]
mod tests;
pub use light::{Light, light_at};
pub const SEA_APART: f32 = 3000.0;
pub const LAND_REACH: f32 = 950.0;
pub const BORDER: f32 = 700.0;
/// The radius of the maelstrom's still eye.
pub const EYE: f32 = 350.0;
/// How near its middle a mythical sea counts as found; the graveyard, well into its fog; the maelstrom, in its eye.
const FOUND: f32 = 1150.0;
const FOG_FOUND: f32 = 900.0;
const EYE_FOUND: f32 = 300.0;
/// How far out a standing storm or a dead calm holds, where no other sea comes first.
const HELD: f32 = 1800.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family { Lagoon, HighSeas, North }
#[derive(Clone, Debug)]
pub struct SeaSpec {
    pub id: SeaId, pub label: &'static str, pub mythical: bool, pub family: Family,
    pub land: &'static str, pub yields: &'static str, pub hazards: &'static str, pub landmark: &'static str,
    /// What a traveller needs to live there or get there, for the chart ("Cold: the kelp-cloth suit and an ice hull"); "" for nothing.
    pub needs: &'static str,
    /// How a mythical sea is found, in a line.
    pub found: &'static str,
    pub climate: Climate, pub village: Option<VillageStyle>, pub renown: u32, pub start: bool,
}
/// What is felt at a point: blended across borders. The colours are tints: `light_at` multiplies the day's own by them
/// (`night_deep` is the water's by night).
#[derive(Clone, Copy, Debug)]
pub struct Climate {
    pub calm: f32, pub zenith: Vec3, pub horizon: Vec3, pub sun: Vec3, pub deep: Vec3, pub night_deep: Vec3,
    pub fish: f32, pub mine: f32, pub crops: f32, pub storms: f32, pub light: f32, pub mist: f32, pub murk: f32, pub glow: f32,
    /// 0 warm to 1 killing cold.
    pub cold: f32,
}
impl Default for Climate { fn default() -> Self { spec::HIGH } }
impl Climate {
    const NONE: Self = Self { calm: 0.0, zenith: Vec3::ZERO, horizon: Vec3::ZERO, sun: Vec3::ZERO, deep: Vec3::ZERO, night_deep: Vec3::ZERO, fish: 0.0, mine: 0.0, crops: 0.0, storms: 0.0, light: 0.0, mist: 0.0, murk: 0.0, glow: 0.0, cold: 0.0 };
    /// Adds `w` of another's.
    fn add(&mut self, o: &Self, w: f32) {
        self.zenith += o.zenith * w; self.horizon += o.horizon * w; self.sun += o.sun * w; self.deep += o.deep * w; self.night_deep += o.night_deep * w;
        self.calm += o.calm * w; self.fish += o.fish * w; self.mine += o.mine * w; self.crops += o.crops * w; self.storms += o.storms * w;
        self.light += o.light * w; self.mist += o.mist * w; self.murk += o.murk * w; self.glow += o.glow * w; self.cold += o.cold * w;
    }
}
#[derive(Clone, Debug)]
pub struct Atlas { pub seed: u64, /// Middles, world metres. The home sea's is the origin and comes first, the rest by how far off they are.
    pub seas: Vec<(SeaId, Vec2)>, pub home: SeaId }
impl Atlas {
    /// The same seed and home give the same seas in the same places on every machine.
    pub fn new(seed: u64, home: SeaId) -> Self { Self { seed, seas: layout::lay(seed, home), home } }
    /// The sea whose middle is nearest, that middle, how far off it is, and how much further the next nearest is.
    fn nearest(&self, x: f32, z: f32) -> (SeaId, Vec2, f32, f32) {
        let p = point(x, z);
        let (mut id, mut mid, mut a, mut b) = (self.home, Vec2::ZERO, f32::MAX, f32::MAX);
        for &(s, m) in &self.seas {
            let d = m.distance_squared(p);
            if d < a { b = a; a = d; id = s; mid = m; } else if d < b { b = d; }
        }
        let far = a.sqrt();
        (id, mid, far, b.sqrt() - far)
    }
    pub fn at(&self, x: f32, z: f32) -> SeaId { self.nearest(x, z).0 }
    /// What is felt at a point: the nearest sea's climate, and near a border a share of every other's whose middle is
    /// less than BORDER further off. `night` (0 to 1) brings on the water's own glow.
    pub fn climate(&self, x: f32, z: f32, night: f32) -> Climate {
        let p = point(x, z);
        let first = self.seas.iter().map(|s| s.1.distance_squared(p)).fold(f32::MAX, f32::min).sqrt();
        let reach = (first + BORDER) * (first + BORDER);
        let (mut sum, mut total) = (Climate::NONE, 0.0);
        for &(id, m) in &self.seas {
            let d2 = m.distance_squared(p);
            if d2 >= reach { continue; }
            let d = d2.sqrt();
            let w = 1.0 - smoothstep(0.0, BORDER, d - first);
            let c = spec::climate(id);
            sum.add(c, w);
            total += w;
            // The water in the eye of the standing storm is nearly flat.
            if id == SeaId::Maelstrom { sum.calm -= c.calm * w * 0.88 * (1.0 - smoothstep(EYE * 0.6, EYE * 1.15, d)); }
        }
        if total <= 0.0 { return *spec::climate(self.home); }
        let mut c = Climate::NONE;
        c.add(&sum, 1.0 / total);
        c.glow *= if night.is_finite() { night.clamp(0.0, 1.0) } else { 0.0 };
        c
    }
    pub fn middle(&self, id: SeaId) -> Option<Vec2> { self.seas.iter().find(|s| s.0 == id).map(|s| s.1) }
    /// The weather a sea keeps whatever the sky does elsewhere: the lake's calm, the becalmed graveyard, the storm that
    /// never leaves and its still eye.
    pub fn held_weather(&self, x: f32, z: f32) -> Option<Kind> {
        let (id, _, far, _) = self.nearest(x, z);
        match id {
            SeaId::Lake if far < LAND_REACH => Some(Kind::Clear),
            SeaId::Graveyard if far < HELD => Some(Kind::Clear),
            SeaId::Maelstrom if far < HELD => Some(if far < EYE { Kind::Clear } else { Kind::Storm }),
            _ => None,
        }
    }
    /// The maelstrom's turn, m/s: fastest half way out and drawing inward, nothing in its eye or at its border.
    pub fn current(&self, x: f32, z: f32) -> Vec2 {
        let (id, m, far, _) = self.nearest(x, z);
        if id != SeaId::Maelstrom || far < 1.0 { return Vec2::ZERO; }
        let out = (point(x, z) - m) / far;
        let ring = smoothstep(EYE * 0.8, EYE * 1.6, far) * (1.0 - smoothstep(950.0, 1350.0, far));
        (vec2(-out.y, out.x) * 4.5 - out * 1.2) * ring
    }
    /// The share of its way a hull keeps: the graveyard's weed takes most of it, thickest at its middle.
    pub fn weed(&self, x: f32, z: f32) -> f32 {
        let (id, _, far, _) = self.nearest(x, z);
        if id == SeaId::Graveyard { lerp(0.45, 1.0, smoothstep(550.0, 1300.0, far)) } else { 1.0 }
    }
    /// The sea just come into, if it is not yet known and shows itself now (night, moon, fog, storm, far).
    pub fn entered(&self, x: f32, z: f32, known: &[SeaId], night: f32, full_moon: bool) -> Option<SeaId> {
        let (id, _, far, clear) = self.nearest(x, z);
        if known.contains(&id) { return None; }
        let shown = match id {
            // By night the sea lights up.
            SeaId::Glow => far < FOUND && night > 0.5,
            // Its spires shine under a full moon.
            SeaId::Cathedral => far < FOUND && night > 0.5 && full_moon,
            // Well into the fog bank that hides it.
            SeaId::Graveyard => far < FOG_FOUND,
            // Through the storm, to its eye.
            SeaId::Maelstrom => far < EYE_FOUND,
            SeaId::Drift | SeaId::Drowned => far < FOUND,
            // A sea on every chart: once well over its border.
            _ => clear > BORDER * 0.5,
        };
        shown.then_some(id)
    }
}
/// A point that is a number, whatever was asked.
fn point(x: f32, z: f32) -> Vec2 { let f = |v: f32| if v.is_finite() { v.clamp(-1e7, 1e7) } else { 0.0 }; vec2(f(x), f(z)) }
pub fn spec(id: SeaId) -> SeaSpec { spec::of(id) }
