//! What is built, met by a body or a look: floors stood on, walls walked into, the part a ray strikes, the dry rooms.
use super::{index::{EDGE, FILL, FLOOR, Index, SIDES, cell_of, foot, part_slot, solid}, shape::{ROOF_RISE, Sh, shape_of, turned, unturned}, *};
use crate::solid::On;

const H: f32 = CELL / 2.0;
/// How much further than a step a stair takes the foot up in one stride: it is steeper than a step is high.
const STRIDE: f32 = 0.35;
/// The most boxes of dry room given out: as many as are drawn.
const MOST_BOXES: usize = 8;

/// A stair's or a ladder's height under a foot at `x` along it, metres over its own.
pub fn climb(id: PartId, x: f32) -> Option<f32> {
    match id { PartId::Stair => Some(RISE * ((x + H) / CELL).clamp(0.0, 1.0)), PartId::Ladder => Some(RISE * (x / (H - 0.1)).clamp(0.0, 1.0)), _ => None }
}
/// What of a part is in the way of a body whose feet are `feet` over its foot: a slope only where it is too high to step up onto.
pub fn in_the_way(id: PartId, s: &Sh, feet: f32) -> Option<(Vec3, Vec3)> {
    if s.leaf { return None; }
    let cut = |rise: f32, give: f32| { let x = -H + ((feet + give) / rise).clamp(0.0, 1.0) * CELL; (x < H - 1e-3).then(|| (vec3(x, s.lo.y, s.lo.z), vec3(H, rise, s.hi.z))) };
    match id { PartId::Stair => cut(RISE, 0.95), PartId::Ladder => None, PartId::Roof => { let x = H - ((feet + 0.65) / ROOF_RISE).clamp(0.0, 1.0) * CELL; (x > -H + 1e-3).then(|| (s.lo, vec3(x, ROOF_RISE, s.hi.z))) } _ => Some((s.lo, s.hi)) }
}
/// How to move an upright body at `b` (radius `r`, height `h`) out of a box, the shortest way; `edge`: never up onto it.
fn clear(lo: Vec3, hi: Vec3, b: Vec3, r: f32, h: f32, edge: bool) -> Option<Vec3> {
    if b.y + 0.02 >= hi.y || b.y + h <= lo.y { return None; }
    let d = vec3(b.x - b.x.clamp(lo.x, hi.x), 0.0, b.z - b.z.clamp(lo.z, hi.z));
    let l = d.length();
    if l >= r { return None; }
    let side = if l > 1e-5 { d / l * (r - l) } else {
        let ways = [(hi.x - b.x, Vec3::X), (b.x - lo.x, Vec3::NEG_X), (hi.z - b.z, Vec3::Z), (b.z - lo.z, Vec3::NEG_Z)];
        let w = ways.iter().min_by(|a, b| a.0.total_cmp(&b.0))?;
        w.1 * (w.0 + r)
    };
    let (up, down, across) = (hi.y - b.y, b.y + h - lo.y, side.length());
    if !edge && up <= across && up <= 0.4 { return Some(Vec3::Y * up); }
    if down <= across { return Some(Vec3::NEG_Y * down); }
    Some(side)
}

