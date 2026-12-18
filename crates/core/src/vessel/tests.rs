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
        let s = spec(id); if s.flies || s.sails || s.rolls || id == VesselId::Balloon { continue; }
        let mut w = World::new(); let at = open(&w.land, 500.0); let mut f = fleet(id, at, 0.0); w.run(&mut f, 25.0, DT, &go(0.0, 1.0, true));
        let v = f.boats[0].speed; assert!((v - s.speed).abs() < s.speed * 0.08, "{} {v} of {}", s.name, s.speed);
        assert!((vec2(f.boats[0].vel.x, f.boats[0].vel.z).length() - v).abs() < 0.6);
        let mut f = fleet(id, at, 0.0); w.run(&mut f, 25.0, DT, &go(0.0, 1.0, false)); let v = f.boats[0].speed; assert!((v - s.speed * CRUISE).abs() < s.speed * 0.08, "{} cruise {v}", s.name);
    }
}

#[test]
fn turning_goes_the_way_it_is_put() {
    for &id in VesselId::ALL {
        if spec(id).rolls { continue; }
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
    for b in &f.boats { if spec(b.id).rolls { let h = w.land.height(b.pos.x, b.pos.z); assert!(h > 0.6 && (b.pos.y - h).abs() < 0.3, "{} not ashore: {} on {h}", spec(b.id).name, b.pos.y); continue; } assert!(w.land.height(b.pos.x, b.pos.z) < 0.0, "{} on land", spec(b.id).name); let (p, q) = b.spine(); for k in &w.off { let c = vec2(k.0.x, k.0.z); assert!(motion::nearest(p, q, c).distance(c) >= k.1 + fig(b.id).hw - 0.1, "{} in the raft", spec(b.id).name); } }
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

// ── On wheels, and under hot air ──
const LAND: [VesselId; 3] = [VesselId::Rover, VesselId::Quad, VesselId::Truck];
/// A made floor over the open sea: level at `y` up to `x0`, then rising at `slope` radians; it goes by at `vel`.
fn ramp(x0: f32, y: f32, slope: f32, vel: Vec3) -> impl Fn(Vec3, f32) -> Option<Floor> { move |p, down| { let h = y + (p.x - x0).max(0.0) * slope.tan(); (h <= p.y && p.y - h <= down).then_some(Floor { y: h, on: On::Deck, vel, of: 0 }) } }
impl World {
    fn on(&mut self, f: &mut Fleet, secs: f32, i: Option<&Input>, decks: Decks) { for _ in 0..(secs / DT) as u32 { self.t += DT; f.tick_on(DT, i.map(|i| (0, i)), self.fit, &self.air, Water { t: self.t, calm: self.calm }, &self.land, &self.off, decks, &mut self.ev); } }
}
/// One of them put ashore by the nearest beach, as the game does it.
fn ashore(w: &mut World, id: VesselId) -> Fleet { let (shore, _) = beach(&w.land); let mut f = Fleet::default(); f.call(id, shore); w.one(&mut f, DT, None); let b = &f.boats[0]; assert!(w.land.height(b.pos.x, b.pos.z) > 0.6, "{} was not put ashore", spec(id).name); f }

#[test]
fn wheels_climb_twenty_degrees_and_not_fifty() {
    for id in LAND {
        let mut w = World::new(); let at = open(&w.land, 300.0); let foot = at.x + 5.0;
        let gentle = ramp(foot, 6.0, 20f32.to_radians(), Vec3::ZERO); let mut f = fleet(id, at.with_y(6.0), 0.0); w.on(&mut f, 14.0, Some(&go(0.0, 1.0, true)), &gentle);
        let b = &f.boats[0]; assert!(b.pos.x - foot > 30.0 && b.speed > 2.0 && !b.capsized, "{} up twenty degrees only {} at {}", spec(id).name, b.pos.x - foot, b.speed);
        assert!((b.pitch - 20f32.to_radians()).abs() < 0.06 && (b.pos.y - (6.0 + (b.pos.x - foot) * 20f32.to_radians().tan())).abs() < 0.25, "{} is not on the slope: pitch {} y {}", spec(id).name, b.pitch, b.pos.y);
        let steep = ramp(foot, 6.0, 50f32.to_radians(), Vec3::ZERO); let mut f = fleet(id, at.with_y(6.0), 0.0); let mut most = 0.0f32;
        for _ in 0..140 { w.on(&mut f, 0.1, Some(&go(0.0, 1.0, true)), &steep); most = most.max(f.boats[0].pos.x - foot); }
        assert!(most < 9.0 && f.boats[0].pos.x - foot < 4.0, "{} went {most} up fifty degrees, and is at {}", spec(id).name, f.boats[0].pos.x - foot);
        assert!(f.dials(0, w.fit).is_some());
    }
}

#[test]
fn wheels_make_their_speed_brake_turn_and_reverse() {
    for id in LAND {
        let s = spec(id); let mut w = World::new(); let at = open(&w.land, 300.0); let flat = ramp(1e9, 6.0, 0.0, Vec3::ZERO); let mut f = fleet(id, at.with_y(6.0), 0.0);
        w.on(&mut f, 30.0, Some(&go(0.0, 1.0, true)), &flat); let v = f.boats[0].speed; assert!(v > s.speed * 0.8 && v <= s.speed * 1.02, "{} flat out {v} of {}", s.name, s.speed); assert!((f.boats[0].pos.y - 6.0).abs() < 0.05);
        // Hard on the brakes she stops in a few lengths, and stays stopped.
        let x = f.boats[0].pos.x; w.on(&mut f, 6.0, Some(&go(0.0, -1.0, false)), &flat); let b = &f.boats[0]; assert!(b.pos.x - x < v * v / 9.0 + 6.0, "{} took {} to stop from {v}", s.name, b.pos.x - x);
        // Back she goes, slowly; and the wheel turns her the way it is put, forward.
        w.on(&mut f, 6.0, Some(&go(0.0, -1.0, false)), &flat); let v = f.boats[0].speed; assert!(v < -1.0 && v > -s.speed * 0.4, "{} astern {v}", s.name);
        w.on(&mut f, 4.0, Some(&Input { up: true, ..Input::default() }), &flat); assert!(f.boats[0].speed.abs() < 0.05, "{} handbrake {}", s.name, f.boats[0].speed);
        w.on(&mut f, 4.0, Some(&go(0.0, 1.0, false)), &flat); let was = f.boats[0].yaw; w.on(&mut f, 1.5, Some(&go(1.0, 1.0, false)), &flat); let b = &f.boats[0];
        assert!(wrap(b.yaw - was) > 0.4 && b.rudder > 0.8 && !b.capsized, "{} turned {}", s.name, wrap(b.yaw - was));
        // Flat out with the wheel hard over on the level she holds, or slides: she does not go over.
        w.on(&mut f, 8.0, Some(&go(0.0, 1.0, true)), &flat); w.on(&mut f, 5.0, Some(&go(1.0, 1.0, true)), &flat); assert!(!f.boats[0].capsized, "{} went over on the flat", s.name);
        assert!(f.boats[0].fuel < 1.0 && f.boats[0].prop.is_finite());
    }
}

#[test]
fn wheels_stay_on_the_ground_and_never_in_it() {
    for (k, id) in LAND.into_iter().enumerate() {
        let mut w = World::new(); let mut f = ashore(&mut w, id); let mut rng = Rng::new(40 + k as u64); let mut i = go(0.0, 1.0, true); let (mut air, mut far) = (0.0f32, 0.0f32); let from = f.boats[0].pos;
        for n in 0..(60.0 / DT) as u32 {
            if n % 90 == 0 { i = Input { walk: vec2(rng.range(-1.0, 1.0), if rng.chance(0.85) { 1.0 } else { -1.0 }), run: rng.chance(0.7), up: rng.chance(0.05), ..Input::default() }; }
            let was = f.boats[0].pos; f.boats[0].fuel = 1.0; f.boats[0].hull = 1.0; if f.boats[0].capsized && n % 240 == 0 { f.boats[0].capsized = false; f.boats[0].roll = 0.0; }
            w.one(&mut f, DT, Some((0, &i))); let b = &f.boats[0]; let h = w.land.height(b.pos.x, b.pos.z);
            assert!(b.pos.y >= h - 0.011, "{} is in the ground: {} under {h}", spec(id).name, b.pos.y);
            // Never carried up a wall, and never thrown: what she rises in a step is what a wheel can mount.
            let step = (b.pos - was).with_y(0.0).length(); assert!(b.pos.y - was.y < 0.75 + 1.4 * step, "{} rose {} in a step of {step}", spec(id).name, b.pos.y - was.y); assert!(step < spec(id).speed * 1.3 * DT + 0.2);
            if b.airtime() > 0.0 { air += DT; } else if h > 0.3 && !b.capsized { assert!(b.pos.y - h < 1.3, "{} hangs {} over the ground", spec(id).name, b.pos.y - h); }
            for s in b.susp { assert!(s.abs() <= wheels::car(id).travel + 1e-3); }
            far = far.max(b.pos.distance(from));
        }
        println!("{}: went {far:.0} m from where she was put, {air:.1} s of it in the air", spec(id).name); assert!(far > 12.0 && air < 30.0, "{}", spec(id).name);
    }
}

#[test]
fn wheels_wade_then_drown_and_are_winched_out() {
    let mut w = World::new(); let (shore, yaw) = beach(&w.land); let mut f = fleet(VesselId::Rover, shore - ahead(yaw) * 0.0, yaw + PI); f.call(VesselId::Rover, shore); w.one(&mut f, DT, None);
    // Driven straight at the sea: toward where she was asked for, which is in it.
    let b = &f.boats[0]; let to = shore - b.pos; f.boats[0].yaw = yaw_of(to); let mut i = go(0.0, 1.0, false);
    for _ in 0..(60.0 / DT) as u32 { let b = &f.boats[0]; i.walk.x = (wrap(yaw_of(shore - b.pos) - b.yaw) * 2.0).clamp(-1.0, 1.0); w.one(&mut f, DT, Some((0, &i))); if f.boats[0].st.sunk > 0.5 { break; } }
    let b = &f.boats[0]; assert!(b.st.sunk > 0.3 && w.land.height(b.pos.x, b.pos.z) < -0.5, "she never drowned: {:?} on {}", b.pos, w.land.height(b.pos.x, b.pos.z)); assert_eq!(f.dials(0, w.fit).unwrap().engine, "Flooded");
    assert!(b.pos.y > -4.0 && b.pos.y < 0.5); let x = b.pos; w.run(&mut f, 5.0, DT, &go(0.0, 1.0, true)); assert!(f.boats[0].pos.distance(x) < 6.0, "a drowned engine drove her");
    assert!(f.asks(0).iter().any(|a| a.0 == crate::input::Act::Tow)); assert!(f.press(0, crate::input::Act::Tow, &mut w.ev).is_some()); w.one(&mut f, DT, None);
    let b = &f.boats[0]; assert!(w.land.height(b.pos.x, b.pos.z) > 0.6 && b.st.sunk == 0.0); assert!(f.asks(0).is_empty());
}

#[test]
fn parked_on_a_deck_she_rides_with_it_and_has_her_lamps_and_her_load() {
    let mut w = World::new(); let at = open(&w.land, 300.0); let deck = ramp(1e9, 3.0, 0.0, vec3(1.5, 0.0, -0.5)); let mut f = fleet(VesselId::Rover, at.with_y(3.0), 0.4);
    w.on(&mut f, 10.0, None, &deck); let b = &f.boats[0]; assert!((b.pos.x - at.x - 15.0).abs() < 0.5 && (b.pos.z - at.z + 5.0).abs() < 0.3 && (b.pos.y - 3.0).abs() < 0.02, "{:?}", b.pos - at); assert!(b.speed.abs() < 0.01);
    assert!(f.store_near(f.boats[0].pos + vec3(0.0, 0.0, 2.5)) && !f.store_near(f.boats[0].pos + vec3(0.0, 0.0, 12.0)));
    assert!(f.lamps(1.0).is_empty()); w.on(&mut f, 0.5, Some(&Input::default()), &deck); assert_eq!(f.lamps(1.0).len(), 2); assert!(f.lamps(0.0).is_empty());
    let (a, b) = (f.lamps(1.0)[0].0, &f.boats[0]); assert!((a - b.pos).dot(ahead(b.yaw)) > 4.0);
    // Called for where there is a deck big enough, that is where she is put.
    let still = ramp(1e9, 2.0, 0.0, Vec3::ZERO); let mut f = Fleet::default(); f.call(VesselId::Truck, at); w.ev.clear(); w.on(&mut f, DT * 1.5, None, &still); assert!((f.boats[0].pos.y - 2.0).abs() < 0.05 && f.boats[0].pos.distance(at.with_y(2.0)) < 1.0);
    assert!(w.ev.iter().any(|e| matches!(e, Event::News(t, _) if t.contains("on your deck"))), "{:?}", w.ev);
}

#[test]
fn thrown_about_badly_she_goes_over_and_is_righted() {
    // Across a slope too steep to stand on, a quad goes over; put back on her wheels on the level, she drives.
    let mut w = World::new(); let at = open(&w.land, 300.0); let side = |p: Vec3, down: f32| { let h = 6.0 + (p.z - at.z).max(0.0) * 1.3; (h <= p.y && p.y - h <= down).then_some(Floor { y: h, on: On::Deck, vel: Vec3::ZERO, of: 0 }) };
    let mut f = fleet(VesselId::Quad, at.with_y(6.0) + vec3(0.0, 0.0, -6.0), 0.9); w.on(&mut f, 8.0, Some(&go(0.0, 1.0, true)), &side); assert!(f.boats[0].capsized, "a quad stood across {} radians", f.boats[0].roll);
    assert!(f.boats[0].hull < 1.0 && f.dials(0, w.fit).unwrap().engine == "Rolled over"); let b = &mut f.boats[0]; b.capsized = false; b.roll = 0.0; b.pos = at.with_y(6.0) + vec3(0.0, 0.0, -20.0); b.yaw = PI;
    w.on(&mut f, 4.0, Some(&go(0.0, 1.0, false)), &side); assert!(!f.boats[0].capsized && f.boats[0].speed > 4.0 && f.boats[0].roll.abs() < 0.1);
}

#[test]
fn the_wind_turns_with_height() {
    let w = vec2(6.0, 0.0); let low = aloft(w, 10.0); assert!((low - w * 0.6).length() < 1e-3);
    let dirs: Vec<f32> = [10.0, 100.0, 200.0, 320.0, 420.0].iter().map(|&h| { let v = aloft(w, h); v.y.atan2(v.x) }).collect();
    for (a, b) in dirs.iter().zip(dirs.iter().skip(1)) { assert!(wrap(b - a).abs() > 0.7, "{dirs:?}"); }
    // Between them all a pilot can go any way at all: no quarter of the compass is more than a floor away.
    for k in 0..8 { let want = k as f32 * TAU / 8.0; assert!(dirs.iter().any(|d| wrap(d - want).abs() < 1.2), "nothing blows toward {want}: {dirs:?}"); }
    for h in [f32::NAN, -5.0, 1e9] { assert!(aloft(vec2(f32::NAN, 1.0), h).is_finite() && aloft(Vec2::ZERO, h).length() > 1.0); }
}

#[test]
fn the_balloon_rises_falls_and_goes_with_the_wind_of_her_height() {
    let mut w = World::new(); w.air.wind = vec2(6.0, 0.0); let at = open(&w.land, 2500.0); let mut f = fleet(VesselId::Balloon, at, 0.0); let burn = Input { up: true, ..Input::default() }; let vent = Input { down: true, ..Input::default() };
    // The burner does nothing at once: the air in her must warm first.
    w.run(&mut f, 1.0, DT, &burn); assert!(!f.boats[0].airborne && f.boats[0].throttle > 0.9, "up at once"); let mut secs = 1.0; while !f.boats[0].airborne && secs < 30.0 { w.run(&mut f, 0.5, DT, &burn); secs += 0.5; }
    assert!(f.boats[0].airborne && secs > 2.0, "off in {secs}"); println!("balloon off the water in {secs} s");
    w.run(&mut f, 12.0, DT, &burn); let y = f.boats[0].pos.y; assert!(y > 12.0 && y < 60.0, "{y}"); assert!(f.boats[0].fuel < 1.0);
    // Low down she goes with the wind on the sea.
    w.run(&mut f, 4.0, DT, &Input::default()); let v = f.boats[0].vel; let low = aloft(w.air.wind, f.boats[0].pos.y); assert!((vec2(v.x, v.z) - low).length() < 1.6, "{v:?} in {low:?}"); assert!(v.x > 2.5);
    // Higher, with the wind of that height, which blows another way.
    let mut i = 0; while f.boats[0].pos.y < 100.0 && i < 400 { w.run(&mut f, 0.5, DT, &burn); i += 1; } assert!(f.boats[0].pos.y >= 100.0, "{}", f.boats[0].pos.y);
    for _ in 0..40 { let b = &f.boats[0]; let i = if b.pos.y < 100.0 { &burn } else if b.pos.y > 130.0 { &vent } else { &Input::default() }; w.run(&mut f, 0.5, DT, i); }
    let b = &f.boats[0]; let (v, high) = (vec2(b.vel.x, b.vel.z), aloft(w.air.wind, b.pos.y)); assert!(b.pos.y > 70.0 && b.pos.y < 149.0, "{}", b.pos.y); let near = (-6..=6).map(|k| (v - aloft(w.air.wind, b.pos.y + k as f32 * 5.0)).length()).fold(9.0, f32::min); assert!(near < 1.0 && v.y > 2.0, "{v:?} in {high:?} at {}", b.pos.y);
    let said = f.dials(0, w.fit).unwrap(); assert!(said.engine.contains("drifting") && said.engine.contains("over 150 m") && said.altitude > 60.0, "{}", said.engine);
    // A sandbag gone, she rises of herself; vented, she comes down, and softly.
    let y = f.boats[0].pos.y; for _ in 0..3 { let b = &mut f.boats[0]; b.st.heat = 0.5 + 0.3 * b.pos.y / spec(VesselId::Balloon).ceiling + 0.01; w.run(&mut f, 3.0, DT, &Input::default()); } let vy = f.boats[0].vel.y; assert!(vy.abs() < 0.6, "{vy}"); assert!(f.press(0, crate::input::Act::Make, &mut w.ev).is_some() && f.boats[0].bags == 1); w.run(&mut f, 3.0, DT, &Input::default()); assert!(f.boats[0].vel.y > vy + 0.3, "{} then {}", vy, f.boats[0].vel.y); let _ = y;
    w.ev.clear(); let mut secs = 0.0; while f.boats[0].airborne && secs < 400.0 { w.run(&mut f, 0.5, DT, &vent); secs += 0.5; }
    let b = &f.boats[0]; assert!(!b.airborne && b.hull == 1.0 && b.pos.y.abs() < 1.5, "down in {secs}: {} hull {}", b.pos.y, b.hull); println!("balloon down in {secs} s"); assert!(w.ev.iter().any(|e| matches!(e, Event::News(t, _) if t.contains("floats a while"))));
    // Let alone on the water, she stays down.
    w.run(&mut f, 20.0, DT, &Input::default()); assert!(!f.boats[0].airborne);
}

#[test]
fn the_balloon_holds_at_her_anchor_and_lands_on_a_deck() {
    let mut w = World::new(); w.air.wind = vec2(0.0, 7.0); let at = open(&w.land, 800.0); let deck = ramp(1e9, 4.0, 0.0, Vec3::ZERO); let mut f = fleet(VesselId::Balloon, at.with_y(4.0), 0.0); let burn = Input { up: true, ..Input::default() };
    assert!(f.press(0, crate::input::Act::Grab, &mut w.ev).is_some() && f.boats[0].anchor); assert!(f.asks(0).iter().any(|a| a.1.contains("Haul in")));
    w.on(&mut f, 60.0, Some(&burn), &deck); let b = &f.boats[0]; assert!(b.airborne && b.pos.y - 4.0 > 15.0 && b.pos.y - 4.0 < ROPE_TEST + 1.5, "{}", b.pos.y); assert!(b.pos.with_y(0.0).distance(at.with_y(0.0)) < ROPE_TEST + 2.0, "dragged her anchor {}", b.pos.with_y(0.0).distance(at.with_y(0.0)));
    f.press(0, crate::input::Act::Grab, &mut w.ev); w.on(&mut f, 10.0, Some(&Input::default()), &deck); assert!(f.boats[0].pos.z - at.z > 30.0);
    // Down onto a deck: she stands on it.
    let vent = Input { down: true, ..Input::default() }; let mut secs = 0.0; while f.boats[0].airborne && secs < 300.0 { w.on(&mut f, 0.5, Some(&vent), &deck); secs += 0.5; }
    let b = &f.boats[0]; assert!(!b.airborne && (b.pos.y - 4.0).abs() < 0.05 && b.hull == 1.0, "{} after {secs}", b.pos.y); let z = b.pos.z; w.on(&mut f, 5.0, None, &deck); assert!((f.boats[0].pos.z - z).abs() < 0.2);
    assert_eq!(f.lamps(1.0).len(), 0); w.on(&mut f, 0.5, Some(&burn), &deck); assert_eq!(f.lamps(1.0).len(), 1);
}
const ROPE_TEST: f32 = 28.0;

#[test]
fn old_saves_read_and_new_ones_keep_what_is_new() {
    let mut w = World::new(); let at = open(&w.land, 300.0); let mut f = fleet(VesselId::Balloon, at, 0.0); f.boats.push(Vessel::new(VesselId::Rover, at + vec3(30.0, 0.0, 0.0), 1.0)); f.boats[0].bags = 2; f.boats[0].anchor = true;
    let text = serde_json::to_string(&f).unwrap(); let mut g: Fleet = serde_json::from_str(&text).unwrap(); assert!(g.boats[0].bags == 2 && g.boats[0].anchor && g.boats[1].id == VesselId::Rover); w.run(&mut g, 2.0, DT, &Input::default());
    for b in &g.boats { assert!(b.pos.is_finite() && b.susp.iter().all(|s| s.is_finite())); }
    // A save from before there were sandbags or wheels: it has neither word in it.
    let mut old = fleet(VesselId::Tug, at, 0.0); old.boats.push(Vessel::new(VesselId::Skiff, at + vec3(30.0, 0.0, 0.0), 1.0)); let text = serde_json::to_string(&old).unwrap().replace(",\"bags\":0,\"anchor\":false", "");
    assert!(!text.contains("bags") && !text.contains("anchor")); let g: Fleet = serde_json::from_str(&text).unwrap(); assert!(g.boats.len() == 2 && g.boats[0].id == VesselId::Tug && g.boats[0].bags == 0 && !g.boats[0].anchor);
    // The names the old boats are saved under have not moved.
    for (n, id) in ["skiff", "tug", "dinghy", "jetski", "speedboat", "sub", "hover", "srn6", "plane", "mbr2", "be12", "be200", "lun", "blimp", "v6"].into_iter().enumerate() { assert_eq!(VesselId::ALL[n].id(), id); assert_eq!(VesselId::from_id(id), Some(VesselId::ALL[n])); }
}

/// The figures the first fifteen were tuned to, which the owner would not have changed.
#[test]
fn the_old_boats_are_as_they_were() {
    let was: [(f32, f32, f32, f32, f32, f32, f32); 15] = [(11.0, 0.9, 1.8, 0.22, 0.9, 0.28, 10.0), (10.0, 2.6, 5.0, 0.7, 0.42, 0.45, 200.0), (9.5, 1.6, 2.8, 0.3, 0.85, 0.3, 0.0), (22.0, 0.5, 1.0, 0.12, 1.5, 0.32, 60.0), (26.0, 1.3, 2.4, 0.2, 0.75, 0.4, 100.0), (8.0, 1.6, 3.0, 0.4, 0.55, 0.35, 20.0), (22.0, 0.9, 3.0, 0.18, 1.15, 0.95, 45.0), (27.0, 2.0, 4.6, 0.5, 0.55, 1.5, 1000.0),
        (75.0, 6.0, 2.4, 0.3, 0.5, 0.35, 240.0), (60.0, 6.0, 2.6, 0.34, 0.42, 0.35, 560.0), (95.0, 7.5, 3.0, 0.42, 0.32, 0.4, 1100.0), (110.0, 8.5, 3.2, 0.46, 0.3, 0.4, 1200.0), (105.0, 11.0, 4.5, 0.9, 0.17, 0.6, 1200.0), (17.0, 3.2, 5.0, 0.75, 0.3, 1.2, 300.0), (21.0, 6.0, 10.0, 1.6, 0.14, 2.2, 1200.0)];
    for (n, k) in was.into_iter().enumerate() { let (s, g) = (spec(VesselId::ALL[n]), fig(VesselId::ALL[n])); assert_eq!((s.speed, g.gather, g.coast, g.helm, g.turn, g.slip, s.tank), k, "{}", s.name); assert!(!s.rolls); }
    assert_eq!(CRUISE, 0.7);
}
