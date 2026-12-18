//! The player seen from outside: what the body is doing told to the figure, and what is in its hands put there.
use crate::things::Put;
use fas_core::{body::{EYE, Mode}, game::Game, ids::Tool, math::{PI, wrap}, vessel::spec, village::Look};
use fas_draw::{Instance, ModelId, NO_SHADOW, turn};
use fas_models::{Name, people::{self, Doing, Grip, What}};
use glam::{Mat4, Quat, Vec3};

/// What the arms do with each thing.
pub fn grip(t: Tool) -> Grip {
    match t {
        Tool::Hand => Grip::Empty,
        Tool::Spear => Grip::Thrust,
        Tool::Net => Grip::Sweep,
        Tool::Telescope => Grip::Glass,
        Tool::Torch => Grip::Torch,
        Tool::Lamp => Grip::Lamp,
        Tool::Shovel => Grip::Dig,
        Tool::Pick => Grip::Hew,
        Tool::Drill | Tool::Dredge => Grip::Bore,
        Tool::Horn => Grip::Horn,
        // By name, so that a tool newer than this still finds a pair of hands.
        _ => match t.id() { "bow" => Grip::Bow, "crossbow" => Grip::Crossbow, "axe" => Grip::Hew, _ => Grip::Strike },
    }
}
/// All of the body's doing, as the figure wants it told.
pub fn doing(g: &Game, t: f32) -> Doing {
    let b = &g.body; let k = &b.gait;
    let what = match b.mode { Mode::Foot => What::Foot, Mode::Swim => What::Swim, Mode::Tow => What::Tow, Mode::Helm(_) => What::Helm, Mode::Asleep => What::Lie };
    let grip = if g.at >= 0 { Grip::Empty } else { grip(b.tool) };
    Doing {
        what, t, stride: b.stride, along: k.along, across: k.across, rise: if k.aloft { k.rise } else { -6.0 }, air: k.air, spring: k.spring, land: k.land, crouch: k.crouch,
        climb: k.climb, slope: PI * 0.5 - k.lean, haul: k.haul, under: k.deep, pitch: b.pitch, grip, swing: b.swing, draw: fas_core::fight::aim(g).unwrap_or(0.0), raised: g.scope, hurt: b.hurt, steer: 0.0,
    }
}
/// How a thing lies in the hands: which hand it is drawn at, and turned how, in the body's own frame (+x ahead, +y up).
fn lies(d: &Doing, right: Vec3, left: Vec3) -> (bool, Quat) {
    let s = d.swing.clamp(0.0, 1.0); let beat = (s * PI).sin();
    let along = Quat::from_rotation_arc(Vec3::X, (left - right).normalize_or(Vec3::X));
    match d.grip {
        Grip::Thrust | Grip::Dig | Grip::Bore | Grip::Crossbow => (true, along),
        Grip::Hew => (true, Quat::from_rotation_z(-0.35 + 2.3 * s)),
        Grip::Sweep | Grip::Lamp => (true, Quat::IDENTITY),
        Grip::Torch => (true, Quat::from_rotation_z(1.25 - 0.9 * beat)),
        Grip::Glass => (true, Quat::from_rotation_z(0.5 * (1.0 - d.raised.clamp(0.0, 1.0)) + d.pitch * d.raised.clamp(0.0, 1.0))),
        Grip::Horn => (true, Quat::from_rotation_z(0.6)),
        Grip::Bow => (false, Quat::from_rotation_z(d.pitch * 0.8)),
        _ => (true, Quat::from_rotation_z(0.45 + 0.8 * s - 0.9 * beat)),
    }
}
/// The player, seen from outside. `body`: the pieces of a figure, as `people` numbers them.
pub fn me(g: &Game, body: &[ModelId], look: &Look, t: f32, put: &mut Put) {
    let b = &g.body;
    let mut d = doing(g, t);
    // On a face they turn to it, whichever way the eyes are.
    let on = d.climb * d.climb * (3.0 - 2.0 * d.climb);
    let mut at = Mat4::from_rotation_translation(turn(b.yaw + wrap(b.gait.face - b.yaw) * on), b.pos);
    if let Some((v, n)) = g.helm().and_then(|n| Some((g.fleet.boats.get(n as usize)?, n))) && let Some((e, q)) = g.fleet.helm_eye(n) {
        // With the hull however she lies; in a low seat they sit in it. The hands go over with the helm.
        let sat = !v.capsized && spec(v.id).seat.y < spec(v.id).deck - 0.25;
        d.what = if sat { What::Sit } else { What::Helm }; d.steer = v.rudder;
        at = Mat4::from_rotation_translation(q, e - q * Vec3::Y * if sat { 1.2 } else { EYE });
    }
    let f = people::figure(look, &d);
    for (n, m, tint) in &f.parts { if let Some(&id) = body.get(*n as usize) { put.all(id, Instance::new(at * *m).tinted(*tint)); } }
    // What is held: not on all fours, nor hauling up, nor in the water.
    if d.grip == Grip::Empty || b.mode != Mode::Foot || d.climb > 0.4 || (d.haul > 0.0 && d.haul < 1.0) { return; }
    let (right, q) = lies(&d, f.right.w_axis.truncate(), f.left.w_axis.truncate());
    let hand = if right { f.right } else { f.left };
    let m = at * hand * Mat4::from_quat(q);
    put.all(put.lib.get(Name::Tool(b.tool)), Instance::new(m));
    if b.lit && b.tool == Tool::Torch {
        let top = m.transform_point3(Vec3::X * 0.33);
        put.all(put.lib.get(Name::Fire), Instance::new(Mat4::from_translation(top) * crate::hand::flame(t)).flag(NO_SHADOW));
    }
}
