//! The eight that can be fought: where each lies, how it wakes, how the fight runs and what is left when it falls.
//!
//! One is awake at a time. A fight is a round of rests, wind-ups that are shown before they land (a ring where the blow will
//! fall, and the creature's own body drawn back), blows, and a moment after each when it is open. `boss/fight.rs` has what each
//! does, `boss/pose.rs` how each is laid out to be drawn and struck, `boss/kinds.rs` their names and words.
//! Others call `spawn`, `hurt` and `locate`; the game calls `tick_bosses` once a step.
use crate::{event::*, game::Game, ids::*, land::Land, math::*, swell::Water, view::Blip, weather::Kind};
use glam::{Mat3, Quat, Vec3, vec3};
use serde::{Deserialize, Serialize};
mod fight;
mod kinds;
mod pose;
#[cfg(test)]
mod tests;
pub use kinds::{Spec, spec};
pub use pose::{PIECES, Rig, rig};

ids! {
    pub enum BossId { Kraken = "kraken", OldScar = "oldscar", Captain = "captain", Colossus = "colossus", Mother = "mother", Roc = "roc", Wyrm = "wyrm", Spawn = "spawn" }
}

/// What a piece is drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    /// A piece of a boss's own (`fas_models::boss`): numbered as `pose.rs` says.
    Boss(BossId, u8),
    /// A legend's piece, borrowed.
    Limb(MythId, u8),
    /// One of the Gaunt Mother's brood.
    Brood,
    /// Where a blow will fall: 0 the ring (as wide as `scale`), 1 the disc that fills it as the blow nears. `tint` is its colour.
    Ring(u8),
    /// What marks a lair while its owner sleeps.
    Sign(BossId),
}
/// One thing to draw this frame. Models face +x with +y up.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub look: Look, pub pos: Vec3, pub rot: Quat, pub scale: f32, /// The moment of its own small motion, radians.
    pub phase: f32, /// 0 to 1: just struck, it shows white.
    pub flash: f32, /// 0 to 1: how broken it is (darker, limp).
    pub wound: f32, pub tint: Vec3, pub ghost: bool, /// 0 none, 1 swims, 2 its tail beats up and down.
    pub anim: u8,
}
impl Piece {
    fn new(look: Look, pos: Vec3, rot: Quat) -> Self { Self { look, pos, rot, scale: 1.0, phase: 0.0, flash: 0.0, wound: 0.0, tint: Vec3::ONE, ghost: false, anim: 0 } }
}
/// Somewhere a blow can land: a ball, which part it is, and how much of the blow tells there.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Target { pub c: Vec3, pub r: f32, pub part: u8, pub mult: f32 }

/// One that is awake.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Boss {
    pub id: BossId, pub pos: Vec3, pub yaw: f32, pub health: f32, /// 1, 2 or 3.
    pub phase: u8, /// What its parts have left: arms, knees, lanterns (seconds till each burns again).
    pub parts: Vec<f32>, pub home: Vec3, /// Called by a command: it needs no hour and no lair.
    pub forced: bool,
    #[serde(skip)] st: fight::St,
}
/// What the fight is told each step.
pub(crate) struct Ctx<'a> {
    pub dt: f32, /// The player's feet, eye and way; `at` is the boat's middle when they are at a helm.
    pub p: Vec3, pub eye: Vec3, pub vel: Vec3, pub at: Vec3, pub helm: bool, pub airborne: bool, pub grounded: bool, pub under: bool,
    pub water: Water, pub land: &'a Land, pub night: f32, /// Lamps and what is held, and the fires alone.
    pub lights: &'a [(Vec3, f32)], pub fires: &'a [(Vec3, f32)],
}
impl Ctx<'_> {
    /// The top of whatever is there: ground or sea.
    pub fn surface(&self, x: f32, z: f32) -> f32 { self.land.height(x, z).max(self.water.height(x, z)) }
    pub fn depth(&self, x: f32, z: f32) -> f32 { -self.land.height(x, z) }
}
/// What a step of the fight does to the world, applied when it is over.
#[derive(Default)]
pub(crate) struct Fx { pub wound: Option<&'static str>, pub hull: f32, pub shove: Vec3, pub cold: f32, pub unlight: bool, pub storm: bool, pub flash: bool }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Bosses {
    pub slain: Vec<BossId>, /// Those a rumour or a sign has told of: they are on the compass.
    pub heard: Vec<BossId>, pub awake: Option<Boss>,
    /// What to draw, and the lights of eyes and lanterns (where, how far, what colour).
    #[serde(skip)] pub pieces: Vec<Piece>, #[serde(skip)] pub lights: Vec<(Vec3, f32, Vec3)>,
    #[serde(skip)] targets: Vec<Target>, #[serde(skip)] lairs: Vec<(BossId, Vec3)>, #[serde(skip)] rng: Option<Rng>,
    /// Seconds of the slowed breath at a kill; the one that fell, and how long ago.
    #[serde(skip)] slow: f32, #[serde(skip)] fallen: Option<(Boss, f32)>,
    #[serde(skip)] noted: u16, #[serde(skip)] told: f32, #[serde(skip)] ram: f32, #[serde(skip)] stormed: bool,
}

