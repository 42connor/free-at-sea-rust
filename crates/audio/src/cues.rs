//! Every single sound, as a handful of notes and puffs. Pitches and levels come from the TypeScript game's audio.ts where
//! it had the sound; each wanders a little every time, so that a run of them is never one sound over and over.
use crate::{dsp::*, voice::*};
use fas_core::event::Cue;

/// Every cue, in the order its number is sent in.
pub const CUES: [Cue; 50] = {
    use Cue::*;
    [
        Step, Splash, Dive, Surface, Stroke, Take, Deny, Place, Remove, Dig, Chip, Cut, Pry, Strike, Bite, Hurt, Gasp, Eat, Craft, Learn, Upgrade, Chapter, Discover, Page, Bell, Horn, Conch,
        Thunder, Whale, Dolphin, GullCry, GauntCall, EngineStart, EngineStop, Bump, Hull, Crack, Leak, Pump, FireLit, TorchLit, Coin, Open, Close, Click, Net, Spear, Breach, MythNear, SailFlap,
    ]
};
/// A cue's number, for sending. `Scope`, and any that come later, are after the rest.
pub fn number(c: Cue) -> u8 { CUES.iter().position(|&k| k == c).unwrap_or(CUES.len()) as u8 }
pub fn from_number(n: u8) -> Cue { CUES.get(n as usize).copied().unwrap_or(Cue::Scope) }

/// The single sounds of the air, the sea and the shore, which nobody asks for by name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wild {
    Bird, Ice, Timber, Bubble, Drip, Tap, Grunt, Rigging, Halyard,
    /// Something has noticed you: a low string, twice.
    Stalk,
    /// It is close: strike now.
    Mark,
}

/// How far it carries at its full level (metres), how soon it may come again (seconds), whose way out it takes, and how hard it is held on to.
fn manner(c: Cue) -> (f32, f32, Bus, u8) {
    use {Bus::*, Cue::*};
    match c {
        Click | Open | Close | Coin | Page | Deny | Take | Craft => (24.0, 0.05, Ear, 2),
        Learn | Chapter | Discover | Upgrade => (60.0, 0.6, Ear, 3),
        Gasp => (24.0, 0.3, Ear, 3),
        Eat => (20.0, 0.3, Ear, 1),
        Step => (10.0, 0.11, World, 0),
        Stroke => (12.0, 0.25, World, 0),
        Splash => (36.0, 0.07, World, 1),
        Breach => (140.0, 0.5, World, 2),
        Dive | Surface => (24.0, 0.2, World, 2),
        Dig | Chip => (48.0, 0.1, World, 1),
        Cut | Pry => (24.0, 0.08, World, 1),
        Place | Remove => (36.0, 0.05, World, 1),
        Strike | Spear | Net => (50.0, 0.1, World, 2),
        Bite | Hurt => (70.0, 0.2, World, 3),
        Horn => (260.0, 0.3, World, 2),
        Conch => (300.0, 0.5, World, 2),
        Bell => (160.0, 0.2, World, 2),
        Thunder => (1e9, 0.3, World, 3),
        Whale => (220.0, 2.0, World, 2),
        Dolphin => (80.0, 0.3, World, 1),
        GullCry => (72.0, 0.5, World, 0),
        GauntCall => (110.0, 1.2, World, 3),
        MythNear => (250.0, 2.0, World, 3),
        EngineStart | EngineStop => (60.0, 0.4, World, 2),
        Bump | Hull | Crack => (50.0, 0.12, World, 2),
        Leak => (24.0, 0.4, World, 1),
        Pump => (36.0, 0.3, World, 1),
        FireLit | TorchLit => (24.0, 0.2, World, 1),
        SailFlap => (50.0, 0.1, World, 1),
        _ => (24.0, 0.1, Ear, 1),
    }
}

/// What the music is in, so that what chimes is in tune with it.
#[derive(Clone, Copy)]
pub struct Key {
    /// The note that is home, Hz, and its scale.
    pub tonic: f32,
    pub scale: &'static [i8],
    /// The chapter's own few notes, as steps of the scale.
    pub motif: &'static [i8],
    /// Seconds until its next beat.
    pub beat: f32,
}
impl Key {
    pub fn hz(&self, degree: i32) -> f32 { self.tonic * semis(pitch(self.scale, degree) as f32) }
}
/// Semitones over home of a step of a scale, counted up or down from it.
pub fn pitch(scale: &[i8], degree: i32) -> i32 { let n = scale.len().max(1) as i32; degree.div_euclid(n) * 12 + scale.get(degree.rem_euclid(n) as usize).copied().unwrap_or(0) as i32 }

// What is under the feet, for steps.
pub const WOOD: u8 = 0;
pub const SAND: u8 = 1;
pub const STONE: u8 = 2;
pub const GRASS: u8 = 3;
pub const WET: u8 = 4;
pub const SNOW: u8 = 5;

