//! The fifteen craft in figures. Sizes are those the originals are drawn at (boat.ts, beriev.ts, airships.ts,
//! hovercraft.ts: model units x scale x 12); what they burn is fuel.ts with its 90 seconds to a running hour.
use super::{Drive, Spec};
use crate::ids::VesselId;
use glam::Vec3;

/// A level place to stand, in the hull's own frame: from `x0` to `x1`, `w` either side of the middle, `y` over the waterline.
/// `bow`: drawn in to a point forward as a boat is.
pub struct Deck { pub x0: f32, pub x1: f32, pub w: f32, pub y: f32, pub bow: bool }
/// A house on a deck: nobody walks through it.
pub struct House { pub lo: Vec3, pub hi: Vec3 }

/// How a hull handles. Metres, seconds, radians.
pub struct Fig {
    /// What meets the water: half its length, its middle ahead of the origin, half its width, how deep it goes, how high it stands.
    pub half: f32, pub mid: f32, pub hw: f32, pub draft: f32, pub tall: f32,
    /// Seconds to gather way, to lose it, to lose it with the engine against it, and for the rudder to bite.
    pub gather: f32, pub coast: f32, pub brake: f32, pub helm: f32,
    /// Radians a second hard over; seconds for a sideways slide to die; share of full speed astern.
    pub turn: f32, pub slip: f32, pub astern: f32,
    /// How hard she is to put over, how slowly she answers the sea, what of the wind she feels, the lean into a turn.
    pub steady: f32, pub ride: f32, pub windage: f32, pub lean: f32,
    /// Oars or a paddle, m/s; the panel, kWh a second under a high sun; what a sub draws under water.
    pub oars: f32, pub solar: f32, pub hotel: f32, pub idle: f32,
    /// Rises onto the plane.
    pub planes: bool,
    /// In the air: share of full speed she lifts at, climb and sink m/s, weight on the stick, steepest bank, gather and coast.
    pub lift: f32, pub climb: f32, pub sink: f32, pub weight: f32, pub bank: f32, pub air_gather: f32, pub air_coast: f32,
    /// Held to a cushion over the surface: the ekranoplan.
    pub cushion: bool,
    pub decks: &'static [Deck], pub houses: &'static [House],
}
const BOAT: Fig = Fig { half: 2.4, mid: 0.0, hw: 1.0, draft: 0.3, tall: 2.5, gather: 1.0, coast: 2.0, brake: 0.7, helm: 0.28, turn: 0.8, slip: 0.3, astern: 0.375, steady: 2.0, ride: 0.2, windage: 0.012, lean: 0.0, oars: 0.0, solar: 0.0, hotel: 0.0, idle: 0.05, planes: false, lift: 0.0, climb: 0.0, sink: 0.0, weight: 1.0, bank: 0.0, air_gather: 3.0, air_coast: 6.0, cushion: false, decks: &[], houses: &[] };
const fn deck(x0: f32, x1: f32, w: f32, y: f32, bow: bool) -> Deck { Deck { x0, x1, w, y, bow } }
const fn house(x0: f32, x1: f32, w: f32, y0: f32, y1: f32) -> House { House { lo: Vec3::new(x0, y0, -w), hi: Vec3::new(x1, y1, w) } }

