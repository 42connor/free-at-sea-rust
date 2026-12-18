//! The birds, on the wing; and the Gaunt, which walks the land after dark.
use super::clay::*;
use fas_core::ids::Species;
use fas_draw::{Mat, Model};
use glam::{Mat4, Vec3, vec3};

const INK: Vec3 = Vec3::new(0.012, 0.012, 0.014);

pub fn make(s: Species) -> Option<Model> {
    let white = rgb(0.88, 0.88, 0.86);
    Some(match s {
        // A brown booby: chocolate, cut off sharp at the breast, white below, with a pale bill and yellow feet.
        Species::Booby => { let br = rgb(0.085, 0.05, 0.03); bird(&Bird { long: 0.76, span: 1.5, chord: 0.2, body: &|x, e| if x > 0.12 || e > -0.25 { br } else { white }, over: &|_, _| br, under: &|u, v| if v < 0.16 || v > 0.72 || u > 0.72 { br } else { white }, tail: br, bill: rgb(0.8, 0.72, 0.45), foot: rgb(0.85, 0.7, 0.12), face: rgb(0.45, 0.55, 0.6), wedge: 1.0, beak: 1.0, eye: rgb(0.75, 0.75, 0.6) }) }
        // White, its head washed yellow, its wingtips dipped in ink.
        Species::Gannet => bird(&Bird { long: 0.95, span: 1.8, chord: 0.17, body: &|x, e| if x > 0.2 { mix(white, rgb(0.92, 0.62, 0.22), sm(0.2, 0.3, x) * (0.85 + 0.15 * e)) } else { white }, over: &|u, _| if u > 0.7 { INK } else { white }, under: &|u, _| if u > 0.7 { INK } else { white }, tail: white, bill: rgb(0.5, 0.6, 0.68), foot: INK, face: INK, wedge: 1.0, beak: 1.0, eye: rgb(0.6, 0.75, 0.85) }),
        // A herring gull: grey back and wings, black tips with a white spot, a yellow bill with a red one.
        Species::Gull => { let grey = rgb(0.4, 0.45, 0.5); bird(&Bird { long: 0.6, span: 1.4, chord: 0.25, body: &|x, e| if e > 0.5 && x < 0.14 && x > -0.3 { grey } else { white }, over: &|u, v| if u > 0.93 { white } else if u > 0.76 { INK } else if v > 0.86 { white } else { grey }, under: &|u, _| if u > 0.8 { INK } else { white }, tail: white, bill: rgb(0.95, 0.65, 0.08), foot: rgb(0.85, 0.45, 0.4), face: white, wedge: 0.0, beak: 0.55, eye: rgb(0.9, 0.8, 0.3) }) }
        // A puffin: black above, white below, grey-white cheeks, and the bill a striped wedge.
        Species::Puffin => bird(&Bird { long: 0.3, span: 0.55, chord: 0.2, body: &|x, e| if x > 0.2 && e < 0.45 && e > -0.6 { rgb(0.8, 0.8, 0.78) } else if e > -0.2 || (x > 0.12 && x < 0.2) { INK } else { white }, over: &|_, _| INK, under: &|u, _| if u > 0.5 { INK * 3.0 } else { rgb(0.45, 0.45, 0.47) }, tail: INK, bill: rgb(0.95, 0.45, 0.08), foot: rgb(0.95, 0.4, 0.08), face: rgb(0.25, 0.3, 0.45), wedge: 0.3, beak: 0.55, eye: rgb(0.15, 0.1, 0.1) }),
        // A brown pelican: grey-brown, a white head gone yellow at the crown, and a bill as long as its neck.
        Species::Pelican => { let br = rgb(0.24, 0.2, 0.17); bird(&Bird { long: 1.25, span: 2.1, chord: 0.2, body: &|x, e| if x > 0.2 { mix(white, rgb(0.9, 0.75, 0.3), sm(0.3, 0.36, x) * sm(0.0, 0.6, e)) } else if e < -0.3 { br * 0.5 } else { br }, over: &|u, v| if u > 0.6 || v > 0.6 { br * 0.4 } else { rgb(0.4, 0.38, 0.36) }, under: &|_, _| br * 0.6, tail: br * 0.5, bill: rgb(0.6, 0.52, 0.4), foot: INK, face: rgb(0.7, 0.6, 0.45), wedge: 0.4, beak: 1.4, eye: rgb(0.85, 0.85, 0.7) }) }
        // A wandering albatross: white, on wings longer and narrower than seem possible, black above toward the tips.
        Species::Albatross => bird(&Bird { long: 1.2, span: 3.1, chord: 0.11, body: &|_, _| white, over: &|u, v| if u > 0.3 || v > 0.75 { INK * 1.5 } else { mix(white, INK, sm(0.12, 0.3, u)) }, under: &|u, v| if u > 0.93 || v > 0.94 { INK } else { white }, tail: mix(white, INK, 0.5), bill: rgb(0.9, 0.7, 0.62), foot: rgb(0.8, 0.7, 0.7), face: white, wedge: 0.5, beak: 0.85, eye: INK }),
        // A frigatebird: black, all angle, the tail a long point; the cock carries a red throat.
        Species::Frigatebird => { let bk = rgb(0.02, 0.022, 0.03); bird(&Bird { long: 1.0, span: 2.25, chord: 0.13, body: &|x, e| if x > 0.1 && x < 0.26 && e < -0.35 { rgb(0.75, 0.05, 0.04) } else { bk }, over: &|u, v| if v < 0.3 && u > 0.2 && u < 0.6 { bk * 2.5 } else { bk }, under: &|_, _| bk, tail: bk, bill: rgb(0.45, 0.47, 0.5), foot: INK, face: bk, wedge: 1.0, beak: 0.95, eye: INK }) }
        // A rainbow lorikeet: blue head, red breast, green back and wings, a red bill.
        Species::Parrot => { let green = rgb(0.06, 0.5, 0.1); bird(&Bird { long: 0.3, span: 0.46, chord: 0.3, body: &|x, e| if x > 0.22 { rgb(0.07, 0.12, 0.6) } else if x > 0.17 && e > 0.0 { rgb(0.6, 0.75, 0.1) } else if e < -0.25 && x > 0.0 { rgb(0.9, 0.25, 0.04) } else if e < -0.25 { rgb(0.1, 0.12, 0.5) } else { green }, over: &|_, _| green, under: &|u, v| if v < 0.45 && u < 0.7 { rgb(0.9, 0.3, 0.05) } else if v < 0.6 { rgb(0.9, 0.8, 0.1) } else { green * 0.5 }, tail: green * 0.9, bill: rgb(0.9, 0.25, 0.05), foot: rgb(0.35, 0.35, 0.35), face: rgb(0.07, 0.12, 0.6), wedge: 1.0, beak: 0.4, eye: rgb(0.8, 0.3, 0.1) }) }
        Species::Bat => bat(),
        Species::Gaunt => gaunt(),
        _ => return None,
    })
}

