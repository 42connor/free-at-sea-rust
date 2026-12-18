//! Free building: parts that snap together on a grid, set down one at a time anywhere a hand can reach (blocks.ts, works.ts,
//! machines.ts, economy.ts, drones.ts, size.ts, landbuild.ts).
//! A cell is CELL square and RISE high. A structure has a frame (place and turn) and its parts, cell by cell.
//!
//! In its cell a part faces +x at turn 0, +z at 1, -x at 2, -z at 3 (as the models do): an edge part stands on that side,
//! a stair and a ladder climb toward it, a roof has its eave there and climbs away.
//! `table` what each part is, `shape` its solid, `index` what is worked out of a structure's parts, `touch` bodies and
//! looks, `aim` where a part goes, `hand` setting down and taking away, `flow` what goes on by itself, `drones` the drones.
use crate::{event::Events, ids::*, items::*, land::Land, math::{PI, wrap, yaw_of}, progress::DroneFit, solid::Floor, swell::Water};
use glam::{IVec3, Mat4, Vec3, vec3};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
mod aim;
mod drones;
mod earth;
mod flow;
mod hand;
mod index;
#[cfg(test)]
mod played;
mod shape;
mod table;
#[cfg(test)]
mod tests;
mod touch;
pub use earth::clear_growth;
pub use hand::wooden;
pub const CELL: f32 = 1.5;
pub const RISE: f32 = 3.0;
/// A deck's planks over the still water, for a raft of pontoons.
pub const DECK_Y: f32 = 0.9;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot { Floor, Edge, Fill }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walk { Stand, Stop, Door, Stair, Post, None }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group { Build, Fit, Live }
#[derive(Clone, Copy, Debug)]
pub struct PartSpec { pub id: PartId, pub label: &'static str, pub about: &'static str, pub slot: Slot, pub walk: Walk, pub group: Group, pub kg: f32, pub m3: f32, pub seals: bool,
    /// kWh, m³ and kg a day (Mk I); needs "sky", "under", "waterline" or "".
    pub power: f32, pub water: f32, pub food: f32, pub needs: &'static str, pub sleeps: u8, pub styles: &'static [&'static str], /// The workbench node that opens it, or "".
    pub plan: &'static str }
pub fn spec(id: PartId) -> &'static PartSpec { &table::SPECS[id.n()] }
/// What a part costs in a style.
pub fn cost(id: PartId, style: u8) -> Vec<(Item, u16)> { let p = table::prices(id); p.get(style as usize).or(p.first()).map_or(vec![], |b| b.to_vec()) }
/// What raising a machine from `mark` (1..) to the next costs; None at its last or for what does not upgrade.
pub fn upgrade_cost(id: PartId, mark: u8) -> Option<Vec<(Item, u16)>> {
    let mark = mark.max(1);
    if mark as usize >= marks(id).len() { return None; }
    // The deeper the later: Mk II in scrap, Mk III in ore (machines.ts UPGRADE and MARK_PAID).
    let things: u16 = cost(id, 0).iter().map(|b| b.1).sum();
    let (item, by, over) = if mark == 1 { (Item::Scrap, 1.5, 1.0) } else { (Item::Ore, 3.0, 4.0) };
    Some(vec![(item, (things as f32 * by / over).ceil().max(1.0) as u16)])
}
/// A machine's marks by name, from Mk I; none for what does not upgrade.
pub fn marks(id: PartId) -> &'static [&'static str] { table::marks(id) }
pub const PAINTS: [(&str, Option<[f32; 3]>); 8] = [("Own", None), ("White", Some([0.95, 0.94, 0.9])), ("Sand", Some([0.95, 0.86, 0.6])), ("Coral", Some([0.93, 0.62, 0.55])), ("Sky", Some([0.68, 0.8, 0.88])), ("Sage", Some([0.72, 0.84, 0.74])), ("Navy", Some([0.22, 0.32, 0.5])), ("Slate", Some([0.4, 0.44, 0.5]))];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarSlot { pub id: PartId, pub style: u8, pub paint: u8 }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part { pub id: PartId, pub cell: IVec3, /// Quarter turns: for an edge part, which edge (0 +x, 1 +z, 2 -x, 3 -z).
    pub turn: u8, pub style: u8, pub paint: u8, pub mark: u8, /// Walked through whatever it is.
    pub pass: bool, /// 0 to 1 while a drone is building it; 1 built. 0 is only marked.
    pub built: f32, /// What has piled up to collect (pens, dredges, beds).
    pub stock: f32 }
/// What a structure keeps between steps and never saves.
#[derive(Clone, Debug, Default)]
pub struct Run { ix: OnceLock<index::Index>, /// The `rev` the index was made at.
    at: u32, sink: f32, was: Option<Mat4>, dt: f32, seen: bool, warned: bool }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Structure { pub id: u32, pub pos: Vec3, pub yaw: f32, pub parts: Vec<Part>, /// Stands on the ground: does not ride the swell.
    pub grounded: bool, /// Heave and lean from the swell this step, over `pos`.
    #[serde(skip)] pub lift: f32, /// How much the deck climbs for a metre along its own x and z.
    #[serde(skip)] pub lean: [f32; 2], #[serde(skip)] pub vel: Vec3, /// Goes up when its parts change.
    #[serde(skip)] pub rev: u32, /// The sea still in its rooms: each room's least cell, and how many cells' worth.
    #[serde(default)] pub sea: Vec<(IVec3, f32)>, #[serde(skip)] run: Run }
impl Structure {
    /// The structure's own metres to the world's, lean and all: cell c's foot-centre is at ((c.x+.5)*CELL, c.y*RISE, (c.z+.5)*CELL) in it.
    pub fn root(&self) -> Mat4 {
        let tip = if self.lean == [0.0; 2] { glam::Quat::IDENTITY } else { glam::Quat::from_rotation_arc(Vec3::Y, vec3(-self.lean[0], 1.0, -self.lean[1]).normalize()) };
        Mat4::from_rotation_translation(glam::Quat::from_rotation_y(-self.yaw) * tip, self.pos + Vec3::Y * self.lift)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Hit { pub t: f32, pub at: Vec3, pub normal: Vec3, pub structure: u32, pub part: usize }
/// Where the part in hand would go.
#[derive(Clone, Debug)]
pub struct Ghost { pub structure: Option<u32>, pub root: Mat4, pub part: Part, /// "" if it can go there, else why not.
    pub refusal: &'static str, /// A new structure would stand on the ground.
    pub grounded: bool }
/// What the base makes and needs, a day.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flow { pub power: f32, pub draw: f32, pub bank: f32, pub water: f32, pub thirst: f32, pub food: f32, pub hunger: f32, pub beds: u32, pub cells: u32, pub machines: u32 }
#[derive(Clone, Copy, Debug)]
pub struct Drone { pub pos: Vec3, pub yaw: f32, pub carrying: bool, pub working: bool }
/// The tick's surroundings.
pub struct Air { pub wind: f32, pub sun: f32, pub rain: f32, pub rough: f32, pub night: f32 }
/// What the works keep between steps and never save: the share there is of the power asked for, and whether the drones' work has been told of.
#[derive(Clone, Copy, Debug)]
pub struct Now { power: f32, told: bool }
impl Default for Now { fn default() -> Self { Self { power: 1.0, told: false } } }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Works { pub list: Vec<Structure>, pub next: u32, /// Charge held, kWh; fresh water, m³; fuel litres (oil, bio) live in fleet.
    pub charge: f32, pub fresh: f32, pub pantry: f32, pub anchored: bool, #[serde(skip)] pub flow: Flow, #[serde(skip)] pub drones: Vec<Drone>, /// What the drones gain from what is known: set by whoever keeps the progress.
    #[serde(skip, default = "plain")] pub fit: DroneFit,
    #[serde(skip)] crew: Vec<drones::Crew>, #[serde(skip)] undone: Vec<hand::Put>, #[serde(skip)] run: Now }
/// Drones as they first come.
fn plain() -> DroneFit { DroneFit { carry: 3, pace: 1.0, squid: 1.0, shock: 0.0 } }
impl Default for Works {
    fn default() -> Self { Self { list: vec![], next: 0, charge: 0.0, fresh: 0.0, pantry: 0.0, anchored: false, flow: Flow::default(), drones: vec![], fit: plain(), crew: vec![], undone: vec![], run: Now::default() } }
}
impl Works {
    /// The starter raft: 5×4 pontoons decked over, railed on three sides, a bunk, a panel, a tank, a lamp, the workbench, a fuel tank, a cleat and a crane.
    pub fn starter(at: Vec3, yaw: f32) -> Self {
        let mut parts = vec![];
        let mut put = |id: PartId, x: i32, y: i32, z: i32, turn: u8| parts.push(Part::new(BarSlot { id, style: 0, paint: 0 }, IVec3::new(x, y, z), turn));
        for z in -2..=1 { for x in -2..=2 {
            put(PartId::Float, x, -1, z, 0);
            put(PartId::Floor, x, 0, z, 0);
            if z == 1 { put(PartId::Rail, x, 0, z, 1); }
            if x == 2 { put(PartId::Rail, x, 0, z, 0); }
            if x == -2 { put(PartId::Rail, x, 0, z, 2); }
        } }
        // The fourth side, -z, is the open one.
        for (id, x, z, turn) in [(PartId::Solar, -2, 1, 3), (PartId::Tank, -1, 1, 3), (PartId::Bunk, 0, 1, 3), (PartId::Workbench, 1, 1, 3), (PartId::Fueltank, 2, 1, 3), (PartId::Lamp, 2, -2, 0), (PartId::Cleat, 0, -2, 3), (PartId::Crane, -2, -2, 3)] { put(id, x, 0, z, turn); }
        let s = Structure { id: 1, pos: vec3(at.x, DECK_Y, at.z), yaw, parts, grounded: false, lift: 0.0, lean: [0.0; 2], vel: Vec3::ZERO, rev: 1, sea: vec![], run: Run::default() };
        let mut w = Self { list: vec![s], next: 2, charge: flow::PACK, fresh: 1.0, anchored: true, ..Default::default() };
        w.sum();
        w
    }
    pub fn get(&self, id: u32) -> Option<&Structure> { self.list.iter().find(|s| s.id == id) }
    /// The first structure: the raft begun on.
    pub fn home(&self) -> Option<&Structure> { self.list.first() }
    pub fn has(&self, id: PartId) -> bool { self.list.iter().any(|s| s.parts.iter().any(|p| p.id == id && p.built >= 1.0)) }
}
