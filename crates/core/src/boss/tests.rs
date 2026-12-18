use super::*;
use crate::input::{Difficulty, Input, NewWorld};

fn game(d: Difficulty) -> Game { Game::new(NewWorld { seed: "bosses".into(), sea: SeaId::Isles, difficulty: d, name: "T".into(), look: 0, site: 0 }) }
fn id_of(n: &str) -> BossId { BossId::from_id(n).unwrap() }
/// Shoots the first thing of it that can be struck, from three metres off. False if nothing of it is to be found just now.
fn shoot(g: &mut Game, power: f32, ev: &mut Events) -> bool {
    let Some(t) = g.bosses.targets.first().copied() else { return false };
    let from = t.c + vec3(0.0, 0.5, 3.0 + t.r);
    g.bosses.hurt(from, t.c - from, 30.0, power, ev)
}

#[test]
fn names_and_titles_agree() {
    assert_eq!(Bosses::NAMES.len(), BossId::COUNT);
    for (n, id) in Bosses::NAMES.iter().zip(BossId::ALL) { assert_eq!(*n, id.id()); assert_eq!(Bosses::title(n), Some(spec(*id).title)); assert_eq!(spec(*id).id, *id); let s = spec(*id); assert!((150.0..=600.0).contains(&s.health)); }
    assert_eq!(Bosses::title("nobody"), None); assert_eq!(Bosses::title(" Kraken "), Some("The Kraken"));
    // Words shown to a player: plain.
    for id in BossId::ALL { let s = spec(*id); for w in [s.title, s.lore, s.how, s.rumour, s.sign, s.fall, s.trophy, s.trophy_text, s.words[0], s.words[1], s.words[2]] { assert!(!w.is_empty() && !w.contains('!') && !w.contains('\u{2014}'), "{w}"); } }
}
#[test]
fn no_name_panics() {
    let mut g = game(Difficulty::Creative); let mut ev = vec![];
    for n in ["", " ", "KRAKEN", "kraken ", "old scar", "\u{1F480}", "spawn\0", &"x".repeat(5000), "list", "-1", "colossus"] {
        match g.bosses.spawn(n, g.body.pos, &mut ev) { Ok(line) => assert!(!line.is_empty()), Err(why) => assert!(why.contains("kraken") && why.contains("spawn"), "{why}") }
        g.tick_bosses(0.03, &mut ev);
    }
    assert!(g.bosses.spawn("roc", Vec3::NAN, &mut ev).is_ok()); g.tick_bosses(0.03, &mut ev);
    assert!(g.bosses.awake.as_ref().unwrap().pos.is_finite());
    for bad in [Vec3::NAN, Vec3::INFINITY, Vec3::ZERO] { assert!(!g.bosses.hurt(bad, bad, f32::NAN, 5.0, &mut ev)); assert!(!g.bosses.hurt(Vec3::ZERO, bad, 5.0, f32::INFINITY, &mut ev)); }
    g.tick_bosses(f32::NAN, &mut ev); g.tick_bosses(-1.0, &mut ev); g.tick_bosses(1e9, &mut ev);
    assert!(g.bosses.locate(Vec3::NAN).is_some());
}
#[test]
fn each_is_fought_to_the_end() {
    for name in Bosses::NAMES {
        let id = id_of(name); let s = spec(id); let mut g = game(Difficulty::Creative); let mut ev = vec![];
        // Out at sea for those of the sea, and at night for her who needs it.
        let line = g.bosses.spawn(name, g.body.pos, &mut ev).unwrap(); assert!(line.contains(s.title));
        assert!(ev.iter().any(|e| matches!(e, Event::Banner(t, _) if t == s.title)));
        assert!(!g.bosses.pieces.is_empty() || id == BossId::Wyrm, "{name} is drawn at once");
        let (mut seen, mut shots, mut t, mut n) = (1u8, 0, 0.0f32, 0);
        while g.bosses.awake.is_some() && t < 900.0 {
            g.tick_bosses(0.1, &mut ev); t += 0.1;
            assert!(g.bosses.pieces.iter().all(|p| p.pos.is_finite() && p.rot.is_finite()), "{name}");
            let before = g.bosses.awake.as_ref().map(|b| b.share());
            n += 1; if n % 5 == 0 && shoot(&mut g, 7.0, &mut ev) { shots += 1; }
            if let (Some(b), Some(was)) = (&g.bosses.awake, before) {
                assert!(b.share() <= was + 1e-4, "{name}: a blow never heals");
                if b.phase > seen {
                    // A phase comes when its health says so, and is told once.
                    assert_eq!(b.phase, seen + 1, "{name} skips no phase by one bolt"); seen = b.phase;
                    let k = b.share(); let step = 7.0 * 3.0 / s.health;
                    match (id, seen) { (BossId::Kraken, 2) => assert!(k < 0.6 || b.parts.iter().filter(|a| **a <= 0.0).count() >= 3), (BossId::Kraken, _) => assert!(k < 0.25 && k > 0.25 - step), (_, 2) => assert!(k < 0.67 && k > 0.67 - step, "{name} {k}"), _ => assert!(k < 0.34 && k > 0.34 - step, "{name} {k}") }
                    assert_eq!(ev.iter().filter(|e| matches!(e, Event::BossPhase(n, p) if n == name && *p == seen)).count(), 1, "{name}");
                }
            }
        }
        assert!(g.bosses.awake.is_none(), "{name} still stands after {t:.0} s and {shots} bolts"); assert_eq!(seen, 3, "{name}");
        assert!(g.bosses.slain.contains(&id) && ev.iter().any(|e| matches!(e, Event::BossDown(n) if n == name)));
        assert!(g.bosses.pace() < 1.0, "the world slows at the kill");
        assert!(shots as f32 * 7.0 * 3.0 >= s.health, "{name} fell to {shots} bolts"); assert!(t > 12.0, "{name} is no fight: {t} s");
        // What it leaves.
        let had = g.body.bag.total() + g.body.store.total();
        for _ in 0..40 { g.tick_bosses(0.1, &mut ev); }
        assert!(ev.iter().any(|e| *e == Event::GotRelic(s.relic)), "{name}"); assert!(g.bosses.pace() == 1.0);
        assert_eq!(g.charms.known.len(), 1, "{name} leaves a book");
        for (i, n) in s.loot { assert!(ev.iter().any(|e| matches!(e, Event::Took(j, m, _) if j == i && m == n)), "{name}"); }
        assert!(g.body.bag.total() + g.body.store.total() > had || g.creative());
        for _ in 0..60 { g.tick_bosses(0.1, &mut ev); }
        assert!(g.bosses.fallen.is_none());
        println!("{name}: {t:.0} s, {shots} bolts");
    }
}
#[test]
fn saved_and_loaded_in_the_middle() {
    for name in Bosses::NAMES {
        let mut g = game(Difficulty::Creative); let mut ev = vec![];
        g.bosses.spawn(name, g.body.pos, &mut ev).unwrap();
        let mut hit = 0; for _ in 0..600 { g.tick_bosses(0.1, &mut ev); if shoot(&mut g, 7.0, &mut ev) { hit += 1; if hit >= 6 { break; } } }
        assert!(hit >= 6, "{name}");
        let b = g.bosses.awake.clone().unwrap(); assert!(b.health < spec(b.id).health);
        let text = serde_json::to_string(&g.save()).unwrap();
        let mut back = Game::load(serde_json::from_str(&text).unwrap());
        let c = back.bosses.awake.clone().unwrap();
        assert_eq!((c.id, c.phase, c.parts.clone()), (b.id, b.phase, b.parts.clone())); assert!((c.health - b.health).abs() < 1e-3 && c.pos.distance(b.pos) < 1e-3);
        for _ in 0..50 { back.tick_bosses(0.1, &mut ev); } assert!(back.bosses.awake.is_some());
    }
    // A save from before there were any.
    let g = game(Difficulty::Medium); let mut v: serde_json::Value = serde_json::to_value(g.save()).unwrap(); v.as_object_mut().unwrap().remove("bosses");
    let g = Game::load(serde_json::from_value(v).unwrap()); assert!(g.bosses.awake.is_none() && g.bosses.slain.is_empty());
    // And one whose boss was written by something else.
    let odd: Bosses = serde_json::from_str(r#"{"slain":["kraken","kraken"],"heard":[],"awake":{"id":"colossus","pos":[0,0,0],"yaw":0,"health":1e9,"phase":9,"parts":[],"home":[0,0,0],"forced":true}}"#).unwrap();
    let mut g = game(Difficulty::Creative); g.bosses = odd; let mut ev = vec![]; for _ in 0..30 { g.tick_bosses(0.1, &mut ev); shoot(&mut g, 4.0, &mut ev); }
}
#[test]
fn a_lost_fight_leaves_it_mending() {
    let mut g = game(Difficulty::Creative); let mut ev = vec![];
    g.bosses.spawn("captain", g.body.pos, &mut ev).unwrap();
    let mut hit = 0; for _ in 0..900 { g.tick_bosses(0.1, &mut ev); if shoot(&mut g, 7.0, &mut ev) { hit += 1; } if g.bosses.awake.as_ref().unwrap().share() < 0.8 { break; } }
    let low = g.bosses.awake.as_ref().unwrap().health; assert!(low < 0.8 * spec(BossId::Captain).health, "{hit}");
    assert!(g.bosses.bar(g.body.pos).is_some_and(|b| b.0 == "The Drowned Captain" && b.1 < 0.8 && !b.2.is_empty()));
    g.body.pos += vec3(900.0, 0.0, 0.0);
    for _ in 0..150 { g.tick_bosses(0.1, &mut ev); }
    let b = g.bosses.awake.as_ref().expect("still there"); assert!(b.health > low + 10.0 && b.health < spec(b.id).health);
    for _ in 0..2400 { g.tick_bosses(0.1, &mut ev); }
    assert!(g.bosses.awake.is_none() && g.bosses.slain.is_empty(), "whole again, it sleeps");
}
#[test]
fn they_do_real_harm() {
    // Stood still before each of those that come to you, a life goes; in Creative none does.
    for name in ["captain", "colossus", "kraken", "wyrm"] {
        let mut g = game(Difficulty::Medium); let mut ev = vec![]; let lives = g.body.lives;
        g.bosses.spawn(name, g.body.pos, &mut ev).unwrap();
        let mut t = 0.0; while t < 90.0 && (g.body.lives, g.body.armour) == (lives, 0) { g.tick_bosses(0.05, &mut ev); g.body.sit(0.05, &crate::body::Around { rough: 0.0, cold: 0.0, night: 0.0, creative: false, hunger: 1.0, fire: false }); t += 0.05; }
        assert!(g.body.lives < lives, "{name} never touched them in {t} s"); assert!(ev.iter().any(|e| matches!(e, Event::LostLife(w) if w == spec(id_of(name)).title)));
        // It was shown first: a ring lay there before the blow.
        let mut g = game(Difficulty::Creative); g.bosses.spawn(name, g.body.pos, &mut ev).unwrap(); let (lives, mut ring) = (g.body.lives, false);
        for _ in 0..600 { g.tick_bosses(0.05, &mut ev); ring |= g.bosses.pieces.iter().any(|p| matches!(p.look, Look::Ring(_))); }
        assert!(ring, "{name}"); assert_eq!(g.body.lives, lives);
    }
}
#[test]
fn each_has_its_lair_and_wakes_there() {
    let mut g = game(Difficulty::Creative); let mut ev = vec![];
    for _ in 0..12 { g.tick_bosses(0.03, &mut ev); }
    for id in BossId::ALL { let p = g.bosses.lair(*id).unwrap(); assert!(p.is_finite()); let h = g.land.height(p.x, p.z); println!("{:10} lair {:6.0} {:6.0}  ground {h:6.1}  {:?}", id.id(), p.x, p.z, g.atlas.at(p.x, p.z)); }
    let (name, at) = g.bosses.locate(g.body.pos).unwrap(); assert!(!name.is_empty() && at.is_finite());
    // Old Scar lies in the home sea, and not on top of the raft.
    let scar = g.bosses.lair(BossId::OldScar).unwrap(); assert!(flat(scar - g.home()) > 250.0 && g.land.height(scar.x, scar.z) < -2.0);
    // Near it, its sign is told; at it, it wakes.
    g.body.pos = scar + vec3(200.0, 0.0, 0.0); ev.clear(); g.tick_bosses(0.03, &mut ev);
    assert!(ev.iter().any(|e| matches!(e, Event::News(t, _) if t == spec(BossId::OldScar).sign)) && g.bosses.heard.contains(&BossId::OldScar) && g.bosses.awake.is_none());
    assert!(g.bosses.pieces.iter().any(|p| p.look == Look::Sign(BossId::OldScar)));
    let mut blips = vec![]; g.bosses.blips(g.body.pos, 0.0, &mut blips); assert!(blips.iter().any(|b| b.label == "Old Scar"));
    g.body.pos = scar + vec3(20.0, 0.0, 0.0); g.tick_bosses(0.03, &mut ev);
    assert!(g.bosses.awake.as_ref().is_some_and(|b| b.id == BossId::OldScar && !b.forced));
    // The Gaunt Mother keeps to the dark.
    let mut g = game(Difficulty::Creative); for _ in 0..12 { g.tick_bosses(0.03, &mut ev); }
    let den = g.bosses.lair(BossId::Mother).unwrap(); g.body.pos = den + vec3(8.0, 0.0, 0.0);
    g.clock.at = 0.3; g.tick_bosses(0.03, &mut ev); assert!(g.bosses.awake.is_none());
    g.clock.at = 0.8; g.tick_bosses(0.03, &mut ev); assert!(g.bosses.awake.as_ref().is_some_and(|b| b.id == BossId::Mother));
}
#[test]
fn the_game_steps_them() {
    let mut g = game(Difficulty::Creative); let mut ev = vec![];
    g.bosses.spawn("oldscar", g.body.pos, &mut ev).unwrap();
    let was = g.bosses.awake.as_ref().unwrap().pos;
    for _ in 0..60 { g.tick(1.0 / 30.0, &Input::default()); }
    assert!(g.bosses.awake.as_ref().unwrap().pos.distance(was) > 1.0 && !g.bosses.pieces.is_empty());
    assert!(g.hud().boss.is_some_and(|b| b.0 == "Old Scar" && b.1 == 1.0));
}
#[test]
fn a_light_holds_the_mother_and_fire_burns_her() {
    let mut g = game(Difficulty::Creative); let mut ev = vec![]; g.clock.at = 0.8;
    g.bosses.spawn("mother", g.body.pos, &mut ev).unwrap(); g.tick_bosses(0.05, &mut ev);
    let at = g.bosses.awake.as_ref().unwrap().pos;
    g.fires.push((at, 200.0));
    let was = g.bosses.awake.as_ref().unwrap().health;
    for _ in 0..120 { g.tick_bosses(0.05, &mut ev); }
    let b = g.bosses.awake.as_ref().unwrap(); assert!(b.health < was - 3.0, "fire burns her"); assert!(flat(b.pos - at) > 3.0, "and she backs out of its light");
}
#[test]
fn called_up_at_the_raft_each_comes_at_you() {
    // As /spawnboss leaves them: from the raft, in the game's own step, every one shows a blow coming within a quarter of a minute, near enough to see.
    for seed in ["shot", "bosses"] { for name in Bosses::NAMES {
        let mut g = Game::new(NewWorld { seed: seed.into(), sea: SeaId::Isles, difficulty: Difficulty::Creative, name: "T".into(), look: 0, site: 0 }); let mut ev = vec![]; g.clock.at = 0.85;
        let ahead = g.body.pos + crate::math::ahead(g.body.yaw) * 22.0; g.bosses.spawn(name, ahead, &mut ev).unwrap();
        let (mut ring, mut near, mut n) = (None, f32::MAX, 0);
        while n < 900 && ring.is_none() { g.tick(1.0 / 60.0, &Input::default()); n += 1; let b = g.bosses.awake.as_ref().expect("still up"); near = near.min(b.pos.distance(g.body.pos)); if let Some(r) = g.bosses.pieces.iter().find(|p| p.look == Look::Ring(0)) { ring = Some(r.pos); } }
        let b = g.bosses.awake.as_ref().unwrap(); println!("{seed} {name:9} ring after {:4.1} s at {:?}, it is {:5.1} m off (nearest {near:5.1}), {} pieces", n as f32 / 60.0, ring.map(|r| (r - g.body.pos).round()), b.pos.distance(g.body.pos), g.bosses.pieces.len());
        assert!(ring.is_some_and(|r| flat(r - g.body.pos) < 20.0), "{seed}: {name} never came"); assert!(g.bosses.pieces.len() > 2, "{name}");
    } }
}
