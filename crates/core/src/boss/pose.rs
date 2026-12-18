//! How each is laid out: the pieces to draw, the balls a blow can find, and the lights of eyes and lanterns.
//!
//! The pieces of a boss's own, as `fas_models::boss` makes them (all face +x, +y up, metres):
//! - kraken 0 the head: its middle at the waterline, the eye's socket on +x. 1 the open eye: its middle, looking along +x.
//! - oldscar 0 the body: its middle, nose +x (it is swum by the shader). 1 the under jaw: its hinge, running out to +x.
//! - roc 0 body, head and tail: its middle. 1 the inner wing: at the shoulder, running out along +z. 2 the outer wing: at the wrist, along +z.
//!   (The left wing is the right turned over about x, so wings are made alike above and below.)
//! - wyrm 0 head: where the neck joins, snout +x. 1 under jaw: its hinge. 2 a coil: its middle, long axis x, 2.6 m joint to joint. 3 tail: where it joins, running back to -x.
//! - the three that stand (captain, colossus, mother), built to `rig`: 0 trunk: the hips' middle, up to the shoulders at y = torso.
//!   1 head: its middle, face +x. 2 upper arm: the shoulder, hanging to -y. 3 forearm and hand: the elbow, hanging to -y.
//!   4 thigh: the hip, hanging to -y. 5 shin and foot: the knee, hanging to -y, toes +x. Limbs are alike both sides.
//!   6: the captain's sabre (the grip, blade along -y, as the forearm hangs); the colossus's wounds (as the trunk, a glow over it);
//!   the mother's under jaw (at the head's middle). 7: the colossus's open eye (as the head, a glow in its socket).
use super::{Boss, BossId, Ctx, Look, Piece, Target, aim, fight::{ARMS, Act}, turn};
use crate::{ids::MythId, math::*, swell::Water};
use glam::{Quat, Vec3, vec3};

/// Every piece of a boss's own that is drawn.
pub const PIECES: [(BossId, u8); 32] = [
    (BossId::Kraken, 0), (BossId::Kraken, 1), (BossId::OldScar, 0), (BossId::OldScar, 1), (BossId::Roc, 0), (BossId::Roc, 1), (BossId::Roc, 2),
    (BossId::Wyrm, 0), (BossId::Wyrm, 1), (BossId::Wyrm, 2), (BossId::Wyrm, 3),
    (BossId::Captain, 0), (BossId::Captain, 1), (BossId::Captain, 2), (BossId::Captain, 3), (BossId::Captain, 4), (BossId::Captain, 5), (BossId::Captain, 6),
    (BossId::Colossus, 0), (BossId::Colossus, 1), (BossId::Colossus, 2), (BossId::Colossus, 3), (BossId::Colossus, 4), (BossId::Colossus, 5), (BossId::Colossus, 6), (BossId::Colossus, 7),
    (BossId::Mother, 0), (BossId::Mother, 1), (BossId::Mother, 2), (BossId::Mother, 3), (BossId::Mother, 4), (BossId::Mother, 5),
];
/// The lengths of one that stands, metres.
#[derive(Clone, Copy, Debug)]
pub struct Rig { pub torso: f32, /// From the shoulders to the head's middle, and the head's radius.
    pub neck: f32, pub head: f32, /// Half across the shoulders, and the hips.
    pub sh: f32, pub hipw: f32, pub upper: f32, pub fore: f32, pub thigh: f32, pub shin: f32, /// How thick a limb is.
    pub thick: f32 }
pub fn rig(id: BossId) -> Option<Rig> {
    Some(match id {
        BossId::Colossus => Rig { torso: 4.4, neck: 0.9, head: 0.95, sh: 2.7, hipw: 1.3, upper: 3.0, fore: 3.3, thigh: 2.9, shin: 2.9, thick: 0.85 },
        BossId::Mother => Rig { torso: 1.5, neck: 0.45, head: 0.38, sh: 0.55, hipw: 0.3, upper: 1.35, fore: 1.55, thigh: 1.15, shin: 1.15, thick: 0.16 },
        BossId::Captain => Rig { torso: 0.78, neck: 0.3, head: 0.2, sh: 0.36, hipw: 0.16, upper: 0.44, fore: 0.44, thigh: 0.6, shin: 0.6, thick: 0.1 },
        _ => return None,
    })
}
/// The angles of one that stands: 0 is its right side (+z), 1 its left.
struct Limbs { lean: f32, arm: [(f32, f32); 2], leg: [(f32, f32); 2], head: f32, sink: f32 }

