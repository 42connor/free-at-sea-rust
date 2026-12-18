//! What each kind of animal is, in numbers: how it lives, where, how many together, how big and how fast. Metres and seconds.
//! Where the original had them they are its own (pelagic.ts LIFE and ROOM, reef.ts, ecology.ts LIFE); lengths are the real animals'.
use crate::ids::{SeaId, Species, Species as S};
/// Seas by what lives in them (biomes.ts `life`). The lake has only small fry and gulls; nothing lives in the graveyard.
pub const WARM: u8 = 1;
pub const OPEN: u8 = 2;
pub const NORTH: u8 = 4;
pub const LAKE: u8 = 8;
pub const DEAD: u8 = 16;
pub fn family(sea: SeaId) -> u8 { match sea {
    SeaId::Kelp | SeaId::HighSeas | SeaId::Maelstrom => OPEN, SeaId::Ice | SeaId::Cathedral => NORTH, SeaId::Lake => LAKE, SeaId::Graveyard => DEAD, _ => WARM } }
/// Whether the bottom here is a cold one (kelp, cod and lobsters) and not coral.
pub fn cold_bottom(sea: SeaId) -> bool { matches!(sea, SeaId::Kelp | SeaId::Ice | SeaId::Cathedral | SeaId::Maelstrom | SeaId::Lake) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way { /// A packed ball that turns about itself and travels.
    Ball, /// Keeps to its patch of the bottom, or to what it shelters under.
    Reef, /// Travels alone or in a loose school.
    Roam, Jelly, /// Walks or sits on the ground.
    Bottom, /// Lies on the sand, and glides off.
    Ray, /// Head out of a hole.
    Den, /// Stands in the sand and withdraws.
    Eel, Pod, Whale, Seal, Bird, Flier, Shark, Gaunt, /// Walks the land: `beast`.
    Land, /// Flies over the land from perch to perch, or out of a roost: `wing`.
    Wing }
#[derive(Clone, Copy, Debug)]
pub struct Kind { pub sp: Species, pub way: Way, /// The seas it is in.
    pub fam: u8, /// How many together, least and most.
    pub n: (u16, u16), /// Metres down (in the air, less than 0): also what the guide says.
    pub depth: (f32, f32), /// The least water it will be in.
    pub water: f32, /// How many groups are kept about; 0 for what comes with a patch or a moment.
    pub keep: u8, /// Seconds from one visit to the next.
    pub rest: f32, /// -1 by day only, 1 by night only.
    pub hours: i8, pub size: f32, pub slow: f32, pub fast: f32, pub apart: f32, /// How far it roams from its middle.
    pub reach: f32, /// How near it may come into being, unseen, and how far off it cannot be made out.
    pub ring: (f32, f32) }
#[allow(clippy::too_many_arguments)]
const fn k(sp: Species, way: Way, fam: u8, n: (u16, u16), depth: (f32, f32), water: f32, keep: u8, rest: f32, hours: i8, size: f32, speed: (f32, f32), apart: f32, reach: f32, ring: (f32, f32)) -> Kind { Kind { sp, way, fam, n, depth, water, keep, rest, hours, size, slow: speed.0, fast: speed.1, apart, reach, ring } }
const P: (f32, f32) = (18.0, 48.0);
#[allow(clippy::too_many_arguments)]
const fn reef(sp: Species, fam: u8, n: (u16, u16), depth: (f32, f32), size: f32, speed: (f32, f32), apart: f32, reach: f32) -> Kind { k(sp, Way::Reef, fam, n, depth, 2.0, 0, 0.0, 0, size, speed, apart, reach, P) }
#[allow(clippy::too_many_arguments)]
const fn floor(sp: Species, way: Way, fam: u8, n: (u16, u16), depth: (f32, f32), size: f32, slow: f32, fast: f32) -> Kind { k(sp, way, fam, n, depth, 2.0, 0, 0.0, 0, size, (slow, fast), size, 6.0, P) }
const ANY: u8 = WARM | OPEN | NORTH;
/// In the order of `Species`.
pub static KINDS: [Kind; Species::COUNT] = [
    k(S::Humpback, Way::Whale, ANY, (1, 1), (0.0, 16.0), 24.0, 1, 75.0, 0, 13.5, (2.6, 4.5), 14.0, 0.0, (95.0, 150.0)),
    k(S::Dolphin, Way::Pod, WARM | OPEN, (3, 5), (0.0, 10.0), 5.0, 1, 95.0, 0, 2.6, (4.0, 9.0), 2.2, 3.0, (55.0, 80.0)),
    k(S::Orca, Way::Pod, NORTH, (3, 3), (0.0, 14.0), 9.0, 1, 110.0, 0, 7.0, (3.0, 7.0), 6.0, 6.0, (80.0, 120.0)),
    k(S::Whitetip, Way::Shark, WARM | OPEN, (1, 1), (0.5, 16.0), 8.0, 2, 30.0, 0, 3.0, (1.6, 8.0), 3.0, 0.0, (45.0, 62.0)),
    k(S::Turtle, Way::Roam, WARM, (1, 1), (0.0, 14.0), 4.0, 2, 25.0, 0, 1.1, (0.7, 1.8), 2.0, 0.0, (30.0, 52.0)),
    k(S::Manta, Way::Roam, WARM, (1, 5), (2.0, 14.0), 8.0, 1, 50.0, 0, 4.2, (1.4, 3.2), 6.0, 1.0, (45.0, 68.0)),
    k(S::MoonJelly, Way::Jelly, WARM | OPEN, (14, 26), (1.5, 9.0), 6.0, 1, 20.0, 0, 0.35, (0.10, 0.25), 1.8, 7.0, (30.0, 50.0)),
    k(S::Stinger, Way::Jelly, OPEN, (12, 22), (2.0, 28.0), 10.0, 1, 20.0, 0, 0.12, (0.12, 0.30), 1.6, 7.0, (30.0, 48.0)),
    k(S::LionsMane, Way::Jelly, NORTH, (1, 2), (2.0, 14.0), 8.0, 2, 25.0, 0, 1.8, (0.10, 0.25), 7.0, 7.0, (40.0, 60.0)),
    k(S::Sardine, Way::Ball, WARM | OPEN, (170, 250), (2.0, 14.0), 8.0, 2, 14.0, 0, 0.2, (0.9, 4.2), 0.42, 3.0, (38.0, 56.0)),
    k(S::Herring, Way::Ball, NORTH, (170, 250), (2.0, 16.0), 8.0, 2, 14.0, 0, 0.25, (0.8, 3.8), 0.48, 3.2, (38.0, 56.0)),
    k(S::Tuna, Way::Roam, OPEN, (5, 8), (3.0, 18.0), 12.0, 1, 35.0, 0, 1.8, (3.2, 9.0), 2.6, 3.0, (48.0, 66.0)),
    k(S::Sailfish, Way::Roam, WARM | OPEN, (1, 3), (1.5, 12.0), 12.0, 1, 60.0, -1, 2.8, (2.8, 10.0), 4.0, 3.0, (48.0, 68.0)),
    k(S::FlyingFish, Way::Flier, WARM | OPEN, (6, 10), (-2.0, 3.0), 6.0, 0, 20.0, 0, 0.3, (4.0, 13.0), 1.2, 3.0, (6.0, 40.0)),
    k(S::Barracuda, Way::Roam, WARM, (1, 3), (2.0, 12.0), 5.0, 1, 45.0, 0, 1.3, (0.6, 7.0), 2.2, 1.5, (34.0, 54.0)),
    k(S::WhaleShark, Way::Roam, WARM, (1, 1), (2.5, 12.0), 16.0, 1, 90.0, 0, 9.0, (1.1, 1.8), 9.0, 0.0, (60.0, 85.0)),
    k(S::Hammerhead, Way::Roam, WARM | OPEN, (9, 14), (10.0, 26.0), 18.0, 1, 60.0, 0, 2.8, (1.3, 3.0), 3.6, 5.0, (46.0, 66.0)),
    k(S::Squid, Way::Roam, WARM | OPEN, (10, 18), (2.0, 12.0), 12.0, 1, 20.0, 1, 0.45, (1.0, 7.0), 1.1, 2.5, (32.0, 50.0)),
    k(S::SpermWhale, Way::Whale, OPEN, (1, 1), (0.0, 28.0), 38.0, 1, 200.0, 0, 15.0, (1.8, 3.0), 15.0, 0.0, (130.0, 190.0)),
    k(S::Booby, Way::Bird, WARM | OPEN, (5, 9), (-30.0, 2.0), 6.0, 1, 30.0, 0, 0.75, (8.0, 22.0), 2.5, 18.0, (180.0, 280.0)),
    k(S::Gannet, Way::Bird, NORTH, (7, 12), (-34.0, 3.0), 6.0, 1, 30.0, 0, 0.9, (9.0, 25.0), 2.8, 22.0, (180.0, 300.0)),
    k(S::Gull, Way::Bird, ANY | LAKE, (3, 6), (-24.0, 0.0), 0.5, 1, 15.0, 0, 0.6, (7.0, 14.0), 2.2, 13.0, (150.0, 240.0)),
    k(S::Beluga, Way::Pod, NORTH, (4, 7), (0.0, 18.0), 9.0, 1, 80.0, 0, 4.3, (1.8, 4.5), 4.6, 5.0, (60.0, 90.0)),
    k(S::Narwhal, Way::Pod, NORTH, (3, 6), (0.0, 22.0), 14.0, 1, 110.0, 0, 4.3, (1.8, 4.5), 5.0, 5.0, (70.0, 100.0)),
    k(S::HarpSeal, Way::Seal, NORTH, (2, 5), (0.0, 12.0), 3.0, 1, 30.0, 0, 1.7, (1.4, 5.0), 2.6, 4.0, (48.0, 75.0)),
    reef(S::Tang, WARM, (3, 6), (2.0, 24.0), 0.28, (0.35, 2.2), 0.5, 3.5),
    reef(S::Parrotfish, WARM, (1, 3), (2.0, 24.0), 0.4, (0.3, 2.0), 0.8, 4.5),
    reef(S::Wrasse, WARM, (3, 6), (2.0, 24.0), 0.15, (0.35, 1.8), 0.3, 2.5),
    reef(S::Chromis, WARM, (10, 18), (2.0, 24.0), 0.12, (0.25, 2.0), 0.28, 1.6),
    reef(S::Sergeant, WARM, (4, 9), (2.0, 20.0), 0.18, (0.35, 2.0), 0.4, 2.2),
    reef(S::Clownfish, WARM, (2, 4), (2.0, 18.0), 0.1, (0.2, 1.2), 0.18, 0.35),
    reef(S::Butterflyfish, WARM, (2, 2), (2.0, 24.0), 0.1, (0.25, 1.6), 0.25, 2.4),
    reef(S::Grouper, WARM, (1, 1), (4.0, 30.0), 0.8, (0.2, 2.4), 1.5, 1.6),
    reef(S::Snapper, WARM, (6, 12), (2.0, 28.0), 0.4, (0.4, 2.4), 0.6, 3.5),
    floor(S::Clam, Way::Bottom, WARM, (1, 2), (2.0, 20.0), 0.35, 0.0, 0.0),
    floor(S::ReefCrab, Way::Bottom, WARM, (1, 2), (2.0, 26.0), 0.3, 0.12, 0.5),
    floor(S::SpinyLobster, Way::Bottom, WARM, (1, 3), (3.0, 30.0), 0.4, 0.08, 0.6),
    floor(S::Octopus, Way::Bottom, WARM, (1, 1), (2.0, 26.0), 0.7, 0.15, 0.9),
    floor(S::Stingray, Way::Ray, WARM, (1, 2), (2.0, 28.0), 1.2, 0.8, 2.6),
    floor(S::Moray, Way::Den, WARM, (1, 1), (3.0, 30.0), 1.0, 0.0, 0.0),
    floor(S::GardenEel, Way::Eel, WARM, (14, 26), (4.0, 30.0), 0.4, 0.0, 0.0),
    floor(S::Seahorse, Way::Bottom, WARM, (1, 3), (2.0, 14.0), 0.17, 0.02, 0.05),
    floor(S::Cucumber, Way::Bottom, WARM, (1, 3), (2.0, 30.0), 0.4, 0.004, 0.004),
    reef(S::Anthias, WARM, (10, 18), (3.0, 28.0), 0.13, (0.3, 2.2), 0.3, 2.4),
    reef(S::Silverside, WARM | OPEN | LAKE, (18, 34), (1.0, 12.0), 0.1, (0.5, 3.0), 0.26, 3.4),
    floor(S::RockCrab, Way::Bottom, ANY | LAKE, (1, 3), (1.5, 34.0), 0.2, 0.12, 0.5),
    floor(S::Seastar, Way::Bottom, ANY, (1, 4), (1.5, 34.0), 0.25, 0.003, 0.003),
    floor(S::Urchin, Way::Bottom, ANY, (2, 6), (1.5, 34.0), 0.1, 0.002, 0.002),
    reef(S::Cod, OPEN | NORTH, (2, 5), (4.0, 36.0), 0.9, (0.35, 2.4), 1.2, 4.5),
    reef(S::Pollock, OPEN | NORTH, (10, 18), (3.0, 32.0), 0.6, (0.5, 3.0), 0.7, 4.0),
    reef(S::CuckooWrasse, OPEN | NORTH, (2, 4), (3.0, 30.0), 0.3, (0.3, 1.8), 0.6, 2.6),
    reef(S::Ballan, OPEN | NORTH, (1, 3), (3.0, 30.0), 0.45, (0.3, 1.8), 0.8, 2.8),
    reef(S::Lumpsucker, OPEN | NORTH, (1, 1), (3.0, 34.0), 0.4, (0.08, 0.6), 0.8, 0.5),
    floor(S::KingCrab, Way::Bottom, OPEN | NORTH, (2, 6), (5.0, 36.0), 1.2, 0.15, 0.5),
    floor(S::Lobster, Way::Bottom, OPEN | NORTH, (1, 2), (3.0, 34.0), 0.5, 0.07, 0.7),
    floor(S::CurledOctopus, Way::Bottom, OPEN | NORTH, (1, 1), (4.0, 36.0), 0.4, 0.12, 0.8),
    k(S::Gaunt, Way::Gaunt, 31, (5, 5), (-60.0, 0.0), 0.0, 0, 0.0, 1, 2.2, (1.1, 2.2), 3.0, 0.0, (28.0, 40.0)),
    // The land: sizes are nose to rump (a bird's, bill to tail; the heron's and the penguin's, their height). `reach` is how far each strays from home.
    land(S::BeachCrab, WARM | OPEN | LAKE, (3, 7), 0.12, (0.3, 2.4), 5.0, 0),
    land(S::Goat, ANY | LAKE, (2, 5), 1.2, (0.9, 6.4), 9.0, 0),
    land(S::Boar, WARM | OPEN, (1, 3), 1.3, (0.8, 7.2), 8.0, 0),
    land(S::Deer, WARM | OPEN | LAKE, (3, 6), 1.3, (0.9, 9.0), 10.0, 0),
    land(S::Monkey, WARM, (3, 6), 0.55, (1.0, 6.0), 7.0, 0),
    land(S::Lizard, WARM | OPEN, (1, 3), 0.3, (0.3, 4.0), 3.0, 0),
    land(S::Monitor, WARM, (1, 1), 2.2, (0.5, 4.5), 8.0, 0),
    land(S::Tortoise, WARM, (1, 2), 0.9, (0.1, 0.3), 5.0, 0),
    land(S::Rabbit, WARM | OPEN | LAKE, (2, 5), 0.4, (0.8, 8.0), 7.0, 0),
    land(S::Rat, ANY | LAKE, (2, 5), 0.24, (0.6, 4.0), 6.0, 1),
    land(S::Snake, WARM | OPEN, (1, 1), 1.4, (0.3, 2.4), 5.0, 0),
    land(S::Penguin, NORTH, (5, 10), 0.9, (0.45, 2.0), 6.0, 0),
    land(S::ArcticFox, NORTH, (1, 2), 0.7, (1.2, 9.0), 12.0, 0),
    land(S::PolarBear, NORTH, (1, 1), 2.5, (1.1, 7.0), 14.0, 0),
    land(S::Walrus, NORTH, (2, 5), 3.0, (0.25, 1.1), 3.0, 0),
    land(S::Heron, WARM | OPEN | LAKE, (1, 1), 1.0, (0.35, 1.0), 6.0, 0),
    land(S::Chicken, WARM | OPEN | LAKE, (3, 6), 0.4, (0.5, 3.6), 5.0, 0),
    k(S::Parrot, Way::Wing, WARM, (4, 8), (-12.0, -2.0), 0.0, 0, 0.0, -1, 0.4, (5.0, 11.0), 0.6, 1.6, LAND),
    k(S::Bat, Way::Wing, WARM | OPEN, (12, 22), (-30.0, -3.0), 0.0, 0, 0.0, 1, 0.28, (5.0, 9.0), 0.6, 12.0, LAND),
    // More of the sea.
    k(S::GreatWhite, Way::Shark, OPEN | NORTH, (1, 1), (0.5, 22.0), 14.0, 1, 150.0, 0, 4.8, (1.8, 9.5), 4.5, 0.0, (55.0, 76.0)),
    k(S::TigerShark, Way::Shark, WARM, (1, 1), (0.5, 16.0), 7.0, 1, 90.0, 1, 3.8, (1.4, 8.0), 3.6, 0.0, (46.0, 64.0)),
    reef(S::GiantGrouper, WARM, (1, 1), (6.0, 34.0), 2.0, (0.15, 2.0), 2.4, 1.6),
    reef(S::SeaSnake, WARM, (1, 2), (2.0, 22.0), 1.2, (0.3, 1.6), 1.0, 4.0),
    k(S::Swordfish, Way::Roam, OPEN, (1, 2), (2.0, 20.0), 14.0, 1, 80.0, 0, 3.0, (2.6, 10.0), 4.5, 3.0, (50.0, 70.0)),
    k(S::Sunfish, Way::Roam, WARM | OPEN, (1, 1), (0.6, 8.0), 9.0, 1, 90.0, -1, 2.2, (0.4, 1.2), 4.0, 0.0, (40.0, 60.0)),
    k(S::Anglerfish, Way::Roam, ANY, (1, 1), (20.0, 40.0), 24.0, 2, 30.0, 0, 0.8, (0.12, 0.6), 2.0, 0.0, (22.0, 44.0)),
    k(S::Lanternfish, Way::Ball, WARM | OPEN, (70, 110), (4.0, 30.0), 20.0, 1, 40.0, 0, 0.11, (0.6, 3.2), 0.36, 2.6, (34.0, 52.0)),
    k(S::GiantSquid, Way::Roam, OPEN, (1, 1), (14.0, 44.0), 30.0, 1, 170.0, 0, 8.0, (0.8, 5.0), 8.0, 0.0, (50.0, 80.0)),
    k(S::CombJelly, Way::Jelly, ANY, (10, 18), (1.5, 12.0), 6.0, 1, 25.0, 0, 0.14, (0.08, 0.2), 1.5, 6.0, (26.0, 44.0)),
    k(S::Otter, Way::Seal, OPEN, (2, 3), (0.0, 8.0), 2.5, 1, 40.0, 0, 1.2, (1.0, 4.0), 1.8, 3.0, (40.0, 62.0)),
    k(S::PilotWhale, Way::Pod, WARM | OPEN, (4, 7), (0.0, 16.0), 14.0, 1, 130.0, 0, 5.5, (2.2, 6.0), 5.5, 6.0, (75.0, 110.0)),
    k(S::BlueWhale, Way::Whale, OPEN, (1, 1), (0.0, 30.0), 45.0, 1, 280.0, 0, 25.0, (3.0, 5.0), 25.0, 0.0, (170.0, 250.0)),
    k(S::Puffin, Way::Bird, NORTH, (4, 8), (-16.0, 2.0), 4.0, 1, 35.0, 0, 0.3, (9.0, 20.0), 1.6, 12.0, (150.0, 230.0)),
    k(S::Pelican, Way::Bird, WARM, (3, 6), (-22.0, 2.0), 4.0, 1, 40.0, 0, 1.4, (8.0, 20.0), 3.2, 20.0, (180.0, 280.0)),
    k(S::Albatross, Way::Bird, OPEN, (1, 2), (-28.0, 0.0), 12.0, 1, 70.0, 0, 1.2, (10.0, 20.0), 4.0, 26.0, (200.0, 320.0)),
    k(S::Frigatebird, Way::Bird, WARM, (2, 4), (-60.0, -24.0), 6.0, 1, 50.0, 0, 1.0, (9.0, 18.0), 4.0, 30.0, (200.0, 320.0)),
];
const LAND: (f32, f32) = (26.0, 80.0);
/// What walks: least and most together, length, paces, how far it strays, and its hours (1: by night only).
const fn land(sp: Species, fam: u8, n: (u16, u16), size: f32, speed: (f32, f32), reach: f32, hours: i8) -> Kind { k(sp, Way::Land, fam, n, (-40.0, 0.0), 0.0, 0, 0.0, hours, size, speed, size, reach, LAND) }
pub fn kind(s: Species) -> &'static Kind { &KINDS[s.n().min(KINDS.len() - 1)] }
/// Fish a net or spear takes one of: how many it is worth. 0: not taken.
pub fn worth(s: Species) -> u16 { match s {
    S::Sardine | S::Herring | S::Silverside | S::Chromis | S::Sergeant | S::Anthias | S::FlyingFish | S::Snapper | S::Squid | S::Tang | S::Wrasse | S::CuckooWrasse | S::Ballan => 1,
    S::Pollock | S::Parrotfish | S::Cod | S::Barracuda | S::Grouper => 2, S::Tuna => 4, _ => 0 } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bed { Coral, Meadow, Rock, Sand, Kelp }
/// What kind of bottom a patch is where nothing growing says so (ecology.ts `groundOf`).
pub fn bed_of(zone: f32, cold: bool) -> Bed { if cold { if zone < 0.4 { Bed::Kelp } else if zone < 0.7 { Bed::Rock } else { Bed::Sand } } else if zone < 0.42 { Bed::Coral } else if zone < 0.6 { Bed::Meadow } else if zone < 0.76 { Bed::Rock } else { Bed::Sand } }
/// What lives on each kind of bottom, and the chance a patch has it.
pub fn dwellers(bed: Bed, cold: bool) -> &'static [(Species, f32)] { match (bed, cold) {
    (Bed::Coral, _) => &[(S::Chromis, 0.8), (S::Anthias, 0.65), (S::Tang, 0.5), (S::Parrotfish, 0.5), (S::Wrasse, 0.5), (S::Sergeant, 0.4), (S::Clownfish, 0.45), (S::Butterflyfish, 0.5), (S::Grouper, 0.25), (S::Snapper, 0.25), (S::Clam, 0.4), (S::ReefCrab, 0.35), (S::SpinyLobster, 0.3), (S::Octopus, 0.25), (S::Moray, 0.3), (S::Seastar, 0.25), (S::SeaSnake, 0.2), (S::GiantGrouper, 0.1)],
    (Bed::Meadow, false) => &[(S::Silverside, 0.85), (S::Seahorse, 0.6), (S::Seastar, 0.5), (S::Stingray, 0.2), (S::Cucumber, 0.2), (S::Wrasse, 0.2), (S::SeaSnake, 0.25)],
    (Bed::Rock, false) => &[(S::Snapper, 0.6), (S::Sergeant, 0.5), (S::Grouper, 0.35), (S::Moray, 0.45), (S::SpinyLobster, 0.45), (S::Urchin, 0.5), (S::RockCrab, 0.5), (S::Seastar, 0.4), (S::Octopus, 0.2), (S::GiantGrouper, 0.3)],
    (Bed::Sand, false) => &[(S::GardenEel, 0.55), (S::Stingray, 0.5), (S::Cucumber, 0.5), (S::RockCrab, 0.3)],
    (Bed::Kelp, _) | (Bed::Meadow, true) => &[(S::Pollock, 0.7), (S::Silverside, 0.4), (S::Ballan, 0.6), (S::CuckooWrasse, 0.5), (S::Urchin, 0.6), (S::RockCrab, 0.4), (S::Lumpsucker, 0.3), (S::Cod, 0.3), (S::Seastar, 0.3)],
    (Bed::Rock, true) => &[(S::Cod, 0.6), (S::Pollock, 0.35), (S::Lobster, 0.6), (S::CurledOctopus, 0.4), (S::Lumpsucker, 0.4), (S::CuckooWrasse, 0.4), (S::Seastar, 0.5), (S::Urchin, 0.5), (S::RockCrab, 0.4)],
    (Bed::Sand, true) => &[(S::KingCrab, 0.6), (S::RockCrab, 0.5), (S::Cod, 0.3), (S::Seastar, 0.4)],
} }
