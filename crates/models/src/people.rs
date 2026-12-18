//! People. A body is some dozen pieces (`Name::Body(n)`), each of one colour so the instance's tint can dye it, and `pose`
//! puts them together on the CPU. 1.72 m tall (women 1.64), feet on y = 0, facing +x, their right hand toward +z. Owner: FLORA-MODELS.
//!
//! The phase is in radians, and everything comes round in 64 whole turns. Walk: the right foot comes down at 0 and the left at PI,
//! and one turn carries them 1.43 m. Work: the tool hand is up at 0 and down at PI. Swim: a stroke a turn. The rest breathe by it.
//! Sit: feet on y = 0 in front, the seat 0.45 over the origin. Lie: on the back at y = 0, head toward -x, the middle at the origin.
//! Swim: chest down, the water's face 1.46 over the origin, where a swimmer's eyes are.
use crate::{Library, Name};
use fas_core::village::{Look, Pose};
use fas_draw::{Model, hex};
use glam::{Mat3, Mat4, Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};
mod parts;
use parts::Part;
mod moves;
pub use moves::{Doing, Figure, Grip, What, figure};

pub fn add(l: &mut Library) {
    for (n, p) in Part::ALL.iter().enumerate() { l.add(Name::Body(n as u8), Model { lods: vec![(p.build(0), 11.0), (p.build(1), 40.0), (p.build(2), 320.0)] }); }
}
// Linear colours, in the order the looks count them.
const SKIN: [[f32; 3]; 8] = [[0.87, 0.57, 0.42], [0.8, 0.47, 0.32], [0.7, 0.4, 0.25], [0.63, 0.38, 0.22], [0.5, 0.27, 0.15], [0.34, 0.175, 0.095], [0.21, 0.105, 0.058], [0.125, 0.062, 0.038]];
const HAIR: [[f32; 3]; 7] = [[0.028, 0.022, 0.022], [0.075, 0.042, 0.024], [0.17, 0.09, 0.045], [0.33, 0.1, 0.04], [0.62, 0.24, 0.07], [0.8, 0.56, 0.24], [0.52, 0.52, 0.5]];
const TROUSERS: [[f32; 3]; 7] = [[0.06, 0.08, 0.14], [0.42, 0.34, 0.2], [0.1, 0.18, 0.34], [0.09, 0.09, 0.1], [0.17, 0.2, 0.1], [0.62, 0.52, 0.35], [0.035, 0.035, 0.042]];
fn of(c: &[[f32; 3]], k: u8) -> Vec3 { Vec3::from(c[k as usize % c.len()]) }
/// The colour of somebody's skin, linear (for the player's own hand).
pub fn skin(look: &Look) -> Vec3 { of(&SKIN, look.skin) }

const THIGH: f32 = 0.42;
const SHIN: f32 = 0.41;
const ARM: f32 = 0.27;
const FORE: f32 = 0.25;
/// From the hips' middle up to the waist, the shoulders' line and the neck's root.
const WAIST: f32 = 0.1;
const SHOULDER: f32 = 0.45;
const NECK: f32 = 0.505;
const SIDE: [f32; 2] = [1.0, -1.0];

