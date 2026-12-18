//! What is worked out of a structure's parts when they change, and kept until they change again: which part is in which
//! cell, the rooms shut in from the sea, what it weighs and lifts, what its machines make. Walking, looking and the
//! step's sums read this and never go through the parts.
use super::{shape::BOARD, table, *};
use std::{collections::HashMap, hash::{BuildHasherDefault, Hasher}};

pub const NONE: u32 = u32::MAX;
/// The four sides, as a part's turn counts them.
pub const SIDES: [IVec3; 4] = [IVec3::new(1, 0, 0), IVec3::new(0, 0, 1), IVec3::new(-1, 0, 0), IVec3::new(0, 0, -1)];
pub const FLOOR: usize = 0;
pub const FILL: usize = 1;
pub const EDGE: usize = 2;
/// A cell's volume and sea water's weight, m³ and kg to the m³.
const CELL_M3: f32 = CELL * CELL * RISE;
pub const SEA: f32 = 1025.0;
/// Rain off one roof cell into the tanks, m³ a day (blocks.ts RAIN_ROOF).
pub const RAIN_ROOF: f32 = 2.25 * 0.9 / 365.0;
/// The most cells looked through for rooms.
const MOST_CELLS: i64 = 2_000_000;

#[derive(Default)]
pub struct Quick(u64);
impl Hasher for Quick {
    fn finish(&self) -> u64 { self.0 ^ (self.0 >> 29) }
    fn write(&mut self, b: &[u8]) { for &v in b { self.write_u64(v as u64); } }
    fn write_i32(&mut self, v: i32) { self.write_u64(v as u32 as u64); }
    fn write_u64(&mut self, v: u64) { self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95); }
}
type Map<V> = HashMap<IVec3, V, BuildHasherDefault<Quick>>;

