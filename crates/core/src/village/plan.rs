//! Laying a village out: decks and walks round a hearth, a landing with a jetty, houses, and what its work needs; then finding
//! it shallow water to stand in. Everything on a deck is put down clear of the ways across it, and the ways are walked before the plan is kept.
use super::{PropAt, footprint};
use crate::{ids::*, math::*};
use glam::{Vec2, Vec3, vec2, vec3};

/// Turns a flat vector (x, z) as a heading turns.
pub fn rot(v: Vec2, yaw: f32) -> Vec2 { let (s, c) = yaw.sin_cos(); vec2(v.x * c - v.y * s, v.x * s + v.y * c) }
pub fn flat(v: Vec3) -> Vec2 { vec2(v.x, v.z) }
fn up(v: Vec2, y: f32) -> Vec3 { vec3(v.x, y, v.y) }

/// A floor: a flat box whose top is walked on. `drop` is how much lower its +x end is (a slip).
#[derive(Clone, Copy, Debug)]
pub struct Slab { pub c: Vec2, pub yaw: f32, pub half: Vec2, pub top: f32, pub thick: f32, pub drop: f32 }
impl Slab {
    pub fn local(&self, p: Vec2) -> Vec2 { rot(p - self.c, -self.yaw) }
    pub fn top_at(&self, p: Vec2) -> Option<f32> { let q = self.local(p); (q.x.abs() <= self.half.x && q.y.abs() <= self.half.y).then(|| self.top - self.drop * (q.x + self.half.x) / (2.0 * self.half.x)) }
}
/// Something in the way: an upright box, or a post when `round`.
#[derive(Clone, Copy, Debug)]
pub struct Block { pub c: Vec2, pub yaw: f32, pub half: Vec2, pub y0: f32, pub y1: f32, pub round: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At { Door, Work, Hearth, Seat, Deck }
/// Somewhere a person goes: where they can walk to, and for a seat where they then sit.
#[derive(Clone, Copy, Debug)]
pub struct Place { pub at: At, pub pos: Vec3, pub sit: Option<Vec3>, pub look: f32, pub prop: Option<VillageProp>, /// Which hut's door, and whether that is the work building or somebody's home.
    pub hut: Option<usize>, pub main: bool }
/// What a village is beyond what is drawn.
#[derive(Clone, Debug, Default)]
pub struct Built { pub props: Vec<PropAt>, pub slabs: Vec<Slab>, pub blocks: Vec<Block>, pub places: Vec<Place>, /// The middle of each hut's floor.
    pub huts: Vec<Vec3>, pub lamps: Vec<(Vec3, f32)>, pub jetty: Vec3, /// The jetty's outer end, to walk from.
    pub end: Vec3, pub radius: f32 }

// ── Ways ──
pub const CELL: f32 = 0.25;
/// Where somebody can walk, as a grid over the floors with the edges and what stands on them taken off.
#[derive(Clone, Debug)]
pub struct Nav { o: Vec2, w: usize, h: usize, open: Vec<bool> }
impl Nav {
    pub fn new(slabs: &[Slab], blocks: &[Block]) -> Self {
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for s in slabs { let r = Vec2::splat(s.half.length()); lo = lo.min(s.c - r); hi = hi.max(s.c + r); }
        if slabs.is_empty() { return Self { o: Vec2::ZERO, w: 0, h: 0, open: vec![] }; }
        let o = lo - Vec2::splat(CELL); let size = (hi - o) / CELL;
        let (w, h) = ((size.x as usize + 3).min(600), (size.y as usize + 3).min(600));
        let at = |i: usize, j: usize| o + vec2(i as f32 + 0.5, j as f32 + 0.5) * CELL;
        let span = |c: Vec2, r: f32| { let a = ((c - Vec2::splat(r) - o) / CELL).max(Vec2::ZERO); let b = (c + Vec2::splat(r) - o) / CELL; (a.x as usize, a.y as usize, (b.x.max(0.0) as usize + 1).min(w), (b.y.max(0.0) as usize + 1).min(h)) };
        let mut top = vec![f32::MIN; w * h];
        for s in slabs.iter().filter(|s| s.drop == 0.0) { let (a, b, c, d) = span(s.c, s.half.length()); for j in b..d { for i in a..c { if let Some(y) = s.top_at(at(i, j)) { let t = &mut top[j * w + i]; *t = t.max(y); } } } }
        let mut open = vec![false; w * h];
        for j in 1..h - 1 { for i in 1..w - 1 {
            let y = top[j * w + i]; if y == f32::MIN { continue; }
            open[j * w + i] = (0..9).all(|k| { let q = top[(j + k / 3 - 1) * w + i + k % 3 - 1]; (q - y).abs() < 0.45 });
        } }
        for b in blocks { let m = 0.3; let (i0, j0, i1, j1) = span(b.c, b.half.length() + m); for j in j0..j1 { for i in i0..i1 {
            let p = at(i, j); let q = rot(p - b.c, -b.yaw); let y = top[j * w + i];
            if y > b.y1 - 0.05 || y + 1.7 < b.y0 { continue; }
            if if b.round { q.length() < b.half.x + m } else { q.x.abs() < b.half.x + m && q.y.abs() < b.half.y + m } { open[j * w + i] = false; }
        } } }
        Self { o, w, h, open }
    }
    fn cell(&self, p: Vec2) -> Option<usize> { let q = (p - self.o) / CELL; if q.x < 0.0 || q.y < 0.0 { return None; } let (i, j) = (q.x as usize, q.y as usize); (i < self.w && j < self.h).then_some(j * self.w + i) }
    fn mid(&self, k: usize) -> Vec2 { self.o + vec2((k % self.w) as f32 + 0.5, (k / self.w) as f32 + 0.5) * CELL }
    pub fn is_open(&self, p: Vec2) -> bool { self.cell(p).is_some_and(|k| self.open[k]) }
    /// The nearest place that can be stood on, within `r`.
    pub fn snap(&self, p: Vec2, r: f32) -> Option<Vec2> {
        if self.is_open(p) { return Some(p); }
        let n = (r / CELL).ceil() as i32; let mut best = None;
        for j in -n..=n { for i in -n..=n { let q = p + vec2(i as f32, j as f32) * CELL; if let Some(k) = self.cell(q).filter(|&k| self.open[k]) { let m = self.mid(k); let d = m.distance(p); if d <= r && best.is_none_or(|b: (f32, Vec2)| d < b.0) { best = Some((d, m)); } } } }
        best.map(|b| b.1)
    }
    /// Steps from a place to everywhere it leads (u16::MAX: nowhere).
    fn flood(&self, from: usize, until: Option<usize>) -> Vec<u16> {
        let mut far = vec![u16::MAX; self.open.len()]; let mut q = std::collections::VecDeque::with_capacity(256);
        far[from] = 0; q.push_back(from);
        while let Some(k) = q.pop_front() { if until == Some(k) { break; } for n in [k + 1, k.wrapping_sub(1), k + self.w, k.wrapping_sub(self.w)] { if n < far.len() && self.open[n] && far[n] == u16::MAX { far[n] = far[k].saturating_add(1); q.push_back(n); } } }
        far
    }
    /// For each point, whether it can be walked to from `from`.
    pub fn reach(&self, from: Vec2, to: &[Vec2]) -> Vec<bool> {
        let Some(s) = self.cell(from).filter(|&k| self.open[k]) else { return vec![false; to.len()] };
        let far = self.flood(s, None); to.iter().map(|&p| self.cell(p).is_some_and(|k| far[k] != u16::MAX)).collect()
    }
    fn clear(&self, a: Vec2, b: Vec2) -> bool { let n = (a.distance(b) / 0.15).ceil().max(1.0) as i32; (0..=n).all(|k| self.is_open(a.lerp(b, k as f32 / n as f32))) }
    /// The corners of a way from one place to another, the last of them `to`. None if there is none.
    pub fn route(&self, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        let a = self.snap(from, 1.2)?; let (s, g) = (self.cell(a)?, self.cell(to).filter(|&k| self.open[k])?);
        let far = self.flood(g, Some(s)); if far[s] == u16::MAX { return None; }
        let mut line = vec![a]; let mut k = s;
        while k != g {
            let (mut best, mut d) = (k, far[k]);
            // Across a corner only where both sides of it are open.
            for (x, z) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let n = |x: i32, z: i32| (k as i32 + x + z * self.w as i32) as usize;
                let m = n(x, z); if far.get(m).is_none_or(|&f| f >= d) { continue; }
                if x != 0 && z != 0 && (!self.open[n(x, 0)] || !self.open[n(0, z)]) { continue; }
                best = m; d = far[m];
            }
            if best == k { return None; }
            k = best; line.push(self.mid(k));
        }
        line.push(to);
        let mut out = vec![]; let mut at = 0;
        while at + 1 < line.len() { let mut n = (at + 100).min(line.len() - 1); while n > at + 1 && !self.clear(line[at], line[n]) { n -= 1; } out.push(line[n]); at = n; }
        Some(out)
    }
}

