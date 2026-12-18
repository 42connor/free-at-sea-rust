//! What a part is as a solid: boxes and slopes in its own cell, facing +x as the models do (an edge part on the +x edge).
use super::{CELL, RISE};
use crate::ids::PartId;
use glam::{Vec3, vec3};

/// How thick a deck is, under the foot of its cell.
pub const BOARD: f32 = 0.16;
/// Half a wall's thickness.
pub const WALL: f32 = 0.08;
/// Half the width of a doorway, and how high it is.
pub const DOOR_HALF: f32 = 0.48;
pub const DOOR_HIGH: f32 = 2.1;
/// How far a roof's slope climbs in a cell.
pub const ROOF_RISE: f32 = 1.2;
const H: f32 = CELL / 2.0;

#[derive(Clone, Copy, Debug)]
pub struct Sh {
    pub lo: Vec3,
    pub hi: Vec3,
    /// Cut by a slope that climbs toward +x: its height at `lo.x` and at `hi.x`, and how thick it is under that.
    pub ramp: Option<(f32, f32, f32)>,
    /// Looked at but walked through: a door's leaf.
    pub leaf: bool,
}
const fn bx(x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32) -> Sh { Sh { lo: Vec3::new(x0, y0, z0), hi: Vec3::new(x1, y1, z1), ramp: None, leaf: false } }
/// A box in the middle of the cell, so wide each way and so high.
const fn mid(w: f32, d: f32, h: f32) -> Sh { bx(-w / 2.0, w / 2.0, 0.0, h, -d / 2.0, d / 2.0) }
const fn leaf(s: Sh) -> Sh { Sh { leaf: true, ..s } }
const fn jambs(h: f32) -> [Sh; 4] {
    [bx(H - WALL, H + WALL, 0.0, h, -H, -DOOR_HALF), bx(H - WALL, H + WALL, 0.0, h, DOOR_HALF, H), bx(H - WALL, H + WALL, DOOR_HIGH, RISE, -DOOR_HALF, DOOR_HALF), leaf(bx(H - 0.03, H + 0.03, 0.0, DOOR_HIGH, -DOOR_HALF, DOOR_HALF))]
}
static DECK: [Sh; 1] = [bx(-H, H, -BOARD, 0.0, -H, H)];
static WALLS: [Sh; 1] = [bx(H - WALL, H + WALL, 0.0, RISE, -H, H)];
static PANE: [Sh; 1] = [bx(H - 0.04, H + 0.04, 0.0, RISE, -H, H)];
static DOOR: [Sh; 4] = jambs(RISE);
static RAIL: [Sh; 1] = [bx(H - 0.06, H + 0.06, 0.0, 1.0, -H, H)];
/// A fence one, two and three high.
static FENCE: [[Sh; 1]; 3] = [[bx(H - 0.07, H + 0.07, 0.0, 1.0, -H, H)], [bx(H - 0.07, H + 0.07, 0.0, 2.0, -H, H)], [bx(H - 0.07, H + 0.07, 0.0, RISE, -H, H)]];
/// The most a fence stands in its own cell: past that the next goes in the cell over it.
pub const FENCE_HIGH: u8 = 3;
static GATE: [Sh; 3] = [bx(H - 0.06, H + 0.06, 0.0, 1.0, -H, -DOOR_HALF), bx(H - 0.06, H + 0.06, 0.0, 1.0, DOOR_HALF, H), leaf(bx(H - 0.03, H + 0.03, 0.1, 0.95, -DOOR_HALF, DOOR_HALF))];
static BLOCK: [Sh; 1] = [mid(CELL, CELL, RISE)];
static ROOF: [Sh; 1] = [Sh { lo: Vec3::new(-H, 0.0, -H), hi: Vec3::new(H, ROOF_RISE + 0.1, H), ramp: Some((ROOF_RISE + 0.1, 0.1, 0.3)), leaf: false }];
static STAIR: [Sh; 1] = [Sh { lo: Vec3::new(-H, 0.0, -0.58), hi: Vec3::new(H, RISE, 0.58), ramp: Some((0.12, RISE, 0.5)), leaf: false }];
static LADDER: [Sh; 1] = [Sh { lo: Vec3::new(0.0, 0.0, -0.32), hi: Vec3::new(H - 0.05, RISE, 0.32), ramp: Some((0.3, RISE, 0.6)), leaf: false }];
static LEG: [Sh; 1] = [mid(0.2, 0.2, RISE)];
static POST: [Sh; 1] = [mid(0.2, 0.2, RISE)];
static LAMP: [Sh; 1] = [mid(0.24, 0.24, 2.3)];
static PALM: [Sh; 1] = [mid(0.5, 0.5, 2.0)];
static AWNING: [Sh; 1] = [bx(-H, H, 2.1, 2.5, -H, H)];
static BUNK: [Sh; 1] = [bx(-0.73, 0.13, 0.0, 2.0, -0.73, 0.73)];
static TABLE: [Sh; 1] = [mid(1.1, 1.1, 0.76)];
static PLANTER: [Sh; 1] = [mid(1.3, 1.3, 0.55)];
static SOLAR: [Sh; 1] = [mid(1.4, 1.4, 0.95)];
static MACHINE: [Sh; 1] = [mid(1.2, 1.2, 1.5)];
static WIND: [Sh; 2] = [mid(0.5, 0.5, 2.0), leaf(mid(0.9, 1.2, 2.95))];
static WAVE: [Sh; 1] = [bx(-0.7, 0.7, 1.0, 2.9, -0.7, 0.7)];
static TANK: [Sh; 1] = [mid(1.25, 1.25, 2.5)];
static LINES: [Sh; 1] = [bx(-0.65, 0.65, 0.3, 2.7, -0.65, 0.65)];
static DOCK: [Sh; 1] = [mid(1.3, 1.3, 2.4)];
static BENCHTOP: [Sh; 1] = [bx(-0.68, 0.12, 0.0, 0.95, -0.68, 0.68)];
static DESK: [Sh; 1] = [mid(0.9, 1.1, 0.8)];
static CLEAT: [Sh; 1] = [bx(H - 0.22, H + 0.05, 0.0, 0.25, -0.25, 0.25)];
static STALL: [Sh; 1] = [mid(1.3, 1.3, 1.0)];
static MAST: [Sh; 1] = [mid(0.55, 0.55, 2.95)];
static BEACON: [Sh; 1] = [mid(1.2, 1.2, 2.6)];
static COT: [Sh; 1] = [bx(-0.62, 0.14, 0.0, 0.7, -0.7, 0.7)];
static CRANE: [Sh; 2] = [mid(0.6, 0.6, 2.6), leaf(bx(-0.6, H, 2.2, 2.7, -0.15, 0.15))];
static SEAT: [Sh; 1] = [mid(0.5, 1.3, 0.48)];
static BOXES: [Sh; 1] = [bx(H - 0.3, H, 0.0, 0.45, -0.7, 0.7)];
static HERBS: [Sh; 1] = [mid(0.9, 0.9, 0.5)];
static VINES: [Sh; 1] = [bx(H - 0.15, H, 1.7, 2.95, -H, H)];
static PUMP: [Sh; 1] = [mid(0.7, 0.7, 0.8)];
static CHEST: [Sh; 1] = [mid(0.7, 1.1, 0.65)];
static PLINTH: [Sh; 1] = [mid(0.7, 0.7, 1.3)];

