//! The boats: skiff, tug, sailing dinghy, jet ski, speedboat, and the mini-sub. Drawn in metres about the waterline
//! amidships, bow to +x; their figures are those of `fas_core::vessel::spec`.
use super::{glass, met, mat, pane, she, shop::*};
use crate::shapes::Ink;
use fas_draw::Mat;
use glam::{Quat, Vec3, vec2, vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const DARK: u32 = 0x2a2d33;
const WHITE: u32 = 0xe9e8e0;
const CHROME: u32 = 0xc3c9ce;
const BRASS: u32 = 0xd6a842;
const ROPE: u32 = 0xd1b885;
const RUBBER: u32 = 0x1f2126;
const LARCH: u32 = 0xa87f4f;
pub const RED_LAMP: u32 = 0xe0332a;
pub const GREEN_LAMP: u32 = 0x35c060;
pub const WHITE_LAMP: u32 = 0xfff0c8;

/// Planks laid fore and aft, each a little unlike the next.
fn planks(p: Vec3, wide: f32, i: Ink) -> Ink { let n = (p.z / wide).floor(); i.tone(0.9 + 0.16 * ((n * 12.9898).sin() * 43758.547).fract().abs()) }
/// The height of the sheer at a place along it.
fn sheer_at(l: &Lines, x: f32) -> f32 { l.along(6, x) }
/// Rope in a coil, lying flat.
fn coil(k: &mut K, at: Vec3, r: f32) { for (n, s) in [(0, 1.0), (1, 0.78)] { k.ring(at + Vec3::Y * (n as f32 * r * 0.22 + r * 0.14), Vec3::Y, r * s, r * 0.18, 12, 3, mat(ROPE).tone(1.0 - 0.06 * n as f32)); } }
fn cleat(k: &mut K, at: Vec3, long: f32, i: Ink) { k.bx(at + Vec3::Y * long * 0.12, vec3(long * 0.4, long * 0.24, long * 0.16), 0.0, i); k.bar(at + vec3(-long * 0.5, long * 0.27, 0.0), at + vec3(long * 0.5, long * 0.27, 0.0), long * 0.08, long * 0.08, i); }
/// A lifebuoy, orange and white in quarters, hung facing `axis`.
pub fn lifebuoy(k: &mut K, at: Vec3, axis: Vec3, r: f32) {
    if r * 2.0 < 0.5 && k.d > 0 { return; }
    let q = Quat::from_rotation_arc(Vec3::X, axis);
    k.ring(at, axis, r, r * 0.27, 14, 5, mat(0xeb6a1c));
    for n in 0..4 { let (s, c) = (n as f32 * FRAC_PI_2 + 0.4).sin_cos(); k.tilt(at + q * vec3(0.0, c, s) * r, q * Quat::from_rotation_x((n as f32).mul_add(FRAC_PI_2, 0.4)), vec3(r * 0.58, r * 0.58, r * 0.16), 0.0, mat(WHITE)); }
}

// ---- The skiff ----
static SKIFF: Lines = Lines(&[
    [-2.36, -0.20, -2.38, -0.02, 0.82, -2.46, 0.57, 0.92, 0.0, 0.03],
    [-1.35, -0.25, -1.35, -0.03, 0.89, -1.36, 0.57, 1.02, 0.0, 0.03],
    [-0.15, -0.26, -0.15, 0.00, 0.89, -0.15, 0.60, 1.035, 0.0, 0.03],
    [0.95, -0.23, 1.02, 0.08, 0.74, 1.10, 0.68, 0.95, 0.0, 0.01],
    [1.62, -0.11, 1.80, 0.22, 0.43, 1.95, 0.78, 0.63, 0.0, -0.03],
    [2.05, 0.14, 2.26, 0.46, 0.0, 2.52, 0.90, 0.04, 0.0, 0.0],
]);
pub const SKIFF_MOTOR: Vec3 = vec3(-2.56, 0.5, 0.0);
pub const SKIFF_PROP: Vec3 = vec3(-2.80, -0.36, 0.0);
pub fn skiff(k: &mut K) {
    let l = &SKIFF;
    let (blue, orange, grey, white) = (she(0x5b7794), mat(0xf28529), mat(0xb9bfc2), she(WHITE));
    let band = |p: Vec3| sheer_at(l, p.x) - p.y;
    let mut s = l.skin(k.n(22), 3, 4, 32.0);
    let d = k.d; s = s.to(d, 1, |p| p.y - 0.06).to(d, 1, |p| band(p) - 0.10).to(d, 1, |p| band(p) - 0.19);
    s.lay(k, |p, _| if d > 1 { blue } else if p.y < 0.06 { mat(0x262a31) } else if band(p) > 0.10 && band(p) < 0.19 { orange } else { blue.tone(0.82 + 0.3 * smooth(0.0, 0.6, p.y)) });
    l.inside(k, 0.0, 0.94, k.n(22), 0.12, 0.07, white, grey.tone(0.92), |p| grey.tone(if k_stripe(p.x, 0.16) { 0.94 } else { 1.0 }));
    // Breasthook over the stem, the gunwale's bead, the spray rail along the chine.
    l.deck(k, 0.80, 1.0, k.n(22), 0.02, 0.0, |_| white);
    k.both(|k| {
        k.pipe(&l.run(0.0, 0.995, k.n(22), |l, u| l.sheer(u) - Vec3::Y * 0.035, 0.012), 0.034, 6, mat(0x343a42));
        if k.d < 1 { k.pipe(&l.run(0.0, 0.93, k.n(22), |l, u| l.chine(u) + Vec3::Y * 0.02, 0.0), 0.022, 4, blue.tone(0.65)); }
    });
    // The console: a moulded box with a raked face and dash, waist high.
    let (bx0, bx1, dash) = (-0.22, 0.50, 1.20);
    k.put(glam::Mat4::IDENTITY, |k| {
        let side = [vec2(bx0 + 0.06, 0.12), vec2(bx1, 0.12), vec2(bx1 - 0.10, 1.10), vec2(bx1 - 0.16, 1.20), vec2(bx0 + 0.24, 1.22), vec2(bx0 - 0.02, 1.06), vec2(bx0 + 0.03, 0.86)];
        k.cutout(&side, 0.62, she(0xe4e3dc));
        k.bx(vec3(0.15, 0.15, 0.0), vec3(0.80, 0.06, 0.68), 0.01, mat(0x444c58));
    });
    let face = vec3(-0.516, 0.857, 0.0); // out of the dash, up and aft
    let dq = Quat::from_rotation_arc(Vec3::Y, face);
    k.tilt(vec3(bx0 + 0.11, 1.14, 0.0) + face * 0.004, dq, vec3(0.28, 0.012, 0.56), 0.0, mat(0x343b46));
    for z in [-0.20, 0.20] { k.dial(vec3(bx0 + 0.14, 1.158, z) + face * 0.012, face, 0.048, mat(0xf2ecd8), met(CHROME)); }
    k.tilt(vec3(bx0 + 0.20, 1.195, 0.0) + face * 0.008, dq, vec3(0.07, 0.014, 0.15), 0.0, Ink::new(0x2f6f68, Mat::Lamp));
    k.wheel(vec3(bx0 - 0.075, dash - 0.03, 0.0), vec3(-0.83, 0.56, 0.0), 0.18, mat(0x23262b), met(CHROME), 3);
    // Throttle at the console's starboard side; a low screen, looked over, in its frame; a grab rail.
    k.bar(vec3(0.0, 1.10, 0.33), vec3(0.05, 1.28, 0.34), 0.012, 0.01, met(CHROME)); k.ball(vec3(0.05, 1.29, 0.34), Vec3::splat(0.026), mat(0x23262b));
    let (a, b) = (vec3(0.40, 1.20, 0.29), vec3(0.27, 1.42, 0.27)); let m = vec3(1.0, 1.0, -1.0);
    k.sheet(a, a * m, b * m, b, glass()); k.pipe(&[a, b, b * m, a * m], 0.011, 6, met(CHROME));
    k.both(|k| { k.pipe(&[vec3(0.44, 0.70, 0.325), vec3(0.44, 0.74, 0.37), vec3(0.38, 1.02, 0.37), vec3(0.36, 1.06, 0.325)], 0.012, 6, met(CHROME)); k.patch_box(vec3(0.14, 0.55, 0.313), 0.36, 0.44); });
    // The hardtop on four raked legs, and the panels on it.
    let top = 2.14;
    k.bx(vec3(-0.575, top + 0.04, 0.0), vec3(2.31, 0.07, 1.62), 0.03, white); k.bx(vec3(-0.575, top + 0.002, 0.0), vec3(2.2, 0.02, 1.5), 0.0, grey.tone(0.8));
    k.both(|k| {
        for (foot, head) in [(0.56, 0.36), (-1.56, -1.60)] { k.must(2, |k| k.bar(vec3(foot, 0.12, 0.64), vec3(head, top, 0.71), 0.027, 0.024, met(CHROME))); k.drum(vec3(foot, 0.12, 0.64), 0.05, 0.015, 8, met(CHROME)); }
        k.bar(vec3(0.36, top - 0.04, 0.71), vec3(-1.60, top - 0.04, 0.71), 0.02, 0.02, met(CHROME));
    });
    for x in [-1.12, -0.03] {
        k.bx(vec3(x, top + 0.088, 0.0), vec3(1.02, 0.03, 1.02), 0.0, met(0xa9b2ba));
        if k.fine() { for n in 0..16 { let (i, j) = (n % 4, n / 4); let c = vec3(x - 0.36 + 0.24 * i as f32, top + 0.1045, -0.36 + 0.24 * j as f32); let h = 0.113; k.quad(c + vec3(-h, 0.0, -h), c + vec3(-h, 0.0, h), c + vec3(h, 0.0, h), c + vec3(h, 0.0, -h), she(if (i + j) % 2 == 0 { 0x1c2c52 } else { 0x243763 })); } }
        else { let h = 0.48; let c = vec3(x, top + 0.106, 0.0); k.quad(c + vec3(-h, 0.0, -h), c + vec3(-h, 0.0, h), c + vec3(h, 0.0, h), c + vec3(h, 0.0, -h), she(0x21335c)); }
    }
    k.pipe(&[vec3(-1.6, top + 0.08, -0.45), vec3(-1.74, top + 0.07, -0.6), vec3(-1.66, top - 0.02, -0.74), vec3(-1.62, 1.0, -0.69), vec3(-1.62, 0.3, -0.62), vec3(-1.95, 0.2, -0.4)], 0.013, 5, mat(DARK));
    k.drum(vec3(0.46, top + 0.075, 0.0), 0.035, 0.05, 8, mat(DARK)); k.lamp(vec3(0.46, top + 0.145, 0.0), 0.04, WHITE_LAMP);
    k.lamp(vec3(2.30, 0.95, 0.10), 0.032, GREEN_LAMP); k.lamp(vec3(2.30, 0.95, -0.10), 0.032, RED_LAMP);
    // The battery in its case aft, its lid strapped down.
    k.bx(vec3(-2.0, 0.34, 0.0), vec3(0.48, 0.44, 0.78), 0.02, mat(0x3a3f49)); k.bx(vec3(-2.0, 0.58, 0.0), vec3(0.52, 0.06, 0.82), 0.02, grey);
    for z in [-0.22, 0.22] { k.bx(vec3(-2.0, 0.38, z), vec3(0.53, 0.5, 0.045), 0.0, mat(0xf28529).tone(0.85)); }
    for z in [-0.08, 0.0, 0.08] { k.ball(vec3(-1.755, 0.5, z), Vec3::splat(0.018), Ink::new(0x4bd38a, Mat::Glow)); }
    // A bow seat over its locker, with a cushion; a cleat; the painter coiled on the sole.
    k.bx(vec3(1.33, 0.29, 0.0), vec3(0.38, 0.34, 0.84), 0.02, grey); k.bx(vec3(1.35, 0.485, 0.0), vec3(0.40, 0.06, 1.10), 0.025, mat(0x3f6f8f));
    cleat(k, vec3(2.18, 0.90, 0.0), 0.17, met(CHROME)); coil(k, vec3(0.86, 0.12, -0.35), 0.15);
    // The oars, along the sides under the gunwale, and their rowlocks.
    k.both(|k| { k.bar(vec3(-1.45, 0.49, 0.80), vec3(0.85, 0.53, 0.77), 0.022, 0.02, she(LARCH)); k.tilt(vec3(1.10, 0.535, 0.755), Quat::from_rotation_y(0.05), vec3(0.52, 0.018, 0.13), 0.006, she(0xc49a68)); k.bar(vec3(-1.6, 0.488, 0.80), vec3(-1.45, 0.49, 0.80), 0.026, 0.026, mat(DARK)); k.ring(vec3(-0.25, 0.66, 0.955), Vec3::X, 0.04, 0.011, 10, 5, met(CHROME)); });
    // The clamp the motor hangs on.
    k.bx(vec3(-2.49, 0.50, 0.0), vec3(0.14, 0.26, 0.30), 0.02, mat(DARK));
}
fn k_stripe(x: f32, w: f32) -> bool { (x / w).floor() as i32 % 2 == 0 }
/// The electric outboard about its steering pin: a slim head with a green band, a bright leg, the motor's pod and a fin.
pub fn skiff_motor(k: &mut K) {
    k.put(glam::Mat4::from_translation(vec3(-0.12, 0.0, 0.0)), |k| {
        k.ball(vec3(0.0, 0.36, 0.0), vec3(0.22, 0.12, 0.13), she(WHITE)); k.ball(vec3(0.0, 0.335, 0.0), vec3(0.225, 0.045, 0.135), mat(0x33bd80));
        k.bar(vec3(0.0, 0.28, 0.0), vec3(0.0, -0.80, 0.0), 0.05, 0.042, met(0x9aa4ad)); k.bx(vec3(0.02, 0.05, 0.0), vec3(0.12, 0.26, 0.13), 0.02, mat(DARK));
        k.pod(vec3(0.0, -0.86, 0.0), &[(-0.13, 0.05), (-0.08, 0.085), (0.06, 0.095), (0.18, 0.07), (0.26, 0.0)], 1.0, 1.0, 12, mat(DARK));
        k.foil(&[rib(0.10, -0.92, 0.0, 0.20, 0.02), rib(0.02, -1.12, 0.0, 0.10, 0.012)], true, |_, _| mat(DARK)); k.bx(vec3(-0.02, -0.64, 0.0), vec3(0.28, 0.014, 0.16), 0.0, mat(DARK));
    });
}

// ---- The tug ----
static TUG: Lines = Lines(&[
    [-6.55, -0.30, -7.05, 0.30, 0.95, -7.48, 2.00, 1.30, 0.05, 0.05],
    [-5.95, -0.75, -6.45, 0.00, 1.90, -6.92, 1.95, 2.22, 0.10, 0.06],
    [-4.55, -1.35, -4.75, -0.45, 2.50, -4.95, 1.87, 2.82, 0.16, 0.07],
    [-2.20, -1.62, -2.20, -0.75, 2.68, -2.20, 1.82, 3.02, 0.18, 0.06],
    [0.60, -1.66, 0.60, -0.76, 2.68, 0.60, 1.86, 3.05, 0.18, 0.06],
    [3.10, -1.60, 3.25, -0.55, 2.36, 3.40, 2.04, 2.86, 0.16, 0.0],
    [5.10, -1.36, 5.40, -0.10, 1.58, 5.80, 2.36, 2.10, 0.08, -0.12],
    [6.20, -0.75, 6.55, 0.55, 0.62, 7.12, 2.64, 1.00, 0.02, -0.10],
    [6.60, 0.20, 6.92, 1.10, 0.0, 7.58, 2.80, 0.16, 0.0, 0.0],
]);
const TUG_DECK: f32 = 1.28;
pub const TUG_PROP: Vec3 = vec3(-6.02, -1.02, 0.0);
pub const TUG_RUDDER: Vec3 = vec3(-6.78, -0.45, 0.0);
fn tyre(k: &mut K, at: Vec3, axis: Vec3) { k.ring(at, axis, 0.40, 0.17, 12, 5, mat(RUBBER)); }
pub fn tug(k: &mut K) {
    let l = &TUG;
    let (red, black, white) = (she(0xb82a1f), mat(0x1a1c21), she(0xededE6));
    let mut s = l.skin(k.n(22), 3, 5, 34.0);
    s = if k.d < 1 { s.cut(|p| p.y - 0.10).cut(|p| p.y - 0.28) } else { s.to(k.d, 1, |p| p.y - 0.18) };
    let d = k.d; s.lay(k, |p, _| if d > 0 { if d == 1 && p.y < 0.18 { black } else { red } } else if p.y < 0.10 { black.tone(1.0 + 0.5 * smooth(-0.3, -1.4, p.y)) } else if p.y < 0.28 { white } else { red.tone(0.8 + 0.34 * smooth(0.3, 2.3, p.y)) });
    l.inside(k, 0.0, 0.985, k.n(22), TUG_DECK, 0.13, white, red.tone(0.8), |p| planks(p, 0.21, mat(if p.z.abs() < 0.12 { 0x8a673f } else { LARCH })));
    // The rail round the bulwark, the big rubbing strake at the deck's edge and a lighter one under it.
    let strake = |l: &Lines, u: f32, f: f32| { let s = l.sheer(u); let y = TUG_DECK + (s.y - 1.85).max(0.0) * 0.72 - f; l.side(u, y) };
    k.both(|k| {
        k.pipe(&l.run(0.0, 1.0, k.n(22), |l, u| l.sheer(u) + Vec3::Y * 0.02, -0.06), 0.10, 5, white);
        if k.d < 2 { k.pipe(&l.run(0.0, 1.0, k.n(22), |l, u| strake(l, u, 0.06), 0.03), 0.15, 5, mat(RUBBER)); }
        if k.d < 1 { k.pipe(&l.run(0.02, 0.95, k.n(22), |l, u| strake(l, u, 0.62), 0.0), 0.06, 3, red.tone(0.62)); }
        // Stanchions inside the bulwark, freeing ports along its foot, tyres on their chains.
        if k.fine() { for x in [-5.4, -3.3, -1.2, 0.9, 3.0, 5.0] { let u = l.u_at(x, 1.5); let (a, b) = (l.side(u, TUG_DECK), l.sheer(u)); k.plank(vec3(a.x, TUG_DECK, a.z - 0.36), vec3(b.x, b.y - 0.05, b.z - 0.17), 0.06, 0.09, 0.0, red.tone(0.7)); } }
        for x in [-4.9, -3.3, -1.5, 0.3] { let p = l.side(l.u_at(x, 1.50), 1.50); k.bx(p + vec3(0.0, 0.0, -0.005), vec3(0.62, 0.13, 0.04), 0.0, black); }
        for x in [-4.2, -1.0, 2.2] { let u = l.u_at(x, 0.75); let p = l.side(u, 0.72); let q = l.side((u + 0.01).min(1.0), 0.72) - p; let o = vec3(-q.z, 0.0, q.x).normalize_or(Vec3::Z); tyre(k, p + o * 0.19, o); let t = l.sheer(u); if k.fine() { k.bar(t + vec3(0.0, -0.05, 0.05), p + o * 0.22 + vec3(0.0, 0.36, 0.0), 0.022, 0.022, mat(0x4a5159)); } }
        cleat(k, vec3(5.5, 2.30, 2.12).with_y(sheer_at(l, 5.5) + 0.08), 0.42, mat(DARK));
    });
    // The great bow fender, laced over the stem, and a tyre below it.
    let bow: Vec<Vec3> = { let mut v = l.run(0.86, 1.0, k.n(44), |l, u| l.sheer(u) - Vec3::Y * 0.34, 0.12); let w: Vec<Vec3> = v.iter().rev().map(|p| *p * vec3(1.0, 1.0, -1.0)).collect(); v.push(vec3(7.66, 2.46, 0.0)); v.extend(w); v };
    k.pipe(&bow, 0.24, 6, mat(0x2b2e34));
    tyre(k, vec3(7.28, 1.62, 0.0), vec3(0.94, -0.34, 0.0));
    // Under the water: the skeg and the shaft's boss.
    k.foil(&[rib(-1.5, -1.45, 0.0, 4.3, 0.34), rib(-2.1, -1.95, 0.0, 3.9, 0.22)], true, |_, _| black); k.bar(vec3(-5.1, -1.0, 0.0), vec3(-5.92, -1.02, 0.0), 0.22, 0.17, black);
    k.foil(&[rib(-6.35, -0.2, 0.0, 0.5, 0.14), rib(-6.35, 0.05, 0.0, 0.7, 0.2)], true, |_, _| black);

    // The house: a casing with portholes' height of steel, a band of windows raked in at the top, chamfered forward corners.
    let foot = |g: f32, f: f32| -> Vec<Vec3> { let w = 1.65 + g; let mut v = vec![vec3(3.10 + g + f, 0.0, 0.62), vec3(2.95 + g + f, 0.0, 1.18), vec3(2.50 + g, 0.0, w), vec3(0.75, 0.0, w), vec3(-1.10 - g, 0.0, w)]; let p: Vec<Vec3> = v.iter().rev().map(|p| *p * vec3(1.0, 1.0, -1.0)).collect(); v.extend(p); v };
    let rows: Vec<Vec<Vec3>> = [(TUG_DECK, 0.0, 0.0), (2.78, 0.0, 0.0), (2.92, 0.0, 0.0), (3.98, 0.0, 0.16), (4.60, 0.0, 0.20)].iter().map(|&(y, g, f)| foot(g, f).into_iter().map(|p| p.with_y(y)).collect()).collect();
    let g = pane(k.d); let coarse = k.d > 0;
    k.house(&rows, true, |r, c| match (r, c) { (2, 4) => Cell::Solid(white), (2, _) if !coarse => Cell::Glass(g), (2, _) => Cell::Solid(g), (1, _) => Cell::Solid(red), (0, _) => Cell::Solid(she(0xe4e4dd)), _ => Cell::Solid(white) }, 0.055, white, mat(0x8a7452), 30.0);
    k.bx(vec3(1.0, TUG_DECK + 0.09, 0.0), vec3(4.28, 0.18, 3.38), 0.03, red.tone(0.75));
    if k.d < 1 { // What is seen through its windows.
        k.bx(vec3(0.95, 2.45, 0.0), vec3(3.9, 0.06, 3.1), 0.0, mat(0x6e5436)); k.bx(vec3(2.45, 2.75, 0.0), vec3(0.5, 0.55, 2.3), 0.03, mat(0x5a4430)); k.bx(vec3(0.2, 2.75, 1.2), vec3(1.2, 0.5, 0.6), 0.04, mat(0x36506a));
    }
    // Aft: the door with its round light, a step; a lifebuoy a side; a horn and lamps; a vent.
    k.bx(vec3(-1.12, 2.45, 0.65), vec3(0.07, 2.1, 0.86), 0.02, red.tone(0.8)); k.ring(vec3(-1.17, 3.0, 0.65), -Vec3::X, 0.18, 0.035, 14, 5, met(BRASS)); k.disc(vec3(-1.165, 3.0, 0.65), -Vec3::X, 0.18, 14, she(0x1d2a33)); k.bar(vec3(-1.2, 2.25, 0.32), vec3(-1.2, 2.45, 0.32), 0.022, 0.022, met(BRASS)); k.bx(vec3(-1.38, TUG_DECK + 0.1, 0.65), vec3(0.45, 0.2, 1.0), 0.02, mat(0x4a5159));
    k.both(|k| { lifebuoy(k, vec3(0.7, 2.12, 1.72), Vec3::Z, 0.36); for x in [-0.55, 1.85] { k.disc(vec3(x, 2.1, 1.662), Vec3::Z, 0.21, 10, met(BRASS)); k.disc(vec3(x, 2.1, 1.672), Vec3::Z, 0.155, 10, she(0x1d2a33)); } k.pipe(&[vec3(-0.9, 2.62, 1.68), vec3(-0.9, 2.62, 1.76), vec3(2.3, 2.62, 1.76), vec3(2.3, 2.62, 1.68)], 0.022, 5, met(BRASS)); });

    // The flying bridge on the roof, where she is steered from: deck, rails, pedestal, wheel and compass.
    k.bx(vec3(1.2, 4.685, 0.0), vec3(5.4, 0.17, 4.0), 0.05, red); k.bx(vec3(1.2, 4.772, 0.0), vec3(5.26, 0.036, 3.86), 0.0, mat(0xb9b09a));
    let rail = 5.72;
    let mut line = vec![vec3(-1.42, rail, 0.55), vec3(-1.42, rail, 1.88), vec3(1.2, rail, 1.92), vec3(3.5, rail, 1.80), vec3(3.78, rail, 1.45)]; let port: Vec<Vec3> = line.iter().rev().map(|p| *p * vec3(1.0, 1.0, -1.0)).collect(); line.extend(port);
    k.pipe(&line, 0.034, 6, white); let low: Vec<Vec3> = line.iter().map(|p| p.with_y(5.25)).collect(); k.pipe(&low, 0.018, 3, white);
    k.both(|k| for p in [vec3(-1.42, 0.0, 0.55), vec3(-1.42, 0.0, 1.88), vec3(-0.1, 0.0, 1.90), vec3(1.2, 0.0, 1.92), vec3(2.4, 0.0, 1.86), vec3(3.5, 0.0, 1.80), vec3(3.78, 0.0, 1.45), vec3(3.78, 0.0, 0.5)] { k.bar(p.with_y(4.77), p.with_y(rail), 0.024, 0.022, white); });
    // A canvas dodger laced to the rail forward, below the eye.
    k.sheet(vec3(3.79, 4.86, -1.4), vec3(3.79, 5.66, -1.4), vec3(3.79, 5.66, 1.4), vec3(3.79, 4.86, 1.4), Ink::new(0xb82a1f, Mat::Cloth).tone(0.9));
    k.drum(vec3(2.66, 4.78, 0.0), 0.13, 0.08, 12, mat(DARK)); k.bar(vec3(2.66, 4.85, 0.0), vec3(2.66, 5.80, 0.0), 0.095, 0.075, she(0x7a4a24)); k.ships_wheel(vec3(2.40, 5.78, 0.0), vec3(-0.98, 0.2, 0.0).normalize(), 0.28, she(0x8a5429), met(BRASS));
    k.drum(vec3(2.74, 5.78, 0.0), 0.12, 0.09, 14, met(BRASS)); k.ball(vec3(2.74, 5.86, 0.0), vec3(0.10, 0.07, 0.10), she(0x24333d));
    k.drum(vec3(2.60, 4.78, 0.62), 0.07, 0.86, 10, met(BRASS)); k.put(glam::Mat4::from_translation(vec3(2.60, 5.72, 0.62)), |k| { k.ring(Vec3::ZERO, Vec3::Z, 0.12, 0.03, 14, 6, met(BRASS)); k.disc(vec3(0.0, 0.0, 0.01), Vec3::Z, 0.12, 14, mat(WHITE)); k.disc(vec3(0.0, 0.0, -0.01), -Vec3::Z, 0.12, 14, mat(WHITE)); k.bar(Vec3::ZERO, vec3(-0.12, 0.17, 0.0), 0.014, 0.014, met(BRASS)); k.ball(vec3(-0.125, 0.18, 0.0), Vec3::splat(0.03), mat(DARK)); });
    // The ladder up the back of the house.
    for z in [-0.75, -0.35] { k.bar(vec3(-1.62, TUG_DECK, z), vec3(-1.50, 5.5, z), 0.026, 0.026, met(0x6b7580)); } for n in 0..7 { let y = 1.70 + n as f32 * 0.5; let x = -1.62 + 0.12 * (y - 1.28) / 4.2; k.bar(vec3(x, y, -0.75), vec3(x, y, -0.35), 0.017, 0.017, met(0x6b7580)); }
    // The mast, abaft the helm: crosstree, lamps, a radar, stays, the ensign.
    let mx = -0.95; k.bar(vec3(mx, 4.78, 0.0), vec3(mx, 8.05, 0.0), 0.09, 0.05, mat(0x23262b)); k.bar(vec3(mx, 7.0, -0.95), vec3(mx, 7.0, 0.95), 0.035, 0.035, mat(0x23262b)); k.drum(vec3(mx, 8.03, 0.0), 0.10, 0.04, 6, mat(DARK)); k.lamp(vec3(mx, 8.17, 0.0), 0.13, WHITE_LAMP); k.drum(vec3(mx, 8.28, 0.0), 0.11, 0.04, 6, mat(DARK));
    k.bx(vec3(mx + 0.30, 6.55, 0.0), vec3(0.36, 0.16, 0.36), 0.03, white); k.bx(vec3(mx + 0.32, 6.70, 0.0), vec3(0.11, 0.11, 1.15), 0.03, white); k.lamp(vec3(mx + 0.1, 7.5, 0.0), 0.08, WHITE_LAMP);
    k.both(|k| { k.bar(vec3(mx, 7.0, 0.9), vec3(mx - 0.3, 5.7, 1.86), 0.009, 0.009, mat(DARK)); k.bar(vec3(mx, 7.95, 0.0), vec3(mx, 7.0, 0.95), 0.009, 0.009, mat(DARK)); });
    flag(k, vec3(mx - 0.02, 7.32, -0.9), 0.75, 0.45, 0xb82a1f, WHITE); k.bar(vec3(mx, 7.0, -0.9), vec3(mx, 7.36, -0.9), 0.012, 0.012, mat(DARK));
    for (z, c) in [(1.0, GREEN_LAMP), (-1.0, RED_LAMP)] { k.bx(vec3(3.45, 4.98, z * 1.98), vec3(0.42, 0.26, 0.05), 0.0, black); k.lamp(vec3(3.52, 4.98, z * 2.06), 0.085, c); }
    k.pod(vec3(3.2, 4.45, -1.5), &[(-0.35, 0.05), (0.2, 0.07), (0.45, 0.16)], 1.0, 1.0, 10, met(BRASS)); k.ball(vec3(3.45, 4.98, 0.9), Vec3::splat(0.15), mat(DARK)); k.lamp(vec3(3.54, 4.98, 0.9), 0.12, WHITE_LAMP);

    // The funnel: raked, banded, with its cap and pipe.
    let fun = |t: f32| vec3(-2.55 - 0.22 * t, 1.28 + 3.3 * t, 0.0); let steps: &[(f32, f32, u32)] = &[(0.0, 0.50, 0xe0ac2c), (0.50, 0.64, WHITE), (0.64, 0.80, 0xb82a1f), (0.80, 1.0, 0x1a1c21)];
    for &(a, b, c) in steps { k.must(2, |k| k.bar(fun(a), fun(b), 0.72 - 0.10 * a, 0.72 - 0.10 * b, she(c))); } k.ring(fun(1.0), vec3(-0.07, 1.0, 0.0), 0.60, 0.06, 14, 5, black); k.bar(fun(0.98), fun(1.1), 0.2, 0.2, mat(0x4a4038)); k.bar(fun(0.98) + vec3(0.25, 0.0, 0.2), fun(1.06) + vec3(0.25, 0.0, 0.2), 0.09, 0.09, mat(0x4a4038)); k.bx(vec3(-2.6, TUG_DECK + 0.14, 0.0), vec3(1.9, 0.28, 1.9), 0.04, red.tone(0.75));
    // The towing winch with its drum of rope, the bitts aft, and the tow hoops over the deck.
    k.put(glam::Mat4::from_translation(vec3(-4.15, TUG_DECK, 0.0)), |k| { k.bx(vec3(0.0, 0.06, 0.0), vec3(1.2, 0.12, 2.0), 0.02, mat(DARK)); k.bar(vec3(0.0, 0.62, -0.78), vec3(0.0, 0.62, 0.78), 0.36, 0.36, mat(ROPE).tone(0.9)); for z in [-0.85, 0.85] { k.bar(vec3(0.0, 0.62, z - 0.05), vec3(0.0, 0.62, z + 0.05), 0.54, 0.54, met(0x6b7580)); k.plank(vec3(-0.45, 0.06, z * 1.13), vec3(0.0, 0.66, z * 1.13), 0.1, 0.16, 0.0, mat(DARK)); k.plank(vec3(0.45, 0.06, z * 1.13), vec3(0.0, 0.66, z * 1.13), 0.1, 0.16, 0.0, mat(DARK)); } k.bar(vec3(0.0, 0.62, 0.95), vec3(0.0, 0.62, 1.28), 0.2, 0.2, met(0x9aa4ad)); });
    for z in [-0.38, 0.38] { k.drum(vec3(-5.6, TUG_DECK, z), 0.15, 0.82, 8, mat(DARK)); } k.bar(vec3(-5.6, TUG_DECK + 0.6, -0.75), vec3(-5.6, TUG_DECK + 0.6, 0.75), 0.1, 0.1, mat(DARK));
    let hoop: Vec<Vec3> = (0..=8).map(|n| { let a = n as f32 / 8.0 * PI; vec3(-6.35, TUG_DECK + 0.55 + a.sin() * 0.55, a.cos() * 1.55) }).collect(); k.pipe(&hoop, 0.06, 6, she(0xe0ac2c));
    // On the foredeck: a hatch, the windlass, bitts, the anchor on its bed, line in coils.
    k.bx(vec3(4.25, TUG_DECK + 0.16, 0.0), vec3(1.25, 0.32, 1.4), 0.04, red.tone(0.75)); k.bx(vec3(4.25, TUG_DECK + 0.35, 0.0), vec3(1.4, 0.08, 1.55), 0.03, white); k.bx(vec3(4.25, TUG_DECK + 0.41, 0.0), vec3(0.1, 0.05, 1.5), 0.0, met(BRASS));
    for z in [-0.42, 0.42] { k.drum(vec3(5.75, TUG_DECK, z), 0.13, 0.75, 8, mat(DARK)); } k.bar(vec3(5.75, TUG_DECK + 0.5, -0.7), vec3(5.75, TUG_DECK + 0.5, 0.7), 0.07, 0.07, mat(DARK));
    coil(k, vec3(-4.7, TUG_DECK, 1.9), 0.36);
    k.put(glam::Mat4::from_translation(vec3(5.0, TUG_DECK + 0.09, 1.25)), |k| { k.bar(vec3(-0.5, 0.0, 0.0), vec3(0.45, 0.0, 0.0), 0.05, 0.05, mat(DARK)); k.pipe(&[vec3(0.2, 0.0, -0.42), vec3(0.42, 0.0, -0.22), vec3(0.5, 0.0, 0.0), vec3(0.42, 0.0, 0.22), vec3(0.2, 0.0, 0.42)], 0.055, 6, mat(DARK)); k.bar(vec3(-0.4, 0.0, -0.3), vec3(-0.4, 0.0, 0.3), 0.035, 0.035, mat(DARK)); });
    // Her name on the bow and the boarding ladder over the stern.
    if k.d < 1 { let hull = l.skin(24, 4, 4, 34.0); for s in SIDES { for (n, c) in "NEREUS".chars().enumerate() { let x = 4.0 + (n as f32 - 2.5) * 0.36 * s; if let Some((p, nn)) = hull.near(vec3(x - 0.1, 1.0, if s > 0.0 { 0.0 } else { -9.0 }), vec3(x + 0.1, 2.2, if s > 0.0 { 9.0 } else { 0.0 })).reach(vec3(x, 1.72, 0.0), Vec3::Z * s) { let q = Quat::from_rotation_arc(Vec3::Z * s, nn); k.put(glam::Mat4::from_rotation_translation(q, p + nn * 0.02), |k| k.figures(&c.to_string(), vec3(0.0, -0.14, 0.0), 0.3, s, white)); } } } }
    for z in [-0.25, 0.25] { k.pipe(&[vec3(-7.3, 2.0, z), vec3(-7.42, 2.45, z), vec3(-7.66, 2.42, z), vec3(-7.70, 1.9, z), vec3(-7.55, 0.9, z), vec3(-7.40, -0.4, z)], 0.028, 6, she(0xe0ac2c)); } for n in 0..5 { let y = -0.2 + n as f32 * 0.46; let x = curve(&[(-0.4, -7.40), (0.9, -7.55), (1.9, -7.70)], y); k.bar(vec3(x, y, -0.25), vec3(x, y, 0.25), 0.022, 0.022, she(0xe0ac2c)); }
}
/// A flag flying aft from the top of its staff at `at`, with a band through it.
fn flag(k: &mut K, at: Vec3, long: f32, high: f32, c: u32, band: u32) {
    let n = if k.d == 0 { 4 } else { 1 }; let (a, b) = (Ink::new(c, Mat::Cloth), Ink::new(band, Mat::Cloth)); let p = |i: usize, y: f32| { let t = i as f32 / n as f32; at + vec3(-long * t, -high * y - 0.04 * t, 0.07 * (t * 7.0).sin() * t) };
    for i in 0..n { for (y0, y1, c) in [(0.0, 0.36, a), (0.36, 0.64, b), (0.64, 1.0, a)] { let c = c.sway((i + 1) as f32 / n as f32 * 0.8); k.sheet(p(i, y0), p(i + 1, y0), p(i + 1, y1), p(i, y1), c); } }
}
pub fn tug_rudder(k: &mut K) { k.foil(&[rib(0.22, 0.10, 0.0, 1.05, 0.16), rib(0.22, -0.6, 0.0, 1.10, 0.16), rib(0.20, -1.30, 0.0, 0.95, 0.12)], true, |_, _| mat(0x33363c)); k.bar(vec3(0.0, -1.2, 0.0), vec3(0.0, 0.55, 0.0), 0.07, 0.07, mat(0x1a1c21)); }

// ---- The sailing dinghy ----
static DINGHY: Lines = Lines(&[
    [-2.20, -0.06, -2.22, 0.10, 0.48, -2.26, 0.62, 0.66, 0.02, 0.05],
    [-1.40, -0.14, -1.40, 0.04, 0.66, -1.42, 0.59, 0.86, 0.03, 0.06],
    [-0.30, -0.18, -0.30, 0.02, 0.74, -0.30, 0.59, 0.945, 0.04, 0.07],
    [0.70, -0.16, 0.74, 0.05, 0.64, 0.78, 0.63, 0.87, 0.04, 0.06],
    [1.50, -0.06, 1.62, 0.16, 0.36, 1.72, 0.72, 0.54, 0.02, 0.03],
    [1.98, 0.14, 2.10, 0.36, 0.0, 2.30, 0.84, 0.02, 0.0, 0.0],
]);
pub const MAST: Vec3 = vec3(0.82, 0.41, 0.0);
pub const DINGHY_RUDDER: Vec3 = vec3(-2.30, 0.40, 0.0);
pub fn dinghy(k: &mut K) {
    let l = &DINGHY; let (mint, cream, coral, wood) = (she(0x6fbfae), she(0xf4ead2), mat(0xe8776a), she(LARCH));
    // Clinker: each plank laps over the one below, its lower edge standing proud.
    let lands = if k.d > 0 { 2 } else { 6 }; let n = k.n(22);
    let rows: Vec<Vec<Vec3>> = (0..=n).map(|j| { let u = j as f32 / n as f32; let h = l.half(u, 8, 8); let total = h.len() as f32 - 1.0; let at = |t: f32| { let s = t * total; let i = (s as usize).min(h.len() - 2); h[i].lerp(h[i + 1], s - i as f32) }; let mut v = vec![at(0.0)]; for p in 0..lands { let (a, b) = (p as f32 / lands as f32, (p + 1) as f32 / lands as f32); let d = (at(b) - at(a)).normalize_or(Vec3::Y); let o = vec3(0.0, -d.z, d.y) * 0.016 * (1.0 - u.powi(6)); if p > 0 { v.push(at(a) + o); } v.push(at(b)); } let m: Vec<Vec3> = v.iter().skip(1).rev().map(|p| *p * vec3(1.0, 1.0, -1.0)).collect(); let mut w = m; w.extend(v); w }).collect();
    let mut s = Skin::grid(&rows, false, 24.0).cap(&rows[0], false); s = s.to(k.d, 1, |p| p.y - 0.04);
    let plank = |p: Vec3| { let u = ((p.y - 0.03) / 0.6 * 5.0).floor(); 0.93 + 0.06 * (u * 2.1).sin() };
    let d = k.d; s.lay(k, |p, n| if n.x < -0.9 { wood.tone(0.95) } else if d < 2 && p.y < 0.04 { mat(0x2d3a40) } else if d > 0 { mint.tone(0.95) } else { mint.tone(plank(p)) });
    l.inside(k, 0.0, 0.97, k.n(22), 0.12, if d > 0 { 0.09 } else { 0.035 }, cream, wood.tone(0.95), |p| planks(p, 0.11, wood));
    k.both(|k| k.pipe(&l.run(0.0, 1.0, k.n(22), |l, u| l.sheer(u) - Vec3::Y * 0.015, 0.016), 0.03, 6, cream));
    // Ribs steamed in, the thwarts on their knees, the foredeck with its coaming.
    for (x, w) in [(0.10, 0.22), (-1.95, 0.30)] { let z = l.side(l.u_at(x, 0.42), 0.42).z - 0.03; k.bx(vec3(x, 0.42, 0.0), vec3(w, 0.035, z * 2.0), 0.01, wood.tone(1.12)); }
    k.both(|k| { k.bx(vec3(-0.95, 0.41, 0.62), vec3(1.75, 0.03, 0.26), 0.01, wood.tone(1.08)); });
    l.deck(k, 0.70, 1.0, k.n(22), 0.05, 0.0, |p| planks(p, 0.1, wood.tone(1.05))); let c = l.sheer(0.70); k.bx(vec3(c.x - 0.01, c.y + 0.025, 0.0), vec3(0.035, 0.15, c.z * 1.9), 0.01, cream);
    // The centreboard's case and the board under her.
    k.bx(vec3(-0.15, 0.27, 0.0), vec3(0.95, 0.32, 0.07), 0.015, wood.tone(0.85)); k.foil(&[rib(0.28, -0.10, 0.0, 0.75, 0.03), rib(0.12, -0.95, 0.0, 0.5, 0.02)], true, |_, _| she(0x8a6238));
    // The mast, its shrouds and forestay, the jib rolled up on it.
    let top = 5.75; k.bar(vec3(MAST.x, 0.12, 0.0), vec3(MAST.x, top, 0.0), 0.048, 0.030, she(0xd9c08e)); k.ring(vec3(MAST.x, 0.74, 0.0), Vec3::Y, 0.06, 0.02, 12, 6, met(BRASS)); let wire = met(0x8d949b);
    k.both(|k| { let u = l.u_at(0.52, 0.6); let p = l.sheer(u); k.bar(vec3(MAST.x, 4.5, 0.0), p, 0.006, 0.006, wire); k.bar(vec3(MAST.x, 3.2, 0.0), vec3(MAST.x + 0.02, 3.25, 0.32), 0.012, 0.01, met(CHROME)); k.bar(vec3(MAST.x + 0.02, 3.25, 0.32), vec3(MAST.x, 4.5, 0.0), 0.004, 0.004, wire); k.bx(p + Vec3::Y * 0.02, vec3(0.05, 0.05, 0.02), 0.0, met(BRASS)); });
    let (tack, head) = (vec3(2.18, 0.90, 0.0), vec3(MAST.x + 0.03, 4.5, 0.0)); k.bar(tack, head, 0.006, 0.006, wire); k.bar(tack.lerp(head, 0.06), tack.lerp(head, 0.9), 0.05, 0.022, Ink::new(0xf0e6cf, Mat::Cloth)); if k.fine() { for n in [1, 4, 7] { let p = tack.lerp(head, 0.1 + n as f32 * 0.085); k.ring(p, (head - tack).normalize(), 0.049 - n as f32 * 0.0028, 0.009, 8, 4, coral); } }
    // Transom: gudgeons for the rudder. Aboard: the sheet's coil, a bailer, a fender over the side, a little anchor.
    for y in [0.22, 0.5] { k.bx(vec3(-2.27, y, 0.0), vec3(0.08, 0.04, 0.06), 0.0, met(BRASS)); }
    coil(k, vec3(-0.75, 0.12, 0.28), 0.13); k.drum(vec3(0.45, 0.12, -0.3), 0.10, 0.16, 12, coral); k.ball(vec3(-0.6, 0.40, -1.02), vec3(0.07, 0.16, 0.07), mat(WHITE)); k.bar(vec3(-0.6, 0.55, -1.02), vec3(-0.6, 0.62, -0.92), 0.008, 0.008, mat(ROPE)); cleat(k, vec3(1.95, 0.83, 0.0), 0.13, met(BRASS));
    k.bar(vec3(-1.75, 0.63, -0.75), vec3(-1.75, 0.66, 0.75), 0.013, 0.013, met(CHROME));
}
/// The rudder on its stock about its pin, with the tiller over the transom and its extension.
pub fn dinghy_rudder(k: &mut K) {
    let coral = she(0xe8776a); k.foil(&[rib(-0.02, 0.30, 0.0, 0.20, 0.04), rib(-0.02, 0.0, 0.0, 0.22, 0.04), rib(-0.02, -0.35, 0.0, 0.26, 0.035), rib(-0.06, -0.85, 0.0, 0.18, 0.02)], true, |_, _| coral);
    k.plank(vec3(-0.12, 0.34, 0.0), vec3(1.02, 0.42, 0.0), 0.035, 0.045, 0.008, she(LARCH)); k.bar(vec3(1.0, 0.45, 0.0), vec3(1.14, 0.80, 0.34), 0.011, 0.011, mat(DARK)); k.ball(vec3(1.145, 0.81, 0.345), Vec3::splat(0.022), mat(0xe8776a));
}
/// The sail and boom about the mast's foot: boom aft along -x. Cream with two bands, battens, a number, a pennant.
pub fn dinghy_sail(k: &mut K) {
    let (cream, coral, mint) = (Ink::new(0xf0e6cf, Mat::Cloth), Ink::new(0xe8776a, Mat::Cloth), Ink::new(0x6fbfae, Mat::Cloth));
    let (foot, head) = (1.44f32, 5.15f32); let wide = |t: f32| 2.08 * (1.0 - t).powf(0.86) + 0.10 * (1.0 - t); let bands = [(0.0, 0.27, cream), (0.27, 0.36, coral), (0.36, 0.55, cream), (0.55, 0.63, mint), (0.63, 1.0, cream)];
    let m = match k.d { 0 => 4, 1 => 2, _ => 1 };
    for side in SIDES { for (a, b, i) in bands { let steps = if k.d > 0 { 1 } else { ((b - a) * 14.0f32).ceil() as usize }; let rows: Vec<Vec<Vec3>> = (0..=steps).map(|r| { let t = a + (b - a) * r as f32 / steps as f32; (0..=m).map(|c| { let s = c as f32 / m as f32; vec3(-0.055 - wide(t) * s, foot + (head - foot) * t + 0.10 * (1.0 - t) * (s * PI).sin(), side * 0.006) }).collect::<Vec<_>>() }).collect();
        let mut rows = rows; if side < 0.0 { for r in &mut rows { r.reverse(); } } Skin::grid(&rows, false, 60.0).lay(k, |p, _| i.sway((-p.x / 2.2).clamp(0.0, 1.0) * 0.30).tone(1.0 - 0.05 * ((p.y * 3.0).floor() as i32 % 2) as f32)); } }
    for t in [0.2f32, 0.45, 0.68, 0.85] { let y = foot + (head - foot) * t; for s in SIDES { k.plank(vec3(-0.07 - wide(t) * 0.35, y, s * 0.010), vec3(-0.06 - wide(t), y - 0.03, s * 0.010), 0.004, 0.035, 0.0, cream.tone(0.8)); } }
    for s in SIDES { k.figures("27", vec3(-0.75, foot + 1.50, s * 0.012), 0.42, s, Ink::new(0x2f4f5c, Mat::Cloth)); }
    k.bar(vec3(-0.05, foot - 0.07, 0.0), vec3(-2.28, foot - 0.04, 0.0), 0.034, 0.028, she(LARCH)); k.bar(vec3(0.0, foot - 0.07, 0.0), vec3(-0.06, foot - 0.07, 0.0), 0.04, 0.04, met(BRASS)); k.bar(vec3(-0.7, foot - 0.09, 0.0), vec3(-0.03, 0.42, 0.0), 0.007, 0.007, mat(ROPE));
    k.bar(vec3(-1.5, foot - 0.08, 0.0), vec3(-1.5, foot - 0.2, 0.0), 0.02, 0.03, mat(DARK)); for n in 0..3 { let t = foot + 0.3 + n as f32 * 1.6; k.ring(vec3(0.0, t, 0.0), Vec3::Y, 0.055, 0.008, 10, 4, mat(ROPE)); }
    k.sheet(vec3(-0.03, 5.32, 0.0), vec3(-0.55, 5.24, 0.03), vec3(-0.55, 5.20, 0.03), vec3(-0.03, 5.12, 0.0), coral.sway(0.9));
}

// ---- The jet ski ----
static JET: Lines = Lines(&[
    [-1.70, -0.14, -1.72, 0.10, 0.46, -1.74, 0.36, 0.60, 0.0, 0.02],
    [-0.95, -0.20, -0.95, 0.08, 0.54, -0.95, 0.38, 0.72, 0.0, 0.02],
    [-0.10, -0.22, -0.10, 0.09, 0.55, -0.10, 0.42, 0.745, 0.0, 0.02],
    [0.70, -0.18, 0.74, 0.15, 0.45, 0.78, 0.50, 0.66, 0.0, 0.0],
    [1.28, -0.04, 1.38, 0.28, 0.25, 1.46, 0.58, 0.42, 0.0, -0.02],
    [1.62, 0.18, 1.74, 0.42, 0.0, 1.90, 0.64, 0.05, 0.0, 0.0],
]);
pub const JET_NOZZLE: Vec3 = vec3(-1.70, 0.06, 0.0);
pub fn jetski(k: &mut K) {
    let l = &JET; let (sea, navy, white, yellow, black) = (she(0x2f9fc0), she(0x27406a), she(WHITE), she(0xf6cf52), mat(0x24272c));
    let s = l.skin(k.n(20), 2, 4, 32.0).to(k.d, 1, |p| p.y - 0.02); let d0 = k.d; let lo = if d0 > 0 { 0.13 } else { 0.16 }; let s = s.cut(|p| sheer_at(l, p.x) - p.y - lo).to(d0, 0, |p| sheer_at(l, p.x) - p.y - 0.10);
    s.lay(k, |p, _| { let d = sheer_at(l, p.x) - p.y; if d0 < 2 && p.y < 0.02 { mat(0x1f2228) } else if d > lo { navy } else if d0 == 0 && d > 0.10 { white } else { sea } });
    k.both(|k| k.pipe(&l.run(0.0, 1.0, k.n(20), |l, u| l.sheer(u), 0.0), 0.035, 6, black));
    // The top moulding: a deck rising to the hood forward, the footwells let in either side of the saddle's plinth.
    let m = match k.d { 0 => 9, 1 => 5, _ => 3 };
    let hood = |x: f32| curve(&[(-1.74, 0.38), (-1.2, 0.45), (-0.4, 0.60), (0.25, 0.88), (0.70, 0.97), (1.20, 0.86), (1.60, 0.72), (1.90, 0.645)], x); let body = |x: f32| curve(&[(-1.74, 0.36), (-0.5, 0.30), (0.1, 0.34), (0.8, 0.52), (1.5, 0.36), (1.9, 0.05)], x);
    let n = k.n(20); let rows: Vec<Vec<Vec3>> = (0..=n).map(|j| { let u = j as f32 / n as f32; let s = l.sheer(u); let (h, b) = (hood(s.x), body(s.x).min(s.z)); let well = curve(&[(-1.74, 0.40), (-1.35, 0.50), (0.30, 0.55), (0.75, 0.66), (1.3, 0.62), (1.9, 0.64)], s.x).max(s.y * 0.98); (0..=m).map(|i| { let t = 1.0 - 2.0 * i as f32 / m as f32; let a = t.abs(); let z = s.z * a; let rim = smooth(0.86, 1.0, a); let hump = 1.0 - smooth(b * 0.62, b * 1.05, z); vec3(s.x, (well + (h - well) * hump) * (1.0 - rim) + s.y * rim, s.z * t) }).collect() }).collect();
    let flash = |p: Vec3| p.x - 0.36 - 0.45 * p.z.abs(); let edge = |x: f32| l.along(7, x) * 0.84; let foot = |x: f32| (body(x) * 1.12).min(edge(x));
    let skin = Skin::grid(&rows, false, 48.0).to(k.d, 1, |p| p.x - 0.22).to(k.d, 1, |p| p.z.abs() - edge(p.x)).to(k.d, 1, |p| p.z.abs() - foot(p.x)).cut(flash).to(k.d, 0, |p| flash(p) + 0.09).to(k.d, 0, |p| p.z.abs() - 0.07).to(k.d, 0, |p| p.z.abs() - 0.13);
    skin.lay(k, |p, _| if d0 > 1 { if flash(p) > 0.0 { white } else { sea } } else if p.x < 0.22 && p.z.abs() < edge(p.x) && p.z.abs() > foot(p.x) { mat(0x3a3f47) } else if flash(p) > 0.0 { if d0 == 0 && p.z.abs() > 0.07 && p.z.abs() < 0.13 { sea } else { white } } else if d0 == 0 && flash(p) > -0.09 { yellow } else { sea });
    // Vents in the hood, headlamps, the hatch's line.
    k.both(|k| { k.ball(vec3(1.52, 0.735, 0.20), vec3(0.12, 0.035, 0.06), Ink::new(WHITE_LAMP, Mat::Lamp)); });
    // The saddle: black with a coral panel, stepped up for whoever rides behind.
    let seat = |x: f32| curve(&[(-1.42, 0.80), (-1.36, 0.93), (-0.86, 0.94), (-0.74, 0.87), (-0.25, 0.85), (0.16, 0.90), (0.22, 0.86)], x); let sw = |x: f32| curve(&[(-1.42, 0.10), (-1.30, 0.17), (-0.8, 0.17), (0.0, 0.12), (0.22, 0.08)], x); let ns = k.n(22);
    let rows: Vec<Vec<Vec3>> = (0..=ns).map(|j| { let x = -1.42 + 1.64 * j as f32 / ns as f32; let (h, w) = (seat(x), sw(x)); [(1.25, -0.40), (1.12, -0.14), (1.0, -0.045), (0.72, -0.006), (0.3, 0.0), (-0.3, 0.0), (-0.72, -0.006), (-1.0, -0.045), (-1.12, -0.14), (-1.25, -0.40)].iter().map(|&(z, y): &(f32, f32)| vec3(x, h + y, w * z)).collect() }).collect();
    Skin::grid(&rows, false, 50.0).cap(&rows[0], false).lay(k, |p, n| if n.y > 0.8 && p.z.abs() < sw(p.x) * 0.72 { mat(0xe8776a) } else { black }); for x in [-0.8f32] { k.bx(vec3(x, seat(x) - 0.004, 0.0), vec3(0.02, 0.012, 0.30), 0.0, black); }
    // The column leaning back to the rider, the bars with their grips, the little screen and dial, a mirror a side.
    let (foot, top) = (vec3(0.36, 0.86, 0.0), vec3(0.13, 1.30, 0.0)); k.bar(foot, top, 0.085, 0.055, black); k.ring(foot + vec3(0.0, 0.01, 0.0), vec3(-0.46, 0.89, 0.0), 0.10, 0.025, 12, 6, black); k.bx(top + vec3(0.02, 0.02, 0.0), vec3(0.15, 0.07, 0.22), 0.025, navy);
    k.both(|k| { k.pipe(&[top + vec3(0.02, 0.01, 0.0), top + vec3(0.02, 0.03, 0.16), top + vec3(-0.03, 0.0, 0.37)], 0.015, 7, black); k.bar(top + vec3(-0.005, 0.015, 0.24), top + vec3(-0.033, -0.002, 0.385), 0.022, 0.022, mat(0xe8776a)); k.pipe(&[top + vec3(0.06, 0.03, 0.2), top + vec3(0.09, 0.02, 0.28), top + vec3(0.05, 0.01, 0.37)], 0.007, 5, met(CHROME)); k.pipe(&[vec3(0.62, 0.95, 0.20), vec3(0.60, 1.03, 0.34)], 0.012, 5, black); k.tilt(vec3(0.60, 1.05, 0.38), Quat::from_rotation_y(0.12), vec3(0.05, 0.08, 0.15), 0.02, sea.tone(0.8)); k.tilt(vec3(0.572, 1.05, 0.378), Quat::from_rotation_y(0.12), vec3(0.006, 0.06, 0.125), 0.0, met(0xdfe6ea)); });
    k.tilt(vec3(0.46, 1.00, 0.0), Quat::from_rotation_z(0.85), vec3(0.02, 0.16, 0.24), 0.01, black); k.tilt(vec3(0.447, 1.005, 0.0), Quat::from_rotation_z(0.85), vec3(0.01, 0.10, 0.17), 0.0, Ink::new(0x3f8f94, Mat::Lamp)); k.dial(top + vec3(-0.055, 0.045, 0.0), vec3(-0.5, 0.86, 0.0), 0.028, mat(WHITE), met(CHROME));
    let (a, b) = (vec3(0.70, 0.95, 0.20), vec3(0.54, 1.12, 0.13)); let mm = vec3(1.0, 1.0, -1.0); k.sheet(a, a * mm, b * mm, b, glass()); k.pipe(&[a, b, b * mm, a * mm], 0.009, 5, black);
    // Grab handle, boarding step, tow eye.
    k.pipe(&[vec3(-1.36, 0.80, 0.16), vec3(-1.52, 0.90, 0.12), vec3(-1.52, 0.90, -0.12), vec3(-1.36, 0.80, -0.16)], 0.018, 6, met(CHROME)); k.bx(vec3(-1.76, 0.20, 0.0), vec3(0.20, 0.03, 0.80), 0.01, mat(0x3a3f47)); k.ring(vec3(1.82, 0.50, 0.0), Vec3::Z, 0.04, 0.012, 10, 5, met(CHROME));
    for s in SIDES { k.put(glam::Mat4::IDENTITY, |k| if k.d < 1 { let h = l.skin(16, 2, 4, 32.0); if let Some((p, n)) = h.near(vec3(-1.0, 0.0, if s > 0.0 { 0.0 } else { -2.0 }), vec3(-0.4, 0.5, if s > 0.0 { 2.0 } else { 0.0 })).reach(vec3(-0.75, 0.20, 0.0), Vec3::Z * s) { k.put(glam::Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z * s, n), p + n * 0.006), |k| k.figures("09", vec3(0.0, -0.07, 0.0), 0.15, s, white)); } }); }
}
/// The jet's nozzle, turned as the bars are.
pub fn jet_nozzle(k: &mut K) { k.pod(Vec3::ZERO, &[(-0.24, 0.0), (-0.24, 0.07), (-0.22, 0.085), (-0.05, 0.115), (0.06, 0.12), (0.06, 0.0)], 1.0, 1.0, 12, met(0x9aa4ad)); k.disc(vec3(-0.245, 0.0, 0.0), -Vec3::X, 0.062, 10, mat(0x15171a)); k.ring(vec3(-0.02, 0.0, 0.0), Vec3::X, 0.12, 0.014, 12, 5, met(0x6b7580)); }

