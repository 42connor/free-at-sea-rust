use super::*;
use crate::{game::Game, input::{Difficulty, NewWorld}, kit};

fn game() -> Game { let mut g = Game::new(NewWorld { seed: "fletch".into(), sea: SeaId::Isles, difficulty: Difficulty::Medium, name: "A".into(), look: 0, site: 0 }); for _ in 0..5 { g.tick(1.0 / 30.0, &Input::default()); } g }
const DT: f32 = 1.0 / 30.0;

#[test]
fn a_shot_goes_where_physics_says() {
    // With drag k a second: v(t) = (v0 + g/k) e^(-kt) - g/k downward, and the place is its sum.
    let (k, v0) = (0.03f32, vec3(30.0, 22.0, 0.0));
    let mut s = Shot { kind: Kind::Arrow, pos: Vec3::ZERO, vel: v0, dir: Vec3::X, lies: Lies::Flying, age: 0.0, lit: false, spent: false };
    let dt = 1.0 / 240.0; let mut t = 0.0;
    while t < 3.0 { s.fall(dt, false); s.pos += s.vel * dt; t += dt; }
    let e = (-k * t).exp();
    let want = vec3(v0.x / k * (1.0 - e), (v0.y + G / k) / k * (1.0 - e) - G / k * t, 0.0);
    assert!(s.pos.distance(want) < 0.25, "{} {want}", s.pos);
    // It points the way it goes: down, by now.
    assert!(s.dir.y < -0.1 && (s.dir.length() - 1.0).abs() < 1e-3);
    // In the water it is stopped within a few metres.
    let mut w = Shot { pos: Vec3::ZERO, vel: vec3(40.0, -10.0, 0.0), ..s };
    for _ in 0..240 { w.fall(dt, true); w.pos += w.vel * dt; }
    assert!(w.pos.length() < 16.0 && w.vel.length() < 3.0, "{} {}", w.pos, w.vel);
}
#[test]
fn it_sticks_in_the_deck_and_is_taken_up_again() {
    let mut g = game(); let mut ev = vec![];
    let deck = g.body.pos.y;
    let from = g.body.pos + vec3(0.3, 1.5, 0.2);
    g.body.pos += vec3(0.0, 0.0, 40.0);
    g.fight.loose(Kind::Arrow, from, vec3(2.0, -30.0, 0.0), false);
    for _ in 0..60 { fly(&mut g, DT, &mut ev); }
    let s = g.fight.shots[0];
    assert_eq!(s.lies, Lies::Stuck);
    assert!((s.pos.y - deck).abs() < 0.4 && s.pos.distance(from) < 2.5, "{} {deck}", s.pos);
    assert!(s.dir.y < -0.9, "it stands in the board as it went in");
    // Come back to it, and it is in the bag.
    g.body.pos = s.pos + vec3(0.5, 0.0, 0.0);
    fly(&mut g, DT, &mut ev);
    assert!(g.fight.shots.is_empty() && g.body.bag.get(Item::Arrow) == 1);
    assert!(ev.iter().any(|e| matches!(e, Event::Took(Item::Arrow, 1, _))));
}
#[test]
fn it_splashes_slows_and_floats() {
    let mut g = game(); let mut ev = vec![];
    let home = g.body.pos;
    let from = (0..64).map(|n| home + vec3((n as f32).cos(), 0.0, (n as f32).sin()) * (30.0 + 6.0 * n as f32)).find(|p| g.land.height(p.x, p.z) < -9.0).expect("open water off the raft") + Vec3::Y * 6.0;
    g.body.pos = from + vec3(0.0, 0.0, 30.0);
    g.fight.loose(Kind::Bolt, from, vec3(5.0, -18.0, 0.0), true);
    for _ in 0..600 { fly(&mut g, DT, &mut ev); }
    let s = g.fight.shots[0];
    assert_eq!(s.lies, Lies::Afloat);
    assert!(!s.lit && (s.pos.y - g.water().height(s.pos.x, s.pos.z)).abs() < 0.05 && s.pos.distance(from.with_y(0.0)) < 12.0, "{}", s.pos);
    assert!(ev.iter().any(|e| matches!(e, Event::Splash(..))));
}
#[test]
fn the_pool_is_never_overrun() {
    let mut f = Fight::default();
    for n in 0..200 { f.loose(Kind::Arrow, Vec3::Y * n as f32, Vec3::X, false); f.loose(Kind::Bolt, Vec3::splat(f32::NAN), Vec3::X, false); }
    assert_eq!(f.shots.len(), MOST);
    assert!(f.shots.iter().all(|s| s.pos.is_finite()) && f.shots[MOST - 1].pos.y == 199.0);
}
#[test]
fn the_bow_is_drawn_and_loosed_and_the_crossbow_wound() {
    let mut g = game();
    g.progress.learned.push("bow".into()); g.progress.learned.push("crossbow".into());
    assert!(g.progress.tools().contains(&Tool::Bow) && g.progress.tools().contains(&Tool::Crossbow));
    g.body.tool = Tool::Bow; g.body.pitch = 0.5;
    let up = Input { pitch: 0.5, yaw: g.body.yaw, ..Input::default() }; let held = Input { main: true, ..up };
    // Nothing to shoot: nothing is drawn. A handful is made in the hand.
    for _ in 0..10 { g.tick(DT, &held); }
    assert!(g.fight.shots.is_empty() && g.hud().aim == Some(0.0));
    g.tick(DT, &up);
    g.body.bag.add(Item::Wood, 1); g.body.bag.add(Item::Stone, 1);
    assert!(g.hud().prompts.iter().any(|p| p.act == Act::Make && p.no.is_empty()), "{:?}", g.hud().prompts);
    g.act(Act::Make);
    assert_eq!((g.body.bag.get(Item::Arrow), g.body.bag.get(Item::Wood)), (ARROWS.1, 0));
    // A short pull and a long one.
    for _ in 0..8 { g.tick(DT, &held); }
    let part = g.hud().aim.unwrap(); assert!(part > 0.1 && part < 0.5);
    g.tick(DT, &up);
    let weak = g.fight.shots[0].vel.length();
    for _ in 0..45 { g.tick(DT, &held); }
    assert_eq!(g.hud().aim, Some(1.0));
    g.tick(DT, &up);
    let full = g.fight.shots[1].vel.length();
    assert!(weak < full * 0.7 && (full - ARROW).abs() < 4.0, "{weak} {full}");
    assert_eq!(g.body.bag.get(Item::Arrow), ARROWS.1 - 2);
    assert!(g.fight.shots[1].vel.normalize().dot(g.body.look()) > 0.97);
    // The crossbow winds by itself and shoots at a press, once.
    g.body.tool = Tool::Crossbow; g.body.bag.add(Item::Bolt, 2);
    g.tick(DT, &held); g.tick(DT, &up);
    assert_eq!(g.fight.shots.len(), 2, "not wound yet");
    for _ in 0..60 { g.tick(DT, &up); }
    assert_eq!(g.hud().aim, Some(1.0));
    for _ in 0..10 { g.tick(DT, &held); }
    assert_eq!((g.fight.shots.len(), g.body.bag.get(Item::Bolt)), (3, 1));
    assert!((g.fight.shots[2].vel.length() - BOLT).abs() < 4.0);
}
#[test]
fn every_tool_is_a_weapon_of_its_own() {
    let p = |t: Tool| blow(t).map(|b| b.power);
    assert_eq!((p(Tool::Hand), p(Tool::Knife), p(Tool::Shovel), p(Tool::Spear)), (Some(1.0), Some(2.0), Some(3.0), Some(4.0)));
    assert!(blow(Tool::Shovel).unwrap().time > blow(Tool::Knife).unwrap().time && blow(Tool::Spear).unwrap().reach > blow(Tool::Shovel).unwrap().reach);
    assert!(blow(Tool::Telescope).is_none() && blow(Tool::Bow).is_none());
    assert_eq!((Kind::Arrow.power(), Kind::Bolt.power()), (4.0, 7.0));
    // A swing is seen, and a lit torch sets the deck alight.
    let mut g = game();
    g.weather.rain = 0.0;
    g.body.tool = Tool::Torch; g.body.lit = true; g.body.torch = 60.0; g.body.pitch = -1.2;
    let held = Input { main: true, pitch: -1.2, yaw: g.body.yaw, ..Input::default() };
    g.tick(DT, &held);
    assert!(g.body.swing > 0.8);
    assert!(!g.blaze.flames.is_empty(), "the torch lights the plank it is swung at");
    let _ = kit::DECK_Y;
}