// ── Laying out ──
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role { Common, Landing, Work, Home, Crib }
/// A rectangle lying any way.
#[derive(Clone, Copy, Debug)]
pub struct Lies { pub c: Vec2, pub yaw: f32, pub h: Vec2 }
impl Lies {
    /// Nearer than `m` to another, by its own sides and the other's.
    pub fn near(&self, o: &Lies, m: f32) -> bool {
        let d = o.c - self.c;
        for a in [self.yaw, o.yaw] { for q in [a, a + PI / 2.0] {
            let n = rot(Vec2::X, q); let reach = |l: &Lies| l.h.x * n.dot(rot(Vec2::X, l.yaw)).abs() + l.h.y * n.dot(rot(Vec2::Y, l.yaw)).abs();
            if d.dot(n).abs() >= reach(self) + reach(o) + m { return false; }
        } }
        true
    }
}
/// A rectangle on a deck, square to it. A soft one is a way kept clear.
#[derive(Clone, Copy, Debug)]
struct Rect { c: Vec2, h: Vec2, soft: bool }
impl Rect { fn hits(&self, o: &Rect, gap: f32) -> bool { let d = (self.c - o.c).abs(); d.x < self.h.x + o.h.x + gap && d.y < self.h.y + o.h.y + gap } }
#[derive(Clone, Debug)]
pub struct Deck { pub lies: Lies, pub off: f32, pub role: Role, mouths: Vec<Vec2>, rects: Vec<Rect> }
impl Deck {
    fn half(&self) -> f32 { self.lies.h.x }
    fn ring(&self) -> f32 { match self.role { Role::Common => 3.4, Role::Crib => 3.9, _ => 0.0 } }
    fn world(&self, p: Vec2) -> Vec2 { self.lies.c + rot(p, self.lies.yaw) }
    /// How far its edge is from its middle toward a heading, and how far off square that heading meets it.
    fn edge(&self, a: f32) -> (f32, f32) { let q = rot(Vec2::X, a - self.lies.yaw).abs(); let m = q.max_element(); (self.half() / m, m.clamp(0.0, 1.0).acos()) }
    fn lane(&mut self, from: Vec2) {
        let stop = self.ring(); let far = from.length(); let mut d = 0.0;
        while d < far - stop { self.rects.push(Rect { c: from * (1.0 - d / far.max(0.01)), h: Vec2::splat(0.6), soft: true }); d += 0.5; }
    }
    fn free(&self, r: &Rect, gap: f32) -> bool { self.rects.iter().all(|o| !o.hits(r, if o.soft { 0.0 } else { gap })) }
}
#[derive(Clone, Copy, Debug)]
enum Y { Deck(f32), Water, Ramp(f32) }
#[derive(Clone, Copy, Debug)]
struct Put { kind: VillageProp, c: Vec2, yaw: f32, scale: Vec3, tint: Vec3, y: Y }
/// A place before it has a height.
#[derive(Clone, Copy, Debug)]
struct Spot { at: At, c: Vec2, sit: Option<Vec2>, look: f32, prop: Option<VillageProp>, hut: Option<usize>, main: bool }
#[derive(Clone, Debug)]
pub struct Lay { pub decks: Vec<Deck>, walks: Vec<(Lies, f32)>, puts: Vec<Put>, spots: Vec<Spot>, huts: Vec<(Vec2, f32)>, /// Where the jetty leaves the landing, and its heading.
    pier: (Vec2, f32), off: f32, pub radius: f32, warm: Vec3 }
/// How wide and how long the jetty's outer, low part is, and each step down to it.
const PIER: f32 = 9.0;
const STAGE: f32 = 1.5;
const PIER_TOP: f32 = 0.6;
fn stages(top: f32) -> i32 { (((top - PIER_TOP) / 0.4 - 1e-3).ceil() as i32).max(1) }

