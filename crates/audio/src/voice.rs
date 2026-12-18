//! One sounding thing: a wave or noise, bent in pitch, filtered, shaped and set to one side. Every effect and every
//! note but the plucked strings is a few of these. They live in a pool: when it is full the least is let go, softly.
use crate::dsp::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wave { Sine, Tri, Saw, Noise, /// A sine bent by another at `fm.0` times its pitch, `fm.1` deep, dying with the note: bells, brass.
    Fm, /// Ragged ticks, as wood sticks and slips, or a dolphin clicks.
    Stick }
/// Which way out: through the place (the water, a cave), straight to the ear, with the ambience, or the ambience close by.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bus { World, Ear, Air, Near }

#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub wave: Wave, pub at: f32, pub f0: f32, pub f1: f32, pub glide: f32, pub gain: f32, pub attack: f32, pub hold: f32, pub decay: f32, pub straight: bool,
    pub pass: Option<Pass>, pub c0: f32, pub c1: f32, pub q: f32, pub fm: (f32, f32), pub vib: (f32, f32), pub trem: (f32, f32), /// How uneven its ticks are; for the music's voices, how much goes to the echo.
    pub jitter: f32, pub pan: f32, pub send: f32, pub dark: f32,
}
/// A note: pitch, level, and how long it takes to die away.
pub fn tone(f: f32, gain: f32, decay: f32) -> Spec {
    Spec { wave: Wave::Sine, at: 0.0, f0: f, f1: f, glide: 0.0, gain, attack: 0.004, hold: 0.0, decay, straight: false, pass: None, c0: 1000.0, c1: 0.0, q: 0.7, fm: (1.0, 0.0), vib: (0.0, 0.0), trem: (0.0, 0.0), jitter: 0.0, pan: 0.0, send: 1.0, dark: 20000.0 }
}
/// A puff of noise about a pitch.
pub fn puff(f: f32, gain: f32, decay: f32) -> Spec { Spec { wave: Wave::Noise, pass: Some(Pass::Band), c0: f, ..tone(100.0, gain, decay) } }
impl Spec {
    pub fn w(self, wave: Wave) -> Self { Self { wave, ..self } }
    pub fn at(self, at: f32) -> Self { Self { at, ..self } }
    /// Bends to another pitch over the whole note (or over `glide` seconds).
    pub fn to(self, f1: f32) -> Self { Self { f1, ..self } }
    pub fn glide(self, glide: f32) -> Self { Self { glide, ..self } }
    pub fn a(self, attack: f32) -> Self { Self { attack, ..self } }
    pub fn h(self, hold: f32) -> Self { Self { hold, ..self } }
    /// Dies in a straight line, as breath does, not as a struck thing.
    pub fn straight(self) -> Self { Self { straight: true, ..self } }
    pub fn low(self, c: f32, q: f32) -> Self { Self { pass: Some(Pass::Low), c0: c, q, ..self } }
    pub fn band(self, c: f32, q: f32) -> Self { Self { pass: Some(Pass::Band), c0: c, q, ..self } }
    pub fn high(self, c: f32, q: f32) -> Self { Self { pass: Some(Pass::High), c0: c, q, ..self } }
    /// Where its filter ends up.
    pub fn sweep(self, c1: f32) -> Self { Self { c1, ..self } }
    pub fn fm(self, ratio: f32, deep: f32) -> Self { Self { wave: Wave::Fm, fm: (ratio, deep), ..self } }
    pub fn vib(self, hz: f32, deep: f32) -> Self { Self { vib: (hz, deep), ..self } }
    pub fn trem(self, hz: f32, deep: f32) -> Self { Self { trem: (hz, deep), ..self } }
    pub fn ragged(self, jitter: f32) -> Self { Self { wave: Wave::Stick, jitter, ..self } }
    pub fn pan(self, pan: f32) -> Self { Self { pan, ..self } }
    pub fn send(self, send: f32) -> Self { Self { send, ..self } }
}

