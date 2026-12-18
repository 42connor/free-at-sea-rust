//! The kit as a player meets it: parts set down through the game's own presses, then walked on, jumped on and swum under.
use super::{aim::{earthy, sole}, hand::wooden, index::{EDGE, FLOOR, foot, part_slot}, shape::{FENCE_HIGH, shape_of, turned}, *};
use crate::{body::{Body, Mode}, game::{Game, STEP}, input::{Act, Difficulty, Input, NewWorld}, math::yaw_of};
use crate::{land::Land, seas::Atlas};
use glam::vec2;
use std::sync::{Arc, LazyLock};

fn game(sea: SeaId, hard: Difficulty) -> Game { Game::new(NewWorld { seed: "kit".into(), sea, difficulty: hard, name: "K".into(), look: 0, site: 0 }) }
fn run(g: &mut Game, seconds: f32, i: &Input) { for _ in 0..(seconds / STEP).ceil() as u32 { g.tick(STEP, i); } }
/// A point of the home raft's own metres in the world.
fn at(g: &Game, q: Vec3) -> Vec3 { g.works.list[0].root().transform_point3(q) }
/// Stands the player at a place of the raft's own, looking at another.
fn looks(g: &mut Game, from: Vec3, to: Vec3) -> Input {
    let (a, b) = (at(g, from), at(g, to));
    let mut me = Body::new(a); (me.fit, me.lives, me.breath) = (g.body.fit, g.body.lives, g.body.breath); (me.bag, me.store) = (g.body.bag.clone(), g.body.store.clone()); g.body = me;
    let d = b - (a + Vec3::Y * crate::body::EYE);
    Input { yaw: yaw_of(d), pitch: d.y.atan2(d.with_y(0.0).length()), ..Input::default() }
}
/// Lays the part in hand looking at the middle of a cell from the cell `back` of it. Says what was laid, or why not.
fn lay(g: &mut Game, cell: IVec3, back: IVec3) -> Result<(u32, IVec3), String> {
    let i = looks(g, foot(cell + back) + Vec3::Y * 0.02, foot(cell));
    run(g, 0.2, &i);
    let Some(gh) = g.ghost.clone() else { return Err("no ghost".into()) };
    if !gh.refusal.is_empty() { return Err(gh.refusal.into()); }
    let n: usize = g.works.list.iter().map(|s| s.parts.len()).sum();
    g.act(Act::Place);
    if g.works.list.iter().map(|s| s.parts.len()).sum::<usize>() != n + 1 { return Err("not placed".into()); }
    Ok((gh.structure.unwrap_or(0), gh.part.cell))
}


