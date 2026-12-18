//! The sea's seven legends (myth.ts, mythworld.ts, leviathan.ts): where and when each is met, how a meeting runs, what it leaves.
//!
//! One comes only where its story puts it (`haunt`), never near anything the player has built, and never soon after another. While
//! everything it needs holds, its odds rise, and they are kept from one night to the next: whoever follows the hint meets it.
//! A meeting (myth/meet.rs) is a sign, the thing itself with something asked, and its going; failing one costs a few knocks at most.
use crate::{event::Events, ids::*, life::{Prey, Scene}, math::*, solid::{Floor, On, Solid}, swell::Water, vessel};
use glam::{Vec3, vec3};
mod limbs;
mod meet;
#[cfg(test)]
mod tests;
pub use limbs::{ISLE_HIGH, ISLE_LONG, ISLE_WIDE, isle_back};
pub use meet::{REAR, REAR_LANDS, REAR_OPENS, SHOVE_MAX};
use meet::{Afloat, Meeting, Stage, Who};

pub struct MythSpec { pub id: MythId, pub name: &'static str, pub hint: &'static str, /// What the player can do to see it through.
    pub feat: &'static str, pub relic: Option<Relic>, pub relic_name: &'static str, pub relic_text: &'static str, /// What the relic does while it is worn (applied, and said the same, by `progress::relic_power`).
    pub power: &'static str }
/// In the order of `MythId`.
static SPECS: [MythSpec; MythId::COUNT] = [
    MythSpec { id: MythId::Kraken, name: "Kraken", hint: "Take a boat over the deep of Blue Water or the high seas, well away from anything you have built, at night or in a storm", feat: "Turn each arm as it comes down, with spear, knife, light or horn, until it lets go",
        relic: Some(Relic::SuckerRing), relic_name: "Sucker ring", relic_text: "A hoop of horn as wide as a plate, toothed all round its inner edge: cut from an arm that came over the rail.", power: "It grips whatever you carry: 8 more in the bag" },
    MythSpec { id: MythId::Serpent, name: "Sea serpent", hint: "Be out on Blue Water or the high seas at dusk or first light, in fair weather", feat: "Keep it alongside, and face it down when it turns on you",
        relic: Some(Relic::SerpentScale), relic_name: "Serpent's scale", relic_text: "A scale as broad as a shield, green-black and thin as horn, left turning in the water where it went down.", power: "As broad as a shield: takes two blows, and is whole again by morning" },
    MythSpec { id: MythId::IslandFish, name: "Island fish", hint: "Sail Blue Water or the high seas by day in fair weather, and look for an island that is on no chart", feat: "Land on it, cut a turf of its back, and be clear before it goes down",
        relic: Some(Relic::BackMoss), relic_name: "Back moss", relic_text: "A turf of salt grass and old barnacle from a back that had lain still long enough to grow trees.", power: "Something always grows in it: hunger comes on a fifth slower" },
    MythSpec { id: MythId::Selkie, name: "Selkie", hint: "Go to the kelp or the ice in quiet weather, at dusk, at first light or under a full moon, and lie still", feat: "Keep still until one comes in, then hold her eye",
        relic: Some(Relic::SealSkin), relic_name: "Seal skin", relic_text: "Grey, dappled and soft, and always a little damp. She left it where you would find it, so it is a loan.", power: "The cold hardly finds you, and you swim a tenth faster" },
    MythSpec { id: MythId::Dutchman, name: "Flying Dutchman", hint: "Be out on the high seas or in the graveyard in a storm, or in fog after dark, and listen for a bell", feat: "Call her with a light or a horn, and lie alongside her",
        relic: Some(Relic::SternLantern), relic_name: "Stern lantern", relic_text: "A ship's lantern of green horn and brass. It is cold, and it has never needed filling.", power: "Never needs filling: a light on the bow of every boat you take out" },
    MythSpec { id: MythId::StElmo, name: "St Elmo's fire", hint: "Take a boat out into the heart of a storm, on any sea, and watch the masthead", feat: "Carry the fire: keep way on and hold your course until it burns down",
        relic: Some(Relic::StormGlass), relic_name: "Storm glass", relic_text: "A bead of glass the fire left on the masthead. It clouds before the sky does.", power: "A blue spark in the engine: the tug runs as if it were tuned" },
    MythSpec { id: MythId::Leviathan, name: "Leviathan", hint: "Swim, or take a sub, over the deepest of Blue Water or the high seas in fair weather, far from anything you have built, and wait", feat: "Put out your light and lie still while it passes under you",
        relic: Some(Relic::DeepTooth), relic_name: "Deep tooth", relic_text: "As long as a forearm and heavier than it looks. Held to the ear, it hums.", power: "The deep lets you by: 10 seconds more breath, and a sub that bears more water over it" },
];
pub fn spec(id: MythId) -> &'static MythSpec { &SPECS[id.n()] }

/// A piece of a legend to draw: which model part, where. Every piece is modelled in metres at the size in `LIMB_SIZES`, facing +x
/// with +y up, and is drawn at `pos` with `rot` and one `scale` for all three ways. Where its origin is:
/// - kraken 0 body: its middle; +x runs from the mantle's point to where the arms spring. 1 arm link: its middle, long axis x, +x
///   toward the tip; links meet end to end, so make each a little longer than its size (a tenth) and round its ends; the suckers are on -y
///   (the side toward the boat). 2 arm tip: where it joins the last link, running out to +x.
/// - serpent 0 head: where the neck joins, the snout at +x. 1 coil: its middle, long axis x, the crest on +y; overlap as the arm links.
///   2 tail: where it joins, running back to -x.
/// - island 0: the middle at the waterline, head toward +x. Its back must follow `isle_back`, for that is where feet stand.
/// - selkie 0 seal: its middle, nose +x, belly -y (drawn upright in the water). 1 woman: her feet, facing +x (drawn waist deep).
/// - dutchman 0 hull: middle at the waterline, bow +x. 1 sails, masts and rigging: the same origin as the hull. 2 lantern: its middle;
///   one that is out is not given.
/// - stelmo 0 flame: its foot, standing up +y.
/// - leviathan 0 head: where the neck joins, the snout at +x. 1 segment: its middle, long axis x; overlap as the arm links. 2 fluke:
///   where it joins, running back to -x, the blades spread along z.
#[derive(Clone, Copy, Debug)]
pub struct Limb { pub id: MythId, /// 0.. which piece of it (kraken: 0 body, 1 arm link, 2 arm tip; serpent: 0 head, 1 coil, 2 tail; dutchman: 0 hull, 1 sails, 2 lantern; island: 0; selkie: 0 seal, 1 woman; stelmo: 0 flame; leviathan: 0 head, 1 segment, 2 fluke).
    pub part: u8, pub pos: Vec3, pub rot: glam::Quat, pub scale: f32, /// Moment of its own small motion (flicker, flutter, pulse), radians.
    pub phase: f32 }
/// Nominal metres of each piece at scale 1: along x, y and z.
pub const LIMB_SIZES: [(MythId, u8, Vec3); 16] = [
    (MythId::Kraken, 0, vec3(21.0, 9.0, 9.0)), (MythId::Kraken, 1, vec3(limbs::LINK, 1.5, 1.5)), (MythId::Kraken, 2, vec3(3.2, 1.4, 1.4)),
    (MythId::Serpent, 0, vec3(5.0, 1.9, 1.9)), (MythId::Serpent, 1, vec3(meet::COIL, 1.9, 1.5)), (MythId::Serpent, 2, vec3(6.0, 1.8, 1.4)),
    (MythId::IslandFish, 0, vec3(2.0 * ISLE_LONG, 16.0, 2.0 * ISLE_WIDE)),
    (MythId::Selkie, 0, vec3(2.3, 0.7, 0.8)), (MythId::Selkie, 1, vec3(0.5, 1.7, 0.5)),
    (MythId::Dutchman, 0, vec3(36.0, 12.0, 9.0)), (MythId::Dutchman, 1, vec3(34.0, 31.0, 14.0)), (MythId::Dutchman, 2, vec3(0.5, 0.8, 0.5)),
    (MythId::StElmo, 0, vec3(0.4, 1.6, 0.4)),
    (MythId::Leviathan, 0, vec3(16.0, 13.0, 14.0)), (MythId::Leviathan, 1, vec3(meet::VERTEBRA, 14.0, 14.0)), (MythId::Leviathan, 2, vec3(12.0, 3.0, 26.0)),
];
pub fn limb_size(id: MythId, part: u8) -> Vec3 { LIMB_SIZES.iter().find(|l| l.0 == id && l.1 == part).map_or(Vec3::ONE, |l| l.2) }

/// Seconds between looks at whether one comes; how long nothing comes at first, and after any has gone.
const LOOK: f32 = 0.5;
const QUIET_FIRST: f32 = 90.0;
const QUIET: f32 = 240.0;
/// How long one that was failed keeps away, and one that was seen through.
const REST: (f32, f32) = (300.0, 1200.0);
/// How far from anything the player has built, metres.
const FROM_HOME: f32 = 150.0;
/// Seconds of the right place and hour in which one comes about half the time. It always has by twice that.
const fn every(id: MythId) -> f32 { match id { MythId::Kraken => 130.0, MythId::Serpent => 45.0, MythId::IslandFish => 200.0, MythId::Selkie => 55.0, MythId::Dutchman => 70.0, MythId::StElmo => 35.0, MythId::Leviathan => 110.0 } }
/// The seas each keeps to (none named: all of them), and how deep the water must be.
const fn homes(id: MythId) -> (&'static [SeaId], f32) {
    use SeaId::*;
    match id {
        MythId::Kraken => (&[Blue, HighSeas, Maelstrom, Graveyard, Drowned], 30.0), MythId::Serpent => (&[HighSeas, Blue, Maelstrom, Drowned, Cathedral], 15.0), MythId::IslandFish => (&[Blue, HighSeas, Drift, Glow], 25.0),
        MythId::Selkie => (&[Kelp, Ice, Cathedral], 3.0), MythId::Dutchman => (&[Graveyard, Maelstrom, HighSeas], 12.0), MythId::StElmo => (&[], 0.0), MythId::Leviathan => (&[Blue, HighSeas, Drowned, Drift], 40.0),
    }
}
/// The place and the hour, as `haunt` reads them.
#[derive(Clone, Copy, Debug)]
struct Hour { sea: SeaId, depth: f32, night: f32, storm: bool, rough: f32, mist: f32, full_moon: bool, afloat: Afloat }
/// How strongly a legend haunts a place and an hour: 0 (it is not met here now) to 1.
fn haunt(id: MythId, h: &Hour) -> f32 {
    let (seas, deep) = homes(id);
    if h.depth < deep || !seas.is_empty() && !seas.contains(&h.sea) { return 0.0; }
    let half = h.night > 0.02 && h.night < 0.97; let boat = matches!(h.afloat, Afloat::Boat | Afloat::Deck);
    let yes = |b: bool, w: f32| if b { w } else { 0.0 };
    match id {
        MythId::Kraken => yes(boat && (h.night >= 0.6 || h.storm), if h.full_moon && !h.storm { 0.6 } else { 1.0 }),
        MythId::Serpent => yes(half && h.rough < 0.6 && h.afloat != Afloat::Sub, 1.0),
        MythId::IslandFish => yes(h.night < 0.35 && h.rough < 0.5 && h.afloat != Afloat::Sub, 1.0),
        MythId::Selkie => yes(h.rough < 0.5 && (half || h.full_moon && h.night >= 0.6), 1.0),
        MythId::Dutchman => yes(h.storm || h.night >= 0.6 && h.mist >= 0.3, 1.0),
        MythId::StElmo => yes(h.storm && h.rough > 0.7 && boat, 1.0),
        MythId::Leviathan => yes(!h.storm, match h.afloat { Afloat::Swim | Afloat::Sub => 1.0, _ => 0.15 }),
    }
}

#[derive(Default)]
pub struct Myths { pub now: Option<MythId>, pub limbs: Vec<Limb>, pub met: Vec<MythId>, pub done: Vec<MythId>, /// What to do, said on the screen while it is here, and how far along 0..1.
    pub task: String, pub progress: f32,
    meeting: Option<Meeting>, rng: Option<Rng>, look: f32, quiet: f32, /// Seconds each has been due, and has still to keep away.
    waited: [f32; MythId::COUNT], rest: [f32; MythId::COUNT], lit: bool }
impl Myths {
    pub fn new(seed: u64) -> Self { Self { rng: Some(Rng::new(seed ^ 0x03e7_4a11)), quiet: QUIET_FIRST, ..Self::default() } }
    /// What a save keeps: those met, and those seen through.
    pub fn remember(&self) -> (Vec<MythId>, Vec<MythId>) { (self.met.clone(), self.done.clone()) }
    pub fn recall(&mut self, kept: (Vec<MythId>, Vec<MythId>)) { (self.met, self.done) = kept; for list in [&mut self.met, &mut self.done] { list.sort(); list.dedup(); } }
    /// Brings one now, whatever the hour, at a point of the sea: for tests and creative. Whatever was here is gone.
    pub fn force(&mut self, id: MythId, at: Vec3) {
        self.gone();
        let at = if at.is_finite() { at } else { Vec3::ZERO };
        let n = self.rng.get_or_insert_with(|| Rng::new(1)).next() as u64;
        self.meeting = Some(Meeting::new(id, at, Rng::new(n << 8 | id.n() as u64), !self.done.contains(&id))); self.now = Some(id); self.waited[id.n()] = 0.0;
    }
    fn gone(&mut self) { self.meeting = None; self.now = None; self.limbs.clear(); self.task.clear(); self.progress = 0.0; }
    /// The back of the island fish under a foot at `p` (no more than `down` under it), for whoever asks what is solid.
    pub fn floor(&self, p: Vec3, down: f32) -> Option<Floor> {
        let y = self.meeting.as_ref()?.back(p)?;
        (p.y >= y && p.y - y <= down).then_some(Floor { y, on: On::Rock, vel: Vec3::ZERO, of: 0 })
    }
    /// `helm`: the boat's middle and way if aboard one. Returns a shove for that boat (m/s), and whether it was struck hard.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(&mut self, dt: f32, prey: &Prey, helm: Option<(Vec3, Vec3)>, scene: &Scene, storm: bool, full_moon: bool, solid: &Solid, events: &mut Events) -> (Vec3, bool) {
        let boat = if helm.is_some() || !prey.swimming { solid.fleet.near(helm.map_or(prey.pos, |h| h.0), 0.5).and_then(|n| solid.fleet.boats.get(n as usize)) } else { None };
        let ground = |x: f32, z: f32| solid.land.height(x, z);
        // Nothing comes where the player has built, nor into a village's roads.
        let home = |p: Vec3| solid.works.list.iter().any(|s| (s.pos - p).with_y(0.0).length() < FROM_HOME) || solid.villages.list.iter().any(|v| (p.x - v.pos.x).hypot(p.z - v.pos.y) < FROM_HOME);
        let hull = boat.map(|b| { let s = vessel::spec(b.id); Hull { yaw: b.yaw, half: s.length * 0.5, mast: if s.sails { s.length * 1.1 } else { s.deck + 2.6 }, sound: b.hull } });
        self.step(dt, &Round { prey, helm, scene, storm, full_moon, water: solid.water, ground: &ground, home: &home, hull }, events)
    }
    fn step(&mut self, dt: f32, r: &Round, events: &mut Events) -> (Vec3, bool) {
        let none = (Vec3::ZERO, false); let p = r.prey;
        let sane = [p.pos, p.eye, p.look, p.vel].iter().all(|v| v.is_finite()) && r.helm.is_none_or(|h| h.0.is_finite() && h.1.is_finite()) && r.hull.is_none_or(|h| h.yaw.is_finite());
        if !dt.is_finite() || dt <= 0.0 || !sane || !r.water.t.is_finite() || !r.water.calm.is_finite() || !r.scene.time.is_finite() { return none; }
        let dt = dt.min(0.1); self.lit = p.light > 0.0; self.quiet = (self.quiet - dt).max(0.0); for t in &mut self.rest { *t = (*t - dt).max(0.0); }
        let (at, way) = r.helm.unwrap_or((p.pos, p.vel)); let over = at.y - r.water.height(at.x, at.z);
        let afloat = if r.helm.is_some() { if over > 4.0 { Afloat::Air } else if over < -2.0 { Afloat::Sub } else { Afloat::Boat } } else if p.swimming { Afloat::Swim } else if !p.ashore && r.hull.is_some() { Afloat::Deck } else { Afloat::Shore };
        if self.meeting.is_none() { self.look += dt; if self.look >= LOOK { let dt = self.look; self.look = 0.0; self.watch(dt, r, at, afloat); } }
        let Some(m) = &mut self.meeting else { return none };
        let hull = r.hull.unwrap_or(Hull { yaw: yaw_of(p.look), half: 0.6, mast: 2.6, sound: 1.0 });
        let who = Who { eye: p.eye, look: p.look, p: p.pos, at, way, afloat, lit: self.lit, tender: hull.sound < 0.35, mast: hull.mast, half: hull.half, yaw: hull.yaw, water: r.water, t: r.scene.time % 3600.0, ground: r.ground };
        if afloat == Afloat::Air || p.ashore && m.id != MythId::Selkie || (at - m.mid).with_y(0.0).length() > m.reach() { m.part(); }
        self.limbs.clear();
        let (before, won) = (m.stage, m.won); let (shove, struck) = m.tick(dt, &who, events, &mut self.limbs);
        if before == Stage::Sign && m.stage == Stage::Here && !self.met.contains(&m.id) { self.met.push(m.id); }
        if won.is_none() && m.won == Some(true) && !self.done.contains(&m.id) { self.done.push(m.id); }
        if self.task != m.task { self.task.clear(); self.task.push_str(m.task); }
        self.progress = m.progress.clamp(0.0, 1.0);
        self.limbs.retain(|l| l.pos.is_finite() && l.rot.is_finite() && l.scale.is_finite() && l.phase.is_finite());
        if m.stage == Stage::Leave && m.since >= m.leaves() { let (id, won) = (m.id, m.won); self.rest[id.n()] = if won == Some(true) { REST.1 } else { REST.0 }; self.waited[id.n()] = 0.0; self.quiet = QUIET; self.gone(); }
        (if shove.is_finite() { shove.with_y(0.0).clamp_length_max(SHOVE_MAX) } else { Vec3::ZERO }, struck)
    }
    /// Whether one comes now.
    fn watch(&mut self, dt: f32, r: &Round, at: Vec3, afloat: Afloat) {
        if matches!(afloat, Afloat::Shore | Afloat::Air) || (r.home)(at) { return; }
        let depth = -(r.ground)(at.x, at.z);
        let hour = Hour { sea: r.scene.sea, depth, night: r.scene.night, storm: r.storm, rough: r.scene.rough, mist: r.scene.climate.mist, full_moon: r.full_moon, afloat };
        let Some(rng) = &mut self.rng else { return }; let mut come: Option<(MythId, f32)> = None;
        for &id in MythId::ALL {
            let n = id.n(); let w = haunt(id, &hour) * if self.done.contains(&id) { 0.35 } else { 1.0 };
            if w <= 0.0 || self.rest[n] > 0.0 { continue; }
            self.waited[n] += dt * w;
            if self.quiet > 0.0 { continue; }
            let g = self.waited[n] / every(id);
            if (g >= 2.0 || rng.chance(dt * w / every(id) * (0.2 + 1.5 * g * g))) && come.is_none_or(|c| g > c.1) { come = Some((id, g)); }
        }
        let Some((id, _)) = come else { return };
        // Where it comes up: behind whoever is looking, if there is water enough there. If there is none this time, it is looked for again.
        let (far, need) = match id { MythId::Kraken | MythId::StElmo => (0.0, 0.0), MythId::Serpent => (55.0, 12.0), MythId::IslandFish => (170.0, 22.0), MythId::Selkie => (40.0, 2.0), MythId::Dutchman => (240.0, 8.0), MythId::Leviathan => (170.0, 35.0) };
        let deep = |p: Vec3| -(r.ground)(p.x, p.z) >= need;
        let back = yaw_of(r.prey.look) + PI; let mut place = None;
        for k in 0..12 {
            let a = back + rng.range(-0.25, 0.25) * (k + 1) as f32; let q = at.with_y(0.0) + ahead(a) * (far * rng.range(0.9, 1.15));
            let room = id != MythId::IslandFish || (0..6).all(|n| deep(q + ahead(n as f32 * TAU / 6.0) * 60.0));
            if far == 0.0 || !(r.home)(q) && deep(q) && room { place = Some(q); break; }
        }
        if let Some(q) = place { self.force(id, q); }
    }
    /// Light, horn, spear or an offering, given while one is here.
    pub fn act(&mut self, with: Tool, p: Vec3, dir: Vec3, events: &mut Events) -> bool {
        if !p.is_finite() || !dir.is_finite() { return false; }
        let Some(m) = &mut self.meeting else { return false }; let won = m.won;
        let heard = m.act(with, p, dir, self.lit, events);
        if won.is_none() && m.won == Some(true) && !self.done.contains(&m.id) { self.done.push(m.id); }
        self.progress = m.progress.clamp(0.0, 1.0);
        heard
    }
}
/// The boat under whoever is met.
#[derive(Clone, Copy)]
struct Hull { yaw: f32, half: f32, mast: f32, /// 1 whole to 0 gone.
    sound: f32 }
/// Everything a step is told, with the land and the player's works as two questions.
struct Round<'a> { prey: &'a Prey, helm: Option<(Vec3, Vec3)>, scene: &'a Scene<'a>, storm: bool, full_moon: bool, water: Water, ground: &'a dyn Fn(f32, f32) -> f32, home: &'a dyn Fn(Vec3) -> bool, hull: Option<Hull> }
