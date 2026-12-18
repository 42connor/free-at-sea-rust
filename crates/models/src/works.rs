//! What MAKING builds (fas_core::make): the smelter cold and lit, the crafting table, the stove, the rain barrel, the
//! signal fire, and the two looks in brick and iron. Drawn as the kit's parts are (kit.rs): facing +z in their cell with
//! the foot's middle at the origin, then turned to face +x; an edge part stands on the +z edge before the turn.
//! The smelter's style 1 is the lit one: the game flips a smelter's style as it lights and dies.
use crate::kit::bits::*;
use crate::{Library, Name, shapes::Ink};
use fas_core::ids::PartId;
use fas_core::kit::{CELL, RISE};
use glam::{Mat4, Vec3, vec2, vec3};

const E: f32 = CELL * 0.5;
const H: f32 = RISE;
const BRICK: u32 = 0xA8553A;
const IRON: u32 = 0x474C52;
/// The parts drawn here and not by the kit.
pub fn owns(id: PartId) -> bool { use PartId::*; matches!(id, Smelter | Craftbench | Stove | Barrel | Signal | Brickwall | Ironrail) }
/// Which step of the ladder each takes at each distance (`cargo test -p fas_models works::tests::steps -- --ignored --nocapture` prints them anew).
const STEPS: &Steps = &[[0, 4, 9], [0, 4, 9], [0, 4, 9], [0, 4, 9], [0, 4, 9], [0, 4, 9], [0, 4, 9], [0, 4, 9], [0, 4, 9]];
pub fn add(l: &mut Library) { make(l, jobs(), STEPS); }
fn jobs() -> Vec<Job> {
    use PartId::*;
    let one = |id: PartId, s: u8, most: usize, far: [f32; 3]| Job { names: vec![Name::Part(id, s, 0)], far, most: [most, most * 3 / 10, 72], unit: 1.0, ground: true, draw: Box::new(move |p| p.at(spin(90.0), |p| draw(p, id, s))) };
    vec![
        one(Smelter, 0, 1100, [12.0, 45.0, 400.0]), one(Smelter, 1, 1100, [12.0, 45.0, 400.0]), one(Craftbench, 0, 1300, [12.0, 40.0, 260.0]), one(Stove, 0, 1100, [12.0, 40.0, 260.0]),
        one(Barrel, 0, 900, [10.0, 30.0, 200.0]), one(Signal, 0, 900, [12.0, 45.0, 600.0]), one(Brickwall, 0, 450, [12.0, 45.0, 1200.0]), one(Brickwall, 1, 450, [12.0, 45.0, 1200.0]), one(Ironrail, 0, 450, [12.0, 40.0, 260.0]),
    ]
}
fn draw(p: &mut P, id: PartId, style: u8) {
    match id {
        PartId::Smelter => smelter(p, style == 1),
        PartId::Craftbench => craftbench(p),
        PartId::Stove => stove(p),
        PartId::Barrel => barrel(p),
        PartId::Signal => signal(p),
        PartId::Brickwall => brickwall(p, style),
        PartId::Ironrail => ironrail(p),
        _ => {}
    }
}
/// Courses of brick from `y0` to `y1`, `w` by `d` at the foot and narrowing by `taper` to the top: fewer, taller courses from further off.
fn courses(p: &mut P, mid: Vec3, w: f32, d: f32, y0: f32, y1: f32, taper: f32, rows: usize, i: Ink) {
    let n = match p.lod { 0 => rows, 1 => rows.div_ceil(2), _ => 1 };
    let h = (y1 - y0) / n as f32;
    for k in 0..n { let t = k as f32 / n as f32; p.block(mid + Vec3::Y * (y0 + h * (k as f32 + 0.5)), vec3(w - taper * t, h, d - taper * t), 0.012, i.tone(grain(k * 5 + 1, 0.8, 1.06))); }
}
/// A furnace of brick on a stone foot: the fire's mouth to the front, a flue at the back, an iron band and door.
fn smelter(p: &mut P, lit: bool) {
    let (stone, brick, iron, soot) = (Ink::matte(c::STONE), Ink::matte(BRICK), Ink::metal(IRON), Ink::matte(0x2A2522));
    if p.lod > 1 {
        return p.keep(|p| {
            p.block(vec3(0.0, 0.11, 0.0), vec3(1.16, 0.22, 1.16), 0.0, stone.tone(0.86)); p.block(vec3(0.0, 0.62, 0.0), vec3(0.92, 0.8, 0.92), 0.0, brick); p.block(vec3(0.0, 1.38, -0.2), vec3(0.38, 0.72, 0.38), 0.0, brick.tone(0.9));
            p.block(vec3(0.0, 0.45, 0.44), vec3(0.42, 0.38, 0.08), 0.0, if lit { glow(0xFF8A24) } else { soot }); if lit { p.block(vec3(0.0, 1.75, -0.2), vec3(0.24, 0.02, 0.24), 0.0, glow(0xE8501C)); }
        });
    }
    p.block(vec3(0.0, 0.11, 0.0), vec3(1.16, 0.22, 1.16), 0.03, stone.tone(0.86));
    courses(p, Vec3::ZERO, 1.0, 1.0, 0.22, 1.0, 0.18, 6, brick);
    p.block(vec3(0.0, 1.04, 0.0), vec3(0.88, 0.08, 0.88), 0.02, stone);
    // The flue, sooted toward its top.
    courses(p, vec3(0.0, 0.0, -0.2), 0.4, 0.4, 1.08, 1.68, 0.06, 4, brick.tone(0.9));
    p.block(vec3(0.0, 1.71, -0.2), vec3(0.42, 0.07, 0.42), 0.012, stone.tone(0.7));
    p.block(vec3(0.0, 1.752, -0.2), vec3(0.24, 0.012, 0.24), 0.0, if lit { glow(0xE8501C) } else { soot });
    // The mouth: an arch of stone about the dark, or the fire.
    p.block(vec3(0.0, 0.45, 0.385), vec3(0.4, 0.36, 0.2), 0.0, if lit { glow(0xFF8A24) } else { soot });
    if lit { p.block(vec3(0.0, 0.36, 0.39), vec3(0.3, 0.16, 0.2), 0.0, glow(0xFFD668)); }
    p.block(vec3(0.0, 0.68, 0.46), vec3(0.58, 0.1, 0.08), 0.014, stone.tone(1.05));
    p.both(|p, s| p.block(vec3(s * 0.245, 0.45, 0.46), vec3(0.09, 0.36, 0.08), 0.012, stone.tone(0.92)));
    p.block(vec3(0.0, 0.245, 0.56), vec3(0.66, 0.05, 0.22), 0.012, stone.tone(0.8));
    p.block(vec3(0.0, 0.86, 0.0), vec3(0.9, 0.045, 0.9), 0.0, iron);
    // The door, swung open on its pin.
    p.at(put(vec3(0.29, 0.45, 0.5)) * spin(-24.0), |p| { p.block(vec3(0.19, 0.0, 0.0), vec3(0.38, 0.34, 0.03), 0.008, iron.tone(0.9)); p.near(|p| p.rod(vec3(0.3, 0.0, 0.015), vec3(0.3, 0.0, 0.07), 0.018, 0.018, 6, Ink::metal(c::GALV_LT))); });
    // What feeds it: split wood stacked by, and a rake leant on the brick.
    if p.lod < 2 {
        for k in 0..5 { let (row, n) = (k / 3, k % 3); p.rod(vec3(-0.56, 0.27 + row as f32 * 0.085, 0.36 + n as f32 * 0.09 + row as f32 * 0.045), vec3(-0.2, 0.27 + row as f32 * 0.085, 0.38 + n as f32 * 0.09 + row as f32 * 0.045), 0.042, 0.04, 6, wood(c::DRIFT).tone(grain(k, 0.75, 1.0))); }
        p.near(|p| { p.rod(vec3(0.53, 0.22, 0.2), vec3(0.47, 1.3, 0.05), 0.014, 0.014, 5, iron); p.block(vec3(0.535, 0.24, 0.2), vec3(0.03, 0.05, 0.16), 0.0, iron); });
    }
}
/// The crafting table: an iron top on a timber frame, a vice, a small lathe, an anvil, and a board of files behind.
fn craftbench(p: &mut P) {
    let (t, iron, steel, brass) = (wood(c::LARCH), Ink::metal(IRON), Ink::metal(c::GALV_LT), Ink::metal(c::BRASS));
    let (z0, z1) = (-0.66, 0.1);
    if p.lod > 1 {
        return p.keep(|p| {
            p.span(vec3(-0.68, 0.84, z0), vec3(0.68, 0.93, z1), 0.0, Ink::metal(0x66707A)); p.both(|p, s| p.span(vec3(s * 0.5, 0.0, z0 + 0.05), vec3(s * 0.62, 0.84, z1 - 0.05), 0.0, t.tone(0.76)));
            p.span(vec3(-0.62, 0.26, z0 + 0.06), vec3(0.62, 0.3, z1 - 0.06), 0.0, t.tone(0.72)); p.span(vec3(-0.66, 0.93, z0 - 0.05), vec3(0.66, 1.86, z0 + 0.02), 0.0, Ink::matte(0x56646E));
        });
    }
    p.span(vec3(-0.68, 0.84, z0), vec3(0.68, 0.9, z1), 0.012, t.tone(0.9));
    p.span(vec3(-0.69, 0.9, z0 - 0.01), vec3(0.69, 0.93, z1 + 0.01), 0.008, Ink::metal(0x66707A));
    p.both(|p, s| { for z in [z0 + 0.1, z1 - 0.1] { p.span(vec3(s * 0.5, 0.0, z - 0.055), vec3(s * 0.62, 0.84, z + 0.055), 0.014, t.tone(0.76)); } p.span(vec3(s * 0.52, 0.18, z0 + 0.1), vec3(s * 0.6, 0.28, z1 - 0.1), 0.01, t.tone(0.68)); });
    p.span(vec3(-0.62, 0.26, z0 + 0.06), vec3(0.62, 0.3, z1 - 0.06), 0.008, t.tone(0.72));
    // Under it: a crate of offcuts, a coil of wire, an oil can.
    p.span(vec3(-0.5, 0.3, -0.52), vec3(-0.05, 0.52, -0.18), 0.016, wood(c::DRIFT_DK));
    p.near(|p| for k in 0..4 { p.rod(vec3(-0.44 + k as f32 * 0.11, 0.5, -0.42), vec3(-0.42 + k as f32 * 0.11, 0.62, -0.3), 0.018, 0.018, 5, steel.tone(grain(k, 0.6, 1.0))); });
    p.at(put(vec3(0.26, 0.3, -0.34)), |p| for k in 0..3 { p.hoop(vec3(0.0, 0.02 + k as f32 * 0.035, 0.0), 0.12, 0.022, 12, Ink::metal(0xC0703A)); });
    // The vice.
    p.block(vec3(0.5, 0.965, 0.0), vec3(0.2, 0.07, 0.2), 0.014, iron); p.block(vec3(0.5, 1.06, -0.04), vec3(0.22, 0.13, 0.06), 0.014, iron); p.block(vec3(0.5, 1.06, 0.1), vec3(0.22, 0.13, 0.05), 0.014, iron);
    p.rod(vec3(0.5, 1.0, 0.08), vec3(0.5, 1.0, 0.27), 0.02, 0.02, 6, steel); p.keep(|p| if p.lod < 2 { p.rod(vec3(0.39, 1.0, 0.25), vec3(0.61, 1.0, 0.25), 0.011, 0.011, 5, steel) });
    // The lathe: a bed, a headstock with its wheel, a tailstock, and a brass rod between the centres.
    p.span(vec3(-0.62, 0.93, -0.36), vec3(-0.04, 0.98, -0.2), 0.008, iron.tone(0.85));
    p.block(vec3(-0.54, 1.08, -0.28), vec3(0.14, 0.2, 0.16), 0.014, Ink::matte(0x3E6E78));
    p.block(vec3(-0.1, 1.05, -0.28), vec3(0.1, 0.14, 0.12), 0.012, Ink::matte(0x3E6E78));
    p.rod(vec3(-0.47, 1.1, -0.28), vec3(-0.4, 1.1, -0.28), 0.06, 0.06, 10, steel);
    p.rod(vec3(-0.4, 1.1, -0.28), vec3(-0.15, 1.1, -0.28), 0.022, 0.022, 8, brass);
    p.keep(|p| p.at(put(vec3(-0.625, 1.1, -0.28)) * Mat4::from_rotation_z(PI / 2.0), |p| p.hoop(Vec3::ZERO, 0.1, 0.016, 14, iron)));
    // The anvil, on the open end of the top.
    p.at(put(vec3(0.1, 0.93, -0.12)), |p| { p.block(vec3(0.0, 0.03, 0.0), vec3(0.2, 0.06, 0.13), 0.01, iron.tone(0.8)); p.block(vec3(0.0, 0.09, 0.0), vec3(0.1, 0.07, 0.08), 0.008, iron.tone(0.8)); p.block(vec3(0.0, 0.155, 0.0), vec3(0.26, 0.065, 0.12), 0.012, iron); p.rod(vec3(0.13, 0.155, 0.0), vec3(0.25, 0.165, 0.0), 0.045, 0.008, 7, iron); });
    p.near(|p| p.at(put(vec3(0.12, 1.13, -0.12)) * spin(28.0), |p| { p.rod(vec3(-0.14, 0.0, 0.0), vec3(0.1, 0.0, 0.0), 0.014, 0.012, 5, wood(c::LARCH_LT)); p.block(vec3(0.12, 0.0, 0.0), vec3(0.06, 0.055, 0.12), 0.008, steel.tone(0.7)); }));
    // The board behind: files and spanners in a row, a gear on a nail, a lamp on its arm.
    p.span(vec3(-0.64, 0.95, z0 - 0.04), vec3(0.64, 1.8, z0 + 0.01), 0.012, Ink::matte(0x56646E));
    for x in [-0.62, 0.62] { p.span(vec3(x - 0.035, 0.86, z0 - 0.06), vec3(x + 0.035, 1.86, z0 + 0.03), 0.01, t.tone(0.8)); }
    p.span(vec3(-0.66, 1.8, z0 - 0.06), vec3(0.66, 1.86, z0 + 0.14), 0.012, t);
    let f = z0 + 0.03;
    if p.lod < 2 { for k in 0..6 { let x = -0.5 + k as f32 * 0.1; let l = 0.2 + 0.07 * grain(k * 3, 0.0, 1.0); p.block(vec3(x, 1.62 - l * 0.5, f), vec3(0.028, l, 0.01), 0.0, steel.tone(grain(k, 0.7, 1.0))); p.near(|p| p.rod(vec3(x, 1.62, f), vec3(x, 1.72, f), 0.016, 0.014, 5, wood([c::RED, c::YELLOW, c::BLUE][k % 3]))); } }
    p.keep(|p| p.at(put(vec3(0.3, 1.45, f + 0.01)) * Mat4::from_rotation_x(PI / 2.0), |p| { p.hoop_of(Vec3::ZERO, 0.11, 0.035, 0.02, 12, 4, brass); if p.lod == 0 { for k in 0..8 { let d = around(k, 8, 0.15); p.block(d, vec3(0.04, 0.02, 0.04), 0.0, brass.tone(0.85)); } } }));
    p.at(put(vec3(0.5, 1.74, z0 + 0.12)), |p| { p.block(Vec3::ZERO, vec3(0.16, 0.05, 0.12), 0.012, iron); p.block(vec3(0.0, -0.035, 0.0), vec3(0.11, 0.02, 0.08), 0.0, lamp(c::LAMP)); });
}
/// A brick range with an iron plate, a fire door, a flue pipe, and a pot and a kettle on.
fn stove(p: &mut P) {
    let (brick, iron, stone) = (Ink::matte(BRICK), Ink::metal(IRON), Ink::matte(c::STONE));
    p.block(vec3(0.0, 0.05, -0.12), vec3(1.2, 0.1, 0.92), 0.02, stone.tone(0.85));
    courses(p, vec3(0.0, 0.0, -0.12), 1.1, 0.82, 0.1, 0.8, 0.0, 5, brick);
    p.block(vec3(0.0, 0.83, -0.12), vec3(1.18, 0.06, 0.9), 0.012, iron);
    // Two rings on the plate, the door and the ash drawer below, and a line of fire in the door's grate.
    if p.lod < 2 { p.both(|p, s| p.hoop(vec3(s * 0.28, 0.862, -0.06), 0.14, 0.012, 12, iron.tone(0.7))); }
    p.block(vec3(0.0, 0.47, 0.295), vec3(0.42, 0.3, 0.03), 0.01, iron.tone(0.9));
    p.block(vec3(0.0, 0.45, 0.312), vec3(0.28, 0.05, 0.012), 0.0, glow(0xFF8A24));
    p.block(vec3(0.0, 0.21, 0.295), vec3(0.42, 0.1, 0.03), 0.008, iron.tone(0.8));
    p.near(|p| { p.rod(vec3(-0.12, 0.58, 0.31), vec3(0.12, 0.58, 0.31), 0.012, 0.012, 5, Ink::metal(c::BRASS)); p.rod(vec3(-0.1, 0.21, 0.31), vec3(0.1, 0.21, 0.33), 0.01, 0.01, 5, Ink::metal(c::BRASS)); });
    // The flue: up the back, and a cowl.
    p.rod(vec3(0.36, 0.86, -0.36), vec3(0.36, 2.3, -0.36), 0.075, 0.075, 8, iron.tone(0.85));
    p.keep(|p| p.at(put(vec3(0.36, 2.3, -0.36)), |p| p.lathe(&[(0.16, 0.0), (0.16, 0.02), (0.0, 0.13)], 8, iron)));
    p.near(|p| p.hoop(vec3(0.36, 1.5, -0.36), 0.08, 0.014, 10, Ink::metal(c::GALV)));
    // The pot and the kettle.
    p.at(put(vec3(-0.28, 0.86, -0.06)), |p| { p.lathe(&[(0.13, 0.0), (0.155, 0.04), (0.155, 0.17), (0.14, 0.18)], 10, iron.tone(0.6)); p.keep(|p| p.drum(vec3(0.0, 0.16, 0.0), 0.135, 0.015, 10, Ink::matte(0xB8803A))); p.near(|p| p.both(|p, s| p.rod(vec3(s * 0.155, 0.13, 0.0), vec3(s * 0.2, 0.13, 0.0), 0.012, 0.012, 4, iron))); });
    p.at(put(vec3(0.28, 0.86, -0.06)), |p| { p.lathe(&[(0.1, 0.0), (0.125, 0.05), (0.09, 0.14), (0.03, 0.16), (0.03, 0.18)], 9, Ink::metal(0xB86E3C)); p.near(|p| { p.rod(vec3(0.1, 0.08, 0.0), vec3(0.2, 0.15, 0.0), 0.02, 0.01, 5, Ink::metal(0xB86E3C)); p.at(Mat4::from_rotation_x(PI / 2.0) * put(vec3(0.0, 0.0, -0.17)), |p| p.hoop(Vec3::ZERO, 0.07, 0.008, 8, iron)); }); });
}
/// A coopered barrel on two bearers, hooped in iron, under a funnel of plank; a brass tap low at the front.
fn barrel(p: &mut P) {
    let (oak, iron) = (wood(0x9A6B3E), Ink::metal(IRON));
    if p.lod > 1 { return p.keep(|p| { p.drum(vec3(0.0, 0.04, 0.0), 0.32, 0.9, 6, oak.tone(0.92)); p.block(vec3(0.0, 1.3, 0.0), vec3(1.06, 0.05, 1.06), 0.0, wood(c::LARCH_LT)); }); }
    p.both(|p, s| p.block(vec3(0.0, 0.04, s * 0.2), vec3(0.62, 0.08, 0.1), 0.012, wood(c::DRIFT_DK)));
    p.at(put(vec3(0.0, 0.08, 0.0)), |p| {
        // Staves with three iron hoops about them: the hoops are bands of the one turned shape.
        let line = [vec2(0.0, 0.0), vec2(0.26, 0.0), vec2(0.283, 0.07), vec2(0.297, 0.13), vec2(0.33, 0.4), vec2(0.336, 0.5), vec2(0.318, 0.72), vec2(0.303, 0.8), vec2(0.265, 0.9), vec2(0.0, 0.9)];
        p.lathe_by(&line, if p.lod == 0 { 14 } else { 8 }, |w| match w { 2 | 4 | 6 => iron, 8 => Ink::sheen(0x5E93A8), _ => oak.tone(grain(w, 0.88, 1.04)) });
        p.near(|p| { p.rod(vec3(0.0, 0.14, 0.3), vec3(0.0, 0.14, 0.4), 0.018, 0.018, 6, Ink::metal(c::BRASS)); p.rod(vec3(0.0, 0.14, 0.38), vec3(0.0, 0.08, 0.38), 0.014, 0.014, 5, Ink::metal(c::BRASS)); p.block(vec3(0.0, 0.18, 0.36), vec3(0.06, 0.02, 0.02), 0.0, Ink::metal(c::BRASS)); });
    });
    // The funnel: four boards leaning out from the barrel's mouth, on four props.
    for k in 0..4 {
        p.at(spin(k as f32 * 90.0), |p| {
            let a = [vec3(-0.2, 1.0, 0.2), vec3(0.2, 1.0, 0.2), vec3(0.5, 1.3, 0.5), vec3(-0.5, 1.3, 0.5)];
            p.keep(|p| p.sheet(&[vec![a[0], a[1]], vec![a[3], a[2]]], vec3(0.0, 0.707, -0.707), 0.025, |_| wood(c::LARCH_LT).tone(grain(k * 2 + 1, 0.8, 1.0))));
            if p.lod == 0 { p.rod(vec3(0.27, 0.9, 0.27), vec3(0.45, 1.26, 0.45), 0.018, 0.018, 5, wood(c::LARCH_DK)); }
        });
    }
}
/// A signal fire: an iron basket of charcoal on a post, stepped in a foot of stone.
fn signal(p: &mut P) {
    let (stone, iron, coal) = (Ink::matte(c::STONE), Ink::metal(IRON), Ink::matte(0x1E1B1A));
    if p.lod > 1 { return p.keep(|p| { p.block(vec3(0.0, 0.14, 0.0), vec3(0.56, 0.28, 0.56), 0.0, stone.tone(0.9)); p.block(vec3(0.0, 0.62, 0.0), vec3(0.07, 0.68, 0.07), 0.0, iron); p.lathe(&[(0.19, 0.94), (0.3, 1.3)], 6, iron.tone(0.8)); p.block(vec3(0.0, 1.31, 0.0), vec3(0.26, 0.03, 0.26), 0.0, glow(0xE8501C)); }); }
    p.drum(Vec3::ZERO, 0.34, 0.16, 8, stone.tone(0.82));
    p.drum(vec3(0.0, 0.16, 0.0), 0.24, 0.14, 8, stone);
    p.keep(|p| p.rod(vec3(0.0, 0.3, 0.0), vec3(0.0, 0.92, 0.0), 0.04, 0.032, 7, iron));
    if p.lod == 0 { for k in 0..3 { let d = around(k, 3, 1.0); p.rod(d * 0.2 + Vec3::Y * 0.3, Vec3::Y * 0.62, 0.016, 0.016, 5, iron); } }
    p.drum(vec3(0.0, 0.92, 0.0), 0.2, 0.03, 8, iron.tone(0.9));
    let n = if p.lod == 0 { 10 } else { 6 };
    for k in 0..n { let d = around(k, n, 1.0); p.keep(|p| p.rod(d * 0.19 + Vec3::Y * 0.94, d * 0.3 + Vec3::Y * 1.3, 0.011, 0.011, 4, iron)); }
    p.keep(|p| p.hoop_of(vec3(0.0, 1.3, 0.0), 0.3, 0.016, 0.016, if p.lod == 0 { 12 } else { 8 }, 4, iron));
    if p.lod == 0 { p.hoop_of(vec3(0.0, 1.12, 0.0), 0.245, 0.012, 0.012, 12, 4, iron); }
    // The charcoal, and the red in the heart of it.
    p.keep(|p| p.lump(vec3(0.0, 1.06, 0.0), vec3(0.2, 0.12, 0.2), 4, 8, 0.2, 3, coal));
    if p.lod == 0 { for k in 0..5 { let d = around(k, 5, 0.1); p.lump(d + Vec3::Y * (1.14 + 0.02 * chance(k, 4)), Vec3::splat(0.05), 3, 5, 0.25, k as u32, if k % 2 == 0 { glow(0xE8501C) } else { Ink::matte(0x262220) }); } } else { p.keep(|p| p.block(vec3(0.0, 1.17, 0.0), vec3(0.16, 0.05, 0.16), 0.0, glow(0xE8501C))); }
}
/// A wall of brick in stretcher bond on a stone footing, capped with a course on edge. Style 1 is limewashed.
fn brickwall(p: &mut P, style: u8) {
    let white = style == 1;
    let brick = if white { Ink::matte(0xEDE6D8) } else { Ink::matte(BRICK) };
    let (z0, z1) = (E - 0.19, E + 0.015);
    p.span(vec3(-E, 0.0, z0 - 0.015), vec3(E, 0.16, z1 + 0.012), 0.0, Ink::matte(c::STONE).tone(0.85));
    p.span(vec3(-E, H - 0.1, z0 - 0.01), vec3(E, H, z1 + 0.008), 0.0, brick.tone(if white { 0.92 } else { 0.8 }));
    let (y0, y1) = (0.16, H - 0.1);
    if p.lod > 1 { return p.span(vec3(-E, y0, z0), vec3(E, y1, z1), 0.0, brick.tone(0.95)); }
    // Courses, each a shade of its own; close by, a brick here and there stands proud and shows the bond.
    let rows = if p.lod == 0 { 14 } else { 7 };
    let h = (y1 - y0) / rows as f32;
    let spread = if white { 0.06 } else { 0.2 };
    for r in 0..rows {
        let (a, b) = (y0 + h * r as f32, y0 + h * (r + 1) as f32);
        p.span(vec3(-E, a, z0), vec3(E, b, z1), 0.0, brick.tone(1.0 - spread * chance(r, 5)));
        if p.lod == 0 && r % 2 == 1 { let k = (chance(r, 9) * 3.0) as usize; let x = -E + 0.375 * k as f32 + if r % 4 == 1 { 0.1875 } else { 0.0 }; p.span(vec3(x, a + 0.004, z0 - 0.009), vec3(x + 0.375, b - 0.004, z1 + 0.009), 0.0, brick.tone(1.0 - spread * (0.3 + chance(r, 2)))); }
    }
}
/// A rail of wrought bars between two cast posts with ball tops.
fn ironrail(p: &mut P) {
    let (iron, z) = (Ink::metal(0x3A3F45), E - 0.075);
    p.both(|p, s| { let x = s * (E - 0.05); p.keep(|p| p.rod(vec3(x, 0.0, z), vec3(x, 1.0, z), 0.04, 0.032, 6, iron)); if p.lod < 2 { p.ball(vec3(x, 1.05, z), Vec3::splat(0.05), 5, 8, iron.tone(1.15)); } p.near(|p| p.drum(vec3(x, 0.0, z), 0.065, 0.04, 8, iron.tone(0.85))); });
    p.keep(|p| { p.span(vec3(-E, 0.92, z - 0.02), vec3(E, 0.96, z + 0.02), 0.0, iron.tone(1.1)); p.span(vec3(-E, 0.12, z - 0.012), vec3(E, 0.15, z + 0.012), 0.0, iron); });
    if p.lod > 1 { return; }
    let n = if p.lod == 0 { 7 } else { 4 };
    for k in 0..n { let x = (k as f32 + 0.5) / n as f32 * (CELL - 0.2) - (E - 0.1); p.keep(|p| p.rod(vec3(x, 0.15, z), vec3(x, 0.92, z), 0.012, 0.012, 4, iron)); p.near(|p| p.at(put(vec3(x, 0.55, z)) * Mat4::from_rotation_x(PI / 2.0), |p| p.hoop(Vec3::ZERO, 0.045, 0.008, 8, iron))); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::look;
    fn lib() -> Library { let mut l = Library::default(); add(&mut l); l }
    #[test]
    fn sound() { let l = lib(); look::sound(&jobs(), STEPS, &l, |_| false); for j in jobs() { assert!(matches!(j.names[0], Name::Part(id, ..) if owns(id))); } }
    #[test] #[ignore]
    fn steps() { look::steps("WORKS", &jobs()); }
    /// Each stays in its cell, and the two edge parts reach both ends of their side.
    #[test]
    fn they_fit_their_cells() {
        let l = lib();
        for j in jobs() {
            let Name::Part(id, s, _) = j.names[0] else { continue };
            for (m, _) in &l.models[l.get(j.names[0]).0 as usize].lods {
                let (lo, hi) = m.bounds();
                assert!(lo.y > -0.01 && lo.x > -E - 0.03 && lo.z > -E - 0.03 && hi.z < E + 0.03 && hi.x < E + 0.03, "{id:?} {s}: {lo} {hi}");
                if matches!(id, PartId::Brickwall | PartId::Ironrail) { assert!((lo.z + E).abs() < 0.016 && (hi.z - E).abs() < 0.016 && hi.x > E - 0.16, "{id:?} {s}: {lo} {hi}"); }
            }
        }
    }
    #[test]
    fn painted() {
        let l = lib();
        let names: Vec<Name> = jobs().iter().map(|j| j.names[0]).collect();
        look::sheet("../making/works.png", &look::row(&l, &names, 420, 35.0, 22.0, 0), 420, 3);
        look::sheet("../making/works-back.png", &look::row(&l, &names, 420, 215.0, 22.0, 0), 420, 3);
        look::sheet("../making/works-lod1.png", &look::row(&l, &names, 200, 35.0, 22.0, 1), 200, 5);
        look::sheet("../making/works-lod2.png", &look::row(&l, &names, 200, 35.0, 22.0, 2), 200, 5);
    }
}
