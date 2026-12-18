use super::{aim::*, index::{EDGE, FILL, FLOOR, foot, part_slot}, *};
use crate::{event::Event, land::Land, math::{Rng, look}, ids::SeaId, seas::Atlas};
use std::{f32::consts::TAU, sync::{Arc, LazyLock}};

static LAND: LazyLock<Land> = LazyLock::new(|| Land::new(Arc::new(Atlas::new(7, SeaId::Blue)), vec![]));
const STILL: Water = Water { t: 0.0, calm: 0.0 };
const DAY: Air = Air { wind: 0.4, sun: 0.35, rain: 0.0, rough: 0.0, night: 0.0 };
const STEP: f32 = 1.0 / 30.0;

/// The first spot out from the middle that all of a square about it passes.
fn spot(step: f32, r: f32, ok: impl Fn(f32, f32) -> bool) -> Option<Vec3> {
    (0..40_000).map(|n| { let (a, d) = (n as f32 * 2.4, (n as f32).sqrt() * step); vec3(a.cos() * d, 0.0, a.sin() * d) }).find(|p| [(0.0, 0.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].iter().all(|k| ok(p.x + k.0 * r, p.z + k.1 * r)))
}
static DEEP: LazyLock<Vec3> = LazyLock::new(|| spot(9.0, 30.0, |x, z| LAND.height(x, z) < -25.0).expect("deep water"));
fn base(yaw: f32) -> Works { Works::starter(*DEEP, yaw) }
fn slot(id: PartId) -> BarSlot { BarSlot { id, style: 0, paint: 0 } }
/// Looks from one place of the first structure's own metres at another, and says where the part would go.
fn aims(w: &Works, from: Vec3, to: Vec3, id: PartId, turn: u8) -> Ghost {
    let r = w.list[0].root();
    let (a, b) = (r.transform_point3(from), r.transform_point3(to));
    w.aim(a, b - a, slot(id), turn, &LAND, STILL, &[a - Vec3::Y * 1.6]).expect("a ghost")
}
fn ghost(w: &Works, id: PartId, x: i32, y: i32, z: i32, turn: u8) -> Ghost {
    let s = &w.list[0];
    Ghost { structure: Some(s.id), root: s.root(), part: Part::new(slot(id), IVec3::new(x, y, z), turn), refusal: "", grounded: s.grounded }
}
fn put(w: &mut Works, id: PartId, x: i32, y: i32, z: i32, turn: u8) { let g = ghost(w, id, x, y, z, turn); w.place(&g, true).expect("placed"); }
fn nth(of: u32, part: usize) -> Hit { Hit { t: 0.0, at: Vec3::ZERO, normal: Vec3::Y, structure: of, part } }
fn hit(w: &Works, x: i32, y: i32, z: i32, slot: usize) -> Hit { nth(w.list[0].id, w.list[0].find(IVec3::new(x, y, z), slot).expect("a part there")) }
/// Only the deck and the pontoons.
fn bare(yaw: f32) -> Works { let mut w = base(yaw); w.list[0].edit(|p| p.retain(|p| foundation(p.id))); w.sum(); w }
/// Takes a step as a body does: along, out of what is in the way, down onto the floor.
fn step(w: &Works, p: Vec3, v: Vec3) -> Vec3 {
    let mut q = p + v * STEP;
    q += w.push(q + Vec3::Y * 0.02, 0.3, 1.75);
    match w.floor(q + Vec3::Y * 0.5, 1.2) { Some(f) => q.with_y(f.y), None => q - Vec3::Y * 0.1 }
}
fn tick(w: &mut Works, seconds: f32, ev: &mut Events) { for _ in 0..(seconds / STEP) as usize { w.tick(STEP, STILL, &DAY, &LAND, Vec3::ZERO, ev); } }

#[test]
fn every_part_is_whole() {
    for (n, &id) in PartId::ALL.iter().enumerate() {
        let s = spec(id);
        assert_eq!((s.id, n), (id, id.n()));
        for style in 0..s.styles.len().max(1) as u8 { assert!(!cost(id, style).is_empty() && cost(id, style).iter().all(|c| c.1 > 0), "{id:?} {style}"); }
        assert!(table::prices(id).len() == 1 || table::prices(id).len() == s.styles.len(), "{id:?}");
        for t in [s.label, s.about] { assert!(!t.is_empty() && !t.contains(['!', '\u{2014}']), "{t}"); }
        let m = marks(id).len();
        for k in 1..6u8 { assert_eq!(upgrade_cost(id, k).is_some(), (k as usize) < m, "{id:?} {k}"); }
    }
    use PartId::*;
    for id in [Floor, Wall, Window, Door, Rail, Roof, Stair, Float, Lamp, Chest, Bunk, Table, Planter, Workbench, Cleat] { assert_eq!(spec(id).plan, ""); }
}

#[test]
fn the_starter_raft_floats_and_holds_together() {
    let mut w = base(0.7);
    let s = &w.list[0];
    for p in s.parts.iter().filter(|p| !foundation(p.id)) { assert!(fixed(&s.parts, s.ix(), p), "{p:?} hangs on nothing"); }
    let (kg, up) = s.load();
    assert!(kg < up * 0.5, "{kg} on {up}");
    let mut ev = vec![];
    tick(&mut w, 2.0, &mut ev);
    assert!(ev.is_empty(), "{ev:?}");
    let f = w.floor(*DEEP + Vec3::Y * 1.2, 1.0).expect("a deck");
    assert!((f.y - DECK_Y).abs() < 0.12, "{}", f.y);
    assert!(w.flow.beds == 2 && w.flow.cells == 20 && w.flow.power > 1.0 && w.flow.bank >= 2.0, "{:?}", w.flow);
    assert!(w.has(PartId::Workbench) && w.has(PartId::Crane) && !w.has(PartId::Dock));
    // In a seaway it heaves and leans, and carries whoever stands on it.
    let (mut heave, mut lean, mut fast) = (0.0f32, 0.0f32, 0.0f32);
    for n in 0..900 {
        w.tick(STEP, Water { t: n as f32 * STEP, calm: 2.0 }, &DAY, &LAND, Vec3::ZERO, &mut ev);
        let s = &w.list[0];
        heave = heave.max(s.lift.abs());
        lean = lean.max(s.lean[0].abs()).max(s.lean[1].abs());
        if n > 0 { fast = fast.max(w.floor(*DEEP + Vec3::Y * 4.0, 8.0).expect("deck").vel.length()); }
    }
    assert!(heave > 0.5 && heave < 3.0 && lean > 0.005 && lean <= 0.046 && fast > 0.2 && fast < 4.0, "{heave} {lean} {fast}");
}

#[test]
fn decks_go_on_from_every_side() {
    for yaw in [0.0, 0.6, 2.2, -1.9] {
        let w = bare(yaw);
        // Stood a cell in from each edge, looking down over it at the water.
        for (from, out, want) in [(vec3(3.1, 1.6, 0.3), Vec3::X, IVec3::new(3, 0, 0)), (vec3(0.6, 1.6, 1.6), Vec3::Z, IVec3::new(0, 0, 2)), (vec3(-1.6, 1.6, 0.3), Vec3::NEG_X, IVec3::new(-3, 0, 0)), (vec3(0.6, 1.6, -1.6), Vec3::NEG_Z, IVec3::new(0, 0, -3))] {
            for far in [2.2, 2.8, 3.4, 4.2] {
                let g = aims(&w, from, from + out * far - Vec3::Y * 1.7, PartId::Floor, 0);
                assert_eq!((g.refusal, g.structure, g.part.cell), ("", Some(1), want), "yaw {yaw} far {far} {out}");
                let g = aims(&w, from, from + out * far - Vec3::Y * 2.5, PartId::Float, 0);
                assert_eq!((g.refusal, g.structure, g.part.cell), ("", Some(1), want - IVec3::Y), "float, yaw {yaw} far {far} {out}");
            }
        }
        // Looked at in the middle of the deck it goes on the way one faces; with that taken too, it says so.
        let g = aims(&w, vec3(0.75, 1.6, 0.75), foot(IVec3::new(0, 0, 1)) + Vec3::Z * 0.1, PartId::Floor, 0);
        assert_eq!((g.refusal, g.part.cell), ("", IVec3::new(0, 0, 2)));
        assert_eq!(aims(&w, vec3(0.75, 1.6, -2.2), foot(IVec3::new(0, 0, -1)), PartId::Floor, 0).refusal, TAKEN);
    }
}

#[test]
fn walls_stand_on_the_edge_looked_at_and_stack() {
    let mut w = bare(0.4);
    for e in 0..4u8 {
        let g = aims(&w, vec3(0.75, 1.6, -0.75), foot(IVec3::new(0, 0, -1)) + shape::turned(e, Vec3::X * 0.7), PartId::Wall, 0);
        assert_eq!((g.refusal, g.part.cell, g.part.turn), ("", IVec3::new(0, 0, -1), e));
    }
    // Round a cell: four walls, then a storey over them, a roof, a deck on top.
    for e in 0..4 { put(&mut w, PartId::Wall, 0, 0, -1, e); }
    let out = vec3(0.75, 1.6, 2.2);
    let g = aims(&w, out, vec3(0.75, 2.8, 0.0), PartId::Wall, 0);
    assert_eq!((g.refusal, g.part.cell.y), ("", 1), "{:?}", g.part);
    for id in [PartId::Roof, PartId::Floor] {
        let g = aims(&w, out, vec3(0.75, 2.9, 0.0), id, 0);
        assert_eq!((g.refusal, g.part.cell), ("", IVec3::new(0, 1, -1)), "{:?}", g.part);
        // The roof rises away: its eave, at its face, is on this side.
        if id == PartId::Roof { assert_eq!(g.part.turn, 1); }
    }
    // Turned, a wall goes to the next edge round.
    let g = aims(&w, vec3(-2.2, 1.6, 0.75), foot(IVec3::new(-1, 0, 0)), PartId::Wall, 1);
    assert_eq!((g.refusal, g.part.turn), ("", 1), "{:?}", g.part);
}

#[test]
fn furniture_stands_where_it_is_looked_at() {
    let w = bare(0.0);
    let from = vec3(0.75, 1.6, 0.0);
    for x in -2..=2 { for z in -2..=1 {
        let c = IVec3::new(x, 0, z);
        if (foot(c) - from).with_y(0.0).length() < 1.2 { continue; }
        for id in [PartId::Table, PartId::Lamp, PartId::Stair, PartId::Solar] { let g = aims(&w, from, foot(c) + vec3(0.2, 0.0, -0.15), id, 0); assert_eq!((g.refusal, g.part.cell), ("", c), "{id:?}"); }
    } }
}

#[test]
fn refusals_say_why() {
    let mut w = bare(0.0);
    let eye = vec3(0.75, 1.6, 0.75);
    put(&mut w, PartId::Table, 1, 0, 0, 0);
    assert_eq!(aims(&w, eye, vec3(2.25, 0.5, 0.75), PartId::Chest, 0).refusal, TAKEN);
    // On the cell one stands in.
    assert_eq!(aims(&w, eye, vec3(0.8, 0.0, 0.8), PartId::Table, 0).refusal, STANDING);
    // Out over the water there is nothing for a wall to stand on.
    assert_eq!(aims(&w, vec3(0.75, 4.0, 5.0), vec3(0.75, 0.0, 14.0), PartId::Wall, 0).refusal, LOOSE);
    // Through a second raft set across the first.
    let mut two = bare(0.0);
    let mut other = two.list[0].clone();
    other.id = 2; other.yaw = 0.5; other.pos.x += 8.6;
    two.list.push(other);
    assert_eq!(aims(&two, vec3(3.6, 1.6, 0.75), vec3(4.65, 0.0, 0.75), PartId::Floor, 0).refusal, OVERLAP);
    // Under the water further than a drone goes.
    let mut far = bare(0.0);
    let mut other = far.list[0].clone();
    other.id = 2; other.pos.x += 400.0;
    far.list.push(other);
    let r = far.list[1].root();
    let g = |w: &Works| { let a = r.transform_point3(vec3(0.75, -9.0, 4.0)); w.aim(a, r.transform_point3(vec3(0.75, -2.2, 0.75)) - a, slot(PartId::Float), 0, &LAND, STILL, &[]).expect("a ghost") };
    assert_eq!((g(&far).refusal, g(&far).structure), (REACH, Some(2)));
    far.list[1].edit(|p| p.push(Part::new(slot(PartId::Dock), IVec3::new(3, -1, 0), 0)));
    assert_eq!(g(&far).refusal, "");
    // What is refused is not placed, nor anything twice, nor a structure begun with a wall.
    assert!(w.place(&Ghost { refusal: TAKEN, ..ghost(&w, PartId::Rail, 0, 0, 0, 0) }, false).is_none());
    let g = ghost(&w, PartId::Rail, 0, 0, 0, 0);
    assert!(w.place(&g, false).is_some() && w.place(&g, false).is_none());
    assert!(w.place(&Ghost { structure: None, ..ghost(&w, PartId::Wall, 0, 0, 0, 0) }, false).is_none());
}

#[test]
fn new_structures_are_founded_afloat_and_ashore() {
    let mut w = bare(0.3);
    let r = w.list[0].root();
    let (eye, to) = (r.transform_point3(vec3(0.75, 1.6, 2.5)), r.transform_point3(vec3(0.75, -0.9, 11.0)));
    for id in [PartId::Float, PartId::Floor] {
        let g = w.aim(eye, to - eye, slot(id), 0, &LAND, STILL, &[]).expect("a ghost");
        assert_eq!((g.refusal, g.structure, g.grounded), ("", None, false), "{id:?}");
        let mut w = w.clone();
        let of = w.place(&g, false).expect("placed");
        let s = w.get(of).expect("it");
        assert!(of != 1 && w.list.len() == 2 && (s.pos.y - DECK_Y).abs() < 1e-3);
        let at = s.root().transform_point3(foot(g.part.cell));
        assert!((at - to).with_y(0.0).length() < 0.1, "under the eye: {at} {to}");
    }
    let dry = spot(45.0, 4.0, |x, z| LAND.height(x, z) > 1.0 && LAND.normal(x, z).y > 0.97).expect("dry land");
    let dry = dry.with_y(LAND.height(dry.x, dry.z));
    let eye = dry + vec3(-2.5, 2.2, 0.0);
    let g = w.aim(eye, dry - eye, slot(PartId::Floor), 0, &LAND, STILL, &[]).expect("a ghost");
    assert_eq!((g.refusal, g.structure, g.grounded), ("", None, true));
    let of = w.place(&g, false).expect("placed");
    let mut ev = vec![];
    for n in 0..60 { w.tick(STEP, Water { t: n as f32, calm: 3.0 }, &DAY, &LAND, Vec3::ZERO, &mut ev); }
    let s = w.get(of).expect("it");
    assert!(s.grounded && s.lift == 0.0 && s.lean == [0.0; 2]);
    assert!(w.floor(g.root.transform_point3(foot(IVec3::ZERO)) + Vec3::Y, 2.0).is_some());
}

#[test]
fn no_wall_is_walked_through_at_any_angle() {
    for yaw in [0.0, 0.5, 1.1] {
        let mut w = bare(yaw);
        for x in -1..=1 { put(&mut w, PartId::Wall, x, 0, -2, 3); put(&mut w, PartId::Window, x, 0, 0, 1); }
        for z in -2..=0 { put(&mut w, PartId::Wall, -1, 0, z, 2); put(&mut w, PartId::Glass, 1, 0, z, 0); }
        put(&mut w, PartId::Post, 0, 0, -1, 0);
        let r = w.list[0].root();
        for n in 0..120 { for speed in [1.5, 4.0, 8.0] {
            let mut p = r.transform_point3(vec3(1.6, 0.0, -0.3));
            let a = n as f32 / 120.0 * TAU;
            for _ in 0..90 { p = step(&w, p, vec3(a.cos(), 0.0, a.sin()) * speed); }
            let q = r.inverse().transform_point3(p);
            assert!(q.x > -1.5 && q.x < 3.0 && q.z > -3.0 && q.z < 1.5 && q.y.abs() < 0.05, "yaw {yaw} way {n} speed {speed}: out at {q}");
        } }
    }
}

#[test]
fn rails_stop_a_walker_and_doors_let_one_by() {
    let mut w = base(0.9);
    let r = w.list[0].root();
    let go = |w: &Works, from: Vec3, way: Vec3, n: usize| { let mut p = r.transform_point3(from); for _ in 0..n { p = step(w, p, r.transform_vector3(way) * 3.0); } r.inverse().transform_point3(p) };
    let q = go(&w, vec3(2.0, 0.0, 0.0), Vec3::X, 90);
    assert!(q.x < 4.2 && q.x > 4.0, "over the rail: {q}");
    for id in [PartId::Door, PartId::Gate, PartId::Lock] {
        let mut w = bare(0.9);
        put(&mut w, id, 0, 0, 0, 0);
        assert!(go(&w, vec3(0.5, 0.0, 0.75), Vec3::X * 0.7, 40).x > 2.5, "{id:?} through the middle");
        let q = go(&w, vec3(0.5, 0.0, 0.2), Vec3::X * 0.7, 6);
        assert!(q.x < 1.3, "{id:?} not through its frame: {q}");
    }
    // Nothing built is walked through, whatever it was marked as when it was laid (see played.rs).
    let n = w.list[0].find(IVec3::new(2, 0, 0), EDGE).expect("a rail");
    w.list[0].edit(|p| p[n].pass = true);
    assert!(go(&w, vec3(3.8, 0.0, 0.75), Vec3::X, 20).x < 4.2);
}

#[test]
fn stairs_and_ladders_are_climbed_to_the_deck_over() {
    for id in [PartId::Stair, PartId::Ladder] { for turn in 0..4u8 {
        let mut w = bare(0.2);
        // Up from a cell in the middle to a deck all round it, and over it too: that has a hatch.
        put(&mut w, id, 0, 0, 0, turn);
        for x in -1..=1 { for z in -1..=1 { put(&mut w, PartId::Floor, x, 1, z, 0); } }
        let r = w.list[0].root();
        let (way, c) = (shape::turned(turn, Vec3::X), foot(IVec3::ZERO));
        let mut p = r.transform_point3(c - way * 1.2);
        for _ in 0..48 { p = step(&w, p, r.transform_vector3(way) * 1.5); }
        let q = r.inverse().transform_point3(p);
        assert!((q.y - RISE).abs() < 0.05, "{id:?} turned {turn}: ends {q}");
        // And down again.
        if id == PartId::Stair {
            let mut p = r.transform_point3(c + way * 1.4 + Vec3::Y * RISE);
            for _ in 0..50 { p = step(&w, p, r.transform_vector3(-way) * 1.5); }
            let q = r.inverse().transform_point3(p);
            assert!(q.y < 0.1, "down {turn}: {q}");
        }
    } }
}

#[test]
fn a_roof_rises_from_its_eave() {
    let mut w = bare(0.0);
    for e in 0..4 { put(&mut w, PartId::Wall, 0, 0, 0, e); }
    put(&mut w, PartId::Roof, 0, 1, 0, 0);
    let top = |x: f32| w.floor(w.list[0].root().transform_point3(vec3(x, 5.5, 0.75)), 4.0).expect("roof").y - DECK_Y - RISE;
    assert!((top(1.4) - 0.18).abs() < 0.02 && (top(0.1) - 1.22).abs() < 0.02, "{} {}", top(1.4), top(0.1));
    assert!(w.raycast(w.list[0].root().transform_point3(vec3(0.75, 6.0, 0.75)), Vec3::NEG_Y, 9.0).is_some_and(|h| h.normal.x > 0.4 && h.normal.y > 0.5));
}

#[test]
fn a_look_meets_the_part_it_is_on() {
    let w = base(1.2);
    let r = w.list[0].root();
    let cast = |a: Vec3, b: Vec3| w.raycast(r.transform_point3(a), r.transform_vector3(b - a), 20.0).map(|h| (w.list[0].parts[h.part].id, w.list[0].parts[h.part].cell, h));
    let eye = vec3(0.75, 1.6, -0.75);
    let (id, c, h) = cast(eye, vec3(0.6, 0.0, -0.3)).expect("deck");
    assert_eq!((id, c), (PartId::Floor, IVec3::new(0, 0, -1)));
    assert!(h.normal.y > 0.99 && r.inverse().transform_point3(h.at).y.abs() < 1e-3);
    assert_eq!(cast(eye, vec3(2.25, 0.6, 2.25)).expect("bench").0, PartId::Workbench);
    assert_eq!(cast(eye, vec3(3.75, 0.6, -0.75)).expect("rail").0, PartId::Rail);
    assert!(cast(eye, vec3(0.75, 1.7, -20.0)).is_none());
    // From under the water, up at the hull.
    assert_eq!(cast(vec3(0.75, -8.0, 0.75), vec3(0.75, 0.0, 0.75)).expect("hull").0, PartId::Float);
    assert!(w.inside(r.transform_point3(vec3(0.7, -1.0, 0.7))) && !w.inside(r.transform_point3(eye)));
}

/// A room of hull wall under the raft, two cells by two, with one side still open.
fn cellar(yaw: f32) -> Works {
    let mut w = bare(yaw);
    for z in -1..=0 { for x in -1..=0 {
        put(&mut w, PartId::Floor, x, -2, z, 0);
        if x == -1 { put(&mut w, PartId::Hull, x, -2, z, 2); } else { put(&mut w, PartId::Glass, x, -2, z, 0); }
        if z == -1 { put(&mut w, PartId::Hull, x, -2, z, 3); } else if x == 0 { put(&mut w, PartId::Lock, x, -2, z, 1); }
    } }
    w
}
#[test]
fn a_room_is_sealed_and_pumped_dry() {
    for yaw in [0.0, 0.5] {
        let mut w = cellar(yaw);
        let r = w.list[0].root();
        let at = |x: f32, y: f32| r.transform_point3(vec3(x, y, 0.0));
        let mid = at(0.0, -4.5);
        assert!(w.list[0].ix().rooms.is_empty() && !w.dry(mid), "a side is open");
        put(&mut w, PartId::Hull, -1, -2, 0, 1);
        assert_eq!(w.list[0].ix().rooms.len(), 1);
        assert!(!w.dry(mid) && w.dry_boxes().is_empty(), "shut in with the sea in it");
        let mut ev = vec![];
        tick(&mut w, 5.0, &mut ev);
        assert!(!w.dry(mid), "no pump yet");
        put(&mut w, PartId::Pump, 0, -2, 0, 0);
        tick(&mut w, 8.0, &mut ev);
        assert!(w.dry(at(0.0, -3.5)) && !w.dry(at(0.0, -5.7)), "half out");
        tick(&mut w, 10.0, &mut ev);
        assert!(w.dry(mid) && w.dry(at(0.0, -5.7)) && !w.dry(at(2.0, -4.5)));
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::DrainedRoom)).count(), 1);
        let boxes = w.dry_boxes();
        assert!(!boxes.is_empty() && boxes.len() <= 8 && boxes.iter().any(|(a, b)| mid.cmpge(*a).all() && mid.cmple(*b).all()));
        for (a, b) in &boxes { assert!(a.y < b.y && b.y < 0.0 && (*b - *a).max_element() < 4.5, "{a} {b}"); }
        // Dry it stays through a save; opened, the sea is in again, and shut again it is full.
        let saved: Works = serde_json::from_str(&serde_json::to_string(&w).expect("out")).expect("in");
        assert!(saved.dry(mid));
        let h = hit(&w, -1, -2, 0, EDGE + 1);
        w.remove(&h).expect("taken");
        assert!(!w.dry(mid));
        put(&mut w, PartId::Hull, -1, -2, 0, 1);
        assert!(!w.dry(mid));
    }
}