pub struct Cues {
    last: [f64; CUES.len() + 1], turn: u32, now: f64,
    /// How far the music is to stand back, and for how long yet.
    pub duck: f32, ducked: f32,
}
/// Where one sound is put: everything it is made of goes through here.
struct Hand<'a> { pool: &'a mut Pool, gain: f32, pan: f32, dark: f32, send: f32, rate: f32, bus: Bus, kept: u8, late: f32 }
impl Hand<'_> {
    fn add(&mut self, s: Spec) {
        let (f0, f1, gain, at) = (s.f0 * self.rate, s.f1 * self.rate, s.gain * self.gain, s.at + self.late);
        self.pool.add(Spec { f0, f1, gain, at, pan: clamp(s.pan + self.pan, -1.0, 1.0), dark: s.dark.min(self.dark), send: s.send * self.send, ..s }, Some(self.bus), self.kept);
    }
    /// A soft thumb on a tine: the warm chime of everything good.
    fn kalimba(&mut self, at: f32, f: f32, gain: f32) {
        self.add(tone(f, gain, 1.1).at(at).send(2.0));
        self.add(tone(f * 2.0, gain * 0.12, 0.5).at(at).send(2.0));
        self.add(tone(f * 5.4, gain * 0.1, 0.06).at(at));
    }
    /// Grit thrown off a stroke: small clicks scattered over a moment and falling away.
    fn grit(&mut self, at: f32, f: f32, n: usize, over: f32, gain: f32) {
        for i in 0..n {
            let (t, k, d, p) = (self.r(0.0, over), self.r(0.75, 1.3), self.r(0.012, 0.034), self.r(-0.2, 0.2));
            self.add(puff(f * k, gain * (1.0 - 0.5 * i as f32 / n as f32), d).band(f * k, 1.6).at(at + t).pan(p));
        }
    }
    /// `n` drops or bubbles between two pitches, over a moment, each bending by `to`.
    #[allow(clippy::too_many_arguments)]
    fn drops(&mut self, n: usize, from: f32, over: f32, low: f32, high: f32, to: f32, gain: f32, wide: f32) {
        for _ in 0..n { let (t, f, p) = (self.r(from, over), self.r(low, high), self.r(-wide, wide)); self.add(tone(f, gain, 0.07).to(f * to).at(t).pan(p)); }
    }
    fn r(&mut self, a: f32, b: f32) -> f32 { self.pool.rng.range(a, b) }
    fn one(&mut self, a: usize, b: usize) -> usize { a + self.pool.rng.below(b - a + 1) }
}
/// Semitones over the C the interface is tuned to.
fn hz(s: f32) -> f32 { 523.25 * semis(s) }
pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = unit((x - a) / (b - a)); t * t * (3.0 - 2.0 * t) }

impl Default for Cues { fn default() -> Self { Self { last: [-100.0; CUES.len() + 1], turn: 0, now: 0.0, duck: 0.0, ducked: 0.0 } } }
impl Cues {
    pub fn tick(&mut self, dt: f32) { self.now += dt as f64; self.ducked -= dt; if self.ducked <= 0.0 { self.duck = 0.0; self.ducked = 0.0; } }
    fn stand_back(&mut self, by: f32, secs: f32) { self.duck = self.duck.max(by); self.ducked = self.ducked.max(secs); }

    #[allow(clippy::too_many_arguments)]
    pub fn play(&mut self, pool: &mut Pool, c: Cue, gain: f32, pan: f32, far: f32, ground: u8, under: bool, key: &Key) {
        let (reach, gap, bus, kept) = manner(c);
        let n = number(c) as usize;
        let gain = unit(gain);
        let far = clamp(far, 0.0, 20000.0);
        if gain <= 0.0 || self.now - self.last[n] < gap as f64 { return; }
        // Half as loud at its reach, and gone well before the horizon.
        let near = reach / (reach + far) * (1.0 - smooth(reach * 8.0, reach * 14.0, far));
        if near < 0.004 { return; }
        self.last[n] = self.now;
        self.turn = self.turn.wrapping_add(1);
        let wander = match c {
            Cue::Learn | Cue::Chapter | Cue::Discover | Cue::Upgrade | Cue::Bell => 0.0,
            Cue::Take | Cue::Coin | Cue::Click | Cue::Open | Cue::Close | Cue::Craft => 0.006,
            Cue::Step | Cue::Stroke | Cue::GullCry => 0.07,
            _ => 0.04,
        };
        let (rate, level) = (1.0 + wander * pool.rng.white(), 1.0 - 0.18 * pool.rng.f());
        let send = if bus == Bus::Ear { 0.14 } else { 0.1 + 0.35 * unit(far / 250.0) };
        // These make their own sense of how hard.
        let own = matches!(c, Cue::Splash | Cue::Thunder | Cue::Breach);
        let mut h = Hand { pool, gain: near * level * if own { 1.0 } else { gain }, pan: clamp(pan, -1.0, 1.0), dark: 20000.0 / (1.0 + far / 90.0), send, rate, bus, kept, late: 0.0 };
        self.make(&mut h, c, gain, ground, under, key);
    }