const ONE: Vec3 = Vec3::ONE;
fn walls(style: VillageStyle) -> &'static [[f32; 3]] { match style {
    VillageStyle::Stilt => &[[0.72, 0.62, 0.42], [0.66, 0.56, 0.38], [0.36, 0.6, 0.6], [0.82, 0.62, 0.34], [0.9, 0.88, 0.82]],
    VillageStyle::Boardwalk => &[[0.5, 0.56, 0.46], [0.6, 0.56, 0.46], [0.4, 0.5, 0.52], [0.66, 0.6, 0.44]],
    VillageStyle::Harbour => &[[0.62, 0.2, 0.16], [0.84, 0.72, 0.36], [0.9, 0.9, 0.86], [0.26, 0.4, 0.5], [0.36, 0.46, 0.36]],
    VillageStyle::Ice => &[[0.86, 0.36, 0.14], [0.8, 0.18, 0.14], [0.92, 0.72, 0.16], [0.2, 0.42, 0.6]],
} }
/// A colour as a tint over a model that has its own: its hue at a light touch.
fn hue(c: [f32; 3]) -> Vec3 { let v = Vec3::from_array(c); ONE.lerp(v / v.max_element().max(0.01), 0.55) }

struct Layer<'a> { r: &'a mut Rng, l: Lay, style: VillageStyle }
impl Layer<'_> {
    /// A new deck out from deck `from` at about heading `a0`, joined to it by a walk; a little to either side and further out until it stands clear.
    fn out(&mut self, from: usize, a0: f32, half: f32, role: Role, gap0: f32) -> Option<usize> {
        for k in 0..14 {
            let a = a0 + if k % 2 == 1 { -1.0 } else { 1.0 } * ((k + 1) / 2) as f32 * 0.1; let gap = gap0 + (k / 3) as f32 * 1.6;
            let p = &self.l.decks[from]; let (edge, skew) = p.edge(a); let dir = rot(Vec2::X, a);
            let c = p.lies.c + dir * (edge + gap + half); let lies = Lies { c, yaw: a, h: Vec2::splat(half) };
            if self.l.decks.iter().enumerate().any(|(n, d)| d.lies.near(&lies, if n == from { 0.8 } else { 1.8 })) { continue; }
            let over = 0.25 + 0.85 * skew.tan(); let (s, e) = (edge - over, edge + gap + 0.25);
            let walk = Lies { c: p.lies.c + dir * ((s + e) / 2.0), yaw: a, h: vec2((e - s) / 2.0, 0.8) };
            if self.l.decks.iter().enumerate().any(|(n, d)| n != from && d.lies.near(&walk, 1.0)) { continue; }
            if self.l.walks.iter().any(|w| w.0.near(&walk, 0.6) || w.0.near(&lies, 1.2)) { continue; }
            let mouth = rot(dir * edge, -p.lies.yaw); let off = (p.off + self.r.range(-0.05, 0.05)).clamp(-0.08, 0.08);
            self.l.walks.push((walk, p.off.min(off) - 0.03)); self.l.decks[from].mouths.push(mouth);
            self.l.decks.push(Deck { lies, off, role, mouths: vec![vec2(-half, 0.0)], rects: vec![] });
            return Some(self.l.decks.len() - 1);
        }
        None
    }
    fn tint(&mut self) -> Vec3 { let v = self.r.range(0.9, 1.06); vec3(v, v * self.r.range(0.97, 1.0), v * self.r.range(0.94, 1.0)) }
    fn add(&mut self, n: usize, kind: VillageProp, c: Vec2, yaw: f32, tint: Vec3, y: Y) { let d = &self.l.decks[n]; self.l.puts.push(Put { kind, c: d.world(c), yaw: d.lies.yaw + yaw, scale: ONE, tint, y }); }
    /// A building on deck `n`, its back to an edge away from the ways and its door to the middle.
    fn hut(&mut self, n: usize, kind: VillageProp, main: bool) -> bool {
        let f = footprint(kind); let d = &self.l.decks[n]; let half = d.half();
        let mut sides: Vec<(f32, i32)> = (0..4).map(|q| { let m = rot(Vec2::X, q as f32 * PI / 2.0) * half; (d.mouths.iter().map(|e| e.distance(m)).fold(99.0, f32::min), q) }).collect();
        sides.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, q) in sides {
            let a = q as f32 * PI / 2.0; let (u, v) = (rot(Vec2::X, a), rot(Vec2::Y, a)); let slack = (half - f.z / 2.0 - 0.25).max(0.0);
            for t in [0.0, -1.0, 1.0, -0.5, 0.5] {
                let c = u * (half - f.x / 2.0 - 0.2) + v * (t * slack); let h = if q % 2 == 0 { vec2(f.x, f.z) } else { vec2(f.z, f.x) } / 2.0;
                let d = &self.l.decks[n]; let body = Rect { c, h, soft: false }; let door = c - u * (f.x / 2.0 + 0.8); let step = Rect { c: door, h: Vec2::splat(0.65), soft: true };
                if !d.free(&body, 0.9) || d.rects.iter().any(|o| !o.soft && o.hits(&step, 0.0)) { continue; }
                // The way from the door to the middle must not go through what stands here already.
                let mut probe = Deck { rects: vec![], ..d.clone() }; probe.lane(door);
                if probe.rects.iter().any(|s| d.rects.iter().any(|o| !o.soft && o.hits(s, 0.0))) { continue; }
                let tint = { let w = walls(self.style); hue(*self.r.pick(w)) };
                let off = d.off; let (wc, wd, look) = (d.world(c), d.world(door), d.lies.yaw + a + PI);
                let d = &mut self.l.decks[n]; d.rects.extend(probe.rects); d.rects.push(body); d.rects.push(step);
                self.add(n, kind, c, a + PI, tint, Y::Deck(off));
                self.l.spots.push(Spot { at: At::Door, c: wd, sit: None, look, prop: None, hut: Some(self.l.huts.len()), main }); self.l.huts.push((wc, off));
                return true;
            }
        }
        false
    }
    /// Something on deck `n`: by its edge facing in, or (`over`) at the edge facing out over the water.
    fn thing(&mut self, n: usize, kind: VillageProp, over: bool) -> bool {
        let f = footprint(kind); let half = self.l.decks[n].half(); let small = f.x.max(f.z) < 0.9;
        for k in 0..60 {
            let q = self.r.below(4); let a = q as f32 * PI / 2.0; let (u, v) = (rot(Vec2::X, a), rot(Vec2::Y, a));
            let h = if q % 2 == 0 { vec2(f.x, f.z) } else { vec2(f.z, f.x) } / 2.0; let slack = (half - f.z / 2.0 - 0.15).max(0.0);
            let inset = if k < 35 { 0.15 } else { self.r.range(0.15, (half - f.x).max(0.2)) };
            let c = u * (half - f.x / 2.0 - inset) + v * self.r.range(-slack, slack);
            let d = &self.l.decks[n]; let body = Rect { c, h, soft: false };
            if !d.free(&body, if small { 0.35 } else { 0.8 }) { continue; }
            let (off, yaw) = (d.off, if over { a } else { a + PI }); let tint = self.tint();
            self.l.decks[n].rects.push(body); self.add(n, kind, c, yaw, tint, Y::Deck(off)); return true;
        }
        false
    }
    /// On deck `n` if it will go there, else on whichever deck has room.
    fn need(&mut self, n: usize, kind: VillageProp) -> bool { if self.thing(n, kind, false) { return true; } (0..self.l.decks.len()).any(|m| m != n && self.thing(m, kind, false)) }
    /// In the water off deck `n`, clear of every floor: lying along the edge.
    fn beside(&mut self, n: usize, kind: VillageProp, off: f32) -> bool {
        let f = footprint(kind);
        for _ in 0..24 {
            let d = &self.l.decks[n]; let a = self.r.below(4) as f32 * PI / 2.0; let t = self.r.range(-0.5, 0.5) * d.half();
            let c = d.world(rot(vec2(d.half() + off + f.z / 2.0, t), a)); let yaw = d.lies.yaw + a + PI / 2.0;
            let lies = Lies { c, yaw, h: vec2(f.x, f.z) / 2.0 }; let pier = Lies { c: self.l.pier.0 + rot(vec2(9.0, 0.0), self.l.pier.1), yaw: self.l.pier.1, h: vec2(10.0, 4.5) };
            if pier.near(&lies, 0.3) || self.l.decks.iter().any(|o| o.lies.near(&lies, 0.2)) || self.l.walks.iter().any(|w| w.0.near(&lies, 0.4)) || self.l.puts.iter().any(|p| matches!(p.y, Y::Water | Y::Ramp(_)) && p.c.distance(c) < 5.0) { continue; }
            let tint = { let w = walls(self.style); hue(*self.r.pick(w)) };
            self.l.puts.push(Put { kind, c, yaw, scale: ONE, tint, y: Y::Water }); return true;
        }
        false
    }
}

