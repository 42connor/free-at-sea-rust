//! What the villages out on the water are made of. Each fills the box `fas_core::village::footprint` gives it, stands on
//! y = 0 about its middle, and faces +x (a hut's door, a board's written side, a crane's jib, a slip's foot in the sea).
//! Drawn here facing +z and turned at the end, as the kit is. What looks the same in every style is one model.
use crate::{Library, Name, kit::{bits::*, tuft}, shapes::Ink};
use fas_core::{ids::*, village::footprint};
use glam::{Mat4, Vec2, Vec3, vec2, vec3};
mod huts;
mod yard;
/// The woods, walls and cloths of one style.
struct Look { deck: u32, rim: u32, post: u32, wall: u32, trim: u32, roof: u32, door: u32, cloth: [u32; 2], snow: bool }
fn look(s: VillageStyle) -> Look {
    match s {
        VillageStyle::Stilt => Look { deck: 0xCFA670, rim: 0x8A6440, post: 0x9A7650, wall: 0xD9BC8C, trim: 0xB98A55, roof: 0xC49B54, door: 0x3F8C8C, cloth: [0xE8703F, 0xF6E9CC], snow: false },
        VillageStyle::Boardwalk => Look { deck: 0xD9BC92, rim: 0x96714A, post: 0xA98A66, wall: 0xEFE6D0, trim: 0xFAF6EA, roof: 0xC26A48, door: 0x4E8FB0, cloth: [0x3F9FA6, 0xF6EFDC], snow: false },
        VillageStyle::Harbour => Look { deck: 0xB7AE9E, rim: 0x6E6A64, post: 0x7C776F, wall: 0xEDE7DA, trim: 0xF6F3EA, roof: 0x66737F, door: 0xA63F33, cloth: [0x34568A, 0xF4F0E4], snow: false },
        VillageStyle::Ice => Look { deck: 0xA98F74, rim: 0x5E4A3C, post: 0x6B584A, wall: 0xB9825C, trim: 0xF2EDE0, roof: 0x5A6670, door: 0xE0A832, cloth: [0xD9532F, 0xF4F0E4], snow: true },
    }
}
/// Which styles a thing is drawn anew for; the others share the one before them.
fn own(p: VillageProp) -> [bool; 4] {
    use VillageProp::*;
    match p {
        Platform | Walk | Jetty | Pile | HutGable | Flag => [true; 4],
        Lamp => [true, false, true, true],
        HutShed | Board | Bench => [true, false, false, true],
        _ => [true, false, false, false],
    }
}
fn far(p: VillageProp) -> [f32; 3] {
    use VillageProp::*;
    match p {
        Platform | Walk | Jetty | Pile => [16.0, 70.0, 3000.0],
        HutThatch | HutRound | HutGable | HutShed | HutCabin | HutTent => [20.0, 75.0, 3000.0],
        Tower | Mast => [35.0, 130.0, 4000.0],
        Flag | Crane | Windpump | Slip | BoatFrame | Washing | Nets | Rack => [16.0, 55.0, 700.0],
        _ => [12.0, 40.0, 320.0],
    }
}
fn draw(p: &mut P, s: VillageStyle, what: VillageProp) {
    use VillageProp::*;
    let k = look(s);
    match what {
        Platform => platform(p, &k, s), Walk => walk(p, &k), Jetty => jetty(p, &k), Pile => pile(p, &k),
        HutThatch => huts::thatch(p, &k), HutRound => huts::round(p, &k), HutGable => huts::gable(p, &k, s), HutShed => huts::shed(p, &k, s), HutCabin => huts::cabin(p), HutTent => huts::tent(p),
        _ => yard::draw(p, &k, s, what),
    }
}
pub fn add(l: &mut Library) { make(l, jobs(), crate::kit::steps::PROPS); }
fn jobs() -> Vec<Job> {
    use VillageProp::*;
    let mut jobs: Vec<Job> = vec![];
    for &what in VillageProp::ALL {
        for (k, &s) in VillageStyle::ALL.iter().enumerate() {
            let hut = matches!(what, HutThatch | HutRound | HutGable | HutShed | HutCabin | HutTent | Tower);
            let most = match what { HutGable => [1350, 340, 150], _ if hut => [1500, 400, 150], Platform => [450, 135, 60], Jetty => [460, 138, 60], Flag => [160, 70, 40], _ => [600, 180, 60] };
            if own(what)[k] { jobs.push(Job { names: vec![Name::Prop(s, what)], far: far(what), most, unit: if hut { 1.5 } else { 1.0 }, ground: !matches!(what, Canoe | Buoy | Pile | Platform | Walk | Jetty | Slip), draw: Box::new(move |p| p.at(spin(90.0), |p| draw(p, s, what))) }); }
            else if let Some(j) = jobs.last_mut() { j.names.push(Name::Prop(s, what)); }
        }
    }
    jobs
}
/// A drift of snow lying on something.
fn snow(p: &mut P, at: Vec3, r: Vec3, salt: u32) { p.lump(at, r, 4, 9, 0.16, salt, wood(0xF7FAFC)); }
/// Boards laid across (along x) from `z0` to `z1`, as faces on one dark slab whose top is a finger under `y`.
fn boards(p: &mut P, wide: f32, z0: f32, z1: f32, y: f32, n: usize, cuts: usize, i: Ink) {
    let w = (z1 - z0) / n as f32;
    p.keep(|p| { p.span(vec3(-wide * 0.5, y - 0.075, z0), vec3(wide * 0.5, y - 0.012, z1), 0.0, i.tone(0.5)); p.veneer(|p| for k in 0..n {
        let z = z0 + w * k as f32;
        let mut x = -wide * 0.5;
        for c in 0..cuts {
            let next = if c + 1 == cuts { wide * 0.5 } else { -wide * 0.5 + wide * ((c + 1) as f32 / cuts as f32 + [0.11, -0.07, 0.02, -0.14, 0.07][(k * 2 + c) % 5]) };
            let t = chance(k * 5 + c, 17);
            let i = if t > 0.93 { i.tone(1.2) } else if t < 0.06 { i.tone(0.7) } else { i.tone(0.84 + 0.2 * t) };
            p.flat((x, next - if c + 1 < cuts { 0.012 } else { 0.0 }), (z + 0.009, z + w - 0.009), y, i);
            x = next;
        }
    }); });
}
fn platform(p: &mut P, k: &Look, s: VillageStyle) {
    let b = footprint(VillageProp::Platform);
    let (w, h, d) = (b.z, b.y, b.x);
    if p.lod > 1 { return p.span(vec3(-w * 0.5, 0.0, -d * 0.5), vec3(w * 0.5, h, d * 0.5), 0.0, wood(k.deck).tone(0.9)); }
    boards(p, w, -d * 0.5, d * 0.5, h, if p.lod == 0 { 28 } else { 19 }, if p.lod == 0 { 3 } else { 2 }, wood(k.deck));
    if p.lod > 0 { return p.span(vec3(-w * 0.5, 0.02, -d * 0.5), vec3(w * 0.5, h - 0.06, d * 0.5), 0.0, wood(k.rim)); }
    p.both(|p, s| p.span(vec3(s * (w * 0.5 - 0.08), 0.02, -d * 0.5), vec3(s * w * 0.5, h - 0.065, d * 0.5), 0.0, wood(k.rim)));
    for s in [-1.0, 1.0] { p.span(vec3(-w * 0.5 + 0.08, 0.02, s * (d * 0.5 - 0.08)), vec3(w * 0.5 - 0.08, h - 0.065, s * d * 0.5), 0.0, wood(k.rim).tone(0.94)); }
    for q in [-0.3, 0.0, 0.3] { p.span(vec3(w * q - 0.09, 0.0, -d * 0.5 + 0.1), vec3(w * q + 0.09, h - 0.1, d * 0.5 - 0.1), 0.0, wood(k.rim).tone(0.8)); }
    // Bolts along the rim, where the bearers come through.
    p.near(|p| for a in 0..2 { p.at(spin(a as f32 * 180.0), |p| for q in [-0.3, 0.0, 0.3] { p.nail(vec3(w * q, 0.13, d * 0.5), Vec3::Z, 0.035, Ink::metal(c::GALV_DK)); }); });
    if s == VillageStyle::Ice { for (x, z, r) in [(-3.3, 3.2, 0.7), (3.35, -2.9, 0.62), (3.2, 3.4, 0.5)] { snow(p, vec3(x, h, z), vec3(r, 0.07, r * 0.75), 3); } }
}
fn walk(p: &mut P, k: &Look) {
    let b = footprint(VillageProp::Walk);
    let (w, h, d) = (b.z, b.y, b.x);
    if p.lod > 1 { return p.span(vec3(-w * 0.5, 0.0, -d * 0.5), vec3(w * 0.5, h, d * 0.5), 0.0, wood(k.deck).tone(0.9)); }
    boards(p, w, -d * 0.5, d * 0.5, h, 18, 1, wood(k.deck));
    p.both(|p, s| p.span(vec3(s * (w * 0.5 - 0.2), 0.0, -d * 0.5), vec3(s * (w * 0.5 - 0.1), h - 0.06, d * 0.5), 0.0, wood(k.rim)));
    p.near(|p| for j in 0..18 { p.both(|p, s| p.nail(vec3(s * (w * 0.5 - 0.15), h, -d * 0.5 + d * (j as f32 + 0.5) / 18.0), Vec3::Y, 0.014, Ink::metal(c::GALV_DK))); });
}
fn jetty(p: &mut P, k: &Look) {
    let b = footprint(VillageProp::Jetty);
    let (w, h, d) = (b.z, b.y, b.x);
    if p.lod > 1 { return p.span(vec3(-w * 0.5, 0.0, -d * 0.5), vec3(w * 0.5, h, d * 0.5), 0.0, wood(k.deck).tone(0.9)); }
    boards(p, w, -d * 0.5, d * 0.5, h, 32, 1, wood(k.deck).tone(0.95));
    p.both(|p, s| {
        p.span(vec3(s * (w * 0.5 - 0.1), 0.0, -d * 0.5), vec3(s * w * 0.5, h - 0.065, d * 0.5), 0.0, wood(k.rim));
        // A toe rail on blocks, bollards, and tyres for a boat to lie against.
        for q in [-0.42, -0.14, 0.14, 0.42] { p.block(vec3(s * (w * 0.5 - 0.07), h + 0.03, d * q), vec3(0.1, 0.06, 0.2), 0.0, wood(k.rim)); }
        p.span(vec3(s * (w * 0.5 - 0.12), h + 0.06, -d * 0.5), vec3(s * (w * 0.5 - 0.02), h + 0.13, d * 0.5), 0.016, wood(k.post).tone(1.1));
        for q in [-0.28, 0.28] {
            p.at(put(vec3(s * (w * 0.5 - 0.16), h, d * q)), |p| { p.lathe(&[(0.085, 0.0), (0.08, 0.26), (0.115, 0.32), (0.07, 0.4)], 7, wood(k.post)); p.near(|p| for j in 0..3 { p.hoop(vec3(0.0, 0.09 + j as f32 * 0.036, 0.0), 0.1, 0.018, 10, wood(c::ROPE).tone(grain(j, 0.9, 1.05))); }); });
            p.at(put(vec3(s * (w * 0.5 + 0.06), 0.0, d * q * 0.5)) * Mat4::from_rotation_z(PI / 2.0), |p| if p.lod == 0 { p.hoop_of(Vec3::ZERO, 0.2, 0.075, 0.08, 8, 4, wood(0x3A3C40)) });
        }
    });
}
fn pile(p: &mut P, k: &Look) {
    let b = footprint(VillageProp::Pile);
    let (r, h) = (b.x * 0.5, b.y);
    let i = wood(k.post);
    p.keep(|p| p.lathe_by(&[vec2(0.0, 0.0), vec2(r, 0.0), vec2(r * 0.94, h * 0.5), vec2(r * 0.9, h), vec2(0.0, h)], 9, |j| match j { 1 => i.tone(0.66), 2 => i, _ => i.tone(0.8) }));
}