pub static FIGS: [Fig; 19] = [
    // Skiff
    Fig { half: 2.4, hw: 1.0, draft: 0.3, gather: 0.9, coast: 1.8, brake: 0.6, helm: 0.22, turn: 0.9, slip: 0.28, steady: 2.3, ride: 0.2, oars: 1.2, solar: 0.005, idle: 0.0, lean: 0.07, decks: &[deck(-2.3, 2.4, 0.95, 0.12, true)], ..BOAT },
    // Tug
    Fig { half: 7.2, hw: 2.9, draft: 1.9, tall: 8.0, gather: 2.6, coast: 5.0, brake: 1.7, helm: 0.7, turn: 0.42, slip: 0.45, steady: 3.8, ride: 0.5, lean: -0.08, decks: &[deck(-7.1, 7.2, 2.75, 1.28, true), deck(-1.5, 3.9, 2.0, 4.79, false)], houses: &[house(-1.1, 3.1, 1.65, 1.28, 4.7)], ..BOAT },
    // Sailing dinghy
    Fig { half: 2.2, hw: 0.9, draft: 0.24, tall: 5.8, gather: 1.6, coast: 2.8, brake: 1.0, helm: 0.3, turn: 0.85, slip: 0.3, steady: 2.4, ride: 0.2, windage: 0.02, decks: &[deck(-2.1, 2.1, 0.8, 0.12, true)], ..BOAT },
    // Jet ski
    Fig { half: 1.75, hw: 0.72, draft: 0.24, tall: 1.4, gather: 0.5, coast: 1.0, brake: 0.4, helm: 0.12, turn: 1.5, slip: 0.32, steady: 2.15, ride: 0.14, lean: 0.3, oars: 0.9, planes: true, decks: &[deck(-1.7, 1.3, 0.6, 0.55, false)], ..BOAT },
    // Speedboat
    Fig { half: 3.8, hw: 1.4, draft: 0.45, tall: 1.6, gather: 1.3, coast: 2.4, brake: 0.75, helm: 0.2, turn: 0.75, slip: 0.4, steady: 2.4, ride: 0.2, lean: 0.35, oars: 0.9, planes: true, decks: &[deck(-3.6, 1.1, 1.15, 0.42, false), deck(1.1, 3.9, 1.2, 0.95, true)], ..BOAT },
    // Mini-sub
    Fig { half: 2.8, hw: 1.15, draft: 1.2, tall: 2.6, gather: 1.6, coast: 3.0, brake: 1.1, helm: 0.4, turn: 0.55, slip: 0.35, steady: 4.0, ride: 0.35, windage: 0.004, hotel: 1.0 / 90.0, idle: 0.0, decks: &[deck(-2.0, 0.7, 0.7, 1.85, false)], houses: &[house(-2.4, 2.2, 0.8, -0.2, 1.7)], ..BOAT },
    // Hovercraft
    Fig { half: 2.26, hw: 1.15, draft: 0.05, tall: 2.0, gather: 0.9, coast: 3.0, brake: 1.3, helm: 0.18, turn: 1.15, slip: 0.95, astern: 0.3, steady: 2.6, ride: 0.16, windage: 0.05, lean: 0.06, oars: 0.6, decks: &[deck(-2.0, 2.0, 0.95, 0.72, true)], ..BOAT },
    // SR.N6
    Fig { half: 6.3, hw: 3.0, draft: 0.05, tall: 4.2, gather: 2.0, coast: 4.6, brake: 2.2, helm: 0.5, turn: 0.55, slip: 1.5, astern: 0.3, steady: 4.5, ride: 0.35, windage: 0.035, lean: 0.05, decks: &[deck(-5.8, 5.8, 2.5, 1.49, true), deck(-3.4, 1.8, 1.8, 2.95, false)], houses: &[house(-3.6, 4.0, 1.85, 1.49, 2.85)], ..BOAT },
    // Seaplane
    Fig { half: 5.0, mid: 0.4, hw: 3.4, draft: 0.45, tall: 6.2, gather: 6.0, coast: 2.4, brake: 0.9, helm: 0.3, turn: 0.5, slip: 0.35, astern: 0.08, steady: 2.6, ride: 0.3, windage: 0.02, oars: 0.8, planes: true, lift: 0.4, climb: 14.0, sink: 2.5, weight: 1.0, bank: 1.12, air_gather: 3.0, air_coast: 6.0, decks: &[deck(-2.0, 4.0, 3.45, 0.99, false)], ..BOAT },
    // MBR-2
    Fig { half: 6.4, hw: 1.2, draft: 0.8, tall: 5.4, gather: 6.0, coast: 2.6, brake: 1.0, helm: 0.34, turn: 0.42, slip: 0.35, astern: 0.08, steady: 3.0, ride: 0.35, windage: 0.02, oars: 0.7, planes: true, lift: 0.4, climb: 10.0, sink: 2.5, weight: 1.35, bank: 1.0, air_gather: 3.6, air_coast: 7.0, decks: &[deck(-5.0, 6.0, 0.9, 1.82, false)], houses: &[house(-5.5, 6.2, 0.85, -0.3, 1.5)], ..BOAT },
    // Be-12
    Fig { half: 10.5, hw: 1.6, draft: 1.2, tall: 6.5, gather: 7.5, coast: 3.0, brake: 1.3, helm: 0.42, turn: 0.32, slip: 0.4, astern: 0.06, steady: 4.0, ride: 0.5, planes: true, lift: 0.38, climb: 17.0, sink: 3.0, weight: 1.8, bank: 0.92, air_gather: 4.5, air_coast: 8.0, idle: 0.06, decks: &[deck(-8.0, 6.0, 0.95, 3.28, false)], houses: &[house(-9.0, 10.5, 1.1, -0.3, 2.8)], ..BOAT },
    // Be-200
    Fig { half: 11.3, hw: 1.6, draft: 1.4, tall: 7.0, gather: 8.5, coast: 3.2, brake: 1.4, helm: 0.46, turn: 0.3, slip: 0.4, astern: 0.06, steady: 4.2, ride: 0.55, planes: true, lift: 0.36, climb: 19.0, sink: 3.2, weight: 2.0, bank: 0.88, air_gather: 5.0, air_coast: 9.0, idle: 0.06, decks: &[deck(-9.0, 7.0, 0.95, 3.24, false)], houses: &[house(-10.0, 11.0, 1.1, -0.3, 2.8)], ..BOAT },
    // Lun
    Fig { half: 21.0, hw: 2.8, draft: 2.8, tall: 11.5, gather: 11.0, coast: 4.5, brake: 2.0, helm: 0.9, turn: 0.17, slip: 0.6, astern: 0.05, steady: 7.0, ride: 0.9, planes: true, lift: 0.42, climb: 2.5, sink: 2.0, weight: 3.0, bank: 0.3, air_gather: 6.0, air_coast: 10.0, idle: 0.06, cushion: true, decks: &[deck(-18.0, 14.0, 1.6, 6.2, false)], houses: &[house(-20.0, 20.0, 2.1, -0.5, 5.6)], ..BOAT },
    // Blimp
    Fig { half: 3.4, mid: 2.16, hw: 0.96, draft: 0.1, tall: 9.0, gather: 3.2, coast: 5.0, brake: 2.4, helm: 0.75, turn: 0.3, slip: 1.2, astern: 0.4, steady: 9.0, ride: 0.6, windage: 0.22, climb: 5.0, weight: 1.0, air_gather: 3.2, air_coast: 5.0, decks: &[deck(-1.2, 5.5, 0.9, 0.5, false)], ..BOAT },
    // SSSR-V6
    Fig { half: 5.7, mid: 13.1, hw: 1.2, draft: 0.1, tall: 14.0, gather: 6.0, coast: 10.0, brake: 4.2, helm: 1.6, turn: 0.14, slip: 2.2, astern: 0.3, steady: 9.0, ride: 0.9, windage: 0.28, climb: 3.5, weight: 2.0, air_gather: 6.0, air_coast: 10.0, decks: &[deck(7.4, 18.8, 1.15, 0.51, false)], ..BOAT },
    // Land rover: the load deck behind the seats is stood on.
    Fig { half: 2.2, hw: 0.95, draft: 0.0, tall: 1.9, gather: 1.0, coast: 3.0, brake: 0.6, helm: 0.14, turn: 1.0, slip: 0.2, astern: 0.3, steady: 3.0, ride: 0.2, windage: 0.0, idle: 0.04, decks: &[deck(-2.1, -0.45, 0.78, 0.92, false)], ..BOAT },
    // Quad bike
    Fig { half: 1.05, hw: 0.6, draft: 0.0, tall: 1.2, gather: 0.7, coast: 2.4, brake: 0.5, helm: 0.1, turn: 1.3, slip: 0.2, astern: 0.25, steady: 2.0, ride: 0.15, windage: 0.0, idle: 0.04, decks: &[deck(-0.98, -0.42, 0.3, 0.8, false)], ..BOAT },
    // Truck: her bed is stood on, her cab is not walked through.
    Fig { half: 3.6, hw: 1.25, draft: 0.0, tall: 2.9, gather: 2.2, coast: 4.0, brake: 0.9, helm: 0.22, turn: 0.7, slip: 0.2, astern: 0.25, steady: 4.0, ride: 0.3, windage: 0.0, idle: 0.05, decks: &[deck(-3.5, 0.55, 1.12, 1.32, false)], houses: &[house(0.75, 2.5, 1.1, 1.0, 2.75)], ..BOAT },
    // Hot air balloon: the basket is what meets anything.
    Fig { half: 0.85, hw: 0.85, draft: 0.05, tall: 3.0, gather: 3.0, coast: 5.0, brake: 2.4, helm: 0.6, turn: 0.35, slip: 1.2, steady: 9.0, ride: 0.5, windage: 1.0, climb: 5.0, weight: 1.0, idle: 0.0, decks: &[deck(-0.74, 0.74, 0.74, 0.16, false)], ..BOAT },
];

