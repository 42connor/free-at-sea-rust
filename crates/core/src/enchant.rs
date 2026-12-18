//! Buried chests, the magic books in them, and what their spells do to a tool, a boat, a part of the home or the player.
//!
//! A chest (enchant/chests.rs) lies where the seed puts it and is found with the shovel. Its book teaches one spell for good.
//! A spell is cast on what is held, looked at or sat in, costs a pearl or a gem each time, and can be lifted again; a thing
//! holds two. Every spell is one multiplier or one flag that some other rule reads through a `Charm`:
//! `game.charms.tool(t)`, `.vessel(id)`, `.part(..)`, `.body()`. The spells are `SPELLS`; their order is saved, so add at the end.
use crate::{event::*, game::{Game, Target}, ids::*, input::{Act, Ask, Input}, items::{Item, pay}, kit, math::*, progress::Card, vessel, view::{Blip, Hud, Meter, Prompt}};
use glam::{IVec3, Vec3, vec2, vec3};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
pub mod chests;
#[cfg(test)]
mod tests;
pub use chests::{Chest, Place};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Tool, Vessel, Part, Body }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spell { pub id: &'static str, pub name: &'static str, pub kind: Kind, /// What it changes, and what it can be cast on.
    pub does: &'static str, pub on: &'static str, pub cost: (Item, u16) }
const fn s(id: &'static str, name: &'static str, kind: Kind, does: &'static str, on: &'static str, cost: (Item, u16)) -> Spell { Spell { id, name, kind, does, on, cost } }
/// Every spell. A charm keeps them by their place in this list: never reorder, add at the end.
pub const SPELLS: &[Spell] = &[
    s("keen", "Keen", Kind::Tool, "It works, cuts and digs in six tenths of the time", "Any tool in the hand", (Item::Pearl, 1)),
    s("reach", "Far reach", Kind::Tool, "The hand reaches half as far again with it", "Any tool in the hand", (Item::Pearl, 1)),
    s("tireless", "Tireless", Kind::Tool, "It never burns out, and lights for nothing", "A torch or a lamp", (Item::Pearl, 2)),
    s("flame", "Flame", Kind::Tool, "What it strikes is set alight", "Any tool in the hand", (Item::Gem, 1)),
    s("tide", "Tide-caller", Kind::Tool, "It brings up twice the fish", "The net or the spear", (Item::Pearl, 2)),
    s("light", "Light", Kind::Tool, "It glows like a lamp, in the water or out of it", "Any tool in the hand", (Item::Pearl, 1)),
    s("returning", "Returning", Kind::Tool, "Every arrow or bolt it looses comes back to the quiver", "A bow or a crossbow", (Item::Pearl, 2)),
    s("swift", "Swift", Kind::Vessel, "A quarter more speed flat out", "Any boat or craft", (Item::Pearl, 2)),
    s("feather", "Featherweight", Kind::Vessel, "She draws half the water: over shoals and off a beach", "Any boat or craft", (Item::Pearl, 2)),
    s("stormproof", "Stormproof", Kind::Vessel, "Rocks, ice and weather do her hull no harm", "Any boat or craft", (Item::Gem, 1)),
    s("deepward", "Deepward", Kind::Vessel, "A submarine bears twice the depth, and no hull gives out altogether", "Any boat or craft", (Item::Gem, 1)),
    s("windless", "Windless sail", Kind::Vessel, "She sails as in a fresh breeze, whatever the wind is doing", "Anything with a sail", (Item::Pearl, 2)),
    s("gull", "Gull's wing", Kind::Vessel, "A plane lifts off in half the run; an airship or a balloon climbs twice as fast", "Anything that flies", (Item::Gem, 1)),
    s("warding", "Warding", Kind::Part, "A ward thirty metres round: Gaunts will not come into it and sharks turn away", "Any part of the home", (Item::Gem, 1)),
    s("bloom", "Bloom", Kind::Part, "It fills twice as fast", "A planter, a bed, a pen: whatever fills to be collected", (Item::Pearl, 2)),
    s("breath", "Breath", Kind::Body, "Twice the breath under water", "Yourself", (Item::Pearl, 2)),
    s("stonefoot", "Stonefoot", Kind::Body, "No fall can hurt you", "Yourself", (Item::Pearl, 2)),
    s("lodestone", "Lodestone", Kind::Body, "What lies loose within eight metres comes to your hand", "Yourself", (Item::Gem, 1)),
];
const KEEN: u32 = 0; const REACH: u32 = 1; const TIRELESS: u32 = 2; const FLAME: u32 = 3; const TIDE: u32 = 4; const LIGHT: u32 = 5; const RETURNING: u32 = 6;
const SWIFT: u32 = 7; const FEATHER: u32 = 8; const STORMPROOF: u32 = 9; const DEEPWARD: u32 = 10; const WINDLESS: u32 = 11; const GULL: u32 = 12;
const WARDING: u32 = 13; const BLOOM: u32 = 14; const BREATH: u32 = 15; const STONEFOOT: u32 = 16; const LODESTONE: u32 = 17;
/// How many a thing holds.
pub const MOST: u32 = 2;
/// How far a ward keeps things off, and how far loose things are drawn from.
pub const WARD: f32 = 30.0;
pub const DRAW: f32 = 8.0;
/// Seconds of holding that cast a spell, and that a lid takes to come up.
const CAST: f32 = 1.4;
const LID: f32 = 1.3;
/// How far off the shovel feels a chest, and how far round the player chests are looked for (chunks).
const DOWSE: f32 = 40.0;
const FAR: i32 = 12;
const NEAR: f32 = 330.0;
const GOLD: Vec3 = vec3(1.0, 0.82, 0.35);
const RUNE: Vec3 = vec3(0.55, 0.8, 1.0);