#[test]
fn what_is_cut_in_two_is_two_and_joined_is_one_again() {
    let mut w = bare(0.8);
    w.list[0].edit(|p| p.retain(|p| p.cell.z == 0));
    let mut ev = vec![];
    for n in 0..60 { w.tick(STEP, Water { t: n as f32 * STEP, calm: 1.0 }, &DAY, &LAND, Vec3::ZERO, &mut ev); }
    let was = w.list[0].root().transform_point3(foot(IVec3::new(2, 0, 0)));
    w.remove(&hit(&w, 1, 0, 0, FLOOR)).expect("deck");
    assert_eq!(w.list.len(), 1);
    w.remove(&hit(&w, 1, -1, 0, FILL)).expect("pontoon");
    assert_eq!(w.list.iter().map(|s| s.parts.len()).collect::<Vec<_>>(), [6, 2]);
    let now = w.list[1].root().transform_point3(foot(IVec3::new(2, 0, 0)));
    assert!(now.distance(was) < 1e-3, "the piece has not jumped: {now} {was}");
    put(&mut w, PartId::Float, 1, -1, 0, 0);
    assert_eq!((w.list.len(), w.list[0].parts.len(), w.list[0].id), (1, 9, 1));
}

#[test]
fn taking_away_is_refused_where_something_needs_it() {
    let mut up = bare(0.0);
    put(&mut up, PartId::Floor, 3, 0, 0, 0);
    put(&mut up, PartId::Table, 3, 0, 0, 0);
    assert_eq!(up.keeps(&hit(&up, 3, 0, 0, FLOOR)), hand::HOLDS);
    assert!(up.remove(&hit(&up, 3, 0, 0, FLOOR)).is_none());
    // Down to the last plank.
    let mut w = base(0.0);
    for _ in 0..200 {
        let next = w.list.iter().flat_map(|s| (0..s.parts.len()).rev().map(|n| nth(s.id, n))).find(|h| w.keeps(h).is_empty());
        let Some(h) = next else { break };
        assert!(w.remove(&h).is_some());
    }
    assert_eq!(w.list.iter().map(|s| s.parts.len()).sum::<usize>(), 1);
    let last = nth(w.list[0].id, 0);
    assert_eq!(w.keeps(&last), hand::LAST);
    assert!(w.remove(&last).is_none());
}

