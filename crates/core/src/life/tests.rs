use super::{kinds::*, *};
use crate::{kit::Works, land::Land, seas::Atlas, swell::Water, vessel::Fleet, village::Villages};
use std::sync::Arc;
const DT: f32 = 1.0 / 30.0;
struct Rig { land: Land, works: Works, fleet: Fleet, villages: Villages, sea: SeaId, t: f32, calm: f32, night: f32, lights: Vec<(Vec3, f32)>, shelters: Vec<Vec3>, life: Life, ev: Events }
impl Rig {
    fn new(sea: SeaId) -> Self { Self::of(11, sea) }
    fn of(seed: u64, sea: SeaId) -> Self { Self { land: Land::new(Arc::new(Atlas::new(seed, sea)), vec![]), works: Works::default(), fleet: Fleet::default(), villages: Villages::default(), sea, t: 0.0, calm: 1.0, night: 0.0, lights: vec![], shelters: vec![], life: Life::new(5), ev: vec![] } }
    fn step(&mut self, p: &Prey, dt: f32) -> Option<Blow> {
        self.t += dt; self.ev.clear();
        let solid = Solid { land: &self.land, works: &self.works, fleet: &self.fleet, villages: &self.villages, water: Water { t: self.t, calm: self.calm }, isle: None };
        let scene = Scene { night: self.night, time: self.t, climate: Climate::default(), sea: self.sea, rough: 0.2, lights: &self.lights, shelters: &self.shelters };
        self.life.tick(dt, p, &scene, &solid, &mut self.ev)
    }
    fn run(&mut self, p: &Prey, seconds: f32) -> Option<Blow> { let mut b = None; for _ in 0..(seconds / DT) as u32 { b = b.or(self.step(p, DT)); } b }
    /// A place by the home sea's middle whose ground is between two heights, for some way round.
    fn place(&self, low: f32, high: f32, round: f32) -> Option<Vec3> {
        (1..6000).map(|k| { let a = k as f32 * 2.4; let r = (k as f32).sqrt() * 16.0; vec3(a.cos() * r, 0.0, a.sin() * r) }).find(|p| (0..9).all(|j| { let q = *p + if j == 8 { Vec3::ZERO } else { ahead(j as f32 * TAU / 8.0) * round }; (low..high).contains(&self.land.height(q.x, q.z)) }))
    }
    fn deep(&self) -> Vec3 { self.place(-200.0, -24.0, 60.0).or_else(|| self.place(-200.0, -14.0, 30.0)).expect("open water") }
}
fn diver(p: Vec3, look: Vec3) -> Prey { Prey { pos: p, eye: p + Vec3::Y * 1.6, look, vel: Vec3::ZERO, swimming: true, under: true, ashore: false, aboard: false, light: 0.0, bleeding: false, creative: false, shark: 0.0 } }
fn walker(p: Vec3) -> Prey { Prey { swimming: false, under: false, ashore: true, ..diver(p, Vec3::X) } }

#[test]
fn the_guide_is_whole() {
    for (i, k) in KINDS.iter().enumerate() { assert_eq!(k.sp.n(), i, "{:?}", k.sp); assert!(k.slow <= k.fast && k.ring.0 < k.ring.1 && k.n.0 <= k.n.1 && k.size > 0.0); }
    for &s in Species::ALL {
        let Some(e) = guide().iter().find(|e| e.species == s) else { assert_eq!(s, Species::Gaunt); continue };
        assert!(!e.title.is_empty() && !e.latin.is_empty() && e.text.len() > 80 && !e.habitat.is_empty() && e.depth.0 < e.depth.1, "{s:?}");
        for t in [e.title, e.text, e.habitat] { assert!(!t.contains(['!', '\u{2014}']), "{t}"); }
    }
    assert_eq!(guide().len(), Species::COUNT - 1);
    // Every one of them can be met: by itself, or on some kind of bottom in some sea.
    for k in &KINDS { if k.keep == 0 && !matches!(k.way, Way::Flier | Way::Gaunt) { assert!([Bed::Coral, Bed::Meadow, Bed::Rock, Bed::Sand, Bed::Kelp].iter().any(|b| [true, false].iter().any(|&c| dwellers(*b, c).iter().any(|d| d.0 == k.sp))), "{:?} lives nowhere", k.sp); } }
}

