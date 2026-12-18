//! What each does: how it moves between blows, which blow it chooses, how that is drawn back, lands and is got over.
//! Every blow has a place (`target`, with `r` about it) fixed while it is wound up, so that it can be read and stepped out of.
use super::{Boss, BossId, Ctx, Fx, flat, spec};
use crate::{event::*, math::*};
use glam::{Vec3, vec3};

pub(crate) const ARMS: usize = 6;
/// What an arm of the Kraken and a knee of the Colossus take.
pub(crate) const ARM: f32 = 45.0;
pub(crate) const KNEE: f32 = 70.0;
/// How far out from its middle the Kraken's arms come up.
pub(crate) const RING: f32 = 12.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Act { #[default] Rest, Wind, Recover }
/// One of the Gaunt Mother's brood.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Minion { pub pos: Vec3, pub yaw: f32, pub hp: f32, pub wind: f32, pub rest: f32, pub flash: f32 }
/// The middle of a fight: nothing that need be saved.
#[derive(Clone, Debug, Default)]
pub(crate) struct St {
    pub act: Act, pub kind: u8, pub t: f32, pub wind: f32, pub hold: f32, pub target: Vec3, pub from: Vec3, pub r: f32, pub rest: f32, pub done: bool,
    pub flash: f32, pub recoil: f32, pub struck: u8, pub clock: f32, pub away: f32, pub stun: f32, pub lately: f32, pub anchor: Vec3, pub ang: f32, pub way: f32, pub n: u32, pub arm: usize,
    pub brood: Vec<Minion>, pub shriek: f32, pub settle: bool, pub rise: f32, pub pace: f32, pub moving: f32, pub pitch: f32, pub roll: f32, pub trail: Vec<Vec3>, pub dazed: bool, pub dormant: bool, pub said: bool,
}
struct Plan { kind: u8, wind: f32, hold: f32, at: Vec3, r: f32 }
/// Where a ring lies at a place: on the ground or the water there, or on the deck the player stands on if it takes that in.
fn level(c: &Ctx, p: Vec3, r: f32) -> Vec3 { let y = c.surface(p.x, p.z); p.with_y(if flat(p - c.at) < r + 2.0 && c.at.y > y && c.at.y < y + 6.0 { c.at.y } else { y }) }

impl Boss {
    pub(crate) fn part(&self, k: usize) -> f32 { self.parts.get(k).copied().unwrap_or(0.0) }
    pub(crate) fn arm_base(&self, k: usize) -> Vec3 { self.pos.with_y(-3.0) + ahead(k as f32 * TAU / ARMS as f32 + 0.3) * RING }
    /// How far through its wind-up, 0 to 1.
    pub(crate) fn drawn(&self) -> f32 { if self.st.act == Act::Wind { (self.st.t / self.st.wind.max(0.01)).clamp(0.0, 1.0) } else { 0.0 } }
    /// How far through getting over a blow, 0 to 1.
    pub(crate) fn spent(&self) -> f32 { if self.st.act == Act::Recover { (self.st.t / self.st.hold.max(0.01)).clamp(0.0, 1.0) } else { 0.0 } }
    /// The Captain's lanterns that are out.
    pub(crate) fn dark(&self) -> usize { self.parts.iter().take(3).filter(|l| **l > 0.0).count() }
    pub(crate) fn lantern(&self, k: usize) -> Vec3 { let a = self.st.clock * 0.25 + k as f32 * TAU / 3.0; self.pos + ahead(a) * 6.5 + Vec3::Y * (2.2 + 0.25 * (self.st.clock * 1.3 + k as f32).sin()) }

    /// A blow lands at `at`: whoever is within `r` of it, and no more than `tall` over or under, is struck. A hull takes it for whoever is at the helm.
    fn hit(&self, c: &Ctx, fx: &mut Fx, at: Vec3, r: f32, tall: f32, hull: f32) -> bool {
        let who = if c.helm { c.at } else { c.p };
        if flat(who - at) >= r || (who.y - at.y).abs() >= tall { return false; }
        if c.helm { fx.hull += hull; fx.shove += (who - at).with_y(0.0).normalize_or_zero() * 4.0; } else { fx.wound = Some(spec(self.id).title); }
        true
    }
    /// What a blow on a part does. Some gives a word to float instead of a number.
    pub(crate) fn wounded(&mut self, part: u8, dmg: f32, ev: &mut Events) -> Option<&'static str> {
        match (self.id, part as usize) {
            (BossId::Kraken, k) if k < ARMS => {
                let Some(a) = self.parts.get_mut(k) else { return Some("Limp") }; if *a <= 0.0 { return Some("Limp"); }
                let d = dmg.min(*a); *a -= d; self.health -= d;
                if *a <= 0.0 { let left = self.parts.iter().filter(|a| **a > 0.0).count(); ev.push(Event::Splash(self.arm_base(k).with_y(0.0), 1.6)); ev.push(Event::News(if left + 3 > ARMS { format!("An arm hangs limp. {} more and it must look at you", left + 3 - ARMS) } else { "An arm hangs limp".into() }, Tone::Good)); }
                None
            }
            (BossId::Captain, k @ 20..=22) => { if let Some(l) = self.parts.get_mut(k - 20) { *l = if self.phase >= 3 { 16.0 } else { 28.0 }; } ev.push(Event::Sound(Cue::Close, Some(self.pos), 0.8)); let out = self.dark(); ev.push(Event::News(match out { 3 => "All three are out: now he can be cut".into(), n => format!("A lantern is out. {} still burn, and turn the blow", 3 - n) }, Tone::Good)); Some("Out") }
            (BossId::Captain, _) => { let out = self.dark() as f32; if out == 0.0 { if !self.st.said { self.st.said = true; ev.push(Event::News("The blow goes through him like smoke. Put out his lanterns first".into(), Tone::Bad)); } return Some("Through him"); } self.health -= dmg * out / 3.0; None }
            (BossId::Colossus, k @ (30 | 31)) => {
                if let Some(a) = self.parts.get_mut(k - 30) { *a -= dmg; } self.health -= dmg;
                if self.parts.iter().all(|a| *a <= 0.0) && self.st.stun <= 0.0 { self.st.stun = 9.0; self.st.act = Act::Rest; self.st.rest = 1.0; ev.push(Event::Shake(1.0)); ev.push(Event::Sound(Cue::Crack, Some(self.pos), 1.0)); ev.push(Event::News("Both knees are broken: it is down. Strike the eye".into(), Tone::Good)); }
                None
            }
            (BossId::Mother, k) if k >= 100 => { let k = k - 100; if let Some(m) = self.st.brood.get_mut(k) { m.hp -= dmg; m.flash = 1.0; if m.hp <= 0.0 { ev.push(Event::Burst(m.pos + Vec3::Y, vec3(0.1, 0.1, 0.12), 12)); self.st.brood.remove(k); return Some("Down"); } } Some("Hit") }
            _ => { self.health -= dmg; None }
        }
    }
    /// Into a new phase.
    pub(crate) fn changed(&mut self) {
        self.st.rest = self.st.rest.max(1.2);
        match self.id { BossId::Captain if self.phase >= 3 => { for l in &mut self.parts { *l = 0.0; } } BossId::Mother => self.st.shriek = 0.0, _ => {} }
    }

    /// A step of the fight. True when it has gone back to sleep.
    pub(crate) fn step(&mut self, c: &Ctx, fx: &mut Fx, rng: &mut Rng, ev: &mut Events) -> bool {
        let s = spec(self.id); let dt = c.dt;
        let want = match self.id { BossId::Kraken => ARMS, BossId::Colossus => 2, BossId::Captain => 3, _ => 0 }; if self.parts.len() != want { self.parts.resize(want, 0.0); }
        if !(self.pos.is_finite() && self.yaw.is_finite() && self.health.is_finite()) { self.pos = self.home; self.yaw = 0.0; self.health = self.health.clamp(1.0, s.health); if !self.pos.is_finite() { self.pos = c.at; self.home = c.at; } }
        self.phase = self.phase.clamp(1, 3);
        let st = &mut self.st;
        st.clock += dt; st.flash = (st.flash - dt * 4.0).max(0.0); st.recoil = (st.recoil - dt * 3.0).max(0.0); st.lately = (st.lately - dt).max(0.0); st.moving = (st.moving - dt * 2.0).max(0.0); st.shriek -= dt;
        for m in &mut st.brood { m.flash = (m.flash - dt * 4.0).max(0.0); }
        if self.id == BossId::Captain { for l in &mut self.parts { *l = (*l - dt).max(0.0); } }
        let far = flat(c.at - self.pos);
        if far > s.leash { self.st.away += dt; } else { self.st.away = 0.0; }
        if self.st.away > 5.0 {
            // It has lost them: back to its own ground, and mending.
            self.st.act = Act::Rest; self.st.rest = 1.0; self.st.brood.clear(); self.st.stun = 0.0;
            self.health = (self.health + s.health * dt / 180.0).min(s.health);
            let whole = match self.id { BossId::Kraken => ARM, BossId::Colossus => KNEE, _ => 0.0 }; for a in &mut self.parts { *a = (*a + whole * dt / 180.0).min(whole); }
            if self.health >= s.health { self.phase = 1; self.st.rise = 0.0; }
            let back = self.home - self.pos; self.pos += back.clamp_length_max(6.0 * dt);
            return self.health >= s.health && self.st.away > 30.0;
        }
        if self.id == BossId::Mother && !self.forced && c.night < 0.05 { ev.push(Event::News("The Gaunt Mother has gone to ground with the light. She will be back after dark".into(), Tone::Plain)); return true; }
        if self.id == BossId::Roc { fx.storm = true; }
        if self.id == BossId::Mother { self.brood(c, fx, ev); }
        if self.st.stun > 0.0 { self.st.stun -= dt; if self.st.stun <= 0.0 { for a in &mut self.parts { *a = KNEE * 0.5; } ev.push(Event::News("It finds its feet again".into(), Tone::Bad)); ev.push(Event::Shake(0.5)); } return false; }
        match self.st.act {
            Act::Rest => {
                self.roam(c, dt); self.st.rest -= dt;
                if self.st.rest <= 0.0 { match self.choose(c, rng) {
                    Some(p) => { let st = &mut self.st; (st.act, st.kind, st.t, st.wind, st.hold, st.target, st.r, st.done) = (Act::Wind, p.kind, 0.0, p.wind.max(0.2), p.hold.max(0.1), p.at, p.r, false); st.from = self.pos; ev.push(Event::Sound(Cue::MythNear, Some(self.pos), 0.5)); }
                    None => self.st.rest = 0.3,
                } }
            }
            Act::Wind => { self.st.t += dt; self.winding(c, dt); if self.st.t >= self.st.wind { self.land(c, fx, rng, ev); self.st.act = Act::Recover; self.st.t = 0.0; } }
            Act::Recover => { self.st.t += dt; self.recovering(c, fx, ev); if self.st.t >= self.st.hold { self.st.act = Act::Rest; self.st.n += 1; self.st.rest = self.pause(rng); } }
        }
        false
    }
    /// How long it waits between blows.
    fn pause(&self, rng: &mut Rng) -> f32 {
        let k = (self.phase as usize - 1).min(2); let twice = self.phase >= 3 && self.st.n % 2 == 1;
        let base = match self.id { BossId::Kraken => [1.6, 1.1, 0.5][k], BossId::OldScar => if twice { 0.4 } else { [2.4, 1.7, 1.1][k] }, BossId::Captain => [1.1, 0.8, 0.5][k], BossId::Colossus => [2.2, 1.6, 1.1][k], BossId::Mother => [1.3, 1.0, 0.6][k], BossId::Roc => [3.0, 2.2, 1.4][k], BossId::Wyrm => if twice { 0.4 } else { [2.6, 2.0, 1.4][k] }, BossId::Spawn => [2.4, 1.8, 1.2][k] };
        base * rng.range(0.85, 1.2)
    }
    /// Between blows.
    fn roam(&mut self, c: &Ctx, dt: f32) {
        let to = c.at - self.pos; let far = flat(to); let dir = to.with_y(0.0).normalize_or_zero();
        let st = &mut self.st; st.anchor += (c.at - st.anchor) * ease(dt, 1.2); if st.way == 0.0 { st.way = 1.0; }
        match self.id {
            BossId::Kraken => { if far > 9.0 { let q = self.pos + dir * (2.6 * dt); if c.depth(q.x, q.z) > 4.0 { self.pos = q; } } self.pos.y = 0.0; self.yaw += wrap(yaw_of(to) - self.yaw) * ease(dt, 0.8); if self.phase >= 2 { st.rise = (st.rise + dt / 3.0).min(1.0); } }
            BossId::OldScar | BossId::Spawn => {
                let shark = self.id == BossId::OldScar; let fast = if shark { 7.5 } else { 6.0 } + self.phase as f32; let r = 20.0;
                let deep = if shark { -1.3 } else if c.under { (c.eye.y - 1.0).clamp(-35.0, -3.0) } else { -3.0 };
                st.ang += st.way * dt * fast / r;
                let mut want = st.anchor + ahead(st.ang) * r; let floor = c.land.height(want.x, want.z);
                if floor > -2.5 { st.way = -st.way; st.ang += st.way * 0.4; want = self.pos; } else { want.y = deep.max(floor + 2.0).min(-1.0); }
                let go = (want - self.pos).clamp_length_max(fast * 1.4 * dt);
                if go.length() > 1e-4 { self.yaw += wrap(yaw_of(go) - self.yaw) * ease(dt, 0.35); st.pitch += ((go.y / go.length()).clamp(-1.0, 1.0).asin() * 0.6 - st.pitch) * ease(dt, 0.4); }
                self.pos += go;
            }
            BossId::Captain => { let fast = if self.phase >= 3 { 3.3 } else { 2.4 }; if far > 2.2 { self.pos += dir * (fast * dt); st.pace += dt * fast * 2.6; st.moving = 1.0; } self.pos.y = c.surface(self.pos.x, self.pos.z); self.yaw += wrap(yaw_of(to) - self.yaw) * ease(dt, 0.2); }
            BossId::Colossus => {
                self.yaw += wrap(yaw_of(to) - self.yaw).clamp(-0.9 * dt, 0.9 * dt);
                if far > 5.0 { let q = self.pos + ahead(self.yaw) * (1.9 * dt); if c.land.height(q.x, q.z) > -2.0 { self.pos = q; st.pace += dt * 1.3; st.moving = 1.0; } }
                self.pos.y = c.land.height(self.pos.x, self.pos.z).max(-2.0);
            }
            BossId::Mother => {
                // A fire she will not come near; in her last phase a lamp no longer turns her.
                let fire = c.fires.iter().filter(|f| f.0.distance(self.pos) < 9.0).map(|f| f.0).next();
                // A lamp she shies from for a while, and then her hunger is the greater.
                let light = fire.or_else(|| if self.phase < 3 && st.clock % 11.0 < 5.0 { c.lights.iter().filter(|l| l.0.distance(self.pos) < l.1).map(|l| l.0).next() } else { None });
                st.dazed = light.is_some();
                if let Some(l) = light { let off = (self.pos - l).with_y(0.0).normalize_or(-dir); self.pos += off * (if fire.is_some() { 3.6 } else { 2.4 } * dt); st.pace += dt * 9.0; st.moving = 1.0; }
                else if far > 3.4 { let side = vec3(-dir.z, 0.0, dir.x) * (st.clock * 0.9).sin() * 0.6; self.pos += (dir + side).normalize_or_zero() * (if far > 12.0 { 7.5 } else { 4.8 } * dt); st.pace += dt * 9.0; st.moving = 1.0; }
                self.pos.y = c.surface(self.pos.x, self.pos.z); self.yaw += wrap(yaw_of(to) - self.yaw) * ease(dt, 0.15);
            }
            BossId::Roc => {
                let (r, high) = if self.phase >= 3 { (30.0, 18.0) } else { (45.0, 30.0) }; let fast = 22.0;
                st.ang += st.way * dt * fast / r;
                let mut want = st.anchor + ahead(st.ang) * r; want.y = c.surface(want.x, want.z).max(st.anchor.y) + high;
                let go = (want - self.pos).clamp_length_max(fast * 1.3 * dt);
                if go.length() > 1e-4 { self.yaw += wrap(yaw_of(go) - self.yaw) * ease(dt, 0.4); st.pitch += ((go.y / go.length()).clamp(-1.0, 1.0).asin() * 0.7 - st.pitch) * ease(dt, 0.5); }
                st.roll += (0.4 * st.way - st.roll) * ease(dt, 0.8);
                self.pos += go;
            }
            BossId::Wyrm => { let go = (c.at - self.pos).with_y(0.0).clamp_length_max(8.0 * dt); self.pos += go; self.pos.y = c.surface(self.pos.x, self.pos.z) - 5.0; if go.length() > 1e-4 { self.yaw = yaw_of(go); } }
        }
        if self.id == BossId::Spawn { let st = &mut self.st; if st.trail.first().is_none_or(|p| p.distance(self.pos) > 0.5) { st.trail.insert(0, self.pos); st.trail.truncate(90); } }
    }
    /// The next blow, if there is one to be had from here.
    fn choose(&mut self, c: &Ctx, rng: &mut Rng) -> Option<Plan> {
        let to = c.at - self.pos; let far = flat(to); let dir = to.with_y(0.0).normalize_or(Vec3::X);
        let k = (self.phase as usize - 1).min(2); let ph = self.phase;
        // Where a mark lies: on the ground or the water under them, or about them if they fly.
        let mark = c.at.with_y(c.at.y.max(c.surface(c.at.x, c.at.z)));
        match self.id {
            BossId::Kraken => {
                let a = (0..ARMS).filter(|a| self.part(*a) > 0.0).min_by(|a, b| flat(self.arm_base(*a) - c.at).total_cmp(&flat(self.arm_base(*b) - c.at)))?;
                let base = self.arm_base(a); let d = (c.at - base).with_y(0.0); if d.length() > 17.0 || c.airborne { return None; }
                let t = base + d.normalize_or(Vec3::X) * d.length().clamp(7.0, 13.0); self.st.arm = a; let sweep = ph >= 2 && rng.chance(0.35);
                let r = if sweep { 6.0 } else { 3.2 }; Some(Plan { kind: sweep as u8, wind: if sweep { 2.2 } else { [1.7, 1.5, 1.15][k] }, hold: 2.4, at: level(c, t, r), r })
            }
            BossId::OldScar => {
                if c.land.height(c.at.x, c.at.z) > 0.4 || c.airborne { return None; }
                if ph >= 2 && rng.chance(0.4) { Some(Plan { kind: 1, wind: 1.6, hold: 1.6, at: mark, r: 3.5 }) } else { Some(Plan { kind: 0, wind: [1.5, 1.3, 1.0][k], hold: 1.5, at: mark, r: 2.8 }) }
            }
            BossId::Captain => {
                if far <= 3.6 { Some(Plan { kind: 0, wind: [0.8, 0.7, 0.55][k], hold: 0.9, at: level(c, self.pos + dir * 1.7, 2.6), r: 2.6 }) }
                else if ph >= 2 && far > 7.0 && rng.chance(0.5) { Some(Plan { kind: 2, wind: 1.4, hold: 0.8, at: mark, r: 1.7 }) }
                else if ph >= 2 && far < 13.0 && rng.chance(0.5) { Some(Plan { kind: 1, wind: 1.0, hold: 1.0, at: mark, r: 2.4 }) } else { None }
            }
            BossId::Colossus => {
                if far <= 9.0 && !(ph >= 2 && rng.chance(0.45)) { let t = self.pos + dir * 3.0; Some(Plan { kind: 0, wind: [1.6, 1.4, 1.1][k], hold: 1.4, at: level(c, t, 6.5), r: 6.5 }) }
                else if far <= 14.0 && ph >= 2 { let t = self.pos + dir * far.clamp(4.0, 11.0); Some(Plan { kind: 1, wind: [2.0, 2.0, 1.6][k], hold: 2.6, at: level(c, t, 5.0), r: 5.0 }) }
                else if far > 12.0 && far < 80.0 { let t = c.at + c.vel.with_y(0.0).clamp_length_max(12.0) * 0.8; Some(Plan { kind: 2, wind: 2.2, hold: 1.0, at: if c.airborne { t } else { level(c, t, 4.0) }, r: 4.0 }) } else { None }
            }
            BossId::Mother => {
                let most = if ph >= 2 { 4 } else { 2 };
                if self.st.shriek <= 0.0 && self.st.brood.len() < most { self.st.shriek = [16.0, 12.0, 9.0][k]; return Some(Plan { kind: 1, wind: 1.2, hold: 0.6, at: self.pos, r: 0.0 }); }
                if self.st.dazed { return None; }
                if far <= 4.6 { let t = self.pos + dir * 2.3; Some(Plan { kind: 0, wind: [0.7, 0.6, 0.5][k], hold: 0.8, at: level(c, t, 3.0), r: 3.0 }) }
                else if ph >= 2 && far < 18.0 { Some(Plan { kind: 2, wind: 1.1, hold: 0.9, at: mark, r: 3.2 }) } else { None }
            }
            BossId::Roc => if ph >= 2 && rng.chance(0.5) { Some(Plan { kind: 1, wind: 1.5, hold: 0.5, at: mark, r: 3.5 }) } else { Some(Plan { kind: 0, wind: [2.2, 2.0, 1.6][k], hold: 2.2, at: mark, r: 4.0 }) },
            BossId::Wyrm => {
                if c.airborne { return None; }
                if ph >= 2 && rng.chance(0.4) { let a = rng.range(0.0, TAU); let q = c.at + ahead(a) * 11.0; self.pos = q.with_y(c.surface(q.x, q.z)); self.yaw = yaw_of(c.at - q); Some(Plan { kind: 1, wind: 1.7, hold: 2.2, at: mark, r: 4.5 }) }
                else { self.yaw = if c.vel.with_y(0.0).length() > 1.0 { yaw_of(c.vel) } else { rng.range(0.0, TAU) }; Some(Plan { kind: 0, wind: [1.6, 1.4, 1.1][k], hold: 3.4, at: mark, r: 4.0 }) }
            }
            BossId::Spawn => {
                if c.airborne { return None; }
                if ph >= 2 && far < 9.0 && (c.at.y - self.pos.y).abs() < 6.0 && rng.chance(0.6) { Some(Plan { kind: 1, wind: 1.0, hold: 0.8, at: self.pos, r: 6.0 }) }
                else { Some(Plan { kind: 0, wind: [1.8, 1.5, 1.2][k], hold: 1.6, at: c.at.with_y(c.at.y.min(-1.5).max(c.land.height(c.at.x, c.at.z) + 1.5)), r: 3.2 }) }
            }
        }
    }
    /// While a blow is drawn back.
    fn winding(&mut self, c: &Ctx, dt: f32) {
        let u = self.drawn(); let st = &mut self.st; let face = |from: Vec3, to: Vec3, yaw: f32, quick: f32| yaw + wrap(yaw_of(to - from) - yaw) * ease(dt, quick);
        let mark = c.at.with_y(c.at.y.max(c.surface(c.at.x, c.at.z)));
        match (self.id, st.kind) {
            (BossId::OldScar, 0) | (BossId::Spawn, 0) => {
                // It backs off down the line it will come in by.
                let away = (st.from - st.target).with_y(0.0).normalize_or(Vec3::X); let deep = if self.id == BossId::OldScar { -1.0 } else { st.target.y };
                let start = (st.target + away * 20.0).with_y(deep);
                self.pos = st.from.lerp(start, smoothstep(0.0, 0.85, u)); self.yaw = face(self.pos, if u < 0.6 { start } else { st.target }, self.yaw, 0.25); st.pitch *= 1.0 - ease(dt, 0.3);
            }
            (BossId::OldScar, 1) => { if u < 0.5 { st.target = mark; } self.pos = st.from.lerp(st.target.with_y(-7.0), smoothstep(0.0, 0.9, u)); self.yaw = face(self.pos, st.target, self.yaw, 0.3); st.pitch += (-0.5 - st.pitch) * ease(dt, 0.4); }
            (BossId::Captain, 2) => { if u < 0.7 { st.target = mark; } self.yaw = face(self.pos, st.target, self.yaw, 0.1); }
            (BossId::Captain, _) | (BossId::Mother, _) => self.yaw = face(self.pos, st.target, self.yaw, 0.15),
            (BossId::Roc, 0) => {
                if u < 0.6 { st.target = mark; }
                let end = st.target + Vec3::Y * 1.8; let k = smoothstep(0.3, 1.0, u);
                self.pos = st.from.lerp(end, k) + Vec3::Y * (7.0 * (PI * (u / 0.3).min(1.0)).sin() * (1.0 - u));
                self.yaw = face(self.pos, end, self.yaw, 0.3); st.pitch += (-0.9 * k - st.pitch) * ease(dt, 0.3); st.roll *= 1.0 - ease(dt, 0.4);
            }
            (BossId::Roc, _) => { let (t, r, kind) = (st.t, st.rest, st.kind); self.roam(c, dt); (self.st.t, self.st.rest, self.st.kind) = (t, r, kind); }
            (BossId::Wyrm, 0) => { let under = st.target - Vec3::Y * 5.0; self.pos += (under - self.pos).clamp_length_max(30.0 * dt); }
            (BossId::Wyrm, 1) => self.yaw = face(self.pos, st.target, self.yaw, 0.4),
            _ => {}
        }
        if self.id == BossId::Spawn { let st = &mut self.st; if st.trail.first().is_none_or(|p| p.distance(self.pos) > 0.5) { st.trail.insert(0, self.pos); st.trail.truncate(90); } }
    }
    /// The blow lands.
    fn land(&mut self, c: &Ctx, fx: &mut Fx, rng: &mut Rng, ev: &mut Events) {
        let (t, r, kind) = (self.st.target, self.st.r, self.st.kind); let wet = c.land.height(t.x, t.z) < c.water.height(t.x, t.z);
        let thump = |ev: &mut Events, shake: f32| { ev.push(Event::Shake(shake)); if wet { ev.push(Event::Splash(t, 1.8)); ev.push(Event::Sound(Cue::Splash, Some(t), 1.0)); } else { ev.push(Event::Burst(t, vec3(0.6, 0.55, 0.45), 20)); ev.push(Event::Sound(Cue::Crack, Some(t), 1.0)); } };
        match (self.id, kind) {
            (BossId::Kraken, _) => { self.hit(c, fx, t, r, 4.0, 0.08); thump(ev, 0.6); ev.push(Event::Sound(Cue::Hull, Some(t), 0.8)); }
            (BossId::OldScar, 1) => { self.hit(c, fx, t, r, 6.0, 0.12); thump(ev, 0.7); ev.push(Event::Sound(Cue::Breach, Some(t), 1.0)); }
            (BossId::OldScar, _) | (BossId::Spawn, 0) => { if self.id == BossId::Spawn && self.phase >= 3 { fx.unlight = true; } ev.push(Event::Sound(Cue::Bite, Some(self.pos), 0.7)); }
            (BossId::Spawn, _) => { let tail = self.pos - ahead(self.yaw) * 9.0; let who = if c.helm { c.at } else { c.p }; if who.distance(tail) < r + 3.0 || who.distance(self.pos) < r { if c.helm { fx.hull += 0.1; } else { fx.wound = Some(spec(self.id).title); } } ev.push(Event::Sound(Cue::Bump, Some(tail), 1.0)); ev.push(Event::Shake(0.5)); }
            (BossId::Captain, 0) => { self.hit(c, fx, t, r, 2.5, 0.03); ev.push(Event::Sound(Cue::Cut, Some(t), 1.0)); }
            (BossId::Captain, 1) => { self.pos = t - (t - self.pos).with_y(0.0).normalize_or_zero() * 1.2; self.hit(c, fx, t, r, 2.5, 0.04); ev.push(Event::Sound(Cue::Cut, Some(t), 1.0)); ev.push(Event::Burst(t + Vec3::Y, vec3(0.3, 0.9, 0.6), 10)); }
            (BossId::Captain, _) => { self.hit(c, fx, t, r, 3.0, 0.05); ev.push(Event::Sound(Cue::Crack, Some(self.pos), 1.0)); ev.push(Event::Burst(t + Vec3::Y, vec3(0.3, 0.9, 0.6), 14)); ev.push(Event::Shake(0.3)); }
            (BossId::Colossus, 0) => { if c.grounded || c.helm { self.hit(c, fx, t, r, 3.5, 0.12); } thump(ev, 1.0); ev.push(Event::Sound(Cue::Thunder, Some(t), 0.7)); }
            (BossId::Colossus, _) => { self.hit(c, fx, t, r, 5.0, 0.15); thump(ev, if kind == 1 { 1.0 } else { 0.6 }); }
            (BossId::Mother, 1) => {
                let n = if self.phase >= 2 { 3 } else { 2 }; ev.push(Event::Sound(Cue::GauntCall, Some(self.pos), 1.0)); ev.push(Event::News("She calls, and the dark answers".into(), Tone::Bad));
                for _ in 0..n { if self.st.brood.len() >= 5 { break; } let a = rng.range(0.0, TAU); let q = self.pos + ahead(a) * rng.range(5.0, 9.0); self.st.brood.push(Minion { pos: q.with_y(c.surface(q.x, q.z)), yaw: a + PI, hp: 6.0, wind: 0.0, rest: rng.range(0.3, 1.2), flash: 0.0 }); }
            }
            (BossId::Mother, k) => { if k == 2 { let q = t - (t - self.pos).with_y(0.0).normalize_or_zero() * 1.6; self.pos = q.with_y(c.surface(q.x, q.z)); thump(ev, 0.5); } self.hit(c, fx, t, r, 3.0, 0.04); ev.push(Event::Sound(Cue::Cut, Some(t), 0.9)); }
            (BossId::Roc, 0) => { self.hit(c, fx, t, r, 4.5, 0.12); thump(ev, 0.6); ev.push(Event::Sound(Cue::GullCry, Some(t), 1.0)); }
            (BossId::Roc, _) => {
                fx.flash = true; ev.push(Event::Sound(Cue::Thunder, None, 1.0)); ev.push(Event::Shake(0.6));
                for q in self.bolts() { self.hit(c, fx, q, r, 40.0, 0.1); ev.push(Event::Burst(q + Vec3::Y, vec3(0.8, 0.9, 1.0), 18)); if wet { ev.push(Event::Splash(q, 1.2)); } }
            }
            (BossId::Wyrm, 0) => { self.pos = t; self.hit(c, fx, t, r, 6.0, 0.12); thump(ev, 0.9); ev.push(Event::Burst(t + Vec3::Y, vec3(0.8, 0.92, 1.0), 24)); ev.push(Event::Sound(Cue::Breach, Some(t), 1.0)); }
            (BossId::Wyrm, _) => { if self.hit(c, fx, t, r, 4.0, 0.0) { fx.cold += 0.35; } for n in 0..3 { ev.push(Event::Burst(t + Vec3::Y * (0.5 + n as f32), vec3(0.85, 0.95, 1.0), 16)); } ev.push(Event::Sound(Cue::Gasp, Some(t), 1.0)); }
        }
    }
    /// Where the Roc's lightning falls: one stroke, and in its last phase one either side.
    pub(crate) fn bolts(&self) -> Vec<Vec3> {
        let t = self.st.target; if self.phase < 3 { return vec![t]; }
        let d = (t - self.st.from).with_y(0.0).normalize_or(Vec3::X); let side = vec3(-d.z, 0.0, d.x) * 8.0; vec![t, t + side, t - side]
    }
    /// After a blow, while it is open.
    fn recovering(&mut self, c: &Ctx, fx: &mut Fx, ev: &mut Events) {
        let v = self.spent(); let st = &mut self.st;
        match (self.id, st.kind) {
            (BossId::OldScar, 0) | (BossId::Spawn, 0) => {
                // Through where they stood, and on.
                let shark = self.id == BossId::OldScar; let away = (st.from - st.target).with_y(0.0).normalize_or(Vec3::X); let deep = if shark { -0.7 } else { st.target.y };
                let start = (st.target + away * 20.0).with_y(deep); self.pos = start - away * (36.0 * v); self.yaw = yaw_of(-away); st.pitch = 0.0;
                if !st.done && v >= 0.47 {
                    st.done = true; let head = self.pos - away * 3.0; let who = if c.helm { c.at } else { c.p };
                    // The shark takes what stands at the water's edge; the Deepling only what is in the water with it.
                    let near = if shark { flat(who - head) < 2.8 && (who.y - head.y).abs() < 3.5 } else { (who + Vec3::Y * 0.8).distance(head) < 3.6 && (c.helm || who.y < 0.4) };
                    if near { if c.helm { fx.hull += if shark { 0.1 } else { 0.12 }; fx.shove -= away * 4.0; } else { fx.wound = Some(spec(self.id).title); } }
                    if shark { ev.push(Event::Splash(head.with_y(0.0), 1.4)); }
                }
            }
            (BossId::OldScar, 1) => { self.pos = st.target.with_y(-7.0 + 5.7 * v + 7.5 * (PI * v).sin()); st.pitch = 1.2 * (PI * v).cos(); if !st.done && v > 0.8 { st.done = true; ev.push(Event::Splash(st.target, 2.0)); } }
            (BossId::Roc, 0) => { let d = (st.target - st.from).with_y(0.0).normalize_or(Vec3::X); self.pos = st.target + Vec3::Y * (2.2 + 6.0 * smoothstep(0.6, 1.0, v)) + d * (34.0 * v); self.yaw = yaw_of(d); st.pitch = 0.5 * smoothstep(0.6, 1.0, v); st.anchor = c.at; st.ang = yaw_of(self.pos - c.at); }
            (BossId::Wyrm, 0) => { if !st.done && v > 0.66 { st.done = true; let q = st.target + ahead(self.yaw) * 24.0; ev.push(Event::Splash(q.with_y(c.surface(q.x, q.z)), 1.6)); ev.push(Event::Sound(Cue::Dive, Some(q), 0.9)); } if v >= 0.99 { let q = st.target + ahead(self.yaw) * 24.0; self.pos = q.with_y(c.surface(q.x, q.z) - 5.0); } }
            _ => {}
        }
        if self.id == BossId::Spawn { let st = &mut self.st; if st.trail.first().is_none_or(|p| p.distance(self.pos) > 0.5) { st.trail.insert(0, self.pos); st.trail.truncate(90); } }
    }
    /// The brood: each runs in, rears, and bites if they are still there. None of them will come into a light.
    fn brood(&mut self, c: &Ctx, fx: &mut Fx, ev: &mut Events) {
        let dt = c.dt; let title = spec(self.id).title;
        for m in &mut self.st.brood {
            let to = (c.p - m.pos).with_y(0.0); let far = to.length(); let dir = to.normalize_or_zero();
            m.yaw += wrap(yaw_of(to) - m.yaw) * ease(dt, 0.12); m.rest -= dt;
            let lit = c.lights.iter().find(|l| l.0.distance(m.pos + dir * 1.2) < l.1 * 0.8).map(|l| l.0);
            if m.wind > 0.0 { m.wind -= dt; if m.wind <= 0.0 { m.rest = 1.6; if far < 2.2 && (c.p.y - m.pos.y).abs() < 2.0 && !c.helm { fx.wound = Some(title); ev.push(Event::Sound(Cue::Bite, Some(m.pos), 0.9)); } } }
            else if let Some(l) = lit { let off = (m.pos - l).with_y(0.0).normalize_or(-dir); m.pos += (off + vec3(-off.z, 0.0, off.x) * 0.8).normalize_or_zero() * (2.5 * dt); }
            else if far > 1.5 { m.pos += dir * (5.2 * dt); }
            else if m.rest <= 0.0 { m.wind = 0.6; }
            m.pos.y = c.surface(m.pos.x, m.pos.z);
        }
    }
}