#[test]
fn nothing_is_gained_by_building_and_taking_away() {
    for &id in PartId::ALL { for style in 0..spec(id).styles.len().max(1) as u8 {
        let deck = spec(id).slot == Slot::Floor;
        let mut w = bare(0.0);
        if deck { for e in 0..4 { put(&mut w, PartId::Wall, 0, 0, 0, e); } }
        w.undone.clear();
        let mut g = ghost(&w, id, 0, deck as i32, 0, 0);
        g.part.style = style;
        let s = part_slot(&g.part);
        assert!(w.place(&g, false).is_some());
        let mut paid = cost(id, style);
        while let Some(bill) = upgrade_cost(id, w.list[0].parts[hit(&w, 0, deck as i32, 0, s).part].mark) { assert!(w.upgrade(&hit(&w, 0, deck as i32, 0, s)).is_some()); paid.extend(bill); }
        let (_, back) = w.remove(&hit(&w, 0, deck as i32, 0, s)).expect("taken");
        for (i, n) in back { let all: u16 = paid.iter().filter(|p| p.0 == i).map(|p| p.1).sum(); assert!(n <= all, "{id:?} gives {n} {i:?} for {all}"); }
        // Undone, all of it comes back; what was free gives nothing.
        assert!(w.place(&g, false).is_some());
        assert_eq!(w.undo(), Some(cost(id, style)));
        assert!(w.place(&g, true).is_some());
        assert_eq!(w.undo(), Some(vec![]));
        assert_eq!(w.undo(), None);
    } }
}