/// One village laid out about its own middle, its jetty toward +x. None if this try would not go together.
pub fn lay(seed: u64, kind: VillageKind, style: VillageStyle) -> Option<Lay> {
    use VillageProp as P;
    let mut rng = Rng::new(seed); let r = &mut rng;
    let spread = if style == VillageStyle::Boardwalk { 1.6 } else { 1.0 };
    let mut gaps = [0.0f32; 12]; for g in &mut gaps { *g = r.range(4.6, 7.0) * spread; }
    let light = kind == VillageKind::Light;
    let first = Deck { lies: Lies { c: Vec2::ZERO, yaw: r.range(-0.25, 0.25), h: Vec2::splat(if light { 6.2 } else { r.range(7.0, 7.8) }) }, off: 0.0, role: if light { Role::Crib } else { Role::Common }, mouths: vec![], rects: vec![] };
    let warm = { let v = r.range(0.93, 1.05); vec3(v, v * r.range(0.96, 1.0), v * r.range(0.92, 1.0)) };
    let mut y = Layer { r, style, l: Lay { decks: vec![first], walks: vec![], puts: vec![], spots: vec![], huts: vec![], pier: (Vec2::ZERO, 0.0), off: 0.0, radius: 0.0, warm } };
    // The landing toward open water, the work deck away from it, homes on either hand.
    let half = y.r.range(4.4, 4.9); let landing = y.out(0, 0.0, half, Role::Landing, gaps[0])?;
    let core = if light { let a = PI + y.r.range(-0.3, 0.3); y.out(0, a, 7.0, Role::Common, gaps[1])? } else { 0 };
    let big = matches!(kind, VillageKind::Boatyard | VillageKind::Salt);
    let work = if light { 0 } else { let (a, h) = (PI + y.r.range(-0.3, 0.3), if big { y.r.range(7.4, 8.0) } else { y.r.range(6.8, 7.4) }); y.out(core, a, h, Role::Work, gaps[2])? };
    let want = match kind { VillageKind::Fishing => 4, VillageKind::Post | VillageKind::Pearl => 3, VillageKind::Light => 1, _ => 2 };
    let mut homes = vec![]; let side = if y.r.chance(0.5) { 1.0 } else { -1.0 };
    for (k, a) in [1.25, -1.25, 2.2, -2.2].into_iter().enumerate() { if homes.len() < want { let (j, h) = (y.r.range(-0.1, 0.1), y.r.range(4.8, 5.5)); if let Some(n) = y.out(core, (a + j) * side, h, Role::Home, gaps[3 + k]) { homes.push(n); } } }
    if kind == VillageKind::Fishing && let Some(&n) = homes.first() { let a = y.l.decks[n].lies.yaw + y.r.range(-0.3, 0.3); if let Some(m) = y.out(n, a, 4.9, Role::Home, gaps[7]) { homes.push(m); } }
    if homes.is_empty() { return None; }
    // The jetty, out from the landing's far side.
    let d = &mut y.l.decks[landing]; let (m, yaw) = (vec2(d.half(), 0.0), d.lies.yaw); d.mouths.push(m); y.l.pier = (y.l.decks[landing].world(m), yaw); y.l.off = y.l.decks[landing].off;
    let pier = Lies { c: y.l.pier.0 + rot(vec2(10.0, 0.0), yaw), yaw, h: vec2(9.5, 3.5) };
    if y.l.decks.iter().enumerate().any(|(n, d)| n != landing && d.lies.near(&pier, 1.5)) || y.l.walks.iter().any(|w| w.0.near(&pier, 1.0)) { return None; }
    // Ways across every deck are kept before anything is put down.
    for d in &mut y.l.decks {
        for m in d.mouths.clone() { d.lane(m); }
        let ring = d.ring();
        if ring > 0.0 { for k in 0..28 { d.rects.push(Rect { c: rot(vec2(ring, 0.0), k as f32 / 28.0 * TAU), h: Vec2::splat(0.45), soft: true }); } } else { d.rects.push(Rect { c: Vec2::ZERO, h: Vec2::splat(0.8), soft: true }); }
    }
    // The common: the hearth with benches round it, the board and the flag.
    let off = y.l.decks[core].off; let turn = y.r.below(2) as f32 * PI / 4.0;
    y.add(core, P::Hearth, Vec2::ZERO, 0.0, ONE, Y::Deck(off)); y.l.decks[core].rects.push(Rect { c: Vec2::ZERO, h: Vec2::splat(2.0), soft: false });
    for k in 0..4 {
        let a = turn + k as f32 * PI / 2.0; let t = y.tint(); y.add(core, P::Bench, rot(vec2(2.15, 0.0), a), a + PI, t, Y::Deck(off));
        let d = &y.l.decks[core]; let look = d.lies.yaw + a + PI;
        for s in [-0.42, 0.42] { let (c, sit) = (d.world(rot(vec2(3.3, s * 1.4), a)), d.world(rot(vec2(2.12, s), a))); y.l.spots.push(Spot { at: At::Hearth, c, sit: Some(sit), look, prop: Some(P::Hearth), hut: None, main: false }); }
    }
    let home_kind = |r: &mut Rng| { let u = r.f(); match style { VillageStyle::Stilt => if u < 0.45 { P::HutThatch } else if u < 0.75 { P::HutRound } else { P::HutGable }, VillageStyle::Boardwalk => if u < 0.2 { P::HutThatch } else if u < 0.35 { P::HutRound } else { P::HutGable }, VillageStyle::Harbour => P::HutGable, VillageStyle::Ice => if u < 0.6 { P::HutCabin } else { P::HutTent } } };
    // What its work needs.
    let mut ok = true; let home0 = homes[0];
    match kind {
        VillageKind::Fishing => { ok &= y.hut(work, P::HutShed, true); ok &= y.need(work, P::Rack); ok &= y.need(work, P::Nets); ok &= y.need(landing, P::Pots); y.thing(work, P::Rack, false); y.thing(home0, P::Nets, false); y.beside(work, P::Canoe, 0.4); y.beside(home0, P::Canoe, 0.4); }
        VillageKind::Post => { ok &= y.hut(work, P::HutGable, true); ok &= y.need(work, P::Crane); ok &= y.need(work, P::Crates); ok &= y.need(landing, P::Pump); y.thing(work, P::Crates, false); y.thing(work, P::Barrel, false); y.thing(landing, P::Barrel, false); y.beside(work, P::Buoy, 8.0); }
        VillageKind::Boatyard => {
            // The slip first: it wants an edge to itself, and runs from the deck down into the water.
            let f = footprint(P::Slip); let mut slip = false;
            for q in [0, 3, 1, 2] { let a = q as f32 * PI / 2.0; let d = &y.l.decks[work]; let (mouth, h) = (rot(vec2(d.half(), 0.0), a), d.half()); let lies = Lies { c: d.world(rot(vec2(h + f.x / 2.0 - 0.1, 0.0), a)), yaw: d.lies.yaw + a, h: vec2(f.x, f.z) / 2.0 }; let off = d.off;
                if d.mouths.iter().any(|m| m.distance(mouth) < 3.0) || y.l.decks.iter().enumerate().any(|(n, o)| n != work && o.lies.near(&lies, 1.0)) || y.l.walks.iter().any(|w| w.0.near(&lies, 0.6)) { continue; }
                let t = y.tint(); y.l.puts.push(Put { kind: P::Slip, c: lies.c, yaw: lies.yaw, scale: ONE, tint: t, y: Y::Ramp(off) });
                let d = &mut y.l.decks[work]; d.rects.push(Rect { c: mouth * 0.82, h: Vec2::splat(1.3), soft: true }); d.lane(mouth * 0.8);
                let (c, look) = (d.world(mouth * 0.84), lies.yaw); y.l.spots.push(Spot { at: At::Work, c, sit: None, look, prop: Some(P::Slip), hut: None, main: false }); slip = true; break; }
            ok &= slip; ok &= y.hut(work, P::HutShed, true); ok &= y.need(work, P::BoatFrame); ok &= y.need(work, P::Crates); y.thing(landing, P::Crates, false); y.beside(home0, P::Canoe, 0.4);
        }
        VillageKind::Salt => { ok &= y.need(work, P::SaltPan); for _ in 0..3 { y.thing(work, P::SaltPan, false); } ok &= y.need(work, P::SaltHeap); y.thing(landing, P::SaltHeap, false); ok &= y.need(work, P::Windpump); ok &= homes.iter().any(|&n| y.hut(n, P::HutShed, true)) || y.hut(core, P::HutShed, true); }
        VillageKind::Pearl => { ok &= y.hut(work, P::HutShed, true); ok &= y.need(work, P::ShellTable); y.thing(work, P::ShellTable, false); y.thing(landing, P::Nets, false); y.thing(work, P::Barrel, false); y.beside(work, P::Buoy, 3.0); y.beside(work, P::Buoy, 6.0); y.beside(work, P::Canoe, 0.4); }
        VillageKind::Light => {
            let o = y.l.decks[0].off; y.add(0, P::Tower, Vec2::ZERO, 0.0, ONE, Y::Deck(o)); y.l.decks[0].rects.push(Rect { c: Vec2::ZERO, h: Vec2::splat(2.5), soft: false });
            for a in [0.9, 2.5, 4.4] { let d = &y.l.decks[0]; let (c, look) = (d.world(rot(vec2(3.9, 0.0), a)), d.lies.yaw + a + PI); y.l.spots.push(Spot { at: At::Work, c, sit: None, look, prop: Some(P::Tower), hut: None, main: false }); }
            ok &= y.need(core, P::Bell); y.thing(landing, P::Barrel, false); for k in 0..3 { y.beside(0, P::Buoy, 6.0 + 4.0 * k as f32); }
        }
        VillageKind::Station => { ok &= y.hut(work, P::HutCabin, true); ok &= y.need(work, P::Mast); ok &= y.need(work, P::ShellTable); ok &= y.need(work, P::Crane); y.thing(landing, P::Pump, false); y.beside(work, P::Buoy, 5.0); }
    }
    ok &= y.thing(core, P::Board, false); y.thing(core, P::Flag, false);
    // Homes: a house on each, and what a household keeps outside.
    let mut lived = 0;
    for &n in &homes { let k = home_kind(y.r); if y.hut(n, k, false) { lived += 1; } let w = if style == VillageStyle::Ice { *y.r.pick(&[P::Barrel, P::Crates]) } else { *y.r.pick(&[P::Washing, P::Barrel, P::Bench, P::Washing]) }; y.thing(n, w, false); if y.r.chance(0.5) { y.thing(n, P::Barrel, false); } }
    if kind != VillageKind::Post { y.thing(landing, P::Crates, false); }
    // A lamp to every deck.
    for n in 0..y.l.decks.len() { ok &= y.thing(n, P::Lamp, false); }
    if !ok || lived == 0 { return None; }
    // Where each thing is worked at from, and a spot or two on each deck for looking out.
    for k in 0..y.l.puts.len() {
        let p = y.l.puts[k]; if !matches!(p.kind, P::Rack | P::Nets | P::Pots | P::BoatFrame | P::SaltPan | P::SaltHeap | P::Windpump | P::ShellTable | P::Pump | P::Crane | P::Bell | P::Mast | P::Crates | P::Board) || !matches!(p.y, Y::Deck(_)) { continue; }
        let f = footprint(p.kind);
        for (a, h) in [(0.0, f.x), (PI / 2.0, f.z), (-PI / 2.0, f.z), (PI, f.x)] {
            let c = p.c + rot(vec2(h / 2.0 + 0.6, 0.0), p.yaw + a);
            let fits = y.l.decks.iter().any(|d| { let q = rot(c - d.lies.c, -d.lies.yaw); q.abs().max_element() < d.half() - 0.5 && d.rects.iter().all(|o| o.soft || !o.hits(&Rect { c: q, h: Vec2::splat(0.35), soft: true }, 0.0)) });
            if fits { y.l.spots.push(Spot { at: At::Work, c, sit: None, look: p.yaw + a + PI, prop: Some(p.kind), hut: None, main: false }); break; }
        }
    }
    for n in 0..y.l.decks.len() { let mut got = 0; for k in 0..12 { let d = &y.l.decks[n]; let a = k as f32 * 2.4 + n as f32; let q = rot(vec2(d.half() - 0.9, 0.0), a); if got < 2 && d.rects.iter().all(|o| o.soft || !o.hits(&Rect { c: q, h: Vec2::splat(0.4), soft: true }, 0.0)) { let (c, look) = (d.world(q), d.lies.yaw + a); y.l.spots.push(Spot { at: At::Deck, c, sit: None, look, prop: None, hut: None, main: false }); got += 1; } } }
    let l = &mut y.l; l.radius = l.decks.iter().map(|d| d.lies.c.length() + d.half() * 1.42).fold(0.0, f32::max).max(l.pier.0.length() + STAGE * 2.0 + PIER) + 1.0;
    Some(y.l)
}