    fn make(&mut self, h: &mut Hand, c: Cue, g: f32, ground: u8, under: bool, key: &Key) {
        use Wave::*;
        let turn = self.turn as usize;
        match c {
            Cue::Step => {
                let heel = h.r(0.8, 1.0);
                let side = if turn & 1 == 0 { -0.08 } else { 0.08 };
                match ground {
                    SAND | SNOW => {
                        let f = if ground == SNOW { 2600.0 } else { 1500.0 };
                        h.add(puff(f, 0.1 * heel, 0.09).a(0.012).pan(side));
                        h.add(puff(f * 0.5, 0.12 * heel, 0.07).at(0.07).a(0.015).pan(side));
                        h.grit(0.02, f * 1.8, 4, 0.1, 0.025);
                    }
                    STONE => {
                        h.add(puff(2100.0, 0.12 * heel, 0.022).pan(side));
                        h.add(tone(190.0, 0.1, 0.04).to(130.0).pan(side));
                        h.grit(0.03, 3200.0, 3, 0.07, 0.02);
                    }
                    GRASS => {
                        h.add(puff(3400.0, 0.05 * heel, 0.1).a(0.02).pan(side));
                        h.add(tone(105.0, 0.11, 0.06).to(70.0).pan(side));
                        h.add(puff(2300.0, 0.035, 0.07).at(0.08).a(0.015).pan(side));
                    }
                    WET => {
                        h.add(puff(1100.0, 0.13 * heel, 0.12).a(0.01).pan(side));
                        h.drops(3, 0.03, 0.14, 700.0, 1500.0, 1.5, 0.02, 0.1);
                    }
                    _ => {
                        let f = h.r(150.0, 200.0);
                        h.add(tone(f, 0.15 * heel, 0.06).w(Tri).to(f * 0.7).pan(side));
                        h.add(puff(820.0, 0.1, 0.03).pan(side));
                        h.add(tone(f * 2.7, 0.03, 0.05).pan(side));
                        // Now and then a board gives.
                        if h.one(0, 15) == 0 { let f = h.r(34.0, 56.0); h.add(tone(f, 0.12, 0.2).ragged(0.3).band(620.0, 9.0).a(0.05).at(0.04)); }
                    }
                }
            }
            // By how hard: a plip, a slap, or a wall of water with the spray coming back down.
            Cue::Splash => {
                let s = 0.25 + 0.75 * g;
                h.add(puff(1.0, 0.75 * s * s, 0.18 + 0.5 * g).low(2400.0 - 1200.0 * g, 0.7).sweep(380.0).a(0.004 + 0.01 * g));
                h.add(puff(1.0, 0.16 * s * s, 0.15 + 0.4 * g).high(2600.0, 0.6).at(0.02 + 0.03 * g).a(0.01 + 0.02 * g));
                if g > 0.45 {
                    h.add(tone(95.0, 0.4 * g * g, 0.22).to(48.0));
                    h.add(puff(1800.0, 0.1 * g, 0.9).at(0.22).a(0.12));
                }
                h.drops(2 + (6.0 * g) as usize, 0.04, 0.2 + 0.5 * g, 650.0, 1900.0, 1.6, 0.03 * s, 0.3);
            }
            Cue::Dive => {
                h.add(puff(1.0, 0.6, 0.35).low(1500.0, 0.7).sweep(260.0));
                h.add(puff(1.0, 0.12, 0.4).high(2400.0, 0.6).at(0.03).a(0.02));
                h.add(tone(120.0, 0.3, 0.2).to(52.0));
                h.drops(9, 0.15, 1.0, 260.0, 720.0, 1.7, 0.045, 0.5);
            }
            Cue::Surface => {
                h.add(puff(1500.0, 0.3, 0.3).a(0.02).sweep(900.0));
                h.drops(7, 0.03, 0.45, 900.0, 2300.0, 0.65, 0.035, 0.4);
                // And the breath: out, and the long one in.
                h.add(puff(1800.0, 0.2, 0.28).at(0.12).a(0.03));
                h.add(puff(900.0, 0.17, 0.45).at(0.5).a(0.16).sweep(1500.0).straight());
            }
            Cue::Stroke => {
                h.add(puff(620.0, 0.2, 0.35).a(0.12).sweep(1100.0).straight());
                h.drops(2, 0.1, 0.35, 500.0, 1100.0, 1.5, 0.025, 0.2);
            }
            Cue::Take => {
                let (a, b) = [(7.0, 12.0), (5.0, 9.0), (9.0, 14.0), (7.0, 11.0)][turn % 4];
                h.add(puff(1400.0, 0.08, 0.05));
                h.kalimba(0.0, hz(a - 12.0), 0.15);
                h.kalimba(0.07, hz(b - 12.0), 0.15);
            }
            Cue::Deny => {
                h.add(tone(150.0, 0.3, 0.09).w(Tri));
                h.add(tone(132.0, 0.3, 0.12).w(Tri).at(0.11));
            }
            // Timber on timber: the knock, the board's own notes, and the settling after it.
            Cue::Place => {
                let f = [196.0, 220.0, 176.0][turn % 3];
                h.add(puff(1300.0, 0.3, 0.018));
                h.add(tone(f, 0.42, 0.11).w(Tri).to(f * 0.8).glide(0.05));
                h.add(tone(f * 2.76, 0.14, 0.055));
                h.add(tone(f * 5.4, 0.05, 0.025));
                h.add(puff(420.0, 0.2, 0.09).at(0.004));
                let t = h.r(0.075, 0.1);
                h.add(tone(f * 1.2, 0.13, 0.06).w(Tri).at(t));
                h.add(puff(1700.0, 0.08, 0.012).at(t));
            }
            Cue::Remove => {
                h.add(tone(70.0, 0.4, 0.16).ragged(0.35).band(640.0, 7.0).sweep(900.0).a(0.03));
                h.add(tone(230.0, 0.24, 0.07).w(Tri).to(170.0).at(0.16));
                h.add(puff(1500.0, 0.2, 0.02).at(0.16));
                h.grit(0.17, 1300.0, 4, 0.16, 0.05);
                let t = h.r(0.3, 0.36);
                h.add(tone(150.0, 0.11, 0.06).w(Tri).at(t));
            }
            // The blade going in, the weight of it, then the sand sliding off.
            Cue::Dig => {
                let k = h.r(0.85, 1.2);
                h.add(puff(1250.0 * k, 0.5, 0.13).a(0.018).sweep(650.0));
                h.add(tone(88.0, 0.24, 0.1).to(54.0).at(0.02));
                h.add(puff(1.0, 0.3, 0.2).low(420.0, 0.7).at(0.03));
                h.grit(0.1, 1900.0 * k, 9, 0.26, 0.09);
                h.add(puff(2600.0, 0.08, 0.3).at(0.2).a(0.06).straight());
            }
            Cue::Chip => {
                let f = h.r(1650.0, 2250.0);
                h.add(tone(f, 0.15, 0.07).w(Tri));
                h.add(tone(f * 1.83, 0.07, 0.11));
                h.add(puff(3600.0, 0.3, 0.014));
                h.add(tone(230.0, 0.24, 0.05).w(Tri).to(150.0));
                h.grit(0.05, 2900.0, 8, 0.3, 0.07);
                h.drops(2, 0.15, 0.4, 2400.0, 3600.0, 1.0, 0.02, 0.2);
            }
            Cue::Cut => {
                h.add(puff(3800.0, 0.18, 0.07).a(0.012).sweep(2400.0));
                h.add(puff(2000.0, 0.18, 0.03).at(0.07));
                h.add(tone(260.0, 0.14, 0.04).w(Tri).to(190.0).at(0.075));
                h.grit(0.09, 2600.0, 3, 0.08, 0.05);
            }
            Cue::Pry => {
                let f = h.r(34.0, 50.0);
                h.add(tone(f, 0.6, 0.3).to(f * 1.9).ragged(0.3).band(480.0, 8.0).sweep(760.0).a(0.06));
                h.add(puff(1500.0, 0.3, 0.02).at(0.3));
                h.add(tone(205.0, 0.3, 0.09).w(Tri).to(140.0).at(0.3));
            }
            Cue::Strike => {
                h.add(puff(1900.0, 0.2, 0.1).a(0.05).sweep(900.0));
                h.add(tone(150.0, 0.5, 0.13).w(Tri).to(78.0).at(0.05));
                h.add(puff(1.0, 0.45, 0.28).low(1100.0, 0.7).at(0.05));
                h.add(tone(1180.0, 0.05, 0.3).at(0.055).send(2.0));
            }
            Cue::Bite => {
                h.add(puff(1.0, 0.8, 0.2).low(700.0, 0.7));
                h.add(tone(190.0, 0.3, 0.3).w(Saw).to(58.0).low(900.0, 0.8));
                h.add(puff(1.0, 0.16, 0.4).high(3000.0, 0.6).at(0.08).a(0.02));
                h.add(tone(52.0, 0.4, 0.4).at(0.02));
                self.stand_back(0.6, 1.1);
            }
            Cue::Hurt => {
                h.add(tone(98.0, 0.5, 0.2).to(52.0));
                h.add(puff(1.0, 0.4, 0.1).low(900.0, 0.7));
                h.add(tone(233.0, 0.09, 0.5).w(Tri).to(208.0).at(0.04));
                h.add(tone(247.0, 0.07, 0.45).w(Tri).to(220.0).at(0.04));
                self.stand_back(0.4, 0.8);
            }
            // A heart, and no air to go round.
            Cue::Gasp => {
                h.add(tone(70.0, 0.55, 0.16).to(54.0));
                h.add(tone(62.0, 0.42, 0.2).to(48.0).at(0.22));
                h.add(puff(1300.0, 0.1, 0.22).at(0.05).a(0.1).straight());
                self.stand_back(0.3, 0.7);
            }
            Cue::Eat => {
                for n in 0..3 {
                    let (t, f) = (n as f32 * 0.15 + h.r(0.0, 0.03), h.r(1100.0, 1700.0));
                    h.add(puff(f, 0.25, 0.06).band(f, 2.0).at(t));
                    h.add(tone(170.0, 0.09, 0.04).to(120.0).at(t));
                    h.grit(t, 2600.0, 3, 0.05, 0.05);
                }
            }
            Cue::Craft => {
                for (n, t) in [0.0, 0.13, 0.24].into_iter().enumerate() {
                    let f = 330.0 + 45.0 * n as f32;
                    h.add(tone(f, 0.2, 0.05).w(Tri).to(f * 0.8).at(t));
                    h.add(puff(2300.0, 0.14, 0.02).at(t));
                }
                h.kalimba(0.36, hz(-5.0), 0.16);
                h.kalimba(0.46, hz(2.0), 0.16);
            }
            // The good ones wait for the music's beat and are played on its own scale.
            Cue::Learn => {
                h.late = key.beat;
                for (i, d) in [2, 4, 7, 9].into_iter().enumerate() { h.kalimba(i as f32 * 0.1, key.hz(d), 0.2); }
                for d in [0, 4] { h.add(tone(key.hz(d - 7), 0.06, 1.6).w(Tri).low(900.0, 0.5).a(0.25).at(0.3).send(3.0)); }
                self.stand_back(0.35, 1.6);
            }
            Cue::Upgrade => {
                h.late = key.beat;
                h.add(tone(196.0, 0.22, 0.08).w(Tri).to(150.0));
                for (i, d) in [0, 2, 4, 7].into_iter().enumerate() { h.kalimba(0.08 + i as f32 * 0.085, key.hz(d), 0.17); }
                self.stand_back(0.3, 1.2);
            }
            // The chapter's own few notes, slowly, with the chord coming up under them like light.
            Cue::Chapter => {
                h.late = key.beat;
                let step = 0.34;
                for (i, &d) in key.motif.iter().enumerate() {
                    let t = i as f32 * step;
                    h.kalimba(t, key.hz(d as i32), 0.2);
                    h.add(tone(key.hz(d as i32 + 7), 0.045, 1.6).at(t + 0.02).a(0.02).send(3.0));
                }
                let end = key.motif.len() as f32 * step;
                for (d, p) in [(-7, 0.0), (-3, -0.4), (0, 0.4), (2, -0.6), (4, 0.6)] { h.add(tone(key.hz(d), 0.09, 2.6).w(Tri).low(1300.0, 0.4).a(0.9).h(0.6).straight().at(end * 0.45).pan(p).send(3.0)); }
                for (i, d) in [7, 9, 11, 14].into_iter().enumerate() { h.kalimba(end + 0.1 + i as f32 * 0.09, key.hz(d), 0.12); }
                self.stand_back(0.7, 4.5);
            }
            // A new shore: open fifths rising, and a shimmer over them.
            Cue::Discover => {
                h.late = key.beat;
                for (i, d) in [0, 4, 8, 11].into_iter().enumerate() {
                    let t = i as f32 * 0.19;
                    h.kalimba(t, key.hz(d), 0.19);
                    h.add(tone(key.hz(d - 7), 0.09, 2.2).w(Tri).low(1100.0, 0.4).a(0.5).straight().at(t).pan(i as f32 * 0.4 - 0.6).send(3.0));
                }
                for (i, d) in [14, 16, 18, 21, 16].into_iter().enumerate() { let p = h.r(-0.6, 0.6); h.add(tone(key.hz(d), 0.022, 1.2).at(0.8 + i as f32 * 0.13).pan(p).send(4.0)); }
                self.stand_back(0.5, 2.6);
            }
            Cue::Page => {
                h.add(puff(3600.0, 0.16, 0.12).a(0.05).sweep(5200.0).straight());
                h.add(puff(2300.0, 0.14, 0.2).at(0.13).a(0.04).sweep(1300.0));
                h.grit(0.05, 4200.0, 6, 0.28, 0.03);
                h.kalimba(0.3, hz(4.0), 0.07);
            }
            // Bronze: its partials are nothing like a string's, and the low ones outlast the rest.
            Cue::Bell => {
                for (r, a, d) in [(0.5, 0.11, 4.2), (1.0, 0.17, 2.8), (1.19, 0.11, 2.1), (1.5, 0.05, 1.6), (2.0, 0.1, 1.3), (2.74, 0.06, 0.7), (4.07, 0.035, 0.35)] { h.add(tone(587.0 * r, a, d).trem(0.9 + r, 0.15).send(2.0)); }
                h.add(puff(3200.0, 0.12, 0.02));
            }
            Cue::Horn => {
                for (f, a) in [(196.0, 0.15), (246.9, 0.12), (98.0, 0.1)] { h.add(tone(f * 0.97, a, 0.22).w(Saw).to(f).glide(0.09).low(700.0, 0.9).sweep(1500.0).a(0.05).h(0.75).straight().send(2.5)); }
            }
            Cue::Conch => {
                h.add(tone(219.0, 0.26, 0.6).fm(1.0, 1.1).to(233.0).glide(0.25).a(0.16).h(1.2).vib(4.6, 0.006).straight().send(3.0));
                h.add(tone(438.0, 0.05, 0.6).to(466.0).glide(0.25).a(0.22).h(1.1).straight().send(3.0));
                h.add(puff(900.0, 0.08, 0.6).a(0.1).h(1.2).straight());
            }
            // How near is `g`: 1 overhead, 0.15 past four kilometres. The sound walks here at its own pace.
            Cue::Thunder => {
                h.late = ((1.0 - g) * 4500.0 / 343.0).min(9.0);
                h.send = 0.5;
                h.pan = h.r(-0.5, 0.5);
                let close = smooth(0.55, 0.95, g);
                let loud = 0.35 + 0.65 * g;
                if close > 0.0 {
                    h.add(puff(1.0, 0.5 * close, 0.1).high(1700.0, 0.6));
                    for _ in 0..5 { let (t, f) = (h.r(0.0, 0.25), h.r(900.0, 3200.0)); h.add(puff(f, 0.6 * close, 0.06).at(t)); }
                }
                let dark = 110.0 + 380.0 * g * g;
                h.add(puff(1.0, 1.6 * loud, 1.4).low(dark * 1.5, 0.6).sweep(dark * 0.6).a(0.02 + 0.5 * (1.0 - g)));
                for n in 0..6 {
                    let (t, p, k) = (0.25 + n as f32 * 0.5 + h.r(0.0, 0.3), h.r(-0.5, 0.5), h.r(0.6, 1.1));
                    h.add(puff(1.0, 1.5 * loud * (1.0 - n as f32 * 0.13) * k, 1.1 + 0.2 * n as f32).low(dark * k, 0.7).a(0.12 + 0.2 * (1.0 - g)).at(t).pan(p));
                }
                h.add(tone(50.0, 0.3 * loud, 2.6).to(33.0).a(0.06));
                if g > 0.6 { self.stand_back(0.4 * g, 2.0); }
            }
            // A song of a few long bent phrases, never the same, each coming back fainter off the deep.
            Cue::Whale => {
                let mut t = 0.0;
                let base = h.r(0.85, 1.2);
                for _ in 0..h.one(3, 5) {
                    let (a, b) = [(150.0, 92.0), (110.0, 178.0), (160.0, 80.0), (205.0, 262.0), (310.0, 190.0), (92.0, 96.0)][h.one(0, 5)];
                    let (a, b) = (a * base, b * base);
                    let (long, wob) = (h.r(1.1, 2.3), h.r(2.5, 5.0));
                    for (late, l) in [(0.0, 1.0), (0.62, 0.28), (1.3, 0.1)] {
                        h.add(tone(a, 0.26 * l, 0.8).to(b).glide(long).a(0.4).h(long - 0.5).vib(wob, 0.012).straight().at(t + late).pan(late * 0.3).send(3.5));
                        h.add(tone(a * 2.0, 0.07 * l, 0.6).to(b * 2.0).glide(long).a(0.5).h(long - 0.6).vib(wob, 0.012).straight().at(t + late).send(3.5));
                    }
                    if h.one(0, 2) == 0 { h.add(tone(26.0, 0.3, 0.7).to(44.0).ragged(0.1).band(330.0, 4.0).a(0.1).at(t + long).send(3.0)); }
                    t += long + h.r(0.5, 1.2);
                }
            }
            Cue::Dolphin => {
                let (a, b) = (h.r(26.0, 44.0), h.r(90.0, 170.0));
                h.add(tone(a, 0.05, 0.35).to(b).ragged(0.05).high(3000.0, 0.8).a(0.03));
                let mut t = 0.32;
                for _ in 0..h.one(1, 3) {
                    let (f, up, down, d) = (h.r(2200.0, 3300.0), h.r(1.25, 1.8), h.r(0.6, 1.2), h.r(0.13, 0.24));
                    h.add(tone(f, 0.075, 0.05).to(f * up).glide(d).a(0.03).h(d - 0.04).straight().at(t).send(2.0));
                    h.add(tone(f * up, 0.065, 0.08).to(f * down).glide(d).a(0.04).h(d - 0.05).straight().at(t + d - 0.01).send(2.0));
                    t += d * 2.0 + h.r(0.1, 0.24);
                }
            }
            Cue::GullCry => {
                let mut t = 0.0;
                for i in 0..h.one(2, 5) {
                    let d = if i == 0 { 0.34 } else { h.r(0.15, 0.2) };
                    let f = h.r(1280.0, 1450.0);
                    for (k, a) in [(1.0, 0.1), (2.0, 0.05), (3.0, 0.025)] {
                        h.add(tone(f * k * 0.82, a, 0.07).to(f * k).glide(0.05).a(0.03).at(t));
                        h.add(tone(f * k, a, d).to(f * k * 0.66).a(0.03).at(t + 0.05));
                    }
                    t += d * 0.8 + h.r(0.06, 0.12);
                }
            }
            // Almost a voice. Two throats a little apart that never agree, sinking; then breath, behind you.
            Cue::GauntCall => {
                let f = h.r(176.0, 200.0);
                for (k, p, t) in [(1.0, -0.35, 0.0), (1.062, 0.35, 0.12), (2.07, 0.0, 0.3)] { h.add(tone(f * k, 0.17 / k, 1.1).fm(1.007, 1.5).to(f * k * 0.71).a(0.55).h(0.7).vib(5.8, 0.013).straight().at(t).pan(p).send(4.0)); }
                h.add(tone(f * 0.5, 0.5, 1.4).to(f * 0.33).ragged(0.5).band(700.0, 5.0).sweep(380.0).a(0.5).h(0.4).send(3.0));
                h.add(puff(1900.0, 0.12, 1.0).a(0.7).sweep(700.0).at(1.0).pan(-0.2).straight().send(4.0));
                h.add(tone(41.0, 0.22, 2.0).a(0.4));
                self.stand_back(0.75, 3.2);
            }
            Cue::EngineStart => {
                for (i, t) in [0.0, 0.13, 0.25, 0.36, 0.46].into_iter().enumerate() { h.add(puff(1.0, 0.5 + 0.06 * i as f32, 0.07).low(240.0 + 40.0 * i as f32, 0.9).at(t)); }
                h.add(tone(38.0, 0.16, 0.5).w(Saw).to(92.0).glide(0.4).low(420.0, 0.8).sweep(900.0).a(0.06).h(0.2).at(0.42).straight());
            }
            Cue::EngineStop => {
                h.add(tone(92.0, 0.16, 1.0).w(Saw).to(28.0).low(800.0, 0.8).sweep(160.0).a(0.02));
                for (i, t) in [0.35, 0.58, 0.88].into_iter().enumerate() { h.add(puff(1.0, 0.35 - 0.08 * i as f32, 0.07).low(200.0, 0.9).at(t)); }
            }
            Cue::Bump => {
                h.add(tone(170.0, 0.4, 0.12).w(Tri).to(100.0));
                h.add(puff(1900.0, 0.16, 0.03));
                h.add(puff(1.0, 0.3, 0.14).low(500.0, 0.7));
                h.add(tone(60.0, 0.35, 0.12).ragged(0.4).band(430.0, 8.0).a(0.05).at(0.1));
            }
            Cue::Hull => {
                h.add(tone(98.0, 0.55, 0.4).w(Tri).to(52.0));
                h.add(puff(1.0, 0.6, 0.3).low(600.0, 0.7));
                for (f, a) in [(211.0, 0.09), (347.0, 0.06), (523.0, 0.04)] { h.add(tone(f, a, 0.7).send(2.0)); }
                h.add(tone(30.0, 0.7, 0.6).to(52.0).ragged(0.4).band(380.0, 9.0).sweep(620.0).a(0.12).at(0.2));
                self.stand_back(0.3, 0.8);
            }
            Cue::Crack => {
                h.add(puff(2600.0, 0.6, 0.025));
                h.add(tone(420.0, 0.3, 0.05).w(Tri).to(240.0));
                h.grit(0.02, 2200.0, 7, 0.3, 0.25);
                h.add(tone(90.0, 0.26, 0.2).to(60.0));
                h.add(tone(46.0, 0.3, 0.3).ragged(0.5).band(720.0, 7.0).at(0.06));
            }
            Cue::Leak => {
                h.add(puff(2500.0, 0.15, 0.4).a(0.12).h(0.35).straight());
                h.drops(6, 0.0, 0.7, 420.0, 980.0, 1.6, 0.06, 0.2);
            }
            Cue::Pump => {
                h.add(tone(140.0, 0.18, 0.2).w(Tri).to(88.0));
                h.add(puff(1.0, 0.4, 0.35).low(760.0, 1.2).sweep(420.0).at(0.13).a(0.05));
                h.drops(3, 0.18, 0.45, 240.0, 460.0, 1.4, 0.06, 0.1);
            }
            Cue::FireLit => {
                h.add(puff(1.0, 0.6, 0.7).low(260.0, 0.7).sweep(760.0).a(0.12));
                h.add(puff(1.0, 0.06, 0.4).high(3200.0, 0.6).at(0.08).a(0.08));
                h.grit(0.15, 2800.0, 10, 0.9, 0.12);
                h.kalimba(0.4, hz(-8.0), 0.07);
            }
            Cue::TorchLit => {
                h.add(puff(4200.0, 0.2, 0.05));
                h.add(puff(1.0, 0.35, 0.4).low(420.0, 0.7).sweep(900.0).at(0.07).a(0.05));
                h.grit(0.1, 3200.0, 4, 0.4, 0.07);
            }
            Cue::Coin => {
                for (s, t, d) in [(19.0, 0.0, 0.14), (24.0, 0.065, 0.32)] { h.add(tone(hz(s), 0.1, d).at(t)); h.add(tone(hz(s) * 2.76, 0.028, 0.05).at(t)); }
            }
            Cue::Open => {
                h.add(puff(1500.0, 0.12, 0.07).a(0.015).sweep(2300.0));
                h.add(tone(hz(-5.0), 0.1, 0.12));
                h.add(tone(hz(2.0), 0.09, 0.16).at(0.05));
            }
            Cue::Close => {
                h.add(puff(1900.0, 0.1, 0.07).a(0.015).sweep(1100.0));
                h.add(tone(hz(2.0), 0.09, 0.1));
                h.add(tone(hz(-5.0), 0.09, 0.14).at(0.05));
            }
            Cue::Click => {
                h.add(tone(880.0, 0.11, 0.045));
                h.add(puff(2400.0, 0.08, 0.01));
            }
            Cue::Net => {
                h.add(puff(1300.0, 0.25, 0.25).a(0.12).sweep(2600.0).straight());
                h.add(puff(1.0, 0.35, 0.3).low(1200.0, 0.7).sweep(500.0).at(0.28));
                h.grit(0.28, 1900.0, 8, 0.25, 0.06);
            }
            Cue::Spear => {
                h.add(puff(2400.0, 0.26, 0.12).a(0.03).sweep(1000.0));
                h.add(tone(310.0, 0.14, 0.16).w(Tri).to(250.0).trem(38.0, 0.6));
                if under { h.drops(5, 0.05, 0.3, 350.0, 800.0, 1.6, 0.04, 0.2); }
            }
            // Tonnes of animal out of the sea, a held breath, and down.
            Cue::Breach => {
                let s = 0.4 + 0.6 * g;
                h.add(puff(1400.0, 0.35 * s, 0.7).a(0.18).sweep(2600.0));
                h.add(tone(62.0, 0.7 * s, 0.7).to(30.0).at(0.95));
                h.add(puff(1.0, 1.1 * s, 1.1).low(1500.0, 0.7).sweep(240.0).at(0.95).a(0.01));
                h.add(puff(1.0, 0.22 * s, 1.3).high(2200.0, 0.6).at(1.0).a(0.06));
                h.add(puff(1500.0, 0.18 * s, 1.6).at(1.4).a(0.3));
                h.drops(9, 1.1, 2.4, 600.0, 1700.0, 1.5, 0.025, 0.5);
            }
            // Too low and too slow to be weather.
            Cue::MythNear => {
                let f = h.r(34.0, 39.0);
                h.add(tone(f, 0.42, 2.4).to(f * 0.8).a(1.1).h(1.0).straight().trem(1.3, 0.4));
                h.add(tone(f * 2.0, 0.16, 2.2).fm(1.5, 1.8).to(f * 1.5).a(1.3).h(0.8).straight().send(4.0));
                for (k, p, a) in [(3.03, 0.4, 1.2), (2.97, -0.4, 1.4)] { h.add(tone(f * k, 0.1, 2.0).w(Saw).to(f * k * 0.92).low(260.0, 1.2).a(a).h(0.8).straight().pan(p).send(3.0)); }
                h.add(puff(1.0, 0.6, 2.5).low(120.0, 0.8).a(0.8));
                h.add(tone(622.0, 0.018, 2.0).to(587.0).a(1.4).straight().at(0.6).send(5.0));
                self.stand_back(0.8, 4.0);
            }
            Cue::SailFlap => {
                let k = h.r(0.8, 1.25);
                for (t, a) in [(0.0, 1.0), (0.09, 0.6), (0.17, 0.4)] {
                    h.add(puff(420.0 * k, 0.5 * a, 0.07).a(0.008).at(t));
                    h.add(puff(1600.0 * k, 0.12 * a, 0.035).at(t + 0.01));
                    h.add(tone(88.0 * k, 0.15 * a, 0.06).to(60.0).at(t));
                }
            }
            Cue::Scope => {
                for n in 0..4 { h.add(puff(2700.0, 0.12, 0.008).at(n as f32 * 0.035)); }
                h.add(puff(1200.0, 0.1, 0.12).a(0.04).sweep(2000.0).straight());
                h.add(tone(520.0, 0.05, 0.05).w(Tri).at(0.15));
            }
            // One that came after this was written: a plain soft knock.
            #[allow(unreachable_patterns)]
            _ => {
                h.add(puff(1200.0, 0.1, 0.03));
                h.add(tone(220.0, 0.1, 0.06).w(Tri));
            }
        }
    }

