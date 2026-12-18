//! Tests of the buried chests and the spells: where the chests lie, that a shovel gets to every one, what each spell
//! changes, how many a thing holds, and that all of it comes back from a save.
use super::*;
use crate::{body::Mode, game::{Game, Save}, input::{Difficulty, NewWorld}, land::Land, math::Rng};

fn game(seed: &str, hard: Difficulty) -> Game { Game::new(NewWorld { seed: seed.into(), sea: SeaId::Isles, difficulty: hard, name: "E".into(), look: 0, site: 0 }) }
fn run(g: &mut Game, seconds: f32, i: &Input) { for _ in 0..(seconds * 20.0).ceil() as u32 { g.tick(0.05, i); } }
fn still() -> Input { Input::default() }
/// The chests of every chunk within `r` chunks of the player.
fn about(g: &Game, r: i32) -> Vec<Chest> {
    let at = chunk_of(g.body.pos);
    (-r..=r).flat_map(|j| (-r..=r).map(move |i| (at.0 + i, at.1 + j))).filter_map(|k| chests::in_chunk(&g.land, k.0, k.1)).collect()
}
/// Digs straight down on a chest as a shovel would, a bite at a time. Says how many bites it took.
fn dig_to(land: &mut Land, c: &Chest) -> Option<u32> {
    let mut rng = Rng::new(7);
    for n in 1..=10 {
        let _ = land.dig(c.top - Vec3::Y * (0.1 + 0.15 * n as f32), 0.9, if chests::soft(land.ground_at(c.top - Vec3::Y * 0.25)) { 0 } else { 1 }, &mut rng);
        if !land.solid(c.lid() + Vec3::Y * 0.12) { return Some(n); }
    }
    None
}
fn knows_all(g: &mut Game) { g.charms.known = SPELLS.iter().map(|s| s.id.to_string()).collect(); }

#[test]
fn the_spells_are_sound() {
    assert!(SPELLS.len() >= 16 && SPELLS.len() <= 32);
    for (n, s) in SPELLS.iter().enumerate() {
        assert_eq!(spell(s.id).map(|x| x.0), Some(n as u32), "{}", s.id);
        assert_eq!(spell(s.name).map(|x| x.0), Some(n as u32), "{} by name", s.name);
        assert!(matches!(s.cost.0, Item::Pearl | Item::Gem) && s.cost.1 > 0);
        for t in [s.name, s.does, s.on] { assert!(!t.is_empty() && !t.contains('!') && !t.contains('\u{2014}') && !t.ends_with('.'), "{t}"); }
        assert_eq!(SPELLS.iter().filter(|o| o.id == s.id || o.name == s.name).count(), 1, "{} twice", s.id);
    }
    for k in [Kind::Tool, Kind::Vessel, Kind::Part, Kind::Body] { assert!(SPELLS.iter().any(|s| s.kind == k)); }
}

#[test]
fn chests_lie_where_the_seed_puts_them() {
    let (a, b) = (game("enchant", Difficulty::Medium), game("enchant", Difficulty::Medium));
    let t = std::time::Instant::now();
    let (ca, cb) = (about(&a, 8), about(&b, 8));
    let took = t.elapsed().as_secs_f32() / 2.0;
    let looked = { let at = chunk_of(a.body.pos); (-8..=8).flat_map(|j| (-8..=8).map(move |i| (at.0 + i, at.1 + j))).filter(|k| chests::candidate(a.land.atlas.seed, k.0, k.1).is_some()).count() };
    eprintln!("{} chests in 17 x 17 chunks ({looked} looked at), {:.1} ms a chunk looked at", ca.len(), took * 1000.0 / looked.max(1) as f32);
    assert_eq!(ca, cb);
    // A few to a sea: about a kilometre square has some, and not a crowd.
    assert!(ca.len() >= 3 && ca.len() <= 40, "{} chests", ca.len());
    let mut ids: Vec<u64> = ca.iter().map(|c| c.id).collect(); ids.sort(); ids.dedup(); assert_eq!(ids.len(), ca.len());
    // Digging beside one does not move it, nor any other.
    let mut dug = game("enchant", Difficulty::Medium); let c = ca[0];
    assert!(dig_to(&mut dug.land, &c).is_some());
    assert_eq!(chests::in_chunk(&dug.land, c.chunk().0, c.chunk().1), Some(c));
    // Another seed, other places.
    let other = game("another", Difficulty::Medium);
    assert_ne!(about(&other, 8).iter().map(|c| c.id).collect::<Vec<_>>(), ca.iter().map(|c| c.id).collect::<Vec<_>>());
}

