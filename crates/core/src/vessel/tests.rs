use super::*;
use crate::seas::Atlas;
use std::sync::Arc;

const DT: f32 = 1.0 / 60.0;
fn land() -> Land { Land::new(Arc::new(Atlas::new(7, SeaId::Isles)), vec![]) }
/// Out past every island, where an aeroplane can run on for miles.
fn far(l: &Land) -> Vec3 { let p = vec3(12_000.0, 0.0, 0.0); assert!((-10..60).all(|k| l.height(p.x + k as f32 * 100.0, 0.0) < -5.0), "land out there"); p }
/// Open water: deep for a long way round.
fn open(l: &Land, round: f32) -> Vec3 {
    for k in 0..4000 {
        let r = 200.0 + k as f32 * 4.0; let a = k as f32 * 2.399; let p = vec3(a.cos() * r, 0.0, a.sin() * r);
        if (0..=6).all(|i| (0..16).all(|j| { let (q, b) = (round * i as f32 / 6.0, j as f32 * TAU / 16.0); l.height(p.x + b.cos() * q, p.z + b.sin() * q) < -5.0 })) { return p; }
    }
    panic!("no open water in the test sea")
}
/// A gentle shore: a place in the water, and the heading that runs at it.
fn beach(l: &Land) -> (Vec3, f32) {
    for k in 0..400_000 {
        let r = 30.0 + k as f32 * 0.004; let a = k as f32 * 2.399; let p = vec3(a.cos() * r, 0.0, a.sin() * r); let h = l.height(p.x, p.z); if h.abs() > 0.1 { continue; }
        let n = l.normal(p.x, p.z); let out = vec3(n.x, 0.0, n.z).normalize_or_zero(); if n.y < 0.95 || out == Vec3::ZERO { continue; }
        let side = vec3(-out.z, 0.0, out.x); let up = |m: f32, s: f32| { let q = p - out * m + side * s; l.height(q.x, q.z) };
        // Rising steadily for a hovercraft's length, deep enough to float the tug off it, and as wide as both.
        if (1..14).all(|m| up(m as f32, 0.0) > 0.03 * m as f32 && up(m as f32, 0.0) < 0.35 * m as f32 + 0.2) && (6..30).all(|m| [-12.0, 0.0, 12.0].iter().all(|&s| up(-2.0 * m as f32, s) < -0.6)) && up(-30.0, 0.0) < -2.5
            // No boulder in the way; a stone is no matter.
            && (-4..3).all(|m| l.posts(p - out * (m as f32 * 8.0), 9.0).iter().all(|k| k.2 < 0.8 || k.0.y + k.2 < -3.0)) { return (p + out * 50.0, yaw_of(-out)); }
    }
    panic!("no beach in the test sea")
}
fn calm() -> Wind { Wind { wind: Vec2::ZERO, rough: 0.0, sun: 0.0, current: Vec2::ZERO, weed: 1.0, cold: 0.0 } }
fn fleet(id: VesselId, at: Vec3, yaw: f32) -> Fleet { let mut f = Fleet { boats: vec![Vessel::new(id, at, yaw)], ..Fleet::default() }; f.boats[0].st.place = false; f }
fn go(x: f32, y: f32, run: bool) -> Input { Input { walk: vec2(x, y), run, ..Input::default() } }
struct World { land: Land, t: f32, calm: f32, air: Wind, fit: Fittings, off: Vec<(Vec3, f32)>, ev: Events }
impl World {
    fn new() -> Self { Self { land: land(), t: 0.0, calm: 0.3, air: calm(), fit: Fittings::default(), off: vec![], ev: vec![] } }
    fn run(&mut self, f: &mut Fleet, secs: f32, dt: f32, i: &Input) { for _ in 0..(secs / dt) as u32 { self.one(f, dt, Some((0, i))); } }
    fn one(&mut self, f: &mut Fleet, dt: f32, helm: Option<(u32, &Input)>) { self.t += dt; f.tick(dt, helm, self.fit, &self.air, Water { t: self.t, calm: self.calm }, &self.land, &self.off, &mut self.ev); }
}

