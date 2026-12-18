//! The fight that goes both ways, and what commands may do: every animal can be struck, shows it, runs or turns on whoever
//! struck it, and dies into what it gives; any kind can be called up where it could live, and cleared away again.
use super::{kinds::*, *};
/// What a kind can take: a bare hand is 1, a knife 2, a shovel 3, a spear or an arrow 4, a crossbow's bolt 7.
pub(super) fn health(s: Species) -> f32 {
    use Species as S;
    match s {
        S::BeachCrab | S::Lizard | S::Rat | S::Chicken | S::Parrot | S::Bat => 1.0,
        S::Rabbit | S::Puffin => 1.5, S::Snake | S::Heron => 2.0, S::Monkey | S::Penguin | S::ArcticFox => 3.0, S::Goat => 4.0, S::Deer => 5.0,
        S::Tortoise => 8.0, S::Boar => 9.0, S::Monitor => 10.0, S::Walrus => 20.0, S::PolarBear => 30.0,
        S::Whitetip => 8.0, S::Hammerhead => 9.0, S::TigerShark => 14.0, S::GreatWhite => 24.0, S::WhaleShark => 40.0, S::Gaunt => 12.0,
        // By its size: a sardine at a touch, a tuna at two spears, a whale hardly at all.
        _ => { let l = kind(s).size; (1.0 + 2.6 * l.powf(1.35)).min(160.0) }
    }
}
/// What is to be had of one, dead.
pub(super) fn gives(s: Species) -> [(Item, u16); 2] {
    use Species as S;
    let none = (Item::Fish, 0);
    match s {
        S::Goat | S::Deer => [(Item::Meat, 2), (Item::Hide, 1)], S::Boar => [(Item::Meat, 3), (Item::Hide, 1)], S::PolarBear | S::Walrus => [(Item::Meat, 4), (Item::Hide, 2)],
        S::Rabbit | S::Monkey | S::ArcticFox => [(Item::Meat, 1), (Item::Hide, 1)], S::Monitor | S::Tortoise | S::Snake | S::BeachCrab => [(Item::Meat, 1), none],
        S::Chicken => [(Item::Meat, 1), (Item::Egg, 1)], S::Penguin | S::Heron | S::Pelican | S::Albatross | S::Frigatebird | S::Booby | S::Gannet => [(Item::Meat, 1), (Item::Feather, 2)],
        S::Parrot | S::Gull | S::Puffin => [(Item::Feather, 2), none],
        S::Whitetip | S::Hammerhead | S::TigerShark | S::GreatWhite | S::Swordfish | S::Sailfish | S::GiantGrouper | S::Sunfish => [(Item::Fish, 4), none],
        S::HarpSeal | S::Otter => [(Item::Meat, 2), (Item::Hide, 1)],
        _ => [(Item::Fish, worth(s)), none],
    }
}
/// The middle of an animal, and how far out from it a blow still lands.
fn mark(a: &Animal) -> (Vec3, f32) {
    let k = kind(a.species); let long = k.size * a.scale;
    let stands = matches!(k.way, Way::Land | Way::Gaunt);
    (a.pos + Vec3::Y * if stands { long * if k.way == Way::Gaunt { 0.5 } else { 0.3 } } else { 0.0 }, (long * 0.36).clamp(0.3, 4.0))
}
impl Life {
    /// A blow, or a shot, along a ray from `from` out to `reach`: the nearest animal on it is struck. True if one was.
    pub fn hurt(&mut self, from: Vec3, dir: Vec3, reach: f32, power: f32, ev: &mut Events) -> bool {
        if !from.is_finite() || !dir.is_finite() || !(reach > 0.0) || !(power > 0.0) { return false; }
        let dir = dir.normalize_or_zero();
        if dir == Vec3::ZERO { return false; }
        let mut best: Option<(usize, f32)> = None;
        for (i, (a, m)) in self.animals.iter().zip(&self.minds).enumerate() {
            if m.grown < 0.5 || (kind(a.species).way == Way::Wing && a.scale < 0.2) { continue; }
            let (mid, r) = mark(a); let to = mid - from; let t = to.dot(dir);
            if t < -r || t > reach + r || to.length_squared() - t * t > r * r { continue; }
            if best.is_none_or(|b| t < b.1) { best = Some((i, t)); }
        }
        let Some((i, _)) = best else { return false };
        self.wound(i, power.min(1000.0), from, ev);
        true
    }
    fn wound(&mut self, i: usize, power: f32, from: Vec3, ev: &mut Events) {
        let (a, m) = (&mut self.animals[i], &mut self.minds[i]);
        let (sp, k) = (a.species, kind(a.species)); let full = health(sp);
        let (mid, _) = mark(a);
        m.hp -= power; a.hurt = 1.0; m.fear = 1.0;
        let blood = if matches!(sp, Species::Gaunt) { vec3(0.02, 0.03, 0.04) } else if matches!(k.way, Way::Jelly) { vec3(0.6, 0.7, 0.9) } else { vec3(0.5, 0.02, 0.02) };
        ev.push(Event::Burst(mid, blood, (5.0 + power * 2.0).min(30.0) as u8));
        ev.push(Event::Sound(Cue::Strike, Some(mid), 0.8));
        if m.hp <= 0.0 {
            ev.push(Event::Burst(mid, blood, 24));
            if mid.y < 0.0 && k.size > 0.8 { ev.push(Event::Splash(mid.with_y(mid.y.max(-0.2)), 0.4)); }
            if self.spoils.len() < 32 { for (item, n) in gives(sp) { if n > 0 { self.spoils.push((item, n, mid)); } } }
            // The ground it lived on stays empty for a while; and whatever it was after is let be.
            if k.way == Way::Land && let Some(key) = self.groups.get(m.group as usize).filter(|g| g.n <= 1 && g.patch != 0).map(|g| g.patch) { self.bare[self.bare_at] = key; self.bare_at = (self.bare_at + 1) % self.bare.len(); }
            let hunter = self.hunt.stage != shark::Stage::None && self.hunt_who() == self.animals[i].id;
            if hunter { self.attack = None; self.hunt.stage = shark::Stage::None; self.hunt.interest = 0.0; }
            self.scare = (mid, self.time + 3.0);
            self.remove(i);
            return;
        }
        let gi = m.group as usize;
        match k.way {
            Way::Land => self.stung(i, from, full),
            // It was coming anyway: a blow in the run turns it, as a strike in the ring does.
            Way::Shark => {
                let id = a.id;
                if self.hunt.stage == shark::Stage::None { self.set_on(id); } else if self.hunt_who() == id && self.attack.is_some() { self.strike_home(ev); }
            }
            Way::Gaunt => { m.act = 2; m.since = 0.0; m.want = Vec3::ZERO; }
            Way::Ball | Way::Reef | Way::Bottom | Way::Ray | Way::Den | Way::Eel => self.scare = (mid, self.time + 3.0),
            // The rest make off, and their company with them.
            _ => if let Some(g) = self.groups.get_mut(gi) { g.leave = true; g.goal = g.at + (g.at - from).with_y(0.0).normalize_or(Vec3::X) * 80.0; },
        }
    }
    /// Calls one kind up at a place, as near to it as that kind can live: made at the next step. False if there is no room.
    pub fn summon(&mut self, s: Species, at: Vec3) -> bool {
        if !at.is_finite() || self.asked.len() >= 16 || self.animals.len() + kind(s).n.0 as usize + self.asked.len() * 8 > MOST - 8 { return false; }
        self.asked.push((s, at));
        true
    }
    /// Takes away every animal (of one kind, or of all) within `r` of a place. How many went.
    pub fn clear(&mut self, s: Option<Species>, near: Vec3, r: f32) -> u32 {
        if !near.is_finite() || r.is_nan() { return 0; }
        let mut n = 0;
        for i in (0..self.animals.len().min(self.minds.len())).rev() {
            let a = &self.animals[i];
            if s.is_none_or(|s| s == a.species) && a.pos.distance_squared(near) <= r * r { self.remove(i); n += 1; }
        }
        if self.hunt.stage != shark::Stage::None && !self.animals.iter().any(|a| a.id == self.hunt_who()) { self.attack = None; }
        n
    }
    /// A fire, a flare: what walks and flies within `r` of it makes off, and fish scatter. It is remembered a few seconds.
    pub fn scare(&mut self, at: Vec3, r: f32) {
        if !at.is_finite() || !(r > 0.0) { return; }
        self.fright = (at, r.min(200.0), self.time + 2.5);
        self.scare = (at, self.time + 2.5);
        for g in &mut self.groups { if g.on && kind(g.sp).way == Way::Bird && g.at.distance(at) < r { g.leave = true; } }
    }
    /// Makes what was asked for, now that the ground and the water can be asked.
    pub(super) fn summoned(&mut self, c: &Ctx) {
        while let Some((sp, at)) = self.asked.pop() {
            let k = kind(sp);
            // The nearest place to the one asked that will do: tried outward, round and round.
            let spot = |ok: &dyn Fn(f32) -> bool| (0..49).map(|j| if j == 0 { at } else { at + ahead(j as f32 * 2.399_963) * (2.0 + j as f32 * 1.6) }).find(|q| ok(c.ground(q.x, q.z)));
            let yaw = yaw_of(c.p.pos - at) + 1.2;
            match k.way {
                Way::Land | Way::Gaunt => {
                    let t = beast::temper(sp); let dry = if k.way == Way::Gaunt { gaunt::DRY } else { t.dry };
                    let Some(q) = spot(&|h| h >= dry && h <= t.top) else { continue };
                    let h = c.ground(q.x, q.z);
                    let gi = self.group(sp, q.with_y(h), yaw); self.groups[gi].kept = true;
                    if k.way == Way::Gaunt { self.add(gi, q.with_y(h), yaw, h); } else { self.herd(gi, k.n.0.clamp(1, 4), c); }
                    if self.groups[gi].n == 0 { self.groups[gi].on = false; }
                }
                Way::Wing => {
                    let h = c.ground(at.x, at.z).max(0.0); let p = at.with_y(at.y.max(h + 2.5));
                    let gi = self.group(sp, p, yaw); self.groups[gi].kept = true;
                    self.roost(gi, k.n.0, [p, p + ahead(yaw) * 14.0], c);
                    if self.groups[gi].n == 0 { self.groups[gi].on = false; }
                }
                Way::Bird => {
                    let h = c.ground(at.x, at.z).max(0.0); let p = at.with_y(at.y.max(h + 6.0));
                    let gi = self.group(sp, p, yaw); self.groups[gi].kept = true; self.groups[gi].next = self.time + 25.0;
                    for _ in 0..k.n.0 { let q = p + self.ball() * k.reach.max(1.0) * vec3(1.0, 0.3, 1.0); self.add(gi, q, yaw, h); }
                    if self.groups[gi].n == 0 { self.groups[gi].on = false; }
                }
                _ => {
                    // What swims wants water enough over the bottom; what keeps to the bottom, any that covers it.
                    let floor = matches!(k.way, Way::Bottom | Way::Ray | Way::Den | Way::Eel | Way::Reef);
                    let need = if floor { 1.3 } else { (k.water * 0.6).max(k.size * 0.5 + 1.0) };
                    let Some(q) = spot(&|h| h < -need) else { continue };
                    let bed = c.ground(q.x, q.z);
                    let y = if floor && k.way != Way::Reef { bed } else { at.y.min(c.trough - k.size * 0.15 - 0.3).max(bed + k.size * 0.4 + 0.6) };
                    let n = match k.way { Way::Ball => (k.n.0 / 3).max(12), Way::Flier => k.n.0, _ => k.n.0.min(4) };
                    let gi = self.group(sp, q.with_y(y), yaw);
                    let g = &mut self.groups[gi]; g.kept = true; g.goal = q.with_y(y) + ahead(yaw) * 20.0; g.next = self.time + 20.0;
                    let wide = match k.way { Way::Ball => shoal::girth(k, n), Way::Eel => 2.2, Way::Den | Way::Whale | Way::Shark => 0.0, Way::Bottom | Way::Ray => 2.0, _ => k.reach.max(0.5) };
                    for _ in 0..n {
                        let o = self.ball() * wide; let (x, z) = (q.x + o.x, q.z + o.z); let b = c.ground(x, z);
                        if b > -1.2 { continue; }
                        let over = if floor && k.way != Way::Reef { 0.0 } else { (y + o.y * 0.6 - b).max(0.3) };
                        let p = vec3(x, (b + over).min(c.trough - 0.2).max(b + 0.05), z);
                        if self.add(gi, p, yaw, b) { self.newest(|m| if k.way == Way::Jelly { m.home = p } else if floor { m.home = vec3(x, over, z) }); }
                    }
                    if self.groups[gi].n == 0 { self.groups[gi].on = false; }
                }
            }
        }
    }
}
