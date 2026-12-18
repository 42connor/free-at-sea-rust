//! What goes on wheels, and the hot air balloon. A wagon stands on y = 0 with her middle between her axles; each road
//! wheel is a piece about its own axle (which runs along z), so that it can spring, steer and roll.
use super::boats::{RED_LAMP, WHITE_LAMP};
use super::{glass, mat, met, pane, she, shop::*};
use crate::shapes::Ink;
use fas_core::vessel::Car;
use fas_draw::Mat;
use glam::{Mat4, Quat, Vec3, vec3};
use std::f32::consts::TAU;

const TYRE: u32 = 0x1d1e21;
const GALV: u32 = 0xaab2b6;
const DARK: u32 = 0x25282d;

/// Where a wagon's wheels are, as her figures have them: front right, front left, rear right, rear left.
pub const fn axles(c: &Car) -> [Vec3; 4] { let (x, z) = (c.base * 0.5, c.track * 0.5); [vec3(x, c.r, z), vec3(x, c.r, -z), vec3(-x, c.r, z), vec3(-x, c.r, -z)] }
/// A road wheel about its axle: a fat tyre with blocks of tread to show that it turns, a dished rim, hub and nuts.
pub fn tyre(k: &mut K, r: f32, w: f32, rim: Ink) {
    let t = w * 0.5; let black = mat(TYRE); let inner = r - t * 1.25;
    k.ring(Vec3::ZERO, Vec3::Z, r - t, t, 20, 8, black);
    k.bar(vec3(0.0, 0.0, -w * 0.40), vec3(0.0, 0.0, w * 0.40), inner, inner, rim.tone(0.75));
    for s in SIDES {
        k.disc(vec3(0.0, 0.0, s * w * 0.405), Vec3::Z * s, inner, 12, rim);
        k.bar(vec3(0.0, 0.0, s * w * 0.38), vec3(0.0, 0.0, s * w * 0.5), r * 0.2, r * 0.15, met(GALV));
        if k.d < 1 { for j in 0..5 { let (sn, c) = (j as f32 / 5.0 * TAU).sin_cos(); let p = vec3(c * inner * 0.62, sn * inner * 0.62, s * w * 0.41); k.bar(p - Vec3::Z * s * 0.02, p + Vec3::Z * s * 0.03, r * 0.11, r * 0.1, mat(DARK)); } }
    }
    if k.d < 2 { for j in 0..10 { let a = j as f32 / 10.0 * TAU; let (sn, c) = a.sin_cos(); k.tilt(vec3(c, sn, 0.0) * (r - 0.012), Quat::from_rotation_z(a), vec3(0.05, r * 0.2, w * 0.82), 0.0, mat(0x111214)); } }
}
/// A panel's worth of body: a box named by its corners' ends.
fn slab(k: &mut K, x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32, bevel: f32, i: Ink) { k.bx(vec3((x0 + x1) * 0.5, (y0 + y1) * 0.5, (z0 + z1) * 0.5), vec3(x1 - x0, y1 - y0, z1 - z0), bevel, i); }

