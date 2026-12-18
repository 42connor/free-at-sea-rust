use super::{*, plan::{Carve, Sea}};
use crate::{math::Rng, seas};
use std::collections::HashMap;

fn land(seed: u64, home: SeaId) -> Land { Land::new(Arc::new(Atlas::new(seed, home)), vec![]) }
fn home(l: &Land) -> &Sea { l.world.sea(l.atlas.seas.iter().position(|s| s.0 == l.atlas.home).unwrap()) }
/// Any one sea, as home (mythical ones too: the atlas takes what it is given).
fn chunk_of(v: f32) -> i32 { (v / CHUNK).floor() as i32 }
fn points(l: &Land, n: usize, seed: u64) -> Vec<Vec3> {
    let mut r = Rng::new(seed); let s = home(l); let m = s.mid;
    (0..n).map(|_| { let (x, z) = if s.isles.is_empty() || r.chance(0.3) { (r.range(-1000.0, 1000.0), r.range(-1000.0, 1000.0)) } else { let i = r.below(s.isles.len()); let p = s.isles[i].shore(r.f(), r.range(-60.0, 60.0)); (p.x, p.y) }; let (x, z) = (x + m.x, z + m.y); vec3(x, l.height(x, z), z) }).collect()
}

#[test]
fn the_same_every_time() {
    let (a, b) = (land(5, SeaId::Karst), land(5, SeaId::Karst));
    for p in points(&a, 400, 1).iter().rev() { assert_eq!(a.height(p.x, p.z), b.height(p.x, p.z)); }
    for p in points(&a, 12, 2) {
        let (x, z) = (chunk_of(p.x), chunk_of(p.z)); let (m, n) = (a.mesh(0, x, z), b.mesh(0, x, z));
        assert_eq!(m.indices, n.indices); assert!(m.verts.iter().zip(&n.verts).all(|(a, b)| a.pos == b.pos && a.color == b.color && a.normal == b.normal && a.ao == b.ao));
        let (s, t) = (a.scatter(x, z), b.scatter(x, z)); assert_eq!(s.len(), t.len()); assert!(s.iter().zip(&t).all(|(a, b)| a.pos == b.pos && a.kind == b.kind && a.scale == b.scale));
        let (s, t) = (a.finds(x, z), b.finds(x, z)); assert!(s.iter().zip(&t).all(|(a, b)| a.id == b.id && a.pos == b.pos)); let mut ids: Vec<u64> = s.iter().map(|f| f.id).collect(); let n = ids.len(); ids.sort(); ids.dedup(); assert_eq!(ids.len(), n);
    }
}
#[test]
fn nothing_panics_or_is_not_a_number() {
    let mut l = land(3, SeaId::Isles); let bad = [f32::NAN, f32::INFINITY, -f32::INFINITY, 1e30, -1e9, 399_000.0, 0.0];
    for a in bad { for b in bad { for c in bad {
        let p = vec3(a, b, c); assert!(l.height(a, c).is_finite()); assert!(l.normal(a, c).is_finite()); l.solid(p); l.floor_under(p, b); l.roof_over(p, b); assert!(l.push(p, 0.4).is_finite()); assert!(l.push(p, a).is_finite()); l.raycast(p, vec3(b, c, a), c); l.raycast(Vec3::Y * 30.0, p, b); l.ground_at(p); assert!(l.depth_in(p).is_finite()); l.in_cave(p); l.posts(p, b.min(50.0)); let _ = l.dig(p, b, 1, &mut Rng::new(1));
    } } }
    for (x, z) in [(i32::MAX, 0), (i32::MIN, i32::MIN), (7000, 0), (5000, -5000)] { for lod in [0, 5, 200] { l.mesh(lod, x, z); } l.scatter(x, z); l.finds(x, z); }
}
/// The ground asked of as height, floor, ray, push and solid is one ground, and the near mesh lies on it.
#[test]
fn one_ground() {
    for (k, id) in SeaId::ALL.iter().enumerate() {
        let l = land(20 + k as u64, *id);
        for p in points(&l, 160, 3) {
            assert!(l.floor_under(p + Vec3::Y * 1.0, 50.0).is_some_and(|f| (f - p.y).abs() < 0.02 || f > p.y), "{id:?} {p}");
            assert!(!l.solid(p + Vec3::Y * 0.03), "{id:?} {p}"); assert!(l.solid(p - Vec3::Y * 0.03), "{id:?} {p} {:?}", l.world.column(p.x, p.z));
            let hit = l.raycast(p + Vec3::Y * 40.0, Vec3::NEG_Y, 90.0); assert!(hit.is_some_and(|h| (h.0 - 40.0).abs() < 0.03), "{id:?} {p} {hit:?}");
        }
        let mut r = Rng::new(9); let mut hits = 0;
        for p in points(&l, 60, 4) { let d = vec3(r.range(-1.0, 1.0), r.range(-0.6, 0.3), r.range(-1.0, 1.0)).normalize(); let from = p + Vec3::Y * 12.0; if l.solid(from) { continue; } if let Some((t, n)) = l.raycast(from, d, 300.0) { hits += 1; let at = from + d * t; assert!(!l.solid(at - d * 0.05) && l.solid(at + d * 0.08 - n * 0.02), "{id:?} from {from} along {d}: {at} {n}"); assert!(n.dot(d) < 0.05, "{id:?} {n} {d}"); } }
        assert!(hits > 10, "{id:?} {hits}");
        // A body pushed out is out.
        for p in points(&l, 80, 5) { for up in [0.1f32, 0.35, -0.3] { let q = p + Vec3::Y * up; let m = l.push(q, 0.4); assert!(m.is_finite() && m.length() < 8.0, "{id:?} {q} {m}"); assert!(!l.solid(q + m), "{id:?} {q} + {m}"); } }
    }
}
fn tris(m: &GroundMesh) -> impl Iterator<Item = [GroundVertex; 3]> + '_ { m.indices.chunks_exact(3).map(|t| [m.verts[t[0] as usize], m.verts[t[1] as usize], m.verts[t[2] as usize]]) }
/// Where a ray meets a mesh: how far, and whether from outside.
fn strike(m: &GroundMesh, from: Vec3, dir: Vec3) -> Vec<(f32, bool)> {
    let o = from - m.origin; let mut out = vec![];
    for [a, b, c] in tris(m) { let (a, b, c) = (a.pos, b.pos, c.pos); let (e, f) = (b - a, c - a); let n = e.cross(f); let d = n.dot(dir); if d.abs() < 1e-9 || n.length() < 1e-4 { continue; } let t = (a - o).dot(n) / d; if t < 0.0 { continue; } let p = o + dir * t - a; let (ee, ef, ff, pe, pf) = (e.dot(e), e.dot(f), f.dot(f), p.dot(e), p.dot(f)); let k = ee * ff - ef * ef; if k.abs() < 1e-12 { continue; } let (u, v) = ((ff * pe - ef * pf) / k, (ee * pf - ef * pe) / k); if u >= -1e-4 && v >= -1e-4 && u + v <= 1.0002 { out.push((t, d < 0.0)); } }
    out.sort_by(|a, b| a.0.total_cmp(&b.0)); out
}
fn sound_mesh(m: &GroundMesh, what: &str) {
    assert!(m.indices.len() % 3 == 0 && m.indices.iter().all(|i| (*i as usize) < m.verts.len()), "{what}");
    for v in &m.verts { assert!(v.pos.is_finite() && v.color.is_finite() && (v.normal.length() - 1.0).abs() < 0.01, "{what} {v:?}"); assert!(v.color.min_element() >= 0.0 && v.color.max_element() <= 1.0 && (0.0..=1.0).contains(&v.sheen) && (0.0..=1.0).contains(&v.ao), "{what} {v:?}"); }
}
/// A ray down on the near mesh stops where the ground says, seen from outside.
#[test]
fn the_mesh_is_the_ground() {
    for (k, id) in SeaId::ALL.iter().enumerate() {
        let l = land(40 + k as u64, *id);
        for p in points(&l, 9, 6) {
            let (cx, cz) = (chunk_of(p.x), chunk_of(p.z)); let m = l.mesh(0, cx, cz); sound_mesh(&m, &format!("{id:?} {cx} {cz}")); let mut r = Rng::new(7);
            for _ in 0..25 {
                let q = vec3((cx as f32 + r.range(0.01, 0.99)) * CHUNK, 300.0, (cz as f32 + r.range(0.01, 0.99)) * CHUNK); let h = l.height(q.x, q.z); let hit = strike(&m, q, Vec3::NEG_Y);
                // The rim of what floats is thinner there than is worth standing on.
                let col = l.world.column(q.x, q.z); if col.top > col.under && !col.slab() { continue; }
                let near = [(0.0, 0.0), (0.7, 0.0), (-0.7, 0.0), (0.0, 0.7), (0.0, -0.7)].map(|d| l.height(q.x + d.0, q.z + d.1)); let slack = 0.06 + near.iter().map(|n| (n - h).abs()).fold(0.0, f32::max) * if l.holed(q.x, q.z) { 1.1 } else { 0.05 };
                assert!(hit.first().is_some_and(|t| t.1 && (300.0 - t.0 - h).abs() < slack), "{id:?} {:?} chunk {cx} {cz} at {q}: ground {h}, mesh {:?}, slack {slack}", m.verts.iter().filter(|v| v.pos.y > 200.0).map(|v| v.pos).take(8).collect::<Vec<_>>(), hit.first().map(|t| (300.0 - t.0, t.1)));
            }
        }
    }
}
/// Every edge inside a chunk is shared by two faces (or an even number, where passages meet skins); what is open lies on the chunk's border or a skirt's hem.
fn open_edges(m: &GroundMesh, side: f32) -> Vec<(Vec3, Vec3)> {
    let key = |p: Vec3| ((p.x * 512.0).round() as i32, (p.y * 512.0).round() as i32, (p.z * 512.0).round() as i32); type K = (i32, i32, i32); let mut e: HashMap<(K, K), (i32, Vec3, Vec3)> = HashMap::new();
    for t in tris(m) { for (a, b) in [(0, 1), (1, 2), (2, 0)] { let (p, q) = (t[a].pos, t[b].pos); let (k, l) = (key(p), key(q)); if k == l { continue; } if k < l { e.entry((k, l)).or_insert((0, p, q)).0 += 1; } else { e.entry((l, k)).or_insert((0, p, q)).0 -= 1; } } }
    let rim = |v: f32| v < 0.02 || v > side - 0.02; e.into_values().filter(|v| v.0 != 0 && !((rim(v.1.x) && rim(v.2.x)) || (rim(v.1.z) && rim(v.2.z)))).map(|v| (v.1, v.2)).collect()
}
#[test]
fn no_gaps_in_a_chunk() {
    let mut worst = vec![];
    for (k, id) in SeaId::ALL.iter().enumerate() {
        let l = land(60 + k as u64, *id); let s = home(&l); let mut at: Vec<Vec3> = points(&l, 8, 8);
        at.extend(s.carves.iter().take(12).map(|c| match c { Carve::Tube { a, b, .. } => (*a + *b) * 0.5, Carve::Notch { tower } => vec3(s.towers[*tower].x, 0.0, s.towers[*tower].z) } + vec3(s.mid.x, 0.0, s.mid.y)));
        for p in at { for lod in 0..3u8 { let side = CHUNK * (1 << lod) as f32; let (x, z) = ((p.x / side).floor() as i32, (p.z / side).floor() as i32); let m = l.mesh(lod, x, z); let o = open_edges(&m, side);
            // Skirt and turned-back hems near the border are open by design.
            let o: Vec<_> = o.into_iter().filter(|e| { let near = |v: f32| v < side / 64.0 || v > side - side / 64.0; !((near(e.0.x) || near(e.0.z)) && (near(e.1.x) || near(e.1.z))) }).collect(); if !o.is_empty() { worst.push((o.len(), *id, lod, x, z, o)); } } }
    }
    worst.sort_by_key(|w| std::cmp::Reverse(w.0)); assert!(worst.is_empty(), "{} chunks with gaps: {:#?} {:?}", worst.len(), worst.iter().take(9).map(|w| format!("{} {:?} {} {} {} {:?}", w.0, w.1, w.2, w.3, w.4, w.5[0])).collect::<Vec<_>>(), worst.first().map(|w| &w.5));
}
/// Chunks of one level meet exactly, and a coarser neighbour's border is covered by skirts.
#[test]
fn borders_meet() {
    for (k, id) in [SeaId::Isles, SeaId::Karst, SeaId::Volcano, SeaId::Ice, SeaId::Kelp].into_iter().enumerate() {
        let l = land(80 + k as u64, id); let s = home(&l);
        for p in points(&l, 8, 10) { for lod in 0..LODS - 1 {
            let side = CHUNK * (1 << lod) as f32; let (cx, cz) = ((p.x / side).floor() as i32, (p.z / side).floor() as i32); let (a, b) = (l.mesh(lod, cx, cz), l.mesh(lod, cx + 1, cz)); let coarse = l.mesh(lod + 1, (cx + 1).div_euclid(2), cz.div_euclid(2));
            let rim = |m: &GroundMesh, x: f32| { let mut v: Vec<(i32, f32)> = m.verts[..65 * 65].iter().filter(|v| (v.pos.x + m.origin.x - x).abs() < 1e-3).map(|v| ((v.pos.z / side * 64.0).round() as i32, v.pos.y)).collect(); v.sort_by_key(|v| v.0); v };
            let x = (cx + 1) as f32 * side; let (u, v) = (rim(&a, x), rim(&b, x)); assert_eq!(u.len(), 65); assert!(u.iter().zip(&v).all(|(p, q)| p == q), "{id:?} lod {lod} {cx} {cz}");
            // Looking across the border between fine and coarse, no ray slips between them: the fine side's skirt hangs under the coarse edge.
            for n in 0..64 { let z = cz as f32 * side + (n as f32 + 0.5) * side / 64.0; let y = |m: &GroundMesh, x: f32| strike(m, vec3(x, 900.0, z), Vec3::NEG_Y).first().map(|h| 900.0 - h.0); let (Some(f), Some(c)) = (y(&a, x - 0.02 * side / 64.0), y(&coarse, x + 0.02 * side / 64.0)) else { continue }; if s.towers.is_empty() && f > c { let (i, j) = (u[n], u[n + 1]); let range = i.1.max(j.1) - i.1.min(j.1); assert!(f - c < range * 3.0 + side / 64.0 * 4.0, "{id:?} lod {lod}: {f} {c}"); } }
        } }
    }
}
#[test]
fn a_dig_opens_a_hole_to_stand_in() {
    let mut l = land(7, SeaId::Isles); let mut r = Rng::new(3);
    let p = points(&l, 400, 12).into_iter().find(|p| p.y > 4.0 && p.y < 12.0 && l.normal(p.x, p.z).y > 0.97 && !l.holed(p.x, p.z)).unwrap(); let top = p.y; let rev = l.rev; let mut got = vec![];
    for k in 0..9 { let at = p - Vec3::Y * (0.4 + k as f32 * 0.9); let power = if matches!(l.ground_at(at), Ground::Stone | Ground::OreRock) { 1 } else { 0 }; got.extend(l.dig(at, 1.2, power, &mut r).unwrap()); }
    assert_eq!(l.rev, rev + 9); let deep = l.height(p.x, p.z); assert!((top - 9.2..top - 8.0).contains(&deep), "{top} {deep}"); let foot = vec3(p.x, deep + 0.01, p.z);
    assert!(!l.solid(foot + Vec3::Y * 0.9) && !l.solid(foot + Vec3::Y * 1.7) && l.solid(foot - Vec3::Y * 0.1)); assert_eq!(l.floor_under(foot + Vec3::Y, 3.0).map(|f| (f - deep).abs() < 0.02), Some(true)); assert!(l.roof_over(foot + Vec3::Y, 30.0).is_none() && !l.in_cave(foot + Vec3::Y));
    // A tunnel off it, with a roof, is a cave.
    for k in 1..7 { let at = foot + vec3(k as f32 * 0.9, 0.9, 0.0); l.dig(at, 1.2, 2, &mut r).unwrap(); } let q = foot + vec3(5.0, 0.9, 0.0); assert!(l.in_cave(q), "{:?} {:?}", l.roof_over(q, 60.0), l.solid(q)); assert!(l.roof_over(q, 5.0).is_some() && l.floor_under(q, 3.0).is_some());
    let (t, n) = l.raycast(q, Vec3::X, 10.0).unwrap(); assert!(t > 0.3 && t < 3.0 && n.x < -0.5, "{t} {n}"); let m = l.push(q + Vec3::X * (t - 0.1), 0.4); assert!(m.x < -0.2, "{m}");
    // The mesh has the same hole: a ray down it goes to its floor, and one along the tunnel to its end.
    let (cx, cz) = (chunk_of(p.x), chunk_of(p.z)); let m = l.mesh(0, cx, cz); sound_mesh(&m, "dug"); let h = strike(&m, p + Vec3::Y * 20.0, Vec3::NEG_Y); assert!(h.first().is_some_and(|h| h.1 && (top + 20.0 - h.0 - deep).abs() < 0.25), "{:?} {deep}", h.first());
    if chunk_of(q.x + 4.0) == cx { let h = strike(&m, q, Vec3::X); assert!(h.first().is_some_and(|h| h.1 && (h.0 - t).abs() < 0.3), "{h:?} {t}"); }
    let o: Vec<_> = open_edges(&m, CHUNK).into_iter().filter(|e| e.0.x > 1.5 && e.0.x < 62.5 && e.0.z > 1.5 && e.0.z < 62.5).collect(); assert!(o.is_empty(), "{} open: {o:#?}", o.len()); println!("dug: {got:?}");
    // What is loaded from a save is the same ground.
    let again = Land::new(l.atlas.clone(), l.digs.clone()); assert_eq!(again.height(p.x, p.z), l.height(p.x, p.z)); assert!(again.in_cave(q));
}
#[test]
fn digging_goes_by_the_tool() {
    let mut l = land(7, SeaId::Isles); let mut r = Rng::new(5); let p = points(&l, 400, 12).into_iter().find(|p| p.y > 5.0 && p.y < 14.0 && l.normal(p.x, p.z).y > 0.97).unwrap();
    let down = |d: f32| p - Vec3::Y * d; assert!(matches!(l.ground_at(down(0.1)), Ground::Grass | Ground::Soil | Ground::Sand)); assert_eq!(l.ground_at(down(4.0)), Ground::Clay); assert_eq!(l.ground_at(down(12.0)), Ground::Stone); assert_eq!(l.ground_at(down(30.0)), Ground::OreRock); assert_eq!(l.ground_at(down(60.0)), Ground::Bedrock);
    for power in [0, 3] { let e = l.dig(down(12.0), 1.0, power, &mut r).unwrap_err(); assert!(e.contains("pick"), "{e}"); } assert!(l.dig(p + Vec3::Y * 5.0, 1.0, 2, &mut r).is_err()); assert!(l.dig(down(60.0), 1.0, 2, &mut r).is_err()); assert_eq!(l.rev, 0); assert!(l.digs.is_empty());
    let (mut ore, mut gems) = (0, 0); for k in 0..200 { for (i, n) in l.dig(down(36.0) + vec3((k % 5) as f32 * 2.4 - 5.0, (k / 25) as f32 * 2.0, (k / 5 % 5) as f32 * 2.4 - 5.0), 1.15, 2, &mut r).unwrap() { if i == Item::Ore { ore += n; } if i == Item::Gem { gems += n; } } } println!("200 digs at 22 to 36 m: {ore} ore, {gems} aquamarine"); assert!(ore > 100 && gems > 3);
    // Bedrock is not cut by a ball that reaches it.
    let b = (0..200).map(|k| 40.0 + k as f32 * 0.1).find(|d| l.ground_at(down(*d)) == Ground::Bedrock).unwrap(); l.dig(down(b - 0.5), 3.0, 2, &mut r).unwrap(); assert!(l.solid(down(b + 1.0)));
}
#[test]
fn touched_is_exact() {
    for (seed, id) in [(11, SeaId::Isles), (12, SeaId::Karst), (13, SeaId::Drift)] {
        let l = land(seed, id); let mut r = Rng::new(4); let (mut named, mut idle) = (0, 0);
        for p in points(&l, 10, 13) {
            let mut b = l.clone(); let at = p + vec3(r.range(-1.0, 1.0), r.range(-2.0, 0.3), r.range(-1.0, 1.0)); if b.dig(at, 1.15, 2, &mut r).is_err() { continue; } let t = b.touched(b.digs.last().unwrap());
            for lod in 0..LODS { let side = CHUNK * (1 << lod) as f32; let (cx, cz) = ((p.x / side).floor() as i32, (p.z / side).floor() as i32); for dz in -1..=1 { for dx in -1..=1 {
                let (x, z) = (cx + dx, cz + dz); let (m, n) = (l.mesh(lod, x, z), b.mesh(lod, x, z)); let same = m.indices == n.indices && m.verts.len() == n.verts.len() && m.verts.iter().zip(&n.verts).all(|(a, b)| a.pos == b.pos && a.normal == b.normal && a.color == b.color && a.ao == b.ao); let has = t.contains(&(lod, x, z));
                assert!(same || has, "{id:?} {at}: lod {lod} {x} {z} changed and was not named"); if has { named += 1; if same { idle += 1; } }
            } } }
        }
        println!("{id:?}: {named} chunks named, {idle} of them unchanged"); assert!(idle * 3 <= named);
    }
}
#[test]
fn caves_can_be_gone_into() {
    for id in [SeaId::Karst, SeaId::Kelp, SeaId::Cathedral, SeaId::Volcano, SeaId::Isles] { for seed in 0..4 {
        let l = land(seed, id); let s = home(&l); let m = vec3(s.mid.x, 0.0, s.mid.y); let mut n = 0; let mut finds = 0;
        for c in &s.carves { if let Carve::Tube { a, b, cave: true, .. } = c { let p = (*a + *b) * 0.5 + m; assert!(!l.solid(p), "{id:?} {seed} {p}"); if l.in_cave(p) { n += 1; assert!(l.floor_under(p, 60.0).is_some() && l.roof_over(p, 60.0).is_some()); finds += l.finds(chunk_of(p.x), chunk_of(p.z)).iter().filter(|f| l.in_cave(f.pos + Vec3::Y * 0.3)).count(); } } }
        println!("{id:?} {seed}: {} hollows, {n} caves, {finds} finds in them", s.carves.len()); assert!(n > 0, "{id:?} {seed}");
    } }
}
#[test]
fn six_places_to_begin() {
    let mut rows = vec![];
    for &id in SeaId::ALL.iter().filter(|i| seas::spec(**i).start) { for seed in 0..14u64 {
        let l = land(seed * 977 + 1, id); let s = l.sites(); assert_eq!(s.len(), 6, "{id:?} {seed}"); let mut by_land = 0;
        for (k, a) in s.iter().enumerate() {
            assert_eq!(a.pos.y, 0.0); assert_eq!(l.atlas.at(a.pos.x, a.pos.z), id); assert!(!a.name.is_empty() && !a.about.is_empty());
            for q in 0..60 { let (d, t) = ((q % 5) as f32 * 3.0, q as f32 * 0.7); let (x, z) = (a.pos.x + d * t.cos(), a.pos.z + d * t.sin()); let h = l.height(x, z); assert!(h < -4.9, "{id:?} {seed} {}: {h} at {d} m", a.name); assert!(!l.solid(vec3(x, 1.0, z)) && l.world.column(x, z).high() < -4.0); }
            for p in l.posts(a.pos, 10.0) { assert!(p.0.y + p.2 < -4.0, "{id:?} {seed} {} {p:?}", a.name); }
            for b in &s[..k] { assert!(a.pos.distance(b.pos) > 79.0); }
            by_land += (0..40).any(|q| { let (r, t) = (25.0 + (q / 8) as f32 * 26.0, q as f32 * 0.785); l.height(a.pos.x + r * t.cos(), a.pos.z + r * t.sin()) > 0.4 }) as usize;
        }
        if seed == 0 { rows.push(format!("{id:?}: {}", s.iter().map(|s| format!("{} ({:.0} m)", s.name, -l.height(s.pos.x, s.pos.z))).collect::<Vec<_>>().join(", "))); } if !matches!(id, SeaId::Blue | SeaId::HighSeas) { assert!(by_land >= 4, "{id:?} {seed}: only {by_land} by land"); }
    } }
    println!("{}", rows.join("\n"));
}
#[test]
fn growth_stands_where_it_should() {
    for (k, id) in SeaId::ALL.iter().enumerate() {
        let l = land(90 + k as u64, *id); let mut kinds: HashMap<Scatter, usize> = HashMap::new(); let mut found: HashMap<FindKind, usize> = HashMap::new(); let (mut most, mut chunks) = (0, 0); let mut seen: Vec<(i32, i32)> = vec![];
        let s = home(&l); let mut at = points(&l, 60, 14); at.extend(s.marks.iter().map(|m| vec3(m.x + s.mid.x, 0.0, m.z + s.mid.y)));
        for p in at { let (x, z) = (chunk_of(p.x), chunk_of(p.z)); if seen.contains(&(x, z)) { continue; } seen.push((x, z)); let list = l.scatter(x, z); most = most.max(list.len()); chunks += 1;
            for p in &list { *kinds.entry(p.kind).or_default() += 1; assert!(p.pos.is_finite() && p.scale > 0.0 && chunk_of(p.pos.x) == x && chunk_of(p.pos.z) == z); let sea = matches!(p.kind, Scatter::Staghorn | Scatter::KelpPlant | Scatter::Seagrass | Scatter::TableCoral | Scatter::BrainCoral | Scatter::FanCoral | Scatter::Vent); if sea { assert!(p.pos.y < -0.9, "{id:?} {p:?}"); } if matches!(p.kind, Scatter::PalmTree | Scatter::Grass | Scatter::Pine | Scatter::Broadleaf | Scatter::Fern) { assert!(p.pos.y > 0.3, "{id:?} {p:?}"); } if !matches!(p.kind, Scatter::IceSpire | Scatter::IceArch) { let h = l.world.column(p.pos.x, p.pos.z).high(); assert!((p.pos.y - h).abs() < 1.2, "{id:?} {p:?} {h}"); } }
            for f in l.finds(x, z) { *found.entry(f.kind).or_default() += 1; assert!(f.pos.is_finite()); if !f.afloat { assert!(l.floor_under(f.pos + Vec3::Y * 0.3, 1.0).is_some_and(|h| (h - f.pos.y).abs() < 0.05), "{id:?} {f:?}"); } }
            for q in l.posts(vec3((x as f32 + 0.5) * CHUNK, 0.0, (z as f32 + 0.5) * CHUNK), 30.0) { assert!(q.1 > 0.0 && q.1 < 30.0 && q.2 > 0.0); }
        }
        let mut k: Vec<_> = kinds.into_iter().collect(); k.sort_by_key(|k| std::cmp::Reverse(k.1)); let mut f: Vec<_> = found.into_iter().collect(); f.sort_by_key(|k| std::cmp::Reverse(k.1)); println!("{id:?}: {chunks} chunks, most {most}\n  {k:?}\n  {f:?}"); assert!(most < 2600, "{id:?} {most}");
    }
}
#[test]
fn no_call_is_long() {
    // Every call on ground nobody has touched, and the worst of them by kind. Three worlds alike, the least of each call's times, so another program's turn does not count.
    let us = |f: &mut dyn FnMut()| { let t = std::time::Instant::now(); f(); t.elapsed().as_secs_f64() * 1e6 }; let names = ["height", "height again", "floor_under", "push", "raycast 14", "raycast 200", "in_cave", "posts 5", "posts 60", "scatter", "finds", "dig"];
    for id in SeaId::ALL {
        let mut ls: Vec<Land> = (0..3).map(|_| land(2, *id)).collect(); let mut at = points(&ls[0], 60, 15); let s = home(&ls[0]); let m = vec3(s.mid.x, 0.0, s.mid.y);
        for c in &s.carves { if let Carve::Tube { a, b, .. } = c { for k in 0..6 { at.push(a.lerp(*b, k as f32 / 5.0) + m); } } } ls = (0..3).map(|_| land(2, *id)).collect();
        let mut worst = [0.0f64; 12]; let mut sum = [0.0f64; 12];
        for (n, p) in at.iter().enumerate() {
            let mut t = [f64::INFINITY; 12]; let (cx, cz) = (chunk_of(p.x), chunk_of(p.z)); let d = vec3((n as f32).cos(), -0.1, (n as f32).sin());
            for l in &mut ls {
                let mut put = |k: usize, v: f64| t[k] = t[k].min(v);
                put(0, us(&mut || { std::hint::black_box(l.height(p.x, p.z)); })); put(1, us(&mut || for k in 0..20 { std::hint::black_box(l.height(p.x + k as f32 * 0.01, p.z)); }) / 20.0);
                let q = *p + vec3(3.0, 0.5, 3.0); put(2, us(&mut || { std::hint::black_box(l.floor_under(q, 40.0)); })); put(3, us(&mut || { std::hint::black_box(l.push(q + Vec3::X * 4.0, 0.5)); })); put(4, us(&mut || { std::hint::black_box(l.raycast(q, d, 14.0)); })); put(5, us(&mut || { std::hint::black_box(l.raycast(q + Vec3::Y * 60.0, d, 200.0)); }));
                put(6, us(&mut || { std::hint::black_box(l.in_cave(*p)); })); put(7, us(&mut || { std::hint::black_box(l.posts(*p, 5.0)); })); put(8, us(&mut || { std::hint::black_box(l.posts(*p, 60.0)); })); put(9, us(&mut || { std::hint::black_box(l.scatter(cx, cz)); })); put(10, us(&mut || { std::hint::black_box(l.finds(cx, cz)); }));
            }
            let mut r = Rng::new(1); for l in &mut ls { let v = us(&mut || { let _ = std::hint::black_box(l.dig(*p, 1.0, 2, &mut r)); }); t[11] = t[11].min(v); }
            for k in 0..12 { worst[k] = worst[k].max(t[k]); sum[k] += t[k]; }
        }
        println!("{id:?}, {} places, us mean/worst: {}", at.len(), (0..12).map(|k| format!("{} {:.1}/{:.0}", names[k], sum[k] / at.len() as f64, worst[k])).collect::<Vec<_>>().join(", "));
    }
}
#[test]
fn ready_makes_posts_ready() {
    let (a, b) = (land(5, SeaId::Isles), land(5, SeaId::Isles)); let p = points(&a, 1, 15)[0]; let mut n = 0; while b.ready(p, 90.0) { n += 1; assert!(n < 50); } assert!(n > 3);
    for d in [0.0, 20.0, 60.0] { let key = |l: &Land| l.posts(p + Vec3::X * d, 8.0).iter().map(|q| (q.0.to_array().map(f32::to_bits), q.1.to_bits())).collect::<Vec<_>>(); assert_eq!(key(&a), key(&b)); }
}
/// Laying ahead by small steps gives what laying at once gives, whichever way the player goes, and costs little a step.
#[test]
fn tick_lays_the_same_ahead() {
    let bits = |v: &[Placed]| v.iter().map(|p| (p.kind, p.pos.to_array().map(f32::to_bits), p.yaw.to_bits(), p.scale.to_bits(), p.tint.to_array().map(f32::to_bits), p.solid.to_bits(), p.tall.to_bits())).collect::<Vec<_>>();
    for id in SeaId::ALL {
        let (a, b) = (land(5, *id), land(5, *id)); let p = points(&a, 1, 15)[0]; let mut t = vec![]; let mut hit = [0.0f64; 2]; let time = |f: &mut dyn FnMut()| { let s = std::time::Instant::now(); f(); s.elapsed().as_secs_f64() * 1e3 };
        // Some way off and half done, then here.
        for _ in 0..7 { b.tick(p + Vec3::X * 150.0); } let mut n = 0; for k in 0..900 { let d = time(&mut || b.tick(p)); t.push(d); if d > 0.02 { n = k + 1; } }
        for (dx, dz) in [(0.0, 0.0), (50.0, 0.0), (-50.0, 20.0), (0.0, 60.0), (10.0, -60.0)] {
            let (cx, cz) = (chunk_of(p.x + dx), chunk_of(p.z + dz)); let mut got = vec![]; hit[0] = hit[0].max(time(&mut || got = b.scatter(cx, cz))); assert!(bits(&got) == bits(&a.scatter(cx, cz)), "{id:?}");
            let q = p + vec3(dx, 0.0, dz); let mut got = vec![]; hit[1] = hit[1].max(time(&mut || got = b.posts(q, 30.0))); assert_eq!(got, a.posts(q, 30.0)); }
        t.sort_by(f64::total_cmp); println!("TICK {id:?}: {n} steps to be done, ms worst {:.2}, 99 in 100 under {:.2}; then scatter {:.3}, posts {:.3}", t[899], t[890], hit[0], hit[1]);
        // On the move, far enough to let the first go.
        for k in 0..400 { b.tick(p + Vec3::X * k as f32 * 4.0); } for k in 0..60 { let _ = k; b.tick(p); } let (cx, cz) = (chunk_of(p.x), chunk_of(p.z)); assert!(bits(&b.scatter(cx, cz)) == bits(&a.scatter(cx, cz)));
    }
    let l = land(5, SeaId::Isles); l.tick(Vec3::NAN); l.tick(Vec3::splat(f32::INFINITY)); l.tick(Vec3::splat(9e4)); let s = |l: &Land| l.sites().iter().map(|s| (s.pos, s.name.clone(), s.about.clone())).collect::<Vec<_>>(); let one = s(&l); assert_eq!(one, s(&l)); assert_eq!(one, s(&land(5, SeaId::Isles)));
}
/// The heaviest chunks there are: every hollow's own, at the two nearest levels.
#[test]
fn hollow_chunks_are_light() {
    for id in SeaId::ALL {
        let l = land(2, *id); let s = home(&l); let m = vec3(s.mid.x, 0.0, s.mid.y); let mut line = format!("{id:?}:");
        for lod in 0..2u8 {
            let side = CHUNK * (1 << lod) as f32; let mut at: Vec<(i32, i32)> = vec![]; for c in &s.carves { if let Carve::Tube { a, b, .. } = c { for k in 0..5 { let p = a.lerp(*b, k as f32 / 4.0) + m; let c = ((p.x / side).floor() as i32, (p.z / side).floor() as i32); if !at.contains(&c) { at.push(c); } } } }
            if at.is_empty() { continue; } let (mut slow, mut most, mut all, mut tri) = (0.0f64, 0, 0.0, 0);
            for (x, z) in &at { let mut t = f64::INFINITY; let mut n = 0; for _ in 0..3 { let a = std::time::Instant::now(); n = l.mesh(lod, *x, *z).indices.len() / 3; t = t.min(a.elapsed().as_secs_f64() * 1e3); } slow = slow.max(t); most = most.max(n); all += t; tri += n; }
            line += &format!(" lod {lod}: {} chunks, ms mean {:.1} worst {slow:.1}, triangles mean {} most {most};", at.len(), all / at.len() as f64, tri / at.len()); if lod == 0 { assert!(most < 34_000, "{line}"); }
        }
        println!("HOLLOW {line}");
    }
}
#[test]
fn quick_enough() {
    let time = |f: &mut dyn FnMut()| { let t = std::time::Instant::now(); f(); t.elapsed().as_secs_f64() * 1e3 };
    let mut l = None; println!("new: {:.2} ms", time(&mut || l = Some(land(1, SeaId::Isles)))); let l = l.unwrap(); println!("first height (plans a sea): {:.2} ms", time(&mut || { l.height(0.0, 0.0); })); println!("sites: {:.1} ms", time(&mut || { l.sites(); }));
    for id in SeaId::ALL {
        let l = land(2, *id); let at = points(&l, 24, 15); let c: Vec<(i32, i32)> = at.iter().map(|p| (chunk_of(p.x), chunk_of(p.z))).collect(); let n = c.len() as f64; let mut line = format!("{id:?}: mesh ms");
        for lod in 0..LODS { let mut worst = 0.0f64; let mut tri = 0; let all = time(&mut || for (x, z) in &c { let t = time(&mut || tri += l.mesh(lod, x >> lod, z >> lod).indices.len() / 3); worst = worst.max(t); }) / n; line += &format!(" {all:.2} (worst {worst:.1}, {} tri)", tri / c.len()); }
        let s = time(&mut || for (x, z) in &c { l.scatter(*x, *z); }) / n; let f = time(&mut || for (x, z) in &c { l.finds(*x, *z); }) / n; for p in &at { for k in 0..400 { l.height(p.x + (k % 20) as f32, p.z + (k / 20) as f32); } }
        let mut sum = 0.0; let h = time(&mut || for p in &at { for k in 0..4000 { sum += l.height(p.x + (k % 20) as f32 * 0.97, p.z + (k / 20 % 20) as f32 * 0.97); } }) / (at.len() * 4000) as f64 * 1e6;
        let ray = time(&mut || for p in &at { for k in 0..100 { l.raycast(*p + Vec3::Y * 8.0, vec3((k as f32).cos(), -0.1, (k as f32).sin()), 200.0); } }) / (at.len() * 100) as f64 * 1e3; let push = time(&mut || for p in &at { for _ in 0..100 { l.push(*p + Vec3::Y * 0.3, 0.4); } }) / (at.len() * 100) as f64 * 1e3; println!("{line}; scatter {s:.2}, finds {f:.2}; height {h:.0} ns, ray {ray:.1} us, push {push:.1} us {}", if sum.is_nan() { "NaN" } else { "" });
    }
}

