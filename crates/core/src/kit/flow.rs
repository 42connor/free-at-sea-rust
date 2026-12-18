//! What goes on by itself: floating, the day's power, water and food, rooms pumped dry, catches and crops piling up (economy.ts).
use super::{index::{RAIN_ROOF, Tally, foot, room_lift}, *};
use crate::{clock::day_length, event::{Cue, Event, Tone}, math::ease};

/// What one person uses in a day (blocks.ts NEEDS): m³ of water and kg of food.
pub const THIRST: f32 = 0.1;
pub const HUNGER: f32 = 1.8;
/// The sun, the wind and the rain (as `Air` counts them) on the average day, which a machine's day's figure is for.
const SUN: f32 = 0.35;
const WIND: f32 = 0.4;
const RAIN: f32 = 0.2;
/// What every base holds without a battery bank, kWh: enough for a few lamps through a night.
pub const PACK: f32 = 2.0;
/// Water a sump pump moves, m³ a second.
const PUMP: f32 = 2.0;
/// The larder's most, kg.
const LARDER: f32 = 60.0;
/// The lowest an overladen base goes: its decks this far under.
const AWASH: f32 = 0.35;
/// The most it leans, each way: metres up for a metre along.
const LEAN: f32 = 0.045;

impl Structure {
    /// What it weighs and what holds it up at its proper height, kg. With more of the first than the second it settles.
    pub fn load(&self) -> (f32, f32) { (self.ix().kg, self.lift_at(self.pos.y)) }
    fn lift_at(&self, base: f32) -> f32 {
        let ix = self.ix();
        ix.lift(base) + room_lift(ix.rooms.iter().map(|r| r.air(self.held(r.cell), base)).sum())
    }
    /// How far it settles under what it carries, metres.
    fn draught(&self) -> f32 {
        let (kg, up) = self.load();
        if kg <= up { return 0.2 * (kg / up.max(1.0)).powi(2); }
        let (mut a, mut b) = (0.0, (self.pos.y + AWASH).max(0.0));
        if self.lift_at(self.pos.y - b) < kg { return b; }
        for _ in 0..18 { let m = (a + b) / 2.0; if self.lift_at(self.pos.y - m) < kg { a = m; } else { b = m; } }
        b
    }
    /// Its place over the still water: the plane of the swell under it, as far as its own size lets it follow.
    fn ride(&mut self, dt: f32, water: Water, drift: Vec3, land: &Land) {
        let was = self.run.seen.then(|| self.root());
        (self.run.was, self.run.dt, self.run.seen) = (was, dt, true);
        if self.grounded { self.lift = 0.0; self.lean = [0.0; 2]; self.vel = Vec3::ZERO; return; }
        let ix = self.ix();
        let (a, b) = ix.bounds();
        let (mid, half) = ((a + b) / 2.0, ((b - a) / 2.0).max(Vec3::ONE));
        let turn = glam::Quat::from_rotation_y(-self.yaw);
        let mut pos = self.pos;
        if drift != Vec3::ZERO {
            // It does not drift up a beach.
            let to = pos + (drift * dt).with_y(0.0);
            let keel = self.pos.y + a.y - 0.4;
            let clear = [(0.0, 0.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].iter().all(|&(x, z)| { let p = to + turn * (mid + vec3(half.x * x, 0.0, half.z * z)); land.height(p.x, p.z) < keel });
            if clear { pos = to; }
        }
        let reach = half * 0.7;
        let at = |x: f32, z: f32| { let p = pos + turn * vec3(mid.x + x, 0.0, mid.z + z); water.moored(p.x, p.z).0 };
        let (e, w, s, n, c) = (at(reach.x, 0.0), at(-reach.x, 0.0), at(0.0, reach.z), at(0.0, -reach.z), at(0.0, 0.0));
        let height = (e + w + s + n + c) / 5.0;
        // Weight low down steadies it; weight to one side lays it over.
        let steady = 0.6 / (1.0 + ix.kg / 150_000.0) * if ix.heavy.y < ix.floats_at.y { 0.6 } else { 1.0 };
        let (kg, up) = self.load();
        let off = (ix.heavy - ix.floats_at) / half * 0.05 * (kg / up.max(1.0)).min(1.5);
        let lean = [(e - w) / (2.0 * reach.x) * steady - off.x, (s - n) / (2.0 * reach.z) * steady - off.z].map(|v| if v.is_finite() { v.clamp(-LEAN, LEAN) } else { 0.0 });
        let want = self.draught();
        let sink = if was.is_some() { self.run.sink + (want - self.run.sink) * ease(dt, 1.2) } else { want };
        let lift = height - lean[0] * mid.x - lean[1] * mid.z - sink;
        (self.pos, self.run.sink, self.lean) = (pos, sink, lean);
        if lift.is_finite() { self.lift = lift; }
        self.vel = self.vel_at(vec3(mid.x, 0.0, mid.z));
    }
    /// How a point of its own moves in the world, m/s.
    pub(super) fn vel_at(&self, q: Vec3) -> Vec3 {
        let Some(was) = self.run.was.filter(|_| self.run.dt > 1e-5) else { return Vec3::ZERO };
        let v = (self.root().transform_point3(q) - was.transform_point3(q)) / self.run.dt;
        if v.is_finite() { v.clamp_length_max(12.0) } else { Vec3::ZERO }
    }
}

impl Works {
    /// Floats, drifts (unless anchored), machines, drones, rooms pumped, crops and catches.
    pub fn tick(&mut self, dt: f32, water: Water, air: &Air, land: &Land, drift: Vec3, events: &mut Events) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.5) } else { 0.0 };
        let drift = if self.anchored || !drift.is_finite() { Vec3::ZERO } else { drift };
        for s in &mut self.list {
            // Parts changed by some other hand than these modules'.
            if s.run.at != s.rev || s.ix().count != s.parts.len() { s.run.ix = Default::default(); s.run.at = s.rev; }
            if s.ix().empty { continue; }
            s.ride(dt, water, drift, land);
            let (kg, up) = s.load();
            if !s.grounded && kg > up * 1.001 {
                if !s.run.warned { s.run.warned = true; events.push(Event::News("Too heavy for what floats it: the deck is settling. Add pontoons".into(), Tone::Bad)); }
            } else if kg < up * 0.95 { s.run.warned = false; }
        }
        self.sum();
        let t = self.tally();
        let good = |v: f32, or: f32| if v.is_finite() { v } else { or };
        let (sun, wind, rain, rough) = (good(air.sun, 0.0), good(air.wind, WIND), good(air.rain, 0.0), good(air.rough, 0.0));
        // ── Power ──
        let day = dt / day_length().max(1.0);
        let made = t.solar * (sun / SUN).clamp(0.0, 4.0) + t.wind * (wind / WIND).clamp(0.2, 2.5) + t.wave * (0.7 + rough).clamp(0.5, 2.0);
        self.charge = (good(self.charge, 0.0) + (made - t.draw) * day).clamp(0.0, PACK + t.bank);
        self.run.power = if t.draw <= 0.0 || self.charge > 1e-3 { 1.0 } else { (made / t.draw).clamp(0.0, 1.0) };
        let power = self.run.power;
        // ── Water and food ──
        let caught = t.roofs as f32 * RAIN_ROOF * (rain / RAIN).clamp(0.0, 5.0);
        self.fresh = (good(self.fresh, 0.0) + (caught + t.pumped * power - self.flow.thirst) * day).clamp(0.0, t.store);
        self.pantry = (good(self.pantry, 0.0) + (t.food_free + t.food_powered * power - HUNGER) * day).clamp(0.0, LARDER);
        let watered = if self.fresh > 0.0 { 1.0 } else { 0.4 };
        // ── Rooms, and what piles up ──
        for s in &mut self.list {
            let Some(ix) = s.run.ix.take() else { continue };
            for &c in ix.pumps.iter().filter(|_| power > 0.0) {
                let Some(room) = ix.room(c).and_then(|n| ix.rooms.get(n)) else { continue };
                let Some(k) = s.sea.iter().position(|x| x.0 == room.cell) else { continue };
                s.sea[k].1 -= PUMP * power * dt / (CELL * CELL * RISE);
                if s.sea[k].1 > 1e-3 { continue; }
                s.sea.remove(k);
                events.push(Event::DrainedRoom);
                events.push(Event::Sound(Cue::Pump, Some(s.root().transform_point3(foot(c))), 0.8));
                events.push(Event::News("The room is pumped dry".into(), Tone::Good));
            }
            for &n in &ix.stores {
                let Some(p) = s.parts.get_mut(n as usize) else { continue };
                let Some((_, each, most)) = table::yields(p.id) else { continue };
                let worth = table::worth(p.id, p.mark);
                let pace = worth * match p.id { PartId::Dredge => power, PartId::Bed => power * watered, PartId::Planter => 1.0 + 0.5 * rain.clamp(0.0, 1.0), _ => 1.0 };
                p.stock = (good(p.stock, 0.0) + each * pace * day).min(most * worth);
            }
            s.run.ix = ix.into();
        }
        self.fly(dt, land, events);
    }
    fn tally(&self) -> Tally {
        self.list.iter().map(|s| s.ix().tally).fold(Tally::default(), |a, b| Tally {
            solar: a.solar + b.solar, wind: a.wind + b.wind, wave: a.wave + b.wave, draw: a.draw + b.draw, pumped: a.pumped + b.pumped, food_free: a.food_free + b.food_free,
            food_powered: a.food_powered + b.food_powered, bank: a.bank + b.bank, store: a.store + b.store, roofs: a.roofs + b.roofs, beds: a.beds + b.beds, growing: a.growing + b.growing,
        })
    }
    /// The day's figures, from what stands now: what is made on the average day, so they hold still from hour to hour.
    pub(super) fn sum(&mut self) {
        let t = self.tally();
        let power = t.solar + t.wind + t.wave;
        let run = if t.draw > 0.0 { (power / t.draw).min(1.0) } else { 1.0 };
        let rain = if t.store > 0.0 { t.roofs as f32 * RAIN_ROOF } else { 0.0 };
        let (cells, machines) = self.measure();
        self.flow = Flow { power, draw: t.draw, bank: PACK + t.bank, water: rain + t.pumped * run, thirst: THIRST + 0.02 * t.growing as f32, food: t.food_free + t.food_powered * run, hunger: HUNGER, beds: t.beds, cells, machines };
    }
    fn measure(&self) -> (u32, u32) { self.list.iter().fold((0, 0), |a, s| (a.0 + s.ix().deck, a.1 + s.ix().machines)) }
    /// Cells of deck and machines at work, as one number.
    pub fn size(&self) -> u32 { let (a, b) = self.measure(); a + b }
    /// How much of the power asked for there is just now, 0 to 1.
    pub fn powered(&self) -> f32 { self.run.power }
    /// Lamps that are lit: where, and how far they reach. None without charge.
    pub fn lamps(&self) -> Vec<(Vec3, f32)> {
        if self.charge <= 0.0 && self.run.power < 0.5 { return vec![]; }
        self.list.iter().flat_map(|s| { let root = s.root(); s.ix().lamps.iter().map(move |l| (root.transform_point3(l.0), l.1)) }).collect()
    }
}
