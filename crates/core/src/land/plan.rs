//! What each sea's land is made of, drawn once from the seed: islands, towers and stacks, and the one-off things that
//! stand about. Local metres: the sea's middle is the origin. What is hollowed out of them is in caves.rs.
use super::{caves, hash::*};
use crate::{ids::*, math::{Rng, TAU}};
use glam::{Vec2, Vec3, vec2, vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style { Hill, Cone, Cay, Atoll, Crescent, Rock, Berg, Floe, Wall, Coast, Mud, Bank, Raft }
#[derive(Clone, Debug)]
pub struct Isle {
    pub x: f32, pub z: f32, pub r: f32, pub cos: f32, pub sin: f32, pub stretch: f32, pub peak: f32, pub rug: f32, pub style: Style, pub seed: u32,
    /// The coast's reach by direction, as a share of `r`.
    pub coast: [f32; 129],
    /// Hills: where (as shares of `r`), how high, how wide (share of `r`).
    pub hills: Vec<[f32; 4]>,
    pub beach: f32,
    /// Cliffs and gaps in a ring: direction (share of a turn), half width, strength.
    pub cliffs: Vec<[f32; 3]>, pub gaps: Vec<[f32; 3]>,
    /// A ring's half width in metres, or a crater's share of the whole.
    pub ring: f32,
    /// What it is called on the survey, and the line on it.
    pub name: &'static str, pub about: &'static str,
}
/// What a tower is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rock { Lime, Basalt, Granite, Ice }
#[derive(Clone, Debug)]
pub struct Tower {
    pub x: f32, pub z: f32, pub r: f32, pub cos: f32, pub sin: f32, pub stretch: f32, pub h: f32, pub seed: u32, pub rock: Rock,
    /// -1 a spire, 0 a dome, 1 a table.
    pub cap: f32,
    /// Over 0: a ring of cliff this far round, `r` its half thickness.
    pub ring: f32,
    /// How deep the sea has cut in at the tide line.
    pub notch: f32,
}
#[derive(Clone, Debug)]
pub enum Carve {
    /// A passage from a to b, as wide as ra and rb, `tall` times as high as wide, its walls uneven by `rough`.
    Tube { a: Vec3, b: Vec3, ra: f32, rb: f32, tall: f32, rough: f32, cave: bool, seed: u32 },
    /// The undercut at the tide line round a tower.
    Notch { tower: usize },
}
/// Something that stands once in a sea. `y`: its foot's height; None on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Mark { pub kind: Scatter, pub x: f32, pub z: f32, pub y: Option<f32>, pub yaw: f32, pub scale: f32 }
#[derive(Clone, Copy, Debug)]
pub struct Dial { pub warm: f32, pub rug: f32, pub depth: f32, pub reef: f32, pub shelf: f32, pub shelf_w: f32, pub drop: f32, pub roll: f32, pub slabs: bool }
pub fn dial(id: SeaId) -> Dial {
    let d = |warm, rug, depth, reef, shelf, shelf_w, drop, roll| Dial { warm, rug, depth, reef, shelf, shelf_w, drop, roll, slabs: false };
    match id {
        SeaId::Isles => d(0.85, 0.3, 64.0, 1.0, 13.0, 95.0, 0.8, 0.14),
        SeaId::Blue => d(0.8, 0.2, 230.0, 0.0, 20.0, 60.0, 1.0, 0.1),
        SeaId::Volcano => d(0.9, 0.8, 105.0, 0.45, 15.0, 45.0, 0.9, 0.16),
        SeaId::Mangrove => d(0.85, 0.1, 26.0, 0.0, 6.0, 70.0, 0.3, 0.2),
        SeaId::Lake => d(0.45, 0.6, 36.0, 0.0, 9.0, 40.0, 0.6, 0.15),
        SeaId::Kelp => d(0.3, 0.75, 70.0, 0.0, 16.0, 130.0, 0.6, 0.18),
        SeaId::HighSeas => d(0.5, 0.5, 290.0, 0.0, 24.0, 60.0, 0.9, 0.12),
        SeaId::Karst => d(0.75, 0.9, 27.0, 0.4, 10.0, 60.0, 0.5, 0.2),
        SeaId::Ice => Dial { slabs: true, ..d(0.0, 0.65, 120.0, 0.0, 18.0, 50.0, 1.0, 0.15) },
        SeaId::Glow => d(0.7, 0.2, 42.0, 0.35, 6.0, 110.0, 0.4, 0.2),
        SeaId::Drift => Dial { slabs: true, ..d(0.8, 0.4, 150.0, 0.0, 14.0, 40.0, 1.0, 0.12) },
        SeaId::Graveyard => d(0.6, 0.2, 44.0, 0.0, 8.0, 60.0, 0.4, 0.22),
        SeaId::Maelstrom => d(0.5, 0.9, 85.0, 0.0, 12.0, 30.0, 1.2, 0.2),
        SeaId::Drowned => d(0.8, 0.2, 46.0, 0.0, 10.0, 60.0, 0.6, 0.1),
        SeaId::Cathedral => d(0.0, 0.7, 115.0, 0.0, 18.0, 40.0, 1.0, 0.15),
    }
}
#[derive(Clone, Default, Debug)]
pub struct Cell { pub isles: Vec<u16>, pub towers: Vec<u16>, pub carves: Vec<u16> }
pub const GRID: f32 = 64.0;
pub const SIDE: usize = 48;
const HALF: f32 = GRID * SIDE as f32 * 0.5;
#[derive(Clone, Debug)]
pub struct Sea { pub id: SeaId, pub mid: Vec2, pub seed: u32, pub dial: Dial, pub wind: Vec2, pub isles: Vec<Isle>, pub towers: Vec<Tower>, pub carves: Vec<Carve>, pub marks: Vec<Mark>, /// Each hollow's box, two metres over.
    pub boxes: Vec<(Vec3, Vec3)>, pub cells: Vec<Cell>, pub face: Vec2, pub empty: Cell }

impl Isle {
    fn new(rng: &mut Rng, style: Style, at: Vec2, r: f32, peak: f32, rug: f32) -> Self {
        let (sin, cos) = (rng.f() * TAU).sin_cos();
        let amp = match style { Style::Cone | Style::Wall => 0.07, Style::Berg => 0.1, Style::Atoll | Style::Crescent => 0.08, Style::Bank => 0.2, _ => 0.16 };
        let amp = if matches!(style, Style::Cay | Style::Rock) && r < 70.0 { amp * 0.6 } else { amp };
        let ks: Vec<[f32; 3]> = [2.0f32, 3.0, 4.0, 5.0, 7.0].iter().map(|&k| [k, rng.range(0.25, 1.0) * amp * 1.5 / k.sqrt(), rng.f() * TAU]).collect();
        let seed = rng.next() & 0xfffff; let rough = amp * 1.1;
        let mut coast = [1.0f32; 129];
        for (n, c) in coast.iter_mut().enumerate() {
            let t = (n % 128) as f32 / 128.0 * TAU; let (sn, cs) = t.sin_cos();
            *c = 1.0 + ks.iter().map(|k| k[1] * (k[0] * t + k[2]).cos()).sum::<f32>() + fbm(cs * 3.1 + 9.0, sn * 3.1, seed, 3) * rough;
        }
        let beach = ((9.0 + 15.0 * (1.0 - rug)) * rng.range(0.8, 1.2)).min(r * 0.3);
        Self { x: at.x, z: at.y, r, cos, sin, stretch: rng.range(1.0, 1.35), peak, rug, style, seed, coast, hills: vec![], beach, cliffs: vec![], gaps: vec![], ring: 0.0, name: "", about: "" }
    }
    /// Bays (under 0) and points (over 0) on the coast: direction, half width (shares of a turn), how far.
    fn bays(mut self, list: &[[f32; 3]]) -> Self {
        for (n, c) in self.coast.iter_mut().enumerate() {
            let t = (n % 128) as f32 / 128.0;
            for b in list { let d = ((t - b[0] + 0.5).rem_euclid(1.0) - 0.5) / b[1]; *c += b[2] * (-d * d).exp(); }
            *c = c.max(0.25);
        }
        self
    }
    fn hills(mut self, list: &[[f32; 4]]) -> Self { self.hills = list.to_vec(); self }
    fn cliffs(mut self, list: &[[f32; 3]]) -> Self { self.cliffs = list.iter().map(|c| [c[0].rem_euclid(1.0), c[1], c[2]]).collect(); self }
    fn ring(mut self, half: f32, gaps: &[[f32; 3]]) -> Self { self.ring = half; self.gaps = gaps.iter().map(|c| [c[0].rem_euclid(1.0), c[1], c[2]]).collect(); self }
    fn long(mut self, s: f32) -> Self { self.stretch = s; self }
    fn turned(mut self, a: f32) -> Self { (self.sin, self.cos) = a.sin_cos(); self }
    fn called(mut self, name: &'static str, about: &'static str) -> Self { self.name = name; self.about = about; self }
    /// Whether its ring is in metres (a share of the whole otherwise).
    pub fn ringed(&self) -> bool { matches!(self.style, Style::Atoll | Style::Crescent | Style::Wall) }
    /// How far from its middle its land can be.
    pub fn bound(&self) -> f32 { let m = self.coast.iter().fold(0.0f32, |a, &b| a.max(b)); (self.r * m + if self.ringed() { self.ring } else { 0.0 }) * self.stretch + 18.0 }
    /// A point on the coast in a direction (share of a turn), `out` metres off it, in the sea's metres.
    pub fn shore(&self, t: f32, out: f32) -> Vec2 {
        let (s, c) = (t * TAU).sin_cos(); let k = t.rem_euclid(1.0) * 128.0; let i = k as usize;
        let m = mix(self.coast[i.min(127)], self.coast[(i + 1).min(128)], k - i as f32);
        let l = vec2(c * self.r * m * self.stretch, s * self.r * m); let l = l * (1.0 + out / l.length().max(1.0));
        vec2(self.x + l.x * self.cos - l.y * self.sin, self.z + l.x * self.sin + l.y * self.cos)
    }
}
impl Tower {
    pub fn new(rng: &mut Rng, rock: Rock, at: Vec2, r: f32, h: f32, stretch: f32, cap: f32) -> Self {
        let (sin, cos) = (rng.f() * TAU).sin_cos();
        Self { x: at.x, z: at.y, r, cos, sin, stretch, h, seed: rng.next() & 0xfffff, rock, cap, ring: 0.0, notch: 0.0 }
    }
    pub fn bound(&self) -> f32 { (self.r * 1.25 + self.ring) * self.stretch + 4.0 }
    pub fn at(&self) -> Vec2 { vec2(self.x, self.z) }
}

struct Maker { rng: Rng, isles: Vec<Isle>, towers: Vec<Tower>, marks: Vec<Mark> }
impl Maker {
    /// Somewhere between two reaches of the middle, clear of what is there already by `gap`.
    fn spot(&mut self, r: f32, near: f32, far: f32, gap: f32) -> Option<Vec2> {
        for n in 0..260 {
            let (a, d) = (self.rng.f() * TAU, mix(near, far, self.rng.f())); let p = vec2(a.cos() * d, a.sin() * d); let g = gap * (1.0 - n as f32 / 400.0);
            if d + r > 960.0 || d - r < 95.0 { continue; }
            if self.isles.iter().all(|i| vec2(i.x, i.z).distance(p) > i.bound() - 18.0 + r + g) && self.towers.iter().all(|t| t.at().distance(p) > t.bound() + r + g * 0.4) { return Some(p); }
        }
        None
    }
    fn isle(&mut self, style: Style, at: Vec2, r: f32, peak: f32, rug: f32) -> Isle { Isle::new(&mut self.rng, style, at, r, peak, rug) }
    fn tower(&mut self, rock: Rock, at: Vec2, r: f32, h: f32, stretch: f32, cap: f32) -> Tower { Tower::new(&mut self.rng, rock, at, r, h, stretch, cap) }
    fn mark(&mut self, kind: Scatter, at: Vec2, y: Option<f32>, scale: f32) { let yaw = self.rng.f() * TAU; self.marks.push(Mark { kind, x: at.x, z: at.y, y, yaw, scale }); }
    /// Puts an island down, with stacks standing off it.
    fn add(&mut self, i: Isle, stacks: usize, rock: Rock, tall: f32) {
        for _ in 0..stacks {
            let (t, out) = (self.rng.f(), self.rng.range(16.0, 70.0)); let p = i.shore(t, out); let (r, h) = (self.rng.range(5.0, 11.0), tall * self.rng.range(0.45, 1.1));
            let (s, c) = (self.rng.range(1.0, 1.6), self.rng.range(-0.5, 0.6)); let mut t = self.tower(rock, p, r, h, s, c); t.notch = if rock == Rock::Ice { 0.0 } else { r * 0.2 };
            if p.length() > 90.0 && self.towers.iter().all(|o| o.at().distance(p) > o.r + r + 4.0) { self.towers.push(t); }
        }
        self.isles.push(i);
    }
}
fn dir(a: f32) -> Vec2 { vec2(a.cos(), a.sin()) }

/// The plan of one sea. `floor` is not asked here: the sea's own depth stands in for it.
pub fn sea(id: SeaId, mid: Vec2, seed: u64, n: usize) -> Sea {
    let s = mixseed(mixseed(seed, id.n() as u64 + 1), ((mid.x as i32 as u32 as u64) << 32 | mid.y as i32 as u32 as u64) ^ ((n as u64) << 17));
    let mut m = Maker { rng: Rng::new(s), isles: vec![], towers: vec![], marks: vec![] };
    let wa = m.rng.f() * TAU; let fa = m.rng.f() * TAU;
    match id {
        SeaId::Isles => isles(&mut m),
        SeaId::Volcano => volcano(&mut m),
        SeaId::Mangrove => mangrove(&mut m, fa),
        SeaId::Lake => lake(&mut m, fa),
        SeaId::Kelp => kelp(&mut m),
        SeaId::Karst => karst(&mut m),
        SeaId::Ice => ice(&mut m),
        SeaId::Glow => glow(&mut m),
        SeaId::Drift => drift(&mut m),
        SeaId::Graveyard => graveyard(&mut m),
        SeaId::Maelstrom => maelstrom(&mut m, fa),
        SeaId::Drowned => drowned(&mut m, fa),
        SeaId::Cathedral => cathedral(&mut m, fa),
        SeaId::Blue | SeaId::HighSeas => open(&mut m, id == SeaId::Blue),
    }
    let dial = dial(id); let Maker { mut rng, isles, towers, marks } = m;
    let mut sea = Sea { id, mid, seed: (s as u32) & 0xfffff, dial, wind: dir(wa), isles, towers, carves: vec![], marks, boxes: vec![], cells: vec![Cell::default(); SIDE * SIDE], face: dir(fa), empty: Cell::default() };
    let out = dial.shelf_w * 1.3 + (dial.depth - dial.shelf) / dial.drop + 40.0;
    for i in 0..sea.isles.len() {
        let o = &sea.isles[i]; let p = vec2(o.x, o.z);
        let b = Vec2::splat(o.bound() + match o.style { Style::Floe | Style::Raft => 12.0, Style::Berg if dial.slabs => 12.0, Style::Bank => dial.depth * 2.2 + 40.0, _ => out.min(560.0) });
        cover(&mut sea.cells, p - b, p + b, |c| c.isles.push(i as u16));
    }
    for i in 0..sea.towers.len() { let o = &sea.towers[i]; let (p, b) = (o.at(), Vec2::splat(o.bound() + 34.0)); cover(&mut sea.cells, p - b, p + b, |c| c.towers.push(i as u16)); }
    caves::cut(&mut sea, &mut rng);
    for i in 0..sea.carves.len() { let (lo, hi) = sea.carve_box(i); cover(&mut sea.cells, vec2(lo.x - 3.0, lo.z - 3.0), vec2(hi.x + 3.0, hi.z + 3.0), |c| c.carves.push(i as u16)); sea.boxes.push((lo - 2.0, hi + 2.0)); }
    sea
}
pub fn cover(cells: &mut [Cell], lo: Vec2, hi: Vec2, mut f: impl FnMut(&mut Cell)) {
    let g = |v: f32| ((v + HALF) / GRID).floor().clamp(0.0, SIDE as f32 - 1.0) as usize;
    for z in g(lo.y)..=g(hi.y) { for x in g(lo.x)..=g(hi.x) { f(&mut cells[z * SIDE + x]); } }
}
impl Sea {
    #[inline] pub fn cell(&self, x: f32, z: f32) -> &Cell {
        let (i, j) = (fl((x + HALF) * (1.0 / GRID)), fl((z + HALF) * (1.0 / GRID)));
        if i < 0 || j < 0 || i >= SIDE as i32 || j >= SIDE as i32 { &self.empty } else { &self.cells[j as usize * SIDE + i as usize] }
    }
    /// The box a hollow lies in.
    pub fn carve_box(&self, i: usize) -> (Vec3, Vec3) {
        match &self.carves[i] {
            Carve::Tube { a, b, ra, rb, tall, rough, .. } => { let r = ra.max(*rb) + rough; let e = vec3(r, r * tall.max(1.0), r); (a.min(*b) - e, a.max(*b) + e) }
            Carve::Notch { tower } => { let t = &self.towers[*tower]; let b = t.bound(); (vec3(t.x - b, -1.6, t.z - b), vec3(t.x + b, 2.4, t.z + b)) }
        }
    }
}