// ---- The land rover ----
pub const ROVER_WHEEL: Vec3 = vec3(0.42, 1.27, 0.42);
pub const ROVER_AXLE: Vec3 = vec3(-0.85, 0.52, 0.0);
pub fn rover(k: &mut K) {
    let (green, cream, dark, galv, canvas) = (she(0x62775a), she(0xe6dfc8), mat(DARK), met(GALV), mat(0x8a7f5e));
    // The chassis and its axles, and a guard under the engine.
    slab(k, -2.0, 2.0, 0.42, 0.56, -0.42, 0.42, 0.0, dark);
    for x in [1.3, -1.3] { k.bar(vec3(x, 0.42, -0.72), vec3(x, 0.42, 0.72), 0.07, 0.07, dark); k.ball(vec3(x, 0.42, 0.0), vec3(0.2, 0.17, 0.2), dark); }
    k.bar(vec3(-1.3, 0.44, 0.0), vec3(1.3, 0.44, 0.0), 0.045, 0.045, met(0x6b7074));
    // The tub: a floor forward for the feet, a deck behind for the load, low sides, and the bulkhead between.
    slab(k, -0.45, 0.95, 0.56, 0.62, -0.62, 0.62, 0.0, mat(0x3c4038));
    slab(k, -2.1, -0.45, 0.56, 0.92, -0.62, 0.62, 0.0, green);
    slab(k, -2.08, -0.47, 0.915, 0.925, -0.58, 0.58, 0.0, mat(0x7b6c50));
    k.both(|k| { slab(k, -2.1, -0.45, 0.92, 1.18, 0.58, 0.64, 0.015, green); slab(k, -0.45, 0.95, 0.56, 1.0, 0.58, 0.64, 0.015, green); slab(k, -2.1, 0.95, 1.16, 1.2, 0.57, 0.66, 0.0, galv); });
    slab(k, -2.14, -2.08, 0.92, 1.18, -0.64, 0.64, 0.015, green); slab(k, -0.5, -0.44, 0.56, 1.2, -0.62, 0.62, 0.0, green); slab(k, 0.9, 0.98, 0.56, 1.2, -0.64, 0.64, 0.0, green);
    // The bonnet and wings, the grille between her lamps, the bumper, a winch.
    slab(k, 0.95, 2.08, 0.6, 1.16, -0.5, 0.5, 0.03, green); slab(k, 1.0, 2.0, 1.16, 1.2, -0.44, 0.44, 0.02, green);
    k.both(|k| { slab(k, 0.72, 1.9, 1.06, 1.11, 0.5, 0.98, 0.0, green); slab(k, 1.86, 1.92, 0.78, 1.11, 0.5, 0.98, 0.0, green); slab(k, 0.7, 0.76, 0.66, 1.1, 0.62, 0.98, 0.0, green); slab(k, -1.88, -0.72, 1.06, 1.11, 0.62, 0.98, 0.0, green); slab(k, -1.9, -1.84, 0.7, 1.1, 0.62, 0.98, 0.0, green); slab(k, -0.6, 0.6, 0.5, 0.54, 0.64, 0.9, 0.0, dark); });
    slab(k, 2.08, 2.11, 0.72, 1.1, -0.36, 0.36, 0.0, dark); if k.d < 1 { for n in 0..5 { slab(k, 2.105, 2.12, 0.76 + n as f32 * 0.07, 0.79 + n as f32 * 0.07, -0.33, 0.33, 0.0, galv); } }
    k.both(|k| { k.ball(vec3(2.09, 0.98, 0.43), vec3(0.03, 0.1, 0.1), Ink::new(WHITE_LAMP, Mat::Lamp)); k.ring(vec3(2.09, 0.98, 0.43), Vec3::X, 0.105, 0.018, 12, 4, galv); k.ball(vec3(2.09, 0.8, 0.44), vec3(0.02, 0.04, 0.05), Ink::new(0xf0a030, Mat::Lamp)); k.ball(vec3(-2.15, 0.82, 0.52), vec3(0.02, 0.05, 0.06), Ink::new(RED_LAMP, Mat::Lamp)); });
    slab(k, 2.1, 2.2, 0.48, 0.62, -0.9, 0.9, 0.02, galv); slab(k, -2.2, -2.12, 0.48, 0.6, -0.86, 0.86, 0.02, galv); k.bar(vec3(2.16, 0.68, -0.16), vec3(2.16, 0.68, 0.16), 0.07, 0.07, dark); k.ring(vec3(-2.22, 0.5, 0.0), Vec3::Y, 0.05, 0.014, 10, 4, dark);
    // The screen, upright in its frame, the dash under it and its dials, the column.
    let (a, b) = (vec3(0.94, 1.2, 0.6), vec3(0.84, 1.98, 0.56)); let m = vec3(1.0, 1.0, -1.0);
    k.sheet(a, a * m, b * m, b, glass()); k.must(1, |k| k.pipe(&[a, b, b * m, a * m], 0.022, 5, dark)); k.bar(a.lerp(b, 0.0) * vec3(1.0, 1.0, 0.0), b * vec3(1.0, 1.0, 0.0), 0.012, 0.012, dark);
    slab(k, 0.74, 0.9, 1.0, 1.2, -0.6, 0.6, 0.02, dark); for (z, r) in [(0.3, 0.05), (0.52, 0.04), (0.1, 0.035)] { k.dial(vec3(0.738, 1.11, z), -Vec3::X, r, mat(0xf2ecd8), galv); }
    k.bar(vec3(0.86, 1.0, ROVER_WHEEL.z), ROVER_WHEEL - ROVER_AXLE.normalize() * -0.02, 0.022, 0.02, dark);
    // Two seats; a gear lever and the low-range lever between them; the hoop behind.
    for z in [0.42, -0.42] { k.seat(vec3(-0.12, 0.98, z), canvas, dark); slab(k, -0.3, 0.06, 0.62, 0.86, z - 0.18, z + 0.18, 0.0, dark); }
    k.bar(vec3(0.3, 0.62, 0.0), vec3(0.22, 0.98, 0.02), 0.012, 0.01, galv); k.ball(vec3(0.22, 1.0, 0.02), Vec3::splat(0.03), dark); k.bar(vec3(0.12, 0.62, -0.08), vec3(0.08, 0.84, -0.08), 0.01, 0.01, galv); k.ball(vec3(0.08, 0.86, -0.08), Vec3::splat(0.022), mat(0xc9302a));
    k.must(1, |k| k.pipe(&[vec3(-0.5, 1.18, 0.6), vec3(-0.52, 1.84, 0.55), vec3(-0.52, 1.9, 0.45), vec3(-0.52, 1.9, -0.45), vec3(-0.52, 1.84, -0.55), vec3(-0.5, 1.18, -0.6)], 0.03, 6, dark));
    k.both(|k| k.bar(vec3(-0.52, 1.8, 0.56), vec3(-1.3, 1.18, 0.6), 0.022, 0.022, dark));
    // What she carries: a spare on the tailgate, a jerrycan and a shovel on her side, mirrors.
    k.ring(vec3(-2.24, 0.98, 0.0), Vec3::X, 0.3, 0.11, 16, 6, mat(TYRE)); k.bar(vec3(-2.14, 0.98, 0.0), vec3(-2.27, 0.98, 0.0), 0.19, 0.19, cream);
    slab(k, -1.0, -0.66, 0.94, 1.38, -0.56, -0.4, 0.03, mat(0xb9452e)); k.bar(vec3(-0.83, 1.38, -0.48), vec3(-0.83, 1.43, -0.48), 0.03, 0.03, dark);
    k.both(|k| { k.pipe(&[vec3(0.9, 1.3, 0.62), vec3(0.96, 1.42, 0.8)], 0.01, 4, dark); k.tilt(vec3(0.96, 1.46, 0.82), Quat::from_rotation_y(0.2), vec3(0.02, 0.12, 0.16), 0.0, dark); });
    for s in SIDES { k.figures("4", vec3(1.5, 0.82, s * 0.505), 0.22, s, cream); }
}
pub fn rover_wheel(k: &mut K) { k.wheel(Vec3::ZERO, ROVER_AXLE, 0.17, mat(0x1d1f24), met(GALV), 3); }
pub fn rover_tyre(k: &mut K) { tyre(k, 0.42, 0.26, she(0xe6dfc8)); }

