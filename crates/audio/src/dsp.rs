//! The small sums everything here is made from. All of it works a block at a time and allocates nothing.
/// Frames worked out at once: controls move this often, and glide between.
pub const BLOCK: usize = 64;
pub type Buf = [f32; BLOCK];
pub const TAU: f32 = std::f32::consts::TAU;

/// A number in a range, whatever came in: NaN is the low end.
pub fn clamp(v: f32, a: f32, b: f32) -> f32 { if v > a { v.min(b) } else { a } }
pub fn unit(v: f32) -> f32 { clamp(v, 0.0, 1.0) }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn semis(n: f32) -> f32 { (n / 12.0).exp2() }
/// Too small to hear, and slow to reckon with: nothing.
pub fn flush(v: &mut f32) { if !(v.abs() > 1e-15 && v.abs() < 1e6) { *v = 0.0; } }
/// A sine of a phase in turns (0..1): a parabola bent true, good to a thousandth.
#[inline(always)]
pub fn sine(p: f32) -> f32 { let t = p - 0.5; let y = 16.0 * t * t.abs() - 8.0 * t; 0.225 * (y * y.abs() - y) + y }
#[inline(always)]
pub fn wrap(p: f32) -> f32 { if p >= 1.0 { p - 1.0 } else { p } }
/// Takes the corner off a saw's or a square's edge, so that it does not fold back as a whistle.
#[inline(always)]
pub fn blep(p: f32, dt: f32) -> f32 { if p < dt { let t = p / dt; t + t - t * t - 1.0 } else if p > 1.0 - dt { let t = (p - 1.0) / dt; t * t + t + t + 1.0 } else { 0.0 } }
#[inline(always)]
pub fn saw(p: f32, dt: f32) -> f32 { 2.0 * p - 1.0 - blep(p, dt) }
#[inline(always)]
pub fn square(p: f32, dt: f32) -> f32 { (if p < 0.5 { 1.0 } else { -1.0 }) + blep(p, dt) - blep(wrap(p + 0.5), dt) }
#[inline(always)]
pub fn triangle(p: f32) -> f32 { 1.0 - 4.0 * (wrap(p + 0.25) - 0.5).abs() }

/// Chance, and white noise.
#[derive(Clone)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self { Self(seed | 1) }
    #[inline(always)]
    pub fn next(&mut self) -> u32 { let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x }
    #[inline(always)]
    pub fn white(&mut self) -> f32 { self.next() as i32 as f32 * 4.656_613e-10 }
    pub fn f(&mut self) -> f32 { (self.next() >> 8) as f32 / 16_777_216.0 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { lerp(a, b, self.f()) }
    pub fn chance(&mut self, p: f32) -> bool { self.f() < p }
    pub fn below(&mut self, n: usize) -> usize { if n == 0 { 0 } else { (self.next() >> 4) as usize % n } }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pass { Low, Band, High }
/// A state-variable filter that stays put however fast it is swept.
#[derive(Clone, Copy, Default)]
pub struct Svf { a: f32, b: f32, a1: f32, a2: f32, a3: f32, k: f32 }
impl Svf {
    pub const ZERO: Svf = Svf { a: 0.0, b: 0.0, a1: 0.0, a2: 0.0, a3: 0.0, k: 1.0 };
    pub fn set(&mut self, hz: f32, q: f32, rate: f32) {
        let g = (std::f32::consts::PI * clamp(hz, 10.0, rate * 0.45) / rate).tan();
        self.k = 1.0 / q.max(0.1);
        self.a1 = 1.0 / (1.0 + g * (g + self.k)); self.a2 = g * self.a1; self.a3 = g * self.a2;
    }
    #[inline(always)]
    fn step(&mut self, x: f32) -> (f32, f32) {
        let v3 = x - self.b; let v1 = self.a1 * self.a + self.a2 * v3; let v2 = self.b + self.a2 * self.a + self.a3 * v3;
        self.a = 2.0 * v1 - self.a; self.b = 2.0 * v2 - self.b; (v1, v2)
    }
    #[inline(always)]
    pub fn low(&mut self, x: f32) -> f32 { self.step(x).1 }
    /// As loud at its middle as what goes in.
    #[inline(always)]
    pub fn band(&mut self, x: f32) -> f32 { self.k * self.step(x).0 }
    #[inline(always)]
    pub fn high(&mut self, x: f32) -> f32 { let (b, l) = self.step(x); x - self.k * b - l }
    pub fn run(&mut self, pass: Pass, buf: &mut [f32]) {
        match pass { Pass::Low => for x in buf { *x = self.low(*x) }, Pass::Band => for x in buf { *x = self.band(*x) }, Pass::High => for x in buf { *x = self.high(*x) } }
    }
    pub fn rest(&mut self) { flush(&mut self.a); flush(&mut self.b); }
}

/// A level that glides: told where to go once a block, and followed sample by sample.
#[derive(Clone, Copy, Default)]
pub struct Glide { pub v: f32, step: f32 }
impl Glide {
    pub fn at(v: f32) -> Self { Self { v, step: 0.0 } }
    /// `share`: how much of the way to go this block (see `Rates::share`).
    pub fn toward(&mut self, to: f32, share: f32) { let to = if to.is_finite() { to } else { 0.0 }; let mut d = (to - self.v) * share; if d.abs() < 1e-9 { d = to - self.v; } self.step = d / BLOCK as f32; }
    /// Straight there over this block.
    pub fn to(&mut self, to: f32) { self.toward(to, 1.0); }
    #[inline(always)]
    pub fn next(&mut self) -> f32 { self.v += self.step; self.v }
    pub fn skip(&mut self) { self.v += self.step * BLOCK as f32; self.step = 0.0; }
    pub fn silent(&self) -> bool { self.v.abs() < 1e-5 && (self.v + self.step * BLOCK as f32).abs() < 1e-5 }
}

/// Something that wanders between a lull and a blow, taking a new mind every few seconds.
#[derive(Clone, Copy)]
pub struct Drift { pub v: f32, to: f32, left: f32 }
impl Drift {
    pub fn new(v: f32) -> Self { Self { v, to: v, left: 0.0 } }
    pub fn tick(&mut self, dt: f32, rng: &mut Rng, every: (f32, f32), settle: f32) -> f32 {
        self.left -= dt;
        if self.left <= 0.0 { self.left = rng.range(every.0, every.1); self.to = rng.f(); }
        self.v += (self.to - self.v) * (dt / settle).min(1.0); self.v
    }
}
/// The share of the way gone in `dt` by what settles in about `seconds`.
pub fn share(dt: f32, seconds: f32) -> f32 { 1.0 - (-dt / seconds.max(1e-4)).exp() }