static LAND: LazyLock<Land> = LazyLock::new(|| Land::new(Arc::new(Atlas::new(7, SeaId::Blue)), vec![]));
const STILL: Water = Water { t: 0.0, calm: 0.0 };
fn slot(id: PartId) -> BarSlot { BarSlot { id, style: 0, paint: 0 } }
fn spot(step: f32, r: f32, ok: impl Fn(f32, f32) -> bool) -> Option<Vec3> {
    (0..40_000).map(|n| { let (a, d) = (n as f32 * 2.4, (n as f32).sqrt() * step); vec3(a.cos() * d, 0.0, a.sin() * d) }).find(|p| [(0.0, 0.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].iter().all(|k| ok(p.x + k.0 * r, p.z + k.1 * r)))
}
/// Level dry land with room about it, at the ground.
fn meadow() -> Vec3 { let p = spot(45.0, 9.0, |x, z| LAND.height(x, z) > 1.0 && LAND.normal(x, z).y > 0.985).expect("dry land"); p.with_y(LAND.height(p.x, p.z)) }
/// Looks down at a point of the ground from a little way back and up, and sets the part there.
fn set(w: &mut Works, id: PartId, at: Vec3, from: Vec3) -> Ghost {
    let eye = at + from;
    let g = w.aim(eye, at - eye, slot(id), 0, &LAND, STILL, &[]).expect("a ghost");
    assert_eq!(g.refusal, "", "{id:?} at {at}");
    w.place(&g, true).expect("placed");
    g
}
/// The ground under a part's foot, less the foot: over nought it hangs in the air, under it is sunk.
fn gap(s: &Structure, p: &Part) -> f32 { let w = s.root().transform_point3(foot(p.cell) + sole(p)); w.y - LAND.floor_under(w + Vec3::Y * 1.5, 4.0).expect("ground under it") }
/// Every part that is drawn as a solid is one: a point in the middle of each of its boxes is inside it, a body stood in it
/// is put out of it, and a deck is a floor from over it and a lid from under it.
fn all_solid(w: &Works) {
    for s in &w.list {
        assert_eq!(s.ix().count, s.parts.len(), "the index is of these parts");
        let root = s.root();
        for p in s.parts.iter().filter(|p| p.built >= 1.0 && spec(p.id).walk != Walk::None) {
            // A deck with a stair or a ladder up through it has a hatch.
            if spec(p.id).slot == Slot::Floor && s.find(p.cell - IVec3::Y, 1).and_then(|n| s.parts.get(n)).is_some_and(|q| matches!(q.id, PartId::Stair | PartId::Ladder)) { continue; }
            for sh in shape_of(p).iter().filter(|sh| !sh.leaf) {
                let mid = (sh.lo + sh.hi) / 2.0;
                let l = if sh.ramp.is_some() { vec3(mid.x, sh.top(mid.x) - 0.05, mid.z) } else { mid };
                let at = root.transform_point3(foot(p.cell) + turned(p.turn, l));
                assert!(w.inside(at), "{:?} at {} of structure {} is not solid", p.id, p.cell, s.id);
                if sh.ramp.is_none() { assert!(w.push(at - Vec3::Y * 0.8, 0.28, 1.72).length() > 1e-3, "{:?} at {} lets a body stand in it", p.id, p.cell); }
            }
            if spec(p.id).slot == Slot::Floor {
                let top = root.transform_point3(foot(p.cell));
                let f = w.floor(top + Vec3::Y * 0.4, 1.0).unwrap_or_else(|| panic!("no floor on the deck at {} of structure {}", p.cell, s.id));
                assert!((f.y - top.y).abs() < 0.02 || f.y > top.y, "{} {}", f.y, top.y);
                // From under it: a body whose head is in the boards is put down, never up through them.
                let v = w.push(top - Vec3::Y * 1.6, 0.28, 1.72);
                assert!(v.y < -0.05 || v.with_y(0.0).length() > 0.05, "a head goes up through the deck at {} of structure {}: {v}", p.cell, s.id);
            }
        }
    }
}

/// What the owner met: a patch of deck laid out from the starter raft that was fallen through and swum through. The
/// "Walk through it" key (J) had been pressed at some time: it says nothing, shows nothing, and every part laid after it
/// was a ghost that looked like any other. Nothing built is a ghost now.
#[test]
fn a_deck_laid_out_from_the_raft_is_stood_on_whatever_was_pressed() {
    for (hard, pass) in [(Difficulty::Creative, true), (Difficulty::Creative, false), (Difficulty::Easy, true)] {
        let mut g = game(SeaId::Isles, hard);
        for i in [Item::Wood, Item::Scrap] { g.body.store.add(i, 200); }
        run(&mut g, 1.0, &Input::default());
        g.act(Act::Bar(0));
        if pass { g.act(Act::Pass); }
        for z in [-3, -4, -5, -6] { for x in 0..3 { assert_eq!(lay(&mut g, IVec3::new(x, 0, z), IVec3::Z), Ok((1, IVec3::new(x, 0, z))), "{hard:?} {pass}"); } }
        assert!(g.works.list.len() == 1 && g.works.list[0].parts.iter().all(|p| !p.pass && p.built >= 1.0));
        g.act(Act::EmptyHand);
        all_solid(&g.works);
        let own = |g: &Game| g.works.list[0].root().inverse().transform_point3(g.body.pos);
        // Stood on, each cell of it, dropped onto it from a little over.
        for z in -6..=-3 { for x in 0..3 {
            let c = IVec3::new(x, 0, z);
            let i = looks(&mut g, foot(c) + Vec3::Y * 0.3, foot(c + IVec3::X));
            run(&mut g, 1.0, &Input { pitch: 0.0, ..i });
            assert!(own(&g).y.abs() < 0.03 && g.body.mode == Mode::Foot && g.body.floor.is_some_and(|f| f.on == crate::solid::On::Deck), "{hard:?} {pass} {c}: {} {:?}", own(&g), g.body.mode);
        } }
        // Walked up and down and jumped on, at three frame rates.
        for hz in [30.0f32, 60.0, 144.0] {
            let i = looks(&mut g, foot(IVec3::new(1, 0, -3)) + Vec3::Y * 0.1, foot(IVec3::new(1, 0, -6)));
            let (ahead, back) = (i.yaw, i.yaw + std::f32::consts::PI);
            let mut yaw = ahead;
            for k in 0..(14.0 * hz) as u32 {
                let l = own(&g);
                if l.z < -8.3 { yaw = back; } else if l.z > -3.6 { yaw = ahead; }
                g.tick(1.0 / hz, &Input { walk: vec2(0.0, 1.0), yaw, pitch: 0.0, up: k % (hz as u32) < 4, ..Input::default() });
                let l = own(&g);
                assert!(l.y > -0.05 && g.body.mode == Mode::Foot, "{hard:?} {pass} at {hz} Hz: fell through at {l}");
            }
        }
        // Swum up under: the head never comes through the boards.
        let i = looks(&mut g, vec3(2.25, -3.5, -6.0), vec3(2.25, 3.0, -6.0));
        for _ in 0..300 {
            g.tick(1.0 / 60.0, &Input { up: true, ..i });
            let l = own(&g);
            assert!(!(l.x > 0.3 && l.x < 4.2 && l.z > -8.7 && l.z < -3.3) || l.y < -crate::body::TALL + 0.3, "{hard:?} {pass}: swam up through the deck: {l}");
        }
        // And as solid after a save and a load.
        let back: Works = serde_json::from_str(&serde_json::to_string(&g.works).expect("saved")).expect("loaded");
        all_solid(&back);
    }
}

#[test]
fn a_part_marked_walked_through_in_an_old_save_is_solid() {
    let mut w = Works::starter(vec3(1500.0, 0.0, 180.0), 0.4);
    w.list[0].edit(|parts| for p in parts.iter_mut() { p.pass = true; });
    all_solid(&w);
    let text = serde_json::to_string(&w).expect("saved");
    all_solid(&serde_json::from_str::<Works>(&text).expect("loaded"));
}

#[test]
fn every_part_is_solid_afloat_on_legs_and_on_land() {
    // Afloat: the raft, a deck out from it at cells under nought, an upper deck, and one of everything on it.
    let mut w = Works::starter(vec3(1500.0, 0.0, 180.0), 1.1);
    let id = w.list[0].id;
    let put = |w: &mut Works, of: u32, id: PartId, c: IVec3, turn: u8| { let s = w.get(of).expect("it"); let g = Ghost { structure: Some(of), root: s.root(), part: Part::new(slot(id), c, turn), refusal: "", grounded: s.grounded }; w.place(&g, true).expect("placed"); };
    for x in -9..-2 { for z in -8..2 { put(&mut w, id, PartId::Floor, IVec3::new(x, 0, z), 0); } }
    for (n, &p) in PartId::ALL.iter().filter(|p| !foundation_like(**p) && !matches!(spec(**p).needs, "under" | "waterline")).enumerate() {
        let c = IVec3::new(-9 + (n % 7) as i32, 0, -8 + (n / 7) as i32);
        if w.list[0].find(c, part_slot(&Part::new(slot(p), c, 0))).is_none() { put(&mut w, id, p, c, 0); }
    }
    all_solid(&w);
    let mut ev = vec![];
    for k in 0..90 { w.tick(1.0 / 30.0, Water { t: k as f32 / 30.0, calm: 2.5 }, &Air { wind: 0.4, sun: 0.3, rain: 0.0, rough: 0.5, night: 0.0 }, &LAND, Vec3::ZERO, &mut ev); }
    all_solid(&w);
    // Taken away, undone, put back: the index is of what stands.
    let n = w.list[0].find(IVec3::new(-9, 0, -3), FLOOR).expect("the deck");
    if w.remove(&Hit { t: 0.0, at: Vec3::ZERO, normal: Vec3::Y, structure: id, part: n }).is_some() { all_solid(&w); }
    put(&mut w, id, PartId::Wall, IVec3::new(-9, 0, -8), 2);
    all_solid(&w);
    assert!(w.undo().is_some());
    all_solid(&w);

    // On legs: a deck over shallow water, with legs under it down to the bed.
    let shallow = spot(20.0, 3.0, |x, z| { let h = LAND.height(x, z); h < -0.8 && h > -1.9 }).expect("shallows");
    let mut w = Works::default();
    let eye = shallow + vec3(-3.0, 2.6, 0.0);
    let g = w.aim(eye, shallow - eye, slot(PartId::Floor), 0, &LAND, STILL, &[]).expect("a ghost");
    assert_eq!((g.refusal, g.grounded, g.structure), ("", true, None));
    let of = w.place(&g, true).expect("placed");
    for x in 0..3 { for z in 0..3 { if (x, z) != (0, 0) { put(&mut w, of, PartId::Floor, IVec3::new(x, 0, z), 0); } put(&mut w, of, PartId::Leg, IVec3::new(x, -1, z), 0); } }
    for x in 0..3 { put(&mut w, of, PartId::Rail, IVec3::new(x, 0, 0), 3); put(&mut w, of, PartId::Fence, IVec3::new(x, 0, 2), 1); }
    put(&mut w, of, PartId::Table, IVec3::new(1, 0, 1), 0);
    all_solid(&w);
    for k in 0..30 { w.tick(1.0 / 30.0, Water { t: k as f32 / 30.0, calm: 2.5 }, &Air { wind: 0.4, sun: 0.3, rain: 0.0, rough: 0.5, night: 0.0 }, &LAND, Vec3::ZERO, &mut ev); }
    all_solid(&w);

    // On land: a deck, and fences, walls and furniture straight on the earth.
    let m = meadow();
    let mut w = Works::default();
    set(&mut w, PartId::Floor, m, vec3(-2.5, 2.2, 0.0));
    for (k, id) in [PartId::Fence, PartId::Wall, PartId::Planter, PartId::Lamp, PartId::Bench, PartId::Gate, PartId::Rail, PartId::Post].into_iter().enumerate() { set(&mut w, id, m + vec3(3.0 + (k % 3) as f32 * 2.4, 0.0, -3.0 + (k / 3) as f32 * 3.0), vec3(-2.0, 2.2, 0.3)); }
    all_solid(&w);
}
fn foundation_like(id: PartId) -> bool { matches!(id, PartId::Floor | PartId::Glassfloor | PartId::Float | PartId::Ballast | PartId::Glassblock | PartId::Leg | PartId::Roof | PartId::Awning | PartId::Stair | PartId::Ladder) }

#[test]
fn fences_go_on_the_earth_follow_it_and_stack() {
    let m = meadow();
    let mut w = Works::default();
    // A run of eight, each looked at from the same side: every one on the ground under it, each meeting the next.
    let along = Vec3::Z;
    for k in 0..8 { set(&mut w, PartId::Fence, m + along * (k as f32 * CELL) + vec3(0.0, 0.0, 0.2), vec3(-2.2, 2.0, 0.0)); }
    let mut ends: Vec<(Vec3, Vec3)> = vec![];
    for s in &w.list {
        assert!(s.grounded);
        for p in &s.parts {
            assert_eq!(p.id, PartId::Fence);
            let g = gap(s, p);
            assert!((-0.3..=0.45).contains(&g), "a fence {g} over the ground");
            let e = |side: f32| s.root().transform_point3(foot(p.cell) + sole(p) + turned(p.turn, Vec3::Z * side * CELL / 2.0));
            ends.push((e(-1.0), e(1.0)));
        }
    }
    assert_eq!(ends.len(), 8);
    // In one straight line where they were looked at: each end within a hand of the line, each fence where its aim was.
    for (k, e) in ends.iter().enumerate() { let mid = (e.0 + e.1) / 2.0; let aim = m + along * (k as f32 * CELL) + vec3(0.0, 0.0, 0.2); assert!((mid - aim).with_y(0.0).length() < 0.8 && (e.0.x - m.x).abs() < 0.05 && (e.1.x - m.x).abs() < 0.05, "fence {k} is off its line: {e:?} for {aim}"); }
    // Every fence shares an end with another, in plan: they stand in one line, post to post.
    for (n, a) in ends.iter().enumerate() { assert!(ends.iter().enumerate().any(|(k, b)| k != n && [a.0, a.1].iter().any(|p| [b.0, b.1].iter().any(|q| (*p - *q).with_y(0.0).length() < 0.02))), "fence {n} meets no other: {ends:?}"); }
    all_solid(&w);
    // A walker is stopped by it.
    let (s, p) = (&w.list[0], w.list[0].parts[0]);
    let mid = s.root().transform_point3(foot(p.cell) + sole(&p));
    let out = s.root().transform_vector3(turned(p.turn, Vec3::X));
    assert!(w.push(mid - out * 0.2 + Vec3::Y * 0.05, 0.28, 1.72).length() > 0.05);

    // Looked at with a fence in hand, a fence is raised: two high, three high, then on in the cell over it.
    let count = |w: &Works| w.list.iter().map(|s| s.parts.len()).sum::<usize>();
    let raise = |w: &mut Works| {
        let (s, p) = (&w.list[0], w.list[0].parts[0]);
        let top = s.root().transform_point3(foot(p.cell) + sole(&p) + Vec3::Y * 0.6);
        let eye = top - s.root().transform_vector3(turned(p.turn, Vec3::X)) * 2.0 + Vec3::Y * 1.0;
        let g = w.aim(eye, top - eye, slot(PartId::Fence), 0, &LAND, STILL, &[]).expect("a ghost");
        assert_eq!(g.refusal, "");
        if std::env::var("KIT_SAY").is_ok() { println!("eye {eye} top {top} hit {:?} ground {:?} ghost {:?}", w.raycast(eye, top - eye, 14.0), LAND.raycast(eye, top - eye, 14.0), g); }
        w.place(&g, false).expect("raised");
        g
    };
    let n = count(&w);
    assert_eq!(raise(&mut w).part.mark, 2);
    assert_eq!(raise(&mut w).part.mark, 3);
    assert_eq!((count(&w), w.list[0].parts[0].mark), (n, FENCE_HIGH));
    let over = raise(&mut w);
    assert_eq!((over.part.cell, over.part.mark, count(&w)), (w.list[0].parts[0].cell + IVec3::Y, 1, n + 1));
    assert_eq!(raise(&mut w).part.mark, 2);
    all_solid(&w);
    // A body 2.5 m up is stopped by a fence three high, and not by one that is one high.
    let high = mid + Vec3::Y * 1.3 - out * 0.2;
    assert!(w.push(high, 0.28, 1.72).length() > 0.05);
    // Undone a rail at a time, each giving back its one piece of wood; taken away whole, three quarters of all it cost.
    assert_eq!(w.undo(), Some(vec![(Item::Wood, 1)]));
    assert_eq!(w.undo(), Some(vec![(Item::Wood, 1)]));
    assert_eq!(count(&w), n);
    assert_eq!(w.undo(), Some(vec![(Item::Wood, 1)]));
    assert_eq!(w.list[0].parts[0].mark, 2);
    let (_, back) = w.remove(&Hit { t: 0.0, at: Vec3::ZERO, normal: Vec3::Y, structure: w.list[0].id, part: 0 }).expect("taken away");
    assert_eq!(back, vec![(Item::Wood, 2)]);
    // One out of the middle of a run leaves the rest standing, in one piece or two.
    let total = count(&w);
    for s in w.list.clone() { for k in 0..s.parts.len() { assert_eq!(w.keeps(&Hit { t: 0.0, at: Vec3::ZERO, normal: Vec3::Y, structure: s.id, part: k }), ""); } }
    if let Some(s) = w.list.iter().find(|s| s.parts.len() >= 3).cloned() { w.remove(&Hit { t: 0.0, at: Vec3::ZERO, normal: Vec3::Y, structure: s.id, part: 1 }).expect("out of the middle"); assert_eq!(count(&w), total - 1); }
    all_solid(&w);
}

#[test]
fn what_is_set_on_the_land_sits_on_it() {
    let m = meadow();
    use PartId::*;
    for id in [Wall, Window, Door, Rail, Gate, Fence, Post, Lamp, Planter, Palm, Herbs, Flowers, Bench, Table, Chest, Bunk, Workbench, Brickwall, Ironrail, Barrel, Stove] {
        assert!(earthy(id));
        let mut w = Works::default();
        let g = set(&mut w, id, m, vec3(-2.2, 2.0, 0.4));
        assert!(g.grounded && g.structure.is_none(), "{id:?}");
        let s = &w.list[0];
        let gap = gap(s, &s.parts[0]);
        assert!((-0.02..=0.12).contains(&gap), "{id:?} is {gap} over the ground");
        // Another of it a little way off goes down too, in line with the first.
        let g = set(&mut w, id, m + vec3(0.4, 0.0, 3.1), vec3(-2.2, 2.0, 0.4));
        let s = w.list.iter().find(|s| g.structure.is_none_or(|id| s.id == id) && s.parts.iter().any(|p| p.cell == g.part.cell)).expect("it");
        assert!((s.yaw - w.list[0].yaw).abs() < 1e-4, "{id:?} not in line");
    }
    // Nothing that wants walls, a deck's edge or the sea goes on bare earth, and it says why.
    for id in [Roof, Awning, Vines, Cleat, Mussel, Wave] {
        let eye = m + vec3(-2.2, 2.0, 0.4);
        let g = Works::default().aim(eye, m - eye, slot(id), 0, &LAND, STILL, &[]).expect("a ghost");
        assert!(!g.refusal.is_empty(), "{id:?}");
        assert!(Works::default().place(&Ghost { refusal: "", ..g }, true).is_none(), "{id:?}");
    }
    // On a deck that stands on the land a thing sits on the deck's top: not in it, not over it, not on the ground under it.
    let mut w = Works::default();
    let deck = set(&mut w, Floor, m, vec3(-2.5, 2.2, 0.0));
    let top = deck.root.transform_point3(foot(deck.part.cell));
    assert!(top.y > LAND.height(top.x, top.z) && top.y < LAND.height(top.x, top.z) + 0.6);
    assert_eq!(w.top(top + Vec3::Y * 0.1, LAND.height(top.x, top.z)), top.y);
    for id in [Planter, Palm, Herbs, Bench, Table, Lamp, Post, Chest] {
        let mut w = w.clone();
        let g = set(&mut w, id, top, vec3(-2.2, 2.0, 0.3));
        assert_eq!((g.structure, g.part.cell), (Some(w.list[0].id), deck.part.cell), "{id:?}");
        let foot = g.root.transform_point3(foot(g.part.cell));
        assert!((foot.y - top.y).abs() < 1e-3, "{id:?} at {} on a deck at {}", foot.y, top.y);
    }
    for id in [Flowers, Fence, Rail, Wall] {
        let mut w = w.clone();
        let g = set(&mut w, id, top + vec3(0.6, 0.0, 0.0), vec3(-2.2, 2.0, 0.3));
        assert_eq!(g.structure, Some(w.list[0].id), "{id:?}");
        assert!((g.root.transform_point3(foot(g.part.cell)).y - top.y).abs() < 1e-3, "{id:?}");
    }
}

#[test]
fn building_on_the_land_clears_what_grew_there() {
    let mut land = Land::new(Arc::new(Atlas::new(7, SeaId::Blue)), vec![]);
    // Something that grows on dry ground.
    let mut found = None;
    'all: for k in 0..4000 { let (a, d) = (k as f32 * 2.4, (k as f32).sqrt() * 40.0); let (cx, cz) = (((a.cos() * d) / 64.0).floor() as i32, ((a.sin() * d) / 64.0).floor() as i32);
        for (n, p) in land.scatter(cx, cz).iter().enumerate() { if p.pos.y > 1.5 && land.normal(p.pos.x, p.pos.z).y > 0.97 { found = Some((cx, cz, n, p.pos)); break 'all; } } }
    let (cx, cz, n, at) = found.expect("growth");
    assert!(!land.gone(cx, cz, n));
    let mut w = Works::default();
    let eye = at + vec3(-2.5, 2.4, 0.0);
    let g = w.aim(eye, at - eye, slot(PartId::Floor), 0, &land, STILL, &[]).expect("a ghost");
    assert_eq!(g.refusal, "");
    w.place(&g, true).expect("placed");
    assert!(clear_growth(&mut land, &g) >= 1);
    assert!(land.gone(cx, cz, n), "the growth under the deck still stands");
    // And nothing is cleared for what floats.
    assert_eq!(clear_growth(&mut land, &Ghost { grounded: false, ..g }), 0);
}

#[test]
fn wood_burns_and_what_it_held_goes_with_it() {
    let mut w = Works::starter(vec3(1500.0, 0.0, 180.0), 0.2);
    assert!(wooden(PartId::Floor, 0) && !wooden(PartId::Floor, 2) && wooden(PartId::Fence, 0) && !wooden(PartId::Float, 0) && !wooden(PartId::Solar, 0) && wooden(PartId::Roof, 3) && !wooden(PartId::Roof, 0));
    let mid = w.list[0].root().transform_point3(Vec3::ZERO);
    let mut near = vec![(0, 0, Vec3::ZERO)];
    w.wooden_near(mid, 0.0, &mut near); assert!(near.is_empty());
    w.wooden_near(mid, 40.0, &mut near);
    let s = &w.list[0];
    assert_eq!(near.len(), s.parts.iter().filter(|p| wooden(p.id, p.style)).count());
    for &(of, n, at) in &near { let p = s.parts[n]; assert!(of == s.id && wooden(p.id, p.style) && (at - s.root().transform_point3(foot(p.cell))).length() < 2.2); }
    w.wooden_near(mid, 1.2, &mut near); assert!(!near.is_empty() && near.len() < 12 && near.iter().all(|n| n.2.distance(mid) <= 1.2));
    // A deck out from the raft with a table on it: the table goes with it, and nobody stands there any more.
    let c = IVec3::new(0, 0, -3);
    for id in [PartId::Floor, PartId::Table] { let s = &w.list[0]; let g = Ghost { structure: Some(1), root: s.root(), part: Part::new(slot(id), c, 0), refusal: "", grounded: false }; w.place(&g, true).expect("placed"); }
    let s = &w.list[0];
    let deck = s.find(c, FLOOR).expect("deck");
    let n = s.parts.len();
    let (what, at) = w.burn(1, deck).expect("burnt");
    assert!(what == PartId::Floor && (at - w.list[0].root().transform_point3(foot(c))).length() < 0.2);
    let s = &w.list[0];
    assert!(s.find(c, FLOOR).is_none() && s.find(c, 1).is_none(), "the table hangs in the air");
    assert!(s.parts.len() == n - 2 && s.ix().count == s.parts.len());
    assert!(w.floor(at + Vec3::Y * 0.5, 0.8).is_none() && w.undo().is_none());
    all_solid(&w);
    assert!(w.burn(1, 100_000).is_none() && w.burn(77, 0).is_none());
    // Burnt to the waterline: everything of wood goes, whatever the order, and nothing is left in a muddle.
    let mut rng = crate::math::Rng::new(5);
    for _ in 0..400 {
        w.wooden_near(mid, 60.0, &mut near);
        if near.is_empty() { break; }
        let (of, part, _) = *rng.pick(&near);
        let before: usize = w.list.iter().map(|s| s.parts.len()).sum();
        if w.burn(of, part).is_some() { assert!(w.list.iter().map(|s| s.parts.len()).sum::<usize>() < before); }
        for s in &w.list { assert!(!s.parts.is_empty() && s.ix().count == s.parts.len()); }
    }
    w.wooden_near(mid, 60.0, &mut near);
    assert!(near.is_empty(), "still of wood: {near:?}");
    all_solid(&w);
    // A fence on the earth burns; the last deck in the world does not.
    let m = meadow();
    let mut w = Works::default();
    let g = set(&mut w, PartId::Floor, m, vec3(-2.5, 2.2, 0.0));
    assert!(w.burn(w.list[0].id, 0).is_none());
    set(&mut w, PartId::Fence, m + vec3(4.0, 0.0, 0.0), vec3(-2.2, 2.0, 0.4));
    w.wooden_near(g.root.transform_point3(Vec3::ZERO), 30.0, &mut near);
    let fence = near.iter().find(|n| w.get(n.0).is_some_and(|s| s.parts[n.1].id == PartId::Fence)).copied().expect("the fence");
    assert_eq!(w.burn(fence.0, fence.1).map(|b| b.0), Some(PartId::Fence));
    assert!(w.list.iter().all(|s| s.parts.iter().all(|p| p.id != PartId::Fence)));
}
