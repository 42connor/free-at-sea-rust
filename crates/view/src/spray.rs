//! What is loose in the air and the water: spray, smoke, bubbles, sparks, dust. One pool of a fixed size, so a storm costs no more
//! than a calm; and the rings on the water.
use fas_core::{math::{Rng, TAU, smoothstep}, swell::Water};
use fas_draw::{Particle, Puff, Ripple};
use glam::{Vec2, Vec3, Vec4, vec3, vec4};

pub const MOST: usize = 1400;
const RINGS: usize = 16;
const RING_LIFE: f32 = 5.0;
const G: f32 = 9.81;
/// What drifts in the water (or the air) about the eye: a box this wide, always as full.
const MOTES: usize = 110;
const MOTE_BOX: f32 = 14.0;
pub const WHITE: Vec4 = vec4(0.93, 0.96, 1.0, 0.8);

#[derive(Clone, Copy)]
struct Bit { p: Particle, age: f32, life: f32, size: f32, alpha: f32, fall: f32, drag: f32, /// Gone once it is back at the water: thrown water, not mist.
    sinks: bool }

pub struct Spray { bits: Vec<Bit>, rings: [Ripple; RINGS], next: usize, pub rng: Rng, motes: Vec<Vec3>, pub out: Vec<Particle>, pub ripples: Vec<Ripple> }
impl Default for Spray {
    fn default() -> Self {
        let mut rng = Rng::new(0x5b7a);
        let motes = (0..MOTES).map(|_| vec3(rng.f(), rng.f(), rng.f()) * MOTE_BOX).collect();
        Self { bits: Vec::with_capacity(MOST), rings: [Ripple { pos: Vec2::ZERO, age: RING_LIFE, strength: 0.0 }; RINGS], next: 0, rng, motes, out: Vec::with_capacity(MOST + MOTES), ripples: Vec::with_capacity(RINGS) }
    }
}
impl Spray {
    pub fn count(&self) -> usize { self.bits.len() }
    fn j(&mut self, k: f32) -> f32 { (self.rng.f() - 0.5) * 2.0 * k }
    pub fn jit(&mut self, k: f32) -> Vec3 { vec3(self.j(k), self.j(k), self.j(k)) }
    /// How many to throw this step at `rate` a second.
    pub fn n(&mut self, rate: f32, dt: f32) -> usize { if rate > 0.0 { (rate * dt + self.rng.f()).min(200.0) as usize } else { 0 } }
    #[allow(clippy::too_many_arguments)]
    fn throw(&mut self, kind: Puff, pos: Vec3, vel: Vec3, size: f32, color: Vec4, life: f32, fall: f32, drag: f32, sinks: bool) {
        if self.bits.len() >= MOST || !pos.is_finite() || !vel.is_finite() { return; }
        self.bits.push(Bit { p: Particle { pos, size: 0.0, color, kind, vel }, age: 0.0, life: life.max(0.05), size, alpha: color.w, fall, drag, sinks });
    }
    pub fn drop(&mut self, pos: Vec3, vel: Vec3, size: f32, life: f32) { self.throw(Puff::Spray, pos, vel, size, WHITE, life, G, 1.1, true); }
    pub fn smoke(&mut self, pos: Vec3, vel: Vec3, size: f32, color: Vec4, life: f32) { self.throw(Puff::Smoke, pos, vel, size, color, life, -0.15, 0.5, false); }
    pub fn bubble(&mut self, pos: Vec3, vel: Vec3, size: f32) { let life = 2.0 + self.rng.f() * 3.0; self.throw(Puff::Bubble, pos, vel, size, vec4(0.8, 0.93, 1.0, 0.7), life, -1.1, 1.6, false); }
    pub fn spark(&mut self, pos: Vec3, vel: Vec3, size: f32, life: f32) { self.throw(Puff::Spark, pos, vel, size, vec4(1.0, 0.55, 0.16, 1.0), life, 1.2, 0.8, false); }
    pub fn mote(&mut self, pos: Vec3, vel: Vec3, size: f32, color: Vec4, life: f32) { self.throw(Puff::Mote, pos, vel, size, color, life, 0.0, 1.0, false); }
    pub fn leaf(&mut self, pos: Vec3, vel: Vec3) { let life = 3.0 + self.rng.f() * 3.0; self.throw(Puff::Leaf, pos, vel, 0.05, vec4(0.3, 0.42, 0.1, 1.0), life, 0.5, 0.1, false); }
    pub fn ring(&mut self, pos: Vec2, strength: f32) { if pos.is_finite() { self.rings[self.next] = Ripple { pos, age: 0.0, strength: strength.clamp(0.0, 2.0) }; self.next = (self.next + 1) % RINGS; } }