/// A layout stood up at a place: its decks' tops at `top`, turned by `yaw`. `ground` says how far down its piles go.
pub fn build(l: &Lay, at: Vec2, yaw: f32, top: f32, ground: &dyn Fn(f32, f32) -> f32) -> Built {
    use VillageProp as P;
    let mut b = Built { radius: l.radius, ..Default::default() };
    let w = |p: Vec2| at + rot(p, yaw);
    let prop = |kind: P, c: Vec2, y: f32, yaw: f32, scale: Vec3, tint: Vec3, afloat: bool| PropAt { kind, pos: up(c, y), yaw: wrap(yaw), scale, tint, afloat };
    // Off a shore that goes straight down they hang in the water instead.
    let pile = |b: &mut Built, c: Vec2, under: f32| { let g = ground(c.x, c.y).max(under - 18.0); let tall = under - g + 0.6; if g.is_finite() && tall > 0.9 { let f = footprint(P::Pile); b.props.push(prop(P::Pile, c, g - 0.6, 0.0, vec3(1.0, tall / f.y, 1.0), l.warm * 0.9, false)); b.blocks.push(Block { c, yaw: 0.0, half: Vec2::splat(f.x / 2.0), y0: g - 0.6, y1: under, round: true }); } };
    let floor = |b: &mut Built, c: Vec2, a: f32, half: Vec2, top: f32, kind: P| {
        let f = footprint(kind); b.slabs.push(Slab { c, yaw: a, half, top, thick: f.y, drop: 0.0 });
        let n = [(half.x * 2.0 / f.x).round().max(1.0), if kind == P::Platform { (half.y * 2.0 / f.z).round().max(1.0) } else { 1.0 }];
        for i in 0..n[0] as i32 { for j in 0..n[1] as i32 { let q = vec2((i as f32 + 0.5) / n[0] * 2.0 - 1.0, (j as f32 + 0.5) / n[1] * 2.0 - 1.0) * half; let shade = 1.0 - 0.06 * ((i + j) % 2) as f32; b.props.push(prop(kind, c + rot(q, a), top - f.y, a, vec3(half.x * 2.0 / n[0] / f.x, 1.0, half.y * 2.0 / n[1] / f.z), l.warm * shade, false)); } }
    };
    for d in &l.decks {
        let (c, a, t) = (w(d.lies.c), d.lies.yaw + yaw, top + d.off); floor(&mut b, c, a, d.lies.h, t, P::Platform);
        let n = if d.half() > 6.0 { 4 } else { 3 }; let h = d.half() - 0.35;
        for i in 0..n { for j in 0..n { if (i == 0 || j == 0 || i == n - 1 || j == n - 1) || n == 3 { pile(&mut b, c + rot(vec2(i as f32, j as f32) / (n - 1) as f32 * 2.0 * h - Vec2::splat(h), a), t - 0.3); } } }
    }
    for (k, off) in &l.walks { let (c, a) = (w(k.c), k.yaw + yaw); floor(&mut b, c, a, k.h, top + off, P::Walk); for s in [-1.0, 1.0] { pile(&mut b, c + rot(vec2(0.0, 0.62 * s), a), top + off - 0.2); } }
    // The jetty goes down in steps to where a boat, or somebody in the water, can reach it.
    let (p0, a) = (w(l.pier.0), l.pier.1 + yaw); let high = top + l.off; let n = stages(high); let mut x = 0.0;
    let drop = (high - PIER_TOP) / n as f32;
    for k in 1..n { floor(&mut b, p0 + rot(vec2(x + STAGE / 2.0 - 0.1, 0.0), a), a, vec2(STAGE / 2.0 + 0.1, 1.0), high - drop * k as f32, P::Walk); x += STAGE; }
    floor(&mut b, p0 + rot(vec2(x + PIER / 2.0 - 0.1, 0.0), a), a, vec2(PIER / 2.0 + 0.1, 1.0), PIER_TOP, P::Jetty);
    for k in 0..3 { for s in [-1.0, 1.0] { pile(&mut b, p0 + rot(vec2(x + 0.8 + k as f32 * (PIER - 1.6) / 2.0, 0.82 * s), a), PIER_TOP - 0.25); } }
    let out = x + PIER; let on = |x: f32, z: f32| p0 + rot(vec2(x, z), a);
    b.jetty = up(on(out - 2.6, 2.5), 0.0); b.end = up(on(out - 1.0, 0.0), PIER_TOP);
    b.props.push(prop(P::Canoe, on(out - 4.0, -1.75), 0.0, a, ONE, ONE, true));
    let lamp = |b: &mut Built, c: Vec2, y: f32| { b.lamps.push((up(c, y + footprint(P::Lamp).y - 0.25), 13.0)); };
    b.props.push(prop(P::Lamp, on(out - 0.3, -0.75), PIER_TOP, a + PI, ONE, ONE, false)); lamp(&mut b, on(out - 0.3, -0.75), PIER_TOP); b.blocks.push(Block { c: on(out - 0.3, -0.75), yaw: a, half: Vec2::splat(0.12), y0: PIER_TOP, y1: PIER_TOP + 2.6, round: true });
    for p in &l.puts {
        let (c, y0, f) = (w(p.c), p.yaw + yaw, footprint(p.kind));
        let y = match p.y { Y::Deck(o) => top + o, Y::Water => 0.0, Y::Ramp(o) => top + o - f.y };
        b.props.push(prop(p.kind, c, y, y0, p.scale, p.tint, matches!(p.y, Y::Water)));
        match p.y {
            Y::Ramp(o) => b.slabs.push(Slab { c, yaw: y0, half: vec2(f.x, f.z) / 2.0, top: top + o, thick: 0.3, drop: f.y }),
            Y::Deck(_) => {
                let post = matches!(p.kind, P::Lamp | P::Flag);
                b.blocks.push(Block { c, yaw: y0, half: if post { Vec2::splat(0.14) } else { vec2(f.x, f.z) / 2.0 }, y0: y, y1: y + f.y, round: post || matches!(p.kind, P::HutRound | P::Tower | P::Barrel | P::Hearth | P::Mast) });
                match p.kind { P::Lamp => lamp(&mut b, c, y), P::Hearth => b.lamps.push((up(c, y + 0.5), 15.0)), P::Tower => b.lamps.push((up(c, y + f.y - 1.2), 60.0)), _ => {} }
            }
            Y::Water => {}
        }
    }
    b.huts = l.huts.iter().map(|&(c, o)| up(w(c), top + o)).collect();
    let mut spots = l.spots.iter().map(|s| Spot { c: w(s.c), sit: s.sit.map(w), look: s.look + yaw, ..*s }).collect::<Vec<_>>();
    let seat = |x: f32, z: f32, sx: f32, sz: f32, look: f32| Spot { at: At::Seat, c: on(x, z), sit: Some(on(sx, sz)), look: a + look, prop: None, hut: None, main: false };
    spots.push(seat(out - 0.9, 0.1, out - 0.12, 0.1, 0.0)); spots.push(seat(out - 3.2, 0.4, out - 3.2, 0.9, PI / 2.0)); spots.push(seat(out - 6.2, -0.4, out - 6.2, -0.9, -PI / 2.0));
    let nav = Nav::new(&b.slabs, &b.blocks);
    if let Some(e) = nav.snap(flat(b.end), 1.0) { b.end = up(e, PIER_TOP); }
    let lows: Vec<Option<Vec2>> = spots.iter().map(|s| nav.snap(s.c, 1.0)).collect();
    let met = nav.reach(flat(b.end), &lows.iter().map(|c| c.unwrap_or(Vec2::splat(f32::MAX))).collect::<Vec<_>>());
    for (s, (c, met)) in spots.iter().zip(lows.into_iter().zip(met)) { if let (Some(c), true) = (c, met) && let Some(y) = height_of(&b.slabs, c) { let sy = s.sit.map(|q| up(q, height_of(&b.slabs, q).unwrap_or(y))); b.places.push(Place { at: s.at, pos: up(c, y), sit: sy, look: wrap(s.look), prop: s.prop, hut: s.hut, main: s.main }); } }
    b
}
pub fn height_of(slabs: &[Slab], p: Vec2) -> Option<f32> { slabs.iter().filter_map(|s| s.top_at(p)).max_by(f32::total_cmp) }
/// Every hut's door, the hearth, the board and the jetty can be walked between.
pub fn whole(l: &Lay, b: &Built) -> bool { (0..l.huts.len()).all(|h| b.places.iter().any(|p| p.hut == Some(h))) && b.places.iter().filter(|p| p.at == At::Hearth).count() >= 6 && b.places.iter().any(|p| p.at == At::Seat) }
/// A layout that holds together, tried from the seed until one does.
pub fn lay_out(seed: u64, kind: VillageKind, style: VillageStyle) -> Option<(u64, Lay)> { (0..60).map(|k| seed.wrapping_add(k * 7919)).find_map(|s| lay(s, kind, style).filter(|l| whole(l, &build(l, Vec2::ZERO, 0.0, 1.3, &|_, _| -3.0))).map(|l| (s, l))) }