/// A heron on the wing: slate, its neck drawn back, the legs trailing (they are the model's feet).
pub(super) fn heron_flying() -> Model { let slate = rgb(0.2, 0.24, 0.3); bird(&Bird { long: 0.9, span: 1.1, chord: 0.32, body: &|x, _| if x > 0.25 { slate * 1.3 } else { slate }, over: &|u, v| if u > 0.6 || v > 0.6 { slate * 0.5 } else { slate }, under: &|_, _| slate * 0.8, tail: slate * 0.7, bill: rgb(0.8, 0.7, 0.2), foot: rgb(0.6, 0.6, 0.3), face: slate, wedge: 0.4, beak: 1.3, eye: rgb(0.9, 0.8, 0.2) }) }
/// A flying fox: a small furred body with a golden mantle and a fox's face, between wings of black skin on long fingers.
fn bat() -> Model {
    let (fur, gold, skin) = (rgb(0.07, 0.04, 0.03), rgb(0.6, 0.36, 0.1), rgb(0.03, 0.026, 0.03));
    let s = Shape::new(&[[-0.3, 0.02, -0.02, 0.02], [-0.16, 0.07, -0.08, 0.08], [0.08, 0.09, -0.09, 0.09], [0.24, 0.075, -0.06, 0.065], [0.35, 0.078, -0.05, 0.058], [0.44, 0.045, -0.03, 0.036], [0.5, 0.012, -0.01, 0.014]]);
    levels(0.3, |c| {
        c.mat = Mat::Matte;
        let xs = match c.q { 0 => vec![-0.28, -0.16, -0.04, 0.08, 0.2, 0.28, 0.35, 0.42, 0.47], 1 => vec![-0.25, -0.05, 0.15, 0.33, 0.45], _ => vec![-0.2, 0.1, 0.38] };
        c.hull(&s, &xs, &[], &[c.n(6, 3, 2)], (-0.31, 0.503), &|x, e| if x > 0.1 && x < 0.3 && e > -0.3 { gold } else { fur });
        // The wings: arm and fingers in front, the skin scalloped between the finger ends behind.
        let o = [[0.2, 0.0], [0.3, 0.45], [0.36, 0.85], [0.22, 1.3], [0.04, 1.66], [-0.1, 1.3], [-0.04, 1.08], [-0.3, 0.92], [-0.2, 0.7], [-0.44, 0.5], [-0.32, 0.3], [-0.46, 0.06], [-0.42, 0.0]];
        c.flipper(vec3(0.04, 0.03, 0.05), 0.0, -0.08, &o, Foil { cup: -0.06, sink: 0.03, ..Foil::new(c.n(10, 5, 3), c.n(4, 2, 1), 0.012) }, &|u, v, _| skin * (1.0 + 1.5 * sm(0.3, 0.0, v) * sm(0.9, 0.3, u)));
        if c.q < 2 {
            c.both(|c| { c.spike(vec3(0.36, 0.07, 0.035), vec3(0.34, 0.16, 0.06), 0.022, 4, fur); c.limb(&[vec3(-0.24, -0.02, 0.03), vec3(-0.4, -0.03, 0.05)], 3, 0.012, 0.008, skin); });
            c.blob(vec3(0.5, 0.0, 0.0), Vec3::splat(0.014), 3, 5, &|_| INK);
        }
        c.eyes(&s, 0.42, 0.35, 0.011, 6, rgb(0.35, 0.2, 0.08));
    })
}

