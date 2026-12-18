//! Tools, and the hand that holds them: the grip at the origin, pointing along +x, up +y.
use super::*;
pub(super) fn draw(p: &mut P, t: Tool) {
    match t {
        Tool::Hand => hand(p), Tool::Knife => knife(p), Tool::Spear => spear(p), Tool::Net => net(p), Tool::Telescope => telescope(p), Tool::Torch => torch(p),
        Tool::Lamp => lantern(p), Tool::Shovel => shovel(p), Tool::Pick | Tool::Axe => pick(p), Tool::Drill => drill(p), Tool::Dredge => dredge(p), Tool::Horn => horn(p),
        Tool::Bow | Tool::Crossbow => crate::arms::held(p, t),
    }
}
const STEEL: u32 = 0xCBD4D8;
/// A round bar along x, through radii at stations.
fn turned(p: &mut P, line: &[(f32, f32)], sides: u32, i: Ink) { p.at(Mat4::from_rotation_z(-PI / 2.0), |p| p.lathe(line, sides, i)); }
/// Cord bound round a bar along x.
fn bound(p: &mut P, x0: f32, x1: f32, r: f32, n: usize, i: Ink) { p.at(Mat4::from_rotation_z(-PI / 2.0), |p| for k in 0..if p.lod == 0 { n } else { 2 } { let x = x0 + (x1 - x0) * k as f32 / (n - 1).max(1) as f32; if p.lod == 0 { p.hoop(vec3(0.0, x, 0.0), r, (x1 - x0) / n as f32 * 0.56, 8, i.tone(grain(k, 0.88, 1.06))); } else if k == 0 { p.lathe(&[(r * 1.1, x0), (r * 1.1, x1)], 8, i); } }); }
/// A fist round a bar along x: the palm below and behind it, fingers over, thumb along; then the wrist, and a rolled sleeve.
/// The skin is near white, to take a tint; the sleeve is dark enough to keep its own.
pub(super) fn hand(p: &mut P) {
    let i = wood(0xFFF1E6);
    let s = if p.lod == 0 { 10 } else { 7 };
    // The palm, on the right of the bar.
    p.at(put(vec3(-0.014, -0.012, 0.034)) * Mat4::from_scale(vec3(0.05, 0.042, 0.025)), |p| p.keep(|p| p.ball(Vec3::ZERO, Vec3::ONE, 7, s, i)));
    for k in 0..4 {
        let x = 0.033 - 0.0225 * k as f32;
        let r = [0.0118, 0.0125, 0.012, 0.0102][k];
        // Knuckle, over the top, round, and back in under.
        p.keep(|p| p.tube(&[vec3(x - 0.006, 0.014, 0.04), vec3(x, 0.034, 0.018), vec3(x + 0.001, 0.034, -0.012), vec3(x + 0.002, 0.008, -0.034), vec3(x + 0.001, -0.016, -0.027), vec3(x, -0.026, -0.008)], if p.lod == 0 { 7 } else { 5 }, |t| r * (1.06 - 0.22 * t), i.tone(1.0 - 0.025 * k as f32)));
        p.near(|p| p.ball(vec3(x - 0.004, 0.026, 0.031), vec3(r * 1.12, r, r * 1.05), 4, 7, i));
    }
    p.keep(|p| p.tube(&[vec3(-0.028, 0.0, 0.048), vec3(0.008, 0.016, 0.052), vec3(0.04, 0.03, 0.036), vec3(0.062, 0.034, 0.018)], if p.lod == 0 { 7 } else { 5 }, |t| 0.0155 - 0.004 * t, i));
    p.near(|p| p.at(put(vec3(0.061, 0.042, 0.019)) * Mat4::from_rotation_z(0.1), |p| p.ball(Vec3::ZERO, vec3(0.009, 0.0035, 0.007), 4, 6, Ink::sheen(0xFFF8F2))));
    // Wrist and forearm go back, down and to the right, out of the picture.
    let (a, b) = (vec3(-0.026, -0.008, 0.034), vec3(-0.46, -0.21, 0.1));
    p.keep(|p| p.tube(&[a, a.lerp(b, 0.22), a.lerp(b, 0.6), b], s, |t| 0.0275 + 0.018 * t.max(0.0), i));
    let d = (b - a).normalize();
    let at = Mat4::from_rotation_translation(glam::Quat::from_rotation_arc(Vec3::Y, d), a.lerp(b, 0.5));
    p.at(at, |p| { let c0 = cloth(0x4E7C94); p.lathe(&[(0.043, 0.0), (0.054, 0.004), (0.056, 0.03), (0.052, 0.038), (0.057, 0.046), (0.062, 0.27)], s, c0); p.near(|p| p.hoop_of(vec3(0.0, 0.018, 0.0), 0.0545, 0.004, 0.012, 14, 4, c0.tone(1.25))); });
    // A cord with a bead, for luck.
    p.near(|p| p.at(Mat4::from_rotation_translation(glam::Quat::from_rotation_arc(Vec3::Y, d), a.lerp(b, 0.16)), |p| { p.hoop(Vec3::ZERO, 0.0315, 0.0035, 14, wood(0xB5532F)); p.ball(vec3(0.0, 0.0, 0.034), Vec3::splat(0.007), 4, 7, Ink::sheen(0x2F8F95)); }));
}
fn knife(p: &mut P) {
    turned(p, &[(0.014, -0.085), (0.019, -0.07), (0.016, -0.02), (0.0185, 0.03), (0.0155, 0.07)], 10, wood(0xA9683C));
    bound(p, -0.05, 0.03, 0.018, 7, wood(0x3F5B66));
    p.block(vec3(0.078, 0.0, 0.0), vec3(0.016, 0.068, 0.034), 0.005, Ink::metal(c::BRASS));
    // The blade: a belly below, a clipped point, a bright edge.
    let i = Ink::metal(STEEL);
    let st = [(0.084, 0.018, -0.02), (0.2, 0.021, -0.026), (0.29, 0.016, -0.022), (0.35, 0.004, -0.008), (0.372, -0.001, -0.007)];
    let ring = |(x, t, b): (f32, f32, f32)| vec![vec3(x, t, -0.0035), vec3(x, t, 0.0035), vec3(x, b * 0.35, 0.005), vec3(x, b, 0.0), vec3(x, b * 0.35, -0.005)];
    p.skinned(&st.map(ring), |_, e| if e == 2 || e == 3 { i.tone(1.2) } else { i.tone(0.84) });
    p.near(|p| for x in [-0.035, 0.045] { p.nail(vec3(x, 0.0, 0.0195), Vec3::Z, 0.005, Ink::metal(c::BRASS)); });
    p.ball(vec3(-0.09, 0.0, 0.0), vec3(0.014, 0.019, 0.019), 5, 8, Ink::metal(c::BRASS));
}
fn spear(p: &mut P) {
    turned(p, &[(0.012, -0.67), (0.016, -0.64), (0.0165, 0.4), (0.014, 0.98)], 8, wood(0xC08A52));
    bound(p, -0.08, 0.08, 0.0165, 9, wood(c::ROPE));
    bound(p, 0.9, 1.0, 0.0145, 6, wood(0xD9583F));
    // A leaf of steel with barbs.
    let i = Ink::metal(STEEL);
    let ring = |x: f32, w: f32, t: f32| vec![vec3(x, w, 0.0), vec3(x, 0.0, t), vec3(x, -w, 0.0), vec3(x, 0.0, -t)];
    p.skinned(&[ring(0.97, 0.012, 0.012), ring(1.05, 0.014, 0.011), ring(1.1, 0.038, 0.01), ring(1.18, 0.028, 0.009), ring(1.3, 0.001, 0.001)], |k, e| if k < 1 { i.tone(0.75) } else if e % 2 == 0 { i.tone(1.14) } else { i.tone(0.86) });
    p.both(|p, s| p.skinned(&[vec![vec3(1.12, s * 0.02, 0.006), vec3(1.12, s * 0.03, 0.0), vec3(1.12, s * 0.02, -0.006)], vec![vec3(1.045, s * 0.05, 0.002), vec3(1.045, s * 0.054, 0.0), vec3(1.045, s * 0.05, -0.002)]], |_, _| i.tone(0.92)));
    p.keep(|p| p.hoop(vec3(-0.6, 0.0, 0.026), 0.016, 0.003, 10, Ink::metal(c::BRASS)));
    p.near(|p| { p.tube(&[vec3(-0.6, -0.01, 0.035), vec3(-0.5, -0.1, 0.045), vec3(-0.34, -0.12, 0.04), vec3(-0.16, -0.04, 0.026), vec3(-0.08, 0.0, 0.018)], 4, |_| 0.004, wood(c::ROPE)); });
}
/// A cast net gathered in the fist, hanging, its leads below.
fn net(p: &mut P) {
    let i = wood(0x67ADA2);
    let n = if p.lod == 0 { 11 } else { 6 };
    p.lathe_at(vec3(0.0, -0.46, 0.0), &[(0.085, 0.0), (0.12, 0.05), (0.1, 0.17), (0.05, 0.34), (0.022, 0.43), (0.024, 0.475), (0.012, 0.495)], if p.lod == 0 { 11 } else { 7 }, i.tone(0.62));
    for k in 0..n {
        let d = around(k, n, 1.0);
        let e = around(k + 1, n, 1.0);
        let pt = |d: Vec3, r: f32, y: f32| d * r + Vec3::Y * y;
        p.keep(|p| {
            p.tube(&[pt(d, 0.028, 0.03), pt(d, 0.058, -0.12), pt(d, 0.112, -0.3), pt(d, 0.135, -0.42)], 4, |_| 0.006, i.tone(1.1));
            if p.lod == 0 { for (r, y, r2, y2) in [(0.05, -0.1, 0.082, -0.18), (0.082, -0.18, 0.108, -0.27), (0.108, -0.27, 0.131, -0.36)] { p.rod(pt(d, r, y), pt(e, r2, y2), 0.0045, 0.0045, 4, i); p.rod(pt(e, r, y), pt(d, r2, y2), 0.0045, 0.0045, 4, i.tone(0.9)); } }
        });
        p.rod(pt(d, 0.135, -0.41), pt(d, 0.135, -0.46), 0.013, 0.015, 6, Ink::metal(0x8C979E));
    }
    p.hoop(vec3(0.0, -0.415, 0.0), 0.134, 0.008, n as u32 * 2, wood(c::ROPE));
    p.hoop(vec3(0.0, -0.05, 0.0), 0.033, 0.009, 10, wood(0xE8703F));
    p.near(|p| p.tube(&[vec3(0.02, 0.03, 0.0), vec3(0.09, 0.0, 0.03), vec3(0.12, -0.12, 0.06), vec3(0.09, -0.24, 0.08)], 5, |_| 0.007, wood(c::ROPE)));
}
fn telescope(p: &mut P) {
    let (brass, skin) = (Ink::metal(0xDDA944), wood(0x8A4E33));
    turned(p, &[(0.026, -0.28), (0.031, -0.272), (0.031, -0.255), (0.021, -0.24), (0.021, -0.06), (0.026, -0.055), (0.026, -0.035)], 14, brass);
    turned(p, &[(0.028, -0.05), (0.028, 0.18)], 14, skin);
    turned(p, &[(0.0315, -0.052), (0.0315, -0.034)], 14, brass);
    turned(p, &[(0.0325, 0.165), (0.0365, 0.18), (0.0365, 0.2)], 14, brass);
    turned(p, &[(0.0345, 0.19), (0.0345, 0.45)], 14, skin.tone(1.08));
    turned(p, &[(0.037, 0.44), (0.043, 0.455), (0.043, 0.5), (0.039, 0.51)], 14, brass);
    p.keep(|p| { turned(p, &[(0.034, 0.5), (0.034, 0.513)], 14, glass(0xA8DCE6)); turned(p, &[(0.016, -0.284), (0.016, -0.27)], 10, glass(0x2F4650)); });
    p.near(|p| { for x in [0.22, 0.42] { turned(p, &[(0.0362, x), (0.0362, x + 0.01)], 14, brass); } for k in 0..7 { p.block(vec3(-0.01 + 0.025 * k as f32, -0.0285, 0.0), vec3(0.016, 0.004, 0.004), 0.0, wood(0xE9D6B0)); } });
}
fn torch(p: &mut P) {
    turned(p, &[(0.015, -0.4), (0.019, -0.37), (0.018, 0.1), (0.024, 0.3)], 8, wood(0x9A6B42));
    bound(p, -0.07, 0.07, 0.019, 8, wood(c::ROPE));
    // Rag soaked in pitch, in an iron basket, its heart alight when it is lit.
    p.at(put(vec3(0.35, 0.0, 0.0)) * Mat4::from_rotation_z(-PI / 2.0), |p| p.lump(Vec3::ZERO, vec3(0.046, 0.085, 0.046), 5, 8, 0.12, 4, cloth(0x5C4636)));
    p.keep(|p| for k in 0..4 { let d = spin(45.0).transform_vector3(around(k, 4, 1.0)); let d = vec3(0.0, d.x, d.z); p.tube(&[d * 0.022 + Vec3::X * 0.26, d * 0.054 + Vec3::X * 0.32, d * 0.058 + Vec3::X * 0.39, d * 0.066 + Vec3::X * 0.44], 4, |_| 0.0055, Ink::metal(0x4A5157)); });
    p.at(Mat4::from_rotation_z(-PI / 2.0), |p| { p.hoop(vec3(0.0, 0.27, 0.0), 0.026, 0.006, 10, Ink::metal(0x4A5157)); p.hoop(vec3(0.0, 0.385, 0.0), 0.058, 0.0055, 12, Ink::metal(0x4A5157)); });
    p.near(|p| for k in 0..3 { p.at(Mat4::from_rotation_z(-PI / 2.0), |p| p.hoop(vec3(0.0, 0.31 + 0.028 * k as f32, 0.0), 0.044, 0.008, 9, cloth(if k == 1 { 0x8A6A4C } else { 0x6E5440 }))); });
}
fn lantern(p: &mut P) {
    // Hung from its bail, plumb under the grip; the light about 0.15 down.
    let i = wood(0xC9503A);
    let iron = Ink::metal(0x59636A);
    p.keep(|p| p.tube(&[vec3(0.0, -0.075, 0.062), vec3(0.0, -0.03, 0.058), vec3(0.0, -0.002, 0.03), vec3(0.0, 0.0, 0.0), vec3(0.0, -0.002, -0.03), vec3(0.0, -0.03, -0.058), vec3(0.0, -0.075, -0.062)], 5, |_| 0.0045, iron));
    p.at(Mat4::from_rotation_x(PI / 2.0), |p| p.lathe_at(vec3(0.0, -0.028, 0.0), &[(0.0095, 0.0), (0.011, 0.012), (0.011, 0.044), (0.0095, 0.056)], 8, wood(0x9A6B42)));
    p.lathe_at(vec3(0.0, -0.27, 0.0), &[(0.07, 0.0), (0.074, 0.01), (0.074, 0.05), (0.05, 0.072), (0.04, 0.08)], 12, i);
    p.keep(|p| { p.lathe_at(vec3(0.0, -0.192, 0.0), &[(0.036, 0.0), (0.048, 0.03), (0.046, 0.06), (0.034, 0.09)], 12, glass(0xF6EBCB)); p.lathe_at(vec3(0.0, -0.188, 0.0), &[(0.016, 0.0), (0.021, 0.026), (0.009, 0.056), (0.0, 0.075)], 8, lamp(0xFFD27A)); });
    p.lathe_at(vec3(0.0, -0.104, 0.0), &[(0.05, 0.0), (0.054, 0.008), (0.032, 0.03), (0.032, 0.044), (0.04, 0.048), (0.016, 0.064)], 12, i);
    p.keep(|p| for k in 0..4 { let d = around(k, 4, 1.0); p.tube(&[d * 0.058 + Vec3::Y * -0.215, d * 0.064 + Vec3::Y * -0.15, d * 0.05 + Vec3::Y * -0.095], 4, |_| 0.004, iron); });
    p.keep(|p| p.hoop(vec3(0.0, -0.15, 0.0), 0.0625, 0.0035, 14, iron));
    p.near(|p| { p.drum(vec3(0.05, -0.222, 0.0), 0.011, 0.018, 7, Ink::metal(c::BRASS)); p.rod(vec3(0.03, -0.196, 0.028), vec3(0.062, -0.196, 0.056), 0.003, 0.003, 4, iron); });
}
fn shovel(p: &mut P) {
    let i = wood(0xC08A52);
    turned(p, &[(0.0165, -0.36), (0.017, 0.1), (0.018, 0.5)], 8, i);
    p.keep(|p| { p.tube(&[vec3(-0.35, 0.0, 0.0), vec3(-0.39, 0.0, 0.045), vec3(-0.46, 0.0, 0.056)], 6, |_| 0.011, i.tone(0.86)); p.tube(&[vec3(-0.35, 0.0, 0.0), vec3(-0.39, 0.0, -0.045), vec3(-0.46, 0.0, -0.056)], 6, |_| 0.011, i.tone(0.86)); p.rod(vec3(-0.46, 0.0, -0.068), vec3(-0.46, 0.0, 0.068), 0.0155, 0.0155, 8, wood(0xD9583F)); });
    let s = Ink::metal(STEEL);
    turned(p, &[(0.022, 0.4), (0.024, 0.41), (0.022, 0.56)], 8, s.tone(0.76));
    // The pan: dished, shouldered, drawn to a point.
    let n = if p.lod == 0 { 6 } else { 4 };
    let row = |x: f32, w: f32, dip: f32| (0..=n).map(|k| { let t = k as f32 / n as f32 * 2.0 - 1.0; vec3(x, -0.02 - dip * (1.0 - t * t), -t * w) }).collect::<Vec<_>>();
    p.keep(|p| p.sheet(&[row(0.53, 0.09, 0.0), row(0.55, 0.108, 0.02), row(0.68, 0.112, 0.034), row(0.77, 0.092, 0.03), row(0.83, 0.045, 0.014), row(0.855, 0.012, 0.0)], Vec3::Y, 0.007, |k| s.tone(if k == 0 || k == n - 1 { 1.1 } else { 0.94 })));
    p.keep(|p| p.rod(vec3(0.54, -0.02, 0.0), vec3(0.67, -0.044, 0.0), 0.018, 0.007, 7, s.tone(0.76)));
    p.near(|p| for x in [0.45, 0.5] { p.nail(vec3(x, 0.0245, 0.0), Vec3::Y, 0.006, Ink::metal(c::DARK)); });
}
fn pick(p: &mut P) {
    turned(p, &[(0.022, -0.3), (0.018, -0.26), (0.0175, 0.3), (0.023, 0.56)], 8, wood(0xB98450));
    bound(p, -0.12, 0.06, 0.0185, 9, wood(0x3F5B66));
    let s = Ink::metal(STEEL);
    p.block(vec3(0.52, 0.0, 0.0), vec3(0.072, 0.085, 0.056), 0.01, s.tone(0.72));
    // Two arms, curving back a little: a point above, a chisel below.
    let ring = |y: f32, x: f32, a: f32, b: f32| vec![vec3(x - a, y, -b), vec3(x - a, y, b), vec3(x + a, y, b), vec3(x + a, y, -b)];
    p.skinned(&[ring(0.02, 0.52, 0.024, 0.018), ring(0.12, 0.515, 0.021, 0.015), ring(0.22, 0.49, 0.013, 0.01), ring(0.29, 0.46, 0.002, 0.002)], |k, e| s.tone(if k == 2 { 1.16 } else if e % 2 == 0 { 0.88 } else { 0.98 }));
    p.skinned(&[ring(-0.02, 0.52, 0.024, 0.018), ring(-0.11, 0.515, 0.02, 0.02), ring(-0.19, 0.497, 0.011, 0.028), ring(-0.235, 0.48, 0.002, 0.034)], |k, e| s.tone(if k == 2 { 1.16 } else if e % 2 == 0 { 0.88 } else { 0.98 }));
    p.near(|p| p.block(vec3(0.562, 0.0, 0.0), vec3(0.02, 0.026, 0.02), 0.0, wood(0x8A6440)));
}
fn drill(p: &mut P) {
    let (y, dark) = (Ink::sheen(0xF2B632), Ink::metal(0x444B52));
    // A pistol grip under the body; the body runs along x above the hand.
    p.at(Mat4::from_rotation_z(0.16), |p| { p.block(vec3(0.0, -0.005, 0.0), vec3(0.044, 0.13, 0.036), 0.012, dark); p.block(vec3(0.0, -0.095, 0.0), vec3(0.12, 0.062, 0.07), 0.014, y); p.near(|p| p.block(vec3(0.0, -0.128, 0.0), vec3(0.1, 0.02, 0.06), 0.006, dark)); });
    p.keep(|p| p.block(vec3(0.034, 0.032, 0.0), vec3(0.02, 0.04, 0.02), 0.005, wood(0xD9583F)));
    p.at(put(vec3(0.0, 0.092, 0.0)), |p| {
        turned(p, &[(0.034, -0.115), (0.045, -0.1), (0.047, 0.07), (0.04, 0.1), (0.04, 0.15), (0.03, 0.165)], 14, y);
        turned(p, &[(0.0475, -0.06), (0.049, -0.052), (0.049, -0.02), (0.0475, -0.012)], 14, dark);
        turned(p, &[(0.029, 0.16), (0.033, 0.17), (0.033, 0.205), (0.018, 0.235)], 10, dark);
        p.near(|p| for k in 0..5 { p.both(|p, s| p.block(vec3(-0.094 + 0.008 * k as f32, 0.0, s * 0.0445), vec3(0.004, 0.04, 0.006), 0.0, dark)); });
        // A core bit: the stem, then a toothed crown.
        let st = Ink::metal(STEEL);
        turned(p, &[(0.01, 0.22), (0.01, 0.34)], 8, st);
        turned(p, &[(0.014, 0.33), (0.026, 0.345), (0.026, 0.45)], 12, st.tone(0.9));
        p.near(|p| { for k in 0..6 { let a = k as f32 / 6.0 * TAU; p.at(Mat4::from_rotation_x(a), |p| p.block(vec3(0.456, 0.022, 0.0), vec3(0.02, 0.008, 0.013), 0.0, Ink::metal(c::BRASS))); } turned(p, &[(0.0272, 0.37), (0.0272, 0.38)], 12, st.tone(0.6)); });
    });
}
fn dredge(p: &mut P) {
    // A suction lance, its ribbed hose falling away behind.
    let y = Ink::sheen(0xF08A34);
    let rubber = wood(0x4C5258);
    turned(p, &[(0.034, -0.14), (0.034, 0.36)], 12, y);
    turned(p, &[(0.04, 0.34), (0.044, 0.35), (0.044, 0.39), (0.056, 0.47), (0.066, 0.53), (0.058, 0.53), (0.036, 0.47)], 12, Ink::metal(0x8C979E));
    p.keep(|p| turned(p, &[(0.05, 0.45), (0.054, 0.522)], 12, wood(0x23272B)));
    p.near(|p| for k in 0..2 { p.at(put(vec3(0.524, 0.0, 0.0)) * Mat4::from_rotation_x(k as f32 * PI / 2.0), |p| p.rod(vec3(0.0, -0.057, 0.0), vec3(0.0, 0.057, 0.0), 0.005, 0.005, 5, Ink::metal(c::GALV_DK))); });
    bound(p, -0.06, 0.06, 0.0345, 6, rubber);
    turned(p, &[(0.041, -0.18), (0.041, -0.12)], 12, Ink::metal(c::BRASS));
    let path = [vec3(-0.16, 0.0, 0.0), vec3(-0.3, -0.01, 0.0), vec3(-0.42, -0.07, 0.01), vec3(-0.49, -0.19, 0.03), vec3(-0.51, -0.34, 0.05)];
    p.keep(|p| p.tube(&path, 9, |_| 0.034, rubber));
    p.near(|p| for k in 0..10 { let t = k as f32 / 10.0 * 4.0; let j = (t as usize).min(3); let d = (path[j + 1] - path[j]).normalize(); let at = path[j].lerp(path[j + 1], t - j as f32); p.at(Mat4::from_rotation_translation(glam::Quat::from_rotation_arc(Vec3::Y, d), at), |p| p.hoop_of(Vec3::ZERO, 0.034, 0.006, 0.008, 9, 4, rubber.tone(1.3))); });
    // A forward handle, and the valve.
    p.keep(|p| p.tube(&[vec3(0.16, -0.03, 0.0), vec3(0.16, -0.09, 0.0), vec3(0.19, -0.13, 0.0)], 7, |_| 0.015, rubber));
    p.drum(vec3(0.22, 0.03, 0.0), 0.014, 0.03, 8, Ink::metal(c::GALV)); p.block(vec3(0.22, 0.066, 0.0), vec3(0.09, 0.012, 0.02), 0.004, wood(0xC9382F));
}
fn horn(p: &mut P) {
    // A great shell, its mouthpiece towards the face, its mouth turned out and forward.
    let (a, b) = (Ink::sheen(0xF3E0C0), Ink::sheen(0xD9996C));
    turned(p, &[(0.011, -0.2), (0.015, -0.19), (0.01, -0.17), (0.014, -0.13)], 10, Ink::metal(c::BRASS));
    p.at(Mat4::from_rotation_z(-PI / 2.0), |p| p.lathe_by(&[vec2(0.0, -0.15), vec2(0.015, -0.145), vec2(0.028, -0.1), vec2(0.026, -0.09), vec2(0.046, -0.05), vec2(0.043, -0.035), vec2(0.07, 0.01), vec2(0.066, 0.03), vec2(0.1, 0.085), vec2(0.102, 0.12), vec2(0.07, 0.19), vec2(0.032, 0.25), vec2(0.0, 0.27)], if p.lod == 0 { 14 } else { 9 }, |k| if k % 2 == 0 { a } else { b }));
    // Knobs round the shoulder, and the flared lip with its rose lining.
    p.near(|p| for k in 0..8 { let t = k as f32 / 8.0 * TAU; p.ball(vec3(0.105, 0.102 * t.cos(), 0.102 * t.sin()), vec3(0.018, 0.022, 0.022), 4, 6, a); });
    p.at(put(vec3(0.12, -0.02, -0.07)) * Mat4::from_rotation_y(-0.35), |p| { p.ball(Vec3::ZERO, vec3(0.135, 0.085, 0.045), 7, 12, a.tone(1.04)); p.ball(vec3(0.0, 0.0, -0.014), vec3(0.115, 0.062, 0.04), 6, 12, Ink::sheen(0xF09A88)); p.ball(vec3(-0.012, 0.0, -0.034), vec3(0.075, 0.03, 0.026), 5, 10, Ink::sheen(0xB5564E)); });
    p.near(|p| { p.at(Mat4::from_rotation_z(-PI / 2.0), |p| for k in 0..3 { p.hoop(vec3(0.0, -0.075 + 0.014 * k as f32, 0.0), 0.036 + 0.005 * k as f32, 0.006, 12, wood(0x2F8F95)); }); p.tube(&[vec3(-0.06, -0.04, 0.0), vec3(-0.02, -0.16, 0.01), vec3(0.1, -0.2, 0.01), vec3(0.2, -0.1, 0.0), vec3(0.215, -0.04, 0.0)], 5, |_| 0.005, wood(0x2F8F95)); });
}