/// Turns +x to `d` with +y as near `up` as may be.
pub(crate) fn aim(d: Vec3, up: Vec3) -> Quat {
    let x = d.normalize_or(Vec3::X); let mut z = x.cross(up); if z.length_squared() < 1e-6 { z = x.any_orthonormal_vector(); }
    let z = z.normalize(); Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
}
pub(crate) fn turn(yaw: f32) -> Quat { Quat::from_rotation_y(-yaw) }
fn flat(v: Vec3) -> f32 { v.with_y(0.0).length() }

impl Boss {
    fn new(id: BossId, at: Vec3, forced: bool) -> Self {
        let s = spec(id);
        let parts = match id { BossId::Kraken => vec![fight::ARM; fight::ARMS], BossId::Colossus => vec![fight::KNEE; 2], BossId::Captain => vec![0.0; 3], _ => vec![] };
        Self { id, pos: at, yaw: 0.0, health: s.health, phase: 1, parts, home: at, forced, st: fight::St::default() }
    }
    pub fn share(&self) -> f32 { (self.health / spec(self.id).health).clamp(0.0, 1.0) }
    fn phase_now(&self) -> u8 {
        let k = self.share();
        match self.id {
            BossId::Kraken => if k < 0.25 { 3 } else if k < 0.6 || self.parts.iter().filter(|a| **a <= 0.0).count() >= 3 { 2 } else { 1 },
            _ => if k < 0.34 { 3 } else if k < 0.67 { 2 } else { 1 },
        }
    }
}