pub fn spell(id: &str) -> Option<(u32, &'static Spell)> { let k: String = id.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect(); SPELLS.iter().enumerate().find(|(_, s)| s.id == k || s.name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).eq(k.chars())).map(|(n, s)| (n as u32, s)) }

/// What is on one thing: a bit for each spell. Every question it answers is a multiplier or a flag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Charm(pub u32);
impl Charm {
    fn bit(self, n: u32) -> bool { self.0 >> n & 1 == 1 }
    pub fn has(self, id: &str) -> bool { spell(id).is_some_and(|(n, _)| self.bit(n)) }
    pub fn count(self) -> u32 { (self.0 & ((1u32 << SPELLS.len()) - 1)).count_ones() }
    pub fn any(self) -> bool { self.count() > 0 }
    pub fn spells(self) -> impl Iterator<Item = &'static Spell> { SPELLS.iter().enumerate().filter(move |(n, _)| self.bit(*n as u32)).map(|x| x.1) }
    /// "Swift, Stormproof".
    pub fn words(self) -> String { self.spells().map(|s| s.name).collect::<Vec<_>>().join(", ") }
    // ── A tool ──
    /// Multiplies the seconds a piece of work takes.
    pub fn toil(self) -> f32 { if self.bit(KEEN) { 0.6 } else { 1.0 } }
    /// Multiplies how far the hand reaches.
    pub fn reach(self) -> f32 { if self.bit(REACH) { 1.5 } else { 1.0 } }
    pub fn tireless(self) -> bool { self.bit(TIRELESS) }
    pub fn flame(self) -> bool { self.bit(FLAME) }
    /// Multiplies what the net or the spear brings.
    pub fn catch(self) -> u16 { if self.bit(TIDE) { 2 } else { 1 } }
    /// The reach of its own light, metres.
    pub fn glow(self) -> Option<f32> { self.bit(LIGHT).then_some(9.0) }
    pub fn returning(self) -> bool { self.bit(RETURNING) }
    // ── A vessel ──
    /// Multiplies her full speed.
    pub fn speed(self) -> f32 { if self.bit(SWIFT) { 1.25 } else { 1.0 } }
    /// Multiplies the water she draws.
    pub fn draught(self) -> f32 { if self.bit(FEATHER) { 0.5 } else { 1.0 } }
    /// Multiplies the harm a knock, the ice or the weather does her hull.
    pub fn harm(self) -> f32 { if self.bit(STORMPROOF) { 0.0 } else { 1.0 } }
    /// Multiplies the depth a hull bears.
    pub fn depth(self) -> f32 { if self.bit(DEEPWARD) { 2.0 } else { 1.0 } }
    /// Her hull is never worse than this.
    pub fn keeps(self) -> f32 { if self.bit(DEEPWARD) { 0.35 } else { 0.0 } }
    pub fn windless(self) -> bool { self.bit(WINDLESS) }
    /// Multiplies the lift of a wing at a speed (1.42: off in half the run) and the climb of a gas bag.
    pub fn lift(self) -> f32 { if self.bit(GULL) { 1.42 } else { 1.0 } }
    pub fn climb(self) -> f32 { if self.bit(GULL) { 2.0 } else { 1.0 } }
    // ── A part of the home ──
    pub fn ward(self) -> bool { self.bit(WARDING) }
    /// Multiplies how fast it fills.
    pub fn bloom(self) -> f32 { if self.bit(BLOOM) { 2.0 } else { 1.0 } }
    // ── The body ──
    pub fn breath(self) -> f32 { if self.bit(BREATH) { 2.0 } else { 1.0 } }
    pub fn stonefoot(self) -> bool { self.bit(STONEFOOT) }
    pub fn lodestone(self) -> bool { self.bit(LODESTONE) }
}

/// What a spell is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Thing { Tool(Tool), Vessel(VesselId), /// A part of what is built: its structure, its cell, what it is.
    Part(u32, [i32; 3], PartId), Body }
impl Thing {
    pub fn kind(&self) -> Kind { match self { Thing::Tool(_) => Kind::Tool, Thing::Vessel(_) => Kind::Vessel, Thing::Part(..) => Kind::Part, Thing::Body => Kind::Body } }
    /// As it is said in a line: "the skiff".
    pub fn name(&self) -> String { match self {
        Thing::Tool(t) => format!("the {}", crate::progress::tree().iter().find(|n| n.id == t.id()).map_or(t.id().to_string(), |n| n.name.to_lowercase())),
        Thing::Vessel(v) => format!("the {}", vessel::spec(*v).name.to_lowercase()), Thing::Part(_, _, p) => format!("the {}", kit::spec(*p).label.to_lowercase()), Thing::Body => "yourself".into() } }
}
/// A chest somebody told of: a map page, a rumour.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mark { pub id: u64, pub at: [f32; 3], pub words: String }
/// How a chest stands: under the ground, dug down to, its lid coming up (0 to 1), open and empty.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage { Buried, Bare, Opening(f32), Open }