#[test]
fn the_day_s_figures_add_up() {
    let mut w = bare(0.0);
    let f = w.flow;
    assert_eq!((f.power, f.draw, f.water, f.food, f.beds), (0.0, 0.0, 0.0, 0.0, 0));
    for x in -2..=2 { put(&mut w, PartId::Solar, x, 0, -2, 0); }
    put(&mut w, PartId::Wind, -2, 0, 1, 0); put(&mut w, PartId::Battery, -1, 0, 1, 0); put(&mut w, PartId::Desal, 0, 0, 1, 0); put(&mut w, PartId::Tank, 1, 0, 1, 0);
    let f = w.flow;
    assert!((f.power - 11.4).abs() < 0.01 && (f.draw - 4.5).abs() < 0.01 && (f.bank - 22.0).abs() < 0.01 && (f.water - 1.0).abs() < 0.01, "{f:?}");
    // A day of it: 11.4 made, 4.5 used; a m³ of water made and a tenth drunk; 1.8 kg eaten.
    (w.charge, w.fresh, w.pantry) = (0.0, 0.0, 5.0);
    let mut ev = vec![];
    tick(&mut w, crate::clock::day_length(), &mut ev);
    assert!((w.charge - 6.9).abs() < 0.1 && (w.fresh - 0.9).abs() < 0.05 && (w.pantry - 3.2).abs() < 0.05, "{} {} {}", w.charge, w.fresh, w.pantry);
    // A panel under a deck makes nothing.
    put(&mut w, PartId::Floor, 0, 1, -1, 0); put(&mut w, PartId::Floor, 0, 1, -2, 0);
    assert!((w.flow.power - 9.6).abs() < 0.01, "{}", w.flow.power);
    // Lamps go out with the charge.
    put(&mut w, PartId::Lamp, 0, 0, 0, 0);
    assert_eq!(w.lamps().len(), 1);
    w.list[0].edit(|p| p.retain(|p| !matches!(p.id, PartId::Solar | PartId::Wind)));
    w.charge = 0.01;
    tick(&mut w, 60.0, &mut ev);
    assert!(w.lamps().is_empty() && w.charge == 0.0 && w.powered() == 0.0);
}

