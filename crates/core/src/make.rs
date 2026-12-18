//! Making (owner: MAKING): what is refined and what is built of it. `BOOK` is the recipe book, one plain table; `MELTS`
//! what the smelter does; `Making` what is kept of both (the smelters' loads, the knacks made). The benches in reach
//! decide what may be made: by hand anywhere, at the workbench (wood and stone), at the crafting table (metal, glass,
//! machines), and on the stove (food). The game's own file only calls in here: every rule of making is in this one.
use crate::{body::{Fit, Mode}, event::{Cue, Event, Events, Tone}, game::Game, ids::{FindKind, PartId, Tool}, items::{Item, Stock, bill_text, pay}, kit::{self, BarSlot, CELL, RISE, Structure, Works}, land::Ground, math::Rng, view::Prompt};
use glam::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};
#[cfg(test)]
mod tests;

/// Where a thing is made. Each does all the one before it does; the stove is its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Bench { Hand, Workbench, Craftbench, Stove }
impl Bench {
    pub const ALL: [Bench; 4] = [Bench::Hand, Bench::Workbench, Bench::Craftbench, Bench::Stove];
    pub fn name(self) -> &'static str { match self { Bench::Hand => "By hand", Bench::Workbench => "Workbench", Bench::Craftbench => "Crafting table", Bench::Stove => "Stove" } }
    /// Said of what cannot be made for want of it.
    pub fn needs(self) -> &'static str { match self { Bench::Hand => "", Bench::Workbench => "Needs a workbench", Bench::Craftbench => "Needs a crafting table", Bench::Stove => "Needs a stove" } }
    pub fn part(self) -> Option<PartId> { match self { Bench::Hand => None, Bench::Workbench => Some(PartId::Workbench), Bench::Craftbench => Some(PartId::Craftbench), Bench::Stove => Some(PartId::Stove) } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind { Tool, Weapon, Gear, Fitting, Part, Stuff, Food }
impl Kind {
    pub const ALL: [Kind; 7] = [Kind::Tool, Kind::Weapon, Kind::Gear, Kind::Fitting, Kind::Part, Kind::Stuff, Kind::Food];
    pub fn name(self) -> &'static str { match self { Kind::Tool => "Tools", Kind::Weapon => "Weapons", Kind::Gear => "Gear", Kind::Fitting => "Boat fittings", Kind::Part => "Building", Kind::Stuff => "Materials", Kind::Food => "Food and fuel" } }
    pub fn id(self) -> &'static str { match self { Kind::Tool => "tool", Kind::Weapon => "weapon", Kind::Gear => "gear", Kind::Fitting => "fitting", Kind::Part => "part", Kind::Stuff => "stuff", Kind::Food => "food" } }
}
/// What making a thing gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gain {
    /// So many of a thing, into the bag.
    Item(Item, u16),
    /// Something of the workbench's tree (a tool, gear, a boat's fitting), had at once whatever the tree asks first.
    Learn(&'static str),
    /// Something of this book's own, made once and kept: see `Making::has`.
    Knack(&'static str),
    /// A part of the kit, put in the hand to be set down; it is paid for as it is placed.
    Part(PartId),
    /// Litres of bio-fuel into the raft's tank.
    Fuel(f32),
}
#[derive(Debug)]
pub struct Recipe { pub id: &'static str, pub name: &'static str, pub kind: Kind, pub bench: Bench, pub bill: &'static [(Item, u16)], pub gain: Gain, /// One line: what it is for.
    pub what: &'static str }
impl Recipe {
    /// What it takes: a part's is the kit's own price.
    pub fn cost(&self) -> Vec<(Item, u16)> { match self.gain { Gain::Part(p) => kit::cost(p, 0), _ => self.bill.to_vec() } }
    /// Made once and kept, not by the handful.
    pub fn once(&self) -> bool { matches!(self.gain, Gain::Learn(_) | Gain::Knack(_)) }
}
const fn r(id: &'static str, name: &'static str, kind: Kind, bench: Bench, bill: &'static [(Item, u16)], gain: Gain, what: &'static str) -> Recipe { Recipe { id, name, kind, bench, bill, gain, what } }
use Bench::{Craftbench as Table, Hand, Stove, Workbench as Wb};
use Gain::{Fuel, Knack, Learn};
use Item::*;
const fn part(id: &'static str, name: &'static str, bench: Bench, p: PartId, what: &'static str) -> Recipe { r(id, name, Kind::Part, bench, &[], Gain::Part(p), what) }
const fn stuff(id: &'static str, name: &'static str, bench: Bench, bill: &'static [(Item, u16)], i: Item, n: u16, what: &'static str) -> Recipe { r(id, name, Kind::Stuff, bench, bill, Gain::Item(i, n), what) }

/// The recipe book. A row's id is what a sheet asks for by.
pub static BOOK: &[Recipe] = &[
    // ── By hand, anywhere: the first things ──
    r("knife", "Shell knife", Kind::Tool, Hand, &[(Shell, 2), (Wood, 1)], Learn("knife"), "Cuts kelp in a third of the time, and opens oysters"),
    r("torch", "Torch", Kind::Tool, Hand, &[(Wood, 1), (Kelp, 1)], Learn("torch"), "A minute and a half of light, and the Gaunts keep off it"),
    stuff("rope", "Rope", Hand, &[(Kelp, 2)], Rope, 1, "Twisted kelp: lashings, nets and rigging"),
    stuff("plank", "Planks", Hand, &[(Wood, 1)], Plank, 2, "Driftwood split square: benches, barrels and handles"),
    part("part:smelter", "Smelter", Hand, PartId::Smelter, "The furnace everything refined comes out of. Set it on your deck or ashore"),
    // ── The workbench: wood, stone and cord ──
    r("net", "Hand net", Kind::Tool, Wb, &[(Rope, 2), (Wood, 1)], Learn("net"), "Takes fish from a shoal in the water"),
    r("spear", "Fish spear", Kind::Weapon, Wb, &[(Plank, 1), (Scrap, 1), (Rope, 1)], Learn("spear"), "Fish with hardly a wait, and one good thrust turns a shark"),
    // (COMBAT) The bow and the crossbow, and what they shoot: see fight.rs.
    r("bow", "Bow", Kind::Weapon, Wb, &[(Plank, 2), (Rope, 2)], Learn("bow"), "Hold to draw, let go to loose. The longer the draw, the further it flies"),
    r("arrows", "Arrows", Kind::Weapon, Hand, &[(Wood, 1), (Stone, 1)], Gain::Item(Arrow, 4), "Four for the bow. They are taken up again where they land"),
    r("arrows-shell", "Shell-tipped arrows", Kind::Weapon, Hand, &[(Wood, 1), (Shell, 1)], Gain::Item(Arrow, 4), "Four for the bow, tipped with shell where there is no stone"),
    r("crossbow", "Crossbow", Kind::Weapon, Wb, &[(Plank, 2), (Scrap, 3), (Rope, 1)], Learn("crossbow"), "Winds itself, then shoots flat and hard at a press"),
    r("bolts", "Bolts", Kind::Weapon, Hand, &[(Scrap, 1)], Gain::Item(Bolt, 3), "Three for the crossbow. A bolt hits nearly twice as hard as an arrow"),
    r("bolts-iron", "Iron bolts", Kind::Weapon, Wb, &[(Iron, 1)], Gain::Item(Bolt, 6), "Six for the crossbow out of one bar"),
    r("pick", "Stone pick", Kind::Tool, Wb, &[(Stone, 3), (Plank, 1), (Rope, 1)], Learn("pick"), "Breaks stone, where the shovel stops"),
    // (LAND) The axe: land/reap.rs fells with it. It is not on the tree, so it is known by its name alone.
    r("axe", "Axe", Kind::Tool, Wb, &[(Wood, 2), (Stone, 2), (Rope, 1)], Knack("axe"), "Fells a tree far faster than the knife"),
    r("hammer", "Stone hammer", Kind::Tool, Wb, &[(Stone, 2), (Plank, 1), (Rope, 1)], Knack("hammer"), "Scrap plate, drums and crates come apart a quarter faster"),
    r("sieve", "Sand sieve", Kind::Tool, Wb, &[(Plank, 2), (Cloth, 1)], Knack("sieve"), "Every other spadeful of sand turns up a shell"),
    r("bucket", "Bucket", Kind::Tool, Wb, &[(Plank, 3), (Rope, 1)], Knack("bucket"), "One more sand or clay out of every dig"),
    r("rod", "Fishing rod", Kind::Tool, Wb, &[(Plank, 2), (Rope, 2), (Shell, 1)], Knack("rod"), "Empty-handed and dry, look down at the water and hold: a fish in a few seconds"),
    r("crabpot", "Crab pot", Kind::Tool, Wb, &[(Plank, 2), (Rope, 3)], Knack("crabpot"), "Hung under the raft: a fish or two in the store every dawn"),
    r("ropebag", "Rope bag", Kind::Gear, Wb, &[(Rope, 3)], Learn("ropebag"), "Carry 8 more"),
    r("boots", "Rope sandals", Kind::Gear, Wb, &[(Rope, 2), (Plank, 1)], Learn("boots"), "Walk and run a fifth faster on land and deck"),
    r("toolbelt", "Tool belt", Kind::Gear, Wb, &[(Cloth, 2), (Rope, 2)], Knack("toolbelt"), "Carry 6 more"),
    r("cloak", "Kelp-cloth cloak", Kind::Gear, Wb, &[(Cloth, 4), (Rope, 1)], Knack("cloak"), "The cold takes half as long again to get to you"),
    r("locker", "Deck locker", Kind::Fitting, Wb, &[(Plank, 4), (Rope, 1)], Learn("locker"), "Carry 4 more, and the first step to a bigger boat"),
    r("boatNet", "Trawl net", Kind::Fitting, Wb, &[(Rope, 5), (Plank, 2)], Learn("boatNet"), "Dragged behind the tug through a shoal"),
    stuff("cloth", "Kelp cloth", Wb, &[(Kelp, 3)], Cloth, 1, "Woven on a frame: sails, bags and clothes"),
    stuff("grit", "Crushed stone", Wb, &[(Stone, 1)], Sand, 2, "Stone pounded to sand, for the smelter's glass"),
    part("part:craftbench", "Crafting table", Wb, PartId::Craftbench, "The better bench: metal, glass and machines are made at it"),
    part("part:workbench", "Workbench", Hand, PartId::Workbench, "A second bench, wherever you build next"),
    part("part:barrel", "Rain barrel", Wb, PartId::Barrel, "Fresh water off the sky, with no power asked"),
    part("part:chest", "Chest", Wb, PartId::Chest, "What is stowed in one is to hand at them all"),
    part("part:table", "Table", Wb, PartId::Table, "A table and two chairs"),
    part("part:bench", "Bench", Wb, PartId::Bench, "Somewhere to sit and look at the sea"),
    part("part:planter", "Planter", Wb, PartId::Planter, "A raised bed: fruit to pick, under open sky"),
    // ── The crafting table: iron, copper, glass, plastic ──
    r("ironknife", "Iron knife", Kind::Tool, Table, &[(Iron, 2), (Plank, 1)], Knack("ironknife"), "Kelp and oysters in half the time again"),
    r("ironshovel", "Iron shovel", Kind::Tool, Table, &[(Iron, 3), (Plank, 1)], Knack("ironshovel"), "Digs two fifths faster"),
    r("ironpick", "Iron pick", Kind::Tool, Table, &[(Iron, 3), (Plank, 1)], Knack("ironpick"), "The pick bites two fifths faster"),
    r("crowbar", "Crowbar", Kind::Tool, Table, &[(Iron, 2)], Knack("crowbar"), "Scrap plate, drums and crates in half the time"),
    r("saw", "Iron saw", Kind::Tool, Table, &[(Iron, 2), (Plank, 1)], Knack("saw"), "A piece of driftwood makes three planks, not two"),
    r("bellows", "Bellows", Kind::Tool, Table, &[(Plank, 2), (Cloth, 2), (Iron, 1)], Knack("bellows"), "Every smelter works a third faster"),
    r("firebox", "Firebrick lining", Kind::Tool, Table, &[(Brick, 6)], Knack("firebox"), "Fuel in a smelter lasts half as long again"),
    r("telescope", "Telescope", Kind::Tool, Table, &[(Glass, 2), (Copper, 1)], Learn("telescope"), "Names what is at the middle of its round, from 400 m off"),
    r("lamp", "Oil lamp", Kind::Tool, Table, &[(Glass, 1), (Copper, 1), (Fish, 1)], Learn("lamp"), "Sees out the night on one fill"),
    r("lantern", "Storm lantern", Kind::Tool, Table, &[(Glass, 2), (Iron, 1), (Wire, 1)], Knack("lantern"), "The oil lamp throws its light half as far again"),
    r("compass", "Ship's compass", Kind::Tool, Table, &[(Copper, 1), (Glass, 1), (Wire, 1)], Knack("compass"), "The strip at the top shows every village you have found, however far, and your boats from 2 km"),
    r("handcart", "Hand cart", Kind::Gear, Table, &[(Plank, 4), (Cog, 1), (Iron, 2)], Knack("handcart"), "Carry 10 more"),
    r("mask", "Glass mask", Kind::Gear, Table, &[(Glass, 1), (Plastic, 1), (Rope, 1)], Learn("mask"), "8 seconds more breath"),
    r("fins", "Moulded fins", Kind::Gear, Table, &[(Plastic, 3), (Rope, 1)], Learn("fins"), "Swim a quarter faster"),
    r("wetsuit", "Kelp-cloth suit", Kind::Gear, Table, &[(Cloth, 4), (Plastic, 1)], Learn("wetsuit"), "Cold water takes three times as long to chill you"),
    r("belt", "Weight belt", Kind::Gear, Table, &[(Iron, 2), (Rope, 1)], Learn("belt"), "Go down half as fast again"),
    r("vest", "Plate vest", Kind::Gear, Table, &[(Iron, 3), (Cloth, 1)], Learn("vest"), "Takes two bites that would have cost a life"),
    r("helmet", "Iron helmet", Kind::Gear, Table, &[(Iron, 2), (Cloth, 1)], Learn("helmet"), "Takes one blow that would have cost a life"),
    r("greaves", "Shin plates", Kind::Gear, Table, &[(Iron, 2), (Rope, 1)], Learn("greaves"), "Take one blow that would have cost a life"),
    r("boatLamp", "Bow lamp", Kind::Fitting, Table, &[(Glass, 1), (Copper, 1), (Wire, 1)], Learn("boatLamp"), "A light on your boat's bow after dark"),
    r("boatArm", "Crane arm", Kind::Fitting, Table, &[(Iron, 3), (Cog, 2), (Rope, 1)], Learn("boatArm"), "Lifts what lies under or beside the tug"),
    r("engine", "Tuned engine", Kind::Fitting, Table, &[(Cog, 3), (Iron, 2), (Copper, 1)], Learn("engine"), "The tug is a fifth faster, and burns a fifth more"),
    r("icehull", "Ice-strengthened hull", Kind::Fitting, Table, &[(Iron, 8), (Plank, 2)], Learn("icehull"), "Your boat can work through ice"),
    stuff("cog", "Gears", Table, &[(Iron, 1)], Cog, 2, "Cut from iron: what turns in every machine"),
    stuff("wire", "Wire", Table, &[(Copper, 1)], Wire, 2, "Copper drawn thin: lamps, compasses and circuits"),
    stuff("circuit", "Circuit", Table, &[(Wire, 2), (Plastic, 1), (Glass, 1)], Circuit, 1, "Wire on a plastic board. Villages pay well for one"),
    r("biofuel", "Bio-fuel", Kind::Food, Table, &[(Charcoal, 1), (Kelp, 3)], Fuel(20.0), "20 litres into your raft's tank"),
    part("part:stove", "Stove", Table, PartId::Stove, "Cooks fish and stew, and warms whoever stands by"),
    part("part:signal", "Signal fire", Table, PartId::Signal, "Burns from dusk: a light seen from far off that the Gaunts keep well away from"),
    part("part:brickwall", "Brick wall", Table, PartId::Brickwall, "A wall of fired brick, red or whitewashed"),
    part("part:ironrail", "Iron rail", Table, PartId::Ironrail, "Wrought bars between cast posts"),
    part("part:pane", "Glass pane", Table, PartId::Pane, "A storey of glass to see through, above the water"),
    part("part:glassblock", "Glass block", Table, PartId::Glassblock, "Solid wall that lets the light through"),
    part("part:glassfloor", "Glass floor", Table, PartId::Glassfloor, "A floor to stand on and see the sea under"),
    part("part:lamp", "Lamp post", Table, PartId::Lamp, "Lit after dark while there is charge"),
    // ── The stove ──
    r("cookedfish", "Cooked fish", Kind::Food, Stove, &[(Fish, 1)], Gain::Item(CookedFish, 1), "Feeds nearly twice what raw fish does"),
    r("stew", "Fish stew", Kind::Food, Stove, &[(CookedFish, 1), (Fruit, 1), (Kelp, 1)], Gain::Item(Stew, 1), "A whole day's eating in one bowl"),
];
pub fn recipe(id: &str) -> Option<&'static Recipe> { BOOK.iter().find(|r| r.id == id) }

/// What the smelter makes of a thing: how many go in at a time, the seconds it takes, and what comes out with what
/// likelihood (one of them; the likelihoods add to 1).
pub struct Melt { pub from: Item, pub take: u16, pub secs: f32, pub gives: &'static [(Item, u16, f32)] }
pub static MELTS: &[Melt] = &[
    Melt { from: Scrap, take: 1, secs: 10.0, gives: &[(Iron, 1, 0.6), (Copper, 1, 0.3), (Plastic, 1, 0.1)] },
    Melt { from: Ore, take: 1, secs: 14.0, gives: &[(Iron, 2, 0.65), (Copper, 2, 0.35)] },
    Melt { from: Sand, take: 2, secs: 8.0, gives: &[(Glass, 1, 1.0)] },
    Melt { from: Shell, take: 2, secs: 8.0, gives: &[(Glass, 1, 1.0)] },
    Melt { from: Clay, take: 1, secs: 8.0, gives: &[(Brick, 1, 1.0)] },
    Melt { from: Wood, take: 2, secs: 10.0, gives: &[(Charcoal, 1, 1.0)] },
    Melt { from: Trash, take: 1, secs: 6.0, gives: &[(Plastic, 1, 1.0)] },
    Melt { from: Fish, take: 1, secs: 5.0, gives: &[(CookedFish, 1, 1.0)] },
];
pub fn melt(i: Item) -> Option<&'static Melt> { MELTS.iter().find(|m| m.from == i) }
/// Seconds one of a thing burns for in a smelter; 0 for what does not burn.
pub fn burns(i: Item) -> f32 { match i { Wood => 30.0, Charcoal => 90.0, _ => 0.0 } }
/// The most fuel a smelter holds, seconds; the loads it queues; the most in a load.
pub const FUEL_MOST: f32 = 900.0;
pub const LOADS: usize = 4;
pub const LOAD_MOST: u16 = 40;

/// Which smelter: its structure and its cell there.
pub type Key = (u32, [i32; 3]);
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Smelter {
    pub at: Key, /// Seconds of fire left.
    #[serde(default)] pub fuel: f32, /// Loads waiting; the first is the one in the fire.
    #[serde(default)] pub queue: Vec<(Item, u16)>, /// How far the one in the fire is, 0 to 1.
    #[serde(default)] pub part: f32, /// What has come out and waits to be taken.
    #[serde(default)] pub out: Vec<(Item, u16)>, /// How many it has done, which settles what the next one gives.
    #[serde(default)] pub n: u32,
}
impl Smelter {
    /// Burning: there is fire in it and something for the fire to work on.
    pub fn lit(&self) -> bool { self.fuel > 0.0 && self.queue.first().is_some_and(|q| melt(q.0).is_some_and(|m| q.1 >= m.take)) }
    fn give(&mut self, i: Item, n: u16) { if n == 0 { return; } match self.out.iter_mut().find(|o| o.0 == i) { Some(o) => o.1 = o.1.saturating_add(n), None => self.out.push((i, n)) } }
    /// Seconds of fire the queue still asks for, at a pace.
    pub fn left(&self, pace: f32) -> f32 { self.queue.iter().enumerate().map(|(k, q)| melt(q.0).map_or(0.0, |m| ((q.1 / m.take.max(1)) as f32 - if k == 0 { self.part } else { 0.0 }).max(0.0) * m.secs)).sum::<f32>() / pace.max(0.1) }
    /// Moves it on by `dt` seconds. What it finished a whole load of, if it did.
    fn run(&mut self, dt: f32, pace: f32, seed: u64) -> Option<Item> {
        let (mut t, mut done) = (if dt.is_finite() { dt.clamp(0.0, 3600.0) } else { 0.0 }, None);
        for _ in 0..4096 {
            let Some(&(item, n)) = self.queue.first() else { break };
            let Some(m) = melt(item) else { self.queue.remove(0); self.give(item, n); continue };
            // What is too little to make one of comes back out as it went in.
            if n < m.take { self.queue.remove(0); self.part = 0.0; self.give(item, n); if done.is_none() { done = Some(m.gives[0].0); } continue; }
            if self.fuel <= 0.0 || t <= 1e-6 { break; }
            let need = (1.0 - self.part).max(0.0) * m.secs / pace;
            let by = t.min(need).min(self.fuel);
            self.part += by * pace / m.secs; self.fuel = (self.fuel - by).max(0.0); t -= by;
            if self.part >= 0.9999 {
                self.part = 0.0; self.n = self.n.wrapping_add(1);
                let (mut roll, mut got) = (chance(seed, self.at, self.n), m.gives[m.gives.len() - 1]);
                for g in m.gives { if roll < g.2 { got = *g; break; } roll -= g.2; }
                self.give(got.0, got.1);
                if let Some(q) = self.queue.first_mut() { q.1 -= m.take; if q.1 == 0 { self.queue.remove(0); done = Some(got.0); } }
            }
        }
        done
    }
}
/// 0 up to 1, the same for the same world, smelter and count.
fn chance(seed: u64, at: Key, n: u32) -> f32 {
    let mut h = seed ^ (at.0 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (n as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    for c in at.1 { h = (h ^ c as u32 as u64).wrapping_mul(0x0100_0000_01b3); }
    h ^= h >> 31; h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9); h ^= h >> 29;
    ((h >> 40) as f32) / 16_777_216.0
}

/// All that is kept of making: saved with the world.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Making {
    #[serde(default)] pub smelters: Vec<Smelter>, /// What of this book's own has been made.
    #[serde(default)] pub knacks: Vec<String>,
    /// The smelter last used: what its sheet shows.
    #[serde(skip)] pub using: Option<Key>, #[serde(skip)] cast: f32, #[serde(skip)] puff: f32,
}
fn turned(k: u8, v: Vec3) -> Vec3 { match k % 4 { 0 => v, 1 => vec3(-v.z, v.y, v.x), 2 => vec3(-v.x, v.y, -v.z), _ => vec3(v.z, v.y, -v.x) } }
/// A point of a part's own (as its model has it, facing +x) in the world.
fn point(s: &Structure, p: &kit::Part, own: Vec3) -> Vec3 { s.root().transform_point3(vec3((p.cell.x as f32 + 0.5) * CELL, p.cell.y as f32 * RISE, (p.cell.z as f32 + 0.5) * CELL) + turned(p.turn, own)) }
fn each(works: &Works, id: PartId) -> impl Iterator<Item = (&Structure, &kit::Part)> { works.list.iter().flat_map(move |s| s.parts.iter().filter(move |p| p.id == id && p.built >= 1.0).map(move |p| (s, p))) }
fn found<'a>(works: &'a Works, at: Key) -> Option<(&'a Structure, &'a kit::Part)> { let s = works.get(at.0)?; let c = IVec3::from(at.1); s.parts.iter().find(|p| p.id == PartId::Smelter && p.cell == c).map(|p| (s, p)) }
/// Where the fire shows in a smelter, a signal fire's basket, and the top of a smelter's flue.
const MOUTH: Vec3 = vec3(0.36, 0.42, 0.0);
const BASKET: Vec3 = vec3(0.0, 1.12, 0.0);
const FLUE: Vec3 = vec3(-0.2, 1.75, 0.0);

impl Making {
    pub fn has(&self, knack: &str) -> bool { self.knacks.iter().any(|k| k == knack) }
    /// Whether a smelter is burning (for whoever keeps the fires).
    pub fn lit(&self, at: Key) -> bool { self.smelters.iter().any(|s| s.at == at && s.lit()) }
    pub fn any_lit(&self) -> bool { self.smelters.iter().any(Smelter::lit) }
    /// How fast every smelter works.
    pub fn pace(&self) -> f32 { if self.has("bellows") { 4.0 / 3.0 } else { 1.0 } }
    /// How fast a tool digs, against the plain one.
    pub fn haste(&self, t: Tool) -> f32 { match t { Tool::Shovel if self.has("ironshovel") => 1.4, Tool::Pick if self.has("ironpick") => 1.4, _ => 1.0 } }
    /// How long a find takes, against bare hands and the shell knife.
    pub fn toil(&self, k: FindKind) -> f32 {
        match k {
            FindKind::Kelp | FindKind::Oyster if self.has("ironknife") => 0.5,
            FindKind::ScrapPlate | FindKind::Drum | FindKind::Crate | FindKind::Cache => if self.has("crowbar") { 0.5 } else if self.has("hammer") { 0.75 } else { 1.0 },
            _ => 1.0,
        }
    }
    /// What the knacks do to a body, after the gear has had its say.
    pub fn fit(&self, f: &mut Fit) { if self.has("toolbelt") { f.carry += 6; } if self.has("handcart") { f.carry += 10; } if self.has("cloak") { f.warm *= 1.5; } }
    /// How far a held light reaches.
    pub fn light(&self, t: Tool, reach: f32) -> f32 { if t == Tool::Lamp && self.has("lantern") { reach * 1.5 } else { reach } }
    /// How far off a found village and a boat show on the strip.
    pub fn sight(&self) -> (f32, f32) { if self.has("compass") { (f32::MAX, 2000.0) } else { (2500.0, 400.0) } }
    /// What a dig gives besides what the land says: sand off a beach, clay out of mud and the clay under the soil.
    pub fn dug(&self, of: Ground, power: u8, rng: &mut Rng) -> Vec<(Item, u16)> {
        let more = self.has("bucket") as u16 + if power == 3 { 1 } else { 0 };
        let mut out = vec![];
        match of {
            Ground::Sand => { out.push((Sand, 1 + rng.chance(0.5) as u16 + more)); if self.has("sieve") && rng.chance(0.5) { out.push((Shell, 1)); } }
            Ground::Mud => { out.push((Clay, 1 + more)); if rng.chance(0.3) { out.push((Sand, 1)); } }
            Ground::Clay => out.push((Clay, 1 + rng.chance(0.6) as u16 + more)),
            _ => {}
        }
        out
    }
    /// What there is to eat that wastes least: the smallest thing that fills, else the biggest there is.
    pub fn meal(bag: &Stock, fed: f32, by: f32) -> Option<Item> {
        let all = || Item::ALL.iter().copied().filter(|i| i.food() > 0.0 && bag.get(*i) > 0);
        all().filter(|i| fed + i.food() * by >= 99.0).min_by(|a, b| a.food().total_cmp(&b.food())).or_else(|| all().max_by(|a, b| a.food().total_cmp(&b.food())))
    }
    /// What the crab pot has in it at dawn.
    pub fn dawn(&self, rng: &mut Rng) -> Option<(Item, u16)> { self.has("crabpot").then(|| (Fish, 1 + rng.chance(0.4) as u16)) }
    /// Flames to draw: where, and how big against a campfire's.
    pub fn fires(&self, works: &Works, night: f32) -> Vec<(Vec3, f32)> {
        let mut v: Vec<(Vec3, f32)> = self.smelters.iter().filter(|s| s.lit()).filter_map(|s| found(works, s.at)).map(|(s, p)| (point(s, p, MOUTH), 0.45)).collect();
        if night > 0.05 { v.extend(each(works, PartId::Signal).map(|(s, p)| (point(s, p, BASKET), 0.8))); }
        v
    }
    /// What they light: where, and how far.
    pub fn glows(&self, works: &Works, night: f32) -> Vec<(Vec3, f32)> { self.fires(works, night).into_iter().map(|f| (f.0 + Vec3::Y * 0.3, if f.1 > 0.6 { 26.0 } else { 9.0 })).collect() }
    /// By a fire of these: warm as by a campfire.
    pub fn warm(&self, works: &Works, p: Vec3, night: f32) -> bool {
        self.fires(works, night).iter().any(|f| f.0.distance_squared(p) < 25.0) || each(works, PartId::Stove).any(|(s, q)| point(s, q, Vec3::ZERO).distance_squared(p) < 16.0)
    }
    /// The smelter a hand at `p` is at: the one last used while it is in reach, else the nearest within a few steps.
    pub fn at_hand(&self, works: &Works, p: Vec3) -> Option<Key> {
        if let Some((s, q)) = self.using.and_then(|k| found(works, k)) { if point(s, q, Vec3::ZERO).distance(p) < 7.0 { return self.using; } }
        each(works, PartId::Smelter).map(|(s, q)| (point(s, q, Vec3::ZERO).distance(p), (s.id, q.cell.to_array()))).filter(|c| c.0 < 5.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|c| c.1)
    }
    fn smelter(&mut self, at: Key) -> &mut Smelter {
        let n = match self.smelters.iter().position(|s| s.at == at) { Some(n) => n, None => { self.smelters.push(Smelter { at, ..Default::default() }); self.smelters.len() - 1 } };
        &mut self.smelters[n]
    }
    /// Every smelter moved on by `dt` seconds of the world's time. What was in one that is no longer there comes back.
    pub fn tick(&mut self, dt: f32, works: &mut Works, seed: u64, ear: Vec3, ev: &mut Events) -> Vec<(Item, u16)> {
        let (pace, mut spilt) = (self.pace(), vec![]);
        self.puff += dt;
        let puff = self.puff > 1.4; if puff { self.puff = 0.0; }
        self.smelters.retain_mut(|s| {
            let Some((st, p)) = found(works, s.at) else { spilt.append(&mut s.queue); spilt.append(&mut s.out); return false };
            let (mouth, flue, shown) = (point(st, p, MOUTH), point(st, p, FLUE), p.style == 1);
            if let Some(made) = s.run(dt, pace, seed) {
                ev.push(Event::Sound(Cue::Craft, Some(mouth), 0.9));
                ev.push(Event::News(if s.queue.is_empty() { format!("The smelter has finished: {} to take out", made.name().to_lowercase()) } else { format!("The smelter has done the {}", made.name().to_lowercase()) }, Tone::Good));
            }
            let lit = s.lit();
            if lit && puff && flue.distance_squared(ear) < 3600.0 { ev.push(Event::Burst(flue, vec3(0.42, 0.4, 0.38), 2)); }
            // The part's look says whether it burns: style 1 is the lit one.
            if lit != shown { let (sid, c) = (s.at.0, IVec3::from(s.at.1)); if let Some(st) = works.list.iter_mut().find(|t| t.id == sid) { if let Some(q) = st.parts.iter_mut().find(|q| q.id == PartId::Smelter && q.cell == c) { q.style = lit as u8; st.rev = st.rev.wrapping_add(1); } } }
            // An empty, cold one is nothing to keep.
            lit || s.fuel > 0.0 || !s.queue.is_empty() || !s.out.is_empty() || s.n > 0
        });
        spilt
    }
}

// ── What a sheet shows ──
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MakeState { Can, Short, NoBench, Made }
#[derive(Clone, Debug)]
pub struct MakeRow { pub recipe: &'static Recipe, pub state: MakeState, /// What it takes: thing, need, have.
    pub cost: Vec<(Item, u16, u32)>, /// Why not, or "".
    pub why: String, /// How many times over it could be paid for now.
    pub can: u16 }
#[derive(Clone, Debug, Default)]
pub struct SmelterView {
    pub lit: bool, pub fuel: f32, pub fuel_most: f32, pub queue: Vec<(Item, u16)>, pub part: f32, /// Seconds until the queue is done, with fire enough.
    pub left: f32, pub out: Vec<(Item, u16)>, /// What could go in: the thing, how many there are, how many go to one, and what comes out with what likelihood.
    pub loads: Vec<(Item, u32, u16, &'static [(Item, u16, f32)])>, /// What burns: the thing, how many there are, seconds each.
    pub fuels: Vec<(Item, u32, f32)>, pub full: bool,
}
#[derive(Clone, Debug, Default)]
pub struct MakeView { pub rows: Vec<MakeRow>, /// Which benches are in reach, in the order of `Bench::ALL`.
    pub benches: [bool; 4], pub smelter: Option<SmelterView>, /// Smelters built anywhere, and how many burn.
    pub smelters: (u32, u32), pub knacks: Vec<String> }
impl Default for MakeState { fn default() -> Self { MakeState::Short } }

fn deny(ev: &mut Events, t: impl Into<String>) { ev.push(Event::Sound(Cue::Deny, None, 0.5)); ev.push(Event::News(t.into(), Tone::Bad)); }
fn low(s: &str) -> String { s.to_lowercase() }
/// "2 more iron, 1 more rope".
fn short(cost: &[(Item, u16, u32)]) -> String { cost.iter().filter(|c| (c.1 as u32) > c.2).map(|c| { let n = c.1 as u32 - c.2; format!("{n} more {}", low(if n == 1 { c.0.name() } else { c.0.plural() })) }).collect::<Vec<_>>().join(", ") }

impl Game {
    /// Which benches are in reach: one a few steps off, or one standing on the raft while you are by it.
    pub fn benches(&self) -> [bool; 4] {
        let at = |id: PartId| self.creative() || self.works.near(self.body.pos, 8.0, id).is_some() || (self.near_home() && self.works.has(id));
        let table = at(PartId::Craftbench);
        [true, table || at(PartId::Workbench), table, at(PartId::Stove)]
    }
    fn stock(&self, i: Item) -> u32 { self.body.bag.get(i) as u32 + if self.near_home() { self.body.store.get(i) as u32 } else { 0 } }
    fn made_already(&self, r: &Recipe) -> bool { match r.gain { Gain::Learn(id) => self.progress.knows(id), Gain::Knack(id) => self.make.has(id), _ => false } }
    pub fn make_view(&self) -> MakeView {
        let (benches, free) = (self.benches(), self.creative());
        let rows = BOOK.iter().map(|r| {
            let cost: Vec<(Item, u16, u32)> = r.cost().into_iter().map(|(i, n)| (i, n, if free { 999 } else { self.stock(i) })).collect();
            let can = cost.iter().map(|c| c.2 / c.1.max(1) as u32).min().unwrap_or(99).min(99) as u16;
            let (state, why) = if self.made_already(r) { (MakeState::Made, String::new()) } else if !benches[r.bench as usize] { (MakeState::NoBench, r.bench.needs().to_string()) } else if can == 0 { (MakeState::Short, short(&cost)) } else { (MakeState::Can, String::new()) };
            MakeRow { recipe: r, state, cost, why, can }
        }).collect();
        let pace = self.make.pace();
        let smelter = self.make.at_hand(&self.works, self.body.pos).map(|k| {
            let s = self.make.smelters.iter().find(|s| s.at == k).cloned().unwrap_or_default();
            SmelterView { lit: s.lit(), fuel: s.fuel, fuel_most: FUEL_MOST, left: s.left(pace), part: s.part, full: s.queue.len() >= LOADS,
                loads: MELTS.iter().map(|m| (m.from, self.stock(m.from), m.take, m.gives)).collect(), fuels: [Charcoal, Wood].into_iter().map(|i| (i, self.stock(i), burns(i) * self.fuel_worth())).collect(), queue: s.queue, out: s.out }
        });
        let built = crate::make::each(&self.works, PartId::Smelter).count() as u32;
        MakeView { rows, benches, smelter, smelters: (built, self.make.smelters.iter().filter(|s| s.lit()).count() as u32), knacks: self.make.knacks.clone() }
    }
    fn fuel_worth(&self) -> f32 { if self.make.has("firebox") { 1.5 } else { 1.0 } }
    fn settle(&mut self, bill: &[(Item, u16)]) -> bool { if self.creative() { return true; } let near = self.near_home(); pay(bill, &mut self.body.bag, near.then_some(&mut self.body.store)) }
    /// Into the bag what fits; the rest to the store when it is in reach. False (and nothing given) if it would be lost.
    fn hand_over(&mut self, i: Item, n: u16) -> bool {
        if self.creative() { self.body.bag.add(i, n); return true; }
        if !self.near_home() && self.body.room() < n as u32 { return false; }
        let t = self.body.take(i, n); self.body.store.add(i, n - t); true
    }
    /// Makes a recipe, up to `n` times over.
    pub(crate) fn craft(&mut self, id: &str, n: u8, ev: &mut Events) {
        let Some(r) = recipe(id) else { return };
        if !self.benches()[r.bench as usize] { return deny(ev, r.bench.needs()); }
        if let Gain::Part(p) = r.gain {
            let slot = BarSlot { id: p, style: 0, paint: 0 };
            let k = self.bar.iter().position(|s| s.is_some_and(|s| s.id == p)).or_else(|| self.bar.iter().position(Option::is_none)).unwrap_or(if self.at >= 0 { self.at as usize % 9 } else { 8 });
            if self.bar[k].is_none_or(|s| s.id != p) { self.bar[k] = Some(slot); }
            self.at = k as i8;
            ev.push(Event::Sound(Cue::Click, None, 0.4));
            ev.push(Event::News(format!("{} in hand: {} to set it down", kit::spec(p).label, low(&bill_text(&kit::cost(p, 0)))), Tone::Good));
            return;
        }
        if self.made_already(r) { return deny(ev, format!("The {} is made already", low(r.name))); }
        let times = if r.once() { 1 } else { n.clamp(1, 20) };
        let mut made = 0u16;
        for _ in 0..times {
            // Away from the store there must be room for it, once what it is made of has left the bag.
            let gives = match r.gain { Gain::Item(_, k) => k + (id == "plank" && self.make.has("saw")) as u16, _ => 0 };
            if !self.creative() && !self.near_home() && (self.body.room() + r.bill.iter().map(|b| b.1 as u32).sum::<u32>()) < gives as u32 { if made == 0 { deny(ev, "The bag is full: stow it at the raft"); } break; }
            if !self.settle(r.bill) { if made == 0 { deny(ev, format!("Takes {}", low(&bill_text(r.bill)))); } break; }
            match r.gain {
                Gain::Item(i, _) => { if !self.hand_over(i, gives) { self.body.bag.add(i, gives); } made += gives; }
                Gain::Learn(node) => { self.progress.learn(node, ev); made += 1; }
                Gain::Knack(k) => { self.make.knacks.push(k.into()); made += 1; }
                Gain::Fuel(l) => { self.fleet.bio += l; made += 1; }
                Gain::Part(_) => {}
            }
        }
        if made == 0 { return; }
        ev.push(Event::Made(r.id.into()));
        ev.push(Event::Sound(if r.once() { Cue::Learn } else { Cue::Craft }, None, 0.8));
        ev.push(Event::News(match r.gain { Gain::Item(i, _) => format!("{made} {} made", low(if made == 1 { i.name() } else { i.plural() })), Gain::Fuel(l) => format!("{:.0} litres of bio-fuel in the tank", l * made as f32), _ => format!("{} made: {}", r.name, low(r.what)) }, Tone::Good));
    }
    /// Puts `n` of a thing in the smelter at hand, as a load or as fuel.
    pub(crate) fn smelter_put(&mut self, i: Item, n: u16, fuel: bool, ev: &mut Events) {
        let Some(k) = self.make.at_hand(&self.works, self.body.pos) else { return deny(ev, "Stand at a smelter") };
        let have = if self.creative() { n as u32 } else { self.stock(i) };
        let mut n = (n as u32).min(have) as u16;
        if n == 0 { return deny(ev, format!("No {} to put in", low(i.name()))); }
        if fuel {
            let each = burns(i) * self.fuel_worth();
            if each <= 0.0 { return deny(ev, "That will not burn") }
            let room = ((FUEL_MOST - self.make.smelter(k).fuel) / each).floor().max(0.0) as u16;
            n = n.min(room);
            if n == 0 { return deny(ev, "The firebox is full"); }
            if !self.settle(&[(i, n)]) { return; }
            self.make.smelter(k).fuel += each * n as f32;
            ev.push(Event::Sound(Cue::FireLit, None, 0.5));
        } else {
            let Some(m) = melt(i) else { return deny(ev, "The smelter can do nothing with that") };
            n -= n % m.take.max(1);
            if n == 0 { return deny(ev, format!("It takes {} {} at a time", m.take, low(i.plural()))); }
            let s = self.make.smelter(k);
            let last = s.queue.last().filter(|q| q.0 == i).map(|q| q.1);
            let room = match last { Some(l) => LOAD_MOST.saturating_sub(l), None if s.queue.len() < LOADS => LOAD_MOST, None => 0 };
            n = n.min(room - room % m.take.max(1));
            if n == 0 { return deny(ev, "The smelter has all it can queue"); }
            if !self.settle(&[(i, n)]) { return; }
            let s = self.make.smelter(k);
            match s.queue.last_mut().filter(|q| q.0 == i) { Some(q) => q.1 += n, None => s.queue.push((i, n)) }
            ev.push(Event::Sound(Cue::Place, None, 0.5));
            if s.fuel <= 0.0 { ev.push(Event::News("Loaded. It wants driftwood or charcoal to burn".into(), Tone::Plain)); }
        }
        self.make.using = Some(k);
    }
    /// Takes out what the smelter at hand has made.
    pub(crate) fn smelter_take(&mut self, ev: &mut Events) {
        let Some(k) = self.make.at_hand(&self.works, self.body.pos) else { return };
        let out = std::mem::take(&mut self.make.smelter(k).out);
        if out.is_empty() { return; }
        let (mut kept, mut said) = (vec![], vec![]);
        for (i, n) in out {
            let t = if self.creative() { self.body.bag.add(i, n); n } else if self.near_home() { let t = self.body.take(i, n); self.body.store.add(i, n - t); n } else { self.body.take(i, n) };
            if t > 0 { said.push(format!("{t} {}", low(if t == 1 { i.name() } else { i.plural() }))); }
            if t < n { kept.push((i, n - t)); }
        }
        let full = !kept.is_empty();
        self.make.smelter(k).out = kept;
        if !said.is_empty() { ev.push(Event::Sound(Cue::Take, None, 0.6)); ev.push(Event::News(format!("Out of the smelter: {}", said.join(", ")), Tone::Good)); }
        if full { deny(ev, "The bag is full: the rest waits in the smelter"); }
    }
    /// A step of the smelters; what was in one that has been taken down goes to the store.
    pub(crate) fn smelt(&mut self, dt: f32, ev: &mut Events) {
        let seed = self.atlas.seed;
        if self.make.has("axe") && !self.progress.knows(Tool::Axe.id()) { self.progress.learned.push(Tool::Axe.id().into()); }
        for (i, n) in self.make.tick(dt, &mut self.works, seed, self.body.pos, ev) { self.body.store.add(i, n); }
    }
    /// Use, on a bench, a stove or a smelter: its sheet. False for any other part.
    pub(crate) fn use_bench(&mut self, s: u32, k: usize, id: PartId, ev: &mut Events) -> bool {
        match id {
            PartId::Smelter => { self.make.using = self.works.get(s).and_then(|w| w.parts.get(k)).map(|p| (s, p.cell.to_array())); ev.push(Event::Open("smelter")); }
            PartId::Workbench | PartId::Craftbench | PartId::Stove => { self.make.using = None; ev.push(Event::Open("make")); }
            _ => return false,
        }
        ev.push(Event::Sound(Cue::Open, None, 0.4));
        true
    }
    /// What Use says of one of them.
    pub(crate) fn bench_prompt(&self, id: PartId) -> Option<String> {
        Some(match id {
            PartId::Smelter => { let lit = self.make.at_hand(&self.works, self.body.pos).is_some_and(|k| self.make.lit(k)); if lit { "Tend the smelter".into() } else { "Load the smelter".into() } }
            PartId::Workbench => "Work at the bench".into(), PartId::Craftbench => "Work at the crafting table".into(), PartId::Stove => "Cook".into(),
            _ => return None,
        })
    }
    /// With a rod, dry, empty-handed and looking down at open water: where the line would fall.
    fn swim_of_the_line(&self) -> Option<Vec3> {
        if !self.make.has("rod") || self.body.tool != Tool::Hand || self.body.wet || self.at >= 0 || !matches!(self.body.mode, Mode::Foot) { return None; }
        let (eye, dir) = (self.body.eye(), self.body.look());
        if dir.y > -0.12 || eye.y < 0.3 { return None; }
        let t = eye.y / -dir.y; if !(1.5..=16.0).contains(&t) { return None; }
        let p = eye + dir * t;
        (self.land.height(p.x, p.z) < -0.8 && self.works.raycast(eye, dir, t).is_none()).then_some(p.with_y(0.0))
    }
    pub(crate) fn angling_prompt(&self) -> Option<Prompt> { self.swim_of_the_line().map(|_| Prompt { act: crate::input::Act::Take, text: "Cast the line (hold)".into(), work: self.work, no: String::new() }) }
    /// The held button with a rod: true while the line is out.
    pub(crate) fn angle(&mut self, dt: f32, ev: &mut Events) -> bool {
        let Some(p) = self.swim_of_the_line() else { self.make.cast = 0.0; return false };
        if self.make.cast == 0.0 { ev.push(Event::Splash(p, 0.25)); }
        self.make.cast += dt / 7.0; self.work = self.make.cast.min(1.0);
        if self.make.cast >= 1.0 {
            self.make.cast = 0.0; self.work = 0.0;
            ev.push(Event::Splash(p, 0.5));
            if self.rng.chance(0.8) { if self.hand_over(Fish, 1) { ev.push(Event::Took(Fish, 1, p)); ev.push(Event::Sound(Cue::Net, None, 0.8)); ev.push(Event::Float(p + Vec3::Y, "+1 Fish".into(), Tone::Good)); } else { deny(ev, "The bag is full: stow it at the raft"); } } else { ev.push(Event::News("It got away".into(), Tone::Plain)); }
        }
        true
    }
}