/// How a body holds itself, upright and before `root` turns it. Hands and feet are (right, left); a foot is its ankle and how far its toe is up.
struct Hold {
    root: Mat4, hips: Vec3, yaw: f32, lean: f32, twist: f32, nod: f32, look: f32, breath: f32,
    /// Leant over to its own right, radians.
    tilt: f32,
    hands: [Vec3; 2], feet: [(Vec3, f32); 2],
    /// The way a right elbow and a right knee point; the left are their mirrors.
    elbow: Vec3, knee: Vec3,
}
/// Two bones from `a` toward `b`: the middle joint and where the end comes to, which is short of `b` if that is out of reach.
fn reach(a: Vec3, b: Vec3, p: f32, q: f32, pole: Vec3) -> (Vec3, Vec3) {
    let d = b - a;
    let n = d.normalize_or(Vec3::NEG_Y);
    let far = d.length().clamp((p - q).abs() + 0.02, (p + q) * 0.998);
    let along = (p * p - q * q + far * far) / (2.0 * far);
    let up = (p * p - along * along).max(0.0).sqrt();
    let side = (pole - n * pole.dot(n)).normalize_or(n.any_orthonormal_vector());
    (a + n * along + side * up, a + n * far)
}
/// A limb's place: its joint at `o`, running toward `to`, its front as near `front` as may be.
fn bone(o: Vec3, to: Vec3, front: Vec3) -> Mat4 {
    let y = (o - to).normalize_or(Vec3::Y);
    let x = (front - y * front.dot(y)).normalize_or(y.any_orthonormal_vector());
    Mat4::from_rotation_translation(Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))), o)
}
/// Where a hand hangs from its shoulder, the arm `s` forward and bent `e` more at the elbow.
fn swung(s: f32, e: f32, out: f32) -> Vec3 { let d = |a: f32| vec3(a.sin(), -a.cos(), 0.0); d(s) * ARM + d(s + e) * FORE + Vec3::Z * out }
fn ease(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
/// A walking foot at `p` of its own stride (0 as the heel comes down).
fn step(p: f32) -> (Vec3, f32) {
    const DOWN: f32 = 0.52;
    const HALF: f32 = 0.5 * DOWN * 1.428;
    let p = p.rem_euclid(1.0);
    if p < DOWN {
        let q = p / DOWN;
        let (off, heel) = (ease((q - 0.62) / 0.38), 1.0 - ease(q / 0.16));
        (vec3(HALF - 2.0 * HALF * q, 0.09 + 0.085 * off + 0.012 * heel, 0.0), 0.24 * heel - 0.6 * off)
    } else {
        let q = (p - DOWN) / (1.0 - DOWN);
        (vec3(-HALF + 2.0 * HALF * ease(q), 0.175 - 0.073 * q + 0.055 * (q * PI).sin(), 0.0), -0.6 * (1.0 - ease(q * 1.6)) + 0.24 * ease(q * 2.0 - 1.0))
    }
}
fn hold(pose: Pose, f: f32, wide: f32) -> Hold {
    let breath = (f * 0.75).sin();
    let shoulder = |s: f32| vec3(0.0, SHOULDER, wide * s);
    // Standing easy: the weight goes slowly from foot to foot, and the eyes wander.
    let shift = (f * 0.125).sin();
    let hips = vec3(0.0, 0.912, 0.016 * shift);
    let mut h = Hold {
        root: Mat4::IDENTITY, hips, yaw: 0.03 * shift, lean: 0.02, twist: -0.03 * shift, nod: 0.02 * (f * 0.25).sin(), look: 0.28 * (f * 0.0625).sin().powi(3) + 0.1 * (f * 0.1875).sin(), breath, tilt: 0.0,
        hands: SIDE.map(|s| hips + shoulder(s) + swung(0.05 + 0.012 * breath, 0.22, 0.065 * s)), feet: SIDE.map(|s| (vec3(0.02 - 0.03 * s, 0.09, 0.115 * s), 0.0)), elbow: vec3(-1.0, -0.2, 0.35), knee: vec3(1.0, 0.0, 0.16),
    };
    match pose {
        Pose::Stand => {}
        Pose::Walk => {
            let (p, c) = (f / TAU, f.cos());
            h.hips = vec3(0.0, 0.893 - 0.02 * (f * 2.0).cos(), 0.018 * (f - 0.6).sin());
            (h.yaw, h.twist, h.lean, h.look, h.nod, h.breath) = (0.11 * c, -0.24 * c, 0.055, 0.0, -0.03, 0.0);
            for k in 0..2 {
                let s = SIDE[k];
                let (a, t) = step(p + 0.5 * k as f32);
                h.feet[k] = (a + Vec3::Z * 0.075 * s, t);
                let g = -c * s;
                h.hands[k] = h.hips + shoulder(s) + swung(0.04 + 0.44 * g, 0.34 + 0.2 * g, (0.045 - 0.03 * g.max(0.0)) * s);
            }
        }
        Pose::Sit => {
            (h.hips, h.yaw, h.lean) = (vec3(-0.02, 0.535, 0.0), 0.0, 0.09 + 0.02 * (f * 0.25).sin());
            h.feet = SIDE.map(|s| (vec3(0.43 + 0.05 * s, 0.09, 0.14 * s), 0.0));
            h.hands = SIDE.map(|s| vec3(0.3, 0.675, 0.125 * s));
            (h.elbow, h.knee) = (vec3(-0.6, -0.5, 0.75), vec3(0.8, 0.6, 0.1));
        }
        Pose::Work => {
            let up = 0.5 + 0.5 * f.cos();
            (h.hips, h.yaw, h.lean, h.twist, h.nod, h.look) = (vec3(-0.03, 0.885, 0.0), 0.0, 0.24 - 0.14 * up, 0.18 * up - 0.06, 0.22 - 0.08 * up, 0.0);
            h.hands = [vec3(0.42 - 0.12 * up, 0.97 + 0.33 * up, 0.17 + 0.1 * up), vec3(0.36, 0.98 + 0.02 * up, -0.14)];
            h.feet = [(vec3(-0.12, 0.09, 0.14), 0.0), (vec3(0.13, 0.09, -0.12), 0.0)];
            h.elbow = vec3(-0.7, -0.7, 0.6);
        }
        Pose::Wave => {
            h.hands[0] = h.hips + shoulder(1.0) + vec3(0.1, 0.4, 0.17 + 0.13 * (f * 4.0).sin());
            (h.elbow, h.nod, h.look, h.twist, h.lean) = (vec3(-0.15, -0.6, 1.0), -0.06, 0.0, 0.05, -0.01);
        }
        Pose::Helm => {
            let w = 0.12 * (f * 0.5).sin();
            (h.hips, h.lean, h.nod, h.yaw, h.twist) = (vec3(-0.06, 0.9, 0.0), 0.05, -0.02, 0.0, w * 0.4);
            h.hands = SIDE.map(|s| vec3(0.35, 1.1 + 0.2 * w * s, 0.18 * s * w.cos()));
            h.feet = SIDE.map(|s| (vec3(-0.05 + 0.04 * s, 0.09, 0.15 * s), 0.0));
            h.elbow = vec3(-0.5, -0.8, 0.55);
        }
        Pose::Climb => {
            let c = f.cos();
            (h.hips, h.lean, h.nod, h.look, h.yaw, h.twist) = (vec3(-0.06, 0.95 + 0.02 * (f * 2.0).cos(), 0.0), 0.12, -0.35, 0.0, 0.06 * c, -0.12 * c);
            (h.elbow, h.knee) = (vec3(-0.3, -0.8, 0.8), vec3(1.0, 0.1, 0.5));
            for k in 0..2 { let s = SIDE[k]; let up = 0.5 + 0.5 * c * s; h.hands[k] = vec3(0.31, 1.42 + 0.34 * up, 0.17 * s); h.feet[k] = (vec3(0.17, 0.4 - 0.31 * up, 0.12 * s), 0.0); }
        }
        Pose::Lie => {
            (h.hips, h.yaw, h.twist, h.lean, h.look, h.nod) = (vec3(0.0, 0.912, 0.0), 0.0, 0.0, 0.0, 0.12, 0.12);
            h.root = Mat4::from_translation(vec3(0.86, 0.14, 0.0)) * Mat4::from_rotation_z(PI * 0.5);
            h.hands = [vec3(0.155, 1.08, 0.05), vec3(0.0, 0.9, -0.3)];
            h.feet = SIDE.map(|s| (vec3(-0.03, 0.09, 0.13 * s), -0.25));
            h.elbow = vec3(0.0, 0.0, 1.0);
        }
        Pose::Swim => {
            // A crawl: the arms go round by turns, the legs kick three to a stroke.
            (h.hips, h.yaw, h.lean, h.twist, h.look, h.nod, h.breath) = (vec3(0.0, 0.912, 0.0), 0.0, -0.04, 0.0, 0.0, -0.95, 0.0);
            h.root = Mat4::from_translation(vec3(-1.36, 1.17, 0.0)) * Mat4::from_rotation_z(0.13 - PI * 0.5) * Mat4::from_rotation_y(0.26 * f.sin());
            for k in 0..2 {
                let s = SIDE[k];
                let a = f + PI * k as f32;
                let kick = (f * 3.0 + PI * k as f32).sin();
                h.feet[k] = (vec3(0.02 + 0.1 * kick, 0.1, 0.075 * s), -1.0 - 0.2 * kick);
                // Over the water with a bent elbow, then pulled straight through beneath.
                let (sn, cs) = a.sin_cos();
                let r = 0.44 - 0.13 * (-sn).max(0.0);
                h.hands[k] = h.hips + shoulder(s) + vec3(sn * r * 0.85, cs * r + 0.04, 0.03 * s);
            }
            h.elbow = vec3(-0.8, 0.0, 0.8);
        }
    }
    h
}
/// A posed person: (piece `n` of Name::Body, its place against the feet, its tint). Facing +x.
pub fn pose(look: &Look, pose: Pose, phase: f32) -> Vec<(u8, Mat4, Vec3)> {
    let f = if phase.is_finite() { phase.rem_euclid(TAU * 64.0) } else { 0.0 };
    let (size, wide) = if look.female { (0.955, 0.164) } else { (1.0, 0.19) };
    let h = hold(pose, f, wide);
    // Smaller about their own feet; a swimmer stays at the water's face.
    let root = match pose { Pose::Swim => h.root * Mat4::from_scale(Vec3::splat(size)), _ => Mat4::from_scale(Vec3::splat(size)) * h.root };
    build(look, &h, root, wide, [matches!(pose, Pose::Helm | Pose::Climb) || pose == Pose::Work, matches!(pose, Pose::Helm | Pose::Climb)])
}
/// The pieces of somebody held so, under `root`; `shut`: the right hand and the left are fists.
fn build(look: &Look, h: &Hold, root: Mat4, wide: f32, shut: [bool; 2]) -> Vec<(u8, Mat4, Vec3)> {
    let (coat, legs, flesh, hair) = (hex((look.jacket[0] as u32) << 16 | (look.jacket[1] as u32) << 8 | look.jacket[2] as u32), of(&TROUSERS, look.trousers), skin(look), of(&HAIR, look.hair_tint));
    let mut o = Vec::with_capacity(24);
    let mut put = |p: Part, m: Mat4, c: Vec3| o.push((p as u8, root * m, c));
    let hips = Mat4::from_rotation_translation(Quat::from_rotation_y(h.yaw) * Quat::from_rotation_x(h.tilt) * Quat::from_rotation_z(-h.lean * 0.35), h.hips);
    let chest = hips * Mat4::from_rotation_translation(Quat::from_rotation_y(h.twist) * Quat::from_rotation_z(-h.lean * 0.65), Vec3::Y * WAIST);
    let on = |y: f32| chest * Mat4::from_translation(Vec3::Y * (y - WAIST));
    put(Part::Pelvis, hips, legs);
    put(Part::Belt, hips, Vec3::ONE);
    put(if look.female { Part::TorsoF } else { Part::TorsoM }, chest * Mat4::from_scale(vec3(1.0 + 0.018 * h.breath, 1.0 + 0.006 * h.breath, 1.0 + 0.006 * h.breath)), coat);
    // The head keeps level whatever the back does.
    let head = on(NECK) * Mat4::from_quat(Quat::from_rotation_y(h.look - (h.yaw + h.twist) * 0.9) * Quat::from_rotation_z(h.lean * 0.8 - h.nod));
    put(Part::Head, head, flesh);
    put(Part::Eyes, head, Vec3::ONE);
    put(Part::Brows, head, hair * 0.8);
    match look.hair % 8 {
        0 => put(Part::Short, head, hair),
        1 => put(Part::Crop, head, hair * 0.6 + flesh * 0.16),
        2 => put(Part::Bun, head, hair),
        3 => put(Part::Long, head, hair),
        4 => put(Part::Braid, head, hair),
        5 => put(Part::Curls, head, hair),
        6 => {}
        _ => { put(if look.female { Part::UnderCapF } else { Part::UnderCapM }, head, hair); put(Part::Cap, head, coat); }
    }
    if look.beard && !look.female { put(Part::Beard, head, hair); }
    for k in 0..2 {
        let s = SIDE[k];
        let out = |v: Vec3| vec3(v.x, v.y, v.z * s);
        let joint = on(SHOULDER).transform_point3(Vec3::Z * wide * s) + Vec3::Y * 0.004 * h.breath;
        let (elbow, wrist) = reach(joint, h.hands[k], ARM, FORE, out(h.elbow));
        let front = vec3(1.0, 0.5, 0.0);
        put(Part::Arm, bone(joint, elbow, front), coat);
        let fore = bone(elbow, wrist, front);
        put(Part::Fore, fore, coat);
        put(match (shut[k], k) { (false, 0) => Part::HandR, (false, _) => Part::HandL, (true, 0) => Part::FistR, _ => Part::FistL }, fore * Mat4::from_translation(Vec3::Y * -FORE), flesh);
        let hip = hips.transform_point3(vec3(0.0, -0.005, 0.092 * s));
        let (foot, toe) = h.feet[k];
        let (knee, ankle) = reach(hip, foot, THIGH, SHIN, out(h.knee));
        let front = vec3(1.0, 0.3, 0.06 * s);
        put(Part::Thigh, bone(hip, knee, front), legs);
        put(Part::Shin, bone(knee, ankle, front), legs);
        put(Part::Boot, Mat4::from_rotation_translation(Quat::from_rotation_y(-0.1 * s) * Quat::from_rotation_z(toe), ankle), Vec3::ONE);
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flora::sheet::{Shot, paint};
    use fas_draw::MeshData;
    const POSES: [Pose; 9] = [Pose::Stand, Pose::Walk, Pose::Sit, Pose::Work, Pose::Wave, Pose::Lie, Pose::Swim, Pose::Helm, Pose::Climb];
    const MAN: Look = Look { female: false, skin: 1, hair: 7, hair_tint: 2, jacket: [242, 184, 26], trousers: 0, beard: false };
    const COATS: [[u8; 3]; 8] = [[242, 184, 26], [190, 60, 50], [60, 110, 160], [90, 130, 80], [230, 225, 210], [120, 80, 140], [40, 120, 120], [220, 120, 50]];
    fn lib() -> Library { let mut l = Library::default(); add(&mut l); l }
    fn things(l: &Library, look: &Look, p: Pose, f: f32, at: Mat4) -> Vec<(MeshData, Mat4, Vec3)> { pose(look, p, f).into_iter().map(|(n, m, c)| (l.mesh(l.get(Name::Body(n))).unwrap().clone(), at * m, c)).collect() }
    fn bounds(l: &Library, look: &Look, p: Pose, f: f32) -> (Vec3, Vec3) {
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for (m, t, _) in things(l, look, p, f, Mat4::IDENTITY) { for v in &m.verts { let q = t.transform_point3(v.pos.into()); lo = lo.min(q); hi = hi.max(q); } }
        (lo, hi)
    }
    #[test]
    fn stands_on_its_feet() {
        let l = lib();
        let (lo, hi) = bounds(&l, &Look { hair: 6, ..MAN }, Pose::Stand, 0.0);
        println!("standing: {lo:?} {hi:?}");
        assert!(lo.y.abs() < 0.012 && (hi.y - 1.72).abs() < 0.025, "{lo:?} {hi:?}");
        for p in [Pose::Stand, Pose::Walk, Pose::Sit, Pose::Work, Pose::Wave, Pose::Helm, Pose::Lie] { for k in 0..24 { for look in [MAN, Look { female: true, hair: 3, ..MAN }] {
            let (lo, hi) = bounds(&l, &look, p, k as f32 * 0.53);
            assert!(lo.y > -0.035 && lo.y < 0.05 && hi.y < 2.1 && hi.x < 1.1 && lo.x > -1.1, "{p:?} {k} {lo:?} {hi:?}");
        } } }
    }
    /// No look and no phase, however foolish, gives a place that is not a place.
    #[test]
    fn never_nonsense() {
        for p in POSES {
            for k in 0..400 { for f in [k as f32 * 0.31, -k as f32 * 7.7, k as f32 * 1e6] {
                let look = Look { female: k % 2 == 0, skin: k as u8, hair: (k * 7) as u8, hair_tint: k as u8, trousers: (k * 3) as u8, beard: k % 3 == 0, ..MAN };
                for (n, m, c) in pose(&look, p, f) { assert!((n as usize) < Part::ALL.len() && m.is_finite() && c.is_finite()); assert!((m.determinant() - 1.0).abs() < 0.2, "{p:?} {}", m.determinant()); }
            } }
            for f in [f32::NAN, f32::INFINITY, f32::MAX] { assert!(pose(&MAN, p, f).iter().all(|x| x.1.is_finite())); }
        }
    }
    /// Between one moment and the next nothing jumps, and a foot on the ground goes back as fast as the walker goes on.
    #[test]
    fn moves_smoothly() {
        for p in POSES { for k in 0..700 {
            let f = k as f32 * 0.02;
            for (x, y) in pose(&MAN, p, f).iter().zip(&pose(&MAN, p, f + 0.02)) { let d = x.1.w_axis.distance(y.1.w_axis); assert!(d < 0.035, "{p:?} at {f}: piece {} went {d}", x.0); }
        } }
        // The left foot, which comes down at PI.
        let ankle = |f: f32| pose(&MAN, Pose::Walk, f).iter().rev().find(|x| x.0 == Part::Boot as u8).unwrap().1.w_axis;
        for k in 0..10 { let f = PI + 0.5 + k as f32 * 0.15; let v = (ankle(f + 0.05).x - ankle(f).x) / 0.05; assert!((v + 1.428 / TAU).abs() < 0.07, "{v} at {f}"); }
    }
    #[test]
    fn light_enough() {
        let t = std::time::Instant::now();
        let l = lib();
        println!("people: made in {:?}", t.elapsed());
        for lod in 0..3 {
            let n: usize = pose(&MAN, Pose::Stand, 0.0).iter().map(|x| l.models[l.get(Name::Body(x.0)).0 as usize].lods[lod].0.triangles()).sum();
            println!("a person: {n} triangles at {lod}");
            assert!(n < [6500, 2500, 1000][lod]);
        }
        for (k, m) in l.models.iter().enumerate() { for (m, _) in &m.lods {
            let inside: f32 = m.indices.chunks_exact(3).map(|t| { let p = |k: usize| Vec3::from(m.verts[t[k] as usize].pos); p(0).dot(p(1).cross(p(2))) / 6.0 }).sum();
            assert!(inside > 0.0, "piece {k} is inside out");
        } }
    }
    /// `cargo test -p fas_models people::tests::sheets -- --ignored`
    #[test]
    #[ignore]
    fn sheets() {
        let l = lib();
        let only = std::env::var("SHEET").unwrap_or_default();
        let want = |n: &str| only.is_empty() || only.split(',').any(|o| o == n);
        let woman = Look { female: true, skin: 4, hair: 4, hair_tint: 0, jacket: [64, 140, 150], trousers: 1, beard: false };
        if want("poses") { let v: Vec<Shot> = POSES.iter().flat_map(|p| [(&MAN, 0.4), (&woman, 2.6)].map(|(look, f)| Shot { yaw: 0.75, ..Shot::new(things(&l, look, *p, f, Mat4::IDENTITY)) })).collect(); paint("poses", &v, 6, 340); }
        if want("walk") { let v: Vec<Shot> = (0..8).map(|k| Shot { yaw: 1.45, pitch: 0.08, size: Some((vec3(0.0, 0.86, 0.0), 0.95)), ..Shot::new(things(&l, &MAN, Pose::Walk, k as f32 * TAU / 8.0, Mat4::IDENTITY)) }).collect(); paint("walk", &v, 4, 400); }
        if want("faces") {
            let v: Vec<Shot> = (0..16u8).map(|k| { let look = Look { female: k >= 8, skin: k % 8, hair: k % 8, hair_tint: (k * 3 + 1) % 7, jacket: COATS[k as usize % 8], trousers: k % 7, beard: k < 8 && k % 3 == 0 }; let s = if k >= 8 { 0.955 } else { 1.0 }; Shot { yaw: if k % 4 == 3 { 2.5 } else { 0.5 }, pitch: 0.08, size: Some((vec3(0.0, 1.5 * s, 0.0), 0.36)), ..Shot::new(things(&l, &look, Pose::Stand, 0.0, Mat4::IDENTITY)) } }).collect();
            paint("faces", &v, 4, 380);
        }
        if want("crowd") {
            let v = (0..9u8).flat_map(|k| { let look = Look { female: k % 2 == 1, skin: (k * 5) % 8, hair: (k * 3) % 8, hair_tint: k % 7, jacket: COATS[k as usize % 5], trousers: k % 7, beard: k % 4 == 0 }; let p = [Pose::Stand, Pose::Walk, Pose::Work, Pose::Wave][k as usize % 4]; things(&l, &look, p, k as f32, Mat4::from_rotation_translation(Quat::from_rotation_y(k as f32 * 0.5 - 2.4), vec3((k % 3) as f32 * 1.2 - 1.2, 0.0, (k as f32 - 4.0) * 0.75))) }).collect();
            paint("crowd", &[Shot { yaw: 0.3, pitch: 0.12, size: Some((vec3(0.0, 0.9, 0.0), 2.6)), ..Shot::new(v) }], 1, 1000);
        }
    }
}