/// What marks a lair while its owner sleeps.
pub(crate) fn sign(id: BossId, at: Vec3, water: Water, out: &mut Vec<Piece>, lights: &mut Vec<(Vec3, f32, Vec3)>) {
    let afloat = at.with_y(water.height(at.x, at.z));
    match id {
        BossId::Colossus => { let mut b = Boss::new(id, at, false); b.st.stun = 4.0; b.st.dormant = true; b.lay(None, None, out, &mut Vec::new(), &mut Vec::new()); }
        BossId::Captain => { ship(at, water, out); for k in 0..3 { let p = afloat + ahead(k as f32 * TAU / 3.0) * 6.5 + Vec3::Y * 2.2; out.push(Piece { scale: 0.9, ghost: true, ..Piece::new(Look::Limb(MythId::Dutchman, 2), p, Quat::IDENTITY) }); lights.push((p, 12.0, vec3(0.35, 1.0, 0.6))); } }
        BossId::Mother | BossId::Wyrm => { out.push(Piece::new(Look::Sign(id), at, Quat::IDENTITY)); if id == BossId::Wyrm { lights.push((at + Vec3::Y * 0.5, 14.0, vec3(0.3, 0.7, 1.0))); } }
        BossId::Spawn => { out.push(Piece::new(Look::Sign(id), afloat - Vec3::Y * 4.0, Quat::IDENTITY)); lights.push((afloat - Vec3::Y * 4.0, 16.0, vec3(0.25, 0.85, 0.95))); }
        _ => out.push(Piece::new(Look::Sign(id), afloat, Quat::IDENTITY)),
    }
}
/// The Captain's ship, at anchor by where he walks.
fn ship(home: Vec3, water: Water, out: &mut Vec<Piece>) {
    let p = home + vec3(30.0, 0.0, 14.0); let p = p.with_y(water.moored(p.x, p.z).0);
    for part in 0..2 { out.push(Piece { ghost: true, ..Piece::new(Look::Limb(MythId::Dutchman, part), p, turn(0.5)) }); }
}

