//! What lives in the sea, over it and on the land after dark: one system for every species (the original's sealife-plan.md, done).
//!
//! Animals come in groups (a ball, a patch of reef, a pod, one whale), each with a middle that travels or stays. Every step the
//! groups are led on (`groups`), then every animal is moved by its way of life (`shoal`, `swim`, `pod`), then those who deal
//! with the player have their say (`shark`, `gaunt`). Groups come into being out of sight and go out of it (`spawn`).
use crate::{event::{Cue, Event, Events}, ids::*, items::Item, math::*, seas::Climate, solid::Solid};
use glam::{Vec2, Vec3, vec2, vec3};
mod beast;
mod fight;
mod gaunt;
mod groups;
mod guide;
mod kinds;
mod pod;
mod shark;
mod shoal;
mod spawn;
mod swim;
mod wing;
#[cfg(test)]
mod tests;
use kinds::{Way, family, kind};

#[derive(Clone, Copy, Debug)]
pub struct Animal { pub id: u32, pub species: Species, pub pos: Vec3, pub yaw: f32, pub pitch: f32, pub roll: f32, /// Body length against the usual for its kind.
    pub scale: f32, /// Moment of its stroke, radians, and how hard it strokes 0..1.
    pub phase: f32, pub stroke: f32, /// How it holds itself: `STAND`, `GRAZE`, `LIE`, `REAR`, `HID`, `FLY`.
    pub pose: u8, /// 1 as a blow lands, running down to 0: it flinches and shows it.
    pub hurt: f32 }
pub const STAND: u8 = 0;
pub const GRAZE: u8 = 1;
pub const LIE: u8 = 2;
pub const REAR: u8 = 3;
pub const HID: u8 = 4;
pub const FLY: u8 = 5;
/// What the life knows of the player.
pub struct Prey { pub pos: Vec3, pub eye: Vec3, pub look: Vec3, pub vel: Vec3, pub swimming: bool, pub under: bool, pub ashore: bool, pub aboard: bool, /// How far the light they hold keeps the Gaunts off, metres (0: none).
    pub light: f32, pub bleeding: bool, pub creative: bool, pub shark: f32 }
pub struct Scene<'a> { pub night: f32, pub time: f32, pub climate: Climate, pub sea: SeaId, pub rough: f32, /// Lamps and fires: where and how far they keep the Gaunts off.
    pub lights: &'a [(Vec3, f32)], /// Things fish gather under, and reefs grown.
    pub shelters: &'a [Vec3] }
/// A shark coming in: the ring closes from 1 to 0, and a strike lands while it is inside the mark.
#[derive(Clone, Copy, Debug)]
pub struct Attack { pub ring: f32, pub mark: (f32, f32), pub from: Vec3 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blow { Shark, Gaunt, /// Something of the land that bites, butts or mauls.
    Beast(Species) }
pub struct GuideEntry { pub species: Species, pub title: &'static str, pub latin: &'static str, pub text: &'static str, /// Where it lives: for the guide's blanks.
    pub habitat: &'static str, /// Metres down, from and to (negative: in the air).
    pub depth: (f32, f32) }
/// Every animal that can be entered: all but the Gaunts, which no one has written up.
pub fn guide() -> &'static [GuideEntry] { guide::GUIDE }
/// The usual length of a kind, metres, nose to tail (a Gaunt's is its height).
pub fn length(s: Species) -> f32 { kind(s).size }

/// The most animals there are at once, and the most of them that belong to patches of the bottom.
pub const MOST: usize = 900;
const REEF_MOST: usize = 330;

/// What an animal keeps in its head.
#[derive(Clone, Copy, Debug)]
struct Mind { vel: Vec3, want: Vec3, home: Vec3, /// The ground under it and just ahead, as last asked.
    bed: f32, seed: f32, since: f32, fear: f32, /// 0 to 1 as it comes into being.
    grown: f32, group: u16, /// Which of its group it is.
    member: u16, act: u8, /// What it can take before it dies, and seconds until it may do its next thing.
    hp: f32, wait: f32 }
#[derive(Clone, Copy, Debug)]
struct Group { on: bool, sp: Species, n: u16, at: Vec3, yaw: f32, speed: f32, goal: Vec3, act: u8, since: f32, next: f32, seed: f32, /// Off, and not coming back.
    leave: bool, /// The patch of ground it belongs to (0: none), and whether it keeps under something afloat.
    patch: u64, shelter: bool, /// Times it has done what it does.
    count: u8, until: f32, /// Where its middle last had the water it needs.
    good: Vec3, /// Called up by a command: it stays whatever the sea and the hour.
    kept: bool }
/// Everything an animal is moved by, this step.
struct Ctx<'a> { beds: &'a Beds, dt: f32, time: f32, frame: u32, p: &'a Prey, scene: &'a Scene<'a>, solid: &'a Solid<'a>, /// The player's middle.
    mid: Vec3, fam: u8, calm: f32, /// The lowest a trough goes: nothing under this need ask how high the water is.
    trough: f32 }
