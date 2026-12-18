//! The page's side of the sound: what happened and what it is like here, told to the synth (crates/audio), which runs on a
//! thread of its own in web/audio-worklet.js. Anything that goes wrong leaves the game silent and says nothing.
use crate::settings::Settings;
use fas_audio::{FIELDS, GRASS, SAND, SNOW, STONE, Scene, WET, WOOD, number};
use fas_core::{body::Mode, clock, event::{Cue, Event}, game::Game, ids::Species, input::Difficulty, land::Ground, math::{TAU, ahead, smoothstep}, solid::On, vessel};
use glam::{Vec2, Vec3, vec3};
use js_sys::{ArrayBuffer, Float32Array, Reflect};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{AudioContext, AudioWorkletNode, AudioWorkletNodeOptions, Response};

/// Surf is heard from this far off, metres.
const SURF: f32 = 168.0;

#[derive(Default)]
struct Line {
    ctx: Option<AudioContext>, node: Option<AudioWorkletNode>, /// What was last said of each, for when there is somebody to hear it.
    scene: Option<[f32; FIELDS]>, volumes: [f32; 4],
}
impl Line {
    fn send(&self, kind: f32, rest: &[f32]) {
        let Some(port) = self.node.as_ref().and_then(|n| n.port().ok()) else { return };
        let m = Float32Array::new_with_length(rest.len() as u32 + 1);
        m.set_index(0, kind);
        for (i, v) in rest.iter().enumerate() { m.set_index(i as u32 + 1, if v.is_finite() { *v } else { 0.0 }); }
        let _ = port.post_message(&m);
    }
}

pub struct Sound { line: Rc<RefCell<Line>>, begun: bool, away: bool, worklet: String, wasm: String, title: Option<bool>, /// A shark was coming at the last look, and whether its moment had come.
    hunted: bool, marked: bool }
impl Default for Sound { fn default() -> Self { Self::new() } }
impl Sound {
    /// Makes nothing yet: a page may only start its sound from inside a press (`resume`).
    pub fn new() -> Self { Self::from("audio-worklet.js", "audio.wasm") }
    /// The same, with its two files under other names.
    pub fn from(worklet: &str, wasm: &str) -> Self { Self { line: Rc::new(RefCell::new(Line { volumes: [0.8, 1.0, 0.8, 0.6], ..Default::default() })), begun: false, away: false, worklet: worklet.into(), wasm: wasm.into(), title: None, hunted: false, marked: false } }

    /// After a press: starts the sound, or wakes it. Cheap to call again.
    pub fn resume(&mut self) {
        if self.away { return; }
        if self.begun { if let Some(c) = &self.line.borrow().ctx && c.state() == web_sys::AudioContextState::Suspended { let _ = c.resume().map(quietly); } return; }
        self.begun = true;
        let Ok(ctx) = AudioContext::new() else { return };
        let _ = ctx.resume().map(quietly);
        self.line.borrow_mut().ctx = Some(ctx.clone());
        let (line, worklet, wasm) = (self.line.clone(), self.worklet.clone(), self.wasm.clone());
        spawn_local(async move { let _ = open(ctx, line, &worklet, &wasm).await; });
    }

    /// Something happened. `ear` is where the listener is, `yaw` the way they face.
    pub fn hear(&mut self, e: &Event, ear: Vec3, yaw: f32) {
        let (c, at, g) = match e {
            Event::Sound(c, at, g) => (*c, *at, *g),
            // Most splashes are only said as water thrown up; one that is also said as a sound is heard once.
            Event::Splash(p, g) if *g > 0.04 => (Cue::Splash, Some(*p), g * 0.8),
            _ => return,
        };
        let (pan, far) = at.map_or((0.0, 0.0), |p| place(p - ear, yaw));
        self.line.borrow().send(0.0, &[number(c) as f32, g, pan, far]);
    }

    /// Whether the title is up. Left unsaid, the title's own world is known by its name.
    pub fn title(&mut self, on: bool) { self.title = Some(on); }