// ---- Pictures, to be looked at: `cargo test -p fas_core land::tests::pictures -- --ignored` writes shots/land/*.bmp ---------------------

fn bmp(name: &str, w: usize, h: usize, px: &[Vec3]) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shots/land"); let dir = std::env::var("LAND_SHOTS").unwrap_or(dir.into()); let _ = std::fs::create_dir_all(&dir); let row = (w * 3).div_ceil(4) * 4; let size = 54 + row * h; let mut b = vec![0u8; size];
    b[0] = b'B'; b[1] = b'M'; b[2..6].copy_from_slice(&(size as u32).to_le_bytes()); b[10] = 54; b[14] = 40; b[18..22].copy_from_slice(&(w as u32).to_le_bytes()); b[22..26].copy_from_slice(&(h as u32).to_le_bytes()); b[26] = 1; b[28] = 24;
    for y in 0..h { for x in 0..w { let c = px[y * w + x]; let k = 54 + (h - 1 - y) * row + x * 3; for (n, v) in [c.z, c.y, c.x].into_iter().enumerate() { b[k + n] = (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8; } } }
    std::fs::write(format!("{dir}/{name}.bmp"), b).unwrap();
}
fn water(c: Vec3, depth: f32) -> Vec3 { let d = depth.max(0.0); let t = vec3((-d * 0.20).exp(), (-d * 0.055).exp(), (-d * 0.038).exp()); c * t + vec3(0.010, 0.075, 0.115) * (Vec3::ONE - t) }
/// A sea from above, sunlit, two kilometres across.
fn chart_of(l: &Land, name: &str, n: usize, across: f32) {
    let s = home(l); let step = across / n as f32; let sun = vec3(-0.55, 0.62, -0.5).normalize(); let mut px = vec![Vec3::ZERO; n * n];
    for j in 0..n { for i in 0..n {
        let (x, z) = (s.mid.x + (i as f32 - n as f32 / 2.0) * step, s.mid.y + (j as f32 - n as f32 / 2.0) * step); let p = l.world.probe(x, z).0; let y = |dx: f32, dz: f32| { let q = l.world.probe(x + dx, z + dz).0; if q.slab && p.slab { q.top } else { q.h } };
        let g = glam::vec2(y(step, 0.0) - y(-step, 0.0), y(0.0, step) - y(0.0, -step)) / (2.0 * step); let nn = up(g); let h = if p.slab { p.top } else { p.h }; let sea = l.world.sea(l.world.which(x, z).unwrap().0); let (c, _) = paint::paint(sea, &p, p.slab, x, h, z, nn.y); px[j * n + i] = water(c * (0.22 + 0.95 * nn.dot(sun).max(0.0)), -h);
    } }
    for m in &s.marks { let (i, j) = (((m.x + across / 2.0) / step) as usize, ((m.z + across / 2.0) / step) as usize); for d in 0..4 { if i + d < n && j < n { px[j * n + i + d] = vec3(1.0, 0.1, 0.1); } } }
    if l.atlas.home.n() < 99 { for t in l.sites() { let (i, j) = (((t.pos.x - s.mid.x + across / 2.0) / step) as i32, ((t.pos.z - s.mid.y + across / 2.0) / step) as i32); for d in -4..=4i32 { for (a, b) in [(i + d, j), (i, j + d)] { if a >= 0 && b >= 0 && (a as usize) < n && (b as usize) < n { px[b as usize * n + a as usize] = vec3(1.0, 1.0, 0.2); } } } } }
    bmp(name, n, n, &px);
}
struct View { eye: Vec3, right: Vec3, up: Vec3, ahead: Vec3, f: f32, w: usize, h: usize, px: Vec<Vec3>, z: Vec<f32> }
impl View {
    fn new(eye: Vec3, look: Vec3, w: usize, h: usize, fov: f32) -> Self { let ahead = (look - eye).normalize(); let right = ahead.cross(Vec3::Y).normalize(); let sky = vec3(0.42, 0.60, 0.82); Self { eye, right, up: right.cross(ahead), ahead, f: w as f32 * 0.5 / (fov.to_radians() * 0.5).tan(), w, h, px: vec![sky; w * h], z: vec![f32::INFINITY; w * h] } }
    /// One face, its corners in the world, shaded by `shade` from shares of each corner.
    fn face(&mut self, p: [Vec3; 3], both: bool, shade: impl Fn([f32; 3], Vec3) -> Vec3) {
        let to = |p: Vec3| { let d = p - self.eye; vec3(d.dot(self.right), d.dot(self.up), d.dot(self.ahead)) }; let c = p.map(to); if c.iter().any(|c| c.z < 0.3) { return; }
        let s = c.map(|c| (self.w as f32 * 0.5 + c.x / c.z * self.f, self.h as f32 * 0.5 - c.y / c.z * self.f)); let area = (s[1].0 - s[0].0) * (s[2].1 - s[0].1) - (s[2].0 - s[0].0) * (s[1].1 - s[0].1); if area.abs() < 1e-6 || (!both && area > 0.0) { return; }
        let lim = |v: f32, m: usize| v.clamp(0.0, m as f32 - 1.0) as usize; let (x0, x1) = (lim(s[0].0.min(s[1].0).min(s[2].0), self.w), lim(s[0].0.max(s[1].0).max(s[2].0) + 1.0, self.w)); let (y0, y1) = (lim(s[0].1.min(s[1].1).min(s[2].1), self.h), lim(s[0].1.max(s[1].1).max(s[2].1) + 1.0, self.h));
        for y in y0..=y1 { for x in x0..=x1 {
            let q = (x as f32 + 0.5, y as f32 + 0.5); let e = |a: (f32, f32), b: (f32, f32)| ((b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0)) / area; let (u, v, w) = (e(s[1], s[2]), e(s[2], s[0]), e(s[0], s[1])); if u < 0.0 || v < 0.0 || w < 0.0 { continue; }
            let iz = u / c[0].z + v / c[1].z + w / c[2].z; let z = 1.0 / iz; let k = y * self.w + x; if z >= self.z[k] { continue; } let t = [u / c[0].z * z, v / c[1].z * z, w / c[2].z * z]; self.z[k] = z; self.px[k] = shade(t, p[0] * t[0] + p[1] * t[1] + p[2] * t[2]);
        } }
    }
    fn mesh(&mut self, m: &GroundMesh) { let sun = vec3(-0.55, 0.62, -0.5).normalize(); let eye = self.eye; for t in tris(m) { self.face(t.map(|v| v.pos + m.origin), false, |k, p| { let mixed = |g: fn(&GroundVertex) -> Vec3| g(&t[0]) * k[0] + g(&t[1]) * k[1] + g(&t[2]) * k[2]; let n = mixed(|v| v.normal).normalize_or(Vec3::Y); let ao = mixed(|v| Vec3::splat(v.ao)).x; let c = mixed(|v| v.color); let lit = c * (vec3(0.30, 0.36, 0.44) * ao * (0.6 + 0.4 * n.y) + vec3(1.25, 1.16, 1.0) * n.dot(sun).max(0.0) * ao.sqrt()); if eye.y > 0.0 && p.y < 0.0 { water(lit, -p.y * 1.6) } else if eye.y <= 0.0 { water(lit, p.distance(eye) * 0.5) } else { lit } }); } }
    /// What stands, as plain shapes: a cone for a tree, a lump for a stone.
    fn things(&mut self, list: &[Placed]) { for p in list { use Scatter::*; let (w, h, c) = match p.kind { PalmTree => (2.2, 9.0, vec3(0.10, 0.22, 0.05)), Broadleaf => (3.2, 9.0, vec3(0.06, 0.15, 0.03)), Pine => (2.2, 13.0, vec3(0.03, 0.09, 0.04)), Mangrove => (2.6, 6.0, vec3(0.07, 0.17, 0.04)), Bamboo => (1.2, 7.0, vec3(0.14, 0.24, 0.05)), DeadTree => (0.7, 6.0, vec3(0.25, 0.21, 0.17)), Shrub => (0.8, 1.2, vec3(0.08, 0.17, 0.04)), Boulder | SeaRock | Basalt => (if p.kind == Boulder { 0.8 } else { 2.0 }, if p.kind == Boulder { 1.0 } else { 3.2 }, vec3(0.25, 0.24, 0.23) * p.tint), KelpPlant => (0.6, 11.0, vec3(0.14, 0.12, 0.02)), Staghorn | TableCoral | BrainCoral | FanCoral => (0.7, 0.8, vec3(0.5, 0.22, 0.16)), Lighthouse => (3.0, 31.0, Vec3::splat(0.8)), Column | Statue | BrokenColumn | StandingStone => (0.8, 8.0, vec3(0.6, 0.58, 0.5)), Temple => (12.0, 15.0, vec3(0.6, 0.58, 0.5)), Colossus => (7.0, 46.0, vec3(0.2, 0.4, 0.33)), LinerBow => (12.0, 47.0, vec3(0.3, 0.12, 0.07)), HulkBow | HulkMid | MastWreck | Barge => (7.0, 12.0, vec3(0.25, 0.12, 0.07)), _ => continue };
        let (w, h) = (w * p.scale, h * p.scale); for k in 0..6 { let a = |k: i32| { let t = k as f32 * 1.0472 + p.yaw; p.pos + vec3(t.cos() * w, h * 0.22, t.sin() * w) }; let (u, v) = (a(k), a(k + 1)); let top = p.pos + Vec3::Y * h; let n = (v - top).cross(u - top).normalize_or(Vec3::Y); let n = if n.y < 0.0 { -n } else { n }; let lit = c * (0.35 + 1.1 * n.dot(vec3(-0.55, 0.62, -0.5).normalize()).max(0.0)); let wet = self.eye.y <= 0.0; let eye = self.eye; let y = p.pos.y; let shade = move |_: [f32; 3], q: Vec3| if wet { water(lit, q.distance(eye) * 0.5) } else if y < 0.0 { water(lit, -q.y * 1.6) } else { lit }; self.face([top, u, v], true, shade); self.face([p.pos, u, v], true, shade); } } }
    fn sea(&mut self) { for y in 0..self.h { for x in 0..self.w { let d = (self.ahead * self.f + self.right * (x as f32 + 0.5 - self.w as f32 * 0.5) + self.up * (self.h as f32 * 0.5 - y as f32 - 0.5)).normalize(); let k = y * self.w + x; if d.y < -1e-4 && self.eye.y > 0.0 { let t = -self.eye.y / d.y; let z = t * d.dot(self.ahead); if z < self.z[k] { let c = if self.z[k].is_finite() { self.px[k] } else { vec3(0.010, 0.075, 0.115) }; let f = 0.03 + 0.97 * (1.0 + d.y).powi(5); self.px[k] = c.lerp(vec3(0.42, 0.60, 0.82), f.min(0.8)); } } } } }
}
fn shot(l: &Land, name: &str, eye: Vec3, look: Vec3, things: bool) {
    let mut v = View::new(eye, look, 1200, 700, 62.0);
    fn go(l: &Land, v: &mut View, lod: u8, x: i32, z: i32, things: bool) {
        let side = CHUNK * (1 << lod) as f32; let (x0, z0) = (x as f32 * side, z as f32 * side); let near = vec3(v.eye.x.clamp(x0, x0 + side), v.eye.y, v.eye.z.clamp(z0, z0 + side)); let d = near.distance(v.eye);
        let away = [(0.0, 0.0), (side, 0.0), (0.0, side), (side, side)].iter().all(|c| (vec3(x0 + c.0, v.eye.y, z0 + c.1) - v.eye).dot(v.ahead) < -10.0); if away { return; }
        if lod > 0 && d < side * 1.2 { for k in 0..4 { go(l, v, lod - 1, x * 2 + (k & 1), z * 2 + (k >> 1), things); } return; }
        v.mesh(&l.mesh(lod, x, z)); if things && d < 700.0 { for j in 0..1 << lod { for i in 0..1 << lod { let t: Vec<Placed> = l.scatter((x << lod) + i, (z << lod) + j).into_iter().filter(|p| lod == 0 || p.tall > 3.0).collect(); v.things(&t); } } }
    }
    let side = CHUNK * 32.0; let (cx, cz) = ((eye.x / side).floor() as i32, (eye.z / side).floor() as i32); for z in cz - 1..=cz + 1 { for x in cx - 1..=cx + 1 { go(l, &mut v, 5, x, z, things); } }
    v.sea(); let (w, h) = (v.w, v.h); bmp(name, w, h, &v.px);
}
fn seed_of() -> u64 { std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1) }
fn wanted(id: SeaId) -> bool { std::env::var("SEA").map_or(true, |s| s.split(',').any(|s| s == id.id())) }
#[test]
#[ignore]
fn pictures() { for id in SeaId::ALL { if wanted(*id) { chart_of(&land(seed_of(), *id), &format!("top_{}", id.id()), 800, 2000.0); } } }
/// Each sea from its first place to begin, from a mast's height, looking at the land.
#[test]
#[ignore]
fn views() {
    for id in SeaId::ALL { if !wanted(*id) { continue; } let l = land(seed_of(), *id); for (k, s) in l.sites().iter().enumerate().take(2) { let p = s.pos; let mut best = (0.0, vec3(p.x + 100.0, 8.0, p.z)); for q in 0..200 { let (a, r) = (q as f32 * 0.31416, 30.0 + (q / 20) as f32 * 22.0); let (x, z) = (p.x + a.cos() * r, p.z + a.sin() * r); let h = l.height(x, z); let v = h / (r + 60.0); if v > best.0 { best = (v, vec3(x, h * 0.45, z)); } } let back = (p - best.1).with_y(0.0).normalize(); let mut eye = p + back * 12.0 + Vec3::Y * 9.0; eye.y = eye.y.max(l.height(eye.x, eye.z) + 5.0); shot(&l, &format!("view_{}_{k}", id.id()), eye, best.1, true); } }
}
/// Under the water by the reefs, and the reefs from over them.
#[test]
#[ignore]
fn reefs() {
    for id in [SeaId::Isles, SeaId::Karst, SeaId::Glow, SeaId::Blue] { if !wanted(id) { continue; } let l = land(seed_of(), id); let s = home(&l); let mut n = 0;
        for k in 0..6000 { let a = k as f32 * 2.4; let r = (k as f32).sqrt() * 11.0; let (x, z) = (s.mid.x + a.cos() * r, s.mid.y + a.sin() * r); let p = l.world.probe(x, z).0; if p.reef < 0.7 || p.h < -14.0 || p.h > -1.2 || k < n * 900 { continue; }
            let top = vec3(x, p.h, z); let Some(d) = (0..12).map(|k| ahead(k as f32 * 0.52)).find(|d| { let q = top + *d * 17.0; l.height(q.x, q.z) < p.h - 2.2 }) else { continue };
            let mut eye = top + d * 18.0 + Vec3::Y * 0.4; eye.y = eye.y.max(l.height(eye.x, eye.z) + 1.4); shot(&l, &format!("reef_{}_{n}", id.id()), eye, top - Vec3::Y, true); shot(&l, &format!("reef_{}_{n}_over", id.id()), top + d * 34.0 + Vec3::Y * 30.0, top, true); n += 1; if n == 2 { break; } } }
}
fn ahead(a: f32) -> Vec3 { vec3(a.cos(), 0.0, a.sin()) }
/// Caves, arches and digs from within.
#[test]
#[ignore]
fn hollows() {
    for id in [SeaId::Karst, SeaId::Kelp, SeaId::Cathedral, SeaId::Isles, SeaId::Volcano] { if !wanted(id) { continue; } let l = land(seed_of(), id); let s = home(&l); let m = vec3(s.mid.x, 0.0, s.mid.y); let mut n = 0;
        for c in &s.carves { if let Carve::Tube { a, b, ra, .. } = c { let (a, b) = (*a + m, *b + m); let d = (a - b).normalize_or_zero(); let eye = a + d * (*ra * 3.0 + 10.0) + Vec3::Y * 1.5; if n < 3 && !l.solid(eye) { shot(&l, &format!("hollow_{}_{n}", id.id()), eye, (a + b) * 0.5, true); n += 1; } } } }
    let mut l = land(7, SeaId::Isles); let mut r = Rng::new(3); let p = points(&l, 400, 12).into_iter().find(|p| p.y > 4.0 && p.y < 12.0 && l.normal(p.x, p.z).y > 0.97).unwrap(); for k in 0..60 { let a = k as f32 * 0.35; let _ = l.dig(p + vec3(a.cos() * 2.2, -0.3 - k as f32 * 0.14, a.sin() * 2.2), 1.15, 2, &mut r); }
    shot(&l, "dug", p + vec3(5.5, 5.0, 4.0), p - Vec3::Y * 2.0, true);
}