/// All of it that is kept: what is known, what is on what, which chests are done.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Charms {
    /// Spells learned from books, by id.
    pub known: Vec<String>, /// The one that the cast key casts.
    pub chosen: String, pub on: Vec<(Thing, Charm)>,
    /// Chests emptied, and chests dug down to and not yet opened.
    pub opened: Vec<u64>, pub found: Vec<u64>, pub marked: Vec<Mark>, /// Map pages and rumours had, to make the first one sure.
    pub clues: u32,
    /// Where the wards stand now (middle, reach).
    #[serde(skip)] pub wards: Vec<(Vec3, f32)>,
    #[serde(skip)] run: Run,
}
/// What is under way and never saved.
#[derive(Clone, Debug, Default)]
struct Run {
    told: Events, card: Option<Card>,
    /// The chest of each chunk looked at so far; those near enough to matter; the chunk that list was made at.
    chests: HashMap<(i32, i32), Option<Chest>>, near: Vec<Chest>, at: Option<(i32, i32)>, all_at: Option<(i32, i32)>, count: u32, rev: u32,
    /// The spell being gathered: on what, where, how far along; a tap casts without holding.
    cast: f32, cast_on: Option<Thing>, cast_at: Vec3, auto: u8,
    opening: Option<(u64, f32)>, swing: f32, tool: Option<Tool>, stock: Vec<f32>, tug: f32, thud: f32, drawn: f32,
}
impl Charms {
    pub fn of(&self, t: &Thing) -> Charm { self.on.iter().find(|o| o.0 == *t).map_or(Charm(0), |o| o.1) }
    pub fn tool(&self, t: Tool) -> Charm { if self.on.is_empty() { Charm(0) } else { self.of(&Thing::Tool(t)) } }
    pub fn vessel(&self, v: VesselId) -> Charm { if self.on.is_empty() { Charm(0) } else { self.of(&Thing::Vessel(v)) } }
    pub fn part(&self, structure: u32, cell: IVec3, id: PartId) -> Charm { if self.on.is_empty() { Charm(0) } else { self.of(&Thing::Part(structure, cell.to_array(), id)) } }
    pub fn body(&self) -> Charm { if self.on.is_empty() { Charm(0) } else { self.of(&Thing::Body) } }
    pub fn knows(&self, id: &str) -> bool { self.known.iter().any(|k| k == id) }
    /// Inside a ward: sharks lose all heart for it (multiplies how keen they are).
    pub fn shark(&self, p: Vec3) -> f32 { if self.wards.iter().any(|w| w.0.distance_squared(p) < w.1 * w.1) { 0.0 } else { 1.0 } }
    /// The spell being cast: where its ring is, how wide, and how far along (0 to 1).
    pub fn casting(&self) -> Option<(Vec3, f32, f32)> { let on = self.run.cast_on?; (self.run.cast > 0.0).then_some((self.run.cast_at, match on { Thing::Vessel(v) => vessel::spec(v).beam.max(2.0) * 0.8, Thing::Part(..) => 1.4, _ => 0.9 }, self.run.cast.min(1.0))) }
    pub fn stage(&self, c: &Chest) -> Stage { if self.opened.contains(&c.id) { Stage::Open } else if let Some((_, t)) = self.run.opening.filter(|o| o.0 == c.id) { Stage::Opening(t) } else if self.found.contains(&c.id) { Stage::Bare } else { Stage::Buried } }
    /// The chests about the player, with how each stands: for whoever draws them.
    pub fn chests(&self) -> impl Iterator<Item = (Chest, Stage)> + '_ { self.run.near.iter().map(|c| (*c, self.stage(c))) }
    fn put(&mut self, t: Thing, n: u32) { match self.on.iter_mut().find(|o| o.0 == t) { Some(o) => o.1.0 |= 1 << n, None => self.on.push((t, Charm(1 << n))) } }
    fn tell(&mut self, e: Event) { self.run.told.push(e); }
    fn say(&mut self, t: impl Into<String>, tone: Tone) { self.tell(Event::News(t.into(), tone)); }
}

/// Whether a spell can go on a thing at all.
fn fits(n: u32, t: &Thing) -> Result<(), String> {
    let sp = &SPELLS[n as usize]; if sp.kind != t.kind() { return Err(aim_words(sp)); }
    let ok = match (n, t) {
        (TIRELESS, Thing::Tool(t)) => matches!(t, Tool::Torch | Tool::Lamp),
        (TIDE, Thing::Tool(t)) => matches!(t, Tool::Net | Tool::Spear),
        (RETURNING, Thing::Tool(t)) => matches!(t, Tool::Bow | Tool::Crossbow),
        (_, Thing::Tool(t)) => *t != Tool::Hand,
        (WINDLESS, Thing::Vessel(v)) => vessel::spec(*v).sails,
        (GULL, Thing::Vessel(v)) => { let s = vessel::spec(*v); s.flies || s.floats }
        (BLOOM, Thing::Part(_, _, p)) => matches!(p, PartId::Planter | PartId::Bed | PartId::Mussel | PartId::Kelp | PartId::Pen | PartId::Dredge | PartId::Herbs | PartId::Vines | PartId::Flowers | PartId::Palm | PartId::Tank | PartId::Desal),
        _ => true,
    };
    if ok { Ok(()) } else { Err(format!("{} is for {}, not for {}", sp.name, low(sp.on), t.name())) }
}
fn low(t: &str) -> String { let mut c = t.chars(); c.next().map_or(String::new(), |f| f.to_lowercase().chain(c).collect()) }
fn aim_words(sp: &Spell) -> String { match sp.kind { Kind::Tool => format!("Take a tool in your hand to cast {}", sp.name), Kind::Vessel => format!("Look at a boat, or sit at her helm, to cast {}", sp.name), Kind::Part => format!("Look at a part of your home to cast {}", sp.name), Kind::Body => String::new() } }
fn cost_words(c: (Item, u16)) -> String { format!("{} {}", c.1, if c.1 == 1 { c.0.name() } else { c.0.plural() }.to_lowercase()) }

