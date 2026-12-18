//! The air of a place (ambience.ts): the sea, the wind, the rain, insects, the water's own weight, a cave, a village, a
//! fire. Each is noise or small tones that swell and fall on their own time; nothing in it loops.
use crate::{Scene, cues::Wild, dsp::*, voice::Mix};

/// A tiny struck thing: a raindrop, a spit from the fire, a shrimp's snap. Two sums a sample.
#[derive(Clone, Copy, Default)]
struct Ping { on: bool, wait: u8, re: f32, im: f32, c: f32, s: f32, l: f32, r: f32 }
struct Pings { list: [Ping; 20], next: usize }
impl Pings {
    fn hit(&mut self, rng: &mut Rng, hz: f32, gain: f32, secs: f32, pan: f32, rate: f32) {
        let p = &mut self.list[self.next];
        self.next = (self.next + 1) % 20;
        if p.on { return; }
        let keep = (-6.9 / (secs * rate)).exp();
        let a = TAU * hz / rate;
        let side = (clamp(pan, -1.0, 1.0) + 1.0) * 0.25 * std::f32::consts::PI;
        *p = Ping { on: true, wait: (rng.next() >> 8) as u8 % BLOCK as u8, re: 1.0, im: 0.0, c: a.cos() * keep, s: a.sin() * keep, l: side.cos() * gain, r: side.sin() * gain };
    }
    fn run(&mut self, out: &mut [Buf; 2]) {
        for p in self.list.iter_mut().filter(|p| p.on) {
            for i in p.wait as usize..BLOCK { let (re, im) = (p.re * p.c - p.im * p.s, p.re * p.s + p.im * p.c); (p.re, p.im) = (re, im); out[0][i] += im * p.l; out[1][i] += im * p.r; }
            p.wait = 0;
            if p.re.abs() + p.im.abs() < 1e-3 { p.on = false; }
        }
    }
}

/// One wave: it gathers, breaks and draws back, then the next takes its time.
#[derive(Clone, Copy)]
struct Wave { t: f32, long: f32, size: f32, pan: f32, gain: [Glide; 2], low: Svf, high: Svf, fizz: [Glide; 2] }
/// A cricket: a high tone, pulsed, in phrases.
#[derive(Clone, Copy)]
struct Cricket { hz: f32, pulse: f32, pan: f32, p: f32, q: f32, sing: f32, left: f32, level: Glide }

pub struct Beds {
    rate: f32, rng: Rng, pink: [[f32; 3]; 2], brown: [f32; 2],
    deep: [Glide; 2], deep_f: [Svf; 2], lap: [Glide; 2], lap_f: [Svf; 2], crest: [Glide; 2], crest_f: [Svf; 2], heave: [Drift; 2], slop: [Drift; 2], waves: [Wave; 4],
    wind: [Glide; 2], wind_f: [Svf; 2], wind_g: [Svf; 2], gust: [Drift; 2], pipe: Glide, pipe_f: Svf, wander: Drift,
    rain: [Glide; 2], rain_f: [Svf; 2], patter: Drift, crickets: [Cricket; 4],
    weight: [Glide; 2], weight_f: [Svf; 2], room: [Glide; 2], room_f: [Svf; 2],
    crowd: [Glide; 2], crowd_f: [[Svf; 2]; 2], talk: [Drift; 2], fire: Glide, fire_f: [Svf; 2], lick: Drift,
    air: Pings, near: Pings,
}
impl Beds {
    pub fn new(rate: f32, seed: u32) -> Self {
        let (g, f, d) = ([Glide::default(); 2], [Svf::ZERO; 2], Drift::new(0.5));
        let wave = |i: usize| Wave { t: 0.22 * i as f32, long: 6.0 + i as f32, size: 0.7, pan: [-0.5, 0.4, 0.0, 0.7][i], gain: g, low: Svf::ZERO, high: Svf::ZERO, fizz: g };
        let cricket = |hz, pulse, pan| Cricket { hz, pulse, pan, p: 0.0, q: 0.0, sing: 0.0, left: 1.0, level: Glide::default() };
        Self {
            rate, rng: Rng::new(0xbed5 ^ seed), pink: [[0.0; 3]; 2], brown: [0.0; 2], deep: g, deep_f: f, lap: g, lap_f: f, crest: g, crest_f: f, heave: [d; 2], slop: [d; 2], waves: [wave(0), wave(1), wave(2), wave(3)],
            wind: g, wind_f: f, wind_g: f, gust: [d; 2], pipe: Glide::default(), pipe_f: Svf::ZERO, wander: d, rain: g, rain_f: f, patter: d,
            crickets: [cricket(3050.0, 17.0, -0.6), cricket(2620.0, 13.5, 0.5), cricket(4150.0, 29.0, 0.1), cricket(3380.0, 15.2, 0.85)],
            weight: g, weight_f: f, room: g, room_f: f, crowd: g, crowd_f: [f; 2], talk: [d; 2], fire: Glide::default(), fire_f: f, lick: d,
            air: Pings { list: [Ping::default(); 20], next: 0 }, near: Pings { list: [Ping::default(); 20], next: 0 },
        }
    }

