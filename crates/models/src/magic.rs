//! (ENCHANT) The buried chest, its lid, the book in it, the ring of runes a spell is cast in, and the small signs that
//! say something lies under the ground. `Name::Magic(n)`, numbered as the constants here.
//!
//! The chest runs along x, its front to +z, its foot at y = 0 and its rim at `RIM`. The lid is its own piece, so that it
//! can come up: its hinge is the x axis through its origin, it reaches to +z, and it goes on the chest at `HINGE`.
//! The ring lies flat about the origin, one metre across the runes: scale it to what it goes round.
use crate::{Library, Name, kit::bits::*, shapes::Ink};
use glam::{Mat4, Vec2, Vec3, vec2, vec3};

pub const CHEST: u8 = 0;
pub const LID: u8 = 1;
pub const BOOK: u8 = 2;
pub const RING: u8 = 3;
/// A ring of stones on the ground over a chest; sand somebody turned over and trod flat again.
pub const STONES: u8 = 4;
pub const MOUND: u8 = 5;
/// What is in the chest, to be set at its foot: there while the lid comes up, gone when it has been emptied.
pub const HEAP: u8 = 6;
/// How high the chest's rim is, and where the lid's hinge goes on it.
pub const RIM: f32 = 0.34;
pub const HINGE: Vec3 = vec3(0.0, RIM, -0.24);
/// How far back the lid goes (radians about x, the other way).
pub const THROWN: f32 = 1.85;

const OAK: u32 = 0x6E4A2C;
const OAK_DK: u32 = 0x4B3220;
const IRON: u32 = 0x4A4F55;
const GOLD: u32 = 0xFFD070;
const LEATHER: u32 = 0x3D2F6B;
const RUNE: u32 = 0x8CCBFF;
const DAMP: u32 = 0xB8A374;

pub fn add(l: &mut Library) { make(l, jobs(), &[]); }
fn jobs() -> Vec<Job> {
    let job = |n: u8, far: [f32; 3], most: [usize; 3], unit: f32, ground: bool, draw: fn(&mut P)| Job { names: vec![Name::Magic(n)], far, most, unit, ground, draw: Box::new(draw) };
    vec![
        job(CHEST, [16.0, 60.0, 150.0], [1100, 320, 90], 0.8, true, chest),
        job(LID, [16.0, 60.0, 150.0], [700, 220, 60], 0.8, false, lid),
        job(BOOK, [12.0, 50.0, 50.0], [520, 120, 0], 0.35, false, book),
        job(RING, [30.0, 90.0, 90.0], [1500, 420, 0], 1.0, false, ring),
        job(STONES, [22.0, 70.0, 70.0], [700, 200, 0], 0.6, true, stones),
        job(MOUND, [22.0, 70.0, 70.0], [420, 120, 0], 0.6, true, mound),
        job(HEAP, [14.0, 40.0, 40.0], [520, 120, 0], 0.5, false, heap),
    ]
}

/// The iron of a chest: two bands round it at these places along its length.
const BANDS: [f32; 2] = [-0.26, 0.26];
const LONG: f32 = 0.8;
const DEEP: f32 = 0.48;

