//! What stands, grows and lies about, after terrain/place.ts and harvest.ts: every kind has its niche (the ground, height,
//! slope and distance from the shore it takes), gathers in clumps that are fixed in the world, and thins out towards the
//! edge of where it will grow. The big things are laid first and the small keep clear of them. Nothing here knows of digs.
use super::{Find, Land, Placed, field::*, hash::*, paint, plan::*, world::Post};
use crate::{ids::{FindKind, Scatter, SeaId}, math::TAU};
use glam::{Vec2, Vec3, vec2, vec3};

const SIDE: f32 = 64.0;
/// The ground is looked over once every so many metres; only what is laid asks for its own height.
const LOOK: usize = 16;
const STEP: f32 = SIDE / LOOK as f32;
struct Chunk<'a> { l: &'a Land, sea: &'a Sea, x0: f32, z0: f32, cx: i32, cz: i32, job: Job, look: Vec<Probe>, lo: f32, hi: f32, out: Vec<Placed>, taken: Vec<(Vec2, f32)> }
/// How far a chunk has been laid. The dice are fixed in the world, so it can be put down after any row of any grid and taken
/// up again: `row` counts them all in order, `done` are behind it, `left` is the work allowed before it stops, in spots looked at.
#[derive(Clone, Copy)]
struct Job { row: u32, done: u32, left: i32, halt: bool }
/// A chunk half laid, kept from one step to the next. `whole`: the small things too, not only what stands in the way.
pub struct Half { cx: i32, cz: i32, whole: bool, done: u32, look: Vec<Probe>, lo: f32, hi: f32, out: Vec<Placed>, taken: Vec<(Vec2, f32)> }
/// What has been laid ahead of being asked for, and what is being laid.
#[derive(Default)]
pub struct Ahead { half: Option<Half>, laid: Vec<((i32, i32), Vec<Placed>)>, at: Vec2 }
/// The most chunks of scatter kept; and the reach of what is made ready (metres): everything, and what stands in the way.
const KEPT: usize = 48;
const NEAR: f32 = 64.0;
const FAR: f32 = 112.0;
/// The work in one `tick`, in spots looked at (some 60 ns each), and what a spot that is laid and a first look cost.
const WORK: i32 = 6000;
const LAID: i32 = 24;
const LOOKED: i32 = 2500;
/// One spot looked at: the ground by rule, its height and how level it is, and its dice.
struct Spot { p: Vec3, ny: f32, pr: Probe, b: f32, c: f32 }
/// How well a value sits between two bounds: 1 well inside, 0 outside, soft for `edge` within.
fn niche(v: f32, lo: f32, hi: f32, edge: f32) -> f32 { c01((v - lo) / edge).min(c01((hi - v) / edge)) }

