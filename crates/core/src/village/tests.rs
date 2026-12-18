use super::{found::Sea, plan::{Nav, height_of}, quest::*, quests::QUESTS, *};
use crate::{land::Land, noise::fbm2, seas::Atlas};

const NONE: &dyn Fn(Vec3, f32) -> Vec<(Vec3, f32, f32)> = &|_, _| vec![];
fn seas() -> Vec<Sea> { use VillageStyle::*; [(SeaId::Isles, Stilt), (SeaId::HighSeas, Harbour), (SeaId::Ice, Ice), (SeaId::Kelp, Boardwalk), (SeaId::Volcano, Stilt), (SeaId::Mangrove, Stilt)].iter().enumerate().map(|(n, &(id, style))| Sea { id, mid: vec2((n % 3) as f32 * 3500.0, (n / 3) as f32 * 3500.0), style: Some(style), rumour: n == 5 }).collect() }
/// An island in the middle of each sea, a wide uneven shelf, and the deep beyond.
fn ground(x: f32, z: f32) -> f32 {
    let m = vec2((x / 3500.0).round() * 3500.0, (z / 3500.0).round() * 3500.0); let d = vec2(x, z).distance(m);
    let shelf = if d < 160.0 { (160.0 - d) * 0.08 } else if d < 1150.0 { -(d - 160.0) * 0.006 } else { -6.0 - (d - 1150.0) * 0.2 };
    shelf + fbm2(x / 90.0, z / 90.0, 3, 7) * 1.6
}
fn made(seed: u64) -> Villages { let mut v = Villages::default(); v.plan_on(seed, &seas(), Vec2::ZERO, &plan::Water { height: &ground, posts: NONE, clear: &[(vec2(200.0, 0.0), 130.0)] }); v }
const W: Water = Water { t: 0.0, calm: 1.0 };
fn noon(day: u32) -> Clock { Clock { day, at: 0.2, ..Clock::default() } }
/// Steps the villages with the player somewhere and something seen.
fn tick(v: &mut Villages, c: &Clock, at: Vec3, seen: Events) -> Events { let mut out = Events::new(); v.slow = 0.0; v.tick(0.1, c, at, W, &seen, &mut out); out }

