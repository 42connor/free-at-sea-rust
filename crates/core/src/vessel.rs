//! Boats, the sub, hovercraft, aircraft and airships: what each is, how it is fuelled, and who may stand on it.
//! How they move is in `vessel/motion.rs`, their figures in `vessel/table.rs`. From helm.ts, fuel.ts and aero.ts.
use crate::{body::EYE, event::*, ids::*, input::Input, land::Land, math::*, solid::{Floor, On}, swell::Water};
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use serde::{Deserialize, Serialize};
mod balloon;
mod motion;
mod table;
mod wheels;
#[cfg(test)]
mod tests;
pub use balloon::aloft;
pub use wheels::{Car, WHEELS, car, dust};
pub use motion::point_of_sail;
use table::{FIGS, Fig};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drive { Electric, Liquid, Wind }
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub id: VesselId, pub name: &'static str, pub about: &'static str,
    /// Full speed m/s, length over all, beam of what is in the water, deck over the water.
    pub speed: f32, pub length: f32, pub beam: f32, pub deck: f32,
    /// Where the helm is (x ahead, y up, z right): the eye's place less a body's eye height, so a body put here sees
    /// from the true helm. For somebody seated it is under the cushion.
    pub seat: Vec3, pub drive: Drive,
    /// Litres or kWh held, and used a second flat out.
    pub tank: f32, pub burn: f32,
    pub sails: bool, pub dives: bool, pub flies: bool, pub floats: bool, pub hovers: bool,
    /// Metres over the still sea; for the ekranoplan, over whatever is under her.
    pub ceiling: f32,
    /// The tech that teaches her ("" for the skiff).
    pub plan: &'static str,
    /// Hull strength: how many metres down a sub's hull bears.
    pub holds: u8,
    /// Goes on wheels, over the land.
    pub rolls: bool,
    /// Where the hands hold what steers her, in her own space (x ahead, y up, z right): the left hand, then the right.
    pub grip: [Vec3; 2],
}
pub fn spec(id: VesselId) -> &'static Spec { &table::SPECS[id.n().min(table::SPECS.len() - 1)] }
fn fig(id: VesselId) -> &'static Fig { &FIGS[id.n().min(FIGS.len() - 1)] }

