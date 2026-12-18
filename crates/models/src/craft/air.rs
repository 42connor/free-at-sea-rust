//! The airships: the blimp, and the SSSR-V6. Their cars' bumpers stand at y = 0; the cars are of a person's true size.
use super::boats::{GREEN_LAMP, RED_LAMP, WHITE_LAMP};
use super::{mat, met, pane, she, shop::*};
use crate::shapes::Ink;
use fas_draw::Mat;
use glam::{Mat4, Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// A gasbag about an axis along x: its length, its widest radius, how far aft of the nose that is (of the length), the axis's height.
struct Bag { long: f32, r: f32, fat: f32, y: f32 }
impl Bag {
    fn at(&self, x: f32) -> f32 {
        let t = (0.5 - x / self.long).clamp(0.0, 1.0);
        if t < self.fat { let s = 1.0 - t / self.fat; self.r * (1.0 - s * s).max(0.0).sqrt() } else { let s = (t - self.fat) / (1.0 - self.fat); self.r * (1.0 - s.powf(2.2)).max(0.0).powf(0.85) }
    }
    fn on(&self, x: f32, a: f32, out: f32) -> Vec3 { let r = self.at(x) + out; vec3(x, self.y - r * a.cos(), r * a.sin()) }
    /// Rows closer together toward the ends, where it curves most.
    fn skin(&self, rows: u32, round: u32) -> Skin {
        let r: Vec<Vec<Vec3>> = (0..=rows).map(|j| { let x = -0.5 * self.long * (j as f32 / rows as f32 * PI).cos(); (0..round).map(|i| self.on(x, i as f32 / round as f32 * TAU, 0.0)).collect() }).collect();
        Skin::grid(&r, true, 80.0)
    }
    /// Strips laced into the nose from its cap back to `back`.
    fn battens(&self, k: &mut K, back: f32, n: u32, r: f32, i: Ink) {
        if k.d > 0 { return; }
        let nose = self.long * 0.5; let m = 3;
        for j in 0..n { let a = (j as f32 + 0.5) / n as f32 * TAU; let p: Vec<Vec3> = (0..=m).map(|q| { let t = q as f32 / m as f32; self.on(nose - 0.02 - (nose - back) * t * t, a, r * 0.3) }).collect(); k.pipe(&p, r, 3, i); }
    }
}
/// A car's outline seen from above, its starboard half from the nose aft (x, z, how much it leans with the height), both sides.
fn car(half: &[(f32, f32, f32)], y: f32, lean: f32, o: f32) -> Vec<Vec3> { let mut v: Vec<Vec3> = half.iter().map(|&(x, z, f)| vec3(x + lean * f + o * f.signum() * f.abs().min(1.0), y, z + o)).collect(); let m: Vec<Vec3> = v.iter().rev().map(|p| *p * vec3(1.0, 1.0, -1.0)).collect(); v.extend(m); v }

// ---- The blimp ----
const BLIMP: Bag = Bag { long: 28.8, r: 3.375, fat: 0.4, y: 5.58 };
pub const FANS: [Vec3; 2] = [vec3(-1.44, 1.44, 2.52), vec3(-1.44, 1.44, -2.52)];
pub fn blimp(k: &mut K) {
    let (cream, teal, coral, navy, dark, chrome) = (mat(0xf2ead4), mat(0x2f8f8a), mat(0xe8776a), mat(0x27406a), mat(0x2a2d33), met(0xc3c9ce)); let b = &BLIMP; let g = pane(k.d); let d = k.d;
    // Rings stand where the paint changes, so that nothing has to be cut.
    let at: &[f32] = match d { 0 => &[-14.4, -14.35, -14.1, -13.2, -11.6, -9.4, -6.48, -6.12, -4.2, -2.16, -1.8, 0.8, 3.6, 6.4, 8.8, 10.6, 11.8, 12.3, 13.1, 13.8, 14.2, 14.38, 14.4], 1 => &[-14.4, -14.1, -13.2, -10.0, -6.3, -2.0, 3.0, 8.0, 11.8, 13.4, 14.2, 14.4], _ => &[-14.4, -13.2, -6.3, -2.0, 7.0, 12.0, 14.4] };
    let round = k.n(34); let ringed: Vec<Vec<Vec3>> = at.iter().map(|x| (0..round).map(|i| b.on(*x, i as f32 / round as f32 * TAU, 0.0)).collect()).collect(); let s = Skin::grid(&ringed, true, 80.0);
    s.lay(k, |p, _| { let x = p.x; if !(-13.2..=12.3).contains(&x) { navy } else if x > 11.8 || x > -2.16 && x < -1.8 || x > -6.48 && x < -6.12 { coral } else if x > -6.12 && x < -2.16 { teal } else { cream } });
    b.battens(k, 12.3, 12, 0.045, cream); k.ball(vec3(14.4, b.y, 0.0), vec3(0.16, 0.22, 0.22), chrome); k.lamp(vec3(-14.45, b.y, 0.0), 0.11, WHITE_LAMP); k.drum(vec3(1.8, b.y + b.r - 0.03, 0.0), 0.18, 0.08, 10, dark); k.lamp(vec3(1.8, b.y + b.r + 0.12, 0.0), 0.11, RED_LAMP);
    if k.d < 1 { let hull = b.skin(30, 40); for s in SIDES { let t = "FREE AT SEA"; let n = t.len() as f32; for (j, c) in t.chars().enumerate() { let x = 4.9 + s * (j as f32 - (n - 1.0) * 0.5) * 1.02; if let Some((p, nn)) = hull.near(vec3(x - 0.4, 4.0, if s > 0.0 { 0.0 } else { -9.0 }), vec3(x + 0.4, 8.0, if s > 0.0 { 9.0 } else { 0.0 })).reach(vec3(x, b.y + 0.55, 0.0), Vec3::Z * s) { k.put(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z * s, nn), p + nn * 0.05), |k| k.figures(&c.to_string(), vec3(0.0, -0.65, 0.0), 1.3, s, navy)); } } } }
    // Four fins in an X, their after parts teal, navy at the tips.
    for q in 0..4 { k.put(Mat4::from_translation(vec3(0.0, b.y, 0.0)) * Mat4::from_rotation_x(PI * 0.25 + q as f32 * FRAC_PI_2), |k| k.foil_cut(&[rib(-8.6, 1.5, 0.0, 5.6, 0.34), rib(-11.6, 4.75, 0.0, 2.6, 0.24), rib(-11.9, 5.0, 0.0, 2.2, 0.10)], true, |s| s.cut(|p| p.x + 13.15).to(d, 0, |p| p.y - 4.7), |p, _| if p.y > 4.7 { navy } else if p.x < -13.15 { teal } else { cream })); }
    // The car: teal below a coral line, cream above, glazed round the fore end and with windows down its sides.
    let half: [(f32, f32, f32); 8] = [(5.46, 0.10, 1.0), (5.00, 0.88, 0.8), (4.55, 0.96, 0.2), (3.30, 0.96, 0.0), (2.20, 0.96, 0.0), (1.10, 0.96, 0.0), (-0.10, 0.96, 0.0), (-1.20, 0.90, 0.0)];
    let rows = [car(&half, 0.30, -0.55, -0.06), car(&half, 0.44, -0.40, 0.0), car(&half, 1.22, 0.0, 0.0), car(&half, 1.32, 0.0, 0.015), car(&half, 2.14, -0.52, 0.0), car(&half, 2.42, -0.90, -0.12)];
    k.house(&rows, true, |r, n| match r { 0 => Cell::Solid(dark), 1 => Cell::Solid(teal), 2 => Cell::Solid(coral), 3 if n == 7 => Cell::Solid(cream), 3 if d > 0 => Cell::Solid(g), 3 => Cell::Glass(g), _ => Cell::Solid(cream) }, if d < 1 { 0.024 } else { 0.0 }, cream, mat(0xb9b09a), 30.0);
    Skin::default().cap(&rows[0], false).lay(k, |_, _| dark); if k.d == 0 { Skin::default().cap(&car(&half, 2.16, -0.5, -0.02), false).lay(k, |_, _| mat(0xd8cfb8)); }
    k.ball(vec3(1.6, 2.62, 0.0), vec3(3.4, 0.42, 1.10), cream); k.pod(vec3(2.0, 0.17, 0.0), &[(-2.6, 0.0), (-2.4, 0.30), (2.2, 0.30), (2.6, 0.0)], 0.56, 1.8, 12, mat(0x1f2126)); k.ring(vec3(2.0, 0.02, 0.0), Vec3::X, 0.05, 0.016, 8, 4, chrome);
    k.bx(vec3(-0.65, 1.22, 0.95), vec3(0.78, 1.62, 0.05), 0.0, cream.tone(0.82)); k.bx(vec3(-0.65, 1.22, 0.96), vec3(0.70, 1.54, 0.05), 0.0, cream.tone(0.95)); k.bx(vec3(-0.65, 1.66, 0.972), vec3(0.44, 0.50, 0.04), 0.0, she(0x1d2a33)); k.bx(vec3(-0.36, 1.12, 1.0), vec3(0.12, 0.03, 0.03), 0.0, chrome); k.bx(vec3(-0.65, 0.26, 1.06), vec3(0.6, 0.04, 0.26), 0.0, dark);
    k.ball(vec3(5.02, 0.40, 0.0), vec3(0.10, 0.12, 0.12), Ink::new(WHITE_LAMP, Mat::Lamp)); for (s, c) in [(1.0, GREEN_LAMP), (-1.0, RED_LAMP)] { k.lamp(vec3(4.2, 2.24, s * 0.98), 0.065, c); }
    if k.d < 1 { // Within: floor, the two seats forward and the benches, the panel with its dials, the wheel.
        Skin::default().cap(&car(&half, 0.495, -0.36, -0.02), true).lay(k, |_, _| mat(0x4a5159)); for z in [-0.45, 0.45] { k.seat(vec3(3.30, 0.93, z), navy, dark); k.bx(vec3(3.30, 0.63, z), vec3(0.20, 0.32, 0.20), 0.0, dark); for x in [1.9, 0.6] { k.seat(vec3(x, 0.93, z), teal, dark); k.bx(vec3(x, 0.63, z), vec3(0.20, 0.32, 0.20), 0.0, dark); } }
        let f = vec3(-0.5, 0.866, 0.0); let q = Quat::from_rotation_arc(Vec3::Y, f); k.bx(vec3(4.78, 0.82, 0.0), vec3(0.34, 0.68, 1.50), 0.03, dark); k.tilt(vec3(4.66, 1.17, 0.0), q, vec3(0.36, 0.05, 1.62), 0.015, mat(0x33383e)); let on = |u: f32, z: f32| vec3(4.66, 1.17, z) + q * vec3(u, 0.03, 0.0);
        for (u, z, r) in [(0.06, -0.62, 0.06), (0.06, -0.45, 0.07), (0.06, -0.28, 0.06), (0.06, 0.45, 0.06), (0.06, 0.62, 0.06), (-0.09, -0.06, 0.045), (-0.09, 0.06, 0.045)] { k.dial(on(u, z), f, r, mat(0xf2ecd8), chrome); } k.tilt(on(0.07, 0.08), q, vec3(0.16, 0.01, 0.26), 0.0, Ink::new(0x2f7f6c, Mat::Lamp)); for (n, z) in [-0.08, 0.0, 0.08].into_iter().enumerate() { k.bar(vec3(4.30, 0.95, z), vec3(4.20, 1.14, z), 0.010, 0.010, chrome); k.ball(vec3(4.20, 1.15, z), Vec3::splat(0.024), mat([0xc9302a, 0x1c1f23, 0xe0ac2c][n])); } k.bx(vec3(4.35, 0.72, 0.0), vec3(0.45, 0.46, 0.30), 0.02, dark);
        k.wheel(vec3(4.06, 1.26, -0.45), vec3(-0.94, 0.34, 0.0), 0.18, mat(0x1c1f23), chrome, 3); k.bar(vec3(4.06, 1.26, -0.45), vec3(4.6, 1.05, -0.45), 0.025, 0.03, dark);
    }
    // The fans' ducts on their outriggers, an engine before each.
    for p in FANS { let s = p.z.signum(); let n = k.n(24); let ring: Vec<Vec<Vec3>> = [(0.30f32, 0.735f32), (0.33, 0.77), (0.28, 0.82), (-0.24, 0.80), (-0.30, 0.755), (0.30, 0.735)].iter().map(|&(x, r)| (0..n).map(|j| { let (a, c) = (j as f32 / n as f32 * TAU).sin_cos(); p + vec3(x, r * c, r * a) }).collect()).collect(); Skin::grid(&ring, true, 50.0).lay(k, |q, n| { let o = (q - p).with_x(0.0); if d == 0 && o.length() < 0.738 || n.dot(o) < -0.3 * o.length() { dark } else if (q.x - p.x).abs() > 0.22 { cream } else { teal } });
        k.pod(p, &[(0.10, 0.16), (0.30, 0.24), (0.75, 0.26), (1.05, 0.16), (1.12, 0.0)], 1.0, 1.0, 14, navy); for a in 0..4 { let (c, e) = (a as f32 * FRAC_PI_2 + 0.78).sin_cos(); k.plank(p + vec3(-0.20, 0.0, 0.0), p + vec3(-0.20, c * 0.74, e * 0.74), 0.14, 0.02, 0.0, dark); } k.must(2, |k| k.plank(vec3(-0.4, 1.60, s * 0.90), p + vec3(0.55, 0.05, -s * 0.2), 0.34, 0.09, 0.02, cream)); k.bar(vec3(-0.4, 0.60, s * 0.92), p + vec3(0.1, -0.55, -s * 0.55), 0.045, 0.04, cream); k.bar(vec3(-0.4, 2.1, s * 0.85), p + vec3(0.1, 0.55, -s * 0.55), 0.03, 0.03, cream); }
}
pub fn blimp_fan(k: &mut K) { k.prop(Prop { blades: 5, r: 0.70, chord: 0.22, hub: 0.13, nose: -1.0, blade: mat(0x2a2d33), tip: mat(0xe8776a), spin: mat(0xf2ead4) }); }