// ── Somewhere to stand ──
pub struct Water<'a> { pub height: &'a dyn Fn(f32, f32) -> f32, pub posts: &'a dyn Fn(Vec3, f32) -> Vec<(Vec3, f32, f32)>, /// Circles kept empty.
    pub clear: &'a [(Vec2, f32)] }
/// What a little looking came to: nothing anywhere, nothing yet, or where, which way it faces and how high its decks stand.
pub enum Got { Nothing, Yet, Here(Vec2, f32, f32) }
/// What is being done of a pass: sounding for likely depths, looking round from the best of them, trying the layout there, or seeing that nothing stands in its way.
#[derive(Clone, Copy, Debug)]
enum Doing { Sound(u32), Look(usize), Try(usize, usize), Posts(usize, f32, f32, usize) }
/// The search for shallow, sheltered water for a layout between two distances of a middle, done a little at a time.
#[derive(Clone, Debug)]
pub struct Hunt { mid: Vec2, near: f32, far: f32, r: Rng, pass: usize, doing: Doing, deeps: Vec<(f32, Vec2)>, /// Which ten of the likely places are being looked at, and what was seen from them.
    ten: usize, tries: Vec<(f32, Vec2, f32)>, /// Chunks whose standing things have been asked for.
    asked: Vec<(i32, i32)> }