/// W alone is this much of the throttle; with Shift, all of it.
pub const CRUISE: f32 = 0.7;
/// The energy in a litre of bio-fuel against oil's.
pub const BIO_WORTH: f32 = 0.72;
/// A jerrycan, litres.
pub const CAN: f32 = 20.0;
/// Below this share of a tank the helm warns.
pub const LOW: f32 = 0.15;
/// kWh a second the raft's lead gives a battery beside it.
const SHORE: f32 = 0.1;
/// How near the raft counts as beside it.
const QUAY: f32 = 22.0;
/// How much deeper a strengthened hull goes.
const DEEP: f32 = 2.5;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vessel {
    pub id: VesselId, pub pos: Vec3, pub yaw: f32, pub pitch: f32, pub roll: f32, pub vel: Vec3,
    /// Way along the bow, and turning.
    pub speed: f32, pub turn: f32,
    /// 0..1 of the tank; the part of it that is bio-fuel.
    pub fuel: f32, pub bio: f32, pub moored: bool, pub airborne: bool, pub capsized: bool, pub hull: f32,
    /// Throttle -1..1, rudder -1..1, sail boom angle (+ to starboard), propeller phase: for drawing and sound.
    #[serde(skip)] pub throttle: f32, #[serde(skip)] pub rudder: f32, #[serde(skip)] pub boom: f32, #[serde(skip)] pub prop: f32,
    /// What the hand asks of climb or dive, eased, -1..1: for the stick, the planes and the burner's lever.
    #[serde(skip)] pub stick: f32,
    /// How far each road wheel stands up into its arch, metres (front right, front left, rear right, rear left).
    #[serde(skip)] pub susp: [f32; 4],
    /// A balloon's sandbags let go, and whether her anchor is out.
    #[serde(default)] pub bags: u8, #[serde(default)] pub anchor: bool,
    #[serde(skip)] st: State,
    /// (ENCHANT) What is cast on her, put here each step by the game: a multiplier or a flag for speed, hull harm, depth, wind and lift.
    #[serde(skip)] pub charm: crate::enchant::Charm,
}
/// What a hull is in the middle of: nothing that need be saved.
#[derive(Clone, Debug, Default)]
struct State {
    /// Sideways way, the shove a bump left, and the rise and fall.
    lat: f32, kick: Vec2, vy: f32,
    /// Seconds off the water, over a crest.
    air: f32,
    /// How near she is to going over, which way, and how long she has been.
    tipping: f32, over: f32, upset: f32,
    stall: bool, dead: bool, rowing: bool, aground: bool, home: bool,
    depth: f32, clear: f32, sail: &'static str, crack: f32, bumped: f32, flap: f32,
    said_low: bool, said_dry: bool, warn: &'static str,
    /// To be put in clear water before anything else.
    place: bool,
    /// On wheels: how deep she is flooded, how much her tyres are slipping, what she is on, and whether she lies still.
    sunk: f32, slip: f32, on: u8, still: bool, ground: Option<f32>,
    /// A balloon: how hot the air in her is, where her anchor bit, how long she has sat on the water.
    heat: f32, tether: Option<Vec2>, wet: f32,
}
impl Vessel {
    fn new(id: VesselId, pos: Vec3, yaw: f32) -> Self {
        Self { id, pos, yaw, pitch: 0.0, roll: 0.0, vel: Vec3::ZERO, speed: 0.0, turn: 0.0, fuel: 1.0, bio: 0.0, moored: true, airborne: false, capsized: false, hull: 1.0, throttle: 0.0, rudder: 0.0, boom: 0.0, prop: 0.0, stick: 0.0, susp: [0.0; 4], bags: 0, anchor: false, st: State { place: true, heat: 0.3, ..State::default() }, charm: Default::default() }
    }
    pub fn rotation(&self) -> Quat { Quat::from_rotation_y(-self.yaw) * Quat::from_rotation_z(self.pitch) * Quat::from_rotation_x(self.roll) }
    /// Seconds she has been off the water over a crest (0 on it).
    pub fn airtime(&self) -> f32 { self.st.air }
    /// Too slow to fly, and her nose falling.
    pub fn stalled(&self) -> bool { self.st.stall }
    /// The two ends of the line down her middle, drawn in by her half width, level.
    fn spine(&self) -> (Vec2, Vec2) {
        let g = fig(self.id); let f = ahead(self.yaw); let f = vec2(f.x, f.z); let c = vec2(self.pos.x, self.pos.z) + f * g.mid; let l = (g.half - g.hw).max(0.0);
        (c + f * l, c - f * l)
    }
    /// Litres of oil (or kWh) that what is left is worth.
    fn worth(&self) -> f32 { self.fuel * spec(self.id).tank * self.litre() }
    fn litre(&self) -> f32 { if spec(self.id).drive == Drive::Liquid { 1.0 - self.bio * (1.0 - BIO_WORTH) } else { 1.0 } }
    /// No number that is not one gets in, or out.
    fn mend(&mut self) {
        let ok = |v: &mut f32, lo: f32, hi: f32| *v = if v.is_finite() { v.clamp(lo, hi) } else { 0f32.clamp(lo, hi) };
        for v in [&mut self.pos.x, &mut self.pos.z] { ok(v, -1e6, 1e6); }
        ok(&mut self.pos.y, -2000.0, 3000.0);
        if !self.yaw.is_finite() { self.yaw = 0.0; } self.yaw = wrap(self.yaw);
        ok(&mut self.pitch, -1.5, 1.5); ok(&mut self.roll, -PI, PI); ok(&mut self.speed, -60.0, 200.0); ok(&mut self.turn, -4.0, 4.0);
        ok(&mut self.fuel, 0.0, 1.0); ok(&mut self.bio, 0.0, 1.0); ok(&mut self.hull, 0.0, 1.0); ok(&mut self.throttle, -1.0, 1.0); ok(&mut self.rudder, -1.0, 1.0); ok(&mut self.boom, -1.8, 1.8); ok(&mut self.prop, 0.0, TAU);
        if !self.vel.is_finite() { self.vel = Vec3::ZERO; }
        ok(&mut self.stick, -1.0, 1.0); for v in &mut self.susp { ok(v, -1.0, 1.0); } ok(&mut self.st.heat, 0.0, 1.5); ok(&mut self.st.sunk, 0.0, 5.0); ok(&mut self.st.slip, 0.0, 1.0);
        ok(&mut self.st.lat, -60.0, 60.0); ok(&mut self.st.vy, -60.0, 60.0); if !self.st.kick.is_finite() { self.st.kick = Vec2::ZERO; }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Fittings { pub engine: bool, pub ice_hull: bool, pub deep_hull: bool, pub trawl: bool, pub lamp: bool, pub arm: bool }
/// The air and sea about the boat that is steered. `sun` 0..1; `weed` the share of her way a hull keeps (1 is clear water).
pub struct Wind { pub wind: Vec2, pub rough: f32, pub sun: f32, pub current: Vec2, pub weed: f32, pub cold: f32 }
/// What the helm shows. `range_m` is at the cruise on what is in the tank: 0 under sail, whose range has no end.
#[derive(Clone, Debug, Default)]
pub struct Dials { pub name: String, pub knots: f32, pub heading: u32, pub point: &'static str, pub fuel: f32, pub range_m: f32, pub engine: String, pub altitude: f32, pub depth: f32, pub hull: f32, pub warn: String }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Fleet {
    pub boats: Vec<Vessel>,
    /// The raft's fuel tank, litres.
    pub oil: f32, pub bio: f32, pub cans: u8,
    /// Where boats were last called out: the raft's side, for charging and mending beside a base that stands on the ground.
    #[serde(default)] quay: Option<Vec3>,
    #[serde(skip)] sun: f32, #[serde(skip)] wind: Vec2,
    /// Trunks, rocks and ruins near the boat that is steered, and where she was when they were asked for.
    #[serde(skip)] posts: Vec<(Vec3, f32, f32)>, #[serde(skip)] posts_at: Option<Vec3>,
}

/// What every hull is moved against.
struct Sea<'a> { fit: Fittings, air: &'a Wind, water: Water, land: &'a Land, keep_off: &'a [(Vec3, f32)], posts: &'a [(Vec3, f32, f32)], quay: Option<Vec3>, decks: Decks<'a> }
/// What is built and may be driven or landed on: the highest floor at or under a point, no more than so far under it.
pub type Decks<'a> = &'a dyn Fn(Vec3, f32) -> Option<Floor>;

impl Fleet {
    /// The skiff, moored beside the raft.
    pub fn starter(beside: Vec3) -> Self { Self { boats: vec![Vessel::new(VesselId::Skiff, beside, 0.0)], bio: 60.0, quay: Some(beside), ..Self::default() } }