#[test]
fn table_is_in_order_and_whole() {
    for (n, &id) in VesselId::ALL.iter().enumerate() {
        let (s, g) = (spec(id), fig(id)); assert_eq!(s.id, id, "{n}"); assert!(!s.name.is_empty() && !s.about.is_empty() && !s.about.contains('!') && !s.about.contains('\u{2014}'));
        assert_eq!(s.plan, if id == VesselId::Skiff { "" } else { id.id() }); assert!(g.half * 2.0 <= s.length + 0.1, "{}", s.name); assert!(!g.decks.is_empty());
        assert!(s.drive == Drive::Wind || s.tank > 0.0 && s.burn > 0.0); assert_eq!(s.flies, g.lift > 0.0);
    }
}

#[test]
fn never_flung_never_under_the_ground_whatever_is_done() {
    for (k, &id) in VesselId::ALL.iter().enumerate() { for hz in [20.0, 37.0, 60.0, 120.0] {
        let mut w = World::new(); w.calm = 3.6; w.air = Wind { wind: vec2(14.0, -13.0), rough: 1.0, sun: 0.4, current: vec2(1.5, 0.5), weed: 0.8, cold: 0.9 };
        let (near, yaw) = beach(&w.land); let mut rng = Rng::new(k as u64 * 31 + hz as u64); let mut f = fleet(id, near, yaw);
        f.boats.push(Vessel::new(VesselId::Skiff, near + vec3(9.0, 0.0, 6.0), 1.0)); f.boats.push(Vessel::new(VesselId::Tug, near + vec3(-20.0, 0.0, 12.0), 2.0));
        for j in 0..8 { w.off.push((near + vec3(30.0 + j as f32 * 1.8, 0.0, 10.0), 1.0)); }
        let dt = 1.0 / hz; let mut i = Input::default(); let mut was = f.boats[0].pos; let mut placed = false;
        for n in 0..(30.0 * hz) as u32 {
            if n % (hz as u32 / 2) == 0 && rng.chance(0.5) { i = Input { walk: vec2(rng.range(-1.2, 1.2), rng.range(-0.6, 1.3)), up: rng.chance(0.4), down: rng.chance(0.25), run: rng.chance(0.6), ..Input::default() }; }
            if n % 997 == 0 { i.walk.x = f32::NAN; }
            f.boats[0].fuel = f.boats[0].fuel.max(0.02); w.ev.clear(); w.one(&mut f, dt, Some((0, &i)));
            for b in &f.boats {
                let s = spec(b.id); let name = s.name; assert!(b.pos.is_finite() && b.vel.is_finite() && b.yaw.is_finite() && b.pitch.is_finite() && b.roll.is_finite() && b.speed.is_finite() && b.fuel.is_finite(), "{name} {hz}");
                assert!(b.speed.abs() <= s.speed * 1.3 + 1.0, "{name} {hz} speed {}", b.speed);
                let h = w.land.height(b.pos.x, b.pos.z); if !s.dives { assert!(b.pos.y >= h - 0.01 || h > 2.5, "{name} {hz} under: {} {h}", b.pos.y); } else { assert!(!w.land.solid(b.pos + Vec3::Y * 0.1), "{name} {hz} in the ground"); }
                let top = if s.flies || s.floats { s.ceiling.max(h + 60.0) + 30.0 } else { h.max(0.0) + 8.0 }; assert!(b.pos.y < top, "{name} {hz} height {} over {h}", b.pos.y);
                assert!((0.0..=1.0).contains(&b.hull) && (0.0..=1.0).contains(&b.fuel));
            }
            let b = &f.boats[0]; if placed { assert!(b.pos.distance(was) <= (spec(id).speed * 1.5 + 25.0) * dt + 0.3, "{} {hz} flung {} in {dt}", spec(id).name, b.pos.distance(was)); } was = b.pos; placed = n > 2;
        }
    } }
}