struct Bird<'a> { long: f32, span: f32, chord: f32, body: &'a dyn Fn(f32, f32) -> Vec3, over: &'a dyn Fn(f32, f32) -> Vec3, under: &'a dyn Fn(f32, f32) -> Vec3, tail: Vec3, bill: Vec3, foot: Vec3, face: Vec3, /// 1 a pointed tail, 0 a fan.
    wedge: f32, beak: f32, eye: Vec3 }
fn bird(b: &Bird) -> Model {
    levels(b.long, |c| {
        let nose = 0.5 - 0.13 * b.beak;
        let s = Shape::new(&[[-0.34, 0.02, -0.012, 0.016], [-0.24, 0.044, -0.042, 0.048], [-0.08, 0.068, -0.082, 0.078], [0.06, 0.072, -0.088, 0.082], [0.17, 0.064, -0.058, 0.06], [0.24, 0.062, -0.034, 0.044], [0.3, 0.064, -0.024, 0.042], [nose - 0.035, 0.054, -0.014, 0.034], [nose, 0.03, 0.008, 0.016]]);
        let xs = match c.q { 0 => { let mut v = even(-0.33, 0.2, 9); v.extend(even(0.235, nose - 0.008, 4)); v } 1 => vec![-0.3, -0.12, 0.08, 0.2, 0.32], _ => vec![-0.2, 0.06, 0.3] };
        c.hull(&s, &xs, &[&|_| -0.25, &|_| 0.5], &c.n([2, 2, 2], [1, 1, 1], [1, 1, 0])[..c.n(3, 3, 2)], (-0.35, nose), b.body);
        // The bill: a dagger, or a gull's with a hook to it.
        let y = 0.02; let hook = (1.0 - b.beak) * 0.016; c.tube(&[vec3(nose - 0.035, y + 0.002, 0.0), vec3(nose + 0.06 * b.beak, y, 0.0), vec3(0.485, y - 0.004, 0.0), vec3(0.5, y - 0.008 - hook, 0.0)], c.n(6, 4, 3), &|t| 0.0215 * (1.0 - 0.82 * t) + 0.004 * (1.0 - b.beak) * sm(0.3, 0.6, t), &|t, a| if b.beak < 0.8 && t > 0.55 && (0.3..0.7).contains(&a) { rgb(0.8, 0.06, 0.03) } else if t < 0.2 { b.face } else { b.bill });
        // The wings: arm forward to the wrist, hand swept back to a point.
        let half = b.span / b.long * 0.5 - 0.05; let ch = b.chord; let o = [[ch * 0.55, 0.0], [ch * 0.66, half * 0.16], [ch * 0.86, half * 0.36], [ch * 0.84, half * 0.45], [ch * 0.55, half * 0.62], [ch * 0.1, half * 0.82], [-ch * 0.42, half * 0.97], [-ch * 0.55, half], [-ch * 0.5, half * 0.86], [-ch * 0.36, half * 0.66], [-ch * 0.3, half * 0.48], [-ch * 0.48, half * 0.3], [-ch * 0.55, half * 0.12], [-ch * 0.5, 0.0]];
        let f = Foil { cup: 0.05, curl: 0.0, sink: 0.05, ..Foil::new(c.n(12, 6, 3), c.n(5, 3, 1), 0.028) };
        c.flipper(vec3(0.06, 0.045, 0.045), 0.0, -0.1, &o, Foil { cup: -0.05, ..f }, &|u, v, top| if top { (b.over)(u, v) } else { (b.under)(u, v) });
        // The tail.
        let t = b.wedge; let (a, z) = (0.03, 0.5); let hw = 0.075 + 0.03 * (1.0 - t);
        c.flipper(vec3(0.0, 0.004, 0.0), 0.0, 0.0, &[[-0.24, 0.0], [-0.28, a], [-z + 0.12 * t + 0.02, hw * (1.0 - 0.4 * t)], [-z + 0.1 * t, hw * (1.0 - 0.42 * t)], [-z + 0.01, hw * 0.3], [-z, 0.0]], Foil { sink: 0.0, ..Foil::new(c.n(3, 2, 1), c.n(2, 1, 1), 0.014) }, &|_, _, _| b.tail);
        if c.q < 2 { c.both(|c| { c.limb(&[vec3(-0.18, -0.045, 0.028), vec3(-0.3, -0.03, 0.028)], 3, 0.009, 0.007, b.foot); c.spike(vec3(-0.29, -0.03, 0.028), vec3(-0.39, -0.024, 0.032), 0.017, 4, b.foot); }); }
        if c.q == 0 && b.beak > 0.8 { c.mark(&s, nose - 0.028, 0.15, 0.022, 0.016, 0.0, 7, b.face); }
        c.eyes(&s, nose - 0.045, 0.35, 0.0095, 7, b.eye);
    })
}

