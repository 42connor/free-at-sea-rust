//! The fifteen vessels and what moves on them. Each hull is a `Name::Vessel` about its waterline amidships, bow to +x;
//! each moving part a `Name::VesselPiece` about its own pivot: see [`pieces`]. The figures are those of `fas_core::vessel::spec`.
use crate::shapes::Ink;
use crate::{Library, Moves, Name, Piece};
use fas_core::ids::VesselId;
use fas_draw::{Mat, MeshData, Model};
use glam::{Vec3, vec3};

mod air;
mod boats;
mod hover;
mod land;
#[cfg(test)]
mod look;
mod planes;
mod shop;
#[cfg(test)]
mod tests;
use shop::K;

/// Every step of a colour's byte as light, so that a paint mixed for each triangle costs next to nothing.
static LIGHT: std::sync::LazyLock<[f32; 256]> = std::sync::LazyLock::new(|| std::array::from_fn(|n| fas_draw::hex(n as u32).z));
fn ink(c: u32, mat: Mat) -> Ink { let f = |n: u32| LIGHT[(c >> n & 255) as usize]; Ink::lin(Vec3::new(f(16), f(8), f(0)), mat) }
fn mat(c: u32) -> Ink { ink(c, Mat::Matte) }
fn she(c: u32) -> Ink { ink(c, Mat::Sheen) }
fn met(c: u32) -> Ink { ink(c, Mat::Metal) }
fn glass() -> Ink { ink(0xa9ccd2, Mat::Glass) }
/// A pane at a level of detail: seen through near to, dark from afar.
fn pane(d: u8) -> Ink { if d < 1 { glass() } else { she(0x2a3b47) } }

const ALL: [VesselId; 19] = [VesselId::Skiff, VesselId::Tug, VesselId::Sailboat, VesselId::Jetski, VesselId::Speedboat, VesselId::Sub, VesselId::Hover, VesselId::Srn6, VesselId::Plane, VesselId::Mbr2, VesselId::Be12, VesselId::Be200, VesselId::Lun, VesselId::Blimp, VesselId::V6, VesselId::Rover, VesselId::Quad, VesselId::Truck, VesselId::Balloon];

