//! Fire that spreads. A burning thing has heat and fuel: it lights what is wooden and near (further down the wind, less in
//! rain, never under water), and when its fuel is gone the thing is gone with it. Kit parts, trees and brush, dry grass and
//! village huts all burn. A lit torch swung at wood, a fire arrow, lightning and a camp fire too near something wooden start one.
//!
//! `Blaze` is the rules with nothing else in them (tested alone); the functions under it are where it meets the game.
use crate::{event::*, game::Game, ids::*, input::Difficulty, kit, math::*};
use glam::{IVec3, Vec2, Vec3, vec3};
use serde::{Deserialize, Serialize};

mod world;
#[cfg(test)]
mod tests;
pub use world::{beat, douse, ignite, tick, wooden};

/// The most things alight at once, and the most of them that are only grass or brush.
pub const MOST: usize = 40;
pub const SMALL: usize = 14;
/// How far a flame reaches for the next thing, metres: a plank's neighbour, not the plank past a gap.
pub const REACH: f32 = 2.2;
/// How often catching is tried, seconds.
const SLOW: f32 = 0.5;
/// Seconds a full flame takes, about, to light one more thing of those in its reach, at the usual pace: a fire doubles
/// in that time while there is wood about it, which is long enough to beat it out if it is seen to at once.
const CATCH: f32 = 12.0;

/// What is burning.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum What {
    /// A part of what is built: the structure, the cell, what it is.
    Part { of: u32, cell: IVec3, id: PartId },
    /// A tree or a bush, by the key of where it stands.
    Growth(u64),
    /// A hut of a village: which village, which of its props.
    Hut { village: u32, prop: u16 },
    /// Dry grass and low brush: gone when it has burnt.
    Grass(u64),
}
impl What {
    pub fn small(&self) -> bool { matches!(self, What::Grass(_)) }
}
/// Something that could catch.
#[derive(Clone, Copy, Debug)]
pub struct Thing { pub pos: Vec3, pub what: What, /// Seconds it burns.
    pub fuel: f32, /// How big its flames are, metres across.
    pub size: f32, /// How readily it catches: 1 a dry plank.
    pub quick: f32 }
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Flame { pub pos: Vec3, pub what: What, /// 0 just caught to 1 in full flame.
    pub heat: f32, pub fuel: f32, pub size: f32 }