/// A room the sea cannot get into or out of.
#[derive(Clone, Debug, Default)]
pub struct Room {
    /// Its cells, storey by storey from the lowest: (y, how many).
    pub storeys: Vec<(i32, u32)>,
    /// The least of its cells: what it is known by in a save.
    pub cell: IVec3,
    /// The boxes of cells it is made of, both ends counted.
    pub boxes: Vec<(IVec3, IVec3)>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally { pub solar: f32, pub wind: f32, pub wave: f32, pub draw: f32, pub pumped: f32, pub food_free: f32, pub food_powered: f32, pub bank: f32, pub store: f32, pub roofs: u32, pub beds: u32, pub growing: u32 }
#[derive(Clone, Debug, Default)]
pub struct Index {
    cells: Map<[u32; 6]>,
    pub lo: IVec3, pub hi: IVec3, pub empty: bool,
    pub rooms: Vec<Room>, room_of: Map<u32>,
    /// Parts marked and not built, parts something piles up in (where they work), pumps, docks, lamps (where, how far).
    pub marks: Vec<u32>, pub stores: Vec<u32>, pub pumps: Vec<IVec3>, pub docks: Vec<(Vec3, u8)>, pub lamps: Vec<(Vec3, f32)>,
    pub tally: Tally, pub deck: u32, pub machines: u32, pub beacon: bool,
    /// What it weighs, kg, where the middle of that is, and what of it keeps the sea aside: (y, m³ of fills and walls, m³ of boards).
    pub kg: f32, pub heavy: Vec3, pub layers: Vec<(i32, f32, f32)>, pub floats_at: Vec3,
    /// The parts it was made from.
    pub count: usize,
    /// How far from its origin anything of it is, metres.
    pub reach: f32,
}

pub fn slot_of(id: PartId, turn: u8) -> usize { match spec(id).slot { Slot::Floor => FLOOR, Slot::Fill => FILL, Slot::Edge => EDGE + (turn % 4) as usize } }
pub fn part_slot(p: &Part) -> usize { slot_of(p.id, p.turn) }
/// Not so far off that it can only be a broken save's.
pub fn placed(c: IVec3) -> bool { c.min_element() > -100_000 && c.max_element() < 100_000 }
/// Built. Whatever is built is solid: a part marked `pass` once let a body through, so a deck laid with that on looked
/// like any other and dropped whoever stepped on it. Nothing built is walked through now but a doorway.
pub fn solid(p: &Part) -> bool { p.built >= 1.0 }
fn seals(p: &Part) -> bool { solid(p) && spec(p.id).seals }
/// How much of a storey lies under the still water, its foot `foot` over it.
pub fn under(foot: f32) -> f32 { (-foot / RISE).clamp(0.0, 1.0) }
pub fn cell_of(q: Vec3) -> IVec3 { (q / vec3(CELL, RISE, CELL)).floor().as_ivec3() }
pub fn foot(c: IVec3) -> Vec3 { vec3((c.x as f32 + 0.5) * CELL, c.y as f32 * RISE, (c.z as f32 + 0.5) * CELL) }

impl Index {
    pub fn new(parts: &[Part], base: f32) -> Self {
        let mut x = Self { empty: true, count: parts.len(), ..Default::default() };
        x.cells.reserve(parts.len());
        for (n, p) in parts.iter().enumerate() {
            // A cell from a broken save is left where nobody will come to it.
            if !placed(p.cell) { continue; }
            let s = &mut x.cells.entry(p.cell).or_insert([NONE; 6])[part_slot(p)];
            if *s == NONE { *s = n as u32; }
            if x.empty { (x.lo, x.hi, x.empty) = (p.cell, p.cell, false); } else { x.lo = x.lo.min(p.cell); x.hi = x.hi.max(p.cell); }
        }
        if !x.empty { let (a, b) = x.bounds(); x.reach = a.abs().max(b.abs()).length() + 0.2; }
        x.weigh(parts, base);
        x.count_up(parts, base);
        x.find_rooms(parts);
        x
    }
    pub fn at(&self, c: IVec3, slot: usize) -> Option<usize> { self.cells.get(&c).and_then(|s| (s[slot] != NONE).then_some(s[slot] as usize)) }
    pub fn all(&self, c: IVec3) -> Option<&[u32; 6]> { self.cells.get(&c) }
    /// What stands on the line between a cell and the next one over, on either's side of it.
    pub fn edge(&self, c: IVec3, e: usize) -> Option<usize> { let e = e % 4; self.at(c, EDGE + e).or_else(|| self.at(c + SIDES[e], EDGE + (e + 2) % 4)) }
    pub fn room(&self, c: IVec3) -> Option<usize> { self.room_of.get(&c).map(|&n| n as usize) }
    /// Whether a point of the structure's own is within `pad` metres of the cells it has anything in.
    pub fn near(&self, q: Vec3, pad: f32) -> bool {
        let (a, b) = self.bounds();
        !self.empty && q.cmpge(a - pad).all() && q.cmple(b + pad).all()
    }
    /// The box round all of it, in its own metres.
    pub fn bounds(&self) -> (Vec3, Vec3) { let s = vec3(CELL, RISE, CELL); (self.lo.as_vec3() * s - Vec3::Y * BOARD, (self.hi + IVec3::ONE).as_vec3() * s) }
    /// Open sky over a cell: nothing above but what does not shade it.
    fn sky(&self, parts: &[Part], c: IVec3) -> bool {
        !((c.y + 1)..=self.hi.y).any(|y| {
            let c = IVec3::new(c.x, y, c.z);
            let shade = |n: Option<usize>| n.and_then(|n| parts.get(n)).is_some_and(|p| p.built >= 1.0 && p.id != PartId::Glassfloor && !matches!(spec(p.id).walk, Walk::None | Walk::Post));
            shade(self.at(c, FLOOR)) || shade(self.at(c, FILL))
        })
    }
    /// Whether a part does its work where it is.
    pub fn works(&self, parts: &[Part], p: &Part, base: f32) -> bool {
        let (low, high) = (base + p.cell.y as f32 * RISE, base + (p.cell.y + 1) as f32 * RISE);
        match spec(p.id).needs { "sky" => low >= -0.2 && self.sky(parts, p.cell), "under" => wants_under(low, high), "waterline" => wants_waterline(low, high), _ => true }
    }
    fn weigh(&mut self, parts: &[Part], base: f32) {
        let (mut up, mut up_at) = (0.0, Vec3::ZERO);
        for p in parts.iter().filter(|p| p.built >= 1.0 && placed(p.cell)) {
            let s = spec(p.id);
            let mut at = foot(p.cell);
            if s.slot != Slot::Floor { at.y += RISE / 2.0; }
            self.kg += s.kg; self.heavy += at * s.kg;
            let n = match self.layers.iter().position(|l| l.0 == p.cell.y) { Some(n) => n, None => { self.layers.push((p.cell.y, 0.0, 0.0)); self.layers.len() - 1 } };
            if s.slot == Slot::Floor { self.layers[n].2 += s.m3; } else { self.layers[n].1 += s.m3; }
            let u = s.m3 * if s.slot == Slot::Floor { if base + at.y <= 0.0 { 1.0 } else { 0.0 } } else { under(base + p.cell.y as f32 * RISE) };
            up += u; up_at += at * u;
        }
        if self.kg > 0.0 { self.heavy /= self.kg; }
        self.floats_at = if up > 0.0 { up_at / up } else { self.heavy };
    }
    /// Kilograms of sea put aside by the parts (not the rooms), with the structure's grid at `base` over the water.
    pub fn lift(&self, base: f32) -> f32 {
        SEA * self.layers.iter().map(|&(y, fill, boards)| { let f = base + y as f32 * RISE; fill * under(f) + boards * ((BOARD - f) / BOARD).clamp(0.0, 1.0) }).sum::<f32>()
    }
    fn count_up(&mut self, parts: &[Part], base: f32) {
        let mut t = Tally::default();
        let mut decks: Map<()> = Map::default();
        for (n, p) in parts.iter().enumerate() {
            if !placed(p.cell) { continue; }
            if p.built < 1.0 { self.marks.push(n as u32); continue; }
            let s = spec(p.id);
            if table::machine(p.id) { self.machines += 1; }
            // A cell to walk on, counted once where a deck lies on a pontoon.
            if s.walk == Walk::Stand { let top = if s.slot == Slot::Floor { p.cell } else { p.cell + IVec3::Y }; if base + top.y as f32 * RISE >= -0.01 { decks.insert(top, ()); } }
            t.beds += s.sleeps as u32;
            let f = foot(p.cell);
            match p.id {
                PartId::Lamp => self.lamps.push((f + Vec3::Y * 2.1, if p.style == 1 { 16.0 } else { 12.0 })),
                PartId::Beacon => { self.beacon = true; self.lamps.push((f + Vec3::Y * 2.3, 30.0 * [1.0, 1.5, 2.0][(p.mark.max(1) as usize - 1).min(2)])); }
                PartId::Pump => self.pumps.push(p.cell),
                PartId::Dock => self.docks.push((f, p.mark.max(1))),
                PartId::Tank => t.store += 3.0,
                PartId::Battery => t.bank += 20.0 * table::worth(p.id, p.mark),
                _ => {}
            }
            let works = self.works(parts, p, base);
            if p.id == PartId::Roof && base + f.y >= 0.0 && self.sky(parts, p.cell) { t.roofs += 1; if p.style == 4 { t.solar += 1.5; } }
            if !works { continue; }
            let w = table::worth(p.id, p.mark);
            match p.id { PartId::Solar => t.solar += s.power * w, PartId::Wind => t.wind += s.power * w, PartId::Wave => t.wave += s.power * w, _ => t.draw += table::draw(p.id, p.mark) }
            t.pumped += s.water * w;
            if s.power < 0.0 { t.food_powered += s.food * w; } else { t.food_free += s.food * w; }
            if p.id == PartId::Bed { t.growing += 1; }
            if table::yields(p.id).is_some() { self.stores.push(n as u32); }
        }
        self.deck = decks.len() as u32;
        self.tally = t;
    }
    fn find_rooms(&mut self, parts: &[Part]) {
        if self.empty { return; }
        let (lo, hi) = (self.lo - IVec3::ONE, self.hi + IVec3::ONE);
        let d = hi - lo + IVec3::ONE;
        if d.x as i64 * d.y as i64 * d.z as i64 > MOST_CELLS { return; }
        let at = |c: IVec3| { let c = c - lo; ((c.y * d.z + c.z) * d.x + c.x) as usize };
        let inside = |c: IVec3| c.cmpge(lo).all() && c.cmple(hi).all();
        // Shut sides: bits 0 to 3 the four edges, 4 the foot, 5 the head, 6 filled, 7 reached by the sea.
        let mut g = vec![0u8; (d.x * d.y * d.z) as usize];
        let mut any = false;
        for p in parts.iter().filter(|p| seals(p) && placed(p.cell)) {
            match part_slot(p) {
                FLOOR => { g[at(p.cell)] |= 16; g[at(p.cell - IVec3::Y)] |= 32; }
                FILL => g[at(p.cell)] |= 64,
                e => { let e = e - EDGE; any = true; g[at(p.cell)] |= 1 << e; g[at(p.cell + SIDES[e])] |= 1 << ((e + 2) % 4); }
            }
        }
        // Without a wall or a solid block beside one, nothing is shut in.
        if !any && !parts.iter().any(|p| part_slot(p) == FILL && seals(p)) { return; }
        const WAYS: [(IVec3, u8); 6] = [(SIDES[0], 1), (SIDES[1], 2), (SIDES[2], 4), (SIDES[3], 8), (IVec3::NEG_Y, 16), (IVec3::Y, 32)];
        let mut queue = vec![lo];
        g[at(lo)] |= 128;
        while let Some(c) = queue.pop() {
            let own = g[at(c)];
            for (w, bit) in WAYS {
                let n = c + w;
                if own & bit != 0 || !inside(n) { continue; }
                let v = &mut g[at(n)];
                if *v & (64 | 128) == 0 { *v |= 128; queue.push(n); }
            }
        }
        for y in lo.y + 1..hi.y { for z in lo.z + 1..hi.z { for x in lo.x + 1..hi.x {
            let c = IVec3::new(x, y, z);
            if g[at(c)] & (64 | 128) != 0 || self.room_of.contains_key(&c) { continue; }
            let n = self.rooms.len() as u32;
            let mut cells = vec![c];
            self.room_of.insert(c, n);
            let mut k = 0;
            while k < cells.len() {
                let c = cells[k]; k += 1;
                let own = g[at(c)];
                for (w, bit) in WAYS { let o = c + w; if own & bit == 0 && inside(o) && g[at(o)] & (64 | 128) == 0 && !self.room_of.contains_key(&o) { self.room_of.insert(o, n); cells.push(o); } }
            }
            self.rooms.push(Room::of(cells));
        } } }
    }
}
/// Under the water, or as far under it as hangs from a raft's own edge.
pub fn wants_under(low: f32, high: f32) -> bool { low < -0.5 && high <= 1.2 }
pub fn wants_waterline(low: f32, high: f32) -> bool { low < 0.0 && high > 0.0 }

impl Room {
    fn of(mut cells: Vec<IVec3>) -> Self {
        cells.sort_by_key(|c| (c.y, c.z, c.x));
        let mut storeys: Vec<(i32, u32)> = vec![];
        for c in &cells { match storeys.last_mut() { Some(s) if s.0 == c.y => s.1 += 1, _ => storeys.push((c.y, 1)) } }
        let cell = cells[0];
        // The fewest boxes found by letting each grow along x, then z, then up.
        let mut left: Map<()> = cells.iter().map(|&c| (c, ())).collect();
        let mut boxes = vec![];
        for &c in &cells {
            if !left.contains_key(&c) { continue; }
            let mut e = c;
            let full = |left: &Map<()>, a: IVec3, b: IVec3| (a.y..=b.y).all(|y| (a.z..=b.z).all(|z| (a.x..=b.x).all(|x| left.contains_key(&IVec3::new(x, y, z)))));
            for w in [IVec3::X, IVec3::Z, IVec3::Y] { while full(&left, c, e + w) { e += w; } }
            for y in c.y..=e.y { for z in c.z..=e.z { for x in c.x..=e.x { left.remove(&IVec3::new(x, y, z)); } } }
            boxes.push((c, e));
        }
        boxes.sort_by_key(|(a, b)| { let d = *b - *a + IVec3::ONE; -(d.x * d.y * d.z) });
        Self { storeys, cell, boxes }
    }
    /// As much sea as it can hold, in cells' worth: as deep as the sea outside stands.
    pub fn most(&self, base: f32) -> f32 { self.storeys.iter().map(|&(y, n)| under(base + y as f32 * RISE) * n as f32).sum() }
    /// How full a storey of it is with so much sea in all: the lowest fill first.
    pub fn fill(&self, held: f32, storey: i32, base: f32) -> f32 {
        let mut left = held;
        for &(y, n) in &self.storeys {
            let f = (left / n as f32).clamp(0.0, under(base + y as f32 * RISE));
            if y == storey { return f; }
            left -= f * n as f32;
        }
        0.0
    }
    /// How high the sea stands in it, in the structure's own metres; under it all when it is dry.
    pub fn level(&self, held: f32, base: f32) -> f32 {
        let (mut left, mut top) = (held, f32::NEG_INFINITY);
        for &(y, n) in &self.storeys {
            let f = (left / n as f32).clamp(0.0, under(base + y as f32 * RISE));
            if f <= 1e-4 { break; }
            top = (y as f32 + f) * RISE; left -= f * n as f32;
        }
        top
    }
    /// Cells' worth of air the sea outside is kept out of.
    pub fn air(&self, held: f32, base: f32) -> f32 { (self.most(base) - held).max(0.0) }
}
pub fn room_lift(cells: f32) -> f32 { cells * CELL_M3 * SEA }
