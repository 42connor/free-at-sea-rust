//! What grows and stands about the world: `Name::Scatter` for every kind, and the two things a player plants. Every model
//! carries its own colours (tint it gently round white), stands on y = 0 with a little of itself under the ground, and has
//! its coarser versions. Owner: FLORA-MODELS.
use crate::{Library, Name};
use fas_core::ids::Scatter;
use fas_draw::{MeshData, Model};
mod marks;
mod sea;
#[cfg(test)]
pub mod sheet;
mod small;
pub(crate) mod tools;
mod trees;
pub use sea::KELP_TALL;

/// How many different models a kind of scatter has: `Name::Scatter(kind, 0..variants(kind))`.
pub fn variants(s: Scatter) -> u8 {
    use Scatter::*;
    match s {
        // Where a turn, a size and a tint make enough of one, there is one; where the kinds differ, each is here.
        Grass | Broadleaf => 5,
        Fern | Shrub | Pine | FlowerPatch => 4,
        Mangrove | DeadTree | Bamboo | Driftwood | IceShard | IceBlock | Basalt | Mussels | Barnacles | Lighthouse | Camp | BrokenColumn | Statue | Temple | HulkMid | Barge => 2,
        Colossus | HulkBow | LinerBow | MastWreck | IceArch | IceSpire => 1,
        _ => 3,
    }
}
/// How a kind is made, and how far each of its coarsenesses is drawn (metres, at scale 1).
fn made(s: Scatter) -> (fn(u8, u8) -> MeshData, &'static [f32]) {
    use Scatter::*;
    match s {
        Grass => (small::grass, &[14.0, 36.0, 85.0]),
        Fern => (small::fern, &[18.0, 50.0, 130.0]),
        Pebbles => (small::pebbles, &[14.0, 45.0]),
        Shrub => (trees::shrub, &[24.0, 70.0, 260.0]),
        Boulder => (small::boulder, &[35.0, 120.0, 500.0]),
        Driftwood => (small::driftwood, &[30.0, 160.0]),
        PalmTree => (trees::palm, &[55.0, 170.0, 1100.0]),
        Broadleaf => (trees::broadleaf, &[50.0, 150.0, 1200.0]),
        Pine => (trees::pine, &[50.0, 150.0, 1200.0]),
        Mangrove => (trees::mangrove, &[40.0, 120.0, 1000.0]),
        DeadTree => (trees::dead, &[45.0, 150.0, 900.0]),
        Bamboo => (trees::bamboo, &[40.0, 120.0, 900.0]),
        Cactus => (trees::cactus, &[30.0, 100.0, 450.0]),
        FlowerPatch => (small::flowers, &[14.0, 38.0, 110.0]),
        IceShard => (small::shard, &[40.0, 130.0, 500.0]),
        IceBlock => (small::ice_block, &[35.0, 120.0, 500.0]),
        Basalt => (small::basalt, &[45.0, 140.0, 700.0]),
        Vent => (small::vent, &[35.0, 100.0, 300.0]),
        StandingStone => (small::standing, &[50.0, 160.0, 1000.0]),
        KelpPlant => (sea::kelp, &[22.0, 55.0, 200.0]),
        Seagrass => (sea::seagrass, &[12.0, 30.0, 75.0]),
        Staghorn => (sea::staghorn, &[16.0, 45.0, 140.0]),
        BrainCoral => (sea::brain, &[14.0, 45.0, 140.0]),
        TableCoral => (sea::table, &[18.0, 50.0, 160.0]),
        FanCoral => (sea::fan, &[16.0, 45.0, 130.0]),
        TubeSponge => (sea::sponge, &[16.0, 45.0, 130.0]),
        Anemone => (sea::anemone, &[12.0, 35.0, 100.0]),
        SeaRock => (small::sea_rock, &[60.0, 200.0, 1200.0]),
        Mussels => (small::mussels, &[10.0, 28.0, 80.0]),
        Barnacles => (small::barnacles, &[10.0, 28.0, 80.0]),
        Lighthouse => (marks::lighthouse, &[120.0, 420.0, 4000.0]),
        Camp => (marks::camp, &[45.0, 140.0, 700.0]),
        Column => (marks::column, &[60.0, 200.0, 1000.0]),
        BrokenColumn => (marks::broken, &[60.0, 200.0, 900.0]),
        Statue => (marks::statue, &[60.0, 200.0, 1000.0]),
        Colossus => (marks::colossus, &[220.0, 700.0, 4000.0]),
        Temple => (marks::temple, &[130.0, 420.0, 2500.0]),
        HulkBow => (marks::hulk_bow, &[110.0, 350.0, 2000.0]),
        HulkMid => (marks::hulk_mid, &[110.0, 350.0, 2000.0]),
        LinerBow => (marks::liner_bow, &[240.0, 750.0, 4000.0]),
        MastWreck => (marks::mast_wreck, &[120.0, 380.0, 2500.0]),
        Barge => (marks::barge, &[100.0, 320.0, 1500.0]),
        IceSpire => (marks::ice_spire, &[180.0, 600.0, 4000.0]),
        IceArch => (marks::ice_arch, &[180.0, 600.0, 4000.0]),
    }
}
fn model(s: Scatter, v: u8) -> Model { let (f, at) = made(s); Model { lods: at.iter().enumerate().map(|(k, far)| (tools::weld(f(v, k as u8)), *far)).collect() } }
pub fn add(l: &mut Library) {
    // On a few threads: there are over a hundred of them and a player is waiting. Put in by number, so the library is the same every time.
    let want: Vec<(Scatter, u8)> = Scatter::ALL.iter().flat_map(|&s| (0..variants(s)).map(move |v| (s, v))).collect();
    #[cfg(target_arch = "wasm32")] // no threads there
    let made: Vec<(usize, Model)> = want.iter().enumerate().map(|(k, &(s, v))| (k, model(s, v))).collect();
    #[cfg(not(target_arch = "wasm32"))]
    let made = {
    let next = std::sync::atomic::AtomicUsize::new(0); let crew = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 8);
    let mut made: Vec<(usize, Model)> = std::thread::scope(|t| { let hands: Vec<_> = (0..crew).map(|_| t.spawn(|| { let mut done = vec![]; while let Some((k, (s, v))) = { let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); want.get(k).map(|w| (k, *w)) } { done.push((k, model(s, v))); } done })).collect(); hands.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect() });
    made.sort_by_key(|m| m.0); made };
    for (k, m) in made { l.add(Name::Scatter(want[k].0, want[k].1), m); }
    l.add(Name::Sapling, Model::single(tools::weld(trees::sapling()), 90.0));
    l.add(Name::CoralFrag, Model::single(tools::weld(sea::frag()), 40.0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use fas_draw::Mat;
    use glam::{Mat4, Quat, Vec3, vec3};
    use sheet::{Shot, paint};

    fn all() -> Library { let mut l = Library::default(); add(&mut l); l }
    fn corner(m: &MeshData, k: u32) -> Vec3 { Vec3::from(m.verts[k as usize].pos) }
    #[test]
    fn whole_and_within_budget() {
        let l = all();
        for &s in Scatter::ALL { for v in 0..variants(s) {
            assert!(l.has(Name::Scatter(s, v)), "{s:?} {v}");
            let m = &l.models[l.get(Name::Scatter(s, v)).0 as usize];
            let n: Vec<usize> = m.lods.iter().map(|x| x.0.triangles()).collect();
            println!("{s:?} {v} {n:?} {:?}", m.lods[0].0.bounds());
            for (a, b) in m.lods.windows(2).map(|w| (&w[0], &w[1])) { assert!(a.1 < b.1 && a.0.triangles() > b.0.triangles(), "{s:?} {v} {n:?}"); }
            for (x, _) in &m.lods {
                assert!(!x.is_empty() && x.indices.iter().all(|k| (*k as usize) < x.verts.len()), "{s:?} {v}");
                for c in &x.verts { assert!(c.pos.iter().all(|p| p.is_finite()), "{s:?} {v}"); assert!(c.normal[..3].iter().any(|n| *n != 0), "{s:?} {v} has a corner with no normal"); }
            }
            use Scatter::*;
            match s {
                Grass | Seagrass => assert!(n[0] < 30 && n[2] <= 5, "{s:?} {n:?}"),
                PalmTree | Broadleaf | Pine | Mangrove => { assert!((600..=900).contains(&n[0]) && n[1] <= 250 && n[2] <= 60 && n.len() == 3, "{s:?} {v} {n:?}"); assert!(m.lods[2].1 >= 900.0); }
                Fern | Shrub | KelpPlant | Staghorn | BrainCoral | TableCoral | FanCoral | TubeSponge | Anemone => assert!(n[0] <= 400 && n[1] <= 120 && n[2] <= 30, "{s:?} {v} {n:?}"),
                _ => {}
            }
            let (lo, hi) = m.lods[0].0.bounds(); assert!(lo.y < 0.3 && hi.y > 0.05, "{s:?} {v} does not stand on the ground");
        } }
    }
    /// The whole lot is sent to a browser's worker and back and laid in the card's memory: it stays small.
    #[test]
    fn light_to_carry() {
        let l = all(); let b: usize = l.models.iter().flat_map(|m| &m.lods).map(|(d, _)| d.verts.len() * 24 + d.indices.len() * 4).sum(); println!("flora weighs {} kB", b / 1000); assert!(b <= 4_500_000, "{b}");
    }
    /// Stones are closed all round: the space inside them, by their faces, is more than nothing, and no edge is left open.
    #[test]
    fn stones_face_out() {
        for (g, (f, n)) in [(small::boulder as fn(u8, u8) -> MeshData, 5), (small::ice_block, 3), (small::pebbles, 3), (small::sea_rock, 4), (small::mussels, 3), (marks::ice_arch, 2), (trees::dead, 3), (sea::staghorn, 4), (small::driftwood, 3)].into_iter().enumerate() { for v in 0..n { let m = f(v, 0);
            let inside: f32 = m.indices.chunks_exact(3).map(|t| corner(&m, t[0]).dot(corner(&m, t[1]).cross(corner(&m, t[2]))) / 6.0).sum(); assert!(inside > 0.0, "{v} {inside}");
            let mut against = 0; for t in m.indices.chunks_exact(3) { let n = (corner(&m, t[1]) - corner(&m, t[0])).cross(corner(&m, t[2]) - corner(&m, t[0])); for k in t { let q = m.verts[*k as usize].normal; if n.dot(vec3(q[0] as f32, q[1] as f32, q[2] as f32)) < -1e-7 { against += 1; } } }
            assert!(against * 50 < m.indices.len(), "no. {g}, {v}: {against} of {} corners lit from behind", m.indices.len());
        } }
    }
    /// What sways is fast at its root and free at its tip, and only leaf and weed sway.
    #[test]
    fn sways_from_the_root() {
        let l = all();
        for s in [Scatter::PalmTree, Scatter::Grass, Scatter::KelpPlant, Scatter::Seagrass, Scatter::Fern] { for (m, _) in &l.models[l.get(Name::Scatter(s, 0)).0 as usize].lods {
            let top = m.verts.iter().map(|v| v.kind[1]).max().unwrap(); assert!(top > 120, "{s:?} {top}");
            for v in &m.verts { if v.kind[1] > 0 { assert!([Mat::Leaf as u8, Mat::Weed as u8, Mat::Cloth as u8].contains(&v.kind[0])); } if s != Scatter::PalmTree && v.pos[1] < 0.02 { assert!(v.kind[1] < 45, "{s:?}"); } }
        } }
    }
    #[test]
    fn quick_to_make() {
        // The best of several goes at each kind, so that a busy machine does not count against it: printed, not judged.
        let best = |s: Scatter| (0..8).map(|_| { let t = std::time::Instant::now(); for v in 0..variants(s) { std::hint::black_box(model(s, v)); } t.elapsed() }).min().unwrap();
        let all_of: std::time::Duration = Scatter::ALL.iter().map(|s| { let d = best(*s); if d.as_micros() > 2500 { println!("  {s:?} {d:?}"); } d }).sum();
        let t = std::time::Instant::now(); let l = all();
        println!("flora: {} models, {all_of:?} on one thread, {:?} as built", l.models.len(), t.elapsed());
    }

    fn row(l: &Library, kinds: &[(Scatter, f32)], lod: usize) -> Vec<Shot> {
        kinds.iter().flat_map(|&(s, gap)| (0..variants(s)).map(move |v| (s, v, gap))).map(|(s, v, _)| { let m = &l.models[l.get(Name::Scatter(s, v)).0 as usize]; Shot::new(vec![(m.lods[lod.min(m.lods.len() - 1)].0.clone(), Mat4::IDENTITY, Vec3::ONE)]) }).collect()
    }
    /// Paints contact sheets into shots/floramodels: `cargo test -p fas_models flora::tests::sheets -- --ignored`. SHEET names one.
    #[test]
    #[ignore]
    fn sheets() {
        use Scatter::*;
        let l = all(); let only = std::env::var("SHEET").unwrap_or_default(); let want = |n: &str| only.is_empty() || only.split(',').any(|o| o == n);
        for (name, kinds, across) in [
            ("palms", &[PalmTree][..], 3), ("broad", &[Broadleaf], 3), ("pines", &[Pine, DeadTree], 4), ("mangrove", &[Mangrove, Bamboo, Cactus], 4), ("low", &[Grass, Fern, Shrub, FlowerPatch], 5),
            ("stones", &[Boulder, Pebbles, Driftwood, SeaRock, Basalt, StandingStone], 5), ("ice", &[IceShard, IceBlock, IceSpire, IceArch], 4), ("weed", &[KelpPlant, Seagrass, Vent], 4), ("reef", &[Staghorn, BrainCoral, TableCoral, FanCoral, TubeSponge, Anemone, Mussels, Barnacles], 5),
            ("light", &[Lighthouse, Camp], 2), ("city", &[Column, BrokenColumn, Statue], 4), ("giants", &[Colossus, Temple], 2), ("wrecks", &[HulkBow, HulkMid, LinerBow], 2), ("ships", &[MastWreck, Barge], 2),
        ] { if want(name) { let k: Vec<_> = kinds.iter().map(|k| (*k, 1.0)).collect(); paint(name, &row(&l, &k, 0), across, if across > 3 { 380 } else { 560 }); } }
        if want("lods") { let shots: Vec<Shot> = [PalmTree, Broadleaf, Pine, Mangrove, Shrub, KelpPlant, TableCoral, Boulder, Lighthouse, Temple, LinerBow, Statue].iter().flat_map(|s| { let m = &l.models[l.get(Name::Scatter(*s, 0)).0 as usize]; (0..4).map(move |k| Shot::new(vec![(m.lods[k.min(m.lods.len() - 1)].0.clone(), Mat4::IDENTITY, Vec3::ONE)])) }).collect(); paint("lods", &shots, 8, 230); }
        if want("planted") { paint("planted", &[Shot::new(vec![(l.mesh(l.get(Name::Sapling)).unwrap().clone(), Mat4::IDENTITY, Vec3::ONE)]), Shot::new(vec![(l.mesh(l.get(Name::CoralFrag)).unwrap().clone(), Mat4::IDENTITY, Vec3::ONE)])], 2, 400); }
        if want("grove") {
            // A shore as it might be laid: to judge them together.
            let mut k = tools::Luck::new(3); let mut v = vec![]; let mut lay = |s: Scatter, n: u32, x: (f32, f32), z: (f32, f32), size: (f32, f32)| for _ in 0..n { let i = (k.f() * variants(s) as f32) as u8; let q = k.r(size.0, size.1); v.push((l.mesh(l.get(Name::Scatter(s, i))).unwrap().clone(), Mat4::from_scale_rotation_translation(Vec3::splat(q), Quat::from_rotation_y(k.r(0.0, 6.28)), vec3(k.r(x.0, x.1), 0.0, k.r(z.0, z.1))), Vec3::ONE)); };
            lay(Broadleaf, 9, (-18.0, 2.0), (-24.0, 24.0), (0.8, 1.15)); lay(PalmTree, 9, (-2.0, 11.0), (-22.0, 22.0), (0.8, 1.1)); lay(Shrub, 16, (-6.0, 10.0), (-20.0, 20.0), (0.9, 1.6)); lay(Fern, 26, (-4.0, 12.0), (-18.0, 18.0), (0.8, 1.3)); lay(Boulder, 7, (4.0, 16.0), (-16.0, 16.0), (0.5, 1.4)); lay(FlowerPatch, 14, (4.0, 16.0), (-14.0, 14.0), (0.8, 1.2)); lay(Grass, 1100, (-2.0, 19.0), (-17.0, 17.0), (0.8, 1.4)); lay(Driftwood, 3, (15.0, 19.0), (-9.0, 9.0), (0.9, 1.1));
            paint("grove", &[Shot { size: Some((vec3(5.0, 2.6, 0.0), 17.0)), yaw: 0.25, pitch: 0.16, ..Shot::new(v) }], 1, 1100);
        }
    }
    /// What each kind weighs and takes to make: for looking at, not judged.
    #[test]
    #[ignore]
    fn ledger() {
        let (mut mb, mut ms) = (0.0, 0.0);
        for &s in Scatter::ALL {
            let mut row = vec![]; let (mut b, mut t) = (0, 0.0);
            for v in 0..variants(s) {
                let (mut best, mut m) = (f32::MAX, None);
                for _ in 0..5 { let c = std::time::Instant::now(); m = Some(model(s, v)); best = best.min(c.elapsed().as_secs_f32() * 1e3); }
                let m = m.unwrap(); t += best; b += m.lods.iter().map(|l| l.0.verts.len() * 24 + l.0.indices.len() * 4).sum::<usize>();
                row.push(m.lods.iter().map(|l| format!("{}/{}", l.0.triangles(), l.0.verts.len())).collect::<Vec<_>>().join(" "));
            }
            println!("{:14} {:5} KB {t:6.2} ms  {}", format!("{s:?}"), b / 1000, row.join(" | ")); mb += b as f32 / 1e6; ms += t;
        }
        println!("whole {mb:.2} MB {ms:.1} ms");
    }
}