// ---- The SSSR-V6 ----
const V6: Bag = Bag { long: 57.6, r: 5.16, fat: 0.38, y: 8.88 };
pub const V6_PROPS: [Vec3; 3] = [vec3(-5.80, 6.18, 6.3), vec3(-5.80, 6.18, -6.3), vec3(-17.80, 3.15, 0.0)];
pub const V6_RUDDER: Vec3 = vec3(-25.8, 8.88, 0.0);
pub const V6_ELEVATOR: Vec3 = vec3(-25.8, 8.88, 0.0);
pub fn v6(k: &mut K) {
    let (silver, red, keel, dark, chrome, brass, wood) = (met(0xc4c8cb), mat(0xa52a22), mat(0x8b9198), mat(0x2a2d33), met(0xc3c9ce), met(0xd6a842), she(0x7a4a24)); let paint = mat(0x3d4a55); let b = &V6; let g = pane(k.d); let d = k.d; let dope = mat(0xc6cacc);
    // The bag: doped silver, its panels faintly told apart, red bands behind the nose.
    let round = k.n(36); let mut at: Vec<f32> = vec![-28.8, -28.7, -28.3, -27.6]; at.extend((0..13).map(|n| -26.4 + n as f32 * 3.6).filter(|x| *x < 19.0 && (d == 0 || ((x + 26.4) / 3.6).round() as i32 % (d as i32 * 2) == 0))); at.extend(if d == 0 { [19.8, 22.2, 22.7, 23.05, 25.0, 26.7, 28.0, 28.6, 28.8].as_slice() } else { [19.8, 22.6, 26.0, 28.2, 28.8].as_slice() }); let rows: Vec<Vec<Vec3>> = at.iter().map(|x| (0..round).map(|i| b.on(*x, i as f32 / round as f32 * TAU, 0.0)).collect()).collect(); let s = Skin::grid(&rows, true, 80.0);
    let panel = |x: f32| ((x + 26.4) / 3.6).floor() as i32 % 2 == 0; s.lay(k, |p, _| if p.x > 19.8 && p.x < 22.2 || p.x > 22.7 && p.x < 23.05 { red } else if d == 0 && p.x < 19.0 && panel(p.x) { dope.tone(0.93) } else { dope });
    b.battens(k, 25.6, 14, 0.06, mat(0x6b737a)); k.ball(vec3(28.8, b.y, 0.0), vec3(0.28, 0.34, 0.34), chrome); k.lamp(vec3(-28.86, b.y, 0.0), 0.14, WHITE_LAMP); k.drum(vec3(4.0, b.y + b.r - 0.03, 0.0), 0.24, 0.1, 10, dark); k.lamp(vec3(4.0, b.y + b.r + 0.14, 0.0), 0.14, RED_LAMP);
    let hull = b.skin(30, 40);
    if k.d < 1 { for s in SIDES { let t = "CCCP-V6"; for (j, c) in t.chars().enumerate() { let x = 4.0 + s * (j as f32 - 3.0) * 1.85; if let Some((p, nn)) = hull.near(vec3(x - 0.5, 7.0, if s > 0.0 { 0.0 } else { -9.0 }), vec3(x + 0.5, 12.0, if s > 0.0 { 9.0 } else { 0.0 })).reach(vec3(x, b.y + 0.9, 0.0), Vec3::Z * s) { k.put(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z * s, nn), p + nn * 0.07), |k| k.figures(&c.to_string(), vec3(0.0, -1.2, 0.0), 2.4, s, mat(0x3a444d))); } } } }
    // The keel beneath it, its ports, the cargo hook.
    let deep = |x: f32| 0.62 * smooth(-24.4, -19.0, x) * (1.0 - smooth(19.5, 24.0, x)); let under = |x: f32| b.y - b.at(x) - deep(x); let nk = k.n(20);
    let rows: Vec<Vec<Vec3>> = (0..=nk).map(|j| { let x = -24.4 + 48.4 * j as f32 / nk as f32; let (u, t) = (under(x), b.y - b.at(x) + 0.12); let w = 0.55; [(0.0, u), (w * 0.8, u), (w, u + 0.08), (w * 1.5, t), (-w * 1.5, t), (-w, u + 0.08), (-w * 0.8, u)].iter().map(|&(z, y)| vec3(x, y, z)).collect() }).collect(); Skin::grid(&rows, true, 40.0).lay(k, |p, n| if n.y < -0.8 { keel.tone(0.6) } else { keel.tone(if ((p.x / 1.8).floor() as i32).rem_euclid(2) == 0 { 1.0 } else { 0.94 }) });
    if k.d < 1 { let sk = Skin::grid(&rows, true, 40.0); for s in SIDES { for x in [6.0, 3.0, 0.0, -3.0, -9.5, -12.5] { sk.patch(k, vec2(x, under(x) + 0.34), vec2(0.36, 0.24), 0.08, s, 0.02, Ink::new(0x2b3d4c, Mat::Lamp)); } } } k.ring(vec3(-1.2, under(-1.2) - 0.14, 0.0), Vec3::Z, 0.13, 0.035, 12, 5, dark);
    // The tail's cross, a red star each side of the upper fin; the hinged parts are pieces.
    for q in 0..4 { k.put(Mat4::from_translation(vec3(0.0, b.y, 0.0)) * Mat4::from_rotation_x(q as f32 * FRAC_PI_2), |k| { k.foil(&[rib(-17.4, 1.9, 0.0, 8.4, 0.42), rib(-21.6, 5.6, 0.0, 4.2, 0.30), rib(-22.9, 6.6, 0.0, 2.9, 0.16)], true, |_, _| dope); if q == 0 { for s in SIDES { k.star(vec3(-23.5, 4.9, s * 0.24), 1.0, s, red); } } }); }
    if k.d < 1 { for q in 0..4 { let (s, c) = (q as f32 * FRAC_PI_2 + FRAC_PI_2 * 0.5).sin_cos(); for (y, z) in [(c.signum(), 0.0), (0.0, s.signum())] { k.bar(vec3(-23.0, b.y + y * 5.4, z * 5.4), b.on(-21.0, if y != 0.0 { if c > 0.0 { PI * 0.75 } else { PI * 0.25 } } else { PI * 0.5 + 0.8 } * if s > 0.0 { 1.0 } else { -1.0 }, 0.0), 0.018, 0.018, dark); } } }
    // The control car, hung from the keel: dark, a red line under the windows, glazed all round the fore end.
    let half: [(f32, f32, f32); 11] = [(19.20, 0.48, 1.0), (18.90, 1.02, 0.85), (18.25, 1.20, 0.3), (17.10, 1.20, 0.0), (15.95, 1.20, 0.0), (14.80, 1.20, 0.0), (13.40, 1.20, 0.0), (12.00, 1.20, 0.0), (10.60, 1.20, 0.0), (9.20, 1.20, 0.0), (7.44, 1.05, 0.0)];
    let half: Vec<(f32, f32, f32)> = half.iter().copied().enumerate().filter(|(n, _)| k.d == 0 || [0, 1, 2, 3, 9, 10].contains(n)).map(|q| q.1).collect(); let last = half.len() - 1;
    let have: &[usize] = if k.d < 2 { &[0, 1, 2, 3, 4, 5, 6] } else { &[0, 3, 4, 6] };
    let rows = [car(&half, 0.30, -0.60, -0.10), car(&half, 0.46, -0.50, 0.0), car(&half, 1.44, 0.0, 0.0), car(&half, 1.54, 0.0, 0.02), car(&half, 2.66, -0.42, 0.0), car(&half, 2.84, -0.50, 0.03), car(&half, 2.90, -0.60, -0.06)];
    let some: Vec<Vec<Vec3>> = have.iter().map(|n| rows[*n].clone()).collect();
    k.house(&some, true, |r, n| match have[r] { 0 => Cell::Solid(dark), 2 => Cell::Solid(red), 3 if n == last => Cell::Solid(paint), 3 if d > 0 => Cell::Solid(g), 3 => Cell::Glass(g), 4 => Cell::Solid(dope.tone(0.8)), _ => Cell::Solid(paint) }, if d < 1 { 0.028 } else { 0.0 }, paint, mat(0xb39a72), 30.0);
    Skin::default().cap(&rows[0], false).lay(k, |_, _| dark); Skin::default().cap(&rows[6], true).lay(k, |_, _| paint); if k.d == 0 { Skin::default().cap(&car(&half, 2.80, -0.5, -0.03), false).lay(k, |_, _| mat(0xc9b48c)); }
    // Its roof faired up into the keel, the bumper under it.
    let up = |x: f32| (under(x) + 0.3).max(2.95); let m = k.n(14); let fair: Vec<Vec<Vec3>> = (0..=m).map(|j| { let t = j as f32 / m as f32; let x = 7.2 + 11.2 * t; let w = 0.95 - 0.35 * smooth(0.8, 1.0, t) - 0.3 * smooth(0.12, 0.0, t); [(w, 2.86), (w * 0.95, 2.86 + (up(x) - 2.86) * 0.4), (0.62, up(x)), (-0.62, up(x)), (-w * 0.95, 2.86 + (up(x) - 2.86) * 0.4), (-w, 2.86)].iter().map(|&(z, y): &(f32, f32)| vec3(x, y, z)).collect() }).collect(); Skin::grid(&fair, false, 40.0).cap(&fair[0], false).cap(&fair[m as usize], true).lay(k, |_, _| keel);
    k.pod(vec3(13.2, 0.19, 0.0), &[(-4.4, 0.0), (-4.1, 0.34), (4.0, 0.34), (4.4, 0.0)], 0.55, 1.9, 12, mat(0x1f2126));
    k.ball(vec3(18.72, 0.40, 0.0), vec3(0.12, 0.13, 0.13), Ink::new(WHITE_LAMP, Mat::Lamp)); for (s, c) in [(1.0, GREEN_LAMP), (-1.0, RED_LAMP)] { k.lamp(vec3(18.0, 2.75, s * 1.27), 0.075, c); }
    if k.d < 1 { // Within: planks, the rudder wheel on its pedestal, the elevator wheel to port, telegraphs, a chart table, benches.
        Skin::default().cap(&car(&half, 0.51, -0.46, -0.02), true).lay(k, |_, _| mat(0x9a7448)); k.bx(vec3(18.55, 0.85, 0.0), vec3(0.34, 0.72, 1.60), 0.03, mat(0x4a3a2a)); let f = vec3(-0.42, 0.907, 0.0); let q = Quat::from_rotation_arc(Vec3::Y, f); k.tilt(vec3(18.46, 1.23, 0.0), q, vec3(0.36, 0.05, 1.66), 0.015, wood); let on = |u: f32, z: f32| vec3(18.46, 1.23, z) + q * vec3(u, 0.03, 0.0); for (u, z, r) in [(0.04, -0.55, 0.07), (0.04, -0.36, 0.07), (0.04, 0.36, 0.07), (0.04, 0.55, 0.07)] { k.dial(on(u, z), f, r, mat(0xf2ecd8), brass); }
        k.bar(vec3(18.02, 0.5, 0.0), vec3(18.02, 1.30, 0.0), 0.07, 0.05, wood); k.ships_wheel(vec3(17.86, 1.28, 0.0), -Vec3::X, 0.26, she(0x8a5429), brass);
        for s in SIDES { let at = vec3(17.9, 0.0, s * 0.70); k.bar(at.with_y(0.5), at.with_y(1.25), 0.045, 0.035, brass); k.ring(at.with_y(1.36), Vec3::X, 0.12, 0.028, 14, 5, brass); k.disc(at.with_y(1.36) - Vec3::X * 0.01, -Vec3::X, 0.12, 14, mat(0xf2ecd8)); k.disc(at.with_y(1.36) + Vec3::X * 0.01, Vec3::X, 0.12, 14, brass); k.bar(at.with_y(1.36), at + vec3(-0.03, 1.52, s * 0.05), 0.012, 0.012, brass); }
        k.bar(vec3(16.4, 0.5, -1.05), vec3(16.4, 1.15, -1.05), 0.05, 0.05, wood); k.ships_wheel(vec3(16.4, 1.15, -0.95), Vec3::Z, 0.25, she(0x8a5429), brass); k.bx(vec3(13.4, 1.22, 0.75), vec3(1.3, 0.05, 0.8), 0.01, wood); k.bx(vec3(13.4, 1.25, 0.75), vec3(0.9, 0.01, 0.6), 0.0, mat(0xe8dcb8)); for x in [12.9, 13.9] { k.bx(vec3(x, 0.85, 0.75), vec3(0.06, 0.7, 0.6), 0.0, wood); } for (x, z) in [(10.4, -0.8), (10.4, 0.8), (13.2, -0.8)] { k.bx(vec3(x, 0.86, z), vec3(1.8, 0.12, 0.55), 0.03, mat(0x7a3a30)); k.bx(vec3(x, 0.65, z), vec3(1.6, 0.30, 0.4), 0.0, wood.tone(0.8)); }
    }
    // The three engine cars: a turned nacelle with its radiator, exhausts, struts to bag and keel.
    for p in V6_PROPS { let at = p + vec3(2.2, 0.0, 0.0); k.must(2, |k| if k.d == 0 { k.pod(at, &[(-2.02, 0.16), (-1.7, 0.42), (-0.7, 0.62), (1.0, 0.62), (1.7, 0.48), (2.0, 0.30)], 1.0, 1.0, 18, silver); } else { k.pod(at, &[(-2.02, 0.16), (-0.7, 0.62), (2.0, 0.40)], 1.0, 1.0, 18, silver); }); k.disc(at + vec3(1.995, 0.0, 0.0), Vec3::X, 0.30, 14, mat(0x1c1f23)); k.ring(at + vec3(1.98, 0.0, 0.0), Vec3::X, 0.30, 0.04, 12, 3, dark); k.ring(at + vec3(0.1, 0.0, 0.0), Vec3::X, 0.605, 0.05, 18, 3, red);
        for s in SIDES { k.bx(at + vec3(0.75, 0.12, s * 0.60), vec3(0.42, 0.24, 0.05), 0.0, Ink::new(0x2b3d4c, Mat::Lamp)); k.pipe(&[at + vec3(0.2, 0.42, s * 0.40), at + vec3(0.0, 0.58, s * 0.55), at + vec3(-0.6, 0.66, s * 0.60)], 0.06, 6, met(0x5a4a40)); }
        for dx in [-0.9, 0.9] { let x = at.x + dx; if p.z == 0.0 { for s in SIDES { k.bar(vec3(x, at.y + 0.45, s * 0.3), vec3(x, under(x) + 0.05, s * 0.45), 0.05, 0.05, dark); } } else { let s = p.z.signum(); let y = at.y + 1.6; let z = (b.at(x).powi(2) - (b.y - y).powi(2)).max(0.0).sqrt(); k.bar(vec3(x, at.y + 0.5, at.z - s * 0.3), vec3(x, y, s * (z - 0.1)), 0.055, 0.055, dark); let z = (b.at(x).powi(2) - (b.y - at.y + 0.4).powi(2)).max(0.0).sqrt(); k.bar(vec3(x, at.y - 0.1, at.z - s * 0.5), vec3(x, at.y - 0.4, s * (z - 0.1)), 0.055, 0.055, dark); k.bar(vec3(x, at.y - 0.45, at.z - s * 0.3), vec3(at.x + dx * 0.5, under(x) + 0.3, s * 0.6), 0.04, 0.04, dark); } }
        if p.z != 0.0 { k.lamp(at + vec3(0.1, -0.1, p.z.signum() * 0.68), 0.08, if p.z > 0.0 { GREEN_LAMP } else { RED_LAMP }); }
    }
}
pub fn v6_prop(k: &mut K) { k.prop(Prop { blades: 2, r: 1.40, chord: 0.28, hub: 0.17, nose: -1.0, blade: she(0x9a6a3c), tip: met(0xd6a842), spin: mat(0x2a2d33) }); }
fn flap(s: f32) -> [Vec2; 2] { [vec2(0.62 * s, 2.35), vec2(6.55 * s, 1.95)] }
pub fn v6_rudder(k: &mut K) { for s in SIDES { let f = flap(s); k.foil(&f.map(|q| rib(-0.05, q.x, 0.0, q.y, 0.20)), true, |_, _| mat(0xaab0b4)); } }
pub fn v6_elevator(k: &mut K) { for s in SIDES { let f = flap(s); k.foil(&f.map(|q| rib(-0.05, 0.0, q.x, q.y, 0.20)), false, |_, _| mat(0xaab0b4)); } }
