//! Where the part in hand goes: the natural place nearest what is looked at, and why not, when it cannot (works.ts snapIn, landbuild.ts).
use super::{index::{EDGE, FILL, FLOOR, Index, NONE, SIDES, cell_of, foot, part_slot, placed, slot_of, wants_under, wants_waterline}, shape::{shape, turned, unturned}, touch::{climb, in_the_way}, *};
use glam::Quat;

/// How near the aim a place must be to be snapped to, metres; and, for a deck or a pontoon, how far out over open water one still goes on from the last.
const SNAP: f32 = 1.62;
const OUT: f32 = 3.2;
/// How much less height counts than distance across.
const UPRIGHT: f32 = 0.6;
/// From the middle of a cell, metres: the aim is on what is there, not on its edge.
const MIDDLE: f32 = 0.375;
const FAR: f32 = 14.0;
/// The most parts there can be.
const MOST: usize = 20_000;

pub const TAKEN: &str = "A part is there already";
pub const STANDING: &str = "Somebody is standing there";
pub const FULL: &str = "No more parts can be built";
pub const BURIED: &str = "That is inside the ground";
pub const LOOSE: &str = "Nothing to fix it to: start on a deck or a pontoon";
pub const OVERLAP: &str = "Another build is in the way";
pub const REACH: &str = "Out of the drones' reach: build a Drone dock nearer";
pub const UNDER: &str = "That goes under the water";
pub const WATERLINE: &str = "That goes at the waterline";
pub const DECK: &str = "It needs a deck to stand on";
pub const WALL: &str = "It needs a wall to lean on";
pub const BEARING: &str = "It needs walls or another roof to rest on";

pub fn foundation(id: PartId) -> bool { matches!(id, PartId::Floor | PartId::Float | PartId::Ballast | PartId::Glassfloor) }
/// Fills its cell, so that its top is a deck.
pub fn filled(id: PartId) -> bool { matches!(id, PartId::Float | PartId::Ballast | PartId::Glassblock) }
/// Hangs in the water from what is beside or over it.
fn hangs(id: PartId) -> bool { matches!(id, PartId::Pen | PartId::Mussel | PartId::Kelp | PartId::Wave | PartId::Dredge) }
fn props(id: PartId) -> bool { filled(id) || hangs(id) || matches!(id, PartId::Post | PartId::Leg | PartId::Stair | PartId::Ladder) }
/// Set down with its front to whoever lays it; a roof with its eave to them, rising away.
fn backed(id: PartId) -> bool { use PartId::*; matches!(id, Roof | Bunk | Workbench | Labbench | Desk | Cot | Stall | Chest) }
/// A tall thing on an edge, that shuts off what is behind it.
fn tall(id: PartId) -> bool { spec(id).slot == Slot::Edge && spec(id).kg >= 60.0 }

