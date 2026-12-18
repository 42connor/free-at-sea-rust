//! (ENCHANT) Buried chests and spells as they are seen: the small sign over a chest still in the ground, the chest once it
//! is dug down to, its lid coming up and the book out of it, the ring of runes a spell is cast in, the shimmer on what
//! is enchanted, and the light of all of it.
use crate::{View, things::Put};
use fas_core::{enchant::{Place, Stage, Thing}, game::Game, vessel};
use fas_draw::{Instance, Light, NO_SHADOW};
use fas_models::{Name, magic as m};
use glam::{Mat4, Vec3, vec3, vec4};

/// How far off the shimmer on a thing is still made, metres.
const SEEN: f32 = 90.0;
const GOLD: Vec3 = vec3(1.0, 0.82, 0.35);
const RUNE: Vec3 = vec3(0.55, 0.8, 1.0);

fn ease(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// Where the foot of a chest's box is: its lid lies at `lid()`.
fn foot(c: &fas_core::enchant::Chest) -> Mat4 { Mat4::from_translation(c.lid() - Vec3::Y * (m::RIM + 0.1)) * Mat4::from_rotation_y(c.yaw) }

pub(crate) fn draw(g: &Game, put: &mut Put) {
    let t = g.time.rem_euclid(3600.0) as f32;
    let name = |n: u8| Name::Magic(n);
    for (c, stage) in g.charms.chests() {
        let at = foot(&c);
        // How far back the lid is, and how far out the book.
        let (lid, book, heap) = match stage {
            Stage::Buried => {
                // Only a small sign on top: sand that was turned over, or a ring of stones somebody set.
                let sign = if matches!(c.place, Place::Beach | Place::Seabed) { m::MOUND } else { m::STONES };
                put.near(put.lib.get(name(sign)), Instance::new(Mat4::from_translation(c.top - Vec3::Y * 0.015) * Mat4::from_rotation_y(c.yaw)), 1.0);
                continue;
            }
            Stage::Bare => (0.0, None, false),
            Stage::Opening(k) => (ease(k / 0.6), (k > 0.35).then(|| ease((k - 0.35) / 0.65)), true),
            Stage::Open => (1.0, None, false),
        };
        put.near(put.lib.get(name(m::CHEST)), Instance::new(at), 1.0);
        put.near(put.lib.get(name(m::LID)), Instance::new(at * Mat4::from_translation(m::HINGE) * Mat4::from_rotation_x(-m::THROWN * lid)), 1.0);
        if heap { put.near(put.lib.get(name(m::HEAP)), Instance::new(at).glow(0.35 * lid).flag(NO_SHADOW), 1.0); }
        if let Some(k) = book { put.near(put.lib.get(name(m::BOOK)), Instance::new(at * Mat4::from_translation(vec3(0.0, 0.25 + 0.75 * k, 0.0)) * Mat4::from_rotation_y(t * 1.7) * Mat4::from_rotation_z(0.5 * k)).glow(0.25 * k).flag(NO_SHADOW), 1.0); }
    }
    // The ring a spell is cast in: it widens and brightens as the light gathers, and turns.
    if let Some((at, r, k)) = g.charms.casting() {
        let ring = put.lib.get(name(m::RING)); let k = ease(k);
        let lift = if r > 1.2 { 0.4 } else if g.body.wet { 0.25 } else { 0.07 };
        put.all(ring, Instance::new(Mat4::from_translation(at + Vec3::Y * lift) * Mat4::from_rotation_y(t * 1.3) * Mat4::from_scale(Vec3::splat(r * (0.55 + 0.45 * k)))).glow(0.25 + 0.55 * k).alpha(0.35 + 0.65 * k).flag(NO_SHADOW));
        put.all(ring, Instance::new(Mat4::from_translation(at + Vec3::Y * (lift + 0.5 + 0.9 * k)) * Mat4::from_rotation_y(-t * 2.1) * Mat4::from_scale(Vec3::splat(r * 0.45 * (1.2 - 0.5 * k)))).glow(0.5 * k).alpha(k).flag(NO_SHADOW));
    }
}

/// The light of a lid coming up, of a spell gathering, and of the wards.
pub(crate) fn lights(g: &Game, t: f32, out: &mut Vec<Light>) {
    for (c, stage) in g.charms.chests() { if let Stage::Opening(k) = stage { out.push(Light { pos: c.lid() + Vec3::Y * 0.4, reach: 2.5 + 3.0 * k, color: GOLD * (0.25 + 0.9 * ease(k / 0.6)) }); } }
    if let Some((at, r, k)) = g.charms.casting() { out.push(Light { pos: at + Vec3::Y * 0.8, reach: 3.0 + r * 2.0 + 3.0 * k, color: RUNE * (0.4 + 2.2 * k) * (0.92 + 0.08 * (t * 17.0).sin()) }); }
    let night = g.clock.night();
    for w in &g.charms.wards { out.push(Light { pos: w.0 + Vec3::Y * 0.6, reach: 7.0, color: RUNE * (0.25 + 0.9 * night) * (0.9 + 0.1 * (t * 1.9).sin()) }); }
}

impl View {
    /// Motes of light: about everything with a spell on it, drawn in to a spell being cast, and now and then, at night,
    /// a glint over a chest still in the ground.
    pub(crate) fn magic(&mut self, g: &Game, dt: f32) {
        let eye = self.camera(g).eye;
        let near = |p: Vec3| p.is_finite() && p.distance_squared(eye) < SEEN * SEEN;
        let n = g.charms.on.len().max(1) as f32; let share = (5.0 / n).min(1.0);
        for (thing, charm) in &g.charms.on {
            if !charm.any() { continue; }
            // Where it is, how big, and how fast its motes come.
            let (at, size, rate) = match thing {
                // In the first person the hand is at the eye; a mote there now and then is enough.
                Thing::Tool(t) => { if *t != g.body.tool || g.at >= 0 || g.helm().is_some() { continue; } let side = vec3(-g.body.yaw.sin(), 0.0, g.body.yaw.cos()); (g.body.pos + Vec3::Y * 1.05 + g.body.look() * 0.45 + side * 0.28, vec3(0.12, 0.16, 0.12), 2.5) }
                Thing::Body => (g.body.pos + Vec3::Y * 0.5, vec3(0.3, 0.5, 0.3), if g.third { 3.0 } else { 1.2 }),
                Thing::Vessel(v) => { let Some(b) = g.fleet.boats.iter().find(|b| b.id == *v) else { continue }; let s = vessel::spec(*v); (b.pos + Vec3::Y * 0.5, vec3(s.length * 0.45, 0.5, s.length * 0.45).min(vec3(9.0, 1.0, 9.0)), 8.0 + s.length * 1.2) }
                Thing::Part(..) => { let Some(p) = g.where_is(thing) else { continue }; (p + Vec3::Y * 0.7, vec3(0.6, 0.7, 0.6), 3.0) }
            };
            if !near(at) { continue; }
            let color = if charm.ward() { RUNE } else { GOLD.lerp(RUNE, 0.45) };
            for _ in 0..self.spray.n(rate * share, dt) {
                let j = self.spray.jit(1.0);
                self.spray.mote(at + j * size, vec3(j.z * 0.08, 0.16 + 0.1 * j.x.abs(), -j.y * 0.08), if matches!(thing, Thing::Vessel(_)) { 0.04 } else { 0.024 }, color.extend(0.9), 1.8);
            }
        }
        // A ward's edge, faintly, so that where it reaches can be seen.
        for (k, w) in g.charms.wards.iter().enumerate() {
            if !near(w.0) && w.0.distance(eye) > w.1 + SEEN { continue; }
            for _ in 0..self.spray.n(6.0, dt) { let j = self.spray.jit(std::f32::consts::PI); let a = j.x + k as f32; let p = w.0 + vec3(a.cos() * w.1, 0.0, a.sin() * w.1); if near(p) { self.spray.mote(p.with_y(p.y.max(0.2) + j.y.abs() * 0.5), vec3(0.0, 0.25, 0.0), 0.03, RUNE.extend(0.7), 2.2); } }
        }
        if let Some((at, r, k)) = g.charms.casting() {
            for _ in 0..self.spray.n(18.0 + 30.0 * k, dt) {
                let j = self.spray.jit(std::f32::consts::PI); let from = at + vec3(j.x.cos() * r * 1.4, 0.2 + j.y.abs() * 0.5, j.x.sin() * r * 1.4);
                self.spray.mote(from, (at + Vec3::Y * 1.0 - from) * 1.6, 0.026, RUNE.extend(0.9), 0.6);
            }
        }
        for (c, stage) in g.charms.chests() {
            match stage {
                // A glint at night, and only now and then: something to catch the eye from a little way off.
                Stage::Buried => { let dark = g.clock.night(); if dark > 0.3 && near(c.top) { for _ in 0..self.spray.n(0.35 * dark, dt) { let j = self.spray.jit(0.25); self.spray.mote(c.top + vec3(j.x, 0.1, j.z), vec3(0.0, 0.3, 0.0), 0.03, vec4(1.0, 0.9, 0.55, 1.0), 1.2); } } }
                Stage::Opening(k) if k > 0.3 => for _ in 0..self.spray.n(40.0, dt) { let j = self.spray.jit(0.3); self.spray.mote(c.lid() + vec3(j.x, 0.1, j.z), vec3(j.x * 0.8, 1.4 + j.y.abs(), j.z * 0.8), 0.028, GOLD.extend(1.0), 1.1); },
                _ => {}
            }
        }
    }
}
