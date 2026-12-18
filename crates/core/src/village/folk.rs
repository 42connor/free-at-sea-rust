//! Who lives in a village, and their days: work by trade, meals at the hearth, an errand or a sit at the jetty's end, home to bed;
//! one of them keeps the night watch. Only villages with the player near are moved; the rest are where the hour would have them once he comes.
use super::{Look, Person, Pose, looks, plan::{At, Nav, Place, flat, height_of}, Village, Site};
use crate::{clock::Clock, ids::*, math::*};
use glam::{Vec2, Vec3};

/// Where somebody of a trade works: by a thing, in the work building's door, along the jetty, at the fire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wk { By(VillageProp), Main, Jetty, Fire }
type Role = (&'static str, &'static [Wk]);
/// The people of each kind of village, the ones the missions ask for first: a village has the first few of its list.
pub fn roster(k: VillageKind) -> (&'static [Role], usize, usize) {
    use VillageProp as P; use Wk::*;
    match k {
        VillageKind::Fishing => (&[("Skipper", &[Jetty, By(P::Pots)]), ("Net-mender", &[By(P::Nets)]), ("Smoker", &[Main, By(P::Rack)]), ("Trap-setter", &[By(P::Pots), Jetty]), ("Deckhand", &[By(P::Rack), Jetty]), ("Elder", &[Fire, By(P::Board)]), ("Fisher", &[Jetty, By(P::Nets)]), ("Fish-wife", &[By(P::Rack), By(P::Crates)])], 6, 8),
        VillageKind::Post => (&[("Trader", &[Main]), ("Pump-hand", &[By(P::Pump)]), ("Postmaster", &[By(P::Board), Main]), ("Cook", &[Fire]), ("Porter", &[By(P::Crates), By(P::Crane)]), ("Ferryman", &[Jetty]), ("Clerk", &[Main, By(P::Crates)])], 6, 7),
        VillageKind::Boatyard => (&[("Shipwright", &[By(P::BoatFrame), By(P::Slip)]), ("Caulker", &[By(P::Slip), By(P::BoatFrame)]), ("Sawyer", &[By(P::Crates)]), ("Apprentice", &[By(P::Crates), By(P::BoatFrame)]), ("Sailmaker", &[Main]), ("Rigger", &[Jetty, By(P::BoatFrame)])], 5, 6),
        VillageKind::Salt => (&[("Salt-master", &[By(P::SaltPan), By(P::SaltHeap)]), ("Raker", &[By(P::SaltPan)]), ("Boiler", &[Main]), ("Carrier", &[By(P::SaltHeap), Jetty]), ("Pan-hand", &[By(P::Windpump), By(P::SaltPan)])], 4, 5),
        VillageKind::Pearl => (&[("Dive-master", &[Main, Jetty]), ("Grader", &[By(P::ShellTable)]), ("Diver", &[Jetty, By(P::ShellTable)]), ("Tender", &[Jetty]), ("Shell-opener", &[By(P::ShellTable)]), ("Cook", &[Fire])], 5, 6),
        VillageKind::Light => (&[("Keeper", &[By(P::Tower)]), ("Under-keeper", &[By(P::Bell), By(P::Tower)]), ("Pilot", &[Jetty]), ("Cook", &[Fire])], 4, 4),
        VillageKind::Station => (&[("Station chief", &[Main]), ("Biologist", &[By(P::ShellTable)]), ("Dive tech", &[By(P::Crane), Jetty]), ("Radio operator", &[By(P::Mast)]), ("Cook", &[Fire])], 5, 5),
    }
}
const WOMEN: &[&str] = &["Odile", "Tilda", "Esme", "Lina", "Petra", "Ines", "Vida", "Mab", "Ama", "Dessa", "Ottie", "Sabe", "Juno", "Mirren", "Ysa", "Noor", "Edda"];
const MEN: &[&str] = &["Hale", "Rafe", "Wim", "Cato", "Moss", "Abel", "Fen", "Roo", "Sander", "Corin", "Ruel", "Pim", "Teo", "Lalo", "Bram", "Kit", "Solly"];
const FAMILIES: &[&str] = &["Kerrow", "Tamsel", "Orrin", "Vellan", "Pellow", "Brinnet", "Merrin", "Haskel", "Ostry", "Callo", "Dresset", "Wenning"];

/// Somebody's day, kept beside the `Person` that is drawn.
#[derive(Clone, Debug, Default)]
pub struct Mind {
    home: usize, work: Vec<usize>, hearth: Option<usize>, seat: Option<usize>, decks: Vec<usize>, watch: bool, n: u32, seed: u64, speed: f32,
    /// Where they are bound or have got to, the way there, and how long they stay.
    at: usize, path: Vec<Vec2>, leg: usize, wait: f32, round: u32, routine: u8, wave: f32, greet: f32, pub inside: bool, /// Carried off somewhere by the player.
    pub away: bool, /// Being talked to.
    pub held: bool,
}
const WORK: u8 = 0; const MEAL: u8 = 1; const SLEEP: u8 = 2;