#[test]
fn each_makes_her_speed() {
    for &id in VesselId::ALL {
        let s = spec(id); if s.flies || s.sails { continue; }
        let mut w = World::new(); let at = open(&w.land, 500.0); let mut f = fleet(id, at, 0.0); w.run(&mut f, 25.0, DT, &go(0.0, 1.0, true));
        let v = f.boats[0].speed; assert!((v - s.speed).abs() < s.speed * 0.08, "{} {v} of {}", s.name, s.speed);
        assert!((vec2(f.boats[0].vel.x, f.boats[0].vel.z).length() - v).abs() < 0.6);
        let mut f = fleet(id, at, 0.0); w.run(&mut f, 25.0, DT, &go(0.0, 1.0, false)); let v = f.boats[0].speed; assert!((v - s.speed * CRUISE).abs() < s.speed * 0.08, "{} cruise {v}", s.name);
    }
}

#[test]
fn turning_goes_the_way_it_is_put() {
    for &id in VesselId::ALL {
        let mut w = World::new(); w.air.wind = vec2(0.0, 4.0); let at = open(&w.land, 500.0); let mut f = fleet(id, at, 0.0);
        w.run(&mut f, 6.0, DT, &go(0.0, 1.0, false)); let was = f.boats[0].yaw; w.run(&mut f, 2.5, DT, &go(0.5, 1.0, false));
        assert!(wrap(f.boats[0].yaw - was) > 0.02, "{}", spec(id).name);
    }
}

#[test]
fn aeroplanes_take_off_turn_and_land() {
    for id in [VesselId::Plane, VesselId::Mbr2, VesselId::Be12, VesselId::Be200, VesselId::Lun] {
        let s = spec(id); let mut w = World::new(); w.calm = 1.0; let at = far(&w.land); let mut f = fleet(id, at, 0.0);
        let mut up = go(0.0, 1.0, true); up.up = true; let mut secs = 0.0; while !f.boats[0].airborne && secs < 40.0 { w.run(&mut f, 0.5, DT, &up); secs += 0.5; }
        assert!(f.boats[0].airborne, "{} never lifts: {}", s.name, f.boats[0].speed); println!("{} off in {secs} s", s.name);
        w.run(&mut f, 12.0, DT, &up); let b = &f.boats[0]; let high = b.pos.y;
        if id == VesselId::Lun { assert!(high > 2.0 && high < s.ceiling + 3.0, "{high}"); } else { assert!(high > 40.0, "{} {high}", s.name); }
        // Level, hands off, she flies on; flat out, she makes her speed.
        w.run(&mut f, 12.0, DT, &Input::default()); assert!(f.boats[0].airborne && f.boats[0].pitch.abs() < 0.08 && f.boats[0].roll.abs() < 0.05, "{}", s.name);
        w.run(&mut f, 25.0, DT, &go(0.0, 1.0, true)); assert!((f.boats[0].speed - s.speed).abs() < s.speed * 0.08, "{} {}", s.name, f.boats[0].speed);
        // Banked to the right, she turns right and comes round.
        let was = f.boats[0].yaw; w.run(&mut f, 2.0, DT, &go(1.0, 1.0, false)); assert!(wrap(f.boats[0].yaw - was) > 0.05 && f.boats[0].roll > 0.1, "{}", s.name);
        // Shut the throttle, and she glides down and settles unhurt.
        w.run(&mut f, 3.0, DT, &Input::default()); w.ev.clear(); let mut secs = 0.0;
        while f.boats[0].airborne && secs < 400.0 { w.run(&mut f, 0.5, DT, &go(0.0, -1.0, false)); secs += 0.5; }
        let b = &f.boats[0]; assert!(!b.airborne && b.hull > 0.99 && !b.capsized, "{} after {secs}: {:?} hull {}", s.name, b.pos, b.hull); println!("{} down in {secs} s from {high}", s.name);
    }
}

#[test]
fn hauled_back_too_slow_she_stalls_gently_and_recovers() {
    let mut w = World::new(); let at = far(&w.land); let mut f = fleet(VesselId::Plane, at, 0.0); { let b = &mut f.boats[0]; b.pos.y = 250.0; b.airborne = true; b.speed = 20.0; }
    let mut i = go(0.0, -1.0, false); i.up = true; w.run(&mut f, 0.2, DT, &i); assert!(f.boats[0].stalled()); w.run(&mut f, 5.0, DT, &i); assert!(f.boats[0].pos.y > 150.0, "{}", f.boats[0].pos.y);
    w.run(&mut f, 6.0, DT, &go(0.0, 1.0, true)); assert!(!f.boats[0].stalled() && f.boats[0].pos.y > 100.0);
}

