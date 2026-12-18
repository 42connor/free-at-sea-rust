//! Things that happened this step: what sounds, sprays, says and counts listen to. The story and the goals are told by these and nothing else.
use crate::{ids::*, items::Item};
use glam::Vec3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone { Plain, Good, Bad, Grand }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Step, Splash, Dive, Surface, Stroke, Take, Deny, Place, Remove, Dig, Chip, Cut, Pry, Strike, Bite, Hurt, Gasp, Eat, Craft, Learn, Upgrade, Chapter, Discover, Page, Bell, Horn, Conch,
    Thunder, Whale, Dolphin, GullCry, GauntCall, EngineStart, EngineStop, Bump, Hull, Crack, Leak, Pump, FireLit, TorchLit, Coin, Open, Close, Click, Net, Spear, Breach, MythNear, SailFlap, Scope,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A sound, at a place (None: at the ear), and how hard, 0 to 1.
    Sound(Cue, Option<Vec3>, f32),
    /// A splash on the water: rings and spray.
    Splash(Vec3, f32),
    /// Bits thrown up by work: what colour, how many.
    Burst(Vec3, Vec3, u8),
    News(String, Tone),
    /// A big word across the sky.
    Banner(String, String),
    /// A number floating up in the world.
    Float(Vec3, String, Tone),
    Shake(f32),
    /// Screen goes dark over a line, then clears.
    Fade(String, f32),
    // ── What counts toward the goals ──
    Took(Item, u16, Vec3), Stowed, Made(String), Learned(String), Ate(Item), Slept, NightAfloat, Dawn(u32),
    Depth(f32), DugTo(f32), InCave, Ashore, AfloatByDark, Planted, LitLight, SawSpecies(Species), FoundPage(String), EnteredSea(SeaId), FoundVillage(u32),
    Boarded(VesselId), Flew, Built(PartId), Upgraded(PartId, u8), SizeReached(u32), DrainedRoom, MythMet(MythId), MythDone(MythId), GotRelic(Relic), MissionDone(String),
    LostLife(String), SharkTurned, RodeDolphin, ClearedTrash(u32), Raced(f32), ChapterClosed(u8), Ending(u8),
    /// (MAKING) A sheet asked for by something used in the world: "make" the recipes, "smelter" the smelter at hand.
    Open(&'static str),
    /// (LAND) The sea has broken into a dry hole dug below its level, here.
    Flooded(Vec3),
    /// (BOSSES) A boss (its short name) has come to a new phase, 2 or 3; and one has fallen.
    BossPhase(String, u8), BossDown(String),
}
pub type Events = Vec<Event>;
