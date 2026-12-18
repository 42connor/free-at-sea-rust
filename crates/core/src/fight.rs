//! Striking and shooting. Every held tool is a weapon with its own reach, power, time and sound; the bow and the crossbow
//! loose shots that are things in the world: they fly, fall, stick, splash, and lie where they land to be picked up again.
//!
//! Power, for everyone: bare hand 1, knife 2, shovel 3, spear 4, arrow 4, bolt 7. A reef shark has about 8.
use crate::{body::Mode, event::*, game::{Game, Target}, ids::*, input::{Act, Input}, items::Item, view::Prompt};
use glam::{Vec3, vec3};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// The most shots there are at once, flying or lying.
pub const MOST: usize = 32;
pub const G: f32 = 9.81;
/// An arrow's speed off a full draw, and a bolt's, m/s.
pub const ARROW: f32 = 46.0;
pub const BOLT: f32 = 62.0;
/// Seconds to draw the bow right back, and to wind the crossbow.
const DRAW: f32 = 0.9;
const LOAD: f32 = 1.5;
/// What a handful makes: arrows of driftwood and stone, bolts of scrap.
pub const ARROWS: (&[(Item, u16)], u16) = (&[(Item::Wood, 1), (Item::Stone, 1)], 4);
pub const ARROWS_SHELL: &[(Item, u16)] = &[(Item::Wood, 1), (Item::Shell, 1)];
pub const BOLTS: (&[(Item, u16)], u16) = (&[(Item::Scrap, 1)], 3);

/// A tool as a weapon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow { /// Metres from the eye.
    pub reach: f32, pub power: f32, /// Seconds from one swing to the next.
    pub time: f32, /// How hard a hit is felt, 0 to 1.
    pub shake: f32, pub cue: Cue }
