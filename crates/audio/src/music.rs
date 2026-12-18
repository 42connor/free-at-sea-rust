//! The player of the tunes. It comes and goes: a visit of a few phrases that fills and thins, then a good while of only
//! the sea. Each visit takes another piece or another key, and no phrase comes round the same: motifs change places,
//! turn over, drop notes, pass from one instrument to another, and the chapter's own few notes turn up among them.
use crate::{Scene, cues::{Key, pitch}, dsp::*, score::*, voice::*};
use fas_core::ids::SeaId;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood { Title, Below, Storm, Town, Cave, Night, Dusk, Day }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Waters { Lagoon, High, North, Mythical }
pub fn waters(sea: u8) -> Waters {
    use SeaId::*;
    match SeaId::ALL.get(sea as usize) { Some(Isles | Blue | Volcano | Mangrove | Karst) | None => Waters::Lagoon, Some(Lake | Kelp | HighSeas) => Waters::High, Some(Ice) => Waters::North, _ => Waters::Mythical }
}
pub fn mood_of(s: &Scene) -> Mood {
    if s.title { Mood::Title } else if s.under > 0.5 { Mood::Below } else if s.cave > 0.5 { Mood::Cave } else if s.rough > 0.72 { Mood::Storm } else if s.village > 0.45 { Mood::Town } else if s.night > 0.5 { Mood::Night } else if s.dusk > 0.4 { Mood::Dusk } else { Mood::Day }
}
/// The pieces that suit a mood in these waters.
fn suits(m: Mood, w: Waters, s: &Scene) -> &'static [usize] {
    match (m, w) {
        (Mood::Title, _) => &[TITLE],
        (Mood::Below, Waters::Mythical) => &[KELP, BELLS],
        (Mood::Below, _) => &[KELP],
        (Mood::Cave, _) => &[BELLS],
        (Mood::Storm, _) => &[SQUALL],
        (Mood::Town, _) if s.night > 0.5 => &[LULLABY],
        (Mood::Town, _) if s.dusk > 0.4 => &[REEL],
        (Mood::Town, _) => &[WALK, MOORING],
        (Mood::Dusk, _) => &[LAST_LIGHT],
        (Mood::Night, Waters::Lagoon) => &[LULLABY, LAST_LIGHT],
        (Mood::Night, Waters::High) => &[LULLABY, BLUE],
        (Mood::Night, Waters::North) => &[NORTH, LULLABY],
        (Mood::Day, Waters::Lagoon) => &[SHANTY, MOORING, BOWLINE],
        (Mood::Day, Waters::High) => &[BLUE, BOWLINE, LAST_LIGHT],
        (Mood::Day, Waters::North) => &[NORTH, BLUE],
        (_, Waters::Mythical) => &[BELLS, BLUE],
    }
}
/// Seconds of quiet between visits, from and to.
fn quiet(m: Mood) -> (f32, f32) {
    match m { Mood::Title => (5.0, 9.0), Mood::Storm => (12.0, 26.0), Mood::Town => (14.0, 34.0), Mood::Below => (22.0, 55.0), Mood::Cave => (35.0, 80.0), Mood::Night => (35.0, 85.0), Mood::Dusk => (18.0, 40.0), Mood::Day => (28.0, 75.0) }
}

const MOST: usize = 16;
#[derive(Clone, Copy)]
struct Player {
    n: usize, step: u32, /// Samples until the next step.
    next: f32, fade: f32, /// How much of itself it gains or loses a second.
    fading: f32, bars: u32, shift: f32, lead: Option<Inst>, up: f32, form: [i8; 8], chords: [u8; 8], tune: [Note; MOST], notes: usize, full: f32, bare: bool,
}
pub struct Music {
    pool: Pool, strings: Strings, rng: Rng, rate: f32, players: [Option<Player>; 2],
    mood: Mood, waters: Waters, /// How long the world has been asking for another.
    asked: f32, rest: f32, last: usize, visits: u32, danger: f32, heart: f32, drone: f32, scene: Scene, begun: bool,
}

