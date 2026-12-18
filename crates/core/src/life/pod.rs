//! What breathes air and comes by: pods that leap, keep a swimmer company, ride a bow and tow whoever they trust; and whales.
//! The figures are creatures.ts's and pelagic.ts's (POD, RIDE, WHALE, SPERM), in metres.
use super::{kinds::*, swim::*, *};
/// Seconds a pod stays with a swimmer, what each fish adds, and the most it will stay on from any moment.
const STAY: f32 = 25.0;
const FED: f32 = 15.0;
const STAY_MOST: f32 = 85.0;
/// How far round them dolphins keep sharks off.
pub(super) const GUARD: f32 = 14.0;
/// Trust before a fin may be held: some seconds in their company, or one fish.
const TRUSTED: f32 = 0.1;
const TOWING: f32 = 6.2;
/// What a pod is at.
const PASS: u8 = 0;
const WITH: u8 = 1;
const BOW: u8 = 2;
const OFF: u8 = 3;
/// What one of it is at, when not simply swimming.
const LEAP: u8 = 4;
/// Bits of a pod's `count`: it was called; it has kept company already.
const CALLED: u8 = 1;
const MET: u8 = 2;
/// A whale's roll, through one visit to the surface: share of the way, height of its middle against the water, and pitch, nose
/// up. Up from the deep, its back out and the blow, head down and flukes up, and away under them. Then its breach.
const DEEP: f32 = -15.6;
const ROLL: [(f32, f32, f32); 9] = [(0.0, DEEP, 0.0), (0.18, -4.2, 0.22), (0.3, -1.0, 0.12), (0.45, 0.0, -0.05), (0.58, -1.2, -0.45), (0.68, -3.6, -0.95), (0.8, -9.0, -1.0), (0.92, -14.4, -0.45), (1.0, DEEP, 0.0)];
const BREACH: [(f32, f32, f32); 8] = [(0.0, DEEP, 0.0), (0.15, -10.8, 0.9), (0.25, -4.2, 1.05), (0.4, 3.8, 0.0), (0.52, -3.0, -0.9), (0.62, -7.2, -1.0), (0.8, -12.6, -0.5), (1.0, DEEP, 0.0)];
/// Height and pitch `u` of the way through, smoothly through each in turn (Catmull-Rom).
fn through(keys: &[(f32, f32, f32)], u: f32) -> (f32, f32) {
    let last = keys.len() as i32 - 1;
    let at = |i: i32| keys.get(i.clamp(0, last) as usize).copied().unwrap_or((0.0, DEEP, 0.0));
    let mut i = 1; while i < last && u > at(i).0 { i += 1; }
    let (a, b, c, d) = (at(i - 2), at(i - 1), at(i), at(i + 1));
    let f = ((u - b.0) / (c.0 - b.0).max(1e-6)).clamp(0.0, 1.0);
    let s = |p0: f32, p1: f32, p2: f32, p3: f32| 0.5 * (2.0 * p1 + (p2 - p0) * f + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * f * f + (3.0 * p1 - p0 - 3.0 * p2 + p3) * f * f * f);
    (s(a.1, b.1, c.1, d.1), s(a.2, b.2, c.2, d.2))
}
/// A sperm whale sounding: how far on it is, how high, and its pitch. It arches over, its flukes stand up out of the water over
/// the place they rose, and slide straight down.
fn sounding(u: f32, long: f32, log: f32) -> (f32, f32, f32) {
    let half = long / 2.0; let v = u.min(0.4);
    let over = smoothstep(0.05, 0.4, v); let on = 0.3 * long * smoothstep(0.0, 0.4, v); let nose = -0.8 * over; let y = log - 0.06 * long * smoothstep(0.1, 0.4, v);
    if u <= 0.4 { return (on, y, nose); }
    let pitch = -0.8 - 0.7 * smoothstep(0.4, 0.75, u);
    let (rise, peak) = (y + half * (-nose).sin(), 0.34 * long);
    let high = if u < 0.58 { rise + (peak - rise) * smoothstep(0.4, 0.58, u) } else { peak - (peak + 0.45 * long) * smoothstep(0.58, 1.0, u) };
    (on + half * (pitch.cos() - nose.cos()), high - half * (-pitch).sin(), pitch)
}
const SPRAY: Vec3 = Vec3::new(0.86, 0.94, 0.98);
impl Life {
    /// Whether dolphins are near enough a swimmer to keep sharks off.
    pub(super) fn guarded(&self, p: Vec3) -> bool { self.many[Species::Dolphin.n()] > 0 && self.animals.iter().zip(&self.minds).any(|(a, m)| a.species == Species::Dolphin && a.pos.distance(p) < GUARD && self.groups.get(m.group as usize).is_some_and(|g| g.act == WITH)) }
    /// Takes hold of a dolphin's fin: one within reach, whose pod is keeping company and has come to trust.
    pub fn grab(&mut self, p: Vec3) -> bool {
        if self.trust < TRUSTED || !p.is_finite() { return false; }
        let p = p + Vec3::Y * 0.9;
        let best = self.animals.iter().zip(&self.minds).enumerate().filter(|(_, (a, m))| a.species == Species::Dolphin && m.act != LEAP && self.groups.get(m.group as usize).is_some_and(|g| g.act == WITH)).map(|(i, (a, _))| (i, a.pos.distance(p))).min_by(|a, b| a.1.total_cmp(&b.1));
        match best { Some((i, d)) if d < 3.2 => { self.held = Some(i); self.trust = (self.trust + 0.05).min(1.0); true } _ => false }
    }
    /// A fish for the pod: they stay longer, and trust more. False if they are not here to take it.
    pub fn feed(&mut self, p: Vec3) -> bool {
        let Some(gi) = self.animals.iter().zip(&self.minds).find(|(a, m)| a.species == Species::Dolphin && a.pos.distance(p) < 8.0 && self.groups.get(m.group as usize).is_some_and(|g| g.act != OFF)).map(|(_, m)| m.group as usize) else { return false };
        self.trust = (self.trust + 0.2).min(1.0);
        let until = (self.groups[gi].until.max(self.time) + FED).min(self.time + STAY_MOST);
        self.groups[gi].until = until;
        true
    }
    /// The conch: the pod comes, from wherever it is.
    pub fn call_pod(&mut self, _p: Vec3) {
        self.called = true;
        for g in self.groups.iter_mut().filter(|g| g.on && g.sp == Species::Dolphin) {
            self.called = false; g.leave = false; g.count = CALLED; g.since = self.time;
            if g.act == WITH { g.until = g.until.max(self.time + STAY); } else if g.act == OFF { g.act = PASS; }
        }
    }
    /// Where the fin held is, and how it is going: for whoever moves the body.
    pub fn tow(&self) -> Option<(Vec3, Vec3)> {
        let h = self.held?; let (a, m) = (self.animals.get(h)?, self.minds.get(h)?);
        Some((a.pos + Vec3::Y * 0.34 * a.scale - ahead(a.yaw) * 0.1, m.vel))
    }
    pub(super) fn pods(&mut self, c: &Ctx, ev: &mut Events) {
        let swims = c.p.swimming && !c.shallows();
        let boat = flat(c.p.vel).length();
        let rides = c.p.aboard && (3.0..17.0).contains(&boat) && c.p.pos.y < 5.0 && c.calm < 2.4;
        self.chirp -= c.dt;
        for gi in 0..self.groups.len() {
            let mut g = self.groups[gi];
            let k = kind(g.sp);
            if !g.on || k.way != Way::Pod { continue; }
            let dolphin = g.sp == Species::Dolphin; let far = g.at.distance(c.p.pos);
            let held = self.held.and_then(|h| self.minds.get(h)).is_some_and(|m| m.group as usize == gi);
            if g.leave && g.act != OFF && !held { g.act = OFF; }
            let mut hurry = false;
            match g.act {
                PASS => {
                    if dolphin && swims && far < if g.count & CALLED != 0 { 60.0 } else { 34.0 } && g.count & MET == 0 {
                        g.act = WITH; g.count |= MET; g.until = self.time + STAY + 35.0 * self.trust;
                        ev.push(Event::News("Dolphins are with you".into(), crate::event::Tone::Good)); self.chirp = 0.0;
                    } else if dolphin && rides && far < 50.0 && g.count & MET == 0 { g.act = BOW; g.count |= MET; g.until = self.time + 35.0 * (1.0 + g.seed); self.chirp = 0.0; }
                    else if self.time - g.since > if g.count & CALLED != 0 { 120.0 } else { 45.0 } { g.act = OFF; g.leave = true; }
                    if dolphin && g.count & MET == 0 && (g.count & CALLED != 0 || rides && far < 110.0) { g.goal = c.p.pos + c.p.vel.with_y(0.0) * 3.0; hurry = true; } else if flat(g.goal).distance(flat(g.at)) < 6.0 { g.goal = g.at + ahead(g.yaw) * 60.0; }
                }
                WITH => {
                    if swims { self.trust = (self.trust + c.dt * 0.012).min(1.0); }
                    if !held && (!swims || self.time > g.until) { g.act = OFF; g.leave = true; g.yaw = wrap(g.seed * TAU); if swims { ev.push(Event::News("The dolphins have gone".into(), crate::event::Tone::Plain)); } }
                    g.at += (c.mid - g.at) * ease(c.dt, 0.6); g.good = if c.ground(g.at.x, g.at.z) < -3.0 { g.at } else { g.good };
                }
                BOW => { if !rides || self.time > g.until { g.act = OFF; g.leave = true; } g.at += (c.p.pos - g.at) * ease(c.dt, 0.5); g.at.y = -1.0; g.good = g.at; }
                _ => { g.leave = true; let out = (g.at - c.p.pos).with_y(0.0).normalize_or(ahead(g.yaw)); g.goal = g.at + out * 50.0; }
            }
            if matches!(g.act, PASS | OFF) {
                g.speed += (lerp(k.slow, k.fast, if hurry { 0.95 } else { 0.35 }) - g.speed) * ease(c.dt, 1.0);
                self.course(gi, &mut g, k, 0.6, c);
                let bed = c.ground(g.at.x, g.at.z);
                let y = (if g.act == OFF { -5.0f32 } else { -1.6 - k.size * 0.18 }).max(bed + 1.0 + k.size * 0.2);
                g.at.y += (y - g.at.y) * ease(c.dt, 2.5);
            }
            if dolphin && self.chirp <= 0.0 && far < 70.0 {
                self.chirp = self.rng.range(7.0, 14.0);
                ev.push(Event::Sound(Cue::Dolphin, Some(g.at), (1.0 - far / 90.0).clamp(0.2, 0.9)));
            }
            self.groups[gi] = g;
        }
        let keel = flat(c.p.vel).normalize_or_zero();
        for i in 0..self.animals.len() {
            let held = self.held == Some(i);
            let (a, m) = (&mut self.animals[i], &mut self.minds[i]);
            let k = kind(a.species);
            if k.way != Way::Pod { continue; }
            let Some(g) = self.groups.get(m.group as usize) else { continue };
            m.since += c.dt;
            let n = m.member as f32;
            if held {
                // It goes where they look, no faster than they can be brought along, and never out of the water with them.
                m.act = 0;
                let fin = a.pos + Vec3::Y * 0.34; let slack = fin.distance(c.mid);
                let look = vec3(c.p.look.x, c.p.look.y.clamp(-0.75, 0.75), c.p.look.z).normalize_or(ahead(a.yaw));
                let mut want = look * TOWING * (1.0 - (slack - 1.4) / 2.6).clamp(0.0, 1.0);
                if slack > 4.0 { want = (c.mid + look * 1.5 - a.pos).clamp_length_max(TOWING); }
                m.vel += (want - m.vel) * ease(c.dt, 0.45);
                let prev = a.pos; a.pos += m.vel * c.dt;
                hold(a, m, prev, (1.0, 0.42), 1, i, c);
                face(a, m, k, c.dt);
                if m.vel.length() < 0.5 { a.yaw = wrap(a.yaw + wrap(yaw_of(look) - a.yaw) * ease(c.dt, 0.5)); }
                continue;
            }
            if m.act == LEAP {
                m.vel.y -= 9.8 * c.dt;
                let prev = a.pos; a.pos += m.vel * c.dt;
                let top = c.sea(a.pos.x, a.pos.z);
                if a.pos.y < top - 0.2 && m.vel.y < 0.0 { m.act = 0; m.since = 0.0; ev.push(Event::Splash(a.pos.with_y(top), 0.35)); }
                if c.ground(a.pos.x, a.pos.z) > -1.5 { a.pos.x = prev.x; a.pos.z = prev.z; m.vel.x = 0.0; m.vel.z = 0.0; }
                face(a, m, k, c.dt); a.stroke = 0.3;
                continue;
            }
            // Each comes up to breathe on its own beat, its back just breaking the water.
            let cycle = (c.time + n * 5.3) / 16.0; let breath = (PI * (cycle.fract() / 0.16).min(1.0)).sin().powi(2);
            let leaps = a.species == Species::Dolphin && c.calm < 2.2 && g.act != WITH && m.since > 2.0 + 2.5 * m.seed;
            let f = ahead(g.yaw); let r = vec3(-f.z, 0.0, f.x);
            let side = if m.member % 2 == 1 { 1.0 } else { -1.0 };
            let (mut to, with, most) = match g.act {
                WITH => { let t = c.time * 0.8 + n * TAU / g.n.max(1) as f32; (c.mid + vec3(t.cos() * (1.9 + 0.7 * n), 0.35 * (c.time * 0.7 + n).sin(), t.sin() * (1.9 + 0.7 * n)), c.p.vel * 0.8, 6.5) }
                BOW => {
                    // Two on the wave under the stem, two off either bow, the rest out on the quarter waves (`station`).
                    let d = vec3(keel.x, 0.0, keel.y); let s = vec3(-d.z, 0.0, d.x);
                    let (on, out, y) = [(5.6, 0.4, -0.9), (4.8, -1.0, -1.4), (3.0, 3.0, -0.9), (2.6, -3.2, -1.0), (0.0, 5.0, -1.4), (-1.5, -5.4, -1.6)][m.member as usize % 6];
                    (c.p.pos.with_y(y) + d * (on + 0.4 * (c.time * 0.7 + n).sin()) + s * (out + 0.4 * (c.time * 0.9 + n).sin()), c.p.vel.with_y(0.0), boat * 1.3 + 4.0)
                }
                _ => (g.at + r * side * (0.35 + 0.35 * n) * k.apart * 0.6 - f * n * k.apart * 0.7, f * g.speed, k.fast),
            };
            let back = -k.size * 0.035;
            to.y = lerp(to.y.min(-0.3 - k.size * 0.1), back, breath);
            if leaps { to.y = -0.5; }
            let prev = pursue(a, m, to, with, most, 0.9, c);
            hold(a, m, prev, (0.5 + k.size * 0.12, if breath > 0.1 || leaps { k.size * 0.02 } else { 0.2 + k.size * 0.07 }), 3, i, c);
            face(a, m, k, c.dt);
            if breath > 0.9 && m.want.x != cycle.floor() && a.pos.y > c.trough - 1.0 {
                m.want.x = cycle.floor();
                let top = c.sea(a.pos.x, a.pos.z);
                if a.pos.y > top - k.size * 0.12 - 0.25 { let at = a.pos.with_y(top) + ahead(a.yaw) * k.size * 0.25; ev.push(Event::Splash(at, 0.06 * k.size.sqrt())); if k.size > 4.0 { ev.push(Event::Burst(at, SPRAY, (k.size * 2.0) as u8)); } }
            }
            let pace = flat(m.vel).length();
            if leaps && pace > 4.0 && a.pos.y > c.sea(a.pos.x, a.pos.z) - 0.75 {
                let on = a.pos + m.vel.with_y(0.0) * 1.3;
                if c.ground(on.x, on.z) < -3.0 && c.ground(a.pos.x, a.pos.z) < -3.0 { m.act = LEAP; m.vel.y = 4.2 + 0.9 * m.seed; ev.push(Event::Splash(a.pos.with_y(c.sea(a.pos.x, a.pos.z)), 0.2)); } else { m.since = 0.0; }
            }
        }
    }
    /// A whale passing: under way deep down, up for a few blows, its flukes or a breach, and on. The sperm whale lies and sounds.
    pub(super) fn whales(&mut self, c: &Ctx, ev: &mut Events) {
        if self.many[Species::Humpback.n()] + self.many[Species::SpermWhale.n()] + self.many[Species::BlueWhale.n()] == 0 { return; }
        for i in 0..self.animals.len() {
            let k = kind(self.animals[i].species);
            if k.way != Way::Whale { continue; }
            let gi = self.minds[i].group as usize;
            let Some(mut g) = self.groups.get(gi).copied() else { continue };
            let t = self.time - g.since; let sperm = g.sp == Species::SpermWhale;
            let long = k.size * self.animals[i].scale; let log = -long * 0.09;
            g.speed = k.slow * if sperm && matches!(g.act, 3 | 4) { 0.25 } else { 1.0 };
            if g.act != 4 {
                if g.leave { g.goal = g.at + (g.at - c.p.pos).with_y(0.0).normalize_or(Vec3::X) * 80.0; } else if flat(g.goal).distance(flat(g.at)) < 12.0 || self.time > g.next { g.goal = g.at + ahead(g.yaw) * 90.0; g.next = self.time + 60.0; }
                let turn = if g.act == 0 { 0.1 } else { 0.03 };
                self.course(gi, &mut g, k, turn, c);
            }
            let bed = c.ground(g.at.x, g.at.z);
            let (a, m) = (&mut self.animals[i], &mut self.minds[i]);
            let heave = c.sea(g.at.x, g.at.z) * 0.6;
            let dist = g.at.distance(c.p.pos); let loud = (1.0 - dist / 260.0).clamp(0.15, 1.0);
            let mut at = g.at; let (mut y, mut pitch, mut roll) = (DEEP.max(-k.depth.1), 0.0, 0.0);
            let blow = |at: Vec3, g: &Group, ev: &mut Events| { let b = (at + ahead(g.yaw) * long * if sperm { 0.46 } else { 0.27 }).with_y(c.sea(at.x, at.z)); ev.push(Event::Burst(b + Vec3::Y, SPRAY, 40)); ev.push(Event::Splash(b, 0.4)); };
            match g.act {
                0 => if t > if g.count == 0 { 6.0 } else { 38.0 + 30.0 * g.seed } && !g.leave {
                    if g.count >= 3 { g.leave = true; } else { g.act = if sperm { 3 } else { 1 }; g.since = self.time; g.until = 0.0; g.count += 1; if sperm { g.until = -1.0; } ev.push(Event::Sound(Cue::Whale, Some(g.at), loud)); }
                },
                1 | 2 => {
                    // Three rolls of ten seconds, and the last of them, now and then, thrown clear.
                    let n = (t / 10.0).floor(); let u = (t / 10.0).fract(); let last = g.act == 2;
                    (y, pitch) = through(if last { &BREACH } else { &ROLL }, u);
                    if last { let s = ((u - 0.18) / 0.4).clamp(0.0, 1.0); roll = 1.1 * smoothstep(0.0, 0.3, s) * (1.0 - smoothstep(0.62, 0.95, u)); }
                    if !last && u > 0.3 && g.until < n + 1.0 { g.until = n + 1.0; blow(at, &g, ev); }
                    if last && u > 0.46 && g.until < 9.0 { g.until = 9.0; let p = at.with_y(c.sea(at.x, at.z)); ev.push(Event::Splash(p, 1.0)); ev.push(Event::Burst(p, SPRAY, 90)); ev.push(Event::Sound(Cue::Breach, Some(p), loud)); if dist < 60.0 { ev.push(Event::Shake(0.35 * loud)); } }
                    if !last && n >= 2.0 && g.sp != Species::BlueWhale && part(mix((g.seed * 1e6) as u64, g.count as u64)) < 0.45 && bed < -20.0 { g.act = 2; g.since = self.time; g.until = 0.0; (y, pitch) = (DEEP, 0.0); }
                    else if t >= if last { 10.0 } else { 30.0 } { g.act = 0; g.since = self.time; (y, pitch) = (DEEP, 0.0); }
                }
                3 => {
                    let u = (t / 9.0).min(1.0);
                    y = lerp(DEEP, log, smoothstep(0.0, 1.0, u)) + 0.14 * (self.time * 0.7).sin() * u; pitch = 0.14 * (PI * u).sin();
                    let n = ((t - 11.0) / 8.0).floor();
                    if n >= 0.0 && g.until < n { g.until = n; if n >= 4.0 { g.act = 4; g.since = self.time; m.home = g.at; } else { blow(at, &g, ev); if n == 0.0 { ev.push(Event::Sound(Cue::Whale, Some(at), loud)); } } }
                }
                _ => {
                    let u = (t / 12.0).min(1.0); let (on, high, nose) = sounding(u, long, log);
                    at = m.home + ahead(g.yaw) * on; (y, pitch) = (high, nose); g.at.x = at.x; g.at.z = at.z;
                    if u >= 1.0 { g.act = 0; g.since = self.time; g.leave = true; }
                }
            }
            let was = a.pos.y;
            let low = bed + long * 0.16 + 1.0;
            let want = (y + heave * smoothstep(-8.0, -2.0, y)).max(low);
            a.pos = vec3(at.x, (was + ((want - was) * ease(c.dt, 0.22)).clamp(-12.0 * c.dt, 12.0 * c.dt)).max(low.min(want)), at.z);
            g.at.y = a.pos.y.min(-1.0);
            // Where the bottom holds it up, it does not stand on its head.
            let room = smoothstep(0.0, long * 0.45, a.pos.y - low);
            let nose = if pitch < 0.0 { pitch * room } else { pitch };
            a.pitch += (nose - a.pitch) * ease(c.dt, 0.3); a.roll += (roll - a.roll) * ease(c.dt, 0.3);
            a.yaw = wrap(a.yaw + wrap(g.yaw - a.yaw) * ease(c.dt, 1.2));
            m.vel = ahead(g.yaw) * g.speed + Vec3::Y * ((a.pos.y - was) / c.dt).clamp(-12.0, 12.0);
            m.bed = bed;
            beat(a, k, if g.act == 3 { 0.4 } else { g.speed * 1.6 }, c.dt);
            self.groups[gi] = g;
        }
    }
}
