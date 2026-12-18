//! Getting on: the workbench's tree with the gates of loop.md, the six chapters and their two endings (purpose.ts), the
//! standing goals (todo.ts), Renown, the pages (lore.ts), skills that grow by use (living.ts), and what relics do.
//!
//! All of it is told by events and nothing else. Nothing here reads a real clock, rolls a die, runs out or is lost by being
//! away: no streaks, no deadlines, and after the ending the line asks for nothing more.
use crate::{body::{Body, Fit, Mode}, clock::{self, Clock}, event::{Cue, Event, Events, Tone}, ids::*, input::Difficulty, items::*, kit, life, seas, solid::On, vessel::{self, Fittings}};
use serde::{Deserialize, Serialize};
mod arc;
mod coach;
mod lore;
#[cfg(test)]
mod tests;
mod tree;
use arc::{By, CHAPTERS, Chapter, ENDINGS, GOALS, RANKS, STANDING, Step, Where};
pub use coach::{Coach, STUCK, Seek, getting, keyed, keys_in, mark, tool_about, tool_getting};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch { Water, Deep, Land, Boat, Air, Building, People }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind { Tool, Gear, Fitting, Plan, Knack }
pub struct Node { pub id: &'static str, pub name: &'static str, pub branch: Branch, pub tier: u8, pub needs: &'static [&'static str], pub bill: &'static [(Item, u16)], pub kind: NodeKind, pub gives: &'static [&'static str], /// For gear: where it is worn ("face", "feet", "back", "body", "chest", "head", "legs", "belt").
    pub slot: &'static str }
pub fn tree() -> &'static [Node] { tree::TREE }
pub fn node(id: &str) -> Option<&'static Node> { tree().iter().find(|n| n.id == id) }
pub struct Page { pub id: &'static str, pub place: &'static str, pub title: &'static str, pub text: &'static str }
pub fn lore() -> &'static [Page] { lore::LORE }
/// The places pages are found, as a journal heads them, and where to look for what has not been.
pub const PLACES: [(&str, &str); 5] = [("The wreck", "In the scrap round the barge on the seabed"), ("The old camp", "Behind the first trees, by day"), ("The tide line", "Along the tide line, with the driftwood"), ("The radio", "On the radio at night, once a mast stands"), ("Handed over", "From the people met")];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeState { Locked, Open, Payable, Learned }
#[derive(Clone, Debug, PartialEq)]
pub struct GoalView { pub label: String, pub done: u32, pub of: u32, pub met: bool, pub reward: String }
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ChapterView { pub n: u8, pub title: String, pub goal: String, pub why: String, pub opens: String, pub steps: Vec<GoalView>, pub closed: u8 }
/// A card to be read and answered: a chapter closed, a page found, an ending to choose.
#[derive(Clone, Debug, PartialEq)]
pub struct Card { pub kicker: String, pub title: String, pub text: String, pub recap: Vec<String>, /// What each answer says, and a line under it ("" for none). The first is always safe to give by closing the card.
    pub answers: Vec<(String, String)> }
/// A chapter closed: which, on what day, and what its recap said.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Closed { pub n: u8, pub day: u32, pub recap: Vec<String> }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub learned: Vec<String>, /// Gear by its node's id, and relics as "relic:<id>".
    pub worn: Vec<String>, pub renown: u32, pub seas: Vec<SeaId>, pub species: Vec<Species>, pub pages: Vec<String>, pub relics: Vec<Relic>, /// Chapters closed: the one open is `chapter + 1`.
    pub chapter: u8, /// Everything counted, ever.
    pub counts: std::collections::BTreeMap<String, u32>, /// 0 went home, 1 stayed free at sea.
    pub ending: Option<u8>, #[serde(skip)] pub cards: Vec<Card>,
    pub closed: Vec<Closed>,
    /// Metres swum, seconds under, things gathered.
    pub skills: [f32; 3],
    /// Cards not read yet, by key: kept in the save, so one is never lost by closing the game.
    unread: Vec<String>,
    /// What the counts stood at when the open chapter began, for its recap.
    opened: std::collections::BTreeMap<String, u32>, opened_day: u32,
    /// The goals that stand, and what each one's count stood at when it was taken up; and the goals done.
    standing: Vec<(String, u32)>, done: Vec<String>,
    /// The day as heard here: kept in step by `dt` and every dawn.
    clock: Clock,
    #[serde(skip)] now: Now,
    /// How long the same thing has been asked, and which steps of the open chapter have been said to be done (coach.rs).
    #[serde(skip)] lingered: coach::Lingered, #[serde(skip)] ticked: Option<(u8, u8)>,
}
/// How things stood with the body at the last step: what the line goes by.
#[derive(Clone, Debug)]
struct Now { fed: f32, warmth: f32, full: bool, ashore: bool, in_bag: bool, have: Stock, /// Left the land, not yet sure it was for the water (a jump leaves it too).
    leaving: bool, /// Plates being straightened this step: counted as off, so that they go back on whole.
    mend: bool }
impl Default for Now { fn default() -> Self { Self { fed: 100.0, warmth: 1.0, full: false, ashore: false, in_bag: false, have: Stock::default(), leaving: false, mend: false } } }