    /// Every boat, the one steered by `input` if any. `keep_off`: what hulls must not pass through besides the land (middle, radius).
    #[allow(clippy::too_many_arguments)]
    pub fn tick(&mut self, dt: f32, helm: Option<(u32, &Input)>, fit: Fittings, air: &Wind, water: Water, land: &Land, keep_off: &[(Vec3, f32)], events: &mut Events) {
        self.tick_on(dt, helm, fit, air, water, land, keep_off, &|_, _| None, events);
    }
    /// The same, with the decks of what is built: wheels and a basket stand on them, and ride with them.
    #[allow(clippy::too_many_arguments)]
    pub fn tick_on(&mut self, dt: f32, helm: Option<(u32, &Input)>, fit: Fittings, air: &Wind, water: Water, land: &Land, keep_off: &[(Vec3, f32)], decks: Decks, events: &mut Events) {
        if dt.is_nan() || dt <= 0.0 { return; }
        let dt = dt.min(0.25); let steps = (dt / 0.05).ceil().max(1.0); let h = dt / steps;
        let n0 = |v: f32, or: f32| if v.is_finite() { v } else { or }; let v0 = |v: Vec2, most: f32| if v.is_finite() { v.clamp_length_max(most) } else { Vec2::ZERO };
        let air = Wind { wind: v0(air.wind, 60.0), rough: n0(air.rough, 0.0).clamp(0.0, 1.0), sun: n0(air.sun, 0.0).clamp(0.0, 1.0), current: v0(air.current, 20.0), weed: n0(air.weed, 1.0).clamp(0.0, 1.0), cold: n0(air.cold, 0.0).clamp(0.0, 1.0) };
        self.sun = air.sun; self.wind = air.wind;
        // What stands in the way, asked for again only when she has gone some way: it is a search.
        if let Some(b) = helm.and_then(|(n, _)| self.boats.get(n as usize)) {
            let far = self.posts_at.is_none_or(|p| p.distance(b.pos) > 8.0);
            if far && b.pos.is_finite() { self.posts = if b.airborne { vec![] } else { land.posts(b.pos, fig(b.id).half + fig(b.id).mid + 18.0) }; self.posts_at = Some(b.pos); }
        } else { self.posts.clear(); self.posts_at = None; }
        let (posts, mut boats) = (std::mem::take(&mut self.posts), std::mem::take(&mut self.boats));
        let sea = Sea { fit, air: &air, water, land, keep_off, posts: &posts, quay: self.quay, decks };
        for b in &mut boats { b.mend(); }
        for n in 0..boats.len() { if spec(boats[n].id).rolls { if boats[n].st.place { wheels::place(&mut boats, n, &sea, events); } } else if boats[n].st.place || motion::stranded(&boats[n], land) { motion::place(&mut boats, n, &sea); } }
        for _ in 0..steps as u32 {
            for (n, b) in boats.iter_mut().enumerate() { motion::step(b, h, helm.filter(|x| x.0 as usize == n).map(|x| x.1), &sea, events); }
            motion::between(&mut boats, h, land, events);
        }
        for b in &mut boats { b.mend(); }
        self.posts = posts; self.boats = boats;
    }

