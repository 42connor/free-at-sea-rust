//! The camera: the eye on the body, or behind it, with all that makes a step, a knock, a hull and a glass felt.
use fas_core::{body::Mode, game::Game, math::{TAU, ahead, ease, look, smoothstep, wrap}, vessel};
use fas_draw::Camera;
use glam::{Vec3, vec3};

/// A knock: how fast it dies (a second), and the most it turns, tips and rolls the eye (radians).
const KNOCK: (f32, Vec3) = (1.5, vec3(0.03, 0.025, 0.04));
/// Share of the telescope's way up at which the eyepiece is at the eye.
pub const AT_EYE: f32 = 0.62;
/// Seconds between the two views.
const BLEND: f32 = 0.4;
/// The share of a hull's lean the eye takes at the helm: a head keeps itself level.
const LEAN: f32 = 0.35;

#[derive(Default)]
pub struct Eye {
    trauma: f32, clock: f32,
    /// 0 in the eyes to 1 behind; how far behind now; degrees of lens opened by speed; lean of the picture in a turn.
    pub back: f32, dist: f32, wide: f32, bank: f32, pull: f32,
    /// How fast the view turns, eased: the hand lags by it.
    pub turning: (f32, f32), angles: (f32, f32), pub sway: f32,
    /// Metres the view behind has yet to make up of a leap or a drop, so that the body is seen to leave the ground; and how high the feet were.
    lag: f32, was: Option<f32>,
}
/// 1 at the bare eye to `power` with the glass up: even in how many times larger.
pub fn magnified(up: f32, power: f32) -> f32 { power.max(1.0).powf(smoothstep(AT_EYE, 1.0, up)) }
/// Head and hand: how far up and to the side a stride carries them, -1..1.
pub fn bob(stride: f32) -> (f32, f32) { (stride.sin().abs() * 2.0 - 1.0, stride.cos()) }

