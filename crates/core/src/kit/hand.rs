//! Setting parts down, taking them away, raising machines, emptying what has piled up, and what a storm breaks.
use super::{aim::{drowned, fixed, neighbours, sole}, index::{FILL, Index, foot, part_slot, solid, under}, shape::{FENCE_HIGH, shape_of, turned}, *};

/// What taking a part away gives back of what it cost (blocks.ts GIVES_BACK).
const GIVES_BACK: f32 = 0.75;
/// How many set down can be undone.
const UNDO: usize = 64;

pub const HOLDS: &str = "Take away what stands on it first";
pub const LAST: &str = "Leave yourself something to stand on";
pub const HANGING: &str = "That would leave something hanging";

/// One set down by hand, to be undone.
#[derive(Clone, Copy, Debug)]
pub struct Put { of: u32, cell: IVec3, slot: usize, id: PartId, free: bool, /// A fence laid on a fence: undone by taking that one rail off again.
    raised: bool }

/// A structure as it was before a change: what its rooms are carried over from.
struct Was { ix: Index, parts: Vec<Part>, sea: Vec<(IVec3, f32)> }

/// All a machine at a mark has cost.
fn spent(p: &Part) -> Vec<(Item, u16)> {
    let mut bill = cost(p.id, p.style);
    for m in 1..p.mark.max(1) {
        for (i, n) in upgrade_cost(p.id, m).unwrap_or_default() { match bill.iter_mut().find(|b| b.0 == i) { Some(b) => b.1 += n, None => bill.push((i, n)) } }
    }
    // A fence is paid for once for each rail it is high.
    if p.id == PartId::Fence { for b in &mut bill { b.1 = b.1.saturating_mul(p.mark.clamp(1, FENCE_HIGH) as u16); } }
    bill
}

/// Whether a part in a style is of wood, and burns.
pub fn wooden(id: PartId, style: u8) -> bool {
    use PartId::*;
    match id {
        Floor | Stair | Post | Ladder | Gate => style == 0,
        Wall | Window | Door => style <= 1,
        Rail => style != 1,
        Roof => style == 3,
        Fence | Bunk | Table | Planter | Workbench | Stall | Desk | Bench | Chest | Flowers | Awning | Cot | Vines | Palm | Barrel => true,
        _ => false,
    }
}
/// The middle of a part, in its structure's own metres.
fn middle(p: &Part) -> Vec3 {
    let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    for s in shape_of(p) { lo = lo.min(s.lo); hi = hi.max(s.hi); }
    foot(p.cell) + if lo.is_finite() && hi.is_finite() { turned(p.turn, (lo + hi) / 2.0) } else { sole(p) }
}
/// The parts in pieces: each lot that holds together, by their numbers.
fn pieces_of(parts: &[Part], ix: &Index) -> Vec<Vec<usize>> {
    let mut seen = vec![false; parts.len()];
    let mut pieces: Vec<Vec<usize>> = vec![];
    let mut next = vec![];
    for n in 0..parts.len() {
        if seen[n] { continue; }
        seen[n] = true;
        let mut piece = vec![n];
        let mut k = 0;
        while k < piece.len() {
            next.clear();
            neighbours(parts, ix, piece[k], &mut next);
            for &m in &next { if !seen[m] { seen[m] = true; piece.push(m); } }
            k += 1;
        }
        pieces.push(piece);
    }
    pieces
}

