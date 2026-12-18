//! What rides on air over the water: the little rescue hovercraft and the SR.N6 ferry. Their skirts' hems are at y = 0.
use super::boats::{GREEN_LAMP, RED_LAMP, WHITE_LAMP, lifebuoy};
use super::{glass, mat, met, pane, she, shop::*};
use crate::shapes::Ink;
use fas_draw::Mat;
use glam::{Mat4, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

const CHROME: u32 = 0xc3c9ce;
/// A hull seen from above: half its length and breadth, how long the round of its bow is, the radius of its stern's
/// corners. `n` places evenly round it from the stem by starboard, each with the way out.
fn plan(hx: f32, hz: f32, bow: f32, stern: f32, n: usize) -> Vec<(Vec2, Vec2)> {
    let mut d: Vec<Vec2> = vec![];
    for j in 0..=40 { let (s, c) = (j as f32 / 40.0 * FRAC_PI_2).sin_cos(); d.push(vec2(hx - bow + bow * c, hz * s)); }
    for j in 0..=12 { let (s, c) = (j as f32 / 12.0 * FRAC_PI_2).sin_cos(); d.push(vec2(-hx + stern - stern * s, hz - stern + stern * c)); }
    let port: Vec<Vec2> = d.iter().rev().map(|p| vec2(p.x, -p.y)).collect();
    d.extend(port);
    let long: f32 = d.windows(2).map(|w| w[0].distance(w[1])).sum();
    let at = |l: f32| { let mut l = l.rem_euclid(long); for w in d.windows(2) { let s = w[0].distance(w[1]); if l <= s && s > 0.0 { return w[0].lerp(w[1], l / s); } l -= s; } d[0] };
    (0..n).map(|j| { let l = long * j as f32 / n as f32; let e = long * 0.004; let t = (at(l + e) - at(l - e)).normalize_or(Vec2::Y); (at(l), vec2(t.y, -t.x)) }).collect()
}
/// A ring of points off a plan: `o` out from it at a height.
fn round(p: &[(Vec2, Vec2)], o: f32, y: f32) -> Vec<Vec3> { p.iter().map(|(a, n)| { let q = *a + *n * o; vec3(q.x, y, q.y) }).collect() }
/// A bag of rubber in segments, drawn in at each seam.
fn skirt(k: &mut K, p: &[(Vec2, Vec2)], line: &[(f32, f32)], seam: f32, ink: impl Fn(usize, f32) -> Ink) {
    let few: Vec<(f32, f32)> = line.iter().copied().enumerate().filter(|(n, _)| k.d < 2 || n % 3 == 0 || n + 1 == line.len()).map(|q| q.1).collect(); let line = &few[..];
    let rows: Vec<Vec<Vec3>> = line.iter().map(|&(o, y)| p.iter().enumerate().map(|(j, (a, n))| { let q = *a + *n * (o - if j % 2 == 0 { seam } else { 0.0 }); vec3(q.x, y, q.y) }).collect()).collect();
    Skin::default().cap(&round(p, line[0].0, 0.04), false).lay(k, |_, _| mat(0x1a1c20));
    let (a, b) = Skin::segments(&rows, 62.0, |j| j / 2 % 2 == 0);
    a.lay(k, |m, _| ink(0, m.y));
    b.lay(k, |m, _| ink(1, m.y));
}

// ---- The little one ----
pub const FAN: Vec3 = vec3(-1.45, 1.36, 0.0);
pub const LIFT: Vec3 = vec3(0.72, 0.93, 0.0);
pub const VANES: [Vec3; 3] = [vec3(-1.86, 1.36, 0.33), vec3(-1.86, 1.36, 0.0), vec3(-1.86, 1.36, -0.33)];
pub fn hover(k: &mut K) {
    let (yellow, black, orange, grey, chrome) = (she(0xf2c12e), mat(0x22252a), she(0xee7a24), mat(0x4a5159), met(CHROME));
    let p = plan(2.04, 0.94, 0.95, 0.32, match k.d { 0 => 28, 1 => 16, _ => 12 });
    skirt(k, &p, &[(-0.14, 0.0), (0.02, 0.0), (0.13, 0.09), (0.205, 0.22), (0.205, 0.34), (0.14, 0.46), (-0.02, 0.52)], if k.d < 1 { 0.022 } else { 0.0 }, |n, _| mat(if n % 2 == 0 { 0x24272c } else { 0x30343a }));
    let hull: Vec<Vec<Vec3>> = (match k.d { 0 => &[(-0.03f32, 0.44f32), (0.0, 0.585), (0.0, 0.63), (0.0, 0.665), (0.0, 0.70), (-0.05, 0.75), (-0.13, 0.72)][..], 1 => &[(-0.03, 0.44), (0.0, 0.585), (0.0, 0.70), (-0.05, 0.75), (-0.13, 0.72)], _ => &[(0.0, 0.44), (-0.02, 0.74)] }).iter().map(|&(o, y)| round(&p, o, y)).collect();
    let k_fine = k.fine(); Skin::grid(&hull, true, 40.0).cap(&hull[hull.len() - 1], true).lay(k, |p, n| if n.y > 0.95 && p.y < 0.73 { grey } else if k_fine && p.y > 0.585 && p.y < 0.63 { black } else if k_fine && p.y > 0.63 && p.y < 0.665 { orange } else { yellow });
    if k.d < 1 { k.pipe(&{ let mut r = round(&p, 0.02, 0.50); r.push(r[0]); r }, 0.022, 3, black); }
    // The bow: a smooth hump over the lift fan with its round mouth, and a tray for the rescue gear before it.
    let m = k.n(20); let (hx, hw) = (0.80f32, 0.66f32);
    let hump: Vec<Vec<Vec3>> = [(1.0f32, 0.71f32), (0.96, 0.80), (0.86, 0.89), (0.70, 0.945), (0.48, 0.96)].iter().map(|&(r, y)| (0..m).map(|j| { let (s, c) = (j as f32 / m as f32 * TAU).sin_cos(); let q = vec2(c.signum() * c.abs().powf(0.8), s.signum() * s.abs().powf(0.8)); vec3(hx + q.x * (0.74 * r), y, q.y * hw * r) }).collect()).collect();
    Skin::grid(&hump, true, 50.0).cap(&hump[4], true).lay(k, |_, _| yellow);
    k.drum(vec3(LIFT.x, 0.94, 0.0), 0.27, 0.035, 20, black); k.ring(vec3(LIFT.x, 0.985, 0.0), Vec3::Y, 0.26, 0.026, 16, 5, orange);
    if k.fine() { for n in -2..=2 { let d = n as f32 * 0.085; let h = (0.25f32 * 0.25 - d * d).sqrt(); k.bar(vec3(LIFT.x + d, 1.0, -h), vec3(LIFT.x + d, 1.0, h), 0.006, 0.006, chrome); } }
    k.bx(vec3(1.50, 0.86, 0.0), vec3(0.50, 0.04, 0.62), 0.01, grey); k.both(|k| { k.pipe(&[vec3(1.26, 0.86, 0.31), vec3(1.26, 1.0, 0.31), vec3(1.74, 1.0, 0.31), vec3(1.74, 0.80, 0.31)], 0.013, 6, chrome); k.bar(vec3(1.50, 0.86, 0.31), vec3(1.50, 1.0, 0.31), 0.010, 0.010, chrome); k.bar(vec3(1.26, 0.70, 0.31), vec3(1.26, 0.87, 0.31), 0.014, 0.014, chrome); }); for x in [1.26, 1.74] { k.bar(vec3(x, 1.0, -0.31), vec3(x, 1.0, 0.31), 0.013, 0.013, chrome); }
    k.bx(vec3(1.50, 0.94, -0.12), vec3(0.36, 0.13, 0.22), 0.03, mat(0xe0332a)); k.bx(vec3(1.50, 0.94, -0.12), vec3(0.05, 0.135, 0.225), 0.0, mat(0xe9e8e0)); lifebuoy(k, vec3(1.48, 0.93, 0.14), Vec3::Y, 0.14);
    k.both(|k| { k.ball(vec3(1.90, 0.70, 0.32), vec3(0.06, 0.045, 0.075), Ink::new(WHITE_LAMP, Mat::Lamp)); k.ring(vec3(1.90, 0.70, 0.32), vec3(0.95, 0.0, 0.3), 0.065, 0.012, 12, 4, black); });
    // Coamings either side with their caps, grab rails and side lights; pads in the footwells.
    k.both(|k| { k.bx(vec3(-0.12, 0.80, 0.80), vec3(1.75, 0.20, 0.15), 0.035, yellow); k.bx(vec3(-0.12, 0.912, 0.80), vec3(1.72, 0.03, 0.17), 0.01, black); k.pipe(&[vec3(0.66, 0.92, 0.80), vec3(0.60, 1.01, 0.80), vec3(-0.84, 1.01, 0.80), vec3(-0.90, 0.92, 0.80)], 0.014, 6, chrome); k.bar(vec3(-0.12, 0.92, 0.80), vec3(-0.12, 1.01, 0.80), 0.012, 0.012, chrome); k.bx(vec3(-0.35, 0.728, 0.45), vec3(1.15, 0.015, 0.40), 0.0, mat(0x33383e)); });
    for (s, c) in [(1.0, GREEN_LAMP), (-1.0, RED_LAMP)] { k.lamp(vec3(0.72, 0.94, s * 0.80), 0.034, c); }
    // The saddle and its hump, the column with the bars, the pod with a dial, the low screen.
    let top = |x: f32| curve(&[(-0.98, 1.18), (-0.82, 1.22), (-0.66, 1.15), (-0.40, 1.12), (-0.12, 1.14), (0.0, 1.06)], x); let ns = k.n(14);
    let rows: Vec<Vec<Vec3>> = (0..=ns).map(|j| { let x = -0.98 + 0.98 * j as f32 / ns as f32; let h = top(x); let w = curve(&[(-0.98, 0.14), (-0.7, 0.18), (0.0, 0.13)], x); [(1.25, 0.72), (1.15, h - 0.16), (1.0, h - 0.05), (0.7, h), (-0.7, h), (-1.0, h - 0.05), (-1.15, h - 0.16), (-1.25, 0.72)].iter().map(|&(z, y): &(f32, f32)| vec3(x, y, z * w)).collect() }).collect();
    Skin::grid(&rows, false, 48.0).cap(&rows[0], false).cap(&rows[ns as usize], true).lay(k, |p, n| if n.y > 0.85 && p.z.abs() < 0.09 { orange } else { mat(0x2a2d33) });
    k.bx(vec3(0.27, 0.86, 0.0), vec3(0.24, 0.26, 0.36), 0.04, black); k.bar(vec3(0.24, 0.96, 0.0), vec3(0.06, 1.28, 0.0), 0.045, 0.035, black); k.bx(vec3(0.06, 1.30, 0.0), vec3(0.10, 0.06, 0.16), 0.02, grey); k.dial(vec3(0.012, 1.325, 0.0), vec3(-0.75, 0.66, 0.0), 0.032, mat(0xf2ecd8), chrome);
    k.both(|k| { k.pipe(&[vec3(0.06, 1.30, 0.0), vec3(0.06, 1.33, 0.14), vec3(0.0, 1.31, 0.34)], 0.014, 6, chrome); k.bar(vec3(0.026, 1.319, 0.23), vec3(-0.005, 1.308, 0.355), 0.021, 0.021, black); });
    let (a, b) = (vec3(0.46, 0.99, 0.24), vec3(0.30, 1.20, 0.19)); let mm = vec3(1.0, 1.0, -1.0); k.sheet(a, a * mm, b * mm, b, glass()); k.pipe(&[a, b, b * mm, a * mm], 0.010, 5, black);
    // The engine under its cowl behind, louvred, with its exhaust and the belt's housing up to the shaft.
    k.bx(vec3(-1.12, 0.94, 0.0), vec3(0.26, 0.46, 0.62), 0.05, yellow); k.both(|k| { for n in 0..3 { k.bx(vec3(-1.12, 0.92 + n as f32 * 0.07, 0.312), vec3(0.18, 0.03, 0.012), 0.0, black); } k.pipe(&[vec3(-1.06, 0.84, 0.30), vec3(-1.08, 0.84, 0.44), vec3(-1.20, 0.80, 0.56)], 0.032, 7, met(0x7a5a44)); });
    k.plank(vec3(-1.18, 1.05, 0.0), vec3(-1.28, 1.38, 0.0), 0.14, 0.12, 0.02, black); k.bar(vec3(-1.24, FAN.y, 0.0), vec3(-1.42, FAN.y, 0.0), 0.045, 0.045, chrome);
    // The thrust duct: yellow without, dark within, a guard over its mouth, struts to the deck, number boards, a light bar.
    let (ri, ro, hd) = (0.575f32, 0.635f32, 0.25f32); let nd = k.n(34);
    let rows: Vec<Vec<Vec3>> = [(hd, ri + 0.01), (hd + 0.03, ri + 0.035), (hd, ro), (0.0, ro), (-hd, ro - 0.015), (-hd, ri), (0.0, ri), (hd, ri + 0.01)].iter().rev().map(|&(x, r)| (0..nd).map(|j| { let (s, c) = (j as f32 / nd as f32 * TAU).sin_cos(); vec3(FAN.x + x, FAN.y - r * c, r * s) }).collect()).collect();
    let d = k.d; let rim = |p: Vec3| vec2(p.y - FAN.y, p.z).length(); Skin::grid(&rows.into_iter().rev().map(|mut r: Vec<Vec3>| { r.reverse(); r }).collect::<Vec<_>>(), true, 50.0).lay(k, |p, n| if d == 0 && rim(p) < ri + 0.006 || n.dot(vec3(0.0, p.y - FAN.y, p.z)) < -0.3 * rim(p) { mat(0x33383e) } else if p.x > FAN.x + hd - 0.005 { orange } else { yellow });
    let gx = FAN.x + hd + 0.035; if k.d < 1 { k.ring(vec3(gx, FAN.y, 0.0), Vec3::X, 0.34, 0.008, 24, 3, chrome); for j in 0..4 { let (s, c) = (j as f32 * FRAC_PI_2 * 0.5 + 0.39).sin_cos(); k.bar(vec3(gx, FAN.y - c * 0.6, -s * 0.6), vec3(gx, FAN.y + c * 0.6, s * 0.6), 0.008, 0.008, chrome); } }
    k.both(|k| { k.plank(vec3(FAN.x, 1.12, 0.60), vec3(FAN.x + 0.05, 0.72, 0.72), 0.16, 0.04, 0.0, black); k.bar(vec3(-1.62, 0.84, 0.30), vec3(-1.78, 0.72, 0.42), 0.02, 0.02, black); });
    for s in SIDES { k.bx(vec3(FAN.x, FAN.y, s * 0.645), vec3(0.42, 0.42, 0.014), 0.0, orange); k.bx(vec3(FAN.x, FAN.y, s * 0.650), vec3(0.37, 0.37, 0.014), 0.0, mat(0xe9e8e0)); k.figures("27", vec3(FAN.x, FAN.y - 0.13, s * 0.660), 0.26, s, black); }
    k.bx(vec3(FAN.x, FAN.y + ro + 0.03, 0.0), vec3(0.13, 0.05, 0.66), 0.01, black); for (n, z) in [-0.24, -0.08, 0.08, 0.24].into_iter().enumerate() { k.ball(vec3(FAN.x + 0.05, FAN.y + ro + 0.055, z), vec3(0.045, 0.04, 0.065), Ink::new(if n % 3 == 0 { 0xf0a030 } else { WHITE_LAMP }, Mat::Lamp)); }
    // The frame the vanes hang in.
    for y in [FAN.y + 0.50, FAN.y - 0.50] { k.bar(vec3(VANES[0].x, y, -0.36), vec3(VANES[0].x, y, 0.36), 0.018, 0.018, black); for z in [-0.33, 0.33] { k.bar(vec3(FAN.x - hd, y, z * 0.95), vec3(VANES[0].x, y, z), 0.014, 0.014, black); } } k.lamp(vec3(VANES[0].x, FAN.y + 0.56, 0.0), 0.035, WHITE_LAMP);
}
pub fn hover_fan(k: &mut K) { k.prop(Prop { blades: 6, r: 0.555, chord: 0.14, hub: 0.11, nose: 1.0, blade: mat(0x2a2d33), tip: mat(0xee7a24), spin: she(0xee7a24) }); }
pub fn vane(k: &mut K, z: f32) { let h = (0.56f32 * 0.56 - z * z).max(0.04).sqrt() - 0.04; k.foil_cut(&[rib(0.03, h, 0.0, 0.34, 0.045), rib(0.03, -h, 0.0, 0.34, 0.045)], true, |s| s.cut(|p| p.x + 0.23), |p, _| if p.x < -0.23 { she(0xee7a24) } else { mat(0x2a2d33) }); }
/// A fan lying flat under its grille, turning about y.
pub fn lift(k: &mut K, r: f32, hub: Ink) { for n in 0..7 { k.put(Mat4::from_rotation_y(n as f32 / 7.0 * TAU), |k| k.tilt(vec3(r * 0.6, 0.0, 0.0), Quat::from_rotation_x(0.5), vec3(r * 0.74, r * 0.03, r * 0.3), 0.0, met(0x8f979e))); } k.drum(vec3(0.0, -r * 0.08, 0.0), r * 0.26, r * 0.2, 12, hub); }

// ---- The SR.N6 ----
const S: f32 = 0.85;
pub const SRN_PROP: Vec3 = vec3(-5.58, 2.975, 0.0);
pub const SRN_RUDDERS: [Vec3; 2] = [vec3(-6.0, 2.975, 0.72), vec3(-6.0, 2.975, -0.72)];
pub const SRN_LIFT: Vec3 = vec3(-4.12, 2.36, 0.0);
pub fn srn6(k: &mut K) { k.put(Mat4::from_scale(Vec3::splat(S)), srn6_true); }
/// In the ferry's own size, as she is in the drawings.
fn srn6_true(k: &mut K) {
    let (red, white, pale, navy, gold, black, grey, chrome) = (she(0xb82a1f), she(0xeeeee8), she(0xd5d8d6), she(0x22345c), mat(0xe0ac2c), mat(0x22252a), mat(0x4f575f), met(CHROME)); let g = pane(k.d);
    let p = plan(6.95, 3.0, 2.9, 1.0, match k.d { 0 => 40, 1 => 20, _ => 12 }); let cut = if k.d < 1 { 0.06 } else { 0.0 };
    // The bag, and under it the fringe of fingers.
    skirt(k, &p, &[(-0.14, 0.0), (0.16, 0.0), (0.34, 0.36), (0.46, 0.80)], cut, |n, _| mat(if n % 2 == 0 { 0x2c3036 } else { 0x373b42 }));
    skirt(k, &p, &[(0.44, 0.76), (0.52, 0.84), (0.52, 1.02), (0.42, 1.20), (0.20, 1.31), (-0.05, 1.33)], 0.0, |_, y| mat(0x24272c).tone(if y < 0.86 { 1.5 } else { 1.0 }));
    let tank: Vec<Vec<Vec3>> = (match k.d { 0 => &[(0.0f32, 1.28f32), (0.0, 1.60), (0.07, 1.62), (0.07, 1.74), (-0.05, 1.76)][..], 1 => &[(0.0, 1.28), (0.0, 1.61), (0.05, 1.75)], _ => &[(0.0, 1.28), (0.05, 1.75)] }).iter().map(|&(o, y)| round(&p, o, y)).collect(); Skin::grid(&tank, true, 35.0).cap(&tank[tank.len() - 1], true).lay(k, |p, n| if n.y > 0.95 { grey } else if p.y > 1.605 { black } else { red });
    k.both(|k| { k.ball(vec3(6.72, 1.48, 0.85), vec3(0.07, 0.10, 0.13), Ink::new(WHITE_LAMP, Mat::Lamp)); k.pipe(&[vec3(-4.2, 1.75, 2.82), vec3(-4.2, 2.12, 2.82), vec3(4.0, 2.12, 2.82), vec3(4.9, 2.12, 2.45), vec3(4.9, 1.75, 2.45)], 0.032, 6, chrome); for x in [-2.2, -0.2, 1.8, 3.8] { k.bar(vec3(x, 1.75, 2.82), vec3(x, 2.12, 2.82), 0.028, 0.028, chrome); } for x in [5.2, -6.2] { k.bx(vec3(x, 1.84, 1.5), vec3(0.36, 0.07, 0.10), 0.0, black); k.bx(vec3(x, 1.79, 1.5), vec3(0.12, 0.12, 0.08), 0.0, black); } });
    // The cabin: round at the fore end, windows down each side, its lower wall red under a navy and gold line.
    let side = |x0: f32, n: usize| (0..=n).map(move |j| x0 - 0.70 * j as f32); let mut foot: Vec<Vec2> = vec![vec2(4.80, 0.55), vec2(4.45, 1.25), vec2(3.75, 1.90), vec2(2.95, 2.18)]; foot.extend(side(2.30, match k.d { 0 => 8, _ => 1 }).map(|x| vec2(x, 2.20))); foot.push(vec2(-4.0, 2.20)); foot.push(vec2(-4.2, 2.0)); let port: Vec<Vec2> = foot.iter().rev().map(|p| vec2(p.x, -p.y)).collect(); let half = foot.len(); foot.extend(port); let c = foot.len();
    let row = |y: f32, f: f32| -> Vec<Vec3> { foot.iter().map(|q| vec3(q.x - f * (q.x / 4.8).max(0.0), y, q.y - q.y.signum() * f * 0.6)).collect() };
    let rows = [row(1.74, 0.0), row(2.22, 0.0), row(2.36, 0.0), row(2.44, 0.0), row(2.60, 0.02), row(3.12, 0.08), row(3.34, 0.10), row(3.45, 0.16)]; let d = k.d;
    // Which of them are worth having from here.
    let have: &[usize] = if d < 2 { &[0, 1, 2, 3, 4, 5, 6, 7] } else { &[0, 3, 4, 5, 7] }; let rows: Vec<Vec<Vec3>> = have.iter().map(|n| rows[*n].clone()).collect();
    k.house(&rows, true, |r, n| { let j = if n < half { n } else { c - 2 - n.min(c - 2) }; match have[r] { 0 => Cell::Solid(red), 1 => Cell::Solid(navy), 2 => Cell::Solid(gold), 4 if d < 1 && (1..=10).contains(&j) && n < c - 1 => Cell::Glass(g), 4 if d > 0 => Cell::Solid(g), _ => Cell::Solid(white) } }, if d < 1 { 0.045 } else { 0.0 }, white, mat(0xb9b09a), 32.0);
    Skin::default().cap(&rows[rows.len() - 1], true).to(k.d, 0, |p| p.x - 2.25).to(k.d, 0, |p| p.z - 1.57).to(k.d, 0, |p| p.z + 1.57).to(d, 0, |p| 0.38 * p.x + 0.55 * p.z - 2.25).to(d, 0, |p| 0.38 * p.x - 0.55 * p.z - 2.25).keep(|p| d > 0 || p.x < 2.25 || p.z.abs() > 1.57 || 0.38 * p.x + 0.55 * p.z.abs() > 2.25).lay(k, |_, _| pale);
    if k.d < 1 { k.bx(vec3(0.1, 2.0, 0.0), vec3(8.0, 0.06, 4.2), 0.0, mat(0x5a626a)); for s in SIDES { for n in 0..8 { let x = 2.6 - n as f32 * 0.82; k.bx(vec3(x, 2.40, s * 1.25), vec3(0.5, 0.14, 1.5), 0.0, mat(0x36506a)); k.tilt(vec3(x - 0.26, 2.74, s * 1.25), Quat::from_rotation_z(0.16), vec3(0.1, 0.6, 1.5), 0.0, mat(0x36506a)); } } }
    // The loading door aft to starboard; her number; a lifebuoy a side.
    k.bx(vec3(-3.55, 2.52, 2.22), vec3(0.80, 1.42, 0.06), 0.0, navy); k.bx(vec3(-3.55, 2.52, 2.235), vec3(0.68, 1.30, 0.06), 0.0, pale); k.bx(vec3(-3.55, 2.86, 2.25), vec3(0.32, 0.38, 0.06), 0.0, she(0x1d2a33)); k.bx(vec3(-3.80, 2.42, 2.28), vec3(0.04, 0.18, 0.04), 0.0, chrome); k.bx(vec3(-3.55, 1.80, 2.48), vec3(0.8, 0.10, 0.4), 0.0, black); lifebuoy(k, vec3(-3.45, 2.95, -2.24), -Vec3::Z, 0.26);
    for s in SIDES { k.figures("N6", vec3(1.2, 1.80, s * 2.212), 0.36, s, white); }
    // The control cabin on the roof forward: a wide band of glass, a navy brow, the searchlight and the radar.
    let front: [(Vec2, f32); 5] = [(vec2(4.62, 0.50), 1.0), (vec2(4.30, 1.12), 0.9), (vec2(3.75, 1.50), 0.5), (vec2(2.95, 1.55), 0.0), (vec2(2.20, 1.55), 0.0)];
    let ring = |y: f32, rake: f32, o: f32| -> Vec<Vec3> { let mut v: Vec<Vec3> = front.iter().map(|(q, f)| vec3(q.x - rake * f + o * f, y, q.y - rake * 0.2 + o)).collect(); let m: Vec<Vec3> = v.iter().rev().map(|p| *p * vec3(1.0, 1.0, -1.0)).collect(); v.extend(m); v };
    let rows = [ring(2.99, 0.0, 0.0), ring(3.80, 0.0, 0.0), ring(4.66, 0.30, 0.0), ring(4.70, 0.24, 0.05), ring(4.86, 0.30, 0.05), ring(4.92, 0.50, -0.10)];
    k.house(&rows, true, |r, n| match r { 1 if n == 4 => Cell::Solid(white), 1 if d > 0 => Cell::Solid(g), 1 => Cell::Glass(g), 2..=3 => Cell::Solid(navy), 4 => Cell::Solid(pale), _ => Cell::Solid(white) }, if d < 1 { 0.032 } else { 0.0 }, navy, mat(0x8d949b), 28.0); Skin::default().cap(&rows[5], true).lay(k, |_, _| pale); if k.d == 0 { Skin::default().cap(&ring(4.84, 0.3, 0.03), false).lay(k, |_, _| mat(0x8d949b)); }
    k.bx(vec3(4.02, 4.96, 0.0), vec3(0.22, 0.10, 0.22), 0.0, black); k.bar(vec3(3.94, 5.09, 0.0), vec3(4.14, 5.09, 0.0), 0.09, 0.13, black); k.disc(vec3(4.145, 5.09, 0.0), Vec3::X, 0.12, 12, Ink::new(WHITE_LAMP, Mat::Lamp)); k.bar(vec3(3.0, 4.9, 0.0), vec3(3.0, 5.16, 0.0), 0.06, 0.05, black); k.bx(vec3(3.0, 5.20, 0.0), vec3(0.14, 0.09, 1.15), 0.02, black); k.bar(vec3(2.4, 4.9, 1.1), vec3(2.25, 6.1, 1.1), 0.02, 0.008, black);
    for (s, c) in [(1.0, GREEN_LAMP), (-1.0, RED_LAMP)] { k.lamp(vec3(3.3, 4.78, s * 1.66), 0.085, c); }
    if k.d < 1 { // Within it: the floor, two seats, the console low before the glass, wheel and levers.
        Skin::default().cap(&ring(3.0, 0.0, -0.01), true).lay(k, |_, _| grey); let seat = vec3(3.28, 3.44, 0.0); let sc = Mat4::from_scale(Vec3::splat(1.0 / S)); k.put(Mat4::from_translation(seat) * sc, |k| k.seat(Vec3::ZERO, mat(0x22345c), black)); k.bar(vec3(3.28, 3.0, 0.0), vec3(3.28, 3.32, 0.0), 0.07, 0.07, chrome); k.put(Mat4::from_translation(vec3(2.75, 3.40, 0.95)) * sc, |k| k.seat(Vec3::ZERO, mat(0x22345c), black));
        k.bx(vec3(4.20, 3.38, 0.0), vec3(0.34, 0.76, 1.7), 0.03, mat(0x33383e)); k.tilt(vec3(4.10, 3.80, 0.0), Quat::from_rotation_z(0.45), vec3(0.40, 0.04, 1.75), 0.01, mat(0x24272c)); let f = vec3(-0.435, 0.90, 0.0); let on = |u: f32, z: f32| vec3(4.10, 3.80, z) + vec3(0.90 * u, 0.435 * u, 0.0) + f * 0.028;
        for (u, z, r) in [(0.05, -0.28, 0.075), (0.05, 0.28, 0.075), (0.06, -0.47, 0.055), (0.06, 0.47, 0.055), (-0.10, -0.47, 0.05), (-0.10, 0.47, 0.05)] { k.dial(on(u, z), f, r, mat(0xf2ecd8), chrome); } k.tilt(on(0.04, 0.0), Quat::from_rotation_z(0.45), vec3(0.18, 0.01, 0.30), 0.0, Ink::new(0x2f7f6c, Mat::Lamp)); for (n, z) in [0.64, 0.70, 0.76].into_iter().enumerate() { let t = on(-0.08, z) + f * 0.16; k.bar(on(-0.02, z), t, 0.010, 0.010, chrome); k.ball(t, Vec3::splat(0.024), mat([0xc9302a, 0x1c1f23, 0xe0ac2c][n])); }
        k.wheel(vec3(3.80, 3.90, 0.0), vec3(-0.90, 0.44, 0.0), 0.20, mat(0x1c1f23), chrome, 3);
    }
    // The rack on the roof, the engine house aft with its louvres, the fan's mouth, exhausts.
    for n in 0..7 { k.bx(vec3(-3.4 + n as f32 * 0.85, 3.50, 0.0), vec3(0.15, 0.06, 3.3), 0.0, grey); } k.both(|k| { k.pipe(&[vec3(-3.6, 3.45, 1.70), vec3(-3.6, 3.80, 1.70), vec3(1.8, 3.80, 1.70), vec3(1.8, 3.45, 1.70)], 0.03, 6, chrome); for x in [-1.8, 0.0] { k.bar(vec3(x, 3.45, 1.70), vec3(x, 3.80, 1.70), 0.026, 0.026, chrome); } }); for x in [-3.6, 1.8] { k.bar(vec3(x, 3.80, -1.70), vec3(x, 3.80, 1.70), 0.03, 0.03, chrome); }
    k.bx(vec3(-1.0, 3.66, -0.55), vec3(1.5, 0.28, 0.9), 0.05, mat(0xee7a24)); k.bx(vec3(0.6, 3.64, 0.6), vec3(0.9, 0.24, 0.8), 0.05, mat(0xe9e8e0));
    k.bx(vec3(-5.2, 2.22, 0.0), vec3(2.2, 0.96, 3.0), 0.10, pale); k.bx(vec3(-5.2, 2.60, 0.0), vec3(2.22, 0.13, 3.02), 0.0, navy); k.both(|k| { for n in 0..5 { k.tilt(vec3(-5.95 + n as f32 * 0.36, 2.15, 1.505), Quat::from_rotation_x(0.3), vec3(0.28, 0.30, 0.03), 0.0, grey); } k.pipe(&[vec3(-5.5, 2.55, 1.10), vec3(-5.6, 2.95, 1.15), vec3(-5.85, 3.12, 1.26)], 0.14, 9, met(0x5a4a40)); });
    k.ring(vec3(SRN_LIFT.x / S, 2.74, 0.0), Vec3::Y, 0.58, 0.07, 24, 7, black); k.disc(vec3(SRN_LIFT.x / S, 2.715, 0.0), Vec3::Y, 0.56, 18, mat(0x15171a)); for dz in [-0.3f32, 0.0, 0.3] { let h = (0.58f32 * 0.58 - dz * dz).sqrt(); k.bar(vec3(SRN_LIFT.x / S - h, 2.85, dz), vec3(SRN_LIFT.x / S + h, 2.85, dz), 0.018, 0.018, grey); }
    // The pylon to the gearbox, the beacon, the booms the rudders stand on.
    k.foil(&[rib(-4.95, 2.6, 0.0, 1.7, 0.75), rib(-5.35, 3.45, 0.0, 1.15, 0.62), rib(-5.55, 4.0, 0.0, 0.8, 0.40)], true, |_, _| white); k.pod(vec3(0.0, SRN_PROP.y / S, 0.0), &[(-6.45, 0.28), (-6.2, 0.34), (-5.6, 0.36), (-5.1, 0.22), (-4.9, 0.0)], 1.0, 1.0, 16, white); k.ring(vec3(-6.1, SRN_PROP.y / S, 0.0), Vec3::X, 0.335, 0.03, 18, 5, red); k.bx(vec3(-5.95, 4.02, 0.0), vec3(0.5, 0.06, 0.34), 0.0, red); k.lamp(vec3(-5.95, 4.12, 0.0), 0.08, RED_LAMP);
    let z = SRN_RUDDERS[0].z / S; k.both(|k| { k.plank(vec3(-6.1, 2.35, z), vec3(-7.25, 2.35, z), 0.14, 0.16, 0.0, grey); k.foil_cut(&[rib(-6.72, 4.75, 0.0, 0.36, 0.07), rib(-6.72, 2.25, 0.0, 0.36, 0.07)].map(|mut r| { r.at.z = z; r }), true, |s| s, |_, _| white); }); for y in [2.35, 4.76] { k.plank(vec3(-6.9, y, -z), vec3(-6.9, y, z), 0.16, 0.07, 0.0, grey); } k.lamp(vec3(-6.95, 4.88, 0.0), 0.08, WHITE_LAMP);
}
pub fn srn_prop(k: &mut K) { k.prop(Prop { blades: 4, r: 1.12, chord: 0.30, hub: 0.24, nose: -1.0, blade: mat(0x2a2d33), tip: mat(0xe8b93a), spin: she(0xeeeee8) }); }
pub fn srn_rudder(k: &mut K) { let d = k.d; k.foil_cut(&[rib(0.0, 1.02, 0.0, 0.42, 0.07), rib(0.0, -0.94, 0.0, 0.42, 0.07)], true, |s| s.to(d, 1, |p| p.y - 0.66).to(d, 0, |p| p.y + 0.58), |p, _| if p.y > 0.66 || d == 0 && p.y < -0.58 { she(0xb82a1f) } else { she(0xeeeee8) }); }