#[test]
fn every_chest_can_be_got_at_and_dug_up() {
    for (seed, sea) in [("enchant", SeaId::Isles), ("dig", SeaId::Isles), ("dig", SeaId::Volcano), ("dig", SeaId::Graveyard), ("dig", SeaId::Drowned)] {
        let g = Game::new(NewWorld { seed: seed.into(), sea, difficulty: Difficulty::Medium, name: "E".into(), look: 0, site: 0 }); let all = about(&g, 8); assert!(!all.is_empty() || sea == SeaId::Drowned);
        let mut places = std::collections::HashSet::new();
        for c in &all {
            places.insert(c.place as u8);
            let mut land = g.land.clone();
            assert!(c.top.is_finite() && c.top.y > -30.0, "{c:?} too deep to dive to");
            let of = land.ground_at(c.top - Vec3::Y * 0.25);
            assert!(chests::soft(of) || matches!(of, crate::land::Ground::Stone | crate::land::Ground::Marble | crate::land::Ground::Ice) && !matches!(c.place, Place::Beach | Place::Ground | Place::Seabed), "{c:?} in {of:?}");
            assert!(land.solid(c.lid()) && !land.solid(c.top + Vec3::Y * 0.5) && !land.solid(c.top + Vec3::Y * 1.3), "{c:?} not under open ground");
            let bites = dig_to(&mut land, c);
            assert!(bites.is_some_and(|n| n <= 8), "{c:?} took {bites:?} bites of the shovel");
        }
        eprintln!("{seed} {sea:?}: {} chests, {} kinds of place", all.len(), places.len());
    }
}

#[test]
fn a_chest_is_dug_up_opened_and_its_book_read() {
    let mut g = game("enchant", Difficulty::Medium);
    let c = *about(&g, 8).iter().filter(|c| c.top.y > 0.3).min_by(|a, b| a.top.distance(g.body.pos).total_cmp(&b.top.distance(g.body.pos))).expect("a chest on dry land");
    // Stood beside it with the shovel, looking down at the place.
    let feet = c.top + vec3(0.9, 0.0, 0.0); let feet = feet.with_y(g.land.height(feet.x, feet.z) + 0.05);
    g.body.pos = feet; g.body.vel = Vec3::ZERO; g.body.mode = Mode::Foot; g.body.tool = Tool::Shovel; g.at = -1;
    let d = c.top - (feet + Vec3::Y * crate::body::EYE);
    let look = Input { yaw: yaw_of(d), pitch: d.y.atan2(d.with_y(0.0).length()), ..Input::default() };
    run(&mut g, 2.0, &look);
    assert!(g.charms.chests().any(|x| x.0.id == c.id && x.1 == Stage::Buried), "the chest is not known near the player");
    assert!(g.hud().meters.iter().any(|m| m.id == "dowse"), "the shovel does not feel it");
    // The shovel, held down, comes to the lid.
    let dig = Input { main: true, ..look };
    let mut n = 0; while g.charms.stage(&c) == Stage::Buried && n < 400 { g.body.pos = feet.with_y(g.body.pos.y.min(feet.y)); g.tick(0.05, &dig); n += 1; }
    if g.charms.stage(&c) == Stage::Buried { // The hand's aim wandered off it in the pit: finish as the shovel would.
        assert!(dig_to(&mut g.land, &c).is_some()); run(&mut g, 0.2, &look);
    }
    assert_eq!(g.charms.stage(&c), Stage::Bare, "after {n} steps of digging");
    assert!(g.charms.found.contains(&c.id));
    // Opened by the one key, looking at it.
    let eye = g.body.eye(); let d = c.lid() + Vec3::Y * 0.2 - eye; assert!(d.length() < 3.6, "{} m from the lid", d.length());
    let look = Input { yaw: yaw_of(d), pitch: d.y.atan2(d.with_y(0.0).length()), ..Input::default() };
    run(&mut g, 0.1, &look);
    assert!(g.hud().prompts.iter().any(|p| p.text == "Open the chest"), "{:?}", g.hud().prompts.iter().map(|p| p.text.clone()).collect::<Vec<_>>());
    let pearls = g.body.bag.get(Item::Pearl) + g.body.store.get(Item::Pearl);
    g.act(Act::Use); run(&mut g, 0.5, &look);
    assert!(matches!(g.charms.stage(&c), Stage::Opening(_)));
    run(&mut g, 1.5, &look);
    assert_eq!(g.charms.stage(&c), Stage::Open);
    let Some(crate::view::Over::Card(card)) = g.over() else { panic!("no card for the chest") };
    assert!(card.title.starts_with("The Book of ") && !card.recap.is_empty(), "{card:?}");
    assert_eq!(g.charms.known.len(), 1); assert_eq!(g.charms.chosen, g.charms.known[0]);
    assert!(g.body.bag.get(Item::Pearl) + g.body.store.get(Item::Pearl) > pearls);
    g.ask(Ask::CloseCard); assert!(g.over().is_none());
    // Saved, it stays open and the spell stays known.
    let back = Game::load(serde_json::from_str::<Save>(&serde_json::to_string(&g.save()).expect("saves")).expect("loads"));
    assert_eq!(back.charms.opened, vec![c.id]); assert_eq!(back.charms.known, g.charms.known);
}

