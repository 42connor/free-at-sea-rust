use super::*;
use crate::{body::Mode, game::{Game, Save}, input::{Ask, Difficulty, Input, NewWorld}, ids::SeaId, progress};
use std::collections::HashSet;

fn game() -> Game { Game::new(NewWorld { seed: "making".into(), sea: SeaId::Isles, difficulty: Difficulty::Medium, name: "M".into(), look: 0, site: 0 }) }
fn run(g: &mut Game, seconds: f32) { for _ in 0..(seconds * 10.0) as u32 { g.tick(0.1, &Input::default()); } }
/// A smelter on the starter raft's open deck, with the player beside it.
fn with_smelter(g: &mut Game) -> Key {
    let cell = IVec3::new(0, 0, -1);
    g.works.list[0].parts.push(kit::Part::new(BarSlot { id: PartId::Smelter, style: 0, paint: 0 }, cell, 0));
    g.works.list[0].rev += 1;
    (g.works.list[0].id, cell.to_array())
}
/// What the world itself gives: lying about, dug, caught or picked.
const RAW: [Item; 14] = [Wood, Scrap, Stone, Shell, Kelp, Ore, Pearl, Gem, Fish, Fruit, Seed, Sand, Clay, Trash];

#[test]
fn the_book_is_sound() {
    assert!(BOOK.len() >= 60, "{} recipes", BOOK.len());
    let mut ids = HashSet::new();
    for r in BOOK {
        assert!(ids.insert(r.id), "{} twice", r.id);
        assert!(!r.name.is_empty() && !r.what.is_empty() && !r.cost().is_empty(), "{}", r.id);
        for t in [r.name, r.what] { assert!(!t.contains('!') && !t.contains('\u{2014}') && !t.ends_with('.'), "{t}"); }
        assert!(r.cost().iter().all(|b| b.1 > 0), "{}", r.id);
        match r.gain {
            Gain::Learn(id) => assert!(progress::node(id).is_some(), "{id} is not in the tree"),
            Gain::Item(i, n) => assert!(n > 0 && !r.bill.iter().any(|b| b.0 == i), "{}", r.id),
            Gain::Part(_) => assert!(r.bill.is_empty() && r.id.starts_with("part:")),
            Gain::Knack(k) => assert_eq!(k, r.id),
            Gain::Fuel(l) => assert!(l > 0.0),
        }
    }
    for k in Kind::ALL { assert!(BOOK.iter().any(|r| r.kind == k), "nothing under {}", k.name()); }
    for b in Bench::ALL { assert!(BOOK.iter().any(|r| r.bench == b)); }
    // Every knack the rules ask after can be made.
    for k in ["hammer", "sieve", "bucket", "rod", "crabpot", "toolbelt", "cloak", "ironknife", "ironshovel", "ironpick", "crowbar", "saw", "bellows", "firebox", "lantern", "compass", "handcart"] { assert!(BOOK.iter().any(|r| r.gain == Gain::Knack(k)), "{k}"); }
    for m in MELTS { assert!((m.gives.iter().map(|g| g.2).sum::<f32>() - 1.0).abs() < 1e-4 && m.take > 0 && m.secs > 0.0); }
}

/// Nothing costs what cannot exist: from what the world gives, through the smelter and the benches in the order they can
/// be built, everything in the book and every kind of thing there is can be had.
#[test]
fn everything_can_be_got() {
    let mut have: HashSet<Item> = RAW.into_iter().collect();
    let mut benches = vec![Bench::Hand];
    let mut smelter = false;
    let can = |have: &HashSet<Item>, bill: &[(Item, u16)]| bill.iter().all(|b| have.contains(&b.0));
    for _ in 0..12 {
        if !smelter && can(&have, &kit::cost(PartId::Smelter, 0)) { smelter = true; }
        if smelter { for m in MELTS { if have.contains(&m.from) { for g in m.gives { have.insert(g.0); } } } }
        for b in Bench::ALL { if let Some(p) = b.part() { if !benches.contains(&b) && can(&have, &kit::cost(p, 0)) && (p == PartId::Workbench || benches.contains(&Bench::Workbench)) { benches.push(b); } } }
        for r in BOOK { if let Gain::Item(i, _) = r.gain { if benches.contains(&r.bench) && can(&have, r.bill) { have.insert(i); } } }
    }
    assert!(smelter && benches.len() == 4, "{benches:?}");
    for i in Item::ALL.iter().filter(|i| i.n() <= Stew.n()) { assert!(have.contains(i), "{} cannot be had", i.name()); }
    for r in BOOK { assert!(can(&have, &r.cost()), "{}", r.id); }
    for p in [PartId::Smelter, PartId::Craftbench, PartId::Stove, PartId::Barrel, PartId::Signal, PartId::Brickwall, PartId::Ironrail] { for s in 0..kit::spec(p).styles.len() { assert!(can(&have, &kit::cost(p, s as u8)), "{p:?}"); } }
    // The first tools and the smelter are made of what lies about on the first day, with bare hands.
    for id in ["knife", "torch", "rope", "plank", "part:smelter"] { let r = recipe(id).unwrap(); assert_eq!(r.bench, Bench::Hand); assert!(r.cost().iter().all(|b| RAW.contains(&b.0) && b.1 <= 6), "{id}"); }
}