/// A box of oak boards, open at the top, banded with iron.
fn chest(p: &mut P) {
    let (w, d, t) = (LONG * 0.5, DEEP * 0.5, 0.035);
    // The floor and four walls, each of boards.
    p.keep(|p| p.block(vec3(0.0, 0.04, 0.0), vec3(LONG - 0.02, 0.04, DEEP - 0.02), 0.0, wood(OAK_DK)));
    for (n, y) in [0.115, 0.225].iter().enumerate() {
        let i = wood(OAK).tone(grain(n, 0.9, 1.08));
        p.both(|p, s| {
            p.keep(|p| p.block(vec3(0.0, *y, (d - t * 0.5) * s), vec3(LONG, 0.105, t), 0.006, i));
            p.keep(|p| p.block(vec3((w - t * 0.5) * s, *y, 0.0), vec3(t, 0.105, DEEP - t * 2.0), 0.006, i.tone(0.94)));
        });
    }
    // The rim, a little proud.
    p.both(|p, s| { p.keep(|p| p.block(vec3(0.0, RIM - 0.03, (d - t * 0.5) * s), vec3(LONG + 0.012, 0.06, t + 0.012), 0.008, wood(OAK_DK))); p.block(vec3((w - t * 0.5) * s, RIM - 0.03, 0.0), vec3(t + 0.012, 0.06, DEEP - t * 2.0), 0.008, wood(OAK_DK)); });
    // Iron: the bands, the corners, a ring at each end to carry it by.
    for x in BANDS { p.both(|p, s| p.block(vec3(x, RIM * 0.5 - 0.01, (d + 0.004) * s), vec3(0.06, RIM - 0.03, 0.012), 0.003, Ink::metal(IRON))); p.near(|p| p.both(|p, s| for y in [0.08, 0.26] { p.nail(vec3(x, y, (d + 0.011) * s), Vec3::Z * s, 0.012, Ink::metal(IRON).tone(1.5)); })); }
    p.four(w + 0.003, d + 0.003, |p, at| p.block(at + Vec3::Y * 0.06, vec3(0.05, 0.12, 0.05), 0.006, Ink::metal(IRON)));
    p.near(|p| p.both(|p, s| p.at(Mat4::from_translation(vec3((w + 0.02) * s, 0.2, 0.0)) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2), |p| p.hoop(Vec3::ZERO, 0.05, 0.009, 10, Ink::metal(IRON)))));
    // The hasp and its plate, on the front.
    p.block(vec3(0.0, RIM - 0.08, d + 0.012), vec3(0.09, 0.11, 0.016), 0.006, Ink::metal(c::BRASS));
    p.near(|p| p.block(vec3(0.0, RIM - 0.09, d + 0.022), vec3(0.02, 0.035, 0.008), 0.0, Ink::matte(c::DARK)));
}

/// Coin and pearl, heaped, and alight with it.
fn heap(p: &mut P) {
    let (w, d) = (LONG * 0.5, DEEP * 0.5);
    p.keep(|p| p.lump(vec3(0.0, 0.1, 0.0), vec3(w - 0.06, 0.12, d - 0.06), 5, 9, 0.07, 11, glow(GOLD)));
    p.near(|p| for n in 0..7 { let at = vec3((chance(n, 1) - 0.5) * (LONG - 0.22), 0.2 + chance(n, 2) * 0.03, (chance(n, 3) - 0.5) * (DEEP - 0.2)); p.ball(at, Vec3::splat(0.022 + chance(n, 4) * 0.012), 4, 6, Ink::sheen(if n % 3 == 0 { 0x8FE0D0 } else { 0xF2EEE4 })); });
}

/// The lid: a barrel of staves, its hinge the x axis.
fn lid(p: &mut P) {
    let w = LONG * 0.5 + 0.006; let d = DEEP;
    let arch: Vec<Vec2> = [(0.0, 0.0), (d, 0.0), (d - 0.025, 0.09), (d - 0.1, 0.16), (d * 0.5, 0.19), (0.1, 0.16), (0.025, 0.09)].iter().map(|q| vec2(q.0, q.1)).collect();
    p.keep(|p| p.prism_by(&arch, -w, w, |k| if k == 0 { wood(OAK_DK) } else { wood(OAK).tone(grain(k, 0.88, 1.1)) }, wood(OAK_DK)));
    // The bands go over it, and the hasp hangs down the front.
    let over: Vec<Vec2> = arch.iter().map(|q| vec2(d * 0.5 + (q.x - d * 0.5) * 1.03, q.y * 1.06 - 0.001)).collect();
    for x in BANDS { p.prism(&over, x - 0.03, x + 0.03, Ink::metal(IRON)); }
    p.block(vec3(0.0, -0.02, d + 0.014), vec3(0.05, 0.09, 0.012), 0.004, Ink::metal(c::BRASS));
    p.near(|p| for x in BANDS { p.rod(vec3(x - 0.05, 0.0, -0.004), vec3(x + 0.05, 0.0, -0.004), 0.012, 0.012, 6, Ink::metal(IRON)); });
}