// ---- The seas, each its own ------------------------------------------------------------------------------------------

/// Coral Isles: twin hills, a long ridge, a peak with two coves, dunes with a spit, a ring round a lagoon, stacks, the lighthouse's rock.
fn isles(m: &mut Maker) {
    if let Some(p) = m.spot(215.0, 400.0, 600.0, 60.0) {
        let t = m.rng.f() * TAU;
        let i = m.isle(Style::Hill, p, 185.0, 70.0, 0.55).bays(&[[0.05, 0.07, -0.34], [0.22, 0.06, 0.16], [0.86, 0.06, 0.14], [0.62, 0.05, -0.18]]).hills(&[[-0.3, 0.3, 74.0, 0.62], [0.08, -0.42, 46.0, 0.5], [0.5, 0.2, 18.0, 0.4]]).cliffs(&[[0.48, 0.12, 1.0]]).turned(t).called("Twin Hills bay", "A wooded island with two hills, a stream between them and cliffs at its back");
        let c = i.shore(0.06, -34.0); m.mark(Scatter::Camp, c, None, 1.0); m.add(i, 2, Rock::Granite, 24.0);
    }
    if let Some(p) = m.spot(170.0, 300.0, 760.0, 55.0) { let i = m.isle(Style::Hill, p, 108.0, 48.0, 0.5).hills(&[[-0.45, 0.0, 40.0, 0.6], [0.35, 0.05, 48.0, 0.6]]).cliffs(&[[0.5, 0.1, 0.9]]).bays(&[[0.26, 0.07, -0.2]]).long(1.75).called("The long ridge", "A narrow green island, one ridge from end to end, beaches all down its lee"); m.add(i, 0, Rock::Granite, 0.0); }
    if let Some(p) = m.spot(165.0, 260.0, 740.0, 55.0) { let i = m.isle(Style::Hill, p, 138.0, 62.0, 0.6).hills(&[[-0.1, 0.0, 66.0, 0.78]]).bays(&[[0.0, 0.075, -0.42], [0.36, 0.06, -0.34]]).cliffs(&[[0.18, 0.06, 1.0], [0.7, 0.09, 0.9]]).called("Two Coves", "One steep peak with a cove either side of it, each out of the wind"); m.add(i, 1, Rock::Granite, 20.0); }
    if let Some(p) = m.spot(150.0, 220.0, 620.0, 50.0) { let i = m.isle(Style::Cay, p, 92.0, 9.0, 0.05).bays(&[[0.1, 0.04, 1.25], [0.2, 0.06, -0.3]]).hills(&[[-0.4, 0.1, 7.0, 0.5]]).called("The sand spit", "Low dunes and palms, and a long arm of sand with still water behind it"); m.add(i, 0, Rock::Granite, 0.0); }
    if let Some(p) = m.spot(175.0, 220.0, 700.0, 50.0) { let g = m.rng.f(); let i = m.isle(Style::Atoll, p, 120.0, 4.0, 0.0).ring(24.0, &[[g, 0.05, 1.0], [g + 0.45, 0.03, 1.0]]).long(1.15).called("The ring", "A ring of sand and palms round a blue lagoon, with a way in for a boat"); m.add(i, 0, Rock::Granite, 0.0); }
    if let Some(p) = m.spot(120.0, 240.0, 760.0, 45.0) { let i = m.isle(Style::Rock, p, 78.0, 34.0, 0.85).hills(&[[0.1, 0.1, 36.0, 0.8]]).called("The stacks", "A rocky island with sea stacks standing off it, loud with birds"); m.add(i, 6, Rock::Granite, 30.0); }
    if let Some(p) = m.spot(60.0, 200.0, 820.0, 45.0) { let i = m.isle(Style::Rock, p, 38.0, 13.0, 0.8).hills(&[[0.0, 0.0, 12.0, 0.8]]).called("Lighthouse Rock", "One bare rock with an old light on it, to steer by from anywhere"); m.mark(Scatter::Lighthouse, p, None, 1.0); m.add(i, 0, Rock::Granite, 0.0); }
    for _ in 0..2 { if let Some(p) = m.spot(50.0, 200.0, 850.0, 40.0) { let r = m.rng.range(24.0, 44.0); let i = m.isle(Style::Cay, p, r, 3.2, 0.0).called("The cay", "A scrap of sand and three palms on a wide reef"); m.add(i, 0, Rock::Granite, 0.0); } }
}
/// Fire Islands: a cone with a smoking crater and lava run into the sea, a crater the sea broke into, cinders, and black rocks.
fn volcano(m: &mut Maker) {
    if let Some(p) = m.spot(400.0, 480.0, 560.0, 60.0) {
        let (a, b, c) = (m.rng.f(), m.rng.range(0.25, 0.4), m.rng.range(0.6, 0.75));
        let mut i = m.isle(Style::Cone, p, 330.0, 205.0, 0.75).cliffs(&[[a, 0.035, 1.0], [a + b, 0.03, 1.0], [a + c, 0.045, 1.0]]).bays(&[[a, 0.035, 0.16], [a + b, 0.03, 0.13], [a + c, 0.04, 0.15], [a + 0.12, 0.05, -0.12]]).long(1.08).called("Under the crater", "Black sand at the foot of the fire mountain, smoke by day and a glow by night");
        i.ring = 0.15; m.add(i, 7, Rock::Basalt, 26.0);
    }
    if let Some(p) = m.spot(215.0, 300.0, 720.0, 50.0) { let g = m.rng.f(); let i = m.isle(Style::Crescent, p, 150.0, 58.0, 0.9).ring(46.0, &[[g, 0.12, 1.0]]).called("The drowned crater", "An old crater the sea broke into: a round harbour with walls on three sides"); m.add(i, 0, Rock::Basalt, 0.0); }
    if let Some(p) = m.spot(115.0, 240.0, 780.0, 50.0) { let mut i = m.isle(Style::Cone, p, 92.0, 46.0, 0.6).called("The cinder cone", "A small steep cone of red cinders, its crater gone cold and green"); i.ring = 0.24; m.add(i, 1, Rock::Basalt, 14.0); }
    if let Some(p) = m.spot(150.0, 240.0, 780.0, 45.0) { let i = m.isle(Style::Hill, p, 105.0, 44.0, 0.8).hills(&[[0.0, 0.2, 40.0, 0.7], [0.4, -0.3, 24.0, 0.4]]).bays(&[[0.3, 0.07, -0.3]]).called("The green island", "Old lava gone to deep soil, the richest ground in these seas"); m.add(i, 3, Rock::Basalt, 22.0); }
    for _ in 0..2 { if let Some(p) = m.spot(55.0, 180.0, 850.0, 35.0) { let r = m.rng.range(26.0, 44.0); let i = m.isle(Style::Rock, p, r, 16.0, 0.9).hills(&[[0.0, 0.0, 14.0, 0.8]]).called("Basalt Rock", "A knuckle of black columns with a cleft to tie up in"); m.add(i, 3, Rock::Basalt, 20.0); } }
}
/// Mangrove Coast: a low mainland shore with creeks, and islets and mud banks off it.
fn mangrove(m: &mut Maker, fa: f32) {
    let i = m.isle(Style::Coast, dir(fa) * 640.0, 300.0, 24.0, 0.15).long(1.9).turned(fa + TAU * 0.25).hills(&[[-0.5, -0.45, 30.0, 0.6], [0.2, -0.5, 38.0, 0.7], [0.7, -0.4, 22.0, 0.5]]).called("The long shore", "The mainland: mangroves on their roots, creeks winding in, jungle behind");
    m.add(i, 0, Rock::Granite, 0.0);
    for k in 0..9 {
        let r = m.rng.range(26.0, 74.0);
        if let Some(p) = m.spot(r * 1.4, 130.0, 800.0, 34.0) {
            let (a, b) = [("Heron Islet", "A mangrove island with a creek clean through it"), ("The mud banks", "Wide flats that dry to a shine, thick with crabs and shells"), ("The nursery", "A ring of roots round still water where the small fish grow up")][k % 3];
            let s = m.rng.range(1.1, 1.9); let i = m.isle(Style::Mud, p, r, 1.5, 0.0).long(s).called(a, b); m.add(i, 0, Rock::Granite, 0.0);
        }
    }
}
/// The Lake: fresh water ringed by hills and snow peaks, with a channel out, and wooded islets.
fn lake(m: &mut Maker, fa: f32) {
    let mut i = m.isle(Style::Wall, Vec2::ZERO, 715.0, 150.0, 0.7).turned(fa).long(1.0).called("Under the snow peaks", "Fresh water under white mountains, woods down to the edge"); i.ring = 215.0; i.beach = 12.0;
    m.isles.push(i);
    for k in 0..4 {
        let p = dir(fa + 1.1 + k as f32 * 1.25 + m.rng.range(-0.3, 0.3)) * m.rng.range(170.0, 370.0); let r = m.rng.range(24.0, 60.0);
        let (n, l) = [("Heron Wood", "A wooded island with a stony landing"), ("The skerry", "Bare rock and two pines"), ("Long Holm", "A low green holm, good for a garden"), ("Boat Isle", "Trees to the water and a cove for a skiff")][k];
        let i = m.isle(Style::Hill, p, r, 11.0, 0.3).hills(&[[0.0, 0.0, 9.0, 0.9]]).called(n, l); m.isles.push(i);
    }
}
/// Kelp Coast: cold cliffs and pine headlands, stacks and an arch standing off them.
fn kelp(m: &mut Maker) {
    if let Some(p) = m.spot(250.0, 420.0, 640.0, 60.0) {
        let i = m.isle(Style::Hill, p, 200.0, 66.0, 0.95).long(1.35).hills(&[[-0.3, 0.1, 58.0, 0.7], [0.4, -0.1, 44.0, 0.6], [0.1, 0.5, 30.0, 0.4]]).cliffs(&[[0.5, 0.2, 1.0], [0.85, 0.08, 1.0]]).bays(&[[0.08, 0.06, -0.3], [0.3, 0.05, -0.22]]).called("Pine Head", "Grey cliffs with pines along the top, and one shingle cove");
        m.add(i, 7, Rock::Granite, 46.0);
    }
    for (r, peak, a, b, st) in [(135.0f32, 52.0f32, "The kelp channel", "A deep channel between two headlands, kelp from the floor to the light", 5), (110.0, 40.0, "Gannet Head", "White cliffs of birds, and quiet water round behind them", 4), (84.0, 32.0, "Wreckers' Cove", "A horseshoe of cliff with driftwood piled in it", 3), (52.0, 20.0, "The skerries", "Low rocks in a ring, seals on them and weed between", 4)] {
        if let Some(p) = m.spot(r * 1.45, 230.0, 800.0, 46.0) {
            let (x, y, c) = (m.rng.range(-0.3, 0.3), m.rng.range(-0.3, 0.3), m.rng.f());
            let i = m.isle(if r < 60.0 { Style::Rock } else { Style::Hill }, p, r, peak, 0.95).hills(&[[x, y, peak, 0.75], [-y, x + 0.3, peak * 0.6, 0.5]]).cliffs(&[[c, 0.17, 1.0]]).bays(&[[c + 0.5, 0.08, -0.36]]).called(a, b);
            m.add(i, st, Rock::Granite, 38.0);
        }
    }
    // The arch, first of the towers' landmarks to be found by its stretch, and the tall stack.
    if let Some(p) = m.spot(52.0, 170.0, 420.0, 26.0) { let t = m.tower(Rock::Granite, p, 14.0, 44.0, 3.4, 0.3); m.towers.push(t); }
    if let Some(p) = m.spot(40.0, 150.0, 400.0, 26.0) { let t = Tower { notch: 2.0, ..m.tower(Rock::Granite, p, 15.0, 88.0, 1.15, -0.2) }; m.towers.push(t); }
}
/// Stone Forest: limestone towers straight out of green water; an arch, a ring of cliff with a lagoon shut in it, the Sentinel, the Anvil.
fn karst(m: &mut Maker) {
    if let Some(p) = m.spot(55.0, 180.0, 340.0, 25.0) { let t = m.tower(Rock::Lime, p, 13.0, 46.0, 3.6, 0.2); m.towers.push(t); }
    if let Some(p) = m.spot(140.0, 330.0, 620.0, 25.0) { let t = Tower { ring: 78.0, notch: 2.2, ..m.tower(Rock::Lime, p, 24.0, 52.0, 1.12, 0.1) }; m.towers.push(t); }
    if let Some(p) = m.spot(70.0, 300.0, 620.0, 25.0) {
        let t = Tower { notch: 3.2, ..m.tower(Rock::Lime, p, 38.0, 128.0, 1.2, -0.1) }; m.towers.push(t);
        let t = Tower { notch: 2.4, ..m.tower(Rock::Lime, p + vec2(44.0, -30.0), 25.0, 82.0, 1.2, 0.0) }; m.towers.push(t);
    }
    if let Some(p) = m.spot(90.0, 260.0, 640.0, 25.0) { let t = Tower { notch: 3.0, ..m.tower(Rock::Lime, p, 42.0, 50.0, 1.7, 0.9) }; m.towers.push(t); }
    for k in 0..3 {
        let r = m.rng.range(34.0, 62.0);
        if let Some(p) = m.spot(r * 1.3, 200.0, 700.0, 26.0) {
            let l = [("Hidden Sands", "A white beach shut in by towers, seen from nowhere but the water"), ("Swallow Beach", "Sand under a leaning wall, swallows in every crack"), ("The green landing", "A little flat ground, which is a rare thing here")][k];
            let i = m.isle(Style::Cay, p, r, 5.0, 0.1).called(l.0, l.1); m.isles.push(i);
        }
    }
    for c in 0..13 {
        let mid = dir(c as f32 / 13.0 * TAU + m.rng.range(-0.2, 0.2)) * m.rng.range(210.0, 830.0); let (cr, want) = (m.rng.range(60.0, 130.0), 4 + m.rng.below(6)); let mut got = 0;
        for _ in 0..90 {
            if got >= want { break; }
            let p = mid + dir(m.rng.f() * TAU) * (m.rng.f().sqrt() * cr); let k = m.rng.f();
            let (r, h, st, cap) = if k < 0.3 { let r = m.rng.range(13.0, 24.0); (r, r * m.rng.range(2.3, 3.3), m.rng.range(1.0, 1.35), m.rng.range(-0.2, 0.4)) }
                else if k < 0.56 { let r = m.rng.range(13.0, 27.0); (r, r * m.rng.range(1.1, 1.9), m.rng.range(1.0, 1.4), 0.0) }
                else if k < 0.72 { (m.rng.range(24.0, 38.0), m.rng.range(38.0, 62.0), m.rng.range(1.4, 1.8), m.rng.range(0.5, 1.0)) }
                else if k < 0.82 { (m.rng.range(8.0, 12.0), m.rng.range(34.0, 58.0), m.rng.range(2.2, 3.0), -0.3) }
                else { (m.rng.range(4.5, 8.0), m.rng.range(10.0, 26.0), m.rng.range(1.0, 1.5), -0.2) };
            let reach = r * st; let gap = if m.rng.chance(0.25) { -reach * 0.5 } else { m.rng.range(9.0, 34.0) };
            if p.length() - reach < 110.0 || p.length() + reach > 950.0 { continue; }
            if m.towers.iter().enumerate().any(|(n, t)| t.at().distance(p) < t.bound() + reach + if n < 2 { 24.0 } else { gap }) || m.isles.iter().any(|i| vec2(i.x, i.z).distance(p) < i.bound() * 0.8 + reach) { continue; }
            let mut t = m.tower(Rock::Lime, p, r, h, st, cap); t.notch = (r * 0.16).clamp(0.8, 3.0); m.towers.push(t); got += 1;
        }
    }
}
/// Ice Field: tabular bergs afloat, pinnacles, one black nunatak, and the pack with lanes through it.
fn ice(m: &mut Maker) {
    if let Some(p) = m.spot(250.0, 380.0, 560.0, 40.0) { let i = m.isle(Style::Berg, p, 170.0, 34.0, 0.4).long(1.5).bays(&[[0.1, 0.05, -0.3]]).called("The great berg", "A table of ice the size of an island, blue at the foot"); m.isles.push(i); }
    for k in 0..5 {
        let r = m.rng.range(46.0, 110.0);
        if let Some(p) = m.spot(r * 1.35, 220.0, 820.0, 36.0) {
            let h = m.rng.range(16.0, 30.0); let l = [("The blue wall", "A straight cliff of old ice with a calm lee"), ("The broken berg", "Split down the middle, with a lane of still water in it"), ("Seal Table", "A low berg, and seals on every ledge"), ("The slipway", "A berg tipped on its side, its back a ramp into the sea"), ("Wind Table", "Bare ice, swept clean, good for a windmill")][k];
            let i = m.isle(Style::Berg, p, r, h, 0.4).called(l.0, l.1); m.isles.push(i);
        }
    }
    if let Some(p) = m.spot(120.0, 260.0, 800.0, 36.0) { let i = m.isle(Style::Hill, p, 84.0, 58.0, 1.0).hills(&[[0.0, 0.1, 56.0, 0.8]]).called("The nunatak", "The one piece of rock out here, black under its snow"); m.isles.push(i); }
    for _ in 0..6 { let r = m.rng.range(8.0, 20.0); if let Some(p) = m.spot(r * 2.0, 170.0, 860.0, 20.0) { let (h, st) = (r * m.rng.range(2.0, 3.6), m.rng.range(1.0, 1.7)); let t = m.tower(Rock::Ice, p, r, h, st, -1.0); m.towers.push(t); } }
    if let Some(p) = m.spot(45.0, 220.0, 700.0, 20.0) { m.mark(Scatter::IceArch, p, Some(0.0), 1.0); }
    let arch = m.marks.first().map(|a| vec2(a.x, a.z));
    for _ in 0..6 {
        let c = dir(m.rng.f() * TAU) * m.rng.range(200.0, 780.0);
        for _ in 0..34 {
            let p = c + dir(m.rng.f() * TAU) * (m.rng.f().sqrt() * 130.0); let r = m.rng.range(6.0, 19.0);
            if p.length() > 130.0 + r && arch.is_none_or(|a| a.distance(p) > 40.0 + r) && m.isles.iter().all(|i| vec2(i.x, i.z).distance(p) > i.r * i.stretch * 1.12 + r * 1.25 + 2.5) && m.towers.iter().all(|t| t.at().distance(p) > t.bound() + r + 8.0) { let i = m.isle(Style::Floe, p, r, 1.0, 0.0).long(1.15); m.isles.push(i); }
        }
    }
}
/// Glowing Sea: pale shoals, low cays, and standing stones in a ring.
fn glow(m: &mut Maker) {
    let a = m.rng.f() * TAU; let p = dir(a) * 300.0;
    let i = m.isle(Style::Bank, p, 105.0, 1.6, 0.1).called("The ring of stones", "Standing stones in a ring on a pale shoal. Nobody knows whose"); m.isles.push(i);
    for k in 0..13 { let t = k as f32 / 13.0 * TAU; let q = p + dir(t) * 46.0; m.marks.push(Mark { kind: Scatter::StandingStone, x: q.x, z: q.y, y: None, yaw: t, scale: 1.5 + 0.07 * ((k * 7) % 5) as f32 }); }
    m.marks.push(Mark { kind: Scatter::StandingStone, x: p.x, z: p.y, y: None, yaw: a, scale: 2.3 });
    for k in 0..9 {
        let r = m.rng.range(45.0, 130.0);
        if let Some(p) = m.spot(r * 1.3, 130.0, 820.0, 24.0) {
            let h = m.rng.range(1.8, 4.5); let i = m.isle(Style::Bank, p, r, h, 0.1).called("The pale shoal", "White sand a little way under, and light in every ripple"); m.isles.push(i);
            if k % 3 == 0 { for _ in 0..3 { let q = p + vec2(m.rng.range(-0.5, 0.5), m.rng.range(-0.5, 0.5)) * r; let s = m.rng.range(0.9, 1.7); m.mark(Scatter::StandingStone, q, None, s); } }
        }
    }
    for _ in 0..3 { let r = m.rng.range(28.0, 52.0); if let Some(p) = m.spot(r * 1.4, 200.0, 760.0, 30.0) { let i = m.isle(Style::Cay, p, r, 3.6, 0.0).called("Lantern Cay", "A low cay that shines round its edge all night"); m.isles.push(i); } }
}
/// Floating Isles: rafts of pumice grown over with palms, nothing under them.
fn drift(m: &mut Maker) {
    if let Some(p) = m.spot(190.0, 300.0, 470.0, 40.0) { let i = m.isle(Style::Raft, p, 135.0, 19.0, 0.3).bays(&[[0.15, 0.06, -0.35]]).hills(&[[-0.2, 0.1, 14.0, 0.7]]).called("The great raft", "A floating island with a wood on it, held together by kelp"); m.isles.push(i); }
    for _ in 0..11 { let r = m.rng.range(20.0, 72.0); if let Some(p) = m.spot(r * 1.4, 170.0, 820.0, 26.0) { let h = m.rng.range(4.0, 11.0); let i = m.isle(Style::Raft, p, r, h, 0.2).hills(&[[0.1, 0.0, h * 0.8, 0.7]]).called("A drifting garden", "Pumice grown over with palms, and the dark going down under it"); m.isles.push(i); } }
}
/// Ship Graveyard: hulks aground on banks, and weedy mud.
fn graveyard(m: &mut Maker) {
    use Scatter::*;
    for (k, kind) in [LinerBow, HulkBow, HulkMid, MastWreck, Barge, HulkBow, MastWreck, HulkMid, Barge, MastWreck, HulkBow, MastWreck].into_iter().enumerate() {
        let (r, near, far) = if k == 0 { (70.0, 260.0, 380.0) } else { (m.rng.range(34.0, 60.0), 150.0, 800.0) };
        if let Some(p) = m.spot(r, near, far, 26.0) { let deep = if k == 0 { 11.0 } else { m.rng.range(4.5, 8.0) }; let i = m.isle(Style::Bank, p, r, deep, 0.1).called("Among the hulks", "Dead ships on every side, and not a breath to move them"); m.isles.push(i); m.mark(kind, p, None, 1.0); }
    }
    for _ in 0..4 { let r = m.rng.range(24.0, 46.0); if let Some(p) = m.spot(r * 1.5, 180.0, 780.0, 30.0) { let i = m.isle(Style::Mud, p, r, 1.6, 0.0).long(1.6).called("The weed bank", "Mud and weed, and the ribs of something in it"); m.isles.push(i); } }
}
/// Maelstrom: black teeth in a ring, more of them adrift outside it, and one crooked island in the eye.
fn maelstrom(m: &mut Maker, fa: f32) {
    for k in 0..19 {
        let a = k as f32 / 19.0 * TAU + m.rng.range(-0.1, 0.1); if k % 6 == 5 { continue; }
        let p = dir(a) * m.rng.range(285.0, 370.0); let (r, h, st) = (m.rng.range(9.0, 24.0), m.rng.range(22.0, 74.0), m.rng.range(1.2, 2.2));
        let mut t = m.tower(Rock::Basalt, p, r, h, st, -0.8); (t.sin, t.cos) = (a + 1.2).sin_cos(); m.towers.push(t);
    }
    for _ in 0..16 { let r = m.rng.range(6.0, 15.0); if let Some(p) = m.spot(r * 2.0, 420.0, 860.0, 22.0) { let (h, st) = (m.rng.range(9.0, 36.0), m.rng.range(1.0, 2.2)); let t = m.tower(Rock::Basalt, p, r, h, st, -0.7); m.towers.push(t); } }
    let i = m.isle(Style::Crescent, dir(fa) * 130.0, 42.0, 12.0, 0.8).ring(17.0, &[[0.2, 0.12, 1.0]]).called("The still eye", "One crooked black island where the wind stops"); m.isles.push(i);
}
/// Drowned City: the terraces are field.rs's; here what stands on them.
fn drowned(m: &mut Maker, fa: f32) {
    let (f, side) = (dir(fa), vec2(-fa.sin(), fa.cos())); let c = f * CITY; let at = |u: f32, v: f32| c + f * u + side * v;
    let mut put = |kind, p: Vec2, yaw| m.marks.push(Mark { kind, x: p.x, z: p.y, y: None, yaw, scale: 1.0 });
    put(Scatter::Temple, c, fa); put(Scatter::Colossus, at(-175.0, 62.0), fa + TAU * 0.5);
    for k in 0..14 { for v in [-15.0f32, 15.0] { let kind = if k % 4 == 2 { Scatter::Statue } else if m.rng.f() < 0.6 { Scatter::Column } else { Scatter::BrokenColumn }; put(kind, at(-52.0 - k as f32 * 15.0, v), fa - v.signum() * TAU * 0.25); } }
    for k in 0..16 { let t = k as f32 / 16.0 * TAU; if t.cos() < -0.9 { continue; } let kind = if m.rng.chance(0.55) { Scatter::Column } else { Scatter::BrokenColumn }; put(kind, at(t.cos() * 62.0, t.sin() * 62.0), t); }
}
/// How far from the middle the drowned city's heart is.
pub const CITY: f32 = 330.0;
/// Ice Cathedral: one great berg aground, its walls set with spires (hollowed in caves.rs), and plain bergs about it.
fn cathedral(m: &mut Maker, fa: f32) {
    let p = dir(fa) * 330.0; let side = vec2(-fa.sin(), fa.cos());
    let i = m.isle(Style::Berg, p, 92.0, 46.0, 0.4).long(1.9).turned(fa).called("The nave", "A hall of blue ice open to the sea, tall enough for any mast"); m.isles.push(i);
    for k in 0..8 { let q = p + dir(fa) * (-120.0 + (k / 2) as f32 * 80.0 + m.rng.range(-8.0, 8.0)) + side * if k % 2 == 0 { 58.0 } else { -58.0 }; let (r, h) = (m.rng.range(13.0, 19.0), m.rng.range(82.0, 132.0)); let t = m.tower(Rock::Ice, q, r, h, 1.1, -1.0); m.towers.push(t); }
    for _ in 0..8 { let r = m.rng.range(9.0, 18.0); if let Some(p) = m.spot(r * 1.8, 180.0, 820.0, 26.0) { let h = r * m.rng.range(2.4, 4.2); let t = m.tower(Rock::Ice, p, r, h, 1.2, -1.0); m.towers.push(t); } }
    for _ in 0..4 { let r = m.rng.range(40.0, 80.0); if let Some(p) = m.spot(r * 1.35, 240.0, 820.0, 30.0) { let h = m.rng.range(14.0, 26.0); let i = m.isle(Style::Berg, p, r, h, 0.4).called("The quiet berg", "Plain ice, and a fine view of the spires"); m.isles.push(i); } }
    if let Some(p) = m.spot(40.0, 200.0, 600.0, 20.0) { m.mark(Scatter::IceSpire, p, Some(0.0), 1.0); }
}
/// Blue Water and the High Seas: no land, only drowned mountains whose tops come up into the light.
fn open(m: &mut Maker, warm: bool) {
    for k in 0..8 {
        let r = m.rng.range(55.0, 125.0);
        if let Some(p) = m.spot(r, 120.0, 780.0, 60.0) {
            let (h, rug) = (m.rng.range(7.0, 19.0), m.rng.range(0.1, 0.8));
            let l = if warm { [("The coral bank", "A drowned mountain with a garden on its top, and nothing but blue all round"), ("Turtle Bank", "A flat-topped bank where turtles come to be cleaned"), ("The edge", "Coral on one side, two hundred metres of water on the other"), ("The anchorage", "The shallowest water for days in any direction")] }
                else { [("The grey bank", "A seamount under the swell: weed, cod, and something to hold an anchor"), ("The fishing ground", "Cold water rising over a drowned hill, and all that feeds in it"), ("The stone garden", "Boulders and sea fans, and ore on the slopes under them"), ("The last shoal", "The end of shallow water. After this it is only deep")] }[k % 4];
            let i = m.isle(Style::Bank, p, r, h, rug).called(l.0, l.1); m.isles.push(i);
        }
    }
}