impl Structure {
    fn was(&mut self) -> Was {
        let ix = self.run.ix.take().unwrap_or_else(|| Index::new(&self.parts, self.pos.y));
        Was { ix, parts: self.parts.clone(), sea: std::mem::take(&mut self.sea) }
    }
    /// Changes its parts, and lets the sea in its rooms follow: a room shut in just now under the water is full of it, one opened holds none of its own.
    pub(super) fn edit<R>(&mut self, f: impl FnOnce(&mut Vec<Part>) -> R) -> R {
        let was = self.was();
        let r = f(&mut self.parts);
        self.follow(&[&was]);
        r
    }
    fn follow(&mut self, was: &[&Was]) {
        let ix = Index::new(&self.parts, self.pos.y);
        self.sea.clear();
        for room in &ix.rooms {
            let mut held = 0.0;
            for (a, b) in &room.boxes {
                for y in a.y..=b.y { for z in a.z..=b.z { for x in a.x..=b.x { held += self.sea_before(was, IVec3::new(x, y, z)); } } }
            }
            if held > 1e-3 { self.sea.push((room.cell, held)); }
        }
        self.run.ix = ix.into();
        self.rev = self.rev.wrapping_add(1);
        self.run.at = self.rev;
    }
    /// How full of the sea a cell was: a room's as its room, none where something solid stood, else as the open sea.
    fn sea_before(&self, was: &[&Was], c: IVec3) -> f32 {
        for w in was {
            if let Some(r) = w.ix.room(c).and_then(|n| w.ix.rooms.get(n)) { return r.fill(w.sea.iter().find(|s| s.0 == r.cell).map_or(0.0, |s| s.1), c.y, self.pos.y); }
            if w.ix.at(c, FILL).and_then(|n| w.parts.get(n)).is_some_and(|p| solid(p) && spec(p.id).seals) { return 0.0; }
        }
        under(self.pos.y + c.y as f32 * RISE)
    }
    pub(super) fn find(&self, c: IVec3, slot: usize) -> Option<usize> { self.ix().at(c, slot) }
}

