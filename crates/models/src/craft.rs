//! The fifteen vessels and what moves on them. Each hull is a `Name::Vessel` about its waterline amidships, bow to +x;
//! each moving part a `Name::VesselPiece` about its own pivot: see [`pieces`]. The figures are those of `fas_core::vessel::spec`.
use crate::shapes::Ink;
use crate::{Library, Moves, Name, Piece};
use fas_core::ids::VesselId;
use fas_draw::{Mat, MeshData, Model};
use glam::Vec3;

mod air;
mod boats;
mod hover;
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

const ALL: [VesselId; 15] = [VesselId::Skiff, VesselId::Tug, VesselId::Sailboat, VesselId::Jetski, VesselId::Speedboat, VesselId::Sub, VesselId::Hover, VesselId::Srn6, VesselId::Plane, VesselId::Mbr2, VesselId::Be12, VesselId::Be200, VesselId::Lun, VesselId::Blimp, VesselId::V6];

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
    }
}
/// A screw of the working boats: bronze, or whatever `c` is.
fn screw(k: &mut K, blades: u32, r: f32, c: u32) { k.prop(shop::Prop { blades, r, chord: r * 0.72, hub: r * 0.22, nose: -1.0, blade: met(c), tip: met(c), spin: met(c) }); }
fn piece(id: VesselId, n: u8, k: &mut K) {
    match (id, n) {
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
    }
}
const fn p(n: u8, pivot: Vec3, moves: Moves) -> Piece { Piece { n, pivot, moves } }
/// The moving pieces of a vessel, each a `Name::VesselPiece(id, n)` with its pivot at its own origin.
pub fn pieces(id: VesselId) -> &'static [Piece] {
    use Moves::{Boom, Elevator, Prop, Rotor, Rudder};
    static SKIFF: [Piece; 2] = [p(0, boats::SKIFF_MOTOR, Rudder), p(1, boats::SKIFF_PROP, Prop)];
    static TUG: [Piece; 2] = [p(0, boats::TUG_PROP, Prop), p(1, boats::TUG_RUDDER, Rudder)];
    static DINGHY: [Piece; 2] = [p(0, boats::DINGHY_RUDDER, Rudder), p(1, boats::MAST, Boom)];
    static JET: [Piece; 1] = [p(0, boats::JET_NOZZLE, Rudder)];
    static SPEED: [Piece; 4] = [p(0, boats::OUTBOARDS[0], Rudder), p(1, boats::OUTBOARDS[1], Rudder), p(2, boats::OUTBOARD_PROPS[0], Prop), p(3, boats::OUTBOARD_PROPS[1], Prop)];
    static SUB: [Piece; 5] = [p(0, boats::SUB_PROPS[0], Prop), p(1, boats::SUB_PROPS[1], Prop), p(2, boats::SUB_PROPS[2], Prop), p(3, boats::SUB_RUDDER, Rudder), p(4, boats::SUB_PLANES, Elevator)];
    static HOVER: [Piece; 5] = [p(0, hover::FAN, Prop), p(1, hover::VANES[0], Rudder), p(2, hover::VANES[1], Rudder), p(3, hover::VANES[2], Rudder), p(4, hover::LIFT, Rotor)];
    static SRN6: [Piece; 4] = [p(0, hover::SRN_PROP, Prop), p(1, hover::SRN_RUDDERS[0], Rudder), p(2, hover::SRN_RUDDERS[1], Rudder), p(3, hover::SRN_LIFT, Rotor)];
    static PLANE: [Piece; 3] = [p(0, planes::PLANE_PROP, Prop), p(1, planes::PLANE_RUDDER, Rudder), p(2, planes::PLANE_ELEVATOR, Elevator)];
    static MBR2: [Piece; 3] = [p(0, planes::MBR_PROP, Prop), p(1, planes::MBR_RUDDER, Rudder), p(2, planes::MBR_ELEVATOR, Elevator)];
    static BE12: [Piece; 4] = [p(0, planes::BE12_PROPS[0], Prop), p(1, planes::BE12_PROPS[1], Prop), p(2, planes::BE12_RUDDERS[0], Rudder), p(3, planes::BE12_RUDDERS[1], Rudder)];
    static BE200: [Piece; 2] = [p(0, planes::BE200_RUDDER, Rudder), p(1, planes::BE200_ELEVATOR, Elevator)];
    static LUN: [Piece; 2] = [p(0, planes::LUN_RUDDER, Rudder), p(1, planes::LUN_ELEVATOR, Elevator)];
    static BLIMP: [Piece; 2] = [p(0, air::FANS[0], Prop), p(1, air::FANS[1], Prop)];
    static V6: [Piece; 5] = [p(0, air::V6_PROPS[0], Prop), p(1, air::V6_PROPS[1], Prop), p(2, air::V6_PROPS[2], Prop), p(3, air::V6_RUDDER, Rudder), p(4, air::V6_ELEVATOR, Elevator)];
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