/// A book lying shut: its spine to -x, a clasp, and a sign on its cover that glows.
fn book(p: &mut P) {
    let (w, h, d) = (0.2, 0.055, 0.27);
    p.keep(|p| p.block(vec3(0.004, 0.0, 0.0), vec3(w - 0.016, h - 0.014, d - 0.02), 0.0, wood(c::CREAM)));
    p.both(|p, s| p.keep(|p| p.block(vec3(0.0, (h * 0.5 - 0.004) * s, 0.0), vec3(w, 0.008, d), 0.003, wood(LEATHER))));
    p.keep(|p| p.block(vec3(-w * 0.5 + 0.004, 0.0, 0.0), vec3(0.012, h, d), 0.004, wood(LEATHER).tone(0.85)));
    // Brass at the corners and a clasp across the fore-edge.
    p.near(|p| { p.four(w * 0.5 - 0.015, d * 0.5 - 0.015, |p, at| p.block(at + Vec3::Y * (h * 0.5), vec3(0.03, 0.004, 0.03), 0.0, Ink::metal(c::BRASS))); p.block(vec3(w * 0.5 + 0.002, 0.0, 0.0), vec3(0.006, h + 0.004, 0.04), 0.002, Ink::metal(c::BRASS)); });
    // The sign: a ring and a stroke through it.
    p.keep(|p| { p.hoop_of(vec3(0.0, h * 0.5 + 0.002, 0.0), 0.05, 0.008, 0.003, 12, 4, glow(RUNE)); p.block(vec3(0.0, h * 0.5 + 0.003, 0.0), vec3(0.012, 0.004, 0.15), 0.0, glow(RUNE)); });
}

/// Two rings of light and the runes between them: strokes, each sign its own.
fn ring(p: &mut P) {
    let i = glow(RUNE);
    p.keep(|p| { p.hoop_of(Vec3::ZERO, 1.0, 0.022, 0.008, 40, 4, i); p.hoop_of(Vec3::ZERO, 0.74, 0.014, 0.008, 32, 4, i); });
    for n in 0..12usize {
        p.at(spin(n as f32 * 30.0) * put(vec3(0.87, 0.0, 0.0)), |p| {
            // Up to three strokes out of five places.
            let stroke = |p: &mut P, a: Vec3, b: Vec3| p.block((a + b) * 0.5, vec3((b.x - a.x).abs().max(0.018), 0.008, (b.z - a.z).abs().max(0.018)), 0.0, i);
            p.keep(|p| stroke(p, vec3(-0.07, 0.0, 0.0), vec3(0.07, 0.0, 0.0)));
            if chance(n, 5) > 0.35 { stroke(p, vec3(-0.07, 0.0, -0.05), vec3(-0.07, 0.0, 0.05)); }
            if chance(n, 6) > 0.45 { stroke(p, vec3(0.07, 0.0, -0.05), vec3(0.07, 0.0, 0.0)); }
            if chance(n, 7) > 0.5 { stroke(p, vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, 0.06)); }
        });
    }
    // Four marks at the quarters, on the inner ring.
    for n in 0..4 { p.at(spin(n as f32 * 90.0 + 45.0) * put(vec3(0.74, 0.0, 0.0)), |p| p.block(Vec3::ZERO, vec3(0.06, 0.008, 0.06), 0.0, i)); }
}

/// Seven stones somebody set in a ring, half sunk.
fn stones(p: &mut P) {
    for n in 0..7usize {
        let at = around(n, 7, 0.5 + grain(n, -0.05, 0.05)); let r = grain(n + 3, 0.07, 0.115);
        p.keep(|p| p.lump(at + Vec3::Y * r * 0.25, vec3(r, r * 0.7, r * grain(n + 5, 0.8, 1.15)), 4, 7, 0.22, 40 + n as u32, wood(c::STONE).tone(grain(n, 0.8, 1.05))));
    }
}