#[test]
fn airships_hang_where_they_are_and_go_with_the_wind() {
    for id in [VesselId::Blimp, VesselId::V6] {
        let mut w = World::new(); let at = open(&w.land, 500.0); let mut f = fleet(id, at, 0.0); let up = Input { up: true, ..Input::default() }; w.run(&mut f, 15.0, DT, &up); let y = f.boats[0].pos.y; assert!(f.boats[0].airborne && y > 25.0, "{y}");
        w.run(&mut f, 20.0, DT, &Input::default()); assert!((f.boats[0].pos.y - y).abs() < 14.0); let x = f.boats[0].pos.x;
        w.air.wind = vec2(10.0, 0.0); w.run(&mut f, 10.0, DT, &Input::default()); assert!(f.boats[0].pos.x - x > 15.0);
        let down = Input { down: true, ..Input::default() }; w.run(&mut f, 90.0, DT, &down); assert!(!f.boats[0].airborne && f.boats[0].pos.y < 3.0 && f.boats[0].hull == 1.0);
    }
}

#[test]
fn a_sail_makes_nothing_to_windward_but_tacking_gains() {
    // The wind blows toward -x: from the east, which is +x.
    let mut w = World::new(); w.air.wind = vec2(-8.0, 0.0); let at = open(&w.land, 500.0);
    let mut f = fleet(VesselId::Sailboat, at, 0.0); w.run(&mut f, 30.0, DT, &go(0.0, 1.0, true)); assert!(f.boats[0].pos.x - at.x < 1.0, "sailed into the wind: {}", f.boats[0].pos.x - at.x);
    assert_eq!(f.dials(0, w.fit).unwrap().engine, "In irons");
    let mut f = fleet(VesselId::Sailboat, at, 0.95); let mut side = 1.0;
    for _ in 0..4 { for _ in 0..(20.0 / DT) as u32 { let off = wrap(side * 0.95 - f.boats[0].yaw); w.one(&mut f, DT, Some((0, &go((off * 4.0).clamp(-1.0, 1.0), 1.0, false)))); } side = -side; }
    assert!(f.boats[0].pos.x - at.x > 60.0, "tacking gained {}", f.boats[0].pos.x - at.x); assert!(!f.boats[0].capsized);
    let mut f = fleet(VesselId::Sailboat, at, 2.0); w.run(&mut f, 20.0, DT, &go(0.0, 1.0, false)); let (v, boom) = (f.boats[0].speed, f.boats[0].boom); assert!(v > 5.5, "{v}"); assert!(boom > 0.3, "the wind is to port of her, so the boom goes to starboard: {boom}");
    assert!(f.boats[0].fuel == 1.0);
}

#[test]
fn a_gale_puts_the_dinghy_over_unless_she_is_eased_and_she_rights() {
    let mut w = World::new(); w.air.wind = vec2(0.0, 20.0); let at = open(&w.land, 500.0);
    let mut f = fleet(VesselId::Sailboat, at, 0.0); w.run(&mut f, 12.0, DT, &go(0.0, 1.0, false)); assert!(f.boats[0].capsized); assert!(f.floor(f.boats[0].pos + Vec3::Y * 1.5, 3.0).is_some());
    w.run(&mut f, 15.0, DT, &go(0.0, -1.0, false)); assert!(!f.boats[0].capsized); w.run(&mut f, 4.0, DT, &go(0.0, -1.0, false)); assert!(f.boats[0].roll.abs() < 0.5);
    let mut f = fleet(VesselId::Sailboat, at, 0.0); w.run(&mut f, 12.0, DT, &go(0.0, -1.0, false)); assert!(!f.boats[0].capsized);
}

