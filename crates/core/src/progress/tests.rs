use super::*;
use crate::body::FloorState;
use glam::Vec3;

const GROUND: Option<FloorState> = Some(FloorState { y: 1.0, on: On::Ground, of: 0 });
fn body() -> Body { let mut b = Body::new(Vec3::new(0.0, 1.0, 0.0)); b.floor = Some(FloorState { y: 1.0, on: On::Deck, of: 1 }); b }
/// A world told to the story as game.rs tells it: what is done is heard on the step, what the story says on the next.
struct Sim { p: Progress, b: Body, seen: Events, clock: Clock, said: Events }
impl Sim {
    fn new() -> Self { Self { p: Progress { seas: vec![SeaId::Isles], ..Default::default() }, b: body(), seen: vec![], clock: Clock::default(), said: vec![] } }
    fn step(&mut self, dt: f32, ev: Events) {
        let mut told = std::mem::take(&mut self.seen); told.extend(ev);
        if self.clock.tick(dt) { told.push(Event::Dawn(self.clock.day)); told.push(Event::NightAfloat); }
        let mut out = vec![]; self.p.tick(dt, &told, &self.b, 0, &mut out);
        let (l, w) = self.p.line(); assert!(!l.is_empty() && !w.is_empty());
        self.said.extend(out.iter().cloned()); self.seen = out;
    }
    fn quiet(&mut self) { for _ in 0..4 { self.step(0.03, vec![]); } }
    /// Reads every card that asks nothing.
    fn read(&mut self) { while self.p.cards.first().is_some_and(|c| c.answers.len() == 1) { self.p.answer(0, &mut vec![]); self.step(0.03, vec![]); } }
    fn until(&mut self, ok: impl Fn(&Clock) -> bool) { let mut n = 0; while !ok(&self.clock) { self.step(0.9, vec![]); n += 1; assert!(n < 5000); } }
    fn pay(&mut self, bill: &Bill) -> bool { pay(bill, &mut self.b.bag, Some(&mut self.b.store)) }
    fn take(&mut self, i: Item, n: u16) -> Event { let n = self.b.take(i, n); assert!(n > 0); Event::Took(i, n, Vec3::ZERO) }
    /// Does what the line says, and nothing that could not be done. False when nothing is asked, or the ending is.
    fn obey(&mut self) -> bool {
        self.read();
        match self.p.next() {
            Do::Warm => self.b.warmth = 1.0,
            Do::OffLand => self.b.floor = body().floor,
            Do::Stow => { for k in 0..Item::COUNT { self.b.store.n[k] += std::mem::take(&mut self.b.bag.n[k]); } self.step(0.03, vec![Event::Stowed]); }
            Do::Eat => { let i = if self.b.bag.get(Item::Fish) + self.b.store.get(Item::Fish) > 0 { Item::Fish } else { Item::Fruit }; assert!(self.pay(&[(i, 1)])); self.b.fed = 100.0; self.step(0.03, vec![Event::Ate(i)]); }
            Do::Gather(i, n, _) => {
                assert!(source(i).is_empty() || source(i).iter().any(|s| self.p.knows(s)), "{} sent for with nothing to get it", i.id());
                assert!(!self.clock.is_dark() || !of_land(i), "sent ashore in the dark");
                let e = self.take(i, n); self.step(0.9, vec![e]);
            }
            Do::Make(n) => {
                assert!(n.needs.iter().all(|w| self.p.knows(w)), "{} is not open", n.id); assert!(self.pay(n.bill), "{} cannot be paid", n.id);
                let mut ev = vec![]; assert!(self.p.learn(n.id, &mut ev)); self.b.fit = self.p.fit(Difficulty::Medium); self.step(0.03, ev);
            }
            Do::Sleep(_) => { if self.clock.at < 0.5 { self.until(|c| c.at >= 0.5); } let d = self.clock.day; self.until(|c| c.day > d); }
            Do::Lesson(l, _) => {
                let e = if l.contains("skiff") { Event::Boarded(VesselId::Skiff) } else if l.contains("deck") { Event::Built(PartId::Floor) } else if l.contains("side") { self.take(Item::Wood, 1) } else { self.until(|c| c.at >= 0.5); Event::Stowed };
                self.step(0.9, vec![e]);
            }
            Do::Step(s) => {
                let k = self.p.reached(s); assert!(!self.clock.is_dark() || s.on == Where::Sea);
                let e = match s.by {
                    By::Count("took") => self.take(Item::Scrap, 1),
                    By::Count("depth") => Event::Depth(10.4),
                    By::Count("pearl") => self.take(Item::Pearl, 1),
                    By::Count("trips") => { self.b.floor = GROUND; self.step(0.9, vec![Event::Ashore]); self.b.floor = body().floor; Event::AfloatByDark }
                    By::Count("planted") => { assert!(self.pay(&[(Item::Seed, 1)])); Event::Planted }
                    By::Count("dug") => { assert!(k < 8 || self.p.tools().contains(&Tool::Pick)); Event::DugTo(k as f32 + 2.1) }
                    By::Count("cave") => Event::InCave,
                    By::Count("gem") => { assert!(self.p.tools().contains(&Tool::Drill)); self.take(Item::Gem, 1) }
                    By::Count("flew") => { assert!(self.p.may_sail(VesselId::Plane).is_ok()); Event::Flew }
                    By::Count("part:mast") => { assert!(self.p.may_build(PartId::Mast).is_ok()); assert!(self.pay(&kit::cost(PartId::Mast, 0))); Event::Built(PartId::Mast) }
                    By::NewSeas => { assert!(self.p.may_sail(VesselId::Tug).is_ok()); Event::EnteredSea([SeaId::Kelp, SeaId::Mangrove, SeaId::Ice][k as usize]) }
                    By::Pages => Event::FoundPage(String::new()),
                    By::Species => Event::SawSpecies(Species::ALL[k as usize]),
                    _ => panic!("no way to do {}", s.label),
                };
                self.step(0.9, vec![e]);
            }
            Do::Choose | Do::Rest => { self.step(0.03, vec![]); return false; }
        }
        self.step(0.03, vec![]);
        true
    }
}