impl Game {
    /// What a spell of a kind would go on now: what is held, looked at or sat in.
    pub fn aimed(&self, kind: Kind) -> Option<Thing> {
        match kind {
            Kind::Body => Some(Thing::Body),
            Kind::Tool => (self.body.tool != Tool::Hand && self.at < 0).then_some(Thing::Tool(self.body.tool)),
            Kind::Vessel => { let n = self.helm().or(match self.target { Some(Target::Boat(n)) => Some(n), _ => None }).or_else(|| self.fleet.near(self.body.pos + ahead(self.body.yaw) * 1.2, 4.5))?; self.fleet.boats.get(n as usize).map(|b| Thing::Vessel(b.id)) }
            Kind::Part => { if self.helm().is_some() { return None; } let h = self.works.raycast(self.body.eye(), self.body.look(), 7.0)?; let q = self.works.get(h.structure)?.parts.get(h.part)?; Some(Thing::Part(h.structure, q.cell.to_array(), q.id)) }
        }
    }
    /// Where a thing is in the world (for the ring of a spell, and its shimmer).
    pub fn where_is(&self, t: &Thing) -> Option<Vec3> {
        match t {
            Thing::Body => Some(self.body.pos), Thing::Tool(_) => Some(self.body.pos),
            Thing::Vessel(v) => self.fleet.boats.iter().find(|b| b.id == *v).map(|b| b.pos),
            Thing::Part(s, c, id) => { let s = self.works.get(*s)?; s.parts.iter().find(|q| q.cell.to_array() == *c && q.id == *id)?; Some(s.root().transform_point3(vec3((c[0] as f32 + 0.5) * kit::CELL, c[1] as f32 * kit::RISE, (c[2] as f32 + 0.5) * kit::CELL))) }
        }
    }
    /// Casts a spell, by id or name, on what the player holds, looks at or sits in. It asks for no book and takes no
    /// payment: that is the cast key's business (`Act::Cast`), and this is what it and a typed command both end in.
    pub fn cast(&mut self, spell_id: &str) -> Result<String, String> {
        let Some((n, sp)) = spell(spell_id) else { return Err(format!("There is no spell called {spell_id}")) };
        let Some(t) = self.aimed(sp.kind) else { return Err(aim_words(sp)) };
        self.enchant(n, t)
    }
    fn can_enchant(&self, n: u32, t: &Thing) -> Result<(), String> {
        fits(n, t)?; let c = self.charms.of(t); let sp = &SPELLS[n as usize];
        if c.bit(n) { return Err(format!("{} is already on {}", sp.name, t.name())); }
        if c.count() >= MOST { return Err(format!("Two enchantments is all {} will hold. Lift one first", t.name())); }
        Ok(())
    }
    fn enchant(&mut self, n: u32, t: Thing) -> Result<String, String> {
        self.can_enchant(n, &t)?; let sp = &SPELLS[n as usize];
        self.charms.put(t, n);
        let at = self.where_is(&t).unwrap_or(self.body.pos) + Vec3::Y * 0.9;
        for e in [Event::Sound(Cue::Learn, Some(at), 0.9), Event::Sound(Cue::Bell, Some(at), 0.5), Event::Burst(at, RUNE, 26), Event::Burst(at + Vec3::Y * 0.4, GOLD, 12), Event::Made(format!("spell:{}", sp.id))] { self.charms.tell(e); }
        Ok(format!("{} is on {}", sp.name, t.name()))
    }
    /// Takes a spell off again. Nothing comes back for it.
    pub fn lift(&mut self, at: usize, spell_id: &str) -> Result<String, String> {
        let Some((n, sp)) = spell(spell_id) else { return Err("No such spell".into()) };
        let Some(o) = self.charms.on.get_mut(at).filter(|o| o.1.bit(n)) else { return Err("It is not on that".into()) };
        o.1.0 &= !(1 << n); let t = o.0; self.charms.on.retain(|o| o.1.any());
        self.charms.tell(Event::Sound(Cue::Remove, None, 0.5));
        Ok(format!("{} lifted from {}", sp.name, t.name()))
    }
    /// A thing's name with what is on it: "Skiff · Swift, Stormproof".
    pub fn charmed_name(&self, t: &Thing) -> String { let c = self.charms.of(t); let mut name = t.name(); if let Some(r) = name.strip_prefix("the ") { name = r.to_string(); } let name = { let mut c = name.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }; if c.any() { format!("{name} · {}", c.words()) } else { name } }
    /// The spell the cast key would cast, what on, and why not if it cannot be: None when no spell is chosen or there is nothing to cast it on.
    fn offer(&self) -> Option<(u32, Thing, String)> {
        let (n, sp) = spell(&self.charms.chosen)?; if !self.charms.knows(sp.id) && !self.creative() { return None; }
        let t = self.aimed(sp.kind)?;
        let no = match self.can_enchant(n, &t) { Err(e) if self.charms.of(&t).bit(n) => { let _ = e; return None } Err(e) => e, Ok(()) => if self.can_pay(&[sp.cost]) { String::new() } else { format!("It costs {}", cost_words(sp.cost)) } };
        Some((n, t, no))
    }
}

/// The bag first, what will not fit to the store at home.
fn give(g: &mut Game, i: Item, n: u16, at: Vec3, ev: &mut Events) {
    if n == 0 { return; }
    let t = if g.creative() { g.body.bag.add(i, n); n } else { g.body.take(i, n) }; g.body.store.add(i, n - t);
    ev.push(Event::Took(i, n, at)); ev.push(Event::Float(at, format!("+{n} {}", if n == 1 { i.name() } else { i.plural() }), Tone::Good));
}
fn chunk_of(p: Vec3) -> (i32, i32) { ((p.x / crate::land::CHUNK).floor() as i32, (p.z / crate::land::CHUNK).floor() as i32) }
/// "240 m to the north-east".
fn way(from: Vec3, to: Vec3) -> String { let d = (to - from).with_y(0.0); let far = d.length(); let p = match bearing(d).1 { "N" => "north", "NE" => "north-east", "E" => "east", "SE" => "south-east", "S" => "south", "SW" => "south-west", "W" => "west", _ => "north-west" }; if far < 25.0 { "a few paces off".into() } else { format!("{:.0} m to the {p}", (far / 10.0).round() * 10.0) } }