#[test]
fn catches_pile_up_and_are_collected() {
    let mut w = bare(0.0);
    put(&mut w, PartId::Pen, 3, -1, 0, 0);
    let mut ev = vec![];
    tick(&mut w, 20.0, &mut ev);
    let n = hit(&w, 3, -1, 0, FILL).part;
    assert!(w.collect(1, n).is_empty() && w.list[0].parts[n].stock > 0.0);
    tick(&mut w, crate::clock::day_length(), &mut ev);
    assert_eq!(w.collect(1, n), vec![(Item::Fish, 2)]);
    assert!(w.collect(1, n).is_empty() && w.collect(9, 9).is_empty() && w.collect(1, 9999).is_empty());
    w.list[0].parts[n].stock = 3.5;
    let (_, back) = w.remove(&hit(&w, 3, -1, 0, FILL)).expect("taken");
    assert!(back.contains(&(Item::Fish, 3)), "{back:?}");
}

#[test]
fn too_heavy_settles_and_says_so() {
    let mut w = bare(0.0);
    let mut ev = vec![];
    tick(&mut w, 1.0, &mut ev);
    let high = w.list[0].root().w_axis.y;
    for x in -2..=2 { for z in -2..=1 { put(&mut w, PartId::Ballast, x, 0, z, 0); } }
    tick(&mut w, 10.0, &mut ev);
    let low = w.list[0].root().w_axis.y;
    assert!(low < high - 0.6 && low > -0.5, "{high} to {low}");
    assert_eq!(ev.iter().filter(|e| matches!(e, Event::News(..))).count(), 1);
    w.list[0].edit(|p| p.retain(|p| p.id != PartId::Ballast));
    tick(&mut w, 10.0, &mut ev);
    assert!((w.list[0].root().w_axis.y - high).abs() < 0.05);
    // Loaded on one side, it leans that way.
    for z in -2..=1 { put(&mut w, PartId::Ballast, 2, 0, z, 0); }
    tick(&mut w, 8.0, &mut ev);
    let r = w.list[0].root();
    assert!(r.transform_point3(Vec3::X * 3.0).y < r.transform_point3(Vec3::X * -3.0).y - 0.05);
}