/// What is being added up this block: each way out, and what goes to the reverb and the echo.
pub struct Mix { pub world: [Buf; 2], pub ear: [Buf; 2], pub air: [Buf; 2], pub near: [Buf; 2], pub music: [Buf; 2], pub ring: [Buf; 2], pub echo: [Buf; 2] }
impl Default for Mix { fn default() -> Self { let z = [[0.0; BLOCK]; 2]; Self { world: z, ear: z, air: z, near: z, music: z, ring: z, echo: z } } }
impl Mix { pub fn clear(&mut self) { for b in [&mut self.world, &mut self.ear, &mut self.air, &mut self.near, &mut self.music, &mut self.ring, &mut self.echo] { b[0] = [0.0; BLOCK]; b[1] = [0.0; BLOCK]; } } }

#[derive(Clone, Copy)]
struct Voice {
    on: bool, dying: bool, kept: u8, bus: Option<Bus>, spec: Spec,
    wait: u32, f: f32, bend: f32, bends: u32, cut: f32, cuts: f32, phase: f32, mod_phase: f32, vib: f32, trem: f32, tick: f32,
    env: f32, rise: f32, hold: u32, fall: f32, stage: u8, filter: Svf, dull: f32, dulled: f32, l: f32, r: f32, send: f32, fmd: f32, fmf: f32,
}
impl Voice {
    const OFF: Voice = Voice { on: false, dying: false, kept: 0, bus: None, spec: Spec { wave: Wave::Sine, at: 0.0, f0: 1.0, f1: 1.0, glide: 0.0, gain: 0.0, attack: 0.0, hold: 0.0, decay: 0.0, straight: false, pass: None, c0: 0.0, c1: 0.0, q: 1.0, fm: (1.0, 0.0), vib: (0.0, 0.0), trem: (0.0, 0.0), jitter: 0.0, pan: 0.0, send: 0.0, dark: 0.0 },
        wait: 0, f: 1.0, bend: 1.0, bends: 0, cut: 0.0, cuts: 1.0, phase: 0.0, mod_phase: 0.0, vib: 0.0, trem: 0.0, tick: 0.0, env: 0.0, rise: 0.0, hold: 0, fall: 0.0, stage: 0, filter: Svf::ZERO, dull: 1.0, dulled: 0.0, l: 0.0, r: 0.0, send: 0.0, fmd: 0.0, fmf: 1.0 };
    fn start(s: Spec, bus: Option<Bus>, kept: u8, rate: f32, rng: &mut Rng) -> Self {
        let life = s.attack + s.hold + s.decay;
        let blocks = |sec: f32| (sec * rate / BLOCK as f32).max(1.0);
        let gl = blocks(if s.glide > 0.0 { s.glide } else { life });
        let f0 = clamp(s.f0, 0.1, rate * 0.45); let f1 = clamp(s.f1, 0.1, rate * 0.45);
        let c1 = if s.c1 > 0.0 { s.c1 } else { s.c0 };
        let a = (clamp(s.pan, -1.0, 1.0) + 1.0) * 0.25 * std::f32::consts::PI;
        let fall = (s.decay.max(0.003) * rate).max(8.0);
        // What sticks and slips is wood or bone, not a spark: the corner is taken off each tick.
        let dark = if s.wave == Wave::Stick && s.pass == Some(Pass::Band) { s.dark.min(s.c0.max(c1) * 2.5) } else { s.dark };
        let mut v = Voice { on: true, kept, bus, spec: s, wait: (s.at.max(0.0) * rate) as u32, f: f0, bend: (f1 / f0).powf(1.0 / gl), bends: gl as u32, cut: s.c0.max(10.0), cuts: (c1.max(10.0) / s.c0.max(10.0)).powf(1.0 / blocks(life)),
            rise: 1.0 / (s.attack.max(0.0015) * rate), hold: (s.hold.max(0.0) * rate) as u32, fall: if s.straight { 1.0 / fall } else { (-6.9 / fall).exp() },
            dull: 1.0 - (-TAU * clamp(dark, 50.0, 20000.0) / rate).exp(), l: a.cos() * s.gain, r: a.sin() * s.gain, send: s.send, fmd: s.fm.1, fmf: 0.3f32.powf(1.0 / blocks(life)), ..Self::OFF };
        // Everything starts at nothing.
        if s.wave == Wave::Saw { v.phase = 0.5; }
        if s.vib.0 > 0.0 { v.vib = rng.f(); }
        if s.wave == Wave::Stick { v.phase = 1.0; v.tick = 1.0; }
        v
    }
    fn loud(&self) -> f32 { self.env.max(if self.stage == 0 { 0.5 } else { 0.0 }) * (self.l + self.r) }
    fn render(&mut self, mix: &mut Mix, rng: &mut Rng, rate: f32) {
        if self.wait as usize >= BLOCK { if self.dying { self.on = false; } self.wait -= BLOCK as u32; return; }
        let from = self.wait as usize; self.wait = 0;
        let s = &self.spec;
        let mut buf = [0.0f32; BLOCK];
        let b = &mut buf[from..];
        let mut f = self.f;
        if s.vib.0 > 0.0 { self.vib = wrap(self.vib + s.vib.0 * BLOCK as f32 / rate); f *= 1.0 + s.vib.1 * sine(self.vib) * if s.straight { 1.0 } else { self.env.min(1.0) }; }
        let dt = clamp(f / rate, 0.0, 0.48);
        match s.wave {
            Wave::Sine => for x in b.iter_mut() { *x = sine(self.phase); self.phase = wrap(self.phase + dt); },
            Wave::Tri => for x in b.iter_mut() { *x = triangle(self.phase); self.phase = wrap(self.phase + dt); },
            Wave::Saw => for x in b.iter_mut() { *x = saw(self.phase, dt); self.phase = wrap(self.phase + dt); },
            Wave::Noise => for x in b.iter_mut() { *x = rng.white(); },
            Wave::Fm => { let md = clamp(dt * s.fm.0, 0.0, 0.48); for x in b.iter_mut() { let p = self.phase + self.fmd * 0.159 * sine(self.mod_phase); *x = sine(p - p.floor()); self.phase = wrap(self.phase + dt); self.mod_phase = wrap(self.mod_phase + md); } self.fmd *= self.fmf; }
            Wave::Stick => for x in b.iter_mut() { *x = 0.0; self.phase += dt * self.tick; if self.phase >= 1.0 { self.phase = 0.0; self.tick = 1.0 + s.jitter * rng.white(); *x = (10.0 + 4.0 * rng.white()) * if rng.chance(0.5) { 1.0 } else { -1.0 }; } },
        }
        if self.bends > 0 { self.f *= self.bend; self.bends -= 1; }
        if let Some(pass) = s.pass { self.filter.set(self.cut, s.q, rate); self.cut *= self.cuts; self.filter.run(pass, b); self.filter.rest(); }
        if self.dull < 0.9 { for x in b.iter_mut() { self.dulled += self.dull * (*x - self.dulled); *x = self.dulled; } flush(&mut self.dulled); }
        if s.trem.0 > 0.0 { let d = s.trem.0 / rate; for x in b.iter_mut() { *x *= 1.0 - s.trem.1 * (0.5 - 0.5 * sine(self.trem)); self.trem = wrap(self.trem + d); } }
        let mut env = self.env;
        let mut i = 0;
        let mut over = false;
        // One run for each part of its life, so that the long middle of a note is a short loop.
        while i < b.len() {
            match self.stage {
                // In on a curve with no corner at either end.
                0 => {
                    while i < b.len() && env < 1.0 { env = (env + self.rise).min(1.0); b[i] *= env * env * (3.0 - 2.0 * env); i += 1; }
                    if env >= 1.0 { self.stage = 1; }
                }
                1 => { let k = (self.hold as usize).min(b.len() - i); i += k; self.hold -= k as u32; if self.hold == 0 { self.stage = 2; } }
                _ if s.straight => {
                    for x in &mut b[i..] { env = (env - self.fall).max(0.0); *x *= env * env * (3.0 - 2.0 * env); }
                    over = env <= 0.0;
                    break;
                }
                _ => {
                    for x in &mut b[i..] { env *= self.fall; *x *= (env - 6e-4 * (1.0 - env)).max(0.0); }
                    over = env < 6e-4;
                    break;
                }
            }
        }
        self.env = env;
        if self.dying { let n = b.len() as f32; for (i, x) in b.iter_mut().enumerate() { *x *= 1.0 - (i as f32 + 1.0) / n; } over = true; }
        if over { self.on = false; }
        let out = match self.bus { Some(Bus::World) => &mut mix.world, Some(Bus::Ear) => &mut mix.ear, Some(Bus::Air) => &mut mix.air, Some(Bus::Near) => &mut mix.near, None => &mut mix.music };
        let (o0, o1) = out.split_at_mut(1);
        for i in from..BLOCK { o0[0][i] += buf[i] * self.l; o1[0][i] += buf[i] * self.r; }
        if self.send > 0.001 { for i in from..BLOCK { mix.ring[0][i] += buf[i] * self.l * self.send; mix.ring[1][i] += buf[i] * self.r * self.send; } }
        if self.bus.is_none() && s.jitter > 0.0 { for i in from..BLOCK { mix.echo[0][i] += buf[i] * self.l * s.jitter; mix.echo[1][i] += buf[i] * self.r * s.jitter; } }
    }
}

