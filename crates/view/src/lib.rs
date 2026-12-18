//! Turns the game into pictures: which models stand where, what grows near, smoke and spray, the camera. No GPU and no page here.
//! `stream` the ground, `grow` what stands on it, `built` structures and villages, `things` what moves, `hand` the hand,
//! `eye` the camera, `spray` what is loose in the air, `told` what each event looks like.
use fas_core::{body::Mode, event::Event, game::Game, ids::{MythId, SeaId, Tool}, math::{ahead, ease, smoothstep, yaw_of}, seas, vessel, village::{self, Look}};
use fas_draw::*;
use fas_models::Library;
use glam::{Mat4, Quat, Vec3, vec2, vec3};
use std::sync::Arc;

mod built;
mod craft;
mod eye;
mod grow;
mod hand;
mod pose;
mod spray;
mod stream;
mod things;
mod told;
mod arms;
mod magic;
mod boss;
mod beasts;
#[cfg(test)]
mod tests;

/// Ground to be meshed elsewhere (a worker or a thread): `rev` is the land's when asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Want { pub key: ChunkKey, pub rev: u32 }
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub fov: f32,
    /// 0.5 to 2: how far things are drawn and how dense the grass is.
    pub reach: f32,
    pub bob: f32,
    pub shake: f32,
    pub aspect: f32,
}
impl Default for Options { fn default() -> Self { Self { fov: 1.2, reach: 1.0, bob: 1.0, shake: 1.0, aspect: 1.78 } } }

/// Lights and wakes the renderer has room for.
const LIGHTS: usize = 16;
const WAKES: usize = 16;
/// A lamp's colour.
const WARM: Vec3 = vec3(1.0, 0.62, 0.30);

pub struct View {
    pub lib: Arc<Library>,
    pub options: Options,
    draws: DrawList,
    hand: DrawList,
    uploads: Vec<Upload>,
    ids: things::Ids,
    ground: stream::Ground,
    growth: grow::Growth,
    built: built::Built,
    eye: eye::Eye,
    fist: hand::Hand,
    spray: spray::Spray,
    roots: Vec<(SetKey, Mat4)>,
    lights: Vec<Light>,
    /// Lamps that stand, looked for now and then.
    lamps: Vec<(Vec3, f32)>,
    lamps_in: f32,
    wakes: Vec<Wake>,
    dry: Vec<(Vec3, Vec3)>, holes: Vec<[f32; 4]>,
    from: Option<Camera>,
    /// Which world this is of: another one, and all is let go.
    of: Option<Arc<seas::Atlas>>,
    look: Look,
    sea: Option<SeaId>,
    north: f32,
    aurora: f32,
    /// Lightning: seconds since the last stroke, and how bright it was.
    stroke: (f32, f32),
    asleep: f32,
    /// A dark that comes and clears: seconds left, and in all.
    fade: (f32, f32),
    breath: f32,
    stepped: f32,
}

impl View {
    pub fn new(lib: Arc<Library>) -> Self {
        let look = village::looks().first().map_or(Look { female: false, skin: 1, hair: 0, hair_tint: 0, jacket: [200; 3], trousers: 0, beard: false }, |l| l.1);
        Self {
            ids: things::Ids::new(&lib), lib, options: Options::default(), draws: DrawList::default(), hand: DrawList::default(), uploads: vec![],
            ground: Default::default(), growth: Default::default(), built: Default::default(), eye: Default::default(), fist: Default::default(), spray: Default::default(),
            roots: vec![], lights: Vec::with_capacity(64), lamps: vec![], lamps_in: 0.0, wakes: Vec::with_capacity(WAKES * 2), dry: vec![], holes: vec![], from: None, of: None, look,
            sea: None, north: 0.0, aurora: 0.0, stroke: (9.0, 0.0), asleep: 0.0, fade: (0.0, 0.0), breath: 2.0, stepped: 0.0,
        }
    }
    /// Another game than last time: what was of the old one is let go.
    fn same(&mut self, g: &Game) {
        if self.of.as_ref().is_some_and(|a| Arc::ptr_eq(a, &g.atlas)) { return; }
        self.of = Some(g.atlas.clone());
        self.forget();
        self.eye = Default::default();
        self.fist = Default::default();
        (self.stroke, self.asleep, self.fade, self.sea, self.lamps_in) = ((9.0, 0.0), 0.0, (0.0, 0.0), None, 0.0);
        if let Some(l) = village::looks().get(g.world.look as usize) { self.look = l.1; }
    }
    /// The renderer was made anew and holds nothing: everything is sent again (ground is asked for again).
    pub fn forget(&mut self) {
        self.ground.forget(&mut self.uploads);
        self.growth.forget(&mut self.uploads);
        self.built.forget(&mut self.uploads);
    }
    /// Where the picture is taken from.
    pub fn camera(&self, g: &Game) -> Camera { self.from.unwrap_or_else(|| self.eye.camera(g, &self.options)) }