/// Every step, after the hand has done its work: `ev` is what happened this step so far.
pub(crate) fn step(g: &mut Game, dt: f32, input: &Input, ev: &mut Events) {
    ev.append(&mut g.charms.run.told);
    let tool = g.body.tool; let held = g.charms.tool(tool);
    // What is on the body and the boats goes with them, for their own rules to read.
    g.body.charm = g.charms.body();
    for b in &mut g.fleet.boats { b.charm = g.charms.vessel(b.id); if b.charm.keeps() > 0.0 && b.hull < b.charm.keeps() { b.hull = b.charm.keeps(); } }
    if g.charms.run.tool != Some(tool) { if g.charms.run.tool.is_some() && held.any() && g.at < 0 { ev.push(Event::News(g.charmed_name(&Thing::Tool(tool)), Tone::Plain)); } g.charms.run.tool = Some(tool); }
    if held.tireless() { match tool { Tool::Torch => g.body.torch = 90.0, Tool::Lamp => g.body.lamp = 260.0, _ => {} } }
    if held.catch() > 1 && ev.iter().any(|e| matches!(e, Event::Sound(Cue::Net, ..))) {
        if let Some((n, at)) = ev.iter().rev().find_map(|e| if let Event::Took(Item::Fish, n, at) = e { Some((*n, *at)) } else { None }) { give(g, Item::Fish, n * (held.catch() - 1), at, ev); }
    }
    if held.returning() && !g.creative() && ev.iter().any(|e| matches!(e, Event::Sound(Cue::Spear, None, _))) { match tool { Tool::Bow => g.body.bag.add(Item::Arrow, 1), Tool::Crossbow => g.body.bag.add(Item::Bolt, 1), _ => {} } }
    // A strike is a swing that starts all at once; work is one that comes on slowly.
    let swing = g.body.swing; let was = std::mem::replace(&mut g.charms.run.swing, swing);
    if held.flame() && swing - was > 0.5 && !matches!(g.target, Some(Target::Find(_))) {
        let at = match &g.target { Some(Target::Ground(p, _)) => *p, _ => g.body.eye() + g.body.look() * 1.8 };
        if !matches!(tool, Tool::Shovel | Tool::Pick | Tool::Drill | Tool::Dredge) || !matches!(g.target, Some(Target::Ground(..))) { if crate::fire::ignite(g, at, 2.0, ev) { ev.push(Event::Burst(at, vec3(1.0, 0.5, 0.15), 10)); } }
    }
    if g.charms.body().lodestone() { draw_in(g, dt, ev); }
    parts(g);
    buried(g, dt, input, ev);
    gather(g, dt, input, ev);
}

/// Lodestone: what lies loose and is taken in one move slides to the hand, and is taken.
fn draw_in(g: &mut Game, dt: f32, ev: &mut Events) {
    if g.helm().is_some() || g.body.room() == 0 && !g.creative() { return; }
    let to = g.body.pos + Vec3::Y * 0.9; let mut take = None; let by = 6.0 * dt;
    let taken = &g.taken;
    for f in g.finds.values_mut().flatten().chain(g.drift.iter_mut()) {
        if !matches!(f.kind, FindKind::Driftwood | FindKind::Stone | FindKind::Shells | FindKind::Fruit) || taken.contains_key(&f.id) { continue; }
        let d = to - f.pos; let far = d.length(); if far > DRAW { continue; }
        if far < 1.1 { take = Some(*f); } else { f.pos += d / far * by.min(far); f.afloat = false; }
    }
    g.charms.run.drawn = (g.charms.run.drawn - dt).max(0.0);
    if let Some(f) = take { if g.charms.run.drawn <= 0.0 { g.charms.run.drawn = 0.25; g.take_find(f, ev); } }
}

/// The parts with something on them: wards stand where their parts are, bloom doubles what piled up this step.
fn parts(g: &mut Game) {
    g.charms.wards.clear();
    if !g.charms.on.iter().any(|o| matches!(o.0, Thing::Part(..))) { return; }
    let mut gone = false; let mut k = 0;
    for n in 0..g.charms.on.len() {
        let (t, c) = g.charms.on[n]; let Thing::Part(sid, cell, id) = t else { continue };
        let Some(s) = g.works.list.iter_mut().find(|s| s.id == sid) else { gone = true; g.charms.on[n].1 = Charm(0); continue };
        let root = s.root();
        let Some(q) = s.parts.iter_mut().find(|q| q.cell.to_array() == cell && q.id == id) else { gone = true; g.charms.on[n].1 = Charm(0); continue };
        if c.ward() { g.charms.wards.push((root.transform_point3(vec3((cell[0] as f32 + 0.5) * kit::CELL, cell[1] as f32 * kit::RISE + 1.0, (cell[2] as f32 + 0.5) * kit::CELL)), WARD)); }
        if g.charms.run.stock.len() <= k { g.charms.run.stock.push(q.stock); }
        let was = g.charms.run.stock[k]; let grew = q.stock - was;
        if c.bloom() > 1.0 && grew > 0.0 && grew < 1.0 && q.stock.is_finite() { q.stock += grew * (c.bloom() - 1.0); }
        g.charms.run.stock[k] = q.stock; k += 1;
    }
    // What was taken apart takes its spell with it.
    if gone { g.charms.on.retain(|o| o.1.any()); g.charms.run.stock.clear(); }
}

