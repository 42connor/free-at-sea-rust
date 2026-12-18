//! The eight that can be fought, in the pieces `fas_core::boss::pose` lays out (its head says where each piece's origin is),
//! with the rings that show where a blow will fall, the signs of their lairs, and the trophies they leave.
//! Eyes, weak points and wounds are `Mat::Glow`, so they read in the dark and the bloom takes them up.
use crate::{Library, Name, life::clay::{mix, noise, sm}, shapes::{Build, Ink}};
use fas_core::{boss::{BossId, PIECES, rig}, ids::Relic};
use fas_draw::{Mat, MeshData, Model, hex};
use glam::{Mat4, Quat, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};
mod beasts;
mod small;
mod stand;

pub fn add(l: &mut Library) {
    for (id, n) in PIECES { l.add(Name::Boss(id, n), Model::single(piece(id, n), 1500.0)); }
    for n in 0..2 { l.add(Name::BossMark(n), Model::single(small::mark(n), 400.0)); }
    for id in BossId::ALL { if let Some(m) = small::sign(*id) { l.add(Name::BossSign(*id), Model::single(m, 600.0)); } }
    for r in TROPHIES { l.add(Name::Relic(r), Model::single(small::trophy(r), 60.0)); }
}
pub const TROPHIES: [Relic; 8] = [Relic::KrakenBeak, Relic::ScarJaw, Relic::CaptainSabre, Relic::ColossusEye, Relic::MotherClaw, Relic::RocFeather, Relic::WyrmFang, Relic::SpawnLure];
/// One piece. A number that is not a piece gives a small stone, never nothing.
pub fn piece(id: BossId, n: u8) -> MeshData {
    let m = match id {
        BossId::Kraken => beasts::kraken(n), BossId::OldScar => beasts::scar(n), BossId::Roc => beasts::roc(n), BossId::Wyrm => beasts::wyrm(n),
        BossId::Captain | BossId::Colossus | BossId::Mother => rig(id).map(|r| stand::piece(id, n, r)).unwrap_or_default(),
        BossId::Spawn => MeshData::default(),
    };
    if m.is_empty() { Build::new().cube(Vec3::ZERO, Vec3::splat(0.3), 0.05, Ink::matte(0x6a6a6a)).mesh() } else { m }
}

