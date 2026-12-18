//! All sound, made by sums: effects, sea, wind, engines and music. Pure Rust; runs inside an AudioWorklet as its own
//! small WASM (worklet.rs), or natively into a WAV for tests.
//!
//! What is made in the world (effects, engines, the air) goes through the place: the water shuts a low-pass over it, a
//! cave rings. What is said to the player, and the music, do not. Sums are done 64 frames at a time and nothing is
//! allocated once a `Synth` is made.
mod beds;
mod cues;
mod dsp;
mod engine;
mod music;
mod score;
mod space;
mod voice;
#[cfg(target_arch = "wasm32")]
mod worklet;
use dsp::*;
use fas_core::{event::Cue, ids::VesselId};
use voice::{Mix, Pool};

pub use cues::{GRASS, SAND, SNOW, STONE, WET, WOOD, from_number, number};

/// What the world sounds like now: sent a few times a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scene {
    pub under: f32, pub wind: f32, pub rain: f32, pub rough: f32, pub night: f32,
    /// How near the surf is, 0 (170 m off or more) to 1.
    pub shore: f32,
    /// Metres under the water.
    pub depth: f32, pub danger: f32,
    /// Which craft, its throttle and its speed, 0..1.
    pub engine: Option<(VesselId, f32, f32)>,
    /// `sea` is a `SeaId` as its number.
    pub chapter: u8, pub sea: u8, pub fire: f32, pub village: f32, pub cave: f32, pub title: bool,
    // ── Added to the first contract ──
    /// Standing on land.
    pub ashore: f32,
    /// The sun going down or coming up.
    pub dusk: f32,
    /// 0 warm to 1 killing cold.
    pub cold: f32,
    /// Which side the surf is on, -1 left to 1 right.
    pub shore_pan: f32,
    /// On timbers that work with the sea: the raft, a hull.
    pub afloat: f32,
    /// What is underfoot: `WOOD`, `SAND`, `STONE`, `GRASS`, `WET` or `SNOW`.
    pub ground: u8,
}
impl Default for Scene {
    fn default() -> Self { Self { under: 0.0, wind: 0.2, rain: 0.0, rough: 0.2, night: 0.0, shore: 0.0, depth: 0.0, danger: 0.0, engine: None, chapter: 1, sea: 0, fire: 0.0, village: 0.0, cave: 0.0, title: false, ashore: 0.0, dusk: 0.0, cold: 0.0, shore_pan: 0.0, afloat: 0.0, ground: WOOD } }
}
/// How many numbers a scene or any other message takes when it is sent.
pub const FIELDS: usize = 24;
impl Scene {
    pub fn numbers(&self) -> [f32; FIELDS] {
        let e = self.engine.map_or([-1.0, 0.0, 0.0], |e| [e.0 as u8 as f32, e.1, e.2]);
        [self.under, self.wind, self.rain, self.rough, self.night, self.shore, self.depth, self.danger, e[0], e[1], e[2], self.chapter as f32, self.sea as f32, self.fire, self.village, self.cave, self.title as u8 as f32, self.ashore, self.dusk, self.cold, self.shore_pan, self.afloat, self.ground as f32, 0.0]
    }
    pub fn from_numbers(n: &[f32; FIELDS]) -> Self {
        let engine = if n[8] >= 0.0 { VesselId::ALL.get(n[8] as usize).map(|&id| (id, unit(n[9]), unit(n[10]))) } else { None };
        Self { under: unit(n[0]), wind: unit(n[1]), rain: unit(n[2]), rough: unit(n[3]), night: unit(n[4]), shore: unit(n[5]), depth: clamp(n[6], 0.0, 1e4), danger: unit(n[7]), engine, chapter: n[11] as u8, sea: n[12] as u8, fire: unit(n[13]), village: unit(n[14]), cave: unit(n[15]), title: n[16] > 0.5, ashore: unit(n[17]), dusk: unit(n[18]), cold: unit(n[19]), shore_pan: clamp(n[20], -1.0, 1.0), afloat: unit(n[21]), ground: n[22] as u8 }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volumes { pub master: f32, pub effects: f32, pub ambience: f32, pub music: f32 }
impl Default for Volumes { fn default() -> Self { Self { master: 0.8, effects: 1.0, ambience: 0.8, music: 0.6 } } }

/// A stereo low-pass of four poles, for the place.
#[derive(Clone, Copy)]
struct Shut { f: [[Svf; 2]; 2], hz: f32 }
impl Shut {
    fn run(&mut self, hz: f32, share: f32, rate: f32, buf: &mut [Buf; 2]) {
        self.hz *= (hz / self.hz).powf(share);
        // Wide open it is left out, once it has had time to get there.
        if self.hz > 15500.0 { self.f = [[Svf::ZERO; 2]; 2]; return; }
        for (c, b) in buf.iter_mut().enumerate() { for (f, q) in self.f[c].iter_mut().zip([0.54, 1.1]) { f.set(self.hz, q, rate); f.run(Pass::Low, b); f.rest(); } }
    }
}

pub struct Synth {
    pub rate: f32, scene: Scene, /// Nothing sounds until it has been told where it is.
    heard: bool, volumes: Volumes, levels: [Glide; 3], master: Glide, duck: f32,
    pool: Pool, rng: Rng, cues: cues::Cues, beds: beds::Beds, engines: engine::Engines, music: music::Music, reverb: space::Reverb, echo: space::Echo, limiter: space::Limiter, shut: Shut, hush: Shut,
    mix: Box<Mix>, out: [Buf; 2], at: usize,
}
impl Synth {
    pub fn new(rate: f32) -> Self { Self::seeded(rate, 0) }
    /// The same, but with a chance of its own: another seed, another order of tunes, gusts and waves.
    pub fn seeded(rate: f32, seed: u32) -> Self {
        let rate = clamp(rate, 8000.0, 192_000.0);
        let shut = Shut { f: [[Svf::ZERO; 2]; 2], hz: 18000.0 };
        Self {
            rate, scene: Scene::default(), heard: false, volumes: Volumes::default(), levels: [Glide::at(1.0); 3], master: Glide::at(1.0), duck: 0.0,
            pool: Pool::new(48, rate, 0xc0e5 ^ seed), rng: Rng::new(0x5ea), cues: cues::Cues::default(), beds: beds::Beds::new(rate, seed), engines: engine::Engines::new(rate), music: music::Music::new(rate, seed), reverb: space::Reverb::new(rate), echo: space::Echo::new(rate), limiter: space::Limiter::new(rate), shut, hush: shut,
            mix: Box::default(), out: [[0.0; BLOCK]; 2], at: BLOCK,
        }
    }
    /// A sound: `pan` -1 left to 1 right, `far` metres, `gain` 0..1.
    pub fn cue(&mut self, c: Cue, gain: f32, pan: f32, far: f32) { let key = self.music.key(); self.cues.play(&mut self.pool, c, gain, pan, far, self.scene.ground, self.scene.under > 0.5, &key); }
    /// Something has noticed you and is coming (`close` false), or it is on you and now is the moment to strike (true).
    pub fn warn(&mut self, close: bool, pan: f32) { self.cues.wild(&mut self.pool, if close { cues::Wild::Mark } else { cues::Wild::Stalk }, 1.0, pan); }
    pub fn scene(&mut self, s: Scene) { let s = Scene::from_numbers(&s.numbers()); self.scene = s; self.heard = true; self.music.scene(&s); }
    pub fn volumes(&mut self, v: Volumes) { self.volumes = Volumes { master: unit(v.master), effects: unit(v.effects), ambience: unit(v.ambience), music: unit(v.music) }; }
    /// Fills both with what comes next. Any length will do; no more is written than the shorter holds.
    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        left[n..].fill(0.0);
        right[n..].fill(0.0);
        let mut i = 0;
        while i < n {
            if self.at >= BLOCK { self.block(); self.at = 0; }
            let k = (BLOCK - self.at).min(n - i);
            left[i..i + k].copy_from_slice(&self.out[0][self.at..self.at + k]);
            right[i..i + k].copy_from_slice(&self.out[1][self.at..self.at + k]);
            i += k;
            self.at += k;
        }
    }
    /// How many voices are sounding now, and which piece is playing: for tests and for looking into it.
    pub fn looking(&self) -> (usize, Option<&'static str>) { (self.pool.sounding() + self.music.voices(), self.music.playing()) }

    fn block(&mut self) {
        let (rate, dt) = (self.rate, BLOCK as f32 / self.rate);
        let s = self.scene;
        self.mix.clear();
        self.cues.tick(dt);
        if self.heard {
            if let Some((w, gain, pan)) = self.beds.run(&s, &mut self.mix) { self.cues.wild(&mut self.pool, w, gain, pan); }
            if self.beds.chance(dt * beds::Beds::gulls(&s) / 60.0) { let (g, p, f) = (self.beds.range(0.4, 0.9), self.beds.range(-0.9, 0.9), self.beds.range(40.0, 190.0)); self.cue(Cue::GullCry, g, p, f); }
            self.engines.run(s.engine, &mut self.rng, &mut self.mix.world);
        }
        self.pool.render(&mut self.mix);
        let mix = &mut *self.mix;
        // The voices' own share to the reverb was put in as they sounded; the place says how much of it comes back.
        let (cave, under) = (s.cave, s.under);
        let send = 0.55 + 1.1 * cave + 0.35 * under;
        for b in &mut mix.ring { for x in b { *x *= send; } }
        if cave + under > 0.01 { for c in 0..2 { for i in 0..BLOCK { mix.ring[c][i] += (mix.world[c][i] + mix.air[c][i]) * (0.3 * cave + 0.15 * under); } } }
        let dry: [Buf; 2] = mix.ring;
        mix.ring = [[0.0; BLOCK]; 2];

        self.music.run(mix);
        self.echo.run(&mix.echo, &mut mix.music, &mut mix.ring);
        for c in 0..2 { for i in 0..BLOCK { mix.ring[c][i] = mix.ring[c][i] * 0.8; } }

        let v = self.volumes;
        let settle = share(dt, 0.06);
        // The slider's lower half is worth having: loudness goes by the square.
        let curve = |x: f32| x * x;
        self.master.toward(curve(v.master) * 1.56, settle);
        self.duck += (self.cues.duck - self.duck) * share(dt, if self.cues.duck > self.duck { 0.06 } else { 0.7 });
        for (g, to) in self.levels.iter_mut().zip([curve(v.effects), curve(v.ambience) * 1.56 * 1.25, curve(v.music) * 2.78 * 1.5 * (1.0 - self.duck)]) { g.toward(to, settle); }
        let [fx, amb, mus] = &mut self.levels;
        // Each bus at its level, and what rings of it at the same.
        for i in 0..BLOCK {
            let (f, a, m) = (fx.next(), amb.next(), mus.next());
            for c in 0..2 {
                mix.world[c][i] = mix.world[c][i] * f + mix.air[c][i] * a;
                mix.ear[c][i] = mix.ear[c][i] * f + mix.near[c][i] * a;
                mix.music[c][i] *= m;
                mix.ring[c][i] = mix.ring[c][i] * m + dry[c][i] * f.max(a * 0.5);
            }
        }
        let (secs, tone) = (1.3 + 2.1 * cave + 1.0 * under, 4800.0 - 2900.0 * cave.max(under * 1.2));
        self.reverb.place(secs, tone, share(dt, 0.3));
        self.reverb.run(&mix.ring, &mut mix.music);
        // Under the water everything above a murmur is taken off, more the deeper; the music only loses its edge.
        let cutoff = if under > 0.02 { (500.0 / (1.0 + 0.22 * s.depth / 12.0)).max(180.0) } else { 18000.0 };
        let settle = share(dt, 0.09);
        self.shut.run(lerp(18000f32.ln(), cutoff.ln(), under).exp(), settle, rate, &mut mix.world);
        self.hush.run(lerp(18000f32.ln(), 2600f32.ln(), under).exp(), settle, rate, &mut mix.music);
        for i in 0..BLOCK { let g = self.master.next(); for c in 0..2 { self.out[c][i] = (mix.world[c][i] + mix.ear[c][i] + mix.music[c][i]) * g; } }
        self.limiter.run(&mut self.out);
    }
}

#[cfg(test)]
mod tests;