impl Bosses {
    /// The short names `/spawnboss` takes, in the order of `BossId`.
    pub const NAMES: &'static [&'static str] = &["kraken", "oldscar", "captain", "colossus", "mother", "roc", "wyrm", "spawn"];
    pub fn title(name: &str) -> Option<&'static str> { BossId::from_id(&name.trim().to_ascii_lowercase()).map(|id| spec(id).title) }
    /// Brings one out by `at`, awake, whatever the hour: the next step sets it down where its kind can be (sea ones in the nearest water).
    pub fn spawn(&mut self, name: &str, at: Vec3, ev: &mut Events) -> Result<String, String> {
        let Some(id) = BossId::from_id(&name.trim().to_ascii_lowercase()) else { return Err(format!("No boss is called {}. There are: {}", name.trim(), Self::NAMES.join(", "))) };
        let at = if at.is_finite() { at } else { Vec3::ZERO };
        let s = spec(id); let mut b = Boss::new(id, at, true); b.st.settle = true;
        self.fallen = None; self.awake = Some(b); self.pose(None);
        ev.push(Event::Banner(s.title.into(), s.lore.into())); ev.push(Event::Sound(s.roar, None, 1.0)); ev.push(Event::Shake(0.5));
        Ok(format!("{} is here. {}", s.title, s.how))
    }
    /// A blow or a shot along a ray. True if it met the boss (even where it left no mark).
    pub fn hurt(&mut self, from: Vec3, dir: Vec3, reach: f32, power: f32, ev: &mut Events) -> bool {
        if !(from.is_finite() && dir.is_finite() && reach.is_finite() && power.is_finite()) || power <= 0.0 || reach <= 0.0 { return false; }
        let d = dir.normalize_or_zero(); if d == Vec3::ZERO { return false; }
        let mut best: Option<(f32, Target)> = None;
        for t in &self.targets {
            let to = t.c - from; let r = t.r + 0.3; let along = to.dot(d); let off = to.length_squared() - along * along;
            let enter = if to.length_squared() < r * r { 0.0 } else if along <= 0.0 || off > r * r { continue } else { along - (r * r - off).max(0.0).sqrt() };
            if enter <= reach && best.is_none_or(|b| enter < b.0) { best = Some((enter, *t)); }
        }
        let Some((far, t)) = best else { return false };
        self.strike(t, from + d * far, power, ev);
        true
    }
    fn strike(&mut self, t: Target, at: Vec3, power: f32, ev: &mut Events) {
        let Some(b) = &mut self.awake else { return };
        let was = b.health; let said = b.wounded(t.part, power * t.mult, ev); let took = was - b.health;
        ev.push(Event::Sound(Cue::Strike, Some(at), 0.9)); ev.push(Event::Burst(at, spec(b.id).blood, 8));
        ev.push(match said { Some(word) => Event::Float(at + Vec3::Y * 0.4, word.into(), Tone::Plain), None => Event::Float(at + Vec3::Y * 0.4, format!("{:.0}", took.max(1.0)), if t.mult > 1.2 { Tone::Grand } else { Tone::Good }) });
        b.st.flash = 1.0; b.st.recoil = 1.0; b.st.lately = 14.0; b.st.struck = t.part;
        self.judge(ev);
    }
    /// A new phase, or the end.
    fn judge(&mut self, ev: &mut Events) {
        let Some(b) = &mut self.awake else { return };
        let s = spec(b.id);
        if b.health <= 0.0 {
            b.health = 0.0; let id = b.id;
            ev.push(Event::BossDown(id.id().into())); ev.push(Event::Banner(s.title.into(), s.fall.into())); ev.push(Event::Shake(1.0)); ev.push(Event::Sound(s.roar, Some(b.pos), 1.0)); ev.push(Event::Sound(Cue::Chapter, None, 0.9));
            if !self.slain.contains(&id) { self.slain.push(id); }
            self.slow = 1.6; self.fallen = self.awake.take().map(|b| (b, 0.0));
            return;
        }
        let now = b.phase_now();
        if now > b.phase {
            b.phase = now; b.changed();
            ev.push(Event::BossPhase(b.id.id().into(), now)); ev.push(Event::Banner(s.title.into(), s.words[(now as usize - 1).min(2)].into())); ev.push(Event::Shake(0.8)); ev.push(Event::Sound(s.roar, Some(b.pos), 1.0));
        }
    }
    /// The nearest that still lives: the one awake, or a lair.
    pub fn locate(&self, from: Vec3) -> Option<(String, Vec3)> {
        let far = |p: Vec3| if from.is_finite() { flat(p - from) } else { 0.0 };
        self.awake.iter().map(|b| (b.id, b.pos)).chain(self.lairs.iter().filter(|l| !self.slain.contains(&l.0) && self.awake.as_ref().is_none_or(|b| b.id != l.0)).copied())
            .min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(id, p)| (spec(id).title.to_string(), p))
    }
    /// For the bar across the screen: name, health 0 to 1, a word for the phase. While the fight is near, or it was hurt lately.
    pub fn bar(&self, from: Vec3) -> Option<(String, f32, String)> {
        let b = self.awake.as_ref()?; let s = spec(b.id);
        (flat(b.pos - from) < s.leash || b.st.lately > 0.0).then(|| (s.title.to_string(), b.share(), s.words[(b.phase as usize - 1).min(2)].to_string()))
    }
    /// How fast the world runs: slowed for a breath when one falls.
    pub fn pace(&self) -> f32 { if self.slow > 0.0 { 0.3 + 0.7 * (1.0 - (self.slow / 1.6).clamp(0.0, 1.0)).powi(2) } else { 1.0 } }
    /// The word that is about of the nearest one heard of, for the chart.
    pub fn rumour(&self, from: Vec3) -> String {
        let near = self.lairs.iter().filter(|l| self.heard.contains(&l.0) && !self.slain.contains(&l.0)).min_by(|a, b| flat(a.1 - from).total_cmp(&flat(b.1 - from)));
        near.map_or(String::new(), |(id, p)| { let (deg, point) = bearing(*p - from); format!("{}: {:.0} m off, {point} ({deg}°). {}", spec(*id).title, flat(*p - from), spec(*id).rumour) })
    }
    /// Those heard of, and the one awake, for the compass.
    pub fn blips(&self, from: Vec3, yaw: f32, out: &mut Vec<Blip>) {
        let mut put = |to: Vec3, label: &str, strong: bool| { let d = to - from; out.push(Blip { angle: wrap(yaw_of(d) - yaw), far: flat(d), icon: "mark", label: label.into(), strong }); };
        if let Some(b) = &self.awake { put(b.pos, spec(b.id).title, true); }
        for (id, p) in &self.lairs { if self.heard.contains(id) && !self.slain.contains(id) && self.awake.as_ref().is_none_or(|b| b.id != *id) && flat(*p - from) < 4000.0 { put(*p, spec(*id).title, false); } }
    }
    /// Where each lies, for whoever draws a chart of them: those heard of only.
    pub fn marks(&self) -> Vec<(String, [f32; 2])> { self.lairs.iter().filter(|l| self.heard.contains(&l.0) && !self.slain.contains(&l.0)).map(|(id, p)| (spec(*id).title.to_string(), [p.x, p.z])).collect() }
    pub fn lair(&self, id: BossId) -> Option<Vec3> { self.lairs.iter().find(|l| l.0 == id).map(|l| l.1) }

    /// Lays out what is drawn and what can be struck from the one awake (or the one that fell).
    fn pose(&mut self, c: Option<&Ctx>) {
        self.pieces.clear(); self.targets.clear(); self.lights.clear();
        if let Some(b) = &self.awake { b.lay(c, None, &mut self.pieces, &mut self.targets, &mut self.lights); }
        else if let Some((b, t)) = &self.fallen { b.lay(c, Some(*t), &mut self.pieces, &mut Vec::new(), &mut self.lights); }
        self.pieces.retain(|p| p.pos.is_finite() && p.rot.is_finite() && p.scale.is_finite() && p.phase.is_finite());
        self.targets.retain(|t| t.c.is_finite() && t.r.is_finite());
        self.lights.retain(|l| l.0.is_finite() && l.1.is_finite());
    }

    /// A step: the lairs, who wakes, the fight, what it did.
    pub fn tick(&mut self, dt: f32, g: &mut Game, ev: &mut Events) {
        if !dt.is_finite() || dt <= 0.0 || !g.body.pos.is_finite() { return; }
        let dt = dt.min(0.1);
        self.slow = (self.slow - dt / self.pace().max(0.3)).max(0.0); self.told = (self.told - dt).max(0.0); self.ram = (self.ram - dt).max(0.0);
        let rng = self.rng.get_or_insert_with(|| Rng::new(g.atlas.seed ^ 0xb055)).clone(); let mut rng = rng;
        if self.lairs.len() < BossId::COUNT { let id = BossId::ALL[self.lairs.len()]; let at = kinds::lair(id, &g.atlas, &g.land, &mut Rng::new(g.atlas.seed ^ (0x1a1 + id.n() as u64))); self.lairs.push((id, at)); }
        let p = g.body.pos; let helm = g.helm().and_then(|n| g.fleet.boats.get(n as usize)).map(|b| (b.pos, b.vel, b.airborne));
        let night = g.clock.night();
        self.wake(p, night, ev);
        self.hearsay(g, p, ev);
        // ── The fight ──
        let mut fx = Fx::default();
        if self.awake.is_some() || self.fallen.is_some() {
            let lights = if self.awake.as_ref().is_some_and(|b| b.id == BossId::Mother) { g.lights() } else { vec![] };
            let c = Ctx { dt, p, eye: g.body.eye(), vel: helm.map_or(g.body.vel, |h| h.1), at: helm.map_or(p, |h| h.0), helm: helm.is_some(), airborne: helm.is_some_and(|h| h.2), grounded: g.body.floor.is_some(), under: g.body.under, water: g.water(), land: &g.land, night, lights: &lights, fires: &g.fires };
            if let Some(b) = &mut self.awake {
                if b.st.settle { b.st.settle = false; b.pos = kinds::settle(b.id, b.pos, c.at, g.body.yaw, &c); b.home = b.pos; b.st.anchor = c.at; b.st.rest = 2.5; }
                let gone = b.step(&c, &mut fx, &mut rng, ev);
                // A fire under it burns it.
                if !c.fires.is_empty() && self.targets.iter().any(|t| c.fires.iter().any(|f| f.0.distance(t.c) < t.r + 3.0)) { if let Some(b) = &mut self.awake { b.health -= 2.0 * dt * if b.id == BossId::Mother { 2.0 } else { 1.0 }; b.st.lately = 14.0; b.st.flash = b.st.flash.max(0.4); } }
                if gone { self.awake = None; }
            }
            if let Some((b, t)) = &mut self.fallen { *t += dt; b.st.clock += dt; }
            self.pose(Some(&c));
            // A hull driven into it.
            if let (Some((at, vel, _)), true) = (helm, self.ram <= 0.0) { let fast = vel.length(); if fast > 5.0 { if let Some(t) = self.targets.iter().find(|t| t.c.distance(at + Vec3::Y * 0.5) < t.r + 2.6).copied() { self.ram = 1.5; fx.hull += 0.05; fx.shove -= vel * 0.6; self.strike(t, t.c + (at - t.c).normalize_or_zero() * t.r, 20.0 * (fast / 10.0).clamp(0.6, 1.4), ev); ev.push(Event::Sound(Cue::Hull, Some(at), 1.0)); ev.push(Event::Shake(0.7)); } } }
        } else { self.pieces.clear(); self.targets.clear(); self.lights.clear(); }
        self.judge(ev);
        self.signs(p, g.water());
        // ── What it did ──
        if let Some(why) = fx.wound { if !g.creative() { let was = (g.body.lives, g.body.armour); let lost = g.body.wound(ev); if was != (g.body.lives, g.body.armour) { ev.push(Event::Shake(0.9)); ev.push(Event::Sound(Cue::Bite, None, 1.0)); } if lost { ev.push(Event::LostLife(why.into())); } } }
        if fx.cold > 0.0 && !g.creative() { g.body.warmth = (g.body.warmth - fx.cold).max(0.05); }
        if fx.unlight && g.body.lit { g.body.lit = false; ev.push(Event::News("Your light gutters and goes out".into(), Tone::Bad)); }
        if let Some(b) = g.helm().and_then(|n| g.fleet.boats.get_mut(n as usize)) { if fx.hull > 0.0 { b.hull = (b.hull - fx.hull).max(0.0); ev.push(Event::Shake(1.0)); ev.push(Event::Sound(Cue::Hull, None, 1.0)); } if fx.shove.is_finite() { b.pos += fx.shove.with_y(0.0).clamp_length_max(6.0) * dt; } }
        if fx.storm { self.stormed = true; if g.weather.kind != Kind::Storm { g.weather.set(Kind::Storm, 40.0); } } else if self.stormed { self.stormed = false; g.weather.set(Kind::Clear, 300.0); }
        if fx.flash { g.weather.flash = 1.0; }
        // ── What it leaves ──
        if let Some((b, t)) = &self.fallen {
            let (id, at, t) = (b.id, b.pos, *t); let s = spec(id);
            if t >= 2.2 && t - dt < 2.2 {
                let at = at.with_y(at.y.max(g.water().height(at.x, at.z)) + 1.0);
                for k in 0..4 { ev.push(Event::Burst(at + ahead(k as f32 * 1.6) * 1.5, [vec3(1.0, 0.85, 0.3), s.blood][k % 2], 16)); }
                ev.push(Event::Sound(Cue::Coin, Some(at), 1.0)); ev.push(Event::Sound(Cue::Discover, None, 0.9));
                let mut won = vec![];
                for &(i, n) in s.loot { let t = if g.creative() { g.body.bag.add(i, 0); n } else { g.body.take(i, n) }; g.body.store.add(i, n - t); ev.push(Event::Took(i, n, at)); won.push(format!("{n} {}", if n == 1 { i.name() } else { i.plural() })); }
                ev.push(Event::Float(g.body.eye() + g.body.look() * 2.0, format!("+{}", won.join(", +")), Tone::Grand));
                if !g.progress.relics.contains(&s.relic) { ev.push(Event::GotRelic(s.relic)); ev.push(Event::News(format!("{}: {}", s.trophy, s.trophy_text), Tone::Grand)); }
                ev.push(Event::News(format!("{} is down. You have {}. What does not fit the bag is at home.", s.title, won.join(", ")), Tone::Good));
                // And a book of a spell not yet known, if there is one left to learn (enchant.rs).
                let all = crate::enchant::SPELLS; let from = id.n() * 3;
                if let Some(b) = (0..all.len()).filter_map(|k| all.get((from + k) % all.len())).find(|b| !g.charms.knows(b.id)) {
                    g.charms.known.push(b.id.into()); if g.charms.chosen.is_empty() { g.charms.chosen = b.id.into(); }
                    ev.push(Event::Learned(format!("spell:{}", b.id))); ev.push(Event::Sound(Cue::Learn, None, 0.8)); ev.push(Event::News(format!("Among what it leaves is a book, dry as the day it was written: {}", b.name), Tone::Grand));
                }
            }
            if t > 7.0 { self.fallen = None; }
        }
        self.rng = Some(rng);
    }
    /// Whether one whose lair the player has come to wakes.
    fn wake(&mut self, p: Vec3, night: f32, ev: &mut Events) {
        if self.awake.is_some() || self.fallen.is_some() { return; }
        for &(id, at) in &self.lairs {
            if self.slain.contains(&id) { continue; }
            let s = spec(id); let far = flat(at - p);
            if far < 260.0 && self.noted & (1 << id.n()) == 0 { self.noted |= 1 << id.n(); if !self.heard.contains(&id) { self.heard.push(id); } ev.push(Event::News(s.sign.into(), Tone::Plain)); ev.push(Event::Sound(Cue::MythNear, None, 0.6)); }
            if far < s.wake && (id != BossId::Mother || night > 0.5) {
                self.awake = Some(Boss::new(id, at, false));
                if !self.heard.contains(&id) { self.heard.push(id); }
                ev.push(Event::Banner(s.title.into(), s.lore.into())); ev.push(Event::Sound(s.roar, Some(at), 1.0)); ev.push(Event::Shake(0.6)); ev.push(Event::News(s.how.into(), Tone::Plain));
                return;
            }
        }
    }
    /// In a village, somebody always knows of the nearest one.
    fn hearsay(&mut self, g: &Game, p: Vec3, ev: &mut Events) {
        if self.told > 0.0 || self.lairs.len() < BossId::COUNT { return; }
        if g.myths.done.contains(&MythId::Kraken) && !self.heard.contains(&BossId::Kraken) && !self.slain.contains(&BossId::Kraken) { self.heard.push(BossId::Kraken); self.told = 60.0; ev.push(Event::News("It let go of the boat, but it is not gone. The chart has its ground marked now: it can be fought there".into(), Tone::Plain)); return; }
        let Some(v) = g.villages.list.iter().find(|v| glam::vec2(p.x, p.z).distance(v.pos) < v.radius + 15.0) else { return };
        let Some(&(id, at)) = self.lairs.iter().filter(|l| !self.heard.contains(&l.0) && !self.slain.contains(&l.0)).min_by(|a, b| flat(a.1 - p).total_cmp(&flat(b.1 - p))) else { return };
        self.heard.push(id); self.told = 240.0;
        let (_, point) = bearing(at - p);
        ev.push(Event::News(format!("They say in {}: {} It lies {:.0} m to the {point}, and is on your compass now.", v.name, spec(id).rumour, (flat(at - p) / 50.0).round() * 50.0), Tone::Plain));
    }
    /// What marks the lairs of those asleep, near enough to see.
    fn signs(&mut self, p: Vec3, water: Water) {
        for &(id, at) in &self.lairs {
            if self.slain.contains(&id) || self.awake.as_ref().is_some_and(|b| b.id == id) || self.fallen.as_ref().is_some_and(|b| b.0.id == id) || flat(at - p) > 700.0 { continue; }
            pose::sign(id, at, water, &mut self.pieces, &mut self.lights);
        }
    }
}

impl Game {
    /// The bosses' step. They are taken out while they look at the rest of the game, and put back.
    pub fn tick_bosses(&mut self, dt: f32, ev: &mut Events) { let mut b = std::mem::take(&mut self.bosses); b.tick(dt, self, ev); self.bosses = b; }
}