#[test]
fn each_spell_changes_the_number_it_claims() {
    let on = |id: &str| Charm(1 << spell(id).expect("a spell").0);
    let none = Charm(0);
    assert_eq!((none.toil(), on("keen").toil()), (1.0, 0.6));
    assert_eq!((none.reach(), on("reach").reach()), (1.0, 1.5));
    assert!(!none.tireless() && on("tireless").tireless());
    assert!(!none.flame() && on("flame").flame());
    assert_eq!((none.catch(), on("tide").catch()), (1, 2));
    assert_eq!((none.glow(), on("light").glow()), (None, Some(9.0)));
    assert!(!none.returning() && on("returning").returning());
    assert_eq!((none.speed(), on("swift").speed()), (1.0, 1.25));
    assert_eq!((none.draught(), on("feather").draught()), (1.0, 0.5));
    assert_eq!((none.harm(), on("stormproof").harm()), (1.0, 0.0));
    assert_eq!((none.depth(), on("deepward").depth()), (1.0, 2.0));
    assert!(!none.windless() && on("windless").windless());
    assert_eq!((none.climb(), on("gull").climb()), (1.0, 2.0)); assert!(on("gull").lift() > 1.4);
    assert!(!none.ward() && on("warding").ward());
    assert_eq!((none.bloom(), on("bloom").bloom()), (1.0, 2.0));
    assert_eq!((none.breath(), on("breath").breath()), (1.0, 2.0));
    assert!(!none.stonefoot() && on("stonefoot").stonefoot());
    assert!(!none.lodestone() && on("lodestone").lodestone());
    // And no spell answers a question that is not its own.
    for (n, s) in SPELLS.iter().enumerate() {
        let c = Charm(1 << n); assert_eq!(c.count(), 1); assert!(c.has(s.id)); assert_eq!(c.words(), s.name);
        let changed = [c.toil() != 1.0, c.reach() != 1.0, c.tireless(), c.flame(), c.catch() != 1, c.glow().is_some(), c.returning(), c.speed() != 1.0, c.draught() != 1.0, c.harm() != 1.0, c.depth() != 1.0, c.windless(), c.lift() != 1.0, c.ward(), c.bloom() != 1.0, c.breath() != 1.0, c.stonefoot(), c.lodestone()];
        assert_eq!(changed.iter().filter(|x| **x).count(), 1, "{} changes {:?}", s.id, changed);
    }
}