pub struct Pool { voices: Vec<Voice>, /// How many may sound at once; the rest of the places are for those being let go.
    cap: usize, pub rng: Rng, rate: f32 }
impl Pool {
    pub fn new(cap: usize, rate: f32, seed: u32) -> Self { Self { voices: vec![Voice::OFF; cap + cap / 2], cap, rng: Rng::new(seed), rate } }
    pub fn sounding(&self) -> usize { self.voices.iter().filter(|v| v.on && !v.dying).count() }
    /// `kept`: 0 the first to go when there are too many, 3 the last. `bus`: None for the music.
    pub fn add(&mut self, s: Spec, bus: Option<Bus>, kept: u8) {
        if !(s.gain > 1e-5 && s.f0.is_finite() && s.f1.is_finite() && s.c0.is_finite() && s.gain.is_finite()) { return; }
        if self.sounding() >= self.cap {
            let worst = self.voices.iter().enumerate().filter(|(_, v)| v.on && !v.dying).min_by(|a, b| a.1.kept.cmp(&b.1.kept).then(a.1.loud().total_cmp(&b.1.loud()))).map(|(i, v)| (i, v.kept));
            match worst { Some((i, k)) if k <= kept => self.voices[i].dying = true, _ => return }
        }
        if let Some(i) = self.voices.iter().position(|v| !v.on) { self.voices[i] = Voice::start(s, bus, kept, self.rate, &mut self.rng); }
    }
    pub fn render(&mut self, mix: &mut Mix) { for v in &mut self.voices { if v.on { v.render(mix, &mut self.rng, self.rate); } } }
}

