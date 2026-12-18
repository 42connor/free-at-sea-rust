//! The bow, the crossbow, and what they shoot. Held: the grip at the origin, pointing along +x, up +y (as every tool).
//! A shot lies along +x about its middle, head to +x, as it flies and as it sticks.
use crate::{Library, Name, kit::bits::*, shapes::Ink};
use fas_core::ids::Tool;
use glam::{Mat4, Vec3, vec3};

const STEEL: u32 = 0xCBD4D8;
const YEW: u32 = 0xB98445;
const FLETCH: u32 = 0xE9E2D0;

pub fn add(l: &mut Library) { make(l, jobs(), &[]); }
fn jobs() -> Vec<Job> {
    let shot = |n: u8, draw: fn(&mut P)| Job { names: vec![Name::Shot(n)], far: [14.0, 110.0, 110.0], most: [260, 60, 0], unit: 0.2, ground: false, draw: Box::new(draw) };
    vec![shot(0, arrow), shot(1, bolt)]
}
/// The two that are held (the rest are in finds/tools.rs, which asks here for these).
pub fn held(p: &mut P, t: Tool) {
    match t { Tool::Bow => bow(p), Tool::Crossbow => crossbow(p), _ => {} }
}
/// A shaft along x from `a` to `b`, a head, and vanes at the tail.
fn shaft(p: &mut P, a: f32, b: f32, r: f32, vanes: u32, head: Ink, band: u32) {
    p.keep(|p| p.rod(vec3(a, 0.0, 0.0), vec3(b - 0.07, 0.0, 0.0), r, r, 6, wood(0xD8B987)));
    // The head: a leaf of stone or iron, broad then to a point.
    p.keep(|p| { p.rod(vec3(b - 0.085, 0.0, 0.0), vec3(b - 0.05, 0.0, 0.0), r * 1.2, r * 2.6, 6, head.tone(0.8)); p.rod(vec3(b - 0.05, 0.0, 0.0), vec3(b, 0.0, 0.0), r * 2.6, 0.001, 6, head); });
    p.near(|p| p.rod(vec3(b - 0.12, 0.0, 0.0), vec3(b - 0.085, 0.0, 0.0), r * 1.35, r * 1.35, 6, wood(c::ROPE)));
    let long = (b - a) * 0.2;
    for k in 0..vanes {
        p.at(Mat4::from_rotation_x(k as f32 * TAU / vanes as f32), |p| p.block(vec3(a + long * 0.5 + 0.02, r + 0.017, 0.0), vec3(long, 0.034, 0.004), 0.0, wood(if k == 0 { band } else { FLETCH })));
    }
    p.near(|p| p.rod(vec3(a, 0.0, 0.0), vec3(a + 0.015, 0.0, 0.0), r * 1.3, r * 1.3, 6, wood(band)));
}
fn arrow(p: &mut P) { shaft(p, -0.4, 0.4, 0.008, 3, wood(0x8E8C86), 0xC24435); }
fn bolt(p: &mut P) { shaft(p, -0.21, 0.21, 0.011, 2, Ink::metal(STEEL), 0x2F7C82); }