impl Chunk<'_> {
    fn new(l: &Land, cx: i32, cz: i32) -> Option<Chunk<'_>> {
        let (x0, z0) = (cx as f32 * SIDE, cz as f32 * SIDE); let (i, _) = l.world.which(x0 + SIDE * 0.5, z0 + SIDE * 0.5)?; let sea = l.world.sea(i);
        let mut look = Vec::with_capacity((LOOK + 1) * (LOOK + 1)); let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for j in 0..=LOOK { for i in 0..=LOOK { let p = l.world.probe(x0 + i as f32 * STEP, z0 + j as f32 * STEP).0; let h = if p.slab { p.h.max(p.top) } else { p.h }; lo = lo.min(p.h); hi = hi.max(h); look.push(p); } }
        Some(Chunk { l, sea, x0, z0, cx, cz, job: Job { row: 0, done: 0, left: i32::MAX, halt: false }, look, lo, hi, out: vec![], taken: vec![] })
    }
    /// Goes over a grid of `n` by `n` spots, each shaken about in its square. `want` says how likely a spot is from the rough look (and 0 is quick); `lay` puts the thing down.
    fn each(&mut self, salt: u32, n: i32, want: impl Fn(&Self, &Probe, f32, f32) -> f32, mut lay: impl FnMut(&mut Self, Spot, f32)) {
        let g = SIDE / n as f32; let s = self.sea.seed ^ salt.wrapping_mul(0x9E37_79B1);
        for j in 0..n {
            if self.job.halt { return; } self.job.row += 1; if self.job.row <= self.job.done { continue; } if self.job.left <= 0 { self.job.halt = true; return; } self.job.done = self.job.row; self.job.left -= n;
            for i in 0..n {
            let (gi, gj) = (self.cx * n + i, self.cz * n + j); let k = hash(gi, gj, s); let d = |sh: u32| (k >> sh & 0x3ff) as f32 / 1024.0;
            let (x, z) = (self.x0 + (i as f32 + 0.06 + 0.88 * d(0)) * g, self.z0 + (j as f32 + 0.06 + 0.88 * d(10)) * g); let a = d(20);
            let at = (((z - self.z0) / STEP + 0.5) as usize).min(LOOK) * (LOOK + 1) + (((x - self.x0) / STEP + 0.5) as usize).min(LOOK); let pr = self.look[at];
            let w = want(self, &pr, x - self.sea.mid.x, z - self.sea.mid.y); if a >= w { continue; } self.job.left -= LAID;
            let k2 = hash(gi, gj, s ^ 0x5bd1); let col = self.l.world.fresh(x, z); let floats = col.slab() && col.top > col.h; let (y, g) = if floats { (col.top, col.gt) } else { (col.h, col.gh) };
            let p = vec3(x, y, z); if self.l.cut(p - Vec3::Y * 0.15) < 0.25 { continue; }
            lay(self, Spot { p, ny: 1.0 / (1.0 + g.length_squared()).sqrt(), pr, b: (k2 & 0xffff) as f32 / 65536.0, c: (k2 >> 16) as f32 / 65536.0 }, w);
        } }
    }
    fn free(&self, p: Vec3, r: f32) -> bool { let q = vec2(p.x, p.z); self.taken.iter().all(|t| { let m = t.1 + r; t.0.distance_squared(q) > m * m }) }
    /// Puts one down: `room` it keeps from other things, `solid` and `tall` at scale 1, `sink` metres into the ground.
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, kind: Scatter, s: &Spot, scale: f32, room: f32, solid: f32, tall: f32, sink: f32, tint: Vec3) {
        if room > 0.0 { if !self.free(s.p, room * scale) { return; } self.taken.push((vec2(s.p.x, s.p.z), room * scale)); }
        self.out.push(Placed { kind, pos: s.p - Vec3::Y * sink, yaw: s.c * TAU, scale, tint, solid: solid * scale, tall: tall * scale });
    }
    /// A clump's noise, 0 to 1, for things that gather in patches about `size` metres across.
    fn clump(&self, x: f32, z: f32, size: f32, salt: u32) -> f32 { let k = 1.0 / size; smooth(-0.15, 0.45, vn(x * k, z * k, self.sea.seed + salt) * 0.75 + vn(x * k * 2.7, z * k * 2.7, self.sea.seed + salt + 1) * 0.35) }
}
/// A leaf's tint, gently round white: some yellower, some darker.
fn leaf(s: &Spot) -> Vec3 { let w = (s.b * 7.3).fract(); vec3(0.90 + 0.22 * w, 0.92 + 0.14 * s.b, 0.88 + 0.12 * (1.0 - w)) }
fn stone(sea: &Sea, pr: &Probe, b: f32) -> Vec3 {
    let v = 0.86 + 0.24 * b; match (sea.id, pr.stuff) { (_, Stuff::Lime) | (SeaId::Karst | SeaId::Drowned, _) => vec3(1.12, 1.10, 1.02) * v, (SeaId::Volcano | SeaId::Maelstrom, _) => vec3(0.56, 0.52, 0.52) * v, (SeaId::Ice | SeaId::Cathedral, _) => vec3(0.62, 0.62, 0.66) * v, (SeaId::Isles | SeaId::Glow, _) => vec3(1.06, 1.0, 0.92) * v, _ => Vec3::splat(0.95 * v) }
}
/// What one sea's land carries: the share of each tree (palm, broadleaf, pine, mangrove, dead, bamboo, cactus), then grass, shrubs, ferns, flowers.
struct Flora { palm: f32, broad: f32, pine: f32, mangrove: f32, dead: f32, bamboo: f32, cactus: f32, grass: f32, shrub: f32, fern: f32, flower: f32, high: f32 }
fn flora(id: SeaId) -> Flora {
    let f = |palm, broad, pine, mangrove, dead, bamboo, cactus, grass, shrub, fern, flower, high| Flora { palm, broad, pine, mangrove, dead, bamboo, cactus, grass, shrub, fern, flower, high };
    match id {
        SeaId::Isles | SeaId::Blue => f(1.0, 0.8, 0.0, 0.0, 0.02, 0.3, 0.25, 1.0, 0.8, 0.7, 0.7, 200.0),
        SeaId::Volcano => f(0.8, 0.9, 0.0, 0.0, 0.35, 0.2, 0.5, 0.9, 0.7, 0.9, 0.5, 120.0),
        SeaId::Mangrove => f(0.5, 1.0, 0.0, 1.0, 0.06, 0.5, 0.0, 0.8, 0.8, 1.0, 0.3, 200.0),
        SeaId::Lake => f(0.0, 0.25, 1.0, 0.0, 0.05, 0.0, 0.0, 1.0, 0.5, 0.5, 0.9, 84.0),
        SeaId::Kelp | SeaId::HighSeas => f(0.0, 0.04, 0.7, 0.0, 0.10, 0.0, 0.0, 1.0, 0.45, 0.4, 0.5, 200.0),
        SeaId::Karst => f(0.7, 0.9, 0.0, 0.0, 0.03, 0.7, 0.0, 0.8, 1.0, 1.0, 0.4, 200.0),
        SeaId::Glow => f(0.5, 0.0, 0.0, 0.0, 0.05, 0.0, 0.0, 0.8, 0.4, 0.1, 0.8, 200.0),
        SeaId::Drift => f(1.0, 0.6, 0.0, 0.0, 0.04, 0.3, 0.0, 1.0, 0.8, 1.0, 1.0, 200.0),
        SeaId::Graveyard => f(0.0, 0.0, 0.0, 0.25, 0.8, 0.0, 0.0, 0.7, 0.3, 0.1, 0.0, 200.0),
        SeaId::Drowned => f(0.8, 0.7, 0.0, 0.0, 0.05, 0.3, 0.0, 0.9, 0.9, 0.9, 0.5, 200.0),
        SeaId::Maelstrom => f(0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.25, 0.0, 0.0, 0.0, 60.0),
        SeaId::Ice | SeaId::Cathedral => f(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.12, 0.0, 0.0, 0.0, 30.0),
    }
}
/// The height of what a thing would stand on, by the rough look.
fn top(p: &Probe) -> f32 { if p.slab { p.h.max(p.top) } else { p.h } }
fn icy(p: &Probe) -> bool { p.stuff == Stuff::Ice }
/// How much a landmark keeps clear round it (metres).
fn berth(k: Scatter) -> f32 { use Scatter::*; match k { Lighthouse => 7.0, Camp => 6.0, Column | BrokenColumn | Statue | StandingStone => 2.5, Temple => 20.0, Colossus => 10.0, LinerBow => 30.0, HulkBow | HulkMid | MastWreck | Barge => 15.0, _ => 14.0 } }
/// The circles that stand for a landmark: along it, out to its side, radius, height.
fn bulk(k: Scatter) -> Vec<(f32, f32, f32, f32)> {
    use Scatter::*; let row = |from: f32, n: i32, gap: f32, r: f32, h: f32| (0..n).map(|i| (from + i as f32 * gap, 0.0, r, h)).collect::<Vec<_>>();
    match k {
        Lighthouse => vec![(0.0, 0.0, 3.2, 31.0)], Column => vec![(0.0, 0.0, 0.9, 11.0)], BrokenColumn => vec![(0.0, 0.0, 0.9, 4.0)], Statue => vec![(0.0, 0.0, 1.3, 6.0)], StandingStone => vec![(0.0, 0.0, 0.7, 5.4)], Colossus => vec![(0.0, 0.0, 6.5, 44.0)],
        Temple => { let mut v = vec![]; for i in 0..8 { for s in [-9.0f32, 9.0] { v.push((-15.75 + i as f32 * 4.5, s, 0.9, 9.0)); } } for s in [-4.5, 0.0, 4.5] { v.push((-15.75, s, 0.9, 9.0)); } v }
        HulkBow | HulkMid => row(-10.0, 5, 5.0, 3.6, 10.0), LinerBow => row(-24.0, 7, 8.0, 6.0, 26.0), MastWreck => row(-12.0, 7, 4.0, 3.0, 7.0), Barge => row(-11.0, 6, 4.4, 3.6, 4.0),
        IceSpire => vec![(0.0, 0.0, 8.0, 36.0)], IceArch => vec![(0.0, -18.5, 5.0, 18.0), (0.0, 18.5, 5.0, 18.0)],
        _ => vec![],
    }
}
/// The landmarks whose own place is within `m` metres of a chunk, with where they stand.
fn marks(l: &Land, sea: &Sea, x0: f32, z0: f32, m: f32) -> Vec<(usize, Mark, Vec3)> {
    sea.marks.iter().enumerate().filter_map(|(k, a)| { let (x, z) = (a.x + sea.mid.x, a.z + sea.mid.y); (x >= x0 - m && x < x0 + SIDE + m && z >= z0 - m && z < z0 + SIDE + m).then(|| (k, *a, vec3(x, a.y.unwrap_or_else(|| l.world.fresh(x, z).high()), z))) }).collect()
}

