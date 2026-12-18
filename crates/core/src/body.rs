//! The player: walking, jumping, swimming, diving, climbing out; lives, breath, hunger, cold; what is carried, held and worn.
use crate::{event::{Cue, Event, Events, Tone}, ids::*, input::Input, items::*, math::*, solid::{Floor, On, Solid}, swell::Water};
use glam::{Quat, Vec3, vec3};
use serde::{Deserialize, Serialize};
/// Metres: a body's height, its eyes, its half width.
pub const TALL: f32 = 1.72;
pub const EYE: f32 = 1.6;
pub const WIDE: f32 = 0.28;
/// Metres a second: on foot, running, swimming along the top flat out, under it, and on a dolphin's fin.
pub const WALK: f32 = 3.8;
pub const RUN: f32 = 6.6;
pub const SWIM: f32 = 3.3;
pub const DIVE: f32 = 4.0;
pub const TOW: f32 = 9.0;
/// Breath a second that comes back in the air, and seconds left when the warning comes.
pub const BREATH_BACK: f32 = 6.0;
pub const BREATH_LOW: f32 = 7.0;
/// Seconds without air before it takes a life; and starving, or frozen through.
pub const GRACE: f32 = 3.0;
const STARVE: f32 = 25.0;
const FREEZE: f32 = 25.0;
/// Under this they are hungry.
pub const HUNGRY: f32 = 20.0;
/// Seconds after a blow when no other lands.
const SAFE: f32 = 1.5;
/// Seconds an edge stepped off can still be jumped from, and a jump pressed early is kept.
const COYOTE: f32 = 0.15;
const BUFFER: f32 = 0.2;
/// A jump: the speed off the ground, and what pulls on the way up, with the key let go, and on the way down.
const LEAP: f32 = 5.5;
const RISING: f32 = 13.0;
const CUT: f32 = 34.0;
const FALLING: f32 = 19.0;
const FASTEST: f32 = 45.0;
/// Metres stepped up, and down, without leaving the ground; rise over run that is too steep to stand on.
const STEP: f32 = 0.45;
const DROP: f32 = 0.5;
const STEEP: f32 = 1.4;
/// How much lower a body is, crouched.
const CROUCH: f32 = 0.62;
/// Water over the feet when they begin to swim, and when they stand again; how far the eyes ride over the water.
const SWIMS: f32 = 1.34;
const STANDS: f32 = 1.2;
const CLEAR: f32 = 0.14;
/// Looking further down than this while swimming ahead is a dive.
const DOWN: f32 = -0.42;
/// A landing this hard (m/s) jars them, and this hard takes a life: about 4 m and 9 m.
const JARS: f32 = 12.5;
const BREAKS: f32 = 18.5;
/// On hands and feet up ground too steep to walk: the share of a walk's pace, and of that when hungry; how fast it is let down again.
pub const CREEP: f32 = 0.25;
const FAINT: f32 = 0.7;
const LOWER: f32 = 2.5;
/// How far up a face's normal points where it can be stood on again, where it begins to be climbed (rise over run of `STEEP`), and where it hangs over too far to be held.
const EASES: f32 = 0.64;
const HOLDS: f32 = 0.581;
const HANGS: f32 = -0.12;
/// How much lower the eyes are on all fours, and how far they keep off the face.
const ALL_FOURS: f32 = 0.5;
const OFF: f32 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode { Foot, Swim, /// At the helm of a vessel (its index in the fleet).
    Helm(u32), /// Holding a dolphin's fin.
    Tow, Asleep }
/// What gear and learning do to the body: worked out by `progress` from what is worn and known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit { pub lives: u8, pub carry: u32, pub breath: f32, pub swim: f32, pub walk: f32, /// Over 1 the cold is slower.
    pub warm: f32, pub sink: f32, pub hunger: f32, pub armour: u8, pub meal: f32 }
impl Default for Fit { fn default() -> Self { Self { lives: 3, carry: 16, breath: 24.0, swim: 1.0, walk: 1.0, warm: 1.0, sink: 1.0, hunger: 1.0, armour: 0, meal: 1.0 } } }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Body {
    /// The feet.
    pub pos: Vec3, pub vel: Vec3, pub yaw: f32, pub pitch: f32, pub mode: Mode,
    pub lives: u8, pub breath: f32, /// 100 fed to 0 starving.
    pub fed: f32, /// 1 warm to 0 killed by it.
    pub warmth: f32, pub bag: Stock, pub store: Stock, pub armour: u8,
    pub tool: Tool, /// Seconds the torch and the lamp have left in them, and whether the light is lit.
    pub torch: f32, pub lamp: f32, pub lit: bool,
    #[serde(skip)] pub floor: Option<FloorState>, #[serde(skip)] pub fit: Fit,
    /// Eyes under the water; in the water at all (swimming, or wading past the waist).
    #[serde(skip)] pub under: bool, #[serde(skip)] pub wet: bool,
    /// For drawing: the stride's phase (radians: a foot comes down at 0 and at PI; in the water one turn is a stroke), how
    /// fast (m/s, over whatever they stand on), the work of the hand 0..1 (a swing), how far the knees give on landing
    /// (metres down: take it off the camera's height, `eye` leaves it out), and a blow's red, 1 to 0.
    #[serde(skip)] pub stride: f32, #[serde(skip)] pub pace: f32, #[serde(skip)] pub swing: f32, #[serde(skip)] pub dip: f32, #[serde(skip)] pub hurt: f32,
    /// Radians that what they stand on has turned under them, ever: a view that takes up the change turns with the deck.
    #[serde(skip)] pub turned: f32,
    #[serde(skip)] go: Go, #[serde(skip)] ails: Ails,
    /// For drawing: what the limbs are about.
    #[serde(skip)] pub gait: Gait,
    /// (ENCHANT) What is cast on the player, put here each step by the game: `charm.stonefoot()` is read where a fall hurts.
    #[serde(skip)] pub charm: crate::enchant::Charm,
    /// (CHARACTER) Told once how a steep face is climbed.
    #[serde(skip)] told: bool,
}
/// What the body is doing, for whoever draws it: all eased, none of it saved.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gait {
    /// Metres a second over what is stood on: ahead, and to the right.
    pub along: f32, pub across: f32, /// And upward.
    pub rise: f32,
    /// Seconds off the ground (running quickly out once back on it); 1 as the feet leave in a jump and as they come down again, each running out to 0.
    pub air: f32, pub spring: f32, pub land: f32, /// Off the ground now.
    pub aloft: bool,
    /// 0 upright to 1 on hands and feet on a steep face; the way into that face (a heading) and how far it leans back from upright (radians: 0 sheer).
    pub climb: f32, pub face: f32, pub lean: f32,
    /// 0 to 1 crouched; 0 to 1 through a haul up onto a ledge; 0 swimming along the top to 1 under it.
    pub crouch: f32, pub haul: f32, pub deep: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct FloorState { pub y: f32, pub on: crate::solid::On, pub of: u32 }
impl From<Floor> for FloorState { fn from(f: Floor) -> Self { Self { y: f.y, on: f.on, of: f.of } } }
pub struct Around { pub rough: f32, pub cold: f32, pub night: f32, pub creative: bool, /// Hunger's speed by difficulty.
    pub hunger: f32, /// Something burning near.
    pub fire: bool }