const TURNS: [f32; 5] = [0.0, 0.35, -0.35, 0.8, -0.8];
const DEEPEST: [f32; 4] = [-7.5, -9.0, -12.0, -6.0];
const HIGHEST: [f32; 4] = [2.2, 2.6, 3.2, 5.2];
const CHUNK: f32 = crate::land::CHUNK;
impl Hunt {
    pub fn new(mid: Vec2, near: f32, far: f32, seed: u64) -> Self { Self { mid, near, far, r: Rng::new(seed), pass: 0, doing: Doing::Sound(0), deeps: vec![], ten: 0, tries: vec![], asked: vec![] } }
    /// Does one small piece of it: what that cost, in askings after the ground, and what came of it.
    pub fn step(&mut self, l: &Lay, w: &Water) -> (u32, Got) {
        let h = |p: Vec2| { let v = (w.height)(p.x, p.y); if v.is_finite() { v } else { -99.0 } };
        // The last pass is for seas with no shallows at all: on the edge of the land, its landing and jetty over the deep.
        let pass = self.pass; if pass > 3 { return (1, Got::Nothing); }
        let edge = pass == 3; let (deep, high) = (DEEPEST[pass], HIGHEST[pass]);
        match self.doing {
            Doing::Sound(from) => {
                // Asking the ground is what costs: depth alone picks the likely places, and only the best of those are looked round from.
                let (a, b) = if pass == 0 { (self.near, self.far) } else { (self.near.min(130.0), self.far.max(1100.0)) }; let all = [260, 500, 900, 2500][pass]; let to = (from + 100).min(all); let mut full = to == all; let mut cost = 1;
                for _ in from..to {
                    let (t, d) = (self.r.f() * TAU, (a * a + (b * b - a * a) * self.r.f()).sqrt()); let c = self.mid + rot(vec2(d, 0.0), t); if w.clear.iter().any(|k| k.0.distance(c) < k.1) { continue; }
                    cost += 1; let y = h(c); if y > if edge { 4.4 } else { 0.6 } || y < deep { continue; }
                    self.deeps.push(((y + 2.5).abs() * 0.4 - self.r.f(), c)); if pass == 0 && self.deeps.len() >= 60 { full = true; break; }
                }
                self.doing = if full { self.deeps.sort_by(|a, b| a.0.total_cmp(&b.0)); self.ten = 0; Doing::Look(0) } else { Doing::Sound(to) };
                (cost, Got::Yet)
            }
            Doing::Look(n) => {
                let Some(&(v, c)) = (self.ten < [2, 6, 14, 60][pass]).then(|| self.deeps.get(self.ten * 10 + n)).flatten().filter(|_| n < 10) else {
                    if n > 0 { self.tries.sort_by(|a, b| b.0.total_cmp(&a.0)); self.doing = Doing::Try(0, 0); } else { self.pass += 1; self.deeps.clear(); self.doing = Doing::Sound(0); }
                    return (1, Got::Yet);
                };
                // Its back to the land and its jetty to the open.
                let (mut open, mut face) = (f32::MAX, 0.0); let mut shelter = 0;
                for k in 0..12 { let a = k as f32 / 12.0 * TAU; let u = rot(Vec2::X, a); let o = h(c + u * 26.0).max(-9.0) + h(c + u * 46.0).max(-9.0); if o < open { open = o; face = a; } if h(c + u * 130.0) > 0.0 { shelter += 1; } }
                self.tries.push((shelter as f32 * 0.35 - v, c, face)); self.doing = Doing::Look(n + 1);
                (36, Got::Yet)
            }
            Doing::Try(n, turn) => {
                let Some(&(_, c, face)) = self.tries.get(n) else { self.tries.clear(); self.ten += 1; self.doing = Doing::Look(0); return (1, Got::Yet); };
                let Some(t) = TURNS.get(turn) else { self.doing = Doing::Try(n + 1, 0); return (1, Got::Yet); };
                self.doing = Doing::Try(n, turn + 1); let cost = std::cell::Cell::new(1); let h = |p: Vec2| { cost.set(cost.get() + 1); h(p) };
                let yaw = face + t * if edge { 1.6 } else { 1.0 }; let p = |q: Vec2| c + rot(q, yaw); let mut hi = f32::MIN;
                // The middles of the decks, then their corners and the walks, as long as none is too deep or too high.
                let mut loose = 0; let mut fits = |q: Vec2| { let g = h(p(q)); hi = hi.max(g); let off = g < deep; loose += off as usize; (!off || edge) && g <= high - 0.6 };
                if !l.decks.iter().all(|d| fits(d.lies.c)) || !l.decks.iter().all(|d| (0..9).filter(|&k| k != 4).all(|k| fits(d.world((vec2((k % 3) as f32, (k / 3) as f32) - Vec2::ONE) * d.half())))) || !l.walks.iter().all(|k| fits(k.0.c)) || loose * 2 > l.decks.len() * 9 { return (cost.get(), Got::Yet); }
                let top = (hi + 0.6).max(1.3); let long = (stages(top + l.off) - 1) as f32 * STAGE + PIER; let pier = |x: f32, z: f32| h(p(l.pier.0 + rot(vec2(x, z), l.pier.1)));
                // Nowhere does the ground come up through its steps on the way down.
                if (0..=12).any(|k| { let x = k as f32 / 12.0 * long; pier(x, 0.0) > (top + l.off - 0.4 * (x / STAGE + 1.0).floor()).max(PIER_TOP) - 0.35 }) || pier(long, 0.0) > -1.2 || pier(long - 2.6, 2.5) > -1.2 || pier(long + 8.0, 1.5) > -1.2 || !edge && pier(long, 0.0) < -14.0 { return (cost.get(), Got::Yet); }
                if pass == 2 { return (cost.get(), Got::Here(c, yaw, top)); }
                self.doing = Doing::Posts(n, yaw, top, 0); (cost.get(), Got::Yet)
            }
            Doing::Posts(n, yaw, top, at) => {
                let Some(&(_, c, _)) = self.tries.get(n) else { self.doing = Doing::Try(n + 1, 0); return (1, Got::Yet); };
                let Some((lies, r)) = l.decks.iter().map(|d| (d.lies, d.lies.h.length())).chain(l.walks.iter().map(|k| (k.0, k.0.h.length()))).nth(at) else { return (1, Got::Here(c, yaw, top)); };
                let q = c + rot(lies.c, yaw); let r = r + 0.5;
                // What stands on a chunk is worked out the first time it is asked after, which is slow: one chunk at a time.
                let g = |v: f32| (v / CHUNK).floor() as i32; let m = r + 4.0;
                for cz in g(q.y - m)..=g(q.y + m) { for cx in g(q.x - m)..=g(q.x + m) { if !self.asked.contains(&(cx, cz)) { self.asked.push((cx, cz)); (w.posts)(vec3((cx as f32 + 0.5) * CHUNK, 0.0, (cz as f32 + 0.5) * CHUNK), 1.0); return (800, Got::Yet); } } }
                let turned = Lies { c: q, yaw: lies.yaw + yaw, h: lies.h };
                let blocked = (w.posts)(up(q, 0.0), r).iter().any(|(o, pr, tall)| o.y + tall > 0.2 && turned.near(&Lies { c: flat(*o), yaw: 0.0, h: Vec2::splat(*pr) }, 0.2));
                self.doing = if blocked { Doing::Try(n + 1, 0) } else { Doing::Posts(n, yaw, top, at + 1) }; (20, Got::Yet)
            }
        }
    }
}
