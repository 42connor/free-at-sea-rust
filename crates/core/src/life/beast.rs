//! What walks the land. Each kind has its ground (beach, grass, hill, wood, scrub, rock, wreck, camp, ice, mud, shallows), found
//! from the seed a square at a time, and its temper: it flees, hides, stands its ground, hunts, or does not much mind. Each
//! notices by sight (in front of it, less far in the dark) and by sound (the faster the feet, the farther off), sleeps at its
//! hour, keeps to ground it can stand on, and is not there at all until it is near enough to be met.
use super::{kinds::*, swim::{grow, lie}, *};
use crate::{event::Tone, land::{CHUNK, Ground}};

/// A square of land this wide has its own animals; squares this far off are lived in.
const CELL: f32 = 34.0;
const FAR: f32 = 84.0;
/// The most that walk or fly over the land at once.
pub(super) const LAND_MOST: usize = 84;
const UNSEEN: (f32, f32) = (26.0, 78.0);
const IDLE: u8 = 0;
const WALK: u8 = 1;
pub(super) const FLEE: u8 = 2;
const HIDE: u8 = 3;
const WARN: u8 = 4;
pub(super) const CHARGE: u8 = 5;
const SLEEP: u8 = 6;
const STALK: u8 = 7;
/// Off for good: gone as soon as no one is looking.
const AWAY: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Shy { Flee, Hide, /// Warns, and strikes whoever stays.
    Guard, Hunter, /// Steps aside when all but trodden on.
    Tame, /// Comes to look, and keeps its distance.
    Curious }
/// How a kind takes the world: how far it sees and hears, when it sleeps (-1 by night, 1 by day), the steepest it climbs (rise
/// to a metre gone), the lowest and highest ground it keeps to, and how far its bite reaches.
#[derive(Clone, Copy, Debug)]
pub(super) struct Temper { pub shy: Shy, pub sight: f32, pub hear: f32, pub sleep: i8, pub steep: f32, pub dry: f32, pub top: f32, pub bite: f32 }
#[allow(clippy::too_many_arguments)]
const fn t(shy: Shy, sight: f32, hear: f32, sleep: i8, steep: f32, dry: f32, top: f32, bite: f32) -> Temper { Temper { shy, sight, hear, sleep, steep, dry, top, bite } }
const ANYWHERE: f32 = 1e9;
pub(super) fn temper(s: Species) -> Temper {
    use Species as S;
    match s {
        S::BeachCrab => t(Shy::Hide, 7.0, 5.0, 0, 1.0, 0.05, 3.0, 0.0),
        S::Goat => t(Shy::Flee, 26.0, 14.0, -1, 2.6, 0.4, ANYWHERE, 0.0),
        S::Boar => t(Shy::Guard, 14.0, 12.0, -1, 1.0, 0.35, ANYWHERE, 1.3),
        S::Deer => t(Shy::Flee, 34.0, 18.0, -1, 1.1, 0.4, ANYWHERE, 0.0),
        S::Monkey => t(Shy::Curious, 24.0, 14.0, -1, 1.8, 0.4, ANYWHERE, 0.0),
        S::Lizard => t(Shy::Flee, 8.0, 4.0, -1, 1.6, 0.2, ANYWHERE, 0.0),
        S::Monitor => t(Shy::Guard, 12.0, 8.0, -1, 1.2, 0.15, ANYWHERE, 1.6),
        S::Tortoise => t(Shy::Hide, 5.0, 3.0, -1, 0.7, 0.3, ANYWHERE, 0.0),
        S::Rabbit => t(Shy::Flee, 20.0, 14.0, 0, 1.0, 0.35, ANYWHERE, 0.0),
        S::Rat => t(Shy::Flee, 9.0, 7.0, 1, 1.4, 0.2, ANYWHERE, 0.0),
        S::Snake => t(Shy::Guard, 6.0, 5.0, 0, 1.0, 0.3, ANYWHERE, 1.2),
        S::Penguin => t(Shy::Tame, 6.0, 3.0, -1, 0.8, 0.15, ANYWHERE, 0.0),
        S::ArcticFox => t(Shy::Curious, 30.0, 16.0, 0, 1.3, 0.3, ANYWHERE, 0.0),
        S::PolarBear => t(Shy::Hunter, 60.0, 30.0, 0, 1.2, 0.2, ANYWHERE, 1.9),
        S::Walrus => t(Shy::Guard, 10.0, 8.0, 0, 0.6, 0.1, 2.6, 2.0),
        S::Heron => t(Shy::Flee, 22.0, 14.0, -1, 0.8, -0.45, 0.35, 0.0),
        _ => t(Shy::Tame, 6.0, 4.0, -1, 1.0, 0.3, ANYWHERE, 0.0),
    }
}
/// How near the curious come.
fn keep(s: Species) -> f32 { if s == Species::Monkey { 5.0 } else { 9.0 } }