    /// Moves what is only seen: particles, shake, the camera's ease. `events` are those the game drained this frame.
    pub fn tick(&mut self, g: &Game, events: &[Event], dt: f32) {
        self.same(g);
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        self.eye.tick(g, dt);
        self.fist.tick(g, dt);
        self.stroke.0 = (self.stroke.0 + dt).min(9.0);
        self.fade.0 = (self.fade.0 - dt).max(0.0);
        self.told(g, events);
        craft::spray(g, &mut self.spray, dt);
        self.breathe(g, dt);
        self.arms(g, dt);
        self.magic(g, dt);
        self.spray.step(dt, g.water(), g.weather.wind());
        self.spray.place(g, dt);
        self.asleep += (if g.body.mode == Mode::Asleep { 1.0 } else { 0.0 } - self.asleep) * ease(dt, 0.6);
        if self.sea != Some(g.sea) { self.sea = Some(g.sea); self.north = if seas::spec(g.sea).family == seas::Family::North { 1.0 } else { 0.0 }; }
        self.aurora += (self.north * smoothstep(0.75, 1.0, g.clock.night()) * (1.0 - smoothstep(0.3, 0.8, g.weather.overcast)) - self.aurora) * ease(dt, 5.0);
        self.lamps_in -= dt;
        if self.lamps_in <= 0.0 {
            self.lamps_in = 0.25;
            self.lamps.clear();
            if g.clock.night() > 0.05 { self.lamps.extend(g.works.lamps()); self.lamps.extend(g.villages.lamps(self.camera(g).eye)); }
        }
    }
    /// Ground wanted next, nearest first, at most `n`; each is asked for once.
    pub fn wanted(&mut self, g: &Game, n: usize) -> Vec<Want> {
        self.same(g);
        let c = self.camera(g);
        self.ground.update(&g.land, c.eye, c.forward(), self.options.reach, &mut self.uploads);
        (0..n).map_while(|_| self.ground.next(g.land.rev)).map(|key| Want { key, rev: g.land.rev }).collect()
    }
    pub fn meshed(&mut self, w: Want, m: ChunkMesh) { self.ground.come(w.key, w.rev, m, &mut self.uploads); }
    /// How much of the near ground is in, 0..1: the loading screen waits on it.
    pub fn ready(&self) -> f32 { self.ground.part_in() }
    /// All there is to see from here is in: ground, growth, what is built. (For pictures without a window.)
    pub fn settled(&self, g: &Game) -> bool { self.ground.settled() && self.growth.settled() && self.built.settled(g, self.camera(g).eye) }
    /// A camera that looks where it is told (the title screen, photo mode, tests).
    pub fn look_from(&mut self, c: Option<Camera>) { self.from = c; }
    /// For the curious: chunks of ground shown, chunks with growth, particles in the air.
    pub fn counts(&self) -> (usize, usize, usize) { (self.ground.shown().count(), self.growth.chunks(), self.spray.count()) }

