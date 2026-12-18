//! What has been dug: the shapes a dig can have, how a spade or a pick cuts them, and which of them the sea has got into.
//!
//! A dig from above is a pit: a level floor with upright sides and a ramp cut out of it the way the digger came, so nobody
//! is left at the bottom of a well. A dig into a wall is a gallery: a level (or gently sloping) passage a body can walk.
//! Only a dig overhead is still a ball.
//!
//! The sea is in a dig only if it could get there: the ground over it was under water before anybody dug, or it opens into
//! a sea cave, or it opens (under sea level) into a dig that is wet. A dry dig below sea level is a dry hole.
use super::{Dig, Ground, Land, fl, sane, soft};
use crate::{event::{Cue, Event, Tone}, items::Item};
use glam::{Vec2, Vec3, vec2, vec3};

/// The ramp out of a pit: its rise over its run. A body stands on anything under 1.4 (body.rs STEEP).
const RAMP: f32 = 0.8;
/// A gallery's slope when it is driven up or down.
const DRIFT: f32 = 0.5;
/// The longest ramp looked for (metres along the ground).
const LONGEST: f32 = 44.0;

impl Dig {
    /// A ball of ground taken out.
    pub fn ball(at: Vec3, r: f32) -> Self { Self { at: at.to_array(), r, ..Self::default() } }
    /// How many numbers one dig is, handed to a worker.
    pub const FLAT: usize = 10;
    pub fn flat(&self) -> [f32; Self::FLAT] { [self.at[0], self.at[1], self.at[2], self.r, self.kind as f32, self.way[0], self.way[1], self.long, self.top, self.rise] }
    /// The same back again. A list of fours is the old way: balls.
    pub fn of_flat(f: &[f32]) -> Option<Dig> {
        match *f { [x, y, z, r, kind, wx, wz, long, top, rise] => Some(Dig { at: [x, y, z], r, kind: if kind == 1.0 { 1 } else if kind == 2.0 { 2 } else { 0 }, way: [wx, wz], long, top, rise }), [x, y, z, r] => Some(Dig { at: [x, y, z], r, ..Dig::default() }), _ => None }
    }
    /// Whether it can be kept: every number sane.
    pub(super) fn sound(&self) -> bool {
        let ball = sane(self.at.into()) && self.r > 0.0 && self.r < 50.0; if self.kind == 0 { return ball; }
        ball && self.kind <= 2 && (self.way[0] * self.way[0] + self.way[1] * self.way[1] - 1.0).abs() < 0.01 && self.long >= 0.0 && self.long < 200.0 && self.top > 0.0 && self.top < 200.0 && self.rise.abs() <= 2.0
    }
    /// The floor's height `s` metres along it.
    #[inline] fn floor(&self, s: f32) -> f32 { self.at[1] + self.rise * (s - if self.kind == 1 { self.r } else { 0.0 }).max(0.0) }
    /// What is left overhead there: a pit is open to one level, a gallery keeps its headroom.
    #[inline] fn roof(&self, floor: f32) -> f32 { if self.kind == 1 { self.at[1] + self.top } else { floor + self.top } }
    /// How far along its line a point of the map is (on past its far end too, where the floor goes on as it was going), and
    /// how far to the side of it past its width.
    #[inline] fn along(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.at[0], z - self.at[2]); let on = dx * self.way[0] + dz * self.way[1]; let s = on.clamp(0.0, self.long);
        let (ex, ez) = (dx - self.way[0] * s, dz - self.way[1] * s); (on.max(0.0), (ex * ex + ez * ez).sqrt() - self.r)
    }
    /// How far a point is from being in it: under 0 inside. Never more than the true distance.
    #[inline] pub fn far(&self, p: Vec3) -> f32 {
        if self.kind == 0 { return p.distance(self.at.into()) - self.r; }
        let (s, side) = self.along(p.x, p.z); let f = self.floor(s); let k = 1.0 / (1.0 + self.rise * self.rise).sqrt();
        side.max((f - p.y) * k).max((p.y - self.roof(f)) * if self.kind == 1 { 1.0 } else { k })
    }
    /// The box it lies in.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let c: Vec3 = self.at.into(); if self.kind == 0 { return (c - self.r, c + self.r); }
        let e = c + vec3(self.way[0], 0.0, self.way[1]) * self.long; let (f0, f1) = (self.floor(0.0), self.floor(self.long + self.r));
        (c.min(e).with_y(f0.min(f1)) - vec3(self.r, 0.0, self.r), c.max(e).with_y(self.roof(f0).max(self.roof(f1))) + vec3(self.r, 0.0, self.r))
    }
    /// From how low to how high it is open over a point of the map, if at all.
    #[inline] pub fn span(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        if self.kind == 0 { let q = self.r * self.r - (x - self.at[0]).powi(2) - (z - self.at[2]).powi(2); return (q > 0.0).then(|| { let q = q.sqrt(); (self.at[1] - q, self.at[1] + q) }); }
        let (s, side) = self.along(x, z); (side < 0.0).then(|| { let f = self.floor(s); (f, self.roof(f)) })
    }
}