const BASE: Spec = Spec { id: VesselId::Skiff, name: "", about: "", speed: 11.0, length: 5.0, beam: 2.0, deck: 0.12, seat: Vec3::ZERO, drive: Drive::Liquid, tank: 0.0, burn: 0.0, sails: false, dives: false, flies: false, floats: false, hovers: false, ceiling: 0.0, plan: "", holds: 0, rolls: false, grip: [Vec3::ZERO; 2] };
/// Two hands, `w` either side of a place.
const fn grip(x: f32, y: f32, z: f32, w: f32) -> [Vec3; 2] { [Vec3::new(x, y, z - w), Vec3::new(x, y, z + w)] }
/// Where the eye is, brought down by a body's eye height: what `seat` in the table counts from.
const fn eye(x: f32, y: f32, z: f32) -> Vec3 { Vec3::new(x, y - crate::body::EYE, z) }
const H: f32 = 90.0;

/// In the order of `VesselId`.
pub static SPECS: [Spec; 19] = [
    Spec { name: "Skiff", about: "Yours from the start: an electric outboard, a panel for a roof, and oars for the night the battery is flat", speed: 11.0, length: 5.0, beam: 2.07, deck: 0.12, seat: eye(-0.96, 1.65, 0.0), drive: Drive::Electric, tank: 10.0, burn: 3.0 / H, grip: grip(-0.295, 1.17, 0.0, 0.18), ..BASE },
    Spec { id: VesselId::Tug, name: "Tug", about: "Heavy, steady and slow on the wheel. She pushes your base along and carries the trawl and the crane", speed: 10.0, length: 15.1, beam: 6.1, deck: 1.28, seat: eye(1.68, 6.35, 0.0), tank: 200.0, burn: 40.0 / H, plan: "tug", holds: 1, grip: grip(2.40, 5.78, 0.0, 0.3), ..BASE },
    Spec { id: VesselId::Sailboat, name: "Sailboat", about: "No engine, no noise, no fuel. Fastest on a reach; head to wind she stops, so tack across it", speed: 9.5, length: 4.6, beam: 1.9, deck: 0.12, seat: eye(-1.28, 1.48, 0.59), drive: Drive::Wind, sails: true, plan: "dinghy", grip: grip(-1.155, 1.21, 0.345, 0.0), ..BASE },
    Spec { id: VesselId::Jetski, name: "Jet ski", about: "Small, quick and the quickest to turn. Too light to tow", speed: 22.0, length: 3.7, beam: 1.5, deck: 0.55, seat: eye(-0.56, 1.63, 0.0), tank: 60.0, burn: 34.0 / H, plan: "jetski", grip: grip(0.1, 1.31, 0.0, 0.31), ..BASE },
    Spec { id: VesselId::Speedboat, name: "Speedboat", about: "Up on the plane she is over twice the tug's speed: fast enough to fly off a storm's seas", speed: 26.0, length: 8.0, beam: 2.9, deck: 0.42, seat: eye(-0.5, 1.56, 0.55), tank: 100.0, burn: 39.0 / H, plan: "speedboat", grip: grip(0.20, 1.02, 0.55, 0.175), ..BASE },
    Spec { id: VesselId::Sub, name: "Mini-sub", about: "Down to the seabed and back. Her hull bears sixty metres, and more when it is strengthened", speed: 8.0, length: 6.0, beam: 2.4, deck: 1.85, seat: eye(1.09, 1.33, 0.27), drive: Drive::Electric, tank: 20.0, burn: 6.0 / H, dives: true, plan: "sub", holds: 60, grip: [Vec3::new(1.06, 0.74, 0.0), Vec3::new(1.222, 0.87, 0.53)], ..BASE },
    Spec { id: VesselId::Hover, name: "Hovercraft", about: "Rides a cushion of air over water, sand and ice alike: up the beach and on. It slides", speed: 22.0, length: 4.5, beam: 2.3, deck: 0.72, seat: eye(-0.46, 1.98, 0.0), tank: 45.0, burn: 26.0 / H, hovers: true, plan: "hover", grip: grip(0.01, 1.315, 0.0, 0.3), ..BASE },
    Spec { id: VesselId::Srn6, name: "SR.N6", about: "The hover ferry: over water and onto the land, heavier and steadier than the little one", speed: 27.0, length: 12.7, beam: 6.0, deck: 1.49, seat: eye(2.86, 3.77, 0.0), tank: 1000.0, burn: 330.0 / H, hovers: true, plan: "srn6", grip: grip(3.23, 3.315, 0.0, 0.17), ..BASE },
    Spec { id: VesselId::Plane, name: "Seaplane", about: "Gather speed, hold climb and she lifts off. She comes down on the water, never on land", speed: 75.0, length: 13.6, beam: 7.3, deck: 0.99, seat: eye(0.84, 4.97, 0.0), tank: 240.0, burn: 95.0 / H, flies: true, ceiling: 600.0, plan: "plane", grip: grip(1.265, 4.53, 0.0, 0.16), ..BASE },
    Spec { id: VesselId::Mbr2, name: "MBR-2", about: "The first Soviet flying boat: wooden, slow and steady, one engine pushing", speed: 60.0, length: 13.5, beam: 2.2, deck: 1.82, seat: eye(2.46, 2.29, 0.0), tank: 560.0, burn: 190.0 / H, flies: true, ceiling: 500.0, plan: "mbr2", grip: grip(2.84, 1.76, 0.0, 0.16), ..BASE },
    Spec { id: VesselId::Be12, name: "Be-12 Chayka", about: "The gull-winged rescue amphibian: twin turboprops, quick on the climb", speed: 95.0, length: 22.6, beam: 2.3, deck: 3.28, seat: eye(7.67, 2.94, -0.47), tank: 1100.0, burn: 150.0 / H, flies: true, ceiling: 900.0, plan: "be12", grip: grip(8.115, 2.49, -0.47, 0.16), ..BASE },
    Spec { id: VesselId::Be200, name: "Be-200", about: "The jet amphibian: the fastest thing you can fly, and heavy on the stick", speed: 110.0, length: 24.0, beam: 2.3, deck: 3.24, seat: eye(9.1, 2.9, -0.53), tank: 1200.0, burn: 500.0 / H, flies: true, ceiling: 900.0, plan: "be200", grip: grip(9.545, 2.45, -0.53, 0.16), ..BASE },
    Spec { id: VesselId::Lun, name: "Lun", about: "The Caspian Sea Monster: skims a few metres over the sea on its own cushion of air. Turns as wide as a ship", speed: 105.0, length: 44.3, beam: 4.3, deck: 6.2, seat: eye(17.0, 5.61, -0.66), tank: 1200.0, burn: 700.0 / H, flies: true, ceiling: 5.5, plan: "lun", grip: grip(17.445, 5.17, -0.66, 0.16), ..BASE },
    Spec { id: VesselId::Blimp, name: "Blimp", about: "Rises and sinks at any speed or none: it hangs where it is, and the wind carries it", speed: 17.0, length: 28.8, beam: 1.9, deck: 0.5, seat: eye(3.42, 1.77, -0.45), tank: 300.0, burn: 50.0 / H, floats: true, ceiling: 400.0, plan: "blimp", grip: grip(4.06, 1.26, -0.45, 0.18), ..BASE },
    Spec { id: VesselId::V6, name: "SSSR-V6", about: "The largest Soviet airship: ponderous on the helm, and she carries", speed: 21.0, length: 57.6, beam: 2.4, deck: 0.51, seat: eye(17.3, 2.07, 0.0), tank: 1200.0, burn: 225.0 / H, floats: true, ceiling: 350.0, plan: "v6", grip: grip(17.86, 1.28, 0.0, 0.3), ..BASE },
    Spec { id: VesselId::Rover, name: "Land rover", about: "A tough open 4x4 for the islands: two seats, and a deck behind that takes what you stow home", speed: 24.0, length: 4.4, beam: 1.9, deck: 0.92, seat: eye(-0.12, 1.78, 0.42), tank: 80.0, burn: 30.0 / H, rolls: true, plan: "rover", grip: grip(0.42, 1.27, 0.42, 0.17), ..BASE },
    Spec { id: VesselId::Quad, name: "Quad bike", about: "Light and quick over sand and grass. Narrow: go gently across a slope", speed: 20.0, length: 2.1, beam: 1.2, deck: 0.8, seat: eye(-0.25, 1.52, 0.0), tank: 20.0, burn: 10.0 / H, rolls: true, plan: "quad", grip: grip(0.32, 1.02, 0.0, 0.3), ..BASE },
    Spec { id: VesselId::Truck, name: "Truck", about: "Slow, and climbs in a low gear. Her bed carries a great deal, and takes what you stow", speed: 15.0, length: 7.2, beam: 2.5, deck: 1.32, seat: eye(1.45, 2.42, 0.55), tank: 300.0, burn: 60.0 / H, rolls: true, plan: "truck", grip: grip(2.05, 1.9, 0.55, 0.2), ..BASE },
    Spec { id: VesselId::Balloon, name: "Hot air balloon", about: "Burn to rise, vent to sink, and the wind does the rest: it blows another way at each height", speed: 14.0, length: 15.0, beam: 1.6, deck: 0.16, seat: eye(-0.2, 1.76, 0.0), tank: 120.0, burn: 55.0 / H, floats: true, ceiling: 450.0, plan: "balloon", grip: grip(0.0, 2.02, 0.0, 0.18), ..BASE },
];