// ---- The speedboat ----
static SPEED: Lines = Lines(&[
    [-3.70, -0.34, -3.72, 0.02, 1.12, -3.78, 0.86, 1.24, 0.0, 0.05],
    [-2.20, -0.42, -2.20, 0.00, 1.20, -2.22, 0.88, 1.40, 0.0, 0.06],
    [-0.40, -0.45, -0.40, 0.02, 1.20, -0.40, 0.92, 1.45, 0.0, 0.05],
    [1.20, -0.40, 1.30, 0.12, 0.98, 1.40, 0.96, 1.32, 0.0, 0.0],
    [2.50, -0.22, 2.75, 0.34, 0.52, 2.95, 1.03, 0.88, 0.0, -0.04],
    [3.35, 0.16, 3.70, 0.62, 0.0, 4.16, 1.12, 0.05, 0.0, 0.0],
]);
const SPEED_SOLE: f32 = 0.42;
pub const OUTBOARDS: [Vec3; 2] = [vec3(-3.92, 0.60, 0.55), vec3(-3.92, 0.60, -0.55)];
pub const OUTBOARD_PROPS: [Vec3; 2] = [vec3(-4.20, -0.34, 0.55), vec3(-4.20, -0.34, -0.55)];
pub fn speedboat(k: &mut K) {
    let l = &SPEED; let (navy, red, white, cream, chrome) = (she(0x22345c), she(0xc9302a), she(0xf1f0ea), she(0xefe3c8), met(0xd5dade)); let mahogany = she(0x8a4a24);
    let band = |p: Vec3| sheer_at(l, p.x) - p.y;
    let d = k.d; let s = l.skin(k.n(23), 3, 4, 32.0).to(d, 1, |p| p.y - 0.05).cut(|p| band(p) - 0.36).to(d, 1, |p| band(p) - 0.44);
    s.lay(k, |p, _| if d < 2 && p.y < 0.05 { mat(0x20242b) } else if band(p) > 0.44 || d > 1 && band(p) > 0.36 { navy } else if band(p) > 0.36 { red } else { white });
    let ucock = l.u_at(1.10, 0.9); l.inside(k, 0.0, ucock, k.n(23), SPEED_SOLE, 0.16, white, cream.tone(0.92), |p| planks(p, 0.14, she(0xb98a58)));
    // The varnished foredeck, planked, a pale king plank and margins.
    l.deck(k, ucock, 1.0, k.n(23), 0.07, 0.0, |p| { let w = curve(&[(1.1, 1.36), (1.4, 1.32), (2.95, 0.88), (4.16, 0.05)], p.x); if p.z.abs() < 0.0 { cream } else if p.z.abs() > w * 0.82 { mahogany.tone(0.8) } else { planks(p, 0.13, mahogany) } });
    if k.d < 1 { for z in [-0.03f32, 0.03] { let _ = z; } let mut v = vec![]; for j in 0..=10 { let u = ucock + (0.99 - ucock) * j as f32 / 10.0; let s = l.sheer(u); v.push(vec![vec3(s.x, s.y + 0.07 * (s.z * 2.0).min(1.0) + 0.006, (s.z * 0.5).min(0.045)), vec3(s.x, s.y + 0.07 * (s.z * 2.0).min(1.0) + 0.006, -(s.z * 0.5).min(0.045))]); } Skin::grid(&v, false, 40.0).lay(k, |_, _| cream); }
    k.both(|k| {
        k.pipe(&l.run(0.0, 1.0, k.n(23), |l, u| l.sheer(u) - Vec3::Y * 0.03, 0.01), 0.035, 6, chrome); k.pipe(&l.run(0.0, 0.94, k.n(23), |l, u| l.chine(u), 0.0), 0.035, 4, navy.tone(0.7));
        // The bow rail on its stanchions, cleats, the side lamps.
        let rail: Vec<Vec3> = [0.70, 0.78, 0.86, 0.93, 0.985].iter().map(|u| { let s = l.sheer(*u); vec3(s.x, s.y + 0.30, (s.z - 0.12).max(0.05)) }).collect(); k.pipe(&rail, 0.016, 6, chrome); for p in &rail[..4] { k.bar(p.with_y(p.y - 0.27), *p, 0.011, 0.011, chrome); } k.bar(rail[0], rail[0] + vec3(-0.22, -0.26, 0.04), 0.016, 0.016, chrome);
        cleat(k, vec3(2.4, 1.04, 0.85), 0.2, chrome); cleat(k, vec3(-3.4, 0.88, 1.15), 0.2, chrome);
    });
    k.pipe(&[l.sheer(0.985) + vec3(0.0, 0.30, 0.0), l.sheer(0.985) * vec3(1.0, 1.0, -1.0) + vec3(0.0, 0.30, 0.0)], 0.016, 6, chrome);
    for (s, c) in [(1.0, GREEN_LAMP), (-1.0, RED_LAMP)] { k.lamp(vec3(3.55, 1.12, s * 0.36), 0.035, c); } k.lamp(vec3(3.78, 1.15, 0.0), 0.04, WHITE_LAMP);
    // The dash across the cockpit's fore end, a binnacle before the wheel, and the raked screen in its frame.
    k.cutout_at(0.0, &[vec2(0.48, SPEED_SOLE), vec2(1.16, SPEED_SOLE), vec2(1.20, 1.00), vec2(0.62, 0.995), vec2(0.40, 0.88), vec2(0.40, 0.74)], 2.44, navy); k.bx(vec3(0.92, 1.0, 0.0), vec3(0.62, 0.035, 2.46), 0.012, mahogany);
    k.cutout_at(0.55, &[vec2(0.40, 0.86), vec2(0.74, 1.0), vec2(0.68, 1.075), vec2(0.50, 1.08), vec2(0.36, 0.95)], 0.52, mat(0x1c2230));
    let f = vec3(-0.68, 0.73, 0.0); for (z, r) in [(0.42, 0.055), (0.55, 0.04), (0.68, 0.055)] { k.dial(vec3(0.425, 1.022, z) + f * 0.008, f, r, mat(0xf2ecd8), chrome); } k.dial(vec3(0.50, 0.95, -0.2), vec3(-0.6, 0.8, 0.0), 0.04, mat(0xf2ecd8), chrome);
    k.wheel(vec3(0.20, 1.02, 0.55), vec3(-0.88, 0.47, 0.0), 0.175, mat(0x1d1f24), chrome, 3); k.bar(vec3(0.35, 0.86, 0.95), vec3(0.28, 1.06, 0.95), 0.014, 0.012, chrome); k.ball(vec3(0.28, 1.07, 0.95), Vec3::splat(0.028), mat(0x1d1f24));
    let sc = [vec3(1.18, 1.0, 0.0), vec3(1.04, 1.0, 0.80), vec3(0.62, 0.97, 1.20)]; let up = [vec3(0.78, 1.36, 0.0), vec3(0.68, 1.35, 0.72), vec3(0.28, 1.24, 1.13)]; let m = vec3(1.0, 1.0, -1.0); // Its rail is under the eye, so the sea is seen over it and the bow through it.
    for q in [Vec3::ONE, m] { for n in 0..2 { k.sheet(sc[n] * q, sc[n + 1] * q, up[n + 1] * q, up[n] * q, glass()); } k.pipe(&[up[0] * q, up[1] * q, up[2] * q, sc[2] * q], 0.014, 6, chrome); k.bar(sc[1] * q, up[1] * q, 0.011, 0.011, chrome); k.pipe(&[sc[0] * q, sc[1] * q, sc[2] * q], 0.014, 5, chrome); }
    // Two bucket seats, the bench aft, the sun-pad over the well.
    for z in [-0.55, 0.55] { k.drum(vec3(-0.56, SPEED_SOLE, z), 0.07, 0.26, 10, chrome); k.seat(vec3(-0.56, 0.80, z), she(0xc9302a), mat(0x33363c)); k.tilt(vec3(-0.85, 1.13, z), Quat::from_rotation_z(0.14), vec3(0.11, 0.10, 0.46), 0.03, cream); k.both(|_| {}); }
    k.bx(vec3(-2.05, 0.66, 0.0), vec3(0.56, 0.36, 2.0), 0.04, she(0xc9302a)); k.tilt(vec3(-2.36, 0.94, 0.0), Quat::from_rotation_z(0.2), vec3(0.14, 0.50, 2.0), 0.05, she(0xc9302a)); k.tilt(vec3(-2.39, 1.17, 0.0), Quat::from_rotation_z(0.2), vec3(0.15, 0.08, 2.02), 0.03, cream);
    k.bx(vec3(-3.02, 0.82, 0.0), vec3(1.08, 0.16, 2.1), 0.05, cream); if k.fine() { for z in [-0.6f32, -0.2, 0.2, 0.6] { k.bx(vec3(-3.02, 0.903, z), vec3(1.0, 0.012, 0.02), 0.0, cream.tone(0.75)); } } k.bx(vec3(-3.02, 0.6, 0.0), vec3(1.0, 0.36, 2.0), 0.0, white.tone(0.85));
    // The ensign on its staff; clamps for the motors.
    k.bar(vec3(-3.6, 0.88, 1.02), vec3(-3.85, 1.95, 1.02), 0.014, 0.011, chrome); flag(k, vec3(-3.85, 1.93, 1.02), 0.55, 0.36, 0xc9302a, WHITE); for p in OUTBOARDS { k.bx(p + vec3(0.10, 0.08, 0.0), vec3(0.18, 0.40, 0.34), 0.03, mat(0x33363c)); }
    if k.d < 1 { let h = l.skin(20, 3, 4, 32.0); for s in SIDES { if let Some((p, n)) = h.near(vec3(-3.4, 0.0, if s > 0.0 { 0.0 } else { -3.0 }), vec3(-2.0, 1.0, if s > 0.0 { 3.0 } else { 0.0 })).reach(vec3(-2.7, 0.30, 0.0), Vec3::Z * s) { k.put(glam::Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z * s, n), p + n * 0.02), |k| k.figures("27", vec3(0.0, -0.11, 0.0), 0.26, s, cream)); } } }
}
/// One of her outboards about its steering pin: a white cowling banded red, the leg, the gearcase and a skeg.
pub fn outboard(k: &mut K) {
    let (white, dark) = (she(0xf1f0ea), mat(0x2a2d33)); let top = |x: f32| curve(&[(-0.50, 0.46), (-0.40, 0.66), (0.0, 0.74), (0.14, 0.60)], x); let m = k.n(10);
    let rows: Vec<Vec<Vec3>> = (0..=m).map(|j| { let x = -0.50 + 0.64 * j as f32 / m as f32; let w = curve(&[(-0.50, 0.10), (-0.38, 0.19), (0.0, 0.20), (0.14, 0.14)], x); let t = top(x); [(0.85, 0.16), (1.0, 0.24), (1.0, 0.34), (0.98, 0.42), (0.80, t - 0.05), (0.4, t), (-0.4, t), (-0.80, t - 0.05), (-0.98, 0.42), (-1.0, 0.34), (-1.0, 0.24), (-0.85, 0.16)].iter().map(|&(z, y): &(f32, f32)| vec3(x, y, w * z)).collect() }).collect();
    Skin::grid(&rows, true, 45.0).cap(&rows[0], false).cap(&rows[m as usize], true).lay(k, |p, _| if p.y < 0.24 { dark } else if p.y < 0.36 { she(0xc9302a) } else { white });
    k.cutout(&[vec2(-0.30, -0.78), vec2(0.02, -0.78), vec2(0.06, 0.18), vec2(-0.26, 0.18)], 0.11, dark); k.bx(vec3(-0.20, -0.60, 0.0), vec3(0.50, 0.02, 0.26), 0.0, dark); k.pod(vec3(-0.12, -0.94, 0.0), &[(-0.15, 0.06), (-0.05, 0.085), (0.12, 0.08), (0.26, 0.0)], 1.0, 1.0, 12, dark); k.foil(&[rib(0.04, -0.98, 0.0, 0.26, 0.025), rib(-0.08, -1.20, 0.0, 0.12, 0.015)], true, |_, _| dark);
}