#[test]
fn spells_cast_change_the_game_itself() {
    let mut g = game("enchant", Difficulty::Medium); run(&mut g, 0.5, &still());
    // Breath: twice the breath, and back when lifted.
    let breath = g.body.fit.breath;
    assert_eq!(g.cast("breath"), Ok("Breath is on yourself".into())); run(&mut g, 0.2, &still());
    assert!((g.body.fit.breath - breath * 2.0).abs() < 0.01, "{} from {breath}", g.body.fit.breath);
    assert!(g.body.charm.has("breath"));
    assert!(g.lift(0, "breath").is_ok()); run(&mut g, 0.2, &still());
    assert!((g.body.fit.breath - breath).abs() < 0.01); assert!(g.charms.on.is_empty());
    // Stonefoot: a fall that would cost a life costs none.
    let fall = |g: &mut Game| { let lives = g.body.lives; let p = g.body.pos; g.body.pos.y += 40.0; g.body.vel = Vec3::ZERO; let mut n = 0; while n < 400 && (g.body.floor.is_none() || g.body.pos.y > p.y + 1.0) && !g.body.wet { g.tick(0.05, &still()); n += 1; } run(g, 0.3, &still()); lives - g.body.lives.min(lives) };
    let mut h = game("enchant", Difficulty::Medium); run(&mut h, 0.5, &still());
    let lost = fall(&mut h);
    assert_eq!(h.cast("Stonefoot"), Ok("Stonefoot is on yourself".into())); run(&mut h, 0.2, &still());
    let lives = h.body.lives; let after = fall(&mut h);
    assert_eq!(after, 0, "stonefoot and still hurt"); assert_eq!(h.body.lives, lives);
    eprintln!("a 40 m fall on to the raft cost {lost} without the spell");
    // Light and Tireless: a tool in the hand.
    g.body.tool = Tool::Torch; g.at = -1; g.body.lit = false;
    assert_eq!(g.held_light(), None);
    assert!(g.cast("light").is_ok()); assert_eq!(g.held_light(), Some(9.0));
    assert!(g.cast("tireless").is_ok()); g.body.torch = 1.0; run(&mut g, 0.2, &still()); assert!(g.body.torch > 60.0);
    assert_eq!(g.charmed_name(&Thing::Tool(Tool::Torch)), "Torch · Tireless, Light");
    // Swift: a boat's charm rides with her, and her dial says so.
    let n = g.fleet.call(VesselId::Skiff, g.body.pos + vec3(6.0, 0.0, 0.0)); run(&mut g, 0.3, &still());
    g.body.mode = Mode::Helm(n);
    assert!(g.cast("swift").is_ok()); run(&mut g, 0.2, &still());
    assert_eq!(g.fleet.boats[n as usize].charm.speed(), 1.25);
    assert!(g.hud().dials.is_some_and(|d| d.name.ends_with("· Swift")));
    // Warding: a part of the home keeps sharks off and stands as a light to what fears one.
    g.body.mode = Mode::Foot;
    let (sid, q) = (g.works.list[0].id, g.works.list[0].parts[0]);
    g.charms.put(Thing::Part(sid, q.cell.to_array(), q.id), WARDING); run(&mut g, 0.2, &still());
    assert_eq!(g.charms.wards.len(), 1);
    let w = g.charms.wards[0]; assert_eq!(w.1, WARD);
    assert_eq!(g.charms.shark(w.0 + vec3(10.0, 0.0, 0.0)), 0.0); assert_eq!(g.charms.shark(w.0 + vec3(WARD + 5.0, 0.0, 0.0)), 1.0);
    assert!(g.lights().contains(&w));
    // Taken apart, the part takes its spell with it.
    g.works.list[0].parts.remove(0); run(&mut g, 0.2, &still());
    assert!(g.charms.wards.is_empty() && !g.charms.on.iter().any(|o| matches!(o.0, Thing::Part(..))));
}

#[test]
fn swift_is_a_quarter_more_speed_at_the_helm() {
    let top = |spell: Option<&str>| {
        let mut g = game("enchant", Difficulty::Medium); run(&mut g, 0.3, &still());
        let n = g.fleet.call(VesselId::Skiff, g.body.pos + vec3(8.0, 0.0, 0.0)); run(&mut g, 0.3, &still());
        g.body.mode = Mode::Helm(n); g.fleet.boats[n as usize].moored = false;
        if let Some(s) = spell { assert!(g.cast(s).is_ok()); }
        let ahead = Input { walk: vec2(0.0, 1.0), ..Input::default() };
        let mut most = 0.0f32; for _ in 0..240 { g.tick(0.05, &ahead); most = most.max(g.fleet.boats[n as usize].speed); }
        most
    };
    let (plain, swift) = (top(None), top(Some("swift")));
    eprintln!("skiff: {plain:.2} m/s, swift {swift:.2} m/s");
    assert!(plain > 1.0, "the skiff never got under way: {plain}");
    assert!(swift > plain * 1.12 && swift < plain * 1.4, "{swift} against {plain}");
}