    /// How far a point is from a hull's side, 0 on board.
    fn gap(b: &Vessel, p: Vec3) -> f32 {
        let g = fig(b.id); let (a, c) = b.spine(); let q = vec2(p.x, p.z); let flat = (q.distance(motion::nearest(a, c, q)) - g.hw).max(0.0);
        let up = (b.pos.y - g.draft - (p.y + 1.7)).max(p.y - (b.pos.y + g.tall)).max(0.0);
        flat.hypot(up)
    }
    /// The boat whose side is nearest, within `r`.
    pub fn near(&self, p: Vec3, r: f32) -> Option<u32> { self.boats.iter().enumerate().map(|(n, b)| (n as u32, Self::gap(b, p))).filter(|x| x.1 < r).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0) }

    /// The highest deck at or under `p`, no more than `down` under it.
    pub fn floor(&self, p: Vec3, down: f32) -> Option<Floor> {
        let mut best: Option<Floor> = None;
        for (n, b) in self.boats.iter().enumerate() {
            let (s, g) = (spec(b.id), fig(b.id)); let d = p - b.pos;
            if d.x.hypot(d.z) > s.length * 0.75 + 2.0 || d.y < -s.length || d.y > s.length + down { continue; }
            let q = b.rotation(); let up = q * Vec3::Y;
            let mut offer = |y: f32| if y <= p.y && p.y - y <= down && best.is_none_or(|f| y > f.y) {
                best = Some(Floor { y, on: On::Hull, vel: b.vel + vec3(-d.z, 0.0, d.x) * b.turn, of: n as u32 });
            };
            if b.capsized {
                // Keel up, she is a low hump to sit on.
                let l = Quat::from_rotation_y(b.yaw) * d;
                if l.x.abs() < g.half * 0.8 && l.z.abs() < g.hw * 0.7 { offer(b.pos.y + 0.35); }
                continue;
            }
            if up.y < 0.4 { continue; }
            let back = q.inverse();
            for k in g.decks {
                let y = (up.y * (b.pos.y) + up.dot(q * vec3(0.0, k.y, 0.0)) - up.x * d.x - up.z * d.z) / up.y;
                let l = back * vec3(d.x, y - b.pos.y, d.z);
                if l.x >= k.x0 && l.x <= k.x1 && l.z.abs() <= if k.bow { outline(l.x, k.x0, k.x1, k.w) } else { k.w } { offer(y); }
            }
        }
        best
    }
    /// How to move a body (its foot at `p`, radius `r`, height `h`) so it stands in no hull: to the nearest side, or down from under her keel.
    pub fn push(&self, p: Vec3, r: f32, h: f32) -> Vec3 {
        let mut out = Vec3::ZERO;
        for b in &self.boats {
            let g = fig(b.id); let d = p + out - b.pos;
            if d.x.hypot(d.z) > g.half + g.mid.abs() + r + 1.0 || d.y > g.tall + 1.0 || d.y + h < -g.draft - 1.0 { continue; }
            let turn = Quat::from_rotation_y(-b.yaw) * Quat::from_rotation_z(b.pitch.clamp(-0.7, 0.7)); let l = turn.inverse() * d; let mut m = Vec3::ZERO;
            // The hull itself, up to the lowest deck: over that she is stood on.
            let top = g.decks.iter().map(|k| k.y).fold(f32::INFINITY, f32::min); let top = if top.is_finite() { top } else { 0.5 };
            if !b.capsized && l.y < top - 0.35 && l.y + h > -g.draft {
                let x = l.x - g.mid; let w = outline(x, -g.half, g.half, g.hw) + r;
                if x.abs() < g.half + r && l.z.abs() < w {
                    let (side, end, under) = (w - l.z.abs(), g.half + r - x.abs(), l.y + h + g.draft);
                    if under < side && under < end { m.y -= under; } else if side <= end { m.z += side * l.z.signum(); } else { m.x += end * x.signum(); }
                }
            }
            if !b.capsized { for k in g.houses {
                let q = l + m;
                if q.y >= k.hi.y - 0.35 || q.y + h <= k.lo.y { continue; }
                let (cx, hx) = ((k.lo.x + k.hi.x) * 0.5, (k.hi.x - k.lo.x) * 0.5 + r); let hz = k.hi.z + r; let x = q.x - cx;
                if x.abs() < hx && q.z.abs() < hz { let (a, c) = (hx - x.abs(), hz - q.z.abs()); if c <= a { m.z += c * q.z.signum(); } else { m.x += a * x.signum(); } }
            } }
            out += turn * m;
        }
        if out.is_finite() { out } else { Vec3::ZERO }
    }