impl Eye {
    pub fn knock(&mut self, k: f32) { if k.is_finite() { self.trauma = (self.trauma + k).clamp(0.0, 1.0); } }
    pub fn tick(&mut self, g: &Game, dt: f32) {
        let b = &g.body;
        self.clock += dt;
        self.trauma = (self.trauma - KNOCK.0 * dt).max(0.0);
        let third = g.third && b.mode != Mode::Asleep;
        self.back = (self.back + if third { dt } else { -dt } / BLEND).clamp(0.0, 1.0);
        self.sway += (if b.mode == Mode::Foot && b.floor.is_some() { (b.pace / 3.0).clamp(0.0, 1.0) } else { 0.0 } - self.sway) * ease(dt, 0.12);
        // Behind the body the view follows a jump late, and a step or a deck's heave softly.
        let air = b.mode == Mode::Foot && b.floor.is_none() && !b.climbing();
        if let Some(y) = self.was { let dy = b.pos.y - y; self.lag = if !dy.is_finite() || dy.abs() > 2.5 || b.mode != Mode::Foot { 0.0 } else { (self.lag - dy).clamp(-1.4, 1.0) }; }
        self.was = Some(b.pos.y); self.lag *= 1.0 - ease(dt, if air { 0.55 } else { 0.14 });
        let d = dt.max(1e-3);
        let to = ((wrap(b.yaw - self.angles.0) / d).clamp(-6.0, 6.0), ((b.pitch - self.angles.1) / d).clamp(-6.0, 6.0));
        self.angles = (b.yaw, b.pitch);
        let k = ease(dt, 0.07); self.turning.0 += (to.0 - self.turning.0) * k; self.turning.1 += (to.1 - self.turning.1) * k;
        // Under way the lens opens, the view drops back and leans into the turn.
        let (mut wide, mut bank, mut pull) = (0.0, 0.0, 1.0);
        if let Some(v) = g.helm().and_then(|n| g.fleet.boats.get(n as usize)) {
            let s = v.speed.abs();
            wide = 10.0 * (s / 77.0).min(1.0) + 9.0 * ((s - 40.0) / 340.0).clamp(0.0, 1.0);
            bank = -0.06 * if v.airborne { 2.0 } else { 1.0 } * (v.turn / 1.2).clamp(-1.0, 1.0) * (s / 25.0).min(1.0);
            pull = 1.0 + 0.45 * (s / 200.0).min(1.0);
        }
        self.wide += (wide - self.wide) * ease(dt, 0.4); self.bank += (bank - self.bank) * ease(dt, 0.4); self.pull = if self.pull < 1.0 { 1.0 } else { self.pull + (pull - self.pull) * ease(dt, 0.7) };
        // How far behind it can stand: in at once for a wall, out again slowly.
        let want = self.room(g);
        self.dist = if want < self.dist { want } else { self.dist + (want - self.dist) * ease(dt, 0.35) };
    }
    /// What the view behind looks at, and how far back it would like to be.
    fn mark(&self, g: &Game) -> (Vec3, f32) {
        match g.helm().and_then(|n| g.fleet.boats.get(n as usize)) {
            Some(v) => { let s = vessel::spec(v.id); (v.pos + Vec3::Y * (s.deck + 1.2 + s.length * 0.06) + ahead(v.yaw) * (v.speed * 0.25).clamp(-4.0, 4.0), (s.length * 1.35 + 3.0) * self.pull.max(1.0)) }
            None => (g.body.pos + Vec3::Y * (self.lag + if g.body.wet { 0.9 } else { 1.45 }) + vec3(-g.body.yaw.sin(), 0.0, g.body.yaw.cos()) * 0.35, 3.4),
        }
    }
    fn room(&self, g: &Game) -> f32 {
        if !g.third { return self.mark(g).1; }
        let (at, far) = self.mark(g);
        let dir = -look(g.body.yaw, g.body.pitch);
        // Her own decks do not push the view in.
        let hit = if g.helm().is_some() { g.land.raycast(at, dir, far) .map(|h| h.0) } else { g.solid().raycast(at, dir, far) };
        hit.map_or(far, |t| (t - 0.35).clamp(0.5, far))
    }
    pub fn camera(&self, g: &Game, o: &crate::Options) -> Camera {
        let b = &g.body;
        let (mut yaw, mut pitch, mut roll) = (b.yaw, b.pitch, 0.0);
        let mut eye = b.eye();
        let calm = 1.0 - smoothstep(AT_EYE, 1.0, g.scope);
        if b.mode == Mode::Asleep { eye.y = b.pos.y + 0.55; roll = 0.5; }
        else if let Some((v, n)) = g.helm().and_then(|n| Some((g.fleet.boats.get(n as usize)?, n))) {
            if let Some((e, _)) = g.fleet.helm_eye(n) { eye = e; }
            let (s, c) = wrap(yaw - v.yaw).sin_cos();
            // Flying, the cockpit leans and the eye with it; on the water a head keeps itself nearly level.
            let k = if v.airborne { 0.8 } else { LEAN } * (1.0 - 0.5 * (1.0 - calm));
            roll = (v.roll * c + v.pitch * s) * k;
            pitch += (v.pitch * c - v.roll * s) * k * 0.6;
        } else {
            // The body itself eases a stair and gives at the knees.
            eye.y -= b.dip.clamp(0.0, 0.5);
            let (up, side) = bob(b.stride);
            let k = self.sway * o.bob * calm;
            eye += (Vec3::Y * up * 0.018 + vec3(-yaw.sin(), 0.0, yaw.cos()) * side * 0.012) * k;
            roll += side * 0.0025 * k;
            // Afloat the head rides its own small heave.
            if b.wet && !matches!(b.mode, Mode::Foot) { eye.y += 0.03 * (self.clock * 2.4).sin() * o.bob * calm; }
        }
        let back = self.back * self.back * (3.0 - 2.0 * self.back) * calm;
        if back > 0.0 {
            let (at, _) = self.mark(g);
            let mut p = at - look(yaw, pitch) * self.dist.max(0.5);
            let w = g.water().height(p.x, p.z);
            let under = at.y < g.water().height(at.x, at.z);
            if !under { p.y = p.y.max(w + 0.4); } else if p.y > w - 0.3 && p.y < w + 0.3 { p.y = w - 0.3; }
            if !g.land.in_cave(at) { p.y = p.y.max(g.land.height(p.x, p.z) + 0.4); }
            eye = eye.lerp(p, back);
            roll = roll * (1.0 - back) + self.bank * back;
        }
        if self.trauma > 0.0 && o.shake > 0.0 {
            let s = self.trauma * self.trauma * o.shake;
            let w = |k: f32| 0.6 * (self.clock * 31.0 + k * 1.7).sin() + 0.4 * (self.clock * 53.3 + k * 4.1).sin();
            yaw += s * KNOCK.1.x * w(0.0); pitch += s * KNOCK.1.y * w(1.0); roll += s * KNOCK.1.z * w(2.0);
        }
        let mut fov = (o.fov + (self.wide * o.bob.min(1.0)).to_radians() * (0.5 + 0.5 * back)).clamp(0.3, 2.4);
        if g.scope > AT_EYE {
            fov = 2.0 * ((fov * 0.5).tan() / magnified(g.scope, g.scope_power)).atan();
            // A hand and the swell make what is seen through the glass wander.
            let (t, s, k) = (g.time.rem_euclid(3600.0) as f32, if b.wet || g.helm().is_some() { 0.6 } else if matches!(b.floor, Some(f) if f.on == fas_core::solid::On::Ground) { 0.0 } else { 0.25 } * g.water().calm.min(2.5), (1.0 - calm) * o.bob.min(1.0));
            yaw += k * (0.0011 * ((t * 0.83).sin() + 0.55 * (t * 2.17 + 1.3).sin() + 0.25 * (t * 4.1 + 0.4).sin()) + 0.0035 * s * (t * 0.41 + 2.2).sin());
            pitch += k * (0.0009 * ((t * 1.21 + 2.0).sin() + 0.5 * (t * 2.9 + 0.7).sin() + 0.2 * (t * 5.3).sin()) + 0.006 * s * (t * 0.57).sin());
        }
        Camera { eye, yaw: yaw.rem_euclid(TAU), pitch: pitch.clamp(-1.56, 1.56), roll, fov, near: 0.08 }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use fas_core::{ids::SeaId, input::{Difficulty, NewWorld}};
    fn game() -> Game { Game::new(NewWorld { seed: "test".into(), sea: SeaId::Isles, difficulty: Difficulty::Medium, name: "T".into(), look: 0, site: 0 }) }
    #[test]
    fn knees_give_on_landing() {
        let (mut g, e, o) = (game(), Eye::default(), crate::Options::default());
        let y = e.camera(&g, &o).eye.y; g.body.dip = 0.15;
        assert!((y - e.camera(&g, &o).eye.y - 0.15).abs() < 1e-4);
    }
    #[test]
    fn a_knock_dies_and_a_glass_narrows() {
        let (mut g, mut e, o) = (game(), Eye::default(), crate::Options::default());
        e.knock(5.0); e.tick(&g, 0.016); assert!(e.camera(&g, &o).roll.abs() > 0.0);
        for _ in 0..70 { e.tick(&g, 0.016); } assert_eq!(e.trauma, 0.0);
        g.scope = 1.0; g.scope_power = 8.0;
        let f = e.camera(&g, &o).fov; assert!((((o.fov / 2.0).tan() / (f / 2.0).tan()) - 8.0).abs() < 0.01);
    }
    #[test]
    fn behind_it_never_looks_from_under_the_ground() {
        let (mut g, mut e, o) = (game(), Eye::default(), crate::Options { shake: 0.0, ..Default::default() });
        g.third = true; g.body.pos = vec3(10.0, g.land.height(10.0, 0.0), 0.0);
        for n in 0..200 { g.body.yaw = n as f32 * 0.1; g.body.pitch = (n as f32 * 0.07).sin() * 1.3; e.tick(&g, 0.016); let c = e.camera(&g, &o).eye; if e.back >= 1.0 { assert!(c.y > g.land.height(c.x, c.z) + 0.3); } assert!(c.is_finite()); }
    }
}
