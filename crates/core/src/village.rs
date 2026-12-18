//! The villages out on the water, who lives in them, their days, talk, trades and missions: villages.ts, npcs.ts, villagelife.ts, missions.ts, people.ts.
//! `plan` lays them out and finds them water, `found` founds them sea by sea, `folk` is the people's days, `talk` what they say, `errand` the missions in hand,
//! `quest` what a mission is and the jobs made up from the seed, `quests` those that are written, `words` the rest of what is said.
use crate::{clock::Clock, event::*, ids::*, items::*, math::*, solid::Floor, swell::Water};
use glam::{Vec2, Vec3, vec2, vec3};
use serde::{Deserialize, Serialize};
use plan::{Built, Nav, flat, rot};
mod errand;
mod folk;
mod found;
mod plan;
mod quest;
mod quests;
mod talk;
#[cfg(test)]
mod tests;
mod words;
pub use errand::renown_of;
use quest::Quest;
#[derive(Clone, Copy, Debug)]
pub struct PropAt { pub kind: VillageProp, pub pos: Vec3, pub yaw: f32, pub scale: Vec3, pub tint: Vec3, /// Rides the water.
    pub afloat: bool }
/// How big each prop's model is at scale 1, metres: length along x, height, width along z. The model stands on y = 0 about its
/// middle in x and z, and fills this box (a little over, for eaves and lines, is fine). What somebody walks on (Platform, Walk,
/// Jetty) is a slab whose flat TOP is at the box's height: the walking floor is `pos.y + height`, never scaled in y. A walk and a
/// jetty run along x. A hut's door is in the middle of its +x side; a bench, board, table, rack and crane face +x. A pile stands from
/// the seabed to under the deck and is stretched in y. A slip is a ramp: its -x end stands
/// at the box's height, its +x end at y = 0 in the water. Canoe and Buoy: y = 0 is their waterline.
pub fn footprint(p: VillageProp) -> Vec3 {
    use VillageProp::*;
    let (x, y, z) = match p {
        Platform => (8.0, 0.3, 8.0), Walk => (4.0, 0.2, 1.6), Jetty => (8.0, 0.25, 2.0), Pile => (0.36, 6.0, 0.36),
        HutThatch => (3.8, 4.2, 4.0), HutRound => (3.8, 4.2, 3.8), HutGable => (4.2, 4.4, 3.8), HutShed => (4.0, 3.4, 4.4), HutCabin => (4.6, 3.2, 3.6), HutTent => (3.8, 2.6, 3.2),
        Lamp => (0.4, 2.6, 0.4), Flag => (0.4, 5.0, 0.4), Board => (0.3, 2.0, 1.6), Hearth => (1.4, 0.6, 1.4), Bench => (0.5, 0.5, 1.6),
        Crates => (1.4, 1.2, 1.2), Barrel => (0.7, 0.95, 0.7), Washing => (0.5, 1.9, 3.0), Rack => (1.1, 1.9, 2.6), Nets => (1.0, 1.9, 3.0), Pots => (1.3, 0.8, 1.3),
        Slip => (6.0, 1.6, 3.0), BoatFrame => (4.8, 1.7, 1.9), SaltPan => (2.6, 0.35, 2.6), SaltHeap => (1.5, 1.0, 1.5), Windpump => (1.2, 5.5, 1.2),
        ShellTable => (1.0, 0.95, 2.0), Pump => (0.8, 1.6, 0.8), Crane => (1.6, 3.8, 1.2), Tower => (5.0, 17.0, 5.0), Bell => (0.8, 2.2, 0.8), Mast => (1.0, 10.0, 1.0),
        Canoe => (4.6, 0.6, 0.9), Buoy => (0.9, 1.6, 0.9),
    };
    Vec3::new(x, y, z)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pose { Stand, Walk, Sit, Work, Wave, Lie, Swim, Helm, Climb }
/// How somebody looks: indices into the palettes `fas_models::people` keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look { pub female: bool, pub skin: u8, pub hair: u8, pub hair_tint: u8, pub jacket: [u8; 3], pub trousers: u8, pub beard: bool }
/// The looks a player may choose (skins.ts LOOKS), with names. `skin` runs fair, light, medium, olive, tan, brown, dark, deep; `hair`
/// short, crop, bun, long, braid, curls, bald, cap; `hair_tint` black, dark brown, brown, auburn, ginger, blonde, grey; `trousers` navy, khaki, denim, charcoal, drab, sand, black.
pub fn looks() -> Vec<(&'static str, Look)> {
    let l = |name, female, skin, hair, hair_tint, jacket, trousers, beard| (name, Look { female, skin, hair, hair_tint, jacket, trousers, beard });
    vec![
        l("Deckhand", false, 1, 7, 2, [242, 184, 26], 0, false),
        l("Diver", true, 5, 4, 0, [245, 112, 107], 3, false),
        l("Skipper", false, 6, 0, 0, [237, 237, 230], 0, true),
        l("Netmaker", true, 0, 3, 5, [41, 87, 199], 5, false),
        l("Rigger", false, 3, 6, 1, [245, 117, 31], 3, true),
        l("Pilot", true, 2, 7, 1, [128, 66, 168], 0, false),
        l("Fisher", false, 4, 5, 0, [20, 143, 143], 1, false),
        l("Mechanic", true, 7, 5, 0, [158, 204, 46], 6, false),
        l("Welder", false, 7, 1, 0, [204, 36, 31], 2, false),
        l("Cook", true, 1, 2, 3, [224, 77, 148], 3, false),
        l("Navigator", false, 0, 0, 4, [56, 143, 61], 5, true),
        l("Surveyor", true, 4, 3, 1, [140, 31, 46], 1, false),
        l("Salvager", false, 2, 1, 6, [107, 173, 235], 4, true),
        l("Grower", true, 3, 2, 0, [140, 219, 168], 2, false),
    ]
}
#[derive(Clone, Debug)]
pub struct Person { pub id: u32, pub village: u32, pub name: String, pub trade: &'static str, pub look: Look, pub pos: Vec3, pub yaw: f32, pub pose: Pose, pub phase: f32 }
#[derive(Clone, Debug)]
pub struct Village { pub id: u32, pub kind: VillageKind, pub style: VillageStyle, pub name: String, pub pos: Vec2, pub radius: f32, pub props: Vec<PropAt>, /// Where a boat berths.
    pub jetty: Vec3 }
#[derive(Clone, Debug, PartialEq)]
pub struct Offer { pub give: Vec<(Item, u16)>, pub get: Vec<(Item, u16)>, pub note: String }
/// Somebody talking: what they say and what can be answered.
#[derive(Clone, Debug, PartialEq)]
pub struct Talk { pub who: String, pub trade: String, pub look: Look, pub says: String, pub answers: Vec<(String, String)> }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MissionState { pub id: String, pub step: u8, pub done: u16, pub tracked: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct MissionView { pub id: String, pub title: String, pub from: String, pub brief: String, pub step: String, pub done: u16, pub of: u16, pub reward: String, pub place: Option<[f32; 2]>, pub tracked: bool, pub state: u8 /* 0 offered 1 on 2 done */ }
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Villages { #[serde(skip)] pub list: Vec<Village>, #[serde(skip)] pub people: Vec<Person>, pub found: Vec<u32>, pub missions: Vec<MissionState>, pub finished: Vec<String>, pub friend: Vec<(u32, u8)>,
    /// Missions in hand, those turned down for now, jobs done these last days, and what is owed for what was done away from its giver.
    #[serde(default)] held: Vec<Held>, #[serde(default)] later: Vec<String>, #[serde(default)] jobs: Vec<String>, #[serde(default)] owed: Stock,
    /// Who has been spoken to: how often, and the day it was last.
    #[serde(default)] met: Vec<(u32, u16, u32)>, #[serde(default)] facts: Facts, /// Seconds lived, for what is against the clock.
    #[serde(default)] age: f64,
    /// Where each village came to stand, and how many have been tried for.
    #[serde(default)] plots: Vec<found::Plot>, #[serde(default)] next: u32, #[serde(skip)] founding: found::Founding,
    #[serde(skip)] sites: Vec<Site>, #[serde(skip)] minds: Vec<folk::Mind>, #[serde(skip)] chat: Option<talk::Chat>, #[serde(skip)] seed: u64, #[serde(skip)] clock: Option<Clock>, #[serde(skip)] player: Vec3, #[serde(skip)] bag: Option<Stock>,
    #[serde(skip)] storm: f32, #[serde(skip)] calm: f32, #[serde(skip)] slow: f32, #[serde(skip)] aboard: Option<u32> }
/// A village's bones, worked out again from the seed each time and never saved.
#[derive(Clone, Debug, Default)]
pub struct Site { b: Built, nav: Option<Nav>, /// Props that are always there: what a mission adds comes after these.
    base: usize, /// Where something lost lies on the bottom, and where something adrift is first seen.
    dive: Vec3, drift: Vec2, /// The seas round about: which, which way, how far (km), and whether it is only a rumour.
    near: Vec<(SeaId, &'static str, f32, bool)>, /// One of those the written missions run through.
    story: bool, /// Who lives here: from and to, in `people`.
    folk: (usize, usize), awake: bool }
/// A mission in hand: how far each step has got, when it was taken, and where what it tows is.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Held { id: String, p: Vec<u16>, at: f64, #[serde(default)] tow: Option<[f32; 2]>, #[serde(default)] on: bool, /// Read once, so that a tick need not look it up.
    #[serde(skip)] quest: Option<Box<Quest>> }
/// What the villages have heard of the player.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Facts { species: Vec<Species>, built: Vec<PartId>, size: u32, legends: Vec<MythId>, seas: Vec<SeaId>, /// The last thing worth talking about, and when.
    deed: String, deed_at: f64, depth: f32 }

const CHAIN: [VillageKind; 7] = [VillageKind::Fishing, VillageKind::Post, VillageKind::Boatyard, VillageKind::Salt, VillageKind::Pearl, VillageKind::Light, VillageKind::Station];
/// The names the missions know the story's villages by.
fn story_name(k: VillageKind) -> &'static str { match k { VillageKind::Fishing => "Tamsel Row", VillageKind::Post => "Halfway Post", VillageKind::Boatyard => "Orrin's Slip", VillageKind::Salt => "Whitepans", VillageKind::Pearl => "Deepwade Beds", VillageKind::Light => "Merrin Light", VillageKind::Station => "Station Nine" } }
pub fn kind_label(k: VillageKind) -> &'static str { match k { VillageKind::Fishing => "Fishing village", VillageKind::Post => "Trading post", VillageKind::Boatyard => "Boatyard", VillageKind::Salt => "Salt works", VillageKind::Pearl => "Pearl divers", VillageKind::Light => "Lighthouse", VillageKind::Station => "Research station" } }
fn name_for(r: &mut Rng, k: VillageKind) -> String {
    const ROOTS: &[&str] = &["Salt", "Kerr", "Brin", "Tam", "Orr", "Vell", "Marl", "Sedge", "Gull", "Tern", "Wrack", "Quill", "Hobb", "Pell", "Rook", "Sill", "Mott", "Cray", "Teal", "Dunn"];
    const FAMILIES: &[&str] = &["Kerrow", "Tamsel", "Orrin", "Vellan", "Pellow", "Brinnet", "Merrin", "Haskel", "Ostry", "Callo", "Dresset", "Wenning", "Sallis", "Abbery"];
    let (f, o) = (*r.pick(FAMILIES), *r.pick(ROOTS));
    match k {
        VillageKind::Fishing => format!("{f} {}", r.pick(&["Row", "Stilts", "Landing", "Walks"])), VillageKind::Post => format!("{} Post", r.pick(&["Slack Water", "Low Tide", "Long Reach", "Far", "Ebb", "Neap"])),
        VillageKind::Boatyard => format!("{f}'s {}", r.pick(&["Slip", "Yard"])), VillageKind::Salt => if r.chance(0.5) { format!("{o}pans") } else { format!("{o} Salt Works") },
        VillageKind::Pearl => format!("{o}wade {}", r.pick(&["Beds", "Deep"])), VillageKind::Light => format!("{f} Light"), VillageKind::Station => format!("Station {}", r.pick(&["Two", "Four", "Five", "Seven", "Eleven", "Twelve"])),
    }
}
/// Within this of a village its people are up and about.
const AWAKE: f32 = 220.0;
/// This near a village is being there.
const THERE: f32 = 18.0;
/// How near something adrift is got hold of, how long the line is, and how far it stretches before it slips.
const REACH: f32 = 5.5;
const LINE: f32 = 7.0;
const SLIPS: f32 = 45.0;

impl Villages {
    /// The people's days; finds villages neared; counts events toward missions.
    pub fn tick(&mut self, dt: f32, clock: &Clock, player: Vec3, water: Water, seen: &Events, events: &mut Events) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 1.0) } else { 0.0 }; if !player.is_finite() { return; }
        self.age += dt as f64; self.clock = Some(*clock); self.player = player; self.storm = (self.storm - dt).max(0.0); self.calm = water.calm;
        if !seen.is_empty() { self.listen(seen); }
        let p = flat(player); let storm = self.storm > 0.0;
        for (v, s) in self.list.iter().zip(&mut self.sites) {
            let far = v.pos.distance_squared(p); let out = v.radius + AWAKE; let near = far < out * out;
            if !near { if s.awake { s.awake = false; s.nav = None; } continue; }
            let (a, b) = s.folk;
            let (Some(people), Some(minds)) = (self.people.get_mut(a..b), self.minds.get_mut(a..b)) else { continue };
            if !s.awake { s.awake = true; s.nav = Some(Nav::new(&s.b.slabs, &s.b.blocks)); for (w, m) in people.iter_mut().zip(minds.iter_mut()) { folk::settle(w, m, s, clock, storm); } }
            let Some(nav) = s.nav.take() else { continue };
            for (w, m) in people.iter_mut().zip(minds.iter_mut()) { m.held = self.chat.as_ref().is_some_and(|c| c.person == w.id) && w.pos.distance_squared(player) < 36.0; folk::step(w, m, s, &nav, dt, clock, storm, player); }
            s.nav = Some(nav);
        }
        self.found_more();
        self.haul(dt, events);
        self.slow -= dt; if self.slow <= 0.0 { self.slow = 0.25; self.look_round(events); }
    }
    pub fn floor(&self, p: Vec3, down: f32, _water: Water) -> Option<Floor> {
        let q = flat(p); let mut best: Option<f32> = None; let mut of = 0;
        for (v, s) in self.list.iter().zip(&self.sites) {
            let r = v.radius + 8.0; if v.pos.distance_squared(q) > r * r { continue; }
            for b in &s.b.slabs { if let Some(y) = b.top_at(q) { if y <= p.y + 1e-4 && p.y - y <= down + 1e-4 && best.is_none_or(|t| y > t) { best = Some(y); of = v.id; } } }
        }
        best.map(|y| Floor { y, on: crate::solid::On::Village, vel: Vec3::ZERO, of })
    }
    pub fn push(&self, p: Vec3, r: f32, h: f32) -> Vec3 {
        let mut out = Vec3::ZERO; if !p.is_finite() { return out; }
        for (v, s) in self.list.iter().zip(&self.sites) {
            let far = v.radius + 8.0 + r; if v.pos.distance_squared(flat(p)) > far * far { continue; }
            for b in &s.b.blocks {
                // Stepping up onto what is low is the walker's own business.
                if p.y + h <= b.y0 || p.y >= b.y1 - 0.05 { continue; }
                let d = flat(p + out) - b.c; let reach = b.half.length() + r; if d.length_squared() > reach * reach { continue; }
                let q = rot(d, -b.yaw);
                let m = if b.round { let l = q.length(); if l >= b.half.x + r { continue; } if l > 1e-3 { q / l * (b.half.x + r - l) } else { vec2(b.half.x + r, 0.0) } } else {
                    let near = q.clamp(-b.half, b.half); let e = q - near; let l = e.length();
                    if l > 1e-4 { if l >= r { continue; } e / l * (r - l) } else { let room = b.half - q.abs(); if room.x < room.y { vec2((room.x + r) * if q.x < 0.0 { -1.0 } else { 1.0 }, 0.0) } else { vec2(0.0, (room.y + r) * if q.y < 0.0 { -1.0 } else { 1.0 }) } }
                };
                let m = rot(m, b.yaw); out += vec3(m.x, 0.0, m.y);
            }
            // A head against the underside of the boards.
            for b in &s.b.slabs { let (top, q) = (p.y + h, b.local(flat(p + out))); let under = b.top - b.thick; if b.drop == 0.0 && q.x.abs() < b.half.x - 0.35 && q.y.abs() < b.half.y - 0.35 && top > under && p.y < b.top - 0.7 { out.y = out.y.min(under - top); } }
            let (a, z) = s.folk;
            if s.awake { for (w, m) in self.people[a..z].iter().zip(&self.minds[a..z]) { if m.inside { continue; } let d = flat(p + out - w.pos); let l = d.length(); if l < r + 0.22 && l > 1e-3 && (p.y - w.pos.y).abs() < 1.5 { let e = d / l * (r + 0.22 - l); out += vec3(e.x, 0.0, e.y); } } }
        }
        out
    }
    pub fn near_person(&self, p: Vec3, r: f32) -> Option<u32> {
        let mut best = None; let mut d = r * r;
        for s in self.sites.iter().filter(|s| s.awake) { for (w, m) in self.people[s.folk.0..s.folk.1].iter().zip(&self.minds[s.folk.0..s.folk.1]) { let k = w.pos.distance_squared(p); if !m.inside && k <= d { d = k; best = Some(w.id); } } }
        best
    }
    pub fn lamps(&self, near: Vec3) -> Vec<(Vec3, f32)> {
        let q = flat(near); let mut out = vec![];
        for (v, s) in self.list.iter().zip(&self.sites) { let r = v.radius + 420.0; if v.pos.distance_squared(q) < r * r { out.extend_from_slice(&s.b.lamps); } }
        out
    }
    /// Everything a person could be told a village is: a few sentences of why it is there.
    pub fn lore(&self, village: u32) -> String { self.list.iter().find(|v| v.id == village).map_or(String::new(), |v| { let w = words::why(v.kind); w[(self.seed as usize + v.id as usize) % w.len()].replace("{name}", &v.name) }) }
    /// Tells the missions what is carried, so that their counts can be shown between talks. Cheap: call it every step.
    pub fn watch(&mut self, bag: &Stock) { match &mut self.bag { Some(b) => b.n = bag.n, None => self.bag = Some(bag.clone()) } }
    /// Takes what is owed for missions that were done away from whoever gave them. (Whatever is left here is paid at the next talk.)
    pub fn collect(&mut self) -> Vec<(Item, u16)> { let o = std::mem::take(&mut self.owed); o.iter().collect() }
    /// How far a village has come to think of the player as its own: 0 a stranger to 3 one of them.
    pub fn friendship(&self, village: u32) -> u8 { match self.friend.iter().find(|f| f.0 == village).map_or(0, |f| f.1) { 0..10 => 0, 10..30 => 1, 30..60 => 2, _ => 3 } }
    fn warm(&mut self, village: u32, by: u8) { match self.friend.iter_mut().find(|f| f.0 == village) { Some(f) => f.1 = f.1.saturating_add(by).min(100), None => self.friend.push((village, by)) } }
}