impl Structure {
    pub(super) fn ix(&self) -> &Index { self.run.ix.get_or_init(|| Index::new(&self.parts, self.pos.y)) }
    /// Whether a point of the world could be within `pad` metres of it: asked before anything that costs more.
    fn about(&self, p: Vec3, pad: f32) -> bool { let r = self.ix().reach + pad; !self.ix().empty && (p - self.pos).length_squared() <= r * r }
    /// A point of the world in its own metres, if it is within `pad` of what it has.
    fn own(&self, p: Vec3, pad: f32) -> Option<Vec3> {
        if !self.about(p, pad + 1.0) { return None; }
        let q = self.root().inverse().transform_point3(p);
        self.ix().near(q, pad).then_some(q)
    }
    /// A deck over a stair or a ladder has a hatch in it.
    fn hatch(&self, n: usize) -> bool {
        self.parts.get(n).is_some_and(|p| spec(p.id).slot == Slot::Floor && self.ix().at(p.cell - IVec3::Y, FILL).and_then(|n| self.parts.get(n)).is_some_and(|q| solid(q) && matches!(q.id, PartId::Stair | PartId::Ladder)))
    }
    /// Whether a stair or a ladder comes up to a deck.
    fn landing(&self, c: IVec3) -> bool {
        SIDES.iter().enumerate().any(|(e, side)| self.ix().at(c - *side - IVec3::Y, FILL).and_then(|n| self.parts.get(n)).is_some_and(|p| solid(p) && p.turn as usize % 4 == e && matches!(p.id, PartId::Stair | PartId::Ladder)))
    }
    /// Every part that could touch a point's cell: its own, the walls on its sides, the deck over it.
    fn touching(&self, c: IVec3, mut f: impl FnMut(usize, &Part)) {
        let ix = self.ix();
        let mut go = |n: Option<usize>| if let Some(n) = n { if let Some(p) = self.parts.get(n) { f(n, p); } };
        for s in 0..6 { go(ix.at(c, s)); }
        for (e, side) in SIDES.iter().enumerate() { go(ix.at(c + *side, EDGE + (e + 2) % 4)); }
        go(ix.at(c + IVec3::Y, FLOOR));
    }
    /// The part a point of its own metres is inside, built or only marked as `marks` says.
    pub(super) fn part_at(&self, q: Vec3, marks: bool) -> Option<usize> {
        let mut got = None;
        self.touching(cell_of(q), |n, p| {
            if got.is_some() || (!marks && !solid(p)) || spec(p.id).walk == Walk::None || self.hatch(n) { return; }
            let l = unturned(p.turn, q - foot(p.cell));
            if shape_of(p).iter().any(|s| !s.leaf && s.holds(l)) { got = Some(n); }
        });
        got
    }
    fn floor_under(&self, q: Vec3, down: f32) -> Option<(f32, On)> {
        let ix = self.ix();
        let c = cell_of(q);
        let mut best: Option<(f32, On)> = None;
        let mut offer = |y: f32, extra: f32, on: On| if y <= q.y + extra + 1e-3 && y >= q.y - down - 1e-3 && best.is_none_or(|b| y > b.0) { best = Some((y, on)); };
        let low = (((q.y - down) / RISE).floor() as i32).saturating_sub(1).max(ix.lo.y);
        for y in (low..=c.y.saturating_add(1).min(ix.hi.y)).rev() {
            let at = IVec3::new(c.x, y, c.z);
            let Some(all) = ix.all(at) else { continue };
            let base = y as f32 * RISE;
            let part = |s: usize| self.parts.get(all[s] as usize).filter(|p| solid(p));
            if part(FLOOR).is_some_and(|p| spec(p.id).walk == Walk::Stand) && !self.hatch(all[FLOOR] as usize) { offer(base, 0.0, On::Deck); }
            if let Some(p) = part(FILL) {
                let l = unturned(p.turn, q - foot(at));
                if let Some(h) = climb(p.id, l.x) { offer(base + h, STRIDE, On::Stair); }
                else if spec(p.id).walk != Walk::None {
                    for s in shape_of(p) { if !s.leaf && l.x >= s.lo.x && l.x <= s.hi.x && l.z >= s.lo.z && l.z <= s.hi.z { offer(base + s.top(l.x), if s.ramp.is_some() { 0.2 } else { 0.0 }, On::Deck); } }
                }
            }
        }
        best
    }
    fn push_own(&self, q: Vec3, r: f32, h: f32) -> Vec3 {
        let mut at = q;
        let pad = r + 0.1;
        for _ in 0..5 {
            let (lo, hi) = (cell_of(at - vec3(pad, 0.1, pad)), cell_of(at + vec3(pad, h + 0.2, pad)));
            let (lo, hi) = (lo.max(self.ix().lo - IVec3::ONE), hi.min(self.ix().hi + IVec3::ONE));
            let mut moved = false;
            for y in lo.y..=hi.y { for z in lo.z..=hi.z { for x in lo.x..=hi.x {
                let Some(all) = self.ix().all(IVec3::new(x, y, z)) else { continue };
                for &n in all {
                    let Some(p) = self.parts.get(n as usize).filter(|p| solid(p) && spec(p.id).walk != Walk::None) else { continue };
                    if self.hatch(n as usize) { continue; }
                    let edge = spec(p.id).slot == Slot::Edge;
                    // The deck a stair comes up to is stepped onto from it, not walked into.
                    if spec(p.id).slot == Slot::Floor && at.y > p.cell.y as f32 * RISE - 1.1 && self.landing(p.cell) { continue; }
                    for s in shape_of(p) {
                        let l = unturned(p.turn, at - foot(p.cell));
                        if let Some((a, b)) = in_the_way(p.id, s, l.y) {
                            if let Some(v) = clear(a, b, l, r, h, edge) { at += turned(p.turn, v) * 1.0005; moved = true; }
                        }
                    }
                }
            } } }
            if !moved { break; }
        }
        at - q
    }
    /// The first part along a ray of its own metres, nearer than `far`.
    fn strike(&self, o: Vec3, d: Vec3, far: f32) -> Option<(f32, Vec3, usize)> {
        let ix = self.ix();
        if ix.empty { return None; }
        let (a, b) = ix.bounds();
        let (a, b) = (a - 0.1, b + 0.1);
        let inv = d.recip();
        let (t0, t1) = ((a - o) * inv, (b - o) * inv);
        let pick = |t: Vec3, o: f32| Vec3::select(t.is_nan_mask(), Vec3::splat(o), t);
        let start = pick(t0.min(t1), f32::NEG_INFINITY).max_element().max(0.0);
        let end = pick(t0.max(t1), f32::INFINITY).min_element().min(far);
        if start > end { return None; }
        let size = vec3(CELL, RISE, CELL);
        let mut c = cell_of(o + d * (start + 1e-4));
        let step = IVec3::new(d.x.signum() as i32, d.y.signum() as i32, d.z.signum() as i32);
        let next = |c: i32, s: i32, size: f32, o: f32, inv: f32| if inv.is_finite() { ((c + s.max(0)) as f32 * size - o) * inv } else { f32::INFINITY };
        let mut best: Option<(f32, Vec3, usize)> = None;
        // Never more cells than the box is long, whatever the ray.
        let most = (ix.hi - ix.lo).element_sum().saturating_add(16);
        for _ in 0..most {
            self.touching(c, |n, p| for s in shape_of(p) {
                if let Some((t, w)) = s.ray(unturned(p.turn, o - foot(p.cell)), unturned(p.turn, d)) { if t <= far && best.is_none_or(|b| t < b.0) { best = Some((t, turned(p.turn, w), n)); } }
            });
            let t = vec3(next(c.x, step.x, size.x, o.x, inv.x), next(c.y, step.y, size.y, o.y, inv.y), next(c.z, step.z, size.z, o.z, inv.z));
            let out = t.min_element();
            if best.is_some_and(|b| b.0 <= out) || out > end { break; }
            if t.x <= out { c.x += step.x; } else if t.y <= out { c.y += step.y; } else { c.z += step.z; }
        }
        best
    }
    /// How high the sea stands in the room a cell is in (its own metres), if it is in one.
    pub(super) fn sea_in(&self, c: IVec3) -> Option<f32> { let ix = self.ix(); let room = ix.rooms.get(ix.room(c)?)?; Some(room.level(self.held(room.cell), self.pos.y)) }
    pub(super) fn held(&self, room: IVec3) -> f32 { self.sea.iter().find(|s| s.0 == room).map_or(0.0, |s| s.1) }
}