/// Budgets, boxes, and the sheets to look at.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::look;
    fn lib() -> Library { let mut l = Library::default(); add(&mut l); l }
    #[test]
    fn sound() { let l = lib(); look::sound(&jobs(), crate::kit::steps::PROPS, &l, |_| false); }
    #[test] #[ignore]
    fn clock() { look::clock("props", &jobs(), crate::kit::steps::PROPS); }
    #[test] #[ignore]
    fn steps() { look::steps("PROPS", &jobs()); }
    #[test]
    fn all_there_and_in_their_boxes() {
        let l = lib();
        let mut bad = vec![];
        for &p in VillageProp::ALL { for &s in VillageStyle::ALL {
            assert!(l.has(Name::Prop(s, p)), "{s:?} {p:?}");
            let f = footprint(p);
            let (lo, hi) = l.mesh(l.get(Name::Prop(s, p))).unwrap().bounds();
            let under = matches!(p, VillageProp::Canoe | VillageProp::Buoy | VillageProp::Slip | VillageProp::Jetty);
            let over = if matches!(p, VillageProp::Platform | VillageProp::Walk | VillageProp::Jetty | VillageProp::Pile) { 0.16 } else if p == VillageProp::Flag { 1.0 } else { 0.5 };
            let tall = if matches!(p, VillageProp::Jetty) { 0.45 } else if matches!(p, VillageProp::Platform) { 0.1 } else { 0.35 + f.y * 0.08 };
            if hi.x > f.x * 0.5 + over || lo.x < -f.x * 0.5 - over || hi.z > f.z * 0.5 + over || lo.z < -f.z * 0.5 - over || hi.y > f.y + tall || hi.y < f.y * 0.82 || (!under && lo.y < -0.14) || hi.x - lo.x < f.x * 0.6 || (hi.z - lo.z < f.z * 0.6 && p != VillageProp::Mast) { bad.push(format!("{s:?} {p:?}: {lo} {hi} in {f}")); }
        } }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    #[test]
    fn painted() {
        let l = lib();
        let mut all = vec![];
        for &p in VillageProp::ALL { for (k, &s) in VillageStyle::ALL.iter().enumerate() { if own(p)[k] { all.push(Name::Prop(s, p)); } } }
        for (n, c) in all.chunks(24).enumerate() {
            println!("props{n}: {c:?}");
            look::sheet(&format!("props{n}.png"), &look::row(&l, c, 330, 32.0, 20.0, 0), 330, 6);
            look::sheet(&format!("props{n}-lod1.png"), &look::row(&l, c, 160, 32.0, 20.0, 1), 160, 6);
            look::sheet(&format!("props{n}-lod2.png"), &look::row(&l, c, 160, 32.0, 20.0, 2), 160, 6);
        }
    }
    /// A corner of a village in each style.
    #[test]
    fn villages() {
        let l = lib();
        use VillageProp::*;
        for &s in VillageStyle::ALL {
            let mut list = vec![];
            let mut put = |p: VillageProp, x: f32, y: f32, z: f32, yaw: f32| list.push((l.mesh(l.get(Name::Prop(s, p))).unwrap(), Mat4::from_rotation_translation(fas_draw::turn(yaw.to_radians()), vec3(x, y, z)), Vec3::ONE));
            let t = 1.8;
            for (x, z) in [(0.0, 0.0), (12.0, 0.0)] { put(Platform, x, t - 0.3, z, 0.0); for a in [-3.6, 0.0, 3.6] { for b in [-3.6, 0.0, 3.6] { put(Pile, x + a, t - 6.3, z + b, 0.0); } } }
            put(Walk, 6.0, t - 0.2, 0.0, 0.0); put(Jetty, 0.0, 0.8, 8.0, 90.0);
            let (a, b) = match s { VillageStyle::Stilt => (HutThatch, HutRound), VillageStyle::Boardwalk => (HutGable, HutShed), VillageStyle::Harbour => (HutGable, HutShed), _ => (HutCabin, HutTent) };
            put(a, -1.5, t, -1.4, 70.0); put(b, 12.5, t, -1.2, 90.0);
            for (p, x, z, y) in [(Lamp, 3.4, 3.4, 60.0), (Barrel, 2.9, -3.0, 0.0), (Crates, 2.9, -1.5, 20.0), (Bench, -2.8, 2.6, 80.0), (Flag, -3.5, 3.5, 40.0), (Washing, 10.2, 3.0, 90.0), (Board, 14.5, 3.0, 70.0), (Rack, 1.0, 2.8, 90.0)] { put(p, x, t, z, y); }
            put(Canoe, 5.5, 0.3, 5.5, 20.0);
            look::sheet(&format!("village-{}.png", s.id()), &[look::picture(&list, 1300, 62.0, 20.0, Some(0.0))], 1300, 1);
        }
    }
    #[test]
    fn quick() { look::table(&lib()); for _ in 0..3 { let t = std::time::Instant::now(); let l = lib(); let a = t.elapsed(); let v: usize = l.models.iter().flat_map(|m| &m.lods).map(|m| m.0.verts.len()).sum(); println!("props: {} models, {v} corners, {a:?}", l.models.len()); } }
}