    /// What it is like here: a few times a second.
    pub fn scene(&mut self, g: &Game) {
        let title = self.title.unwrap_or(g.world.seed == "free at sea" && g.world.name.is_empty() && g.world.difficulty == Difficulty::Creative);
        // A shark noticing you, and the moment to strike, are told by nothing else.
        let a = if title { None } else { g.life.attack.as_ref() };
        let marked = a.is_some_and(|a| a.ring <= a.mark.0.max(a.mark.1) && a.ring >= a.mark.0.min(a.mark.1));
        if let Some(a) = a {
            let pan = place(a.from - g.body.eye(), g.body.yaw).0;
            if !self.hunted { self.line.borrow().send(3.0, &[0.0, pan]); }
            if marked && !self.marked { self.line.borrow().send(3.0, &[1.0, pan]); }
        }
        (self.hunted, self.marked) = (a.is_some(), marked);
        let n = derive(g, title).numbers();
        let mut line = self.line.borrow_mut();
        if line.scene != Some(n) { line.send(1.0, &n); line.scene = Some(n); }
    }

    pub fn volumes(&mut self, s: &Settings) {
        let v = [s.master, s.effects, s.ambience, s.music];
        let mut line = self.line.borrow_mut();
        line.volumes = v;
        line.send(2.0, &v);
    }

    /// The page is hidden, or is back.
    pub fn suspend(&mut self, away: bool) {
        self.away = away;
        if let Some(c) = &self.line.borrow().ctx { let _ = if away { c.suspend() } else { c.resume() }.map(quietly); }
    }
}

/// A promise nobody waits for: if it is refused, that is all right.
fn quietly(p: js_sys::Promise) { spawn_local(async move { let _ = JsFuture::from(p).await; }); }

async fn open(ctx: AudioContext, line: Rc<RefCell<Line>>, worklet: &str, wasm: &str) -> Result<(), JsValue> {
    // Not there at all on a page that is not served safely.
    if Reflect::get(&ctx, &"audioWorklet".into())?.is_undefined() { return Err("no worklet".into()); }
    let win = web_sys::window().ok_or("no window")?;
    let got: Response = JsFuture::from(win.fetch_with_str(wasm)).await?.dyn_into()?;
    if !got.ok() { return Err("no wasm".into()); }
    let bytes: ArrayBuffer = JsFuture::from(got.array_buffer()?).await?.dyn_into()?;
    JsFuture::from(ctx.audio_worklet()?.add_module(worklet)?).await?;
    let o = AudioWorkletNodeOptions::new();
    o.set_number_of_inputs(0);
    o.set_number_of_outputs(1);
    Reflect::set(&o, &"outputChannelCount".into(), &js_sys::Array::of1(&2.into()))?;
    let node = AudioWorkletNode::new_with_options(&ctx, "free-at-sea", &o)?;
    node.port()?.post_message(&bytes)?;
    node.connect_with_audio_node(&ctx.destination())?;
    let mut l = line.borrow_mut();
    l.node = Some(node);
    let v = l.volumes;
    l.send(2.0, &v);
    if let Some(s) = l.scene { l.send(1.0, &s); }
    Ok(())
}

/// Which side a thing is on (-1 left to 1 right) and how far off. One at arm's length is in both ears.
fn place(to: Vec3, yaw: f32) -> (f32, f32) {
    let far = to.length();
    if !far.is_finite() { return (0.0, 0.0); }
    let f = ahead(yaw);
    (to.dot(vec3(-f.z, 0.0, f.x)) / far.max(1.0) * 0.85 * (far / 3.0).min(1.0), far)
}

/// How near the surf is, 0 to 1, and which way: where land gives to sea, looked for in rings about the ear.
fn surf(g: &Game, at: Vec3) -> (f32, f32) {
    const WAYS: usize = 12;
    let here = g.land.height(at.x, at.z) > 0.0;
    for r in [4.0, 8.4, 14.4, 22.8, 33.6, 48.0, 67.2, 93.6, 126.0, SURF] {
        let mut way = Vec2::ZERO;
        let mut n = 0;
        for k in 0..WAYS {
            let a = k as f32 / WAYS as f32 * TAU;
            let d = Vec2::from_angle(a);
            if (g.land.height(at.x + d.x * r, at.z + d.y * r) > 0.0) != here { way += d; n += 1; }
        }
        if n > 0 { let near = 1.0 - r / SURF; return (near * near, place(vec3(way.x, 0.0, way.y) * 10.0, g.body.yaw).0); }
    }
    (0.0, 0.0)
}