/// What must be true of every animal at every moment.
fn sound(r: &Rig, when: &str) {
    assert!(r.life.animals.len() <= MOST && r.life.animals.len() == r.life.minds.len());
    let fam = family(r.sea); let water = Water { t: r.t, calm: r.calm };
    for (a, m) in r.life.animals.iter().zip(&r.life.minds) {
        let k = kind(a.species); let h = r.land.height(a.pos.x, a.pos.z); let top = water.height(a.pos.x, a.pos.z);
        assert!(a.pos.is_finite() && a.yaw.is_finite() && a.pitch.is_finite() && a.roll.is_finite() && a.scale > 0.0 && a.phase.is_finite() && (0.0..=1.01).contains(&a.stroke), "{when}: {a:?}");
        assert!(k.fam & fam != 0, "{when}: {:?} in {:?}", a.species, r.sea);
        let say = || format!("{when}: {a:?} {m:?} ground {h} top {top}");
        match k.way {
            Way::Gaunt => assert!(a.pos.y >= gaunt::DRY - 0.01 && (a.pos.y - h).abs() < 0.01, "{}", say()),
            Way::Eel => assert!(a.pos.y <= h + 0.1 && a.pos.y > h - 1.0 && h < -0.8, "{}", say()),
            Way::Bottom | Way::Den => assert!((a.pos.y - h).abs() < 0.75 && h < -0.8, "{}", say()),
            Way::Bird => assert!(a.pos.y > h - 0.35 && a.pos.y > -5.0 && a.pos.y < 90.0, "{}", say()),
            _ => {
                let clip = if matches!(k.way, Way::Ball | Way::Reef) { 0.6 } else { 0.15 };
                assert!(h < -0.2 && a.pos.y > h - clip, "in the ground: {}", say());
                let out = match k.way { Way::Pod => 2.6, Way::Whale => 6.0, Way::Flier => 4.5, _ => 0.02 };
                // Over a reef in the trough of a big sea there is only the bottom to lie on.
                assert!(a.pos.y < top + out || a.pos.y < h + 0.1 + k.size * 0.35, "out of the water: {}", say());
            }
        }
    }
}
#[test]
fn each_sea_has_its_own_and_all_keep_to_their_element() {
    let mut met = [false; Species::COUNT];
    for sea in [SeaId::Isles, SeaId::HighSeas, SeaId::Ice, SeaId::Kelp, SeaId::Lake, SeaId::Mangrove, SeaId::Graveyard] {
        for (low, high) in [(-200.0, -24.0), (-14.0, -4.0)] {
            let mut r = Rig::new(sea);
            let Some(p) = r.place(low, high, 25.0) else { continue };
            for night in [0.0, 1.0] {
                r.night = night; r.calm = 1.0 + night;
                for s in 0..2400 {
                    let a = s as f32 * 0.002;
                    let mut d = diver(p + vec3(a.cos() * 12.0, -2.5, a.sin() * 12.0), look(a * 3.0, 0.0)); d.creative = true;
                    r.step(&d, DT);
                    if s % 6 == 0 { sound(&r, &format!("{sea:?} night {night} step {s}")); }
                }
                for a in &r.life.animals { met[a.species.n()] = true; }
                println!("{sea:?} over {high} m, night {night}: {} animals, {}", r.life.animals.len(), Species::ALL.iter().filter(|s| r.life.many[s.n()] > 0).map(|s| format!("{} {}", s.id(), r.life.many[s.n()])).collect::<Vec<_>>().join(", "));
            }
            if sea == SeaId::Graveyard { assert!(r.life.animals.is_empty()); } else { assert!(!r.life.animals.is_empty()); }
        }
    }
    let unmet: Vec<_> = Species::ALL.iter().filter(|s| !met[s.n()]).map(|s| s.id()).collect();
    println!("not met in these runs: {unmet:?}");
    assert!(unmet.len() < 14, "{unmet:?}");
}
#[test]
fn nothing_comes_or_goes_before_the_eye() {
    let mut r = Rig::new(SeaId::Isles); let p = r.deep() - Vec3::Y * 4.0;
    r.run(&diver(p, Vec3::X), 0.2);
    let mut known: std::collections::HashMap<u32, (Vec3, f32, Species)> = r.life.animals.iter().map(|a| (a.id, (a.pos, 1.0, a.species))).collect();
    let mut came = 0;
    for s in 0..5400 {
        let a = s as f32 * 0.0012; let q = p + vec3(a.sin() * 40.0, 0.0, a.cos() * 40.0 - 40.0);
        let mut d = diver(q, look(a * 2.0, 0.0)); d.creative = true;
        r.step(&d, DT);
        let now: std::collections::HashMap<u32, (Vec3, f32, Species)> = r.life.animals.iter().map(|a| (a.id, (a.pos, a.scale, a.species))).collect();
        for (id, (at, size, sp)) in &now { if !known.contains_key(id) { came += 1; let to = *at - d.eye; assert!(to.length() > 12.0 && (to.length() > 24.0 || to.normalize().dot(d.look) < 0.75), "{sp:?} came {} m off in view", to.length()); assert!(*size < 0.2, "comes in small"); } }
        for (id, (at, _, sp)) in &known { if !now.contains_key(id) { let to = *at - d.eye; assert!(to.length() > 24.0, "{sp:?} went {} m off", to.length()); } }
        known = now;
    }
    assert!(came > 50, "life goes on: {came}");
}
#[test]
fn a_ball_parts_round_a_diver() {
    let mut r = Rig::new(SeaId::HighSeas); let p = r.deep() - Vec3::Y * 6.0;
    let mut d = diver(p, Vec3::X); d.creative = true;
    let mut at = None;
    for _ in 0..4000 { r.step(&d, DT); at = r.life.groups.iter().find(|g| g.on && g.sp == Species::Sardine && g.n > 100).map(|g| g.at); if at.is_some() { break; } }
    at.expect("a ball of sardines");
    let near = |r: &Rig, q: Vec3, far: f32| r.life.animals.iter().filter(|a| a.species == Species::Sardine && a.pos.distance(q) < far).count();
    // Left alone it holds together; then they are in the middle of it.
    let mut g = Vec3::ZERO;
    for _ in 0..240 { d.swimming = false; r.step(&d, DT); g = r.life.groups.iter().find(|g| g.on && g.sp == Species::Sardine).map_or(g, |g| g.at); }
    let whole = near(&r, g, 5.0); let heart = near(&r, g, 1.3); println!("{whole} sardines within 5 m, {heart} within 1.3 m");
    assert!(whole > 100, "{whole}");
    for _ in 0..120 { g = r.life.groups.iter().find(|g| g.on && g.sp == Species::Sardine).map_or(g, |g| g.at); d = diver(g - Vec3::Y * 0.8, Vec3::X); d.creative = true; r.step(&d, DT); }
    let mid = (d.pos + d.eye) * 0.5;
    let (close, about) = (near(&r, mid, 1.2), near(&r, mid, 7.0)); println!("with a diver in it: {close} within 1.2 m, {about} within 7 m");
    assert!(close <= 4 && about > 80, "they part, and stay: {close} {about}");
}
fn until_attack(r: &mut Rig, d: &Prey) -> f32 { let mut t = 0.0; while r.life.attack.is_none() { assert!(r.step(d, DT).is_none(), "bitten without a ring"); t += DT; assert!(t < 900.0, "no shark came"); } t }
fn bait(r: &Rig) -> Prey { let mut d = diver(r.deep() - Vec3::Y * 2.0, Vec3::X); d.shark = 1.3; d.bleeding = true; d }
#[test]
fn a_shark_gives_warning_and_a_fair_moment() {
    for (spear, knife, least) in [(false, false, 0.4), (false, true, 0.55), (true, true, 0.8)] {
        let mut r = Rig::new(SeaId::HighSeas); let d = bait(&r);
        r.life.arm(spear, knife);
        let mut warned = None; let mut t = 0.0;
        while r.life.attack.is_none() { assert!(r.step(&d, DT).is_none()); t += DT; if r.ev.iter().any(|e| matches!(e, Event::News(s, _) if s == "Shark circling")) { warned = Some(t); } assert!(t < 900.0, "no shark came"); }
        assert!(t - warned.expect("said so") > 8.0, "circles first");
        // The ring only closes, and the moment in it is long enough to meet.
        let (mut open, mut was) = (0.0, 1.0);
        loop { let b = r.step(&d, DT); let Some(a) = r.life.attack else { assert_eq!(b, Some(Blow::Shark)); break }; assert!(b.is_none() && a.ring <= was && (was - a.ring) < 0.05); was = a.ring; if a.ring >= a.mark.0 && a.ring <= a.mark.1 { open += DT; } }
        println!("spear {spear} knife {knife}: {t:.0} s to the ring, {open:.2} s to strike");
        assert!(open >= least, "{open}");
        // Bitten once, it leaves them be.
        assert!(r.run(&d, 25.0).is_none() && r.life.attack.is_none());
    }
}
#[test]
fn a_blow_in_time_turns_it() {
    let mut r = Rig::new(SeaId::HighSeas); let d = bait(&r); until_attack(&mut r, &d);
    let mut ev = vec![];
    assert!(!r.life.strike(false, false, &mut ev), "far too soon");
    while r.life.attack.is_some_and(|a| a.ring > a.mark.1 - 0.05) { r.step(&d, DT); }
    let at = r.life.attack.unwrap().from; assert!(at.distance(d.pos) < 8.0, "it is there to be struck");
    assert!(r.life.strike(false, false, &mut ev) && r.life.attack.is_none());
    for s in 0..1000 { assert!(r.step(&d, DT).is_none() && r.life.attack.is_none()); if s == 200 { let near = r.life.animals.iter().filter(|a| a.id == r.life.hunt_id()).map(|a| a.pos.distance(d.pos)).fold(99.0, f32::min); assert!(near > 15.0, "it goes: {near}"); } }
    // A hair too soon is not a miss, and says so by the same events.
    let mut r = Rig::new(SeaId::HighSeas); let d = bait(&r); until_attack(&mut r, &d);
    while r.life.attack.is_some_and(|a| a.ring > a.mark.1 + 0.05) { r.step(&d, DT); }
    assert!(!r.life.strike(false, false, &mut ev));
    let mut turned = false; for _ in 0..90 { assert!(r.step(&d, DT).is_none()); turned |= r.ev.contains(&Event::SharkTurned); }
    assert!(turned);
}
#[test]
fn out_of_the_water_is_safe_and_the_first_only_looks() {
    let mut r = Rig::new(SeaId::HighSeas); let mut d = bait(&r); until_attack(&mut r, &d);
    d.swimming = false;
    assert!(r.run(&d, 5.0).is_none() && r.life.attack.is_none());
    for (shark, creative) in [(1.0, false), (1.3, true)] {
        let mut r = Rig::new(SeaId::HighSeas); let mut d = bait(&r); d.shark = shark; d.creative = creative;
        let mut looked = false;
        for _ in 0..9000 { r.step(&d, DT); looked |= r.life.hunt.stage == shark::Stage::Warn; assert!(r.life.attack.is_none() || looked && r.life.hunt.interest == 0.0); if looked && r.life.hunt.stage == shark::Stage::Away { break; } assert!(r.life.attack.is_none()); }
        assert!(looked);
    }
}
#[test]
fn dolphins_come_when_called_and_tow_who_they_trust() {
    let mut r = Rig::new(SeaId::HighSeas); let mut d = diver(r.deep() - Vec3::Y * 3.0, Vec3::X);
    r.run(&d, 1.0); r.life.call_pod(d.pos);
    assert!(!r.life.grab(d.pos) && !r.life.feed(d.pos));
    let mut t = 0.0; while !r.life.groups.iter().any(|g| g.on && g.sp == Species::Dolphin && g.act == 1) { r.step(&d, DT); t += DT; assert!(t < 60.0, "they came not"); }
    println!("the pod came in {t:.0} s"); r.run(&d, 4.0);
    r.run(&d, 5.0);
    assert!(r.life.feed(d.pos) && r.life.trust >= 0.2);
    assert!(r.life.guarded(d.pos));
    let mut held = false; for _ in 0..300 { r.step(&d, DT); if r.life.grab(d.pos) { held = true; break; } }
    assert!(held, "a fin comes within reach");
    let from = d.pos;
    for s in 0..600 { r.step(&d, DT); let (fin, v) = r.life.tow().expect("still held"); assert!(fin.is_finite() && v.length() < 8.0 && fin.y < 0.6); let to = fin - Vec3::Y * 0.9; d.vel = (to - d.pos) / DT; if s > 5 { assert!(to.distance(d.pos) < 1.5, "no jolt: {}", to.distance(d.pos)); } d.pos = to; d.eye = to + Vec3::Y * 1.6; }
    println!("towed {:.0} m in 20 s", d.pos.distance(from)); assert!(d.pos.distance(from) > 70.0);
    d.swimming = false; d.aboard = true; r.step(&d, DT); assert!(r.life.held.is_none() && r.life.tow().is_none());
}
fn shore(r: &Rig) -> Option<Vec3> { r.place(2.0, 14.0, 10.0).map(|p| p.with_y(r.land.height(p.x, p.z))) }
#[test]
fn gaunts_keep_to_the_dark_land() {
    let mut r = Rig::new(SeaId::Isles); let Some(p) = shore(&r) else { panic!("no land in the isles") };
    let d = walker(p);
    assert!(r.run(&d, 20.0).is_none() && r.life.many[Species::Gaunt.n()] == 0, "none by day");
    r.night = 1.0;
    let mut t = 0.0; let mut near = 99.0f32;
    let hit = loop { let b = r.step(&d, DT); t += DT; sound(&r, "night"); for a in r.life.animals.iter().filter(|a| a.species == Species::Gaunt) { near = near.min(a.pos.distance(p)); } if b.is_some() || t > 180.0 { break b; } };
    println!("stood still in the dark: {hit:?} after {t:.0} s, nearest {near:.1}");
    assert_eq!(hit, Some(Blow::Gaunt)); assert!(t > 14.0, "time to see them come: {t}");
    assert!(r.run(&d, 12.0).is_none(), "then they draw back");
    // By a fire nobody is touched, however long the night.
    let mut r = Rig::new(SeaId::Isles); r.night = 1.0; r.lights.push((p + Vec3::Y * 0.5, 9.0));
    let mut seen = 0;
    for s in 0..7200 { assert!(r.step(&d, DT).is_none(), "touched in the light"); for a in r.life.animals.iter().filter(|a| a.species == Species::Gaunt) { seen += 1; assert!(s < 60 || flat(a.pos).distance(flat(p)) > 8.5, "stood in the light"); } }
    assert!(seen > 0, "they wait at its edge");
    // Dawn, and they are gone.
    r.night = 0.0; r.run(&d, 14.0); assert_eq!(r.life.many[Species::Gaunt.n()], 0);
    // Held light is as good.
    let mut r = Rig::new(SeaId::Isles); r.night = 1.0; let mut e = walker(p); e.light = 7.0; assert!(r.run(&e, 120.0).is_none());
    // In the water off the shore they cannot come; nor aboard.
    let mut r = Rig::new(SeaId::Isles); r.night = 1.0;
    if let Some(q) = r.place(-3.5, -1.0, 2.0) { let mut w = diver(q - Vec3::Y, Vec3::X); w.under = false; assert_ne!(r.run(&w, 120.0), Some(Blow::Gaunt)); }
}
#[test]
fn a_walk_gets_away_from_them() {
    for seed in [11, 3, 77, 5, 6, 8] {
    let mut r = Rig::of(seed, SeaId::Isles); let p = shore(&r).expect("land"); r.night = 1.0; let mut d = walker(p); r.run(&d, 13.0);
    // Straight for the nearest water, from wherever they have come to.
    let sea = (1..4000).map(|k| p + ahead(k as f32 * 2.4) * (k as f32).sqrt() * 3.0).find(|q| r.land.height(q.x, q.z) < -1.2).expect("a shore");
    for _ in 0..1800 {
        let n = (sea - d.pos).with_y(0.0).normalize_or(Vec3::X); let q = d.pos + n * 3.0 * DT; let h = r.land.height(q.x, q.z);
        d.pos = q.with_y(h); d.eye = d.pos + Vec3::Y * 1.6; d.ashore = h > 0.3; d.swimming = h < -0.8;
        assert_ne!(r.step(&d, DT), Some(Blow::Gaunt), "caught on the way to the water, {:?} from {p:?}, {:?}", d.pos, r.life.animals.iter().filter(|a| a.species == Species::Gaunt).map(|a| a.pos - d.pos).collect::<Vec<_>>());
        if h < -1.0 { break; }
    }
    }
}
#[test]
fn whales_blow_and_breach_and_sound() {
    for (sp, high) in [(Species::Humpback, 1.5), (Species::SpermWhale, 0.5)] {
        let mut r = Rig::new(SeaId::HighSeas); let p = r.deep(); let mut d = diver(p, Vec3::X); d.swimming = false; d.aboard = true;
        for n in &mut r.life.next { *n = f32::MAX; } r.life.next[sp.n()] = 0.0;
        let (mut top, mut low, mut blows, mut calls, mut breach, mut most) = (-99.0f32, 99.0f32, 0, 0, 0, 0.0f32); let mut was: Option<(u32, f32, f32)> = None;
        for s in 0..30000 {
            r.step(&d, DT); if s % 10 == 0 { sound(&r, "whale"); }
            for e in &r.ev { match e { Event::Burst(_, _, 40) => blows += 1, Event::Sound(Cue::Whale, ..) => calls += 1, Event::Sound(Cue::Breach, ..) => breach += 1, _ => {} } }
            if let Some(a) = r.life.animals.iter().find(|a| a.species == sp) { top = top.max(a.pos.y); low = low.min(a.pos.y); if let Some((id, y, q)) = was && id == a.id { most = most.max((a.pos.y - y).abs() / DT); assert!((a.pitch - q).abs() < 0.25, "no jerk"); } was = Some((a.id, a.pos.y, a.pitch)); }
            if r.life.next[sp.n()] > r.life.time { r.life.next[sp.n()] = 0.0; }
        }
        println!("{sp:?}: {low:.1} to {top:.1} m, {blows} blows, {calls} calls, {breach} breaches, {most:.1} m/s up or down at most");
        assert!(top > high - 2.0 && low < -8.0 && blows > 5 && calls > 1 && most < 16.0 && (sp != Species::Humpback || breach > 0 && top > high));
    }
}
#[test]
fn nets_and_eyes() {
    let mut r = Rig::new(SeaId::HighSeas); let mut d = diver(r.deep() - Vec3::Y * 5.0, Vec3::X); d.creative = true;
    for _ in 0..3000 { r.step(&d, DT); if r.life.many[Species::Sardine.n()] > 100 { break; } }
    r.run(&d, 5.0);
    let g = r.life.groups.iter().find(|g| g.on && g.sp == Species::Sardine).expect("sardines").at;
    let a = *r.life.animals.iter().filter(|a| a.species == Species::Sardine).min_by(|a, b| a.pos.distance(g).total_cmp(&b.pos.distance(g))).unwrap();
    let n = r.life.many[Species::Sardine.n()]; let from = a.pos - Vec3::X * 1.5;
    assert_eq!(r.life.seen(from, Vec3::X, 26.0, 0.35).map(|s| s.0), Some(Species::Sardine));
    let got = r.life.net(from, Vec3::X, false, false); assert!((1..=4).contains(&got), "{got}"); assert_eq!(r.life.many[Species::Sardine.n()], n - got);
    assert_eq!(r.life.net(from + Vec3::Y * 400.0, Vec3::X, true, true), 0);
    assert!(r.life.seen(from, Vec3::ZERO, f32::NAN, 0.1).is_none());
    r.step(&d, DT); sound(&r, "after the net");
}
#[test]
fn a_fast_boat_puts_up_flying_fish_and_draws_dolphins() {
    let mut r = Rig::new(SeaId::HighSeas); let p = r.deep(); let (mut flew, mut rode) = (false, false);
    for s in 0..9000 { let a = s as f32 * DT * 0.06; let q = p + vec3(a.sin(), 0.0, 1.0 - a.cos()) * 130.0; let v = ahead(a) * 7.8; let mut d = diver(q + Vec3::Y, ahead(a)); d.vel = v; d.swimming = false; d.under = false; d.aboard = true; r.step(&d, DT); if s % 5 == 0 { sound(&r, "boat"); } flew |= r.life.animals.iter().any(|a| a.species == Species::FlyingFish && a.pos.y > 0.8); rode |= r.life.groups.iter().any(|g| g.on && g.sp == Species::Dolphin && g.act == 2); }
    assert!(flew, "flying fish"); assert!(rode, "dolphins at the bow");
}
#[test]
fn whatever_it_is_given() {
    let mut rng = Rng::new(99);
    for sea in [SeaId::Isles, SeaId::HighSeas, SeaId::Ice] {
        let mut r = Rig::new(sea); let mut p = r.deep(); let odd = [f32::NAN, f32::INFINITY, -1e30, 1e9, 0.0];
        for s in 0..6000 {
            if rng.chance(0.01) { p = vec3(rng.range(-1500.0, 1500.0), rng.range(-30.0, 20.0), rng.range(-1500.0, 1500.0)); }
            p += vec3(rng.range(-0.3, 0.3), rng.range(-0.3, 0.3), rng.range(-0.3, 0.3));
            let mut d = diver(p, look(rng.range(-4.0, 4.0), rng.range(-1.5, 1.5)));
            d.vel = vec3(rng.range(-20.0, 20.0), 0.0, rng.range(-20.0, 20.0)); d.swimming = rng.chance(0.7); d.ashore = !d.swimming && rng.chance(0.5); d.aboard = !d.swimming && !d.ashore; d.shark = rng.range(0.0, 3.0); d.bleeding = rng.chance(0.5); d.light = rng.range(-2.0, 12.0);
            if rng.chance(0.02) { let o = *rng.pick(&odd); match rng.below(5) { 0 => d.pos.x = o, 1 => d.look = Vec3::splat(o), 2 => d.vel.z = o, 3 => d.shark = o, _ => d.light = o } }
            r.night = if rng.chance(0.005) { *rng.pick(&odd) } else { ((s as f32) * 0.002).sin().abs() }; r.calm = rng.range(0.0, 5.0);
            r.lights = vec![(p, rng.range(-1.0, 9.0)), (Vec3::splat(*rng.pick(&odd)), 5.0)]; r.shelters = vec![p - Vec3::Y * 2.0, Vec3::splat(*rng.pick(&odd))];
            let dt = match rng.below(40) { 0 => 0.0, 1 => f32::NAN, 2 => 5.0, 3 => -1.0, _ => rng.range(0.001, 0.05) };
            let was = r.t; r.step(&d, dt); if !r.t.is_finite() || r.t < was { r.t = was; }
            let mut ev = vec![];
            match rng.below(30) { 0 => { r.life.strike(rng.chance(0.5), true, &mut ev); } 1 => { r.life.net(d.eye, d.look, rng.chance(0.5), true); } 2 => { r.life.grab(d.pos); } 3 => { r.life.feed(d.pos); } 4 => r.life.call_pod(d.pos), 5 => { r.life.seen(d.eye, d.look, 420.0, 0.05); } 6 => r.life.held = Some(rng.below(2000)), _ => {} }
            assert!(r.life.animals.len() <= MOST && r.life.animals.len() == r.life.minds.len());
            assert!(r.life.animals.iter().all(|a| a.pos.is_finite() && a.yaw.is_finite() && a.pitch.is_finite() && a.roll.is_finite() && a.scale.is_finite() && a.phase.is_finite() && a.stroke.is_finite()));
            assert!(r.life.tow().is_none_or(|t| t.0.is_finite() && t.1.is_finite()) && r.life.attack.is_none_or(|a| a.ring.is_finite() && a.from.is_finite()));
            for sp in Species::ALL { if s % 500 == 0 { assert_eq!(r.life.many[sp.n()] as usize, r.life.animals.iter().filter(|a| a.species == *sp).count()); } }
        }
    }
}
#[test]
fn the_same_seed_gives_the_same_sea() {
    let go = || { let mut r = Rig::new(SeaId::Isles); let d = diver(r.deep() - Vec3::Y * 3.0, Vec3::X); r.run(&d, 20.0); r.life.animals.iter().map(|a| (a.id, a.pos)).collect::<Vec<_>>() };
    assert_eq!(go(), go());
}
/// How long a step takes: `cargo test --release -p fas_core life::tests::time -- --nocapture`.
#[test]
fn time() {
    for sea in [SeaId::Isles, SeaId::HighSeas, SeaId::Ice] {
        for (low, high) in [(-200.0, -20.0), (-16.0, -5.0)] {
            let mut r = Rig::new(sea); let Some(p) = r.place(low, high, 25.0) else { continue };
            let at = |s: u32| { let a = s as f32 * 0.004; let mut d = diver(p + vec3(a.sin() * 9.0, -3.0, a.cos() * 9.0), look(a, 0.0)); d.creative = true; d };
            let first = std::time::Instant::now(); r.step(&at(0), DT); let first = first.elapsed();
            for s in 0..1800 { r.step(&at(s), DT); }
            let (mut worst, mut many) = (0.0f64, 0); let all = std::time::Instant::now();
            for s in 1800..4800 { let one = std::time::Instant::now(); r.step(&at(s), DT); worst = worst.max(one.elapsed().as_secs_f64() * 1e3); many = many.max(r.life.animals.len()); }
            let mean = all.elapsed().as_secs_f64() * 1e3 / 3000.0;
            println!("{sea:?} over {high} m: up to {many} animals, {mean:.3} ms a step, worst {worst:.2}, the first {:.1} ms", first.as_secs_f64() * 1e3);
            assert!(cfg!(debug_assertions) || mean < 1.0, "{mean} ms");
        }
    }
}