impl Music {
    pub fn new(rate: f32, seed: u32) -> Self {
        Self { pool: Pool::new(36, rate, 0x51ea ^ seed), strings: Strings::new(14, rate), rng: Rng::new(0x7a11 ^ seed), rate, players: [None; 2], mood: Mood::Day, waters: Waters::Lagoon, asked: 0.0, rest: 5.0, last: 99, visits: 0, danger: 0.0, heart: 0.0, drone: 0.0, scene: Scene::default(), begun: false }
    }
    pub fn scene(&mut self, s: &Scene) {
        self.scene = *s;
        if !self.begun { self.begun = true; self.mood = mood_of(s); self.waters = waters(s.sea); self.rest = if s.title { 1.2 } else { 6.0 }; }
    }
    pub fn voices(&self) -> usize { self.pool.sounding() + self.strings.sounding() }
    /// Which piece is playing, if one is.
    pub fn playing(&self) -> Option<&'static str> { self.players.iter().flatten().find(|p| p.fading >= 0.0).map(|p| PIECES[p.n].name) }
    /// What a chime should be in to sit with what is playing.
    pub fn key(&self) -> Key {
        let p = self.players.iter().flatten().find(|p| p.fading >= 0.0);
        let piece = &PIECES[p.map_or(if self.last < PIECES.len() { self.last } else { SHANTY }, |p| p.n)];
        let mut tonic = piece.tonic * semis(p.map_or(0.0, |p| p.shift));
        while tonic < 392.0 { tonic *= 2.0; }
        while tonic > 784.0 { tonic *= 0.5; }
        let beat = p.map_or(0.0, |p| { let every = (piece.beat as u32 / 2).max(1); let left = (every - p.step % every) % every; (p.next + left as f32 * self.step(p.n)) / self.rate });
        Key { tonic, scale: piece.scale, motif: chapter(self.scene.chapter), beat: clamp(beat, 0.0, 0.6) }
    }
    /// Samples a step of a piece takes.
    fn step(&self, n: usize) -> f32 { 60.0 / PIECES[n].bpm / PIECES[n].beat as f32 * self.rate }

    fn begin(&mut self, quick: bool) {
        let list = suits(self.mood, self.waters, &self.scene);
        let mut n = list[self.rng.below(list.len())];
        if n == self.last && list.len() > 1 { let i = list.iter().position(|&x| x == n).unwrap_or(0); n = list[(i + 1) % list.len()]; }
        self.last = n;
        self.visits += 1;
        let piece = &PIECES[n];
        let lead = match piece.layers.iter().find(|l| matches!(l.part, Part::Melody)).map(|l| l.inst) {
            // The tune is not always carried by the same hand.
            Some(Inst::Whistle) if self.rng.chance(0.35) => Some(Inst::Kalimba), Some(Inst::Steel) if self.rng.chance(0.4) => Some(Inst::Ukulele), Some(Inst::MusicBox) if self.rng.chance(0.4) => Some(Inst::Glass),
            Some(Inst::Kalimba) if self.rng.chance(0.4) => Some(Inst::Ukulele), Some(Inst::Ukulele) if self.rng.chance(0.4) => Some(Inst::Marimba), _ => None,
        };
        let phrases = match self.mood { Mood::Title | Mood::Town => 3, Mood::Storm => 2, _ => 2 + self.rng.below(2) as u32 };
        let player = Player {
            n, step: 0, next: 0.05 * self.rate, fade: if quick { 0.0 } else { 1.0 }, fading: if quick { 0.4 } else { 0.0 }, bars: phrases * 8, shift: if n == TITLE { 0.0 } else { [0.0, -2.0, 2.0, -4.0, 3.0][self.rng.below(5)] },
            lead: if n == TITLE { None } else { lead }, up: 0.0, form: piece.form, chords: piece.chords, tune: [(0, 0, 0); MOST], notes: 0, full: 0.0, bare: self.rng.chance(0.4),
        };
        let slot = if self.players[0].is_none() { 0 } else { 1 };
        self.players[slot] = Some(player);
    }