/// How the body is moving, beyond what is saved: all of it begins again when somebody else puts the body elsewhere.
#[derive(Clone, Debug, Default)]
struct Go {
    /// Where the last step left them.
    left: Option<Vec3>,
    /// What they ride and how it lay, and how fast it went.
    ride: Option<Ride>, base: Vec3,
    up: bool, /// Seconds left of a jump asked for, and of the edge's grace.
    asked: f32, grace: f32, jumping: bool, held: bool,
    crouched: bool, low: f32, step: f32, dip: f32, slid: f32, /// Seconds caught by the edge of something.
    caught: f32,
    /// Swimming down there rather than along the top; and come there by falling in.
    deep: bool, plunge: bool, stroke: f32, climb: Option<Climb>, push: f32, /// The way out from under a hull.
    out: Option<Vec3>,
    /// The normal of a steep face held to on hands and feet; seconds after letting go before another is taken; what the eye has yet to make up.
    grip: Option<Vec3>, loose: f32, lag: Vec3,
}
/// The ills: what is running out, in seconds.
#[derive(Clone, Debug, Default)]
struct Ails { safe: f32, airless: f32, frozen: f32, starved: f32, cold: bool, hungry: bool, work: bool }
#[derive(Clone, Copy, Debug)]
struct Ride { on: On, of: u32, at: Vec3, turn: Quat }
#[derive(Clone, Copy, Debug)]
struct Climb { from: Vec3, to: Vec3, t: f32, lasts: f32, floor: FloorState }

fn flat(v: Vec3) -> Vec3 { vec3(v.x, 0.0, v.z) }
fn toward(a: Vec3, b: Vec3, most: f32) -> Vec3 { let d = b - a; let l = d.length(); if l <= most || l < 1e-6 { b } else { a + d / l * most } }
/// A spring that settles without swinging, moved on exactly whatever the step: how far off, and how fast.
fn settle(x: f32, v: f32, w: f32, dt: f32) -> (f32, f32) { let e = (-w * dt).exp(); let c = v + w * x; ((x + c * dt) * e, (v - c * w * dt) * e) }
/// How what they stand on lies now, if it is a thing that moves.
fn lie(solid: &Solid, on: On, of: u32) -> Option<(Vec3, Quat)> {
    match on {
        On::Deck | On::Stair => solid.works.get(of).map(|s| { let m = s.root(); (m.w_axis.truncate(), Quat::from_mat4(&m).normalize()) }),
        On::Hull => solid.fleet.boats.get(of as usize).map(|b| (b.pos, b.rotation())),
        _ => None,
    }.filter(|l| l.0.is_finite() && l.1.is_finite())
}
/// Whether a body standing at `p` has its knees, chest and head out of everything solid.
fn fits(solid: &Solid, p: Vec3, tall: f32) -> bool { ![STEP + 0.05, 0.9, tall - 0.1].iter().any(|&y| solid.inside(p + Vec3::Y * y)) }
/// The ground's rise over its run at a floor there, as a way uphill.
fn grade(solid: &Solid, p: Vec3) -> Vec3 {
    const E: f32 = 0.3;
    let at = |d: Vec3| solid.land.floor_under(p + d + Vec3::Y * 0.9, 1.9);
    let along = |d: Vec3| match (at(d * E), at(d * -E)) { (Some(a), Some(b)) => (a - b) / (2.0 * E), (Some(a), None) => (a - p.y) / E, (None, Some(b)) => (p.y - b) / E, _ => 0.0 };
    vec3(along(Vec3::X), 0.0, along(Vec3::Z))
}
/// A hull or a deck over the head of somebody in the water there: the height its underside is kept at.
/// The ground's own face by a point: where, and its normal. Looked for from outside it, along `n`.
fn face(solid: &Solid, at: Vec3, n: Vec3) -> Option<(Vec3, Vec3)> {
    let from = at + n * 0.6;
    if !from.is_finite() || solid.inside(from) { return None; }
    let (t, m) = solid.land.raycast(from, -n, 1.3)?;
    (t > 0.0 && m.is_finite() && m.length_squared() > 0.5).then(|| (from - n * t, m.normalize()))
}
fn lid(solid: &Solid, p: Vec3, level: f32) -> Option<f32> {
    let f = solid.floor(p.with_y(p.y + EYE + 3.4), 0.0, 3.6).filter(|f| f.on != On::Ground && f.on != On::Rock)?;
    let afloat = match f.on { On::Hull => true, On::Deck => solid.works.get(f.of).is_some_and(|s| !s.grounded) && (f.y - level).abs() < 1.5, _ => false };
    Some(f.y - if afloat { 1.2 } else { 0.3 })
}

impl Body {
    pub fn new(pos: Vec3) -> Self { Self { pos, vel: Vec3::ZERO, yaw: 0.0, pitch: 0.0, mode: Mode::Foot, lives: 3, breath: 24.0, fed: 100.0, warmth: 1.0, bag: Stock::default(), store: Stock::default(), armour: 0, tool: Tool::Hand, torch: 0.0, lamp: 0.0, lit: false, floor: None, fit: Fit::default(), under: false, wet: false, stride: 0.0, pace: 0.0, swing: 0.0, dip: 0.0, hurt: 0.0, turned: 0.0, go: Go::default(), ails: Ails::default(), gait: Gait::default(), told: false, charm: Default::default() } }
    /// Where they see from: lower when crouched, and eased over a step taken up or down.
    pub fn eye(&self) -> Vec3 { self.pos + if self.mode == Mode::Foot { Vec3::Y * (EYE - self.go.low - self.go.step) + self.go.lag } else { Vec3::Y * EYE } }
    /// On hands and feet on a steep face.
    pub fn climbing(&self) -> bool { self.go.grip.is_some() }
    pub fn look(&self) -> Vec3 { look(self.yaw, self.pitch) }
    pub fn room(&self) -> u32 { self.fit.carry.saturating_sub(self.bag.total()) }

    /// One step. Not called at the helm. Coyote time, jump buffering, step-up, slopes, climbing out of the water onto a deck or a beach are in here.
    pub fn tick(&mut self, dt: f32, input: &Input, solid: &Solid, around: &Around, events: &mut Events) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        if dt <= 0.0 { return; }
        if !self.pos.is_finite() { self.pos = self.go.left.unwrap_or(vec3(0.0, solid.land.height(0.0, 0.0).max(0.0) + 1.0, 0.0)); }
        if !self.vel.is_finite() { self.vel = Vec3::ZERO; }
        if input.yaw.is_finite() { self.yaw = input.yaw; }
        if input.pitch.is_finite() { self.pitch = input.pitch.clamp(-1.55, 1.55); }
        let walk = if input.walk.is_finite() { input.walk.clamp_length_max(1.0) } else { glam::Vec2::ZERO };
        let input = Input { walk, ..*input };
        let start = self.pos;
        // Put somewhere else since (got up from a helm, woken at home): begin again from there.
        if self.go.left.is_some_and(|l| l.distance_squared(self.pos) > 1e-6) { self.go = Go { up: input.up, asked: self.go.asked, ..Go::default() }; self.floor = None; }
        if input.up && !self.go.up { self.go.asked = BUFFER; }
        self.go.up = input.up;
        self.carry(dt, solid);