pub fn shape(id: PartId) -> &'static [Sh] {
    use PartId::*;
    match id {
        Floor | Glassfloor => &DECK,
        Wall | Window | Hull | Glass => &WALLS,
        Pane => &PANE,
        Door | Lock => &DOOR,
        Rail => &RAIL,
        Gate => &GATE,
        Float | Ballast | Glassblock => &BLOCK,
        Roof => &ROOF,
        Stair => &STAIR,
        Ladder => &LADDER,
        Leg => &LEG,
        Post => &POST,
        Lamp => &LAMP,
        Palm => &PALM,
        Awning => &AWNING,
        Bunk => &BUNK,
        Table => &TABLE,
        Planter => &PLANTER,
        Solar => &SOLAR,
        Battery | Desal | Bed | Dredge | Fueltank => &MACHINE,
        Wind => &WIND,
        Wave => &WAVE,
        Tank => &TANK,
        Mussel | Kelp | Pen => &LINES,
        Dock => &DOCK,
        Workbench | Labbench => &BENCHTOP,
        Desk => &DESK,
        Cleat => &CLEAT,
        Stall => &STALL,
        Mast => &MAST,
        Beacon => &BEACON,
        Cot => &COT,
        Crane => &CRANE,
        Bench => &SEAT,
        Flowers => &BOXES,
        Herbs => &HERBS,
        Vines => &VINES,
        Pump => &PUMP,
        Chest => &CHEST,
        Plinth => &PLINTH,
        Smelter | Stove => &MACHINE,
        Craftbench => &BENCHTOP,
        Barrel | Signal => &PUMP,
        Brickwall => &WALLS,
        Ironrail => &RAIL,
        Fence => &FENCE[0],
    }
}

