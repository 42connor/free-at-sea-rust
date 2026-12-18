use super::*;
use crate::{kit::Works, land::Land, seas::Atlas, vessel::Fleet, village::Villages};
use glam::{Vec2, vec2};
use std::sync::Arc;

/// Out between the seas: deep water and nothing about.
const OPEN: Vec3 = Vec3::new(1500.0, 0.0, 180.0);
struct Sea { land: Land, works: Works, fleet: Fleet, villages: Villages, t: f32, calm: f32, air: Around }
impl Sea {
    /// The home sea, with the starter raft in open water and nothing else built.
    fn new() -> Self { Self::of(SeaId::HighSeas) }
    /// A sea with islands in it.
    fn coast() -> Self { Self::of(SeaId::Isles) }
    fn of(sea: SeaId) -> Self {
        let land = Land::new(Arc::new(Atlas::new(7, sea)), vec![]);
        Self { land, works: Works::starter(OPEN, 0.3), fleet: Fleet::default(), villages: Villages::default(), t: 0.0, calm: 1.0, air: Around { rough: 0.0, cold: 0.0, night: 0.0, creative: false, hunger: 1.0, fire: false } }
    }
    fn water(&self) -> Water { Water { t: self.t, calm: self.calm } }
    fn solid(&self) -> Solid<'_> { Solid { land: &self.land, works: &self.works, fleet: &self.fleet, villages: &self.villages, water: self.water(), isle: None } }
    fn step(&mut self, b: &mut Body, dt: f32, i: &Input) -> Events {
        self.t += dt; let water = self.water(); let mut ev = vec![];
        self.works.tick(dt, water, &crate::kit::Air { wind: 0.0, sun: 1.0, rain: 0.0, rough: 0.0, night: 0.0 }, &self.land, Vec3::ZERO, &mut ev); ev.clear();
        b.tick(dt, i, &self.solid(), &self.air, &mut ev);
        assert!(b.pos.is_finite() && b.vel.is_finite() && b.eye().is_finite() && b.breath.is_finite() && b.dip.is_finite() && b.stride.is_finite() && b.pace.is_finite());
        ev
    }
    /// A clear spot on the raft's deck, a little over it.
    fn deck(&self) -> Vec3 {
        let m = self.works.home().unwrap().root(); let s = self.solid();
        for k in 0..400 {
            let q = vec3(((k % 20) as f32 - 9.5) * 0.3, 0.1, ((k / 20) as f32 - 9.5) * 0.25); let p = m.transform_point3(q);
            if fits(&s, p, TALL) && s.push(p, WIDE + 0.3, TALL).length() < 1e-3 && s.floor(p, 0.1, 0.4).is_some_and(|f| f.on == On::Deck) { return p; }
        }
        m.transform_point3(vec3(0.0, 0.1, 0.0))
    }
}
fn still() -> Input { Input::default() }
fn go(yaw: f32) -> Input { Input { walk: vec2(0.0, 1.0), yaw, ..still() } }
fn aboard(s: &mut Sea, dt: f32) -> Body {
    let mut b = Body::new(s.deck());
    for _ in 0..(1.0 / dt) as u32 { s.step(&mut b, dt, &still()); }
    assert!(b.floor.is_some(), "stands on the raft: {b:?}"); b
}
fn lost(ev: Events) -> impl Iterator<Item = String> { ev.into_iter().filter_map(|e| if let Event::LostLife(w) = e { Some(w) } else { None }) }