    /// The sounds nobody asks for: `gain` and `pan` as a cue's.
    pub fn wild(&mut self, pool: &mut Pool, w: Wild, gain: f32, pan: f32) {
        use Wave::*;
        let (bus, kept, send) = match w { Wild::Bubble => (Bus::Near, 0, 0.2), Wild::Drip => (Bus::Air, 0, 0.8), Wild::Stalk | Wild::Mark => (Bus::Ear, 3, 0.15), _ => (Bus::Air, 0, 0.3) };
        let rate = 1.0 + match w { Wild::Mark => 0.0, Wild::Stalk => 0.01, _ => 0.08 } * pool.rng.white();
        let mut h = Hand { pool, gain: unit(gain), pan: clamp(pan, -1.0, 1.0), dark: 9000.0, send, rate, bus, kept, late: 0.0 };
        match w {
            Wild::Bird => {
                let (f, up) = (h.r(2300.0, 3600.0), h.r(0.8, 1.35));
                let mut t = 0.0;
                for _ in 0..h.one(2, 6) { let d = h.r(0.05, 0.12); h.add(tone(f, 0.03, d).to(f * up).a(0.012).at(t)); t += d + h.r(0.03, 0.1); }
            }
            Wild::Ice => {
                h.add(tone(38.0, 0.5, 0.7).to(62.0).ragged(0.25).band(310.0, 12.0).sweep(420.0).a(0.1));
                h.add(tone(150.0, 0.14, 0.1).w(Tri).to(70.0).at(0.62));
                h.add(tone(1900.0, 0.03, 0.5).to(700.0).at(0.64).send(3.0));
            }
            Wild::Timber => {
                let (f, d, k) = (h.r(16.0, 30.0), h.r(0.5, 1.1), h.r(0.6, 1.3));
                h.add(tone(f, 0.4, d).to(f * k).ragged(0.2).band(330.0, 10.0).sweep(470.0).a(0.18).straight());
                h.add(tone(f * 1.01, 0.2, d).to(f * k).ragged(0.2).band(880.0, 12.0).a(0.2).straight());
            }
            Wild::Bubble => {
                let f = h.r(240.0, 620.0);
                let mut t = 0.0;
                for i in 0..h.one(1, 4) { let k = f * (1.0 + 0.13 * i as f32); h.add(tone(k, 0.05, 0.1).to(k * 1.5).a(0.014).at(t)); t += h.r(0.05, 0.12); }
            }
            Wild::Drip => {
                let f = h.r(900.0, 1500.0);
                h.add(tone(f, 0.12, 0.1).to(f * 1.7).glide(0.05).a(0.002));
                h.add(puff(3400.0, 0.06, 0.006));
                if h.one(0, 2) == 0 { h.add(tone(f * 1.3, 0.04, 0.07).to(f * 2.0).at(0.13)); }
            }
            Wild::Tap => {
                let (f, gap) = (h.r(480.0, 900.0), h.r(0.28, 0.4));
                for n in 0..h.one(2, 5) { let a = 0.05 * h.r(0.6, 1.0); h.add(tone(f, a, 0.04).w(Tri).at(n as f32 * gap)); h.add(puff(1900.0, a, 0.012).at(n as f32 * gap)); }
            }
            Wild::Grunt => {
                let f = h.r(120.0, 210.0);
                for n in 0..h.one(2, 4) { h.add(tone(f, 0.12, 0.06).w(Tri).to(f * 0.75).trem(60.0, 0.6).at(n as f32 * 0.12)); }
            }
            Wild::Rigging => {
                let f = h.r(900.0, 1400.0);
                h.add(tone(f, 0.022, 0.2));
                h.add(tone(f * 2.4, 0.012, 0.09));
                h.add(puff(2600.0, 0.03, 0.01));
            }
            Wild::Halyard => {
                h.add(puff(500.0, 0.35, 0.09).a(0.01));
                h.add(puff(1500.0, 0.08, 0.04).at(0.015));
            }
            Wild::Stalk => {
                for n in 0..2 {
                    for (o, f) in [(0.0, 82.4), (0.21, 87.3)] { let t = n as f32 * 0.42 + o; h.add(tone(f, 0.26, 0.2).w(Saw).low(620.0, 1.0).a(0.012).at(t)); h.add(tone(f * 0.5, 0.16, 0.2).at(t)); }
                }
                h.add(tone(659.0, 0.03, 0.9).to(698.0).a(0.5).straight().send(3.0));
                self.stand_back(0.45, 1.6);
            }
            Wild::Mark => {
                h.add(tone(660.0, 0.22, 0.1).to(1320.0));
                h.add(tone(1320.0, 0.1, 0.22).at(0.06));
            }
        }
    }
}