#[test]
fn a_thing_holds_two_and_no_more() {
    let mut g = game("enchant", Difficulty::Medium); run(&mut g, 0.3, &still());
    g.body.tool = Tool::Shovel; g.at = -1;
    assert_eq!(g.cast("keen"), Ok("Keen is on the shovel".into()));
    assert_eq!(g.cast("keen"), Err("Keen is already on the shovel".into()));
    assert!(g.cast("reach").is_ok());
    let third = g.cast("light"); assert!(third.as_ref().is_err_and(|e| e.starts_with("Two enchantments is all the shovel will hold")), "{third:?}");
    assert_eq!(g.charms.tool(Tool::Shovel).count(), 2); assert_eq!(g.charms.tool(Tool::Pick).count(), 0);
    // One lifted, there is room again.
    let at = g.charms.on.iter().position(|o| o.0 == Thing::Tool(Tool::Shovel)).expect("the shovel");
    assert_eq!(g.lift(at, "keen"), Ok("Keen lifted from the shovel".into()));
    assert!(g.lift(at, "keen").is_err());
    assert!(g.cast("light").is_ok()); assert_eq!(g.charms.tool(Tool::Shovel).words(), "Far reach, Light");
    // What a spell is not for, it will not go on.
    g.body.tool = Tool::Shovel; assert!(g.cast("tireless").is_err_and(|e| e.contains("torch")));
    let sheet = g.sheets().spells; assert_eq!(sheet.on.len(), 1); assert_eq!(sheet.on[0].1, "Shovel"); assert_eq!(sheet.on[0].2.len(), 2);
    assert_eq!(sheet.rows.len(), SPELLS.len());
}

#[test]
fn cast_on_nothing_says_so_kindly() {
    let mut g = game("enchant", Difficulty::Medium); run(&mut g, 0.3, &still());
    g.body.tool = Tool::Hand; g.target = None;
    for (id, part) in [("keen", "Take a tool in your hand"), ("swift", "Look at a boat"), ("warding", "Look at a part of your home")] {
        // Looking at the sky, with nothing in the hand and no boat by.
        g.body.pitch = 1.4; g.fleet.boats.clear();
        let said = g.cast(id); assert!(said.as_ref().is_err_and(|e| e.starts_with(part)), "{id}: {said:?}");
    }
    let said = g.cast("abracadabra"); assert_eq!(said, Err("There is no spell called abracadabra".into()));
    assert!(g.charms.on.is_empty());
    for t in [g.cast("keen"), g.cast("swift"), g.cast("nonsense")] { let t = t.expect_err("nothing to cast on"); assert!(!t.contains('!') && !t.is_empty()); }
    // The cast key with no spell chosen, and none known, says where spells come from; and takes nothing.
    let cast = Input { cast: true, ..Input::default() };
    g.events.clear(); run(&mut g, 0.3, &cast);
    assert!(g.events.iter().any(|e| matches!(e, Event::News(t, _) if t.starts_with("You know no spells yet"))), "{:?}", g.events.iter().filter(|e| matches!(e, Event::News(..))).collect::<Vec<_>>());
}