#[test]
fn the_tree_has_no_loops_and_every_need_is_in_it() {
    for (k, n) in tree().iter().enumerate() {
        assert!(tree()[..k].iter().all(|m| m.id != n.id), "{} twice", n.id);
        assert!(!n.gives.is_empty() && !n.bill.is_empty() && n.bill.iter().all(|b| b.1 > 0), "{}", n.id);
        assert_eq!(n.kind == NodeKind::Gear, !n.slot.is_empty(), "{}", n.id);
        // A need always stands on a lower tier: so nothing can need itself.
        for w in n.needs { let m = node(w).unwrap_or_else(|| panic!("{} needs {w}, which is not there", n.id)); assert!(m.tier < n.tier, "{} is no higher than {w}", n.id); }
    }
}
#[test]
fn every_node_can_be_reached_with_what_can_be_had_before_it() {
    let mut p = Progress::default();
    let had = |p: &Progress, i: Item| source(i).is_empty() || source(i).iter().any(|s| p.knows(s));
    while let Some(n) = tree().iter().find(|n| !p.knows(n.id) && n.needs.iter().all(|w| p.knows(w)) && n.bill.iter().all(|b| had(&p, b.0))) { p.learn(n.id, &mut vec![]); }
    let left: Vec<_> = tree().iter().filter(|n| !p.knows(n.id)).map(|n| n.id).collect();
    assert!(left.is_empty(), "never reached: {left:?}");
    // What fetches the rare things on a bill is among what the node needs, so the tree itself shows the way.
    for n in tree() {
        let mut before = n.needs.to_vec(); let mut k = 0;
        while k < before.len() { before.extend(node(before[k]).unwrap().needs); k += 1; }
        for b in n.bill { if matches!(b.0, Item::Ore | Item::Pearl | Item::Gem) { assert!(source(b.0).iter().any(|s| before.contains(s)), "{} takes {} and nothing before it can fetch that", n.id, b.0.id()); } }
    }
    let f = p.fit(Difficulty::Medium); assert_eq!(f.lives, 6); assert!(f.carry >= 64 && f.breath > 60.0);
}
#[test]
fn every_plan_in_the_kit_and_the_fleet_is_in_the_tree() {
    for &id in PartId::ALL { let s = kit::spec(id).plan; assert!(s.is_empty() || node(s).is_some(), "{} wants {s}", id.id()); }
    let mut p = Progress::default(); assert_eq!((p.may_build(PartId::Hull), p.may_build(PartId::Pump), p.may_build(PartId::Floor)), (Err("hull"), Err("pump"), Ok(())));
    p.learn("hull", &mut vec![]); assert!(p.may_build(PartId::Lock).is_ok());
    for &id in VesselId::ALL { let s = vessel::spec(id).plan; assert!(s.is_empty() || node(s).is_some(), "{} wants {s}", id.id()); }
}
#[test]
fn the_line_alone_leads_through_all_six_chapters_to_either_ending() {
    // Once at a run, and once with every act taking a minute, through the nights and the hunger of them.
    for (end, slow) in [(1u8, 0), (2, 70)] {
        let mut s = Sim::new(); let mut n = 0;
        while s.obey() { for _ in 0..slow { s.step(0.9, vec![]); s.b.fed -= 0.15; } n += 1; assert!(n < 4000, "stuck in chapter {} on: {:?}", s.p.chapter + 1, s.p.line()); }
        s.quiet(); s.read();
        assert_eq!(s.p.chapter, 6); assert_eq!(s.p.closed.len(), 6); assert!(s.clock.day < 60, "day {}", s.clock.day); if slow > 0 { assert!(s.clock.day > 8 && s.p.count("ate") > 3); }
        assert_eq!(s.p.cards[0].answers.len(), 3);
        // Closing the card chooses nothing; it is asked again at dawn.
        let mut ev = vec![]; s.p.answer(0, &mut ev); s.quiet(); s.read(); assert!(s.p.ending.is_none() && s.p.cards.is_empty());
        let d = s.clock.day; s.until(|c| c.day > d); s.quiet(); s.read(); assert_eq!(s.p.cards[0].answers.len(), 3);
        s.p.answer(end, &mut ev); assert_eq!(s.p.ending, Some(end - 1)); assert!(ev.contains(&Event::Ending(end - 1)));
        s.b.fed = 90.0; s.quiet(); assert_eq!(s.p.cards[0].title, ENDINGS[end as usize - 1].title); s.read(); s.quiet();
        assert!(s.p.cards.is_empty() && s.p.goals().is_empty()); assert!(matches!(s.p.next(), Do::Rest));
        for k in 1..=6 { assert_eq!(s.said.iter().filter(|e| **e == Event::ChapterClosed(k)).count(), 1); }
    }
}
#[test]
fn what_the_story_says_is_never_answered_for_ever() {
    let mut s = Sim::new();
    s.step(0.03, vec![Event::FoundPage(String::new()), Event::GotRelic(Relic::SerpentScale), Event::EnteredSea(SeaId::Ice), Event::SawSpecies(Species::Gull), Event::SawSpecies(Species::Gull), Event::Learned("knife".into()), Event::Dawn(2), Event::NightAfloat]);
    s.quiet(); assert!(s.seen.is_empty(), "{:?}", s.seen);
    assert_eq!((s.p.pages.len(), s.p.species.len(), s.p.relics.len(), s.p.seas.len()), (1, 1, 1, 2));
}
#[test]
fn pages_fit_where_they_are_found_and_run_out_quietly() {
    let mut s = Sim::new(); s.b.under = true; s.b.wet = true; s.b.pos.y = -12.0; s.b.floor = None;
    s.step(0.03, vec![Event::FoundPage(String::new())]); assert_eq!(s.p.pages, ["manifest"]);
    s.quiet(); assert!(s.p.cards.is_empty(), "no card is put up under the water");
    s.b = body(); s.quiet(); assert_eq!(s.p.cards[0].kicker, "The wreck");
    for _ in 0..40 { s.step(0.03, vec![Event::FoundPage(String::new())]); }
    let mut all = s.p.pages.clone(); all.sort(); all.dedup(); assert_eq!(all.len(), lore().len()); assert_eq!(s.p.pages.len(), lore().len());
}
#[test]
fn a_save_comes_back_whole_with_its_unread_card() {
    let mut s = Sim::new(); for _ in 0..60 { s.obey(); }
    s.read(); s.step(0.03, vec![Event::FoundPage(String::new())]);
    let text = serde_json::to_string(&s.p).unwrap(); let mut back: Progress = serde_json::from_str(&text).unwrap();
    assert_eq!(serde_json::to_string(&back).unwrap(), text); assert!(!back.line().0.is_empty());
    back.tick(0.0, &vec![], &s.b, 0, &mut vec![]); assert_eq!(back.cards, s.p.cards); assert_eq!(back.cards.len(), 1); assert_eq!(back.line(), s.p.line());
    let old: Progress = serde_json::from_str(r#"{"learned":["knife"],"chapter":200}"#).unwrap(); assert!(!old.line().0.is_empty()); assert_eq!(old.chapter().n, 6);
}
#[test]
fn the_line_minds_the_body_and_the_hour() {
    let mut s = Sim::new(); s.p.chapter = 3; s.p.learned = vec!["knife".into(), "net".into()];
    s.b.fed = 10.0; s.quiet(); assert!(s.p.line().0.contains("fish"), "{:?}", s.p.line());
    s.b.bag.add(Item::Fish, 1); s.quiet(); assert!(s.p.line().0.starts_with("Eat")); s.b.fed = 90.0;
    s.b.floor = GROUND; s.until(|c| c.at > 0.62); assert!(s.p.line().0.contains("before dark"));
    s.until(|c| c.is_dark()); assert!(s.p.line().0.contains("off the land"));
    s.b = body(); s.quiet(); assert!(s.p.line().0.starts_with("Sleep"), "{:?}", s.p.line());
    // With the means in hand it says make, not find.
    let d = s.clock.day; s.until(|c| c.day > d && c.at > 0.1); for (i, n) in [(Item::Wood, 2), (Item::Scrap, 2), (Item::Stone, 1)] { s.b.bag.add(i, n); }
    s.quiet(); assert_eq!(s.p.line().0, "Make the pick at your workbench");
    // Nonsense in, sense out.
    s.b.fed = f32::NAN; s.b.warmth = f32::NAN; s.b.vel = Vec3::NAN; s.b.mode = Mode::Swim; s.step(f32::NAN, vec![Event::Depth(f32::NAN), Event::DugTo(f32::INFINITY)]);
    assert!(s.p.skills.iter().all(|v| v.is_finite())); assert_eq!(s.p.count("dug"), 0);
}
#[test]
fn a_hop_on_the_beach_is_not_a_trip() {
    let mut s = Sim::new(); s.b.floor = GROUND; s.step(0.03, vec![Event::Ashore]);
    s.b.floor = None; s.step(0.03, vec![Event::AfloatByDark]); s.b.floor = GROUND; s.step(0.03, vec![Event::Ashore]); assert_eq!(s.p.count("trips"), 0);
    s.b.floor = None; s.b.wet = true; s.step(0.03, vec![Event::AfloatByDark]); s.quiet(); assert_eq!(s.p.count("trips"), 1);
}
#[test]
fn gear_swaps_by_its_place_and_armour_mends_at_dawn() {
    let mut p = Progress::default(); let mut ev = vec![];
    for id in ["mask", "fins", "longfins", "tank", "twintank", "vest"] { assert!(p.learn(id, &mut ev)); }
    assert!(!p.learn("mask", &mut ev) && !p.learn("nonsense", &mut ev));
    assert_eq!(p.worn, ["mask", "longfins", "twintank", "vest"]); let f = p.fit(Difficulty::Medium); assert_eq!((f.breath, f.swim, f.armour), (77.0, 1.4, 2));
    let mut out = vec![]; p.tick(0.03, &vec![Event::Dawn(2)], &body(), 0, &mut out); assert!(!out.is_empty()); assert_eq!(p.fit(Difficulty::Medium).armour, 0);
    let heard = std::mem::take(&mut out); p.tick(0.03, &heard, &body(), 0, &mut out); assert_eq!(p.fit(Difficulty::Medium).armour, 2);
    p.relics.push(Relic::SealSkin); assert_eq!(p.fit(Difficulty::Medium).warm, 1.0); p.worn.push("relic:selkie-skin".into()); assert_eq!(p.fit(Difficulty::Medium).warm, 3.0);
}
#[test]
fn words_are_plain() {
    let mut all: Vec<String> = tree().iter().flat_map(|n| n.gives.iter().map(|g| g.to_string()).chain([n.name.into()])).collect();
    for c in &CHAPTERS { all.extend([c.goal, c.why, c.opens].map(String::from)); for s in c.steps { all.extend([s.label, s.act, s.why].map(String::from)); } }
    all.extend(lore().iter().map(|p| p.text.to_string())); all.extend(GOALS.iter().map(|g| g.label.to_string())); all.extend(Relic::ALL.iter().map(|&r| relic_power(r).to_string()));
    for t in all { assert!(!t.contains('!') && !t.contains('\u{2014}'), "{t}"); }
}
#[test]
fn the_game_is_led_by_it() {
    use crate::{game::Game, input::{Ask, Input, NewWorld}};
    let mut g = Game::new(NewWorld { seed: "story".into(), sea: SeaId::Isles, difficulty: Difficulty::Medium, name: "A".into(), look: 0, site: 0 });
    let mut run = |g: &mut Game, n: u32| for _ in 0..n { g.tick(1.0 / 30.0, &Input::default()); let h = g.hud(); assert!(!h.line.is_empty() && !h.why.is_empty()); };
    run(&mut g, 10); assert_eq!((g.hud().chapter, g.hud().goals.len()), (1, 4));
    g.body.store.add(Item::Wood, 2); g.body.store.add(Item::Scrap, 1); g.ask(Ask::Learn("knife".into())); run(&mut g, 3);
    assert!(g.progress.knows("knife")); assert_eq!(g.progress.count("made"), 1); assert!(g.hud().goals[1].met);
    g.ask(Ask::Learn("tank".into())); assert!(!g.progress.knows("tank"));
    let back = Game::load(g.save()); assert_eq!(back.progress.learned, g.progress.learned); assert_eq!(back.progress.counts, g.progress.counts);
}
/// The first day can be lived: something to take floats near every first raft, and Creative gives back the difficulty it took.
#[test]
fn the_first_day_has_what_it_asks_for() {
    use crate::{game::Game, ids::FindKind, input::{Ask, Input, NewWorld}};
    for (k, sea) in [SeaId::Isles, SeaId::Kelp, SeaId::Mangrove].into_iter().enumerate() { for site in 0..2 {
        let mut g = Game::new(NewWorld { seed: format!("first {k}"), sea, difficulty: Difficulty::Hard, name: "A".into(), look: 0, site });
        for _ in 0..30 { g.tick(1.0 / 30.0, &Input::default()); }
        let wood: Vec<_> = g.finds_now().filter(|f| f.afloat && f.kind == FindKind::Driftwood && f.pos.distance(g.home()) < 45.0).collect();
        assert!(wood.len() >= 3, "{sea:?} {site}: {}", wood.len());
        for _ in 0..1800 { g.tick(1.0 / 10.0, &Input::default()); }
        assert!(g.finds_now().filter(|f| f.afloat && f.pos.distance(g.home()) < 90.0).count() >= 4, "{sea:?} {site}: it all went");
        g.ask(Ask::Creative(true)); assert!(g.creative()); let mut g = Game::load(g.save()); g.ask(Ask::Creative(false)); assert_eq!(g.world.difficulty, Difficulty::Hard);
    } }
}

// ── The coach (UX): how each thing is done, in words with keys ──
/// The keys a text may name: the bound ones are checked against the app's list there; these are the ones core may use.
const KEYS_SAID: &[&str] = &["use", "bench", "pack", "chart", "parts", "guide", "eat", "stow", "tool", "up", "down", "ahead", "back", "left", "right", "run", "light", "fire", "scope", "boats", "keys", "goals", "click", "hold", "digits", "refuel", "horn", "turn", "empty"];
fn plain(t: &str) { assert!(!t.contains('!') && !t.contains('\u{2014}'), "{t}"); for k in keys_in(t) { assert!(KEYS_SAID.contains(&k), "{{{k}}} in: {t}"); } assert_eq!(t.matches('{').count(), keys_in(t).len(), "{t}"); }
#[test]
fn every_step_of_every_chapter_says_how() {
    assert_eq!(arc::HOW.len(), CHAPTERS.len());
    for (c, how) in CHAPTERS.iter().zip(arc::HOW.iter()) {
        assert_eq!(c.steps.len(), how.len(), "{}", c.title);
        for (how, hint, _) in how.iter() { assert!(how.len() > 12 && hint.len() > 12 && how != hint); plain(how); plain(hint); assert!(!how.ends_with('.') && !hint.ends_with('.')); }
    }
    // Every tool and every node says how it is had, whatever is known.
    for &t in Tool::ALL { let how = tool_getting(t, |_| false); assert!(!how.is_empty(), "{}", t.id()); plain(&how); }
    for n in tree() { let how = getting(n, |_| false); assert!(!how.is_empty(), "{}", n.id); plain(&how); assert!(!getting(n, |_| true).is_empty()); }
    assert_eq!(keyed("Press {use} or {nothing}, {", |k| if k == "use" { "E".into() } else { String::new() }), "Press E or , {");
}
#[test]
fn the_whole_way_through_there_is_a_how_and_each_step_is_ticked_once() {
    let mut s = Sim::new(); let mut n = 0; let mut sheets = std::collections::BTreeSet::new();
    loop {
        s.read();
        let c = s.p.coach();
        if !matches!(s.p.next(), Do::Rest) { assert!(!c.how.is_empty() && !c.hint.is_empty(), "nothing said for: {:?}", s.p.line()); }
        plain(&c.how); plain(&c.hint); sheets.insert(c.sheet);
        for &(_, need, _) in &c.need { assert!(need > 0); }
        if let Do::Make(node) = s.p.next() { assert_eq!(c.need.len(), node.bill.len()); assert_eq!(c.sheet, "bench"); assert!(c.how.contains(node.name) || c.how.to_lowercase().contains(&node.name.to_lowercase()), "{}", c.how); }
        if !s.obey() { break; }
        n += 1; assert!(n < 4000);
    }
    assert!(sheets.contains("bench"));
    // Never twice; and a step already done when its chapter opens (the mask, made early) is not news.
    let (mut told, mut all) = (0, 0);
    for c in &CHAPTERS { for st in c.steps { let said = format!("Done: {}", st.label); let n = s.said.iter().filter(|e| matches!(e, Event::News(t, _) if *t == said)).count(); assert!(n <= 1, "{said}"); told += n; all += 1; } }
    assert!(told * 4 >= all * 3, "{told} of {all}");
    assert_eq!(s.said.iter().filter(|e| matches!(e, Event::News(t, _) if t.starts_with("Done: "))).count(), told);
}
#[test]
fn two_minutes_on_one_thing_brings_the_hint_and_doing_it_takes_it_away() {
    let mut s = Sim::new(); s.quiet(); s.read();
    assert!(!s.p.stuck());
    let was = s.p.line().0;
    for _ in 0..((STUCK / 0.5) as usize - 4) { s.step(0.5, vec![]); s.b.fed = 90.0; s.b.warmth = 1.0; }
    if s.p.line().0 == was { assert!(!s.p.stuck(), "too soon"); for _ in 0..8 { s.step(0.5, vec![]); } assert!(s.p.stuck()); assert!(!s.p.coach().hint.is_empty()); }
    // Doing the thing asked starts the count again.
    let mut n = 0; while s.p.line().0 == was { assert!(s.obey()); n += 1; assert!(n < 50); }
    s.step(0.6, vec![]); assert!(!s.p.stuck(), "{:?}", s.p.line());
}
#[test]
fn the_first_tool_is_made_of_what_drifts_by() {
    let k = node("knife").unwrap(); assert!(k.needs.is_empty());
    for &(i, n) in k.bill { assert!(matches!(i, Item::Wood | Item::Scrap) && n <= 2, "{}", i.id()); }
    use crate::{game::Game, input::{Input, NewWorld}};
    let mut g = Game::new(NewWorld { seed: "coach".into(), sea: SeaId::Isles, difficulty: Difficulty::Medium, name: "A".into(), look: 0, site: 0 });
    for _ in 0..20 { g.tick(1.0 / 30.0, &Input::default()); }
    let h = g.hud(); assert!(!h.how.is_empty() && h.hint.is_empty(), "{} / {}", h.how, h.hint); assert!(h.boss.is_none()); assert!(h.tools.contains(&Tool::Hand));
    let s = g.sheets(); assert_eq!(s.next.0, h.line); assert_eq!(s.next.1, h.how);
    // Something to steer for stands on the compass when the thing asked for is in the sea.
    if !h.need.is_empty() { assert!(h.blips.iter().any(|b| b.icon == "goal"), "{}", h.line); }
}