    /// One block of it. A single sound the place calls for now is handed back: which, how loud, from which side.
    pub fn run(&mut self, s: &Scene, mix: &mut Mix) -> Option<(Wild, f32, f32)> {
        let Self { rng, rate, .. } = self;
        let rate = *rate;
        let dt = BLOCK as f32 / rate;
        let (slow, quick) = (share(dt, 0.8), share(dt, 0.15));
        let under = unit(s.under);
        let open = 1.0 - under;
        let cave = unit(s.cave);
        // Down a shaft the world above comes faintly; indoors of the hills it is a murmur.
        let sky = open * (1.0 - 0.85 * cave);
        let inland = unit(s.ashore) * (1.0 - unit(s.shore));
        let cold = unit(s.cold);

        // The three noises everything is cut from.
        let (mut white, mut pink, mut brown) = ([[0.0f32; BLOCK]; 2], [[0.0f32; BLOCK]; 2], [[0.0f32; BLOCK]; 2]);
        for c in 0..2 {
            let p = &mut self.pink[c];
            let b = &mut self.brown[c];
            for i in 0..BLOCK {
                let w = rng.white();
                white[c][i] = w;
                p[0] = 0.99765 * p[0] + w * 0.0990460;
                p[1] = 0.96300 * p[1] + w * 0.2965164;
                p[2] = 0.57000 * p[2] + w * 1.0526913;
                pink[c][i] = (p[0] + p[1] + p[2] + w * 0.1848) * 0.2;
                *b = (*b + 0.02 * w) * 0.996;
                brown[c][i] = *b * 5.0;
            }
        }

        // ── The sea ──
        let rough = unit(s.rough);
        let sea = (open * (1.0 - 0.7 * inland) + 0.45 * under) * (1.0 - 0.65 * cave);
        for c in 0..2 {
            let h = self.heave[c].tick(dt, rng, (2.5, 6.0), 1.8);
            let l = self.slop[c].tick(dt, rng, (0.35, 1.3), 0.35);
            self.deep[c].toward(sea * (0.07 + 0.24 * rough) * (0.45 + 0.8 * h), slow);
            self.deep_f[c].set(190.0 + 200.0 * rough + 90.0 * h, 0.5, rate);
            self.lap[c].toward(sea * (0.075 + 0.16 * rough) * (0.2 + 1.2 * l * l) * (0.6 + 0.6 * h), quick);
            self.lap_f[c].set(480.0 + 520.0 * rough + 300.0 * l, 0.6, rate);
            self.crest[c].toward(sea * 0.055 * rough * rough * (0.2 + l), quick);
            self.crest_f[c].set(2300.0, 0.6, rate);
            let o = &mut mix.air[c];
            for i in 0..BLOCK { o[i] += self.deep_f[c].band(brown[c][i]) * self.deep[c].next() + self.lap_f[c].band(pink[c][i]) * self.lap[c].next(); }
            if !self.crest[c].silent() { for i in 0..BLOCK { o[i] += self.crest_f[c].high(pink[c][i]) * self.crest[c].next(); } } else { self.crest[c].skip(); }
            self.deep_f[c].rest(); self.lap_f[c].rest(); self.crest_f[c].rest();
        }
        // Waves breaking: on the beach beside you, or, in a blow, all about.
        let surf = unit(s.shore) * sea;
        for (n, w) in self.waves.iter_mut().enumerate() {
            let beach = n < 3;
            let level = if beach { surf * (0.10 + 0.14 * rough) } else { 0.0 }.max(sea * rough * rough * 0.13);
            w.t += dt / w.long;
            if w.t >= 1.0 { w.t = 0.0; w.long = rng.range(5.0, 9.5) - 2.0 * rough; w.size = rng.range(0.45, 1.0); w.pan = clamp(if surf > 0.1 { s.shore_pan * 0.7 } else { 0.0 } + rng.range(-0.5, 0.5), -1.0, 1.0); }
            // Gathers for a third of its time, goes over, and runs out up the sand.
            let x = w.t / 0.34;
            let body = if x < 1.0 { x * x * (0.25 + 0.75 * x) } else { (-(w.t - 0.34) * 7.0).exp() };
            let fizz = if x < 1.0 { 0.6 * x.powi(5) } else { let u = (w.t - 0.34) / 0.66; (1.0 - u) * (1.0 - u) * (0.6 + 0.6 * (u * 9.0).min(1.0)) };
            let a = (w.pan + 1.0) * 0.25 * std::f32::consts::PI;
            for (c, k) in [a.cos(), a.sin()].into_iter().enumerate() { w.gain[c].to(1.9 * level * w.size * body * k); w.fizz[c].to(0.6 * level * w.size * fizz * k); }
            if w.gain.iter().chain(&w.fizz).all(|g| g.silent()) { for g in w.gain.iter_mut().chain(&mut w.fizz) { g.skip(); } continue; }
            w.low.set(260.0 + 1900.0 * body * body, 0.6, rate);
            w.high.set(1500.0 + 1400.0 * w.t, 0.6, rate);
            for i in 0..BLOCK {
                let x = match n { 0 => pink[0][i], 1 => pink[1][i], 2 => 0.7 * (pink[0][i] + pink[1][i]), _ => 0.7 * (pink[0][i] - pink[1][i]) };
                let (b, f) = (w.low.low(x), w.high.high(x));
                for c in 0..2 { mix.air[c][i] += b * w.gain[c].next() + f * w.fizz[c].next(); }
            }
            w.low.rest(); w.high.rest();
        }

        // ── The wind ──
        let wind = unit(s.wind);
        for c in 0..2 {
            let g = self.gust[c].tick(dt, rng, (2.0, 7.0), 1.6);
            self.wind[c].toward(sky * 0.13 * wind * (0.35 + 0.9 * g), quick);
            self.wind_f[c].set(300.0 + 420.0 * wind + 260.0 * g, 0.6, rate);
            self.wind_g[c].set(2400.0, 0.5, rate);
            if self.wind[c].silent() { self.wind[c].skip(); continue; }
            for i in 0..BLOCK { let x = self.wind_f[c].band(white[c][i]); mix.air[c][i] += self.wind_g[c].low(x) * self.wind[c].next(); }
            self.wind_f[c].rest(); self.wind_g[c].rest();
        }
        // Across an edge, where it is cold or blowing hard: low, and wandering, so that it never pipes.
        let edge = self.wander.tick(dt, rng, (2.0, 6.0), 2.5);
        self.pipe.toward(sky * 0.05 * unit((wind - 0.15) / 0.6) * (0.35 + 0.65 * cold) * (0.2 + self.gust[0].v), slow);
        if !self.pipe.silent() { self.pipe_f.set(560.0 + 420.0 * edge, 18.0, rate); for i in 0..BLOCK { let x = self.pipe_f.band(white[0][i]) * self.pipe.next(); mix.air[0][i] += x; mix.air[1][i] += 0.6 * x; } self.pipe_f.rest(); } else { self.pipe.skip(); }

        // ── The rain ──
        let rain = unit(s.rain);
        let p = self.patter.tick(dt, rng, (1.5, 5.0), 1.5);
        for c in 0..2 {
            self.rain[c].toward(rain * (0.10 * sky * (0.75 + 0.5 * p) + 0.10 * under), slow);
            if self.rain[c].silent() { self.rain[c].skip(); continue; }
            self.rain_f[c].set(1500.0 - 1100.0 * under, 0.5, rate);
            for i in 0..BLOCK { mix.air[c][i] += self.rain_f[c].high(pink[c][i]) * self.rain[c].next(); }
            self.rain_f[c].rest();
        }
        if rain * sky > 0.02 && rng.chance(dt * 110.0 * rain) { let (f, g, t, q) = (rng.range(1800.0, 6200.0), rng.range(0.004, 0.022) * sky, rng.range(0.004, 0.016), rng.range(-1.0, 1.0)); self.air.hit(rng, f, g, t, q, rate); }

        // ── The night ashore ──
        let warm = unit(1.0 - 2.5 * cold) * (1.0 - rain) * unit(1.4 - 1.6 * rough);
        let chirps = sky * warm * unit(s.ashore) * unit((s.night - 0.45) / 0.3) * (0.4 + 0.6 * inland);
        for (n, k) in self.crickets.iter_mut().enumerate() {
            k.left -= dt;
            if k.left <= 0.0 { k.sing = if k.sing > 0.0 { 0.0 } else { rng.range(0.5, 1.0) }; k.left = if k.sing > 0.0 { rng.range(0.6, 3.2) } else { rng.range(0.4, 2.6) }; }
            k.level.toward(chirps * k.sing * [0.032, 0.028, 0.013, 0.02][n], share(dt, 0.12));
            if k.level.silent() { k.level.skip(); continue; }
            let a = (k.pan + 1.0) * 0.25 * std::f32::consts::PI;
            let (l, r, dp, dq) = (a.cos(), a.sin(), k.hz / rate, k.pulse / rate);
            for i in 0..BLOCK { let e = sine(k.q).max(0.0); let x = sine(k.p) * e * e * k.level.next(); k.p = wrap(k.p + dp); k.q = wrap(k.q + dq); mix.air[0][i] += x * l; mix.air[1][i] += x * r; }
        }

        // ── Under the water, and under the ground ──
        let deep = unit(s.depth / 60.0);
        for c in 0..2 {
            let h = self.heave[c].v;
            self.weight[c].toward(under * (0.085 + 0.07 * deep) * (0.6 + 0.5 * h), slow);
            if !self.weight[c].silent() { self.weight_f[c].set(120.0 - 40.0 * deep, 0.6, rate); for i in 0..BLOCK { mix.near[c][i] += self.weight_f[c].band(brown[c][i]) * self.weight[c].next(); } self.weight_f[c].rest(); } else { self.weight[c].skip(); }
            self.room[c].toward(cave * 0.16 * (0.6 + 0.5 * h), slow);
            if !self.room[c].silent() { self.room_f[c].set(118.0 + 24.0 * c as f32, 2.6, rate); for i in 0..BLOCK { mix.air[c][i] += self.room_f[c].band(brown[c][i]) * self.room[c].next(); } self.room_f[c].rest(); } else { self.room[c].skip(); }
        }
        // A reef in the light is never quiet: shrimps, thousands of them, snapping.
        let reef = under * unit(s.shore) * (1.0 - unit((s.depth - 12.0) / 30.0)) * (1.0 - 0.75 * cold);
        if reef > 0.02 && rng.chance(dt * 34.0 * reef) { let (f, g, q) = (rng.range(2200.0, 5200.0), rng.range(0.003, 0.012) * reef.sqrt(), rng.range(-1.0, 1.0)); self.near.hit(rng, f, g, 0.003, q, rate); }

        // ── People, and a fire ──
        let folk = unit(s.village) * sky * (1.0 - 0.75 * unit(s.night));
        for c in 0..2 {
            let t = self.talk[c].tick(dt, rng, (0.12, 0.6), 0.13);
            self.crowd[c].toward(folk * 0.26 * (0.3 + t), quick);
            if self.crowd[c].silent() { self.crowd[c].skip(); continue; }
            let o = self.talk[1 - c].v;
            self.crowd_f[c][0].set(320.0 + 170.0 * t, 2.0, rate);
            self.crowd_f[c][1].set(820.0 + 620.0 * o, 2.6, rate);
            for i in 0..BLOCK { let x = pink[c][i]; mix.air[c][i] += (self.crowd_f[c][0].band(x) + 0.4 * self.crowd_f[c][1].band(x)) * self.crowd[c].next(); }
            self.crowd_f[c][0].rest(); self.crowd_f[c][1].rest();
        }
        let fire = unit(s.fire) * open;
        let lick = self.lick.tick(dt, rng, (0.15, 0.6), 0.14);
        self.fire.toward(fire * 0.17 * (0.45 + 0.75 * lick), quick);
        if !self.fire.silent() {
            for f in &mut self.fire_f { f.set(300.0 + 260.0 * lick, 0.5, rate); }
            for i in 0..BLOCK { let g = self.fire.next(); for c in 0..2 { mix.air[c][i] += self.fire_f[c].band(brown[c][i]) * g; } }
            for f in &mut self.fire_f { f.rest(); }
            if rng.chance(dt * (3.0 + 11.0 * lick * lick) * fire) { let (f, g, t, q) = (rng.range(1300.0, 4800.0), rng.range(0.02, 0.1) * fire, rng.range(0.003, 0.014), rng.range(-0.4, 0.4)); self.air.hit(rng, f, g, t, q, rate); }
        } else { self.fire.skip(); }
        self.air.run(&mut mix.air);
        self.near.run(&mut mix.near);
        for p in self.pink.iter_mut().flatten().chain(&mut self.brown) { flush(p); }

        // ── The odd single sound ── (how many a minute, where the place allows it)
        let day = unit((0.35 - s.night) / 0.15);
        let calm = 1.0 - unit((rough - 0.6) / 0.2);
        let helm = s.engine.map(|e| e.0);
        let sails = helm == Some(fas_core::ids::VesselId::Sailboat);
        for (wild, often, gain) in [
            (Wild::Bird, 9.0 * sky * day * calm * inland * (1.0 - 0.85 * cold), 0.8),
            (Wild::Ice, 2.2 * cold * (1.0 - inland) * (1.0 - cave), 0.5),
            (Wild::Timber, unit(s.afloat) * (1.5 + 9.0 * rough), 0.25 + 0.4 * rough),
            (Wild::Bubble, 26.0 * under, 0.55),
            (Wild::Drip, 16.0 * cave * open, 0.5),
            (Wild::Tap, 7.0 * folk, 0.5),
            (Wild::Grunt, 3.0 * reef, 0.35),
            (Wild::Rigging, if sails { 10.0 + 30.0 * wind } else { 4.0 * unit(s.village) * wind } * sky, 0.8),
            (Wild::Halyard, if sails { 8.0 + 60.0 * wind * wind } else { 0.0 } * sky, 0.2 + 0.5 * wind),
        ] { if often > 0.0 && rng.chance(dt * often / 60.0) { let (g, p) = (rng.range(0.45, 1.0), rng.range(-0.9, 0.9)); return Some((wild, gain * g, p)); } }
        None
    }
    /// Whether a gull may be about, and how many times a minute one calls.
    pub fn gulls(s: &Scene) -> f32 { if s.under > 0.1 || s.cave > 0.3 || s.night > 0.3 || s.rough > 0.7 || s.title { 0.0 } else { (0.5 + 1.6 * unit(s.shore) + unit(s.village)) * (1.0 - 0.6 * unit(s.cold)) } }
    pub fn chance(&mut self, p: f32) -> bool { self.rng.chance(p) }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { self.rng.range(a, b) }
}
