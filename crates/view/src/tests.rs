use super::*;
use fas_core::{event::Cue, input::{Act, Difficulty, Input, NewWorld}};
fn game() -> Game { Game::new(NewWorld { seed: "view".into(), sea: SeaId::Isles, difficulty: Difficulty::Creative, name: "T".into(), look: 0, site: 0 }) }
fn view() -> View { View::new(Arc::new(Library::build())) }
fn is_structure(k: &SetKey) -> bool { k.0 >> 56 == 2 }

#[test]
fn a_structure_is_sent_once_and_again_only_when_changed() {
    let (mut g, mut v) = (game(), view());
    let sets = |f: Frame| f.uploads.iter().filter(|u| matches!(u, Upload::Set(k, _) if is_structure(k))).count();
    assert_eq!(sets(v.frame(&g, 0.016)), g.works.list.len());
    for _ in 0..5 { assert_eq!(sets(v.frame(&g, 0.016)), 0); }
    g.works.list[0].parts.pop();
    g.works.list[0].rev += 1;
    assert_eq!(sets(v.frame(&g, 0.016)), 1);
    let id = g.works.list[0].id;
    g.works.list.clear();
    let f = v.frame(&g, 0.016);
    assert!(f.uploads.iter().any(|u| matches!(u, Upload::DropSet(k) if *k == built::structure_key(id))) && f.set_roots.is_empty());
}
#[test]
fn another_world_lets_the_old_go_first() {
    let (a, b, mut v) = (game(), game(), view());
    v.frame(&a, 0.016);
    let f = v.frame(&b, 0.016);
    let drop = f.uploads.iter().position(|u| matches!(u, Upload::DropSet(k) if is_structure(k)));
    let set = f.uploads.iter().position(|u| matches!(u, Upload::Set(k, _) if is_structure(k)));
    assert!(drop.is_some() && drop < set);
}
#[test]
fn unbuilt_parts_are_ghosts_not_in_the_set() {
    let (mut g, mut v) = (game(), view());
    let n = g.works.list[0].parts.len();
    g.works.list[0].parts[0].built = 0.0;
    let f = v.frame(&g, 0.016);
    let set: usize = f.uploads.iter().map(|u| match u { Upload::Set(k, s) if *k == built::structure_key(g.works.list[0].id) => s.iter().map(|m| m.1.len()).sum(), _ => 0 }).sum();
    assert_eq!(set, n - 1);
    assert!(f.draws.by_model.iter().flatten().any(|i| i.anim[2] & GHOST != 0));
}
#[test]
fn lights_are_nearest_first_and_few() {
    let (mut g, mut v) = (game(), view());
    for n in 0..40 { g.fires.push((g.body.pos + Vec3::X * (40 - n) as f32 * 3.0, 50.0)); }
    let eye = v.camera(&g).eye;
    let f = v.frame(&g, 0.016);
    assert_eq!(f.lights.len(), LIGHTS);
    assert!(f.lights.windows(2).all(|w| w[0].pos.distance(eye) <= w[1].pos.distance(eye)));
}
#[test]
fn a_sleeper_sees_the_dark_and_a_waker_the_day() {
    let (mut g, mut v) = (game(), view());
    g.body.mode = Mode::Asleep;
    for _ in 0..200 { v.tick(&g, &[], 0.016); }
    assert!(v.frame(&g, 0.016).dark > 0.85);
    g.body.mode = Mode::Foot;
    for _ in 0..300 { v.tick(&g, &[], 0.016); }
    assert!(v.frame(&g, 0.016).dark < 0.05);
}
#[test]
fn thunder_flashes() {
    let (g, mut v) = (game(), view());
    v.tick(&g, &[Event::Sound(Cue::Thunder, None, 1.0)], 0.016);
    assert!(v.frame(&g, 0.016).sky.flash > 0.9);
    for _ in 0..90 { v.tick(&g, &[], 0.016); }
    assert!(v.frame(&g, 0.016).sky.flash < 0.05);
}
/// Walks, turns, builds, sails and looks about in a live game: nothing drawn is ever not a number, and no list grows without end.
#[test]
fn a_played_game_is_drawn_whole() {
    let (mut g, mut v) = (game(), view());
    let dt = 1.0 / 60.0;
    for n in 0..1500 {
        let t = n as f32 * dt;
        let i = Input { walk: vec2((t * 0.7).sin(), 1.0), yaw: t * 0.5, pitch: (t * 0.9).sin(), main: n % 90 > 60, telescope: n % 500 > 400, up: n % 120 == 0, ..Default::default() };
        match n { 200 | 420 => g.act(Act::View), 500 => g.act(Act::Bar(0)), 700 => g.act(Act::EmptyHand), 800 => g.body.mode = Mode::Helm(0), 1200 => g.act(Act::Use), _ => {} }
        g.tick(dt, &i);
        let ev = std::mem::take(&mut g.events);
        v.tick(&g, &ev, dt);
        if n % 20 == 0 { for w in v.wanted(&g, 1) { let m = ground(g.land.mesh(w.key.lod, w.key.x, w.key.z)); v.meshed(w, m); } }
        let f = v.frame(&g, dt);
        assert!(f.camera.eye.is_finite() && f.camera.yaw.is_finite() && f.camera.fov > 0.01, "at {n}");
        assert!(f.draws.by_model.iter().chain(&f.hand.by_model).flatten().all(|i| i.rows.iter().flatten().all(|x| x.is_finite())), "at {n}");
        assert!(f.particles.len() <= spray::MOST + 110 && f.wakes.len() <= WAKES && f.lights.len() <= LIGHTS && (0.0..=1.0).contains(&f.dark));
        assert!(f.lights.iter().all(|l| l.pos.is_finite() && l.color.is_finite()) && f.sky.flash.is_finite());
    }
}
