//! (ANIMALS) Everything alive, as it is seen: one model for what swims and flies, bent by its stroke; a body and its legs
//! for what walks, the legs swung by its stride; and how each lies down, rears, hides, shows a hurt, or glows.
use crate::things::Put;
use fas_core::{game::Game, ids::Species, life::{FLY, GRAZE, HID, LIE, REAR}, math::TAU};
use fas_draw::{Instance, turn};
use fas_models::{Name, life};
use glam::{Mat4, Quat, Vec3, vec3};

pub fn all(g: &Game, put: &mut Put) {
    for a in &g.life.animals {
        let (kind, amp) = life::motion(a.species);
        // Struck, it flushes red for a moment.
        let hurt = a.hurt.clamp(0.0, 1.0); let tint = vec3(1.0, 1.0 - 0.65 * hurt, 1.0 - 0.65 * hurt);
        let dress = |i: Instance| { let i = i.tinted(tint); match a.species {
            // A jelly is glass: the water shows through it.
            Species::MoonJelly | Species::Stinger | Species::LionsMane => i.alpha(0.5),
            Species::CombJelly => i.alpha(0.6).glow(0.4),
            // What carries its own light in the deep.
            Species::Lanternfish | Species::Anglerfish | Species::GiantSquid => i.glow(0.35),
            _ => i } };
        let limbs = life::limbs(a.species);
        let walks = limbs.is_some() || matches!(a.species, Species::Snake | Species::Walrus | Species::BeachCrab);
        if !walks {
            let q = turn(a.yaw) * Quat::from_rotation_z(a.pitch) * Quat::from_rotation_x(a.roll);
            // A bird on a branch has its wings shut.
            let size = if matches!(a.species, Species::Parrot | Species::Bat) && a.pose != FLY { vec3(1.0, 1.0, 0.22) * a.scale } else { Vec3::splat(a.scale) };
            let i = Instance::new(Mat4::from_scale_rotation_translation(size, q, a.pos)).anim(kind, amp * a.stroke.clamp(0.0, 1.0), a.phase.rem_euclid(TAU));
            put.near(put.lib.get(Name::Species(a.species)), dress(i), a.scale);
            continue;
        }
        let stride = a.stroke.clamp(0.0, 1.0);
        // Its other shape: the heron on the wing, the snake reared or asleep in its coils.
        if (a.species == Species::Heron && a.pose == FLY) || (a.species == Species::Snake && matches!(a.pose, REAR | LIE)) {
            let q = turn(a.yaw) * Quat::from_rotation_z(a.pitch) * Quat::from_rotation_x(a.roll);
            let i = Instance::new(Mat4::from_scale_rotation_translation(Vec3::splat(a.scale), q, a.pos));
            let i = if a.species == Species::Heron { i.anim(fas_draw::Anim::Flap, 0.55 * stride, a.phase.rem_euclid(TAU)) } else { i };
            put.near(put.lib.get(Name::Beast(a.species, 1)), dress(i), a.scale);
            continue;
        }
        // The body: nose down to graze, up on its hind legs to threaten, low on its belly asleep, sunk in the sand hidden.
        let (hip, back) = limbs.map_or((0.0, 0.0), |l| (l.at[0][1], l.at[l.n - 1][0]));
        let lying = a.pose == LIE && limbs.is_some();
        let low = if lying { hip * limbs.map_or(0.0, |l| l.low) } else if a.pose == HID { 0.07 * a.scale.max(0.2) } else { 0.0 };
        let bob = if limbs.is_some_and(|l| l.n == 4) { hip * 0.035 * stride * (a.phase * 2.0).sin() } else { 0.0 };
        let tip = match a.pose { GRAZE => -0.1, REAR if a.species == Species::PolarBear => 0.95, REAR if a.species == Species::Walrus => 0.3, REAR => 0.22, _ => 0.0 };
        let q = turn(a.yaw) * Quat::from_rotation_z(a.pitch) * Quat::from_rotation_x(a.roll);
        // It tips about its hind feet, or reared right up about its hips, so that its hind legs stay where they stand.
        let pivot = vec3(if tip < 0.0 { limbs.map_or(0.0, |l| (l.at[0][0] + back) * 0.5) } else { back }, if tip > 0.5 { hip } else { 0.0 }, 0.0);
        let body = Mat4::from_scale_rotation_translation(Vec3::splat(a.scale), q, a.pos) * Mat4::from_translation(pivot + Vec3::Y * (bob - low)) * Mat4::from_rotation_z(tip) * Mat4::from_translation(-pivot);
        let i = Instance::new(body).anim(kind, amp * stride, a.phase.rem_euclid(TAU));
        put.near(put.lib.get(Name::Species(a.species)), dress(i), a.scale);
        let Some(l) = limbs else { continue };
        if lying { continue; }
        let leg = put.lib.get(Name::Beast(a.species, 0));
        for (k, at) in l.at[..l.n].iter().enumerate() {
            // A trot: each leg with the one cornerwise from it. On two legs, turn and turn about.
            let beat = if l.n == 2 { k as f32 * TAU * 0.5 } else if k == 0 || k == 3 { 0.0 } else { TAU * 0.5 };
            let swing = l.swing * stride * (a.phase + beat).sin();
            let side = if at[2] < 0.0 { -1.0 } else { 1.0 };
            // Reared, the fore legs hang forward; the hind ones stay under it.
            let (hang, held) = if tip > 0.5 && k < 2 { (0.9, body) } else if tip > 0.5 { (0.0, Mat4::from_scale_rotation_translation(Vec3::splat(a.scale), q, a.pos)) } else { (0.0, body) };
            let m = held * Mat4::from_translation(Vec3::from(*at)) * Mat4::from_rotation_x(-side * l.splay) * Mat4::from_rotation_z(swing + hang - if tip > 0.5 { 0.0 } else { tip });
            put.near(leg, Instance::new(m).tinted(tint), a.scale);
        }
    }
}