/// Whether two parts hold on to one another where they stand.
pub fn joined(a: &Part, b: &Part) -> bool {
    use Slot::*;
    if !placed(a.cell) || !placed(b.cell) { return false; }
    let (sa, sb) = (spec(a.id).slot, spec(b.id).slot);
    let d = b.cell - a.cell;
    let flat = d.x.abs() + d.z.abs();
    // The two cells an edge lies between.
    let borders = |e: &Part, c: IVec3| c == e.cell || c == e.cell + SIDES[(e.turn % 4) as usize];
    match (sa, sb) {
        (Floor, Floor) => d.y == 0 && flat == 1,
        (Floor, Edge) => borders(b, a.cell) || borders(b, a.cell - IVec3::Y),
        (Floor, Fill) => d == IVec3::ZERO
            || (d == IVec3::NEG_Y && props(b.id))
            || (filled(b.id) && flat == 1 && (d.y == 0 || d.y == -1))
            || (hangs(b.id) && flat == 1 && d.y == -1)
            || (climb(b.id, 0.0).is_some() && b.cell + SIDES[(b.turn % 4) as usize] + IVec3::Y == a.cell),
        (Edge, Edge) => {
            let over = |y: i32| borders(a, b.cell - IVec3::Y * y) && borders(a, b.cell + SIDES[(b.turn % 4) as usize] - IVec3::Y * y);
            over(1) || over(-1) || (d.y == 0 && [a.cell, a.cell + SIDES[(a.turn % 4) as usize]].iter().any(|&c| borders(b, c)))
        }
        (Edge, Fill) => borders(a, b.cell) || (b.id == PartId::Roof && borders(a, b.cell - IVec3::Y)) || (filled(b.id) && borders(a, b.cell + IVec3::Y)),
        (Fill, Fill) => {
            let six = flat + d.y.abs() == 1;
            (six && (filled(a.id) || filled(b.id))) || (a.id == PartId::Roof && b.id == PartId::Roof && flat == 1 && d.y.abs() <= 1) || (flat == 0 && d.y.abs() == 1 && props(a.id) && props(b.id))
        }
        (Edge, Floor) | (Fill, Floor) | (Fill, Edge) => joined(b, a),
    }
}
/// Whether `b`, joined to `a`, is what `a` may stand on or hang from.
fn holds(a: &Part, b: &Part) -> bool {
    let (sb, up) = (spec(b.id).slot, b.cell.y - a.cell.y);
    let deck = (sb == Slot::Floor && b.cell == a.cell) || (filled(b.id) && b.cell == a.cell - IVec3::Y);
    match spec(a.id).slot {
        Slot::Floor => sb != Slot::Fill || props(b.id),
        Slot::Edge => match sb { Slot::Floor => up == 0 || up == 1, Slot::Edge => up == -1 && tall(b.id), Slot::Fill => filled(b.id) && up == -1 },
        Slot::Fill if filled(a.id) => sb == Slot::Floor || filled(b.id),
        Slot::Fill => match a.id {
            PartId::Roof => (sb == Slot::Edge && tall(b.id)) || b.id == PartId::Roof || filled(b.id) || b.id == PartId::Post,
            PartId::Awning => sb == Slot::Edge || b.id == PartId::Post,
            PartId::Post | PartId::Leg => deck || b.id == a.id || (sb == Slot::Floor && up == 1),
            id if hangs(id) => sb == Slot::Floor || filled(b.id),
            _ => deck,
        },
    }
}
fn around(parts: &[Part], ix: &Index, c: IVec3, mut f: impl FnMut(usize, &Part) -> bool) -> bool {
    if !placed(c) { return false; }
    for y in -1..=1 { for z in -1..=1 { for x in -1..=1 {
        if let Some(all) = ix.all(c + IVec3::new(x, y, z)) { for &n in all { if n != NONE { if let Some(p) = parts.get(n as usize) { if f(n as usize, p) { return true; } } } } }
    } } }
    false
}
/// Whether a part would be held by what is there, were it to stand where it says.
pub fn fixed(parts: &[Part], ix: &Index, a: &Part) -> bool { around(parts, ix, a.cell, |_, b| (b.cell != a.cell || part_slot(b) != part_slot(a)) && joined(a, b) && holds(a, b)) }
/// The parts joined to one, by their numbers.
pub fn neighbours(parts: &[Part], ix: &Index, n: usize, out: &mut Vec<usize>) {
    if let Some(a) = parts.get(n) { around(parts, ix, a.cell, |m, b| { if m != n && joined(a, b) { out.push(m); } false }); }
}

struct Snap { cell: IVec3, turn: u8, d: f32 }
/// Which way somebody looks, as a part's turn counts it.
fn facing(d: Vec3) -> u8 { ((yaw_of(d) / (PI / 2.0)).round() as i32).rem_euclid(4) as u8 }