#[test]
fn the_tank_lasts_as_far_as_the_dial_says() {
    for id in [VesselId::Skiff, VesselId::Tug, VesselId::Jetski, VesselId::Speedboat, VesselId::Sub, VesselId::Hover] {
        let mut w = World::new(); w.calm = 0.0; let at = open(&w.land, 700.0); let mut f = fleet(id, at, 0.0); f.boats[0].fuel = 0.1; f.boats[0].bio = 0.5; let i = go(0.35, 1.0, false);
        w.run(&mut f, 10.0, DT, &i); let said = f.dials(0, w.fit).unwrap().range_m; let mut went = 0.0; let mut n = 0;
        while f.boats[0].fuel > 0.0 && n < 60 * 1200 { let v = f.boats[0].vel; went += v.x.hypot(v.z) * DT; w.one(&mut f, DT, Some((0, &i))); n += 1; }
        assert!(f.boats[0].fuel == 0.0); assert!((went / said - 1.0).abs() < 0.16, "{}: said {said}, went {went}", spec(id).name);
        w.run(&mut f, 35.0, DT, &go(0.0, 1.0, true)); let v = f.boats[0].speed; assert!((v - fig(id).oars).abs() < 0.2, "{} dry makes {v}", spec(id).name);
        assert!(!f.dials(0, w.fit).unwrap().warn.is_empty());
    }
}

#[test]
fn filling_and_charging() {
    let mut f = fleet(VesselId::Tug, Vec3::ZERO, 0.0); f.boats[0].fuel = 0.5; f.oil = 30.0; f.bio = 50.0; let got = f.refuel(0, true);
    assert!((got - 80.0).abs() < 0.01 && f.oil == 0.0 && f.bio == 0.0); let b = &f.boats[0]; assert!((b.fuel - 0.9).abs() < 1e-4 && (b.bio - 50.0 / 180.0).abs() < 1e-3);
    f.cans = 1; assert!((f.refuel(0, false) - 20.0).abs() < 0.01 && f.cans == 0); assert_eq!(f.refuel(0, false), 0.0); assert_eq!(f.refuel(9, true), 0.0);
    let mut w = World::new(); let at = open(&w.land, 300.0); let mut f = fleet(VesselId::Skiff, at, 0.0); f.boats[0].fuel = 0.0;
    w.run(&mut f, 20.0, DT, &Input::default()); assert_eq!(f.boats[0].fuel, 0.0); w.air.sun = 1.0; w.run(&mut f, 60.0, DT, &Input::default()); let sun = f.boats[0].fuel; assert!(sun > 0.02, "{sun}");
    w.off.push((at + vec3(8.0, 0.0, 0.0), 1.0)); w.run(&mut f, 60.0, DT, &Input::default()); assert!(f.boats[0].fuel > 0.5);
}

#[test]
fn boats_ground_gently_and_back_off_and_the_hovercraft_goes_on() {
    for id in [VesselId::Skiff, VesselId::Tug, VesselId::Speedboat, VesselId::Jetski, VesselId::Sailboat, VesselId::Plane] {
        let mut w = World::new(); let (at, yaw) = beach(&w.land); let out = -ahead(yaw) * 20.0; w.air.wind = { let a = ahead(yaw); vec2(a.x, a.z) * 5.0 }; let mut f = fleet(id, at + out, yaw); let (mut fast, mut high, mut touched) = (0.0f32, -99.0f32, false);
        for _ in 0..(40.0 / DT) as u32 { w.one(&mut f, DT, Some((0, &go(0.0, 1.0, false)))); let b = &f.boats[0]; fast = fast.max(b.speed); touched |= b.st.aground; high = high.max(w.land.height(b.pos.x, b.pos.z)); }
        // Stopped, or slid off along it: never ashore.
        let b = &f.boats[0]; assert!(touched && high < 0.3 && b.speed.abs() < fast * 0.5, "{} touched {touched}, reached {high}, at {} of {fast}", spec(id).name, b.speed); assert!(b.hull > if fast > 15.0 { 0.7 } else { 0.9 }, "{} hull {}", spec(id).name, b.hull);
        if spec(id).sails || spec(id).flies { continue; } let was = f.boats[0].pos; w.air.wind = Vec2::ZERO; w.run(&mut f, 12.0, DT, &go(0.0, -1.0, true)); assert!(f.boats[0].pos.distance(was) > 8.0, "{} stuck", spec(id).name);
    }
    for id in [VesselId::Hover, VesselId::Srn6] {
        let mut w = World::new(); let (at, yaw) = beach(&w.land); let mut f = fleet(id, at, yaw); let mut most = -9.0f32; for _ in 0..(20.0 / DT) as u32 { if most > 0.8 { break; } w.one(&mut f, DT, Some((0, &go(0.0, 1.0, false)))); let b = &f.boats[0]; most = most.max(w.land.height(b.pos.x, b.pos.z)); }
        assert!(most > 0.8, "{} only got to {most}", spec(id).name); assert_eq!(f.boats[0].hull, 1.0);
    }
}