        let fast = (self.vel - self.go.base).length() + if self.mode == Mode::Foot { RUN } else { DIVE } * 1.2;
        let n = (dt * 60.0 - 1e-3).ceil().max((fast * dt / 0.2).ceil()).clamp(1.0, 64.0);
        let h = dt / n;
        for k in 0..n as u32 {
            let water = Water { t: solid.water.t - dt + h * (k + 1) as f32, calm: solid.water.calm };
            if self.go.climb.is_some() { self.climb(h, events); }
            else if matches!(self.mode, Mode::Swim | Mode::Tow) { self.swim(h, &input, solid, water, around, events); }
            else if self.go.grip.is_some() { self.mode = Mode::Foot; self.scramble(h, &input, solid, water, events); }
            else { self.mode = Mode::Foot; self.walk(h, &input, solid, water, around, events); }
            self.go.asked = (self.go.asked - h).max(0.0); self.go.loose = (self.go.loose - h).max(0.0);
        }
        if self.go.climb.is_none() { self.look_for_a_ledge(dt, &input, solid); if self.go.grip.is_none() { self.free(solid); } }
        if self.go.grip.is_some() && !self.told { self.told = true; events.push(Event::News("Too steep to walk: climbing on hands and feet. Push on to go up, back to come down, jump to push off".into(), Tone::Plain)); }
        if !self.pos.is_finite() || !self.vel.is_finite() { self.pos = start; self.vel = Vec3::ZERO; self.go = Go::default(); }

        // Remember how what they ride lies, to go with it exactly next time.
        let on = self.go.climb.map(|c| c.floor).or(self.floor);
        self.go.ride = on.and_then(|f| lie(solid, f.on, f.of).map(|(at, turn)| Ride { on: f.on, of: f.of, at, turn }));
        self.go.left = Some(self.pos);

        let (eye, was) = (self.eye(), self.under);
        let level = solid.water.height(eye.x, eye.z);
        self.under = solid.wet(eye - Vec3::Y * 0.02) && (was || eye.y < level - 0.08);
        if self.under && !was { events.push(Event::Sound(Cue::Dive, Some(eye), 0.5)); }
        if was && !self.under {
            events.push(Event::Sound(Cue::Surface, Some(eye), 0.5));
            if self.breath < BREATH_LOW { events.push(Event::Sound(Cue::Gasp, None, 0.9)); }
            if self.mode == Mode::Swim { events.push(Event::Splash(self.pos.with_y(level), 0.2)); }
        }
        self.wet = matches!(self.mode, Mode::Swim | Mode::Tow) || solid.wet(self.pos + Vec3::Y * 0.9);
        self.ails.work = input.run && input.walk.y > 0.3;
        self.keep(dt, solid, around, events);