const BEACH: u16 = 1;
const SHALLOW: u16 = 2;
const GRASS: u16 = 4;
const HILL: u16 = 8;
const WOOD: u16 = 16;
const SCRUB: u16 = 32;
const ROCK: u16 = 64;
const WRECK: u16 = 128;
const CAMP: u16 = 256;
const ICE: u16 = 512;
const MUD: u16 = 1024;
/// Who lives on what ground, and the chance a square of it has them. The sea they are in is their kind's.
pub(super) const HOMES: [(Species, u16, f32); 19] = [
    (Species::PolarBear, ICE, 0.16), (Species::Monitor, BEACH | ROCK | MUD, 0.14), (Species::Boar, SCRUB | WOOD | MUD, 0.3), (Species::Walrus, BEACH, 0.35),
    (Species::Rat, WRECK | CAMP, 0.85), (Species::Chicken, CAMP, 0.85), (Species::Monkey, WOOD, 0.4), (Species::Parrot, WOOD, 0.35), (Species::Deer, GRASS, 0.4),
    (Species::Goat, HILL | ROCK, 0.45), (Species::Snake, SCRUB | GRASS | ROCK, 0.16), (Species::Tortoise, GRASS | SCRUB | BEACH, 0.16), (Species::Penguin, ICE | BEACH, 0.45),
    (Species::ArcticFox, ICE | ROCK | GRASS, 0.2), (Species::Heron, SHALLOW, 0.4), (Species::BeachCrab, BEACH, 0.6), (Species::Rabbit, GRASS | SCRUB, 0.4),
    (Species::Lizard, ROCK | BEACH | GRASS, 0.4), (Species::Bat, HILL | ROCK | WOOD, 0.3),
];
/// Whether a kind stands up on its legs (and so is not laid over to the slope).
fn upright(s: Species) -> bool { !matches!(s, Species::BeachCrab | Species::Lizard | Species::Monitor | Species::Snake | Species::Tortoise | Species::Walrus) }