#[test]
fn the_sub_dives_and_her_hull_gives_past_what_it_bears() {
    let mut w = World::new(); let at = open(&w.land, 300.0); let down = Input { down: true, ..Input::default() }; let mut f = fleet(VesselId::Sub, at, 0.0);
    w.run(&mut f, 14.0, DT, &down); let b = &f.boats[0]; assert_eq!(b.hull, 1.0); let bed = w.land.height(b.pos.x, b.pos.z); assert!(b.pos.y < -3.0 && b.pos.y > bed, "{} over {bed}", b.pos.y); assert!((f.dials(0, w.fit).unwrap().depth + b.pos.y).abs() < 1.0);
    let y = b.pos.y; w.run(&mut f, 5.0, DT, &go(0.0, 0.0, false)); assert!((f.boats[0].pos.y - y).abs() < 2.5); w.run(&mut f, 90.0, DT, &Input { up: true, ..Input::default() }); assert!(f.boats[0].pos.y > -0.8);
    // A bottom far enough down to try her on, if this sea has one.
    let mut deep = None; for k in 0..60_000 { let r = k as f32 * 0.25; let a = k as f32 * 2.399; let p = vec3(a.cos() * r, 0.0, a.sin() * r); if w.land.height(p.x, p.z) < -100.0 { deep = Some(p); break; } }
    let Some(p) = deep else { return }; let mut f = fleet(VesselId::Sub, p, 0.0); w.run(&mut f, 55.0, DT, &down); let h = f.boats[0].hull; assert!(h < 1.0); w.fit.deep_hull = true; let mut f = fleet(VesselId::Sub, p, 0.0); w.run(&mut f, 36.0, DT, &down); assert_eq!(f.boats[0].hull, 1.0);
}

#[test]
fn hulls_and_the_raft_are_not_passed_through() {
    let mut w = World::new(); let at = open(&w.land, 300.0); for j in 0..12 { w.off.push((at + vec3(40.0, 0.0, -10.0 + j as f32 * 1.8), 1.0)); }
    let mut f = fleet(VesselId::Speedboat, at, 0.0); w.run(&mut f, 12.0, DT, &go(0.0, 1.0, true)); let b = &f.boats[0]; assert!(b.pos.x < at.x + 40.0, "through the raft: {}", b.pos.x - at.x); assert!(b.hull < 1.0);
    w.off.clear(); let mut f = fleet(VesselId::Skiff, at, 0.0); let mut t = Vessel::new(VesselId::Tug, at + vec3(40.0, 0.0, 0.0), PI * 0.5); t.st.place = false; f.boats.push(t);
    for _ in 0..600 { w.one(&mut f, DT, Some((0, &go(0.0, 1.0, false)))); let ((a, b), (c, d)) = (f.boats[0].spine(), f.boats[1].spine()); for k in 0..9 { let q = a.lerp(b, k as f32 / 8.0); assert!(q.distance(motion::nearest(c, d, q)) > 2.5); } }
}