#[test]
fn every_hut_is_reached_from_the_jetty() {
    let mut kinds = vec![]; let mut n = 0;
    for seed in 0..12 { let w = made(seed);
        assert!(w.list.len() >= 7, "seed {seed}: only {}", w.list.len()); assert!(w.list.iter().filter(|v| v.pos.length() < 1200.0).count() >= 2, "seed {seed}: home sea is empty");
        for k in CHAIN { assert!(w.story(k).is_some(), "seed {seed}: no {k:?}"); }
        for (v, s) in w.list.iter().zip(&w.sites) {
            n += 1; if !kinds.contains(&v.kind) { kinds.push(v.kind); }
            let nav = Nav::new(&s.b.slabs, &s.b.blocks); let end = flat(s.b.end);
            for p in &s.b.places { let way = nav.route(end, flat(p.pos)).unwrap_or_else(|| panic!("seed {seed} {}: no way to {:?}", v.name, p)); let last = *way.last().unwrap(); assert!(last.distance(flat(p.pos)) < 1.0); }
            for h in 0..s.b.huts.len() { assert!(s.b.places.iter().any(|p| p.hut == Some(h)), "{}: hut {h} has no door", v.name); }
            let deep = ground(v.jetty.x, v.jetty.z); assert!(deep < -1.0 && deep > -14.0, "{}: berth {deep}", v.name);
            for o in &w.list { if o.id != v.id { assert!(o.pos.distance(v.pos) > 200.0); assert_ne!(o.name, v.name); } }
        }
    }
    assert_eq!(kinds.len(), 7); assert!(n > 80);
}
/// Walks a body from the end of the jetty to each door by the game's own floor and push, with steps no higher than it can take.
#[test]
fn a_body_can_walk_there() {
    let w = made(3); let dt = 1.0 / 60.0;
    for s in &w.sites {
        let nav = Nav::new(&s.b.slabs, &s.b.blocks);
        for q in s.b.places.iter().filter(|p| p.hut.is_some()) {
            let way = nav.route(flat(s.b.end), flat(q.pos)).unwrap(); let mut p = s.b.end; let mut k = 0; let mut t = 0.0;
            while k < way.len() {
                let d = way[k] - flat(p); if d.length() < 0.3 { k += 1; continue; }
                let d = d.normalize() * 3.0 * dt; p += vec3(d.x, 0.0, d.y); p += w.push(p, 0.3, 1.8);
                let f = w.floor(p + Vec3::Y * 0.5, 1.0, W); assert!(f.is_some(), "off the boards at {p}"); p.y = f.unwrap().y; t += dt; assert!(t < 200.0, "stuck at {p}, bound for {}", way[k]);
            }
            assert!((p.y - q.pos.y).abs() < 0.5);
        }
    }
}
#[test]
fn people_keep_to_the_boards_all_day() {
    let mut w = made(5); let mut ev = Events::new();
    for n in 0..w.list.len().min(8) {
        let at = vec3(w.list[n].pos.x, 30.0, w.list[n].pos.y); let mut c = Clock { day: 1, at: 0.0, ..Clock::default() }; let (a, b) = w.sites[n].folk; assert!(b - a >= 4);
        let mut walked = 0.0; let mut slept = vec![false; b - a]; let mut ate = slept.clone(); let mut worked = slept.clone(); let mut was: Vec<Vec3> = w.people[a..b].iter().map(|p| p.pos).collect();
        for k in 0..(560 * 10) {
            c.tick(0.1); w.tick(0.1, &c, at, W, &Events::new(), &mut ev); let s = &w.sites[n];
            for i in a..b {
                let (p, m) = (&w.people[i], &w.minds[i]); let j = i - a;
                if m.inside { slept[j] |= c.is_night() || w.sites[n].folk.1 == i + 1; was[j] = p.pos; continue; }
                let y = height_of(&s.b.slabs, flat(p.pos)); assert!(y.is_some(), "{} in the sea at {} ({:?})", p.trade, p.pos, p.pose);
                if p.pose != Pose::Sit { assert!((p.pos.y - y.unwrap()).abs() < 0.05, "{} floats", p.trade); }
                if s.b.places.iter().all(|q| q.sit.is_none_or(|q| q.distance(p.pos) > 1.2)) { for h in s.b.blocks.iter().filter(|h| !h.round) { let q = rot(flat(p.pos) - h.c, -h.yaw).abs(); assert!(!(q.x < h.half.x - 0.1 && q.y < h.half.y - 0.1), "{} in a wall at {}", p.trade, p.pos); } }
                let d = p.pos.distance(was[j]); if k > 0 && d < 1.0 { walked += d; } was[j] = p.pos; ate[j] |= p.pose == Pose::Sit; worked[j] |= p.pose == Pose::Work;
            }
        }
        assert!(walked > 50.0 * (b - a) as f32, "{}: walked {walked}", w.list[n].name); assert!(slept.iter().all(|&x| x), "{slept:?}"); assert!(ate.iter().all(|&x| x)); assert!(worked.iter().filter(|&&x| x).count() + 2 >= b - a, "{worked:?}");
    }
}