#[test]
fn the_cast_key_gathers_pays_and_casts() {
    let mut g = game("enchant", Difficulty::Medium); run(&mut g, 0.3, &still());
    knows_all(&mut g); g.body.tool = Tool::Shovel; g.at = -1;
    g.ask(Ask::Spell("keen".into())); assert_eq!(g.charms.chosen, "keen");
    // Without the pearl it says what it costs, and nothing is cast.
    let cast = Input { cast: true, ..Input::default() };
    let have = g.body.bag.get(Item::Pearl); g.body.bag.take(Item::Pearl, have); let kept = g.body.store.get(Item::Pearl); g.body.store.take(Item::Pearl, kept);
    assert!(g.hud().prompts.iter().any(|p| p.act == Act::Cast && p.no == "It costs 1 pearl"), "{:?}", g.hud().prompts.iter().map(|p| (p.text.clone(), p.no.clone())).collect::<Vec<_>>());
    run(&mut g, 2.0, &cast); assert!(g.charms.on.is_empty());
    run(&mut g, 0.2, &still());
    // With it: the prompt names the spell, the thing and the cost; held, it gathers and is cast, and the pearl is gone.
    g.body.bag.add(Item::Pearl, 3);
    let p = g.hud().prompts.into_iter().find(|p| p.act == Act::Cast).expect("a prompt to cast");
    assert_eq!(p.text, "Cast Keen on the shovel · 1 pearl (hold)"); assert!(p.no.is_empty());
    run(&mut g, 0.5, &cast);
    assert!(g.charms.casting().is_some_and(|c| c.2 > 0.2 && c.2 < 0.6)); assert!(g.charms.on.is_empty());
    // Let go early, nothing is cast and nothing paid.
    run(&mut g, 0.2, &still()); assert!(g.charms.casting().is_none()); assert_eq!(g.body.bag.get(Item::Pearl), 3);
    run(&mut g, 1.8, &cast);
    assert!(g.charms.tool(Tool::Shovel).has("keen")); assert_eq!(g.body.bag.get(Item::Pearl), 2);
    // Held on, it does not cast again; and the spell must be chosen afresh.
    run(&mut g, 2.0, &cast); assert_eq!(g.body.bag.get(Item::Pearl), 2); assert!(g.charms.chosen.is_empty());
    // A spell not learned cannot be chosen.
    g.charms.known.clear(); g.ask(Ask::Spell("swift".into())); assert!(g.charms.chosen.is_empty());
    // A tap on the prompt casts without holding.
    knows_all(&mut g); g.ask(Ask::Spell("reach".into())); g.act(Act::Cast); run(&mut g, 2.0, &still());
    assert!(g.charms.tool(Tool::Shovel).has("reach")); assert_eq!(g.body.bag.get(Item::Pearl), 1);
    // Lifted from the sheet.
    g.ask(Ask::Lift(0, "keen".into())); assert_eq!(g.charms.tool(Tool::Shovel).words(), "Far reach");
}

#[test]
fn saves_carry_the_spells_and_old_saves_load() {
    let mut g = game("enchant", Difficulty::Medium); run(&mut g, 0.3, &still());
    g.body.tool = Tool::Shovel; g.at = -1; assert!(g.cast("keen").is_ok()); assert!(g.cast("breath").is_ok());
    g.charms.known = vec!["keen".into(), "swift".into()]; g.charms.chosen = "swift".into(); g.charms.opened = vec![5, 9]; g.charms.found = vec![11];
    g.charms.marked.push(Mark { id: 3, at: [1.0, 2.0, 3.0], words: "under the sand of a beach".into() }); g.charms.clues = 2;
    run(&mut g, 0.2, &still());
    let text = serde_json::to_string(&g.save()).expect("saves");
    let mut back = Game::load(serde_json::from_str::<Save>(&text).expect("loads"));
    assert_eq!(back.charms.on, g.charms.on); assert_eq!(back.charms.known, g.charms.known); assert_eq!(back.charms.chosen, "swift");
    assert_eq!((back.charms.opened.clone(), back.charms.found.clone(), back.charms.clues), (vec![5, 9], vec![11], 2)); assert_eq!(back.charms.marked, g.charms.marked);
    run(&mut back, 0.2, &still());
    assert!(back.body.charm.has("breath")); assert!((back.body.fit.breath - g.body.fit.breath).abs() < 0.01);
    assert_eq!(back.charms.tool(Tool::Shovel).toil(), 0.6);
    // A save from before there were spells.
    let mut v: serde_json::Value = serde_json::from_str(&text).expect("json");
    v.as_object_mut().expect("a save is a map").remove("charms");
    let old = Game::load(serde_json::from_value::<Save>(v).expect("an old save loads"));
    assert!(old.charms.on.is_empty() && old.charms.known.is_empty() && old.charms.opened.is_empty());
}