/// Everybody in a village: their names, looks, homes and work.
pub fn people(v: &Village, s: &Site, seed: u64, out: &mut Vec<Person>, minds: &mut Vec<Mind>) {
    let mut r = Rng::new(seed ^ (v.id as u64).wrapping_mul(0x9E37_79B9) ^ 0x0f01);
    let (roles, lo, hi) = roster(v.kind); let many = (lo + r.below(hi - lo + 1)).min(roles.len());
    let doors = |main: bool| s.b.places.iter().enumerate().filter(move |(_, p)| p.at == At::Door && p.main == main).map(|(n, _)| n).collect::<Vec<_>>();
    let mut beds = doors(false); if beds.is_empty() { beds = doors(true); } if beds.is_empty() { return; }
    let of = |at: At| s.b.places.iter().enumerate().filter(move |(_, p)| p.at == at).map(|(n, _)| n).collect::<Vec<_>>();
    let (hearths, seats, decks) = (of(At::Hearth), of(At::Seat), of(At::Deck));
    let families = [*r.pick(FAMILIES), *r.pick(FAMILIES), *r.pick(FAMILIES)]; let palette = looks();
    for (n, &(trade, at)) in roles.iter().take(many).enumerate() {
        let female = match trade { "Dive-master" | "Biologist" | "Fish-wife" | "Smoker" => true, "Trader" | "Shipwright" | "Sawyer" | "Postmaster" | "Porter" => false, _ => r.chance(0.5) };
        let mut name = String::new();
        for k in 0..20 { name = format!("{} {}", r.pick(if female { WOMEN } else { MEN }), families[if k < 10 { n % 3 } else { r.below(3) }]); if out.iter().rev().take(n).all(|p| p.name != name) { break; } }
        let old = matches!(trade, "Elder" | "Keeper" | "Salt-master") || r.chance(0.15);
        let base = palette[1 + r.below(palette.len() - 1)].1; let fade = r.range(0.62, 0.95);
        let look = Look { female, skin: r.below(8) as u8, hair: if female { *r.pick(&[2u8, 3, 4, 5, 2, 7]) } else { *r.pick(&[0u8, 1, 5, 6, 7, 0]) }, hair_tint: if old { 6 } else { r.below(6) as u8 }, jacket: base.jacket.map(|c| (c as f32 * fade + 14.0).min(255.0) as u8), trousers: r.below(7) as u8, beard: !female && r.chance(if old { 0.8 } else { 0.35 }) };
        let mut work = vec![];
        for w in at { for (k, p) in s.b.places.iter().enumerate() { if !work.contains(&k) && match w { Wk::By(q) => p.at == At::Work && p.prop == Some(*q), Wk::Main => p.at == At::Door && p.main, Wk::Jetty => p.at == At::Seat, Wk::Fire => p.at == At::Hearth } { work.push(k); } } }
        work.truncate(4);
        let home = beds[n % beds.len()]; let door = s.b.places[home].pos; let id = v.id * 16 + n as u32;
        out.push(Person { id, village: v.id, name, trade, look, pos: s.b.places[home].hut.and_then(|h| s.b.huts.get(h)).copied().unwrap_or(door), yaw: 0.0, pose: Pose::Lie, phase: r.f() * TAU });
        let pick = |l: &[usize]| if l.is_empty() { None } else { Some(l[n % l.len()]) };
        minds.push(Mind { home, work, hearth: pick(&hearths), seat: pick(&seats), decks: decks.clone(), watch: n + 1 == many, n: n as u32, seed: r.next() as u64, speed: r.range(1.0, 1.35), at: home, inside: true, round: r.below(7) as u32, ..Default::default() });
    }
}