impl Ctx<'_> {
    fn ground(&self, x: f32, z: f32) -> f32 { let h = self.solid.land.height(x, z); if h.is_finite() { h } else { 0.0 } }
    /// The ground near enough for what swims well over it: kept by the half metre, as it is dear to ask near a cave.
    fn about(&self, x: f32, z: f32) -> f32 {
        let (i, j) = ((x * 2.0).floor() as i32, (z * 2.0).floor() as i32);
        let Some(kept) = self.beds.0.get((i.wrapping_mul(73_856_093) ^ j.wrapping_mul(19_349_663)) as usize & (BEDS - 1)) else { return self.ground(x, z) };
        let k = kept.get(); let rev = self.solid.land.rev;
        if (k.0, k.1, k.2) == (i, j, rev) { return k.3; }
        let h = self.ground((i as f32 + 0.5) * 0.5, (j as f32 + 0.5) * 0.5);
        kept.set((i, j, rev, h)); h
    }
    fn sea(&self, x: f32, z: f32) -> f32 { self.solid.water.height(x, z) }
    /// Whether something coming into being (or going) at `q` would not be seen: behind the eye, or too far to make out.
    fn hidden(&self, q: Vec3, ring: (f32, f32)) -> bool { let to = q - self.p.eye; let d = to.length(); d >= ring.1 || (d >= ring.0 && to.dot(self.p.look) < 0.25 * d) }
    /// Whether the player swims where a big animal will not follow.
    fn shallows(&self) -> bool { self.ground(self.p.pos.x, self.p.pos.z) > -2.4 }
}