#[test]
fn smelting_conserves_and_is_the_same_every_time() {
    let run = |seed: u64| { let mut s = Smelter { at: (1, [0, 0, 0]), fuel: 400.0, queue: vec![(Scrap, 30), (Sand, 9), (Ore, 4)], ..Default::default() }; let mut done = 0; for _ in 0..4000 { if s.run(0.1, 1.0, seed).is_some() { done += 1; } } (s, done) };
    let (s, done) = run(7);
    assert_eq!(done, 3);
    let n = |i: Item| s.out.iter().find(|o| o.0 == i).map_or(0, |o| o.1);
    // 30 scrap make 30 of metal and plastic; 4 ore make 8; 9 sand make 4 panes and one grain comes back.
    assert_eq!(n(Iron) + n(Copper) + n(Plastic), 38);
    assert!(n(Iron) > n(Copper) && n(Copper) > n(Plastic) && n(Plastic) < 9, "{:?}", s.out);
    assert_eq!((n(Glass), n(Sand)), (4, 1));
    assert!(s.queue.is_empty() && !s.lit());
    // 300 + 32 + 56 seconds of work, and no more fire than that was spent.
    assert!((s.fuel - (400.0 - 388.0)).abs() < 0.5, "{}", s.fuel);
    assert_eq!(run(7).0.out, s.out);
    assert_ne!(run(8).0.out, s.out);
    // No fire, no work; and a big step does what small ones do.
    let mut cold = Smelter { queue: vec![(Clay, 3)], ..Default::default() }; cold.run(100.0, 1.0, 1); assert!(cold.out.is_empty() && cold.queue == vec![(Clay, 3)]);
    let mut big = Smelter { fuel: 20.0, queue: vec![(Clay, 3)], ..Default::default() }; big.run(1000.0, 1.0, 1); assert_eq!(big.out, vec![(Brick, 2)]); assert_eq!(big.queue, vec![(Clay, 1)]); assert!(big.fuel == 0.0 && big.part > 0.4);
    let mut odd = Smelter { fuel: f32::NAN, queue: vec![(Gem, 2)], ..Default::default() }; odd.run(f32::NAN, 1.0, 1); assert_eq!(odd.out, vec![(Gem, 2)]);
    // Nothing makes more than went in, but the ore, which is rich.
    for m in MELTS { for g in m.gives { assert!(g.1 <= m.take || m.from == Ore, "{:?}", m.from); } }
}