/// Renown for each thing that marks progress (size.ts). A record, never a price and never a gate.
const FIRST_PART: u32 = 3;
const GUIDE: u32 = 5;
const LORE: u32 = 8;
const NIGHT: u32 = 6;
const SIZE: u32 = 10;
const CHAPTER: u32 = 25;
/// Nights that still count toward Renown: after them a night is only a night.
const NIGHTS_PAID: u32 = 10;
/// What each skill's ranks are measured in: rank r is reached at `per * r * (r + 1) / 2`, up to ten.
const SKILL_PER: [f32; 3] = [40.0, 20.0, 8.0];
const SKILL_MOST: f32 = 10.0;
/// Sizes of home marked once each.
const SIZES: [u32; 6] = [50, 100, 200, 400, 800, 1600];

/// What a builder drone gains from what is known: parts a trip, pace, how often squid come, and the odds one is thrown off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DroneFit { pub carry: u8, pub pace: f32, pub squid: f32, pub shock: f32 }

/// The six chapters' words: title, goal, why, what each opens.
pub fn arc_words() -> Vec<[&'static str; 4]> { CHAPTERS.iter().map(|c| [c.title, c.goal, c.why, c.opens]).collect() }

/// What a relic does while it is worn.
pub fn relic_power(r: Relic) -> &'static str {
    match r {
        Relic::SuckerRing => "It grips whatever you carry: 8 more in the bag",
        Relic::SerpentScale => "As broad as a shield: takes two blows, and is whole again by morning",
        Relic::BackMoss => "Something always grows in it: hunger comes on a fifth slower",
        Relic::SternLantern => "Never needs filling: a light on the bow of every boat you take out",
        Relic::SealSkin => "The cold hardly finds you, and you swim a tenth faster",
        Relic::StormGlass => "A blue spark in the engine: the tug runs as if it were tuned",
        Relic::DeepTooth => "The deep lets you by: 10 seconds more breath, and a sub that bears more water over it",
        // (BOSSES) Trophies: they lend nothing but the telling.
        Relic::KrakenBeak | Relic::ScarJaw | Relic::CaptainSabre | Relic::ColossusEye | Relic::MotherClaw | Relic::RocFeather | Relic::WyrmFang | Relic::SpawnLure => "A trophy: set it on a plinth, where it can be seen",
    }
}

/// The one thing to do next.
#[derive(Clone, Copy)]
enum Do { Warm, OffLand, Stow, Eat, Gather(Item, u16, Option<&'static Node>), Make(&'static Node), Step(&'static Step), Lesson(&'static str, &'static str), Sleep(&'static str), Choose, Rest }

fn plural(n: u32, one: &str, many: &str) -> String { format!("{n} {}", if n == 1 { one } else { many }) }
/// A node's name inside a sentence: "the shell knife", "the Be-12 Chayka".
fn the(n: &Node) -> String { if matches!(n.id, "mbr2" | "be12" | "be200" | "lun" | "srn6" | "v6") { format!("the {}", n.name) } else { format!("the {}", n.name.to_lowercase()) } }
fn many(i: Item, n: u16) -> String { format!("{n} {}", if n == 1 { i.name() } else { i.plural() }.to_lowercase()) }
/// Said inside a sentence: the first letter small.
fn low(s: &str) -> String { let mut c = s.chars(); match c.next() { Some(f) => f.to_lowercase().chain(c).collect(), None => String::new() } }
/// Whether one node must be had before another, for its needs.
fn leads(n: &Node, to: &Node) -> bool { to.needs.iter().any(|w| *w == n.id || node(w).is_some_and(|m| leads(n, m))) }
/// Taken on the land, and so by day.
fn of_land(i: Item) -> bool { matches!(i, Item::Stone | Item::Fruit | Item::Seed) }
/// Any one of these lets a thing be gathered; the first is the one to be told of. Empty: hands will do.
fn source(i: Item) -> &'static [&'static str] { match i { Item::Fish => &["net", "spear"], Item::Pearl => &["mask"], Item::Ore => &["tank", "sub", "drill"], Item::Gem => &["drill"], _ => &[] } }

impl Progress {
    pub fn knows(&self, id: &str) -> bool { self.learned.iter().any(|l| l == id) }
    /// How often something has been counted.
    pub fn count(&self, key: &str) -> u32 { self.counts.get(key).copied().unwrap_or(0) }
    fn add(&mut self, key: &str, n: u32) { if let Some(c) = self.counts.get_mut(key) { *c = c.saturating_add(n); } else { self.counts.insert(key.into(), n); } }
    fn most(&mut self, key: &str, n: f32) { if n.is_finite() && n as u32 > self.count(key) { self.counts.insert(key.into(), n as u32); } }
    /// Counts a thing; true if this was the first.
    fn first(&mut self, key: &str) -> bool { self.add(key, 1); self.count(key) == 1 }

