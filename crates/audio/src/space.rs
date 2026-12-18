//! The place: what rings after a sound, the music's echo, and the hand on the level at the very end.
use crate::dsp::*;
const LINES: usize = 8;
const MS: [f32; LINES] = [29.7, 34.3, 39.1, 43.9, 50.3, 57.1, 64.7, 71.9];
/// Eight delays feeding one another, each a little dull: a room, a cave, or the weight of the water by how long it rings.
pub struct Reverb { lines: [Vec<f32>; LINES], at: [usize; LINES], dull: [f32; LINES], keep: [f32; LINES], spread: [Vec<f32>; 2], sat: [usize; 2], seconds: f32, tone: f32, rate: f32, hot: u32 }
impl Reverb {
    pub fn new(rate: f32) -> Self {
        let mut r = Self { lines: MS.map(|ms| vec![0.0; (ms * 0.001 * rate) as usize | 1]), at: [0; LINES], dull: [0.0; LINES], keep: [0.0; LINES], spread: [vec![0.0; (0.0071 * rate) as usize | 1], vec![0.0; (0.0083 * rate) as usize | 1]], sat: [0; 2], seconds: 1.1, tone: 5000.0, rate, hot: 0 };
        r.place(1.1, 5000.0, 1.0);
        r
    }
    /// How long it rings, how dull (Hz), and what share of the way there to go now.
    pub fn place(&mut self, seconds: f32, tone: f32, share: f32) {
        self.seconds += (seconds - self.seconds) * share;
        self.tone += (tone - self.tone) * share;
        for (k, l) in self.keep.iter_mut().zip(&self.lines) { *k = 0.001f32.powf(l.len() as f32 / self.rate / self.seconds.max(0.1)); }
    }
    pub fn run(&mut self, input: &[Buf; 2], out: &mut [Buf; 2]) {
        // Nothing put in for longer than it rings: nothing to reckon.
        if input.iter().flatten().any(|x| x.abs() > 1e-7) { self.hot = (self.seconds * 2.0 * self.rate / BLOCK as f32) as u32 + 60; }
        if self.hot == 0 { return; }
        self.hot -= 1;
        let k = 1.0 - (-TAU * self.tone / self.rate).exp();
        for i in 0..BLOCK {
            let mut x = [input[0][i], input[1][i]];
            for c in 0..2 {
                let d = &mut self.spread[c];
                let a = self.sat[c];
                let o = d[a];
                let v = x[c] + 0.6 * o;
                d[a] = v;
                x[c] = o - 0.6 * v;
                self.sat[c] = if a + 1 >= d.len() { 0 } else { a + 1 };
            }
            let mut y = [0.0f32; LINES];
            let mut sum = 0.0;
            for n in 0..LINES {
                let o = self.lines[n][self.at[n]];
                self.dull[n] += k * (o - self.dull[n]);
                y[n] = self.dull[n] * self.keep[n];
                sum += y[n];
            }
            sum *= 2.0 / LINES as f32;
            for n in 0..LINES {
                let a = self.at[n];
                self.lines[n][a] = x[n & 1] * 0.4 + y[n] - sum;
                self.at[n] = if a + 1 >= self.lines[n].len() { 0 } else { a + 1 };
            }
            out[0][i] += y[0] - y[2] + y[4] - y[6] + 0.3 * (y[1] - y[5]);
            out[1][i] += y[1] - y[3] + y[5] - y[7] + 0.3 * (y[2] - y[6]);
        }
        for d in &mut self.dull { flush(d); }
        if self.hot == 0 { for l in self.lines.iter_mut().chain(&mut self.spread) { l.fill(0.0); } self.dull = [0.0; LINES]; }
    }
}

/// What comes back off the water after a note: side to side, softer and duller each time.
pub struct Echo { line: [Vec<f32>; 2], at: usize, dull: [f32; 2], rate: f32, hot: u32 }
impl Echo {
    pub fn new(rate: f32) -> Self { let n = (0.41 * rate) as usize; Self { line: [vec![0.0; n], vec![0.0; n]], at: 0, dull: [0.0; 2], rate, hot: 0 } }
    pub fn run(&mut self, input: &[Buf; 2], out: &mut [Buf; 2], ring: &mut [Buf; 2]) {
        if input.iter().flatten().any(|x| x.abs() > 1e-7) { self.hot = (5.0 * self.rate / BLOCK as f32) as u32; }
        if self.hot == 0 { return; }
        self.hot -= 1;
        let k = 1.0 - (-TAU * 2600.0 / self.rate).exp();
        for i in 0..BLOCK {
            let (a, b) = (self.line[0][self.at], self.line[1][self.at]);
            self.dull[0] += k * (a - self.dull[0]);
            self.dull[1] += k * (b - self.dull[1]);
            let (l, r) = (self.dull[0], self.dull[1]);
            self.line[0][self.at] = input[0][i] + 0.36 * r;
            self.line[1][self.at] = input[1][i] + 0.36 * l;
            self.at += 1;
            if self.at >= self.line[0].len() { self.at = 0; }
            out[0][i] += 0.5 * l;
            out[1][i] += 0.5 * r;
            ring[0][i] += 0.2 * l;
            ring[1][i] += 0.2 * r;
        }
        flush(&mut self.dull[0]);
        flush(&mut self.dull[1]);
        if self.hot == 0 { self.line[0].fill(0.0); self.line[1].fill(0.0); }
    }
}

const CEILING: f32 = 0.89;
const KNEE: f32 = 0.45;
/// Never over the ceiling: it hears one block ahead and eases the level down before what is loud arrives. The steady
/// weight under 0 Hz is taken off here too.
pub struct Limiter { held: [Buf; 2], need: f32, gain: f32, dc: [f32; 2], x: [f32; 2], up: f32, r: f32 }
impl Limiter {
    pub fn new(rate: f32) -> Self { Self { held: [[0.0; BLOCK]; 2], need: 1.0, gain: 1.0, dc: [0.0; 2], x: [0.0; 2], up: share(BLOCK as f32 / rate, 0.25), r: 1.0 - TAU * 8.0 / rate } }
    pub fn run(&mut self, buf: &mut [Buf; 2]) {
        let mut peak = 0.0f32;
        for c in 0..2 {
            for s in buf[c].iter_mut() {
                let v = if s.is_finite() { *s } else { 0.0 };
                let y = v - self.x[c] + self.r * self.dc[c];
                self.x[c] = v;
                self.dc[c] = y;
                *s = y;
                peak = peak.max(y.abs());
            }
            flush(&mut self.dc[c]);
        }
        // From half way up it leans back more and more, so that it is never heard to grab.
        let want = if peak > KNEE { let over = (peak - KNEE) / (CEILING - KNEE); (KNEE + (CEILING - KNEE) * over / (1.0 + over * over).sqrt()) / peak } else { 1.0 };
        let free = self.gain + (1.0 - self.gain) * self.up;
        let to = free.min(self.need).min(want);
        let step = (to - self.gain) / BLOCK as f32;
        for i in 0..BLOCK {
            self.gain += step;
            for c in 0..2 { let new = buf[c][i]; buf[c][i] = clamp(self.held[c][i] * self.gain, -1.0, 1.0); self.held[c][i] = new; }
        }
        self.gain = to;
        self.need = want;
    }
}
