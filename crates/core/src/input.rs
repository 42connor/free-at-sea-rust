//! What the player wants: held things every step, pressed things once.
use crate::{ids::*, kit::BarSlot};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Right (+x) and ahead (+y), -1 to 1: feet, strokes, throttle (y) and rudder (x).
    pub walk: Vec2,
    pub up: bool,
    pub down: bool,
    pub run: bool,
    /// The main button held (work, dig, strike, place) and the second (remove).
    pub main: bool,
    pub alt: bool,
    /// Where the eye looks.
    pub yaw: f32,
    pub pitch: f32,
    pub telescope: bool,
    /// (ENCHANT) The cast key held: a chosen spell gathers on what is held or looked at.
    pub cast: bool,
}
/// A press.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Act {
    /// The thing nearest to hand: board, climb, open, talk, sleep in the bunk looked at. One key that always does the sensible thing.
    Use,
    Take, Jump, NextTool, Hold(Tool), Light, Fire, Sleep, Eat, Stow, Make, Grab, Feed, Horn, Arm, Trawl, Refuel, Tow, Right,
    /// Building.
    Bar(u8), BarStep(i8), EmptyHand, Style, Paint(i8), Turn, Pass, Place, Remove, Copy, Undo, Upgrade,
    View, ScopeStep(i8),
    /// (ENCHANT) Casts the chosen spell without holding: what a tap on its prompt does.
    Cast,
}
/// Something asked for from a list or a sheet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ask {
    Learn(String), Wear(String), SetBar(u8, Option<BarSlot>), Boat(VesselId), Answer(u8), CloseCard,
    StowAll, TakeFromStore(crate::items::Item, u16), EatItem(crate::items::Item), DropItem(crate::items::Item, u16), PlantSeed,
    AcceptMission(String), TrackMission(Option<String>), Trade { village: u32, offer: u8 }, Waypoint(Option<[f32; 2]>),
    Anchor(bool), SetGear(crate::ids::Relic, bool), FastTravel(u32), Creative(bool),
    /// (MAKING) A recipe of `make::BOOK` by its id, so many times; a load or fuel into the smelter at hand; what it has made, out.
    Craft(String, u8), SmelterLoad(crate::items::Item, u16), SmelterFuel(crate::items::Item, u16), SmelterTake,
    /// (ENCHANT) Chooses the spell the cast key casts ("" for none); lifts a spell off the nth enchanted thing.
    Spell(String), Lift(u8, String),
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Difficulty { Easy, Medium, Hard, Creative }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NewWorld { pub seed: String, pub sea: SeaId, pub difficulty: Difficulty, pub name: String, pub look: u8, /// Which of the surveyed sites.
    pub site: u8 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray { pub from: Vec3, pub dir: Vec3 }
