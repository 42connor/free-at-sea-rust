//! The whitetip and the swimmer: it notices, circles, closes in, and comes; a ring tells the moment, and a blow in it turns the
//! shark away. The first only looks. Nothing comes over the shallows, near dolphins, or at anyone out of the water.
//! The times are creatures.ts's SHARK and the fight in game.ts.
use super::{kinds::*, swim::*, *};
use crate::event::Tone;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Stage { #[default] None, Circle, Warn, Charge, Away }
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hunt { pub stage: Stage, /// The hunter's id.
    who: u32, since: f32, rest: f32, pub interest: f32, /// How many have come in close.
    round: u32, from: Vec3, far: f32, spear: bool, knife: bool, early: Option<f32> }
/// How far off a swimmer is noticed, the seconds it circles and then closes, and how long it leaves them alone after.
const NOTICE: f32 = 46.0;
const CIRCLE: f32 = 6.0;
const WARN: f32 = 3.5;
const REST: f32 = 40.0;
/// The seconds a run takes at the usual difficulty: the ring from 1 to 0.
const RUN: f32 = 2.3;
/// A blow this much too soon, in seconds, is held until the moment opens.
const EARLY: f32 = 0.2;
/// The part of the ring in which a blow lands. The longer the arm, the sooner it can begin.
fn mark(spear: bool, knife: bool) -> (f32, f32) { if spear { (0.04, 0.50) } else if knife { (0.06, 0.40) } else { (0.08, 0.32) } }
fn run(keen: f32) -> f32 { RUN / if keen.is_finite() { keen.clamp(0.5, 1.6).sqrt() } else { 1.0 } }
impl Life {
    /// What is in the hand, so that the mark is drawn as wide as it is. Taken from the last blow otherwise.
    pub fn arm(&mut self, spear: bool, knife: bool) { self.hunt.spear = spear; self.hunt.knife = knife; }
    /// The player strikes: true if the timing turned the shark. A blow a hair too soon is held, and goes in as the moment opens.
    pub fn strike(&mut self, spear: bool, knife: bool, events: &mut Events) -> bool {
        self.arm(spear, knife);
        let Some(a) = self.attack.as_mut() else { return false };
        a.mark = mark(spear, knife);
        let a = *a;
        if a.ring >= a.mark.0 && a.ring <= a.mark.1 { self.turned(events); return true; }
        if a.ring > a.mark.1 { self.hunt.early = Some(self.time); if a.ring > a.mark.1 + 0.25 { events.push(Event::News("Too soon: strike when the ring meets the mark".into(), Tone::Bad)); } }
        false
    }
    fn turned(&mut self, ev: &mut Events) {
        let at = self.attack.map(|a| a.from);
        self.attack = None;
        let rest = if self.hunt.spear { REST * 3.0 } else { REST };
        self.away(rest);
        if let Some(p) = at { ev.push(Event::Splash(p.with_y(p.y.max(-0.1)), 0.6)); ev.push(Event::Burst(p, Vec3::new(0.86, 0.94, 0.98), 14)); }
        ev.push(Event::News(if self.hunt.spear { "The spear went in: it will not be back for a while" } else { "It has had enough: the shark turns away" }.into(), Tone::Good));
    }
    #[cfg(test)]
    pub(super) fn hunt_id(&self) -> u32 { self.hunt.who }
    pub(super) fn hunt_who(&self) -> u32 { self.hunt.who }
    /// Struck when it was only passing: it turns on whoever did it, and does not stop to look.
    pub(super) fn set_on(&mut self, id: u32) { self.hunt = Hunt { stage: Stage::Circle, who: id, since: self.time, interest: 0.0, early: None, round: self.hunt.round.max(2), ..self.hunt }; }
    /// A blow that met it in its run.
    pub(super) fn strike_home(&mut self, ev: &mut Events) { self.turned(ev); ev.push(Event::SharkTurned); }
    fn away(&mut self, rest: f32) { self.attack = None; self.hunt.stage = Stage::Away; self.hunt.since = self.time; self.hunt.rest = self.time + rest; self.hunt.interest = 0.0; self.hunt.early = None; }
    /// The sharks' own round, and the hunt if there is one. Returns a bite.
    pub(super) fn hunting(&mut self, c: &Ctx, ev: &mut Events) -> Option<Blow> {
        let keen = if c.p.shark.is_finite() { c.p.shark.clamp(0.0, 3.0) } else { 1.0 };
        let safe = !c.p.swimming || c.shallows() || self.guarded(c.mid);
        let mut blow = None;
        let hunter = if self.hunt.stage == Stage::None { None } else { self.animals.iter().position(|a| a.id == self.hunt.who && kind(a.species).way == Way::Shark) };
        // The great white does not look first, comes faster, and is soon back.
        let fierce = hunter.is_some_and(|i| self.animals[i].species == Species::GreatWhite);
        let keen = if fierce { (keen * 1.5).max(0.8) } else { keen };
        if hunter.is_none() && self.hunt.stage != Stage::None { self.attack = None; self.hunt.stage = Stage::None; }
        // Each on its round: a fin shown now and then in quiet water.
        let (mut near, mut nearest) = (None, NOTICE);
        for i in 0..self.animals.len() {
            if kind(self.animals[i].species).way != Way::Shark || Some(i) == hunter { continue; }
            let (a, m) = (&mut self.animals[i], &mut self.minds[i]); let k = kind(a.species);
            let Some(g) = self.groups.get(m.group as usize) else { continue };
            let every = 55.0 + 30.0 * m.seed; let t = (c.time + m.seed * 90.0).rem_euclid(every);
            let fin = smoothstep(0.0, 3.0, t) * (1.0 - smoothstep(10.0, 13.0, t)) * smoothstep(3.0, 1.5, c.calm);
            let sway = vec3((c.time * 0.3 + m.seed * 30.0).sin(), 0.0, (c.time * 0.23 + m.seed * 70.0).cos()) * 3.0;
            let to = g.at + sway; let to = to.with_y(lerp(to.y, -0.35, fin));
            let prev = pursue(a, m, to, ahead(g.yaw) * g.speed, k.slow * 2.2, 0.5, c);
            hold(a, m, prev, (0.7, if fin > 0.1 { 0.3 } else { 0.8 }), 7, i, c);
            face(a, m, k, c.dt);
            let d = a.pos.distance(c.mid); if d < nearest { nearest = d; near = Some(i); }
        }
        let Some(i) = hunter else {
            // Its interest builds: with depth, with blood, and with how hard the world is.
            let deep = (-c.mid.y / 48.0).clamp(0.0, 1.0);
            if let Some(i) = near.filter(|_| !safe && self.time > self.hunt.rest) {
                let white = self.animals[i].species == Species::GreatWhite;
                self.hunt.interest += c.dt * keen * (0.012 + 0.05 * deep + if c.p.bleeding { 0.12 } else { 0.0 }) * if white { 3.0 } else { 1.0 };
                if self.hunt.interest >= 1.0 {
                    let a = &self.animals[i];
                    self.hunt = Hunt { stage: Stage::Circle, who: a.id, since: self.time, interest: 0.0, early: None, ..self.hunt };
                    ev.push(Event::News(if white { "A great white is circling: get out of the water" } else { "Shark circling" }.into(), Tone::Bad));
                }
            } else { self.hunt.interest = (self.hunt.interest - c.dt * 0.02).max(0.0); }
            return None;
        };
        if safe && self.hunt.stage != Stage::Away {
            if c.p.swimming { ev.push(Event::News(if c.shallows() { "The shark has gone" } else { "The dolphins drove the shark off" }.into(), Tone::Good)); }
            self.away(REST * 0.75);
        }
        let t = self.time - self.hunt.since;
        let (a, m) = (&mut self.animals[i], &mut self.minds[i]); let k = kind(a.species);
        let gi = m.group as usize;
        let off = (a.pos - c.mid).with_y(0.0); let dist = a.pos.distance(c.mid);
        let gap = (0.6, 0.25);
        let mut roll = 0.0; let mut next = None;
        // Round the swimmer, drawing in: always on from where it is, so it goes by and never cuts across them.
        let round = |a: &mut Animal, m: &mut Mind, r: f32, speed: f32| {
            let way = if m.seed > 0.5 { 1.0 } else { -1.0 };
            let at = yaw_of(off) + way * (speed * 0.9 / r).min(0.8);
            let to = (c.mid + ahead(at) * r).with_y((c.mid.y - 0.3).min(-0.4));
            let prev = pursue(a, m, to, Vec3::ZERO, speed + (dist - r).max(0.0) * 0.4, 1.4, c);
            hold(a, m, prev, gap, 3, i, c);
            face(a, m, k, c.dt);
        };
        match self.hunt.stage {
            Stage::Circle => { round(a, m, 14.0 - 3.0 * (t / CIRCLE).min(1.0), 4.2); if t > CIRCLE && dist < 20.0 { next = Some(Stage::Warn); } else if t > 25.0 { next = Some(Stage::Away); } }
            Stage::Warn => {
                round(a, m, 10.0 - 1.5 * (t / WARN).min(1.0), 5.2);
                // The first of them, and any in a world made for building, only looks.
                if t > WARN { next = Some(if c.p.creative || keen <= 0.0 || (self.hunt.round <= 1 && keen <= 1.0 && !fierce) { Stage::Away } else if dist > 6.0 && dist < 16.0 { Stage::Charge } else { Stage::Warn }); if t > WARN + 12.0 { next = Some(Stage::Away); } }
            }
            Stage::Charge => {
                let took = run(keen); let ring = (1.0 - t / took).clamp(0.0, 1.0);
                // The run is laid to the ring: where it is, is what the ring says.
                let dir = self.hunt.from;
                let to = c.mid + dir * (0.9 + (self.hunt.far - 0.9) * ring.powf(1.15));
                let prev = a.pos;
                let step = (to - a.pos).clamp_length_max((k.fast * 1.6) * c.dt);
                a.pos += step; m.vel = step / c.dt;
                hold(a, m, prev, gap, 1, i, c);
                a.yaw = wrap(a.yaw + wrap(yaw_of(-dir) - a.yaw) * ease(c.dt, 0.15)); a.pitch += ((-dir.y).clamp(-0.5, 0.5) - a.pitch) * ease(c.dt, 0.2);
                beat(a, k, k.fast, c.dt);
                // It rolls onto its side as it comes in to bite.
                roll = 1.1 * smoothstep(0.45, 0.15, ring);
                let mark = mark(self.hunt.spear, self.hunt.knife);
                let at = a.pos;
                self.attack = Some(Attack { ring, mark, from: at });
                if ring <= mark.1 && self.hunt.early.is_some_and(|e| self.time - e <= EARLY + c.dt) {
                    self.turned(ev);
                    ev.push(Event::SharkTurned); ev.push(Event::Sound(Cue::Strike, None, 1.0));
                } else if ring <= 0.0 {
                    if at.distance(c.mid) < 2.4 { blow = Some(Blow::Shark); ev.push(Event::Splash(c.mid.with_y(c.mid.y.min(0.0)), 0.8)); }
                    self.away(if fierce { REST * 0.35 } else { REST });
                }
            }
            _ => {
                // Off, and fast, and then back to its round.
                let out = off.normalize_or(ahead(a.yaw));
                let to = (a.pos + out * 12.0).with_y((a.pos.y - 2.0).clamp(-12.0, -2.0));
                let prev = pursue(a, m, to, Vec3::ZERO, k.fast * if t < 4.0 { 1.0 } else { 0.5 }, 1.2, c);
                hold(a, m, prev, gap, 3, i, c); face(a, m, k, c.dt);
                if t > 3.0 && dist > 34.0 || t > 25.0 { if let Some(g) = self.groups.get_mut(gi) { g.at = a.pos; g.good = a.pos; g.goal = a.pos + out * 30.0; g.next = self.time + 25.0; g.yaw = a.yaw; } self.hunt.stage = Stage::None; }
            }
        }
        if let (Some(a), true) = (self.animals.get_mut(i), self.hunt.stage != Stage::None) { if roll > 0.0 { a.roll += (roll - a.roll) * ease(c.dt, 0.12); } if let Some(g) = self.groups.get_mut(gi) { g.at = a.pos; } }
        match next {
            Some(Stage::Away) => { self.away(REST); ev.push(Event::News("The shark has gone".into(), Tone::Plain)); }
            Some(s) if s != self.hunt.stage => {
                self.hunt.stage = s; self.hunt.since = self.time;
                if s == Stage::Warn { self.hunt.round = self.hunt.round.saturating_add(1); }
                if s == Stage::Charge && let Some(a) = self.animals.get(i) {
                    let d = a.pos - c.mid; let flat = d.with_y(0.0).normalize_or(Vec3::X);
                    self.hunt.from = (flat + Vec3::Y * (d.y / d.length().max(1.0)).clamp(-0.35, 0.2)).normalize_or(Vec3::X); self.hunt.far = d.length().clamp(7.0, 16.0); self.hunt.early = None;
                    self.attack = Some(Attack { ring: 1.0, mark: mark(self.hunt.spear, self.hunt.knife), from: a.pos });
                }
            }
            _ => {}
        }
        blow
    }
}