#[test]
fn a_smelter_is_loaded_burns_through_sleep_and_is_emptied() {
    let mut g = game(); run(&mut g, 1.0);
    let k = with_smelter(&mut g);
    for (i, n) in [(Sand, 20), (Wood, 12), (Scrap, 6)] { g.body.store.add(i, n); }
    g.ask(Ask::SmelterLoad(Sand, 20)); g.ask(Ask::SmelterLoad(Scrap, 6)); g.ask(Ask::SmelterLoad(Gem, 1)); g.ask(Ask::SmelterFuel(Wood, 8)); g.ask(Ask::SmelterFuel(Stone, 1));
    assert_eq!(g.make.smelters.len(), 1);
    assert_eq!((g.make.smelters[0].queue.clone(), g.make.smelters[0].fuel, g.body.store.get(Wood), g.body.store.get(Sand)), (vec![(Sand, 20), (Scrap, 6)], 240.0, 4, 0));
    run(&mut g, 2.0);
    assert!(g.make.lit(k) && g.works.list[0].parts.iter().any(|p| p.id == PartId::Smelter && p.style == 1), "it shows that it burns");
    assert!(g.lights().iter().any(|l| l.0.distance(g.body.pos) < 6.0 && (l.1 - 9.0).abs() < 0.01));
    let v = g.sheets().make; let sm = v.smelter.expect("the smelter at hand"); assert!(sm.lit && sm.left > 100.0 && sm.queue.len() == 2 && sm.loads.iter().any(|l| l.0 == Scrap && l.3.len() == 3));
    // Asleep, the night goes by thirty times as fast, and the fire with it.
    g.clock.at = 0.8; g.body.mode = Mode::Asleep;
    let (before, mut slept, mut woke) = (g.make.smelters[0].fuel, 0.0, false);
    for _ in 0..3000 { g.tick(0.1, &Input::default()); slept += 0.1; if g.body.mode != Mode::Asleep { woke = true; break; } }
    assert!(woke);
    let burnt = before - g.make.smelters[0].fuel; assert!(burnt > slept * 10.0 || g.make.smelters[0].queue.is_empty(), "{burnt} in {slept}");
    run(&mut g, 150.0);
    let s = &g.make.smelters[0];
    assert!(s.queue.is_empty() && !s.lit(), "{s:?}");
    assert_eq!(s.out.iter().find(|o| o.0 == Glass).map(|o| o.1), Some(10));
    assert_eq!(s.out.iter().filter(|o| o.0 != Glass).map(|o| o.1).sum::<u16>(), 6);
    assert!(g.works.list[0].parts.iter().any(|p| p.id == PartId::Smelter && p.style == 0));
    // It is kept by a save, and what it made waits in it.
    let mut back = Game::load(g.save()); assert_eq!(back.make.smelters, g.make.smelters);
    back.ask(Ask::SmelterTake); assert!(back.make.smelters[0].out.is_empty()); assert_eq!(back.body.bag.get(Glass) + back.body.store.get(Glass), 10);
    // Taken down with a load in it, the load is in the store.
    let at = g.works.list[0].parts.iter().position(|p| p.id == PartId::Smelter).unwrap(); g.works.list[0].parts.remove(at);
    run(&mut g, 0.3); assert!(g.make.smelters.is_empty() && g.body.store.get(Glass) == 10);
}

#[test]
fn things_are_made_at_the_bench_they_need() {
    let mut g = game(); run(&mut g, 0.5);
    for (i, n) in [(Kelp, 12), (Wood, 6), (Shell, 2), (Iron, 9), (Plank, 9), (Rope, 3), (Stone, 6), (Sand, 4)] { g.body.store.add(i, n); }
    // By hand: rope, planks and the knife.
    g.ask(Ask::Craft("rope".into(), 5)); assert_eq!((g.body.bag.get(Rope) + g.body.store.get(Rope), g.body.store.get(Kelp)), (8, 2));
    g.ask(Ask::Craft("knife".into(), 5)); assert!(g.progress.knows("knife")); assert_eq!(g.body.store.get(Shell), 0);
    let wood = g.body.store.get(Wood); g.ask(Ask::Craft("knife".into(), 1)); assert_eq!(g.body.store.get(Wood), wood, "made once");
    // The starter raft has the workbench; the crafting table has to be built.
    let v = g.sheets().make; assert_eq!(v.benches, [true, true, false, false]);
    let row = |v: &MakeView, id: &str| v.rows.iter().find(|r| r.recipe.id == id).unwrap().clone();
    assert_eq!((row(&v, "crowbar").state, row(&v, "crowbar").why.as_str()), (MakeState::NoBench, "Needs a crafting table"));
    assert_eq!(row(&v, "knife").state, MakeState::Made);
    assert_eq!((row(&v, "sieve").state, row(&v, "sieve").why.as_str()), (MakeState::Short, "1 more cloth"));
    g.ask(Ask::Craft("crowbar".into(), 1)); assert!(!g.make.has("crowbar") && g.body.store.get(Iron) == 9);
    // The table goes in the hand from the book, and is paid for when it is set down.
    g.ask(Ask::Craft("part:craftbench".into(), 1)); assert_eq!(g.hand_part().map(|b| b.id), Some(PartId::Craftbench)); assert_eq!(g.body.store.get(Iron), 9);
    g.works.list[0].parts.push(kit::Part::new(BarSlot { id: PartId::Craftbench, style: 0, paint: 0 }, IVec3::new(-1, 0, -1), 0)); g.works.list[0].rev += 1;
    assert_eq!(g.sheets().make.benches, [true, true, true, false]);
    g.ask(Ask::Craft("crowbar".into(), 1)); g.ask(Ask::Craft("ironshovel".into(), 1)); g.ask(Ask::Craft("toolbelt".into(), 1));
    assert!(g.make.has("crowbar") && g.make.has("ironshovel") && !g.make.has("toolbelt")); assert_eq!(g.body.store.get(Iron), 4);
    assert_eq!((g.make.toil(FindKind::Drum), g.make.haste(Tool::Shovel), g.make.haste(Tool::Pick)), (0.5, 1.4, 1.0));
    let carry = g.body.fit.carry; g.body.store.add(Cloth, 2); g.ask(Ask::Craft("toolbelt".into(), 1)); run(&mut g, 0.2); assert_eq!(g.body.fit.carry, carry + 6);
    // Kept by a save.
    let back = Game::load(g.save()); assert!(back.make.has("crowbar") && back.body.fit.carry == carry + 6);
    // Far from home with a full bag, nothing is paid for and lost.
    let mut far = game(); far.body.pos += Vec3::X * 400.0; far.body.bag.add(Kelp, far.body.fit.carry as u16); let all = far.body.bag.total();
    far.ask(Ask::Craft("plank".into(), 1)); assert_eq!(far.body.bag.total(), all);
    far.ask(Ask::Craft("rope".into(), 1)); assert_eq!((far.body.bag.get(Rope), far.body.bag.total()), (1, all - 1));
}