    /// The place of whoever is at the helm, and the hull's whole turn. A body stood here (its eye `EYE` over it) sees
    /// from the true helm however the hull is pitched; see `helm_eye` for that eye.
    pub fn seat(&self, n: u32) -> Option<(Vec3, Quat)> { let (eye, q) = self.helm_eye(n)?; Some((eye - Vec3::Y * EYE, q)) }
    /// The helm's eye in the world, and the hull's whole turn. Over she goes, and they cling to the keel.
    pub fn helm_eye(&self, n: u32) -> Option<(Vec3, Quat)> {
        let b = self.boats.get(n as usize)?; let q = b.rotation();
        if b.capsized { return Some((b.pos + Vec3::Y * 1.3, Quat::from_rotation_y(-b.yaw))); }
        Some((b.pos + q * (spec(b.id).seat + Vec3::Y * EYE), q))
    }

    /// How far what is in the tank takes her at the cruise, metres. 0 under sail; no more than 99 km is ever said.
    fn range(&self, b: &Vessel, fit: Fittings) -> f32 {
        let (s, g) = (spec(b.id), fig(b.id)); if s.drive == Drive::Wind { return 0.0; }
        let tuned = if motion::tuned(b.id, fit) { 1.2 } else { 1.0 };
        let net = motion::draw(s, g, CRUISE) * tuned - g.solar * self.sun;
        if net <= 1e-6 { return if b.fuel > 0.0 || g.solar > 0.0 { 99_000.0 } else { 0.0 }; }
        (b.worth() / net * s.speed * CRUISE * tuned).min(99_000.0)
    }
    pub fn dials(&self, n: u32, fit: Fittings) -> Option<Dials> {
        let b = self.boats.get(n as usize)?; let (s, st) = (spec(b.id), &b.st); let (heading, point) = bearing(ahead(b.yaw));
        let engine = if s.rolls { wheels::says(b).into() } else if b.id == VesselId::Balloon { balloon::says(b, self.wind) }
            else if b.capsized { "Keel up".into() }
            else if s.sails { if st.sail.is_empty() { "Under sail".into() } else { st.sail.to_string() } }
            else if st.rowing { if b.id == VesselId::Skiff { "Out oars".into() } else { "Paddling".into() } }
            else if st.dead { if s.drive == Drive::Electric { "Battery flat".into() } else { "Out of fuel".into() } }
            else if b.airborne && s.flies { if fig(b.id).cushion { "On the cushion".into() } else if st.stall { "Stalling".into() } else { "Flying".into() } }
            else if b.throttle.abs() < 0.03 { if st.home && s.drive == Drive::Electric && b.fuel < 0.999 { "Charging at home".into() } else if b.vel.length() > 0.6 { "Coasting".into() } else { "Stopped".into() } }
            else if b.throttle < 0.0 { "Astern".into() }
            else if fig(b.id).planes && !b.airborne && b.speed > motion::plane_speed(s, fig(b.id)) { "On the plane".into() }
            else { format!("Ahead {:.0}%", b.throttle * 100.0) };
        let warn = if !st.warn.is_empty() { st.warn } else if s.drive != Drive::Wind && b.fuel <= 0.001 { if s.drive == Drive::Electric { "The battery is flat" } else { "Out of fuel" } }
            else if s.drive != Drive::Wind && b.fuel < LOW { if s.drive == Drive::Electric { "Battery low" } else { "Fuel low" } } else if b.hull < 0.3 { if s.rolls { "She is badly knocked about: leave her by your raft and she mends" } else { "Her hull is badly hurt: lie beside your raft and she mends" } } else { "" };
        Some(Dials { name: s.name.into(), knots: vec2(b.vel.x, b.vel.z).length() * 1.944, heading, point, fuel: if s.drive == Drive::Wind { 1.0 } else { b.fuel }, range_m: self.range(b, fit), engine, altitude: if b.airborne { st.clear.max(0.0) } else { 0.0 }, depth: st.depth, hull: b.hull, warn: warn.into() })
    }