// ---- The quad bike ----
/// A rail round a rack, on its four legs.
fn rack(k: &mut K, x0: f32, x1: f32, y: f32, z: f32, i: Ink) { let r = 0.014; k.both(|k| { k.bar(vec3(x0, y, z), vec3(x1, y, z), r, r, i); k.bar(vec3(x0, y - 0.1, z), vec3(x0, y, z), r, r, i); k.bar(vec3(x1, y - 0.1, z), vec3(x1, y, z), r, r, i); }); for x in [x0, x1] { k.bar(vec3(x, y, -z), vec3(x, y, z), r, r, i); } }
pub const QUAD_BARS: Vec3 = vec3(0.32, 1.02, 0.0);
pub const QUAD_COLUMN: Vec3 = vec3(-0.3, 0.95, 0.0);
pub fn quad(k: &mut K) {
    let (red, dark, galv, seat) = (she(0xc8452c), mat(DARK), met(GALV), mat(0x2b2d33));
    // Frame, engine and its guard, the axles and their arms.
    slab(k, -0.7, 0.7, 0.3, 0.38, -0.16, 0.16, 0.0, dark); slab(k, -0.22, 0.3, 0.36, 0.62, -0.2, 0.2, 0.03, met(0x70767b)); if k.d < 1 { for n in 0..4 { slab(k, -0.2, 0.28, 0.4 + n as f32 * 0.05, 0.42 + n as f32 * 0.05, -0.215, 0.215, 0.0, dark); } }
    for x in [0.65, -0.65] { k.bar(vec3(x, 0.3, -0.42), vec3(x, 0.3, 0.42), 0.035, 0.035, dark); k.both(|k| k.bar(vec3(x * 0.6, 0.4, 0.14), vec3(x, 0.3, 0.38), 0.02, 0.02, dark)); }
    k.both(|k| { k.bar(vec3(0.6, 0.62, 0.3), vec3(0.65, 0.34, 0.4), 0.025, 0.03, met(0xd0b030)); k.bar(vec3(-0.6, 0.62, 0.3), vec3(-0.65, 0.34, 0.4), 0.025, 0.03, met(0xd0b030)); });
    // The nose and tank, the long saddle, a wing over each wheel, racks fore and aft.
    k.pod(vec3(0.0, 0.76, 0.0), &[(-0.05, 0.0), (-0.05, 0.16), (0.3, 0.19), (0.7, 0.15), (0.98, 0.07), (1.02, 0.0)], 0.75, 1.2, 12, red);
    slab(k, -0.72, 0.05, 0.74, 0.88, -0.16, 0.16, 0.05, seat); slab(k, -0.7, 0.0, 0.62, 0.74, -0.14, 0.14, 0.0, dark);
    k.both(|k| { slab(k, 0.34, 0.98, 0.66, 0.7, 0.2, 0.6, 0.0, red); slab(k, 0.94, 1.0, 0.52, 0.7, 0.2, 0.6, 0.0, red); slab(k, -1.0, -0.32, 0.66, 0.7, 0.16, 0.6, 0.0, red); slab(k, -1.02, -0.96, 0.5, 0.7, 0.16, 0.6, 0.0, red); slab(k, -0.28, 0.3, 0.3, 0.33, 0.2, 0.42, 0.0, dark); });
    k.must(1, |k| { slab(k, -0.98, -0.42, 0.78, 0.8, -0.3, 0.3, 0.0, dark); rack(k, -1.0, -0.44, 0.83, 0.3, galv); });
    rack(k, 0.6, 1.02, 0.8, 0.26, galv);
    k.ball(vec3(1.02, 0.7, 0.0), vec3(0.04, 0.07, 0.1), Ink::new(WHITE_LAMP, Mat::Lamp)); k.ball(vec3(-1.03, 0.66, 0.0), vec3(0.02, 0.03, 0.08), Ink::new(RED_LAMP, Mat::Lamp));
    // The column up to the bars, the pipe out behind.
    k.bar(vec3(0.5, 0.5, 0.0), QUAD_BARS, 0.03, 0.025, dark); k.pipe(&[vec3(-0.2, 0.42, 0.22), vec3(-0.7, 0.44, 0.24), vec3(-1.0, 0.5, 0.24)], 0.035, 6, met(0x8a8078));
}
/// The bars: turned about the column.
pub fn quad_bars(k: &mut K) {
    let dark = mat(DARK); k.bx(vec3(0.0, 0.02, 0.0), vec3(0.12, 0.07, 0.16), 0.02, dark);
    k.both(|k| { k.pipe(&[vec3(0.0, 0.02, 0.04), vec3(0.01, 0.07, 0.16), vec3(-0.04, 0.06, 0.34)], 0.014, 6, met(GALV)); k.bar(vec3(-0.02, 0.064, 0.25), vec3(-0.045, 0.058, 0.37), 0.021, 0.021, mat(0x18191c)); k.pipe(&[vec3(0.03, 0.07, 0.22), vec3(0.04, 0.07, 0.3), vec3(0.0, 0.06, 0.36)], 0.006, 4, dark); });
    k.dial(vec3(-0.005, 0.058, 0.0), vec3(-0.5, 0.86, 0.0), 0.04, mat(0xf2ecd8), met(GALV));
}
pub fn quad_tyre(k: &mut K) { tyre(k, 0.3, 0.26, met(0xc8ccd0)); }