/// A plucked string: a burst of noise going round and round a loop as long as the note, duller each time.
struct Pluck { on: bool, dying: bool, wait: usize, loop_: Vec<f32>, len: usize, at: usize, ap: f32, x1: f32, y1: f32, last: f32, soft: f32, keep: f32, rise: f32, env: f32, l: f32, r: f32, send: f32, echo: f32, quiet: u32 }
pub struct Strings { list: Vec<Pluck>, rate: f32 }
impl Strings {
    pub fn new(n: usize, rate: f32) -> Self {
        let len = (rate / 50.0) as usize + 8;
        Self { list: (0..n).map(|_| Pluck { on: false, dying: false, wait: 0, loop_: vec![0.0; len], len: 2, at: 0, ap: 0.0, x1: 0.0, y1: 0.0, last: 0.0, soft: 0.5, keep: 0.99, rise: 0.0, env: 0.0, l: 0.0, r: 0.0, send: 0.0, echo: 0.0, quiet: 0 }).collect(), rate }
    }
    pub fn sounding(&self) -> usize { self.list.iter().filter(|p| p.on).count() }
    /// `bright` 0..1: nylon under a thumb to a nail on steel. `rings`: seconds to die.
    #[allow(clippy::too_many_arguments)]
    pub fn pluck(&mut self, rng: &mut Rng, at: f32, f: f32, gain: f32, rings: f32, bright: f32, pan: f32, send: f32, echo: f32) {
        if !(f.is_finite() && gain > 1e-5) { return; }
        // One still sounding is let go to make room for the next; this note waits its turn by not being played.
        let Some(i) = self.list.iter().position(|p| !p.on) else { if let Some(p) = self.list.iter_mut().filter(|p| !p.dying).min_by(|a, b| a.last.abs().total_cmp(&b.last.abs())) { p.dying = true; } return; };
        if self.sounding() + 2 > self.list.len() { if let Some(p) = self.list.iter_mut().filter(|p| p.on && !p.dying && p.wait == 0).max_by_key(|p| p.quiet) { p.dying = true; } }
        let p = &mut self.list[i];
        let soft = 0.5 - 0.42 * unit(bright);
        let want = (self.rate / clamp(f, 52.0, 4000.0) - soft).clamp(3.0, p.loop_.len() as f32 - 2.0);
        let len = (want - 0.3).floor(); let part = want - len;
        p.len = len as usize; p.ap = (1.0 - part) / (1.0 + part);
        // The finger's own softness, and where along the string it takes it.
        let mut y = 0.0; let k = 0.25 + 0.6 * bright;
        for x in p.loop_[..p.len].iter_mut() { y += k * (rng.white() - y); *x = y; }
        let hand = (p.len / 7).max(1);
        for j in (hand..p.len).rev() { p.loop_[j] -= 0.7 * p.loop_[j - hand]; }
        let mean = p.loop_[..p.len].iter().sum::<f32>() / p.len as f32;
        let mut e = 1e-9; for x in p.loop_[..p.len].iter_mut() { *x -= mean; e += *x * *x; }
        // Evened out, so that no note jumps out of the rest: its spikes are rounded off before they go round.
        let k = 0.4 / (e / p.len as f32).sqrt(); for x in p.loop_[..p.len].iter_mut() { let v = *x * k; *x = v / (1.0 + 1.6 * v.abs()); }
        let mean = p.loop_[..p.len].iter().sum::<f32>() / p.len as f32; for x in p.loop_[..p.len].iter_mut() { *x -= mean; }
        let a = (clamp(pan, -1.0, 1.0) + 1.0) * 0.25 * std::f32::consts::PI;
        (p.on, p.dying, p.wait, p.at, p.x1, p.y1, p.last, p.soft, p.env, p.quiet) = (true, false, (at.max(0.0) * self.rate) as usize, 0, 0.0, 0.0, 0.0, soft, 0.0, 0);
        p.keep = 0.001f32.powf(1.0 / (rings.max(0.05) * f)).min(0.9999); p.rise = 1.0 / (0.002 * self.rate);
        (p.l, p.r, p.send, p.echo) = (a.cos() * gain, a.sin() * gain, send, echo);
    }
    pub fn render(&mut self, mix: &mut Mix) {
        for p in self.list.iter_mut().filter(|p| p.on) {
            if p.wait >= BLOCK { p.wait -= BLOCK; if p.dying { p.on = false; } continue; }
            let from = p.wait; p.wait = 0;
            let mut peak = 0.0f32;
            for i in from..BLOCK {
                let x = p.loop_[p.at];
                let d = p.keep * ((1.0 - p.soft) * x + p.soft * p.last); p.last = x;
                let y = p.ap * d + p.x1 - p.ap * p.y1; p.x1 = d; p.y1 = y;
                p.loop_[p.at] = y; p.at += 1; if p.at >= p.len { p.at = 0; }
                if p.env < 1.0 { p.env = (p.env + p.rise).min(1.0); }
                let mut o = x * p.env; if p.dying { o *= 1.0 - (i - from + 1) as f32 / (BLOCK - from) as f32; }
                peak = peak.max(o.abs());
                let (l, r) = (o * p.l, o * p.r);
                mix.music[0][i] += l; mix.music[1][i] += r; mix.ring[0][i] += l * p.send; mix.ring[1][i] += r * p.send; mix.echo[0][i] += l * p.echo; mix.echo[1][i] += r * p.echo;
            }
            p.quiet = p.quiet.saturating_add(1);
            // A long enough look to cover its slowest turn, then it is done.
            if p.dying || (peak < 3e-4 && p.quiet > 100) { p.on = false; }
        }
    }
}
