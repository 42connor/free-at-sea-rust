//! The building kit, each part in each of its styles and marks, and what goes with it: drones, relics, the fire.
//!
//! A part is drawn in its cell with its foot's middle at the origin. Drawn here facing +z (as kit.ts had it), and turned
//! as a whole at the end so that it faces +x: an edge part's outside looks out over +x; a stair and a ladder climb toward
//! +x; a roof's eave is at +x and it rises toward -x by `ROOF_RISE`; a crane's jib and a bench look toward +x; a bunk's
//! and a workbench's back is at -x. A floor's top is y = 0 and it hangs `DECK` deep under it; a pontoon, a ballast and
//! what hangs under water fill their cell up to the floor over it.
//!
//! Marks: 0 is Mk I (and what a part without marks has), 2 and 3 the marks past it. A long roof: lay `Part(Roof, s, 0)`
//! lifted by n × `ROOF_RISE` for the nth cell up the slope, over n copies of `Part(Roof, ROOF_FILL, 0)`.
use crate::{Library, Name, shapes::Ink};
use fas_core::ids::*;
use fas_core::kit::{CELL, RISE};
use glam::{Mat4, Vec3, vec2, vec3};
pub(crate) mod bits;
pub(crate) mod steps;
mod build;
mod fence;
mod fit;
mod live;
#[cfg(test)]
pub(crate) mod look;
use bits::*;
pub(crate) use fit::lantern;
/// How deep a floor goes under its boards.
pub const DECK: f32 = 0.3;
/// How far a roof climbs over one cell.
pub const ROOF_RISE: f32 = 1.2;
/// The "style" of `PartId::Roof` that is a block of gable wall `ROOF_RISE` high, to stand under a roof further up a long slope.
pub const ROOF_FILL: u8 = 9;
/// How many styles of a part are drawn, and its last mark (0: it has none).
pub fn made(id: PartId) -> (u8, u8) {
    use PartId::*;
    match id {
        Floor | Wall | Window | Door | Rail => (4, 0),
        Roof => (5, 0),
        Float | Flowers => (3, 0),
        Stair | Hull | Glass | Post | Lamp | Awning | Pane | Glassfloor | Ladder | Gate | Vines | Brickwall | Smelter => (2, 0),
        Solar | Wind | Wave | Battery | Desal | Bed | Mussel | Kelp | Pen | Dock | Mast | Beacon => (1, 3),
        _ => (1, 0),
    }
}
/// Where a drone's rotors go on it: the one model, `DroneRotor`, at each.
pub const ROTORS: [Vec3; 4] = [vec3(0.42, 0.17, 0.42), vec3(0.42, 0.17, -0.42), vec3(-0.42, 0.17, 0.42), vec3(-0.42, 0.17, -0.42)];
const E: f32 = CELL * 0.5;
const U: f32 = CELL;
const H: f32 = RISE;
/// Stands on a floor, or hangs in the water.
fn stands(id: PartId) -> bool { use PartId::*; !matches!(id, Floor | Glassfloor | Float | Ballast | Leg | Mussel | Kelp | Pen | Wave | Dredge | Awning | Vines | Roof | Cleat | Dock) }
fn draw(p: &mut P, id: PartId, style: u8, mark: u8) {
    use PartId::*;
    match id {
        Floor | Wall | Window | Door | Rail | Roof | Stair | Float | Ballast | Leg | Hull | Glass | Lock | Post | Pane | Glassblock | Glassfloor | Ladder | Gate => build::draw(p, id, style),
        Solar | Wind | Wave | Battery | Desal | Tank | Bed | Mussel | Kelp | Dock | Pen | Fueltank | Mast | Beacon | Labbench | Dredge | Crane | Pump => live::draw(p, id, mark.max(1)),
        _ => fit::draw(p, id, style),
    }
}
pub fn add(l: &mut Library) { make(l, jobs(), steps::KIT); fence::add(l); }
fn jobs() -> Vec<Job> {
    let mut jobs: Vec<Job> = vec![];
    for &id in PartId::ALL {
        if crate::works::owns(id) || id == PartId::Fence { continue; } // drawn in works.rs, and in fence.rs
        let (styles, marks) = made(id);
        for s in 0..styles { for m in (0..=marks).filter(|m| *m != 1) { jobs.push(one(id, s, m)); } }
    }
    jobs.push(one(PartId::Roof, ROOF_FILL, 0));
    let job = |n: Name, far: [f32; 3], most: [usize; 3], ground: bool, draw: Box<dyn Fn(&mut P) + Send + Sync>| Job { names: vec![n], far, most, unit: 0.5, ground, draw };
    jobs.push(job(Name::Drone, [10.0, 40.0, 220.0], [900, 270, 60], false, Box::new(drone)));
    jobs.push(job(Name::DroneRotor, [10.0, 60.0, 60.0], [104, 30, 0], false, Box::new(rotor)));
    for &r in Relic::ALL { jobs.push(job(Name::Relic(r), [10.0, 60.0, 60.0], [700, 210, 0], true, Box::new(move |p| relic(p, r)))); }
    jobs.push(job(Name::Fire, [20.0, 300.0, 300.0], [300, 100, 0], false, Box::new(fire)));
    jobs
}
fn one(id: PartId, s: u8, m: u8) -> Job {
    use PartId::*;
    let far = match id {
        Floor | Wall | Window | Door | Roof | Float | Ballast | Hull | Glass | Lock | Pane | Glassblock | Glassfloor => [12.0, 45.0, 1200.0],
        Wind | Mast | Crane | Dock | Beacon | Tank | Solar | Wave | Leg | Stair => [14.0, 50.0, 600.0],
        Cleat | Herbs | Flowers | Lamp | Table | Bench | Cot | Desk => [10.0, 30.0, 160.0],
        _ => [12.0, 40.0, 260.0],
    };
    let most = match id {
        Floor | Wall | Roof | Rail | Float | Ballast | Leg | Glass | Pane | Glassblock | Glassfloor | Hull | Ladder | Post => 250,
        Window | Door | Stair | Gate | Lock => 450,
        Crane | Desal | Dock | Beacon => 1400,
        _ => 900,
    };
    // The few that keep their look only by going past their limit, by no more than half.
    let most = match (id, s, m) { (Float, 1, _) => 375, (Lock, ..) => 600, (Pen, _, 3) => 1350, _ => most };
    Job { names: vec![Name::Part(id, s, m)], far, most: [most, most * 3 / 10, 60], unit: 1.0, ground: stands(id), draw: Box::new(move |p| p.at(spin(90.0), |p| draw(p, id, s, m))) }
}
/// The pallet a machine was brought on and still stands on. Its top is 0.15 up.
fn pallet(p: &mut P, wide: f32, deep: f32) {
    for s in [-1.0, 0.0, 1.0] { p.block(vec3(0.0, 0.045, s * deep * 0.4), vec3(wide * 0.94, 0.09, 0.12), 0.0, wood(c::DRIFT_DK).tone(0.75)); }
    if p.lod > 1 { return p.block(vec3(0.0, 0.12, 0.0), vec3(wide, 0.06, deep), 0.0, wood(c::DRIFT)); }
    for k in 0..5 { p.at(put(vec3(wide * (k as f32 - 2.0) * 0.2, 0.12, 0.0)) * spin(90.0), |p| p.plank(Vec3::ZERO, vec3(deep, 0.06, wide * 0.2 - 0.03), 0.012, wood(c::DRIFT).tone(grain(k + 2, 0.78, 1.0)))); }
}
/// A leafy tuft: blades out from a middle, `n` of them.
pub(crate) fn tuft(p: &mut P, at: Vec3, r: f32, high: f32, n: usize, root: Ink, tip: Ink) {
    let wide = if p.lod == 0 { 1.0 } else { 1.5 };
    let n = if p.lod == 0 { n } else { (n / 2).max(3) };
    for k in 0..n {
        let d = spin(chance(k, 3) * 40.0).transform_vector3(around(k, n, 1.0));
        let q = 0.8 + 0.4 * chance(k, 5);
        let w = r * 0.32 * wide;
        p.blade(&[(at, w * 0.4), (at + d * r * 0.5 * q + Vec3::Y * high * q, w), (at + d * r * q + Vec3::Y * high * 0.62 * q, 0.001)], d.cross(Vec3::Y), 0.35, root, tip.tone(0.88 + 0.24 * chance(k, 7)));
    }
}