/// A player who does what a step wants and nothing else.
fn do_step(w: &mut Villages, q: &Quest, n: usize, bag: &mut Stock) {
    let c = noon(w.day()); let there = |w: &Villages, p: Where| { let k = match p { Where::Kind(k) => w.story(k).unwrap(), Where::Id(id) => w.list.iter().position(|v| v.id == id).unwrap(), Where::Any => 0 }; w.list[k].jetty };
    let away = vec3(-9000.0, 0.0, -9000.0);
    match q.steps[n].want {
        Want::Deliver(i, k) => bag.add(i, k),
        Want::Built(p) => { tick(w, &c, away, vec![Event::Built(p)]); }
        Want::Size(k) => { tick(w, &c, away, vec![Event::SizeReached(k as u32)]); }
        Want::Reach(p) | Want::ReachBy(p) => { let at = there(w, p); tick(w, &c, at, vec![]); }
        Want::Species(k, bottom) => { let new: Vec<Species> = Species::ALL.iter().copied().filter(|s| !w.facts.species.contains(s) && (!bottom || is_bottom(*s))).take(k as usize).collect(); tick(w, &c, away, new.into_iter().map(Event::SawSpecies).collect()); }
        Want::See(s) => { tick(w, &c, away, vec![Event::SawSpecies(s)]); }
        Want::Shoal => { tick(w, &c, away, vec![Event::Took(Item::Fish, 1, Vec3::ZERO)]); }
        Want::Fish(k) => { for _ in 0..k { tick(w, &c, away, vec![Event::Took(Item::Fish, 1, Vec3::ZERO)]); } }
        Want::Trash(k) => { for _ in 0..k { tick(w, &c, away, vec![Event::ClearedTrash(1)]); } }
        Want::Night(p) => { let at = there(w, p); tick(w, &Clock { day: c.day, at: 0.95, ..c }, at, vec![Event::Dawn(c.day + 1)]); }
        Want::Fetch(t) => { let k = w.story(THINGS[t as usize].near).unwrap(); let at = w.sites[k].dive; assert!(w.list[k].props.len() > w.sites[k].base, "nothing lies there"); tick(w, &c, at, vec![]); }
        Want::Tow(t) => {
            let k = w.story(THINGS[t as usize].near).unwrap(); let s = w.sites[k].drift; let j = w.list[k].jetty; let mut p = vec3(s.x, 0.0, s.y); tick(w, &c, p, vec![]);
            for _ in 0..6000 { let d = vec3(j.x - p.x, 0.0, j.z - p.z); if d.length() > 1.0 { p += d.normalize() * 0.6; } tick(w, &c, p, vec![]); if w.held.iter().find(|h| h.id == q.id).is_none_or(|h| h.p[n] > 0) { break; } }
        }
        Want::Speak(k, t) => {
            let at = there(w, Where::Kind(k)); tick(w, &c, at, vec![]); let who = w.who(k, t).unwrap_or_else(|| panic!("no {t}")); up(w, who); let said = w.talk(who, bag).expect("nobody answers"); assert!(!said.says.is_empty());
            if q.auto { let mut ev = Events::new(); w.answer(0, bag, &mut ev); assert!(ev.iter().any(|e| matches!(e, Event::MissionDone(m) if *m == q.id)), "{}: {said:?}", q.id); }
        }
    }
}
/// Gets somebody out of bed.
fn up(w: &mut Villages, who: u32) { let n = w.people.iter().position(|p| p.id == who).unwrap(); w.minds[n].inside = false; }
/// Talks to somebody until they offer a mission, and takes it.
fn accept(w: &mut Villages, q: &Quest, bag: &mut Stock) {
    let mut ev = Events::new(); let c = noon(w.day());
    let who = match q.giver { Giver::Own => { w.missions.push(MissionState { id: q.id.to_string(), step: 0, done: 0, tracked: true }); tick(w, &c, vec3(-9000.0, 0.0, 0.0), vec![]); return; } Giver::Trade(k, t) => { let at = w.list[w.story(k).unwrap()].jetty; tick(w, &c, at, vec![]); w.who(k, t).unwrap_or_else(|| panic!("no {t}")) } Giver::Board(v) => { let k = w.list.iter().position(|o| o.id == v).unwrap(); let at = w.list[k].jetty; tick(w, &c, at, vec![]); w.people[w.sites[k].folk.0].id } };
    up(w, who); let mut t = w.talk(who, bag);
    for _ in 0..8 {
        let s = t.expect("the talk ended"); let l = |x: &str| s.answers.iter().position(|a| a.0 == x);
        if let Some(k) = l("Not now").or(l("I am on it")).filter(|_| matches!(q.giver, Giver::Board(_))) { t = w.answer(k as u8, bag, &mut ev); continue; }
        if let Some(k) = l("I will do it").or(l("Put my name to it")) { w.answer(k as u8, bag, &mut ev); assert!(w.has(&q.id), "took something other than {}", q.id); return; }
        let k = l("Is there something you need?").filter(|_| matches!(q.giver, Giver::Trade(..))).or(l("Is there any work?")).or(s.answers.iter().position(|a| a.0 == q.title)).unwrap_or_else(|| panic!("{}: no way on from {s:?}", q.id)); t = w.answer(k as u8, bag, &mut ev);
    }
    panic!("{} was never offered", q.id);
}
fn hand_in(w: &mut Villages, q: &Quest, bag: &mut Stock) {
    let who = match q.giver { Giver::Own => return, Giver::Trade(k, t) => { let at = w.list[w.story(k).unwrap()].jetty; let c = noon(w.day()); tick(w, &c, at, vec![]); w.who(k, t).unwrap() } Giver::Board(v) => { let k = w.list.iter().position(|o| o.id == v).unwrap(); let at = w.list[k].jetty; let c = noon(w.day()); tick(w, &c, at, vec![]); w.people[w.sites[k].folk.0].id } };
    if !w.has(&q.id) { return; }
    up(w, who); let mut ev = Events::new(); let mut t = w.talk(who, bag);
    for _ in 0..6 { let Some(s) = t else { break }; let k = s.answers.iter().position(|a| matches!(a.0.as_str(), "Here it is" | "Good" | "I will tell them")).or(s.answers.iter().position(|a| a.0 == "Is there any work?")).unwrap_or_else(|| panic!("{}: cannot hand in: {s:?}", q.id)); t = w.answer(k as u8, bag, &mut ev); if !w.has(&q.id) { break; } }
    assert!(ev.iter().any(|e| matches!(e, Event::MissionDone(m) if *m == q.id)), "{} not done", q.id);
}
fn play(w: &mut Villages, q: &Quest, bag: &mut Stock) {
    accept(w, q, bag); let m = w.missions(); let m = m.iter().find(|m| m.id == q.id && m.state == 1).unwrap_or_else(|| panic!("{} not in the journal", q.id)); assert!(m.tracked && !m.step.contains('{') && !m.brief.contains('{'));
    for n in 0..q.steps.len() { if w.has(&q.id) { do_step(w, q, n, bag); } }
    tick(w, &noon(w.day()), vec3(-9000.0, 0.0, -9000.0), vec![]); hand_in(w, q, bag); assert!(!w.has(&q.id), "{} still in hand: {:?}", q.id, w.missions().first());
}
#[test]
fn every_mission_can_be_done() {
    let mut w = made(11); let mut bag = Stock::default(); let mut left: Vec<&Quest> = QUESTS.iter().collect();
    while !left.is_empty() { let n = left.iter().position(|q| w.open(q)).unwrap_or_else(|| panic!("stuck before {:?}", left.iter().map(|q| &q.id).collect::<Vec<_>>())); let q = left.remove(n); play(&mut w, q, &mut bag); assert!(w.finished.iter().any(|f| *f == q.id)); }
    for i in w.collect() { bag.add(i.0, i.1); } assert_eq!(w.missions().iter().filter(|m| m.state == 2).count(), QUESTS.iter().filter(|q| !q.repeat).count()); assert!(bag.total() > 60);
}
#[test]
fn every_job_can_be_done() {
    let mut w = made(2); let mut bag = Stock::default(); let mut n = 0;
    for day in 1..14 { for k in 0..3 { let v = w.list[k].id; for slot in 0..JOBS {
        tick(&mut w, &noon(day), vec3(-9000.0, 0.0, 0.0), vec![]); w.facts.species.clear();
        let id = job_id(v, day, slot); let q = w.quest(&id).unwrap(); if w.open(&q) { play(&mut w, &q, &mut bag); n += 1; } assert!(!w.open(&q), "{id} is up again the same day");
    } } }
    assert!(n > 100, "{n}"); assert!(w.jobs.len() < 40);
}
#[test]
fn the_mail_is_lost_if_late_and_can_be_taken_again() {
    let mut w = made(4); let q = QUESTS.iter().find(|q| q.steps.iter().any(|s| matches!(s.want, Want::ReachBy(_)))).unwrap(); let mut a = q.after; while !a.is_empty() { w.finished.push(a.into()); a = QUESTS.iter().find(|x| x.id == a).unwrap().after; }
    let mut bag = Stock::default(); accept(&mut w, q, &mut bag); assert!(w.missions()[0].step.contains(':')); w.age += 4000.0; let ev = tick(&mut w, &noon(1), vec3(-9000.0, 0.0, 0.0), vec![]);
    assert!(!w.has(&q.id) && ev.iter().any(|e| matches!(e, Event::News(_, Tone::Bad)))); assert!(w.open(q));
}
#[test]
fn trades_are_fair_and_go_through() {
    let kinds = CHAIN;
    for k in kinds { let mut was = 0.0; for level in 0..4 {
        let o = talk::offers(k, level); assert!(o.len() >= 3);
        let gain: f32 = o.iter().take(3).map(|o| { assert!(o.give.iter().chain(&o.get).all(|x| x.1 > 0)); let sum = |l: &[(Item, u16)]| l.iter().map(|&(i, n)| i.value() as f32 * n as f32).sum::<f32>(); sum(&o.get) / sum(&o.give) }).sum(); assert!(gain >= was, "{k:?} worse for a friend"); was = gain;
        // No going round and round within a village for nothing.
        for a in &o { for b in &o { if a.give.len() == 1 && b.give.len() == 1 { let up = a.get.iter().find(|g| g.0 == b.give[0].0).map(|g| g.1 as f32 / b.give[0].1 as f32).unwrap_or(0.0) * b.get.iter().find(|g| g.0 == a.give[0].0).map(|g| g.1 as f32 / a.give[0].1 as f32).unwrap_or(0.0); assert!(up <= 1.0, "{k:?} at {level}: {a:?} then {b:?} gains {up}"); } } }
    } }
    let mut w = made(1); let c = noon(1); let at = w.list[0].jetty; tick(&mut w, &c, at, vec![]); let who = w.people[0].id; up(&mut w, who); let mut bag = Stock::default(); let mut ev = Events::new();
    let o = w.offers(w.list[0].id)[0].clone(); for &(i, n) in &o.give { bag.add(i, n); }
    let t = w.talk(who, &bag).unwrap(); let k = t.answers.iter().position(|a| a.0 == "What will you trade?").unwrap(); let t = w.answer(k as u8, &mut bag, &mut ev).unwrap(); assert_eq!(t.answers.len(), w.offers(w.list[0].id).len() + 1);
    w.answer(0, &mut bag, &mut ev); assert!(o.get.iter().all(|&(i, n)| bag.get(i) == n) && o.give.iter().all(|&(i, _)| bag.get(i) == 0)); w.answer(0, &mut bag, &mut ev); assert!(ev.iter().any(|e| matches!(e, Event::News(_, Tone::Bad))));
    w.answer(200, &mut bag, &mut ev); assert!(w.answer(0, &mut bag, &mut ev).is_none());
}
#[test]
fn a_save_keeps_everything() {
    let mut w = made(9); let mut bag = Stock::default(); let q = QUESTS.iter().find(|q| q.steps.iter().any(|s| matches!(s.want, Want::Tow(_)))).unwrap(); let mut a = q.after; while !a.is_empty() { w.finished.push(a.into()); a = QUESTS.iter().find(|x| x.id == a).unwrap().after; }
    accept(&mut w, q, &mut bag); w.owed.add(Item::Wood, 3); tick(&mut w, &noon(1), vec3(-9000.0, 0.0, 0.0), vec![Event::SizeReached(12), Event::ClearedTrash(1)]);
    let text = serde_json::to_string(&w).unwrap(); let mut b: Villages = serde_json::from_str(&text).unwrap(); b.plan_on(9, &seas(), Vec2::ZERO, &plan::Water { height: &ground, posts: NONE, clear: &[(vec2(200.0, 0.0), 130.0)] });
    assert_eq!(serde_json::to_string(&b).unwrap(), text); assert_eq!(b.missions()[0], w.missions()[0]); assert_eq!(b.list.len(), w.list.len()); for (a, c) in b.list.iter().zip(&w.list) { assert_eq!((a.id, &a.name, a.pos, a.props.len()), (c.id, &c.name, c.pos, c.props.len())); }
    for (a, c) in b.people.iter().zip(&w.people) { assert_eq!((a.id, &a.name, a.look), (c.id, &c.name, c.look)); } play_on(&mut b, q, &mut bag);
}
fn play_on(w: &mut Villages, q: &Quest, bag: &mut Stock) { for n in 0..q.steps.len() { do_step(w, q, n, bag); } hand_in(w, q, bag); }
#[test]
fn nonsense_does_no_harm() {
    let mut w = made(0); let mut bag = Stock::default(); let mut ev = Events::new();
    for id in ["nothing", "job:9999:1:0", "job:0:99:0", "job:::", "light-log"] { w.missions.push(MissionState { id: id.into(), step: 9, done: 9, tracked: true }); }
    tick(&mut w, &noon(1), Vec3::ZERO, vec![]); assert!(w.missions.is_empty()); assert!(w.talk(123456, &bag).is_none()); assert!(w.answer(3, &mut bag, &mut ev).is_none()); w.tick(f32::NAN, &noon(1), Vec3::NAN, W, &vec![], &mut ev);
    assert!(w.floor(Vec3::NAN, 1.0, W).is_none()); assert_eq!(w.push(Vec3::NAN, 0.3, 1.8), Vec3::ZERO); let mut none = Villages::default(); none.tick(0.1, &noon(1), Vec3::ZERO, W, &vec![], &mut ev); assert!(none.missions().is_empty() && none.offers(0).is_empty());
}
/// Nothing that is said shouts, or has a hole left in it.
#[test]
fn words_are_plain() {
    let mut said = vec![]; for q in QUESTS { said.extend([q.title.to_string(), q.ask.to_string(), q.waiting.to_string(), q.thanks.to_string(), q.reply.to_string()]); said.extend(q.steps.iter().map(|s| s.label.to_string())); }
    let w = made(6); for v in &w.list { said.push(w.lore(v.id)); for d in 1..20 { for s in 0..JOBS { let q = w.quest(&job_id(v.id, d, s)).unwrap(); said.extend([q.ask.to_string(), q.thanks.to_string(), q.steps[0].label.to_string()]); } } }
    for p in 0..w.people.len() { let v = w.list.iter().position(|v| v.id == w.people[p].village).unwrap(); let mut w = w.clone(); for t in 0..9 { w.chat = Some(talk::Chat::at(w.people[p].id, t)); said.push(w.small_talk(p, v, 1, true)); said.push(w.news(v)); } }
    for s in &said { assert!(!s.contains(['!', '\u{2014}', '\u{2013}']), "{s}"); assert!(s.is_ascii() || s.chars().all(|c| c.is_alphanumeric() || c.is_ascii() || "·’‘“”".contains(c)), "{s}"); }
    for v in &w.list { assert!(!w.lore(v.id).contains('{')); }
}
/// Run by hand for what it costs: cargo test --release cost -- --ignored --nocapture
#[test]
#[ignore]
fn cost() {
    let t = std::time::Instant::now(); let mut w = made(1); println!("plan {:?} for {}", t.elapsed(), w.list.len()); let c = noon(1); let mut ev = Events::new();
    for (name, at) in [("far", vec3(1.0e5, 0.0, 0.0)), ("near", w.list[0].jetty)] { w.tick(0.016, &c, at, W, &vec![], &mut ev); let t = std::time::Instant::now(); for _ in 0..10000 { w.tick(0.016, &c, at, W, &vec![], &mut ev); } println!("{name} {:?} a tick", t.elapsed() / 10000); let t = std::time::Instant::now(); for _ in 0..10000 { std::hint::black_box((w.push(at, 0.3, 1.8), w.floor(at + Vec3::Y, 2.0, W))); } println!("{name} {:?} a floor and push", t.elapsed() / 10000); }
}
fn real(seed: u64, home: SeaId) -> Land { Land::new(std::sync::Arc::new(Atlas::new(seed, home)), vec![]) }
/// Runs a game's villages with nobody near until every one is founded: how many steps it took.
fn run_on(w: &mut Villages) -> usize { let mut n = 0; let mut ev = Events::new(); while w.more() { w.tick(1.0 / 60.0, &noon(1), vec3(1.0e5, 0.0, 0.0), W, &vec![], &mut ev); n += 1; assert!(n < 20000, "never done founding"); } n }
fn same(a: &Villages, b: &Villages) {
    assert_eq!(a.list.len(), b.list.len()); for (x, y) in a.list.iter().zip(&b.list) { assert_eq!((x.id, &x.name, x.pos, x.jetty, x.props.len(), x.kind), (y.id, &y.name, y.pos, y.jetty, y.props.len(), y.kind)); for (p, q) in x.props.iter().zip(&y.props) { assert_eq!((p.kind, p.pos, p.yaw, p.scale), (q.kind, q.pos, q.yaw, q.scale)); } }
    for (x, y) in a.sites.iter().zip(&b.sites) { assert_eq!((x.dive, x.drift, x.story), (y.dive, y.drift, y.story)); } for (x, y) in a.people.iter().zip(&b.people) { assert_eq!((x.id, &x.name, x.look), (y.id, &y.name, y.look)); }
}
/// What the real seas give and what founding them costs: cargo test --profile fast real_seas -- --ignored --nocapture
#[test]
#[ignore]
fn real_seas() {
    use std::time::{Duration, Instant};
    for seed in 0..6 {
        let land = real(seed, SeaId::Isles); let t = Instant::now(); land.sites(); let s = t.elapsed(); let t = Instant::now(); let mut w = Villages::default(); w.plan(&land.atlas, &land); println!("seed {seed}: {} at home in {:?}, of which choosing the raft's sites {s:?}", w.list.len(), t.elapsed());
        let mut all = vec![]; let mut ev = Events::new(); while w.more() { let t = Instant::now(); w.tick(1.0 / 60.0, &noon(1), vec3(1.0e5, 0.0, 0.0), W, &vec![], &mut ev); all.push(t.elapsed()); } all.sort(); println!("  then {} steps, {:?} in all, worst {:?}, 99 in 100 under {:?}", all.len(), all.iter().sum::<Duration>(), all.last().unwrap(), all[all.len() * 99 / 100]);
        let text = serde_json::to_string(&w).unwrap(); let mut b: Villages = serde_json::from_str(&text).unwrap(); let again = real(seed, SeaId::Isles); let t = Instant::now(); b.plan(&again.atlas, &again); println!("  loaded in {:?}", t.elapsed());
        for (id, mid) in &land.atlas.seas { if crate::seas::spec(*id).village.is_none() { continue; } let l: Vec<_> = w.list.iter().filter(|v| v.id / 4 == id.n() as u32).map(|v| format!("{} ({:?}, {:.0} m out, bed {:.1})", v.name, v.kind, v.pos.distance(*mid), land.height(v.pos.x, v.pos.y))).collect(); println!("  {id:?}: {}", l.join("; ")); }
    }
}
#[test]
fn the_real_seas_have_their_villages_and_a_spade_does_not_move_them() {
    let land = real(7, SeaId::Isles); let mut w = Villages::default(); w.plan(&land.atlas, &land); let home = w.list.len(); assert!(home >= 2 && w.list.iter().all(|v| v.id / 4 == SeaId::Isles.n() as u32));
    let j = w.list[0].jetty; run_on(&mut w); for k in CHAIN { assert!(w.story(k).is_some(), "no {k:?}"); } assert!(w.list.len() > home + 5);
    for (v, s) in w.list.iter().zip(&w.sites) { assert!(s.dive.y < -1.0 && s.dive.y > -14.0 || !s.story, "{}: {}", v.name, s.dive); assert!(land.height(v.jetty.x, v.jetty.z) < -0.8); for b in s.b.slabs.iter().filter(|b| b.drop == 0.0) { assert!(land.height(b.c.x, b.c.y) < b.top, "{} is under the ground", v.name); } }
    let dug = Land::new(land.atlas.clone(), vec![crate::land::Dig { at: [j.x, land.height(j.x, j.z), j.z], r: 3.0, ..Default::default() }]); let mut b = Villages::default(); b.plan(&dug.atlas, &dug);
    // Saved in the middle of founding and loaded again, the rest come out as they would have.
    let mut ev = Events::new(); for _ in 0..40 { b.tick(0.016, &noon(1), vec3(1.0e5, 0.0, 0.0), W, &vec![], &mut ev); } assert!(b.more());
    let text = serde_json::to_string(&b).unwrap(); let mut c: Villages = serde_json::from_str(&text).unwrap(); c.plan(&dug.atlas, &dug); same(&b, &c); run_on(&mut b); run_on(&mut c); same(&b, &w); same(&c, &w);
    // And when all are founded, a load stands them all up with none left to do.
    let text = serde_json::to_string(&w).unwrap(); let mut d: Villages = serde_json::from_str(&text).unwrap(); d.plan(&dug.atlas, &dug); assert!(!d.more()); same(&d, &w);
}
#[test]
fn a_save_from_before_plots_has_all_its_villages_at_once() {
    let land = real(7, SeaId::Isles); let mut w = Villages::default(); w.found.push(1); w.plan(&land.atlas, &land); assert!(!w.more() && w.list.len() > 7);
}
