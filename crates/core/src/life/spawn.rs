//! Who comes into being and who goes: out of sight, by sea, climate, hour, depth and ground.
use super::{kinds::*, *};
use crate::land::CHUNK;
/// A patch of bottom to a square this wide, and how far off one is lived in.
const PATCH: f32 = 26.0;
const PATCHES: f32 = 48.0;
/// How near a patch may come to life, behind the eye, and how far off before it.
const UNSEEN: (f32, f32) = (20.0, 38.0);
/// How far off a group is let go.
fn lost(k: &Kind) -> f32 { if matches!(k.way, Way::Land | Way::Wing) { 96.0 } else if k.keep == 0 && k.way != Way::Gaunt { PATCHES + 14.0 } else { k.ring.1 * 1.35 + 12.0 } }
fn fish_in(c: &Ctx, least: f32, most: f32) -> f32 { let f = c.scene.climate.fish; if f.is_finite() { f.clamp(least, most) } else { 1.0 } }
impl Life {
    pub(super) fn drop_far(&mut self, c: &Ctx, fresh: bool) {
        for gi in 0..self.groups.len() {
            if !fresh && (gi as u32).wrapping_add(c.frame) % 12 != 0 { continue; }
            let g = self.groups[gi];
            if !g.on || self.held.and_then(|h| self.minds.get(h)).is_some_and(|m| m.group as usize == gi) { continue; }
            let k = kind(g.sp);
            let d = g.at.distance(c.p.pos);
            let wrong = !g.kept && (k.fam & c.fam == 0 || (k.hours > 0 && c.scene.night < 0.2) || (k.hours < 0 && c.scene.night > 0.8));
            if wrong && k.keep > 0 { self.groups[gi].leave = true; }
            let near = k.ring.0.min(30.0); let wide = k.reach + 3.0;
            let gone = d > lost(k) || (self.groups[gi].leave && d > near && c.hidden(g.at, (near + wide, k.ring.1.min(120.0) + wide)));
            if !gone { continue; }
            for i in (0..self.animals.len()).rev() { if self.minds[i].group as usize == gi { self.remove(i); } }
            self.groups[gi].on = false;
            let n = g.sp.n();
            self.next[n] = self.next[n].max(self.time + k.rest * self.rng.range(0.7, 1.4));
        }
    }
    pub(super) fn group(&mut self, sp: Species, at: Vec3, yaw: f32) -> usize {
        let g = Group { on: true, sp, n: 0, at, yaw, speed: kind(sp).slow, goal: at, act: 0, since: self.time, next: self.time, seed: self.rng.f(), leave: false, patch: 0, shelter: false, count: 0, until: at.y, good: at, kept: false };
        if let Some(i) = self.groups.iter().position(|g| !g.on) { self.groups[i] = g; i } else { self.groups.push(g); self.groups.len() - 1 }
    }
    /// One more of a group. False when there is no room.
    pub(super) fn add(&mut self, gi: usize, pos: Vec3, yaw: f32, bed: f32) -> bool {
        if self.animals.len() >= MOST || !pos.is_finite() || gi >= self.groups.len() || gi > u16::MAX as usize { return false; }
        let (sp, member) = (self.groups[gi].sp, self.groups[gi].n);
        let seed = self.rng.f();
        self.ids = self.ids.wrapping_add(1);
        self.animals.push(Animal { id: self.ids, species: sp, pos, yaw, pitch: 0.0, roll: 0.0, scale: 0.05, phase: seed * TAU, stroke: 0.3, pose: 0, hurt: 0.0 });
        self.minds.push(Mind { vel: ahead(yaw) * kind(sp).slow, want: Vec3::ZERO, home: pos, bed, seed, since: 0.0, fear: 0.0, grown: 0.0, group: gi as u16, member, act: 0, hp: fight::health(sp), wait: 0.0 });
        self.groups[gi].n += 1;
        self.many[sp.n()] += 1;
        true
    }
    pub(super) fn spawn(&mut self, c: &Ctx, fresh: bool) {
        self.spawn_in -= c.dt;
        if !fresh && self.spawn_in > 0.0 { return; }
        self.spawn_in = 0.2;
        if c.fam & DEAD != 0 { return; }
        for _ in 0..if fresh { 14 } else { 1 } { self.patch(c, fresh); }
        for _ in 0..if fresh { 10 } else { 1 } { self.landfall(c, fresh); }
        for _ in 0..if fresh { 110 } else { 3 } { let k = &KINDS[self.rng.below(KINDS.len())]; if k.keep > 0 { self.come(k, c, fresh); } }
        if self.called && let Some(k) = [kind(Species::Dolphin), kind(Species::Orca)].into_iter().find(|k| k.fam & c.fam != 0) { self.come(k, c, false); }
        self.fliers(c);
    }
    /// One of the travellers, if it is their sea, their hour and their turn.
    fn come(&mut self, k: &'static Kind, c: &Ctx, fresh: bool) {
        let called = self.called && matches!(k.sp, Species::Dolphin | Species::Orca);
        if k.fam & c.fam == 0 || (self.time < self.next[k.sp.n()] && !called) { return; }
        if (k.hours > 0 && c.scene.night < 0.5) || (k.hours < 0 && c.scene.night > 0.5) { return; }
        // Birds go to roost: none come in by night.
        if k.way == Way::Bird && c.scene.night > 0.5 { return; }
        if self.groups.iter().filter(|g| g.on && g.sp == k.sp).count() >= k.keep as usize { return; }
        let mut n = (k.n.0 + (self.rng.f() * (k.n.1 - k.n.0 + 1) as f32) as u16).min(k.n.1);
        if k.way == Way::Ball { n = (n as f32 * fish_in(c, 0.3, 1.0)) as u16; }
        // Hammerheads school by day, and hunt alone by night.
        if k.sp == Species::Hammerhead && c.scene.night > 0.6 { n = 1; }
        if self.animals.len() + n as usize > MOST - 20 { return; }
        let bird = k.way == Way::Bird;
        for _ in 0..4 {
            let a = self.rng.f() * TAU;
            let r = self.rng.range(if fresh { k.ring.0 * 0.5 } else { k.ring.0 }, k.ring.1 * 1.05);
            let (x, z) = (c.p.pos.x + a.cos() * r, c.p.pos.z + a.sin() * r);
            let bed = c.ground(x, z);
            if !bird && bed > -k.water { continue; }
            let y = if bird { self.rng.range(-k.depth.0 * 0.4, -k.depth.0) + bed.max(0.0) } else {
                let down = if matches!(k.way, Way::Whale | Way::Pod) { k.depth.1 * 0.8 } else { self.rng.range(k.depth.0.max(0.6), k.depth.1) };
                (-down).max(bed + k.size * 0.4 + 0.8).min(c.trough - k.size * 0.15 - 0.3)
            };
            let q = vec3(x, y, z);
            if !fresh && !c.hidden(q, k.ring) { continue; }
            // Past the player rather than at them: each on a line that goes by.
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let yaw = if called { yaw_of(c.p.pos - q) } else { wrap(yaw_of(c.p.pos - q) + self.rng.range(0.15, 0.5) * side) };
            let gi = self.group(k.sp, q, yaw);
            let g = &mut self.groups[gi];
            g.goal = c.p.pos.with_y(y) + ahead(yaw + 1.6) * k.ring.0 * 0.4;
            g.next = self.time + 25.0;
            if called { g.count = 1; self.called = false; }
            let wide = if k.way == Way::Ball { shoal::girth(k, n) } else { k.reach.max(0.1) };
            for _ in 0..n {
                let off = self.ball() * wide;
                let mut p = q + if k.way == Way::Pod { off * vec3(2.0, 0.1, 2.0) } else { off * vec3(1.0, 0.6, 1.0) };
                let mut b = c.ground(p.x, p.z);
                if !bird {
                    if b > -k.water * 0.7 { (p, b) = (q, bed); }
                    p.y = p.y.min(c.trough - k.size * 0.12 - 0.15).max(b + k.size * 0.3 + 0.4);
                }
                if !self.add(gi, p, yaw, b) { break; }
            }
            if self.groups[gi].n == 0 { self.groups[gi].on = false; }
            return;
        }
    }
    /// A point in a ball of radius 1.
    pub(super) fn ball(&mut self) -> Vec3 {
        let d = vec3(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
        d.normalize_or_zero() * self.rng.f().cbrt()
    }
    /// The last one added.
    pub(super) fn newest(&mut self, set: impl FnOnce(&mut Mind)) { if let Some(m) = self.minds.last_mut() { set(m); } }
    fn spoilt(&mut self, key: u64) { self.bad[self.bad_at] = key; self.bad_at = (self.bad_at + 1) % self.bad.len(); }
    /// What gathers under the nearest shelters, and then the nearest patch of bottom not yet lived in.
    fn patch(&mut self, c: &Ctx, fresh: bool) {
        let settled: usize = KINDS.iter().filter(|k| k.keep == 0 && !matches!(k.way, Way::Gaunt | Way::Flier | Way::Land | Way::Wing)).map(|k| self.many[k.sp.n()] as usize).sum();
        if settled + 50 > REEF_MOST || self.animals.len() + 60 > MOST { return; }
        let cold = cold_bottom(c.scene.sea);
        if self.groups.iter().filter(|g| g.on && g.shelter).count() < 8 {
            for s in c.scene.shelters {
                if !s.is_finite() || s.distance(c.p.pos) > 44.0 || c.ground(s.x, s.z) > s.y - 1.2 { continue; }
                // A thing afloat moves a little: whatever is lived under within a few metres is the same one.
                if self.groups.iter().any(|g| g.on && g.shelter && flat(g.at).distance(flat(*s)) < 9.0) { continue; }
                if !fresh && c.p.under && !c.hidden(*s, (6.0, 38.0)) { continue; }
                self.gather(*s, if c.fam & LAKE != 0 { &[(Species::Silverside, 20)] } else if cold { &[(Species::Pollock, 12), (Species::Silverside, 14)] } else { &[(Species::Sergeant, 8), (Species::Snapper, 9), (Species::Silverside, 18)] }, c);
                return;
            }
        }
        let (cx, cz) = ((c.p.pos.x / PATCH).floor() as i32, (c.p.pos.z / PATCH).floor() as i32);
        let mut best: Option<(f32, u64, Vec2)> = None;
        for ix in -2..=2 { for iz in -2..=2 {
            let (i, j) = (cx.saturating_add(ix), cz.saturating_add(iz));
            let key = mix(mix(self.seed, i as u32 as u64), j as u32 as u64 | 1 << 40).max(1);
            let at = vec2((i as f32 + 0.15 + 0.7 * part(mix(key, 1))) * PATCH, (j as f32 + 0.15 + 0.7 * part(mix(key, 2))) * PATCH);
            let d = at.distance(flat(c.p.pos));
            if d > PATCHES || best.is_some_and(|b| b.0 < d) || self.bad.contains(&key) || self.groups.iter().any(|g| g.on && g.patch == key) { continue; }
            if !fresh && !c.hidden(vec3(at.x, c.p.pos.y.min(0.0), at.y), UNSEEN) { continue; }
            best = Some((d, key, at));
        } }
        let Some((_, key, at)) = best else { return };
        let bed = c.ground(at.x, at.y); let mid = vec3(at.x, bed, at.y);
        if !(-36.0..-1.8).contains(&bed) { return self.spoilt(key); }
        // What grows here says what lives here; where nothing is known to grow, the seed does.
        let grown = c.solid.land.scatter((at.x / CHUNK).floor() as i32, (at.y / CHUNK).floor() as i32);
        let (mut spots, mut many, mut sorts, mut anemone) = ([Vec3::ZERO; 8], 0, [0u32; 5], None);
        for p in &grown {
            if !p.pos.is_finite() || p.pos.y > -1.5 || flat(p.pos).distance(at) > 13.0 { continue; }
            let b = match p.kind { Scatter::Staghorn | Scatter::BrainCoral | Scatter::TableCoral | Scatter::FanCoral | Scatter::TubeSponge | Scatter::Anemone => 0, Scatter::Seagrass => 1, Scatter::SeaRock | Scatter::Mussels | Scatter::Barnacles => 2, Scatter::KelpPlant => 4, _ => continue };
            sorts[b] += if b == 1 { 1 } else { 3 };
            if p.kind == Scatter::Anemone { anemone = Some(p.pos); }
            if many < spots.len() { spots[many] = p.pos; many += 1; } else { let r = self.rng.below(16); if r < spots.len() { spots[r] = p.pos; } }
        }
        let what = match (0..5).filter(|&b| sorts[b] > 0).max_by_key(|&b| sorts[b]) { Some(0) => Bed::Coral, Some(1) => Bed::Meadow, Some(2) => Bed::Rock, Some(4) => Bed::Kelp, _ if !grown.is_empty() => Bed::Sand, _ => bed_of(part(mix(key, 3)), cold) };
        let fish = fish_in(c, 0.4, 1.3);
        let mut any = false;
        for (n, &(sp, chance)) in dwellers(what, cold).iter().enumerate() {
            let k = kind(sp); let h = mix(key, 10 + n as u64);
            if k.fam & c.fam == 0 || part(h) > chance * fish || -bed < k.depth.0 || -bed > k.depth.1 + 4.0 { continue; }
            if sp == Species::Clownfish && !grown.is_empty() && anemone.is_none() { continue; }
            let n = (k.n.0 + (part(mix(h, 1)) * (k.n.1 - k.n.0 + 1) as f32) as u16).min(k.n.1);
            // Each kind of fish keeps to one spot of the patch; what walks is spread over it.
            let spot = match anemone { Some(p) if sp == Species::Clownfish => p, _ if many > 0 => spots[self.rng.below(many)], _ => mid + ahead(part(mix(h, 2)) * TAU) * 5.0 * part(mix(h, 3)) };
            let gi = self.group(sp, vec3(spot.x, c.ground(spot.x, spot.z), spot.z), part(mix(h, 4)) * TAU);
            self.groups[gi].patch = key;
            let swims = k.way == Way::Reef;
            let wide = match k.way { Way::Reef => k.reach * 0.8, Way::Eel => 2.2, Way::Den => 0.5, _ => 5.0 };
            for _ in 0..n {
                let o = self.ball(); let lift = o.y * 0.5 + 0.5;
                let (x, z) = (spot.x + o.x * wide, spot.z + o.z * wide);
                let b = c.ground(x, z);
                if b > -1.3 { continue; }
                // How high over the bottom it lives: plankton pickers stand off the coral, the rest keep close.
                let over = match sp { _ if !swims => 0.0, Species::Chromis | Species::Anthias | Species::Silverside => 0.7 + 1.9 * lift, Species::Pollock | Species::Snapper => 1.0 + 2.4 * lift, Species::Clownfish | Species::Lumpsucker => 0.35, _ => 0.4 + 0.9 * lift };
                let y = (b + over).min(c.trough * 0.5 - 0.5).max(b + 0.06);
                let yaw = if k.way == Way::Eel { 0.6 } else { self.rng.f() * TAU };
                if self.add(gi, vec3(x, y, z), yaw, b) { self.newest(|m| m.home = vec3(x, over, z)); any = true; }
            }
            if self.groups[gi].n == 0 { self.groups[gi].on = false; }
        }
        if !any { self.spoilt(key); }
    }
    /// Fish come in under something that floats.
    fn gather(&mut self, s: Vec3, set: &[(Species, u16)], c: &Ctx) {
        for &(sp, n) in set {
            let gi = self.group(sp, s, 0.0);
            self.groups[gi].shelter = true;
            for _ in 0..n {
                let o = self.ball(); let off = vec3(o.x * 3.0, -0.6 - o.y.abs() * 1.6, o.z * 3.0);
                let p = s + off; let bed = c.ground(p.x, p.z); let yaw = self.rng.f() * TAU;
                if p.y > bed + 0.5 && self.add(gi, p, yaw, bed) { self.newest(|m| m.home = off); }
            }
            if self.groups[gi].n == 0 { self.groups[gi].on = false; }
        }
    }
    /// A running boat puts flying fish up from under its bow.
    fn fliers(&mut self, c: &Ctx) {
        let k = kind(Species::FlyingFish); let v = flat(c.p.vel);
        if !c.p.aboard || c.p.pos.y > 6.0 || v.length() < 5.0 || k.fam & c.fam == 0 || c.calm > 2.6 || self.time < self.next[k.sp.n()] || self.animals.len() + 12 > MOST { return; }
        let dir = v.normalize_or_zero(); let side = vec2(-dir.y, dir.x);
        let at = flat(c.p.pos) + dir * self.rng.range(9.0, 14.0);
        if c.ground(at.x, at.y) > -k.water { return; }
        self.next[k.sp.n()] = self.time + k.rest * self.rng.range(0.6, 1.8);
        let yaw = dir.y.atan2(dir.x);
        let gi = self.group(k.sp, vec3(at.x, -1.0, at.y), yaw);
        for _ in 0..k.n.0 as usize + self.rng.below((k.n.1 - k.n.0 + 1) as usize) {
            let s = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let p = at + side * s * self.rng.range(1.5, 5.0) + dir * self.rng.range(-3.0, 5.0);
            let bed = c.ground(p.x, p.y);
            if bed > -4.5 { continue; }
            let yaw = yaw + s * self.rng.range(0.25, 0.8); let wait = -self.rng.f() * 0.8;
            if self.add(gi, vec3(p.x, c.trough - 0.8, p.y), yaw, bed) { self.newest(|m| m.since = wait); }
        }
        if self.groups[gi].n == 0 { self.groups[gi].on = false; }
    }
}
