//! The colours of the ground, after terrain/paint.ts and the rock of karst.ts: by what it is, its height, its slope, how
//! wet it is and whose sea it is in. Mixed as they look (sRGB), given back linear. The water's own tint is the renderer's.
use super::{Ground, field::*, hash::*, plan::Sea};
use crate::ids::SeaId;
use glam::Vec3;

const fn c(r: f32, g: f32, b: f32) -> Vec3 { Vec3::new(r, g, b) }
struct Pal { sand: Vec3, grass: [Vec3; 3], wood: Vec3, soil: Vec3, rock: [Vec3; 2], bed: Vec3, silt: Vec3, snow: f32 }
const NEVER: f32 = 1e4;
fn pal(id: SeaId) -> &'static Pal {
    static ISLES: Pal = Pal { sand: c(0.92, 0.84, 0.66), grass: [c(0.40, 0.57, 0.20), c(0.56, 0.65, 0.29), c(0.29, 0.47, 0.17)], wood: c(0.23, 0.35, 0.15), soil: c(0.48, 0.37, 0.25), rock: [c(0.53, 0.48, 0.42), c(0.40, 0.37, 0.34)], bed: c(0.88, 0.84, 0.68), silt: c(0.54, 0.56, 0.48), snow: NEVER };
    static FIRE: Pal = Pal { sand: c(0.19, 0.175, 0.18), grass: [c(0.31, 0.51, 0.15), c(0.43, 0.56, 0.20), c(0.21, 0.40, 0.13)], wood: c(0.16, 0.29, 0.11), soil: c(0.27, 0.19, 0.15), rock: [c(0.27, 0.23, 0.22), c(0.18, 0.165, 0.17)], bed: c(0.25, 0.24, 0.24), silt: c(0.30, 0.30, 0.29), snow: NEVER };
    static ROOTS: Pal = Pal { sand: c(0.55, 0.47, 0.35), grass: [c(0.35, 0.49, 0.20), c(0.50, 0.56, 0.27), c(0.25, 0.40, 0.16)], wood: c(0.20, 0.31, 0.14), soil: c(0.36, 0.29, 0.21), rock: [c(0.42, 0.39, 0.33), c(0.33, 0.31, 0.27)], bed: c(0.55, 0.50, 0.38), silt: c(0.41, 0.39, 0.29), snow: NEVER };
    static LAKE: Pal = Pal { sand: c(0.62, 0.58, 0.50), grass: [c(0.37, 0.50, 0.22), c(0.58, 0.60, 0.30), c(0.27, 0.40, 0.18)], wood: c(0.24, 0.32, 0.17), soil: c(0.40, 0.33, 0.25), rock: [c(0.52, 0.51, 0.51), c(0.39, 0.39, 0.41)], bed: c(0.56, 0.53, 0.43), silt: c(0.40, 0.42, 0.36), snow: 86.0 };
    static KELP: Pal = Pal { sand: c(0.56, 0.53, 0.48), grass: [c(0.41, 0.48, 0.23), c(0.57, 0.55, 0.31), c(0.40, 0.34, 0.31)], wood: c(0.25, 0.30, 0.17), soil: c(0.36, 0.30, 0.23), rock: [c(0.47, 0.45, 0.42), c(0.34, 0.34, 0.35)], bed: c(0.50, 0.48, 0.40), silt: c(0.36, 0.39, 0.34), snow: NEVER };
    static KARST: Pal = Pal { sand: c(0.94, 0.89, 0.75), grass: [c(0.27, 0.45, 0.15), c(0.42, 0.54, 0.21), c(0.19, 0.36, 0.12)], wood: c(0.17, 0.30, 0.11), soil: c(0.45, 0.33, 0.22), rock: [c(0.60, 0.60, 0.56), c(0.44, 0.46, 0.45)], bed: c(0.76, 0.76, 0.60), silt: c(0.47, 0.52, 0.42), snow: NEVER };
    static ICE: Pal = Pal { sand: c(0.50, 0.49, 0.48), grass: [c(0.45, 0.45, 0.30), c(0.50, 0.47, 0.33), c(0.38, 0.38, 0.28)], wood: c(0.36, 0.36, 0.28), soil: c(0.36, 0.33, 0.30), rock: [c(0.34, 0.33, 0.35), c(0.24, 0.24, 0.26)], bed: c(0.47, 0.47, 0.44), silt: c(0.34, 0.37, 0.38), snow: 3.0 };
    static GLOW: Pal = Pal { sand: c(0.90, 0.87, 0.77), grass: [c(0.46, 0.57, 0.31), c(0.60, 0.64, 0.40), c(0.35, 0.47, 0.26)], wood: c(0.28, 0.38, 0.22), soil: c(0.45, 0.39, 0.31), rock: [c(0.50, 0.50, 0.52), c(0.36, 0.37, 0.41)], bed: c(0.90, 0.89, 0.78), silt: c(0.52, 0.56, 0.55), snow: NEVER };
    static GREY: Pal = Pal { sand: c(0.58, 0.53, 0.43), grass: [c(0.41, 0.46, 0.25), c(0.54, 0.53, 0.32), c(0.32, 0.36, 0.22)], wood: c(0.25, 0.29, 0.18), soil: c(0.34, 0.29, 0.23), rock: [c(0.36, 0.34, 0.33), c(0.25, 0.24, 0.25)], bed: c(0.55, 0.53, 0.42), silt: c(0.38, 0.40, 0.33), snow: NEVER };
    static BLACK: Pal = Pal { sand: c(0.26, 0.25, 0.26), grass: [c(0.33, 0.39, 0.24), c(0.40, 0.44, 0.28), c(0.25, 0.31, 0.20)], wood: c(0.22, 0.27, 0.18), soil: c(0.25, 0.22, 0.21), rock: [c(0.23, 0.22, 0.24), c(0.15, 0.15, 0.17)], bed: c(0.31, 0.32, 0.33), silt: c(0.25, 0.28, 0.29), snow: NEVER };
    match id {
        SeaId::Isles | SeaId::Blue | SeaId::Drift => &ISLES, SeaId::Volcano => &FIRE, SeaId::Mangrove => &ROOTS, SeaId::Lake => &LAKE, SeaId::Kelp | SeaId::HighSeas => &KELP,
        SeaId::Karst | SeaId::Drowned => &KARST, SeaId::Ice | SeaId::Cathedral => &ICE, SeaId::Glow => &GLOW, SeaId::Graveyard => &GREY, SeaId::Maelstrom => &BLACK,
    }
}
fn m(a: Vec3, b: Vec3, t: f32) -> Vec3 { a + (b - a) * c01(t) }
/// From how a colour looks to how much light it gives back (a close fit).
pub fn linear(v: Vec3) -> Vec3 { let v = v.clamp(Vec3::ZERO, Vec3::ONE); v * (v * (v * 0.305_306 + 0.682_171_1) + 0.012_522_9) }
/// How thick the woods are at a point of a sea (its own metres), 0 to 1: the paint and what grows both go by it.
pub fn grove(sea: &Sea, x: f32, z: f32) -> f32 { smooth(-0.28, 0.32, vn(x * 0.0135, z * 0.0135, sea.seed + 201) * 0.7 + vn(x * 0.041, z * 0.041, sea.seed + 202) * 0.4) }
/// Seagrass and weed beds on the floor, the same.
pub fn meadow(sea: &Sea, x: f32, z: f32) -> f32 { smooth(0.05, 0.4, vn(x * 0.017, z * 0.017, sea.seed + 203) * 0.75 + vn(x * 0.058, z * 0.058, sea.seed + 204) * 0.35) }