impl Mind {
    /// What part of their day it is. Nobody keeps quite the same hours.
    fn part(&self, at: f32, storm: bool) -> u8 {
        let j = (self.n as f32 * 0.37).fract() * 0.03;
        if self.watch { return if at > 0.965 || at < 0.2 { SLEEP } else if (0.62..0.7).contains(&at) { MEAL } else { WORK }; }
        if storm || (at > 0.735 + j && at < 0.94 + j) { SLEEP } else if at > 0.61 + j || (0.29 + j..0.325 + j).contains(&at) || at < 0.02 + j { MEAL } else { WORK }
    }
    /// Where they go next: through a round of their own work, the water, the fire and an errand.
    fn next(&mut self, part: u8, night: bool, places: &[Place]) -> usize {
        self.round = self.round.wrapping_add(1); let k = self.round as usize; let some = |l: &[usize]| if l.is_empty() { None } else { Some(l[(k + self.n as usize) % l.len()]) };
        let chance = crate::noise::hash2(self.round as i32, self.n as i32, self.seed as u32) % 100;
        let goal = match part {
            SLEEP => Some(self.home), MEAL => self.hearth,
            _ if night => if k % 3 == 0 { some(&self.decks) } else if k % 3 == 1 { self.hearth } else { self.seat },
            _ => match k % 7 { 2 => self.seat, 4 => self.hearth, 6 => if chance < 50 { some(&self.decks) } else { some(&(0..places.len()).filter(|&p| places[p].at == At::Door).collect::<Vec<_>>()) }, _ => some(&self.work) },
        };
        self.wait = match part { SLEEP => 1.0, MEAL => 40.0, _ => 14.0 + (chance as f32) * 0.22 };
        goal.unwrap_or(self.home)
    }
}
/// Puts somebody straight to where the hour would have them.
pub fn settle(p: &mut Person, m: &mut Mind, s: &Site, clock: &Clock, storm: bool) {
    m.routine = m.part(clock.at, storm); m.at = m.next(m.routine, clock.is_dark(), &s.b.places); m.path.clear(); m.leg = 0; m.wave = 0.0; arrive(p, m, s);
}
fn arrive(p: &mut Person, m: &mut Mind, s: &Site) {
    let Some(q) = s.b.places.get(m.at) else { return };
    m.path.clear(); m.leg = 0; m.inside = false; p.pos = q.sit.unwrap_or(q.pos); p.yaw = q.look;
    p.pose = match q.at { At::Seat | At::Hearth => Pose::Sit, At::Work => Pose::Work, _ => Pose::Stand };
    if m.routine == SLEEP && m.at == m.home { m.inside = true; p.pose = Pose::Lie; if let Some(h) = q.hut.and_then(|h| s.b.huts.get(h)) { p.pos = *h; } }
    else if q.at == At::Door && q.main { p.pose = Pose::Work; }
}
fn turn(p: &mut Person, to: f32, dt: f32) { p.yaw = wrap(p.yaw + wrap(to - p.yaw) * ease(dt, 0.18)); }
/// One step of one person's day.
#[allow(clippy::too_many_arguments)]
pub fn step(p: &mut Person, m: &mut Mind, s: &Site, nav: &Nav, dt: f32, clock: &Clock, storm: bool, player: Vec3) {
    if m.away { m.inside = true; return; }
    let part = m.part(clock.at, storm); let to = player - p.pos; let far = if to.y.abs() < 2.5 { flat(to).length() } else { 99.0 };
    p.phase = (p.phase + dt * if p.pose == Pose::Walk { m.speed * 4.4 } else { 2.0 }) % (TAU * 64.0);
    m.greet -= dt;
    if m.inside { if part == SLEEP { return; } if let Some(q) = s.b.places.get(m.home) { p.pos = q.pos; p.yaw = q.look; } m.inside = false; p.pose = Pose::Stand; m.wait = 0.0; m.at = m.home; m.path.clear(); }
    let walking = m.leg < m.path.len(); let seated = p.pose == Pose::Sit;
    if m.held { if !seated { p.pose = Pose::Stand; turn(p, yaw_of(to), dt); } return; }
    // A wave to whoever comes by, once in a while.
    if far < 8.0 && m.greet <= 0.0 && m.wave <= 0.0 { m.greet = 50.0 + m.n as f32 * 7.0; if !seated { m.wave = 2.2; } }
    if m.wave > 0.0 { m.wave -= dt; p.pose = if m.wave > 0.0 { Pose::Wave } else if walking { Pose::Walk } else { Pose::Stand }; turn(p, yaw_of(to), dt); return; }
    if walking {
        let goal = m.path[m.leg]; let d = goal - flat(p.pos); let len = d.length(); let go = m.speed * dt;
        let h = d.y.atan2(d.x);
        if far < 0.9 && far > 0.05 && wrap(yaw_of(to) - h).abs() < 1.0 { p.pose = Pose::Stand; return; } // Somebody in the way: wait for them.
        p.pose = Pose::Walk; turn(p, h, dt);
        let q = if len <= go { m.leg += 1; goal } else { flat(p.pos) + d / len * go };
        p.pos = Vec3::new(q.x, height_of(&s.b.slabs, q).unwrap_or(p.pos.y), q.y);
        if m.leg >= m.path.len() { arrive(p, m, s); }
        return;
    }
    if let Some(q) = s.b.places.get(m.at) {
        let idle = matches!(q.at, At::Work) || q.at == At::Door && q.main;
        if !seated { if far < 3.0 { p.pose = Pose::Stand; turn(p, yaw_of(to), dt); } else { if idle { p.pose = Pose::Work; } turn(p, q.look, dt); } }
    }
    m.wait -= dt;
    if part == m.routine && m.wait > 0.0 { return; }
    m.routine = part; let was = m.at; let next = m.next(part, clock.is_dark(), &s.b.places);
    if next == was { if part == SLEEP { arrive(p, m, s); } return; }
    let (Some(a), Some(b)) = (s.b.places.get(was), s.b.places.get(next)) else { return };
    if let Some(mut way) = nav.route(flat(a.pos), flat(b.pos)) {
        // Up from a seat first, and down into one last.
        way.insert(0, flat(a.pos)); if let Some(q) = b.sit { way.push(flat(q)); }
        m.path = way; m.leg = 0; m.at = next;
    }
}