#[test]
fn drones_build_what_is_marked_under_the_water() {
    let mut w = bare(0.3);
    put(&mut w, PartId::Dock, 2, -1, 2, 0);
    for x in -1..=1 {
        let g = ghost(&w, PartId::Float, x, -2, 0, 0);
        w.place(&g, false).expect("marked");
        assert_eq!(w.list[0].parts.last().map(|p| p.built), Some(0.0));
    }
    let r = w.list[0].root();
    let at = |y: f32| r.transform_point3(vec3(0.75, y, 0.75));
    assert!(!w.inside(at(-4.5)), "a mark is swum through");
    assert!(w.raycast(at(-9.0), Vec3::Y, 9.0).is_some_and(|h| w.list[0].parts[h.part].built == 0.0), "but seen");
    let mut ev = vec![];
    let mut seen = false;
    for n in 0..3600 {
        w.tick(STEP, STILL, &DAY, &LAND, Vec3::ZERO, &mut ev);
        seen |= w.drones.iter().any(|d| d.working);
        assert!(w.drones.iter().all(|d| d.pos.is_finite() && d.pos.y < 0.0), "{n}");
        if w.list[0].parts.iter().all(|p| p.built >= 1.0) { println!("built in {} s by {}", n / 30, w.drones.len()); break; }
    }
    assert!(seen && w.drones.len() == 5 && w.list[0].parts.iter().all(|p| p.built >= 1.0));
    assert!(w.inside(at(-4.5)));
    tick(&mut w, 30.0, &mut ev);
    assert!(w.drones.iter().all(|d| !d.working && !d.carrying));
}

