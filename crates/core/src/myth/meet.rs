//! How each meeting runs: a sign, the thing itself with something asked of whoever is there, and its going.
use super::{Limb, MythSpec, limbs::*, spec};
use crate::{event::*, ids::*, math::*, swell::Water};
use glam::{Quat, Vec3, vec3};

/// The hardest a boat is ever moved by one of them, m/s.
pub const SHOVE_MAX: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Afloat { Boat, Sub, Deck, Swim, Shore, Air }
/// Whoever is met, this step.
pub(super) struct Who<'a> {
    pub eye: Vec3, pub look: Vec3, pub p: Vec3, /// What it comes to: the boat, or the body if none; and its way.
    pub at: Vec3, pub way: Vec3, pub afloat: Afloat, pub lit: bool, /// Her hull is too far gone to be struck again.
    pub tender: bool, /// Masthead over the boat's middle, half her length, and her heading.
    pub mast: f32, pub half: f32, pub yaw: f32,
    pub water: Water, pub t: f32, pub ground: &'a dyn Fn(f32, f32) -> f32,
}
impl Who<'_> {
    fn pace(&self) -> f32 { flat(self.way).length() }
    fn sea(&self, p: Vec3) -> f32 { self.water.height(p.x, p.z) }
    fn on(&self, p: Vec3, up: f32) -> Vec3 { p.with_y(self.sea(p) + up) }
    /// Whether a point is looked at, within a cone (cosine).
    fn eyes(&self, p: Vec3, cone: f32) -> bool { (p - self.eye).try_normalize().is_some_and(|d| d.dot(self.look) > cone) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage { Sign, Here, Leave }
/// What an arm of the kraken is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hold { Under, Up, Rearing, Across, Struck }

/// One meeting. The plain numbers are shared among the seven, each using them for its own ends (said where they are set).
pub(super) struct Meeting {
    pub id: MythId, pub stage: Stage, pub since: f32, /// Done (true), failed (false), or neither yet.
    pub won: Option<bool>, pub task: &'static str, pub progress: f32,
    pub mid: Vec3, yaw: f32, speed: f32, laid: bool, rng: Rng, /// Until the next splash or sound of it.
    beat: f32, come: f32,
    arms: [Arm; 8], holds: [(Hold, f32); 8], rearing: Option<usize>, /// Seconds to the next thing it does, and into the thing it is doing.
    next: f32, doing: f32, knocks: u8, torn: f32, locked: f32, alarm: f32, kept: f32, called: f32, lie: f32, heading: f32, side: f32, flag: bool,
    /// Its relic has not been had.
    first: bool, trail: Option<Trail>,
}
/// Seconds an arm is reared before it falls, when in that a blow begins to turn it, and when it lands.
pub const REAR: f32 = 2.6;
pub const REAR_OPENS: f32 = 1.2;
pub const REAR_LANDS: f32 = 2.95;
/// Seconds from one arm done with to the next rearing.
const BETWEEN: f32 = 5.4;
/// How far out from the boat the arms come up.
const RING: f32 = 9.8;
pub(super) const COILS: usize = 38;
pub(super) const COIL: f32 = 2.6;
pub(super) const VERTEBRAE: usize = 26;
pub(super) const VERTEBRA: f32 = 7.0;

impl Meeting {
    pub fn new(id: MythId, at: Vec3, rng: Rng, first: bool) -> Self {
        Self { id, stage: Stage::Sign, since: 0.0, won: None, task: "", progress: 0.0, mid: flat(at), yaw: 0.0, speed: 0.0, laid: false, rng, beat: 0.0, come: 0.0, arms: [Arm::new(-Vec3::Y * 9.0); 8], holds: [(Hold::Under, 0.0); 8], rearing: None, next: 0.0, doing: 0.0, knocks: 0, torn: 0.0, locked: 0.0, alarm: 0.0, kept: 0.0, called: 0.0, lie: 0.0, heading: 0.0, side: 1.0, flag: false, first, trail: None }
    }
    fn to(&mut self, s: Stage) { if s == Stage::Leave && self.id == MythId::IslandFish { self.lie = self.sunk(); } self.stage = s; self.since = 0.0; }
    fn sign(&mut self, words: &str, task: &'static str, ev: &mut Events) { self.task = task; ev.push(Event::News(words.into(), Tone::Plain)); ev.push(Event::Sound(Cue::MythNear, Some(self.mid), 0.6)); }
    fn shown(&mut self, ev: &mut Events) {
        self.to(Stage::Here); let s: &MythSpec = spec(self.id);
        ev.push(Event::MythMet(self.id)); ev.push(Event::Banner(s.name.into(), s.feat.into())); ev.push(Event::Sound(Cue::MythNear, Some(self.mid), 1.0));
    }
    /// Seen through to the end.
    fn win(&mut self, words: &str, ev: &mut Events) {
        if self.won.is_some() { return; }
        self.won = Some(true); self.progress = 1.0; self.task = "It is going. You saw it through"; self.to(Stage::Leave);
        ev.push(Event::News(words.into(), Tone::Good)); ev.push(Event::MythDone(self.id)); ev.push(Event::Sound(Cue::Discover, None, 1.0));
        let s = spec(self.id);
        if let (true, Some(r)) = (self.first, s.relic) { ev.push(Event::GotRelic(r)); ev.push(Event::Banner(s.relic_name.into(), s.relic_text.into())); }
    }
    fn lose(&mut self, words: &str, ev: &mut Events) {
        if self.won.is_some() { return; }
        self.won = Some(false); self.task = "It is going. It will come again"; self.to(Stage::Leave);
        ev.push(Event::News(words.into(), Tone::Plain));
    }
    /// Whoever it came to has gone ashore, up, or far off: it goes, and nothing is said.
    pub fn part(&mut self) { if self.stage != Stage::Leave { self.task = "It is going"; self.to(Stage::Leave); } }
    /// Seconds its going takes.
    pub fn leaves(&self) -> f32 { match self.id { MythId::Kraken => 9.0, MythId::Serpent => 9.0, MythId::IslandFish => 14.0, MythId::Selkie => 4.0, MythId::Dutchman => 24.0, MythId::StElmo => 1.5, MythId::Leviathan => 16.0 } }
    /// How far off it is given up.
    pub fn reach(&self) -> f32 { match self.id { MythId::Kraken => 120.0, MythId::Selkie => 130.0, MythId::Serpent => 200.0, MythId::StElmo => 60.0, MythId::Leviathan => 420.0, _ => 520.0 } }

    /// Moves it on and lays out its pieces. Returns the shove on the boat, m/s, and whether she was struck.
    pub fn tick(&mut self, dt: f32, w: &Who, ev: &mut Events, out: &mut Vec<Limb>) -> (Vec3, bool) {
        self.since += dt; self.beat -= dt; self.locked = (self.locked - dt).max(0.0);
        if !self.laid { self.laid = true; self.begin(w, ev); }
        match self.id {
            MythId::Kraken => self.kraken(dt, w, ev, out), MythId::Serpent => self.serpent(dt, w, ev, out), MythId::IslandFish => self.island(dt, w, ev, out),
            MythId::Selkie => self.selkie(dt, w, ev, out), MythId::Dutchman => self.dutchman(dt, w, ev, out), MythId::StElmo => self.stelmo(dt, w, ev, out), MythId::Leviathan => self.leviathan(dt, w, ev, out),
        }
    }
    fn begin(&mut self, w: &Who, ev: &mut Events) {
        let to = flat(w.at - self.mid);
        self.side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        self.yaw = if to.length() > 1.0 { yaw_of(to) } else { self.rng.range(-PI, PI) };
        self.heading = w.yaw;
        match self.id {
            MythId::Kraken => { for n in 0..8 { let r = self.root(n); self.arms[n] = Arm::new(r - self.mid); } self.sign("The sea is boiling: something is coming up", "Something is coming up under you. Be ready, or run for it", ev); }
            MythId::Serpent => { self.yaw += self.side * 0.7; self.trail = Some(Trail::new(self.mid, self.yaw)); self.next = 12.0; self.torn = 3.4; self.sign("A line of arches on the water, moving", "Something long is coming up beside you", ev); }
            MythId::IslandFish => { self.yaw = self.rng.range(-PI, PI); self.sign("There is an island there that is on no chart", "An island is coming up out of the sea. Go and see", ev); }
            MythId::Selkie => self.sign("Seals, standing in the water and watching", "Keep still. They are watching you", ev),
            MythId::Dutchman => { self.yaw += self.side * (45.0 / to.length().max(60.0)).asin(); self.speed = 4.5; self.beat = 5.0; self.sign("A ship's bell, a long way off, and no wind with it", "A ship is coming. Show a light or sound a horn", ev); ev.push(Event::Sound(Cue::Bell, Some(self.mid), 0.5)); }
            MythId::StElmo => { self.next = 10.0; self.sign("The rigging has begun to hum", "The air is humming. Keep way on her", ev); }
            MythId::Leviathan => { self.speed = 8.0; self.mid.y = -70.0; self.trail = Some(Trail::new(self.mid, self.yaw)); self.sign("The water has gone cold under you", "Put out your light and lie still", ev); }
        }
    }
    /// A tool used while it is here. True if that meant something to it.
    pub fn act(&mut self, with: Tool, p: Vec3, dir: Vec3, lit: bool, ev: &mut Events) -> bool {
        if self.stage == Stage::Leave || !self.laid { return false; }
        let light = matches!(with, Tool::Torch | Tool::Lamp) && lit;
        let toward = |at: Vec3, cone: f32| flat(at - p).try_normalize().zip(flat(dir).try_normalize()).is_some_and(|(a, b)| a.dot(b) > cone);
        match self.id {
            MythId::Kraken => {
                if self.stage != Stage::Here || self.locked > 0.0 { return false; }
                let Some(n) = self.rearing else { return false };
                let worth = match with { Tool::Spear => 0.2, Tool::Knife => 0.17, Tool::Horn => 0.145, _ if light => 0.145, Tool::Torch | Tool::Lamp | Tool::Telescope => return false, _ => 0.1 };
                if with != Tool::Horn && flat(p - self.mid).length() > 16.0 { return false; }
                let arm = self.arms[n].joints[LINKS / 2]; self.locked = 0.4;
                let wrong = if with != Tool::Horn && !toward(arm, 0.1) { Some("Turn to it") } else if self.doing < REAR_OPENS - 0.1 { Some("Too soon") } else { None };
                if let Some(words) = wrong { ev.push(Event::Float(p + dir * 2.0, words.into(), Tone::Bad)); ev.push(Event::Sound(Cue::Deny, None, 0.5)); return true; }
                self.holds[n] = (Hold::Struck, 0.0); self.rearing = None; self.next = BETWEEN; self.progress = (self.progress + worth).min(1.0);
                ev.push(Event::Sound(Cue::Strike, Some(arm), 1.0)); ev.push(Event::Splash(flat(arm), 0.8)); ev.push(Event::Shake(0.3));
                if self.progress >= 0.995 { self.win("The kraken has had enough: it lets her go", ev); } else { ev.push(Event::News("The arm lets go and slides under".into(), Tone::Good)); }
                true
            }
            MythId::Serpent => match with {
                Tool::Horn => { if self.doing > 0.0 { self.sheer(ev); } else { self.called = 8.0; } true }
                _ if light && self.doing > 0.0 => { self.sheer(ev); true }
                Tool::Spear if flat(self.mid - p).length() < 14.0 && toward(self.mid, 0.4) => { self.lose("The spear slides off its scales, and it goes down angry", ev); true }
                _ => false,
            },
            MythId::IslandFish => {
                if self.stage != Stage::Here || self.flag || !self.against(p, 10.0) { return false; }
                if light { self.kept = 1.0; ev.push(Event::News("It feels the fire on its back".into(), Tone::Bad)); return true; }
                if !matches!(with, Tool::Hand | Tool::Knife | Tool::Shovel | Tool::Pick) || self.locked > 0.0 { return false; }
                self.locked = 1.5; self.kept = (self.kept + 0.12).min(1.0); ev.push(Event::Sound(Cue::Cut, Some(p), 0.6)); ev.push(Event::Burst(p + dir, vec3(0.2, 0.32, 0.12), 8)); true
            }
            MythId::Selkie => match with {
                Tool::Horn | Tool::Spear => { self.lose("The seals are gone, without a ring on the water", ev); true }
                Tool::Hand if self.locked <= 0.0 && !self.flag && flat(self.mid - p).length() < 60.0 && toward(self.mid, 0.7) => { self.locked = 4.0; self.kept += 4.0; ev.push(Event::News("You hold out an open hand".into(), Tone::Plain)); true }
                _ => false,
            },
            MythId::Dutchman => {
                if with != Tool::Horn && !light || flat(self.mid - p).length() > 320.0 { return false; }
                if self.called <= 0.0 { ev.push(Event::News("She has seen you. She is coming round".into(), Tone::Good)); ev.push(Event::Sound(Cue::Bell, Some(self.mid), 0.8)); }
                self.called = 25.0; true
            }
            MythId::StElmo => if matches!(with, Tool::Hand | Tool::Knife | Tool::Spear) && self.stage == Stage::Here && dir.y > 0.6 { self.lose("You reach for the fire and it is not there", ev); true } else { false },
            MythId::Leviathan => if with == Tool::Horn { self.alarm += 2.5; ev.push(Event::News("The sound goes down a long way, and something turns to it".into(), Tone::Bad)); true } else { false },
        }
    }
    #[cfg(test)]
    pub fn rearing(&self) -> Option<(f32, Vec3)> { self.rearing.map(|n| (self.doing, self.arms[n].joints[LINKS / 2])) }
    #[cfg(test)]
    pub fn waking(&self) -> bool { self.flag }

    // ── The kraken: `torn` how far she has dragged it, `knocks` the arms across her ──
    fn root(&self, n: usize) -> Vec3 { let a = self.yaw + n as f32 / 8.0 * TAU; self.mid + vec3(a.cos() * RING, -5.0, a.sin() * RING) }
    fn kraken(&mut self, dt: f32, w: &Who, ev: &mut Events, out: &mut Vec<Limb>) -> (Vec3, bool) {
        let (mut shove, mut struck) = (Vec3::ZERO, false);
        for h in &mut self.holds { h.1 += dt; }
        match self.stage {
            Stage::Sign => {
                // It makes for where she will be, no faster than it can go.
                let ahead = flat(w.at + w.way * (12.0 - self.since).clamp(0.0, 3.0) - self.mid); let d = ahead.length();
                if d > 1e-3 { self.mid += ahead / d * d.min(13.0 * dt); }
                if self.beat <= 0.0 { self.beat = 0.4; let a = self.rng.range(0.0, TAU); let r = RING * self.rng.range(0.3, 1.2); ev.push(Event::Splash(self.mid + vec3(a.cos() * r, 0.0, a.sin() * r), 0.2 + 0.05 * self.since)); }
                if self.since >= 12.0 { if flat(w.at - self.mid).length() > 18.0 { self.lose("Whatever it was is astern, and gone down", ev); } else {
                    self.shown(ev); self.next = 9.0; for (n, h) in self.holds.iter_mut().enumerate() { *h = (Hold::Up, -(n as f32) * 0.5); }
                    self.task = "It has you by the keel. Strike each arm as it comes down, or sound the horn"; ev.push(Event::Shake(0.6)); ev.push(Event::News("It has her by the keel, and its arms are coming up round her".into(), Tone::Bad)); } }
            }
            Stage::Here => {
                self.mid += flat(w.at - self.mid) * ease(dt, 0.17);
                let drag = (0.42 + 0.16 * self.knocks as f32).min(0.9);
                shove = -flat(w.way) * drag; self.torn += w.pace() * (1.0 - drag) * dt;
                if let Some(n) = self.rearing {
                    self.doing += dt;
                    self.task = if self.doing >= REAR_OPENS { "Now: strike it, or sound the horn" } else { "An arm is rearing. Turn to it and wait" };
                    if self.doing >= REAR_LANDS {
                        self.holds[n] = (Hold::Across, 0.0); self.rearing = None; self.next = BETWEEN; self.knocks += 1; struck = !w.tender;
                        ev.push(Event::Shake(0.8)); ev.push(Event::Splash(self.mid, 1.0)); ev.push(Event::Sound(Cue::Bump, Some(self.mid), 1.0)); ev.push(Event::News(format!("An arm is across her. {} on", self.knocks), Tone::Bad));
                        if self.knocks >= 3 { self.lose("It holds her a long moment, and lets her go. She is still yours", ev); }
                    }
                } else {
                    self.next -= dt;
                    if self.since > 8.0 { self.task = "Watch for the next arm"; }
                    for h in &mut self.holds { if h.0 == Hold::Struck && h.1 > 14.0 { *h = (Hold::Up, 0.0); } }
                    // They take their turns from opposite sides of the ring, not round it in order.
                    if self.next <= 0.0 { match [0usize, 4, 2, 6, 1, 5, 3, 7].into_iter().find(|&n| self.holds[n].0 == Hold::Up && self.holds[n].1 > 3.0) {
                        Some(n) => { self.rearing = Some(n); self.doing = 0.0; self.holds[n] = (Hold::Rearing, 0.0); ev.push(Event::Sound(Cue::Breach, Some(self.arms[n].joints[LINKS / 2]), 0.8)); }
                        None => self.next = 1.0 } }
                }
                if self.torn > 90.0 { self.lose("She tears free of it", ev); } else if self.since > 170.0 { self.lose("The arms slide back under, one after another", ev); }
            }
            Stage::Leave => for h in &mut self.holds { if h.0 != Hold::Under { *h = (Hold::Under, 0.0); } },
        }
        let t = w.t; let deep = match self.stage { Stage::Sign => 30.0 - 2.0 * self.since.min(12.0), Stage::Here => 6.0, Stage::Leave => 6.0 + 4.0 * self.since };
        for n in 0..8 {
            let a = self.yaw + n as f32 / 8.0 * TAU; let o = vec3(a.cos(), 0.0, a.sin()); let r = o * RING; let k = n as f32;
            let sway = o.cross(Vec3::Y) * (2.0 * (t * 0.5 + k * 2.1).sin()); let up = |y: f32| Vec3::Y * y;
            let under = [r + o * 2.0 - up(10.0), r + o * 7.0 - up(15.0), r + o * 13.0 - up(20.0)];
            let (want, curl, slow) = match self.holds[n] {
                (Hold::Under, _) => (under, 0.3, 1.8), (Hold::Up, s) if s < 0.0 => (under, 0.3, 1.0),
                (Hold::Up, _) => ([r + o + up(5.0), r + o * 4.0 + sway * 0.5 + up(12.0), r - o + sway + up(8.5 + (t * 0.7 + k * 1.7).sin())], 0.62 + 0.15 * (t * 0.5 + k).sin(), 1.3),
                // Back and up, tall and shaking: the sign. Then down across her, all at once.
                (Hold::Rearing, _) if self.doing < REAR => ([r + o + up(7.0), r + o * 4.0 + up(13.0), r + o * (2.0 + 0.3 * (t * 19.0).sin()) + up(14.5)], 0.45, 0.5),
                (Hold::Rearing, _) => ([r + up(8.0), o * 5.0 + up(9.0), -o + up(3.0)], 0.1, 0.09),
                (Hold::Across, _) => ([r + up(6.0), o * 5.0 + up(6.0), -o * 2.0 + up(2.0)], 0.35 + 0.05 * (t * 2.1 + k).sin(), 0.25),
                (Hold::Struck, s) if s < 0.5 => ([r + o * 4.0 + up(6.0), r + o * 9.0 + up(10.0), r + o * 11.0 + up(4.0)], 0.9, 0.15), (Hold::Struck, _) => (under, 0.8, 1.2),
            };
            let e = ease(dt, slow); let root = self.root(n) - up(deep - 6.0); let mid = self.mid;
            let arm = &mut self.arms[n]; for (h, w) in arm.hold.iter_mut().zip(want) { *h += (w - *h) * e; } arm.curl += (curl - arm.curl) * e; arm.lay(root, mid);
            for j in 0..LINKS { let (p, q) = (arm.joints[j], arm.joints[j + 1]); out.push(Limb { id: self.id, part: 1, pos: (p + q) * 0.5, rot: aim(q - p, o), scale: taper(j), phase: t * 1.5 + k + j as f32 * 0.4 }); }
            let (p, q) = (arm.joints[LINKS - 1], arm.joints[LINKS]); out.push(Limb { id: self.id, part: 2, pos: q, rot: aim(q - p, o), scale: taper(LINKS), phase: t * 1.5 + k });
        }
        out.push(Limb { id: self.id, part: 0, pos: self.mid - Vec3::Y * (deep + 10.5), rot: aim(Vec3::Y, ahead(self.yaw)), scale: 1.0, phase: t });
        (shove, struck)
    }

    // ── The sea serpent: `doing` how long it has been turning on them, `kept` how long it has been faced, `lie` a knock's push left, `torn` its neck's height ──
    fn sheer(&mut self, ev: &mut Events) { self.doing = 0.0; self.kept = 0.0; self.next = self.rng.range(9.0, 13.0); self.progress = (self.progress + 0.15).min(1.0); ev.push(Event::News("It sheers off, and looks at you as it passes".into(), Tone::Good)); ev.push(Event::Splash(flat(self.mid), 0.7)); }
    fn serpent(&mut self, dt: f32, w: &Who, ev: &mut Events, out: &mut Vec<Limb>) -> (Vec3, bool) {
        let (mut shove, mut struck) = (Vec3::ZERO, false);
        let off = flat(self.mid - w.at); let d = off.length().max(0.1); let o = off / d;
        // Round them at its own distance, going with them as they go; or straight at them.
        self.called = (self.called - dt).max(0.0);
        let round = if self.called > 0.0 { 18.0 } else { 28.0 };
        let want = if self.stage == Stage::Leave { o * 6.0 } else if self.doing > 0.0 { flat(w.way) - o * 10.0 } else { flat(w.way) + vec3(-o.z, 0.0, o.x) * self.side * 5.0 - o * ((d - round) * 0.25).clamp(-6.0, 6.0) };
        self.yaw = wrap(self.yaw + wrap(yaw_of(want) - self.yaw).clamp(-0.9 * dt, 0.9 * dt));
        self.speed += (want.length().clamp(3.0, 11.0) - self.speed) * ease(dt, 1.2);
        self.mid += ahead(self.yaw) * self.speed * dt; self.come += self.speed * dt;
        let head = self.mid; if let Some(tr) = &mut self.trail { tr.go(head); }
        match self.stage {
            Stage::Sign => if self.since >= 8.0 { self.shown(ev); },
            Stage::Here => {
                let near = (0..10).filter_map(|k| self.trail.as_ref().map(|t| flat(t.point(k as f32 * 9.0) - w.at).length())).fold(f32::MAX, f32::min);
                if near < 45.0 { self.progress = (self.progress + dt / 90.0).min(1.0); }
                if self.beat <= 0.0 { self.beat = 0.7; let back = 16.0 + 17.0 * self.rng.below(4) as f32; let p = self.trail.as_ref().map_or(head, |t| t.point(back)); ev.push(Event::Splash(flat(p), 0.35)); if self.rng.chance(0.06) { ev.push(Event::Sound(Cue::MythNear, Some(head), 0.4)); } }
                if self.doing > 0.0 {
                    self.doing += dt; self.task = "It is turning on you. Look it in the eye, or use horn or light";
                    if w.eyes(w.on(head, 4.0), 0.85) { self.kept += dt; }
                    if self.kept >= 2.0 { self.sheer(ev); }
                    else if self.doing > 4.5 && d < 9.0 || self.doing > 8.0 {
                        self.doing = 0.0; self.kept = 0.0; self.next = self.rng.range(9.0, 13.0); self.knocks += 1; self.lie = 0.8; self.heading = yaw_of(-o); struck = !w.tender;
                        ev.push(Event::Shake(0.7)); ev.push(Event::Splash(flat(w.at), 1.0)); ev.push(Event::Sound(Cue::Bump, Some(w.at), 0.9)); ev.push(Event::News("It shoulders past you".into(), Tone::Bad));
                    }
                } else { self.next -= dt; self.task = "Keep it alongside"; if self.next <= 0.0 { self.doing = dt; self.kept = 0.0; ev.push(Event::Sound(Cue::MythNear, Some(head), 0.9)); } }
                if self.knocks >= 3 { self.lose("It has lost interest. The coils go under, one after another", ev); } else if self.progress >= 1.0 { self.win("It has run beside you, and found you good company", ev); }
                else if near > 120.0 { self.lose("You have left it behind", ev); } else if self.since > 160.0 { self.lose("The coils go under, one after another", ev); }
            }
            Stage::Leave => {}
        }
        if self.lie > 0.0 { self.lie -= dt; shove = ahead(self.heading) * 5.0; }
        let showing = match self.stage { Stage::Sign => smoothstep(1.0, 8.0, self.since), Stage::Here => 1.0, Stage::Leave => 1.0 - smoothstep(0.0, 8.0, self.since) };
        self.torn += (if self.doing > 0.0 { 4.6 } else { 3.4 } - self.torn) * ease(dt, 0.8);
        let Some(tr) = &self.trail else { return (shove, struck) };
        let put = |back: f32| { let p = tr.point(back); p.with_y(w.sea(p) * showing + coil(back, self.come, showing, self.torn)) };
        let (mut back, mut from) = (4.0, put(4.0));
        let nose = (put(0.0) - from).normalize_or(ahead(self.yaw)) + ahead(self.yaw) * 1.5;
        out.push(Limb { id: self.id, part: 0, pos: from, rot: aim(nose, Vec3::Y), scale: 1.0, phase: w.t });
        for k in 0..COILS {
            let s = 1.0 - 0.45 * smoothstep(0.55, 1.0, k as f32 / COILS as f32); let long = COIL * s;
            // As far back along the track as makes the piece its own length, whatever the slope.
            let mut go = long; for _ in 0..3 { let l = (put(back + go) - from).length(); go = (go * long / l.max(0.1)).clamp(0.25 * long, long); }
            back += go; let to = from + (put(back) - from).normalize_or(-ahead(self.yaw)) * long;
            out.push(Limb { id: self.id, part: 1, pos: (from + to) * 0.5, rot: aim(from - to, Vec3::Y), scale: s, phase: w.t * 1.2 - k as f32 * 0.3 });
            from = to;
        }
        out.push(Limb { id: self.id, part: 2, pos: from, rot: aim(from - put(back + 3.0), Vec3::Y), scale: 0.55, phase: w.t });
        (shove, struck)
    }

    // ── The island that is a fish: `kept` how near to waking, `flag` it is waking, `doing` for how long, `lie` how it lay when it began to go, `torn` the push as it goes ──
    /// Whether a point is on its back or within `m` metres of its side.
    fn against(&self, p: Vec3, m: f32) -> bool { let (x, z) = to_frame(p, self.mid, self.yaw); (x / (ISLE_LONG + m)).powi(2) + (z / (ISLE_WIDE + m)).powi(2) < 1.0 }
    /// How high it lies against its resting height, metres (0 or less).
    fn sunk(&self) -> f32 { match self.stage { Stage::Sign => -12.0 * (1.0 - smoothstep(0.0, 18.0, self.since)), Stage::Here if self.flag => -5.0 * smoothstep(8.0, 20.0, self.doing), Stage::Here => 0.0, Stage::Leave => self.lie - 16.0 * smoothstep(0.0, 13.0, self.since) } }
    /// Its back under a point, over the still water.
    pub fn back(&self, p: Vec3) -> Option<f32> { if self.id != MythId::IslandFish || !self.laid { return None; } let (x, z) = to_frame(p, self.mid, self.yaw); isle_back(x, z).map(|h| h + self.sunk()).filter(|h| *h > -8.0) }
    fn island(&mut self, dt: f32, w: &Who, ev: &mut Events, out: &mut Vec<Limb>) -> (Vec3, bool) {
        let (mut shove, mut struck) = (Vec3::ZERO, false);
        let there = self.against(w.at, 10.0) || self.against(w.p, 10.0);
        if self.stage == Stage::Sign && self.since >= 18.0 { self.shown(ev); self.beat = 6.0; }
        else if self.stage == Stage::Here && !self.flag {
            self.task = if there { "Stay by it and cut a turf of its back. Be ready to go" } else { "Go to the new island and land on it" };
            if there { if self.knocks == 0 { self.knocks = 1; ev.push(Event::News("The ground here is warm, and it gives a little".into(), Tone::Plain)); } self.kept = (self.kept + dt / 22.0).min(1.0); }
            self.progress = 0.6 * self.kept;
            if self.beat <= 0.0 { self.beat = 24.0; let p = of_frame(38.0, 4.0, 0.0, self.mid, self.yaw); ev.push(Event::Burst(p, vec3(0.86, 0.94, 0.98), 24)); ev.push(Event::Sound(Cue::Whale, Some(p), 0.5)); }
            if self.kept >= 1.0 { self.flag = true; self.beat = 0.0; ev.push(Event::Shake(0.5)); ev.push(Event::Sound(Cue::MythNear, Some(self.mid), 1.0)); ev.push(Event::News("The island shudders: get off it".into(), Tone::Bad)); }
            else if self.since > 220.0 { self.lose("The island has gone back down, as quietly as it came", ev); }
        } else if self.stage == Stage::Here {
            self.doing += dt; self.task = "It is waking. Get clear before it goes down"; self.progress = 0.6 + 0.35 * (self.doing / 20.0).min(1.0);
            if self.beat <= 0.0 { self.beat = 1.2; ev.push(Event::Shake(0.2)); let a = self.rng.range(0.0, TAU); ev.push(Event::Splash(of_frame(a.cos() * ISLE_LONG, 0.0, a.sin() * ISLE_WIDE, self.mid, self.yaw), 0.7)); }
            if self.doing > 20.0 {
                if there { self.lose("It goes down and you go a little way with it. The sea gives you back", ev); struck = !w.tender; self.torn = 2.0; self.heading = yaw_of(flat(w.at - self.mid) + Vec3::X * 0.01); }
                else { self.win("The island goes down behind you, and its moss is in your hands", ev); }
            }
        }
        // Its flank stops a hull; the hole it leaves throws her out.
        let (x, z) = to_frame(w.at, self.mid, self.yaw); let r2 = (x / ISLE_LONG).powi(2) + (z / ISLE_WIDE).powi(2);
        if self.torn > 0.0 { self.torn -= dt; shove = ahead(self.heading) * 6.0; }
        else if r2 < 1.0 && self.sunk() > -4.0 {
            let n = of_frame(x / (ISLE_LONG * ISLE_LONG), 0.0, z / (ISLE_WIDE * ISLE_WIDE), Vec3::ZERO, self.yaw).normalize_or(ahead(self.yaw + PI * 0.5));
            shove = n * (2.0 - flat(w.way).dot(n).min(0.0));
        }
        let dive = if self.stage == Stage::Leave { smoothstep(0.0, 9.0, self.since) } else { 0.0 };
        let shake = if self.flag && self.stage == Stage::Here { 0.006 * (w.t * 13.0).sin() } else { 0.0 };
        out.push(Limb { id: self.id, part: 0, pos: self.mid.with_y(self.sunk()), rot: Quat::from_rotation_y(-self.yaw) * Quat::from_rotation_z(shake - 0.22 * dive) * Quat::from_rotation_x(shake), scale: 1.0, phase: w.t * 0.3 });
        (shove, struck)
    }

    // ── The seal folk: `kept` how long they have been trusted, then how long her eye has been held; `flag` one is coming in; `knocks` she has stood up ──
    fn selkie(&mut self, dt: f32, w: &Who, ev: &mut Events, out: &mut Vec<Limb>) -> (Vec3, bool) {
        let off = flat(self.mid - w.at); let d = off.length().max(0.1); let still = w.pace() < 1.5;
        let here = w.on(self.mid, 0.9);
        match self.stage {
            Stage::Sign => if self.since >= 3.0 { self.shown(ev); },
            Stage::Here => {
                if d < 30.0 && w.pace() > 3.0 { self.alarm += dt; } else { self.alarm = (self.alarm - dt * 0.5).max(0.0); }
                if !self.flag {
                    if still && d < 72.0 { self.kept += dt; } else { self.kept = (self.kept - 2.0 * dt).max(0.0); }
                    self.task = if d >= 72.0 { "Go nearer, slowly" } else if still { "Keep still. Hold out a hand" } else { "Too quick. Lie still" };
                    self.progress = 0.5 * (self.kept / 26.0).min(1.0);
                    if self.kept >= 26.0 { self.flag = true; self.kept = 0.0; self.since = 0.0; ev.push(Event::News("One of the seals is coming in: keep still".into(), Tone::Plain)); }
                    else if self.since > 150.0 { self.lose("The seals have gone about their own business", ev); }
                } else {
                    let keep = w.half + 4.0; if d > keep { self.mid -= off / d * (2.4 * dt).min(d - keep); }
                    if d <= keep + 2.0 {
                        if self.knocks == 0 { self.knocks = 1; ev.push(Event::News("She stands up out of the water, and it is not a seal".into(), Tone::Plain)); ev.push(Event::Sound(Cue::MythNear, Some(here), 0.7)); }
                        self.task = "Hold her eye";
                        if w.eyes(here, 0.8) && still { self.kept += dt; } else { self.kept = (self.kept - 0.5 * dt).max(0.0); }
                    } else { self.task = "Keep still. She is coming in"; }
                    self.progress = 0.5 + 0.5 * (self.kept / 16.0).min(1.0);
                    if self.kept >= 16.0 { self.win("She held your eye a long moment, and left something on the water", ev); }
                    else if self.since > 75.0 { self.lose("You looked away, and there were only seals", ev); }
                }
                if self.alarm > 1.0 { self.lose("The seals are gone, without a ring on the water", ev); }
            }
            Stage::Leave => {}
        }
        let low = match self.stage { Stage::Sign => 1.0 - smoothstep(0.0, 2.5, self.since), Stage::Here => 0.0, Stage::Leave => smoothstep(0.0, 3.0, self.since) } * 2.4;
        let face = yaw_of(-off);
        if self.knocks > 0 { out.push(Limb { id: self.id, part: 1, pos: w.on(self.mid, -0.85 - low), rot: Quat::from_rotation_y(-face), scale: 1.0, phase: w.t }); }
        for k in if self.knocks > 0 { 1 } else { 0 }..3 {
            // The others hang back behind her, in a loose fan.
            let o = if k == 0 { Vec3::ZERO } else { ahead(face + PI + (k as f32 - 1.5) * 1.2) * (5.0 + 2.0 * k as f32) };
            let bob = 0.12 * (w.t * 0.9 + k as f32 * 2.0).sin();
            out.push(Limb { id: self.id, part: 0, pos: w.on(self.mid + o, -0.35 + bob - low), rot: aim(ahead(face) * 0.35 + Vec3::Y, -ahead(face)), scale: 1.0 - 0.1 * k as f32, phase: w.t + k as f32 * 2.0 });
        }
        (Vec3::ZERO, false)
    }

    // ── The Flying Dutchman: `called` seconds she still answers a light or horn, `kept` how long alongside, `doing` how long anyone has been near ──
    fn dutchman(&mut self, dt: f32, w: &Who, ev: &mut Events, out: &mut Vec<Limb>) -> (Vec3, bool) {
        let (x, z) = to_frame(w.at, self.mid, self.yaw); let off = flat(w.at - self.mid);
        let side = (x.abs() - 18.0).max(0.0).hypot((z.abs() - 4.5).max(0.0));
        if self.stage != Stage::Leave {
            if w.lit && off.length() < 260.0 { self.called = self.called.max(1.0); }
            self.called = (self.called - dt).max(0.0);
            if self.called > 0.0 && x > -10.0 {
                // She comes round to pass close down one side.
                let want = yaw_of(off) + self.side * (15.0 / off.length().max(15.0)).asin();
                self.yaw = wrap(self.yaw + wrap(want - self.yaw).clamp(-0.14 * dt, 0.14 * dt));
            }
            let pace = if self.called > 0.0 && side < 70.0 { 2.2 } else { 4.5 }; self.speed += (pace - self.speed) * ease(dt, 4.0);
        } else { self.speed *= 1.0 - ease(dt, 8.0); }
        self.mid += ahead(self.yaw) * self.speed * dt;
        if self.beat <= 0.0 { self.beat = 11.0; ev.push(Event::Sound(Cue::Bell, Some(self.mid), 0.5)); }
        match self.stage {
            Stage::Sign => if self.since >= 10.0 { self.shown(ev); },
            Stage::Here => {
                if side < 16.0 { self.kept += dt; self.task = "You are alongside. Stay with her"; } else { self.kept = (self.kept - 0.3 * dt).max(0.0); self.task = if side > 60.0 { "Show a light or sound a horn, and lay yourself alongside" } else { "Closer. Lie alongside her" }; }
                self.progress = (self.kept / 10.0).min(1.0);
                if side < 54.0 { self.doing += dt; }
                if self.kept >= 10.0 { self.win("Hands reach down from her rail, and set a lantern in yours", ev); } else if self.doing > 60.0 || self.since > 170.0 { self.lose("She is going down as she went down then: all standing", ev); }
            }
            Stage::Leave => {}
        }
        let shove = if x.abs() < 18.0 + w.half && z.abs() < 4.5 { of_frame(0.0, 0.0, if z < 0.0 { -3.0 } else { 3.0 }, Vec3::ZERO, self.yaw) } else { Vec3::ZERO };
        let down = if self.stage == Stage::Leave { smoothstep(0.0, 24.0, self.since) } else { 0.0 };
        let heave = w.water.moored(self.mid.x, self.mid.z).0 * (1.0 - down); let pos = self.mid.with_y(heave - 40.0 * down);
        let rot = Quat::from_rotation_y(-self.yaw) * Quat::from_rotation_z(0.02 * (w.t * 0.5).sin() - 0.35 * smoothstep(0.0, 0.5, down)) * Quat::from_rotation_x(0.05 * (w.t * 0.37).sin());
        for part in 0..2 { out.push(Limb { id: self.id, part, pos, rot, scale: 1.0, phase: w.t }); }
        // Her lanterns are the last of her.
        for (n, (at, till)) in [(vec3(-19.4, 9.4, 0.0), 0.85), (vec3(-0.6, 19.4, 0.0), 0.6), (vec3(9.8, 16.6, 0.0), 0.35)].into_iter().enumerate() { if down < till { out.push(Limb { id: self.id, part: 2, pos: pos + rot * at, rot, scale: 1.0, phase: w.t * 3.0 + n as f32 * 2.0 }); } }
        (shove, false)
    }

    // ── St Elmo's fire: `alarm` how long she has lain without way, `lie` a gust's push left ──
    fn stelmo(&mut self, dt: f32, w: &Who, ev: &mut Events, out: &mut Vec<Limb>) -> (Vec3, bool) {
        self.mid = w.at;
        match self.stage {
            Stage::Sign => if self.since >= 4.0 { self.shown(ev); ev.push(Event::News("St Elmo's fire on the masthead: the storm is at its height".into(), Tone::Plain)); },
            Stage::Here => {
                let need = if matches!(w.afloat, Afloat::Boat | Afloat::Sub) { 2.5 } else { 0.5 };
                let turn = wrap(w.yaw - self.heading).abs() / dt.max(1e-3);
                if w.pace() < need { self.alarm += dt; self.task = "Get way on her, or the fire goes out"; }
                else { self.alarm = (self.alarm - dt).max(0.0); if turn < 0.5 { self.progress = (self.progress + dt / 60.0).min(1.0); self.task = "Carry the fire. Hold your course"; } else { self.task = "Steady. The fire does not like to be swung"; } }
                self.next -= dt; if self.next <= 0.0 { self.next = self.rng.range(9.0, 14.0); self.lie = 1.5; self.side = -self.side; ev.push(Event::Shake(0.25)); ev.push(Event::Splash(w.at, 0.8)); }
                if self.progress >= 1.0 { self.win("The fire burns down to a bead of glass, and it is still warm", ev); } else if self.alarm > 14.0 || self.since > 120.0 { self.lose("The fire gutters and goes out", ev); }
            }
            Stage::Leave => {}
        }
        self.heading = w.yaw; let beam = ahead(w.yaw + PI * 0.5) * self.side;
        let shove = if self.lie > 0.0 { self.lie -= dt; beam * 2.2 } else { Vec3::ZERO };
        let size = match self.stage { Stage::Sign => 0.4 * smoothstep(1.0, 4.0, self.since), Stage::Here => 1.0 - 0.6 * (self.alarm / 14.0).min(1.0), Stage::Leave => 1.0 - smoothstep(0.0, 1.4, self.since) };
        if size > 0.01 { for (n, (fore, up, big)) in [(0.1, 1.0, 1.0), (0.85, 0.45, 0.6), (-0.8, 0.5, 0.5)].into_iter().enumerate() {
            let flick = 1.0 + 0.18 * (w.t * (9.0 + 2.0 * n as f32)).sin() * (w.t * 5.3 + n as f32).cos();
            let lean = -ahead(w.yaw) * (w.pace() * 0.03).min(0.5) + beam * self.lie.max(0.0) * 0.4;
            out.push(Limb { id: self.id, part: 0, pos: w.at + ahead(w.yaw) * (w.half * fore) + Vec3::Y * (w.mast * up), rot: Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + lean).normalize()), scale: size * big * flick, phase: w.t * 7.0 + n as f32 * 2.1 });
        } }
        (shove, false)
    }

    // ── The leviathan: `alarm` how much it has felt of whoever is over it, `flag` it is coming round again ──
    fn leviathan(&mut self, dt: f32, w: &Who, ev: &mut Events, out: &mut Vec<Limb>) -> (Vec3, bool) {
        let mut shove = Vec3::ZERO;
        let off = flat(w.at - self.mid); let d = off.length();
        // Straight under, on out into the dark, and round again.
        if d < 45.0 || self.stage == Stage::Leave { self.flag = false; } else if d > 150.0 { self.flag = true; }
        if self.flag { let want = yaw_of(off); self.yaw = wrap(self.yaw + wrap(want - self.yaw).clamp(-0.2 * dt, 0.2 * dt)); }
        let bottom = (w.ground)(self.mid.x, self.mid.z); let bottom = if bottom.is_finite() { bottom } else { -200.0 };
        let deep = if self.stage == Stage::Leave { -70.0 - 6.0 * self.since } else { (-72.0 + 40.0 * self.progress).min(w.p.y - 22.0) }.max(bottom + 9.0).min(-18.0);
        self.mid += ahead(self.yaw) * self.speed * dt; self.mid.y += ((deep - self.mid.y) * 0.25).clamp(-3.0, 3.0) * dt;
        let head = self.mid; if let Some(t) = &mut self.trail { t.go(head); }
        match self.stage {
            Stage::Sign => if self.since >= 8.0 { self.shown(ev); ev.push(Event::News("Something vast is going by underneath".into(), Tone::Plain)); },
            Stage::Here => {
                let still = w.pace() < if w.afloat == Afloat::Swim { 1.0 } else { 1.8 };
                self.alarm += (if w.lit { 0.5 } else { 0.0 } + if still { 0.0 } else { 0.4 }) * dt;
                if still && !w.lit { self.alarm = (self.alarm - 0.2 * dt).max(0.0); self.progress = (self.progress + dt / 80.0).min(1.0); }
                self.task = if w.lit { "Put out your light" } else if !still { "Lie still. It can feel you move" } else { "Lie still in the dark while it passes under" };
                if d < 25.0 { shove = ahead(self.yaw) * 0.8; if self.beat <= 0.0 { self.beat = 30.0; ev.push(Event::Shake(0.25)); ev.push(Event::Sound(Cue::Whale, Some(head), 1.0)); } }
                if self.alarm > 5.0 { self.lose("It has felt you, and it is gone into the dark", ev); } else if self.progress >= 1.0 { self.win("It looked up at you, and went on down. There is a tooth turning in the water", ev); } else if self.since > 220.0 { self.lose("It has gone on its way", ev); }
            }
            Stage::Leave => {}
        }
        let Some(tr) = &self.trail else { return (shove, false) };
        // The snout hardly moves, the tail sweeps wide.
        let put = |back: f32| { let p = tr.point(back); let q = tr.point(back + 2.0); let side = vec3(q.z - p.z, 0.0, p.x - q.x).normalize_or_zero(); let b = back / 150.0; p + side * (11.0 * (0.08 + b * b) * (w.t * 0.55 - b * 5.2).sin()) + Vec3::Y * (2.4 * b * (w.t * 0.27 - b * 2.6 + 1.0).sin()) };
        let (mut back, mut from) = (16.0, put(16.0));
        out.push(Limb { id: self.id, part: 0, pos: from, rot: aim(put(12.0) - from, Vec3::Y), scale: 1.0, phase: w.t * 0.55 });
        for k in 0..VERTEBRAE {
            let u = k as f32 / VERTEBRAE as f32; let s = 1.0 - 0.72 * u.powf(1.5); let long = VERTEBRA * s;
            back += long; let to = from + (put(back) - from).normalize_or(-ahead(self.yaw)) * long;
            out.push(Limb { id: self.id, part: 1, pos: (from + to) * 0.5, rot: aim(from - to, Vec3::Y), scale: s, phase: w.t * 0.55 - u * 5.2 }); from = to;
        }
        out.push(Limb { id: self.id, part: 2, pos: from, rot: aim(from - put(back + 4.0), Vec3::Y), scale: 1.0, phase: w.t * 0.55 - 5.2 });
        (shove, false)
    }
}