/// A stave of yew, bound at the grip, strung, an arrow on the string.
fn bow(p: &mut P) {
    let i = wood(YEW);
    let s = if p.lod == 0 { 8 } else { 5 };
    let tip = vec3(-0.15, 0.66, 0.0);
    let limb = |q: f32| [vec3(0.05, 0.0, 0.0), vec3(0.065, 0.2 * q, 0.0), vec3(0.03, 0.44 * q, 0.0), vec3(-0.07, 0.6 * q, 0.0), vec3(tip.x, tip.y * q, 0.0)];
    p.both(|p, q| p.keep(|p| p.tube(&limb(q), s, |t| 0.019 - 0.011 * t, i.tone(if q > 0.0 { 1.0 } else { 0.94 }))));
    p.rod(vec3(0.05, -0.075, 0.0), vec3(0.05, 0.075, 0.0), 0.023, 0.023, 8, wood(0x3F5B66));
    p.near(|p| p.both(|p, q| { p.rod(vec3(0.05, 0.075 * q, 0.0), vec3(0.05, 0.09 * q, 0.0), 0.025, 0.021, 8, wood(c::ROPE)); p.ball(vec3(tip.x, tip.y * q, 0.0), Vec3::splat(0.012), 4, 6, wood(c::ROPE)); }));
    // The string, and an arrow laid across the hand.
    p.keep(|p| p.rod(vec3(tip.x, -tip.y, 0.0), vec3(tip.x, tip.y, 0.0), 0.0035, 0.0035, 4, wood(0xEFE7D2)));
    p.at(Mat4::from_translation(vec3(0.24, 0.03, 0.022)), arrow);
}
/// A stock, a short steel prod across it, a stirrup for the foot, a bolt in the groove.
fn crossbow(p: &mut P) {
    let i = wood(0x8A5A34);
    p.keep(|p| p.block(vec3(0.05, 0.0, 0.0), vec3(0.74, 0.052, 0.046), 0.008, i));
    // The butt drops and widens.
    p.keep(|p| p.block(vec3(-0.34, -0.035, 0.0), vec3(0.16, 0.11, 0.05), 0.012, i.tone(0.92)));
    p.block(vec3(0.1, 0.03, 0.0), vec3(0.5, 0.012, 0.02), 0.0, i.tone(1.2));
    let s = if p.lod == 0 { 7 } else { 5 };
    let end = vec3(0.27, 0.012, 0.37);
    let prod = |q: f32| [vec3(0.39, 0.012, 0.0), vec3(0.385, 0.012, 0.14 * q), vec3(0.35, 0.012, 0.28 * q), vec3(end.x, end.y, end.z * q)];
    p.both(|p, q| p.keep(|p| p.tube(&prod(q), s, |t| 0.015 - 0.007 * t, Ink::metal(STEEL).tone(if q > 0.0 { 1.0 } else { 0.9 }))));
    p.block(vec3(0.39, 0.012, 0.0), vec3(0.05, 0.05, 0.07), 0.006, Ink::metal(c::GALV_DK));
    // Drawn back to the nut.
    p.both(|p, q| p.keep(|p| p.rod(vec3(end.x, 0.04, end.z * q), vec3(-0.02, 0.04, 0.0), 0.0035, 0.0035, 4, wood(0xEFE7D2))));
    p.block(vec3(-0.03, 0.035, 0.0), vec3(0.03, 0.03, 0.03), 0.004, Ink::metal(c::BRASS));
    p.near(|p| {
        p.hoop(vec3(0.46, 0.0, 0.0), 0.05, 0.007, 10, Ink::metal(c::GALV));
        p.tube(&[vec3(-0.06, -0.026, 0.0), vec3(-0.07, -0.07, 0.0), vec3(-0.12, -0.085, 0.0)], 5, |_| 0.006, Ink::metal(c::GALV_DK));
        for x in [-0.2, 0.2] { p.nail(vec3(x, 0.0, 0.024), Vec3::Z, 0.006, Ink::metal(c::BRASS)); }
    });
    p.at(Mat4::from_translation(vec3(0.19, 0.048, 0.0)), bolt);
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The two shots are whole and within what they may cost, and the two held things are there to be drawn.
    #[test]
    fn whole() {
        let mut l = Library::default(); add(&mut l); crate::finds::add(&mut l);
        for (n, most) in [(Name::Shot(0), 260), (Name::Shot(1), 260), (Name::Tool(Tool::Bow), 2000), (Name::Tool(Tool::Crossbow), 2000)] {
            let m = &l.models[l.get(n).0 as usize].lods[0].0;
            assert!(m.triangles() > 8 && m.triangles() <= most, "{n:?}: {} triangles", m.triangles());
            assert!(m.verts.iter().all(|v| Vec3::from(v.pos).is_finite()));
            let (lo, hi) = m.bounds(); let size = hi - lo;
            assert!(size.max_element() > 0.3 && size.max_element() < 1.6, "{n:?} is {size}");
        }
    }
}
