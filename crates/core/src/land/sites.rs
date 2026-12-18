//! Where to begin: six places in the home sea with deep water under the raft, land near at hand to keep the wind off and
//! to walk on, and nothing standing in the way; each by a different island where there are enough.
use super::{Land, Site, hash::*, plan::*};
use glam::{Vec2, vec2, vec3};

/// The raft's own berth: this far round, the water is at least `DEEP` metres.
const BERTH: f32 = 14.0;
const DEEP: f32 = 5.0;
struct Spot { at: Vec2, isle: usize, good: f32 }

/// How good a place is (None: no place at all).
fn weigh(l: &Land, sea: &Sea, at: Vec2, strict: bool) -> Option<f32> {
    let p = at + sea.mid; let raw = |q: Vec2| l.world.probe(q.x, q.y).0; let mid = raw(p); if mid.slab || mid.h > -DEEP - 0.5 { return None; }
    let mut deepest = mid.h;
    for (n, r) in [(6, 3.0f32), (10, 6.5), (16, 10.0), (22, BERTH)] { for k in 0..n { let a = k as f32 / n as f32 * std::f32::consts::TAU; let s = raw(p + vec2(a.cos(), a.sin()) * r); if s.h > -DEEP - 0.6 || s.slab { return None; } deepest = deepest.min(s.h); } }
    if deepest < -60.0 && strict { return None; }
    // Land on how many sides, how near, and how much of it to look at.
    let (mut sides, mut near, mut high) = (0.0, 400.0f32, 0.0f32);
    for k in 0..16 {
        let a = k as f32 / 16.0 * std::f32::consts::TAU; let d = vec2(a.cos(), a.sin());
        for r in [22.0f32, 34.0, 48.0, 66.0, 90.0, 125.0, 180.0] { let s = raw(p + d * r); let h = if s.slab { s.top } else { s.h }; if h > 0.4 { sides += 1.0 - r / 260.0; near = near.min(r); high = high.max(h); break; } }
    }
    if strict && (near > 130.0 || near < 23.0) { return None; }
    if !l.posts(vec3(p.x, 0.0, p.y), 18.0).iter().all(|q| q.0.y + q.2 < -4.0) { return None; }
    if l.cut(vec3(p.x, 0.5, p.y)) < 2.0 || mid.h > 0.0 { return None; }
    Some(sides * 1.6 + smooth(140.0, 35.0, near) * 4.0 + smooth(0.0, 60.0, high) * 2.5 + smooth(-34.0, -8.0, mid.h) * 2.0 + mid.still * 1.5 + mid.reef)
}
pub fn six(l: &Land) -> Vec<Site> {
    let bare = l.bare(); let l = &bare;
    let home = l.atlas.seas.iter().position(|s| s.0 == l.atlas.home).unwrap_or(0); if l.world.count() == 0 { return (0..6).map(|k| site(vec2(k as f32 * 120.0, 0.0), Vec2::ZERO, None)).collect(); }
    let sea = l.world.sea(home); let mut all: Vec<Spot> = vec![];
    for strict in [true, false] {
        for (i, isle) in sea.isles.iter().enumerate() {
            if isle.name.is_empty() { continue; } let mut best: Vec<Spot> = vec![];
            let mut look = |at: Vec2| { if at.length() < 940.0 && let Some(good) = weigh(l, sea, at, strict) { best.push(Spot { at, isle: i, good }); } };
            if isle.style == Style::Bank { for k in 0..24 { let t = k as f32 / 24.0; look(isle.shore(t, isle.r * [-0.7, -0.35, -0.1, 0.15][k % 4])); } if strict { look(vec2(isle.x, isle.z)); } }
            else { for k in 0..28 { for out in [28.0, 40.0, 56.0, 78.0] { look(isle.shore(k as f32 / 28.0, if isle.ringed() { out + isle.ring } else { out })); } } if isle.ringed() { for k in 0..12 { for s in [0.0, 0.3, 0.6] { let (a, b) = (k as f32 / 12.0 * std::f32::consts::TAU).sin_cos(); look(vec2(isle.x, isle.z) + vec2(b, a) * isle.r * s); } } } }
            // By a small thing there is less to do than by a great one.
            best.sort_by(|a, b| b.good.total_cmp(&a.good)); for (n, s) in best.into_iter().take(6).enumerate() { all.push(Spot { good: s.good + smooth(20.0, 180.0, isle.r) * 2.5 - n as f32 * 0.2, ..s }); }
        }
        if !strict || spread(l, sea, &all).len() >= 6 { break; }
    }
    let mut got = spread(l, sea, &all);
    // Open water, if land will not give six.
    let mut k = 0; while got.len() < 6 && k < 4000 { let a = k as f32 * 2.399_963; let at = vec2(a.cos(), a.sin()) * (40.0 + 14.0 * (k as f32).sqrt() * 1.05); k += 1; let h = l.world.probe(at.x + sea.mid.x, at.y + sea.mid.y).0; if h.h < -DEEP - 3.0 && !h.slab && got.iter().all(|g| g.0.distance(at) > 100.0) && clear(l, sea, at) { got.push((at, None)); } }
    while got.len() < 6 { let n = got.len() as f32; got.push((vec2(1000.0 + n * 60.0, 900.0), None)); }
    got.into_iter().map(|(at, i)| site(at, sea.mid, i.and_then(|i: usize| sea.isles.get(i)))).collect()
}
/// Looks over the whole berth, for a rock standing up in it.
fn clear(l: &Land, sea: &Sea, at: Vec2) -> bool { (-9i32..=9).all(|j| (-9i32..=9).all(|i| { let d = vec2(i as f32, j as f32) * 1.6; let p = at + sea.mid + d; d.length() > BERTH + 1.0 || { let s = l.world.probe(p.x, p.y).0; s.h < -DEEP - 0.3 && !s.slab } })) }
/// Six of them: the best by each name first, then the best of what is left that lie well apart.
fn spread(l: &Land, sea: &Sea, all: &[Spot]) -> Vec<(Vec2, Option<usize>)> {
    let mut order: Vec<&Spot> = all.iter().collect(); order.sort_by(|a, b| b.good.total_cmp(&a.good)); let mut out: Vec<(Vec2, Option<usize>)> = vec![];
    for (gap, again) in [(150.0, 0), (110.0, 1), (80.0, 2), (80.0, 6)] { for s in &order { if out.len() >= 6 { return out; } if out.iter().filter(|o| o.1 == Some(s.isle)).count() <= again && out.iter().all(|o| o.0.distance(s.at) > gap) && clear(l, sea, s.at) { out.push((s.at, Some(s.isle))); } } }
    out
}
fn site(at: Vec2, mid: Vec2, isle: Option<&Isle>) -> Site { let (name, about) = isle.map_or(("Open water", "Nothing in any direction but water, and the whole of it yours"), |i| (i.name, i.about)); Site { pos: vec3(at.x + mid.x, 0.0, at.y + mid.y), name: name.into(), about: about.into() } }