#[test]
fn digging_gives_sand_and_clay_and_food_is_chosen_well() {
    let m = Making { knacks: vec!["bucket".into()], ..Default::default() };
    let mut rng = Rng::new(3);
    let plain = Making::default();
    assert!(plain.dug(Ground::Sand, 0, &mut rng).iter().any(|g| g.0 == Sand && g.1 >= 1));
    assert!(m.dug(Ground::Clay, 0, &mut rng).iter().any(|g| g.0 == Clay && g.1 >= 2));
    assert!(plain.dug(Ground::Mud, 0, &mut rng).iter().any(|g| g.0 == Clay));
    assert!(plain.dug(Ground::Stone, 1, &mut rng).is_empty());
    let mut bag = Stock::default(); assert_eq!(Making::meal(&bag, 10.0, 1.0), None);
    bag.add(Fish, 1); bag.add(Stew, 1); bag.add(Fruit, 1);
    assert_eq!(Making::meal(&bag, 10.0, 1.0), Some(Stew));
    assert_eq!(Making::meal(&bag, 80.0, 1.0), Some(Fish));
    assert_eq!(Making::meal(&bag, 90.0, 1.0), Some(Fruit));
    assert!(CookedFish.food() > Fish.food() * 1.5 && Stew.food() > CookedFish.food());
}

/// A world saved before there was any of this: a bag of eleven kinds and no word of making.
#[test]
fn an_old_save_still_loads() {
    let mut g = game(); run(&mut g, 0.5);
    g.body.bag.add(Wood, 3); g.body.store.add(Seed, 7); g.body.store.add(Pearl, 2);
    let mut v = serde_json::to_value(g.save()).unwrap();
    let old = |v: &mut serde_json::Value, path: &[&str]| { let mut at = v; for p in path { at = at.get_mut(*p).unwrap(); } let n = at.get_mut("n").unwrap().as_array_mut().unwrap(); assert_eq!(n.len(), Item::COUNT); n.truncate(11); };
    old(&mut v, &["body", "bag"]); old(&mut v, &["body", "store"]);
    assert!(v.as_object_mut().unwrap().remove("make").is_some());
    let s: Save = serde_json::from_value(v).expect("the old shape reads");
    let back = Game::load(s);
    assert_eq!((back.body.bag.get(Wood), back.body.store.get(Seed), back.body.store.get(Pearl), back.body.store.get(Iron)), (3, 7, 2, 0));
    assert!(back.make.smelters.is_empty() && back.make.knacks.is_empty());
    // A bag written by a later game with more kinds reads too, without the rest.
    let long: Stock = serde_json::from_str(&format!("{{\"n\":[{}]}}", vec!["2"; Item::COUNT + 5].join(","))).unwrap(); assert_eq!(long.total(), 2 * Item::COUNT as u32);
    let none: Stock = serde_json::from_str("{\"n\":[]}").unwrap(); assert_eq!(none, Stock::default());
}