// ── What they are all made with ──
pub(super) fn glow(h: u32) -> Ink { Ink::new(h, Mat::Glow) }
pub(super) fn at(p: Vec3) -> Mat4 { Mat4::from_translation(p) }
pub(super) fn turned(p: Vec3, q: Quat) -> Mat4 { Mat4::from_rotation_translation(q, p) }
/// A skin along x through stations of [x, half height, half width, middle y], round in section.
pub(super) fn hull(st: &[[f32; 4]], rings: usize, sides: u32, ink: Ink) -> MeshData {
    let (Some(a), Some(b)) = (st.first(), st.last()) else { return MeshData::default() };
    let get = |x: f32| -> [f32; 3] {
        let k = st.windows(2).find(|w| (x - w[0][0]) * (x - w[1][0]) <= 0.0).unwrap_or(&st[..2.min(st.len())]);
        if k.len() < 2 { return [a[1], a[2], a[3]]; }
        let t = ((x - k[0][0]) / (k[1][0] - k[0][0])).clamp(0.0, 1.0); let t = t * t * (3.0 - 2.0 * t) * 0.5 + t * 0.5;
        [1, 2, 3].map(|j| k[0][j] + (k[1][j] - k[0][j]) * t)
    };
    let path: Vec<Vec3> = (0..=rings).map(|k| vec3(a[0] + (b[0] - a[0]) * k as f32 / rings as f32, 0.0, 0.0)).collect();
    Build::new().tube(&path, sides, |_| 1.0, ink).bend(|p| { let [h, w, y] = get(p.x); vec3(p.x, y + p.y * h, p.z * w) }).mesh()
}
/// A point on such a skin: `a` round from the side (+z) up over the back.
pub(super) fn on(st: &[[f32; 4]], x: f32, a: f32, out: f32) -> Vec3 {
    let k = st.windows(2).find(|w| (x - w[0][0]) * (x - w[1][0]) <= 0.0); let Some(k) = k else { return vec3(x, 0.0, 0.0) };
    let t = ((x - k[0][0]) / (k[1][0] - k[0][0])).clamp(0.0, 1.0); let t = t * t * (3.0 - 2.0 * t) * 0.5 + t * 0.5; let g = |j: usize| k[0][j] + (k[1][j] - k[0][j]) * t;
    vec3(x, g(3) + a.sin() * g(1) * out, a.cos() * g(2) * out)
}
/// A thin flat blade through these corners (in order round it), seen from both sides.
pub(super) fn blade(mut b: Build, p: &[Vec3], thick: f32, ink: Ink) -> Build {
    if p.len() < 3 { return b; }
    let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y) * (thick * 0.5); let mid = p.iter().copied().sum::<Vec3>() / p.len() as f32;
    for k in 0..p.len() { let (a, c) = (p[k], p[(k + 1) % p.len()]); b.put_tri(mid + n * 1.6, a + n * 0.2, c + n * 0.2, ink); b.put_tri(mid - n * 1.6, c - n * 0.2, a - n * 0.2, ink); b.put_quad(a - n * 0.2, c - n * 0.2, c + n * 0.2, a + n * 0.2, ink); }
    b
}
/// A feather or a fin from root to tip, lying in the plane whose normal is `n`.
pub(super) fn feather(b: Build, root: Vec3, tip: Vec3, wide: f32, n: Vec3, ink: Ink) -> Build {
    let d = tip - root; let s = d.cross(n).normalize_or(Vec3::Z) * (wide * 0.5);
    blade(b, &[root - s * 0.5, root + d * 0.35 - s, root + d * 0.8 - s * 0.8, tip, root + d * 0.8 + s * 0.8, root + d * 0.35 + s, root + s * 0.5], 0.06, ink)
}
/// A spike from a to b.
pub(super) fn spike(b: Build, a: Vec3, to: Vec3, r: f32, ink: Ink) -> Build { b.bar(a, to, r, r * 0.04, 6, ink) }
/// Weathered stone: mottled, darker in the hollows, moss where it faces the sky.
pub(super) fn stone(b: Build, moss: f32) -> Build {
    b.paint(move |p, n, c| { let k = 0.72 + 0.5 * noise(p * 0.9) * noise(p * 2.7 + 5.0) + 0.25 * noise(p * 0.3); let green = sm(0.45, 0.85, n.y) * sm(0.35, 0.6, noise(p * 0.55 + 9.0)) * moss; mix(c * k, hex(0x3f5a2c) * (0.7 + 0.5 * noise(p * 3.0)), green) })
}
/// A live skin: mottled, and paler underneath.
pub(super) fn skin(b: Build, belly: u32, spots: f32) -> Build {
    let under = hex(belly);
    b.paint(move |p, n, c| { let k = 1.0 - spots + 2.0 * spots * noise(p * 1.7) * (0.6 + 0.8 * noise(p * 5.0)); mix(c * k, under, sm(-0.15, -0.6, n.y)) })
}
pub(super) fn ring_of(n: usize, r: f32) -> impl Iterator<Item = (f32, Vec3)> { (0..n).map(move |k| { let a = k as f32 / n as f32 * TAU; (a, vec3(a.cos() * r, 0.0, a.sin() * r)) }) }
#[allow(unused)]
pub(super) fn v2(x: f32, y: f32) -> glam::Vec2 { vec2(x, y) }
pub(super) const HALF: f32 = PI / 2.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::sheet;
    use fas_draw::Anim;
    fn every() -> Vec<(String, Model)> {
        let mut all: Vec<(String, Model)> = PIECES.iter().map(|(id, n)| (format!("{} {n}", id.id()), Model::single(piece(*id, *n), 1500.0))).collect();
        all.extend((0..2).map(|n| (format!("mark {n}"), Model::single(small::mark(n), 400.0))));
        all.extend(BossId::ALL.iter().filter_map(|id| Some((format!("sign {}", id.id()), Model::single(small::sign(*id)?, 600.0)))));
        all.extend(TROPHIES.iter().map(|r| (format!("trophy {}", r.id()), Model::single(small::trophy(*r), 60.0))));
        all
    }
    #[test]
    fn every_piece_is_made_and_sound() {
        let mut bad = Vec::new(); let mut total = std::collections::HashMap::new();
        for (name, m) in every() {
            bad.extend(sheet::sound(&name, &m)); let (lo, hi) = m.lods[0].0.bounds(); let t = m.lods[0].0.triangles();
            println!("{name}: {t} tris, size {:.2} from {lo:.2}", hi - lo); assert!(t > 0 && t < 25_000, "{name}: {t}");
            *total.entry(name.split(' ').next().unwrap().to_string()).or_insert(0) += t;
        }
        println!("{total:?}"); assert!(total.values().all(|t| *t < 25_000), "{total:?}");
        assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test]
    fn the_library_has_them() {
        let mut l = Library::default(); add(&mut l);
        for (id, n) in PIECES { assert!(l.has(Name::Boss(id, n))); } for r in TROPHIES { assert!(l.has(Name::Relic(r))); }
        assert!(l.has(Name::BossMark(0)) && l.has(Name::BossMark(1)));
        // Nothing asked for is the pink marker, and no number panics.
        for id in BossId::ALL { for n in [0u8, 9, 255] { assert!(!piece(*id, n).is_empty()); } }
        // In the whole library the trophies are these, not the stands the kit makes for a relic it does not know.
        let whole = Library::build(); for r in TROPHIES { let m = whole.mesh(whole.get(Name::Relic(r))).unwrap(); let (lo, hi) = m.bounds(); assert!(hi.y - lo.y > 0.2 && lo.y > -0.01, "{r:?}"); }
    }
    #[test]
    fn the_standing_ones_fit_their_rigs() {
        for id in [BossId::Captain, BossId::Colossus, BossId::Mother] {
            let r = rig(id).unwrap(); let span = |n: u8| piece(id, n).bounds();
            let (lo, hi) = span(0); assert!(hi.y > r.torso * 0.9 && hi.y < r.torso + r.neck + r.head && lo.y < 0.0, "{id:?} trunk {lo} {hi}");
            for (n, len) in [(2u8, r.upper), (3, r.fore), (4, r.thigh), (5, r.shin)] { let (lo, hi) = span(n); assert!(lo.y < -len * 0.85 && lo.y > -len * 1.6 && hi.y < len * 0.5, "{id:?} {n}: {lo} {hi} for {len}"); }
            // The feet come down to where the pose stands them.
            let (lo, _) = span(5); assert!((lo.y + r.shin).abs() < r.shin * 0.12, "{id:?} foot {lo}");
        }
    }
    #[test]
    #[ignore = "paints pictures"]
    fn paint() {
        let all: Vec<(String, Model, (Anim, f32))> = every().into_iter().map(|(n, m)| (n, m, (Anim::None, 0.0))).collect();
        for (i, page) in all.chunks(6).enumerate() { sheet::page(&format!("boss{i}"), page); }
    }
}
