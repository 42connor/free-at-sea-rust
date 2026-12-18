//! Shots in the world and what is alight, as they are seen: arrows and bolts where they fly and lie, flames on what burns,
//! their sparks and smoke, and the light they give.
use crate::{View, things::Put};
use fas_core::{fight::Kind, game::Game};
use fas_draw::{Instance, Light, NO_SHADOW};
use fas_models::Name;
use glam::{Mat4, Quat, Vec3, vec3, vec4};

/// How far off a fire still throws sparks and smoke, metres.
const SEEN: f32 = 160.0;

pub(crate) fn draw(g: &Game, put: &mut Put) {
    let t = g.time.rem_euclid(3600.0) as f32;
    let fire = put.lib.get(Name::Fire);
    for s in &g.fight.shots {
        let q = Quat::from_rotation_arc(Vec3::X, s.dir.normalize_or(Vec3::X));
        put.near(put.lib.get(Name::Shot(match s.kind { Kind::Arrow => 0, Kind::Bolt => 1 })), Instance::new(Mat4::from_rotation_translation(q, s.pos)), 1.0);
        if s.lit { put.all(fire, Instance::new(Mat4::from_translation(s.pos + q * Vec3::X * 0.3) * Mat4::from_scale(Vec3::splat(0.5)) * crate::hand::flame(t)).flag(NO_SHADOW)); }
    }
    for (n, f) in g.blaze.flames.iter().enumerate() {
        let a = n as f32 * 2.4;
        // One tongue for what is small; three, leaning apart, for a hut or a tree.
        let many = if f.size > 1.3 { 3 } else if f.size > 0.8 { 2 } else { 1 };
        for k in 0..many {
            let b = a + k as f32 * 2.1;
            let off = if many == 1 { Vec3::ZERO } else { vec3(b.cos(), 0.0, b.sin()) * f.size * 0.3 + Vec3::Y * (k as f32 * 0.35 * f.size) };
            let w = f.size.min(2.6) * (0.5 + 0.8 * f.heat) * (1.0 - 0.18 * k as f32) * 2.2;
            let m = Mat4::from_translation(f.pos + off) * Mat4::from_scale(vec3(w, w * 1.5, w)) * crate::hand::flame(t * (1.0 + 0.13 * k as f32) + b);
            put.near(fire, Instance::new(m).flag(NO_SHADOW), w * 3.0);
        }
    }
}
/// The light of what burns.
pub(crate) fn lights(g: &Game, t: f32, out: &mut Vec<Light>) {
    // Many fires together are one great light, not forty suns: each gives less as there are more.
    let share = (6.0 / g.blaze.flames.len().max(6) as f32).sqrt();
    for (n, f) in g.blaze.flames.iter().enumerate() {
        let a = n as f32 * 1.7;
        let flick = 0.84 + 0.1 * (t * 11.0 + a).sin() + 0.06 * (t * 23.7 + a * 2.0).sin();
        out.push(Light { pos: f.pos + Vec3::Y * (0.6 + 0.4 * f.size), reach: (7.0 + 8.0 * f.heat) * f.size.clamp(0.7, 1.6), color: vec3(1.0, 0.45, 0.14) * 2.4 * share * (0.3 + 0.7 * f.heat) * flick });
    }
    for s in g.fight.shots.iter().filter(|s| s.lit) { out.push(Light { pos: s.pos, reach: 5.0, color: vec3(1.0, 0.5, 0.17) * 2.0 }); }
}
impl View {
    /// Sparks and smoke off everything alight: no more of them for forty fires than for ten.
    pub(crate) fn arms(&mut self, g: &Game, dt: f32) {
        let n = g.blaze.flames.len();
        if n == 0 { return; }
        let eye = self.camera(g).eye;
        let wind = g.weather.wind();
        let share = (9.0 / n as f32).min(1.0);
        for f in &g.blaze.flames {
            if f.pos.distance_squared(eye) > SEEN * SEEN { continue; }
            let k = f.heat * f.size.min(2.0) * share;
            for _ in 0..self.spray.n(7.0 * k, dt) {
                let v = self.spray.jit(0.4);
                self.spray.spark(f.pos + v * f.size * 0.6 + Vec3::Y * 0.3, vec3(v.x + wind.x * 0.06, 1.7 + v.y, v.z + wind.y * 0.06), 0.026, 1.4);
            }
            for _ in 0..self.spray.n(3.5 * k, dt) {
                let v = self.spray.jit(0.2);
                self.spray.smoke(f.pos + Vec3::Y * (0.8 + f.size * 0.7) + v, vec3(v.x, 1.3, v.z), 0.75 * f.size.min(1.6), vec4(0.2, 0.19, 0.18, 0.42), 5.0);
            }
        }
    }
}