impl Works {
    pub(super) fn slot(&self, id: u32) -> Option<usize> { self.list.iter().position(|s| s.id == id) }
    fn new_id(&mut self) -> u32 {
        let id = self.list.iter().map(|s| s.id.saturating_add(1)).max().unwrap_or(1).max(self.next).max(1);
        self.next = id + 1;
        id
    }
    /// Sets it down (paying is the caller's). Under the water it is only marked, for the drones, unless it is `free`. Returns the structure.
    pub fn place(&mut self, g: &Ghost, free: bool) -> Option<u32> {
        if !g.refusal.is_empty() || !g.root.is_finite() { return None; }
        let mut part = g.part;
        // Whatever is built is solid.
        (part.turn, part.stock, part.pass) = (part.turn % 4, 0.0, false);
        let k = match g.structure {
            Some(id) => {
                let k = self.slot(id)?;
                if let Some(n) = self.list[k].find(part.cell, part_slot(&part)) {
                    // A fence on a fence: the one that stands is a rail higher.
                    let q = *self.list[k].parts.get(n)?;
                    if part.id != PartId::Fence || q.id != PartId::Fence || q.built < 1.0 || q.mark.max(1) >= FENCE_HIGH { return None; }
                    self.list[k].edit(|parts| if let Some(p) = parts.get_mut(n) { p.mark = p.mark.max(1) + 1; });
                    self.undone.push(Put { of: id, cell: q.cell, slot: part_slot(&q), id: q.id, free, raised: true });
                    if self.undone.len() > UNDO { self.undone.remove(0); }
                    self.sum();
                    return Some(id);
                }
                k
            }
            None => {
                if !(aim::foundation(part.id) || (g.grounded && aim::earthy(part.id))) { return None; }
                let at = g.root.w_axis.truncate();
                let pos = if g.grounded { at } else { at.with_y(DECK_Y) };
                let yaw = yaw_of(g.root.transform_vector3(Vec3::X));
                let id = self.new_id();
                self.list.push(Structure { id, pos, yaw, parts: vec![], grounded: g.grounded, lift: 0.0, lean: [0.0; 2], vel: Vec3::ZERO, rev: 0, sea: vec![], run: Run::default() });
                self.list.len() - 1
            }
        };
        part.mark = 1;
        let s = &mut self.list[k];
        part.built = if !free && drowned(s.pos.y, part.cell) { 0.0 } else { 1.0 };
        s.edit(|parts| parts.push(part));
        self.undone.push(Put { of: s.id, cell: part.cell, slot: part_slot(&part), id: part.id, free, raised: false });
        if self.undone.len() > UNDO { self.undone.remove(0); }
        self.knit(k, &part);
        self.sum();
        self.undone.last().map(|u| u.of)
    }
    /// Builds that came apart and still lie as they did are one again when a part joins them. The elder keeps its name.
    fn knit(&mut self, mut k: usize, part: &Part) {
        loop {
            let a = &self.list[k];
            let other = self.list.iter().enumerate().position(|(n, b)| {
                n != k && a.pos.distance_squared(b.pos) < 1e-6 && (a.yaw - b.yaw).abs() < 1e-5 && a.grounded == b.grounded
                    && b.parts.iter().any(|q| aim::joined(part, q)) && !b.parts.iter().any(|q| a.find(q.cell, part_slot(q)).is_some())
            });
            let Some(n) = other else { return };
            let (keep, lose) = (k.min(n), k.max(n));
            let mut gone = self.list.remove(lose);
            let s = &mut self.list[keep];
            let (one, two) = (s.was(), gone.was());
            s.parts.extend_from_slice(&gone.parts);
            s.follow(&[&one, &two]);
            let id = s.id;
            for u in &mut self.undone { if u.of == gone.id { u.of = id; } }
            for c in &mut self.crew { c.rename(gone.id, id); }
            k = keep;
        }
    }
    /// Why a part cannot be taken away; "" where it can.
    pub fn keeps(&self, hit: &Hit) -> &'static str { self.apart(hit).err().unwrap_or("") }
    /// What would be left in pieces with a part gone: the parts of each piece but the biggest, by their numbers without it.
    fn apart(&self, hit: &Hit) -> Result<Vec<Vec<usize>>, &'static str> {
        let Some(s) = self.get(hit.structure) else { return Err("") };
        let Some(gone) = s.parts.get(hit.part) else { return Err("") };
        let mut parts = s.parts.clone();
        parts.remove(hit.part);
        let floor = |p: &Part| p.built >= 1.0 && spec(p.id).walk == Walk::Stand;
        if floor(gone) && !self.list.iter().any(|o| if o.id == s.id { parts.iter().any(floor) } else { o.parts.iter().any(floor) }) { return Err(LAST); }
        let ix = Index::new(&parts, s.pos.y);
        // What stood on it.
        let mut by = vec![];
        neighbours(&s.parts, s.ix(), hit.part, &mut by);
        for n in by {
            let Some(p) = s.parts.get(n) else { continue };
            if !aim::foundation(p.id) && fixed(&s.parts, s.ix(), p) && !fixed(&parts, &ix, p) { return Err(HOLDS); }
        }
        // What is left, in pieces.
        let mut pieces = pieces_of(&parts, &ix);
        if let Some(big) = (0..pieces.len()).max_by_key(|&k| (pieces[k].len(), std::cmp::Reverse(k))) { pieces.remove(big); }
        // A piece on its own has to stand or float by itself: not a deck left in the air.
        let low = if s.grounded { ix.lo.y } else { (1.5 - s.pos.y).div_euclid(RISE) as i32 };
        // On land whatever reaches down to the lowest storey stands on the earth, fence or wall or deck.
        let stands = |n: &usize| parts.get(*n).is_some_and(|p| (s.grounded || spec(p.id).walk == Walk::Stand) && p.cell.y <= low);
        if pieces.iter().any(|piece| !piece.iter().any(stands)) { return Err(HANGING); }
        Ok(pieces)
    }
    /// Takes a part away; gives what comes back. None where it is needed (`keeps` says why). What was joined only by it becomes a structure of its own.
    pub fn remove(&mut self, hit: &Hit) -> Option<(Part, Vec<(Item, u16)>)> {
        let pieces = self.apart(hit).ok()?;
        let k = self.slot(hit.structure)?;
        let part = *self.list[k].parts.get(hit.part)?;
        let back = if part.built < 1.0 { cost(part.id, part.style) } else {
            let mut back: Vec<(Item, u16)> = spent(&part).into_iter().map(|(i, n)| (i, (n as f32 * GIVES_BACK).round() as u16)).filter(|b| b.1 > 0).collect();
            if let Some((i, _, _)) = table::yields(part.id) { let n = part.stock.clamp(0.0, 1e3) as u16; if n > 0 { back.push((i, n)); } }
            back
        };
        let was = self.list[k].was();
        let mut parts = was.parts.clone();
        parts.remove(hit.part);
        self.split(k, hit.structure, &was, parts, &pieces);
        self.undone.retain(|u| !(u.of == hit.structure && u.cell == part.cell && u.slot == part_slot(&part)));
        self.sum();
        Some((part, back))
    }
    /// Leaves a structure with `parts`, less the `pieces` of them (by their numbers) that have come away: each of those a build of its own.
    fn split(&mut self, k: usize, id: u32, was: &Was, parts: Vec<Part>, pieces: &[Vec<usize>]) {
        let mut of = vec![0usize; parts.len()];
        for (n, piece) in pieces.iter().enumerate() { for &m in piece { if let Some(o) = of.get_mut(m) { *o = n + 1; } } }
        let pick = |n: usize| parts.iter().zip(&of).filter(|(_, o)| **o == n).map(|(p, _)| *p).collect::<Vec<_>>();
        let s = &mut self.list[k];
        s.parts = pick(0);
        s.follow(&[was]);
        for n in 1..=pieces.len() {
            let new = self.new_id();
            let s = &self.list[k];
            let mut o = Structure { id: new, pos: s.pos, yaw: s.yaw, parts: pick(n), grounded: s.grounded, lift: s.lift, lean: s.lean, vel: s.vel, rev: 0, sea: vec![], run: Run { sink: s.run.sink, was: s.run.was, dt: s.run.dt, seen: s.run.seen, ..Run::default() } };
            o.follow(&[was]);
            for u in &mut self.undone { if u.of == id && o.find(u.cell, u.slot).is_some() { u.of = new; } }
            self.list.push(o);
        }
        self.list.retain(|s| !s.parts.is_empty());
    }
    /// Takes away the last set down and gives back all it cost. None when there is nothing to undo, or something has been built on it since.
    pub fn undo(&mut self) -> Option<Vec<(Item, u16)>> {
        while let Some(u) = self.undone.last().copied() {
            // Not what has been taken away since, nor a machine that has been raised.
            if u.raised {
                self.undone.pop();
                let Some((k, n)) = self.slot(u.of).and_then(|k| Some((k, self.list[k].find(u.cell, u.slot).filter(|&n| self.list[k].parts.get(n).is_some_and(|p| p.id == u.id && p.mark > 1))?))) else { continue };
                self.list[k].edit(|parts| if let Some(p) = parts.get_mut(n) { p.mark -= 1; });
                self.sum();
                return Some(if u.free { vec![] } else { cost(u.id, 0) });
            }
            let at = self.get(u.of).and_then(|s| s.find(u.cell, u.slot).filter(|&n| s.parts.get(n).is_some_and(|p| p.id == u.id && p.mark <= 1)));
            let Some(part) = at else { self.undone.pop(); continue };
            let (part, _) = self.remove(&Hit { t: 0.0, at: Vec3::ZERO, normal: Vec3::Y, structure: u.of, part })?;
            return Some(if u.free { vec![] } else { cost(part.id, part.style) });
        }
        None
    }
    /// Every built part of wood within `r` of a point: (structure, part, the middle of it). For whatever burns things.
    pub fn wooden_near(&self, p: Vec3, r: f32, out: &mut Vec<(u32, usize, Vec3)>) {
        out.clear();
        if !p.is_finite() || !r.is_finite() || r < 0.0 { return; }
        for s in &self.list {
            if (s.pos - p).length() > s.ix().reach + r + 2.0 { continue; }
            let root = s.root();
            for (n, q) in s.parts.iter().enumerate() {
                if q.built < 1.0 || !wooden(q.id, q.style) { continue; }
                let w = root.transform_point3(middle(q));
                if w.distance_squared(p) <= r * r { out.push((s.id, n, w)); }
            }
        }
    }
    /// Burns a part away: gone with nothing given back, and with it whatever only it held up. What it joined comes apart
    /// into builds of their own. None for a part that is not there, or the last floor there is to stand on.
    pub fn burn(&mut self, s: u32, part: usize) -> Option<(PartId, Vec3)> {
        let k = self.slot(s)?;
        let gone = *self.list[k].parts.get(part)?;
        let floor = |p: &Part| p.built >= 1.0 && spec(p.id).walk == Walk::Stand;
        if floor(&gone) && self.list.iter().map(|o| o.parts.iter().filter(|p| floor(p)).count()).sum::<usize>() <= 1 { return None; }
        let at = self.list[k].root().transform_point3(middle(&gone));
        // It, and then whatever stood or hung on nothing else, until all that is left is held.
        let mut parts = self.list[k].parts.clone();
        let mut held: Vec<bool> = { let ix = self.list[k].ix(); parts.iter().map(|p| fixed(&parts, ix, p)).collect() };
        parts.remove(part); held.remove(part);
        for _ in 0..64 {
            let ix = Index::new(&parts, self.list[k].pos.y);
            let Some(n) = (0..parts.len()).find(|&n| held[n] && !aim::foundation(parts[n].id) && !fixed(&parts, &ix, &parts[n])) else { break };
            parts.remove(n); held.remove(n);
        }
        let was = self.list[k].was();
        let ix = Index::new(&parts, self.list[k].pos.y);
        let mut pieces = pieces_of(&parts, &ix);
        if let Some(big) = (0..pieces.len()).max_by_key(|&k| (pieces[k].len(), std::cmp::Reverse(k))) { pieces.remove(big); }
        self.split(k, s, &was, parts, &pieces);
        let list = &self.list;
        self.undone.retain(|u| list.iter().any(|o| o.id == u.of && o.find(u.cell, u.slot).is_some()));
        self.sum();
        Some((gone.id, at))
    }
    /// Raises the machine looked at a mark. Paying is the caller's.
    pub fn upgrade(&mut self, hit: &Hit) -> Option<(PartId, u8)> {
        let k = self.slot(hit.structure)?;
        let p = *self.list[k].parts.get(hit.part)?;
        if p.built < 1.0 { return None; }
        upgrade_cost(p.id, p.mark)?;
        let mark = p.mark.max(1) + 1;
        self.list[k].edit(|parts| if let Some(p) = parts.get_mut(hit.part) { p.mark = mark; });
        self.sum();
        Some((p.id, mark))
    }
    /// Empties what has piled up in the part at hand.
    pub fn collect(&mut self, s: u32, part: usize) -> Vec<(Item, u16)> {
        let Some(p) = self.slot(s).and_then(|k| self.list[k].parts.get_mut(part)) else { return vec![] };
        let Some((i, _, _)) = table::yields(p.id) else { return vec![] };
        let n = if p.stock.is_finite() { p.stock.clamp(0.0, 1e3).floor() } else { 0.0 };
        if n < 1.0 { return vec![]; }
        p.stock -= n;
        vec![(i, n as u16)]
    }
    /// A wave or a storm strikes (`force` 0 to 1): how many parts it broke. Only light things in the open go, never a deck, a wall or anything indoors; a beacon halves it.
    pub fn batter(&mut self, force: f32, rng: &mut crate::math::Rng) -> u32 {
        if !force.is_finite() || force <= 0.0 { return 0; }
        let spare = if self.list.iter().any(|s| s.ix().beacon) { 0.5 } else { 1.0 };
        let weak = |p: &Part| match p.id {
            PartId::Vines | PartId::Awning => 1.0,
            PartId::Flowers | PartId::Herbs | PartId::Palm => 0.7,
            PartId::Rail if p.style == 2 => 0.6,
            PartId::Roof if p.style == 3 => 0.4,
            PartId::Rail | PartId::Gate | PartId::Bench | PartId::Table => 0.35,
            PartId::Planter | PartId::Lamp | PartId::Solar => 0.15,
            _ => 0.0,
        };
        let mut broke = 0;
        for k in 0..self.list.len() {
            for n in (0..self.list[k].parts.len()).rev() {
                let s = &self.list[k];
                let Some(p) = s.parts.get(n) else { continue };
                let odds = weak(p) * force.min(1.5) * spare * 0.12;
                if odds <= 0.0 || p.built < 1.0 || s.pos.y + (p.cell.y as f32) * RISE < -0.1 || s.ix().room(p.cell).is_some() || !rng.chance(odds) { continue; }
                // A storm leaves no pieces adrift.
                if self.apart(&Hit { t: 0.0, at: s.pos, normal: Vec3::Y, structure: s.id, part: n }).is_ok_and(|p| p.is_empty()) { self.list[k].edit(|parts| { parts.remove(n); }); broke += 1; }
            }
        }
        if broke > 0 { self.sum(); }
        broke
    }
}
