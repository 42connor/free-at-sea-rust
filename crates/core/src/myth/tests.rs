use super::*;
use crate::{event::Event, seas::Climate};

/// A player, and the sea about them. `boat`: at a helm.
struct Sim { m: Myths, pos: Vec3, way: Vec3, look: Vec3, boat: bool, lit: bool, sea: SeaId, night: f32, rough: f32, storm: bool, mist: f32, moon: bool, home: bool, deep: f32, sound: f32, t: f32, ev: Events, told: Events, struck: u32, most: f32 }
const DT: f32 = 1.0 / 30.0;
impl Sim {
    fn new(seed: u64) -> Self { Self { m: Myths::new(seed), pos: Vec3::ZERO, way: Vec3::ZERO, look: Vec3::X, boat: true, lit: false, sea: SeaId::HighSeas, night: 0.0, rough: 0.0, storm: false, mist: 0.0, moon: false, home: false, deep: 200.0, sound: 1.0, t: 0.0, ev: vec![], told: vec![], struck: 0, most: 0.0 } }
    fn with(id: MythId, seed: u64) -> Self { let mut s = Self::new(seed); s.boat = id != MythId::Leviathan; s.bring(id); s }
    fn bring(&mut self, id: MythId) { let far = match id { MythId::Kraken | MythId::StElmo => 0.0, MythId::Selkie => 40.0, MythId::Serpent => 55.0, _ => 170.0 }; self.lit = false; self.way = Vec3::ZERO; self.m.force(id, self.pos + vec3(-far, 0.0, 1.0)); }
    fn step(&mut self) {
        self.t += DT; let water = Water { t: self.t, calm: 1.0 + 3.0 * self.rough };
        self.pos += self.way * DT; self.pos.y = if self.boat { water.height(self.pos.x, self.pos.z) } else { -1.0 };
        let prey = Prey { pos: self.pos, eye: self.pos + Vec3::Y * 1.6, look: self.look, vel: self.way, swimming: !self.boat, under: false, ashore: false, aboard: self.boat, light: if self.lit { 11.0 } else { 0.0 }, bleeding: false, creative: false, shark: 1.0 };
        let scene = Scene { night: self.night, time: self.t, climate: Climate { mist: self.mist, ..Default::default() }, sea: self.sea, rough: self.rough, lights: &[], shelters: &[] };
        let (deep, home) = (self.deep, self.home);
        let r = Round { prey: &prey, helm: self.boat.then_some((self.pos, self.way)), scene: &scene, storm: self.storm, full_moon: self.moon, water, ground: &|_, _| -deep, home: &|_| home, hull: self.boat.then_some(Hull { yaw: 0.0, half: 2.5, mast: 2.9, sound: self.sound }) };
        let (shove, struck) = self.m.step(DT, &r, &mut self.ev);
        assert!(shove.is_finite() && shove.y == 0.0 && shove.length() <= SHOVE_MAX + 1e-3); self.most = self.most.max(shove.length()); self.struck += struck as u32;
        if self.boat { self.pos += shove * DT; }
        assert!((0.0..=1.0).contains(&self.m.progress)); assert_eq!(self.m.now.is_some(), self.m.meeting.is_some());
        for l in &self.m.limbs { assert!(l.pos.is_finite() && l.rot.is_normalized() && l.scale > 0.0 && l.phase.is_finite()); assert_eq!(Some(l.id), self.m.now, "never two at once"); assert!(LIMB_SIZES.iter().any(|s| s.0 == l.id && s.1 == l.part)); }
        self.told.append(&mut self.ev);
    }
    fn face(&mut self, p: Vec3) { self.look = (p - self.pos - Vec3::Y * 1.6).normalize_or(Vec3::X); }
    fn act(&mut self, t: Tool) -> bool { let y = self.m.act(t, self.pos + Vec3::Y * 1.6, self.look, &mut self.ev); self.told.append(&mut self.ev); y }
    fn got(&self, e: Event) -> bool { self.told.contains(&e) }
    fn it(&self) -> &Meeting { self.m.meeting.as_ref().expect("somebody here") }
    /// Somebody who does what the task asks.
    fn play(&mut self, horn: bool) {
        let mid = self.it().mid; let to = (mid - self.pos).with_y(0.0); let d = to.length(); let dir = to.normalize_or(Vec3::X);
        match self.it().id {
            MythId::Kraken => if let Some((into, arm)) = self.it().rearing() { self.face(arm); if into > REAR_OPENS + 0.2 { self.act(if horn { Tool::Horn } else { Tool::Spear }); } },
            MythId::Serpent => { self.face(mid + Vec3::Y * 4.0); self.way = vec3(4.0, 0.0, 0.0); }
            MythId::IslandFish => if self.it().waking() { self.way = -dir * 8.0; } else { self.way = if d > 25.0 { dir * 8.0 } else { Vec3::ZERO }; self.act(Tool::Hand); },
            MythId::Selkie => { self.face(mid + Vec3::Y); self.way = Vec3::ZERO; }
            MythId::Dutchman => { self.lit = true; self.way = if d > 30.0 { dir * 2.0 } else { Vec3::ZERO }; }
            MythId::StElmo => self.way = vec3(6.0, 0.0, 0.0),
            MythId::Leviathan => self.way = Vec3::ZERO,
        }
    }
    /// Seconds until it has gone.
    fn run(&mut self, mut each: impl FnMut(&mut Self)) -> f32 { let t = self.t; while self.m.now.is_some() { each(self); self.step(); assert!(self.t - t < 300.0, "{:?} never leaves", self.m.now); } assert!(self.m.limbs.is_empty() && self.m.task.is_empty() && self.m.progress == 0.0); self.t - t }
}