/// Which digs are wet, which open into which, and the balls that cover what is dry below the sea.
#[derive(Clone, Default)]
pub struct Flood {
    wet: Vec<bool>, links: Vec<Vec<u32>>,
    /// [x, y, z, r, 1 at the sea's level or 0 below it].
    holes: Vec<[f32; 5]>, seen: super::Map<(i32, i32, i32, bool), ()>,
    /// Where the sea last broke in, until somebody is told.
    news: Option<Vec3>,
}

impl Land {
    /// The numbers of the digs that could reach a point.
    fn dig_ids(&self, x: f32, z: f32) -> impl Iterator<Item = usize> + '_ {
        let n = if self.index.n <= self.digs.len() { self.index.n } else { 0 };
        let list: &[u32] = if n == 0 { &[] } else { self.index.cells.get(&(fl(x / super::DIG_CELL), fl(z / super::DIG_CELL))).map_or(&[], |v| v.as_slice()) };
        list.iter().map(|&i| i as usize).filter(|&i| i < self.digs.len()).chain(n..self.digs.len())
    }
    /// Works out whether dig `k` (the newest) is wet, and lets the sea on into whatever it has joined.
    pub(super) fn soak(&mut self, k: usize) {
        if self.flood.wet.len() != k { let mut f = Flood::default(); std::mem::swap(std::sync::Arc::make_mut(&mut self.flood), &mut f); for i in 0..k { self.soak_one(i); } std::sync::Arc::make_mut(&mut self.flood).news = None; }
        self.soak_one(k);
    }
    fn soak_one(&mut self, k: usize) {
        let Some(&d) = self.digs.get(k) else { return }; let (lo, hi) = d.bounds(); let (mut source, mut links): (bool, Vec<u32>) = (false, vec![]);
        if lo.y < 0.0 {
            let step = (d.r * 0.35).clamp(0.25, 0.5); let (nx, nz) = (((hi.x - lo.x) / step).ceil().max(1.0) as i32, ((hi.z - lo.z) / step).ceil().max(1.0) as i32);
            for j in 0..=nz { for i in 0..=nx {
                let (x, z) = (lo.x + (hi.x - lo.x) * i as f32 / nx as f32, lo.z + (hi.z - lo.z) * j as f32 / nz as f32);
                let Some((a, b)) = d.span(x, z) else { continue }; let b = b.min(0.0); if a >= b { continue; }
                // The sea stood over this ground before anybody dug.
                if !source { let h = self.world.column(x, z).h; if a.max(h) < b - 0.02 { source = true; } }
                // Or a cave the sea is in comes through here.
                if !source && self.near(x, z).n > 0 { let mut y = a + 0.1; while y < b { if self.cut(vec3(x, y, z)) < 0.0 { source = true; break; } y += 0.4; } }
                for n in self.dig_ids(x, z) { if n == k || n >= self.flood.wet.len() || links.contains(&(n as u32)) { continue; } if let Some((c, e)) = self.digs[n].span(x, z) && a.max(c) < b.min(e) - 0.02 { links.push(n as u32); } }
            } }
        }
        let wet = source || links.iter().any(|&n| self.flood.wet[n as usize]);
        let f = std::sync::Arc::make_mut(&mut self.flood);
        for &n in &links { f.links[n as usize].push(k as u32); }
        f.wet.push(wet); f.links.push(links);
        if wet {
            // On into every dry dig it has joined, and theirs.
            let mut todo = vec![k as u32]; let mut broke = None;
            while let Some(n) = todo.pop() { for i in 0..f.links[n as usize].len() { let m = f.links[n as usize][i] as usize; if !f.wet[m] { f.wet[m] = true; broke.get_or_insert(m); todo.push(m as u32); } } }
            if let Some(m) = broke { f.news = Some(Vec3::from(self.digs[m].at)); f.holes.clear(); f.seen.clear(); for i in 0..f.wet.len() { if !f.wet[i] { cover(f, &self.digs[i]); } } }
        } else if lo.y < 0.3 { cover(f, &d); }
    }
    /// Whether the sea is in dig `k`. One that has not been looked at is taken to be wet.
    fn wet_dig(&self, k: usize) -> bool { self.flood.wet.get(k).copied().unwrap_or(true) }
    /// Whether a point below the sea's level really has the sea in it: not in a dry hole. (Solid ground is not asked about.)
    pub fn sea_at(&self, p: Vec3) -> bool {
        if self.digs.is_empty() || !sane(p) || !self.world.column(p.x, p.z).within(p.y) { return true; }
        let mut dry = false;
        for k in self.dig_ids(p.x, p.z) { let c = self.digs[k].far(p); if c < 0.35 { if !self.wet_dig(k) { dry = true; } else if c < 0.05 { return true; } } }
        !dry || self.cut(p) < 0.0
    }
    /// Clears `out`, then gives up to 16 balls [x, y, z, radius], the nearest to `near`, that cover the dry dug space below the
    /// sea's level: first those across its surface, which cover every dry hole's mouth, then the ones under them.
    pub fn dry_holes(&self, near: Vec3, out: &mut Vec<[f32; 4]>) {
        out.clear(); if self.flood.holes.is_empty() || self.flood.wet.len() != self.digs.len() { return; }
        let mut best = [(f32::INFINITY, 0usize); 16]; let mut n = 0;
        for (i, h) in self.flood.holes.iter().enumerate() {
            let mut e = ((vec3(h[0], h[1], h[2]).distance(near) - h[3]).max(0.0) - 12.0 * h[4], i); if e.0 > 600.0 { continue; }
            for b in best.iter_mut().take(n) { if e.0 < b.0 { std::mem::swap(b, &mut e); } } if n < 16 { best[n] = e; n += 1; }
        }
        out.extend(best[..n].iter().map(|b| { let h = self.flood.holes[b.1]; [h[0], h[1], h[2], h[3]] }));
    }
    /// What there is to tell of the sea breaking into a dry hole since this was last asked: nothing, most times.
    pub fn flooded(&mut self) -> Vec<Event> {
        if self.flood.news.is_none() { return vec![]; } let Some(p) = std::sync::Arc::make_mut(&mut self.flood).news.take() else { return vec![] };
        let top = p.with_y(p.y.min(0.0));
        vec![Event::Flooded(p), Event::Splash(top, 1.0), Event::Sound(Cue::Splash, Some(top), 1.0), Event::Shake(0.3), Event::News("The sea has found a way in. The hole floods".into(), Tone::Bad)]
    }

    /// Digs where a tool has struck: `hit` on the ground, `n` its normal there; `feet` and `look` are the digger's.
    /// From above it leaves a level pit with a ramp out the way they came; into a wall, a gallery to walk along.
    /// `power` 0 shovel, 1 pick, 2 drill, 3 dredge.
    pub fn dig_from(&mut self, hit: Vec3, n: Vec3, feet: Vec3, look: Vec3, power: u8, rng: &mut crate::math::Rng) -> Result<Vec<(Item, u16)>, &'static str> {
        if !sane(hit) || !n.is_finite() || !sane(feet) || !look.is_finite() { return Err("Nothing to dig there"); }
        let n = n.normalize_or(Vec3::Y); let inside = hit - n * 0.25; let of = self.ground_at(inside); may_cut(of, power)?;
        let big = power >= 2;
        let d = if n.y >= 0.5 { self.pit(hit, feet, look, big) } else if n.y > -0.5 { gallery(hit, n, feet, look, big) } else { Dig::ball(inside, if big { 1.15 } else if power == 1 && of == Ground::OreRock { 0.7 } else { 0.9 }) };
        if !d.sound() { return Err("Nothing to dig there"); }
        let m3 = self.bulk(&d); if m3 <= 0.0 { return Err("Nothing left to dig there"); }
        self.take(d); Ok(self.spoil(of, m3.min(6.5), inside, rng))
    }
    /// The solid ground a dig would take, in cubic metres.
    fn bulk(&self, d: &Dig) -> f32 {
        // Column by column over it, and up each only as far as a spade's worth could lie: the rest of a pit is open air.
        let (lo, hi) = d.bounds(); let e = 0.45; let (nx, nz) = (((hi.x - lo.x) / e).ceil().clamp(1.0, 120.0) as i32, ((hi.z - lo.z) / e).ceil().clamp(1.0, 120.0) as i32); let mut solid = 0u32;
        for j in 0..nz { for i in 0..nx {
            let (x, z) = (lo.x + (i as f32 + 0.5) * e, lo.z + (j as f32 + 0.5) * e); let Some((a, b)) = d.span(x, z) else { continue };
            let mut y = a + 0.125; while y < b.min(a + 4.0) { solid += self.solid(vec3(x, y, z)) as u32; y += 0.25; }
        } }
        solid as f32 * 0.25 * e * e
    }
    /// A pit under `hit`: the floor half a metre down (to a level, so floors meet), a ramp up out of it the shortest way to open ground, the way the digger came if that is as good.
    fn pit(&self, hit: Vec3, feet: Vec3, look: Vec3, big: bool) -> Dig {
        let r = if big { 1.15 } else { 0.9 }; let level = |y: f32| ((y - 0.25) * 2.0).floor() * 0.5 + 0.25; let fy = level(hit.y - if big { 0.8 } else { 0.3 });
        let back = { let b = vec2(feet.x - hit.x, feet.z - hit.z); if b.length() > 0.35 { b.normalize() } else { (-vec2(look.x, look.z)).normalize_or(Vec2::X) } };
        // The ground over the head: under a roof the pit stops at it, under the sky it is open all the way up.
        let lid = self.roof_over(hit + Vec3::Y * 0.3, 80.0);
        let open = |p: Vec2, y: f32| ![0.4, 1.0, 1.65].iter().any(|h| self.solid(vec3(p.x, y + h, p.y)));
        // Out where there is room to stand on the ramp, and still is a step further up it: not some pocket on the way.
        let room = |way: Vec2, s: f32| open(vec2(hit.x, hit.z) + way * s, fy + RAMP * (s - r));
        let run = |way: Vec2| { let mut s = r; while s < LONGEST { if room(way, s) && room(way, s + 0.5) { return s; } s += 0.3; } f32::INFINITY };
        let (mut best, mut way, mut long) = (f32::INFINITY, back, f32::INFINITY);
        for (turn, cost) in [(0.0f32, 0.0f32), (0.785, 1.5), (-0.785, 1.5), (1.571, 3.5), (-1.571, 3.5), (2.356, 6.0), (-2.356, 6.0), (3.1416, 8.0)] {
            let w = Vec2::from_angle(turn).rotate(back); let l = run(w); if l + cost < best { (best, way, long) = (l + cost, w, l); }
        }
        if !long.is_finite() { long = match lid { Some(y) => r + (y - fy).max(2.2) / RAMP, None => 30.0 }.min(LONGEST); }
        let top = match lid {
            Some(y) => (y - fy).max(2.2),
            None => { let side = vec2(-way.y, way.x); let mut most = 2.5f32; let mut s = -r; while s <= long + r { for e in [-r, 0.0, r] { let p = vec2(hit.x, hit.z) + way * s + side * e; most = most.max(self.height(p.x, p.y) - fy + 0.6); } s += 0.6; } most }
        }.min(90.0);
        Dig { at: [hit.x, fy, hit.z], r, kind: 1, way: way.to_array(), long, top, rise: RAMP }
    }
    /// What comes up out of `m3` cubic metres of ground of one kind.
    pub(super) fn spoil(&self, of: Ground, m3: f32, at: Vec3, rng: &mut crate::math::Rng) -> Vec<(Item, u16)> {
        let mut out: Vec<(Item, u16)> = vec![];
        let mut give = |i: Item, n: f32, rng: &mut crate::math::Rng| { let k = n.floor() as u16 + rng.chance(n.fract()) as u16; if k > 0 { out.push((i, k)); } };
        match of {
            Ground::Sand | Ground::Mud => { give(Item::Shell, m3 * 0.16, rng); give(Item::Pearl, m3 * 0.0035, rng); give(Item::Scrap, m3 * 0.012, rng); }
            Ground::Soil | Ground::Grass => { give(Item::Seed, m3 * 0.06, rng); give(Item::Stone, m3 * 0.08, rng); }
            Ground::Clay => { give(Item::Scrap, m3 * 0.025, rng); give(Item::Stone, m3 * 0.1, rng); }
            Ground::Coral => { give(Item::Shell, m3 * 0.4, rng); give(Item::Pearl, m3 * 0.008, rng); }
            Ground::Stone | Ground::Marble => { give(Item::Stone, m3 * 0.4, rng); give(Item::Ore, m3 * 0.04, rng); }
            Ground::Lava => { give(Item::Stone, m3 * 0.35, rng); give(Item::Ore, m3 * 0.1, rng); }
            Ground::OreRock => { give(Item::Ore, m3 * 0.35, rng); give(Item::Stone, m3 * 0.2, rng); let deep = self.depth_in(at); if deep > 15.0 { give(Item::Gem, m3 * 0.02 * (deep / super::ORE).min(1.8), rng); } }
            Ground::Ice | Ground::Snow | Ground::Bedrock => {}
        }
        out
    }
    /// What has been dug, at a point: under 0 inside it. Balls run softly into one another; cut shapes keep their corners.
    pub(super) fn dug(&self, p: Vec3) -> f32 {
        let (mut c, mut cut) = (f32::INFINITY, f32::INFINITY); for d in self.digs_by(p.x, p.z) { if d.kind == 0 { c = soft(c, d.far(p)); } else { cut = cut.min(d.far(p)); } } let mut c = c.min(cut).min(2.0);
        // Nothing cuts bedrock.
        if c < 1.0 { let deep = self.world.high(p.x, p.z) - p.y; if deep > 40.0 { c = c.max(deep - super::bedrock(p.x, p.z)); } }
        c
    }
}
/// Whether a tool can cut ground of a kind.
pub(super) fn may_cut(of: Ground, power: u8) -> Result<(), &'static str> {
    if of == Ground::Bedrock { return Err("Bedrock. Nothing cuts that"); }
    if matches!(power, 0 | 3) { match of {
        Ground::Stone | Ground::Lava | Ground::Marble => return Err("That is stone. It wants the pick or the drill"),
        Ground::OreRock => return Err("That is deep rock. It wants the pick or the drill"),
        Ground::Ice => return Err("Solid ice. The pick will start it"),
        _ => {}
    } }
    Ok(())
}
/// A gallery into the wall at `hit`: along the look, its floor at the digger's feet where it can be, level unless they look well up or down.
fn gallery(hit: Vec3, n: Vec3, feet: Vec3, look: Vec3, big: bool) -> Dig {
    let (r, on, top) = if big { (1.1, 2.0, 2.5) } else { (0.85, 1.3, 2.2) };
    let way = vec2(look.x, look.z).try_normalize().filter(|w| w.dot(vec2(n.x, n.z)) < 0.0).unwrap_or_else(|| (-vec2(n.x, n.z)).normalize_or(Vec2::X));
    let up = look.normalize_or_zero().y; let rise = if up > 0.4 { DRIFT } else if up < -0.4 { -DRIFT } else { 0.0 };
    let f = feet.y.clamp(hit.y - 1.9, hit.y - 0.3); let from = vec2(hit.x, hit.z) - way * 0.5;
    Dig { at: [from.x, f, from.y], r, kind: 2, way: way.to_array(), long: 0.5 + on, top, rise }
}
/// Adds the balls that cover one dry dig below the sea's level.
fn cover(f: &mut Flood, d: &Dig) {
    let put = |f: &mut Flood, p: Vec3, r: f32, top: bool| { let key = (fl(p.x * 2.0), fl(p.y * 2.0), fl(p.z * 2.0), top); if f.seen.insert(key, ()).is_none() { f.holes.push([p.x, p.y, p.z, r, top as u8 as f32]); } };
    if d.kind == 0 { let c: Vec3 = d.at.into(); if c.y - d.r < 0.3 { put(f, c, d.r * 1.3, c.y.abs() < d.r * 1.3 + 0.5); } return; }
    let at = |s: f32| vec2(d.at[0], d.at[2]) + Vec2::from(d.way) * s; let r = d.r; let lo = d.bounds().0.y;
    // Across the sea's own level, close set, so the mouth is covered whatever the swell.
    let n = (d.long / (1.2 * r)).ceil().max(1.0) as i32;
    for i in 0..=n { let s = d.long * i as f32 / n as f32; let fl = d.floor(s); if fl < 0.3 && d.roof(fl) > -0.3 { let p = at(s); put(f, vec3(p.x, 0.0, p.y), 1.5 * r, true); } }
    // And under it, level by level down to the floor.
    let n = (d.long / (1.3 * r)).ceil().max(1.0) as i32; let mut y = -1.3 * r;
    while y > lo - 0.65 * r { for i in 0..=n { let s = d.long * i as f32 / n as f32; let fl = d.floor(s); if fl < y + 0.65 * r && d.roof(fl) > y - 0.65 * r { let p = at(s); put(f, vec3(p.x, y, p.y), 1.6 * r, false); } } y -= 1.3 * r; }
}
