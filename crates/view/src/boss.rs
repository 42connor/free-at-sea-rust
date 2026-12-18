//! The bosses as `fas_core::boss` lays them out each step: their pieces, the rings that show where a blow will fall, their lights.
use crate::things::Put;
use fas_core::{boss::Look, game::Game, ids::Species};
use fas_draw::{Anim, GHOST, Instance, NO_SHADOW};
use fas_models::Name;
use glam::{Mat4, Vec3, vec3};

pub fn draw(g: &Game, put: &mut Put) {
    for p in &g.bosses.pieces {
        if !(p.pos.is_finite() && p.rot.is_finite() && p.scale.is_finite()) { continue; }
        let name = match p.look { Look::Boss(id, n) => Name::Boss(id, n), Look::Limb(id, n) => Name::Limb(id, n), Look::Brood => Name::Species(Species::Gaunt), Look::Ring(n) => Name::BossMark(n), Look::Sign(id) => Name::BossSign(id) };
        let mut i = Instance::new(Mat4::from_scale_rotation_translation(Vec3::splat(p.scale.max(0.001)), p.rot.normalize(), p.pos)); i.phase = p.phase;
        match p.look {
            // The ring burns brighter as the blow comes; the disc inside it grows to meet it.
            Look::Ring(0) => i = i.tinted(p.tint).glow(0.3 + 0.5 * p.phase).flag(NO_SHADOW),
            Look::Ring(_) => i = i.tinted(p.tint).alpha(0.16 + 0.3 * p.phase).glow(0.2 + 0.3 * p.phase).flag(NO_SHADOW),
            _ => {
                // Hurt: it flashes pale, and what is broken goes dark and red.
                let hurt = vec3(0.5, 0.3, 0.3); i = i.tinted(Vec3::ONE.lerp(hurt, p.wound.clamp(0.0, 1.0) * 0.8) * p.tint);
                if p.flash > 0.02 { i = i.glow(0.45 * p.flash.min(1.0)); }
                if p.ghost { i = i.alpha(0.85).flag(GHOST | NO_SHADOW); }
                match p.anim { 1 => i = i.anim(Anim::Swim, 0.3, p.phase), 2 => i = i.anim(Anim::Fluke, 0.4, p.phase), _ => {} }
            }
        }
        put.all(put.lib.get(name), i);
    }
}
/// Eyes, lanterns and lures: (where, how far it reaches, colour).
pub fn lights(g: &Game) -> impl Iterator<Item = (Vec3, f32, Vec3)> + '_ { g.bosses.lights.iter().copied().filter(|l| l.0.is_finite() && l.2.is_finite()) }