/// A part's solid as it stands: a fence is as high as it has been laid.
pub fn shape_of(p: &super::Part) -> &'static [Sh] {
    if p.id == PartId::Fence { &FENCE[(p.mark.clamp(1, FENCE_HIGH) - 1) as usize] } else { shape(p.id) }
}

/// A way turned `k` quarters as a part is: +x, then +z, -x, -z.
pub fn turned(k: u8, v: Vec3) -> Vec3 {
    match k % 4 {
        0 => v,
        1 => vec3(-v.z, v.y, v.x),
        2 => vec3(-v.x, v.y, -v.z),
        _ => vec3(v.z, v.y, -v.x),
    }
}
pub fn unturned(k: u8, v: Vec3) -> Vec3 { turned((4 - k % 4) % 4, v) }

impl Sh {
    /// The slope's height over a place along it, or the box's top.
    pub fn top(&self, x: f32) -> f32 {
        match self.ramp {
            Some((a, b, _)) => a + (b - a) * ((x - self.lo.x) / (self.hi.x - self.lo.x)).clamp(0.0, 1.0),
            None => self.hi.y,
        }
    }
    pub fn holds(&self, p: Vec3) -> bool {
        p.cmpge(self.lo).all() && p.cmple(self.hi).all() && self.ramp.is_none_or(|(_, _, thick)| { let t = self.top(p.x); p.y <= t && p.y >= t - thick })
    }
    /// Where a ray from outside meets it: how far along, and which way it faces there.
    pub fn ray(&self, o: Vec3, d: Vec3) -> Option<(f32, Vec3)> {
        let (mut t0, mut t1, mut n) = (f32::NEG_INFINITY, f32::INFINITY, Vec3::ZERO);
        let mut cut = |normal: Vec3, w: f32| -> bool {
            // The half of space where normal · p <= w.
            let (a, b) = (normal.dot(d), w - normal.dot(o));
            if a.abs() < 1e-9 { return b >= 0.0; }
            let t = b / a;
            if a < 0.0 { if t > t0 { t0 = t; n = normal; } } else { t1 = t1.min(t); }
            t0 <= t1
        };
        for (axis, hi, lo) in [(Vec3::X, self.hi.x, self.lo.x), (Vec3::Y, self.hi.y, self.lo.y), (Vec3::Z, self.hi.z, self.lo.z)] {
            if !cut(axis, hi) || !cut(-axis, -lo) { return None; }
        }
        if let Some((a, b, thick)) = self.ramp {
            let k = (b - a) / (self.hi.x - self.lo.x);
            let w = a - k * self.lo.x;
            if !cut(vec3(-k, 1.0, 0.0), w) || !cut(vec3(k, -1.0, 0.0), thick - w) { return None; }
        }
        (t0 >= 0.0 && t0 <= t1).then(|| (t0, n.normalize_or_zero()))
    }
}