#[test]
fn every_legend_can_be_seen_through() {
    for &id in MythId::ALL { for seed in 0..6 {
        let mut s = Sim::with(id, seed); let horn = seed % 2 == 0; let took = s.run(|s| s.play(horn));
        if seed < 2 { println!("{id:?} took {took:.0} s, struck {}", s.struck); }
        assert!(s.got(Event::MythMet(id)) && s.got(Event::MythDone(id)), "{id:?} seed {seed} after {took}: {:?}", s.told);
        assert!(s.got(Event::GotRelic(spec(id).relic.unwrap()))); assert_eq!(s.m.remember(), (vec![id], vec![id]));
        assert!((55.0..=250.0).contains(&took), "{id:?} took {took}");
        s.told.clear(); s.bring(id); s.run(|s| s.play(horn)); assert!(s.got(Event::MythDone(id)) && !s.told.iter().any(|e| matches!(e, Event::GotRelic(_))), "no second relic");
    } }
}
#[test]
fn every_legend_can_be_failed_safely() {
    for &id in MythId::ALL { for seed in 0..4 {
        let mut s = Sim::with(id, seed);
        let took = s.run(|s| s.way = match id {
            MythId::Serpent => { s.look = Vec3::Y; Vec3::ZERO }
            MythId::Selkie | MythId::Leviathan => vec3(if s.t % 6.0 < 4.0 { 5.0 } else { -5.0 }, 0.0, 0.0),
            MythId::IslandFish => { let to = (s.it().mid - s.pos).with_y(0.0); if to.length() > 30.0 { to.normalize_or_zero() * 7.0 } else { Vec3::ZERO } }
            _ => Vec3::ZERO });
        assert!(s.got(Event::MythMet(id)), "{id:?}"); assert!(!s.got(Event::MythDone(id)) && s.m.done.is_empty(), "{id:?} seed {seed}"); assert!(s.struck <= 3 && took < 250.0, "{id:?} struck {} in {took}", s.struck);
    } }
}
#[test]
fn a_worn_hull_is_not_struck() { for id in [MythId::Kraken, MythId::Serpent] { let mut s = Sim::with(id, 1); s.sound = 0.2; s.run(|s| s.look = Vec3::Y); assert_eq!(s.struck, 0); } }
#[test]
fn a_blow_too_soon_turns_nothing() {
    let mut s = Sim::with(MythId::Kraken, 3); while s.it().rearing().is_none() { s.step(); }
    assert!(s.act(Tool::Horn)); assert_eq!(s.m.progress, 0.0);
}
#[test]
fn running_tears_free_of_the_kraken_and_a_fast_boat_outruns_it() {
    let mut s = Sim::with(MythId::Kraken, 1); let took = s.run(|s| s.way = vec3(11.0, 0.0, 0.0)); assert!(took < 60.0 && s.got(Event::MythMet(MythId::Kraken)) && s.most > 4.0);
    let mut s = Sim::with(MythId::Kraken, 1); s.run(|s| s.way = vec3(25.0, 0.0, 0.0)); assert!(!s.got(Event::MythMet(MythId::Kraken)) && s.struck == 0);
}
#[test]
fn arms_and_coils_hold_together() {
    let mut s = Sim::with(MythId::Kraken, 2); let mut across = false;
    while s.it().stage != Stage::Leave {
        s.step();
        for a in s.m.limbs.chunks(limbs::LINKS + 1).take(8) {
            for (k, w) in a[..limbs::LINKS].windows(2).enumerate() { assert!(w[0].pos.distance(w[1].pos) <= limbs::LINK * (limbs::taper(k) + limbs::taper(k + 1)) * 0.5 + 1e-2); }
            across |= a[5..].iter().any(|l| (l.pos - s.pos).with_y(0.0).length() < 3.0 && (-1.0..6.0).contains(&l.pos.y));
        }
    }
    assert!(across, "an arm comes down across the boat");
    let mut s = Sim::with(MythId::Serpent, 2); let mut over = 0;
    for _ in 0..1200 { s.step(); let c: Vec<_> = s.m.limbs.iter().filter(|l| l.part == 1).collect(); for w in c.windows(2) { assert!(w[0].pos.distance(w[1].pos) <= meet::COIL + 1e-2); } if s.t > 10.0 { over = over.max(c.iter().filter(|l| l.pos.y > 0.5).count()); assert!(c.iter().any(|l| l.pos.y < -1.0)); } }
    assert!(over > 5, "coils show over the water");
}
#[test]
fn whoever_follows_the_hint_meets_it_and_nobody_waits_for_ever() {
    for &id in MythId::ALL { let mut total = 0.0; for seed in 0..8 {
        let mut s = Sim::new(seed);
        match id { MythId::Kraken => s.night = 1.0, MythId::Serpent => s.night = 0.5, MythId::IslandFish => {}, MythId::Selkie => { s.sea = SeaId::Kelp; s.night = 1.0; s.moon = true; } MythId::Dutchman => { s.sea = SeaId::Graveyard; s.night = 1.0; s.mist = 0.6; } MythId::StElmo => { s.sea = SeaId::Isles; s.deep = 20.0; s.storm = true; s.rough = 1.0; } MythId::Leviathan => { s.boat = false; s.night = 1.0; } }
        // Another may be met on the way, and is let go by.
        while s.t < 3000.0 && s.m.now != Some(id) { s.step(); }
        assert!(s.m.now == Some(id) && s.t > QUIET_FIRST - 1.0, "{id:?} seed {seed}"); total += s.t;
    } println!("{id:?}: {:.0} s on average", total / 8.0); }
}
#[test]
fn none_comes_at_home_or_where_it_does_not_live() {
    let mut s = Sim::new(5); s.night = 1.0; s.home = true; for _ in 0..40_000 { s.step(); assert!(s.m.now.is_none()); }
    let mut s = Sim::new(5); s.sea = SeaId::Isles; s.deep = 20.0; for _ in 0..40_000 { s.step(); assert!(s.m.now.is_none()); }
}
#[test]
fn it_is_quiet_after_one_has_gone() {
    let mut s = Sim::with(MythId::Kraken, 7); s.night = 1.0; s.run(|s| s.play(false)); let t = s.t; while s.m.now.is_none() { s.step(); assert!(s.t < t + 3000.0); } assert!(s.t - t >= QUIET - 1.0);
}
#[test]
fn going_far_off_ends_it_and_bad_numbers_do_nothing() {
    for &id in MythId::ALL { let mut s = Sim::with(id, 1); for _ in 0..400 { s.step(); } s.told.clear(); s.pos.x += 5000.0; let took = s.run(|_| {}); assert!(took < 25.0 && !s.got(Event::MythDone(id)), "{id:?} {took}"); }
    let mut s = Sim::with(MythId::Serpent, 1); s.look = Vec3::NAN; s.step(); s.look = Vec3::X; s.step(); assert!(!s.m.act(Tool::Horn, Vec3::NAN, Vec3::X, &mut vec![]));
    s.m.force(MythId::Dutchman, Vec3::splat(f32::INFINITY)); for _ in 0..60 { s.step(); }
}
#[test]
fn the_island_bears_a_foot() {
    let mut s = Sim::with(MythId::IslandFish, 1); for _ in 0..600 { s.step(); }
    let m = s.it().mid; let f = s.m.floor(m + Vec3::Y * 5.0, 3.0).expect("a back to stand on"); assert!(f.y > 3.0 && f.y < 5.0); assert!(s.m.floor(m + vec3(80.0, 5.0, 0.0), 9.0).is_none());
}
#[test]
fn memory_survives() { let mut a = Myths::new(1); a.recall((vec![MythId::Selkie, MythId::Kraken, MythId::Kraken], vec![MythId::Kraken])); let mut b = Myths::new(2); b.recall(a.remember()); assert_eq!(b.remember(), (vec![MythId::Kraken, MythId::Selkie], vec![MythId::Kraken])); }
#[test]
fn words_are_plain() { for &id in MythId::ALL { let s = spec(id); assert_eq!(s.id, id); assert_eq!(s.power, crate::progress::relic_power(s.relic.unwrap())); for w in [s.name, s.hint, s.feat, s.relic_name, s.relic_text, s.power] { assert!(!w.is_empty() && !w.contains(['!', '\u{2014}', '\u{2013}'])); } } }
/// Through the real land, boats and works, as the game calls it.
#[test]
fn runs_in_the_real_world() {
    use crate::{kit::Works, land::Land, seas::Atlas, vessel::Fleet, village::Villages};
    let land = Land::new(std::sync::Arc::new(Atlas::new(3, SeaId::Blue)), vec![]); let at = vec3(900.0, 0.0, 900.0); let (works, villages, fleet) = (Works::starter(Vec3::ZERO, 0.0), Villages::default(), Fleet::starter(at));
    for &id in MythId::ALL { let mut m = Myths::new(3); m.force(id, at + vec3(40.0, 0.0, 0.0)); let mut ev = vec![];
        for k in 0..9000 {
            let t = k as f32 * DT; let solid = Solid { land: &land, works: &works, fleet: &fleet, villages: &villages, water: Water { t, calm: 1.0 }, isle: None };
            let prey = Prey { pos: at, eye: at + Vec3::Y, look: Vec3::X, vel: Vec3::ZERO, swimming: false, under: false, ashore: false, aboard: true, light: 0.0, bleeding: false, creative: false, shark: 1.0 };
            let scene = Scene { night: 1.0, time: t, climate: Climate::default(), sea: SeaId::Blue, rough: 0.0, lights: &[], shelters: &[] };
            assert!(m.tick(DT, &prey, Some((at, Vec3::ZERO)), &scene, false, false, &solid, &mut ev).0.is_finite()); if m.now.is_none() { break; }
        }
        assert!(m.now.is_none() && ev.contains(&Event::MythMet(id)), "{id:?}");
    }
}