/// The big things: landmarks, trees, boulders and sea rocks. What a body runs into is all among these.
fn big(c: &mut Chunk) {
    use Scatter::*; let sea = c.sea; let f = flora(sea.id); let warm = sea.dial.warm;
    if c.job.done == 0 { for (_, m, p) in marks(c.l, sea, c.x0, c.z0, 32.0) {
        c.taken.push((vec2(p.x, p.z), berth(m.kind) * m.scale)); if p.x < c.x0 || p.x >= c.x0 + SIDE || p.z < c.z0 || p.z >= c.z0 + SIDE { continue; }
        let b = bulk(m.kind); let (solid, tall) = b.first().map_or((0.0, 3.0), |b| (b.2, b.3)); c.out.push(Placed { kind: m.kind, pos: p, yaw: m.yaw, scale: m.scale, tint: Vec3::ONE, solid: solid * m.scale, tall: tall * m.scale });
    } }
    if c.hi > 0.3 {
        if f.mangrove > 0.0 { c.each(1, 15, |c, p, x, z| if icy(p) { 0.0 } else { niche(top(p), -1.1, 1.7, 0.5) * (0.15 + 0.85 * c.clump(x, z, 34.0, 401)) * 0.85 * f.mangrove }, |c, s, w| if s.p.y > -1.2 && s.p.y < 1.8 && s.ny > 0.9 { let k = 0.7 + 0.5 * s.b * (0.5 + 0.5 * w); c.put(Mangrove, &s, k, 1.6, 0.35, 6.0, 0.1, leaf(&s)); }); }
        // Palms along the strand and into the edge of the wood, leaning over the water where they are nearest to it.
        if f.palm > 0.0 { c.each(2, 13, |c, p, x, z| if icy(p) { 0.0 } else { niche(top(p), 1.2, 24.0, 0.8) * niche(p.e, 3.0, 70.0 + 60.0 * (1.0 - warm), 6.0).max(0.12 * (p.slab as u8 as f32)) * (0.10 + 0.90 * c.clump(x, z, 26.0, 403)) * 0.62 * f.palm }, |c, s, w| if s.p.y > 1.0 && s.ny > 0.84 { let k = 0.72 + 0.42 * s.b * (0.4 + 0.6 * w.min(1.0)); c.put(PalmTree, &s, k, 1.9, 0.26, 8.5, 0.15, leaf(&s)); }); }
        if f.bamboo > 0.0 { c.each(3, 20, |c, p, x, z| niche(top(p), 2.5, 60.0, 2.0) * niche(p.e, 12.0, 1e4, 8.0) * smooth(0.8, 1.0, c.clump(x, z, 30.0, 405)) * 0.5 * f.bamboo, |c, s, _| if s.ny > 0.78 && !icy(&s.pr) { c.put(Bamboo, &s, 0.8 + 0.4 * s.b, 1.2, 0.6, 7.0, 0.1, leaf(&s)); }); }
        let high = f.high;
        if f.broad > 0.0 { c.each(4, 13, |_, p, x, z| if p.stuff == Stuff::Crater || (p.stuff == Stuff::Lava && p.much > 0.4) { 0.0 } else { niche(top(p), 2.2, high, 1.5) * niche(p.e.max(p.much * 20.0 * (p.stuff == Stuff::Lime) as u8 as f32), 11.0, 1e4, 10.0) * (0.04 + 0.96 * paint::grove(sea, x, z)) * 0.74 * f.broad }, |c, s, w| if s.ny > 0.74 && s.p.y > 1.2 { let k = 0.62 + 0.6 * s.b * (0.4 + 0.6 * w.min(1.0)); c.put(Broadleaf, &s, k, 2.3, 0.42, 8.5, 0.2, leaf(&s)); }); }
        if f.pine > 0.0 { c.each(5, 15, |_, p, x, z| { let y = top(p); niche(y, 2.0, high + 12.0, 2.0) * niche(p.e, 7.0, 1e4, 8.0) * (0.05 + 0.95 * paint::grove(sea, x, z)) * 0.8 * f.pine }, |c, s, w| if s.ny > 0.70 && s.p.y > 1.2 { let k = (0.55 + 0.6 * s.b * (0.4 + 0.6 * w.min(1.0))) * if s.p.y > high - 14.0 { 0.65 } else { 1.0 }; c.put(Pine, &s, k, 1.8, 0.34, 12.0, 0.2, leaf(&s)); }); }
        if f.dead > 0.0 { c.each(6, 9, |c, p, x, z| if icy(p) { 0.0 } else { niche(top(p), 0.8, if sea.id == SeaId::Volcano { 165.0 } else { high }, 1.0) * niche(p.e, 4.0, 1e4, 4.0) * (0.15 + 0.85 * c.clump(x, z, 45.0, 407)) * 0.5 * f.dead * if sea.id == SeaId::Volcano { smooth(60.0, 110.0, top(p)) } else { 1.0 } }, |c, s, _| if s.ny > 0.75 { c.put(DeadTree, &s, 0.7 + 0.5 * s.b, 1.4, 0.28, 5.5, 0.15, Vec3::splat(0.9 + 0.15 * s.b)); }); }
        if f.cactus > 0.0 { c.each(7, 10, |c, p, x, z| { let dry = if p.stuff == Stuff::Crater { 0.5 } else { 1.0 - paint::grove(sea, x, z) }; niche(top(p), 3.0, 90.0, 2.0) * niche(p.e, 8.0, 1e4, 6.0) * smooth(0.6, 1.0, c.clump(x, z, 50.0, 409)) * dry * 0.4 * f.cactus }, |c, s, _| if s.ny > 0.8 { c.put(Cactus, &s, 0.7 + 0.6 * s.b, 1.0, 0.3, 2.4, 0.05, leaf(&s)); }); }
        // The old stones about the ice: shards thrown up by the pressure, blocks calved from the walls.
        if warm < 0.1 {
            c.each(8, 11, |c, p, x, z| if icy(p) { niche(top(p), 0.5, 60.0, 0.5) * smooth(0.5, 1.0, c.clump(x, z, 30.0, 411)) * 0.4 } else { 0.0 }, |c, s, _| if s.ny > 0.8 { c.put(IceShard, &s, 0.4 + 0.8 * s.b * s.b, 1.2, 0.7, 2.8, 0.2, Vec3::ONE); });
            c.each(9, 11, |c, p, x, z| if icy(p) || top(p) > 0.0 { niche(top(p), 0.4, 60.0, 0.5) * (0.06 + 0.6 * smooth(0.6, 1.0, c.clump(x, z, 40.0, 413))) * 0.4 } else { 0.0 }, |c, s, _| if s.ny > 0.8 { c.put(IceBlock, &s, 0.5 + 0.9 * s.b * s.b, 1.2, 0.95, 1.7, 0.2, Vec3::ONE); });
        }
        if matches!(sea.id, SeaId::Volcano | SeaId::Maelstrom) { c.each(10, 10, |c, p, x, z| niche(top(p), -3.0, 60.0, 1.0) * niche(p.e, -14.0, 30.0, 5.0) * (0.06 + 0.94 * smooth(0.6, 1.0, c.clump(x, z, 36.0, 415))) * 0.5, |c, s, _| if s.ny > 0.72 { c.put(Basalt, &s, 0.7 + 0.9 * s.b, 1.9, 1.5, 3.0, 0.4, Vec3::splat(0.85 + 0.2 * s.b)); }); }
    }
    // Boulders at the feet of cliffs, down the steep ground and scattered over the bed beside it.
    c.each(11, 14, |c, p, x, z| if icy(p) || (p.slab && p.top > 0.0) { 0.0 } else { let y = top(p); let near = smooth(-60.0, -6.0, p.e).max(0.10); (0.05 + 0.5 * smooth(0.55, 1.0, c.clump(x, z, 24.0, 417)) + 0.4 * p.cliff * niche(p.e, -22.0, 16.0, 8.0)) * near * niche(y, -70.0, 300.0, 20.0) * 0.6 }, |c, s, _| if s.ny > 0.62 {
        let k = 0.35 + 1.9 * s.b * s.b * s.b; let t = stone(sea, &s.pr, (s.c * 5.0).fract()) * if s.p.y < -0.5 { vec3(0.72, 0.80, 0.68) } else { Vec3::ONE }; c.put(Boulder, &s, k, 0.9, 0.78, 1.0, 0.1 * k, t);
    });
    // Rocks awash off the points.
    if c.hi > -3.0 && c.lo < 1.0 { c.each(12, 7, |c, p, x, z| if p.slab || icy(p) { 0.0 } else { niche(p.h, -4.5, 0.6, 0.8) * (0.05 + 0.95 * p.cliff) * (0.2 + 0.8 * c.clump(x, z, 40.0, 419)) * 0.55 * if matches!(sea.id, SeaId::Mangrove | SeaId::Drowned) { 0.1 } else { 1.0 } }, |c, s, _| if s.p.y < 0.6 { let t = stone(sea, &s.pr, s.c); c.put(SeaRock, &s, 0.6 + 0.9 * s.b * s.b, 3.0, 2.0, 3.4, 0.3, t); }); }
    // Smokers on the deep floor, in fields.
    if c.lo < -38.0 { let k = match sea.id { SeaId::Volcano | SeaId::Maelstrom => 1.0, SeaId::HighSeas | SeaId::Blue | SeaId::Drift => 0.55, SeaId::Ice => 0.3, _ => 0.0 }; if k > 0.0 { c.each(13, 8, |c, p, x, z| niche(p.h, -400.0, -38.0, 5.0) * smooth(0.97, 1.0, c.clump(x, z, 110.0, 421)) * 0.45 * k, |c, s, _| if s.ny > 0.8 && s.p.y < -38.0 { c.put(Vent, &s, 0.7 + 0.8 * s.b, 1.6, 0.8, 3.5, 0.1, Vec3::ONE); }); } }
}
/// The small things, round the big ones.
fn small(c: &mut Chunk) {
    use Scatter::*; let sea = c.sea; let f = flora(sea.id); let warm = sea.dial.warm; let high = f.high;
    if c.hi > 0.3 {
        c.each(21, 19, |_, p, x, z| if icy(p) || p.stuff == Stuff::Crater { 0.0 } else { let g = paint::grove(sea, x, z); niche(top(p), 1.8, high, 1.0) * niche(p.e.max(p.much * 14.0), 8.0, 1e4, 8.0) * (0.10 + 0.5 * g * (1.2 - g)) * f.shrub }, |c, s, _| if s.ny > 0.66 && s.p.y > 0.9 { c.put(Shrub, &s, 0.7 + 0.9 * s.b, 0.5, 0.0, 1.2, 0.05, leaf(&s)); });
        c.each(22, 26, |_, p, x, z| if icy(p) || p.stuff == Stuff::Crater { 0.0 } else { niche(top(p), 2.2, high, 1.0) * niche(p.e.max(p.much * 16.0), 12.0, 1e4, 8.0) * paint::grove(sea, x, z) * 0.45 * f.fern }, |c, s, _| if s.ny > 0.66 && s.p.y > 0.9 { c.put(Fern, &s, 0.7 + 0.6 * s.b, 0.0, 0.0, 0.7, 0.02, leaf(&s)); });
        c.each(23, 18, |c, p, x, z| if icy(p) || p.stuff == Stuff::Crater { 0.0 } else { niche(top(p), 2.0, high, 1.0) * niche(p.e, 9.0, 1e4, 8.0) * smooth(0.65, 1.0, c.clump(x, z, 19.0, 423)) * (1.0 - 0.7 * paint::grove(sea, x, z)) * 0.65 * f.flower }, |c, s, _| if s.ny > 0.82 && s.p.y > 0.9 { c.put(FlowerPatch, &s, 0.8 + 0.5 * s.b, 0.0, 0.0, 0.4, 0.02, Vec3::splat(0.94 + 0.1 * s.b)); });
        // Grass: a thin marram along the back of the beach, thick in the clearings, thinner under the trees and up the rock.
        c.each(24, 42, |c, p, x, z| if icy(p) || p.stuff == Stuff::Crater { 0.0 } else { let y = top(p); let dune = niche(p.e, p.beach * 0.5, p.beach * 1.5, 4.0) * 0.35 * c.clump(x, z, 9.0, 425); let land = niche(p.e.max(p.much * 16.0 * (y > 5.0) as u8 as f32), p.beach * 0.95, 1e4, 5.0) * (1.0 - 0.5 * paint::grove(sea, x, z)) * (0.35 + 0.65 * c.clump(x, z, 8.0, 427)); niche(y, 1.0, high, 0.7) * dune.max(land) * 0.82 * f.grass }, |c, s, _| if s.ny > 0.72 && s.p.y > 0.9 {
            let w = leaf(&s); c.put(Grass, &s, 0.85 + 0.75 * s.b, 0.0, 0.0, 0.5, 0.02, if s.pr.e < s.pr.beach { vec3(1.2, 1.12, 0.9) * w } else { w });
        });
        if f.palm + f.pine + f.mangrove > 0.0 { c.each(25, 8, |c, p, x, z| niche(p.h, 0.5, 3.4, 0.4) * niche(p.e, 1.0, 26.0, 3.0) * (0.1 + 0.9 * c.clump(x, z, 40.0, 429)) * 0.4, |c, s, _| if s.ny > 0.9 && !icy(&s.pr) { c.put(Driftwood, &s, 0.7 + 0.7 * s.b, 0.8, 0.0, 0.5, 0.05, Vec3::splat(0.9 + 0.2 * s.b)); }); }
    }
    if c.hi > -1.4 && c.lo < 1.4 {
        let kind = |b: f32| if b < 0.5 { Mussels } else { Barnacles };
        c.each(26, 20, |_, p, _, _| if p.slab || icy(p) { 0.0 } else { niche(p.h, -2.6, 2.0, 0.6) * smooth(0.3, 0.8, p.cliff) * 0.5 }, |c, s, _| if s.p.y > -1.6 && s.p.y < 1.1 && s.ny > 0.6 { c.put(kind(s.b), &s, 0.7 + 0.7 * s.c, 0.0, 0.0, 0.2, 0.03, Vec3::ONE); });
    }
    c.each(27, 15, |c, p, x, z| if icy(p) || (p.slab && p.top > 0.0) { 0.0 } else { let y = p.h; let shore = niche(y, -6.0, 4.0, 2.0) * 0.45; (shore + 0.10 * smooth(-60.0, -20.0, y) + 0.2 * p.cliff * smooth(-30.0, 0.0, p.e)) * (0.1 + 0.9 * c.clump(x, z, 13.0, 431)) }, |c, s, _| if s.ny > 0.75 { let t = stone(sea, &s.pr, s.b) * if s.p.y < -0.3 { vec3(0.8, 0.86, 0.76) } else { Vec3::ONE }; c.put(Pebbles, &s, 0.7 + 0.8 * s.b, 0.0, 0.0, 0.2, 0.02, t); });
    if c.lo < -0.8 && c.hi > -60.0 {
        // The reef, thick: antlers and plates high up in the light, domes between, fans and sponges down the wall.
        if warm > 0.6 && c.look.iter().any(|p| p.reef > 0.1) {
            let on = |p: &Probe, lo: f32, hi: f32| if p.slab { 0.0 } else { smooth(0.12, 0.55, p.reef) * niche(p.h, lo, hi, 1.6) };
            let live = |s: &Spot| vec3(0.82 + 0.36 * s.b, 0.82 + 0.32 * (s.b * 3.7).fract(), 0.82 + 0.36 * (s.b * 9.1).fract());
            c.each(31, 12, |c, p, x, z| on(p, -20.0, -2.0) * (0.15 + 0.85 * c.clump(x, z, 15.0, 433)) * 0.6, |c, s, _| if s.p.y < -1.7 && s.ny > 0.7 { let k = (0.6 + 0.9 * s.b).min((-s.p.y - 0.5) / 1.2); c.put(TableCoral, &s, k, 0.95, 0.0, 1.0, 0.05, live(&s)); });
            c.each(32, 24, |c, p, x, z| on(p, -15.0, -1.2) * (0.12 + 0.88 * c.clump(x, z, 11.0, 435)) * 0.62, |c, s, _| if s.p.y < -1.2 && s.ny > 0.6 { let k = (0.6 + 0.7 * s.b).min((-s.p.y - 0.3) / 0.9); c.put(Staghorn, &s, k, 0.4, 0.0, 0.8, 0.04, live(&s)); });
            c.each(33, 16, |c, p, x, z| on(p, -24.0, -1.2) * (0.25 + 0.75 * c.clump(x, z, 12.0, 437)) * 0.45, |c, s, _| if s.p.y < -1.2 && s.ny > 0.6 { let k = (0.5 + 1.1 * s.b * s.b).min((-s.p.y - 0.3) / 0.8); c.put(BrainCoral, &s, k, 0.55, 0.0, 0.8, 0.05, live(&s)); });
            c.each(34, 16, |c, p, x, z| on(p, -36.0, -3.5) * (0.2 + 0.8 * c.clump(x, z, 14.0, 439)) * 0.42, |c, s, _| if s.p.y < -3.2 { c.put(FanCoral, &s, 0.7 + 0.8 * s.b, 0.3, 0.0, 1.3, 0.04, live(&s)); });
            c.each(35, 14, |c, p, x, z| on(p, -45.0, -4.0) * (0.15 + 0.85 * c.clump(x, z, 14.0, 441)) * 0.42, |c, s, _| if s.p.y < -3.5 { c.put(TubeSponge, &s, 0.7 + 0.8 * s.b, 0.3, 0.0, 1.0, 0.04, live(&s)); });
        }
        c.each(36, 13, |c, p, x, z| if p.slab { 0.0 } else { niche(p.h, -30.0, -1.4, 1.0) * smooth(0.25, 0.7, p.reef.max(p.cliff * smooth(-40.0, -4.0, p.e) * (warm < 0.6) as u8 as f32)) * (0.1 + 0.9 * c.clump(x, z, 10.0, 443)) * 0.3 }, |c, s, _| if s.p.y < -1.3 { c.put(Anemone, &s, 0.7 + 0.8 * s.b, 0.2, 0.0, 0.4, 0.02, Vec3::splat(0.95 + 0.1 * s.b)); });
        let weeds = match sea.id { SeaId::Isles | SeaId::Karst | SeaId::Mangrove | SeaId::Graveyard | SeaId::Drowned => 1.0, SeaId::Glow => 0.8, SeaId::Kelp | SeaId::Lake => 0.5, _ => 0.0 };
        if weeds > 0.0 { c.each(37, 34, |_, p, x, z| if p.slab { 0.0 } else { niche(p.h, -17.0, -1.2, 1.5) * paint::meadow(sea, x, z) * (1.0 - smooth(0.1, 0.4, p.reef)) * 0.62 * weeds }, |c, s, _| if s.p.y < -1.1 && s.ny > 0.85 { c.put(Seagrass, &s, 0.8 + 0.8 * s.b, 0.0, 0.0, 0.8, 0.02, leaf(&s)); }); }
    }
    // Kelp: forests that reach from the floor to the light, with lanes through them.
    let k = match sea.id { SeaId::Kelp => 1.0, SeaId::HighSeas => 0.8, SeaId::Graveyard => 0.45, SeaId::Lake => 0.2, SeaId::Maelstrom => 0.3, SeaId::Drift => 0.25, _ => 0.0 };
    if k > 0.0 && c.lo < -4.0 && c.hi > -38.0 { c.each(38, 18, |c, p, x, z| if p.slab { 0.0 } else { niche(p.h, -36.0, -4.5, 3.0) * smooth(0.25, 0.75, c.clump(x, z, 48.0, 445)) * 0.75 * k }, |c, s, _| if s.p.y < -4.5 && s.ny > 0.62 {
        // As tall as the water is deep, whichever of its models the view will take for it (view/grow.rs picks by the same numbers).
        let tall = [8.0f32, 10.5, 12.5, 15.0][(crate::noise::hash2(c.out.len() as i32, c.cx ^ c.cz.rotate_left(12), KelpPlant as u32) % 4) as usize];
        let k = ((-s.p.y * (0.82 + 0.16 * s.b)) / tall).min(2.3); if c.free(s.p, 0.4) { c.put(KelpPlant, &s, k, 0.0, 0.0, tall, 0.05, leaf(&s)); }
    }); }
}
pub fn scatter(l: &Land, cx: i32, cz: i32) -> Vec<Placed> {
    if let Some(a) = l.world.ahead().laid.iter().find(|a| a.0 == (cx, cz)) { return a.1.clone(); }
    let Some(mut c) = Chunk::new(l, cx, cz) else { return vec![]; }; big(&mut c); small(&mut c); c.out
}
/// Goes over a chunk's growth where it lies ready, each with its place in the list; false if it is not laid yet.
pub fn laid_each(l: &Land, cx: i32, cz: i32, mut f: impl FnMut(usize, &Placed)) -> bool {
    let a = l.world.ahead(); let Some(k) = a.laid.iter().find(|k| k.0 == (cx, cz)) else { return false }; for (n, p) in k.1.iter().enumerate() { f(n, p); } true
}
/// How far a chunk is from a point on the map (metres; 0 within it).
fn off(cx: i32, cz: i32, p: Vec2) -> f32 { let o = vec2(cx as f32, cz as f32) * SIDE; (p - p.clamp(o, o + SIDE)).length() }
/// Lays a little of what will soon be asked for, the nearest first: the same amount of work whatever the machine.
pub fn tick(l: &Land, p: Vec2) {
    // The half-done chunk is taken out while it is worked on, so nobody waits for it.
    let (half, next) = {
        let mut a = l.world.ahead(); a.at = p; let half = a.half.take().filter(|h| off(h.cx, h.cz, p) < if h.whole { NEAR } else { FAR } + 32.0);
        if half.is_some() { (half, None) } else {
            let g = |v: f32| fl(v / SIDE); let mut best: Option<(f32, i32, i32, bool)> = None;
            for cz in g(p.y - FAR)..=g(p.y + FAR) { for cx in g(p.x - FAR)..=g(p.x + FAR) {
                let d = off(cx, cz, p); let whole = d < NEAR && !a.laid.iter().any(|k| k.0 == (cx, cz)); if d < FAR && (whole || !l.world.known(cx, cz)) && best.is_none_or(|b| d < b.0) { best = Some((d, cx, cz, whole)); }
            } }
            (None, best)
        }
    };
    let (mut c, whole) = match (half, next) {
        (Some(h), _) => { let Some((i, _)) = l.world.which((h.cx as f32 + 0.5) * SIDE, (h.cz as f32 + 0.5) * SIDE) else { return }; (Chunk { l, sea: l.world.sea(i), x0: h.cx as f32 * SIDE, z0: h.cz as f32 * SIDE, cx: h.cx, cz: h.cz, job: Job { row: 0, done: h.done, left: WORK, halt: false }, look: h.look, lo: h.lo, hi: h.hi, out: h.out, taken: h.taken }, h.whole) }
        (_, Some((_, cx, cz, whole))) => { let Some(mut c) = Chunk::new(l, cx, cz) else { l.world.posts(cx, cz, Vec::new); if whole { l.world.ahead().keep((cx, cz), vec![]); } return }; c.job.left = WORK - LOOKED; (c, whole) }
        _ => return,
    };
    big(&mut c); if !c.job.halt { l.world.posts(c.cx, c.cz, || posts(&c.out)); if whole { small(&mut c); } }
    let mut a = l.world.ahead();
    if c.job.halt { a.half = Some(Half { cx: c.cx, cz: c.cz, whole, done: c.job.done, look: c.look, lo: c.lo, hi: c.hi, out: c.out, taken: c.taken }); } else if whole { a.keep((c.cx, c.cz), c.out); }
}
impl Ahead {
    /// Keeps a chunk's scatter, and lets the farthest go when there are too many.
    fn keep(&mut self, k: (i32, i32), v: Vec<Placed>) {
        if self.laid.iter().any(|a| a.0 == k) { return; } self.laid.push((k, v)); if self.laid.len() <= KEPT { return; }
        let at = self.at; let far = |a: &((i32, i32), Vec<Placed>)| off(a.0.0, a.0.1, at); if let Some(i) = (0..self.laid.len()).max_by(|&a, &b| far(&self.laid[a]).total_cmp(&far(&self.laid[b]))) { self.laid.swap_remove(i); }
    }
}
/// Whether a landmark has its place on a chunk.
pub fn landmark(l: &Land, cx: i32, cz: i32) -> bool {
    let (x0, z0) = (cx as f32 * SIDE, cz as f32 * SIDE); l.world.which(x0 + SIDE * 0.5, z0 + SIDE * 0.5).is_some_and(|(i, _)| { let s = l.world.sea(i); s.marks.iter().any(|a| { let (x, z) = (a.x + s.mid.x, a.z + s.mid.y); x >= x0 && x < x0 + SIDE && z >= z0 && z < z0 + SIDE }) })
}
/// What of it stands in the way.
pub fn standing(l: &Land, cx: i32, cz: i32) -> Vec<Post> {
    let Some(mut c) = Chunk::new(l, cx, cz) else { return vec![]; }; big(&mut c); posts(&c.out)
}
fn posts(all: &[Placed]) -> Vec<Post> {
    let mut out = vec![]; for (n, p) in all.iter().enumerate() { let b = bulk(p.kind); if b.is_empty() || p.kind == Scatter::StandingStone { if p.solid > 0.0 { out.push((p.pos, p.solid, p.tall, n as u32)); } } else { let (s, co) = p.yaw.sin_cos(); for (a, w, r, h) in b { out.push((p.pos + vec3(a * co - w * s, 0.0, a * s + w * co) * p.scale, r * p.scale, h * p.scale, n as u32)); } } }
    out
}