/// A carrying drone: a float-yellow shell over a dark frame, four ducted arms, a camera ahead, a claw and skids below.
fn drone(p: &mut P) {
    let (shell, dark, metal) = (Ink::sheen(c::YELLOW), Ink::matte(c::DARK), Ink::metal(c::GALV_LT));
    p.at(put(vec3(0.0, 0.06, 0.0)), |p| {
        p.prism_by(&[vec2(-0.2, -0.06), vec2(-0.24, 0.02), vec2(-0.16, 0.13), vec2(0.16, 0.13), vec2(0.24, 0.02), vec2(0.2, -0.06)], -0.32, 0.26, |k| if k == 2 { shell.tone(1.15) } else { shell }, shell.tone(0.9));
        p.prism(&[vec2(-0.19, -0.05), vec2(-0.19, 0.03), vec2(0.19, 0.03), vec2(0.19, -0.05)], 0.26, 0.4, dark);
        p.block(vec3(-0.03, 0.035, 0.0), vec3(0.5, 0.03, 0.5), 0.0, Ink::matte(c::ORANGE));
        p.block(vec3(-0.05, 0.145, 0.0), vec3(0.3, 0.04, 0.2), 0.012, dark);
    });
    p.ball(vec3(0.42, 0.05, 0.0), Vec3::splat(0.085), 6, 10, Ink::sheen(0x18222E));
    p.both(|p, s| {
        p.rod(vec3(0.36, 0.05, s * 0.145), vec3(0.42, 0.05, s * 0.145), 0.035, 0.04, 8, dark);
        p.rod(vec3(0.42, 0.05, s * 0.145), vec3(0.43, 0.05, s * 0.145), 0.032, 0.032, 8, lamp(0xFFF2C8));
        p.rod(vec3(0.16, 0.0, s * 0.17), vec3(0.2, -0.24, s * 0.25), 0.016, 0.016, 5, metal);
        p.rod(vec3(-0.2, 0.0, s * 0.17), vec3(-0.24, -0.24, s * 0.25), 0.016, 0.016, 5, metal);
        p.tube(&[vec3(-0.4, -0.2, s * 0.25), vec3(-0.32, -0.24, s * 0.25), vec3(0.28, -0.24, s * 0.25), vec3(0.36, -0.2, s * 0.25)], 6, |_| 0.022, dark);
    });
    for r in ROTORS {
        p.beam(vec3(r.x * 0.4, 0.09, r.z * 0.35), r - Vec3::Y * 0.05, 0.07, 0.045, 0.01, metal);
        p.drum(r - Vec3::Y * 0.1, 0.05, 0.085, 8, dark);
        p.hoop_of(r, 0.235, 0.016, 0.035, 14, 6, shell);
        for k in 0..3 { p.rod(r - Vec3::Y * 0.03, r + around(k, 3, 0.23) - Vec3::Y * 0.02, 0.008, 0.008, 4, dark); }
    }
    p.drum(vec3(0.0, -0.09, 0.0), 0.07, 0.09, 8, metal);
    for k in 0..3 {
        let d = around(k, 3, 1.0);
        p.beam(d * 0.05 - Vec3::Y * 0.08, d * 0.13 - Vec3::Y * 0.15, 0.03, 0.02, 0.0, dark);
        p.beam(d * 0.13 - Vec3::Y * 0.15, d * 0.05 - Vec3::Y * 0.22, 0.03, 0.02, 0.0, dark);
    }
    p.ball(vec3(-0.3, 0.2, 0.0), Vec3::splat(0.03), 4, 6, glow(0x6BE08A));
    p.rod(vec3(-0.22, 0.18, 0.1), vec3(-0.26, 0.4, 0.1), 0.008, 0.005, 4, dark);
}
fn rotor(p: &mut P) {
    p.drum(vec3(0.0, -0.02, 0.0), 0.03, 0.05, 8, Ink::metal(c::GALV_LT));
    for k in 0..3 {
        p.at(spin(k as f32 * 120.0) * Mat4::from_rotation_x(0.3), |p| {
            p.keep(|p| p.block(vec3(0.115, 0.0, 0.0), vec3(0.19, 0.008, 0.042), 0.003, Ink::matte(0x3C4148)));
            p.near(|p| p.block(vec3(0.2, 0.0, 0.0), vec3(0.022, 0.0084, 0.0424), 0.0, Ink::matte(c::ORANGE)));
        });
    }
}
/// The flame of a hearth or a torch, its foot at the origin: 0.6 m of it. Scale it to the fire.
fn fire(p: &mut P) {
    let tongue = |p: &mut P, at: Vec3, r: f32, h: f32, lean: Vec3, tip: Ink, hot: Ink| {
        let sides = if p.lod == 0 { 6 } else { 4 };
        let rings: Vec<Vec<Vec3>> = [(0.0f32, 0.55f32), (0.18, 1.0), (0.42, 0.78), (0.72, 0.34), (1.0, 0.0)].iter().map(|(y, w)| (0..sides).map(|k| at + Vec3::Y * *y * h + lean * *y * *y + around(sides - k, sides, (r * w).max(0.002))).collect()).collect();
        let o = crate::shapes::Build::new().loft(&rings, true, |r, _| blend(hot, tip, r as f32 / 4.0)).mesh();
        p.join(&o);
    };
    let (deep, mid, core) = (glow(0xE8501C), glow(0xFF8A24), glow(0xFFD668));
    tongue(p, Vec3::ZERO, 0.13, 0.6, vec3(0.06, 0.0, 0.02), deep, mid);
    for k in 0..4 { let d = around(k, 4, 1.0); tongue(p, d * 0.09, 0.075, 0.3 + 0.12 * chance(k, 2), d * 0.05, deep, mid); }
    tongue(p, vec3(0.03, 0.0, 0.1), 0.06, 0.28, vec3(0.0, 0.0, 0.03), mid, core);
    tongue(p, vec3(0.02, 0.0, -0.1), 0.06, 0.24, vec3(0.0, 0.0, -0.03), mid, core);
    tongue(p, vec3(0.1, 0.0, 0.0), 0.06, 0.26, vec3(0.03, 0.0, 0.0), mid, core);
}
/// What a legend leaves, about as big as a chest can hold: it stands on a plinth's top (`Part(Plinth)`, `PLINTH` up) or lies about.
fn relic(p: &mut P, r: Relic) {
    let brass = Ink::metal(c::BRASS);
    match r {
        Relic::SuckerRing => {
            let horn = Ink::sheen(0xD9B98C);
            p.at(put(vec3(0.0, 0.25, 0.0)) * Mat4::from_rotation_x(1.4), |p| {
                p.hoop_of(Vec3::ZERO, 0.19, 0.05, 0.045, 20, 8, horn);
                p.hoop(Vec3::Y * 0.03, 0.215, 0.02, 20, horn.tone(0.62));
                let n = if p.lod == 0 { 16 } else { 10 };
                for k in 0..n { let d = around(k, n, 1.0); p.keep(|p| p.rod(d * 0.15, d * 0.095 + Vec3::Y * 0.025, 0.018, 0.001, 5, Ink::sheen(0xF4E9CF))); }
            });
            p.block(vec3(0.0, 0.02, 0.0), vec3(0.22, 0.04, 0.12), 0.012, wood(c::LARCH_DK));
        }
        Relic::SerpentScale => p.at(put(vec3(0.0, 0.02, 0.0)) * Mat4::from_rotation_z(0.22), |p| {
            let line = [(0.0f32, 0.05f32), (0.1, 0.17), (0.24, 0.235), (0.38, 0.22), (0.5, 0.13), (0.58, 0.02)];
            let n = 7;
            let at = |s: (f32, f32), k: usize| { let t = k as f32 / n as f32 * 2.0 - 1.0; vec3(0.06 * (1.0 - t * t) * (s.1 / 0.235), s.0, t * s.1) };
            for (j, w) in line.windows(2).enumerate() {
                let rim = |k: usize| (k as f32 - 3.0).abs() / 3.0;
                p.sheet(&[(0..=n).map(|k| at(w[0], k)).collect(), (0..=n).map(|k| at(w[1], k)).collect()], Vec3::X, 0.02, |k| blend(Ink::sheen(0x1F6A5C), Ink::sheen(0xB8C25A), (rim(k) * 0.5 + j as f32 * 0.1).min(0.9)).tone(0.85 + 0.3 * ((j + k) % 2) as f32));
            }
        }),
        Relic::BackMoss => {
            p.lump(vec3(0.0, 0.1, 0.0), vec3(0.26, 0.11, 0.2), 4, 9, 0.14, 4, wood(0x5A4632));
            p.lump(vec3(0.0, 0.17, 0.0), vec3(0.24, 0.07, 0.185), 4, 9, 0.12, 8, Ink::matte(0x5C8A3C));
            for k in 0..6 { let d = around(k, 6, 0.13) * vec3(1.2, 1.0, 0.9); tuft(p, d + Vec3::Y * 0.2, 0.07, 0.12 + 0.06 * chance(k, 1), 5, leaf(0x4E7A34), leaf(0xB7C66A)); }
            for k in 0..5 { let d = around(k * 2 + 1, 10, 0.24); p.at(put(vec3(d.x, 0.1, d.z * 0.8)), |p| p.lathe(&[(0.045, 0.0), (0.025, 0.05), (0.012, 0.045)], 6, Ink::matte(0xD8D2C2))); }
        }
        Relic::SternLantern => {
            p.drum(Vec3::ZERO, 0.13, 0.04, 6, brass);
            p.lathe(&[(0.1, 0.04), (0.12, 0.08), (0.1, 0.1)], 6, brass.tone(0.75));
            p.lathe(&[(0.085, 0.1), (0.1, 0.2), (0.085, 0.3)], 6, glow(0x7FE0A0));
            for k in 0..6 { let d = around(k, 6, 1.0); p.keep(|p| { p.beam(d * 0.094 + Vec3::Y * 0.09, d * 0.112 + Vec3::Y * 0.2, 0.016, 0.016, 0.0, brass); p.beam(d * 0.112 + Vec3::Y * 0.2, d * 0.094 + Vec3::Y * 0.31, 0.016, 0.016, 0.0, brass); }); }
            p.lathe(&[(0.13, 0.3), (0.135, 0.32), (0.08, 0.4), (0.05, 0.42), (0.045, 0.46), (0.06, 0.47), (0.0, 0.5)], 6, brass);
            p.at(put(vec3(0.0, 0.53, 0.0)) * Mat4::from_rotation_x(PI / 2.0), |p| p.hoop(Vec3::ZERO, 0.04, 0.009, 12, brass.tone(0.8)));
        }
        Relic::SealSkin => {
            let fur = Ink::sheen(0x6E737C);
            for k in 0..3 { let s = 1.0 - k as f32 * 0.07; p.at(put(vec3(0.01 * k as f32, 0.045 + k as f32 * 0.075, 0.0)) * spin(6.0 * k as f32 - 5.0), |p| p.block(Vec3::ZERO, vec3(0.5 * s, 0.078, 0.34 * s), 0.034, fur.tone(1.0 - 0.14 * (k % 2) as f32))); }
            p.near(|p| for k in 0..9 { p.lump(vec3(0.17 * (chance(k, 1) * 2.0 - 1.0), 0.232, 0.11 * (chance(k, 2) * 2.0 - 1.0)), vec3(0.03, 0.006, 0.024), 3, 6, 0.1, k as u32, Ink::sheen(0x3B3F47)); });
            p.beam(vec3(0.02, 0.238, -0.18), vec3(0.02, 0.238, 0.18), 0.04, 0.012, 0.0, wood(c::ROPE));
            p.both(|p, s| p.beam(vec3(0.02, 0.24, s * 0.18), vec3(0.02, 0.01, s * 0.182), 0.04, 0.012, 0.0, wood(c::ROPE).tone(0.85)));
        }
        Relic::StormGlass => {
            p.drum(Vec3::ZERO, 0.15, 0.05, 12, wood(0x6B4327));
            p.drum(vec3(0.0, 0.05, 0.0), 0.12, 0.03, 12, brass);
            for k in 0..3 { let d = around(k, 3, 0.11); p.rod(d + Vec3::Y * 0.07, d + Vec3::Y * 0.46, 0.009, 0.009, 6, brass); }
            p.drum(vec3(0.0, 0.45, 0.0), 0.125, 0.03, 12, brass);
            p.ball(vec3(0.0, 0.5, 0.0), Vec3::splat(0.028), 5, 8, brass);
            p.lathe(&[(0.05, 0.08), (0.08, 0.11), (0.085, 0.36), (0.05, 0.41), (0.04, 0.45)], 10, glass(0xD6F0F4));
            let spark = [vec3(0.0, 0.1, 0.0), vec3(0.02, 0.2, 0.03), vec3(-0.03, 0.24, 0.0), vec3(0.03, 0.31, -0.02), vec3(0.0, 0.39, 0.01)];
            p.keep(|p| { for (k, w) in spark.windows(2).enumerate() { p.rod(w[0], w[1], 0.011 - 0.0015 * k as f32, 0.009 - 0.0015 * k as f32, 5, glow(0xA9D4FF)); } p.rod(spark[2], vec3(-0.05, 0.31, 0.03), 0.007, 0.003, 4, glow(0xA9D4FF)); });
        }
        Relic::DeepTooth => {
            let path: Vec<Vec3> = (0..8).map(|k| { let t = k as f32 / 7.0; vec3(0.16 * t * t - 0.05, 0.07 + 0.55 * t, 0.0) }).collect();
            p.tube(&path, 9, |t| 0.105 * (1.0 - t).powf(0.75) + 0.004, Ink::sheen(0xEFE4C8));
            p.at(put(vec3(-0.05, 0.0, 0.0)), |p| p.lathe(&[(0.1, 0.0), (0.135, 0.04), (0.12, 0.11), (0.1, 0.14)], 9, Ink::matte(0x8A7A62)));
            p.hoop_of(vec3(-0.043, 0.21, 0.0), 0.088, 0.012, 0.02, 14, 6, brass);
        }
        // (BOSSES) The trophies are made in boss.rs, which names them after this: here only the stand each sits on.
        _ => p.block(vec3(0.0, 0.02, 0.0), vec3(0.22, 0.04, 0.12), 0.012, wood(c::LARCH_DK)),
    }
}
/// How high a plinth's top is.
pub const PLINTH: f32 = 1.0;