    pub fn frame(&mut self, g: &Game, dt: f32) -> Frame<'_> {
        self.same(g);
        let camera = self.camera(g);
        let (eye, reach) = (camera.eye, self.options.reach);
        let time = g.time as f32;
        let water = g.water();
        self.ground.update(&g.land, eye, camera.forward(), reach, &mut self.uploads);
        self.growth.update(&g.land, &self.lib, eye, reach, &mut self.uploads);
        self.roots.clear();
        self.built.update(g, &self.lib, eye, &mut self.roots, &mut self.uploads);
        self.draws.clear();
        self.hand.clear();
        // Through the glass what is far is near.
        let zoom = ((self.options.fov * 0.5).tan() / (camera.fov * 0.5).tan()).clamp(1.0, 6.0);
        let show_me = self.from.is_some() || self.eye.back > 0.55;
        let mut put = things::Put { lib: &self.lib, to: &mut self.draws, eye, reach: reach * zoom };
        things::all(g, &self.ids, &self.look, show_me, &mut put);
        arms::draw(g, &mut put);
        magic::draw(g, &mut put);
        boss::draw(g, &mut put);
        built::loose(g, &mut put);
        if self.from.is_none() { self.fist.draw(g, &self.eye, &self.options, &self.lib, &self.look, &mut self.hand); }
        self.dry.clear();
        self.dry.extend(g.works.dry_boxes());
        // Holes dug dry below the sea's level: the sea is not drawn in them.
        g.land.dry_holes(eye, &mut self.holes);
        let indoors = self.dry.iter().any(|b| eye.cmpge(b.0).all() && eye.cmple(b.1).all());
        let indoors = indoors || self.holes.iter().any(|h| Vec3::new(h[0], h[1], h[2]).distance(eye) < h[3]);
        let under = eye.y < water.height(eye.x, eye.z) && !indoors;
        self.spray.gather(eye, under, time, g.climate.glow);
        self.light(g, &camera);
        self.wake(g, eye);
        let l = g.light();
        let (left, all) = self.fade;
        let fade = if left <= 0.0 { 0.0 } else { smoothstep(0.0, 0.3, all - left) * smoothstep(0.0, (all * 0.45).min(0.8), left) };
        Frame {
            time, dt, camera,
            sky: Sky { zenith: l.zenith, horizon: l.horizon, sun: l.sun, sun_dir: l.sun_dir, night: l.night, overcast: g.weather.overcast, rain: g.weather.rain, snow: smoothstep(0.35, 0.65, g.climate.cold), mist: g.climate.mist, flash: self.flash(g), wind: g.weather.wind(), aurora: self.aurora },
            sea: Sea { deep: l.deep, calm: water.calm, murk: g.climate.murk, glow: g.climate.glow },
            draws: &self.draws, hand: &self.hand, set_roots: &self.roots, lights: &self.lights, wakes: &self.wakes, ripples: &self.spray.ripples, particles: &self.spray.out, dry: &self.dry, holes: &self.holes,
            uploads: std::mem::take(&mut self.uploads),
            scope: smoothstep(eye::AT_EYE - 0.04, eye::AT_EYE + 0.1, g.scope), hurt: g.body.hurt.clamp(0.0, 1.0), dark: (self.asleep * 0.93).max(fade).clamp(0.0, 1.0),
        }
    }
    /// A stroke of lightning: two flickers and a glow that dies, brighter the nearer it was.
    fn flash(&self, g: &Game) -> f32 {
        let (t, k) = self.stroke;
        if k <= 0.0 { return g.weather.flash.clamp(0.0, 1.0); }
        let beat = |at: f32, long: f32| if t < at { 0.0 } else { (-(t - at) / long).exp() };
        ((beat(0.0, 0.05) + 0.8 * beat(0.11, 0.06) + 0.5 * beat(0.26, 0.16)).min(1.0) * k).clamp(0.0, 1.0)
    }
    /// Nearest first, as many as there is room for.
    fn light(&mut self, g: &Game, c: &Camera) {
        self.lights.clear();
        let t = g.time.rem_euclid(3600.0) as f32;
        let night = g.clock.night();
        let flick = |a: f32| 0.86 + 0.09 * (t * 11.0 + a).sin() + 0.05 * (t * 23.7 + a * 2.0).sin();
        self.lights.extend(self.lamps.iter().map(|l| Light { pos: l.0, reach: l.1, color: WARM * 2.2 * night }));
        arms::lights(g, t, &mut self.lights);
        magic::lights(g, t, &mut self.lights);
        craft::lights(g, &mut self.lights);
        self.lights.extend(g.fires.iter().map(|f| {
            let k = (f.1 / 15.0).clamp(0.5, 1.0);
            Light { pos: f.0 + Vec3::Y * 0.6, reach: 14.0 * k, color: vec3(1.0, 0.45, 0.14) * 3.2 * k * flick(f.0.x) }
        }));
        self.lights.extend(g.make.glows(&g.works, night).into_iter().map(|f| Light { pos: f.0, reach: f.1, color: vec3(1.0, 0.45, 0.14) * 2.8 * flick(f.0.x) }));
        if let Some(reach) = g.held_light() {
            let pos = if self.eye.back > 0.5 || self.from.is_some() { g.body.pos + Vec3::Y * 1.3 + ahead(g.body.yaw) * 0.5 } else { self.fist.flame.map_or(c.eye + c.forward() * 0.5, |p| c.eye + world(c) * p) };
            self.lights.push(Light { pos, reach, color: if g.body.tool == Tool::Torch { vec3(1.0, 0.5, 0.17) * 2.6 * flick(0.0) } else { WARM * 2.4 } });
        }
        let lamp = g.progress.fittings().lamp && night > 0.2;
        for b in &g.fleet.boats {
            let s = vessel::spec(b.id);
            if (lamp || s.dives && b.pos.y < -1.5) && !b.moored { self.lights.push(Light { pos: b.pos + b.rotation() * vec3(s.length * 0.5 + 2.0, s.deck + 1.0, 0.0), reach: 26.0, color: vec3(1.0, 0.93, 0.8) * 2.6 }); }
        }
        self.lights.extend(boss::lights(g).map(|(pos, reach, color)| Light { pos, reach, color: color * 1.8 }));
        for m in &g.myths.limbs {
            match (m.id, m.part) {
                (MythId::StElmo, 0) => self.lights.push(Light { pos: m.pos, reach: 9.0, color: vec3(0.45, 0.55, 1.0) * 2.0 * flick(m.phase) }),
                (MythId::Dutchman, 2) => self.lights.push(Light { pos: m.pos, reach: 16.0, color: vec3(0.35, 1.0, 0.6) * 1.8 }),
                _ => {}
            }
        }
        let e = c.eye;
        self.lights.retain(|l| l.pos.is_finite() && l.reach > 0.0);
        self.lights.sort_unstable_by(|a, b| a.pos.distance_squared(e).total_cmp(&b.pos.distance_squared(e)));
        self.lights.truncate(LIGHTS);
    }
    fn wake(&mut self, g: &Game, eye: Vec3) {
        self.wakes.clear();
        for b in &g.fleet.boats {
            let up = b.pos.y - g.water().height(b.pos.x, b.pos.z);
            // Low over the water a wing's wash still furrows it; a sub gone under leaves none.
            let k = if b.airborne { 0.8 * (1.0 - up / 16.0).clamp(0.0, 1.0) } else if up < -1.8 { 0.0 } else { 1.0 };
            if b.speed.abs() * k > 0.4 { self.wakes.push(Wake { pos: vec2(b.pos.x, b.pos.z), yaw: b.yaw, speed: b.speed * k, width: vessel::spec(b.id).beam }); }
        }
        let b = &g.body;
        let way = b.vel.with_y(0.0);
        if b.wet && !b.under && g.helm().is_none() && way.length() > 0.5 { self.wakes.push(Wake { pos: vec2(b.pos.x, b.pos.z), yaw: yaw_of(way), speed: way.length(), width: 0.5 }); }
        let e = vec2(eye.x, eye.z);
        self.wakes.sort_unstable_by(|a, b| a.pos.distance_squared(e).total_cmp(&b.pos.distance_squared(e)));
        self.wakes.truncate(WAKES);
    }
}
/// The eye's space (+x ahead, +y up, +z right) to the world's.
fn world(c: &Camera) -> Quat { turn(c.yaw) * Quat::from_rotation_z(c.pitch) }

/// Ground from the rules' mesh to the renderer's. Runs in the worker.
pub fn ground(m: fas_core::land::GroundMesh) -> ChunkMesh {
    ChunkMesh { origin: m.origin, mesh: MeshData { verts: m.verts.iter().map(|v| Vertex::new(v.pos, v.normal, v.color, if v.sheen > 0.5 { Mat::Sheen } else { Mat::Matte }).ao(v.ao)).collect(), indices: m.indices } }
}