/// What there is to take, as it was before any of it was.
pub fn finds(l: &Land, cx: i32, cz: i32) -> Vec<Find> {
    use FindKind as K; let l = &l.bare(); let Some(c) = Chunk::new(l, cx, cz) else { return vec![]; }; let sea = c.sea; let warm = sea.dial.warm; let mut out: Vec<Find> = vec![];
    let key = mixseed(((cx as u32 as u64) << 32) | cz as u32 as u64, sea.seed as u64); let inside = |p: Vec3| p.x >= c.x0 && p.x < c.x0 + SIDE && p.z >= c.z0 && p.z < c.z0 + SIDE;
    let put = |out: &mut Vec<Find>, tag: u64, kind: K, pos: Vec3, yaw: f32, afloat: bool| out.push(Find { id: mixseed(key, tag * 64 + kind.n() as u64), kind, pos, yaw, afloat });
    let wreck = matches!(sea.id, SeaId::Graveyard); let fire = matches!(sea.id, SeaId::Volcano | SeaId::Maelstrom);
    const M: i32 = 9; let g = SIDE / M as f32;
    for j in 0..M { for i in 0..M {
        let (gi, gj) = (cx * M + i, cz * M + j); let d = |s: u32| unit(gi, gj, sea.seed + 900 + s); let (x, z) = (c.x0 + (i as f32 + 0.1 + 0.8 * d(0)) * g, c.z0 + (j as f32 + 0.1 + 0.8 * d(1)) * g);
        let at = ((((z - c.z0) / STEP + 0.5) as usize).min(LOOK)) * (LOOK + 1) + (((x - c.x0) / STEP + 0.5) as usize).min(LOOK); let pr = &c.look[at]; let (lx, lz) = (x - sea.mid.x, z - sea.mid.y);
        let (pick, roll, yaw) = (d(2), d(3), d(4) * TAU); let col = l.world.fresh(x, z); let floats = col.slab(); let y = col.high(); let p = vec3(x, y, z); let ny = 1.0 / (1.0 + if floats { col.gt } else { col.gh }.length_squared()).sqrt(); let tag = (j * M + i) as u64;
        if l.cut(p - Vec3::Y * 0.15) < 0.25 { continue; }
        // Between the list's kinds by their shares; past them all, nothing.
        let from = |list: &[(K, f32)]| { let mut s = 0.0; list.iter().find(|k| { s += k.1; pick < s }).map(|k| k.0) };
        let kind = if y > 0.15 {
            if ny < 0.8 { None }
            else if pr.stuff == Stuff::Ice { if roll < 0.05 { from(&[(K::Crate, 0.3), (K::ScrapPlate, 0.3), (K::Drum, 0.2), (K::Page, 0.06)]) } else { None } }
            else if y < 2.3 && pr.e < 34.0 { if roll < 0.72 { from(&[(K::Driftwood, 0.42), (K::Shells, 0.24), (K::ScrapPlate, if wreck { 0.16 } else { 0.07 }), (K::Stone, 0.07), (K::Bottle, 0.03), (K::Trash, 0.05), (K::Drum, 0.025), (K::Crate, 0.04)]) } else { None } }
            else if roll < 0.30 { let w = paint::grove(sea, lx, lz); from(&[(K::Stone, 0.26 + 0.3 * pr.much), (K::Fruit, if warm > 0.6 { 0.12 + 0.3 * w } else { 0.10 * w }), (K::Driftwood, 0.22 * w)]) } else { None }
        } else if y < -0.8 && !floats {
            if pr.reef > 0.3 && y > -30.0 { if roll < 0.55 { from(&[(K::Shells, 0.40), (K::Oyster, 0.36), (K::Stone, 0.06), (K::ScrapPlate, 0.04)]) } else { None } }
            else if y > -26.0 { let weed = if warm > 0.6 { paint::meadow(sea, lx, lz) } else { c.clump(lx, lz, 48.0, 445) }; if roll < 0.34 { from(&[(K::Kelp, 0.42 * weed), (K::Shells, 0.22), (K::Oyster, if warm > 0.6 { 0.10 } else { 0.03 }), (K::OreNodule, if fire { 0.20 } else { 0.07 }), (K::Stone, 0.07), (K::ScrapPlate, if wreck { 0.18 } else { 0.06 })]) } else { None } }
            else if roll < 0.16 { from(&[(K::OreNodule, if fire || warm < 0.6 { 0.55 } else { 0.34 }), (K::ScrapPlate, 0.12), (K::Stone, 0.10), (K::Shells, 0.08), (K::Trash, 0.04)]) } else { None }
        } else { None };
        if let Some(k) = kind { put(&mut out, tag, k, p, yaw, false); }
        // Afloat: a piece or so to every few chunks, thicker along the windward side of land.
        if y < -2.5 && !floats && pick > 0.5 && roll > 0.993 - 0.012 * smooth(-160.0, -20.0, pr.e) - if wreck { 0.01 } else { 0.0 } { let q = d(5); let k = if q < 0.46 { K::Driftwood } else if q < 0.62 { K::Crate } else if q < 0.74 { K::Drum } else if q < 0.84 { K::Bottle } else if q < 0.94 { K::Trash } else { K::ScrapPlate }; put(&mut out, 100 + tag, k, vec3(x, 0.0, z), yaw, true); }
    } }
    // What spilled from the wrecks, what was left at the camps and laid in the temple.
    for (n, m, at) in marks(l, sea, c.x0, c.z0, 40.0) {
        use Scatter::*; let list: &[K] = match m.kind { HulkBow | HulkMid | MastWreck | Barge => &[K::ScrapPlate, K::Crate, K::ScrapPlate, K::Drum, K::Driftwood, K::ScrapPlate, K::Cache, K::ScrapPlate, K::Crate], LinerBow => &[K::ScrapPlate, K::Crate, K::ScrapPlate, K::Drum, K::ScrapPlate, K::Cache, K::ScrapPlate, K::Crate, K::ScrapPlate, K::Drum, K::Page, K::ScrapPlate, K::Cache], Camp => &[K::Page, K::Crate, K::Drum], Lighthouse => &[K::Page, K::Crate], Temple => &[K::Cache, K::Page, K::Cache, K::Oyster], Colossus => &[K::Cache, K::Oyster], _ => &[] };
        let (near, far) = (berth(m.kind) * 0.62, berth(m.kind) * 1.15);
        for (k, kind) in list.iter().enumerate() {
            let d = |s: u32| unit(n as i32, k as i32, sea.seed + 950 + s); let a = (k as f32 + d(0)) / list.len() as f32 * TAU; let r = mix(near, far, d(1)); let (x, z) = (at.x + a.cos() * r, at.z + a.sin() * r); let y = l.world.fresh(x, z).high(); let p = vec3(x, y, z); if inside(p) { put(&mut out, 1000 + n as u64 * 32 + k as u64, *kind, p, d(2) * TAU, false); }
        }
    }
    // The caves: something put by at the far end of each, and what has washed in along it.
    for (n, v) in sea.carves.iter().enumerate() {
        let Carve::Tube { a, b, ra, cave: true, .. } = v else { continue }; let m = vec3(sea.mid.x, 0.0, sea.mid.y); let (a, b) = (*a + m, *b + m); let long = a.distance(b);
        let near = (a.x.min(b.x) < c.x0 + SIDE) && (a.x.max(b.x) > c.x0) && (a.z.min(b.z) < c.z0 + SIDE) && (a.z.max(b.z) > c.z0); if !near { continue; }
        for k in 0..((long / 9.0) as i32 + 1).min(8) {
            let d = |s: u32| unit(n as i32, k, sea.seed + 970 + s); let t = (k as f32 + 0.3 + 0.4 * d(0)) / ((long / 9.0).floor() + 1.0); let side = (b - a).cross(Vec3::Y).normalize_or_zero() * (d(1) - 0.5) * ra * 0.9; let p = a.lerp(b, t.min(1.0)) + side; if !inside(p) || !l.in_cave(p) { continue; }
            let Some(y) = l.floor_under(p, 30.0) else { continue }; let q = d(2); let kind = if k == 1 && d(3) < 0.4 { K::Cache } else if k == 2 && d(3) < 0.3 { K::Page } else if y < -0.5 { if q < 0.3 { K::Oyster } else if q < 0.6 { K::OreNodule } else if q < 0.75 { K::Shells } else { continue } } else if q < 0.4 { K::OreNodule } else if q < 0.6 { K::Stone } else if q < 0.7 { K::Driftwood } else { continue };
            put(&mut out, 100_000 + n as u64 * 16 + k as u64, kind, p.with_y(y), d(4) * TAU, false);
        }
    }
    out
}