/// Budgets and soundness, and the sheets to look at.
#[cfg(test)]
mod tests {
    use super::*;
    fn lib() -> Library { let mut l = Library::default(); add(&mut l); crate::works::add(&mut l); l }
    #[test]
    fn sound() { let l = lib(); look::sound(&jobs(), crate::kit::steps::KIT, &l, |_| false); }
    #[test] #[ignore]
    fn clock() { look::clock("kit", &jobs(), crate::kit::steps::KIT); }
    #[test] #[ignore]
    fn steps() { look::steps("KIT", &jobs()); }
    #[test]
    fn every_style_is_made_and_marks_grow() {
        let l = lib();
        for &id in PartId::ALL {
            let (s, m) = made(id);
            for k in 0..s { assert!(l.has(Name::Part(id, k, 0)), "{id:?} {k}"); }
            let t = |m| { let o = l.mesh(l.get(Name::Part(id, 0, m))).unwrap(); let (a, b) = o.bounds(); (o.triangles() as f32, b - a) };
            let grown = |a: (f32, Vec3), b: (f32, Vec3)| b.0 > a.0 * 1.08 || (b.1 / a.1).max_element() > 1.08;
            if m > 0 { assert!(grown(t(0), t(2)) && grown(t(0), t(3)), "{id:?}: {:?} {:?} {:?}", t(0), t(2), t(3)); }
        }
    }
    /// Edge parts and floors meet their neighbours: they reach both ends of their cell's side and not past it.
    #[test]
    fn parts_meet() {
        let l = lib();
        use PartId::*;
        for id in [Floor, Wall, Window, Door, Rail, Roof, Hull, Glass, Lock, Pane, Glassfloor, Gate] {
            for s in 0..made(id).0 {
                for (m, _) in &l.models[l.get(Name::Part(id, s, 0)).0 as usize].lods {
                    let (lo, hi) = m.bounds();
                    assert!((lo.z + E).abs() < 0.016 && (hi.z - E).abs() < 0.016 || id == Gate, "{id:?} {s}: {lo} {hi}");
                    assert!(hi.x > E - 0.16, "{id:?} {s}: {hi}");
                }
            }
        }
    }
    #[test]
    fn painted() {
        let l = lib();
        let ids: Vec<Name> = PartId::ALL.iter().flat_map(|&id| { let (s, m) = made(id); (0..s).map(move |k| Name::Part(id, k, 0)).chain((2..=m).map(move |k| Name::Part(id, 0, k))) }).collect();
        for (n, c) in ids.chunks(24).enumerate() {
            println!("parts{n}: {:?}", c.iter().map(|n| if let Name::Part(p, s, m) = n { format!("{} {s} {m}", p.id()) } else { String::new() }).collect::<Vec<_>>());
            look::sheet(&format!("parts{n}.png"), &look::row(&l, c, 330, 35.0, 24.0, 0), 330, 6);
            look::sheet(&format!("parts{n}-lod1.png"), &look::row(&l, c, 160, 35.0, 24.0, 1), 160, 6);
            look::sheet(&format!("parts{n}-lod2.png"), &look::row(&l, c, 160, 35.0, 24.0, 2), 160, 6);
        }
        let mut more = vec![Name::Drone, Name::DroneRotor, Name::Fire];
        more.extend(Relic::ALL.iter().map(|r| Name::Relic(*r)));
        look::sheet("relics.png", &look::row(&l, &more, 330, 35.0, 22.0, 0), 330, 5);
    }
    /// A little house on a raft, as a player would build it.
    #[test]
    fn homestead() {
        let l = lib();
        let mut list = vec![];
        let mut put = |id: PartId, m: u8, x: i32, y: f32, z: i32, turn: f32, tint: [f32; 3]| list.push((l.mesh(l.get(Name::Part(id, 0, m))).unwrap(), Mat4::from_rotation_translation(fas_draw::turn(turn * PI / 2.0), vec3(x as f32 * U, y * H, z as f32 * U)), Vec3::from(tint)));
        use PartId::*;
        let (w, sage) = ([1.0; 3], [0.72, 0.84, 0.74]);
        for x in 0..7 { for z in 0..5 { put(Floor, 0, x, 0.0, z, 0.0, w); put(Float, 0, x, -1.0, z, 0.0, w); } }
        for x in 0..3 { put(if x == 1 { Window } else { Wall }, 0, x, 0.0, 1, 1.0, sage); put(Wall, 0, x, 0.0, 0, 3.0, sage); for z in 0..2 { put(Roof, 0, x, 1.0, z, if z == 1 { 1.0 } else { 3.0 }, w); } }
        put(Door, 0, 2, 0.0, 0, 0.0, sage); put(Window, 0, 2, 0.0, 1, 0.0, sage);
        for z in 0..2 { put(Wall, 0, 0, 0.0, z, 2.0, sage); }
        for (id, m, x, z, t) in [(Solar, 0, 4, 0, 1.0), (Solar, 3, 5, 0, 1.0), (Wind, 2, 6, 0, 0.0), (Tank, 0, 0, 2, 0.0), (Planter, 0, 1, 2, 0.0), (Palm, 0, 3, 2, 0.0), (Crane, 0, 6, 2, 0.0), (Workbench, 0, 4, 2, 0.0), (Lamp, 0, 4, 4, 0.0), (Bench, 0, 2, 3, 1.0), (Chest, 0, 0, 3, 1.0), (Cleat, 0, 5, 4, 1.0), (Stall, 0, 6, 4, 1.0)] { put(id, m, x, 0.0, z, t, w); }
        for x in 0..4 { put(Rail, 0, x, 0.0, 4, 1.0, w); }
        for z in 2..5 { put(Rail, 0, 0, 0.0, z, 2.0, w); }
        look::sheet("homestead.png", &[look::picture(&list, 1300, 40.0, 24.0, Some(-0.9))], 1300, 1);
        look::sheet("homestead2.png", &[look::picture(&list, 1300, 140.0, 14.0, Some(-0.9))], 1300, 1);
    }
    #[test]
    fn quick() {
        look::table(&lib());
        for _ in 0..3 { let t = std::time::Instant::now(); let l = lib(); let a = t.elapsed(); let v: usize = l.models.iter().flat_map(|m| &m.lods).map(|m| m.0.verts.len()).sum(); println!("kit: {} models, {v} corners, {a:?}", l.models.len()); }
    }
}