/// A vessel's hull, drawn at one level of detail.
fn hull(id: VesselId, k: &mut K) {
    match id {
        VesselId::Skiff => boats::skiff(k),
        VesselId::Tug => boats::tug(k),
        VesselId::Sailboat => boats::dinghy(k),
        VesselId::Jetski => boats::jetski(k),
        VesselId::Speedboat => boats::speedboat(k),
        VesselId::Sub => boats::sub(k),
        VesselId::Hover => hover::hover(k),
        VesselId::Srn6 => hover::srn6(k),
        VesselId::Plane => planes::plane(k),
        VesselId::Mbr2 => planes::mbr2(k),
        VesselId::Be12 => planes::be12(k),
        VesselId::Be200 => planes::be200(k),
        VesselId::Lun => planes::lun(k),
        VesselId::Blimp => air::blimp(k),
        VesselId::V6 => air::v6(k),
        VesselId::Rover => land::rover(k),
        VesselId::Quad => land::quad(k),
        VesselId::Truck => land::truck(k),
        VesselId::Balloon => land::balloon(k),
    }
}
/// A screw of the working boats: bronze, or whatever `c` is.
fn screw(k: &mut K, blades: u32, r: f32, c: u32) { k.prop(shop::Prop { blades, r, chord: r * 0.72, hub: r * 0.22, nose: -1.0, blade: met(c), tip: met(c), spin: met(c) }); }
/// What the hand holds, each about its own pivot: see `HELM`.
fn helm(id: VesselId, k: &mut K) {
    let (black, chrome, wood, brass) = (mat(0x1d1f24), met(0xb4bbc1), she(0x8a5429), met(0xb98a3a));
    match id {
        VesselId::Tug => k.ships_wheel(Vec3::ZERO, HELM[1].1, 0.28, wood, brass),
        VesselId::V6 => k.ships_wheel(Vec3::ZERO, HELM[10].1, 0.26, wood, brass),
        VesselId::Jetski => k.both(|k| { k.pipe(&[vec3(0.02, 0.01, 0.0), vec3(0.02, 0.03, 0.16), vec3(-0.03, 0.0, 0.37)], 0.015, 7, black); k.bar(vec3(-0.005, 0.015, 0.24), vec3(-0.033, -0.002, 0.385), 0.022, 0.022, mat(0xe8776a)); k.pipe(&[vec3(0.06, 0.03, 0.2), vec3(0.09, 0.02, 0.28), vec3(0.05, 0.01, 0.37)], 0.007, 5, chrome); }),
        VesselId::Hover => k.both(|k| { k.pipe(&[Vec3::ZERO, vec3(0.0, 0.03, 0.14), vec3(-0.06, 0.01, 0.34)], 0.014, 6, chrome); k.bar(vec3(-0.034, 0.019, 0.23), vec3(-0.065, 0.008, 0.355), 0.021, 0.021, black); }),
        VesselId::Sub => { k.bar(Vec3::ZERO, vec3(0.02, 0.13, 0.0), 0.014, 0.012, chrome); k.ball(vec3(0.022, 0.15, 0.0), vec3(0.024, 0.034, 0.024), mat(0xc9302a)); }
        VesselId::Plane => k.yoke(vec3(-0.34, 0.03, 0.0), mat(0x1c1f23)),
        VesselId::Mbr2 => k.wheel(Vec3::ZERO, HELM[7].1, 0.16, wood, met(0xd6a842), 4),
        _ => { let (to, r) = match id { VesselId::Skiff => (HELM[0].1, 0.18), VesselId::Speedboat => (HELM[3].1, 0.175), VesselId::Srn6 => (HELM[6].1, 0.17), _ => (HELM[9].1, 0.18) }; k.wheel(Vec3::ZERO, to, r, black, chrome, 3) }
    }
}
/// Where each helm is and which way its wheel faces (to whoever holds it): skiff, tug, jet ski, speedboat, sub, hovercraft, SR.N6, MBR-2, aeroplane, blimp, V6.
const HELM: [(Vec3, Vec3); 11] = [
    (vec3(-0.295, 1.17, 0.0), vec3(-0.83, 0.56, 0.0)), (vec3(2.40, 5.78, 0.0), vec3(-0.98, 0.2, 0.0)), (vec3(0.13, 1.30, 0.0), vec3(0.23, -0.44, 0.0)), (vec3(0.20, 1.02, 0.55), vec3(-0.88, 0.47, 0.0)),
    (vec3(1.20, 0.72, 0.53), vec3(-1.0, 0.0, 0.0)), (vec3(0.06, 1.30, 0.0), vec3(0.18, -0.32, 0.0)), (vec3(3.23, 3.315, 0.0), vec3(-0.90, 0.44, 0.0)), (vec3(2.84, 1.76, 0.0), vec3(-0.96, 0.28, 0.0)),
    (vec3(1.62, 4.40, 0.0), vec3(0.0, 0.0, -1.0)), (vec3(4.06, 1.26, -0.45), vec3(-0.94, 0.34, 0.0)), (vec3(17.86, 1.28, 0.0), vec3(-1.0, 0.0, 0.0)),
];
const SPEED_LEVER: Vec3 = vec3(0.35, 0.86, 0.95);
fn piece(id: VesselId, n: u8, k: &mut K) {
    match (id, n) {
        (VesselId::Skiff | VesselId::Tug, 2) | (VesselId::Jetski, 1) | (VesselId::Speedboat, 4) | (VesselId::Sub | VesselId::Hover | VesselId::V6, 5) | (VesselId::Srn6, 4) | (VesselId::Plane | VesselId::Mbr2, 3) | (VesselId::Blimp, 2) => helm(id, k),
        (VesselId::Speedboat, 5) => { k.bar(Vec3::ZERO, vec3(-0.07, 0.2, 0.0), 0.014, 0.012, met(0xb4bbc1)); k.ball(vec3(-0.07, 0.21, 0.0), Vec3::splat(0.028), mat(0x1d1f24)); }
        (VesselId::Skiff, 0) => boats::skiff_motor(k),
        (VesselId::Skiff, _) => screw(k, 3, 0.15, 0x3a3f47),
        (VesselId::Tug, 0) => screw(k, 4, 0.82, 0xb98a3a),
        (VesselId::Tug, _) => boats::tug_rudder(k),
        (VesselId::Sailboat, 0) => boats::dinghy_rudder(k),
        (VesselId::Sailboat, _) => boats::dinghy_sail(k),
        (VesselId::Jetski, _) => boats::jet_nozzle(k),
        (VesselId::Speedboat, 0 | 1) => boats::outboard(k),
        (VesselId::Speedboat, _) => screw(k, 3, 0.19, 0xb4bbc1),
        (VesselId::Sub, 0) => screw(k, 5, 0.33, 0xb98a3a),
        (VesselId::Sub, 1 | 2) => screw(k, 4, 0.25, 0xb98a3a),
        (VesselId::Sub, 3) => boats::sub_rudder(k),
        (VesselId::Sub, _) => boats::sub_planes(k),
        (VesselId::Hover, 0) => hover::hover_fan(k),
        (VesselId::Hover, 4) => hover::lift(k, 0.23, she(0xee7a24)),
        (VesselId::Hover, n) => hover::vane(k, hover::VANES[(n as usize).clamp(1, 3) - 1].z),
        (VesselId::Srn6, 0) => hover::srn_prop(k),
        (VesselId::Srn6, 3) => hover::lift(k, 0.45, she(0xb82a1f)),
        (VesselId::Srn6, _) => hover::srn_rudder(k),
        (VesselId::Plane, 0) => planes::plane_prop(k),
        (VesselId::Plane, 1) => planes::plane_rudder(k),
        (VesselId::Plane, _) => planes::plane_elevator(k),
        (VesselId::Mbr2, 0) => planes::mbr_prop(k),
        (VesselId::Mbr2, 1) => planes::mbr_rudder(k),
        (VesselId::Mbr2, _) => planes::mbr_elevator(k),
        (VesselId::Be12, 0 | 1) => planes::be12_prop(k),
        (VesselId::Be12, _) => planes::be12_rudder(k),
        (VesselId::Be200, 0) => planes::be200_rudder(k),
        (VesselId::Be200, _) => planes::be200_elevator(k),
        (VesselId::Lun, 0) => planes::lun_rudder(k),
        (VesselId::Lun, _) => planes::lun_elevator(k),
        (VesselId::Blimp, _) => air::blimp_fan(k),
        (VesselId::V6, 0..=2) => air::v6_prop(k),
        (VesselId::V6, 3) => air::v6_rudder(k),
        (VesselId::V6, _) => air::v6_elevator(k),
        (VesselId::Rover, 0) => land::rover_wheel(k),
        (VesselId::Rover, _) => land::rover_tyre(k),
        (VesselId::Quad, 0) => land::quad_bars(k),
        (VesselId::Quad, _) => land::quad_tyre(k),
        (VesselId::Truck, 0) => land::truck_wheel(k),
        (VesselId::Truck, _) => land::truck_tyre(k),
        (VesselId::Balloon, 0) => land::flame(k),
        (VesselId::Balloon, _) => land::burner_lever(k),
    }
}
const fn p(n: u8, pivot: Vec3, moves: Moves) -> Piece { Piece { n, pivot, moves } }
/// The moving pieces of a vessel, each a `Name::VesselPiece(id, n)` with its pivot at its own origin.
pub fn pieces(id: VesselId) -> &'static [Piece] {
    use Moves::{Boom, Elevator, Prop, Rotor, Rudder};
    /// A wheel in the hand: about the way it faces, clockwise to whoever holds it for a turn to starboard.
    const fn h(n: u8, k: usize, by: f32) -> Piece { let (at, to) = HELM[k]; p(n, at, Moves::Wheel(Vec3::new(-to.x, -to.y, -to.z), by)) }
    static SKIFF: [Piece; 3] = [p(0, boats::SKIFF_MOTOR, Rudder), p(1, boats::SKIFF_PROP, Prop), h(2, 0, 2.2)];
    static TUG: [Piece; 3] = [p(0, boats::TUG_PROP, Prop), p(1, boats::TUG_RUDDER, Rudder), h(2, 1, 3.0)];
    static DINGHY: [Piece; 2] = [p(0, boats::DINGHY_RUDDER, Rudder), p(1, boats::MAST, Boom)];
    static JET: [Piece; 2] = [p(0, boats::JET_NOZZLE, Rudder), h(1, 2, -0.5)];
    static SPEED: [Piece; 6] = [p(0, boats::OUTBOARDS[0], Rudder), p(1, boats::OUTBOARDS[1], Rudder), p(2, boats::OUTBOARD_PROPS[0], Prop), p(3, boats::OUTBOARD_PROPS[1], Prop), h(4, 3, 2.2), p(5, SPEED_LEVER, Moves::Throttle(Vec3::Z, -0.7))];
    static SUB: [Piece; 6] = [p(0, boats::SUB_PROPS[0], Prop), p(1, boats::SUB_PROPS[1], Prop), p(2, boats::SUB_PROPS[2], Prop), p(3, boats::SUB_RUDDER, Rudder), p(4, boats::SUB_PLANES, Elevator), h(5, 4, 0.3)];
    static HOVER: [Piece; 6] = [p(0, hover::FAN, Prop), p(1, hover::VANES[0], Rudder), p(2, hover::VANES[1], Rudder), p(3, hover::VANES[2], Rudder), p(4, hover::LIFT, Rotor), h(5, 5, -0.5)];
    static SRN6: [Piece; 5] = [p(0, hover::SRN_PROP, Prop), p(1, hover::SRN_RUDDERS[0], Rudder), p(2, hover::SRN_RUDDERS[1], Rudder), p(3, hover::SRN_LIFT, Rotor), h(4, 6, 2.2)];
    static PLANE: [Piece; 4] = [p(0, planes::PLANE_PROP, Prop), p(1, planes::PLANE_RUDDER, Rudder), p(2, planes::PLANE_ELEVATOR, Elevator), p(3, HELM[8].0, Moves::Stick(Vec3::Z, -0.25))];
    static MBR2: [Piece; 4] = [p(0, planes::MBR_PROP, Prop), p(1, planes::MBR_RUDDER, Rudder), p(2, planes::MBR_ELEVATOR, Elevator), h(3, 7, 2.2)];
    static BE12: [Piece; 4] = [p(0, planes::BE12_PROPS[0], Prop), p(1, planes::BE12_PROPS[1], Prop), p(2, planes::BE12_RUDDERS[0], Rudder), p(3, planes::BE12_RUDDERS[1], Rudder)];
    static BE200: [Piece; 2] = [p(0, planes::BE200_RUDDER, Rudder), p(1, planes::BE200_ELEVATOR, Elevator)];
    static LUN: [Piece; 2] = [p(0, planes::LUN_RUDDER, Rudder), p(1, planes::LUN_ELEVATOR, Elevator)];
    static BLIMP: [Piece; 3] = [p(0, air::FANS[0], Prop), p(1, air::FANS[1], Prop), h(2, 9, 2.2)];
    static V6: [Piece; 6] = [p(0, air::V6_PROPS[0], Prop), p(1, air::V6_PROPS[1], Prop), p(2, air::V6_PROPS[2], Prop), p(3, air::V6_RUDDER, Rudder), p(4, air::V6_ELEVATOR, Elevator), h(5, 10, 3.0)];
    use Moves::{Flame, Road, Throttle, Wheel};
    use fas_core::vessel::car;
    const fn neg(v: Vec3) -> Vec3 { Vec3::new(-v.x, -v.y, -v.z) }
    const fn road(id: VesselId, hand: Vec3, axle: Vec3, by: f32) -> [Piece; 5] { let a = land::axles(car(id)); [p(0, hand, Wheel(neg(axle), by)), p(1, a[0], Road(0)), p(2, a[1], Road(1)), p(3, a[2], Road(2)), p(4, a[3], Road(3))] }
    static ROVER: [Piece; 5] = road(VesselId::Rover, land::ROVER_WHEEL, land::ROVER_AXLE, 2.4);
    static QUAD: [Piece; 5] = road(VesselId::Quad, land::QUAD_BARS, neg(land::QUAD_COLUMN), -0.6);
    static TRUCK: [Piece; 5] = road(VesselId::Truck, land::TRUCK_WHEEL, land::TRUCK_AXLE, 2.8);
    static BALLOON: [Piece; 2] = [p(0, land::FLAME, Flame), p(1, land::BURNER_LEVER, Throttle(Vec3::Z, 0.5))];
    match id {
        VesselId::Skiff => &SKIFF,
        VesselId::Tug => &TUG,
        VesselId::Sailboat => &DINGHY,
        VesselId::Jetski => &JET,
        VesselId::Speedboat => &SPEED,
        VesselId::Sub => &SUB,
        VesselId::Hover => &HOVER,
        VesselId::Srn6 => &SRN6,
        VesselId::Plane => &PLANE,
        VesselId::Mbr2 => &MBR2,
        VesselId::Be12 => &BE12,
        VesselId::Be200 => &BE200,
        VesselId::Lun => &LUN,
        VesselId::Blimp => &BLIMP,
        VesselId::V6 => &V6,
        VesselId::Rover => &ROVER,
        VesselId::Quad => &QUAD,
        VesselId::Truck => &TRUCK,
        VesselId::Balloon => &BALLOON,
    }
}
/// How far off the last level of every vessel and of its pieces is still drawn.
const FAR: f32 = 3200.0;
fn hull_model(id: VesselId) -> Model {
    let long = fas_core::vessel::spec(id).length;
    let mut m: Vec<MeshData> = (0..3).map(|d| { let mut k = K::new(d, long); hull(id, &mut k); k.mesh() }).collect();
    for m in &mut m { shop::weld(m); }
    let by = m[0].clone();
    shop::soot(&mut m, &by, 0.62);
    Model { lods: m.into_iter().zip([(long * 8.0).max(40.0), (long * 35.0).max(160.0), FAR]).collect() }
}
fn piece_model(id: VesselId, n: u8) -> Model {
    let mesh = |d: u8, long: f32| { let mut k = K::new(d, long); piece(id, n, &mut k); k.mesh() };
    let mesh = |d: u8, long: f32| { let mut m = mesh(d, long); shop::weld(&mut m); m };
    let fine = mesh(0, 1.0);
    let (a, b) = fine.bounds();
    let long = (b - a).length().clamp(0.05, 60.0);
    Model { lods: vec![(fine, (long * 12.0).max(30.0)), (mesh(1, long), (long * 60.0).max(120.0)), (mesh(2, long), FAR)] }
}
pub fn add(l: &mut Library) {
    let make = |id: VesselId| (hull_model(id), pieces(id).iter().map(|q| piece_model(id, q.n)).collect::<Vec<_>>());
    // In the browser there is one thread and starting another panics: one by one.
    #[cfg(target_arch = "wasm32")]
    let all = ALL.map(|id| (id, make(id)));
    // Elsewhere each on a thread of its own, then taken in in the same order every time.
    #[cfg(not(target_arch = "wasm32"))]
    let all = std::thread::scope(|s| {
        let made = ALL.map(|id| s.spawn(move || make(id)));
        ALL.into_iter().zip(made).filter_map(|(id, t)| Some((id, t.join().ok()?))).collect::<Vec<_>>()
    });
    for (id, (hull, parts)) in all {
        l.add(Name::Vessel(id), hull);
        for (q, m) in pieces(id).iter().zip(parts) { l.add(Name::VesselPiece(id, q.n), m); }
    }
}
