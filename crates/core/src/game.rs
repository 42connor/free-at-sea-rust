//! The game: everything that is, moved on together. Each system keeps its own rules in its own module; this is only where
//! they meet: what the hand is on, what a press does, who is told of what happened.
use crate::{body::*, clock::Clock, event::*, ids::*, input::*, items::*, kit::{self, BarSlot, Ghost, Works}, land::{Find, Land}, life::{Blow, Life, Prey, Scene}, math::*, myth::Myths, progress::Progress, seas::{self, Atlas, Climate}, solid::{On, Solid}, swell::Water, vessel::{self, Fleet, Wind}, view::*, village::{Look, Talk, Villages}, weather::{Kind, Weather}};
use glam::{Vec2, Vec3, vec2, vec3};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};

pub const SAVE_VERSION: u32 = 1;
/// The longest step anything is moved on by.
pub const STEP: f32 = 1.0 / 30.0;
/// How far a hand reaches, and how far a part can be set from.
pub const REACH: f32 = 2.6;
pub const BUILD_REACH: f32 = 14.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Save {
    pub version: u32, pub world: NewWorld, pub clock: Clock, pub weather: Weather, pub time: f64, pub works: Works, pub body: Body, pub fleet: Fleet, pub villages: Villages, pub progress: Progress,
    pub digs: Vec<crate::land::Dig>, /// Finds taken, with the day and moment they come back.
    pub taken: Vec<(u64, f32)>, pub bar: [Option<BarSlot>; 9], pub planted: Vec<Plant>, pub fires: Vec<(Vec3, f32)>, pub waypoint: Option<[f32; 2]>, pub played: f64, /// Legends met, and seen through.
    #[serde(default)] pub legends: (Vec<MythId>, Vec<MythId>),
    /// How hard it was before Creative was turned on.
    #[serde(default)] pub before: Option<Difficulty>,
    /// The smelters' loads and what has been made at the benches (make.rs).
    #[serde(default)] pub make: crate::make::Making,
    /// Shots in the world, and what is alight (fight.rs, fire.rs).
    #[serde(default)] pub fight: crate::fight::Fight, #[serde(default)] pub blaze: crate::fire::Blaze,
    /// What commands have switched on (command.rs).
    #[serde(default)] pub cheats: crate::command::Cheats,
    /// Growth taken off the land, with the moment each grows back (land/reap.rs).
    #[serde(default)] pub reaped: Vec<(u64, f32)>,
    /// Spells known, what is enchanted, chests opened (enchant.rs).
    #[serde(default)] pub charms: crate::enchant::Charms,
    /// Bosses slain, heard of, and the one awake (boss.rs).
    #[serde(default)] pub bosses: crate::boss::Bosses,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plant { pub pos: Vec3, pub grown: f32, pub under: bool, pub kind: u8 }

/// What the hand is on.
#[derive(Clone, Debug)]
pub enum Target { Find(Find), Person(u32), Boat(u32), Part(u32, usize, PartId), Ground(Vec3, Vec3), Water(Vec3), /// (LAND) Something that grows or stands and can be worked: a tree, a bush, a boulder (land/reap.rs).
    Growth(crate::land::Grown) }

pub struct Game {
    /// How hard it was before Creative was turned on, to go back to.
    pub before: Option<Difficulty>,
    /// Smelters and what the benches have made (make.rs).
    pub make: crate::make::Making,
    /// Striking and shots (fight.rs); what is alight (fire.rs).
    pub fight: crate::fight::Fight, pub blaze: crate::fire::Blaze,
    /// What commands have switched on (command.rs).
    pub cheats: crate::command::Cheats,
    /// Spells known, what is enchanted, chests opened (enchant.rs).
    pub charms: crate::enchant::Charms,
    /// The eight that can be fought (boss.rs).
    pub bosses: crate::boss::Bosses,
    /// What floats by: planks, crates, drums. Never saved; there is always more.
    pub drift: Vec<Find>, drift_count: u64,
    pub world: NewWorld, pub atlas: Arc<Atlas>, pub land: Land, pub works: Works, pub body: Body, pub fleet: Fleet, pub life: Life, pub myths: Myths, pub villages: Villages, pub progress: Progress,
    pub clock: Clock, pub weather: Weather, pub climate: Climate, pub sea: SeaId, /// The swell's clock, seconds.
    pub time: f64, pub played: f64,
    pub bar: [Option<BarSlot>; 9], pub at: i8, pub turn: u8, pub pass: bool, pub ghost: Option<Ghost>, pub target: Option<Target>,
    pub finds: HashMap<(i32, i32), Vec<Find>>, pub taken: HashMap<u64, f32>, pub planted: Vec<Plant>, pub fires: Vec<(Vec3, f32)>,
    /// The work of the hand on what it is on: 0..1.
    pub work: f32, pub scope: f32, pub scope_power: f32, pub third: bool, pub talk: Option<Talk>, pub waypoint: Option<[f32; 2]>,
    /// What happened since it was last drained by whoever makes sounds and pictures of it.
    pub events: Events, seen: Events, pub rng: Rng, depth_best: f32, strike_wait: f32, net_wait: f32, place_wait: f32, shade: f32, pub dead: f32, was_ashore: bool, size_mark: u32, afloat_night: bool,
}

impl Game {
    pub fn surveyed(world: &NewWorld) -> Land { Land::new(Arc::new(Atlas::new(hash_str(&world.seed), world.sea)), vec![]) }
    pub fn new(world: NewWorld) -> Self {
        let land = Self::surveyed(&world);
        let sites = land.sites();
        let at = sites[(world.site as usize).min(sites.len() - 1)].pos;
        let yaw = yaw_of(-at) + 0.4;
        let works = Works::starter(at, yaw);
        let deck = at + Vec3::Y * (kit::DECK_Y + 0.05);
        let mut body = Body::new(deck); body.yaw = yaw; body.fit = Progress::default().fit(world.difficulty); body.lives = body.fit.lives; body.breath = body.fit.breath;
        let fleet = Fleet::starter(at + vec3(-yaw.sin(), 0.0, yaw.cos()) * 6.0);
        let mut villages = Villages::default(); villages.plan(&land.atlas, &land);
        let seed = land.atlas.seed;
        let mut progress = Progress::default(); progress.seas = vec![world.sea];
        let bar = [PartId::Floor, PartId::Wall, PartId::Window, PartId::Door, PartId::Rail, PartId::Roof, PartId::Stair, PartId::Float, PartId::Lamp].map(|id| Some(BarSlot { id, style: 0, paint: 0 }));
        let mut g = Self::assemble(world, land, works, body, fleet, villages, progress, Clock::default(), Weather::new(seed), 0.0, 0.0, bar); g.refit(); g
    }
    #[allow(clippy::too_many_arguments)]
    fn assemble(world: NewWorld, land: Land, works: Works, body: Body, fleet: Fleet, villages: Villages, progress: Progress, clock: Clock, weather: Weather, time: f64, played: f64, bar: [Option<BarSlot>; 9]) -> Self {
        let seed = land.atlas.seed; let sea = land.atlas.at(body.pos.x, body.pos.z); let climate = land.atlas.climate(body.pos.x, body.pos.z, clock.night());
        Self { drift: vec![], drift_count: 0, before: None, charms: Default::default(), bosses: Default::default(),make: Default::default(), fight: Default::default(), blaze: Default::default(), cheats: Default::default(),atlas: land.atlas.clone(), world, land, works, body, fleet, life: Life::new(seed), myths: Myths::new(seed), villages, progress, clock, weather, climate, sea, time, played, bar, at: -1, turn: 0, pass: false, ghost: None, target: None, finds: HashMap::new(), taken: HashMap::new(), planted: vec![], fires: vec![], work: 0.0, scope: 0.0, scope_power: 8.0, third: false, talk: None, waypoint: None, events: vec![], seen: vec![], rng: Rng::new(seed ^ 0xfa5), depth_best: 0.0, strike_wait: 0.0, net_wait: 0.0, place_wait: 0.0, shade: 0.0, dead: 0.0, was_ashore: false, size_mark: 0, afloat_night: true }
    }
    pub fn save(&self) -> Save { Save { version: SAVE_VERSION, charms: self.charms.clone(),fight: self.fight.clone(), blaze: self.blaze.clone(), world: self.world.clone(), clock: self.clock, weather: self.weather.clone(), time: self.time, works: self.works.clone(), body: self.body.clone(), fleet: self.fleet.clone(), villages: self.villages.clone(), progress: self.progress.clone(), digs: self.land.digs.clone(), taken: self.taken.iter().map(|(&a, &b)| (a, b)).collect(), bar: self.bar, planted: self.planted.clone(), fires: self.fires.clone(), waypoint: self.waypoint, played: self.played, legends: self.myths.remember(), before: self.before, bosses: self.bosses.clone(), make: self.make.clone(), cheats: self.cheats.clone(), reaped: self.land.reaped()} }
    pub fn load(s: Save) -> Self {
        let atlas = Arc::new(Atlas::new(hash_str(&s.world.seed), s.world.sea));
        let land = Land::new(atlas, s.digs); let mut villages = s.villages; villages.plan(&land.atlas, &land);
        let mut g = Self::assemble(s.world, land, s.works, s.body, s.fleet, villages, s.progress, s.clock, s.weather, s.time, s.played, s.bar);
        g.charms = s.charms; g.taken = s.taken.into_iter().collect(); g.planted = s.planted; g.fires = s.fires; g.fight = s.fight; g.blaze = s.blaze; g.waypoint = s.waypoint; g.myths.recall(s.legends); g.before = s.before; g.bosses = s.bosses; g.make = s.make; g.cheats = s.cheats; g.land.reap_all(s.reaped); g.refit(); g.size_mark = g.works.size(); g
    }
    pub fn creative(&self) -> bool { self.world.difficulty == Difficulty::Creative }
    pub fn water(&self) -> Water { Water { t: self.time as f32, calm: self.climate.calm * (1.0 + 2.6 * self.weather.rough) } }
    pub fn solid(&self) -> Solid<'_> { Solid { land: &self.land, works: &self.works, fleet: &self.fleet, villages: &self.villages, water: self.water(), isle: Some(&self.myths) } }
    pub fn light(&self) -> seas::Light { seas::light_at(self.clock.at, &self.climate, self.weather.overcast) }
    pub fn home(&self) -> Vec3 { self.works.home().map_or(Vec3::ZERO, |s| s.pos) }
    pub fn near_home(&self) -> bool { self.home().distance(self.body.pos) < 45.0 }
    pub fn helm(&self) -> Option<u32> { if let Mode::Helm(n) = self.body.mode { Some(n) } else { None } }
    fn refit(&mut self) { self.works.fit = self.progress.drones(); let armour = self.body.fit.armour; self.body.fit = self.progress.fit(self.world.difficulty); self.make.fit(&mut self.body.fit); crate::enchant::fit(&self.charms, &mut self.body); if self.body.fit.armour > armour { self.body.armour = self.body.fit.armour; } }
    fn say(&mut self, t: impl Into<String>, tone: Tone) { self.events.push(Event::News(t.into(), tone)); }
    fn deny(&mut self, t: impl Into<String>) { self.events.push(Event::Sound(Cue::Deny, None, 0.5)); self.say(t, Tone::Bad); }
    /// Lamps, fires and what is held: what lights the water and keeps the Gaunts off.
    pub fn lights(&self) -> Vec<(Vec3, f32)> {
        let mut l = if self.clock.night() > 0.05 { let mut l = self.works.lamps(); l.extend(self.villages.lamps(self.body.pos)); l } else { vec![] };
        l.extend(self.fires.iter().map(|f| (f.0 + Vec3::Y * 0.5, 14.0 * (f.1 / 15.0).clamp(0.5, 1.0)))); l.extend(self.blaze.lights()); l.extend(self.fleet.lamps(self.clock.night()));
        if let Some(r) = self.held_light() { l.push((self.body.eye() + self.body.look() * 0.5, r)); }
        l.extend(self.make.glows(&self.works, self.clock.night()));
        if let Some(r) = self.cheats.glow() { l.push((self.body.eye(), r)); }
        l.extend(self.charms.wards.iter().copied());
        l
    }
    pub fn held_light(&self) -> Option<f32> { if let Some(r) = self.charms.tool(self.body.tool).glow().filter(|_| self.at < 0) { return Some(r); } if !self.body.lit { return None; } match self.body.tool { Tool::Torch if self.body.torch > 0.0 => Some(7.0 * (self.body.torch / 12.0).clamp(0.5, 1.0)), Tool::Lamp if self.body.lamp > 0.0 => Some(self.make.light(Tool::Lamp, 11.0)), _ => None } }

    /// Moves everything on by `dt` (a frame), in steps.
    pub fn tick(&mut self, dt: f32, input: &Input) { let dt = dt.min(0.25) * self.bosses.pace(); let n = (dt / STEP).ceil().max(1.0); for _ in 0..n as u32 { self.step(dt / n, input); } }

    fn step(&mut self, dt: f32, input: &Input) {
        self.time += dt as f64; self.played += dt as f64;
        let mut ev: Events = std::mem::take(&mut self.seen);
        let heard = ev.clone(); ev.clear();
        let p = self.body.pos;
        // ── The world ──
        if self.clock.tick(dt * if self.body.mode == Mode::Asleep { 30.0 } else { 1.0 }) { self.dawned(&mut ev); }
        self.climate = self.atlas.climate(p.x, p.z, self.clock.night()); self.sea = self.atlas.at(p.x, p.z);
        self.weather.tick(dt, self.climate.storms, self.atlas.held_weather(p.x, p.z));
        if let Some(far) = self.weather.struck { ev.push(Event::Sound(Cue::Thunder, None, (1.0 - far / 4500.0).clamp(0.15, 1.0)));
            // A squall breaks close by: light things left in the open may go. Only where the player is there to see it.
            if far < 1600.0 && self.weather.rough > 0.6 && self.near_home() && matches!(self.world.difficulty, Difficulty::Medium | Difficulty::Hard) {
                let broke = self.works.batter(self.weather.rough * if self.world.difficulty == Difficulty::Hard { 0.5 } else { 0.25 }, &mut self.rng);
                if broke > 0 { ev.push(Event::Sound(Cue::Crack, Some(self.home()), 0.9)); ev.push(Event::Shake(0.5)); ev.push(Event::News(if broke == 1 { "The storm has carried something off the raft".into() } else { format!("The storm has carried {broke} things off the raft") }, Tone::Bad)); }
            } }
        if let Some(id) = self.atlas.entered(p.x, p.z, &self.progress.seas, self.clock.night(), self.clock.full_moon()) { self.progress.seas.push(id); let s = seas::spec(id); ev.push(Event::EnteredSea(id)); ev.push(Event::Banner(s.label.into(), s.land.into())); ev.push(Event::Sound(Cue::Discover, None, 1.0)); }
        let water = self.water(); let night = self.clock.night(); let sun = self.light().sun_dir.y.max(0.0) * (1.0 - night) * (1.0 - 0.6 * self.weather.overcast) * self.climate.light;
        let current = self.atlas.current(p.x, p.z);
        self.works.tick(dt, water, &kit::Air { wind: 0.25 + self.weather.rough, sun, rain: self.weather.rain, rough: self.weather.rough, night }, &self.land, Vec3::ZERO, &mut ev);
        self.smelt(dt * if self.body.mode == Mode::Asleep { 30.0 } else { 1.0 }, &mut ev);
        // ── Boats ──
        let held = matches!(self.body.mode, Mode::Helm(_)); let helm = self.helm();
        let around: Vec<(Vec3, f32)> = self.works.list.iter().flat_map(|s| { let m = s.root(); s.parts.iter().map(move |q| (m.transform_point3(vec3((q.cell.x as f32 + 0.5) * kit::CELL, q.cell.y as f32 * kit::RISE, (q.cell.z as f32 + 0.5) * kit::CELL)), 1.0)).filter(|c| c.0.y > -1.5 && c.0.y < 2.0) }).collect();
        let wind = Wind { wind: self.weather.wind(), rough: self.weather.rough, sun, current, weed: self.atlas.weed(p.x, p.z), cold: self.climate.cold };
        let quiet = Input::default(); let drive = helm.map(|n| (n, if self.talk.is_some() { &quiet } else { input }));
        { let works = &self.works; self.fleet.tick_on(dt, drive, self.progress.fittings(), &wind, water, &self.land, &around, &|p, d| works.floor(p, d), &mut ev); }
        // ── The body ──
        let fire = self.make.warm(&self.works, p, self.clock.night()) || self.fires.iter().any(|f| f.0.distance(p) < 5.0);
        let env = Around { rough: self.weather.rough, cold: self.climate.cold, night, creative: self.creative(), hunger: match self.world.difficulty { Difficulty::Easy => 0.6, Difficulty::Hard => 1.3, _ => 1.0 }, fire };
        let lives = self.body.lives;
        if let Some(n) = helm { self.body.yaw = input.yaw; self.body.pitch = input.pitch; if let Some((seat, _)) = self.fleet.seat(n) { self.body.pos = seat; self.body.vel = self.fleet.boats[n as usize].vel; } }
        {
            let solid = Solid { land: &self.land, works: &self.works, fleet: &self.fleet, villages: &self.villages, water, isle: None };
            let stood = Solid { isle: Some(&self.myths), ..solid };
            if !held && self.body.mode != Mode::Asleep { self.body.tick(dt, if self.talk.is_some() { &quiet } else { input }, &stood, &env, &mut ev); } else { self.body.sit(dt * if self.body.mode == Mode::Asleep { 30.0 } else { 1.0 }, &env); }
            // ── Life ──
            self.life.arm(self.progress.knows("spear"), self.progress.knows("knife"));
            let ashore = matches!(self.body.floor, Some(f) if f.on == On::Ground) && self.body.pos.y > 0.3;
            let prey = Prey { pos: self.body.pos, eye: self.body.eye(), look: self.body.look(), vel: self.body.vel, swimming: self.body.wet && !held, under: self.body.under, ashore, aboard: held, light: self.held_light().unwrap_or(0.0), bleeding: self.body.hurt > 0.2, creative: self.creative(), shark: match self.world.difficulty { Difficulty::Easy => 0.6, Difficulty::Hard => 1.3, _ => 1.0 } * self.charms.shark(self.body.pos) };
            let lights = self.lights(); let shelters: Vec<Vec3> = self.works.list.iter().map(|s| s.pos - Vec3::Y * 2.0).chain(self.planted.iter().filter(|q| q.under).map(|q| q.pos)).collect();
            let scene = Scene { night, time: self.time as f32, climate: self.climate, sea: self.sea, rough: self.weather.rough, lights: &lights, shelters: &shelters };
            if let Some(b) = self.life.tick(dt, &prey, &scene, &solid, &mut ev) { let was = (self.body.lives, self.body.armour); let lost = !self.creative() && self.body.wound(&mut ev); if was != (self.body.lives, self.body.armour) { ev.push(Event::Shake(0.8)); ev.push(Event::Sound(Cue::Bite, None, 1.0)); } if lost { ev.push(Event::LostLife(match b { Blow::Shark => "A shark", Blow::Gaunt => "The Gaunts", Blow::Beast(_) => "A wild animal" }.into())); } }
            let at = helm.and_then(|n| self.fleet.boats.get(n as usize)).map(|b| (b.pos, b.vel));
            let (shove, struck) = self.myths.tick(dt, &prey, at, &scene, self.weather.kind == Kind::Storm, self.clock.full_moon(), &solid, &mut ev);
            if let Some(b) = helm.and_then(|n| self.fleet.boats.get_mut(n as usize)) { b.pos += shove * dt; if struck { b.hull -= 0.15; ev.push(Event::Shake(1.0)); ev.push(Event::Sound(Cue::Hull, None, 1.0)); } }
            if ashore != self.was_ashore { self.was_ashore = ashore; if ashore { ev.push(Event::Ashore); } else if !self.clock.is_dark() { ev.push(Event::AfloatByDark); } }
            if ashore && self.clock.is_dark() { self.afloat_night = false; }
        }
        self.cheat_step(dt, input, &mut ev); // what commands have switched on (command.rs)
        // What hunted animals gave goes in the bag.
        while let Some((i, n, at)) = self.life.spoils.pop() { self.got(i, n, at, &mut ev); }
        self.tick_bosses(dt, &mut ev); // the eight that can be fought (boss.rs)
        // Holding a dolphin: the arm is at the fin, and goes where it goes.
        if self.body.mode == Mode::Tow { if let Some((fin, v)) = self.life.tow() { let to = fin - Vec3::Y * (TALL * 0.72) - self.body.pos; self.body.pos += to * ease(dt, 0.12); self.body.vel = v; } else { self.body.mode = Mode::Swim; } }
        crate::fight::fly(self, dt, &mut ev); crate::fire::tick(self, dt, &mut ev);
        if self.body.lives < lives && self.body.lives == 0 { self.drowned(&mut ev); }
        self.body.hurt = (self.body.hurt - dt * 0.8).max(0.0); self.body.swing = (self.body.swing - dt * 2.8).max(0.0);
        let depth = -self.body.eye().y; if self.body.under && depth > self.depth_best { if depth.floor() > self.depth_best.floor() { ev.push(Event::Depth(depth)); } self.depth_best = depth; }
        if self.land.in_cave(self.body.eye()) { ev.push(Event::InCave); }
        if self.body.lit { match self.body.tool { Tool::Torch => { self.body.torch -= dt * if self.weather.rain > 0.3 { 1.6 } else { 1.0 }; if self.body.wet || self.body.torch <= 0.0 { self.body.lit = false; if self.body.torch <= 0.0 { ev.push(Event::News("The torch is burnt out".into(), Tone::Bad)); } } } Tool::Lamp => { self.body.lamp -= dt; if self.body.lamp <= 0.0 { self.body.lit = false; } } _ => self.body.lit = false } }
        for f in &mut self.fires { f.1 -= dt; } self.fires.retain(|f| f.1 > 0.0);
        for q in &mut self.planted { q.grown = (q.grown + dt / 600.0 * self.climate.crops).min(1.0); }
        // Sleep ends at dawn, or when something is wrong.
        if self.body.mode == Mode::Asleep && (self.clock.at > DAWN_WAKE && self.clock.at < 0.99 || self.clock.at < 0.4) { self.body.mode = Mode::Foot; ev.push(Event::Slept); ev.push(Event::Fade(String::new(), 0.6)); }
        // ── The hand ──
        self.strike_wait = (self.strike_wait - dt).max(0.0); self.net_wait = (self.net_wait - dt).max(0.0); self.place_wait = (self.place_wait - dt).max(0.0);
        self.land.tick(self.body.pos); self.land.regrow(self.played as f32); self.gather_near(); self.float_by(dt); self.aim(); self.hand(dt, input, &mut ev); crate::enchant::step(self, dt, input, &mut ev);
        self.scope += ((if input.telescope && self.progress.tools().contains(&Tool::Telescope) { 1.0 } else { 0.0 }) - self.scope) * ease(dt, 0.09);
        if let Some((s, far)) = self.life.seen(self.body.eye(), self.body.look(), if self.scope > 0.8 { 420.0 } else { 26.0 }, if self.scope > 0.8 { 0.05 } else { 0.35 }) { let _ = far; if !self.progress.species.contains(&s) && s != Species::Gaunt { ev.push(Event::SawSpecies(s)); } }
        // ── Who is told ──
        let size = self.works.size(); if size > self.size_mark { self.size_mark = size; ev.push(Event::SizeReached(size)); }
        let mut more = vec![]; let mut told = heard; told.extend(ev.iter().cloned());
        self.villages.watch(&self.body.bag);
        self.villages.tick(dt, &self.clock, self.body.pos, water, &told, &mut more);
        // A mission done far from whoever gave it: into the bag what fits, the rest is waiting at home.
        for (i, n) in self.villages.collect() { let t = self.body.take(i, n); self.body.store.add(i, n - t); more.push(Event::Took(i, n, self.body.pos)); }
        self.progress.tick(dt, &told, &self.body, size, &mut more);
        if !told.is_empty() || !more.is_empty() { self.refit(); }
        self.seen.extend(more.iter().cloned()); // what the story itself says is heard next step, once
        self.events.extend(ev); self.events.append(&mut more);
    }
    fn dawned(&mut self, ev: &mut Events) {
        ev.push(Event::Dawn(self.clock.day)); if self.afloat_night && !self.creative() { ev.push(Event::NightAfloat); } self.afloat_night = true;
        if self.body.lives < self.body.fit.lives && (self.world.difficulty == Difficulty::Easy || self.works.has(PartId::Cot)) { self.body.lives += 1; ev.push(Event::News("A night's rest has mended you".into(), Tone::Good)); }
        if let Some((i, n)) = self.make.dawn(&mut self.rng) { self.body.store.add(i, n); ev.push(Event::News(format!("The crab pot had {n} fish in it"), Tone::Good)); }
    }
    /// The last life: fished out, half of each stack lost, home in the bunk. Nothing that was built or learned goes.
    fn drowned(&mut self, ev: &mut Events) {
        for n in &mut self.body.bag.n { *n -= *n / 2; }
        ev.push(Event::Fade("You wake on your own deck. Somebody fished you out.".into(), 3.0));
        let h = self.works.home().map_or(Vec3::Y * 2.0, |s| s.root().transform_point3(vec3(0.0, 0.1, 0.0)));
        self.body.pos = h; self.body.vel = Vec3::ZERO; self.body.mode = Mode::Foot; self.body.lives = self.body.fit.lives; self.body.breath = self.body.fit.breath; self.body.fed = self.body.fed.max(50.0); self.body.warmth = 1.0; self.dead = 1.0;
    }
    /// Keeps the finds of the chunks about the player, and lets what was taken come back in time.
    fn gather_near(&mut self) {
        let c = crate::land::CHUNK; let (cx, cz) = ((self.body.pos.x / c).floor() as i32, (self.body.pos.z / c).floor() as i32);
        self.finds.retain(|k, _| (k.0 - cx).abs() <= 2 && (k.1 - cz).abs() <= 2);
        // One chunk a step, nearest first, so no frame is long.
        let mut want: Vec<(i32, i32)> = (-2..=2).flat_map(|x| (-2..=2).map(move |z| (cx + x, cz + z))).filter(|k| !self.finds.contains_key(k)).collect();
        want.sort_by_key(|k| (k.0 - cx).abs() + (k.1 - cz).abs());
        if let Some(k) = want.first() { let f = self.land.finds(k.0, k.1); self.finds.insert(*k, f); }
        let t = self.played as f32; self.taken.retain(|_, back| *back > t);
    }
    /// Planks and crates that float past, on the sea's own current: what a first day is made of, so there are always some in sight of the raft.
    fn float_by(&mut self, dt: f32) {
        let at = self.body.pos; let home = self.home(); let near = at.distance(home) < 120.0; let about = if near { home } else { at };
        for f in &mut self.drift {
            let way = self.atlas.current(f.pos.x, f.pos.z); let by = way.clamp_length_max(0.8) + glam::Vec2::from_angle((f.id % 628) as f32 * 0.01) * 0.08;
            let to = f.pos + vec3(by.x, 0.0, by.y) * dt;
            // It stays off the shore and out from under the raft.
            if self.land.height(to.x, to.z) < -0.8 && (to.distance(home) > 5.0 || f.pos.distance(home) < 5.0) { f.pos = to; }
            f.yaw += dt * 0.05;
        }
        let taken = &self.taken; self.drift.retain(|f| !taken.contains_key(&f.id) && f.pos.distance(about) < 90.0);
        let first = self.drift_count == 0;
        for _ in 0..if first { 60 } else { 1 } {
            if self.drift.len() >= if near { 9 } else { 4 } { break; }
            let a = self.rng.range(0.0, std::f32::consts::TAU); let far = if first { self.rng.range(9.0, 38.0) } else { self.rng.range(34.0, 70.0) }; let p = about + vec3(a.cos(), 0.0, a.sin()) * far;
            if self.land.height(p.x, p.z) > -1.5 { continue; }
            // The first few are sure to be what the first tool wants.
            let q = self.rng.f(); let kind = if self.drift_count < 4 || q < 0.62 { FindKind::Driftwood } else if q < 0.78 { FindKind::ScrapPlate } else if q < 0.88 { FindKind::Crate } else if q < 0.96 { FindKind::Drum } else { FindKind::Bottle };
            self.drift_count += 1; self.drift.push(Find { id: (1 << 63) | (self.rng.next() as u64) << 20 | (self.drift_count & 0xf_ffff), kind, pos: p.with_y(0.0), yaw: a * 7.0, afloat: true });
        }
    }
    pub fn finds_now(&self) -> impl Iterator<Item = Find> + '_ { let w = self.water(); self.finds.values().flatten().chain(&self.drift).filter(|f| !self.taken.contains_key(&f.id)).map(move |f| { let mut f = *f; if f.afloat { f.pos.y = w.height(f.pos.x, f.pos.z); } f }) }
    /// What the hand is on, and where the part in hand would go.
    fn aim(&mut self) {
        self.ghost = None; self.target = None;
        if self.helm().is_some() || self.body.mode == Mode::Asleep { return; }
        let (eye, dir) = (self.body.eye(), self.body.look());
        if let Some(h) = self.hand_part() {
            let bodies = [self.body.pos];
            self.ghost = self.works.aim(eye, dir, h, self.turn, &self.land, self.water(), &bodies);
            let no = if self.creative() { "" } else if self.progress.may_build(h.id).is_err() { "Learn it at the workbench first" } else if !self.can_pay(&kit::cost(h.id, h.style)) { "Not enough to make it" } else { "" };
            if let Some(g) = &mut self.ghost { g.part.pass = self.pass; if g.refusal.is_empty() { g.refusal = no; } }
            return;
        }
        let mut best: Option<(f32, Target)> = None;
        let mut offer = |score: f32, t: Target| if best.as_ref().is_none_or(|b| score < b.0) { best = Some((score, t)); };
        let reach = REACH * self.charms.tool(self.body.tool).reach();
        let hit = self.works.raycast(eye, dir, reach + 0.6);
        let wall = hit.map_or(reach + 0.6, |h| h.t);
        for f in self.finds_now() { let d = f.pos + Vec3::Y * 0.15 - eye; let far = d.length(); if far > reach { continue; } let off = d.normalize_or_zero().dot(dir); if off > 0.72 && far < wall + 0.5 { offer((1.0 - off) * 4.0 + far * 0.1, Target::Find(f)); } }
        if let Some((score, g)) = self.land.grown_at(eye, dir, reach.min(wall + 0.5)) { offer(score, Target::Growth(g)); }
        if let Some(n) = self.villages.near_person(self.body.pos + ahead(self.body.yaw) * 0.8, 1.6) { offer(0.35, Target::Person(n)); }
        if let Some(n) = self.fleet.near(self.body.pos + ahead(self.body.yaw) * 0.8, 2.4) { offer(0.9, Target::Boat(n)); }
        if let Some(h) = hit { if let Some(q) = self.works.get(h.structure).and_then(|s| s.parts.get(h.part)) { if !matches!(q.id, PartId::Floor | PartId::Float | PartId::Wall | PartId::Rail | PartId::Roof) || self.progress.may_build(q.id).is_err() { offer(0.3 + h.t * 0.1, Target::Part(h.structure, h.part, q.id)); } } }
        if best.is_none() { if let Some((t, n)) = self.land.raycast(eye, dir, reach + 0.8) { if t < wall { best = Some((9.0, Target::Ground(eye + dir * t, n))); } } }
        self.target = best.map(|b| b.1);
    }
    pub fn hand_part(&self) -> Option<BarSlot> { if self.at < 0 { None } else { self.bar[self.at as usize] } }
    pub fn can_pay(&self, bill: &Bill) -> bool { self.creative() || bill.iter().all(|&(i, n)| self.body.bag.get(i) + if self.near_home() { self.body.store.get(i) } else { 0 } >= n) }
    fn pay(&mut self, bill: &Bill) -> bool { if self.creative() { return true; } let near = self.near_home(); pay(bill, &mut self.body.bag, near.then_some(&mut self.body.store)) }
    /// Seconds of work a find takes with what is held.
    fn toil(&self, k: FindKind) -> f32 { let knife = self.progress.knows("knife"); self.charms.tool(self.body.tool).toil() * self.progress.work() * match k { FindKind::Kelp => if knife { 0.5 } else { 1.5 }, FindKind::Oyster => if knife { 0.9 } else { 2.0 }, FindKind::OreNodule => 1.6, FindKind::ScrapPlate => 1.0, FindKind::Crate | FindKind::Cache => 0.8, FindKind::Drum => 0.8, _ => 0.18 } * self.make.toil(k) }
    /// The work of the held button: gathering, digging, striking, placing.
    fn hand(&mut self, dt: f32, input: &Input, ev: &mut Events) {
        if self.talk.is_some() { self.work = 0.0; return; }
        // A legend comes before everything else the hand could do, afloat, ashore or at the helm.
        if input.main && self.at < 0 && self.life.attack.is_none() && self.myths.now.is_some() && self.strike_wait <= 0.0 { let (t, p, d) = (self.body.tool, self.body.eye(), self.body.look()); if self.myths.act(t, p, d, ev) { self.strike_wait = 0.6; self.body.swing = 1.0; return; } }
        if self.helm().is_some() { self.work = 0.0; return; }
        if self.at >= 0 { if input.main && self.place_wait <= 0.0 { self.place(ev); } return; }
        if crate::fight::hand(self, dt, input, ev) { self.work = 0.0; return; }
        if !input.main { self.work = 0.0; return; }
        if self.life.attack.is_some() { if self.strike_wait <= 0.0 { self.strike_wait = 0.5; self.body.swing = 1.0; let k = &self.progress; if self.life.strike(k.knows("spear"), k.knows("knife"), ev) { ev.push(Event::SharkTurned); ev.push(Event::Sound(Cue::Strike, None, 1.0)); } } return; }
        if matches!(self.body.tool, Tool::Net | Tool::Spear) && self.body.wet { if self.net_wait <= 0.0 { self.net_wait = if self.body.tool == Tool::Spear { 0.8 } else { 2.0 }; self.body.swing = 1.0; let n = self.life.net(self.body.eye(), self.body.look(), self.body.tool == Tool::Spear, self.progress.knows("net")); if n > 0 { self.got(Item::Fish, n, self.body.eye() + self.body.look(), ev); ev.push(Event::Sound(Cue::Net, None, 0.8)); } } return; }
        match self.target.clone() {
            Some(Target::Find(f)) => { self.work += dt / self.toil(f.kind); self.body.swing = self.body.swing.max((self.played as f32 * 9.0).sin() * 0.5 + 0.5); if self.work >= 1.0 { self.work = 0.0; self.take_find(f, ev); } }
            Some(Target::Growth(g)) => self.reap(dt, g, ev),
            Some(Target::Ground(at, n)) => {
                let power = match self.body.tool { Tool::Shovel => 0, Tool::Pick => 1, Tool::Drill => 2, Tool::Dredge => 3, _ => { self.work = 0.0; return; } };
                self.work += dt * self.make.haste(self.body.tool) / self.charms.tool(self.body.tool).toil() / match power { 0 => 0.75, 1 => 0.6, 2 => 0.3, _ => 0.25 }; self.body.swing = (self.work * PI).sin();
                if self.work >= 1.0 { self.work = 0.0;
                    let r = if power >= 2 { 1.15 } else { 0.9 };
                    let of = self.land.ground_at(at - n * 0.25);
                    let _ = r; let dug = self.land.dig_from(at, n, self.body.pos, self.body.look(), power, &mut self.rng); ev.extend(self.land.flooded());
                    match dug {
                        Ok(mut got) => { got.extend(self.make.dug(of, power, &mut self.rng)); let c = match self.land.ground_at(at) { crate::land::Ground::Stone | crate::land::Ground::Bedrock => vec3(0.5, 0.5, 0.52), crate::land::Ground::OreRock => vec3(0.5, 0.24, 0.17), _ => vec3(0.75, 0.62, 0.4) }; ev.push(Event::Burst(at, c, 14)); ev.push(Event::Sound(if power == 0 { Cue::Dig } else { Cue::Chip }, Some(at), 0.8)); for (i, k) in got { self.got(i, k, at, ev); } ev.push(Event::DugTo(self.land.depth_in(at))); }
                        Err(why) => self.deny(why),
                    } }
            }
            _ => { if !self.angle(dt, ev) { self.work = 0.0; } }
        }
    }
    fn got(&mut self, i: Item, n: u16, at: Vec3, ev: &mut Events) {
        let t = if self.creative() { self.body.bag.add(i, 0); n } else { self.body.take(i, n) };
        if t == 0 { self.deny("The bag is full: stow it at the raft"); return; }
        ev.push(Event::Took(i, t, at)); ev.push(Event::Sound(Cue::Take, None, 0.6)); ev.push(Event::Float(at, format!("+{t} {}", if t == 1 { i.name() } else { i.plural() }), Tone::Good));
    }
    pub(crate) fn take_find(&mut self, f: Find, ev: &mut Events) {
        if self.body.room() == 0 && !self.creative() && f.kind != FindKind::Page { self.deny("The bag is full: stow it at the raft"); return; }
        let back = self.played as f32 + match f.kind { FindKind::Page | FindKind::Cache | FindKind::Trash => 1e9, FindKind::Oyster | FindKind::OreNodule => 900.0, _ => 480.0 };
        self.taken.insert(f.id, back);
        let r = self.rng.f(); let knife = self.progress.knows("knife");
        match f.kind {
            FindKind::Driftwood => self.got(Item::Wood, 1 + (r < 0.3) as u16, f.pos, ev), FindKind::ScrapPlate => self.got(Item::Scrap, 1 + (r < 0.35) as u16, f.pos, ev), FindKind::Drum => self.got(Item::Scrap, 2, f.pos, ev),
            FindKind::Stone => self.got(Item::Stone, 1, f.pos, ev), FindKind::Shells => self.got(Item::Shell, 1 + (r < 0.4) as u16, f.pos, ev), FindKind::Kelp => self.got(Item::Kelp, 1 + knife as u16 + (r < 0.3) as u16, f.pos, ev), FindKind::OreNodule => self.got(Item::Ore, 1 + (r < 0.3) as u16, f.pos, ev),
            // A pearl is never long in coming: the odds rise with each oyster that had none.
            FindKind::Oyster => { self.shade += 0.14; self.got(Item::Shell, 1, f.pos, ev); if r < self.shade { self.shade = 0.0; self.got(Item::Pearl, 1, f.pos, ev); } }
            FindKind::Fruit => { self.got(Item::Fruit, 1, f.pos, ev); if r < 0.5 { self.got(Item::Seed, 1, f.pos, ev); } }
            FindKind::Crate => { let i = *self.rng.pick(&[Item::Wood, Item::Scrap, Item::Kelp, Item::Stone]); let n = 2 + self.rng.below(3) as u16; self.got(i, n, f.pos, ev); }
            FindKind::Cache => { for (i, n) in [(Item::Pearl, 2), (Item::Ore, 4), (Item::Scrap, 5)] { self.got(i, n, f.pos, ev); } }
            FindKind::Trash => { ev.push(Event::ClearedTrash(1)); ev.push(Event::Sound(Cue::Take, None, 0.4)); self.got(Item::Trash, 1, f.pos, ev); if r < 0.3 { self.got(Item::Scrap, 1, f.pos, ev); } }
            FindKind::Page | FindKind::Bottle => { ev.push(Event::FoundPage(String::new())); ev.push(Event::Sound(Cue::Page, None, 0.8)); }
        }
    }
    fn place(&mut self, ev: &mut Events) {
        let Some(g) = self.ghost.clone() else { return }; self.place_wait = 0.22;
        if !g.refusal.is_empty() { self.place_wait = 0.5; self.deny(g.refusal); return; }
        let bill = kit::cost(g.part.id, g.part.style); if !self.pay(&bill) { return; }
        if self.works.place(&g, self.creative()).is_some() { kit::clear_growth(&mut self.land, &g); let at = g.root.transform_point3(vec3((g.part.cell.x as f32 + 0.5) * kit::CELL, g.part.cell.y as f32 * kit::RISE, (g.part.cell.z as f32 + 0.5) * kit::CELL)); ev.push(Event::Built(g.part.id)); ev.push(Event::Sound(Cue::Place, Some(at), 0.8)); ev.push(Event::Burst(at, vec3(0.8, 0.7, 0.5), 6)); }
    }
    fn looked_at(&self) -> Option<kit::Hit> { self.works.raycast(self.body.eye(), self.body.look(), BUILD_REACH) }

    /// A press.
    pub fn act(&mut self, a: Act) {
        if crate::enchant::press(self, a) { return; }
        let mut ev = vec![];
        if let Mode::Helm(n) = self.body.mode { match a {
            Act::Use => { if self.fleet.boats[n as usize].airborne { self.deny("Not up here"); } else { let b = &mut self.fleet.boats[n as usize]; b.moored = true; b.throttle = 0.0; let side = vec3(-b.yaw.sin(), 0.0, b.yaw.cos()) * (vessel::spec(b.id).beam * 0.5 + 0.7); let p = b.pos; let s = self.solid(); let deck = [side, -side].into_iter().find_map(|o| s.floor(p + o + Vec3::Y * 1.2, 0.6, 2.2)); self.body.pos = match deck { Some(f) if f.y > 0.2 => { let o = if s.floor(p + side + Vec3::Y * 1.2, 0.6, 2.2).is_some_and(|g| g.y > 0.2) { side } else { -side }; (p + o).with_y(f.y) } _ => p + Vec3::Y * 0.6 + side }; self.body.mode = Mode::Foot; self.body.vel = Vec3::ZERO; ev.push(Event::Sound(Cue::EngineStop, None, 0.5)); } }
            Act::Refuel => { let near = self.near_home(); let l = self.fleet.refuel(n, near); if l > 0.0 { self.say(format!("{l:.0} litres aboard"), Tone::Good); } else { self.deny("Nothing to fill her from here"); } }
            Act::Right => { let b = &mut self.fleet.boats[n as usize]; b.capsized = false; b.roll = 0.0; }
            a if self.fleet.asks(n).iter().any(|k| k.0 == a) => { if let Some((t, tone)) = self.fleet.press(n, a, &mut ev) { self.say(t, tone); } }
            Act::Tow => { let h = self.home(); if self.fleet.boats[n as usize].fuel > 0.06 { self.deny("She still has way in her"); } else { let b = &mut self.fleet.boats[n as usize]; b.pos = h + vec3(8.0, 0.0, 4.0); b.speed = 0.0; b.fuel = 0.2; ev.push(Event::Fade("Towed home".into(), 1.6)); } }
            Act::NextTool => self.next_tool(),
            Act::Hold(t) => if self.progress.tools().contains(&t) { self.body.tool = t; self.at = -1; self.body.lit = false; },
            Act::Light => self.light_up(&mut ev),
            Act::View => self.third = !self.third,
            Act::ScopeStep(d) => self.scope_power = (self.scope_power * if d > 0 { 1.3 } else { 0.77 }).clamp(4.0, 16.0),
            Act::Horn => { ev.push(Event::Sound(Cue::Horn, None, 0.8)); let (p, d) = (self.body.eye(), self.body.look()); self.myths.act(Tool::Horn, p, d, &mut ev); }
            _ => {}
        } self.events.extend(ev.iter().cloned()); self.seen.extend(ev); return; }
        match a {
            Act::Use => match self.target.clone() {
                Some(Target::Person(n)) => { self.talk = self.villages.talk(n, &self.body.bag); ev.push(Event::Sound(Cue::Open, None, 0.4)); }
                Some(Target::Boat(n)) => { let id = self.fleet.boats[n as usize].id; let b = &mut self.fleet.boats[n as usize]; b.moored = false; if b.capsized { b.capsized = false; b.roll = 0.0; self.say("Righted", Tone::Good); } else { self.body.mode = Mode::Helm(n); ev.push(Event::Boarded(id)); ev.push(Event::Sound(Cue::EngineStart, None, 0.6)); } }
                Some(Target::Part(_, _, PartId::Bunk | PartId::Cot)) => self.sleep(&mut ev),
                Some(Target::Part(s, k, id)) if self.use_bench(s, k, id, &mut ev) => {}
                Some(Target::Part(s, k, _)) => { let got = self.works.collect(s, k); if got.is_empty() { self.stow(&mut ev); } for (i, n) in got { self.got(i, n, self.body.eye() + self.body.look(), &mut ev); } }
                Some(Target::Find(f)) if self.toil(f.kind) < 0.3 => self.take_find(f, &mut ev),
                _ => {}
            },
            Act::Take => if let Some(Target::Find(f)) = self.target.clone() { if self.toil(f.kind) < 0.3 { self.take_find(f, &mut ev); } },
            Act::Jump => self.body.jump(),
            Act::NextTool => self.next_tool(),
            Act::Hold(t) => if self.progress.tools().contains(&t) { self.body.tool = t; self.at = -1; self.body.lit = false; },
            Act::Light => self.light_up(&mut ev),
            Act::Fire => { if !self.progress.knows("fire") && !self.creative() { self.deny("Learn the fire ring first"); } else if let Some(f) = self.fires.iter().position(|f| f.0.distance(self.body.pos) < 3.0) { if self.pay(&[(Item::Wood, 1)]) { self.fires[f].1 = (self.fires[f].1 + 45.0).min(260.0); ev.push(Event::Sound(Cue::FireLit, None, 0.5)); } } else if self.was_ashore { if self.pay(&[(Item::Wood, 3)]) { let p = self.body.pos + ahead(self.body.yaw) * 1.3; let y = self.land.height(p.x, p.z); self.fires.push((p.with_y(y), 90.0)); ev.push(Event::LitLight); ev.push(Event::Sound(Cue::FireLit, Some(p), 0.9)); } else { self.deny("Three driftwood lay a fire"); } } else { self.deny("A fire is laid ashore"); } }
            Act::Sleep => self.sleep(&mut ev),
            Act::Eat => { let i = crate::make::Making::meal(&self.body.bag, self.body.fed, self.body.fit.meal).unwrap_or(Item::Fish); self.eat(i, &mut ev); }
            Act::Stow => self.stow(&mut ev),
            Act::Grab => { if self.body.mode == Mode::Tow { self.body.mode = Mode::Swim; self.life.held = None; } else if self.life.grab(self.body.pos) { self.body.mode = Mode::Tow; ev.push(Event::RodeDolphin); } }
            Act::Feed => if self.body.bag.get(Item::Fish) > 0 && self.life.feed(self.body.pos) { self.body.bag.take(Item::Fish, 1); },
            Act::Horn => if self.progress.knows("horn") { ev.push(Event::Sound(Cue::Conch, None, 1.0)); self.life.call_pod(self.body.pos); let (p, d) = (self.body.eye(), self.body.look()); self.myths.act(Tool::Horn, p, d, &mut ev); },
            Act::Make => { if crate::fight::make(self, &mut ev) {} else if self.progress.knows("still") && self.works.near(self.body.pos, 4.0, PartId::Fueltank).is_some() { if self.pay(&[(Item::Kelp, 3), (Item::Fish, 1)]) { self.fleet.bio += 20.0; ev.push(Event::Made("bio-fuel".into())); self.say("20 litres of bio-fuel", Tone::Good); } else { self.deny("The still takes 3 kelp and a fish"); } } }
            Act::Bar(n) => { self.at = if self.at == n as i8 { -1 } else { n as i8 }; ev.push(Event::Sound(Cue::Click, None, 0.3)); }
            Act::BarStep(d) => self.at = ((self.at as i32 + 1 + d as i32).rem_euclid(10) - 1) as i8,
            Act::EmptyHand => self.at = -1,
            Act::Style => if let Some(b) = self.bar.get_mut(self.at.max(0) as usize).and_then(Option::as_mut) { b.style = (b.style + 1) % kit::spec(b.id).styles.len().max(1) as u8; },
            Act::Paint(d) => if let Some(b) = self.bar.get_mut(self.at.max(0) as usize).and_then(Option::as_mut) { b.paint = (b.paint as i32 + d as i32).rem_euclid(kit::PAINTS.len() as i32) as u8; },
            Act::Turn => self.turn = (self.turn + 1) % 4,
            Act::Pass => { self.pass = false; self.say("Everything built is solid now. A door or a gate is the way through", Tone::Good); }
            Act::Place => self.place(&mut ev),
            Act::Remove => if let Some(h) = self.looked_at() { let why = self.works.keeps(&h); if !why.is_empty() { self.deny(why); } else if let Some((q, back)) = self.works.remove(&h) { for (i, n) in back { if self.near_home() { self.body.store.add(i, n); } else { self.body.bag.add(i, n); } } ev.push(Event::Sound(Cue::Remove, Some(h.at), 0.8)); ev.push(Event::Burst(h.at, vec3(0.7, 0.6, 0.45), 10)); let _ = q; } },
            Act::Copy => if let Some(q) = self.looked_at().and_then(|h| self.works.get(h.structure)?.parts.get(h.part).copied()) { let b = BarSlot { id: q.id, style: q.style, paint: q.paint }; let n = self.bar.iter().position(|s| *s == Some(b)).unwrap_or(self.at.max(0) as usize); self.bar[n] = Some(b); self.at = n as i8; self.turn = q.turn; },
            Act::Undo => if let Some(back) = self.works.undo() { for (i, n) in back { self.body.store.add(i, n); } ev.push(Event::Sound(Cue::Remove, None, 0.5)); },
            Act::Upgrade => if let Some(h) = self.looked_at() { if let Some(q) = self.works.get(h.structure).and_then(|s| s.parts.get(h.part)).copied() { match kit::upgrade_cost(q.id, q.mark) { Some(bill) if self.can_pay(&bill) => { if let Some((id, m)) = self.works.upgrade(&h) { self.pay(&bill); ev.push(Event::Upgraded(id, m)); ev.push(Event::Sound(Cue::Upgrade, Some(h.at), 0.9)); self.say(format!("{} raised to Mk {m}", kit::spec(id).label), Tone::Good); } } Some(bill) => self.deny(format!("Takes {}", bill_text(&bill))), None => {} } } },
            Act::View => self.third = !self.third,
            Act::ScopeStep(d) => self.scope_power = (self.scope_power * if d > 0 { 1.3 } else { 0.77 }).clamp(4.0, 16.0),
            Act::Tow | Act::Right | Act::Arm | Act::Trawl | Act::Refuel | Act::Cast => {}
        }
        self.events.extend(ev.iter().cloned()); self.seen.extend(ev);
    }
    fn next_tool(&mut self) { let t = self.progress.tools(); let n = t.iter().position(|&x| x == self.body.tool).map_or(0, |n| (n + 1) % t.len().max(1)); self.body.tool = t.get(n).copied().unwrap_or(Tool::Hand); self.at = -1; self.body.lit = false; }
    fn light_up(&mut self, ev: &mut Events) { let b = &mut self.body; if b.lit { b.lit = false; } else if b.wet { self.deny("It will not light in the water"); } else {
                if !matches!(b.tool, Tool::Torch | Tool::Lamp) { b.tool = if self.progress.knows("lamp") { Tool::Lamp } else { Tool::Torch }; self.at = -1; }
                let (need, left, name) = if b.tool == Tool::Lamp { ([(Item::Fish, 1)].to_vec(), b.lamp, "the lamp: a fish fills it") } else { ([(Item::Wood, 1), (Item::Kelp, 1)].to_vec(), b.torch, "a torch: driftwood and kelp") };
                let tool = b.tool; if !self.progress.knows(tool.id()) && !self.creative() { self.deny("Learn the torch at the workbench"); } else if left > 1.0 || self.pay(&need) { if left <= 1.0 { if tool == Tool::Lamp { self.body.lamp = 260.0; } else { self.body.torch = 90.0; } } self.body.lit = true; ev.push(Event::LitLight); ev.push(Event::Sound(Cue::TorchLit, None, 0.7)); } else { self.deny(format!("Nothing to light {name}")); } } }
    fn eat(&mut self, i: Item, ev: &mut Events) { if self.body.eat(i) { ev.push(Event::Ate(i)); ev.push(Event::Sound(Cue::Eat, None, 0.7)); if i == Item::Fruit && self.rng.chance(0.4) { self.body.bag.add(Item::Seed, 1); } } else { self.deny("Nothing to eat"); } }
    fn stow(&mut self, ev: &mut Events) { if !self.near_home() && !self.fleet.store_near(self.body.pos) { self.deny("Stow it at your raft"); return; } let n = self.body.bag.total(); if n == 0 { return; } for k in 0..Item::COUNT { self.body.store.n[k] += std::mem::take(&mut self.body.bag.n[k]); } ev.push(Event::Stowed); ev.push(Event::Sound(Cue::Close, None, 0.6)); self.say(format!("{n} things stowed"), Tone::Good); }
    fn sleep(&mut self, ev: &mut Events) { if self.clock.at < 0.5 && !self.clock.is_dark() { self.deny("It is too early to sleep"); } else if self.works.near(self.body.pos, 4.0, PartId::Bunk).or(self.works.near(self.body.pos, 4.0, PartId::Cot)).is_none() { self.deny("Sleep at your bunk"); } else { self.body.mode = Mode::Asleep; ev.push(Event::Fade("Sleep".into(), 2.5)); } }
    /// Something asked for from a sheet.
    pub fn ask(&mut self, a: Ask) {
        if crate::enchant::ask(self, &a) { return; }
        let mut ev = vec![];
        match a {
            Ask::Learn(id) => { if let Some(n) = crate::progress::tree().iter().find(|n| n.id == id) { if self.progress.knows(n.id) || !n.needs.iter().all(|w| self.progress.knows(w)) && !self.creative() { self.deny("Something comes before it"); } else if !self.near_home() && !self.creative() { self.deny("Made at your workbench"); } else if self.pay(n.bill) { self.progress.learn(n.id, &mut ev); ev.push(Event::Sound(Cue::Learn, None, 0.9)); self.refit(); self.say(format!("{} made", n.name), Tone::Good); } else { self.deny(format!("Takes {}", bill_text(n.bill))); } } }
            Ask::Wear(id) => { if self.progress.worn.contains(&id) { self.progress.worn.retain(|w| *w != id); } else if let Some(n) = crate::progress::tree().iter().find(|n| n.id == id) { let slot = n.slot; self.progress.worn.retain(|w| crate::progress::tree().iter().find(|m| m.id == w).is_none_or(|m| m.slot != slot)); self.progress.worn.push(id); } self.refit(); }
            Ask::SetBar(n, s) => { self.bar[n as usize % 9] = s; self.at = if s.is_some() { n as i8 % 9 } else { -1 }; }
            Ask::Boat(id) => { if self.progress.may_sail(id).is_err() && !self.creative() { self.deny("Learn her at the workbench"); } else if !self.near_home() && !self.creative() && !vessel::spec(id).rolls { self.deny("Change boats beside your raft"); } else { let h = if self.near_home() { self.home() } else { self.body.pos }; let a = self.works.home().map_or(0.0, |s| s.yaw); let n = self.fleet.call(id, h + vec3(-a.sin(), 0.0, a.cos()) * (7.0 + vessel::spec(id).beam)); if !vessel::spec(id).rolls { self.say(format!("{} alongside", vessel::spec(id).name), Tone::Good); } if self.helm().is_some() { self.body.mode = Mode::Helm(n); } } }
            Ask::Answer(n) => { if self.talk.is_some() { let mut bag = std::mem::take(&mut self.body.bag); self.talk = self.villages.answer(n, &mut bag, &mut ev); self.body.bag = bag; } else { self.progress.answer(n, &mut ev); } }
            Ask::CloseCard => { if self.talk.take().is_none() { self.progress.answer(0, &mut ev); } }
            Ask::StowAll => self.stow(&mut ev),
            Ask::TakeFromStore(i, n) => if self.near_home() { let n = n.min(self.body.room() as u16); let k = self.body.store.take(i, n); self.body.bag.add(i, k); },
            Ask::EatItem(i) => self.eat(i, &mut ev),
            Ask::DropItem(i, n) => { self.body.bag.take(i, n); }
            Ask::PlantSeed => { let under = self.body.under; if !self.was_ashore && !under { self.deny("Plant it ashore, or on the seabed"); } else if self.pay(&[(Item::Seed, 1)]) { let p = self.body.pos + ahead(self.body.yaw); let y = if under { self.land.height(p.x, p.z) } else { self.works.top(p.with_y(self.body.pos.y), self.land.height(p.x, p.z)) }; self.planted.push(Plant { pos: p.with_y(y), grown: 0.0, under, kind: self.rng.below(3) as u8 }); ev.push(Event::Planted); ev.push(Event::Sound(Cue::Dig, None, 0.5)); } else { self.deny("No seeds: fruit has them"); } }
            Ask::AcceptMission(id) => { if !self.villages.missions.iter().any(|m| m.id == id) { self.villages.missions.push(crate::village::MissionState { id, step: 0, done: 0, tracked: true }); } }
            Ask::TrackMission(id) => for m in &mut self.villages.missions { m.tracked = Some(&m.id) == id.as_ref(); },
            Ask::Trade { village, offer } => if let Some(o) = self.villages.offers(village).get(offer as usize).cloned() { if pay(&o.give, &mut self.body.bag, None) { for (i, n) in o.get { self.got(i, n, self.body.eye(), &mut ev); } ev.push(Event::Sound(Cue::Coin, None, 0.7)); } else { self.deny(format!("They want {}", bill_text(&o.give))); } },
            Ask::Waypoint(w) => self.waypoint = w,
            Ask::Anchor(on) => self.works.anchored = on,
            Ask::SetGear(r, on) => { let k = format!("relic:{}", r.id()); self.progress.worn.retain(|w| *w != k); if on { self.progress.worn.push(k); } self.refit(); }
            Ask::FastTravel(v) => if let Some(w) = self.villages.list.iter().find(|w| w.id == v && self.villages.found.contains(&v)) { self.waypoint = Some([w.pos.x, w.pos.y]); },
            Ask::Craft(id, n) => self.craft(&id, n, &mut ev),
            Ask::SmelterLoad(i, n) => self.smelter_put(i, n, false, &mut ev),
            Ask::SmelterFuel(i, n) => self.smelter_put(i, n, true, &mut ev),
            Ask::SmelterTake => self.smelter_take(&mut ev),
            Ask::Spell(_) | Ask::Lift(..) => {} // enchant::ask has had them
            Ask::Creative(on) => if on != self.creative() { if on { self.before = Some(self.world.difficulty); self.world.difficulty = Difficulty::Creative; } else { self.world.difficulty = self.before.take().unwrap_or(Difficulty::Medium); } },
        }
        self.events.extend(ev.iter().cloned()); self.seen.extend(ev);
    }
    /// What is up and waits for an answer (the clock stops for a card, not for talk).
    pub fn over(&self) -> Option<Over> { if self.talk.is_none() { if let Some(c) = crate::enchant::card(self) { return Some(Over::Card(c)); } } self.talk.clone().map(Over::Talk).or_else(|| self.progress.cards.first().cloned().map(Over::Card)) }

    fn prompts(&self) -> Vec<Prompt> {
        let mut v = vec![]; let full = self.body.room() == 0 && !self.creative();
        let mut p = |act, text: String| v.push(Prompt { act, text, work: 0.0, no: String::new() });
        if let Some(n) = self.helm() { let b = &self.fleet.boats[n as usize]; if b.capsized { p(Act::Right, "Right her".into()); } if !b.airborne { p(Act::Use, "Step off".into()); } if self.near_home() && b.fuel < 0.95 && vessel::spec(b.id).drive == vessel::Drive::Liquid { p(Act::Refuel, "Fill the tank".into()); } if b.fuel <= 0.06 && !self.near_home() && vessel::spec(b.id).drive != vessel::Drive::Wind && !vessel::spec(b.id).rolls { p(Act::Tow, "Whistle for a tow".into()); } for (a, t) in self.fleet.asks(n) { p(a, t); } return v; }
        if self.body.mode == Mode::Tow { p(Act::Grab, "Let go".into()); return v; }
        if let Some(g) = &self.ghost { p(Act::Place, if g.part.id == PartId::Fence && g.part.mark > 1 { "Raise the fence a rail".into() } else { format!("Place {}", kit::spec(g.part.id).label.to_lowercase()) }); v[0].no = g.refusal.into(); return v; }
        match &self.target {
            Some(Target::Find(f)) => { let t = match f.kind { FindKind::Driftwood => "Take driftwood", FindKind::Crate => "Open the crate", FindKind::ScrapPlate => "Prise off scrap", FindKind::Drum => "Take the drum", FindKind::Stone => "Take stone", FindKind::Shells => "Take shells", FindKind::Oyster => "Pry the oyster", FindKind::Kelp => "Cut kelp", FindKind::OreNodule => "Work the ore loose", FindKind::Fruit => "Pick fruit", FindKind::Page => "Read it", FindKind::Bottle => "Open the bottle", FindKind::Trash => "Clear rubbish", FindKind::Cache => "Open the cache" }; let held = self.toil(f.kind) >= 0.3; p(if held { Act::Take } else { Act::Use }, if held { format!("{t} (hold)") } else { t.into() }); let q = v.last_mut().unwrap(); q.work = self.work; if full { q.no = "The bag is full".into(); } }
            Some(Target::Person(n)) => if let Some(w) = self.villages.people.iter().find(|w| w.id == *n) { p(Act::Use, format!("Talk to {}", w.name)); },
            Some(Target::Boat(n)) => { let b = &self.fleet.boats[*n as usize]; p(Act::Use, if b.capsized { "Right her".into() } else { format!("Board the {}", vessel::spec(b.id).name.to_lowercase()) }); }
            Some(Target::Part(s, k, id)) => { let q = self.works.get(*s).and_then(|s| s.parts.get(*k)); match id { PartId::Bunk | PartId::Cot => if self.clock.at > 0.5 { p(Act::Use, "Sleep till dawn".into()); }, PartId::Smelter | PartId::Workbench | PartId::Craftbench | PartId::Stove => if let Some(t) = self.bench_prompt(*id) { p(Act::Use, t); }, _ => { if q.is_some_and(|q| q.stock >= 1.0) { p(Act::Use, format!("Collect from the {}", kit::spec(*id).label.to_lowercase())); } } } if let Some(q) = q { if let Some(bill) = kit::upgrade_cost(*id, q.mark) { p(Act::Upgrade, format!("Raise to Mk {} · {}", q.mark + 1, bill_text(&bill))); if !self.can_pay(&bill) { v.last_mut().unwrap().no = "Not enough".into(); } } } }
            Some(Target::Ground(..)) => if matches!(self.body.tool, Tool::Shovel | Tool::Pick | Tool::Drill | Tool::Dredge) { p(Act::Take, "Dig (hold)".into()); v.last_mut().unwrap().work = self.work; },
            Some(Target::Growth(g)) => { let (text, no) = self.reap_prompt(g); p(Act::Take, text); let q = v.last_mut().unwrap(); q.work = self.work; q.no = no; }
            None => v.extend(self.angling_prompt()),
            _ => {}
        }
        let mut p = |act, text: String| if v.len() < 4 { v.push(Prompt { act, text, work: 0.0, no: String::new() }) };
        if (self.near_home() || self.fleet.store_near(self.body.pos)) && !self.body.wet && self.body.bag.total() > 0 && (full || self.body.bag.total() * 2 > self.body.fit.carry) { p(Act::Stow, "Stow the bag".into()); }
        if self.body.fed < 45.0 && crate::make::Making::meal(&self.body.bag, self.body.fed, self.body.fit.meal).is_some() { p(Act::Eat, "Eat".into()); }
        crate::fight::prompts(self, &mut v);
        v
    }
    pub fn hud(&self) -> Hud {
        let b = &self.body; let cp = self.progress.chapter(); let (line, why) = self.progress.line(); let f = self.works.flow; let coach = self.progress.coach();
        let mut meters = vec![]; let mut m = |id, label, value: f32, low: f32| meters.push(Meter { id, label, value, tone: if value < low { Tone::Bad } else { Tone::Plain } });
        if b.lit && b.tool == Tool::Torch { m("torch", "Torch", b.torch / 90.0, 0.25); } if b.lit && b.tool == Tool::Lamp { m("lamp", "Lamp", b.lamp / 260.0, 0.1); } if b.warmth < 0.98 { m("warmth", "Warmth", b.warmth, 0.35); }
        if let Some(f) = self.fires.iter().find(|f| f.0.distance(b.pos) < 12.0) { m("fire", "Fire", f.1 / 260.0, 0.08); }
        let blip = |to: Vec3, icon, label: String, strong| { let d = to - b.pos; Blip { angle: wrap(yaw_of(d) - b.yaw), far: vec2(d.x, d.z).length(), icon, label, strong } };
        let mut blips = vec![]; if self.home().distance(b.pos) > 30.0 { blips.push(blip(self.home(), "home", "Home".into(), true)); } if let Some(w) = self.waypoint { blips.push(blip(vec3(w[0], 0.0, w[1]), "mark", "Mark".into(), true)); }
        if let Some((p, label)) = crate::progress::mark(self, coach.seek) { blips.push(blip(p, "goal", label.into(), true)); }
        for m in self.villages.missions() { if let (true, 1, Some(q)) = (m.tracked, m.state, m.place) { blips.push(blip(vec3(q[0], 0.0, q[1]), "mission", m.title.clone(), true)); } }
        for (n, v) in self.fleet.boats.iter().enumerate() { if self.helm() != Some(n as u32) && v.pos.distance(b.pos) > 14.0 && v.pos.distance(b.pos) < self.make.sight().1 { blips.push(blip(v.pos, "boat", vessel::spec(v.id).name.into(), false)); } }
        for v in &self.villages.list { if self.villages.found.contains(&v.id) && vec2(b.pos.x, b.pos.z).distance(v.pos) < self.make.sight().0 { blips.push(blip(vec3(v.pos.x, 0.0, v.pos.y), "village", v.name.clone(), false)); } }
        self.bosses.blips(b.pos, b.yaw, &mut blips); // bosses heard of, and the one awake (boss.rs)
        let bar = (!matches!(b.mode, Mode::Helm(_) | Mode::Asleep)).then(|| BarView { slots: self.bar.iter().map(|s| s.map(|s| { let bill = kit::cost(s.id, s.style); let n = if self.creative() { 999 } else { bill.iter().map(|&(i, n)| (b.bag.get(i) + if self.near_home() { b.store.get(i) } else { 0 }) / n.max(1)).min().unwrap_or(999) }; (s, n, self.progress.may_build(s.id).is_ok() || self.creative()) })).collect(), at: self.at, turn: self.turn, refusal: self.ghost.as_ref().map_or("", |g| g.refusal), cost: self.hand_part().map_or(vec![], |s| kit::cost(s.id, s.style).iter().map(|&(i, n)| (i, n, b.bag.get(i) + if self.near_home() { b.store.get(i) } else { 0 })).collect()), label: self.hand_part().map_or(String::new(), |s| { let q = kit::spec(s.id); format!("{} · {}", q.label, q.styles.get(s.style as usize).unwrap_or(&"")) }) });
        let deep = b.under.then(|| (-b.eye().y).max(0.0));
        crate::enchant::hud(self,
        Hud { lives: b.lives, lives_most: b.fit.lives, armour: b.armour, breath: (b.under || b.breath < b.fit.breath - 0.5).then_some((b.breath, b.fit.breath)), fed: b.fed, warmth: (b.warmth < 0.98).then_some(b.warmth), bag: (b.bag.total(), b.fit.carry), day: self.clock.day, phase: self.clock.phase(), at: self.clock.at, weather: self.weather.kind.name(), renown: self.progress.renown, size: self.works.size(), tool: (b.tool != Tool::Hand).then_some(b.tool), prompts: self.prompts(), bar, meters, blips, dials: self.helm().and_then(|n| self.fleet.dials(n, self.progress.fittings())), chapter: cp.n, line, why, goals: self.progress.goals(), mission: self.villages.missions().into_iter().find(|m| m.tracked && m.state == 1).map(|m| (m.title, m.step, if m.of > 1 { format!("{}/{}", m.done, m.of) } else { String::new() })), power: (f.power, f.draw), water: (f.water, f.thirst), food: (f.food, f.hunger), depth: deep, layer: "", attack: self.life.attack.map(|a| (a.ring, a.mark.0, a.mark.1)), myth: self.myths.now.map(|_| (self.myths.task.clone(), self.myths.progress)), scope: (self.scope > 0.02).then(|| (self.life.seen(b.eye(), b.look(), 420.0, 0.04).map_or(String::new(), |(s, d)| format!("{} · {d:.0} m", crate::life::guide().iter().find(|g| g.species == s).map_or(s.id(), |g| g.title))), self.scope_power, self.scope)), yaw: b.yaw, sea: seas::spec(self.sea).label, warn: self.warning(), work: self.work, can_build: b.mode != Mode::Asleep, first_person: !self.third, at_home: self.near_home(), swimming: b.wet && self.helm().is_none(), how: coach.how, hint: if self.progress.stuck() { coach.hint } else { String::new() }, need: coach.need, sheet: coach.sheet, tools: self.progress.tools(), pace: if b.vel.is_finite() { b.vel.length() } else { 0.0 }, boss: self.bosses.bar(b.pos), aim: crate::fight::aim(self) }
        )
    }
    fn warning(&self) -> String { let b = &self.body; if b.under && b.breath < 7.0 { "Up: you are out of breath" } else if b.warmth < 0.35 { "The cold has you: get out of the water" } else if b.fed < 20.0 { "Hungry" } else if self.was_ashore && self.clock.at > 0.6 && self.clock.at < 0.72 { "Dusk: be off the land before dark" } else { "" }.into() }
    pub fn sheets(&self) -> Sheets {
        let free = self.creative(); let b = &self.body; let reach = self.fleet.boats.iter().enumerate().filter_map(|(n, _)| self.fleet.dials(n as u32, self.progress.fittings())).map(|d| d.range_m).fold(0.0, f32::max);
        let near = self.villages.list.iter().find(|v| vec2(b.pos.x, b.pos.z).distance(v.pos) < v.radius + 25.0).map(|v| v.id);
        let here = |n: u32| MOONS[(n % 4) as usize];
        Sheets { carry: b.fit.carry, bar: self.bar, difficulty: self.world.difficulty, at_home: self.near_home(), arc: crate::progress::arc_words(), bag: b.bag.iter().collect(), store: b.store.iter().collect(), tree: crate::progress::tree().iter().map(|n| TreeRow { node: n, state: self.progress.state(n, &b.bag, &b.store, free) }).collect(), worn: self.progress.worn.clone(), parts: PartId::ALL.iter().map(|&id| PartRow { id, locked: if free { None } else { self.progress.may_build(id).err() }, can: if self.can_pay(&kit::cost(id, 0)) { 1 } else { 0 } }).collect(), chapters: self.progress.chapter(), missions: self.villages.missions(), species: self.progress.species.clone(), pages: self.progress.pages.clone(), relics: self.progress.relics.iter().map(|&r| (r, self.progress.worn.contains(&format!("relic:{}", r.id())))).collect(), fleet: VesselId::ALL.iter().map(|&id| (id, if free { None } else { self.progress.may_sail(id).err() }, self.fleet.boats.iter().find(|v| v.id == id).map_or(-1.0, |v| v.fuel))).collect(),
            chart: Chart { me: [b.pos.x, b.pos.z], yaw: b.yaw, seas: self.atlas.seas.iter().map(|&(id, m)| (id, [m.x, m.y], self.progress.seas.contains(&id), !seas::spec(id).mythical)).collect(), villages: self.villages.list.iter().filter(|v| self.villages.found.contains(&v.id)).map(|v| (v.id, v.name.clone(), v.kind.id(), [v.pos.x, v.pos.y])).collect(), home: [self.home().x, self.home().z], boats: self.fleet.boats.iter().map(|v| (vessel::spec(v.id).name.to_string(), [v.pos.x, v.pos.z])).collect(), waypoint: self.waypoint, missions: self.villages.missions().into_iter().filter(|m| m.state == 1).filter_map(|m| Some((m.title, m.place?))).collect(), reach_m: reach, moon: here(self.clock.day).into(), rumour: crate::enchant::rumour(self) },
            spells: crate::enchant::sheet(self), offers: near.map_or(vec![], |v| self.villages.offers(v)), village: near, flow: self.works.flow, charge: self.works.charge, fresh: self.works.fresh, oil: self.fleet.oil, bio: self.fleet.bio, anchored: self.works.anchored, make: self.make_view(), next: { let c = self.progress.coach(); (self.progress.line().0, c.how, c.need, c.sheet) } }
    }
}
const DAWN_WAKE: f32 = 0.94;
const MOONS: [&str; 4] = ["Full moon", "Waning half", "New moon", "Waxing half"];
#[allow(dead_code)] fn _v(_: Vec2, _: Look) {}