/// What stands at the tree line. Near four metres of it: starved, the arms a joint too long and hanging past the knees,
/// the head hung forward on a neck that should not hold it, cocked to one side. Round pale eyes, lit from within; no mouth
/// where one should be. Moss has taken its back.
fn gaunt() -> Model {
    let (hide, shade, pale, moss) = (rgb(0.02, 0.024, 0.032), rgb(0.009, 0.011, 0.015), rgb(0.17, 0.18, 0.19), rgb(0.035, 0.06, 0.025));
    levels(3.9, |c| {
        c.mat = Mat::Matte;
        let lerp3 = |a: Vec3, b: Vec3, t: f32| a + (b - a) * t;
        let k = c.n(8, 5, 4);
        // Legs: too long below the knee, and bent the way a dog's are.
        for (side, step) in [(1.0f32, 0.03f32), (-1.0, -0.045)] {
            let (hip, knee, hock, foot) = (vec3(0.0, 0.5, 0.048 * side), vec3(0.062 + step * 0.6, 0.315, 0.066 * side), vec3(-0.035 + step, 0.105, 0.064 * side), vec3(0.01 + step, 0.018, 0.066 * side));
            c.blob(hip + vec3(0.002, 0.004, -0.004 * side), vec3(0.031, 0.034, 0.031), c.n(6, 4, 2), k, &|_| hide); c.tube(&[hip, lerp3(hip, knee, 0.4), lerp3(hip, knee, 0.88), knee, lerp3(knee, hock, 0.16), lerp3(knee, hock, 0.4), lerp3(knee, hock, 0.9), hock, foot], k, &|t| curve(&[[0.0, 0.03], [0.125, 0.027], [0.25, 0.016], [0.375, 0.0205], [0.5, 0.0145], [0.625, 0.0155], [0.75, 0.0095], [0.875, 0.0135], [1.0, 0.0125]], t), &|t, _| mix(hide, pale, sm(0.45, 1.0, t) * 0.7));
            for a in [-0.5f32, 0.0, 0.45] { let d = vec3(a.cos(), 0.0, a.sin()); if c.q < 2 { c.tube(&[foot - d * 0.005, foot + d * 0.035 + Vec3::Y * 0.006, foot + d * 0.068 - Vec3::Y * 0.009, foot + d * 0.085 - Vec3::Y * 0.018], c.n(5, 4, 3), &|t| 0.0085 * (1.0 - 0.75 * t), &|_, _| pale * 0.7); } }
            if c.q == 2 { c.spike(foot, foot + vec3(0.08, -0.016, 0.0), 0.016, 3, pale * 0.7); }
        }
        // The trunk, hunched: hollow at the belly, a cage of ribs, the shoulders up about the neck.
        let spine = [vec3(-0.005, 0.47, 0.0), vec3(-0.012, 0.51, 0.0), vec3(-0.022, 0.56, 0.0), vec3(-0.03, 0.61, 0.0), vec3(-0.026, 0.66, 0.0), vec3(-0.008, 0.715, 0.0), vec3(0.028, 0.765, 0.0), vec3(0.06, 0.795, 0.0)];
        let (dep, wid) = ([0.026f32, 0.04, 0.028, 0.032, 0.05, 0.056, 0.042, 0.02], [0.034f32, 0.058, 0.036, 0.042, 0.066, 0.084, 0.072, 0.026]);
        let n = c.n(16, 10, 6); let fine = c.n(3, 1, 1); let rows: Vec<(Vec3, f32, f32, Vec3)> = (0..=7 * fine).map(|i| { let t = i as f32 / fine as f32; let j = (t as usize).min(6); let f = t - j as f32; let e = f * f * (3.0 - 2.0 * f); (lerp3(spine[j], spine[j + 1], f), dep[j] + (dep[j + 1] - dep[j]) * e, wid[j] + (wid[j + 1] - wid[j]) * e, (spine[(j + 1).min(7)] - spine[j]).normalize()) }).collect();
        let mut p = vec![vec![rows[0].0 - Vec3::Y * 0.02; n]]; p.extend(rows.iter().map(|(m, d, w, up)| { let fwd = vec3(up.y, -up.x, 0.0); (0..n).map(|k| { let (s, co) = (k as f32 / n as f32 * std::f32::consts::TAU).sin_cos(); *m + fwd * co * *d * if co > 0.0 { 1.1 } else { 0.8 } - Vec3::Z * s * *w }).collect() })); p.push(vec![rows[rows.len() - 1].0 + vec3(0.01, 0.01, 0.0); n]);
        c.grid(&p, true, false, &|r, k| { let a = k / n as f32 * std::f32::consts::TAU; mix(hide, shade, sm(0.2, 0.9, a.cos()) * sm(2.0, 5.0, r)) });
        if c.q < 2 {
            for i in 0..c.n(6, 3, 0) { let y = 0.625 + i as f32 * c.n(0.0195, 0.038, 0.1); let t = (y - 0.61) / 0.12; let (mx, d, w) = (-0.03 + 0.026 * t * t, 0.043 + 0.017 * t.min(1.0), 0.049 + 0.036 * t.min(1.0)); c.both(|c| { let arc: Vec<Vec3> = (0..=5).map(|j| { let a = 0.22 + 1.9 * j as f32 / 5.0; vec3(mx + a.cos() * d * 1.1, y - 0.03 * a.cos(), a.sin() * w * 1.05) }).collect(); c.tube(&arc, 4, &|t| 0.0052 * (0.5 + (t * 3.1).sin().max(0.0) * 0.6), &|_, _| pale * 0.55); }); }
            // The knobs of its spine, and the moss hanging off them.
            for i in 0..c.n(9, 5, 0) { let t = 1.0 + i as f32 * c.n(0.68, 1.2, 1.0); let j = (t as usize).min(6); let f = t - j as f32; let m = lerp3(spine[j], spine[j + 1], f); let d = dep[j] + (dep[j + 1] - dep[j]) * f; let back = vec3(-0.95, 0.3, 0.0); c.spike(m + back * d * 0.6, m + back * (d + 0.026), 0.013, 4, pale * 0.5); if c.q == 0 { for s in 0..4 { let z = (hash(i * 5 + s) - 0.5) * 0.09; let a = m + vec3(-d * 0.75, 0.005, z); let l = 0.05 + 0.1 * hash(i * 7 + s); c.sway = Some((a.y, a.y - l, 0.12)); c.of(Mat::Weed, |c| c.tube(&[a, a + vec3(-0.018, -l * 0.35, 0.0), a + vec3(-0.012, -l, z * 0.1)], 3, &|t| 0.0065 * (1.0 - 0.8 * t), &|t, _| moss * (1.2 - 0.5 * t))); c.sway = None; } } }
        }
        // Arms: shoulder, elbow, and a wrist that comes below the knee; fingers as long as a forearm should be.
        for (side, lift) in [(1.0f32, 0.0f32), (-1.0, 0.03)] {
            let (sh, el, wr) = (vec3(0.0, 0.742, 0.088 * side), vec3(-0.05 + lift, 0.51, 0.128 * side), vec3(0.06 + lift * 1.5, 0.27 + lift, 0.118 * side));
            c.blob(sh + vec3(0.0, 0.006, -0.006 * side), vec3(0.025, 0.027, 0.026), c.n(6, 4, 2), k, &|_| hide); c.tube(&[sh + vec3(0.0, 0.004, -0.02 * side), sh, lerp3(sh, el, 0.35), lerp3(sh, el, 0.9), el, lerp3(el, wr, 0.12), lerp3(el, wr, 0.4), lerp3(el, wr, 0.93), wr], k, &|t| curve(&[[0.0, 0.016], [0.125, 0.024], [0.25, 0.0145], [0.375, 0.0105], [0.5, 0.0155], [0.625, 0.0115], [0.75, 0.0115], [0.875, 0.0075], [1.0, 0.0105]], t), &|t, _| mix(hide, pale, sm(0.5, 1.0, t) * 0.85));
            let hand = wr + vec3(0.012, -0.03, 0.0); c.tube(&[wr, hand, hand + vec3(0.004, -0.014, 0.0)], k, &|t| 0.0105 + 0.006 * t, &|_, _| pale * 0.85);
            for i in 0..c.n(4, 4, 2) { let z = (i as f32 - 1.5) * 0.0095; let l = [0.1, 0.125, 0.12, 0.095][i as usize]; let a = hand + vec3(0.004, -0.01, z); let b = a + vec3(0.02 + 0.004 * i as f32, -l * 0.5, z * 1.6); let e = b + vec3(-0.004, -l * 0.42, z * 0.7); c.tube(&[a, a.lerp(b, 0.85), b, b.lerp(e, 0.6), e], c.n(5, 4, 3), &|t| [0.0058, 0.0046, 0.006, 0.004, 0.0009][((t * 4.0).round() as usize).min(4)], &|t, _| if t > 0.8 { INK } else { pale }); }
            if c.q < 2 { let a = hand + vec3(0.01, 0.006, -0.01 * side); c.tube(&[a, a + vec3(0.034, -0.026, -0.012 * side), a + vec3(0.046, -0.068, -0.016 * side)], 4, &|t| 0.006 * (1.0 - 0.8 * t), &|t, _| if t > 0.7 { INK } else { pale }); }
        }
        // The neck, reaching out and down before it comes up; the head a long smooth skull, on one side.
        c.tube(&[vec3(0.035, 0.765, 0.0), vec3(0.068, 0.8, 0.0), vec3(0.092, 0.838, 0.004), vec3(0.112, 0.87, 0.008)], k, &|t| 0.024 - 0.009 * sm(0.0, 0.6, t), &|_, _| hide);
        c.within(Mat4::from_translation(vec3(0.125, 0.9, 0.012)) * Mat4::from_rotation_x(0.3) * Mat4::from_rotation_z(-0.2), |c| {
            let s = Shape::new(&[[-0.078, 0.03, -0.004, 0.018], [-0.06, 0.054, -0.026, 0.038], [-0.02, 0.07, -0.042, 0.051], [0.02, 0.064, -0.052, 0.05], [0.045, 0.046, -0.072, 0.041], [0.062, 0.018, -0.086, 0.029], [0.072, -0.02, -0.082, 0.017]]);
            c.hull(&s, &match c.q { 0 => spread(-0.077, 0.071, 12), 1 => vec![-0.065, -0.03, 0.02, 0.06], _ => vec![-0.06, 0.02, 0.06] }, &[], &[c.n(8, 4, 2)], (-0.082, 0.074), &|x, e| mix(hide, pale, 0.5 * sm(0.0, 0.07, x) * sm(0.9, -0.4, e)));
            // Sockets, and the eyes in them: level, round, and never shut.
            let m = c.n(14, 9, 6); c.both(|c| { let (p, o) = (vec3(0.048, 0.012, 0.0235), vec3(0.9, 0.06, 0.42).normalize()); if c.q < 2 { c.dome(p, o, m, &[(0.0, 0.0065), (0.0225, 0.0065), (0.027, -0.014)], &[INK * 0.3, INK * 0.3]); } c.of(Mat::Glow, |c| c.dome(p + o * 0.0068, o, m, &[(0.0, 0.0055), (0.012, 0.004), (0.0185, 0.0)], &[rgb(1.0, 0.94, 0.82), rgb(0.85, 0.7, 0.5)])); });
            // Where its mouth was: skin drawn over, in creases.
            if c.q == 0 { for i in 0..7 { let z = (i as f32 - 3.0) * 0.0062; let x = 0.0725 - 18.0 * z * z; c.ribbon(&[(vec3(x - 0.002, -0.034, z), Vec3::X), (vec3(x + 0.001, -0.05, z * 1.08), Vec3::X), (vec3(x - 0.004, -0.066, z), Vec3::X)], 0.0034, shade); } }
            // What might be ears, or horn, broken short.
            if c.q < 2 { for (z, l) in [(1.0f32, 0.075f32), (-1.0, 0.035)] { c.tube(&[vec3(-0.035, 0.045, 0.034 * z), vec3(-0.06, 0.045 + l * 0.6, 0.05 * z), vec3(-0.05, 0.045 + l, 0.066 * z), vec3(-0.03, 0.05 + l * 1.35, 0.064 * z)], 5, &|t| 0.009 * (1.0 - 0.85 * t), &|_, _| pale * 0.45); } }
        });
    })
}