#[test]
fn called_out_she_lies_in_clear_water() {
    let mut w = World::new(); let (shore, yaw) = beach(&w.land); let land_in = shore + ahead(yaw) * 70.0; for j in 0..20 { w.off.push((shore + vec3((j % 5) as f32 * 1.8, 0.0, (j / 5) as f32 * 1.8), 1.0)); }
    let mut f = Fleet::starter(shore);
    for &id in VesselId::ALL { let n = f.call(id, if id.n() % 2 == 0 { shore } else { land_in }); assert_eq!(f.boats[n as usize].id, id); w.one(&mut f, DT, None); }
    assert_eq!(f.boats.len(), VesselId::COUNT); let n = f.call(VesselId::Tug, shore); w.one(&mut f, DT, None); assert_eq!(f.boats.len(), VesselId::COUNT); assert_eq!(f.boats[n as usize].id, VesselId::Tug);
    for b in &f.boats { assert!(w.land.height(b.pos.x, b.pos.z) < 0.0, "{} on land", spec(b.id).name); let (p, q) = b.spine(); for k in &w.off { let c = vec2(k.0.x, k.0.z); assert!(motion::nearest(p, q, c).distance(c) >= k.1 + fig(b.id).hw - 0.1, "{} in the raft", spec(b.id).name); } }
    let was: Vec<_> = f.boats.iter().map(|b| b.pos).collect(); for _ in 0..600 { w.one(&mut f, DT, None); } for (b, p) in f.boats.iter().zip(was) { assert!((b.pos - p).with_y(0.0).length() < 1.0, "{} wandered", spec(b.id).name); }
}

#[test]
fn people_stand_on_decks_and_not_in_hulls() {
    let mut w = World::new(); let at = open(&w.land, 300.0);
    for &id in VesselId::ALL {
        let mut f = fleet(id, at, 0.7); w.run(&mut f, 2.0, DT, &Input::default()); let b = &f.boats[0]; let k = &fig(id).decks[0]; let mid = (k.x0 + k.x1) * 0.5;
        let p = b.pos + b.rotation() * vec3(mid, k.y + 0.3, 0.0); let fl = f.floor(p, 1.0).unwrap_or_else(|| panic!("{} has no deck", spec(id).name)); assert!((fl.y - (p.y - 0.3)).abs() < 0.15 && fl.on == On::Hull); assert!(f.floor(p + Vec3::Y * 20.0, 1.0).is_none()); assert!(f.near(p, 1.0) == Some(0)); assert!(f.near(p + vec3(90.0, 0.0, 0.0), 2.0).is_none());
        // Swimming at her side, from outside in: out again, by the side.
        let g = fig(id); let foot = b.pos + b.rotation() * vec3(g.mid, 0.0, g.hw * 0.9) - Vec3::Y * 0.5; if k.y > 0.3 && g.draft > 0.1 { let o = f.push(foot, 0.28, 1.72); assert!(o.length() > 0.05 && o.length() < g.hw + 1.0, "{} {o:?}", spec(id).name); assert!(f.push(foot + o, 0.28, 1.72).length() < 0.05, "{}", spec(id).name); }
        let (seat, _) = f.seat(0).unwrap(); let (eye, _) = f.helm_eye(0).unwrap(); assert!((eye - seat - Vec3::Y * EYE).length() < 1e-4); assert!(eye.y > b.pos.y + 1.0);
        assert!(f.push(fl_at(fl.y, p), 0.28, 1.72).length() < if g.houses.is_empty() { 0.01 } else { 4.0 });
    }
}
fn fl_at(y: f32, p: Vec3) -> Vec3 { p.with_y(y) }

#[test]
fn saved_and_read_back_she_goes_on() {
    let mut w = World::new(); let at = open(&w.land, 300.0); let mut f = fleet(VesselId::Plane, at, 0.0); let mut i = go(0.0, 1.0, true); i.up = true; w.run(&mut f, 20.0, DT, &i);
    let text = serde_json::to_string(&f).unwrap(); let mut g: Fleet = serde_json::from_str(&text).unwrap(); assert!(g.boats[0].airborne); w.run(&mut g, 2.0, DT, &Input::default()); assert!(g.boats[0].airborne && g.boats[0].pos.distance(f.boats[0].pos) < 250.0);
}