#[test]
fn drones_carry_more_and_are_quicker_with_what_is_known() {
    let time = |fit| {
        let mut w = bare(0.0);
        w.fit = fit;
        for x in -2..=2 { for z in -1..=0 { let g = ghost(&w, PartId::Float, x, -2, z, 0); w.place(&g, false).expect("marked"); } }
        let mut ev = vec![];
        (0..9000).find(|_| { w.tick(STEP, STILL, &DAY, &LAND, Vec3::ZERO, &mut ev); w.list[0].parts.iter().all(|p| p.built >= 1.0) }).expect("built")
    };
    let first = Works::default().fit;
    let (plain, laden, quick) = (time(first), time(crate::progress::DroneFit { carry: 5, ..first }), time(crate::progress::DroneFit { pace: 1.4, ..first }));
    assert!(laden < plain && (quick as f32) < plain as f32 * 0.8, "{plain} {laden} {quick}");
    // Nonsense stops nothing.
    time(crate::progress::DroneFit { carry: 0, pace: f32::NAN, ..first });
}

#[test]
fn a_storm_breaks_light_things_only() {
    let mut w = base(0.0);
    let (decks, before, mut rng) = (w.flow.cells, w.list[0].parts.len(), Rng::new(4));
    assert_eq!(w.batter(0.0, &mut rng), 0);
    let broke: u32 = (0..40).map(|_| w.batter(1.0, &mut rng)).sum();
    assert!(broke > 3 && before - w.list[0].parts.len() == broke as usize, "{broke}");
    assert!(w.flow.cells == decks && w.has(PartId::Workbench) && w.has(PartId::Bunk) && w.list.len() == 1);
}

#[test]
fn a_save_comes_back_the_same() {
    let mut w = cellar(0.4);
    put(&mut w, PartId::Hull, -1, -2, 0, 1); put(&mut w, PartId::Pump, 0, -2, 0, 0);
    let mut ev = vec![];
    tick(&mut w, 7.0, &mut ev);
    let mut b: Works = serde_json::from_str(&serde_json::to_string(&w).expect("out")).expect("in");
    assert_eq!((b.size(), &b.list[0].parts, &b.list[0].sea), (w.size(), &w.list[0].parts, &w.list[0].sea));
    tick(&mut w, 1.0, &mut ev); tick(&mut b, 1.0, &mut ev);
    assert_eq!(w.flow, b.flow);
    assert!((w.list[0].lift - b.list[0].lift).abs() < 0.01);
    assert_eq!(serde_json::to_string(&w).expect("out"), serde_json::to_string(&b).expect("out"));
}

#[test]
fn nonsense_in_nothing_bad_out() {
    let mut w = cellar(0.1);
    let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e30, -1e30, 0.0];
    let mut ev = vec![];
    for a in bad { for b in bad {
        let p = vec3(a, b, a);
        assert!(w.push(p, b, a).is_finite() && w.push(*DEEP, a, b).is_finite());
        let _ = (w.floor(p, a), w.floor(*DEEP, a), w.inside(p), w.dry(p), w.near(p, a, PartId::Float));
        for from in [p, *DEEP] { assert!(w.raycast(from, vec3(b, a, 1.0), a).is_none_or(|h| h.at.is_finite())); }
        let _ = w.aim(p, vec3(1.0, b, a), slot(PartId::Floor), 250, &LAND, STILL, &[p]);
        w.tick(a, Water { t: b, calm: a }, &Air { wind: a, sun: b, rain: a, rough: b, night: a }, &LAND, p, &mut ev);
        w.anchored = false;
    } }
    let odd = nth(77, 1 << 40);
    assert!(w.remove(&odd).is_none() && w.remove(&Hit { structure: 1, ..odd }).is_none() && w.upgrade(&odd).is_none());
    assert!(w.charge.is_finite() && w.fresh.is_finite() && w.pantry.is_finite() && w.list[0].root().is_finite() && w.dry_boxes().iter().all(|b| b.0.is_finite()));
    let mut none = Works::default();
    none.tick(STEP, STILL, &DAY, &LAND, Vec3::ZERO, &mut ev);
    assert!(none.undo().is_none() && none.size() == 0 && none.home().is_none());
    // A save with cells nowhere, and two parts in one place.
    for (id, c) in [(PartId::Wall, IVec3::splat(i32::MAX)), (PartId::Floor, IVec3::splat(i32::MIN)), (PartId::Floor, IVec3::ZERO)] { let mut p = Part::new(slot(id), c, 0); p.turn = 255; w.list[0].parts.push(p); }
    let mut w: Works = serde_json::from_str(&serde_json::to_string(&w).expect("out")).expect("in");
    w.tick(STEP, STILL, &DAY, &LAND, Vec3::ZERO, &mut ev);
    let _ = (w.raycast(*DEEP + Vec3::Y * 5.0, Vec3::NEG_Y, 10.0), w.floor(*DEEP + Vec3::Y * 2.0, 5.0), w.size());
    for n in (0..w.list[0].parts.len()).rev().take(4) { let _ = w.remove(&nth(1, n)); }
    assert!(w.list.iter().all(|s| s.root().is_finite()));
}

