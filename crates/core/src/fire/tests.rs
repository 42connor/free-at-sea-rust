use super::*;
use crate::{game::Game, input::{Input, NewWorld}};

/// Planks in a row, a metre and a half apart, with one left out: 0, 1.5, 3 | 6, 7.5.
fn row() -> Vec<Thing> { [0.0, 1.5, 3.0, 6.0, 7.5].iter().enumerate().map(|(n, &x)| Thing { pos: vec3(x, 1.0, 0.0), what: What::Growth(n as u64 + 1), fuel: 60.0, size: 1.0, quick: 1.0 }).collect() }
/// Burns for `secs`; gives which planks ever caught.
fn burn(b: &mut Blaze, air: Air, secs: f32, sea: f32) -> Vec<bool> {
    let planks = row(); let mut rng = Rng::new(7); let mut done = vec![]; let mut caught = vec![false; planks.len()];
    let mut t = 0.0;
    while t < secs {
        b.step(1.0 / 30.0, &air, &mut rng, &mut |p, r, out| out.extend(planks.iter().filter(|q| q.pos.distance(p) <= r)), &|p| p.y < sea, &mut done);
        for (n, q) in planks.iter().enumerate() { if b.alight(&q.what) { caught[n] = true; } }
        assert!(b.flames.len() <= MOST && b.flames.iter().all(|f| f.pos.is_finite() && f.heat.is_finite() && f.fuel.is_finite()));
        t += 1.0 / 30.0;
    }
    caught
}
const STILL: Air = Air { wind: Vec2::ZERO, rain: 0.0, pace: 1.0 };