    /// Puts a boat out beside the raft (the one there of that kind, or a new one). It is in clear water from the next step on.
    pub fn call(&mut self, id: VesselId, beside: Vec3) -> u32 {
        let beside = if beside.is_finite() { beside.with_y(0.0) } else { self.quay.unwrap_or(Vec3::ZERO) };
        self.quay = Some(beside);
        if let Some(n) = self.boats.iter().position(|b| b.id == id) {
            let b = &mut self.boats[n]; let (fuel, bio, hull, yaw) = (b.fuel, b.bio, b.hull, b.yaw);
            *b = Vessel { fuel, bio, hull, ..Vessel::new(id, beside, yaw) }; self.posts_at = None;
            return n as u32;
        }
        self.boats.push(Vessel::new(id, beside, 0.0)); self.boats.len() as u32 - 1
    }
    /// Fills from the raft's tank, or from a can; litres moved. Nothing for a battery or a sail.
    pub fn refuel(&mut self, n: u32, at_raft: bool) -> f32 {
        let Some(b) = self.boats.get_mut(n as usize) else { return 0.0 }; let s = spec(b.id);
        if s.drive != Drive::Liquid { return 0.0; }
        let has = b.fuel * s.tank; let room = s.tank - has; if room < 1.0 { return 0.0; }
        let (mut oil, mut bio) = (0.0, 0.0);
        if at_raft { oil = self.oil.clamp(0.0, room); bio = self.bio.clamp(0.0, room - oil); self.oil -= oil; self.bio -= bio; }
        if oil + bio < 0.5 && self.cans > 0 { self.cans -= 1; oil += room.min(CAN); }
        let got = oil + bio; if got <= 0.0 { return 0.0; }
        b.bio = ((has * b.bio + bio) / (has + got)).clamp(0.0, 1.0); b.fuel = ((has + got) / s.tank).min(1.0);
        b.st.said_low = false; b.st.said_dry = false; b.st.dead = false;
        got
    }
}
impl Fleet {
    /// Headlamps and a burner's glow: where, and how far each throws its light.
    pub fn lamps(&self, night: f32) -> Vec<(Vec3, f32)> {
        let mut l = vec![];
        for b in &self.boats {
            let s = spec(b.id);
            if s.rolls && night > 0.05 && !b.moored && !b.capsized && b.st.sunk < 0.6 { let q = b.rotation(); for z in [-0.3, 0.3] { l.push((b.pos + q * vec3(s.length * 0.5 + 5.0, 1.0, z * s.beam), 26.0)); } }
            if b.id == VesselId::Balloon && b.throttle > 0.1 { l.push((b.pos + Vec3::Y * 3.2, 8.0 + 10.0 * b.throttle)); }
        }
        l
    }
    /// Whether a wagon that carries the store stands within reach: what is stowed aboard her goes home with her.
    pub fn store_near(&self, p: Vec3) -> bool { self.boats.iter().any(|b| matches!(b.id, VesselId::Rover | VesselId::Truck) && !b.capsized && Self::gap(b, p) < 4.0) }
    /// What else may be done at this helm: the press, and what it is called just now.
    pub fn asks(&self, n: u32) -> Vec<(crate::input::Act, String)> {
        use crate::input::Act; let Some(b) = self.boats.get(n as usize) else { return vec![] }; let mut v = vec![];
        if b.id == VesselId::Balloon {
            v.push((Act::Grab, if b.anchor { "Haul in the anchor".to_string() } else { "Let go the anchor".to_string() }));
            if b.bags < balloon::BAGS { v.push((Act::Make, format!("Drop a sandbag ({} left)", balloon::BAGS - b.bags))); }
        }
        if spec(b.id).rolls && b.st.sunk > 0.3 { v.push((Act::Tow, "Winch her ashore".to_string())); }
        v
    }
    /// One of those presses: what to say of it, if it did anything.
    pub fn press(&mut self, n: u32, a: crate::input::Act, events: &mut Events) -> Option<(&'static str, Tone)> {
        use crate::input::Act; let b = self.boats.get_mut(n as usize)?;
        match (a, b.id) {
            (Act::Grab, VesselId::Balloon) => { b.anchor = !b.anchor; b.st.tether = None; events.push(Event::Sound(Cue::Click, Some(b.pos), 0.6)); Some(if b.anchor { ("Anchor away: she will hold when it bites", Tone::Plain) } else { ("Anchor aboard", Tone::Plain) }) }
            (Act::Make, VesselId::Balloon) if b.bags < balloon::BAGS => { b.bags += 1; events.push(Event::Sound(Cue::Take, Some(b.pos), 0.5)); if b.airborne { events.push(Event::Burst(b.pos - Vec3::Y * 0.4, vec3(0.76, 0.66, 0.42), 10)); } Some(("A sandbag gone: she is lighter", Tone::Good)) }
            (Act::Tow, _) if spec(b.id).rolls => { b.st.place = true; b.st.sunk = 0.0; b.fuel = b.fuel.max(0.1); b.capsized = false; b.speed = 0.0; self.posts_at = None; Some(("Winched out", Tone::Good)) }
            _ => None,
        }
    }
}
/// Half the width of a hull seen from above, at `x` between its ends: full to a little past the middle, then drawn in to the bow.
fn outline(x: f32, x0: f32, x1: f32, w: f32) -> f32 {
    let t = ((x - x0) / (x1 - x0).max(1e-3)).clamp(0.0, 1.0);
    if t < 0.62 { w * lerp(0.86, 1.0, t / 0.62) } else { let u = (t - 0.62) / 0.38; w * (1.0 - u * u).max(0.0).sqrt() }
}