impl Boss {
    /// `fallen`: seconds since it fell, if it has.
    pub(crate) fn lay(&self, c: Option<&Ctx>, fallen: Option<f32>, out: &mut Vec<Piece>, targets: &mut Vec<Target>, lights: &mut Vec<(Vec3, f32, Vec3)>) {
        let first = out.len(); let st = &self.st; let u = self.drawn();
        let water = c.map(|c| c.water);
        // ── Where the blow will fall ──
        if fallen.is_none() && st.r > 0.0 && (st.act == Act::Wind || st.act == Act::Recover && !st.done && matches!((self.id, st.kind), (BossId::OldScar, 0) | (BossId::Spawn, 0))) {
            let tint = match (self.id, st.kind) { (BossId::Roc, 1) => vec3(0.6, 0.8, 1.0), (BossId::Wyrm, _) => vec3(0.7, 0.95, 1.0), (BossId::Captain, _) => vec3(0.4, 1.0, 0.6), _ => vec3(1.0, 0.25, 0.12) };
            let fill = if st.act == Act::Wind { u } else { 1.0 };
            let spots = if (self.id, st.kind) == (BossId::Roc, 1) { self.bolts() } else { vec![st.target] };
            for mut t in spots {
                // On a deck that rides the swell the ring rides with it.
                if let Some(c) = c { if (t - c.at).with_y(0.0).length() < st.r + 2.0 && (c.at.y - t.y).abs() < 1.5 { t.y = c.at.y; } }
                for (n, s) in [(0, st.r), (1, st.r * fill.max(0.04))] { out.push(Piece { scale: s, tint, phase: fill, ..Piece::new(Look::Ring(n), t + Vec3::Y * (0.12 + 0.03 * n as f32), Quat::IDENTITY) }); }
            }
        }
        let mine = out.len();
        match self.id {
            BossId::Kraken => self.kraken(water, fallen, out, targets, lights),
            BossId::OldScar => {
                let open = if st.act == Act::Wind && st.kind == 0 { 0.75 * smoothstep(0.5, 1.0, u) } else if st.act == Act::Recover && st.kind == 0 && !st.done { 0.75 } else if st.act == Act::Recover && st.kind == 1 { 0.6 } else { 0.08 };
                let belly = fallen.map_or(0.0, |t| PI * smoothstep(0.0, 1.5, t));
                let q = turn(self.yaw) * Quat::from_rotation_z(st.pitch) * Quat::from_rotation_x(belly); let fwd = q * Vec3::X;
                out.push(Piece { anim: 1, phase: st.clock * if st.act == Act::Rest { 3.0 } else { 6.0 }, ..Piece::new(Look::Boss(self.id, 0), self.pos, q) });
                out.push(Piece::new(Look::Boss(self.id, 1), self.pos + q * vec3(2.3, -0.35, 0.0), q * Quat::from_rotation_z(-open)));
                targets.extend([Target { c: self.pos + fwd * 3.0, r: 1.3, part: 1, mult: if open > 0.5 { 2.5 } else { 1.5 } }, Target { c: self.pos, r: 1.7, part: 0, mult: 1.0 }, Target { c: self.pos - fwd * 2.8, r: 1.2, part: 0, mult: 1.0 }]);
            }
            BossId::Roc => {
                let stoop = if st.act == Act::Wind && st.kind == 0 { smoothstep(0.3, 0.7, u) } else { 0.0 };
                let q = turn(self.yaw) * Quat::from_rotation_z(st.pitch) * Quat::from_rotation_x(st.roll + fallen.map_or(0.0, |t| t * 2.0));
                let beat = if fallen.is_some() { -0.9 } else { lerp(0.55 * (st.clock * 3.2).sin() + 0.1, -0.75, stoop) };
                out.push(Piece { phase: st.clock, ..Piece::new(Look::Boss(self.id, 0), self.pos, q) });
                for side in [1.0f32, -1.0] {
                    let over = if side > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_x(PI) };
                    let inner = q * over * Quat::from_rotation_x(-beat * side); let root = self.pos + q * vec3(0.5, 0.7, 1.1 * side);
                    out.push(Piece::new(Look::Boss(self.id, 1), root, inner));
                    let outer = inner * Quat::from_rotation_x(-(0.5 * (st.clock * 3.2 - 0.9).sin() - 0.2 - 0.6 * stoop) * side);
                    out.push(Piece::new(Look::Boss(self.id, 2), root + inner * vec3(0.0, 0.0, 5.6), outer));
                    targets.push(Target { c: root + inner * vec3(0.0, 0.0, 4.5), r: 2.2, part: 2, mult: 0.7 });
                }
                let head = self.pos + q * vec3(4.2, 0.9, 0.0);
                targets.extend([Target { c: head, r: 1.2, part: 1, mult: 2.0 }, Target { c: self.pos, r: 2.6, part: 0, mult: 1.0 }]);
                if fallen.is_none() { lights.push((head, 10.0, vec3(0.5, 0.75, 1.0) * if st.act == Act::Wind && st.kind == 1 { 2.0 + 3.0 * u } else { 1.0 })); }
            }
            BossId::Wyrm => self.wyrm(c, fallen, out, targets, lights),
            BossId::Spawn => {
                let k = 0.28; let q = turn(self.yaw) * Quat::from_rotation_z(st.pitch + fallen.map_or(0.0, |t| -0.2 * t.min(3.0))); let fwd = q * Vec3::X;
                let neck = self.pos - fwd * 2.2;
                out.push(Piece { scale: k, ..Piece::new(Look::Limb(MythId::Leviathan, 0), neck, q) });
                // The body follows where the head has been.
                let along = |d: f32| -> Vec3 { let n = d / 0.5; let i = n as usize; match (st.trail.get(i), st.trail.get(i + 1)) { (Some(a), Some(b)) => a.lerp(*b, n.fract()), _ => { let (last, had) = st.trail.last().map_or((self.pos, 0.0), |p| (*p, (st.trail.len() - 1) as f32 * 0.5)); last - fwd * (d - had).max(0.0) } } };
                let mut d = 2.2; let mut last = neck;
                for j in 0..11 { let g = 1.0 - 0.72 * (j as f32 / 11.0).powf(1.5); let len = 7.0 * g * k; let end = along(d + len); out.push(Piece { scale: g * k, ..Piece::new(Look::Limb(MythId::Leviathan, 1), (last + end) * 0.5, aim(last - end, Vec3::Y)) }); if j % 2 == 0 { targets.push(Target { c: (last + end) * 0.5, r: 1.6 * g + 0.3, part: 2, mult: 0.8 }); } d += len; last = end; }
                let tail = along(d + 1.0); out.push(Piece { scale: k, anim: 2, phase: st.clock * 2.5, ..Piece::new(Look::Limb(MythId::Leviathan, 2), last, aim(last - tail, Vec3::Y)) });
                let lure = neck + q * (vec3(17.4, 6.5, 0.0) * k);
                targets.insert(0, Target { c: lure, r: 0.9, part: 1, mult: 2.0 }); targets.push(Target { c: self.pos, r: 2.0, part: 0, mult: 1.0 });
                if fallen.is_none() { lights.push((lure, 12.0, vec3(0.25, 0.85, 0.95) * if st.act == Act::Wind && st.kind == 0 { 1.0 + 4.0 * u } else { 1.0 })); }
            }
            BossId::Captain | BossId::Colossus | BossId::Mother => self.figure(water, fallen, out, targets, lights),
        }
        // ── Struck, and fallen ──
        for p in &mut out[mine..] { p.flash = p.flash.max(st.flash); }
        if let Some(t) = fallen {
            // A bird falls out of the sky to the water; the rest go down where they are.
            let drop = match self.id {
                BossId::Roc => { let room = (self.pos.y - water.map_or(0.0, |w| w.height(self.pos.x, self.pos.z)) + 2.0).max(0.0); (9.0 * t * t).min(room) + 0.5 * (t - 2.5).max(0.0).powi(2) }
                BossId::Captain | BossId::Colossus | BossId::Mother => 0.5 * (t - 3.0).max(0.0).powi(2),
                _ => 0.6 * t * t,
            };
            for p in &mut out[first..] { p.pos.y -= drop; p.wound = 1.0; p.flash = (1.0 - t).max(0.0); }
        }
    }

    fn kraken(&self, water: Option<Water>, fallen: Option<f32>, out: &mut Vec<Piece>, targets: &mut Vec<Target>, lights: &mut Vec<(Vec3, f32, Vec3)>) {
        let st = &self.st; let (u, v) = (self.drawn(), self.spent()); let level = |p: Vec3| water.map_or(0.0, |w| w.height(p.x, p.z));
        const LINKS: usize = 8;
        for a in 0..ARMS {
            let base = self.arm_base(a); let base = base.with_y(base.y + level(base)); let alive = self.part(a) > 0.0 && fallen.is_none(); let mine = a == st.arm && st.act != Act::Rest && alive;
            let inward = yaw_of(self.pos - base);
            // Which way it leans, and how much of each shape it has: reared back, lying where it fell, or limp.
            let (yaw, rear, down) = if !alive { (inward + PI, 0.0, 0.0) } else if mine { let to = yaw_of(st.target - base); (inward + wrap(to - inward) * if st.act == Act::Wind { smoothstep(0.0, 0.3, u) } else { 1.0 }, if st.act == Act::Wind { smoothstep(0.0, 0.5, u) } else { 0.0 }, if st.act == Act::Recover { smoothstep(0.0, 0.06, v) * (1.0 - smoothstep(0.7, 1.0, v)) } else { 0.0 }) } else { (inward, 0.0, 0.0) };
            let d = ahead(yaw); let mut p = base; let wave = st.clock * 0.9 + a as f32 * 1.7;
            for i in 0..LINKS {
                let f = i as f32; let s = 1.0 - 0.5 * f / LINKS as f32;
                let idle = 1.45 - 0.2 * f + 0.14 * (wave + f * 0.5).sin();
                let e = if !alive { [0.5, -0.05, -0.12, -0.12, -0.1, -0.1, -0.1, -0.1][i] } else { let e = lerp(idle, 1.62 + 0.05 * f, rear); lerp(e, [1.0, 0.5, 0.0, -0.03, -0.03, -0.02, 0.0, 0.0][i], down) };
                let q = p + (d * e.cos() + Vec3::Y * e.sin()) * (2.9 * s);
                out.push(Piece { scale: s, wound: if alive { 0.0 } else { 1.0 }, flash: if st.struck as usize == a { st.flash } else { 0.0 }, ..Piece::new(Look::Limb(MythId::Kraken, 1), (p + q) * 0.5, aim(q - p, -d + Vec3::Y * 0.3)) });
                if alive && i >= 1 { targets.push(Target { c: (p + q) * 0.5, r: 1.15 * s + 0.2, part: a as u8, mult: 1.0 }); }
                if i + 1 == LINKS { out.push(Piece { scale: 0.48, wound: if alive { 0.0 } else { 1.0 }, ..Piece::new(Look::Limb(MythId::Kraken, 2), q, aim(q - p, -d + Vec3::Y * 0.3)) }); }
                p = q;
            }
        }
        // The head comes up when it must look.
        if self.phase >= 2 || fallen.is_some() {
            let up = smoothstep(0.0, 1.0, st.rise); let q = turn(self.yaw); let at = self.pos.with_y(level(self.pos) - 9.0 * (1.0 - up));
            out.push(Piece { phase: st.clock, ..Piece::new(Look::Boss(self.id, 0), at, q) });
            let eye = at + q * vec3(4.3, 2.6, 0.0);
            if fallen.is_none() { out.push(Piece { phase: st.clock, ..Piece::new(Look::Boss(self.id, 1), eye, q) }); lights.push((eye + q * Vec3::X, 16.0, vec3(1.0, 0.7, 0.2) * up)); }
            if up > 0.5 { targets.insert(0, Target { c: eye, r: 1.5, part: 10, mult: 2.0 }); targets.push(Target { c: at + Vec3::Y * 1.5, r: 4.0, part: 11, mult: 0.5 }); }
        }
    }

    fn wyrm(&self, c: Option<&Ctx>, fallen: Option<f32>, out: &mut Vec<Piece>, targets: &mut Vec<Target>, lights: &mut Vec<(Vec3, f32, Vec3)>) {
        let st = &self.st; let (u, v) = (self.drawn(), self.spent()); let d = ahead(self.yaw);
        const COILS: usize = 12; const LEN: f32 = 2.6;
        // The line of its back, by how far along it (0 the neck) in metres; None where it is under.
        let path: Box<dyn Fn(f32) -> Option<(Vec3, Vec3)>> = if let Some(t) = fallen {
            // Fallen: it lies along the surface, and goes under.
            let at = self.pos.with_y(c.map_or(self.pos.y + 5.0, |c| c.surface(self.pos.x, self.pos.z)) + 0.4 - 0.5 * t * t.min(4.0));
            Box::new(move |s| Some((at - d * s + vec3(-d.z, 0.0, d.x) * (2.0 * (s * 0.25).sin()), d)))
        } else if st.act == Act::Recover && st.kind == 0 {
            // Up through the ring, over in an arc, and in again 24 m on.
            let a = st.target; let run = 36.0; let head = v * 1.45 * run;
            Box::new(move |s| { let x = head - s; if !(0.0..=run).contains(&x) { return None; } let k = x / run; let p = a + d * (24.0 * k) + Vec3::Y * (9.5 * 4.0 * k * (1.0 - k) - 0.5); let slope = 9.5 * 4.0 * (1.0 - 2.0 * k) / 24.0; Some((p, (d + Vec3::Y * slope).normalize())) })
        } else if st.kind == 1 && st.act != Act::Rest {
            // Reared out of the water to breathe on them.
            let rise = if st.act == Act::Wind { smoothstep(0.0, 0.45, u) } else { 1.0 - smoothstep(0.6, 1.0, v) }; let foot = self.pos; let tall = 8.0 * rise; let sway = 0.6 * (st.clock * 1.4).sin();
            Box::new(move |s| { let h = tall - s; if h < -0.5 { return None; } let k = (h / 8.0).clamp(0.0, 1.0); let bend = k * k * 4.0; let side = vec3(-d.z, 0.0, d.x) * (sway * k); Some((foot + Vec3::Y * h + d * bend + side, (Vec3::Y + d * (k * 1.0) + side * 0.1).normalize())) })
        } else { Box::new(|_| None) };
        if let Some((p, fwd)) = path(0.0) {
            let breathing = st.kind == 1 && st.act == Act::Wind; let nod = if st.kind == 1 && st.act != Act::Rest && fallen.is_none() { -1.1 } else { 0.0 };
            let q = aim(fwd, Vec3::Y) * Quat::from_rotation_z(nod); let open = if breathing { 0.2 + 0.6 * u } else if st.act == Act::Recover { 0.5 } else { 0.1 };
            out.push(Piece::new(Look::Boss(self.id, 0), p, q)); out.push(Piece::new(Look::Boss(self.id, 1), p + q * vec3(1.0, -0.45, 0.0), q * Quat::from_rotation_z(-open)));
            targets.push(Target { c: p + q * vec3(2.2, 0.0, 0.0), r: 1.6, part: 1, mult: if breathing { 2.5 } else { 1.5 } });
            if fallen.is_none() { lights.push((p + q * vec3(3.0, 0.5, 0.0), 12.0, vec3(0.4, 0.8, 1.0) * if breathing { 1.0 + 3.0 * u } else { 1.0 })); }
        }
        for i in 0..COILS {
            let (a, b) = (path(i as f32 * LEN), path((i + 1) as f32 * LEN)); let (Some(a), Some(b)) = (a, b) else { continue };
            let g = 1.0 - 0.4 * (i as f32 / COILS as f32).powi(2);
            out.push(Piece { scale: g, ..Piece::new(Look::Boss(self.id, 2), (a.0 + b.0) * 0.5, aim(a.0 - b.0, Vec3::Y)) });
            if i % 2 == 0 { targets.push(Target { c: (a.0 + b.0) * 0.5, r: 1.2 * g + 0.2, part: 2, mult: 1.0 }); }
            if i + 1 == COILS { out.push(Piece { scale: g, ..Piece::new(Look::Boss(self.id, 3), b.0, aim(a.0 - b.0, Vec3::Y)) }); }
        }
        // Under the ice it is a blue light that follows them.
        if out.iter().all(|p| !matches!(p.look, Look::Boss(BossId::Wyrm, _))) && fallen.is_none() { lights.push((self.pos + Vec3::Y * 4.2, 9.0, vec3(0.3, 0.7, 1.0))); }
    }

    /// The angles of one that stands, from what it is in the middle of.
    fn limbs(&self, fallen: Option<f32>) -> Limbs {
        let st = &self.st; let u = smoothstep(0.0, 1.0, self.drawn()); let v = if st.act == Act::Recover { 1.0 - smoothstep(0.0, 1.0, self.spent()) } else { 0.0 };
        let (w, m) = (st.pace, st.moving.min(1.0)); let sway = 0.04 * (st.clock * 1.3).sin();
        let mut l = Limbs { lean: 0.06 + sway, head: 0.0, sink: 0.0,
            arm: [(0.1 + 0.45 * m * (w + PI).sin(), 0.2 + sway), (0.1 + 0.45 * m * w.sin(), 0.2 - sway)],
            leg: [(0.5 * m * w.sin(), 0.8 * m * (w + 1.2).sin().max(0.0)), (0.5 * m * (w + PI).sin(), 0.8 * m * (w + PI + 1.2).sin().max(0.0))] };
        if self.id == BossId::Mother { l.lean += 0.3; l.arm[0].1 += 0.5; l.arm[1].1 += 0.5; }
        if st.act != Act::Rest { match (self.id, st.kind) {
            (BossId::Colossus, 0) => { l.leg[0] = (1.15 * u, 1.4 * u); l.lean += -0.14 * u + 0.3 * v; l.arm = [(-0.4 * u, 0.5 * u), (-0.4 * u, 0.5 * u)]; }
            (BossId::Colossus, 1) => { let a = (2.9 * u + 1.5 * v, 0.3); l.arm = [a, a]; l.lean += -0.2 * u + 1.0 * v; }
            (BossId::Colossus, _) => { l.arm[0] = (-1.1 * u + 1.7 * v, 1.2 * u); l.lean += -0.1 * u + 0.35 * v; }
            (BossId::Mother, 0) => { l.arm[0] = (2.5 * u + 0.5 * v, 0.9 * u); l.lean += -0.2 * u + 0.4 * v; }
            (BossId::Mother, 1) => { let k = (u + v).min(1.0); l.head = 0.8 * k; l.arm = [(-0.7 * k, 0.3), (-0.7 * k, 0.3)]; l.lean -= 0.5 * k; }
            (BossId::Mother, _) => { l.leg = [(0.9 * u, 1.7 * u), (0.9 * u, 1.7 * u)]; l.lean += 0.5 * u + 0.3 * v; l.arm = [(-0.8 * u + 1.7 * v, 0.4), (-0.8 * u + 1.7 * v, 0.4)]; }
            (BossId::Captain, 0) => { l.arm[0] = (2.7 * u + 0.4 * v, 0.35); l.lean += -0.1 * u + 0.3 * v; }
            (BossId::Captain, 1) => { l.leg = [(0.5 * u, 1.0 * u), (0.3 * u, 0.8 * u)]; l.arm[0] = (-0.6 * u + 1.5 * v, 0.2); l.lean += 0.35 * u + 0.3 * v; }
            (BossId::Captain, _) => l.arm[1] = (1.5 * (u + v).min(1.0), 0.05),
            _ => {}
        } }
        // Down on its knees: stunned, or asleep.
        if st.stun > 0.0 { let k = if st.dormant { 1.0 } else { smoothstep(9.0, 7.8, st.stun) * smoothstep(0.0, 1.0, st.stun) }; l.leg = [(1.3 * k, 2.3 * k), (1.3 * k, 2.3 * k)]; l.lean = lerp(l.lean, 1.25, k); l.arm = [(lerp(0.1, 1.55, k), 0.1), (lerp(0.1, 1.55, k), 0.1)]; l.head = -0.2 * k; }
        l.lean -= 0.22 * st.recoil;
        if let Some(t) = fallen { let k = smoothstep(0.0, 1.5, t); l.leg = [(1.3 * k, 2.4 * k), (1.2 * k, 2.3 * k)]; l.lean = lerp(l.lean, 1.55, k); l.arm = [(0.5 * k, 0.3), (0.2 * k, 0.5)]; l.head = -0.4 * k; l.sink = 0.2 * k; }
        l
    }
    fn figure(&self, water: Option<Water>, fallen: Option<f32>, out: &mut Vec<Piece>, targets: &mut Vec<Target>, lights: &mut Vec<(Vec3, f32, Vec3)>) {
        let Some(r) = rig(self.id) else { return }; let st = &self.st; let l = self.limbs(fallen); let ghost = false; // the ship and the lanterns are ghosts: he is as solid as the sea left him
        let root = turn(self.yaw); let look = self.id;
        // Legs first: the lower of knee and foot stands on the ground.
        let leg = |k: usize| { let side = if k == 0 { 1.0 } else { -1.0 }; let hip = vec3(0.0, 0.0, side * r.hipw); let qt = Quat::from_rotation_z(l.leg[k].0); let knee = hip + qt * vec3(0.0, -r.thigh, 0.0); let qs = qt * Quat::from_rotation_z(-l.leg[k].1); let foot = knee + qs * vec3(0.0, -r.shin, 0.0); (hip, qt, knee, qs, foot) };
        let legs = [leg(0), leg(1)]; let low = legs.iter().map(|g| g.2.y.min(g.4.y)).fold(0.0, f32::min);
        let hips = self.pos + Vec3::Y * (-low - l.sink * r.torso); let place = |p: Vec3| hips + root * p;
        let part = |n: u8, p: Vec3, q: Quat| Piece { ghost, phase: st.clock, ..Piece::new(Look::Boss(look, n), p, q) };
        let trunk = root * Quat::from_rotation_z(-l.lean);
        out.push(part(0, hips, trunk));
        let wounds = 1.0 - self.share();
        if self.id == BossId::Colossus && wounds > 0.3 && !st.dormant { out.push(Piece { wound: wounds, ..part(6, hips, trunk) }); }
        let head_q = root * Quat::from_rotation_z(-l.lean * 0.6 + l.head); let head = hips + trunk * vec3(0.0, r.torso + r.neck, 0.0);
        out.push(part(1, head, head_q));
        if self.id == BossId::Mother { let open = if st.act != Act::Rest && st.kind == 1 { 0.9 } else if st.act == Act::Wind { 0.5 * self.drawn() } else { 0.1 }; out.push(part(6, head, head_q * Quat::from_rotation_z(-open))); }
        for k in 0..2 {
            let side = if k == 0 { 1.0 } else { -1.0 };
            let sh = hips + trunk * vec3(0.0, r.torso - r.thick * 0.5, side * r.sh); let qa = trunk * Quat::from_rotation_x(-0.12 * side) * Quat::from_rotation_z(l.arm[k].0); let elbow = sh + qa * vec3(0.0, -r.upper, 0.0); let qf = qa * Quat::from_rotation_z(l.arm[k].1);
            out.push(part(2, sh, qa)); out.push(part(3, elbow, qf));
            if self.id == BossId::Captain && k == 0 { out.push(part(6, elbow + qf * vec3(0.0, -r.fore, 0.0), qf * Quat::from_rotation_z(1.2))); }
            let (hip, qt, knee, qs, _) = legs[k];
            out.push(part(4, place(hip), root * qt)); out.push(part(5, place(knee), root * qs));
            let shin = place(knee) + root * qs * vec3(0.0, -r.shin * 0.5, 0.0);
            if self.id == BossId::Colossus && self.part(k) > 0.0 { targets.push(Target { c: place(knee), r: 1.4, part: 30 + k as u8, mult: 1.5 }); }
            targets.push(Target { c: shin, r: r.thick * 1.5, part: 0, mult: 1.0 });
        }
        if self.id == BossId::Colossus {
            let eye = head + head_q * vec3(r.head * 0.75, 0.1, 0.0);
            targets.insert(0, Target { c: eye, r: 1.0, part: 2, mult: if st.stun > 0.0 { 3.0 } else { 1.0 } });
            if !st.dormant && fallen.is_none() { out.push(part(7, head, head_q)); lights.push((eye + head_q * Vec3::X, 16.0, vec3(1.0, 0.55, 0.15) * (1.0 + wounds))); }
        }
        targets.push(Target { c: head, r: r.head * 1.2, part: 1, mult: match self.id { BossId::Colossus => 0.5, BossId::Mother => 2.0, _ => 1.5 } });
        targets.push(Target { c: hips + trunk * vec3(0.0, r.torso * 0.55, 0.0), r: (r.sh * 0.95).max(r.thick * 2.5), part: 0, mult: if self.id == BossId::Colossus { 0.5 } else { 1.0 } });
        match self.id {
            BossId::Captain if fallen.is_none() => {
                if let Some(w) = water { ship(self.home, w, out); }
                for k in 0..3 { if self.part(k) > 0.0 { continue; } let p = self.lantern(k); out.push(Piece { scale: 0.9, ghost: true, ..Piece::new(Look::Limb(MythId::Dutchman, 2), p, Quat::IDENTITY) }); lights.push((p, 12.0, vec3(0.35, 1.0, 0.6))); targets.insert(0, Target { c: p, r: 0.7, part: 20 + k as u8, mult: 1.0 }); }
            }
            BossId::Mother => for (k, m) in st.brood.iter().enumerate() {
                let rear = if m.wind > 0.0 { 0.5 * (1.0 - m.wind / 0.6) } else { 0.0 };
                out.push(Piece { scale: 1.1, flash: m.flash, phase: st.clock * 8.0 + k as f32, ..Piece::new(Look::Brood, m.pos, turn(m.yaw) * Quat::from_rotation_z(rear)) });
                if fallen.is_none() { targets.push(Target { c: m.pos + Vec3::Y * 1.0, r: 0.8, part: 100 + k as u8, mult: 1.0 }); }
            },
            _ => {}
        }
    }
}