// ---- The truck ----
pub const TRUCK_WHEEL: Vec3 = vec3(2.05, 1.9, 0.55);
pub const TRUCK_AXLE: Vec3 = vec3(-0.62, 0.78, 0.0);
pub fn truck(k: &mut K) {
    let (blue, cream, dark, galv, wood) = (she(0x2f5f7a), she(0xe9e2cc), mat(DARK), met(GALV), mat(0x8a6a44)); let g = pane(k.d);
    // Two rails the length of her, the axles under them, the tank and the box of tools.
    k.both(|k| slab(k, -3.5, 3.3, 0.78, 0.98, 0.34, 0.46, 0.0, dark)); for x in [2.1, -2.1] { k.bar(vec3(x, 0.55, -0.92), vec3(x, 0.55, 0.92), 0.09, 0.09, dark); k.ball(vec3(x, 0.55, 0.0), vec3(0.26, 0.22, 0.26), dark); k.both(|k| slab(k, x - 0.5, x + 0.5, 0.62, 0.8, 0.36, 0.44, 0.0, met(0x5a5f63))); }
    k.bar(vec3(-2.1, 0.58, 0.0), vec3(2.1, 0.62, 0.0), 0.05, 0.05, met(0x6b7074));
    k.bar(vec3(-0.6, 0.72, 0.78), vec3(0.5, 0.72, 0.78), 0.26, 0.26, galv); slab(k, -0.7, 0.4, 0.5, 0.94, -1.05, -0.6, 0.03, blue);
    // The bed: planks on bearers, low boards round three sides, a headboard behind the cab; a wing over each rear wheel.
    slab(k, -3.5, 0.55, 1.2, 1.32, -1.2, 1.2, 0.0, wood); for n in 0..5 { slab(k, -3.3 + n as f32 * 0.9, -3.2 + n as f32 * 0.9, 0.98, 1.2, -1.15, 1.15, 0.0, dark); }
    k.both(|k| { slab(k, -3.5, 0.55, 1.32, 1.7, 1.16, 1.22, 0.0, blue); for n in 0..4 { slab(k, -3.4 + n as f32 * 1.25, -3.32 + n as f32 * 1.25, 1.2, 1.74, 1.22, 1.25, 0.0, dark); } slab(k, -2.75, -1.45, 1.12, 1.17, 0.7, 1.24, 0.0, dark); });
    slab(k, -3.56, -3.5, 1.32, 1.7, -1.22, 1.22, 0.0, blue); slab(k, 0.5, 0.58, 1.32, 2.3, -1.2, 1.2, 0.0, blue); k.must(1, |k| k.pipe(&[vec3(0.54, 2.3, 1.15), vec3(0.54, 2.7, 1.1), vec3(0.54, 2.7, -1.1), vec3(0.54, 2.3, -1.15)], 0.03, 5, dark));
    // The cab: floor, doors to the sill, pillars, a roof, glass all round.
    slab(k, 0.75, 2.5, 0.98, 1.06, -1.1, 1.1, 0.0, dark); slab(k, 0.72, 0.8, 1.06, 2.1, -1.1, 1.1, 0.0, blue);
    k.both(|k| { slab(k, 0.75, 2.5, 1.06, 1.95, 1.06, 1.12, 0.02, blue); slab(k, 0.86, 2.1, 1.4, 1.46, 1.12, 1.135, 0.0, cream); k.bar(vec3(1.0, 1.7, 1.13), vec3(1.14, 1.7, 1.13), 0.012, 0.012, galv); });
    let (b0, b1, f0, f1) = (vec3(0.76, 1.95, 1.09), vec3(0.8, 2.74, 1.02), vec3(2.47, 1.95, 1.09), vec3(2.3, 2.74, 1.02)); let m = vec3(1.0, 1.0, -1.0);
    k.must(1, |k| k.both(|k| { k.pipe(&[b0, b1, f1, f0], 0.035, 5, blue); }));
    k.sheet(f0, f0 * m, f1 * m, f1, g); k.both(|k| k.sheet(b0 + vec3(0.04, 0.0, 0.0), f0, f1, b1 + vec3(0.04, 0.0, 0.0), g)); k.sheet(b0 * m, b0, b1, b1 * m, g);
    slab(k, 0.74, 2.36, 2.72, 2.8, -1.08, 1.08, 0.03, cream); k.bar(vec3(2.39, 1.95, 0.0), vec3(2.3, 2.74, 0.0), 0.014, 0.014, dark);
    if k.d < 1 { // Within: the bench, the dash and its dials, levers.
        slab(k, 1.1, 1.62, 1.5, 1.64, -0.98, 0.98, 0.04, mat(0x5a4a3a)); slab(k, 0.86, 1.02, 1.62, 2.2, -0.98, 0.98, 0.04, mat(0x5a4a3a)); slab(k, 1.1, 1.6, 1.06, 1.5, -0.95, 0.95, 0.0, dark);
        slab(k, 2.28, 2.46, 1.62, 1.95, -1.04, 1.04, 0.03, dark); for (z, r) in [(0.55, 0.06), (0.36, 0.045), (0.74, 0.045)] { k.dial(vec3(2.275, 1.82, z), -Vec3::X, r, mat(0xf2ecd8), galv); }
        k.bar(vec3(2.42, 1.3, TRUCK_WHEEL.z), TRUCK_WHEEL, 0.025, 0.022, dark); k.bar(vec3(1.95, 1.06, 0.05), vec3(1.86, 1.55, 0.08), 0.014, 0.012, galv); k.ball(vec3(1.86, 1.57, 0.08), Vec3::splat(0.035), dark);
    }
    // The bonnet and its sides, the grille, lamps, wings over the front wheels with a step behind each, the bumper.
    slab(k, 2.5, 3.46, 0.9, 1.72, -0.62, 0.62, 0.05, blue); slab(k, 2.52, 3.4, 1.72, 1.76, -0.5, 0.5, 0.02, blue);
    slab(k, 3.46, 3.5, 1.0, 1.66, -0.5, 0.5, 0.0, dark); if k.d < 1 { for n in 0..7 { slab(k, 3.495, 3.51, 1.04 + n as f32 * 0.085, 1.08 + n as f32 * 0.085, -0.46, 0.46, 0.0, galv); } }
    k.both(|k| { slab(k, 1.55, 2.8, 1.2, 1.26, 0.62, 1.24, 0.0, blue); slab(k, 2.74, 2.8, 0.8, 1.26, 0.62, 1.24, 0.0, blue); slab(k, 0.9, 1.5, 0.66, 0.7, 0.9, 1.24, 0.0, dark); k.ball(vec3(3.44, 1.36, 0.82), vec3(0.06, 0.14, 0.14), Ink::new(WHITE_LAMP, Mat::Lamp)); k.ring(vec3(3.42, 1.36, 0.82), Vec3::X, 0.15, 0.025, 12, 4, galv); k.bar(vec3(3.3, 1.28, 0.82), vec3(3.4, 1.36, 0.82), 0.03, 0.03, dark); k.ball(vec3(-3.57, 1.1, 1.0), vec3(0.02, 0.06, 0.08), Ink::new(RED_LAMP, Mat::Lamp)); });
    slab(k, 3.48, 3.6, 0.62, 0.82, -1.2, 1.2, 0.03, galv); slab(k, -3.6, -3.5, 0.7, 0.84, -1.1, 1.1, 0.0, galv); k.ring(vec3(-3.62, 0.72, 0.0), Vec3::Y, 0.07, 0.018, 10, 4, dark);
    // The stack behind the cab, mirrors, a spare under the tail, her number.
    k.must(1, |k| k.pipe(&[vec3(0.6, 1.0, -1.0), vec3(0.62, 1.4, -1.14), vec3(0.62, 3.0, -1.14)], 0.05, 7, met(0x6a6058)));
    k.both(|k| { k.pipe(&[vec3(2.4, 2.1, 1.12), vec3(2.5, 2.2, 1.4), vec3(2.5, 2.4, 1.4)], 0.012, 4, dark); k.tilt(vec3(2.5, 2.3, 1.42), Quat::from_rotation_y(0.15), vec3(0.03, 0.3, 0.16), 0.0, dark); });
    k.ring(vec3(-2.95, 0.82, 0.0), Vec3::Y, 0.36, 0.14, 14, 6, mat(TYRE)); for s in SIDES { k.figures("7", vec3(1.6, 1.52, s * 1.125), 0.3, s, cream); }
}
pub fn truck_wheel(k: &mut K) { k.wheel(Vec3::ZERO, TRUCK_AXLE, 0.22, mat(0x1d1f24), met(GALV), 4); }
pub fn truck_tyre(k: &mut K) { tyre(k, 0.55, 0.34, she(0xe9e2cc)); }

