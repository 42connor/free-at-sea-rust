//! The seven legends, in the pieces `fas_core::myth::Limb` numbers and at the sizes `LIMB_SIZES` gives: links and coils that
//! run into one another end to end, the island's back exactly where `isle_back` puts feet. The Dutchman is best drawn as a ghost.
use crate::{Library, Name, life::clay::*};
use fas_core::ids::MythId;
use fas_draw::Model;
mod deep;
mod isle;
mod selkie;
mod ship;

/// Every piece there is.
const PARTS: [(MythId, u8); 16] = [(MythId::Kraken, 0), (MythId::Kraken, 1), (MythId::Kraken, 2), (MythId::Serpent, 0), (MythId::Serpent, 1), (MythId::Serpent, 2), (MythId::IslandFish, 0), (MythId::Selkie, 0), (MythId::Selkie, 1), (MythId::Dutchman, 0), (MythId::Dutchman, 1), (MythId::Dutchman, 2), (MythId::StElmo, 0), (MythId::Leviathan, 0), (MythId::Leviathan, 1), (MythId::Leviathan, 2)];
pub fn add(l: &mut Library) { for (id, part) in PARTS { if let Some(m) = make(id, part) { l.add(Name::Limb(id, part), m); } } }
fn make(id: MythId, part: u8) -> Option<Model> {
    Some(match (id, part) {
        (MythId::Kraken, 0) => deep::kraken(), (MythId::Kraken, 1) => deep::arm(), (MythId::Kraken, 2) => deep::tip(),
        (MythId::Serpent, 0) => deep::serpent_head(), (MythId::Serpent, 1) => deep::coil(), (MythId::Serpent, 2) => deep::serpent_tail(),
        (MythId::Leviathan, 0) => deep::leviathan_head(), (MythId::Leviathan, 1) => deep::vertebra(), (MythId::Leviathan, 2) => deep::fluke(),
        (MythId::IslandFish, 0) => isle::isle(), (MythId::Selkie, 0) => selkie::seal(), (MythId::Selkie, 1) => selkie::woman(), (MythId::StElmo, 0) => selkie::flame(),
        (MythId::Dutchman, 0) => ship::hull(), (MythId::Dutchman, 1) => ship::sails(), (MythId::Dutchman, 2) => ship::lantern(), _ => return None,
    })
}
/// Three levels drawn in metres, each good to its distance.
fn metres(far: [f32; 3], f: impl Fn(&mut Clay)) -> Model { let mut m = levels(1.0, f); for (l, d) in m.lods.iter_mut().zip(far) { l.1 = d; } m }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::sheet;
    use fas_draw::{Anim, MeshData};
    use glam::{Quat, Vec3, vec3};
    #[test]
    fn every_piece_is_made_and_sound() {
        let mut bad = Vec::new(); for (id, part) in PARTS { let m = make(id, part).unwrap(); bad.extend(sheet::sound(&format!("{id:?} {part}"), &m)); let (lo, hi) = m.lods[0].0.bounds(); let size = hi - lo;
            println!("{id:?} {part}: tris {:?} size {size:.2} from {lo:.2}", m.lods.iter().map(|l| l.0.triangles()).collect::<Vec<_>>()); }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test]
    fn every_limb_the_core_gives_has_its_piece() { for (id, part, size) in fas_core::myth::LIMB_SIZES { let (lo, hi) = make(id, part).unwrap_or_else(|| panic!("no piece {id:?} {part}")).lods[0].0.bounds(); let k = (hi.x - lo.x).min(hi.y - lo.y) / size.x.min(size.y); assert!((0.45..2.6).contains(&k), "{id:?} {part}: {k}"); } assert_eq!(PARTS.len(), fas_core::myth::LIMB_SIZES.len()); }
    #[test]
    fn links_meet() {
        // The next link's skin begins where this one's ends, at the size the next is drawn.
        for (id, half, ratio) in [(MythId::Kraken, 1.45f32, 0.94f32), (MythId::Serpent, 1.3, 1.0), (MythId::Leviathan, 3.5, 1.0)] { let m = make(id, 1).unwrap(); let (lo, hi) = m.lods[0].0.bounds(); assert!(hi.x > half * 1.05 && lo.x < -half * 1.05 && hi.x < half * 1.3, "{id:?}");
            let wide = |x: f32| m.lods[0].0.verts.iter().filter(|v| (v.pos[0] - x).abs() < half * 0.25).map(|v| v.pos[2]).fold(0.0, f32::max); assert!((wide(half) - wide(-half) * ratio).abs() < 0.15 * wide(half), "{id:?} {} {}", wide(half), wide(-half)); }
    }
    #[test]
    fn feet_stand_on_the_back() {
        let m = make(MythId::IslandFish, 0).unwrap(); let v: Vec<Vec3> = m.lods[0].0.verts.iter().map(|v| v.pos.into()).collect();
        for (x, z) in [(0.0f32, 0.0f32), (20.0, 5.0), (-30.0, -8.0), (5.0, 15.0)] { let h = fas_core::myth::isle_back(x, z).unwrap(); let n = v.iter().filter(|p| (p.x - x).abs() < 5.0 && (p.z - z).abs() < 4.0 && fas_core::myth::isle_back(p.x, p.z).is_some_and(|y| (y - p.y).abs() < 0.02)).count(); assert!(n > 0, "nothing at {x} {z} {h}"); }
    }
    fn put(out: &mut MeshData, m: &MeshData, pos: Vec3, rot: Quat, s: f32) { let b = out.verts.len() as u32; out.verts.extend(m.verts.iter().map(|v| { let mut v = *v; v.pos = (pos + rot * (Vec3::from(v.pos) * s)).to_array(); let n = rot * vec3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32); v.normal = [n.x as i8, n.y as i8, n.z as i8, 0]; v })); out.indices.extend(m.indices.iter().map(|i| i + b)); }
    fn aim(d: Vec3, up: Vec3) -> Quat { let x = d.normalize(); let z = x.cross(up).normalize(); Quat::from_mat3(&glam::Mat3::from_cols(x, z.cross(x), z)) }
    #[test]
    #[ignore = "paints pictures"]
    fn paint() {
        let all: Vec<(String, Model, (Anim, f32))> = PARTS.iter().map(|(id, p)| (format!("{id:?} {p}"), make(*id, *p).unwrap(), (Anim::None, 0.0))).collect();
        for (i, page) in all.chunks(5).enumerate() { sheet::page(&format!("myth{i}"), page); }
        sheet::lods("mythlods", &all);
        // Put together as the meeting lays them.
        let part = |id, p, q: usize| make(id, p).unwrap().lods[q].0.clone(); let mut whole = Vec::new();
        for q in 0..2 { let (mut k, link, tip) = (MeshData::default(), part(MythId::Kraken, 1, q), part(MythId::Kraken, 2, q)); put(&mut k, &part(MythId::Kraken, 0, q), vec3(0.0, -10.5, 0.0), aim(Vec3::Y, Vec3::X), 1.0);
            for a in 0..8 { let o = vec3((a as f32 * 0.785).cos(), 0.0, (a as f32 * 0.785).sin()); let side = o.cross(Vec3::Y); let mut p = o * 1.6; let mut d = (Vec3::Y + o * 0.5).normalize(); for j in 0..11 { let s = 1.0 - 0.58 * j as f32 / 11.0; let e = p + d * 2.9 * s; put(&mut k, &link, (p + e) * 0.5, aim(d, o), s); p = e; d = Quat::from_axis_angle(side, if j < 6 { -0.16 } else { 0.5 }) * d; } put(&mut k, &tip, p, aim(d, o), 0.42); }
            whole.push((format!("kraken {q}"), Model::single(k, 1.0), (Anim::None, 0.0)));
            let (mut s, coil) = (MeshData::default(), part(MythId::Serpent, 1, q)); let y = |b: f32| if b < 8.0 { 3.0 } else { 3.2 * ((b - 8.0) / 2.77).cos() - 0.2 }; put(&mut s, &part(MythId::Serpent, 0, q), vec3(0.0, y(0.0), 0.0), Quat::IDENTITY, 1.0); let mut f = vec3(0.0, y(0.0), 0.0); let mut b = 0.0f32;
            for j in 0..24 { let g = if j < 13 { 1.0 } else { 1.0 - 0.45 * (j - 12) as f32 / 11.0 }; let mut go = 2.6 * g; for _ in 0..3 { go = (go * 2.6 * g / (vec3(-b - go, y(b + go), 0.0) - f).length()).clamp(0.5, 2.6 * g); } b += go; let t = f + (vec3(-b, y(b), 0.0) - f).normalize() * 2.6 * g; put(&mut s, &coil, (f + t) * 0.5, aim(f - t, Vec3::Y), g); f = t; } put(&mut s, &part(MythId::Serpent, 2, q), f, Quat::IDENTITY, 0.55); whole.push((format!("serpent {q}"), Model::single(s, 1.0), (Anim::None, 0.0)));
            let (mut s, coil) = (MeshData::default(), part(MythId::Leviathan, 1, q)); put(&mut s, &part(MythId::Leviathan, 0, q), Vec3::ZERO, Quat::IDENTITY, 1.0); let mut x = 0.0; for j in 0..26 { let g = 1.0 - 0.72 * (j as f32 / 26.0).powf(1.5); put(&mut s, &coil, vec3(x - 3.5 * g, 0.0, 0.0), Quat::IDENTITY, g); x -= 7.0 * g; } put(&mut s, &part(MythId::Leviathan, 2, q), vec3(x, 0.0, 0.0), Quat::IDENTITY, 1.0); whole.push((format!("leviathan {q}"), Model::single(s, 1.0), (Anim::None, 0.0)));
            let mut s = part(MythId::Dutchman, 0, q); put(&mut s, &part(MythId::Dutchman, 1, q), Vec3::ZERO, Quat::IDENTITY, 1.0); for p in [vec3(-19.4, 9.4, 0.0), vec3(-0.6, 19.4, 0.0), vec3(9.8, 16.6, 0.0)] { put(&mut s, &part(MythId::Dutchman, 2, q), p, Quat::IDENTITY, 1.0); } whole.push((format!("dutchman {q}"), Model::single(s, 1.0), (Anim::None, 0.0))); }
        sheet::page("whole0", &whole[..4]); sheet::page("whole1", &whole[4..]);
    }
}