fn derive(g: &Game, title: bool) -> Scene {
    let b = &g.body;
    let eye = b.eye();
    let night = g.clock.night();
    let rough = g.weather.rough;
    let floor = b.floor.as_ref().map(|f| f.on);
    let depth = (g.water().height(eye.x, eye.z) - eye.y).max(0.0);
    let cave = if g.land.in_cave(eye) { 1.0 } else { 0.0 };
    let (shore, shore_pan) = surf(g, eye);
    let boat = g.helm().and_then(|n| g.fleet.boats.get(n as usize));
    let engine = boat.map(|v| { let s = v.speed.abs() / vessel::spec(v.id).speed.max(1.0); (v.id, if v.fuel > 0.0 || vessel::spec(v.id).drive == vessel::Drive::Wind { v.throttle.abs() } else { 0.0 }, s.min(1.0)) });
    // The wind past the ear: the weather's, what one's own way makes, and more of it up high.
    let way = boat.map_or(b.vel, |v| v.vel).length();
    let wind = (0.12 + 0.75 * rough + way / 60.0 + smoothstep(8.0, 120.0, eye.y) * 0.35).min(1.0);
    let near = |p: Vec3, full: f32, gone: f32| 1.0 - smoothstep(full, gone, p.distance(eye));
    let fire = g.fires.iter().map(|f| near(f.0, 1.5, 14.0)).fold(0.0, f32::max);
    let village = g.villages.list.iter().map(|v| { let d = v.pos.distance(Vec2::new(eye.x, eye.z)) - v.radius; 1.0 - smoothstep(0.0, 70.0, d) }).fold(0.0, f32::max);
    // What is after you: a shark's ring closing, a Gaunt in the dark, a legend, the last of the breath, the last life.
    let shark = g.life.attack.as_ref().map_or(0.0, |a| 1.0 - 0.45 * a.ring.clamp(0.0, 1.0));
    let gaunt = if night > 0.3 { g.life.animals.iter().filter(|a| a.species == Species::Gaunt).map(|a| 0.85 * near(a.pos, 5.0, 34.0)).fold(0.0, f32::max) } else { 0.0 };
    let myth = if g.myths.now.is_some() { 0.55 } else { 0.0 };
    let breath = if b.under { 0.8 * (1.0 - smoothstep(0.08, 0.3, b.breath / b.fit.breath.max(1.0))) } else { 0.0 };
    let danger = if title { 0.0 } else { shark.max(gaunt).max(myth).max(breath) };
    let ashore = matches!(floor, Some(On::Ground | On::Rock)) && b.pos.y > 0.15;
    let ground = match floor {
        Some(On::Ground | On::Rock) if b.pos.y < 0.12 => WET,
        Some(On::Rock) => STONE,
        Some(On::Ground) => match g.land.ground_at(b.pos) { Ground::Sand | Ground::Clay | Ground::Coral => SAND, Ground::Soil | Ground::Grass => GRASS, Ground::Mud => WET, Ground::Snow => SNOW, _ => STONE },
        _ => WOOD,
    };
    // The low sun, either side of the day.
    let at = g.clock.at;
    let dusk = (smoothstep(0.5, clock::DUSK, at) * (1.0 - smoothstep(0.68, clock::NIGHT, at))).max(smoothstep(clock::DAWN, 0.97, at)).max(1.0 - smoothstep(0.02, 0.06, at));
    Scene {
        under: if b.under { 1.0 } else { 0.0 }, wind, rain: g.weather.rain, rough, night, shore, depth, danger, engine: if title { None } else { engine },
        chapter: g.progress.chapter, sea: g.sea as u8, fire, village, cave, title, ashore: if ashore { 1.0 } else { 0.0 }, dusk, cold: g.climate.cold, shore_pan,
        afloat: if matches!(floor, Some(On::Deck | On::Stair | On::Hull)) || matches!(b.mode, Mode::Helm(_) | Mode::Asleep) { 1.0 } else { 0.0 }, ground,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fas_core::math::{wrap, yaw_of};
    #[test]
    fn right_is_right() {
        // Facing north (-z), east (+x) is on the right hand.
        let yaw = yaw_of(vec3(0.0, 0.0, -1.0));
        assert!(wrap(yaw + TAU / 4.0).abs() < 1e-5);
        let (pan, far) = place(vec3(30.0, 0.0, 0.0), yaw);
        assert!(pan > 0.8 && (far - 30.0).abs() < 1e-3);
        assert!(place(vec3(-30.0, 0.0, 0.0), yaw).0 < -0.8 && place(vec3(0.0, 0.0, -30.0), yaw).0.abs() < 1e-3);
        assert_eq!(place(Vec3::ZERO, yaw), (0.0, 0.0));
    }
}