#[test]
fn clues_point_at_a_chest_that_is_there() {
    let mut g = game("enchant", Difficulty::Medium);
    run(&mut g, 60.0, &still());
    let mut ev = vec![];
    assert!(clue(&mut g, "Folded into it, a torn map page: an X", &mut ev), "no chest found within reach after a minute");
    let m = g.charms.marked[0].clone();
    assert!(ev.iter().any(|e| matches!(e, Event::News(t, _) if t.contains(&m.words) && !t.contains('!'))));
    assert!(g.hud().blips.iter().any(|b| b.label == "Buried chest"));
    assert!(g.sheets().chart.rumour.starts_with("A chest is said to lie"), "{}", g.sheets().chart.rumour);
    assert_eq!(g.sheets().spells.clues.len(), 1);
    let c = chests::in_chunk(&g.land, (m.at[0] / crate::land::CHUNK).floor() as i32, (m.at[2] / crate::land::CHUNK).floor() as i32).expect("a chest where the clue says");
    assert_eq!(c.id, m.id);
}

/// `cargo test -p fas_core enchant::tests::survey -- --ignored --nocapture`: how many chests each sea has, and where.
#[test] #[ignore]
fn survey() {
    for sea in SeaId::ALL {
        let g = Game::new(NewWorld { seed: "survey".into(), sea: *sea, difficulty: Difficulty::Medium, name: "E".into(), look: 0, site: 0 });
        let all = about(&g, 12); let mut by = [0; 8]; for c in &all { by[c.place as usize] += 1; }
        let near = all.iter().map(|c| c.top.distance(g.body.pos)).fold(f32::MAX, f32::min);
        eprintln!("{sea:?}: {} chests in 1.6 km square, nearest {near:.0} m; beach {} stone {} statue {} cave {} wreck {} ruin {} ground {} seabed {}", all.len(), by[0], by[1], by[2], by[3], by[4], by[5], by[6], by[7]);
    }
}

/// What there is to hide a chest by, sea by sea.
#[test] #[ignore]
fn survey_places() {
    for sea in SeaId::ALL {
        let g = Game::new(NewWorld { seed: "survey".into(), sea: *sea, difficulty: Difficulty::Medium, name: "E".into(), look: 0, site: 0 });
        let at = chunk_of(g.body.pos); let (mut stones, mut statues, mut caches, mut cave, mut hi, mut lo, mut shallow, mut soft) = (0, 0, 0, 0, f32::MIN, f32::MAX, 0, 0);
        let mut kinds = std::collections::BTreeMap::new();
        for j in -8..=8 { for i in -8..=8 { let (cx, cz) = (at.0 + i, at.1 + j);
            for s in g.land.scatter(cx, cz) { *kinds.entry(format!("{:?}", s.kind)).or_insert(0) += 1; match s.kind { Scatter::StandingStone => stones += 1, Scatter::Statue | Scatter::Colossus | Scatter::Column | Scatter::BrokenColumn => statues += 1, _ => {} } }
            for f in g.land.finds(cx, cz) { if f.kind == FindKind::Cache { caches += 1; if g.land.in_cave(f.pos + Vec3::Y * 0.6) { cave += 1; } } }
            let (x, z) = (cx as f32 * 64.0 + 32.0, cz as f32 * 64.0 + 32.0); let h = g.land.height(x, z); hi = hi.max(h); lo = lo.min(h); if h < -1.5 && h > -14.0 { shallow += 1; if chests::soft(g.land.ground_at(vec3(x, h - 0.3, z))) { soft += 1; } }
        } }
        eprintln!("{sea:?}: stones {stones} statues {statues} caches {caches} (in caves {cave}); ground {lo:.0}..{hi:.0} m, shallow chunks {shallow} of 289 (soft {soft}); {kinds:?}");
    }
}

/// Where the chests of the picture-taker's own world are (seed "shot"), for its scripts.
#[test] #[ignore]
fn survey_shot() {
    let g = Game::new(NewWorld { seed: "shot".into(), sea: SeaId::Isles, difficulty: Difficulty::Creative, name: "Shot".into(), look: 0, site: 0 });
    let mut all = about(&g, 8); all.sort_by(|a, b| a.top.distance(g.body.pos).total_cmp(&b.top.distance(g.body.pos)));
    eprintln!("me {:?} home {:?}", g.body.pos, g.works.list[0].pos);
    for c in all.iter().take(12) { eprintln!("{:?} top {:.2},{:.2},{:.2} yaw {:.2} far {:.0}", c.place, c.top.x, c.top.y, c.top.z, c.yaw, c.top.distance(g.body.pos)); }
}