/// Chests: finding where they are a few at a time, the shovel striking one, the lid coming up, and the clues.
fn buried(g: &mut Game, dt: f32, _input: &Input, ev: &mut Events) {
    let me = g.body.pos; let at = chunk_of(me);
    g.charms.run.count = g.charms.run.count.wrapping_add(1);
    // One chunk now and then, the nearest first: looking is a search, and no step may be long.
    if g.charms.run.count % 5 == 0 && g.charms.run.all_at != Some(at) {
        let seed = g.atlas.seed; let known = &g.charms.run.chests;
        let next = (0..=FAR).find_map(|r| (-r..=r).flat_map(|j| (-r..=r).map(move |i| (i, j))).filter(|(i, j)| i.abs().max(j.abs()) == r).map(|(i, j)| (at.0 + i, at.1 + j)).find(|k| chests::candidate(seed, k.0, k.1).is_some() && !known.contains_key(k)));
        match next { Some(k) => { let c = chests::in_chunk(&g.land, k.0, k.1); g.charms.run.chests.insert(k, c); g.charms.run.at = None; } None => g.charms.run.all_at = Some(at) }
    }
    let mut look = false;
    if g.charms.run.at != Some(at) { g.charms.run.at = Some(at); look = true; let near: Vec<Chest> = g.charms.run.chests.values().flatten().filter(|c| c.top.distance(me) < NEAR).copied().collect(); g.charms.run.near = near; }
    // The ground has changed: has the shovel come down on a lid.
    let dug = g.land.rev != g.charms.run.rev;
    if dug || look {
        g.charms.run.rev = g.land.rev;
        let aim = match &g.target { Some(Target::Ground(p, _)) => *p, _ => me };
        for n in 0..g.charms.run.near.len() {
            let c = g.charms.run.near[n]; if c.top.distance(me) > 12.0 || g.charms.stage(&c) != Stage::Buried { continue; }
            if !g.land.solid(c.lid() + Vec3::Y * 0.12) {
                g.charms.found.push(c.id);
                ev.push(Event::Sound(Cue::Bump, Some(c.lid()), 1.0)); ev.push(Event::Shake(0.25)); ev.push(Event::Burst(c.lid() + Vec3::Y * 0.2, GOLD * 0.7, 8));
                ev.push(Event::News("It strikes wood. There is a chest down here".into(), Tone::Grand));
            } else if dug && vec2(c.top.x - aim.x, c.top.z - aim.z).length() < 4.5 && g.charms.run.thud <= 0.0 {
                g.charms.run.thud = 4.0; ev.push(Event::Sound(Cue::Bump, Some(aim), 0.5)); let rock = !chests::soft(g.land.ground_at(c.top - Vec3::Y * 0.25)); ev.push(Event::News(format!("A hollow thud. Something is buried {}{}", way(aim, c.top), if rock { ", under rock: a pick will get to it" } else { "" }), Tone::Plain));
            }
        }
    }
    g.charms.run.thud = (g.charms.run.thud - dt).max(0.0);
    // The shovel pulls toward what is buried near.
    g.charms.run.tug = (g.charms.run.tug - dt).max(0.0);
    if dowses(g.body.tool) && g.at < 0 && g.charms.run.tug <= 0.0 { if let Some((far, _)) = nearest_buried(g) { if far < 14.0 { g.charms.run.tug = 1.2 + far * 0.25; ev.push(Event::Shake(0.06)); ev.push(Event::Sound(Cue::Click, None, 0.25)); ev.push(Event::Float(g.body.eye() + g.body.look() * 1.3 - Vec3::Y * 0.3, if far < 3.0 { "The shovel pulls hard: dig here" } else if far < 7.0 { "The shovel pulls" } else { "The shovel stirs" }.into(), Tone::Plain)); } } }
    // The lid.
    if let Some((id, t)) = g.charms.run.opening {
        let Some(c) = g.charms.run.near.iter().find(|c| c.id == id).copied() else { g.charms.run.opening = None; return };
        let now = t + dt / LID;
        if t < 0.35 && now >= 0.35 { ev.push(Event::Burst(c.lid() + Vec3::Y * 0.35, GOLD, 24)); ev.push(Event::Sound(Cue::Discover, Some(c.lid()), 0.9)); }
        if now >= 1.0 { g.charms.run.opening = None; emptied(g, &c, ev); } else { g.charms.run.opening = Some((id, now)); }
    }
    // A page may have a map folded in it.
    if ev.iter().any(|e| matches!(e, Event::FoundPage(_))) && (g.charms.clues == 0 || g.rng.chance(0.5)) { clue(g, "Folded into it, a torn map page: an X", ev); }
}
fn dowses(t: Tool) -> bool { t == Tool::Shovel || t.id() == "compass" }
/// How far off the nearest chest still under the ground is, and where.
fn nearest_buried(g: &Game) -> Option<(f32, Vec3)> { g.charms.run.near.iter().filter(|c| g.charms.stage(c) == Stage::Buried).map(|c| (vec2(c.top.x - g.body.pos.x, c.top.z - g.body.pos.z).length(), c.top)).filter(|c| c.0 < DOWSE).min_by(|a, b| a.0.total_cmp(&b.0)) }
/// Tells of the nearest chest nobody has told of yet.
fn clue(g: &mut Game, how: &str, ev: &mut Events) -> bool {
    let me = g.body.pos; let ch = &g.charms;
    let Some(c) = ch.run.chests.values().flatten().filter(|c| !ch.opened.contains(&c.id) && !ch.found.contains(&c.id) && !ch.marked.iter().any(|m| m.id == c.id)).min_by(|a, b| a.top.distance_squared(me).total_cmp(&b.top.distance_squared(me))).copied() else { return false };
    let words = c.place.words().to_string();
    ev.push(Event::News(format!("{how} {words}, {}. It is on your compass", way(me, c.top)), Tone::Good)); ev.push(Event::Sound(Cue::Page, None, 0.6));
    g.charms.marked.push(Mark { id: c.id, at: c.top.to_array(), words }); g.charms.clues += 1; true
}
/// What was in it: a book, always while there is one left to learn, and treasure.
pub fn loot(g: &Game, c: &Chest) -> (Option<&'static Spell>, Vec<(Item, u16)>) {
    let h = |k: u64| chests::mix(c.id, k); let n = SPELLS.len();
    let book = (0..n).map(|k| &SPELLS[((h(1) >> 8) as usize + k) % n]).find(|s| !g.charms.knows(s.id));
    let mut out = vec![(Item::Pearl, 1 + (h(2) % 3) as u16)];
    if h(3) % 3 == 0 || book.is_none() { out.push((Item::Gem, 1 + (h(4) % 2) as u16 + book.is_none() as u16)); }
    let stuff: &[(&str, Item, u16)] = match c.place { Place::Beach => &[("glass", Item::Shell, 4), ("copper", Item::Scrap, 2)], Place::Wreck => &[("iron", Item::Scrap, 5), ("copper", Item::Scrap, 2)], Place::Cave => &[("iron", Item::Ore, 4), ("copper", Item::Ore, 2)], _ => &[("copper", Item::Ore, 3), ("glass", Item::Stone, 3)] };
    // The made things, where the game has them; what they are made of, where it has not.
    for &(id, or, k) in stuff { let i = Item::from_id(id).unwrap_or(or); match out.iter_mut().find(|o| o.0 == i) { Some(o) => o.1 += k, None => out.push((i, k)) } }
    (book, out)
}
fn emptied(g: &mut Game, c: &Chest, ev: &mut Events) {
    let (book, things) = loot(g, c); let at = c.lid() + Vec3::Y * 0.5;
    g.charms.opened.push(c.id); g.charms.found.retain(|f| *f != c.id); g.charms.marked.retain(|m| m.id != c.id);
    for &(i, n) in &things { give(g, i, n, at, ev); }
    let recap: Vec<String> = book.iter().map(|b| format!("The Book of {}", b.name)).chain(things.iter().map(|&(i, n)| format!("{n} {}", if n == 1 { i.name() } else { i.plural() }))).collect();
    let (title, text) = match book {
        Some(b) => { g.charms.known.push(b.id.into()); if g.charms.chosen.is_empty() { g.charms.chosen = b.id.into(); } ev.push(Event::Learned(format!("spell:{}", b.id))); ev.push(Event::Sound(Cue::Learn, None, 0.8));
            (format!("The Book of {}", b.name), format!("Under the lid, wrapped in oilcloth, a book. It teaches {}: {}. It is cast on: {}, for {} a time. Choose it on the Spells sheet, hold or look at the thing, and hold the cast key. A thing holds two enchantments, and any can be lifted again.", b.name, low(b.does), low(b.on), cost_words(b.cost))) }
        None => ("An old sea chest".into(), "No book in this one: you have read them all. Whoever buried it left the rest.".into()),
    };
    ev.push(Event::Made("chest".into()));
    g.charms.run.card = Some(Card { kicker: format!("Buried {}", c.place.words()), title, text, recap, answers: vec![("Take it all".into(), String::new())] });
}
/// The chest a hand could open now.
fn chest_at_hand(g: &Game) -> Option<Chest> {
    if g.helm().is_some() || g.charms.found.is_empty() { return None; } let (eye, look) = (g.body.eye(), g.body.look());
    g.charms.run.near.iter().filter(|c| g.charms.stage(c) == Stage::Bare).find(|c| { let d = c.lid() + Vec3::Y * 0.2 - eye; d.length() < 3.6 && d.normalize_or_zero().dot(look) > 0.5 }).copied()
}