    pub fn state(&self, node: &Node, bag: &Stock, store: &Stock, free: bool) -> NodeState {
        if self.knows(node.id) { return NodeState::Learned; }
        if free { return NodeState::Payable; }
        if !node.needs.iter().all(|w| self.knows(w)) { return NodeState::Locked; }
        if node.bill.iter().all(|&(i, n)| bag.get(i) as u32 + store.get(i) as u32 >= n as u32) { NodeState::Payable } else { NodeState::Open }
    }
    /// Learns a node; the caller has paid, and has seen that what it needs is known (in Creative nothing is asked). Gear goes
    /// straight on. False if there is no such node or it is known already.
    pub fn learn(&mut self, id: &str, events: &mut Events) -> bool {
        let Some(n) = node(id) else { return false };
        if self.knows(id) { return false; }
        self.learned.push(id.into());
        if n.kind == NodeKind::Gear { self.worn.retain(|w| node(w).is_none_or(|m| m.slot != n.slot)); self.worn.push(id.into()); }
        events.push(Event::Learned(id.into()));
        true
    }
    fn wearing(&self, id: &str) -> bool { self.worn.iter().any(|w| w == id) && self.knows(id) }
    fn relic(&self, r: Relic) -> bool { self.relics.contains(&r) && self.worn.iter().any(|w| w.strip_prefix("relic:") == Some(r.id())) }
    /// Swimming, diving and foraging: 0 to 10 each.
    pub fn ranks(&self) -> [u32; 3] { std::array::from_fn(|k| (((1.0 + 8.0 * self.skills[k].max(0.0) / SKILL_PER[k]).sqrt() - 1.0) / 2.0).floor().min(SKILL_MOST) as u32) }
    /// How long handwork takes, by practice: 1 at first, down to 0.5.
    pub fn work(&self) -> f32 { 1.0 - 0.05 * self.ranks()[2] as f32 }
    /// Renown's name as it stands, and where the next begins (None at the last).
    pub fn rank(&self) -> (&'static str, Option<u32>) { let k = RANKS.iter().rposition(|r| self.renown >= r.0).unwrap_or(0); (RANKS[k].1, RANKS.get(k + 1).map(|r| r.0)) }
    pub fn drones(&self) -> DroneFit { DroneFit { carry: if self.knows("rovRack") { 5 } else { 3 }, pace: if self.knows("rovThrust") { 1.4 } else { 1.0 }, squid: if self.knows("rovLamps") { 0.5 } else { 1.0 }, shock: if self.knows("rovShock") { 0.6 } else { 0.0 } } }

    /// What gear, skills and relics do to a body.
    pub fn fit(&self, d: Difficulty) -> Fit {
        let [swim, dive, _] = self.ranks(); let yes = |b: bool, v: f32| if b { v } else { 0.0 };
        let mut f = Fit::default();
        for (id, n) in [("ropebag", 8), ("netsack", 12), ("framepack", 12), ("basket", 16), ("cache", 4), ("locker", 4)] { if self.knows(id) { f.carry += n; } }
        for id in ["galley", "cot", "medchest"] { if self.knows(id) { f.lives += 1; } }
        f.breath += yes(self.wearing("mask"), 8.0) + if self.wearing("twintank") { 45.0 } else { yes(self.wearing("tank"), 25.0) } + yes(self.knows("trust"), 4.0) + dive as f32 + yes(self.relic(Relic::DeepTooth), 10.0);
        if self.wearing("wetsuit") { f.breath *= 1.1; f.warm = 3.0; }
        f.swim = (1.0 + if self.wearing("longfins") { 0.4 } else { yes(self.wearing("fins"), 0.25) }) * (1.0 + 0.03 * swim as f32) * (1.0 + yes(self.knows("trust"), 0.05));
        f.walk = 1.0 + yes(self.wearing("boots"), 0.2);
        f.sink = 1.0 + yes(self.wearing("belt"), 0.5);
        f.hunger = (1.0 - yes(self.knows("galley"), 0.25)) * (1.0 - yes(self.knows("habitat"), 0.1)) * (1.0 - yes(self.relic(Relic::BackMoss), 0.2));
        f.meal = 1.0 + yes(self.knows("smoke"), 0.5);
        if !self.now.mend { for (id, n) in [("vest", 2), ("helmet", 1), ("greaves", 1)] { if self.wearing(id) { f.armour += n; } } if self.relic(Relic::SerpentScale) { f.armour += 2; } }
        if self.relic(Relic::SuckerRing) { f.carry += 8; }
        if self.relic(Relic::SealSkin) { f.warm *= 3.0; f.swim *= 1.1; }
        if d == Difficulty::Creative { f.lives = f.lives.max(6); f.carry = f.carry.max(999); f.swim = f.swim.max(1.4); }
        f
    }
    /// And what fittings and relics do to a boat.
    pub fn fittings(&self) -> Fittings {
        Fittings { engine: self.knows("engine") || self.relic(Relic::StormGlass), ice_hull: self.knows("icehull"), deep_hull: self.knows("hull") || self.relic(Relic::DeepTooth), trawl: self.knows("boatNet"), lamp: self.knows("boatLamp") || self.relic(Relic::SternLantern), arm: self.knows("boatArm") }
    }
    /// What the hand can hold, in the order it goes round them. The shovel is the one tool there from the start.
    pub fn tools(&self) -> Vec<Tool> {
        [Tool::Hand, Tool::Knife, Tool::Spear, Tool::Net, Tool::Shovel, Tool::Pick, Tool::Drill, Tool::Dredge, Tool::Telescope, Tool::Torch, Tool::Lamp, Tool::Horn, Tool::Bow, Tool::Crossbow].into_iter().filter(|&t| matches!(t, Tool::Hand | Tool::Shovel) || self.knows(t.id())).collect()
    }
    /// Whether a part or a boat may be made, and if not which node opens it (its id).
    /// What keeps the sea out, and what pumps it out, wait for the hull plating (loop.md) whatever the kit says of them.
    pub fn may_build(&self, id: PartId) -> Result<(), &'static str> {
        let plan = kit::spec(id).plan;
        self.open(match id { PartId::Hull | PartId::Glass | PartId::Lock if plan.is_empty() => "hull", PartId::Pump if plan.is_empty() => "pump", _ => plan })
    }
    pub fn may_sail(&self, id: VesselId) -> Result<(), &'static str> { self.open(vessel::spec(id).plan) }
    /// A plan nobody can learn shuts nothing.
    fn open(&self, plan: &'static str) -> Result<(), &'static str> { if plan.is_empty() || self.knows(plan) || node(plan).is_none() { Ok(()) } else { Err(plan) } }

    /// Reads what happened, counts it, closes chapters, pays Renown, queues cards.
    pub fn tick(&mut self, dt: f32, happened: &Events, body: &Body, size: u32, out: &mut Events) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 1.0) } else { 0.0 };
        self.clock.tick(dt * if body.mode == Mode::Asleep { 30.0 } else { 1.0 });
        self.look(body);
        self.practise(dt, body, out);
        for e in happened { self.hear(e, body, out); }
        while let Some(&mark) = SIZES.get(self.count("sizes") as usize) { if size < mark { break; } self.add("sizes", 1); self.earn(SIZE, &format!("Home has grown to {mark}"), out); }
        self.settle(out);
        self.tick_off(out);
        self.close(out);
        self.linger(dt);
        // A card waits until whoever reads it is out of the water.
        if self.cards.is_empty() && (!body.wet || matches!(body.mode, Mode::Helm(_))) { while let Some(key) = self.unread.first() { if let Some(c) = self.card(key) { self.cards.push(c); break; } self.unread.remove(0); } }
    }
    fn look(&mut self, body: &Body) {
        let n = &mut self.now; n.mend = false;
        n.fed = body.fed; n.warmth = body.warmth; n.full = body.room() == 0;
        n.in_bag = body.bag.get(Item::Fish) > 0 || body.bag.get(Item::Fruit) > 0;
        for (k, h) in n.have.n.iter_mut().enumerate() { *h = body.bag.n[k].saturating_add(body.store.n[k]); }
        let on = body.floor.map(|f| f.on);
        n.ashore = on == Some(On::Ground) && body.pos.y > 0.3;
        if n.leaving { if n.ashore { n.leaving = false; } else if body.wet || matches!(body.mode, Mode::Helm(_)) || on == Some(On::Deck) { n.leaving = false; self.add("trips", 1); } }
    }
    fn practise(&mut self, dt: f32, body: &Body, out: &mut Events) {
        let before = self.ranks();
        if body.mode == Mode::Swim { let way = body.vel.x.hypot(body.vel.z); if way.is_finite() { self.skills[0] += way.min(6.0) * dt; } }
        if body.under && !matches!(body.mode, Mode::Helm(_)) { self.skills[1] += dt; }
        self.risen(before, out);
    }
    fn risen(&mut self, before: [u32; 3], out: &mut Events) {
        let now = self.ranks();
        if now[0] > before[0] { out.push(Event::News(format!("Swimming {}: 3% faster in the water", now[0]), Tone::Good)); }
        if now[1] > before[1] { out.push(Event::News(format!("Diving {}: a second more breath", now[1]), Tone::Good)); }
        if now[2] > before[2] { out.push(Event::News(format!("Foraging {}: quicker hands", now[2]), Tone::Good)); }
    }
    fn earn(&mut self, n: u32, what: &str, out: &mut Events) {
        if n == 0 { return; }
        let was = self.rank().0; self.renown = self.renown.saturating_add(n);
        out.push(Event::News(format!("{what} · Renown {n}"), Tone::Good));
        let is = self.rank().0; if is != was { out.push(Event::News(format!("They would call you {is} now"), Tone::Grand)); }
    }
    /// One thing that happened. What is said back is heard here again next step, so nothing said may be answered.
    fn hear(&mut self, e: &Event, body: &Body, out: &mut Events) {
        match e {
            Event::Took(i, n, _) => { let before = self.ranks(); self.add("took", *n as u32); self.add(i.id(), *n as u32); self.skills[2] += *n as f32; self.risen(before, out); }
            Event::Learned(id) => { self.add("made", 1); if node(id).is_some_and(|n| n.kind == NodeKind::Fitting) { self.add("boat", 1); } }
            Event::Ate(_) => self.add("ate", 1),
            Event::Slept => self.add("slept", 1),
            Event::NightAfloat => {
                self.add("nights", 1); let n = self.count("nights"); if n <= NIGHTS_PAID { self.earn(NIGHT, &format!("{} afloat", plural(n, "night", "nights")), out); }
                if self.count("part:mast") > 0 { if let Some(p) = self.unfound("The radio") { self.found(p, out); } }
            }
            Event::Dawn(day) => {
                self.clock.day = *day; if self.clock.at > 0.5 { self.clock.at = 0.0; }
                if self.chapter as usize >= CHAPTERS.len() && self.ending.is_none() { self.queue("end"); }
                if body.armour < self.fit(Difficulty::Medium).armour { self.now.mend = true; out.push(Event::News("Your plates are hammered straight again".into(), Tone::Plain)); }
            }
            Event::Depth(d) => self.most("depth", *d),
            Event::DugTo(d) => self.most("dug", *d),
            Event::InCave => self.most("cave", 1.0),
            Event::Ashore => { self.now.leaving = false; self.add("ashore", 1); }
            Event::AfloatByDark => self.now.leaving = true,
            Event::Planted => self.add("planted", 1),
            Event::LitLight => self.add("lit", 1),
            Event::SawSpecies(s) => if *s != Species::Gaunt && !self.species.contains(s) {
                self.species.push(*s); self.add("species", 1);
                let name = life::guide().iter().find(|g| g.species == *s).map_or(s.id(), |g| g.title);
                self.earn(GUIDE + if self.knows("coral") { 3 } else { 0 } + if self.knows("labbench") { 3 } else { 0 }, &format!("Field Guide: {name}"), out);
            },
            Event::FoundPage(id) => match if id.is_empty() { self.here(body) } else { lore().iter().find(|p| p.id == id) } {
                Some(p) => self.found(p, out),
                None => if id.is_empty() { out.push(Event::News("The sea has had the ink. Nothing left to read".into(), Tone::Plain)); },
            },
            Event::EnteredSea(id) => { if !self.seas.contains(id) { self.seas.push(*id); } if self.first(&format!("sea:{}", id.id())) { let s = seas::spec(*id); self.earn(s.renown, &format!("{}: {}", if s.mythical { "Found" } else { "A new sea" }, s.label), out); } }
            Event::FoundVillage(n) => if self.first(&format!("village:{n}")) { self.add("villages", 1); self.earn(5, "A village found", out); },
            Event::Boarded(_) => self.add("boarded", 1),
            Event::Flew => if self.first("flew") { self.earn(10, "Off the water and into the air", out); },
            Event::Built(id) => { self.add("built", 1); if self.first(&format!("part:{}", id.id())) { self.earn(FIRST_PART, &format!("First {}", kit::spec(*id).label.to_lowercase()), out); } }
            Event::Upgraded(..) => self.add("raised", 1),
            Event::DrainedRoom => if self.first("drained") { self.earn(15, "A dry room under the sea", out); },
            Event::MythMet(m) => if self.first(&format!("met:{}", m.id())) { self.add("sighted", 1); self.earn(match m { MythId::Serpent => 120, MythId::Selkie => 100, MythId::StElmo => 60, _ => 150 }, "A legend, sighted", out); },
            Event::MythDone(m) => if self.first(&format!("done:{}", m.id())) { self.add("legends", 1); self.earn(match m { MythId::Serpent => 120, MythId::Selkie => 150, MythId::StElmo => 60, MythId::IslandFish => 200, _ => 250 }, "A legend, seen through", out); },
            Event::GotRelic(r) => if !self.relics.contains(r) { self.relics.push(*r); self.worn.push(format!("relic:{}", r.id())); out.push(Event::News(relic_power(*r).into(), Tone::Grand)); },
            Event::MissionDone(id) => { self.add("favours", 1); self.earn(crate::village::renown_of(id).max(5), "A favour done", out); }
            Event::SharkTurned => if self.first("turned") { self.earn(5, "A shark turned", out); },
            Event::RodeDolphin => if self.first("rode") { self.earn(5, "Towed by a dolphin", out); },
            Event::ClearedTrash(n) => self.add("trash", *n),
            Event::Raced(_) => if self.first("raced") { self.earn(5, "A race run", out); },
            _ => {}
        }
    }

    // ── Pages ──
    fn unfound(&self, place: &str) -> Option<&'static Page> { lore().iter().find(|p| p.place == place && !self.pages.iter().any(|q| q == p.id)) }
    /// The next page for where the finder is: the wreck's under the water, the camp's up the land, the tide line's between. When a place has no more, whatever is left anywhere.
    fn here(&self, body: &Body) -> Option<&'static Page> {
        let deep = body.under || body.pos.y < -1.5;
        let order = if deep { ["The wreck", "The tide line", "The old camp", "Handed over", "The radio"] } else if self.now.ashore && body.pos.y > 4.0 { ["The old camp", "The tide line", "The wreck", "Handed over", "The radio"] } else { ["The tide line", "The wreck", "The old camp", "Handed over", "The radio"] };
        order.iter().find_map(|p| self.unfound(p))
    }
    fn found(&mut self, p: &'static Page, out: &mut Events) {
        if self.pages.iter().any(|q| q == p.id) { return; }
        self.pages.push(p.id.into()); self.queue(&format!("page:{}", p.id));
        self.earn(LORE, "Found and read", out);
        out.push(Event::FoundPage(p.id.into()));
    }

    // ── Cards ──
    fn queue(&mut self, key: &str) { if !self.unread.iter().any(|k| k == key) { self.unread.push(key.into()); } }
    fn tally(&self) -> Vec<String> { vec![format!("{} of what happened here", plural(self.pages.len() as u32, "page", "pages")), format!("{} in the Field Guide", plural(self.species.len() as u32, "creature", "creatures")), format!("{} charted", plural(self.seas.len() as u32, "sea", "seas"))] }
    fn card(&self, key: &str) -> Option<Card> {
        if let Some(id) = key.strip_prefix("page:") {
            let p = lore().iter().find(|p| p.id == id)?; let say = match p.place { "The radio" => "Switch it off", "Handed over" => "Keep it", _ => "Put it in the log" };
            return Some(Card { kicker: p.place.into(), title: p.title.into(), text: p.text.into(), recap: vec![], answers: vec![(say.into(), String::new())] });
        }
        let recap = |n: usize| self.closed.iter().find(|c| c.n as usize == n + 1).map(|c| c.recap.clone()).unwrap_or_default();
        if key == "end" {
            if self.ending.is_some() { return None; }
            let c = &CHAPTERS[5]; let mut answers = vec![("Not yet".to_string(), "The survey will keep. You are asked again at dawn".to_string())];
            answers.extend(ENDINGS.iter().map(|e| (e.choice.to_string(), e.note.to_string())));
            return Some(Card { kicker: format!("{} · {}", c.n, c.title), title: "The survey is ready to send".into(), text: "The mast is up and the notebook is full. Port Laurel will answer. Go home with the survey, or send it and stay: neither is the better ending.".into(), recap: recap(5), answers });
        }
        if key == "ended" { let e = ENDINGS.get(self.ending? as usize)?; return Some(Card { kicker: "The end".into(), title: e.title.into(), text: e.text.into(), recap: self.tally(), answers: vec![("Look out at the sea".into(), "The world stays, for as long as you like".into())] }); }
        let k: usize = key.strip_prefix("chapter:")?.parse().ok()?;
        let (c, next) = (CHAPTERS.get(k)?, CHAPTERS.get(k + 1)?);
        Some(Card { kicker: format!("Chapter {} closed", c.n), title: c.title.into(), text: format!("It opens: {}. Next, {}, {}: {}. This is a good place to stop, or to keep going.", low(c.opens), next.n, next.title, low(next.goal)), recap: recap(k), answers: vec![("Keep going".into(), String::new())] })
    }
    /// The card that is up, answered: the next comes on the next step.
    pub fn answer(&mut self, n: u8, events: &mut Events) {
        if self.cards.is_empty() { return; }
        self.cards.clear();
        if self.unread.is_empty() { return; }
        if self.unread.remove(0) == "end" && self.ending.is_none() && (1..=ENDINGS.len()).contains(&(n as usize)) {
            self.ending = Some(n - 1); self.standing.clear(); self.unread.insert(0, "ended".into());
            events.push(Event::Ending(n - 1)); events.push(Event::Sound(Cue::Chapter, None, 1.0));
        }
    }

    // ── The arc ──
    fn at(&self) -> Option<&'static Chapter> { CHAPTERS.get(self.chapter as usize) }
    fn reached(&self, s: &Step) -> u32 { match s.by { By::Count(k) => self.count(k), By::Owns(ids) => ids.iter().any(|i| self.knows(i)) as u32, By::Pages => self.pages.len() as u32, By::Species => self.species.len() as u32, By::NewSeas => self.seas.len().saturating_sub(1) as u32 } }
    fn met(&self, s: &Step) -> bool { self.reached(s) >= s.of }
    fn steps(&self, c: &Chapter) -> Vec<GoalView> { c.steps.iter().map(|s| { let done = self.reached(s).min(s.of); GoalView { label: s.label.into(), done, of: s.of, met: done >= s.of, reward: String::new() } }).collect() }
    /// Closes the open chapter if its steps are all met: one a step, so each is said.
    fn close(&mut self, out: &mut Events) {
        let Some(c) = self.at() else { return };
        if !c.steps.iter().all(|s| self.met(s)) { return; }
        let (k, day) = (self.chapter, self.clock.day);
        let since = |key: &str| self.count(key).saturating_sub(self.opened.get(key).copied().unwrap_or(0));
        let from = self.opened_day.max(1);
        let mut recap = vec![if day > from { format!("Days {from} to {day}") } else { format!("Day {day}") }];
        recap.extend(match k {
            0 => vec![format!("{} gathered", plural(since("took"), "thing", "things")), format!("{} made", plural(since("made"), "thing", "things")), format!("{} afloat", plural(since("nights"), "night", "nights"))],
            1 => vec![format!("Down to {} m", self.count("depth")), format!("{} brought up", plural(since("pearl"), "pearl", "pearls")), format!("{} entered in the Field Guide", plural(since("species"), "creature", "creatures"))],
            2 => vec![format!("{} ashore and back", plural(since("trips"), "trip", "trips")), format!("{} planted", plural(since("planted"), "thing", "things"))],
            3 => vec![format!("Dug to {} m", self.count("dug")), format!("{} brought up", plural(since("gem"), "aquamarine", "aquamarines"))],
            4 => vec![format!("{} known in all", plural(self.seas.len() as u32, "sea", "seas")), format!("{} made", plural(since("made"), "thing", "things"))],
            _ => self.tally(),
        });
        self.closed.push(Closed { n: k + 1, day, recap });
        self.chapter += 1; self.opened = self.counts.clone(); self.opened_day = day;
        self.queue(&if self.at().is_some() { format!("chapter:{k}") } else { "end".into() });
        self.earn(CHAPTER, &format!("{} · {}", c.n, c.title), out);
        out.push(Event::ChapterClosed(k + 1)); out.push(Event::Sound(Cue::Chapter, None, 1.0));
    }
    pub fn chapter(&self) -> ChapterView {
        let closed = self.chapter.min(CHAPTERS.len() as u8);
        if let Some(c) = self.at() { return ChapterView { n: self.chapter + 1, title: c.title.into(), goal: c.goal.into(), why: c.why.into(), opens: c.opens.into(), steps: self.steps(c), closed }; }
        let c = &CHAPTERS[5];
        match self.ending.and_then(|e| ENDINGS.get(e as usize)) {
            Some(e) => ChapterView { n: 6, title: e.title.into(), goal: "The survey is home".into(), why: e.text.into(), opens: "The whole sea, for as long as you like".into(), steps: self.steps(c), closed },
            None => ChapterView { n: 6, title: c.title.into(), goal: "Go home with the survey, or stay".into(), why: c.why.into(), opens: c.opens.into(), steps: self.steps(c), closed },
        }
    }

    // ── The standing goals ──
    fn settle(&mut self, out: &mut Events) {
        if self.chapter == 0 || self.ending.is_some() { return; }
        let mut k = 0;
        while let Some((id, from)) = self.standing.get(k) {
            match GOALS.iter().find(|g| g.id == id) {
                Some(g) if self.count(g.key).saturating_sub(*from) < g.of => k += 1,
                Some(g) => { self.standing.remove(k); self.done.push(g.id.into()); self.earn(g.renown, g.label, out); }
                None => { self.standing.remove(k); }
            }
        }
        if self.standing.len() < STANDING && self.standing.len() + self.done.len() < GOALS.len() {
            for g in GOALS { if self.standing.len() >= STANDING { break; } if !self.done.iter().any(|d| d == g.id) && !self.standing.iter().any(|s| s.0 == g.id) && (g.when)(self) { self.standing.push((g.id.into(), self.count(g.key))); } }
        }
    }
    /// What stands beside the chapter. In the first chapter its own steps are enough; after the ending, nothing.
    pub fn goals(&self) -> Vec<GoalView> {
        if self.ending.is_some() { return vec![]; }
        if self.chapter == 0 { return self.steps(&CHAPTERS[0]); }
        self.standing.iter().filter_map(|(id, from)| { let g = GOALS.iter().find(|g| g.id == id)?; let done = self.count(g.key).saturating_sub(*from).min(g.of); Some(GoalView { label: g.label.into(), done, of: g.of, met: done >= g.of, reward: format!("Renown {}", g.renown) }) }).collect()
    }

    // ── The line ──
    /// The one line that always says what to do next and why.
    pub fn line(&self) -> (String, String) {
        match self.next() {
            Do::Warm => ("Get out of the water and warm yourself".into(), "The cold takes a life if you stay in it. A fire or a dry deck brings you back".into()),
            Do::OffLand => if self.clock.is_dark() { ("Get off the land, into the water".into(), "The Gaunts are out. They stop where the sea has been".into()) } else { ("Get back on the water before dark".into(), "The light is going, and the Gaunts come down when it has gone".into()) },
            Do::Stow => ("Stow the bag at your raft".into(), "It is full. What is stowed is not lost with a life".into()),
            Do::Eat => (if self.now.in_bag { "Eat what you are carrying" } else { "Take food from your store and eat it" }.into(), "Hunger slows you, and your breath runs out sooner".into()),
            Do::Gather(i, n, Some(to)) => (format!("Find {} for {}", many(i, n), the(to)), format!("{}. {}", self.reason(to), i.note())),
            Do::Gather(i, n, None) => (format!("Find {}", many(i, n)), i.note().into()),
            Do::Make(n) => (format!("Make {} at your workbench", the(n)), format!("You have what it takes. {}", self.reason(n))),
            Do::Step(s) => (if s.of > 1 { format!("{} · {}/{}{}", s.act, self.reached(s).min(s.of), s.of, if matches!(s.by, By::Count("depth" | "dug")) { " m" } else { "" }) } else { s.act.into() }, s.why.into()),
            Do::Lesson(line, why) => (line.into(), why.into()),
            Do::Sleep(why) => ("Sleep in your bunk till dawn".into(), why.into()),
            Do::Choose => ("Decide how it ends, at first light".into(), "The survey is ready to send. Go home with it, or stay".into()),
            Do::Rest => match self.ending { Some(0) => ("The survey is home".into(), "The raft is yours to come back to. Nothing more is asked of you".into()), _ => ("The sea is yours".into(), "Nothing out there is waiting on you".into()) },
        }
    }
    /// Why a thing is worth making: what it gives, or what it leads to when the chapter wants something past it.
    fn reason(&self, n: &Node) -> String {
        let gives = n.gives.first().copied().unwrap_or_default();
        let after = self.at().and_then(|c| c.steps.iter().filter(|s| !self.met(s)).find_map(|s| s.via.iter().find(|v| !self.knows(v))).and_then(|v| node(v)));
        match after { Some(m) if m.id != n.id && leads(n, m) => format!("{gives}. It leads to {}", the(m)), _ => gives.into() }
    }
    fn next(&self) -> Do {
        let now = &self.now; let dark = self.clock.is_dark();
        if now.warmth < 0.35 { return Do::Warm; }
        if now.ashore && self.clock.at >= clock::DUSK - 0.02 && self.clock.at < clock::DAWN { return Do::OffLand; }
        if now.fed < 25.0 { return self.food(); }
        if self.ending.is_some() { return Do::Rest; }
        if now.full { return Do::Stow; }
        let Some(c) = self.at() else { return Do::Choose };
        // What is done on the land waits for day: by night, what can be done afloat comes first.
        let open = || c.steps.iter().filter(|s| !self.met(s));
        let Some(s) = open().find(|s| !dark || s.on == Where::Sea).or_else(|| open().next()) else { return Do::Choose };
        match s.by {
            By::Count("ate") => return self.food(),
            By::Count("nights") if self.clock.at < 0.5 => return self.first_day(),
            By::Count("nights") => return Do::Sleep(s.why),
            By::Count("took") if self.count("took") == 0 && !dark => return Do::Lesson("Go over the side: driftwood and scrap float by the raft", "Everything you make is made of what the sea gives"),
            _ => {}
        }
        let d = s.via.iter().find_map(|id| self.toward(id, &mut vec![]))
            .or_else(|| s.helps.iter().filter_map(|id| node(id)).find(|n| self.state(n, &now.have, &Stock::default(), false) == NodeState::Payable).map(Do::Make))
            .or_else(|| if let By::Count(k) = s.by { let p = PartId::from_id(k.strip_prefix("part:")?)?; self.short(&kit::cost(p, 0), s.via.first().and_then(|id| node(id)), &mut vec![]) } else { None })
            .or_else(|| (matches!(s.by, By::Count("planted")) && now.have.get(Item::Seed) == 0).then_some(Do::Gather(Item::Seed, 1, None)))
            .unwrap_or(Do::Step(s));
        let land = match d { Do::Step(s) => s.on == Where::Land, Do::Gather(i, ..) => of_land(i), _ => false };
        if dark && land { Do::Sleep("That is work for the land, and the land is theirs till dawn") } else { d }
    }
    /// The first day's teaching (tour.ts), while the bunk waits for dusk.
    fn first_day(&self) -> Do {
        if self.count("boarded") == 0 { return Do::Lesson("Board your skiff and take her round the raft", "She is how you reach whatever is too far to swim to"); }
        if self.count("built") == 0 { return Do::Lesson("Take a deck from the bar and set it beside the raft", "The raft grows as you build, and reaches further"); }
        self.toward("mask", &mut vec![]).unwrap_or(Do::Lesson("Gather what drifts by until the light goes", "Then sleep in your bunk: the first night is spent afloat"))
    }
    fn food(&self) -> Do {
        if self.now.have.get(Item::Fish) > 0 || self.now.have.get(Item::Fruit) > 0 { return Do::Eat; }
        if source(Item::Fish).iter().any(|s| self.knows(s)) { return Do::Gather(Item::Fish, 1, None); }
        // Starving by day with no net: fruit is quicker than learning to fish.
        if self.now.fed < 25.0 && self.clock.at < 0.5 { return Do::Gather(Item::Fruit, 1, None); }
        self.toward("net", &mut vec![]).unwrap_or(Do::Gather(Item::Fish, 1, None))
    }
    /// The next thing to do to have a node: what it needs first, what it is short of, or to make it. None if it is known.
    fn toward(&self, id: &str, seen: &mut Vec<&'static str>) -> Option<Do> {
        let n = node(id)?;
        if self.knows(id) || seen.contains(&n.id) { return None; }
        seen.push(n.id);
        n.needs.iter().find_map(|w| self.toward(w, seen)).or_else(|| self.short(n.bill, Some(n), seen)).or(Some(Do::Make(n)))
    }
    /// The first thing a bill is short of, or what must be made before that can be had.
    fn short(&self, bill: &Bill, to: Option<&'static Node>, seen: &mut Vec<&'static str>) -> Option<Do> {
        let lacks = || bill.iter().filter(|&&(i, n)| self.now.have.get(i) < n);
        let &(i, n) = lacks().find(|l| !self.clock.is_dark() || !of_land(l.0)).or_else(|| lacks().next())?;
        let from = source(i);
        if let (Some(first), false) = (from.first(), from.iter().any(|s| self.knows(s))) { if let Some(d) = self.toward(first, seen) { return Some(d); } }
        Some(Do::Gather(i, n - self.now.have.get(i), to))
    }
}