    /// Something falls into the water: drops up and out, a ring, and under it bubbles.
    pub fn splash(&mut self, at: Vec3, force: f32) {
        let f = force.clamp(0.05, 2.0);
        self.ring(Vec2::new(at.x, at.z), f);
        for _ in 0..(8.0 + 46.0 * f) as usize {
            let a = self.rng.f() * TAU; let out = (0.5 + self.rng.f() * 1.8) * f.sqrt(); let up = (1.4 + self.rng.f() * 3.4) * f.sqrt();
            let (p, size) = (at + vec3(a.cos(), 0.05, a.sin()) * 0.25 * f, 0.03 + self.rng.f() * 0.08 * f.sqrt());
            self.drop(p, vec3(a.cos() * out, up, a.sin() * out), size, 1.8);
        }
        if f > 0.3 { for _ in 0..3 { let v = self.jit(0.5); self.throw(Puff::Splash, at + Vec3::Y * 0.15, vec3(v.x, 1.0 * f, v.z), 0.55 * f, vec4(0.93, 0.96, 1.0, 0.45), 0.7, 2.5, 1.0, false); } }
        for _ in 0..(10.0 * f) as usize { let v = self.jit(0.8); self.bubble(at - Vec3::Y * 0.2 + v * 0.3, vec3(v.x, -0.8 * f, v.z), 0.02 + 0.02 * f); }
    }
    /// Bits of what is worked, thrown back from it.
    pub fn burst(&mut self, at: Vec3, color: Vec3, n: u8, under: bool) {
        for _ in 0..n.min(60) {
            let v = self.jit(1.6); let size = 0.02 + self.rng.f() * 0.045;
            let (fall, drag) = if under { (0.5, 3.0) } else { (G, 0.5) };
            self.throw(Puff::Mote, at, vec3(v.x, v.y.abs() + 0.8, v.z), size, color.extend(1.0), 0.7 + size * 12.0, fall, drag, false);
        }
        for _ in 0..n / 5 { let v = self.jit(0.4); self.throw(Puff::Smoke, at, vec3(v.x, 0.3, v.z), 0.3, (color * 0.9).extend(0.28), 1.1, 0.0, 1.5, false); }
    }
    /// A hull making way: sheets off either bow, and white astern. `half` her length, `beam` her width, `speed` m/s.
    pub fn hull(&mut self, at: Vec3, yaw: f32, speed: f32, half: f32, beam: f32, dt: f32) {
        let (f, r) = (vec3(yaw.cos(), 0.0, yaw.sin()), vec3(-yaw.sin(), 0.0, yaw.cos()));
        let k = smoothstep(2.0, 12.0, speed.abs()); let big = (half / 5.0).clamp(0.5, 2.2);
        for n in 0..self.n(70.0 * k * big, dt) {
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            let p = at + f * half * (0.45 + self.rng.f() * 0.3) * speed.signum() + r * side * beam * 0.4 + Vec3::Y * 0.05;
            let v = f * speed * (0.35 + self.rng.f() * 0.3) + r * side * (0.8 + self.rng.f() * 1.8) * (0.5 + k) + Vec3::Y * (0.8 + self.rng.f() * 2.2) * (0.4 + k);
            let size = (0.04 + self.rng.f() * 0.08) * big; self.drop(p, v, size, 1.4);
        }
        for _ in 0..self.n(34.0 * k * big, dt) {
            let fan = self.j(0.9); let p = at - f * half * 0.95 * speed.signum() + r * self.j(beam * 0.3);
            let v = f * speed * 0.25 + r * fan + Vec3::Y * (0.8 + self.rng.f() * 1.7 * k); let size = 0.05 + self.rng.f() * 0.07; self.drop(p, v, size, 1.1);
        }
    }
    /// A skirt's or a low aircraft's wash: thrown outward from round an ellipse.
    pub fn wash(&mut self, at: Vec3, yaw: f32, half: f32, beam: f32, rate: f32, dt: f32) {
        for _ in 0..self.n(rate, dt) {
            let a = self.rng.f() * TAU; let (x, z) = (a.cos() * half, a.sin() * beam);
            let o = vec3(yaw.cos() * x - yaw.sin() * z, 0.0, yaw.sin() * x + yaw.cos() * z);
            let v = o.normalize_or_zero() * (2.5 + self.rng.f() * 2.5) + Vec3::Y * (0.8 + self.rng.f() * 2.0); let size = 0.05 + self.rng.f() * 0.1; self.drop(at + o, v, size, 1.4);
        }
    }
    /// A fire's: sparks and smoke, less as it burns down. `k` 0 to 1.
    pub fn fire(&mut self, at: Vec3, k: f32, wind: Vec2, dt: f32) {
        for _ in 0..self.n(7.0 * k, dt) { let v = self.jit(0.35); self.spark(at + v * 0.4, vec3(v.x + wind.x * 0.05, 1.3 + v.y, v.z + wind.y * 0.05), 0.022, 1.3); }
        for _ in 0..self.n(5.0 * (0.4 + 0.6 * k), dt) { let v = self.jit(0.15); self.smoke(at + Vec3::Y * 0.6 + v, vec3(v.x, 0.9, v.z), 0.5, vec4(0.32, 0.31, 0.3, 0.3), 4.0); }
    }
    /// Moves everything on.
    pub fn step(&mut self, dt: f32, water: Water, wind: Vec2) {
        let mut n = 0;
        while n < self.bits.len() {
            let b = &mut self.bits[n];
            b.age += dt;
            b.p.vel.y -= b.fall * dt;
            let slow = (-b.drag * dt).exp();
            match b.p.kind {
                Puff::Smoke | Puff::Leaf => { let w = vec3(wind.x, 0.0, wind.y) * 0.45; b.p.vel = w + (b.p.vel - w) * slow; }
                Puff::Bubble => { b.p.vel *= slow; let a = b.age * 9.0 + b.size * 900.0; b.p.vel.x += a.cos() * dt * 0.9; b.p.vel.z += a.sin() * dt * 0.9; }
                _ => { b.p.vel.x *= slow; b.p.vel.z *= slow; if b.fall < 1.0 { b.p.vel.y *= slow; } }
            }
            b.p.pos += b.p.vel * dt;
            let (t, y) = (b.age / b.life, b.p.pos.y);
            let gone = t >= 1.0 || b.sinks && b.p.vel.y < 0.0 && y < 4.0 && y < water.height(b.p.pos.x, b.p.pos.z) || b.p.kind == Puff::Bubble && y > -4.0 && y > water.height(b.p.pos.x, b.p.pos.z);
            if gone { self.bits.swap_remove(n); continue; }
            // Bursts out quickly, then thins to nothing; smoke and mist open out as they go.
            let (size, alpha) = match b.p.kind {
                Puff::Smoke => (b.size * (0.4 + 2.2 * t), (t * 8.0).min(1.0) * (1.0 - t)),
                Puff::Splash => (b.size * (0.5 + 1.2 * t), 1.0 - t),
                Puff::Bubble => (b.size, (t * 8.0).min(1.0)),
                _ => (b.size * (t * 6.0).min(1.0) * (1.0 - t * t), 1.0),
            };
            b.p.size = size; b.p.color.w = b.alpha * alpha;
            n += 1;
        }
        for r in &mut self.rings { r.age = (r.age + dt).min(RING_LIFE); }
    }
    /// What is to be drawn, as the eye stands: the pool, what drifts about the eye under the water, and the rings that are still spreading.
    pub fn gather(&mut self, eye: Vec3, under: bool, time: f32, glow: f32) {
        self.out.clear(); self.ripples.clear();
        self.out.extend(self.bits.iter().map(|b| b.p));
        if under {
            let drift = vec3(0.05, -0.03, 0.035) * time;
            let half = MOTE_BOX * 0.5;
            for (n, m) in self.motes.iter().enumerate() {
                let p = (*m + drift * (0.6 + (n % 7) as f32 * 0.12) - eye).rem_euclid(Vec3::splat(MOTE_BOX)) - Vec3::splat(half);
                let far = p.length(); let fade = smoothstep(half, half * 0.6, far) * smoothstep(0.2, 0.9, far);
                if p.y + eye.y > -0.2 || fade <= 0.0 { continue; }
                let lit = n % 4 == 0 && glow > 0.05;
                let color = if lit { vec4(0.25, 0.9, 0.95, (0.8 * glow).min(1.0) * fade) } else { vec4(0.75, 0.88, 0.85, 0.3 * fade) };
                self.out.push(Particle { pos: eye + p, size: 0.008 + (n % 5) as f32 * 0.003, color, kind: Puff::Mote, vel: Vec3::ZERO });
            }
        }
        self.ripples.extend(self.rings.iter().filter(|r| r.age < RING_LIFE && r.strength > 0.0));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const SEA: Water = Water { t: 0.0, calm: 1.0 };
    #[test]
    fn the_pool_is_never_overrun_and_empties() {
        let mut s = Spray::default();
        for _ in 0..80 { s.splash(vec3(1.0, 0.0, 2.0), 2.0); s.burst(Vec3::Y, Vec3::ONE, 60, false); s.hull(Vec3::ZERO, 0.3, 20.0, 12.0, 4.0, 0.5); }
        assert_eq!(s.count(), MOST);
        for _ in 0..1200 { s.step(1.0 / 60.0, SEA, Vec2::X * 5.0); }
        assert_eq!(s.count(), 0);
        s.gather(Vec3::ZERO, false, 0.0, 0.0);
        assert!(s.out.is_empty() && s.ripples.is_empty());
    }
    #[test]
    fn what_is_drawn_is_finite() {
        let mut s = Spray::default();
        s.splash(Vec3::splat(f32::NAN), 1.0); s.ring(Vec2::splat(f32::INFINITY), 1.0); s.splash(Vec3::ZERO, 1.0);
        for _ in 0..30 { s.step(0.03, SEA, Vec2::ZERO); s.gather(vec3(5000.0, -9.0, -5000.0), true, 900.0, 1.0); assert!(s.out.iter().all(|p| p.pos.is_finite() && p.size >= 0.0 && (0.0..=1.0).contains(&p.color.w))); }
        assert!(!s.out.is_empty());
    }
    #[test]
    fn bubbles_stay_in_the_water() { let mut s = Spray::default(); for _ in 0..50 { s.bubble(vec3(0.0, -1.5, 0.0), Vec3::ZERO, 0.02); } for _ in 0..300 { s.step(1.0 / 60.0, SEA, Vec2::ZERO); s.gather(Vec3::ZERO, false, 0.0, 0.0); assert!(s.out.iter().all(|p| p.pos.y < 1.2)); } }
}