/// The cast key held (or a prompt tapped once): light gathers, a ring turns, and at the full it is cast and paid for.
fn gather(g: &mut Game, dt: f32, input: &Input, ev: &mut Events) {
    // A tap casts by itself; a key casts for as long as it is held.
    if input.cast { g.charms.run.auto = 0; }
    let tapped = g.charms.run.auto > 0; if tapped { g.charms.run.auto = 1; }
    if !(input.cast || tapped) || g.talk.is_some() { g.charms.run.cast = 0.0; g.charms.run.cast_on = None; return; }
    // Cast or refused: nothing more till the key comes up.
    if g.charms.run.cast < 0.0 { if !input.cast { g.charms.run.cast = 0.0; g.charms.run.auto = 0; } return; }
    let refuse = |g: &mut Game, why: String, ev: &mut Events| { g.charms.run.cast = -1.0; g.charms.run.cast_on = None; g.charms.run.auto = 0; ev.push(Event::Sound(Cue::Deny, None, 0.5)); ev.push(Event::News(why, Tone::Bad)); };
    let (n, t) = match g.offer() { None => { let why = nothing_to_cast(g); return refuse(g, why, ev) } Some((_, _, no)) if !no.is_empty() => return refuse(g, no, ev), Some((n, t, _)) => (n, t) };
    if g.charms.run.cast_on != Some(t) { g.charms.run.cast_on = Some(t); g.charms.run.cast = 0.0; ev.push(Event::Sound(Cue::Bell, None, 0.35)); }
    g.charms.run.cast_at = if matches!(t, Thing::Tool(_) | Thing::Body) { g.body.pos } else { g.where_is(&t).unwrap_or(g.body.pos) };
    let was = g.charms.run.cast; let now = was + dt / CAST; g.charms.run.cast = now;
    // Motes of light drawn in, four times on the way.
    if (was * 4.0).floor() != (now * 4.0).floor() { let a = now * 9.0; ev.push(Event::Burst(g.charms.run.cast_at + vec3(a.cos(), 1.0, a.sin()) * 0.8, RUNE, 5)); ev.push(Event::Sound(Cue::Click, None, 0.2 + 0.1 * now.min(1.0))); }
    if now < 1.0 { return; }
    let sp = &SPELLS[n as usize]; g.charms.run.cast = -1.0; g.charms.run.cast_on = None; g.charms.run.auto = 0;
    let near = g.near_home(); let paid = g.creative() || pay(&[sp.cost], &mut g.body.bag, near.then_some(&mut g.body.store));
    if !paid { ev.push(Event::News(format!("It costs {}", cost_words(sp.cost)), Tone::Bad)); return; }
    match g.enchant(n, t) { Ok(said) => { ev.append(&mut g.charms.run.told); ev.push(Event::News(format!("{said}. {}", sp.does), Tone::Grand)); g.charms.chosen.clear(); } Err(e) => { give(g, sp.cost.0, sp.cost.1, g.body.pos, ev); ev.push(Event::News(e, Tone::Bad)); } }
}
fn nothing_to_cast(g: &Game) -> String {
    match spell(&g.charms.chosen) {
        None if g.charms.known.is_empty() => "You know no spells yet. They are in books, in chests buried about these seas".into(),
        None => "Choose a spell first, on the Spells sheet".into(),
        Some((n, sp)) => match g.aimed(sp.kind) { None => aim_words(sp), Some(t) if g.charms.of(&t).bit(n) => format!("{} is already on {}", sp.name, t.name()), Some(_) => "You have not found that book".into() },
    }
}