/// Sand that was turned over: a low heap, damper than what is round it, a few pebbles and a stick.
fn mound(p: &mut P) {
    p.keep(|p| p.lump(vec3(0.0, 0.0, 0.0), vec3(0.46, 0.075, 0.38), 4, 10, 0.2, 71, wood(DAMP)));
    p.lump(vec3(0.2, 0.02, -0.16), vec3(0.2, 0.05, 0.16), 3, 7, 0.25, 72, wood(DAMP).tone(0.94));
    p.near(|p| { for n in 0..4usize { let at = around(n, 4, 0.3) + vec3(0.05, 0.05, 0.02); p.lump(at, Vec3::splat(grain(n, 0.025, 0.04)), 3, 5, 0.2, 80 + n as u32, wood(c::STONE)); } p.rod(vec3(-0.22, 0.06, 0.1), vec3(0.02, 0.09, 0.2), 0.012, 0.008, 5, wood(c::DRIFT_DK)); });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::look;
    fn lib() -> Library { let mut l = Library::default(); add(&mut l); l }
    #[test]
    fn sound() {
        let l = lib(); let mut bad: Vec<String> = jobs().iter().flat_map(|j| j.faults(None)).collect();
        for j in jobs() { let m = &l.models[l.get(j.names[0]).0 as usize]; for (k, (d, _)) in m.lods.iter().enumerate() { if d.triangles() > j.most[k.min(2)] * 3 / 2 || d.is_empty() || d.verts.iter().any(|v| !Vec3::from(v.pos).is_finite()) { bad.push(format!("{:?} at {k}: {} triangles", j.names[0], d.triangles())); } } }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    #[test]
    fn all_there_and_the_right_size() {
        let l = lib();
        for n in [CHEST, LID, BOOK, RING, STONES, MOUND, HEAP] {
            assert!(l.has(Name::Magic(n)), "Magic({n}) is not made");
            let m = &l.models[l.get(Name::Magic(n)).0 as usize]; assert!(!m.lods.is_empty() && m.lods[0].0.triangles() > 20, "Magic({n}) is empty");
            assert!(m.lods.windows(2).all(|w| w[0].0.triangles() > w[1].0.triangles()), "Magic({n}) does not get lighter");
        }
        let size = |n: u8| { let (lo, hi) = l.models[l.get(Name::Magic(n)).0 as usize].lods[0].0.bounds(); (lo, hi) };
        let (lo, hi) = size(CHEST); assert!(lo.y > -0.01 && (hi.y - RIM).abs() < 0.03 && (hi.x - lo.x - LONG).abs() < 0.12, "{lo} {hi}");
        let (lo, hi) = size(LID); assert!(lo.z > -0.03 && hi.z < DEEP + 0.05 && hi.y > 0.15, "{lo} {hi}");
        let (lo, hi) = size(RING); assert!((hi.x - 1.022).abs() < 0.02 && (lo.x + 1.022).abs() < 0.02 && hi.y < 0.03, "{lo} {hi}");
    }
    /// `cargo test -p fas_models magic::tests::sheet -- --ignored`: the pieces side by side, to look at.
    #[test] #[ignore]
    fn sheet() {
        let l = lib(); let names: Vec<Name> = [CHEST, LID, BOOK, RING, STONES, MOUND, HEAP].iter().map(|n| Name::Magic(*n)).collect();
        let mut cells = look::row(&l, &names, 220, 35.0, 28.0, 0); cells.extend(look::row(&l, &names, 220, 150.0, 55.0, 0)); cells.extend(look::row(&l, &names, 220, 35.0, 28.0, 1));
        look::sheet("magic", &cells, 220, 7);
    }
}