impl Structure {
    /// How much less (or, under nought, more) natural a place is than its distance says, metres.
    fn taste(&self, a: &Part, from: IVec3) -> f32 {
        let ix = self.ix();
        let get = |c: IVec3, s: usize| ix.at(c, s).and_then(|n| self.parts.get(n));
        let walls = |c: IVec3| (0..4).filter(|&e| ix.edge(c, e).and_then(|n| self.parts.get(n)).is_some_and(|p| tall(p.id))).count();
        let mut d = 0.0;
        match a.id {
            // A roof goes on the walls, not in the room between them.
            PartId::Roof => { let n = walls(a.cell - IVec3::Y); d += 0.5 - 0.15 * n as f32; if walls(a.cell) > 0 { d += 1.2; } }
            // Nor does the deck over a room go outside it.
            PartId::Floor | PartId::Glassfloor => d -= 0.15 * walls(a.cell - IVec3::Y) as f32,
            // A pontoon belongs in the water, unless the base stands on land.
            PartId::Float | PartId::Ballast if !self.grounded => if self.pos.y + a.cell.y as f32 * RISE > -0.5 { d += 0.9; },
            _ => {}
        }
        // Nothing goes to the far side of a wall that is looked at.
        let side = a.cell - from;
        if spec(a.id).slot != Slot::Edge {
            if let Some(e) = SIDES.iter().position(|s| *s == side.with_y(0)) { if ix.edge(from.with_y(a.cell.y), e).and_then(|n| self.parts.get(n)).is_some_and(|p| tall(p.id)) { d += 0.6; } }
        }
        if spec(a.id).slot == Slot::Edge {
            // On the deck's own side of its line, and over the wall it goes on from.
            if get(a.cell, FLOOR).is_some() || get(a.cell - IVec3::Y, FILL).is_some_and(|p| filled(p.id)) { d -= 0.05; }
            if get(a.cell - IVec3::Y, EDGE + a.turn as usize).is_some() { d -= 0.06; }
        }
        d
    }
    /// The place nearest a point of its own metres that the part would be held at.
    fn snap(&self, hand: BarSlot, p: Vec3, look: u8, turn: u8, reach: f32) -> Option<Snap> {
        let ix = self.ix();
        let s = spec(hand.id);
        if ix.empty || !ix.near(p, reach + CELL) { return None; }
        let c = cell_of(p);
        let facing = (look + turn + if backed(hand.id) { 2 } else { 0 }) % 4;
        let mut a = Part::new(hand, c, facing);
        let fits = |a: &Part| {
            let (low, high) = (self.pos.y + a.cell.y as f32 * RISE, self.pos.y + (a.cell.y + 1) as f32 * RISE);
            match s.needs { "under" => wants_under(low, high), "waterline" => wants_waterline(low, high), _ => true }
        };
        let m = foot(c);
        let centred = (p.x - m.x).abs() < MIDDLE && (p.z - m.z).abs() < MIDDLE;
        // Looked at in the middle of what is there already: a deck goes on the way one faces, if it can; else the place is taken, and shown so.
        let stands = s.slot == Slot::Fill && !matches!(hand.id, PartId::Roof | PartId::Awning);
        if s.slot != Slot::Edge && (centred || stands) && ix.at(c, slot_of(hand.id, 0)).is_some() && !filled(hand.id) {
            if s.slot == Slot::Floor {
                a.cell = c + SIDES[look as usize];
                if ix.at(a.cell, FLOOR).is_none() && fixed(&self.parts, ix, &a) { return Some(Snap { cell: a.cell, turn: facing, d: 0.0 }); }
            }
            return Some(Snap { cell: c, turn: facing, d: 0.0 });
        }
        let span = (reach / CELL).ceil() as i32 + 1;
        let mut best: Option<Snap> = None;
        for dy in -1..=1 { for dz in -span..=span { for dx in -span..=span {
            let cell = c + IVec3::new(dx, dy, dz);
            let f = foot(cell);
            a.cell = cell;
            if s.slot != Slot::Edge && ix.at(cell, slot_of(hand.id, 0)).is_some() { continue; }
            for e in 0..if s.slot == Slot::Edge { 4 } else { 1 } {
                let mut at = f;
                if s.slot == Slot::Edge { a.turn = e; at += turned(e, Vec3::X * (CELL / 2.0)); } else { a.turn = facing; if filled(hand.id) { at.y += RISE / 2.0; } }
                let away = vec3(at.x - p.x, (at.y - p.y) * UPRIGHT, at.z - p.z).length();
                if away > reach + 0.6 { continue; }
                // The line taken already, from this side or the other: a wall is not stood against a wall.
                if s.slot == Slot::Edge && ix.edge(cell, e as usize).is_some() { continue; }
                let mut d = away + self.taste(&a, c);
                if cell == c { d -= 0.24; }
                if s.slot == Slot::Edge && e == facing { d -= if turn % 4 != 0 { 0.9 } else if centred { 0.5 } else { 0.14 }; }
                if d > reach || best.as_ref().is_some_and(|b| b.d <= d) || !fits(&a) || !fixed(&self.parts, ix, &a) { continue; }
                best = Some(Snap { cell, turn: a.turn, d });
            }
        } } }
        best
    }
    /// Where a ray of its own metres comes down to the level the part would be laid at: under the planks for a pontoon or a line, else the deck next under the eye.
    fn level(&self, id: PartId, o: Vec3, d: Vec3) -> Option<(f32, Vec3)> {
        if d.y > -0.02 { return None; }
        let ix = self.ix();
        let wet = !self.grounded && (matches!(id, PartId::Float | PartId::Ballast) || hangs(id));
        let y = if wet { -self.pos.y + 0.02 } else { (((o.y - 0.3) / RISE).floor()).clamp(ix.lo.y as f32, (ix.hi.y + 1) as f32) * RISE + 0.01 };
        let t = (y - o.y) / d.y;
        (t >= 0.0 && t <= FAR).then(|| (t, o + d * t))
    }
}

impl Part {
    pub fn new(hand: BarSlot, cell: IVec3, turn: u8) -> Self { Self { id: hand.id, cell, turn: turn % 4, style: hand.style, paint: hand.paint, mark: 1, pass: false, built: 1.0, stock: 0.0 } }
}