// ---- The hot air balloon ----
pub const FLAME: Vec3 = vec3(0.0, 2.78, 0.0);
pub const BURNER_LEVER: Vec3 = vec3(0.0, 2.34, 0.0);
/// How wide the envelope is at a height: a mouth over the burner, full at two thirds of the way up, a round crown.
fn bag(y: f32) -> f32 { let t = ((y - 3.9) / 17.1).clamp(0.0, 1.0); 7.5 * (curve(&[(0.0, 0.2), (0.12, 0.42), (0.3, 0.74), (0.5, 0.95), (0.64, 1.0), (0.8, 0.9), (0.92, 0.62), (1.0, 0.0)], t)).max(0.0) }
pub fn balloon(k: &mut K) {
    let (wicker, cane, leather, steel, rope) = (mat(0xa37a48), mat(0x7c5a32), mat(0x5a3a26), met(0xb4bbc1), mat(0xd8cdb0));
    // The basket: woven sides on a floor of boards, a padded rim, runners under it, a step cut in one side.
    let (h, w) = (1.16, 0.8);
    slab(k, -w, w, 0.0, 0.16, -w, w, 0.0, mat(0x6f5433)); k.both(|k| { slab(k, -w, w, 0.1, h, w - 0.06, w, 0.0, wicker); slab(k, -w - 0.02, w + 0.02, h - 0.02, h + 0.08, w - 0.09, w + 0.03, 0.03, leather); slab(k, -w, w, -0.05, 0.0, 0.5, 0.62, 0.0, cane); });
    for s in SIDES { slab(k, s * (w - 0.06), s * w, 0.1, h, -w, w, 0.0, wicker); slab(k, s * (w - 0.09) - 0.06, s * (w - 0.09) + 0.06, h - 0.02, h + 0.08, -w, w, 0.03, leather); }
    if k.d < 1 { for n in 0..6 { let y = 0.22 + n as f32 * 0.16; k.both(|k| slab(k, -w - 0.006, w + 0.006, y, y + 0.03, w - 0.004, w + 0.008, 0.0, cane)); for s in SIDES { slab(k, s * w - 0.008, s * w + 0.008, y + 0.08, y + 0.11, -w, w, 0.0, cane); } } }
    // The gas: two bottles strapped in the corners; a coil of rope and the anchor; sandbags hung outside.
    for (x, z) in [(-0.56, 0.56), (-0.56, -0.56)] { k.drum(vec3(x, 0.16, z), 0.15, 0.86, 10, met(0xc8452c)); k.drum(vec3(x, 1.02, z), 0.05, 0.08, 6, steel); }
    k.ring(vec3(0.5, 0.22, -0.5), Vec3::Y, 0.16, 0.04, 12, 5, rope); k.bar(vec3(0.42, 0.2, 0.5), vec3(0.62, 0.62, 0.56), 0.016, 0.016, steel); k.pipe(&[vec3(0.5, 0.56, 0.38), vec3(0.64, 0.64, 0.56), vec3(0.56, 0.5, 0.7)], 0.014, 4, steel);
    for (x, z, f) in [(0.3, 1.0, Vec3::Z), (-0.2, -1.0, Vec3::NEG_Z), (1.0, -0.2, Vec3::X)] { let p = vec3(x * 0.86, 0.72, z * 0.86) * vec3(if f.x != 0.0 { 1.0 } else { 1.16 }, 1.0, if f.z != 0.0 { 1.0 } else { 1.16 }); k.ball(p, vec3(0.11, 0.16, 0.11), mat(0xc2b08a)); k.bar(p + Vec3::Y * 0.14, p + Vec3::Y * 0.46 - f * 0.04, 0.01, 0.01, rope); }
    // Four canes up from the corners to the burner's frame, and the burner in it: two cans, their coils, the pilot light.
    let top = 2.46; k.must(1, |k| { for (x, z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] { k.pipe(&[vec3(x * (w - 0.05), 0.2, z * (w - 0.05)), vec3(x * (w - 0.04), h + 0.3, z * (w - 0.04)), vec3(x * 0.46, top, z * 0.46)], 0.022, 5, cane); } });
    k.must(1, |k| k.pipe(&[vec3(0.46, top, 0.46), vec3(0.46, top, -0.46), vec3(-0.46, top, -0.46), vec3(-0.46, top, 0.46), vec3(0.46, top, 0.46)], 0.025, 5, steel));
    for z in [0.16, -0.16] { k.drum(vec3(0.0, top - 0.04, z), 0.11, 0.26, 10, steel); k.ring(vec3(0.0, top + 0.27, z), Vec3::Y, 0.1, 0.018, 12, 4, met(0x8a6a4a)); k.ring(vec3(0.0, top + 0.32, z), Vec3::Y, 0.085, 0.016, 12, 4, met(0x8a6a4a)); k.bar(vec3(0.0, top, z), vec3(0.0, top, z * 2.9), 0.02, 0.02, steel); }
    k.ball(vec3(0.0, top + 0.26, 0.0), Vec3::splat(0.03), Ink::new(0x7fc8ff, Mat::Glow));
    k.pipe(&[vec3(-0.5, 1.0, 0.5), vec3(-0.3, 1.9, 0.3), vec3(-0.08, top - 0.04, 0.16)], 0.012, 4, mat(DARK)); k.pipe(&[vec3(-0.5, 1.0, -0.5), vec3(-0.3, 1.9, -0.3), vec3(-0.08, top - 0.04, -0.16)], 0.012, 4, mat(DARK));
    // The card of the winds on its post, where the pilot looks.
    k.bar(vec3(0.62, 0.16, 0.0), vec3(0.62, 1.3, 0.0), 0.018, 0.018, cane); k.tilt(vec3(0.6, 1.36, 0.0), Quat::from_rotation_z(-0.7), vec3(0.03, 0.22, 0.26), 0.01, mat(DARK)); k.dial(vec3(0.585, 1.375, 0.0), vec3(-0.76, 0.64, 0.0), 0.085, mat(0xf2ecd8), steel);
    // The envelope: gores of cloth from the mouth to the crown, in bands; its lines down to the frame.
    let (n, ys): (usize, &[f32]) = match k.d { 0 => (24, &[3.9, 4.6, 5.6, 7.0, 8.6, 10.4, 12.2, 13.8, 15.3, 16.8, 18.1, 19.2, 20.1, 20.7, 21.0]), 1 => (12, &[3.9, 5.6, 8.6, 12.2, 15.3, 18.1, 20.1, 21.0]), _ => (8, &[3.9, 8.6, 14.8, 19.2, 21.0]) };
    let rows: Vec<Vec<Vec3>> = ys.iter().map(|&y| (0..n).map(|j| { let (s, c) = (j as f32 / n as f32 * TAU).sin_cos(); let r = bag(y); vec3(c * r, y, s * r) }).collect()).collect();
    let paint = |p: Vec3| { let gore = ((p.z.atan2(p.x) / TAU + 1.0) * 12.0) as u32 % 12; let band = p.y > 9.2 && p.y < 11.6 || p.y > 18.6; if band { she(0xf2ead4) } else { she([0xd8452e, 0xe8b93a, 0x2f7f8c][(gore % 3) as usize]) } };
    let skin = Skin::grid(&rows, true, 60.0).to(k.d, 0, |p| p.y - 9.2).to(k.d, 0, |p| p.y - 11.6).to(k.d, 0, |p| p.y - 18.6);
    skin.lay(k, |p, _| paint(p)); if k.d < 1 { Skin::grid(&rows, true, 60.0).turned(0.02).lay(k, |p, _| paint(p).tone(0.6)); k.ring(vec3(0.0, 3.9, 0.0), Vec3::Y, bag(3.9), 0.04, 20, 4, rope); }
    k.must(1, |k| { for j in 0..8 { let (s, c) = ((j as f32 + 0.5) / 8.0 * TAU).sin_cos(); let r = bag(3.9); k.bar(vec3(c.signum() * 0.46, top, s.signum() * 0.46), vec3(c * r, 3.9, s * r), 0.012, 0.012, rope); } });
}
/// The flame, a metre tall: drawn as tall as the burner is open.
pub fn flame(k: &mut K) {
    let n = k.n(18) as usize; let rows = |line: &[(f32, f32)]| -> Vec<Vec<Vec3>> { line.iter().map(|&(y, r)| (0..n).map(|j| { let (s, c) = (j as f32 / n as f32 * TAU).sin_cos(); vec3(c * r, y, s * r) }).collect()).collect() };
    let outer = rows(&[(0.0, 0.12), (0.12, 0.2), (0.4, 0.22), (0.7, 0.13), (0.98, 0.02)]); Skin::grid(&outer, true, 80.0).cap(&outer[0], false).cap(&outer[4], true).lay(k, |p, _| Ink::new(if p.y < 0.2 { 0x7fb8ff } else { 0xffa23a }, Mat::Glow));
    let core = rows(&[(0.02, 0.06), (0.3, 0.1), (0.6, 0.02)]); Skin::grid(&core, true, 80.0).cap(&core[2], true).lay(k, |_, _| Ink::new(0xfff0c8, Mat::Lamp));
}
/// The burner's lever, hanging where a hand reaches it: pulled, the flame roars.
pub fn burner_lever(k: &mut K) { let steel = met(0xb4bbc1); k.bar(Vec3::ZERO, vec3(0.0, -0.26, 0.0), 0.012, 0.012, steel); k.bar(vec3(0.0, -0.3, -0.2), vec3(0.0, -0.3, 0.2), 0.02, 0.02, mat(0xc9302a)); k.both(|k| k.bar(vec3(0.0, -0.26, 0.0), vec3(0.0, -0.3, 0.16), 0.01, 0.01, steel)); k.put(Mat4::IDENTITY, |k| k.ball(Vec3::ZERO, Vec3::splat(0.03), steel)); }