impl Life {
    fn barren(&mut self, key: u64) { self.bare[self.bare_at] = key; self.bare_at = (self.bare_at + 1) % self.bare.len(); }
    /// The nearest square of land not yet lived in, out of sight: what its ground is says who is there.
    pub(super) fn landfall(&mut self, c: &Ctx, fresh: bool) {
        let mut living: usize = KINDS.iter().filter(|k| matches!(k.way, Way::Land | Way::Wing)).map(|k| self.many[k.sp.n()] as usize).sum();
        if living + 12 > LAND_MOST || self.animals.len() + 40 > MOST { return; }
        let (cx, cz) = ((c.p.pos.x / CELL).floor() as i32, (c.p.pos.z / CELL).floor() as i32);
        let mut best: Option<(f32, u64, Vec2)> = None;
        for ix in -3..=3 { for iz in -3..=3 {
            let (i, j) = (cx.saturating_add(ix), cz.saturating_add(iz));
            let key = mix(mix(self.seed, i as u32 as u64), j as u32 as u64 | 2 << 40).max(1);
            let at = vec2((i as f32 + 0.2 + 0.6 * part(mix(key, 1))) * CELL, (j as f32 + 0.2 + 0.6 * part(mix(key, 2))) * CELL);
            let d = at.distance(flat(c.p.pos));
            if d > FAR || best.is_some_and(|b| b.0 < d) || self.bare.contains(&key) || self.groups.iter().any(|g| g.on && g.patch == key) { continue; }
            if !fresh && !c.hidden(vec3(at.x, c.p.pos.y.max(0.0), at.y), UNSEEN) { continue; }
            best = Some((d, key, at));
        } }
        let Some((_, key, at)) = best else { return };
        let h = c.ground(at.x, at.y);
        if h < -0.45 { return self.barren(key); }
        let p = vec3(at.x, h, at.y);
        let n = c.solid.land.normal(at.x, at.y);
        let ground = c.solid.land.ground_at(p - Vec3::Y * 0.05);
        let grown = if h > 0.2 { c.solid.land.scatter((at.x / CHUNK).floor() as i32, (at.y / CHUNK).floor() as i32) } else { Vec::new() };
        let (mut trees, mut shrubs, mut rocks, mut wreck, mut camp) = (0usize, 0, 0, false, false);
        let mut perch = [p + Vec3::Y * 3.0; 2];
        for g in &grown {
            if !g.pos.is_finite() { continue; }
            let d = flat(g.pos).distance(at);
            match g.kind {
                Scatter::PalmTree | Scatter::Broadleaf | Scatter::Pine | Scatter::Mangrove | Scatter::DeadTree if d < 30.0 && g.pos.y > 0.2 => { if trees < 2 { perch[trees] = g.pos + Vec3::Y * (3.6 * g.scale.clamp(0.5, 2.0)); } trees += 1; }
                Scatter::Shrub | Scatter::Fern | Scatter::Bamboo | Scatter::FlowerPatch | Scatter::Cactus if d < 24.0 => shrubs += 1,
                Scatter::Boulder | Scatter::Basalt | Scatter::StandingStone if d < 24.0 => rocks += 1,
                Scatter::HulkBow | Scatter::HulkMid | Scatter::LinerBow | Scatter::MastWreck | Scatter::Barge if d < 60.0 => wreck = true,
                Scatter::Camp | Scatter::Lighthouse | Scatter::Temple | Scatter::Statue | Scatter::Column if d < 60.0 => camp = true,
                _ => {}
            }
        }
        if trees == 1 { perch[1] = perch[0]; }
        if c.solid.villages.list.iter().any(|v| v.pos.distance(at) < v.radius + 90.0) { camp = true; }
        let mut hab = 0u16;
        if (-0.45..0.25).contains(&h) { hab |= SHALLOW; }
        if (0.2..2.4).contains(&h) && n.y > 0.9 { hab |= BEACH; }
        if h > 0.25 {
            if matches!(ground, Ground::Ice | Ground::Snow) || c.fam & NORTH != 0 { hab |= ICE; }
            if matches!(ground, Ground::Grass | Ground::Soil) && n.y > 0.88 && h > 1.2 { hab |= GRASS; }
            if h > 7.0 || (n.y < 0.86 && h > 2.0) { hab |= HILL; }
            if trees >= 2 { hab |= WOOD; }
            if shrubs >= 2 || trees >= 1 { hab |= SCRUB; }
            if matches!(ground, Ground::Stone | Ground::Bedrock | Ground::OreRock | Ground::Lava | Ground::Marble) || rocks >= 1 { hab |= ROCK; }
            if matches!(ground, Ground::Mud | Ground::Clay) { hab |= MUD; }
            if wreck { hab |= WRECK; }
            if camp { hab |= CAMP; }
        }
        let start = (part(mix(key, 7)) * HOMES.len() as f32) as usize;
        let mut made = 0;
        for j in 0..HOMES.len() {
            if made >= 2 { break; }
            let (sp, need, chance) = HOMES[(start + j) % HOMES.len()]; let k = kind(sp);
            if k.fam & c.fam == 0 || need & hab == 0 || part(mix(key, 20 + sp.n() as u64)) > chance { continue; }
            // Those of the night are not out by day, nor the parrots after dark.
            if (k.hours > 0 && c.scene.night < 0.5) || (k.hours < 0 && c.scene.night > 0.5) { continue; }
            let count = (k.n.0 + (part(mix(key, 40 + sp.n() as u64)) * (k.n.1 - k.n.0 + 1) as f32) as u16).min(k.n.1).min(LAND_MOST.saturating_sub(living) as u16);
            if count == 0 { break; }
            let gi = self.group(sp, p, part(mix(key, 5)) * TAU);
            self.groups[gi].patch = key;
            if k.way == Way::Wing { self.roost(gi, count, if sp == Species::Bat { [p + Vec3::Y * 1.5; 2] } else { perch }, c); } else { self.herd(gi, count, c); }
            living += self.groups[gi].n as usize;
            if self.groups[gi].n == 0 { self.groups[gi].on = false; } else { made += 1; }
        }
        if made == 0 { self.barren(key); }
    }
    /// Stands `count` of a walking kind about its group's middle, each on ground it can keep to.
    pub(super) fn herd(&mut self, gi: usize, count: u16, c: &Ctx) {
        let Some(g) = self.groups.get(gi).copied() else { return };
        let (k, t) = (kind(g.sp), temper(g.sp));
        for n in 0..count * 3 {
            if self.groups[gi].n >= count { break; }
            let o = self.ball(); let wide = if n == 0 { 2.0 } else { k.reach.max(2.0) };
            let (x, z) = (g.at.x + o.x * wide, g.at.z + o.z * wide); let b = c.ground(x, z);
            if b < t.dry || b > t.top || c.solid.land.normal(x, z).y < 0.6 || c.solid.works.inside(vec3(x, b + 0.5, z)) { continue; }
            let yaw = self.rng.f() * TAU;
            if self.add(gi, vec3(x, b, z), yaw, b) { self.newest(|m| m.since = 1.0 + 6.0 * m.seed); }
        }
    }
    /// A blow has landed on one of them: it runs, or it turns on whoever struck; and the rest of its herd know.
    pub(super) fn stung(&mut self, i: usize, from: Vec3, full: f32) {
        let Some(a) = self.animals.get(i).copied() else { return };
        let Some(m) = self.minds.get_mut(i) else { return };
        let t = temper(a.species);
        if matches!(t.shy, Shy::Guard | Shy::Hunter) && m.hp > full * 0.35 { m.act = CHARGE; m.since = 4.5; m.wait = 0.0; } else { m.act = if a.species == Species::Heron { AWAY } else { FLEE }; m.since = 9.0; m.want = from; m.wait = 0.0; }
        m.fear = 1.0;
        if let Some(g) = self.groups.get_mut(m.group as usize) { g.act = 1; g.since = self.time; g.goal = from; }
    }
    /// Everything that walks, for one step. Returns a blow landed on the player.
    pub(super) fn beasts(&mut self, c: &Ctx, ev: &mut Events) -> Option<Blow> {
        let dt = c.dt; let night = c.scene.night;
        let speed = c.p.vel.length(); let noise = (speed / 4.2).clamp(0.22, 1.6);
        // Whoever is on the land, on their own feet, can be come at.
        let open = !c.p.aboard && !c.p.swimming && !c.p.creative && c.p.pos.y > -0.3;
        let lit = c.p.light > 0.0 || c.scene.lights.iter().any(|(q, r)| *r > 0.0 && q.distance_squared(c.p.pos) < r * r);
        let fire = (self.fright.2 > self.time).then_some((self.fright.0, self.fright.1));
        let (mut blow, mut gone, mut say) = (None, None, None);
        for i in 0..self.animals.len() {
            let sp = self.animals[i].species; let k = kind(sp);
            if k.way != Way::Land { continue; }
            let (mut a, mut m) = (self.animals[i], self.minds[i]);
            let gi = m.group as usize;
            let Some(g) = self.groups.get(gi).copied() else { continue };
            grow(&mut a, &mut m, k, dt);
            let to = c.p.pos - a.pos; let d = to.length();
            // Far off, it is only now and then that anything happens.
            if d > 64.0 && (i as u32).wrapping_add(c.frame) & 7 != 0 && m.act != AWAY { self.animals[i] = a; self.minds[i] = m; continue; }
            let t = temper(sp);
            m.since -= dt; m.wait = (m.wait - dt).max(0.0); m.fear = (m.fear - dt * 0.25).max(0.0);
            let asleep = m.act == SLEEP;
            let heard = d < t.hear * noise * if asleep { 0.4 } else { 1.0 };
            let seen = !asleep && d < t.sight * (1.0 - 0.55 * night) && to.dot(ahead(a.yaw)) > -0.25 * d && to.y.abs() < 14.0;
            let alarm = t.shy == Shy::Flee && g.act == 1 && self.time - g.since < 1.2;
            let calm = matches!(m.act, IDLE | WALK | SLEEP);
            let burnt = fire.filter(|(q, r)| a.pos.distance_squared(*q) < r * r);
            if k.hours > 0 && night < 0.25 && m.act != AWAY && !g.kept { m.act = AWAY; m.since = 0.0; }
            if let Some((q, _)) = burnt.filter(|_| m.act != AWAY) {
                // Fire: nothing stands near it.
                m.act = if sp == Species::Heron { AWAY } else { FLEE }; m.since = 6.0; m.want = q; m.fear = 1.0;
            } else if calm && m.wait <= 0.0 && (heard || seen || alarm) {
                let run = |m: &mut Mind, secs: f32| { m.act = FLEE; m.since = secs; m.want = c.p.pos; m.fear = 1.0; };
                match t.shy {
                    Shy::Flee => {
                        if sp == Species::Heron { m.act = AWAY; m.since = 0.0; m.want = c.p.pos; } else { let s = m.seed; run(&mut m, 4.0 + 3.0 * s); }
                        if let Some(g) = self.groups.get_mut(gi) && !alarm { g.act = 1; g.since = self.time; g.goal = c.p.pos; }
                    }
                    Shy::Hide => if sp == Species::BeachCrab && d > 1.5 { let s = m.seed; run(&mut m, 0.9 + 0.8 * s); } else { m.act = HIDE; m.since = 3.0; },
                    Shy::Tame => if d < 2.4 { run(&mut m, 1.4); },
                    Shy::Curious => {
                        let near = keep(sp);
                        if d < near * 0.6 || (speed > 5.0 && d < near * 2.0) { run(&mut m, 3.0); }
                        else if d > near + 1.5 && speed < 2.6 && m.act != SLEEP { m.act = WALK; m.since = 3.0; m.want = c.p.pos - to.with_y(0.0).normalize_or_zero() * near; }
                        else if m.act == SLEEP { m.act = IDLE; m.since = 4.0; }
                    }
                    Shy::Guard => if open && d < t.bite + 3.4 {
                        m.act = WARN; m.since = 1.3;
                        say = Some(match sp { Species::Boar => "A boar lowers its head: back away", Species::Snake => "A snake rears and hisses: step back", Species::Monitor => "The monitor hisses: keep clear of it", _ => "The walrus rears up: give it room" });
                    } else if m.act == SLEEP && d < t.hear * 0.4 { m.act = IDLE; m.since = 3.0; },
                    Shy::Hunter => if open { m.act = STALK; m.since = 0.0; say = Some("A polar bear has your scent: fire will hold it off"); },
                }
            } else if calm {
                let sleepy = (t.sleep < 0 && night > 0.75) || (t.sleep > 0 && night < 0.25);
                if sleepy && m.act != SLEEP { m.act = SLEEP; } else if !sleepy && m.act == SLEEP { m.act = IDLE; m.since = 2.0 + 4.0 * m.seed; }
            }
            let r = part(mix(a.id as u64, c.frame as u64));
            let toward = to.with_y(0.0).normalize_or(ahead(a.yaw));
            let (mut pace, mut dir, mut pose, mut look) = (0.0, None, STAND, false);
            match m.act {
                IDLE => {
                    let down = (c.time * 0.13 + m.seed * 40.0).sin() > -0.2;
                    pose = match sp { Species::Deer | Species::Goat | Species::Boar | Species::Chicken | Species::Rabbit | Species::Tortoise | Species::Rat | Species::Heron if down => GRAZE, Species::Lizard | Species::Monitor | Species::Walrus => LIE, _ => STAND };
                    if m.since <= 0.0 {
                        m.act = WALK; m.since = 3.0 + 5.0 * r;
                        let far = k.reach * (0.3 + 0.7 * part(mix(a.id as u64, c.frame as u64 ^ 77)));
                        m.want = m.home + ahead(r * TAU) * far;
                    }
                }
                WALK => {
                    let w = (m.want - a.pos).with_y(0.0);
                    if w.length() < 0.4 || m.since <= 0.0 { m.act = IDLE; m.since = (3.0 + 10.0 * r) * if matches!(sp, Species::Lizard | Species::Monitor | Species::Walrus | Species::Tortoise) { 3.0 } else { 1.0 }; }
                    else { dir = Some(w.normalize_or_zero()); pace = k.slow; }
                }
                FLEE => {
                    let mut out = (a.pos - m.want).with_y(0.0).normalize_or(ahead(a.yaw));
                    // Each its own way of going: a goat for the high ground, a rabbit jinking, a herd fanned out.
                    match sp {
                        Species::Goat => { let up = -c.solid.land.normal(a.pos.x, a.pos.z).with_y(0.0); out = (out + up * 1.6).normalize_or(out); }
                        Species::Rabbit | Species::Rat | Species::Lizard => out = ahead(yaw_of(out) + 0.7 * (c.time * 5.0 + m.seed * 30.0).sin()),
                        _ => out = ahead(yaw_of(out) + (m.seed - 0.5) * 0.7),
                    }
                    dir = Some(out); pace = k.fast * (0.85 + 0.15 * m.seed);
                    if m.since <= 0.0 && (flat(a.pos).distance(flat(m.want)) > t.sight * 0.8 || m.since < -5.0 || t.shy == Shy::Hide || t.shy == Shy::Tame) {
                        if sp == Species::BeachCrab { m.act = HIDE; m.since = 3.0; } else { m.act = IDLE; m.since = 2.0 + 3.0 * r; m.wait = 0.6; }
                        m.home = a.pos;
                    }
                }
                HIDE => { pose = HID; if d < t.sight * 1.2 && !c.p.aboard { m.since = m.since.max(2.5); } else if m.since <= 0.0 { m.act = IDLE; m.since = 2.0 + 4.0 * r; } }
                WARN => {
                    pose = REAR; look = true;
                    if !open || d > t.bite + 5.5 { m.act = IDLE; m.since = 3.0; m.wait = 2.0; }
                    else if m.since <= 0.0 {
                        if sp == Species::Boar { m.act = CHARGE; m.since = 3.5; }
                        else if d < t.bite + 0.5 && to.y.abs() < 1.6 { blow = blow.or(Some(Blow::Beast(sp))); m.act = FLEE; m.since = 4.0; m.want = c.p.pos; m.wait = 6.0; }
                        else if d < t.bite + 1.8 { dir = Some(toward); pace = k.fast; }
                    }
                }
                CHARGE => {
                    dir = Some(toward); pace = k.fast;
                    if open && d < t.bite && to.y.abs() < 1.6 {
                        blow = blow.or(Some(Blow::Beast(sp)));
                        m.act = FLEE; m.want = c.p.pos; (m.since, m.wait) = if t.shy == Shy::Hunter { (3.0, 4.0) } else { (5.0, 9.0) };
                    } else if m.since <= 0.0 || !open { m.act = if t.shy == Shy::Hunter && open { STALK } else { IDLE }; m.since = 2.0; m.wait = 3.0; }
                }
                SLEEP => pose = LIE,
                STALK => {
                    look = true;
                    if !open || d > 90.0 { m.act = IDLE; m.since = 4.0; m.wait = 8.0; m.home = a.pos; }
                    else if lit && d < 11.0 { if d < 7.0 { dir = Some(-toward); pace = k.slow; } }
                    else if d > 15.0 || lit || m.wait > 0.0 { dir = Some(toward); pace = k.slow * 1.5; }
                    else { m.act = CHARGE; m.since = 7.0; }
                }
                _ => {
                    // Off, and not there when looked for. A heron goes by the air.
                    let out = (a.pos - c.p.pos).with_y(0.0).normalize_or(ahead(a.yaw));
                    if sp == Species::Heron {
                        pose = FLY;
                        m.vel += (ahead(yaw_of(out) + (m.seed - 0.5)) * 8.0 + Vec3::Y * if a.pos.y < m.bed.max(0.0) + 9.0 { 2.4 } else { 0.0 } - m.vel) * ease(dt, 0.8);
                        a.pos += m.vel * dt;
                        if (i as u32).wrapping_add(c.frame) & 7 == 0 { m.bed = c.ground(a.pos.x, a.pos.z); }
                        a.pos.y = a.pos.y.max(m.bed + 0.05);
                        a.yaw = wrap(a.yaw + wrap(yaw_of(m.vel) - a.yaw) * ease(dt, 0.3)); a.pitch = 0.0; a.roll = 0.0;
                        a.phase = (a.phase + dt * 9.0).rem_euclid(TAU); a.stroke += (0.9 - a.stroke) * ease(dt, 0.3);
                    } else { dir = Some(out); pace = k.fast; }
                    if (m.since < -3.0 && c.hidden(a.pos, (12.0, 60.0))) || m.since < -14.0 { gone = Some(i); }
                }
            }
            if pose != FLY {
                let mut went = 0.0;
                if let Some(way) = dir.filter(|_| pace > 0.0) {
                    let step = pace * dt; let yaw = yaw_of(way);
                    for turn in [0.0f32, 0.5, -0.5, 1.1, -1.1, 1.9, -1.9] {
                        if !stride(&mut a, &mut m, &t, ahead(yaw + turn), step, c) { continue; }
                        // A crab goes sideways.
                        let face = yaw + turn - if sp == Species::BeachCrab { PI * 0.5 } else { 0.0 };
                        a.yaw = wrap(a.yaw + wrap(face - a.yaw) * ease(dt, 0.12));
                        went = step; break;
                    }
                    // Nowhere to go: it thinks again.
                    if went == 0.0 { match m.act { WALK => { m.act = IDLE; m.since = 1.0 + 3.0 * r; } FLEE => m.want = a.pos + ahead(a.yaw + 1.3) * 4.0, _ => {} } }
                }
                if look && went == 0.0 { a.yaw = wrap(a.yaw + wrap(yaw_of(to) - a.yaw) * ease(dt, 0.25)); }
                a.phase = (a.phase + went / (k.size * 0.8).max(0.22) * TAU).rem_euclid(TAU);
                let work = if went > 0.0 { (pace / k.fast).clamp(0.25, 1.0) } else { 0.0 };
                a.stroke += (work - a.stroke) * ease(dt, 0.15);
                if (i as u32).wrapping_add(c.frame) % 6 == 0 {
                    let (p0, r0) = (a.pitch, a.roll);
                    a.pos.y = m.bed;
                    lie(&mut a, c);
                    if upright(sp) { a.roll = 0.0; a.pitch *= 0.8; }
                    a.pitch = lerp(p0, a.pitch, 0.4); a.roll = lerp(r0, a.roll, 0.4);
                }
                // A penguin rolls from foot to foot.
                if sp == Species::Penguin { a.roll = 0.16 * a.phase.sin() * a.stroke; }
                // Dug into the sand, all but its eyes.
                a.pos.y = m.bed - if pose == HID && sp == Species::BeachCrab { 0.04 } else { 0.0 };
            }
            a.pose = pose;
            self.animals[i] = a; self.minds[i] = m;
            if let Some(g) = self.groups.get_mut(gi) { g.at = a.pos; }
        }
        if let Some(text) = say && self.time - self.warned > 7.0 { self.warned = self.time; ev.push(Event::News(text.into(), Tone::Bad)); }
        if let Some(i) = gone { self.remove(i); }
        blow
    }
}
/// One step over the ground, if it is ground this kind keeps to, not too steep, no cliff, and not into anything built.
fn stride(a: &mut Animal, m: &mut Mind, t: &Temper, dir: Vec3, step: f32, c: &Ctx) -> bool {
    let q = a.pos + dir * step; let h = c.ground(q.x, q.z);
    if h < t.dry || h > t.top || (h - m.bed).abs() > step * t.steep + 0.02 { return false; }
    if (a.id.wrapping_add(c.frame)) % 5 == 0 { let on = q + dir * 0.4; if c.solid.works.inside(on.with_y(h + 0.4)) { return false; } }
    m.bed = h; a.pos = vec3(q.x, h, q.z);
    true
}
