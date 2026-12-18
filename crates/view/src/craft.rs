//! (VEHICLES) Vessels and what moves on them: the hull, and each piece about its own pivot as the helm, the throttle and
//! the ground have it. Dust from wheels, the balloon's flame, and the lamps of what drives by night.
use crate::spray::Spray;
use crate::things::Put;
use fas_core::{game::Game, ids::VesselId, vessel::{self, Vessel, car, spec}};
use fas_draw::{Instance, LIT, Light};
use fas_models::{Moves, Name, craft};
use glam::{Mat4, Quat, Vec3, vec3, vec4};

pub fn vessel(b: &Vessel, lit: bool, put: &mut Put) {
    let hull = Mat4::from_rotation_translation(b.rotation(), b.pos);
    let mark = |i: Instance| if lit { i.flag(LIT) } else { i };
    put.all(put.lib.get(Name::Vessel(b.id)), mark(Instance::new(hull)));
    let about = |axis: Vec3, by: f32| Quat::from_axis_angle(axis.try_normalize().unwrap_or(Vec3::Y), if by.is_finite() { by } else { 0.0 });
    for p in craft::pieces(b.id) {
        let (mut at, mut size) = (p.pivot, Vec3::ONE);
        let q = match p.moves {
            Moves::Prop => Quat::from_rotation_x(b.prop),
            Moves::Rotor => Quat::from_rotation_y(b.prop),
            Moves::Rudder => Quat::from_rotation_y(b.rudder * 0.55),
            Moves::Boom => Quat::from_rotation_y(b.boom),
            Moves::Elevator => Quat::from_rotation_z((b.pitch * 1.4).clamp(-0.4, 0.4)),
            Moves::Wheel(axis, by) => about(axis, b.rudder * by),
            Moves::Throttle(axis, by) => about(axis, b.throttle * by),
            Moves::Stick(axis, by) => about(axis, b.stick * by),
            Moves::Road(n) => {
                let (c, n) = (car(b.id), n.min(3) as usize);
                at.y += b.susp[n].clamp(-c.travel, c.travel);
                Quat::from_rotation_y(if n < 2 { -b.rudder * c.lock } else { 0.0 }) * Quat::from_rotation_z(-b.prop)
            }
            Moves::Flame => {
                if b.throttle < 0.04 { continue; }
                let f = 0.9 + 0.1 * (b.prop * 3.0).sin() + 0.06 * (b.prop * 7.0).sin();
                size = vec3(0.7 + 0.5 * b.throttle, (0.25 + 1.2 * b.throttle) * f, 0.7 + 0.5 * b.throttle); Quat::from_rotation_y(b.prop)
            }
        };
        put.all(put.lib.get(Name::VesselPiece(b.id, p.n)), mark(Instance::new(hull * Mat4::from_scale_rotation_translation(size, q, at))));
    }
}

/// What the ground gives up to a wheel: its colour, and how long it hangs.
fn dirt(kind: u8) -> (glam::Vec4, f32) {
    match kind { 1 => (vec4(0.80, 0.72, 0.52, 0.34), 2.2), 3 => (vec4(0.95, 0.96, 0.98, 0.4), 1.6), 4 => (vec4(0.56, 0.54, 0.5, 0.22), 1.4), _ => (vec4(0.46, 0.38, 0.27, 0.3), 1.8) }
}
/// Dust behind wheels, spray where they wade, and sparks over a burner.
pub fn spray(g: &Game, s: &mut Spray, dt: f32) {
    let eye = g.body.pos;
    for b in &g.fleet.boats {
        if b.pos.distance_squared(eye) > 400.0 * 400.0 { continue; }
        if b.id == VesselId::Balloon {
            if b.throttle > 0.3 { for _ in 0..s.n(14.0 * b.throttle, dt) { let j = s.jit(0.12); s.spark(b.pos + b.rotation() * (craft_flame() + vec3(j.x, 0.5, j.z)), b.vel + vec3(j.x, 3.5, j.z), 0.012, 0.5); } }
            continue;
        }
        if !spec(b.id).rolls { continue; }
        let (k, kind) = vessel::dust(b); let c = car(b.id); let rot = b.rotation();
        let back = if b.speed >= 0.0 { -1.0 } else { 1.0 }; let way = rot * Vec3::X * b.speed;
        if k > 0.02 {
            let (color, life) = dirt(kind);
            for n in 0..s.n(46.0 * k, dt) {
                let side = if n % 2 == 0 { 0.5 } else { -0.5 }; let j = s.jit(0.3);
                s.smoke(b.pos + rot * vec3(back * c.base * 0.5 + back * c.r, 0.12, side * c.track) + j * 0.5, way * 0.25 + vec3(j.x, 0.5 + j.y.abs(), j.z), 0.35 + 0.7 * k, color, life);
            }
        }
        // Wading: water thrown from each wheel that is in it.
        let deep = g.water().height(b.pos.x, b.pos.z) - b.pos.y;
        if deep > 0.05 && deep < c.wade * 1.4 && b.speed.abs() > 1.0 {
            for n in 0..s.n(30.0 * (b.speed.abs() / 6.0).min(1.5), dt) {
                let (fore, side) = (if n % 4 < 2 { 0.5 } else { -0.5 }, if n % 2 == 0 { 0.5 } else { -0.5 }); let j = s.jit(0.8);
                s.drop(b.pos + rot * vec3(fore * c.base, deep.min(c.r), side * c.track), way * 0.5 + rot * vec3(0.0, 2.0 + j.y.abs() * 1.5, side * 3.0) + j, 0.05, 0.9);
            }
        }
    }
}
fn craft_flame() -> Vec3 { craft::pieces(VesselId::Balloon).iter().find(|p| matches!(p.moves, Moves::Flame)).map_or(vec3(0.0, 2.8, 0.0), |p| p.pivot) }

/// Headlamps, and a burner's glow: asked of the game afresh each frame, so that they go where she goes.
pub fn lights(g: &Game, to: &mut Vec<Light>) {
    let burning = g.fleet.boats.iter().any(|b| b.id == VesselId::Balloon && b.throttle > 0.1);
    let night = g.clock.night(); if night < 0.2 && !burning { return; }
    for (pos, reach) in g.fleet.lamps(night) {
        // A burner is seen by day as well, and is orange; a headlamp is white, and of the night.
        let flame = reach < 20.0;
        to.push(Light { pos, reach, color: if flame { vec3(1.0, 0.55, 0.2) * 3.0 } else { vec3(1.0, 0.95, 0.84) * 2.8 * night } });
    }
}