/// The weights the cover is made of: rock, snow, beach, all 0 to 1.
struct Mix { rock: f32, snow: f32, beach: f32, hard: bool }
fn weigh(sea: &Sea, pr: &Probe, floats: bool, x: f32, y: f32, z: f32, ny: f32) -> Mix {
    let p = pal(sea.id); let n = vn(x * 0.083, z * 0.083, sea.seed + 205);
    let hard = matches!(pr.stuff, Stuff::Lime | Stuff::Basalt | Stuff::Granite | Stuff::Lava | Stuff::Ice | Stuff::Marble) && pr.much > 0.3 && (floats || !pr.slab || pr.stuff != Stuff::Ice);
    let mut rock = smooth(0.83, 0.68, ny + n * 0.06);
    if y > -2.0 && y < 8.0 && pr.cliff > 0.4 && pr.e < 14.0 { rock = rock.max(smooth(0.4, 0.8, pr.cliff) * smooth(14.0, 5.0, pr.e) * smooth(0.97, 0.9, ny)); }
    if !floats && pr.slab { rock *= 0.6; }
    let snow = if p.snow < NEVER && y > 0.5 { smooth(-9.0, 9.0, y - p.snow - n * 12.0 - if p.snow > 50.0 { 0.0 } else { 6.0 }) * smooth(0.6, 0.78, ny) } else { 0.0 };
    // The beach: as wide as its band, and wherever it is as low as the wash.
    let edge = pr.beach * 0.95 + n * 3.5; let beach = if y < 0.0 { 1.0 } else { (smooth(edge + 4.0, edge - 1.0, pr.e) * smooth(5.0, 3.2, y)).max(smooth(0.9, 0.55, y)) };
    Mix { rock, snow, beach, hard }
}
/// What the top of the ground is.
pub fn cover(sea: &Sea, pr: &Probe, floats: bool, x: f32, z: f32, ny: f32, y: f32) -> Ground {
    let (x, z) = (x - sea.mid.x, z - sea.mid.y); let w = weigh(sea, pr, floats, x, y, z, ny);
    if w.hard { match pr.stuff { Stuff::Ice => return Ground::Ice, Stuff::Marble if pr.much > 0.5 => return Ground::Marble, Stuff::Lava if pr.much > 0.5 => return Ground::Lava, _ => {} } }
    if y < -0.3 {
        if pr.reef > 0.45 && y > -24.0 { return Ground::Coral; }
        if w.rock > 0.5 || (w.hard && ny < 0.9) { return Ground::Stone; }
        return if matches!(sea.id, SeaId::Mangrove | SeaId::Graveyard) || y < -34.0 { Ground::Mud } else { Ground::Sand };
    }
    if w.snow > 0.5 { return Ground::Snow; }
    if w.rock > 0.5 || (w.hard && (ny < 0.74 || y < 4.0)) || (pr.stuff == Stuff::Crater && pr.much > 0.2) || matches!(sea.id, SeaId::Maelstrom | SeaId::Ice) { return Ground::Stone; }
    if sea.id == SeaId::Mangrove && y < 1.3 { return Ground::Mud; }
    if w.beach > 0.5 { return Ground::Sand; }
    if grove(sea, x, z) > 0.75 { Ground::Soil } else { Ground::Grass }
}
/// Bare rock.
fn stone(sea: &Sea, p: &Pal, stuff: Stuff, x: f32, y: f32, z: f32) -> Vec3 {
    let s = sea.seed; let big = vn3(x * 0.05, y * 0.05, z * 0.05, s + 211); let fine = vn3(x * 0.4, y * 0.5, z * 0.4, s + 212);
    match stuff {
        Stuff::Lime => {
            // Pale limestone, streaked down its face by the rain: black, grey, rust, and cream where a slab has come away.
            let run = vn3(x * 0.33, y * 0.035, z * 0.33, s + 213); let run2 = vn3(x * 0.75, y * 0.05, z * 0.75, s + 214);
            let mut v = m(c(0.70, 0.69, 0.63), c(0.50, 0.52, 0.50), 0.5 + big * 0.7); v = m(v, c(0.20, 0.21, 0.19), smooth(0.25, 0.75, run) * 0.75); v = m(v, c(0.74, 0.52, 0.33), smooth(0.45, 0.85, -run) * 0.5); v = m(v, c(0.90, 0.84, 0.69), smooth(0.35, 0.8, run2 * 0.6 - big * 0.6) * 0.65);
            v * (1.0 + fine * 0.09)
        }
        Stuff::Ice => { let bed = (y * 0.55 + big * 3.0).sin() * 0.5 + 0.5; let mut v = m(c(0.80, 0.90, 0.95), c(0.47, 0.73, 0.85), smooth(22.0, -2.0, y + big * 9.0) * 0.8); v = m(v, c(0.62, 0.83, 0.92), bed * 0.35); v = m(v, c(0.20, 0.50, 0.66), smooth(0.35, 0.7, vn3(x * 0.09, y * 0.16, z * 0.09, s + 215)) * 0.6); m(v, c(0.26, 0.56, 0.66), smooth(0.5, -16.0, y) * 0.8) * (1.0 + fine * 0.035) }
        Stuff::Basalt | Stuff::Lava => { let col = vn(x * 0.8, z * 0.8, s + 216); let mut v = m(p.rock[1], c(0.29, 0.26, 0.255), 0.5 + big * 0.6 + col * 0.35); v = m(v, c(0.42, 0.24, 0.17), smooth(0.35, 0.8, big - fine * 0.2) * 0.45); v * (1.0 + col * 0.14) }
        Stuff::Marble => { let vein = 1.0 - vn3(x * 0.2, y * 0.2, z * 0.2, s + 217).abs(); m(c(0.83, 0.81, 0.74), c(0.60, 0.60, 0.57), smooth(0.86, 0.98, vein) * 0.5 + (0.5 + big * 0.5) * 0.25) * (1.0 + fine * 0.05) }
        _ => { let bed = (y * 1.15 + big * 2.6 + x * 0.05).sin(); let mut v = m(p.rock[0], p.rock[1], 0.5 + bed * 0.36 + big * 0.35); v = m(v, p.rock[0] * 1.16, smooth(0.3, 0.8, vn3(x * 0.16, y * 0.1, z * 0.16, s + 218)) * 0.5); v * (1.0 + fine * 0.11) }
    }
}
/// Living rock: pale stone and brown turf, with corals over it in soft beds some metres across, and a fine mottle.
fn living(x: f32, y: f32, z: f32, s: u32) -> Vec3 {
    let (u, w) = (x + y * 0.7, z - y * 0.7); let f = |k: f32, n: u32| vn(u * k, w * k, s + n); let (a, b, d, fine) = (f(0.11, 222), f(0.14, 223), f(0.19, 224), f(0.75, 225));
    let mut v = m(c(0.62, 0.55, 0.41), c(0.43, 0.39, 0.27), 0.5 + a * 0.5); v = m(v, c(0.74, 0.58, 0.34), smooth(0.15, 0.7, b) * 0.6); v = m(v, c(0.70, 0.44, 0.39), smooth(0.2, 0.75, -b) * 0.55); v = m(v, c(0.50, 0.41, 0.54), smooth(0.3, 0.8, d) * 0.45); v = m(v, c(0.42, 0.50, 0.36), smooth(0.3, 0.8, -d) * 0.5);
    v * (1.0 + fine * 0.16)
}
/// One corner's colour (linear) and sheen. `x`, `z` the world's; `floats` whether it is of the ground afloat.
pub fn paint(sea: &Sea, pr: &Probe, floats: bool, x: f32, y: f32, z: f32, ny: f32) -> (Vec3, f32) {
    let (x, z) = (x - sea.mid.x, z - sea.mid.y); let s = sea.seed; let p = pal(sea.id); let w = weigh(sea, pr, floats, x, y, z, ny); let stuff = if floats || !pr.slab { pr.stuff } else { Stuff::Plain };
    let (wide, mid, fine) = (vn(x * 0.012, z * 0.012, s + 206), vn(x * 0.06, z * 0.06, s + 207), vn(x * 0.41, z * 0.41, s + 208)); let mut sheen = 0.0f32;
    let bare = if w.rock > 0.01 || w.hard { stone(sea, p, stuff, x, y, z) } else { p.rock[0] };
    let mut v;
    if y > 0.0 {
        // Grass in three tones, darker under the woods, sand along the edge, bare soil where it is worn.
        let woods = if sea.id == SeaId::Volcano { grove(sea, x, z) * smooth(135.0, 85.0, y) } else { grove(sea, x, z) };
        let mut land = m(p.grass[0], p.grass[1], 0.35 + wide * 0.5 + mid * 0.45); land = m(land, p.grass[2], smooth(0.1, 0.7, mid - wide * 0.5) * 0.7); land = m(land, p.wood, woods * 0.8);
        land = m(land, p.soil, smooth(0.45, 0.8, fine * 0.5 + mid * 0.6) * 0.55 + smooth(0.93, 0.80, ny) * 0.3);
        if sea.id == SeaId::Volcano { land = m(land, m(p.soil, c(0.33, 0.22, 0.185), 0.5 + mid), smooth(95.0, 150.0, y + mid * 26.0 + wide * 22.0)); }
        if sea.id == SeaId::Mangrove { land = m(m(c(0.37, 0.32, 0.23), c(0.45, 0.43, 0.27), 0.5 + mid), land, smooth(0.8, 2.2, y + mid * 0.5)); sheen = smooth(1.2, 0.4, y) * 0.8; }
        if stuff == Stuff::Crater { land = m(land, m(c(0.46, 0.24, 0.17), c(0.24, 0.17, 0.16), 0.5 + mid * 0.9), 0.35 + pr.much); land = m(land, c(0.78, 0.66, 0.24), smooth(0.45, 0.8, vn(x * 0.09, z * 0.09, s + 219)) * pr.much * 0.8); }
        if matches!(sea.id, SeaId::Maelstrom | SeaId::Ice) { land = m(p.rock[0], p.soil, 0.5 + mid * 0.5); }
        let sand = m(p.sand, p.sand * 0.87, 0.35 + mid * 0.4) * (1.0 + fine * 0.03);
        v = m(land, sand, w.beach);
        // The last tide's line of weed.
        if w.beach > 0.5 && sea.dial.warm > 0.05 { v = m(v, c(0.30, 0.25, 0.16), smooth(0.16, 0.05, (y - 1.05 - mid * 0.22).abs()) * smooth(0.0, 0.5, fine) * 0.65); }
        v = m(v, bare, w.rock);
        match stuff {
            Stuff::Ice => { let snow = m(c(0.93, 0.955, 0.98), c(0.82, 0.90, 0.955), 0.35 + wide * 0.5 + mid * 0.3); let t = smooth(0.66, 0.86, ny + fine * 0.05) * smooth(0.2, 1.0, y); v = m(bare, snow, t); sheen = 0.9 * (1.0 - t); }
            Stuff::Lava => v = m(v, m(bare, p.wood, woods * smooth(0.8, 0.95, ny) * 0.45), pr.much),
            Stuff::Marble => v = m(v, bare, pr.much),
            Stuff::Lime | Stuff::Basalt | Stuff::Granite if pr.much > 0.0 => {
                // Green holds on every top and ledge that will take it.
                let top = if matches!(sea.id, SeaId::Maelstrom | SeaId::Ice) { 0.0 } else { smooth(0.50, 0.74, ny + fine * 0.10 + mid * 0.08) * smooth(3.0, 7.0, y) }; v = m(v, m(bare, land, top), pr.much);
            }
            Stuff::Pumice => v = m(v, m(c(0.66, 0.63, 0.57), c(0.50, 0.47, 0.43), 0.5 + mid * 0.6 + fine * 0.3), pr.much * 0.85),
            _ => {}
        }
        if w.snow > 0.0 { v = m(v, m(c(0.94, 0.95, 0.98), c(0.83, 0.88, 0.95), 0.3 + mid * 0.4), w.snow); }
        let soft = w.beach * (1.0 - w.rock) * if stuff == Stuff::Ice { 0.0 } else { 1.0 }; let wash = smooth(0.95, 0.35, y + mid * 0.12) * soft; v = m(v, v * 0.66, wash); sheen = sheen.max(wash * 0.9);
    } else {
        // Pale sand in the shallows to silt in the deep, weed in beds, coral on the reefs, rock where it is steep.
        v = m(p.bed, p.silt, smooth(-9.0, -70.0, y) * 0.9 + mid * 0.1) * (1.0 + fine * 0.035 + (x * 0.55 + z * 0.35 + mid * 5.0).sin() * 0.025);
        let weeds = match sea.id { SeaId::Isles | SeaId::Karst | SeaId::Glow | SeaId::Drowned | SeaId::Mangrove | SeaId::Graveyard => 0.75, SeaId::Kelp | SeaId::Lake => 0.5, _ => 0.0 }; if weeds > 0.0 { v = m(v, c(0.34, 0.43, 0.22), meadow(sea, x, z) * weeds * smooth(-1.4, -3.0, y) * smooth(-17.0, -10.0, y) * (1.0 - pr.reef)); }
        let mut rock = m(bare, c(0.30, 0.35, 0.22), (0.5 + mid * 0.5) * smooth(-38.0, -8.0, y) * 0.75);
        if sea.dial.warm > 0.6 { rock = m(rock, living(x, y, z, s), smooth(-26.0, -5.0, y) * 0.4 * smooth(-0.3, 0.6, mid)); }
        if stuff == Stuff::Ice { rock = bare; }
        let hard = match stuff { Stuff::Plain | Stuff::Crater | Stuff::Pumice => 0.0, Stuff::Ice => pr.much, Stuff::Marble => pr.much * 0.8, _ => pr.much * smooth(0.95, 0.8, ny) };
        if stuff == Stuff::Pumice && floats { rock = m(c(0.50, 0.47, 0.41), c(0.30, 0.34, 0.21), smooth(-1.0, -9.0, y) * 0.8 + mid * 0.3); }
        v = m(v, rock, w.rock.max(hard));
        if pr.reef > 0.02 {
            let mut a = if sea.dial.warm > 0.6 { living(x, y, z, s) } else { m(c(0.42, 0.33, 0.30), c(0.36, 0.40, 0.27), 0.5 + mid * 0.5) };
            // Its sides are broken rock, in beds, darker towards the foot.
            let face = smooth(0.93, 0.62, ny); if face > 0.0 { let bed = (y * 2.4 + mid * 2.0 + fine * 0.6).sin() * 0.5 + 0.5; a = m(a, m(c(0.50, 0.46, 0.37), c(0.27, 0.27, 0.22), bed), face * 0.75); }
            v = m(v, a, smooth(0.02, 0.3, pr.reef) * (0.86 + 0.14 * fine));
        }
    }
    // The tide's band on anything hard: green slime, a pale line of barnacles, wet below. The line is too thin for the mesh on a steep face.
    let hard = w.rock.max(if w.hard { 1.0 } else { 0.0 });
    if hard > 0.05 && y > -3.0 && y < 2.2 && !matches!(stuff, Stuff::Ice) {
        let t = y + mid * 0.25; v = m(v, c(0.70, 0.67, 0.58), smooth(0.35, 0.1, (t - 1.15).abs()) * smooth(0.72, 0.93, ny) * hard * 0.5); let wet = smooth(0.95, 0.5, t) * smooth(-3.0, -1.0, t) * hard;
        v = m(v, m(c(0.17, 0.175, 0.15), c(0.25, 0.33, 0.14), 0.4 + fine * 0.5), wet * 0.78); sheen = sheen.max(wet);
    }
    if !floats && pr.slab { v *= 0.9; }
    (linear(v), c01(sheen))
}
/// The side of a hole or a cave, `deep` metres under the ground's top (dig.ts layerTint, in beds).
pub fn inner(g: Ground, stuff_lime: bool, x: f32, y: f32, z: f32, deep: f32) -> (Vec3, f32) {
    let v = match g {
        Ground::Sand => c(0.80, 0.69, 0.47), Ground::Soil | Ground::Grass => c(0.42, 0.31, 0.21), Ground::Mud => c(0.38, 0.34, 0.26), Ground::Clay => c(0.64, 0.38, 0.25),
        Ground::Stone => if stuff_lime { c(0.62, 0.61, 0.55) } else { c(0.47, 0.46, 0.46) }, Ground::OreRock => c(0.50, 0.28, 0.20), Ground::Bedrock => c(0.14, 0.14, 0.17), Ground::Ice => c(0.42, 0.72, 0.86), Ground::Snow => c(0.90, 0.94, 0.98),
        Ground::Lava => c(0.20, 0.18, 0.18), Ground::Coral => c(0.72, 0.62, 0.47), Ground::Marble => c(0.78, 0.76, 0.70),
    };
    let big = vn3(x * 0.11, y * 0.11, z * 0.11, 311); let bed = (y * 2.3 + big * 3.0).sin(); let fine = vn3(x * 0.9, y * 1.1, z * 0.9, 312);
    let mut v = v * (1.0 + bed * 0.07 + big * 0.14 + fine * 0.08);
    // Blue and green points in the deep rock; wet and weedy where the sea gets in.
    if g == Ground::OreRock { v = m(v, c(0.30, 0.66, 0.66), smooth(0.62, 0.8, fine) * if deep > 15.0 { 0.8 } else { 0.35 }); }
    let wet = smooth(1.3, 0.3, y) * smooth(-2.5, -0.5, y); if !matches!(g, Ground::Ice | Ground::Sand) { v = m(v, c(0.20, 0.23, 0.15), wet * 0.6); }
    (linear(v), if g == Ground::Ice { 0.9 } else { wet * 0.8 })
}
/// The wall of a cave the world was made with: the rock it is in, worn and damp, with a little of the deep rock's red and green.
pub fn cave(sea: &Sea, stuff: Stuff, g: Ground, at: Vec3) -> (Vec3, f32) {
    let (x, z) = (at.x - sea.mid.x, at.z - sea.mid.y); let y = at.y; let p = pal(sea.id); let big = vn3(x * 0.13, y * 0.13, z * 0.13, sea.seed + 231);
    let mut v = stone(sea, p, stuff, x, y, z); if stuff != Stuff::Ice { v = v * 0.86 + c(0.05, 0.045, 0.035); } else { v = m(v, c(0.36, 0.70, 0.88), 0.45 + 0.35 * big); }
    if g == Ground::OreRock { v = m(v, c(0.50, 0.30, 0.22), smooth(0.1, 0.7, big) * 0.6); let k = vn3(x * 0.8, y * 0.8, z * 0.8, sea.seed + 232); v = m(v, c(0.28, 0.66, 0.64), smooth(0.62, 0.8, k) * 0.7); }
    // Sand on the floor of it is the mesh's business; here only the tide.
    let tide = smooth(1.5, 0.4, y + big * 0.4) * smooth(-4.0, -0.5, y); if stuff != Stuff::Ice { v = m(v, m(c(0.17, 0.18, 0.15), c(0.26, 0.32, 0.15), 0.5 + big * 0.5), tide * 0.7); if sea.dial.warm > 0.6 { v = m(v, living(x, y, z, sea.seed), smooth(-1.5, -4.0, y) * smooth(-30.0, -12.0, y) * 0.35); } }
    (linear(v), if stuff == Stuff::Ice { 0.85 } else { tide * 0.85 })
}