#[test]
fn drifts_unless_anchored_and_not_up_a_beach() {
    let mut w = base(0.0);
    let mut ev = vec![];
    let mut go = |w: &mut Works, v: Vec3, n: usize| for _ in 0..n { w.tick(STEP, STILL, &DAY, &LAND, v, &mut ev); };
    go(&mut w, Vec3::X, 60);
    assert_eq!(w.list[0].pos.x, DEEP.x);
    w.anchored = false;
    go(&mut w, Vec3::X, 60);
    assert!((w.list[0].pos.x - DEEP.x - 2.0).abs() < 0.05);
    let dry = spot(45.0, 2.0, |x, z| LAND.height(x, z) > 1.0).expect("land");
    let off = (1..400).map(|k| dry + Vec3::X * (k as f32 * 5.0)).find(|p| LAND.height(p.x, p.z) < -8.0).expect("water by it") + Vec3::X * 20.0;
    w.list[0].pos = off.with_y(DECK_Y);
    go(&mut w, Vec3::X * -5.0, (off.x - dry.x) as usize * 7);
    let p = w.list[0].pos;
    assert!(LAND.height(p.x, p.z) < -1.0 && p.x < off.x - 5.0 && p.x > dry.x + 1.0, "stopped in the water: {}", LAND.height(p.x, p.z));
}

/// Six hundred parts and more: two storeys of rooms on a raft of fourteen by ten.
fn big() -> Works {
    let mut w = bare(0.3);
    w.list[0].edit(|parts| {
        parts.clear();
        let mut add = |id, x, y, z, t| parts.push(Part::new(slot(id), IVec3::new(x, y, z), t));
        for x in 0..14 { for z in 0..10 {
            add(PartId::Float, x, -1, z, 0); add(PartId::Floor, x, 0, z, 0); add(PartId::Floor, x, 1, z, 0);
            if x % 3 == 0 { add(PartId::Wall, x, 0, z, 2); }
            if z % 3 == 0 && x % 3 != 1 { add(PartId::Window, x, 0, z, 3); }
            if (x + z) % 5 == 0 { add(PartId::Table, x, 0, z, 0); }
            if (x * 3 + z) % 4 == 0 { add(PartId::Solar, x, 1, z, 0); } else if z % 4 == 1 { add(PartId::Lamp, x, 1, z, 0); }
        } }
    });
    w.sum();
    w
}
/// Run by hand for the figures: cargo test --release how_long -- --ignored --nocapture
#[test]
#[ignore]
fn how_long_it_takes() {
    let mut w = big();
    println!("{} parts", w.list[0].parts.len());
    let mut ev = vec![];
    let time = |name: &str, n: u32, f: &mut dyn FnMut(u32)| { let t = std::time::Instant::now(); for k in 0..n { f(k); } println!("{name}: {:.2} us", t.elapsed().as_secs_f64() * 1e6 / n as f64); };
    time("tick", 3000, &mut |k| w.tick(STEP, Water { t: k as f32 * STEP, calm: 1.0 }, &DAY, &LAND, Vec3::ZERO, &mut ev));
    let r = w.list[0].root();
    let at = |k: u32| r.transform_point3(vec3(1.0 + (k % 19) as f32, 0.0, 1.0 + (k % 13) as f32));
    time("raycast", 20_000, &mut |k| { std::hint::black_box(w.raycast(at(k) + Vec3::Y * 1.6, look(k as f32 * 0.37, -0.3 + (k % 7) as f32 * 0.1), 14.0)); });
    time("raycast that meets nothing, 400 m", 20_000, &mut |k| { std::hint::black_box(w.raycast(at(k) + Vec3::Y * 12.0, look(k as f32 * 0.37, 0.1), 400.0)); });
    time("push", 20_000, &mut |k| { std::hint::black_box(w.push(at(k), 0.3, 1.75)); });
    time("floor", 20_000, &mut |k| { std::hint::black_box(w.floor(at(k) + Vec3::Y * 0.5, 2.0)); });
    for id in [PartId::Floor, PartId::Wall, PartId::Roof, PartId::Float] { time(&format!("aim {id:?}"), 2000, &mut |k| { std::hint::black_box(w.aim(at(k) + Vec3::Y * 1.6, look(k as f32 * 0.37, -0.5 + (k % 7) as f32 * 0.1), slot(id), 0, &LAND, STILL, &[])); }); }
    time("place and undo", 200, &mut |k| { let g = ghost(&w, PartId::Wall, (k % 14) as i32, 1, 0, 3); w.place(&g, true); w.undo(); });
}