/// Where a structure begun at a point lies: its first cell's foot-centre there, turned `yaw`.
fn frame(at: Vec3, yaw: f32) -> Mat4 {
    let q = Quat::from_rotation_y(-yaw);
    Mat4::from_rotation_translation(q, at - q * vec3(CELL / 2.0, 0.0, CELL / 2.0))
}

impl Works {
    /// Where the part in hand would go, looked at along a ray: snaps to what is built, or founds a new structure (decks and pontoons only).
    #[allow(clippy::too_many_arguments)]
    pub fn aim(&self, from: Vec3, dir: Vec3, hand: BarSlot, turn: u8, land: &Land, water: Water, bodies: &[Vec3]) -> Option<Ghost> {
        let d = dir.normalize_or_zero();
        if !from.is_finite() || d == Vec3::ZERO { return None; }
        let hit = self.raycast(from, d, FAR);
        let ground = land.raycast(from, d, hit.map_or(FAR, |h| h.t)).filter(|g| g.0.is_finite());
        let solid = hit.map_or(FAR, |h| h.t).min(ground.map_or(FAR, |g| g.0));
        let near = || self.list.iter().filter(|s| !s.ix().empty && (s.pos - from).length() < s.ix().reach + FAR + 2.0);
        // The best of every structure for a point of the world each: what was struck is liked the more.
        let best = |reach: f32, at: &dyn Fn(&Structure, Vec3, Vec3) -> Option<Vec3>| {
            let mut best: Option<(f32, &Structure, Snap)> = None;
            for s in near() {
                let back = s.root().inverse();
                let (o, w) = (back.transform_point3(from), back.transform_vector3(d));
                let Some(p) = at(s, o, w) else { continue };
                let Some(n) = s.snap(hand, p, facing(w), turn, reach) else { continue };
                let k = n.d - if hit.is_some_and(|h| h.structure == s.id && h.t <= solid) { 0.36 } else { 0.0 };
                if best.as_ref().is_none_or(|b| k < b.0) { best = Some((k, s, n)); }
            }
            best
        };
        let ghost = |s: &Structure, n: Snap| {
            let part = Part::new(hand, n.cell, n.turn);
            let root = s.root();
            let refusal = self.why_not(Some(s), s.pos.y, &root, &part, land, bodies);
            Some(Ghost { structure: Some(s.id), root, part, refusal, grounded: s.grounded })
        };
        let wide = foundation(hand.id) || hangs(hand.id);
        // What is struck, a hair short of it. Where a level comes first (a pontoon's, at the water), that is looked at.
        let level = |s: &Structure, o: Vec3, w: Vec3| s.level(hand.id, o, w).filter(|l| l.0 <= solid + 0.04).map(|l| l.1);
        if solid < FAR {
            if let Some((_, s, n)) = best(SNAP, &|_, o, w| Some(o + w * (solid - 0.07).max(0.0))) { return ghost(s, n); }
        }
        if let Some((_, s, n)) = best(SNAP, &level) { return ghost(s, n); }
        if wide { if let Some((_, s, n)) = best(OUT, &level) { return ghost(s, n); } }
        // Through the air: an upper deck over an open room, a roof past the head of a wall.
        let mut t = if foundation(hand.id) && d.y < -0.05 { FAR } else { 1.0 };
        while t < solid.min(8.0) {
            if let Some((_, s, n)) = best(0.8, &|_, o, w| Some(o + w * t)) { return ghost(s, n); }
            t += 0.5;
        }
        // Nothing to go on from: begun anew on the ground or the water, or shown where it cannot be.
        let drowned = from.y < water.height(from.x, from.z);
        let sea = if drowned {
            (from.y > -3.0 && ground.is_none()).then(|| from + d * 2.5)
        } else { (d.y < -0.02).then(|| from + d * (-from.y / d.y)).filter(|p| (*p - from).length() <= solid) };
        let yaw = yaw_of(d) + turn as f32 * PI / 2.0;
        let (root, cell, grounded) = match (sea, ground) {
            (Some(p), _) => {
                let bed = land.height(p.x, p.z);
                if bed > -2.3 { (frame(vec3(p.x, if spec(hand.id).slot == Slot::Floor { (bed + 0.1).max(DECK_Y) } else { bed + 0.05 }, p.z), yaw), IVec3::ZERO, true) }
                else { (frame(vec3(p.x, DECK_Y + water.moored(p.x, p.z).0, p.z), yaw), IVec3::new(0, if filled(hand.id) { -1 } else { 0 }, 0), false) }
            }
            (None, Some((t, _))) => {
                let p = from + d * t;
                // On the highest of the ground under it, so that no corner is in the hill.
                let r = frame(p, yaw);
                let top = [(0.0, 0.0), (0.0, CELL), (CELL, 0.0), (CELL, CELL)].iter().map(|&(x, z)| r.transform_point3(vec3(x, 1.5, z))).filter_map(|c| land.floor_under(c, 3.0)).fold(p.y, f32::max);
                (frame(vec3(p.x, top + if spec(hand.id).slot == Slot::Floor { 0.1 } else { 0.02 }, p.z), yaw), IVec3::ZERO, true)
            }
            _ => match hit { Some(h) => (frame(h.at, yaw), IVec3::ZERO, false), None => return None },
        };
        let part = Part::new(hand, cell, 0);
        let base = if grounded { root.w_axis.y } else { DECK_Y };
        let refusal = if !foundation(hand.id) || (sea.is_none() && ground.is_none()) { self.loose(hand.id, hit) } else { self.why_not(None, base, &root, &part, land, bodies) };
        Some(Ghost { structure: None, root, part, refusal, grounded })
    }
    /// What a part that found no place is told.
    fn loose(&self, id: PartId, hit: Option<Hit>) -> &'static str {
        match (spec(id).needs, spec(id).slot) {
            ("under", _) => UNDER,
            ("waterline", _) => WATERLINE,
            _ if hit.is_none() => LOOSE,
            (_, Slot::Fill) if id == PartId::Roof => BEARING,
            (_, Slot::Fill) if id == PartId::Awning => WALL,
            (_, Slot::Fill) => DECK,
            _ => LOOSE,
        }
    }
    /// Why a part cannot go where it is shown; "" where it can.
    fn why_not(&self, on: Option<&Structure>, base: f32, root: &Mat4, part: &Part, land: &Land, bodies: &[Vec3]) -> &'static str {
        if let Some(s) = on { if s.ix().at(part.cell, part_slot(part)).is_some() { return TAKEN; } }
        if self.list.iter().map(|s| s.parts.len()).sum::<usize>() >= MOST { return FULL; }
        let f = foot(part.cell);
        let world = |q: Vec3| root.transform_point3(q);
        let slot = spec(part.id).slot;
        let half = CELL / 2.0;
        let (points, high): (&[(f32, f32)], f32) = match slot { Slot::Floor => (&[(0.0, 0.0), (-0.6, -0.6), (0.6, -0.6), (-0.6, 0.6), (0.6, 0.6)], 0.3), Slot::Fill => (&[(0.0, 0.0), (-0.4, -0.4), (0.4, -0.4), (-0.4, 0.4), (0.4, 0.4)], 0.5), Slot::Edge => (&[(half, 0.0)], 1.0) };
        if points.iter().any(|&(x, z)| land.solid(world(f + turned(part.turn, vec3(x, high, z))))) { return BURIED; }
        // Inside a part of another build.
        let tests: &[f32] = match slot { Slot::Floor => &[-0.05], _ => &[0.5, 1.5, 2.5] };
        for s in &self.list {
            if on.is_some_and(|o| o.id == s.id) || (s.pos - world(f)).length() > s.ix().reach + 4.0 { continue; }
            let back = s.root().inverse() * *root;
            for &y in tests { for a in [-0.54, 0.0, 0.54] { for b in if slot == Slot::Edge { &[0.75][..] } else { &[-0.54, 0.0, 0.54][..] } {
                if s.part_at(back.transform_point3(f + turned(part.turn, vec3(*b, y, a))), true).is_some() { return OVERLAP; }
            } } }
        }
        if spec(part.id).walk != Walk::None {
            let back = root.inverse();
            for b in bodies.iter().filter(|b| b.is_finite()) {
                let l = unturned(part.turn, back.transform_point3(*b) - f);
                for s in shape(part.id) {
                    let Some((lo, hi)) = in_the_way(part.id, s, l.y) else { continue };
                    let far = vec3(l.x - l.x.clamp(lo.x, hi.x), 0.0, l.z - l.z.clamp(lo.z, hi.z)).length();
                    if far < 0.2 && l.y + 0.1 < hi.y && l.y + 1.6 > lo.y { return STANDING; }
                }
            }
        }
        if drowned(base, part.cell) && !self.drones_reach(world(f + Vec3::Y * 1.5)) { return REACH; }
        ""
    }
}
/// Wholly under the water: the drones' to build, not a hand's.
pub fn drowned(base: f32, c: IVec3) -> bool { base + (c.y + 1) as f32 * RISE < 0.0 }