        let (low, e) = (if self.go.crouched { CROUCH } else if self.go.grip.is_some() { ALL_FOURS } else { 0.0 }, ease(dt, 0.07));
        self.go.low += (low - self.go.low) * e; self.go.step -= self.go.step * e;
        let off = self.go.grip.map_or(Vec3::ZERO, |n| flat(n).normalize_or_zero() * OFF);
        self.go.lag = if self.mode == Mode::Foot { self.go.lag + (off - self.go.lag) * ease(dt, 0.12) } else { Vec3::ZERO };
        (self.dip, self.go.dip) = settle(self.dip, self.go.dip, 13.0, dt);
        let over = self.vel - self.go.base;
        let pace = if self.mode == Mode::Foot { flat(over).length() } else { over.length() };
        self.pace += (pace - self.pace) * ease(dt, 0.06);
        self.shows(dt, over);
    }
    /// What the limbs are about, for drawing.
    fn shows(&mut self, dt: f32, over: Vec3) {
        let f = ahead(self.yaw); let (g, e) = (&mut self.gait, ease(dt, 0.09));
        g.along += (over.dot(f) - g.along) * e; g.across += (over.dot(vec3(-f.z, 0.0, f.x)) - g.across) * e; g.rise = over.y;
        let up = self.mode == Mode::Foot && self.floor.is_none() && self.go.climb.is_none() && self.go.grip.is_none();
        if up { g.air += dt; } else { if g.aloft { if g.air > 0.22 { g.land = 1.0; } g.air = g.air.min(0.24); } g.air = (g.air - dt * 1.5).max(0.0); }
        g.aloft = up;
        g.spring = (g.spring - dt / 0.3).max(0.0); g.land = (g.land - dt / 0.4).max(0.0);
        g.climb += (if self.go.grip.is_some() { 1.0 } else { 0.0 } - g.climb) * ease(dt, 0.13);
        if let Some(n) = self.go.grip { let l = flat(n).length(); if l > 1e-3 { g.face = yaw_of(-n); } g.lean += (n.y.atan2(l) - g.lean) * ease(dt, 0.15); }
        g.crouch = (self.go.low / CROUCH).clamp(0.0, 1.0) * (1.0 - g.climb); g.haul = self.go.climb.map_or(0.0, |c| c.t); g.deep += (if self.go.deep && self.mode == Mode::Swim { 1.0 } else { 0.0 } - g.deep) * ease(dt, 0.22);
        if !(g.along.is_finite() && g.across.is_finite() && g.rise.is_finite() && g.lean.is_finite() && g.climb.is_finite() && g.deep.is_finite()) { *g = Gait::default(); }
    }
    /// Takes hold of a steep face at `p`, where its normal is `n`.
    fn hold(&mut self, p: Vec3, n: Vec3) {
        self.go.step = (self.go.step + p.y - self.pos.y).clamp(-0.4, 0.4); self.go.lag = (self.go.lag + flat(self.pos - p)).clamp_length_max(0.8);
        self.pos = p; self.vel = Vec3::ZERO; self.go.base = Vec3::ZERO; self.go.grip = Some(n);
        let g = &mut self.go; (g.jumping, g.crouched, g.slid, g.grace, g.caught) = (false, false, 0.0, 0.0, 0.0);
        self.floor = Some(FloorState { y: p.y, on: On::Ground, of: 0 });
    }
    fn let_go(&mut self, wait: f32) { self.go.grip = None; self.go.loose = wait; self.floor = None; }
    /// On hands and feet on ground too steep to walk and not hanging over: slowly up it, across it, quicker down it; still, they hold on. A jump pushes off.
    fn scramble(&mut self, h: f32, input: &Input, solid: &Solid, water: Water, events: &mut Events) {
        let Some(n) = self.go.grip else { return };
        let f = ahead(self.yaw); let r = vec3(-f.z, 0.0, f.x);
        let out = flat(n).normalize_or(-f);
        // The face is gone from under the hands (dug away), or there was never one.
        let Some((at, _)) = face(solid, self.pos, n).filter(|(p, _)| p.distance(self.pos) < 0.3) else { self.let_go(0.2); return };
        self.pos = at;
        if self.go.asked > 0.0 {
            self.go.asked = 0.0; self.let_go(0.45);
            self.vel = out * 2.6 + Vec3::Y * LEAP * 0.85; self.pos += out * 0.05;
            let g = &mut self.go; (g.jumping, g.held) = (true, input.up); self.gait.spring = 1.0;
            events.push(Event::Sound(Cue::Step, Some(self.pos), 0.5)); return;
        }
        let up = (Vec3::Y - n * n.y).normalize_or(Vec3::Y); let across = vec3(-out.z, 0.0, out.x);
        let want = f * input.walk.y + r * input.walk.x; let (into, side) = (-want.dot(out), want.dot(across));
        let pace = WALK * CREEP * self.fit.walk * self.weak() * if self.fed < HUNGRY { FAINT } else { 1.0 };
        let v = (up * into * if into < 0.0 { LOWER } else { 1.0 } + across * side) * pace;
        self.vel = v; let d = v * h;
        if d.length_squared() > 1e-12 {
            match face(solid, self.pos + d, n).filter(|(p, _)| p.distance(self.pos) < 0.4) {
                Some((p, m)) if m.y >= HANGS => {
                    let moved = p.distance(self.pos); self.pos = p; self.floor = Some(FloorState { y: p.y, on: On::Ground, of: 0 });
                    if m.y >= EASES && let Some(g) = solid.floor(p, 0.2, 0.3) {
                        // Ground that can be stood on again.
                        self.go.grip = None; self.pos.y = g.y; self.vel = g.vel; self.go.base = g.vel; self.floor = Some(g.into()); self.go.dip += 0.6; return;
                    }
                    self.go.grip = Some(n.lerp(m, ease(h, 0.07)).normalize_or(m));
                    let was = self.stride; self.stride += moved / 0.42 * PI;
                    if (was / PI).floor() != (self.stride / PI).floor() { events.push(Event::Sound(Cue::Step, Some(self.pos), 0.16)); }
                    self.stride = self.stride.rem_euclid(TAU);
                }
                // It hangs over from here: no further.
                Some(_) => self.vel = Vec3::ZERO,
                None => {
                    // Over the top of it, or down off the foot of it: onto whatever is there to stand on.
                    self.vel = Vec3::ZERO;
                    let q = self.pos + d + out * if into > 0.0 { -0.35 } else { 0.25 };
                    if into.abs() > 0.2 && let Some(g) = solid.floor(q, 0.6, 0.6) && fits(solid, q.with_y(g.y), TALL) && (g.on != On::Ground || face(solid, q.with_y(g.y), Vec3::Y).is_none_or(|(_, m)| m.y >= HOLDS)) {
                        self.go.step = (self.go.step + g.y - self.pos.y).clamp(-0.4, 0.4); self.go.lag = (self.go.lag + flat(self.pos - q)).clamp_length_max(0.8);
                        self.go.grip = None; self.pos = q.with_y(g.y); self.vel = g.vel; self.go.base = g.vel; self.floor = Some(g.into()); self.go.dip += 0.6; return;
                    }
                }
            }
        }
        // Down into the sea.
        let level = water.height(self.pos.x, self.pos.z);
        if level - self.pos.y > SWIMS && solid.wet(self.pos + Vec3::Y * 0.5) { self.go.grip = None; self.floor = None; self.enter(level, input, events); }
    }
    /// Asks for a jump: done now if it can be, or within a moment when the feet come down. In the water, the way out.
    pub fn jump(&mut self) { self.go.asked = BUFFER; }

    /// Goes with what they stand on (or climb to): moved and turned as it was since the last step, and at its speed.
    fn carry(&mut self, dt: f32, solid: &Solid) {
        let Some(f) = self.go.climb.map(|c| c.floor).or(self.floor) else { return };
        let was = self.go.base;
        let mut shift = None;
        if let Some(r) = self.go.ride.filter(|r| r.on == f.on && r.of == f.of) && let Some((at, turn)) = lie(solid, r.on, r.of) {
            let by = (turn * r.turn.inverse()).normalize(); let same = turn == r.turn;
            let moved = |p: Vec3| { let arm = p - r.at; at - r.at + if same { Vec3::ZERO } else { by * arm - arm } };
            let s = moved(self.pos);
            // A thing put elsewhere at a stroke (called alongside, towed home) does not take them with it.
            if s.length() < 1.0 + 40.0 * dt {
                if let Some(c) = &mut self.go.climb { c.from += moved(c.from); c.to += moved(c.to); }
                if !same { let a = by * Vec3::X; self.turned += a.z.atan2(a.x); }
                shift = Some(s);
            }
        }
        let s = shift.unwrap_or_else(|| solid.floor(self.pos, STEP, DROP).filter(|g| g.on == f.on && g.of == f.of && g.vel.is_finite()).map_or(Vec3::ZERO, |g| g.vel.clamp_length_max(40.0) * dt));
        self.pos += s; self.go.base = s / dt; self.vel += self.go.base - was;
    }

    /// What starving and freezing leave of the pace.
    fn weak(&self) -> f32 { (if self.fed <= 0.0 { 0.7 } else { 1.0 }) * if self.warmth <= 0.0 { 0.7 } else { 1.0 } }

    /// Moves by `d`, out of whatever is in the way and along it; the speed loses what ran into it. `level`: feet on a floor.
    fn shove(&mut self, d: Vec3, tall: f32, solid: &Solid, level: bool) {
        let old = self.pos; let sound = fits(solid, old, tall);
        self.pos += d;
        for _ in 0..3 {
            // Aside rather than up: a cliff's foot would otherwise throw them up its face. The floor lifts them, not this.
            let q = solid.push(self.pos, WIDE, tall); let q = flat(q).clamp_length_max(0.25) + Vec3::Y * if level { 0.0 } else { q.y.clamp(-0.25, 0.05) };
            let l = q.length(); if l < 1e-4 { break; }
            self.pos += q;
            let n = q / l; let into = (self.vel - self.go.base).dot(n);
            if into < 0.0 { self.vel -= n * into; }
        }
        // Never into the solid, however it came to that: along it one way or the other, or not at all.
        if sound && !fits(solid, self.pos, tall) {
            let to = self.pos;
            let p = [vec3(to.x, to.y, old.z), vec3(old.x, to.y, to.z), vec3(old.x, to.y, old.z)].into_iter().find(|&p| fits(solid, p, tall)).unwrap_or(old);
            if p.x == old.x { self.vel.x = self.go.base.x; }
            if p.z == old.z { self.vel.z = self.go.base.z; }
            if p == old && !level { self.vel.y = self.go.base.y; }
            self.pos = p;
        }
    }

    fn walk(&mut self, h: f32, input: &Input, solid: &Solid, water: Water, around: &Around, events: &mut Events) {
        let level = water.height(self.pos.x, self.pos.z);
        let wade = if solid.wet(self.pos + Vec3::Y * 0.05) { (level - self.pos.y).max(0.0) } else { 0.0 };
        // Crouched while it is asked for, and for as long as there is no room to stand.
        self.go.crouched = input.down || self.go.crouched && (solid.inside(self.pos + Vec3::Y * (TALL - 0.05)) || solid.land.roof_over(self.pos + Vec3::Y, TALL - 1.0).is_some());
        let tall = if self.go.crouched { TALL - CROUCH } else { TALL };
        let f = ahead(self.yaw); let r = vec3(-f.z, 0.0, f.x);
        let run = input.run && input.walk.y > 0.3 && !self.go.crouched;
        let mut pace = if run { RUN } else { WALK } * self.fit.walk * self.weak() * (1.0 - 0.5 * (wade / SWIMS).min(1.0));
        if self.go.crouched { pace *= 0.45; }
        if input.walk.y < -0.1 { pace *= 0.8; }
        let mut want = (f * input.walk.y + r * input.walk.x) * pace;
        let mut own = flat(self.vel - self.go.base);
        let mut sliding = false;

        if let Some(on) = self.floor {
            if matches!(on.on, On::Ground | On::Rock) {
                let up = grade(solid, self.pos); let s = up.length();
                // A face of it: held to on hands and feet, unless they are going down it at a pace. A lip or a step in it is walked.
                let hill = up / s.max(1e-6);
                let held = if s > STEEP { face(solid, self.pos, vec3(-up.x, 1.0, -up.z).normalize()).filter(|(p, _)| p.distance(self.pos) < 0.4) } else { None };
                if let Some((p, m)) = held && m.y >= HANGS && m.y < HOLDS && self.go.loose <= 0.0 && (own.dot(hill) > -1.5 || want.dot(hill) > 0.5) { self.hold(p, m); return; }
                if held.is_some_and(|(_, m)| m.y >= HOLDS) { self.go.slid = 0.0; }
                else if s > STEEP && self.go.slid < 0.5 {
                    // Too steep: down it goes, steered a little, and never up. Wedged there, they may stand after all.
                    sliding = true; let n = up / s;
                    own -= n * own.dot(n).max(0.0); want -= n * want.dot(n).max(0.0);
                    own = (own + (want * 1.5 - n * 10.0) * h).clamp_length_max(8.0);
                    self.go.slid = if own.length() < 0.4 { self.go.slid + h } else { 0.0 };
                } else if s <= STEEP { self.go.slid = 0.0; }
            }
            if !sliding {
                // Uphill and up a stair the way is longer than it looks from above.
                let l = want.length(); let far = if on.on == On::Stair { 0.1 } else { 0.25 };
                if l > 0.1 && matches!(on.on, On::Ground | On::Stair) && let Some(g) = solid.floor(self.pos + want / l * far, STEP, DROP) {
                    let s = (g.y - self.pos.y) / far;
                    if s.abs() > 0.15 { want /= (1.0 + s * s).sqrt(); }
                }
                own = toward(own, want, if l > 0.1 { 48.0 } else { 56.0 } * h);
            }
            self.go.grace = if sliding { 0.0 } else { COYOTE };
        } else {
            self.go.grace = (self.go.grace - h).max(0.0);
            own = if want.length_squared() > 0.01 { toward(own, want, 15.0 * h) } else { toward(own, Vec3::ZERO, 3.0 * h) };
        }
        self.vel.x = self.go.base.x + own.x; self.vel.z = self.go.base.z + own.z;

        if self.go.asked > 0.0 && self.go.grace > 0.0 {
            self.gait.spring = 1.0;
            self.vel.y = self.go.base.y + LEAP * if wade > 0.6 { 0.8 } else { 1.0 };
            let g = &mut self.go; (g.asked, g.grace, g.jumping, g.held) = (0.0, 0.0, true, input.up);
            self.floor = None; events.push(Event::Sound(Cue::Step, Some(self.pos), 0.5));
        }

        let before = self.pos; let stood = self.floor; let mut falling = 0.0;
        if stood.is_some() {
            self.shove(own * h, tall, solid, true);
            // Stopped by a wall of the ground itself that does not hang over: onto it on hands and feet.
            let l = want.length();
            if l > 0.5 && own.length() > 1.0 && self.go.loose <= 0.0 && flat(self.pos - before).length() < own.length() * h * 0.4 {
                let (from, way) = (self.pos + Vec3::Y * 0.3, want / l);
                if let Some((t, m)) = solid.land.raycast(from, way, WIDE + 0.4) && t > 0.01 && m.is_finite() && m.y >= HANGS && m.y < HOLDS && solid.works.raycast(from, way, t).is_none() { self.hold(from + way * t, m.normalize_or(-way)); return; }
            }
        } else {
            self.go.held |= input.up;
            let rising = self.vel.y - self.go.base.y > 0.0;
            let pull = if !rising { FALLING } else if self.go.jumping && self.go.held && !input.up { CUT } else { RISING };
            let fall = self.vel.y * h - pull * h * h * 0.5;
            self.vel.y = (self.vel.y - pull * h).max(-FASTEST); falling = self.vel.y;
            let top = self.pos.y + tall;
            let asked = flat(self.vel) * h;
            self.shove(asked + Vec3::Y * fall, tall, solid, false);
            // Shouldered off a face of the ground too steep to come down on: caught hold of, if they push at it or have not far fallen.
            let off = flat(self.pos - before) - asked; let drop = self.vel.y - self.go.base.y;
            if self.go.loose <= 0.0 && off.length() > 1e-4 && drop < 2.0 && drop > -9.0 {
                let out = off.normalize();
                if (want.dot(out) < -0.3 || drop > -3.0) && let Some((p, m)) = face(solid, self.pos, (out + Vec3::Y * 0.5).normalize()).filter(|(p, _)| p.distance(self.pos) < 0.5) && m.y >= HANGS && m.y < HOLDS { self.hold(p, m); return; }
            }
            // A deck overhead is as solid from below.
            let now = self.pos.y + tall;
            if now > top && solid.floor(self.pos.with_y(now), 0.0, now - top + 0.02).is_some_and(|c| c.on != On::Ground) { self.pos.y = before.y; self.vel.y = self.vel.y.min(self.go.base.y); }
        }

        // The floor: kept to over steps and dips, or come down on, looked for all the way they fell.
        let (up, down) = if stood.is_some() { (STEP, if sliding { 0.12 } else { DROP }) } else { ((before.y - self.pos.y).max(0.0) + 0.25, 0.0) };
        match solid.floor(self.pos, up, down).filter(|g| stood.is_some() || self.vel.y <= g.vel.y + 0.01) {
            Some(g) => {
                let dy = g.y - self.pos.y; self.pos.y = g.y;
                let moved = flat(self.pos - before).length();
                if let Some(s) = stood {
                    if g.on != On::Stair && dy.abs() > moved * 1.6 + 0.04 { self.go.step = (self.go.step + dy).clamp(-0.4, 0.4); }
                    if s.on != g.on || s.of != g.of { self.go.base = g.vel; }
                } else {
                    self.landed(g.vel.y - falling, (level - g.y).min(wade.max(0.0) + 1.0), around, events);
                    self.go.base = g.vel; self.go.jumping = false;
                }
                self.vel.y = self.go.base.y; self.floor = Some(g.into()); self.go.caught = 0.0;
                let pace = moved / h;
                if pace > 0.3 && !sliding && stood.is_some() {
                    let was = self.stride; self.stride += moved / (0.5 + 0.2 * pace.min(8.0)) * PI;
                    if (was / PI).floor() != (self.stride / PI).floor() {
                        let loud = if self.go.crouched { 0.12 } else if run { 0.6 } else { 0.35 };
                        events.push(Event::Sound(Cue::Step, Some(self.pos), loud));
                        if wade > 0.08 { events.push(Event::Splash(self.pos.with_y(level), 0.08 + 0.1 * loud)); }
                    }
                    self.stride = self.stride.rem_euclid(TAU);
                } else if self.pace < 0.2 { self.stride = 0.0; }
            }
            None => {
                self.floor = None;
                // Caught by the edge of something with nothing under the middle of them: let down off it, or jumped from.
                if falling < -0.1 && self.pos.y > before.y - 0.02 * h && !self.up_onto(solid) {
                    let held: Vec3 = (0..8).map(|a| ahead(a as f32 * TAU / 8.0)).filter(|d| solid.floor(self.pos + *d * (WIDE + 0.06), 0.3, 0.3).is_some()).sum();
                    let off = if held.length() > 0.1 { -held.normalize() } else { f };
                    // Nowhere to be let down to, in a corner say: onto it instead.
                    self.go.caught += h; let off = if self.go.caught > 0.35 { -off } else { off };
                    self.go.grace = COYOTE; self.vel.y = self.go.base.y;
                    self.shove(off * 1.8 * h, tall, solid, true);
                }
            }
        }

        // Out of their depth.
        let level = water.height(self.pos.x, self.pos.z); let deep = level - self.pos.y;
        let falling_in = self.floor.is_none() && self.vel.y < 0.0 && deep > 0.6 && !solid.floor(self.pos, 0.1, STANDS).is_some_and(|g| level - g.y < STANDS);
        if (deep > SWIMS || falling_in) && solid.wet(self.pos + Vec3::Y * 0.5) { self.enter(level, input, events); }
    }
    /// The feet come down at `hard` m/s, in `wade` metres of water.
    fn landed(&mut self, hard: f32, wade: f32, around: &Around, events: &mut Events) {
        if hard < 1.0 { return; }
        self.go.dip += hard.min(14.0) * 0.42;
        events.push(Event::Sound(Cue::Step, Some(self.pos), (hard / 10.0).clamp(0.2, 1.0)));
        if wade > 0.4 { events.push(Event::Splash(self.pos + Vec3::Y * wade, (hard / 12.0).min(0.8))); return; }
        if hard <= JARS { return; }
        events.push(Event::Shake((hard / 30.0).min(0.8)));
        if around.creative { return; }
        if self.charm.stonefoot() { return; }
        if hard > BREAKS { self.lose("A hard fall", events); } else { self.hurt = self.hurt.max(0.4); events.push(Event::Sound(Cue::Hurt, None, 0.5)); }
    }
    /// Off the land or the deck and into the sea.
    fn enter(&mut self, level: f32, input: &Input, events: &mut Events) {
        let hard = -self.vel.y; let fell = self.floor.is_none();
        // The eye stays where it was, crouched or part way down a step.
        self.pos.y -= self.go.low + self.go.step.min(0.0);
        self.mode = Mode::Swim; self.floor = None;
        self.go = Go { left: self.go.left, up: input.up, dip: self.go.dip, ..Go::default() };
        if !fell || hard <= 1.5 { return; }
        let s = (hard / 12.0).clamp(0.2, 1.0); let at = self.pos.with_y(level);
        events.push(Event::Splash(at, s)); events.push(Event::Sound(Cue::Splash, Some(at), s));
        let dive = input.down || self.pitch < DOWN && input.walk.y > 0.1;
        self.go.deep = dive || hard > 5.0; self.go.plunge = !dive && self.go.deep;
        // Head first they keep their way, along the look; feet first the water stops them.
        if dive { self.vel = look(self.yaw, self.pitch) * flat(self.vel).length().max(hard * 0.5).min(8.0) - Vec3::Y * hard.min(16.0) * 0.25; } else { self.vel.y = -hard.min(18.0) * 0.5; }
    }

    fn swim(&mut self, h: f32, input: &Input, solid: &Solid, water: Water, around: &Around, events: &mut Events) {
        let before = Water { t: water.t - h, ..water }.height(self.pos.x, self.pos.z);
        let level = water.height(self.pos.x, self.pos.z);
        (self.go.low, self.go.step, self.go.crouched, self.floor) = (0.0, 0.0, false, None);
        let tow = self.mode == Mode::Tow;
        let shut = |l: &f32| *l < level + CLEAR + 0.12;
        let lid = lid(solid, self.pos, level).filter(shut);
        let head = input.walk.y > 0.1 && self.pitch < DOWN;
        if tow { self.go.deep = false; } else if input.down || head { self.go.deep = true; self.go.plunge = false; } else if lid.is_some() { self.go.deep = true; }
        if self.go.deep && lid.is_none() && !input.down && !head && self.vel.y > -0.5 && self.pos.y + EYE > level - 0.12 { self.go.deep = false; self.go.plunge = false; }
        let deep = self.go.deep;

        let f = ahead(self.yaw); let r = vec3(-f.z, 0.0, f.x);
        let sprint = input.run && input.walk.y > 0.3;
        // A heavy sea is hard going on top; under it the water is quiet.
        let top = if deep { DIVE } else { SWIM * (1.0 - 0.3 * around.rough.clamp(0.0, 1.0)) } * self.fit.swim * self.weak();
        let on = if input.walk.y > 0.0 { input.walk.y * if sprint { 1.0 } else { 0.74 } } else { input.walk.y * 0.5 };
        let mut want = if tow { f * TOW } else { (if deep { look(self.yaw, self.pitch) } else { f } * on + r * input.walk.x * 0.6) * top };
        let mut thrust = if tow { 0.0 } else { (on.abs() + input.walk.x.abs() * 0.6).min(1.0) };
        if deep {
            if input.up { want.y += top * 0.85; }
            if input.down { want.y -= top * 0.7; }
            if want.y < 0.0 { want.y *= self.fit.sink; }
            if input.up || input.down { thrust = thrust.max(0.6); }
            // The air in them lifts them near the top, and not at all further down.
            if thrust < 0.05 { want.y += if self.go.plunge { 2.2 } else { lerp(0.4, 0.0, ((level - self.pos.y - EYE) / 12.0).clamp(0.0, 1.0)) }; }
            if (input.up || thrust < 0.05 || self.breath < BREATH_LOW) && lid.is_some_and(|l| self.pos.y + EYE > l - 2.2) && let Some(o) = self.go.out { want += o * 2.2; }
        }
        // Stroke, and glide on it.
        let was = self.go.stroke;
        self.go.stroke += h * if thrust < 0.05 { 0.35 } else if sprint { 1.45 } else { 1.05 };
        if thrust > 0.05 && was.floor() != self.go.stroke.floor() {
            events.push(Event::Sound(Cue::Stroke, Some(self.pos + Vec3::Y * EYE), if deep { 0.25 } else if sprint { 0.6 } else { 0.4 }));
            if !deep { events.push(Event::Splash((self.pos + f * 0.5).with_y(level), 0.12)); }
        }
        self.go.stroke = self.go.stroke.rem_euclid(64.0); self.stride = self.go.stroke.fract() * TAU;
        let beat = (self.go.stroke * TAU).sin().max(0.0);
        let pulse = if thrust > 0.05 { 0.7 + 1.2 * beat * beat } else { 1.0 };
        let c = solid.land.atlas.current(self.pos.x, self.pos.z); let c = if c.is_finite() { vec3(c.x, 0.0, c.y) * 0.6 } else { Vec3::ZERO };
        let k = ease(h, if tow { 0.3 } else if thrust > 0.05 { 0.2 } else { 0.45 });
        let goal = want * pulse + c;
        self.vel.x += (goal.x - self.vel.x) * k; self.vel.z += (goal.z - self.vel.z) * k;
        self.go.base = Vec3::ZERO;

        let from = self.pos;
        if deep {
            self.vel.y += (goal.y - self.vel.y) * k;
            self.shove(self.vel * h, TALL, solid, false);
        } else {
            // The head rides the swell itself, and what is left over settles.
            let ride = CLEAR - EYE + 0.035 * self.stride.sin() * if thrust > 0.05 { 1.0 } else { 0.6 };
            let heave = (level - before) / h;
            let (x, v) = settle(self.pos.y - before - ride, self.vel.y - heave, 7.0, h);
            let to = water.height(self.pos.x + self.vel.x * h, self.pos.z + self.vel.z * h) + ride + x;
            self.vel.y = v + heave;
            self.shove(vec3(self.vel.x * h, to - self.pos.y, self.vel.z * h), TALL, solid, false);
        }
        if let Some(l) = lid {
            let most = l - TALL;
            if self.pos.y > most { self.pos.y = most.max(from.y.min(self.pos.y) - 3.0 * h); self.vel.y = self.vel.y.min(0.0); }
            if self.go.out.is_none() { self.go.out = Self::way_out(self.pos, level, solid); }
        } else { self.go.out = None; }

        // The bottom, and standing up where it shelves.
        let level = water.height(self.pos.x, self.pos.z);
        if let Some(g) = solid.floor(self.pos, 0.95, 0.06) {
            // Up over a rock at a swimmer's pace, not all at once.
            let rise = g.y - self.pos.y;
            if rise > 0.0 { self.pos.y += if rise < 0.04 { rise } else { rise.min(4.0 * h) }; self.vel.y = self.vel.y.max(g.vel.y); }
            if level - g.y < STANDS && self.pos.y > g.y - 0.06 && !tow { self.stand(); self.floor = Some(g.into()); self.go.base = g.vel; self.vel.y = g.vel.y; return; }
        }
        // No water here: a dry room, or thrown clear of it.
        let chest = self.pos + Vec3::Y * 0.7;
        if level < self.pos.y + 0.3 || level > chest.y && !solid.wet(chest) && !solid.inside(chest) { self.stand(); }
    }
    fn stand(&mut self) { self.mode = Mode::Foot; self.go.deep = false; self.go.plunge = false; self.go.grace = 0.0; self.go.jumping = false; }
    /// The nearest open water from under a hull.
    fn way_out(p: Vec3, level: f32, solid: &Solid) -> Option<Vec3> {
        (1..=16).find_map(|n| (0..12).map(|a| ahead(a as f32 / 12.0 * TAU)).find(|d| { let q = p + *d * n as f32; lid(solid, q, level).is_none_or(|l| l > level + CLEAR + 0.12) && !solid.inside(q + Vec3::Y) }))
    }

    /// Something to haul out on, or up onto, the way they push; with the jump key held in the water, any way round.
    fn look_for_a_ledge(&mut self, dt: f32, input: &Input, solid: &Solid) {
        let f = ahead(self.yaw); let r = vec3(-f.z, 0.0, f.x);
        let way = f * input.walk.y + r * input.walk.x; let pushing = way.length() > 0.3;
        let up = input.up || self.go.asked > 0.0;
        let found = match self.mode {
            Mode::Swim if !self.go.deep && (pushing || up) => {
                let level = solid.water.height(self.pos.x, self.pos.z);
                let hard = up || self.go.push > 0.8;
                let way = if pushing { way.normalize() } else { f };
                let turns: &[f32] = if up { &[0.0, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6, 2.3, -2.3, PI] } else { &[0.0, 0.5, -0.5, 1.0, -1.0] };
                turns.iter().find_map(|a| self.ledge(Quat::from_rotation_y(*a) * way, level - 0.6, level + if hard { 2.1 } else { 1.7 }, solid))
            }
            Mode::Foot if self.go.grip.is_some() => { let into = -flat(self.go.grip.unwrap_or(Vec3::Y)).normalize_or(f); if way.dot(into) > 0.3 { self.ledge(into, self.pos.y + STEP, self.pos.y + 1.5, solid) } else { None } }
            Mode::Foot if self.floor.is_none() && pushing && self.vel.y < 3.0 => self.ledge(way.normalize(), self.pos.y + STEP, self.pos.y + 1.5, solid),
            _ => None,
        };
        let Some((to, g)) = found else {
            self.go.push = if pushing && self.mode == Mode::Swim && self.pace < 0.8 { self.go.push + dt } else { 0.0 };
            return;
        };
        // A moment's pushing, so that swimming by is not climbing out.
        self.go.push += dt;
        if self.mode == Mode::Swim && !up && self.go.push < 0.12 { return; }
        self.mode = Mode::Foot; self.floor = None; self.go.grip = None;
        self.go.asked = 0.0; self.go.push = 0.0; self.go.jumping = false;
        self.go.base = g.vel; self.vel = g.vel;
        self.go.climb = Some(Climb { from: self.pos, to, t: 0.0, lasts: (0.3 + 0.16 * (to.y - self.pos.y).max(0.0)).clamp(0.35, 0.85), floor: g.into() });
    }
    /// A floor that way between two heights with room to stand, and nothing but a rail between.
    fn ledge(&self, way: Vec3, low: f32, high: f32, solid: &Solid) -> Option<(Vec3, Floor)> {
        [0.5, 0.8, 1.15, 1.55].into_iter().find_map(|far| {
            let q = self.pos + way * far;
            let g = solid.floor(q.with_y(high), 0.0, high - low).filter(|g| g.y > low)?;
            // Where whatever stands about there would leave them, so long as that is still aboard.
            let off = flat(solid.push(q.with_y(g.y + 0.02), WIDE + 0.02, TALL));
            let (to, g) = if off.length() < 1e-3 { (q.with_y(g.y), g) } else if off.length() < 0.8 {
                let g = solid.floor((q + off).with_y(g.y), 0.1, 0.2)?; let to = (q + off).with_y(g.y);
                if flat(solid.push(to + Vec3::Y * 0.02, WIDE, TALL)).length() > 0.05 { return None; }
                (to, g)
            } else { return None };
            if matches!(g.on, On::Ground | On::Rock) && grade(solid, to).length() > STEEP { return None; }
            if !fits(solid, to, TALL) { return None; }
            // Over a rail, never through a wall, and not up through a deck they are under.
            let over = self.pos.with_y(g.y + 1.35); let head = self.pos.y + TALL;
            if solid.inside(over) || over.y > head && solid.floor(over, 0.0, over.y - head).is_some_and(|c| c.on != On::Ground) { return None; }
            if solid.raycast(over, way, far + WIDE).is_some() { return None; }
            Some((to, g))
        })
    }
    fn climb(&mut self, h: f32, events: &mut Events) {
        let Some(c) = &mut self.go.climb else { return };
        c.t = (c.t + h / c.lasts).min(1.0);
        let c = *c;
        if c.t < 1.0 {
            // Up first, then over.
            let (rise, over) = (1.0 - (1.0 - (c.t / 0.75).min(1.0)).powi(2), smoothstep(0.25, 1.0, c.t));
            self.pos = c.from + flat(c.to - c.from) * over + Vec3::Y * ((c.to.y - c.from.y) * rise);
            self.vel = self.go.base;
        } else {
            self.go.climb = None; self.stand();
            self.pos = c.to; self.vel = self.go.base; self.floor = Some(c.floor); self.go.dip += 1.2;
            events.push(Event::Sound(Cue::Step, Some(self.pos), 0.5));
        }
    }
    /// Inside something after all (built over, dug in, driven into): put in the nearest place that is not.
    fn free(&mut self, solid: &Solid) {
        if !solid.inside(self.pos + Vec3::Y * 0.9) {
            // Only the feet caught: up onto whatever has them, or lifted clear of it.
            if self.mode == Mode::Foot && self.floor.is_none() && solid.inside(self.pos + Vec3::Y * 0.1) {
                if !self.up_onto(solid) { self.pos.y += 0.15; self.vel.y = self.vel.y.max(0.0); }
            }
            return;
        }
        for r in [0.35, 0.7, 1.2, 1.8, 2.6, 3.6] {
            for up in [0.0, 0.5, 1.0, 2.0, 3.2] {
                if up > r + 0.7 { break; }
                for a in 0..8 {
                    let q = self.pos + ahead(a as f32 * TAU / 8.0) * r + Vec3::Y * up;
                    if fits(solid, q, TALL) && !solid.inside(q + Vec3::Y * 0.1) { self.put(q); return; }
                }
            }
        }
        let mut q = self.pos.with_y(solid.land.height(self.pos.x, self.pos.z).max(self.pos.y) + 0.05);
        for _ in 0..24 { if fits(solid, q, TALL) { break; } q.y += 0.6; }
        self.put(q);
    }
    /// Stands them on what they are in to the knees, if it can be stood on.
    fn up_onto(&mut self, solid: &Solid) -> bool {
        let Some(g) = solid.floor(self.pos, 1.0, 0.0).filter(|g| g.y > self.pos.y && fits(solid, self.pos.with_y(g.y), TALL - CROUCH)) else { return false };
        self.go.step = (self.go.step + g.y - self.pos.y).clamp(-0.4, 0.4);
        self.pos.y = g.y; self.vel = g.vel; self.go.base = g.vel; self.floor = Some(g.into());
        true
    }
    fn put(&mut self, p: Vec3) { self.pos = p; self.vel = Vec3::ZERO; self.floor = None; self.go.base = Vec3::ZERO; self.go.grace = COYOTE; }

    /// The body's limits, moved on: breath, cold, hunger, and the moment after a blow. `tick` does this.
    fn keep(&mut self, dt: f32, solid: &Solid, around: &Around, events: &mut Events) {
        self.ails.safe = (self.ails.safe - dt).max(0.0);
        let full = self.fit.breath.max(1.0);
        if around.creative { self.breath = full; self.warmth = 1.0; self.ails = Ails { safe: self.ails.safe, ..Ails::default() }; return; }
        if self.under {
            let eye = self.eye(); let was = self.breath;
            let depth = (solid.water.height(eye.x, eye.z) - eye.y).max(0.0);
            let rate = (1.0 + depth / 10.0) * (if self.fed <= 0.0 { 1.4 } else { 1.0 }) * (if self.ails.work { 1.35 } else { 1.0 }) * if self.warmth <= 0.0 { 1.3 } else { 1.0 };
            self.breath = (self.breath - rate * dt).max(0.0);
            if was > BREATH_LOW && self.breath <= BREATH_LOW { events.push(Event::Sound(Cue::Gasp, None, 0.6)); }
            if self.breath <= 0.0 {
                if self.ails.airless == 0.0 { events.push(Event::Sound(Cue::Gasp, None, 1.0)); }
                self.ails.airless += dt; self.hurt = self.hurt.max(0.35 + 0.5 * (self.ails.airless / GRACE).min(1.0));
                if self.ails.airless >= GRACE { self.ails.airless = 0.0; self.lose("Out of breath", events); self.breath = full * 0.35; }
            }
        } else {
            self.ails.airless = 0.0;
            self.breath += BREATH_BACK * (1.0 - 0.5 * around.rough.clamp(0.0, 1.0)) * dt;
        }
        self.breath = if self.breath.is_finite() { self.breath.min(full) } else { full };

        let cold = around.cold.clamp(0.0, 1.0);
        if self.wet && cold > 0.1 { self.warmth -= dt * cold / 70.0 / self.fit.warm.max(0.1); }
        else { self.warmth += dt / 25.0 * (1.0 - 0.6 * cold) * if around.fire { 3.0 } else { 1.0 }; }
        self.warmth = if self.warmth.is_finite() { self.warmth.clamp(0.0, 1.0) } else { 1.0 };
        if self.warmth < 0.35 && !self.ails.cold { self.ails.cold = true; events.push(Event::News("The cold is getting in: get out and warm up".into(), Tone::Bad)); }
        if self.warmth > 0.5 { self.ails.cold = false; }
        self.ails.frozen = if self.warmth <= 0.0 && self.wet { self.ails.frozen + dt } else { 0.0 };
        if self.ails.frozen > FREEZE { self.ails.frozen = 0.0; self.warmth = 0.4; self.lose("The cold", events); }

        let fed = self.fed - dt * 100.0 / crate::clock::day_length() * self.fit.hunger.max(0.0) * around.hunger.max(0.0);
        self.fed = if fed.is_finite() { fed.clamp(0.0, 100.0) } else { 100.0 };
        if self.fed < HUNGRY && !self.ails.hungry { self.ails.hungry = true; events.push(Event::News("Hungry: eat, or it costs a life".into(), Tone::Bad)); }
        if self.fed > HUNGRY + 5.0 { self.ails.hungry = false; }
        self.ails.starved = if self.fed <= 0.0 { self.ails.starved + dt } else { 0.0 };
        if self.ails.starved > STARVE { self.ails.starved = 0.0; self.fed = 50.0; self.lose("Hunger", events); }
    }
    /// A life goes, armour or no.
    fn lose(&mut self, why: &str, events: &mut Events) {
        self.hurt = 1.0; self.ails.safe = SAFE;
        events.push(Event::Sound(Cue::Hurt, None, 1.0));
        if self.lives > 0 { self.lives -= 1; events.push(Event::LostLife(why.into())); }
    }

    /// Takes what there is room for; how many went in.
    pub fn take(&mut self, i: Item, n: u16) -> u16 { let t = (n as u32).min(self.room()) as u16; self.bag.add(i, t); t }
    /// A blow: armour first. True if a life went (the caller says what took it). For a moment after one, no other lands.
    pub fn wound(&mut self, events: &mut Events) -> bool {
        if self.ails.safe > 0.0 { return false; }
        self.ails.safe = SAFE; self.hurt = 1.0;
        events.push(Event::Sound(Cue::Hurt, None, 1.0));
        if self.armour > 0 { self.armour -= 1; return false; }
        if self.lives == 0 { return false; }
        self.lives -= 1; true
    }
    /// At the helm and asleep the rest of the body stands still, but it still grows hungry, warms and gets its breath back.
    pub fn sit(&mut self, dt: f32, around: &Around) {
        self.wet = false; self.under = false; self.floor = None;
        let gone = dt * 100.0 / crate::clock::day_length() * self.fit.hunger.max(0.0) * around.hunger.max(0.0);
        // Never starved there: it stops short, and begins to tell once they get up.
        if !around.creative && gone.is_finite() { self.fed = (self.fed - gone).max(self.fed.min(1.0)); }
        self.breath = (self.breath + dt * 8.0).min(self.fit.breath);
        self.warmth = (self.warmth + dt * if around.cold > 0.4 { 0.01 } else { 0.03 }).min(1.0);
        self.ails.safe = (self.ails.safe - dt).max(0.0);
    }
    pub fn eat(&mut self, i: Item) -> bool { if i.food() > 0.0 && self.bag.take(i, 1) == 1 { self.fed = (self.fed + i.food() * self.fit.meal).min(100.0); true } else { false } }
}
#[cfg(test)]
mod tests;