/// The weather a fire burns in.
#[derive(Clone, Copy, Debug)]
pub struct Air { /// m/s, as `Weather::wind`.
    pub wind: Vec2, pub rain: f32, /// How fast it spreads against the usual: slower on Easy.
    pub pace: f32 }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Blaze {
    pub flames: Vec<Flame>,
    /// Growth burnt to nothing, by key: it does not catch again (the newest few thousand).
    pub burnt: Vec<u64>,
    #[serde(skip)] slow: f32,
    /// Seconds until the next line of news of each kind may be said: built, growth, hut.
    #[serde(skip)] pub(crate) told: [f32; 3],
    #[serde(skip)] pub(crate) sting: f32,
    #[serde(skip)] pub(crate) crackle: f32,
    #[serde(skip)] pub(crate) turn: usize,
    /// What caught since this was last emptied: for whoever tells of it.
    #[serde(skip)] pub fresh: Vec<Flame>,
    #[serde(skip)] pub(crate) near: Vec<Thing>,
    #[serde(skip)] pub(crate) grown: world::Grown,
}
impl Blaze {
    pub fn alight(&self, w: &What) -> bool { self.flames.iter().any(|f| f.what == *w) }
    fn spent(&self, w: &What) -> bool { match w { What::Growth(k) | What::Grass(k) => self.burnt.contains(k), _ => false } }
    /// Sets a thing alight, if there is room and it is not burning or burnt already.
    pub fn light(&mut self, t: Thing, heat: f32) -> bool {
        if !t.pos.is_finite() || !(t.fuel > 0.0) || self.flames.len() >= MOST || self.alight(&t.what) || self.spent(&t.what) { return false; }
        if t.what.small() && self.flames.iter().filter(|f| f.what.small()).count() >= SMALL { return false; }
        let f = Flame { pos: t.pos, what: t.what, heat: heat.clamp(0.05, 1.0), fuel: t.fuel.min(600.0), size: t.size.clamp(0.2, 4.0) };
        self.flames.push(f); self.fresh.push(f); true
    }
    /// The nearest flame to a point within `r`, and how far.
    pub fn nearest(&self, p: Vec3, r: f32) -> Option<(usize, f32)> {
        self.flames.iter().enumerate().map(|(n, f)| (n, f.pos.distance(p))).filter(|x| x.1 <= r).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Knocks the heat out of what burns within `r` of `p` by `by` (1 puts anything out). True if anything was there.
    pub fn cool(&mut self, p: Vec3, r: f32, by: f32) -> bool {
        let mut any = false;
        for f in &mut self.flames { if f.pos.distance(p) <= r + f.size * 0.5 { f.heat -= by; any = true; } }
        self.flames.retain(|f| f.heat > 0.0);
        any
    }
    /// Burns everything on by `dt`. `near` says what could catch about a point; `wet` whether a point is under water.
    /// What burnt right out goes in `done`: it is the caller's to take out of the world.
    pub fn step(&mut self, dt: f32, air: &Air, rng: &mut Rng, near: &mut dyn FnMut(Vec3, f32, &mut Vec<Thing>), wet: &dyn Fn(Vec3) -> bool, done: &mut Vec<Flame>) {
        if !(dt > 0.0) || !dt.is_finite() { return; }
        let dt = dt.min(0.25);
        let rain = if air.rain.is_finite() { air.rain.clamp(0.0, 1.0) } else { 0.0 };
        let mut n = 0;
        while n < self.flames.len() {
            let f = &mut self.flames[n];
            if !f.pos.is_finite() || wet(f.pos) { self.flames.swap_remove(n); continue; }
            // Rain beats it down faster than it can build; a drizzle only slows it.
            f.heat = (f.heat + dt * (0.3 - 0.55 * rain)).min(1.0);
            f.fuel -= dt * f.heat.max(0.0) * (1.0 - 0.5 * rain);
            if f.heat <= 0.0 { self.flames.swap_remove(n); continue; }
            if f.fuel <= 0.0 { let f = self.flames.swap_remove(n); self.forget(f.what); done.push(f); continue; }
            n += 1;
        }
        self.slow -= dt;
        if self.slow > 0.0 { return; }
        self.slow += SLOW;
        if self.slow <= 0.0 { self.slow = SLOW; }
        if rain > 0.5 { return; }
        let wind = if air.wind.is_finite() { air.wind.clamp_length_max(20.0) } else { Vec2::ZERO };
        let lean = vec3(wind.x, 0.0, wind.y) * 0.07;
        let pace = air.pace.clamp(0.0, 4.0) * (1.0 - rain * 1.6).max(0.0) * (1.0 + wind.length() * 0.05);
        let mut list = std::mem::take(&mut self.near);
        for k in 0..self.flames.len() {
            let f = self.flames[k];
            if f.heat < 0.6 { continue; }
            list.clear();
            near(f.pos + lean, REACH + f.size * 0.25, &mut list);
            let many = list.iter().filter(|t| !self.alight(&t.what) && !self.spent(&t.what)).count().max(1) as f32;
            for t in &list {
                if self.flames.len() >= MOST { break; }
                let p = SLOW / CATCH * t.quick * pace * f.heat / many;
                if p > 0.0 && rng.chance(p) { self.light(*t, 0.15); }
            }
        }
        self.near = list;
    }
    fn forget(&mut self, w: What) {
        if let What::Growth(k) | What::Grass(k) = w { if self.burnt.len() >= 3000 { self.burnt.drain(..500); } self.burnt.push(k); }
    }
    /// What gives light: where, and how far.
    pub fn lights(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ { self.flames.iter().map(|f| (f.pos + Vec3::Y * 0.8, (5.0 + 7.0 * f.heat) * f.size.clamp(0.6, 1.6))) }
}
/// How fast a fire spreads, by how hard the game is.
pub fn pace(d: Difficulty) -> f32 { match d { Difficulty::Easy => 0.4, Difficulty::Hard => 1.4, _ => 1.0 } }
/// The key of a place: the same for the same growth every time.
pub fn key(p: Vec3) -> u64 { let (x, z) = ((p.x * 4.0).round() as i64, (p.z * 4.0).round() as i64); (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (z as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) }
/// Where a part's flames stand, in its structure's own metres.
pub fn seat(cell: IVec3, turn: u8, id: PartId) -> Vec3 {
    let foot = vec3((cell.x as f32 + 0.5) * kit::CELL, cell.y as f32 * kit::RISE, (cell.z as f32 + 0.5) * kit::CELL);
    match kit::spec(id).slot {
        kit::Slot::Edge => foot + [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z][(turn % 4) as usize] * (kit::CELL * 0.5) + Vec3::Y * 1.1,
        kit::Slot::Fill => foot + Vec3::Y * 0.6,
        kit::Slot::Floor => foot,
    }
}
#[allow(dead_code)]
fn _e(_: &Events) {}