    /// A new phrase of eight bars: the last bar is always as it was written, so that it comes home.
    fn phrase(&mut self, p: &mut Player, k: u32) {
        let piece = &PIECES[p.n];
        (p.form, p.chords) = (piece.form, piece.chords);
        p.up = 0.0;
        if k == 0 { return; }
        for i in 0..7 {
            if self.rng.chance(0.22) { p.form[i] = piece.form[self.rng.below(7)]; } else if self.rng.chance(0.12) { p.form[i] = -1; }
            // A chord's near neighbour shares two of its three notes.
            if i > 0 && i < 6 && self.rng.chance(0.2) { p.chords[i] = match p.chords[i] { 1 => 6, 6 => 1, 4 => 2, 2 => 4, c => c }; }
        }
        if p.n != TITLE && p.n != SQUALL && self.rng.chance(0.25) { p.up = if piece.tonic > 300.0 { -1.0 } else { 1.0 }; }
        if p.n != TITLE && p.n != SQUALL && self.rng.chance(0.6) { p.form[4] = -2; }
    }
    /// The tune for a bar, varied: upside down, ending elsewhere, or with a note left out.
    fn tune(&mut self, p: &mut Player, bar: u32) {
        let piece = &PIECES[p.n];
        let i = (bar % 8) as usize;
        p.notes = 0;
        if p.form[i] == -2 {
            // The chapter's notes, spread evenly over the bar and the last left to ring.
            let m = chapter(self.scene.chapter);
            let each = (piece.bar / m.len() as u8).max(1);
            for (j, &d) in m.iter().enumerate().take(MOST) { let at = j as u8 * each; p.tune[j] = (at, pitch(piece.scale, d as i32) as i8, if j + 1 == m.len() { piece.bar - at } else { each }); p.notes = j + 1; }
            return;
        }
        let Some(motif) = usize::try_from(p.form[i]).ok().and_then(|f| piece.motifs.get(f)) else { return };
        let r = if bar < 8 || i == 7 { 1.0 } else { self.rng.f() };
        let gone = if r >= 0.4 && r < 0.6 && motif.len() >= 3 { 1 + self.rng.below(motif.len() - 2) } else { MOST };
        let by = if self.rng.chance(0.5) { -1 } else { 1 };
        let axis = degree(piece.scale, motif[0].1);
        for (j, &(at, semi, len)) in motif.iter().enumerate().take(MOST) {
            if j == gone { continue; }
            let semi = if r < 0.16 { pitch(piece.scale, 2 * axis - degree(piece.scale, semi)) } else if r < 0.4 && j + 1 == motif.len() { pitch(piece.scale, degree(piece.scale, semi) + by) } else { semi as i32 };
            p.tune[p.notes] = (at, semi as i8, len);
            p.notes += 1;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn note(&mut self, inst: Inst, at: f32, f: f32, level: f32, long: f32, side: f32, echo: f32, dull: f32) {
        if !(f > 20.0 && f < 6000.0) || level <= 0.001 { return; }
        // Nobody plays quite on the beat, or quite as hard twice.
        let at = at + self.rng.range(0.0, 0.009);
        let v = level * self.rng.range(0.86, 1.06);
        let out = |s: Spec| Spec { jitter: echo, send: 0.35 * s.send, dark: s.dark.min(dull), at: s.at + at, pan: side, ..s };
        let mut add = |s: Spec, kept: u8| self.pool.add(out(s), None, kept);
        match inst {
            Inst::Ukulele => { let ring = 0.5 + long.min(0.8); self.strings.pluck(&mut self.rng, at, f, 0.26 * v, ring, unit(dull / 14000.0) * 0.6, side, 0.15, echo); }
            Inst::Guitar => { let ring = 2.2 + long; self.strings.pluck(&mut self.rng, at, f, 0.24 * v, ring, unit(dull / 14000.0) * 0.45, side, 0.22, echo); }
            Inst::Whistle => {
                let held = (long * 0.85).max(0.09);
                add(tone(f * 0.985, 0.062 * v, 0.12).to(f).glide(0.05).a(0.045).h(held).vib(5.1, 0.0055).straight(), 3);
                add(tone(f * 2.0, 0.006 * v, 0.1).a(0.06).h(held).straight(), 1);
                add(puff(f * 2.0, 0.02 * v, 0.1).band(f * 2.0, 3.0).a(0.03).h(held * 0.8).straight(), 0);
            }
            Inst::Steel => { add(tone(f * 1.01, 0.06 * v, 0.8 + long.min(0.6)).to(f).glide(0.02), 3); add(tone(f * 2.04, 0.02 * v, 0.35), 1); add(tone(f * 3.01, 0.008 * v, 0.15), 0); }
            Inst::Marimba => { add(tone(f, 0.08 * v, 0.45 + long.min(0.4)).a(0.003), 3); add(tone(f * 3.93, 0.014 * v, 0.06).a(0.002), 0); }
            Inst::Kalimba => { add(tone(f, 0.07 * v, 1.2), 3); add(tone(f * 5.4, 0.008 * v, 0.06), 0); }
            Inst::MusicBox => { add(tone(f, 0.05 * v, 1.7).a(0.002), 3); add(tone(f * 3.0, 0.009 * v, 0.25).a(0.002), 0); }
            Inst::Glass => { add(tone(f, 0.045 * v, 2.4).a(0.04), 3); add(tone(f * 3.01, 0.006 * v, 0.8).a(0.03), 0); }
            Inst::Bell => { for (r, a, d) in [(1.0, 0.045, 3.2), (0.5, 0.02, 3.8), (1.19, 0.018, 2.0), (2.0, 0.02, 1.4), (2.74, 0.012, 0.6)] { add(tone(f * r, a * v, d).a(0.004), if r == 1.0 { 3 } else { 1 }); } }
            // Two voices a hair apart on either side, so that it moves without being seen to.
            Inst::Pad => {
                let held = (long - 0.6).max(0.4);
                for k in [0.9972, 1.0028] { add(tone(f * k, 0.016 * v, 1.6).w(Wave::Saw).low((f * 2.6).min(1100.0), 0.4).sweep((f * 3.4).min(1400.0)).a(1.1).h(held).straight(), 2); }
            }
            Inst::Bass => { add(tone(f * 1.015, 0.15 * v, (long * 0.95).clamp(0.25, 2.2)).w(Wave::Tri).to(f).glide(0.04).low(420.0, 0.8).a(0.009).send(0.3), 3); }
            Inst::Shaker => add(puff(1.0, 0.016 * v, 0.05).high(6500.0, 0.7).a(0.004), 0),
            Inst::Clap => { for (t, a, d) in [(0.0, 0.7, 0.012), (0.013, 0.6, 0.012), (0.026, 1.0, 0.11)] { add(puff(1250.0, 0.06 * a * v, d).band(1250.0, 1.1).at(t).a(0.002), 0); } }
            Inst::Tom => add(tone(f * 1.6, 0.16 * v, 0.45).to(f).glide(0.08), 2),
            Inst::Drip => add(tone(f, 0.026 * v, 0.12).to(f * 1.7).glide(0.06).a(0.002).send(2.0), 0),
        }
    }

    /// Everything one step of a piece sets going, `at` seconds from now.
    fn strike(&mut self, p: &mut Player, at: f32) {
        let piece = &PIECES[p.n];
        let s = (p.step % piece.bar as u32) as u8;
        let bar = p.step / piece.bar as u32;
        if s == 0 {
            if bar % 8 == 0 { self.phrase(p, bar / 8); }
            self.tune(p, bar);
            // It fills toward the middle of its stay and thins toward the end.
            let through = (bar as f32 + 0.5) / p.bars as f32;
            let base = match self.mood { Mood::Title => 0.3, Mood::Storm => 0.2 + 0.4 * self.scene.rough, Mood::Town => 0.3, Mood::Night | Mood::Cave | Mood::Below => 0.12, _ => 0.2 + 0.25 * self.scene.engine.map_or(0.0, |e| unit(e.2)) };
            p.full = (base + 0.55 * sine(through * 0.5)) * (1.0 - 0.6 * self.danger);
        }
        let sec = self.step(p.n) / self.rate;
        let at = at + if s & 1 == 1 { piece.swing * sec } else { 0.0 };
        let numeral = p.chords[(bar % 8) as usize] as i32 - 1;
        let last = bar + 1 == p.bars;
        let root = (pitch(piece.scale, numeral)).rem_euclid(12);
        for l in piece.layers {
            if p.full < l.from && !(l.from <= 0.0) { continue; }
            // Sometimes it comes in with only what is under the tune.
            if p.bare && bar < 2 && matches!(l.part, Part::Melody) { continue; }
            if self.danger > 0.5 && matches!(l.part, Part::Melody | Part::Harmony(_)) { continue; }
            let hz = |semi: i32| piece.tonic * semis(semi as f32 + p.shift) * l.octave.exp2();
            let g = l.gain * p.fade;
            let echo = if l.echo { 0.45 } else { 0.0 };
            match l.part {
                Part::Melody | Part::Harmony(_) => {
                    let (inst, side) = if matches!(l.part, Part::Melody) { (p.lead.unwrap_or(l.inst), 0.08) } else { (l.inst, -0.3) };
                    for j in 0..p.notes {
                        let (n, semi, len) = p.tune[j];
                        if n != s { continue; }
                        let semi = match l.part { Part::Harmony(by) => pitch(piece.scale, degree(piece.scale, semi) + by as i32), _ => semi as i32 };
                        self.note(inst, at, hz(semi) * p.up.exp2(), g, len as f32 * sec, side, echo, piece.tone);
                    }
                }
                Part::Held => if s == 0 { for i in 0..piece.size { self.note(l.inst, at, hz(pitch(piece.scale, numeral + 2 * i as i32)), g, piece.bar as f32 * sec, [-0.5, 0.5, -0.15, 0.25][i & 3], 0.0, piece.tone); } },
                Part::Comp(hits) => for &(n, level) in hits { if n == s && !(last && s > 0) { for i in 0..3 { self.note(l.inst, at + i as f32 * 0.016, hz(pitch(piece.scale, numeral + 2 * i)), g * level * 0.75, sec * 2.0, -0.25, echo, piece.tone); } } },
                Part::Arp(hits) => for (i, &(n, level)) in hits.iter().enumerate() {
                    if n != s || (last && s > 0) { continue; }
                    // Down and up the chord, over the octave.
                    let d = [0, 4, 7, 9, 7, 4][i % 6];
                    self.note(l.inst, at, hz(pitch(piece.scale, numeral + d)), g * level, sec * 4.0, 0.25 - 0.1 * (i % 3) as f32, echo, piece.tone);
                },
                Part::Line(line) => for &(n, over, len) in line { if n == s && !(last && s > 0) { self.note(l.inst, at, hz(root + over as i32), g, len as f32 * sec, 0.0, 0.0, piece.tone); } },
                Part::Beat(hits) => for (i, &(n, level)) in hits.iter().enumerate() {
                    if n != s || last { continue; }
                    let f = if l.inst == Inst::Drip { hz(pitch(piece.scale, numeral + [0, 2, 4][(bar as usize + i) % 3]) + 12) } else { 88.0 * l.octave.exp2() };
                    self.note(l.inst, at, f, g * level, sec, 0.2 - 0.4 * (i & 1) as f32, echo, piece.tone);
                },
            }
        }
    }

    /// Something is after you: a heart, and under it a low fifth. It keeps the piece's time if one is playing.
    fn menace(&mut self, dt: f32) {
        if self.danger < 0.03 { self.heart = 0.0; self.drone = 0.0; return; }
        let d = self.danger;
        let mut low = self.key().tonic;
        while low >= 92.0 { low *= 0.5; }
        self.heart -= dt;
        if self.heart <= 0.0 {
            let period = match self.players.iter().flatten().next() { Some(p) => { let mut b = 60.0 / PIECES[p.n].bpm; while b > 1.1 - 0.5 * d { b *= 0.5; } b } None => 60.0 / (58.0 + 62.0 * d) };
            self.heart += period.max(0.3);
            for (t, a, k) in [(0.0, 0.26, 1.0), ((period * 0.3).min(0.2), 0.17, 0.94)] { self.pool.add(Spec { send: 0.1, ..tone(low * k * 1.5, a * d, 0.18).to(low * k).glide(0.05).at(t) }, None, 3); }
        }
        self.drone -= dt;
        if self.drone <= 0.0 && d > 0.3 {
            self.drone = 3.6;
            for (k, a, p) in [(1.0, 0.05, -0.3), (1.498, 0.03, 0.3), (2.0 * 1.0595, 0.022 * smooth_in(d), 0.0)] { self.pool.add(Spec { pan: p, ..tone(low * k, a * d, 1.6).w(Wave::Saw).low(330.0, 0.7).a(1.4).h(2.0).straight().trem(0.4, 0.3).send(0.5) }, None, 2); }
        }
    }

    /// One block.
    pub fn run(&mut self, mix: &mut Mix) {
        if !self.begun { return; }
        let dt = BLOCK as f32 / self.rate;
        self.danger += (unit(self.scene.danger) - self.danger) * share(dt, if self.scene.danger > self.danger { 0.6 } else { 2.5 });
        let (mood, waters) = (mood_of(&self.scene), waters(self.scene.sea));
        // A change has to mean it: a head dipped under the water is not a new scene.
        if mood != self.mood || (waters != self.waters && matches!(mood, Mood::Day | Mood::Night)) { self.asked += dt; } else { self.asked = 0.0; self.waters = waters; }
        let leaving = self.mood == Mood::Title && mood != Mood::Title;
        if self.asked > if leaving || mood == Mood::Title { 0.05 } else { 3.0 } {
            let (was, urgent) = (self.players.iter().flatten().any(|p| p.fading >= 0.0), matches!(mood, Mood::Title | Mood::Storm | Mood::Below));
            self.mood = mood;
            self.waters = waters;
            self.asked = 0.0;
            for p in self.players.iter_mut().flatten() { p.fading = -0.3; }
            self.rest = if urgent { 2.5 } else if was { self.rng.range(4.0, 9.0) } else { self.rest.min(self.rng.range(6.0, 20.0)) };
        }
        if self.players.iter().flatten().all(|p| p.fading < 0.0) {
            self.rest -= dt;
            if self.rest <= 0.0 && self.players.iter().any(|p| p.is_none()) { let quick = self.players.iter().any(|p| p.is_some()); self.begin(quick); }
        }
        for slot in 0..2 {
            let Some(mut p) = self.players[slot] else { continue };
            p.fade = clamp(p.fade + p.fading * dt, 0.0, 1.0);
            if p.fade >= 1.0 && p.fading > 0.0 { p.fading = 0.0; }
            let each = self.step(p.n);
            let mut over = p.fading < 0.0 && p.fade <= 0.0;
            while p.next < BLOCK as f32 && !over {
                let at = p.next.max(0.0) / self.rate;
                self.strike(&mut p, at);
                p.step += 1;
                p.next += each;
                over = p.step >= p.bars * PIECES[p.n].bar as u32;
            }
            p.next -= BLOCK as f32;
            if over && p.fading >= 0.0 { let (a, b) = quiet(self.mood); self.rest = self.rng.range(a, b); }
            self.players[slot] = if over { None } else { Some(p) };
        }
        self.menace(dt);
        self.pool.render(mix);
        self.strings.render(mix);
    }
}
fn smooth_in(d: f32) -> f32 { let t = unit((d - 0.5) * 2.0); t * t }
/// A pitch's place on a scale, counted from home.
fn degree(scale: &[i8], semi: i8) -> i32 {
    let pc = (semi as i32).rem_euclid(12);
    let i = scale.iter().rposition(|&t| t as i32 <= pc).unwrap_or(0) as i32;
    (semi as i32).div_euclid(12) * scale.len() as i32 + i
}