// ---- The mini-sub ----
pub const SUB_PROPS: [Vec3; 3] = [vec3(-3.52, 0.84, 0.0), vec3(-1.98, 0.66, 1.30), vec3(-1.98, 0.66, -1.30)];
pub const SUB_RUDDER: Vec3 = vec3(-3.06, 0.84, 0.0);
pub const SUB_PLANES: Vec3 = vec3(-3.06, 0.84, 0.0);
pub fn sub(k: &mut K) {
    let (yellow, deep, dark, steel) = (she(0xf3c13a), she(0xc7922a), mat(0x2a2d33), met(0x8f979e)); let y = 0.84;
    // The pressure hull: the collar, a drum, a long round tail. A white band with a thin line, a darker belly.
    let line = [(-3.30f32, 0.20f32), (-3.05, 0.34), (-2.60, 0.56), (-2.0, 0.80), (-1.3, 0.98), (-0.6, 1.05), (0.35, 1.05), (0.62, 1.00), (0.78, 0.90)]; let m = k.n(28);
    // Rings stand where the white band begins and ends.
    let at: &[f32] = match k.d { 0 => &[-3.30, -3.05, -2.6, -2.0, -1.4, -0.95, -0.55, 0.35, 0.62, 0.78], 1 => &[-3.30, -2.6, -1.6, -0.95, -0.55, 0.78], _ => &[-3.30, -2.2, -0.95, -0.55, 0.78] };
    let rows: Vec<Vec<Vec3>> = at.iter().map(|&x| { let r = curve(&line, x); (0..m).map(|i| { let a = i as f32 / m as f32 * TAU; vec3(x, y - r * a.cos(), r * a.sin()) }).collect() }).collect();
    let s = Skin::grid(&rows, true, 50.0).cap(&rows[0], false).to(k.d, 1, |p| p.y - 0.42);
    let d = k.d; s.lay(k, |p, _| if d < 2 && p.y < 0.42 { deep } else if p.x > -0.95 && p.x < -0.55 { she(WHITE) } else { yellow });
    if k.d < 1 { let h = Skin::grid(&rows, true, 50.0); for s in SIDES { for x in [-0.05, 0.28] { h.patch(k, vec2(x, 1.05), vec2(0.22, 0.22), 0.11, s, 0.02, she(0x1d2a33)); } if let Some((p, nn)) = h.reach(vec3(-1.62, 1.0, 0.0), Vec3::Z * s) { k.put(glam::Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z * s, nn), p + nn * 0.02), |k| k.figures("07", vec3(0.0, -0.18, 0.0), 0.38, s, mat(0x2b3a4a))); } } }
    // The collar, the bulkhead behind the seats, and the sphere.
    let cx = 0.78; k.ring(vec3(cx, y, 0.0), Vec3::X, 0.875, 0.085, 30, 6, deep); k.disc(vec3(cx + 0.02, y, 0.0), Vec3::X, 0.86, 24, mat(0x596069));
    let (sx, sr) = (1.26f32, 0.97f32); let a0 = ((cx - sx) / sr).acos(); let rings = k.n(12); let sides = k.n(28);
    let rows: Vec<Vec<Vec3>> = (0..=rings).map(|j| { let a = a0 * (1.0 - j as f32 / rings as f32); let (x, r) = (sx + sr * a.cos(), sr * a.sin()); (0..sides).map(|i| { let t = i as f32 / sides as f32 * TAU; vec3(x, y - r * t.cos(), r * t.sin()) }).collect() }).collect(); Skin::grid(&rows, true, 100.0).lay(k, |_, _| glass());
    // In it: the floor plate, two seats, the stick on the pilot's armrest, a low panel with a screen and dials.
    let floor = 0.13; k.drum(vec3(sx, floor - 0.05, 0.0), 0.63, 0.05, 20, mat(0x4a5159)); let seat = 0.575;
    for z in [0.27, -0.27] { k.seat(vec3(1.02, seat, z), mat(0x39424f), dark); k.bar(vec3(1.02, floor, z), vec3(1.02, seat - 0.12, z), 0.05, 0.05, dark); }
    for s in SIDES { k.bx(vec3(1.06, 0.70, s * 0.53), vec3(0.40, 0.05, 0.08), 0.015, mat(0x39424f)); k.bar(vec3(1.0, 0.3, s * 0.53), vec3(1.0, 0.69, s * 0.53), 0.02, 0.02, dark); } k.bar(vec3(1.20, 0.72, 0.53), vec3(1.22, 0.85, 0.53), 0.014, 0.012, steel); k.ball(vec3(1.222, 0.87, 0.53), vec3(0.024, 0.034, 0.024), mat(0xc9302a));
    let pn = vec3(-0.62, 0.785, 0.0); let pq = Quat::from_rotation_arc(Vec3::Y, pn); k.bar(vec3(1.62, floor, 0.0), vec3(1.70, 0.42, 0.0), 0.05, 0.045, dark); k.tilt(vec3(1.72, 0.50, 0.0), pq, vec3(0.34, 0.07, 0.72), 0.02, mat(0x262a31)); let on = |u: f32, z: f32| vec3(1.72, 0.50, z) + pq * vec3(u, 0.038, 0.0);
    k.tilt(on(0.03, 0.0), pq, vec3(0.20, 0.008, 0.30), 0.0, Ink::new(0x2f7f8c, Mat::Lamp)); for z in [-0.26, 0.26] { k.dial(on(0.04, z), pn, 0.06, mat(0xf2ecd8), met(BRASS)); } for (n, z) in [-0.28, -0.22, 0.22, 0.28].into_iter().enumerate() { k.ball(on(-0.11, z), Vec3::splat(0.014), Ink::new(if n % 2 == 0 { 0x4bd38a } else { 0xe0332a }, Mat::Glow)); }
    // The walk along her back, the hatch and its rail, the mast and lamp.
    k.bx(vec3(-0.85, 1.825, 0.0), vec3(2.5, 0.05, 1.0), 0.015, mat(0x3a3f47)); k.both(|k| k.bx(vec3(-0.85, 1.68, 0.44), vec3(2.4, 0.28, 0.05), 0.0, dark)); k.drum(vec3(-0.55, 1.84, 0.0), 0.36, 0.20, 20, yellow); k.drum(vec3(-0.55, 2.03, 0.0), 0.33, 0.07, 14, deep); k.ring(vec3(-0.55, 2.14, 0.0), Vec3::Y, 0.14, 0.02, 14, 6, steel);
    k.foil(&[rib(-1.15, 1.80, 0.0, 1.05, 0.34), rib(-1.25, 2.35, 0.0, 0.75, 0.24), rib(-1.30, 2.40, 0.0, 0.62, 0.12)], true, |p, _| if p.y > 2.33 { deep } else { yellow }); k.bar(vec3(-1.55, 2.38, 0.0), vec3(-1.55, 2.95, 0.0), 0.028, 0.02, dark); k.lamp(vec3(-1.55, 3.0, 0.0), 0.07, WHITE_LAMP); k.bar(vec3(-1.75, 2.36, 0.0), vec3(-1.95, 2.85, 0.0), 0.010, 0.006, dark);
    k.both(|k| k.pipe(&[vec3(0.30, 1.84, 0.46), vec3(0.22, 2.12, 0.46), vec3(-0.15, 2.12, 0.46), vec3(-0.22, 1.84, 0.46)], 0.018, 6, steel));
    // Tail: the fixed part of the cross, the shroud round the stern screw.
    for q in 0..4 { k.put(glam::Mat4::from_translation(vec3(0.0, y, 0.0)) * glam::Mat4::from_rotation_x(q as f32 * FRAC_PI_2), |k| k.foil(&[rib(-2.45, 0.35, 0.0, 0.60, 0.07), rib(-2.72, 0.92, 0.0, 0.34, 0.05)], true, |_, _| deep)); } k.ring(vec3(-3.50, y, 0.0), Vec3::X, 0.36, 0.045, 24, 7, met(BRASS)); for q in 0..4 { let (s, c) = (FRAC_PI_2 * q as f32 + PI / 4.0).sin_cos(); k.bar(vec3(-3.22, y + 0.12 * c, 0.12 * s), vec3(-3.48, y + 0.35 * c, 0.35 * s), 0.02, 0.02, dark); }
    // Thrusters either side in their ducts on pylons; skids under the belly; tanks along the flanks; lamps on a bar.
    k.both(|k| {
        k.pod(vec3(-1.60, 0.66, 1.30), &[(-0.26, 0.10), (0.0, 0.15), (0.36, 0.13), (0.50, 0.0)], 1.0, 1.0, 14, dark); k.ring(vec3(-1.98, 0.66, 1.30), Vec3::X, 0.29, 0.04, 22, 7, met(BRASS)); for q in 0..3 { let (s, c) = (TAU / 3.0 * q as f32).sin_cos(); k.bar(vec3(-1.78, 0.66 + 0.1 * c, 1.30 + 0.1 * s), vec3(-1.94, 0.66 + 0.29 * c, 1.30 + 0.29 * s), 0.015, 0.015, dark); } k.plank(vec3(-1.55, 0.72, 0.80), vec3(-1.55, 0.68, 1.22), 0.34, 0.07, 0.015, deep);
        k.pipe(&[vec3(-2.2, -0.42, 0.62), vec3(1.15, -0.42, 0.62), vec3(1.55, -0.32, 0.60), vec3(1.82, -0.10, 0.55)], 0.055, 8, dark); for x in [-1.85, -0.55, 0.45] { k.bar(vec3(x, -0.40, 0.62), vec3(x, 0.10, 0.52), 0.035, 0.04, dark); }
        k.pod(vec3(-0.55, 0.06, 0.92), &[(-1.15, 0.0), (-1.05, 0.13), (-0.9, 0.18), (0.8, 0.18), (0.95, 0.13), (1.05, 0.0)], 1.0, 1.0, 12, deep);
        k.bar(vec3(0.70, 1.28, 0.78), vec3(0.98, 1.42, 1.08), 0.03, 0.03, dark); k.bar(vec3(0.94, 1.42, 1.08), vec3(1.12, 1.41, 1.09), 0.075, 0.095, dark); k.disc(vec3(1.125, 1.41, 1.09), Vec3::X, 0.085, 14, Ink::new(WHITE_LAMP, Mat::Lamp));
        k.bar(vec3(0.70, 0.22, 0.70), vec3(0.98, 0.14, 0.94), 0.03, 0.03, dark); k.bar(vec3(0.94, 0.14, 0.94), vec3(1.12, 0.13, 0.95), 0.07, 0.09, dark); k.disc(vec3(1.125, 0.13, 0.95), Vec3::X, 0.08, 14, Ink::new(WHITE_LAMP, Mat::Lamp));
    });
    // The claw, folded under the sphere to starboard, and the sample basket beside it.
    let (a, b, c) = (vec3(0.85, -0.18, 0.28), vec3(1.55, -0.36, 0.34), vec3(2.10, -0.14, 0.16)); k.ball(a, Vec3::splat(0.09), steel); k.bar(a, b, 0.055, 0.045, yellow); k.ball(b, Vec3::splat(0.07), steel); k.bar(b, c, 0.04, 0.035, yellow); k.ball(c, Vec3::splat(0.055), steel); for s in SIDES { k.pipe(&[c, c + vec3(0.12, 0.02, s * 0.09), c + vec3(0.26, 0.03, s * 0.02)], 0.018, 6, dark); }
    k.bx(vec3(1.45, -0.34, -0.28), vec3(0.55, 0.03, 0.50), 0.0, steel); for (p, s) in [(vec3(1.45, -0.26, -0.53), vec3(0.55, 0.16, 0.02)), (vec3(1.45, -0.26, -0.03), vec3(0.55, 0.16, 0.02)), (vec3(1.725, -0.26, -0.28), vec3(0.02, 0.16, 0.50)), (vec3(1.175, -0.26, -0.28), vec3(0.02, 0.16, 0.50))] { k.bx(p, s, 0.0, steel); }
}
pub fn sub_rudder(k: &mut K) { let i = she(0xc7922a); for s in SIDES { k.foil(&[rib(0.02, s * 0.36, 0.0, 0.28, 0.05), rib(0.0, s * 0.95, 0.0, 0.24, 0.035)], true, |_, _| i); } }
pub fn sub_planes(k: &mut K) { let i = she(0xc7922a); for s in SIDES { k.foil(&[rib(0.02, 0.0, s * 0.36, 0.28, 0.05), rib(0.0, 0.0, s * 0.95, 0.24, 0.035)], false, |_, _| i); } }