pub struct Life {
    pub animals: Vec<Animal>, pub attack: Option<Attack>, /// The dolphin held, by index.
    pub held: Option<usize>, pub trust: f32,
    minds: Vec<Mind>, groups: Vec<Group>, rng: Rng, seed: u64, ids: u32, time: f32, frame: u32,
    /// When each kind may next come, and how many of each there are.
    next: [f32; Species::COUNT], many: [u16; Species::COUNT],
    last: Vec3, started: bool, spawn_in: f32,
    /// Patches found to be no good, not to be asked again.
    bad: [u64; 64], bad_at: usize,
    grid: shoal::Grid, /// What fish part round: where, and how near.
    threats: Vec<(Vec3, f32)>, scare: (Vec3, f32),
    hunt: shark::Hunt, haunt: gaunt::Haunt, chirp: f32, gull: f32, called: bool, beds: Beds,
    /// What the dead gave, for the game to put in the bag: taken out each step.
    pub spoils: Vec<(Item, u16, Vec3)>,
    /// Asked for by a command, to be made at the next step; ground found to have nothing living on it; when the last warning was said.
    asked: Vec<(Species, Vec3)>, bare: [u64; 64], bare_at: usize, warned: f32,
    /// A fire that frightens what is near it: where, how far, and until when.
    fright: (Vec3, f32, f32),
}
impl Default for Life { fn default() -> Self { Self::new(0) } }
const BEDS: usize = 8192;
/// Heights of the ground asked before: square, the land's `rev`, height.
#[derive(Default)]
struct Beds(Vec<std::cell::Cell<(i32, i32, u32, f32)>>);
impl Life {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0x11fe);
        // The rare ones are not all there on the first morning.
        let mut next = [0.0; Species::COUNT];
        for k in &kinds::KINDS { if k.rest > 40.0 { next[k.sp.n()] = k.rest * rng.range(0.15, 0.6); } }
        Self { animals: Vec::with_capacity(MOST), attack: None, held: None, trust: 0.0, minds: Vec::with_capacity(MOST), groups: Vec::with_capacity(128), rng, seed, ids: 0, time: 0.0, frame: 0, next, many: [0; Species::COUNT], last: Vec3::ZERO, started: false, spawn_in: 0.0, bad: [0; 64], bad_at: 0, grid: shoal::Grid::new(), beds: Beds(vec![std::cell::Cell::new((i32::MIN, 0, 0, 0.0)); BEDS]), threats: Vec::with_capacity(40), scare: (Vec3::ZERO, -1.0), hunt: shark::Hunt::default(), haunt: gaunt::Haunt::default(), chirp: 0.0, gull: 4.0, called: false, spoils: Vec::with_capacity(8), asked: Vec::with_capacity(16), bare: [0; 64], bare_at: 0, warned: -60.0, fright: (Vec3::ZERO, 0.0, -1.0) }
    }
    /// Spawns and drops by distance, moves everything. Returns a blow landed on the player this step.
    pub fn tick(&mut self, dt: f32, prey: &Prey, scene: &Scene, solid: &Solid, events: &mut Events) -> Option<Blow> {
        if dt.is_nan() || dt <= 0.0 || !(prey.pos + prey.eye + prey.look + prey.vel).is_finite() || !solid.water.t.is_finite() || !solid.water.calm.is_finite() || !scene.night.is_finite() { return None; }
        let dt = dt.min(0.1);
        self.time += dt;
        self.frame = self.frame.wrapping_add(1);
        // Whatever was done to the list from outside, the two go together.
        let n = self.animals.len().min(self.minds.len());
        self.animals.truncate(n); self.minds.truncate(n);
        if self.held.is_some_and(|h| self.animals.get(h).is_none_or(|a| a.species != Species::Dolphin) || prey.aboard || prey.ashore) { self.held = None; }
        let calm = solid.water.calm.clamp(0.0, 8.0);
        let beds = std::mem::take(&mut self.beds);
        let c = Ctx { dt, time: self.time, frame: self.frame, p: prey, scene, solid, mid: (prey.pos + prey.eye) * 0.5, fam: family(scene.sea), calm, trough: -1.1 * calm, beds: &beds };
        let fresh = !self.started || self.last.distance_squared(prey.pos) > 60.0 * 60.0;
        self.last = prey.pos;
        self.started = true;
        self.drop_far(&c, fresh);
        self.summoned(&c);
        self.spawn(&c, fresh);
        self.threats(&c);
        self.lead(&c, events);
        self.school(&c);
        self.move_all(&c, events);
        self.pods(&c, events);
        self.whales(&c, events);
        let a = self.hunting(&c, events);
        let b = self.haunting(&c, events);
        let w = self.beasts(&c, events);
        self.wings(&c);
        for a in &mut self.animals { a.hurt = (a.hurt - dt * 2.5).max(0.0); }
        self.beds = beds;
        a.or(b).or(w)
    }
    /// Fish netted or speared from a shoal in reach of `p` along `dir`.
    pub fn net(&mut self, p: Vec3, dir: Vec3, spear: bool, better: bool) -> u16 {
        if !p.is_finite() || !dir.is_finite() { return 0; }
        let dir = dir.normalize_or_zero();
        let (reach, cone, most) = if spear { (5.5, 0.93, 1) } else if better { (4.4, 0.45, 7) } else { (3.2, 0.55, 4) };
        let (mut got, mut taken) = (0, 0);
        while taken < most {
            let best = self.animals.iter().enumerate().filter(|(_, a)| { let w = kinds::worth(a.species); w > 0 && (spear || w < 2) }).filter_map(|(i, a)| {
                let to = a.pos - p; let d = to.length();
                (d < reach && (d < 0.6 || to.dot(dir) > cone * d)).then_some((i, d))
            }).min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((i, _)) = best else { break };
            got += kinds::worth(self.animals[i].species);
            taken += 1;
            self.remove(i);
        }
        // Hit or miss, the rest have seen it.
        self.scare = (p + dir * 2.0, self.time + 2.5);
        got
    }
    /// What is looked at: for the telescope and the guide.
    pub fn seen(&self, eye: Vec3, dir: Vec3, far: f32, cone: f32) -> Option<(Species, f32)> {
        if !eye.is_finite() || !dir.is_finite() || far.is_nan() || far <= 0.0 || cone.is_nan() { return None; }
        let dir = dir.normalize_or_zero();
        let least = cone.clamp(0.0, PI).cos();
        let sharp = if far > 60.0 { 8.0 } else { 1.0 };
        let mut best: Option<(Species, f32, f32)> = None;
        for (a, m) in self.animals.iter().zip(&self.minds) {
            let to = a.pos - eye; let d = to.length();
            let k = kind(a.species); let long = k.size * a.scale;
            // Too small to make out that far off; or down out of sight of an eye over the water, or the other way about.
            if d > far || d > (6.0 + long * 60.0) * sharp || m.grown < 0.5 { continue; }
            if (eye.y > 0.3 && a.pos.y < -5.0) || (eye.y < -0.5 && a.pos.y > 1.5) { continue; }
            if k.way == Way::Eel && m.since < 0.3 { continue; }
            // A big one is looked at by looking at any of it.
            let off = if d < 0.2 { 1.0 } else { to.dot(dir) / d } + if to.dot(dir) > 0.0 { (long * 0.4 / d.max(1.0)).powi(2).min(0.3) * 0.5 } else { 0.0 };
            if off < least { continue; }
            let score = off - d / far * 0.02;
            if best.is_none_or(|b| score > b.2) { best = Some((a.species, d, score)); }
        }
        best.map(|b| (b.0, b.1))
    }
    /// Takes an animal out, keeping `held` and its group's count right.
    fn remove(&mut self, i: usize) {
        if i >= self.animals.len() || i >= self.minds.len() { return; }
        if let Some(g) = self.groups.get_mut(self.minds[i].group as usize) { g.n = g.n.saturating_sub(1); if g.n == 0 { g.on = false; } }
        let sp = self.animals[i].species.n();
        self.many[sp] = self.many[sp].saturating_sub(1);
        let last = self.animals.len() - 1;
        self.animals.swap_remove(i); self.minds.swap_remove(i);
        self.held = match self.held { Some(h) if h == i => None, Some(h) if h == last => Some(i), h => h };
    }
}
/// A whole number out of a place: the same for the same one.
fn mix(a: u64, b: u64) -> u64 {
    let mut h = a ^ b.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}
/// 0 up to 1, out of one.
fn part(h: u64) -> f32 { (h >> 40) as f32 / 16_777_216.0 }
fn flat(v: Vec3) -> Vec2 { vec2(v.x, v.z) }