/// A press, before anything else has it. True if it was ours.
pub(crate) fn press(g: &mut Game, a: Act) -> bool {
    match a {
        Act::Cast => { g.charms.run.auto = 2; if g.charms.run.cast < 0.0 { g.charms.run.cast = 0.0; } true }
        Act::Use => {
            if g.charms.run.opening.is_some() { return true; }
            if let Some(c) = chest_at_hand(g) { g.charms.run.opening = Some((c.id, 0.0)); g.charms.tell(Event::Sound(Cue::Open, Some(c.lid()), 0.9)); return true; }
            // Talk in a village now and then turns to what is said to be buried near.
            if matches!(g.target, Some(Target::Person(_))) && g.charms.marked.len() < 2 && g.rng.chance(if g.charms.clues == 0 { 0.6 } else { 0.25 }) { let mut ev = vec![]; clue(g, "Word in the village is that something lies", &mut ev); g.charms.run.told.append(&mut ev); }
            false
        }
        _ => false,
    }
}
/// Something asked from a sheet or a card, before anything else has it. True if it was ours.
pub(crate) fn ask(g: &mut Game, a: &Ask) -> bool {
    match a {
        Ask::Answer(_) | Ask::CloseCard if g.charms.run.card.is_some() && g.talk.is_none() => { g.charms.run.card = None; g.charms.tell(Event::Sound(Cue::Close, None, 0.5)); true }
        Ask::Spell(id) => { if id.is_empty() || g.charms.chosen == *id { g.charms.chosen.clear(); } else if let Some((_, sp)) = spell(id) { if g.charms.knows(sp.id) || g.creative() { g.charms.chosen = sp.id.into(); g.charms.say(format!("{} is ready: {}", sp.name, match sp.kind { Kind::Tool => "hold the tool and hold the cast key", Kind::Vessel => "look at a boat, or sit at her helm, and hold the cast key", Kind::Part => "look at a part of your home and hold the cast key", Kind::Body => "hold the cast key" }), Tone::Good); g.charms.tell(Event::Sound(Cue::Click, None, 0.4)); } else { g.charms.say("You have not found that book", Tone::Bad); } } true }
        Ask::Lift(n, id) => { match g.lift(*n as usize, id) { Ok(t) => g.charms.say(t, Tone::Plain), Err(t) => g.charms.say(t, Tone::Bad) } true }
        _ => false,
    }
}
/// The card of a chest just opened, if it is up.
pub(crate) fn card(g: &Game) -> Option<Card> { g.charms.run.card.clone() }
/// Breath is the body's own measure: doubled where the rest of its fit is worked out.
pub(crate) fn fit(c: &Charms, body: &mut crate::body::Body) { body.fit.breath *= c.body().breath(); }

/// What the screen says, with ours added: the chest to open, the spell to cast, the compass marks, the shovel's pull.
pub(crate) fn hud(g: &Game, mut h: Hud) -> Hud {
    let b = &g.body;
    for m in &g.charms.marked { let d = Vec3::from(m.at) - b.pos; let far = vec2(d.x, d.z).length(); if far < 3000.0 { h.blips.push(Blip { angle: wrap(yaw_of(d) - b.yaw), far, icon: "mark", label: "Buried chest".into(), strong: far < 150.0 }); } }
    if dowses(b.tool) && g.at < 0 && g.helm().is_none() { if let Some((far, _)) = nearest_buried(g) { h.meters.push(Meter { id: "dowse", label: "Something buried", value: (1.0 - far / DOWSE).clamp(0.02, 1.0), tone: if far < 3.0 { Tone::Good } else { Tone::Plain } }); } }
    if let Some(c) = chest_at_hand(g) { let _ = c; h.prompts.insert(0, Prompt { act: Act::Use, text: "Open the chest".into(), work: 0.0, no: String::new() }); h.prompts.truncate(4); }
    else if let Some((_, t)) = g.charms.run.opening { h.prompts.clear(); h.prompts.push(Prompt { act: Act::Use, text: "The lid comes up".into(), work: t, no: String::new() }); }
    if let Some((n, t, no)) = g.offer() { let sp = &SPELLS[n as usize]; h.prompts.truncate(3); h.prompts.push(Prompt { act: Act::Cast, text: format!("Cast {} on {} · {} (hold)", sp.name, t.name(), cost_words(sp.cost)), work: g.charms.run.cast.clamp(0.0, 1.0), no }); }
    // A boat with something on her says so wherever she is named.
    if let Some(Target::Boat(n)) = g.target { if let Some(v) = g.fleet.boats.get(n as usize) { let c = g.charms.vessel(v.id); if c.any() { if let Some(p) = h.prompts.iter_mut().find(|p| p.act == Act::Use && p.text.starts_with("Board")) { p.text = format!("{} · {}", p.text, c.words()); } } } }
    if let (Some(d), Some(n)) = (&mut h.dials, g.helm()) { if let Some(v) = g.fleet.boats.get(n as usize) { let c = g.charms.vessel(v.id); if c.any() { d.name = format!("{} · {}", d.name, c.words()); } } }
    h
}
/// What the chart says of buried things: the nearest that somebody told of.
pub(crate) fn rumour(g: &Game) -> String { let me = g.body.pos; g.charms.marked.iter().min_by(|a, b| Vec3::from(a.at).distance_squared(me).total_cmp(&Vec3::from(b.at).distance_squared(me))).map_or(String::new(), |m| format!("A chest is said to lie {}, {}", m.words, way(me, m.at.into()))) }

/// The Spells sheet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpellSheet { pub rows: Vec<SpellRow>, pub chosen: String, /// What is enchanted: its place in the list (for lifting), its name, the spells on it.
    pub on: Vec<(u8, String, Vec<(&'static str, &'static str)>)>, pub opened: u32, pub clues: Vec<String>, /// What the cast key would do now, or why not.
    pub now: String }
#[derive(Clone, Debug, PartialEq)]
pub struct SpellRow { pub spell: &'static Spell, pub known: bool, pub can_pay: bool }
pub(crate) fn sheet(g: &Game) -> SpellSheet {
    let free = g.creative(); let me = g.body.pos;
    SpellSheet {
        rows: SPELLS.iter().map(|s| SpellRow { spell: s, known: free || g.charms.knows(s.id), can_pay: g.can_pay(&[s.cost]) }).collect(), chosen: g.charms.chosen.clone(),
        on: g.charms.on.iter().enumerate().filter(|o| o.1.1.any()).map(|(n, o)| (n as u8, g.charmed_name(&o.0).split(" · ").next().unwrap_or("").to_string(), o.1.spells().map(|s| (s.id, s.name)).collect())).collect(),
        opened: g.charms.opened.len() as u32, clues: g.charms.marked.iter().map(|m| format!("A chest {}, {}", m.words, way(me, m.at.into()))).collect(),
        now: match g.offer() { Some((n, t, no)) if no.is_empty() => format!("The cast key will put {} on {}", SPELLS[n as usize].name, t.name()), Some((_, _, no)) => no, None if g.charms.chosen.is_empty() => String::new(), None => nothing_to_cast(g) },
    }
}