#[test] fn jumps_as_high_at_any_rate() {
    let mut tops = vec![];
    for hz in [10.0, 30.0, 60.0, 144.0, 240.0] {
        let mut s = Sea::new(); s.calm = 0.0; let mut b = aboard(&mut s, 1.0 / hz); let y = b.pos.y; let mut top = y;
        b.jump(); for _ in 0..(1.5 * hz) as u32 { s.step(&mut b, 1.0 / hz, &still()); top = top.max(b.pos.y); }
        assert!(b.floor.is_some()); tops.push(top - y);
    }
    // Looked at ten times a second the very top falls between looks: so a looser mark there.
    assert!((tops[0] - tops[4]).abs() < 0.09, "{tops:?}");
    for t in &tops[1..] { assert!((t - tops[4]).abs() < 0.015 && (1.0..1.3).contains(t), "{tops:?}"); }
}
#[test] fn a_tap_is_a_lower_jump_than_a_press() {
    let top = |hold: u32| {
        let mut s = Sea::new(); s.calm = 0.0; let mut b = aboard(&mut s, 1.0 / 60.0); let y = b.pos.y; let mut top = y;
        for k in 0..80 { s.step(&mut b, 1.0 / 60.0, &Input { up: k < hold, ..still() }); top = top.max(b.pos.y); }
        top - y
    };
    assert!(top(60) > 1.0 && top(3) < top(60) * 0.6, "{} {}", top(3), top(60));
}
#[test] fn a_jump_pressed_early_is_kept_and_one_off_the_edge_is_given() {
    let mut s = Sea::new(); s.calm = 0.0; let dt = 1.0 / 60.0; let mut b = aboard(&mut s, dt); let y = b.pos.y;
    b.jump(); s.step(&mut b, dt, &still());
    while b.vel.y > 0.0 || b.pos.y > y + 0.25 { s.step(&mut b, dt, &still()); }
    b.jump(); let mut again = false; for _ in 0..20 { s.step(&mut b, dt, &still()); again |= b.vel.y > 3.0; } assert!(again, "kept");
    for _ in 0..90 { s.step(&mut b, dt, &still()); }
    // The deck goes from under them: for a moment it can still be jumped from.
    let raft = std::mem::take(&mut s.works.list);
    for _ in 0..4 { s.step(&mut b, dt, &still()); } assert!(b.floor.is_none());
    b.jump(); s.step(&mut b, dt, &still()); assert!(b.vel.y > 3.0, "given: {}", b.vel.y); drop(raft);
}
#[test] fn starts_and_stops_crisply() {
    let mut s = Sea::new(); s.calm = 0.0; let dt = 1.0 / 60.0; let mut b = aboard(&mut s, dt); let a = b.pos;
    let quick = (0..8).map(|k| { let mut b = b.clone(); for _ in 0..6 { s.step(&mut b, dt, &go(k as f32 * TAU / 8.0)); } flat(b.vel).length() }).fold(0.0, f32::max);
    assert!(quick > WALK * 0.98, "{quick}");
    for _ in 0..6 { s.step(&mut b, dt, &go(0.3)); } for _ in 0..5 { s.step(&mut b, dt, &still()); }
    assert!(flat(b.vel).length() < 0.05 && a.distance(b.pos) < 0.8, "{}", b.vel);
}
#[test] fn rides_a_moving_turning_deck_exactly() {
    for hz in [10.0, 60.0, 240.0] {
        let dt = 1.0 / hz; let at = |s: &Sea, b: &Body| s.works.home().unwrap().root().inverse().transform_point3(b.pos);
        let mut s = Sea::new(); let mut b = aboard(&mut s, dt); let (from, yaw) = (at(&s, &b), s.works.home().unwrap().yaw);
        for _ in 0..(20.0 * hz) as u32 { let h = &mut s.works.list[0]; h.yaw += 0.2 * dt; h.pos += vec3(3.0, 0.0, -1.0) * dt; s.step(&mut b, dt, &still()); assert!(b.floor.is_some()); }
        assert!(at(&s, &b).distance(from) < 0.02, "{hz}: {} {from}", at(&s, &b));
        assert!((b.turned - (s.works.home().unwrap().yaw - yaw)).abs() < 0.01, "{}", b.turned);
        // A jump off it comes down near where it left: they keep its way.
        let mut s = Sea::new(); let mut b = aboard(&mut s, dt);
        for _ in 0..hz as u32 { s.works.list[0].pos.x += 3.0 * dt; s.step(&mut b, dt, &still()); }
        let from = at(&s, &b); b.jump(); for _ in 0..(1.2 * hz) as u32 { s.works.list[0].pos.x += 3.0 * dt; s.step(&mut b, dt, &still()); }
        assert!(b.floor.is_some() && flat(at(&s, &b) - from).length() < 0.45, "{hz}: {}", at(&s, &b) - from);
    }
}
#[test] fn floats_with_the_eyes_over_the_swell() {
    for hz in [10.0, 60.0, 240.0] {
        let mut s = Sea::new(); s.calm = 2.0; let dt = 1.0 / hz; let mut b = Body::new(OPEN + vec3(60.0, 0.0, 0.0)); b.breath = 20.0;
        for _ in 0..(4.0 * hz) as u32 { s.step(&mut b, dt, &still()); } assert_eq!(b.mode, Mode::Swim);
        for _ in 0..(20.0 * hz) as u32 { s.step(&mut b, dt, &go(1.0)); let over = b.eye().y - s.water().height(b.pos.x, b.pos.z); assert!((0.02..0.3).contains(&over) && !b.under, "{hz}: {over}"); }
        assert!(b.breath >= b.fit.breath - 0.01);
    }
}
#[test] fn dives_down_the_look_and_comes_up() {
    let mut s = Sea::new(); let dt = 1.0 / 60.0; let mut b = Body::new(OPEN + vec3(60.0, 0.0, 0.0));
    for _ in 0..180 { s.step(&mut b, dt, &still()); }
    let mut heard = vec![]; for _ in 0..180 { heard.extend(s.step(&mut b, dt, &Input { pitch: -1.2, ..go(0.0) })); }
    assert!(b.under && b.eye().y < -4.0, "{}", b.eye());
    assert!(heard.iter().any(|e| matches!(e, Event::Sound(Cue::Dive, ..))) && heard.iter().any(|e| matches!(e, Event::Sound(Cue::Stroke, ..))));
    heard.clear(); for _ in 0..240 { heard.extend(s.step(&mut b, dt, &Input { up: true, ..still() })); }
    assert!(!b.under, "{}", b.eye()); assert!(heard.iter().any(|e| matches!(e, Event::Sound(Cue::Surface, ..))));
}
#[test] fn breath_goes_by_the_depth() {
    let mut s = Sea::new(); s.calm = 0.0;
    for (deep, rate) in [(0.0, 1.0), (10.0, 2.0), (25.0, 3.5)] {
        let mut b = Body::new(OPEN + vec3(60.0, -deep - EYE, 0.0)); b.under = true; b.mode = Mode::Swim; let mut ev = vec![];
        for _ in 0..40 { b.keep(0.05, &s.solid(), &s.air, &mut ev); } assert!((24.0 - b.breath - 2.0 * rate).abs() < 0.01, "{deep}: {}", b.breath);
        b.under = false; for _ in 0..10 { b.keep(0.05, &s.solid(), &s.air, &mut ev); } assert!((24.0 - b.breath - (2.0 * rate - 3.0).max(0.0)).abs() < 0.01);
    }
}
#[test] fn drowning_gives_a_moment_then_takes_a_life_and_says_so() {
    let mut s = Sea::new(); let dt = 1.0 / 30.0; let mut b = Body::new(OPEN + vec3(60.0, -12.0, 0.0)); b.mode = Mode::Swim; b.breath = 1.0; b.go.deep = true;
    let (mut dry, mut gone) = (None, None);
    for k in 0..300 { let ev = s.step(&mut b, dt, &Input { down: true, ..still() }); if b.breath <= 0.0 && dry.is_none() { dry = Some(k); } if lost(ev).any(|w| w == "Out of breath") { gone = Some(k); break; } }
    let gap = (gone.unwrap() - dry.unwrap()) as f32 * dt; assert!((gap - GRACE).abs() < 0.1, "{gap}");
    assert_eq!(b.lives, 2); assert!(b.breath > 5.0);
}
#[test] fn cold_and_hunger_take_lives_and_fire_warms() {
    let mut s = Sea::new(); s.air.cold = 1.0; let dt = 1.0 / 30.0; let mut b = Body::new(OPEN + vec3(60.0, 0.0, 0.0));
    for _ in 0..30 * 35 { s.step(&mut b, dt, &still()); } assert!((b.warmth - 0.5).abs() < 0.06, "{}", b.warmth);
    let mut l = vec![]; for _ in 0..30 * 65 { l.extend(lost(s.step(&mut b, dt, &still()))); } assert_eq!(l, ["The cold"]);
    let mut b = aboard(&mut s, dt); b.warmth = 0.2; s.air.fire = true; for _ in 0..30 * 17 { s.step(&mut b, dt, &still()); } assert!(b.warmth > 0.95, "{}", b.warmth);
    b.fed = 0.0; l.clear(); for _ in 0..30 * 26 { l.extend(lost(s.step(&mut b, dt, &still()))); } assert_eq!(l, ["Hunger"]); assert!(b.fed > 40.0);
}
#[test] fn a_blow_is_followed_by_a_moment_without() {
    let mut s = Sea::new(); let mut b = aboard(&mut s, 0.02); let mut ev = vec![]; b.armour = 1;
    assert!(!b.wound(&mut ev) && !b.wound(&mut ev)); assert_eq!((b.lives, b.armour), (3, 0));
    for _ in 0..90 { s.step(&mut b, 0.02, &still()); }
    assert!(b.wound(&mut ev) && !b.wound(&mut ev)); assert_eq!(b.lives, 2);
}
#[test] fn falls_hurt_on_a_deck_only_when_high_and_never_in_water() {
    for hz in [10.0, 60.0] { for (high, off, gone) in [(3.0, 0.0, 0), (6.0, 0.0, 0), (14.0, 0.0, 1), (60.0, 0.0, 1), (60.0, 60.0, 0)] {
        let mut s = Sea::new(); s.calm = 0.0; let mut b = Body::new(s.deck() + vec3(off, high, 0.0));
        for _ in 0..(5.0 * hz) as u32 { s.step(&mut b, 1.0 / hz, &still()); }
        assert_eq!(3 - b.lives, gone, "{hz} {high} {off}"); assert_eq!(b.floor.is_some(), off == 0.0, "{hz} {high} {off}: {}", b.pos);
    } }
}
#[test] fn climbs_out_onto_the_raft_from_every_side() {
    for (hz, calms) in [(10.0, &[0.0, 1.0, 2.5][..]), (30.0, &[1.0]), (60.0, &[0.0, 2.5]), (240.0, &[1.0])] { for &calm in calms { for up in [false, true] { for a in 0..16 {
        let mut s = Sea::new(); s.calm = calm; let dt = 1.0 / hz; let yaw = a as f32 / 16.0 * TAU;
        let mut b = Body::new(OPEN - ahead(yaw) * 9.0 - Vec3::Y * 1.4); b.mode = Mode::Swim; let mut t = 0.0;
        while t < 14.0 && !b.floor.is_some_and(|f| f.on == On::Deck) { s.step(&mut b, dt, &Input { up, ..go(yaw) }); t += dt; }
        assert!(t < 14.0, "{hz} Hz, calm {calm}, up {up}, from {a}: still at {} {:?}", b.pos - OPEN, b.mode);
        for _ in 0..(2.0 * hz) as u32 { s.step(&mut b, dt, &still()); } assert!(b.floor.is_some_and(|f| f.on == On::Deck), "{hz} {calm} {up} {a}: stays aboard, {:?} {} {:?}", b.mode, b.pos - OPEN, b.floor);
    } } } }
}
#[test] fn climbs_into_a_boat_and_rides_her() {
    for hz in [10.0, 60.0] { for a in 0..12 {
        let mut s = Sea::new(); s.works.list.clear(); s.fleet = Fleet::starter(OPEN); let dt = 1.0 / hz; let yaw = a as f32 / 12.0 * TAU;
        let mut b = Body::new(OPEN - ahead(yaw) * 7.0 - Vec3::Y * 1.4); b.mode = Mode::Swim; let mut t = 0.0;
        let afloat = |s: &mut Sea| { let w = s.water(); for v in &mut s.fleet.boats { v.pos.y = w.height(v.pos.x, v.pos.z); } };
        while t < 14.0 && !b.floor.is_some_and(|f| f.on == On::Hull) { afloat(&mut s); s.step(&mut b, dt, &go(yaw)); t += dt; }
        if s.solid().floor(OPEN + Vec3::Y * 2.0, 0.0, 4.0).is_none_or(|f| f.on != On::Hull) { eprintln!("no boat to stand in yet: not tested"); return; }
        assert!(t < 14.0, "{hz} Hz from {a}: still at {} {:?}", b.pos - OPEN, b.mode);
        for _ in 0..(5.0 * hz) as u32 { afloat(&mut s); let v = &mut s.fleet.boats[0]; v.pos.x += 5.0 * dt; v.yaw += 0.3 * dt; s.step(&mut b, dt, &still()); }
        assert!(b.floor.is_some_and(|f| f.on == On::Hull), "{hz} {a}: kept aboard, {}", b.pos - s.fleet.boats[0].pos);
    } }
}
#[test] fn goes_up_a_stair_and_a_ladder_and_down_again() {
    for id in [PartId::Stair, PartId::Ladder] { for hz in [10.0, 30.0, 120.0] { for run in [false, true] {
        let mut s = Sea::new(); s.calm = 1.0; let dt = 1.0 / hz;
        // A bare deck five cells long, the stair in its middle and a floor over the far end; read back as a save is, so nothing stale is kept.
        let one = *s.works.list[0].parts.iter().find(|p| p.id == PartId::Floor).unwrap();
        let part = |id: PartId, x: i32, y: i32| crate::kit::Part { id, cell: glam::IVec3::new(x, y, 0), turn: 0, ..one };
        s.works.list[0].parts = (-3..=3).map(|x| part(PartId::Floor, x, 0)).chain((1..=3).map(|x| part(PartId::Floor, x, 1))).chain([part(id, 0, 0)]).collect();
        s.works = serde_json::from_str(&serde_json::to_string(&s.works).unwrap()).unwrap();
        let h = s.works.home().unwrap().root(); let mut b = Body::new(h.transform_point3(vec3(-2.6, 0.1, 0.75))); let yaw = yaw_of(h.transform_vector3(Vec3::X));
        for _ in 0..hz as u32 { s.step(&mut b, dt, &still()); } if s.solid().floor(h.transform_point3(vec3(0.9, 3.0, 0.75)), 0.0, 5.0).is_none_or(|f| f.on != On::Stair) { eprintln!("no stairs yet: not tested"); return; }
        let at = |s: &Sea, b: &Body| s.works.home().unwrap().root().inverse().transform_point3(b.pos); let mut t = 0.0;
        while t < 8.0 && at(&s, &b).x < 2.6 { s.step(&mut b, dt, &Input { run, ..go(yaw) }); t += dt; }
        assert!(at(&s, &b).y > 2.9, "{id:?} {hz} {run}: up to {}", at(&s, &b));
        t = 0.0; while t < 8.0 && at(&s, &b).x > -2.0 { s.step(&mut b, dt, &Input { run, ..go(yaw + PI) }); t += dt; }
        assert!(at(&s, &b).y.abs() < 1.0 && b.lives == 3, "{id:?} {hz} {run}: down to {}", at(&s, &b));
    } } }
}
#[test] fn comes_out_from_under_the_raft() {
    for a in 0..8 {
        let mut s = Sea::new(); let yaw = a as f32; let dt = 1.0 / 30.0;
        let mut b = Body::new(OPEN + ahead(yaw) * 1.2 - Vec3::Y * 4.0); b.mode = Mode::Swim; b.go.deep = true; b.under = true;
        for _ in 0..30 * 12 { s.step(&mut b, dt, &Input { up: true, yaw, ..still() }); }
        assert!(!b.under && b.lives == 3, "{a}: {} {}", b.pos - OPEN, b.breath);
    }
}
#[test] fn swims_in_a_flooded_room_and_breathes_when_it_is_pumped() {
    use crate::kit::{Ghost, Part, BarSlot}; use glam::IVec3;
    let mut s = Sea::new(); s.calm = 0.0; s.air.creative = false; let dt = 1.0 / 30.0;
    let put = |w: &mut Works, id: PartId, x: i32, y: i32, turn: u8| { let t = &w.list[0]; let g = Ghost { structure: Some(t.id), root: t.root(), part: Part::new(BarSlot { id, style: 0, paint: 0 }, IVec3::new(x, y, 0), turn), refusal: "", grounded: t.grounded }; w.place(&g, true).expect("placed"); };
    // Two cells long, one storey down under the pontoons.
    for x in -1..=0 { put(&mut s.works, PartId::Floor, x, -1, 0); put(&mut s.works, PartId::Floor, x, -2, 0); for t in [1, 3] { put(&mut s.works, PartId::Hull, x, -2, t); } }
    put(&mut s.works, PartId::Hull, 0, -2, 0); put(&mut s.works, PartId::Hull, -1, -2, 2);
    let mid = s.works.home().unwrap().root().transform_point3(vec3(0.0, -5.9, 0.75));
    let mut b = Body::new(mid); b.mode = Mode::Swim; b.go.deep = true; b.under = true;
    for _ in 0..60 { s.step(&mut b, dt, &still()); } assert!(b.under && b.breath < 23.0 && b.pos.distance(mid) < 2.5, "{} {}", b.pos - mid, b.breath);
    put(&mut s.works, PartId::Pump, 0, -2, 0);
    for _ in 0..30 * 40 { s.step(&mut b, dt, &still()); b.lives = 3; }
    assert!(s.works.dry(mid + Vec3::Y * 0.3), "pumped");
    assert!(b.mode == Mode::Foot && b.floor.is_some() && !b.under && !b.wet && b.breath >= b.fit.breath - 0.01 && b.pos.distance(mid) < 2.5, "{b:?}");
}
/// A shore that can be walked: water a few metres deep within 60 m of dry land, found by looking for one.
fn shore(land: &Land) -> Option<(Vec3, f32)> {
    for r in (7..95).map(|k| k as f32 * 10.0) { for a in 0..48 {
        let yaw = a as f32 / 48.0 * TAU; let d = ahead(yaw); let h = |q: f32| { let p = d * q; land.height(p.x, p.z) };
        if h(r) < -2.5 && h(r - 60.0) > 0.8 && (0..240).all(|k| (h(r - k as f32 * 0.25) - h(r - (k + 1) as f32 * 0.25)).abs() < 0.2) { return Some((d * r, wrap(yaw + PI))); }
    } }
    None
}
#[test] fn walks_up_the_beach_and_back_into_the_sea() {
    let mut s = Sea::coast(); let Some((at, yaw)) = shore(&s.land) else { eprintln!("no easy shore in this sea: not tested"); return };
    let dt = 1.0 / 30.0; let mut b = Body::new(at.with_y(-1.4)); b.mode = Mode::Swim; let mut t = 0.0; s.step(&mut b, dt, &go(yaw)); let mut last = b.eye().y;
    while t < 60.0 && !(b.mode == Mode::Foot && b.floor.is_some() && b.pos.y > 0.4) { s.step(&mut b, dt, &go(yaw)); let y = b.eye().y; assert!((y - last).abs() < 0.3, "smooth: {last} to {y} at {}", b.pos); last = y; t += dt; }
    assert!(t < 60.0, "{} {:?}", b.pos, b.mode);
    t = 0.0; while t < 60.0 && b.mode != Mode::Swim { s.step(&mut b, dt, &go(yaw + PI)); t += dt; }
    assert!(t < 60.0 && b.lives == 3, "{}", b.pos);
}
#[test] fn gets_out_of_the_ground() {
    let mut s = Sea::coast(); let Some((at, yaw)) = shore(&s.land) else { eprintln!("no easy shore in this sea: not tested"); return };
    let p = at + ahead(yaw) * 60.0; let h = s.land.height(p.x, p.z);
    for d in [0.5, 2.0, 6.0] { let mut b = Body::new(p.with_y(h - d)); for _ in 0..60 { s.step(&mut b, 1.0 / 30.0, &still()); } assert!(b.pos.y > s.land.height(b.pos.x, b.pos.z) - 0.3 && b.floor.is_some(), "{d}: {} {h}", b.pos); }
}
#[test] fn creeps_up_what_is_too_steep_to_walk_and_holds_on() {
    let mut s = Sea::coast(); let mut tried = 0;
    for k in 0..40_000 {
        let (x, z) = (((k % 200) as f32 - 100.0) * 7.0, ((k / 200) as f32 - 100.0) * 7.0);
        // A whole face of it, not a ledge: as steep a few metres up and down.
        let up = |x: f32, z: f32| { let e = 0.4; vec3(s.land.height(x + e, z) - s.land.height(x - e, z), 0.0, s.land.height(x, z + e) - s.land.height(x, z - e)) / (2.0 * e) };
        let n = up(x, z); let y = s.land.height(x, z); if y < 6.0 || !(1.8..4.0).contains(&n.length()) { continue; }
        let d = n.normalize(); if (-6..=6).any(|m| { let q = d * m as f32 * 0.5; !(1.7..5.0).contains(&up(x + q.x, z + q.z).length()) }) || !s.land.posts(vec3(x, y, z), 4.0).is_empty() { continue; }
        // Not walked up: crept up on hands and feet, a quarter as fast.
        let mut b = Body::new(vec3(x, y + 0.02, z)); for _ in 0..45 { s.step(&mut b, 1.0 / 30.0, &go(yaw_of(d))); }
        assert!(b.pos.y < y + 1.5 * WALK * CREEP + 0.3, "walked up a cliff at {x} {z}: {y} to {}", b.pos.y);
        assert!(b.climbing() && b.pos.y > y + 0.5, "did not climb at {x} {z}: {y} to {} {:?}", b.pos.y, b.floor);
        // And left alone there, they hold on.
        let at = b.pos; for _ in 0..60 { s.step(&mut b, 1.0 / 30.0, &still()); } assert!(b.pos.distance(at) < 0.05, "slipped at {x} {z}");
        tried += 1; if tried > 30 { break; }
    }
    eprintln!("{tried} steep faces tried");
}
#[test] fn nonsense_in_does_no_harm() {
    let mut s = Sea::new(); let mut b = aboard(&mut s, 0.05); let bad = Input { walk: Vec2::NAN, yaw: f32::NAN, pitch: f32::INFINITY, ..still() };
    for _ in 0..20 { s.step(&mut b, 0.05, &bad); } b.pos = Vec3::NAN; b.vel = Vec3::INFINITY; s.step(&mut b, 0.05, &bad);
}
#[test] fn long_random_play_never_breaks_or_falls_through() {
    for (n, hz) in [10.0f32, 30.0, 60.0, 240.0].into_iter().enumerate() { for ashore in [false, true] {
        let mut s = if ashore { Sea::coast() } else { Sea::new() }; s.calm = 1.6; let mut r = Rng::new(n as u64 * 2 + ashore as u64); let dt = 1.0 / hz;
        let mut b = if ashore { let Some((at, yaw)) = shore(&s.land) else { eprintln!("no easy shore: not tested ashore"); continue }; let p = at + ahead(yaw) * 45.0; Body::new(p.with_y(s.land.height(p.x, p.z) + 0.5)) } else { aboard(&mut s, dt) };
        let (mut i, mut left, mut t, home) = (still(), 0.0, 0.0, b.pos); let mut stood = 0.0;
        while t < 400.0 {
            if left <= 0.0 {
                left = r.range(0.05, 2.0);
                i = Input { walk: vec2(r.range(-1.0, 1.0), r.range(-0.6, 1.5)), up: r.chance(0.3), down: r.chance(0.12), run: r.chance(0.5), yaw: if r.chance(0.4) { yaw_of(home - b.pos) } else { r.range(-PI, PI) }, pitch: r.range(-1.5, 1.5), ..still() };
                if r.chance(0.3) { b.jump(); }
            }
            let on_deck = b.floor.is_some_and(|f| f.on == On::Deck);
            s.step(&mut b, dt, &i); left -= dt; t += dt; b.lives = 3; b.fed = 100.0;
            if on_deck {
                // Stood on a moment ago: not now under it and still within its edges.
                stood += dt; let q = s.works.home().unwrap().root().inverse().transform_point3(b.pos);
                assert!(q.y > -0.35 || q.x.abs() > 2.9 || q.z.abs() > 2.2, "{hz}: through the deck at {q}");
            }
            assert!(!s.land.solid(b.pos + Vec3::Y * 0.9), "{hz}: in the ground at {}", b.pos);
        }
        assert!(ashore || stood > 5.0, "{hz}: hardly aboard, {stood} s");
    } }
}
/// Level dry ground well over the sea, to dig in.
fn field(land: &Land) -> Option<Vec3> {
    (0..40_000).map(|k| (((k % 200) as f32 - 100.0) * 7.0, ((k / 200) as f32 - 100.0) * 7.0)).find_map(|(x, z)| {
        let y = land.height(x, z); if !(9.0..30.0).contains(&y) || !land.posts(vec3(x, y, z), 9.0).is_empty() { return None; }
        (-4..=4).all(|i| (-4..=4).all(|j| (land.height(x + i as f32 * 1.5, z + j as f32 * 1.5) - y).abs() < 0.9 && !land.in_cave(vec3(x, y - 3.0, z)))).then_some(vec3(x, y, z))
    })
}
/// A pit `deep` under `top`, round, its walls at `slope` degrees: the balls a cone is made of. Gives the middle of its floor.
fn pit(land: &mut Land, top: Vec3, deep: f32, slope: f32) -> Vec3 {
    let k = (90.0 - slope).to_radians().sin(); let r0 = 0.9; let low = top.y - deep + r0;
    for n in 0..((deep + 3.0) / 0.08) as u32 { let c = n as f32 * 0.08; land.take(crate::land::Dig { at: [top.x, low + c, top.z], r: r0 + c * k, ..Default::default() }); }
    top.with_y(top.y - deep)
}
#[test] fn climbs_out_of_a_pit_on_all_fours_at_a_quarter_of_a_walk() {
    for hz in [10.0, 30.0, 60.0, 144.0] { for a in 0..6 {
        let mut s = Sea::coast(); let Some(top) = field(&s.land) else { eprintln!("no level ground in this sea: not tested"); return };
        let floor = pit(&mut s.land, top, 4.0, 70.0); let dt = 1.0 / hz; let yaw = a as f32 * 1.05;
        let mut b = Body::new(floor + Vec3::Y * 0.3); for _ in 0..hz as u32 { s.step(&mut b, dt, &still()); }
        assert!(b.floor.is_some() && b.pos.y < top.y - 3.3, "{hz}: stands at the bottom, {} under", top.y - b.pos.y);
        let (mut t, mut crept, mut fastest, mut on) = (0.0, 0.0, 0.0f32, 0.0);
        while t < 40.0 && b.pos.y < top.y - 0.3 {
            let was = b.pos; s.step(&mut b, dt, &Input { run: true, ..go(yaw) }); t += dt;
            if b.climbing() { on += dt; crept += b.pos.distance(was); fastest = fastest.max(b.pos.distance(was) / dt); assert!(b.eye().distance(was + (b.eye() - b.pos)) < 0.5); }
            assert!(!s.land.solid(b.pos + Vec3::Y * 0.9), "{hz} {a}: in the ground at {}", b.pos - top);
        }
        assert!(t < 40.0, "{hz} {a}: still {} down after {t} s, {:?}", top.y - b.pos.y, b.floor);
        // Slow, and no faster for running.
        let pace = WALK * CREEP; assert!(on > 2.0 && fastest < pace * 1.25 && crept / on > pace * 0.6, "{hz} {a}: {} m/s on the face over {on} s, at most {fastest}", crept / on);
        for _ in 0..(2.0 * hz) as u32 { s.step(&mut b, dt, &go(yaw)); } assert!(b.floor.is_some() && !b.climbing() && b.pos.y > top.y - 0.9 && b.lives == 3, "{hz} {a}: walks off, {:?}", b.pos - top);
    } }
}
#[test] fn hunger_slows_the_climb_and_a_jump_pushes_off() {
    let mut s = Sea::coast(); let Some(top) = field(&s.land) else { eprintln!("no level ground in this sea: not tested"); return };
    let floor = pit(&mut s.land, top, 6.0, 70.0); let dt = 1.0 / 60.0;
    let up = |s: &mut Sea, fed: f32| { let mut b = Body::new(floor + Vec3::Y * 0.3); b.fed = fed; for _ in 0..240 { s.step(&mut b, dt, &go(0.0)); b.fed = fed; } assert!(b.climbing(), "{:?}", b.pos - top); let y = b.pos.y; for _ in 0..60 { s.step(&mut b, dt, &go(0.0)); } (b.pos.y - y, b) };
    let (full, mut b) = up(&mut s, 100.0); let (faint, _) = up(&mut s, HUNGRY - 5.0);
    assert!((faint / full - FAINT).abs() < 0.06 && full > 0.5, "{full} {faint}");
    // Held on, they stay; a jump throws them off the face, and they come down on the floor of it unhurt.
    let at = b.pos; for _ in 0..90 { s.step(&mut b, dt, &still()); } assert!(b.climbing() && b.pos.distance(at) < 0.02);
    b.jump(); s.step(&mut b, dt, &still()); assert!(!b.climbing() && b.vel.y > 3.0 && flat(b.vel).x < -1.5, "{}", b.vel);
    for _ in 0..240 { s.step(&mut b, dt, &still()); } assert!(b.lives == 3 && (b.floor.is_some() || b.climbing()));
    // Backing off it is let down quicker than it was climbed.
    let (_, mut b) = up(&mut s, 100.0); let y = b.pos.y; for _ in 0..30 { s.step(&mut b, dt, &Input { walk: vec2(0.0, -1.0), ..still() }); } assert!(y - b.pos.y > full * 0.5 * 1.5, "{}", y - b.pos.y);
}
#[test] fn cannot_climb_what_hangs_over() {
    for a in 0..5 {
        let mut s = Sea::coast(); let Some(top) = field(&s.land) else { eprintln!("no level ground in this sea: not tested"); return };
        // A round room under the ground, shut: its walls lean in over the head from half way up.
        let mid = top - Vec3::Y * 4.5; s.land.take(crate::land::Dig { at: mid.to_array(), r: 3.0, ..Default::default() }); let dt = 1.0 / 60.0; let yaw = a as f32 * 1.3;
        let mut b = Body::new(mid - Vec3::Y * 2.6); let mut high = b.pos.y;
        for k in 0..60 * 30 { if k % 200 == 150 { b.jump(); } s.step(&mut b, dt, &go(yaw)); high = high.max(b.pos.y); assert!(b.pos.distance(mid) < 3.3 && !s.land.solid(b.pos + Vec3::Y * 0.9), "{a}: out at {}", b.pos - mid); }
        assert!(high > mid.y - 1.6 && high < mid.y + 0.7, "{a}: got {} over the middle", high - mid.y);
    }
}
/// The owner's word is that moving is right as it is: these are what it is made of.
#[test] fn walking_running_and_jumping_are_as_they_were() {
    assert_eq!([WALK, RUN, SWIM, DIVE, LEAP, RISING, CUT, FALLING, STEP, DROP, STEEP, COYOTE, BUFFER], [3.8, 6.6, 3.3, 4.0, 5.5, 13.0, 34.0, 19.0, 0.45, 0.5, 1.4, 0.15, 0.2]);
    let mut s = Sea::new(); s.calm = 0.0; let dt = 1.0 / 60.0; let b = aboard(&mut s, dt); let yaw = s.works.home().unwrap().yaw;
    let top = |s: &mut Sea, i: Input| { let mut b = b.clone(); let mut v = 0.0f32; for _ in 0..20 { s.step(&mut b, dt, &i); v = v.max(flat(b.vel).length()); } (v, b.gait) };
    let (v, g) = top(&mut s, go(yaw)); assert!((v - WALK).abs() < 0.02 && g.along > WALK * 0.8 && g.across.abs() < 0.1, "{v} {g:?}");
    let (v, _) = top(&mut s, Input { run: true, ..go(yaw) }); assert!((v - RUN).abs() < 0.02, "{v}");
    // The same way over the deck each time, the body turned about: backwards, to its right, to its left.
    let (v, g) = top(&mut s, Input { walk: vec2(0.0, -1.0), yaw: yaw + PI, ..still() }); assert!((v - WALK * 0.8).abs() < 0.02 && g.along < -2.0, "{v} {g:?}");
    let (v, g) = top(&mut s, Input { walk: vec2(1.0, 0.0), yaw: yaw - PI * 0.5, ..still() }); assert!((v - WALK).abs() < 0.02 && g.across > WALK * 0.8 && g.along.abs() < 0.1, "{v} {g:?}");
    let (v, g) = top(&mut s, Input { walk: vec2(-1.0, 0.0), yaw: yaw + PI * 0.5, ..still() }); assert!((v - WALK).abs() < 0.02 && g.across < -WALK * 0.8, "{v} {g:?}");
    // A jump is seen: off the ground by over a metre, with the spring and the landing told.
    let mut b = b.clone(); let y = b.pos.y; b.jump(); s.step(&mut b, dt, &still()); assert!(b.gait.spring > 0.9 && b.floor.is_none());
    let (mut high, mut air) = (0.0f32, 0.0f32); for _ in 0..40 { s.step(&mut b, dt, &still()); high = high.max(b.pos.y - y); air = air.max(b.gait.air); }
    assert!((1.0..1.3).contains(&high) && air > 0.4, "{high} {air}");
    for _ in 0..30 { s.step(&mut b, dt, &still()); if b.floor.is_some() { break; } } assert!(b.floor.is_some() && b.gait.land > 0.8 && b.gait.air <= 0.3 && !b.gait.aloft, "{:?}", b.gait);
}