impl Works {
    /// The highest floor at or under a point, no more than `down` under it. A stair is offered a little over it too: it climbs faster than a step.
    pub fn floor(&self, p: Vec3, down: f32) -> Option<Floor> {
        if !p.is_finite() || !down.is_finite() { return None; }
        let mut best: Option<Floor> = None;
        for s in &self.list {
            let Some(q) = s.own(p, down.max(0.0) + 0.6) else { continue };
            let Some((y, on)) = s.floor_under(q, down) else { continue };
            let l = vec3(q.x, y, q.z);
            let w = s.root().transform_point3(l);
            if best.is_none_or(|b| w.y > b.y) { best = Some(Floor { y: w.y, on, vel: s.vel_at(l), of: s.id }); }
        }
        best
    }
    /// How to move an upright body (its foot at `p`, radius `r`, height `h`) so that it stands in nothing built.
    pub fn push(&self, p: Vec3, r: f32, h: f32) -> Vec3 {
        if !p.is_finite() || !r.is_finite() || !h.is_finite() { return Vec3::ZERO; }
        let (r, h) = (r.clamp(0.0, 6.0), h.clamp(0.0, 12.0));
        let mut out = Vec3::ZERO;
        for s in &self.list {
            let Some(q) = s.own(p + out, r + h + 0.2) else { continue };
            let v = s.push_own(q, r, h);
            if v != Vec3::ZERO { out += s.root().transform_vector3(v); }
        }
        out
    }
    pub fn inside(&self, p: Vec3) -> bool { p.is_finite() && self.list.iter().any(|s| s.own(p, 0.1).is_some_and(|q| s.part_at(q, false).is_some())) }
    /// In a room that is shut, over whatever sea is still in it.
    pub fn dry(&self, p: Vec3) -> bool {
        p.is_finite() && self.list.iter().any(|s| !s.ix().rooms.is_empty() && s.own(p, 0.0).is_some_and(|q| s.sea_in(cell_of(q)).is_some_and(|top| q.y > top)))
    }
    /// Boxes the sea is not drawn in: the dry of every room under it, biggest first. A room turned against the world's axes is cut in slices, so its boxes keep near its walls.
    pub fn dry_boxes(&self) -> Vec<(Vec3, Vec3)> {
        let mut own: Vec<(&Structure, Vec3, Vec3)> = vec![];
        for s in &self.list {
            for room in &s.ix().rooms {
                let held = s.held(room.cell);
                if room.air(held, s.pos.y) <= 0.0 { continue; }
                let top = room.level(held, s.pos.y);
                for (a, b) in &room.boxes {
                    let size = vec3(CELL, RISE, CELL);
                    let (mut lo, hi) = (a.as_vec3() * size, (*b + IVec3::ONE).as_vec3() * size);
                    if s.pos.y + lo.y >= 0.0 || top >= hi.y { continue; }
                    lo.y = lo.y.max(top);
                    own.push((s, lo, hi));
                }
            }
        }
        own.sort_by(|a, b| (b.2 - b.1).element_product().total_cmp(&(a.2 - a.1).element_product()));
        own.truncate(MOST_BOXES);
        let each = MOST_BOXES / own.len().max(1);
        let mut out = vec![];
        for (s, lo, hi) in own {
            let root = s.root();
            let skew = (s.yaw.rem_euclid(PI / 2.0)).min(PI / 2.0 - s.yaw.rem_euclid(PI / 2.0));
            let n = if skew < 0.01 { 1 } else { each };
            let along = if hi.x - lo.x >= hi.z - lo.z { Vec3::X } else { Vec3::Z };
            let step = (hi - lo) * along / n as f32;
            for k in 0..n {
                let (a, b) = (lo + step * k as f32, if n == 1 { hi } else { hi * (Vec3::ONE - along) + (lo + step * (k + 1) as f32) * along });
                let (mut w0, mut w1) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
                for m in 0..8 { let q = root.transform_point3(vec3(if m & 1 == 0 { a.x } else { b.x }, if m & 2 == 0 { a.y } else { b.y }, if m & 4 == 0 { a.z } else { b.z })); w0 = w0.min(q); w1 = w1.max(q); }
                out.push((w0, w1));
            }
        }
        out
    }
    /// The first part along a ray, what is only marked too: so that a mark can be looked at and taken away.
    pub fn raycast(&self, from: Vec3, dir: Vec3, far: f32) -> Option<Hit> {
        let d = dir.normalize_or_zero();
        if !from.is_finite() || d == Vec3::ZERO || far.is_nan() { return None; }
        let mut best: Option<Hit> = None;
        for s in &self.list {
            let far = best.map_or(far, |b| b.t);
            // Past it, or never near it.
            let (to, reach) = (s.pos - from, s.ix().reach + 1.0);
            let on = to.dot(d);
            if on < -reach || on - reach > far || (to - d * on).length_squared() > reach * reach { continue; }
            let root = s.root();
            let back = root.inverse();
            if let Some((t, n, part)) = s.strike(back.transform_point3(from), back.transform_vector3(d), far) {
                best = Some(Hit { t, at: from + d * t, normal: root.transform_vector3(n), structure: s.id, part });
            }
        }
        best
    }
    /// The nearest built part of a kind within reach of a point: (structure, index, where).
    pub fn near(&self, p: Vec3, r: f32, id: PartId) -> Option<(u32, usize, Vec3)> {
        if !p.is_finite() { return None; }
        let mut best: Option<(f32, (u32, usize, Vec3))> = None;
        for s in &self.list {
            if !s.about(p, r) { continue; }
            let root = s.root();
            for (n, q) in s.parts.iter().enumerate().filter(|(_, q)| q.id == id && q.built >= 1.0) {
                let w = root.transform_point3(foot(q.cell) + if part_slot(q) >= EDGE { turned(q.turn, Vec3::X * H) } else { Vec3::ZERO });
                let d = (w - p).with_y(((w.y - p.y).abs() - 1.0).max(0.0)).length();
                if d <= r && best.is_none_or(|b| d < b.0) { best = Some((d, (s.id, n, w))); }
            }
        }
        best.map(|b| b.1)
    }
}