/// What a tool does when swung; None for what is not swung at all.
pub fn blow(t: Tool) -> Option<Blow> {
    let b = |reach, power, time, shake, cue| Some(Blow { reach, power, time, shake, cue });
    match t.id() {
        "hand" => b(1.6, 1.0, 0.45, 0.08, Cue::Bump),
        "knife" => b(1.7, 2.0, 0.35, 0.1, Cue::Cut),
        "shovel" => b(2.3, 3.0, 0.9, 0.3, Cue::Bump),
        "spear" => b(3.2, 4.0, 0.7, 0.2, Cue::Spear),
        "pick" => b(2.2, 3.0, 0.85, 0.25, Cue::Chip),
        "axe" => b(2.1, 3.5, 0.8, 0.28, Cue::Chip),
        "torch" => b(1.9, 1.0, 0.5, 0.1, Cue::Strike),
        "drill" => b(1.8, 2.0, 0.3, 0.06, Cue::Chip),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Kind { Arrow, Bolt }
impl Kind {
    pub fn item(self) -> Item { match self { Kind::Arrow => Item::Arrow, Kind::Bolt => Item::Bolt } }
    pub fn power(self) -> f32 { match self { Kind::Arrow => 4.0, Kind::Bolt => 7.0 } }
    pub fn full(self) -> f32 { match self { Kind::Arrow => ARROW, Kind::Bolt => BOLT } }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Lies { /// In the air or the water, still moving.
    Flying, /// Stuck in something, or lying on it.
    Stuck, /// Afloat: rides the water.
    Afloat }
/// An arrow or a bolt, in flight or where it came to rest.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Shot { pub kind: Kind, pub pos: Vec3, pub vel: Vec3, /// The way it points.
    pub dir: Vec3, pub lies: Lies, pub age: f32, /// Burning: it lights what it sticks in.
    pub lit: bool, /// It has hit something alive, and only falls now.
    pub spent: bool }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Fight {
    pub shots: Vec<Shot>,
    /// How far the bow is drawn, 0 to 1; how far the crossbow is wound.
    #[serde(skip)] pub draw: f32,
    #[serde(skip)] pub loaded: f32,
    #[serde(skip)] wait: f32,
    #[serde(skip)] held: bool,
    #[serde(skip)] said: bool,
}
impl Fight {
    /// Puts a shot in the world. When there is no room the oldest that lies goes, then the oldest of all.
    pub fn loose(&mut self, kind: Kind, from: Vec3, vel: Vec3, lit: bool) {
        if !from.is_finite() || !vel.is_finite() { return; }
        if self.shots.len() >= MOST { let n = self.shots.iter().position(|s| s.lies != Lies::Flying).unwrap_or(0); self.shots.remove(n); }
        self.shots.push(Shot { kind, pos: from, vel, dir: vel.normalize_or(Vec3::X), lies: Lies::Flying, age: 0.0, lit, spent: false });
    }
}
impl Shot {
    /// The air's part of a step, or the water's: gravity and a little drag; in water much drag, and wood all but floats.
    pub fn fall(&mut self, dt: f32, wet: bool) {
        self.vel.y -= G * dt * if wet { 0.2 } else { 1.0 };
        self.vel *= (-dt * if wet { 3.2 } else { 0.03 }).exp();
        if self.vel.length_squared() > 1.0 { self.dir = self.vel.normalize_or(self.dir); }
    }
}

/// A blow at whatever lives along a line: animals, sharks and Gaunts (`Life::hurt`), and a boss if one is up.
pub fn hurt(g: &mut Game, from: Vec3, dir: Vec3, reach: f32, power: f32, ev: &mut Events) -> bool {
    let boss = g.bosses.hurt(from, dir, reach, power, ev);
    g.life.hurt(from, dir, reach, power, ev) || boss
}
/// Whether an animal at least `least` metres long is in reach along `dir`.
fn alive_ahead(g: &Game, from: Vec3, dir: Vec3, reach: f32, least: f32) -> bool {
    g.life.animals.iter().any(|a| {
        let long = crate::life::length(a.species) * a.scale;
        if long < least { return false; }
        let to = a.pos - from; let along = to.dot(dir);
        let half = (long * 0.35).clamp(0.25, 2.5);
        along > -half && along < reach + half && (to - dir * along.clamp(0.0, reach)).length() < half + 0.25
    })
}
fn feel(at: Vec3, power: f32, shake: f32, cue: Cue, ev: &mut Events) {
    // The blood and the thud are the animal's own to give; this is what the hand feels, and the number.
    ev.push(Event::Shake(shake));
    ev.push(Event::Float(at + Vec3::Y * 0.3, format!("{:.0}", power.max(1.0)), Tone::Plain));
    ev.push(Event::Sound(cue, Some(at), 0.9));
}
/// Whether fire is near enough to dip an arrow in.
fn fire_at_hand(g: &Game) -> bool { let p = g.body.pos; g.fires.iter().any(|f| f.0.distance(p) < 3.0) || g.blaze.nearest(p + Vec3::Y, 3.0).is_some() }

/// The main button with a tool in hand, before the hand's other work. True if it was a weapon's business this step.
pub fn hand(g: &mut Game, dt: f32, input: &Input, ev: &mut Events) -> bool {
    g.fight.wait = (g.fight.wait - dt).max(0.0);
    let tool = g.body.tool;
    let held = std::mem::replace(&mut g.fight.held, input.main);
    let gathering = matches!(g.target, Some(Target::Find(_)));
    let reaping = matches!(g.target, Some(Target::Growth(_)));
    match tool.id() {
        "bow" => return bow(g, dt, input.main, held, gathering, ev),
        "crossbow" => return crossbow(g, dt, input.main, held, gathering, ev),
        _ => { g.fight.draw = 0.0; g.fight.loaded = 0.0; }
    }
    if !input.main || g.life.attack.is_some() { return false; }
    let Some(b) = blow(tool) else { return false };
    let (eye, dir) = (g.body.eye(), g.body.look());
    let torch = tool == Tool::Torch && g.body.lit;
    let foe = alive_ahead(g, eye, dir, b.reach, 1.0);
    let flames = !torch && g.blaze.nearest(eye + dir * 1.4, 1.6).is_some();
    // What the hand would otherwise work at comes first, unless something big and alive is in the way.
    let digging = matches!(g.target, Some(Target::Ground(..))) && matches!(tool.id(), "shovel" | "pick" | "drill" | "dredgehose");
    let fishing = matches!(tool, Tool::Net | Tool::Spear) && g.body.wet;
    if !foe && !flames && !torch && (gathering || reaping || digging || fishing) { return false; }
    if !foe && !flames && torch && (gathering || fishing) { return false; }
    // Nobody is struck for standing in front of a hand.
    if !foe && !flames && matches!(g.target, Some(Target::Person(_))) { return false; }
    if g.fight.wait > 0.0 { return true; }
    g.fight.wait = b.time;
    g.body.swing = 1.0;
    let power = b.power + if torch { 1.0 } else { 0.0 };
    if hurt(g, eye, dir, b.reach, power, ev) { feel(eye + dir * (b.reach * 0.7), power, b.shake, b.cue, ev); }
    if torch { let at = match &g.target { Some(Target::Ground(p, _)) => *p, Some(Target::Growth(q)) => q.pos + Vec3::Y * 0.5, _ => eye + dir * 1.5 }; crate::fire::ignite(g, at, 1.3, ev); }
    // With a bucket made, it is water over them and they are out; without, they are beaten down blow by blow.
    if flames { if g.make.has("bucket") { crate::fire::douse(g, eye + dir * 1.4, 2.2, ev); } else { crate::fire::beat(g, eye + dir * 1.4, 1.6, ev); } }
    true
}
fn bow(g: &mut Game, dt: f32, main: bool, held: bool, gathering: bool, ev: &mut Events) -> bool {
    let has = g.creative() || g.body.bag.get(Item::Arrow) > 0;
    if main && g.fight.draw == 0.0 && gathering { return false; }
    if main {
        if !has { if !held { ev.push(Event::Sound(Cue::Deny, None, 0.5)); ev.push(Event::News("No arrows: make some with the bow in hand".into(), Tone::Bad)); } return true; }
        if g.fight.wait <= 0.0 { if g.fight.draw == 0.0 { ev.push(Event::Sound(Cue::Click, None, 0.3)); } g.fight.draw = (g.fight.draw + dt / DRAW).min(1.0); g.body.swing = g.body.swing.max(0.25 + 0.5 * g.fight.draw); }
        return true;
    }
    let draw = std::mem::take(&mut g.fight.draw);
    if draw > 0.12 && has { shoot(g, Kind::Arrow, 14.0 + (ARROW - 14.0) * draw, ev); g.fight.wait = 0.3; return true; }
    false
}
fn crossbow(g: &mut Game, dt: f32, main: bool, held: bool, gathering: bool, ev: &mut Events) -> bool {
    let has = g.creative() || g.body.bag.get(Item::Bolt) > 0;
    if has && g.fight.loaded < 1.0 { g.fight.loaded = (g.fight.loaded + dt / LOAD).min(1.0); if g.fight.loaded >= 1.0 { ev.push(Event::Sound(Cue::Click, None, 0.6)); } }
    if !has { g.fight.loaded = 0.0; }
    if !main || gathering { return false; }
    if held { return true; }
    if !has { ev.push(Event::Sound(Cue::Deny, None, 0.5)); ev.push(Event::News("No bolts: make some with the crossbow in hand".into(), Tone::Bad)); return true; }
    if g.fight.loaded >= 1.0 { g.fight.loaded = 0.0; shoot(g, Kind::Bolt, BOLT, ev); }
    true
}
fn shoot(g: &mut Game, kind: Kind, speed: f32, ev: &mut Events) {
    if !g.creative() { g.body.bag.take(kind.item(), 1); }
    let (eye, dir) = (g.body.eye(), g.body.look());
    let lit = kind == Kind::Arrow && fire_at_hand(g) && !g.body.wet;
    if lit && !g.fight.said { g.fight.said = true; ev.push(Event::News("The arrow goes out alight: it will set fire to what it sticks in".into(), Tone::Plain)); }
    g.fight.loose(kind, eye + dir * 0.5 - Vec3::Y * 0.08, dir * speed + g.body.vel * 0.5, lit);
    g.body.swing = 1.0;
    ev.push(Event::Sound(Cue::Spear, None, 0.8));
    ev.push(Event::Shake(if kind == Kind::Bolt { 0.12 } else { 0.05 }));
}

/// Moves every shot on, and takes up those the player walks over.
pub fn fly(g: &mut Game, dt: f32, ev: &mut Events) {
    if g.fight.shots.is_empty() || !(dt > 0.0) { return; }
    let water = g.water();
    let me = g.body.pos + Vec3::Y * 0.8;
    let afoot = !matches!(g.body.mode, Mode::Helm(_) | Mode::Asleep);
    let mut n = 0;
    while n < g.fight.shots.len() {
        let mut s = g.fight.shots[n];
        s.age += dt;
        let top = water.height(s.pos.x, s.pos.z);
        if s.lies != Lies::Flying {
            if s.lies == Lies::Afloat { s.pos.y = top; }
            let far = s.pos.distance(me);
            // Taken up again where it lies; what is left far behind is lost.
            if afoot && far < 1.7 && s.age > 0.6 && (g.creative() || g.body.take(s.kind.item(), 1) == 1) {
                if !g.creative() { ev.push(Event::Took(s.kind.item(), 1, s.pos)); }
                ev.push(Event::Sound(Cue::Take, None, 0.5));
                g.fight.shots.remove(n); continue;
            }
            if far > 260.0 || !s.pos.is_finite() { g.fight.shots.remove(n); continue; }
            g.fight.shots[n] = s; n += 1; continue;
        }
        let wet = s.pos.y < top && !g.works.dry(s.pos);
        s.fall(dt, wet);
        let step = s.vel * dt; let len = step.length();
        if !s.pos.is_finite() || !len.is_finite() || s.age > 30.0 { g.fight.shots.remove(n); continue; }
        let way = if len > 1e-5 { step / len } else { s.dir };
        // ── Into the water ──
        if !wet && s.pos.y + step.y < water.height(s.pos.x + step.x, s.pos.z + step.z) && !g.works.dry(s.pos + step) {
            ev.push(Event::Splash((s.pos + step).with_y(top), 0.12)); ev.push(Event::Sound(Cue::Splash, Some(s.pos), 0.3)); s.lit = false;
        }
        // Spent in the water, it comes up and floats.
        if wet && s.vel.length() < 1.2 { s.lies = Lies::Afloat; s.pos.y = top; s.vel = Vec3::ZERO; s.dir = s.dir.with_y(0.0).normalize_or(Vec3::X); s.age = 0.0; g.fight.shots[n] = s; n += 1; continue; }
        // ── Something alive ──
        if !s.spent {
            let power = s.kind.power() * (s.vel.length() / s.kind.full()).clamp(0.25, 1.0);
            if hurt(g, s.pos, way, len + 0.3, power, ev) {
                feel(s.pos + step, power, 0.1, Cue::Bite, ev);
                s.spent = true; s.lit = false; s.vel = way * 1.5; g.fight.shots[n] = s; n += 1; continue;
            }
        }
        // ── Ground, and what is built; then decks, boats and boards, which are only floors ──
        let solid = g.solid();
        let hit = solid.raycast(s.pos, way, len + 0.05).map(|t| s.pos + way * (t - 0.12).max(0.0))
            .or_else(|| if step.y < 0.0 { solid.floor(s.pos, 0.0, -step.y + 0.05).filter(|f| f.on != crate::solid::On::Ground).map(|f| (s.pos + step).with_y(f.y + 0.03)) } else { None });
        if let Some(at) = hit {
            s.pos = at; s.lies = Lies::Stuck; s.vel = Vec3::ZERO; s.age = 0.0;
            if s.spent { s.dir = s.dir.with_y(0.0).normalize_or(Vec3::X); }
            ev.push(Event::Sound(Cue::Bump, Some(at), 0.45)); ev.push(Event::Burst(at, vec3(0.6, 0.5, 0.36), 4));
            // A burning arrow is gone with what it lights.
            if s.lit && crate::fire::ignite(g, at, 1.5, ev) { g.fight.shots.remove(n); continue; }
            s.lit = false;
            g.fight.shots[n] = s; n += 1; continue;
        }
        s.pos += step;
        g.fight.shots[n] = s; n += 1;
    }
}
/// The mark on the screen: how far the bow is drawn or the crossbow wound, 0 to 1; None with neither in hand.
pub fn aim(g: &Game) -> Option<f32> {
    if g.at >= 0 || matches!(g.body.mode, Mode::Helm(_) | Mode::Asleep) { return None; }
    match g.body.tool.id() { "bow" => Some(g.fight.draw), "crossbow" => Some(g.fight.loaded), _ => None }
}
/// What a handful of shafts or bolts is made of just now, for the weapon in hand.
fn handful(g: &Game) -> Option<(&'static [(Item, u16)], Kind, u16)> {
    match g.body.tool.id() {
        "bow" => Some((if g.can_pay(ARROWS.0) || !g.can_pay(ARROWS_SHELL) { ARROWS.0 } else { ARROWS_SHELL }, Kind::Arrow, ARROWS.1)),
        "crossbow" => Some((BOLTS.0, Kind::Bolt, BOLTS.1)),
        _ => None,
    }
}
/// Makes a handful of arrows or bolts for the weapon in hand, anywhere. False with neither in hand.
pub fn make(g: &mut Game, ev: &mut Events) -> bool {
    let Some((bill, kind, n)) = handful(g) else { return false };
    if g.at >= 0 { return false; }
    let near = g.near_home();
    if !g.creative() && !crate::items::pay(bill, &mut g.body.bag, near.then_some(&mut g.body.store)) {
        ev.push(Event::Sound(Cue::Deny, None, 0.5)); ev.push(Event::News(format!("Takes {}", crate::items::bill_text(bill)), Tone::Bad)); return true;
    }
    let got = g.body.take(kind.item(), n);
    if got < n { g.body.store.add(kind.item(), n - got); }
    ev.push(Event::Took(kind.item(), n, g.body.eye() + g.body.look()));
    ev.push(Event::Sound(Cue::Craft, None, 0.7));
    ev.push(Event::Float(g.body.eye() + g.body.look(), format!("+{n} {}", kind.item().plural()), Tone::Good));
    true
}
/// What the screen says of the weapon in hand: how it is worked, and how to make more for it.
pub fn prompts(g: &Game, v: &mut Vec<Prompt>) {
    if g.at >= 0 || g.helm().is_some() || g.body.mode == Mode::Asleep { return; }
    let Some((bill, kind, n)) = handful(g) else {
        if g.body.tool == Tool::Torch && g.body.lit && v.len() < 4 { v.push(Prompt { act: Act::Take, text: "Swing the torch at wood to set it alight".into(), work: 0.0, no: String::new() }); }
        return;
    };
    let have = g.body.bag.get(kind.item());
    let text = match kind { Kind::Arrow => format!("Hold to draw, let go to loose · {have} arrows"), Kind::Bolt => format!("{} · {have} bolts", if g.fight.loaded >= 1.0 { "Shoot" } else { "Winding" }) };
    if v.len() < 4 { v.push(Prompt { act: Act::Take, text, work: aim(g).unwrap_or(0.0), no: if have == 0 && !g.creative() { "None left".into() } else { String::new() } }); }
    if have < 12 && v.len() < 4 { v.push(Prompt { act: Act::Make, text: format!("Make {n} {} · {}", kind.item().plural().to_lowercase(), crate::items::bill_text(bill)), work: 0.0, no: if g.can_pay(bill) { String::new() } else { "Not enough".into() } }); }
}