#[test]
fn it_spreads_plank_to_plank_and_stops_at_a_gap() {
    let mut b = Blaze::default();
    assert!(b.light(row()[0], 0.5));
    let caught = burn(&mut b, STILL, 400.0, -9.0);
    assert_eq!(caught, [true, true, true, false, false]);
    // All of it burnt out, and what is burnt does not catch again.
    assert!(b.flames.is_empty() && b.burnt.len() == 3);
    assert!(!b.light(row()[0], 0.5));
}
#[test]
fn a_gale_carries_it_over_the_gap_and_not_back_up_the_wind() {
    let mut b = Blaze::default();
    b.light(row()[2], 0.5);
    let caught = burn(&mut b, Air { wind: Vec2::new(20.0, 0.0), ..STILL }, 400.0, -9.0);
    assert!(caught[3] && caught[4], "{caught:?}");
    let mut b = Blaze::default();
    b.light(row()[3], 0.5);
    let caught = burn(&mut b, Air { wind: Vec2::new(20.0, 0.0), ..STILL }, 400.0, -9.0);
    assert_eq!(caught, [false, false, false, true, true]);
}
#[test]
fn rain_puts_it_out_and_nothing_more_catches() {
    let mut b = Blaze::default();
    b.light(row()[0], 1.0);
    let caught = burn(&mut b, Air { rain: 1.0, ..STILL }, 60.0, -9.0);
    assert_eq!(caught, [true, false, false, false, false]);
    // Put out, not burnt: the plank is still there to burn another day.
    assert!(b.flames.is_empty() && b.burnt.is_empty());
}
#[test]
fn easy_is_slower_than_hard() {
    let took = |pace: f32| { let mut n = 0; for seed in 0..40 { let mut b = Blaze::default(); b.light(row()[0], 1.0); let planks = row(); let mut rng = Rng::new(seed); let mut done = vec![]; while !b.alight(&planks[1].what) && n < 400_000 && !b.flames.is_empty() { b.step(1.0 / 30.0, &Air { pace, ..STILL }, &mut rng, &mut |p, r, out| out.extend(planks.iter().filter(|q| q.pos.distance(p) <= r)), &|_| false, &mut done); n += 1; } } n };
    let (easy, hard) = (took(pace(Difficulty::Easy)), took(pace(Difficulty::Hard)));
    assert!(easy > hard * 2, "{easy} {hard}");
}
#[test]
fn the_sea_has_it_and_the_pool_is_bounded() {
    let mut b = Blaze::default();
    b.light(row()[0], 1.0);
    burn(&mut b, STILL, 0.1, 5.0);
    assert!(b.flames.is_empty());
    for n in 0..200u64 { b.light(Thing { pos: vec3(n as f32 * 9.0, 1.0, 0.0), what: What::Growth(1000 + n), fuel: 20.0, size: 1.0, quick: 1.0 }, 1.0); b.light(Thing { pos: Vec3::ZERO, what: What::Grass(n), fuel: 5.0, size: 0.5, quick: 1.0 }, 1.0); }
    assert_eq!(b.flames.len(), MOST);
    assert!(b.flames.iter().filter(|f| f.what.small()).count() <= SMALL);
    assert!(!b.light(Thing { pos: Vec3::splat(f32::NAN), what: What::Growth(1), fuel: 1.0, size: 1.0, quick: 1.0 }, 1.0));
    assert!(b.cool(Vec3::ZERO, 1.0, 2.0) && !b.flames.iter().any(|f| f.what.small()));
}
fn game(difficulty: Difficulty) -> Game { Game::new(NewWorld { seed: "tinder".into(), sea: SeaId::Isles, difficulty, name: "A".into(), look: 0, site: 0 }) }
#[test]
fn a_deck_burns_and_says_so_and_a_save_keeps_it() {
    let mut g = game(Difficulty::Medium);
    for _ in 0..5 { g.tick(1.0 / 30.0, &Input::default()); }
    g.weather.set(crate::weather::Kind::Clear, 9000.0); g.weather.rain = 0.0;
    let parts = |g: &Game| g.works.list.iter().map(|s| s.parts.len()).sum::<usize>();
    let before = parts(&g);
    let at = g.body.pos; let mut ev = vec![];
    assert!(wooden(PartId::Floor, 0) && !wooden(PartId::Floor, 1) && !wooden(PartId::Float, 0) && !wooden(PartId::Tank, 0));
    assert!(ignite(&mut g, at, 1.5, &mut ev), "there is a plank deck underfoot");
    assert!(ev.iter().any(|e| matches!(e, Event::News(t, _) if t == "Your deck is alight")), "{ev:?}");
    assert!(g.lights().iter().any(|l| l.0.distance(at) < 4.0 && l.1 > 3.0), "what burns gives light");
    // Old saves have no fire in them, and new ones keep it.
    let s = serde_json::to_string(&g.save()).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&s).unwrap();
    assert_eq!(Game::load(serde_json::from_value(v.clone()).unwrap()).blaze.flames.len(), 1);
    v.as_object_mut().unwrap().remove("blaze"); v.as_object_mut().unwrap().remove("fight");
    let old = Game::load(serde_json::from_value(v).unwrap());
    assert!(old.blaze.flames.is_empty() && old.fight.shots.is_empty());
    // Left alone, it takes more of the raft; and it never takes the last of the deck.
    g.body.pos += vec3(300.0, 0.0, 300.0);
    for _ in 0..30 * 400 { g.tick(1.0 / 30.0, &Input::default()); g.weather.rain = 0.0; assert!(g.blaze.flames.len() <= MOST); }
    assert!(parts(&g) < before, "{} {before}", parts(&g));
    assert!(g.works.list.iter().any(|s| s.parts.iter().any(|q| matches!(q.id, PartId::Floor | PartId::Float))), "there is always something left to stand on");
}
#[test]
fn a_blow_beats_it_out_and_standing_in_it_hurts() {
    let mut g = game(Difficulty::Hard);
    for _ in 0..5 { g.tick(1.0 / 30.0, &Input::default()); }
    g.weather.rain = 0.0;
    let at = g.body.pos; let mut ev = vec![];
    assert!(ignite(&mut g, at, 1.5, &mut ev));
    for f in &mut g.blaze.flames { f.heat = 1.0; f.pos = at; }
    let lives = g.body.lives;
    for _ in 0..90 { let on = g.blaze.flames[0].pos; g.body.pos = on.with_y(g.body.pos.y); g.tick(1.0 / 30.0, &Input::default()); g.weather.rain = 0.0; for f in &mut g.blaze.flames { f.fuel = 30.0; } }
    assert!(g.body.lives < lives || g.body.armour > 0, "the fire bites");
    while beat(&mut g, at, 3.0, &mut ev) {}
    assert!(g.blaze.nearest(at, 3.0).is_none());
}
