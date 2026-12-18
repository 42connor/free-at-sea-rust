//! One step of every craft: its motor, the water or air it is in, and what it meets. Speeds are the brief's, not the
//! original's (which ran three times as fast over a bigger sea); the rest of the feel is helm.ts, aero.ts and game.ts.
use super::{CRUISE, DEEP, Drive, Fittings, LOW, QUAY, SHORE, Sea, Spec, Vessel, fig, spec, table::Fig};
use crate::{event::*, ids::VesselId, input::Input, land::Land, math::*};
use glam::{Vec2, Vec3, vec2};

/// A glide, let go and too slow to fly: about seven degrees, a glider's slope.
const GLIDE: f32 = -0.12;
/// The share of her flying speed under which the wing lets go.
const STALL: f32 = 0.8;

pub(super) fn flat(v: Vec3) -> Vec2 { vec2(v.x, v.z) }
/// Ahead, and to starboard.
pub(super) fn bow(yaw: f32) -> (Vec2, Vec2) { let (s, c) = yaw.sin_cos(); (vec2(c, s), vec2(-s, c)) }
pub(super) fn nearest(a: Vec2, b: Vec2, p: Vec2) -> Vec2 { let d = b - a; let l = d.length_squared(); if l < 1e-6 { a } else { a + d * ((p - a).dot(d) / l).clamp(0.0, 1.0) } }
pub(super) fn toward(v: f32, to: f32, by: f32) -> f32 { v + (to - v).clamp(-by, by) }
/// A spring that never overshoots, exact for a step of any length: (place, rate) after `dt`, `w` radians a second.
pub(super) fn spring(x: f32, v: f32, to: f32, w: f32, dt: f32) -> (f32, f32) { let (o, e) = (x - to, (-w * dt).exp()); let k = v + w * o; (to + (o + k * dt) * e, (v - w * k * dt) * e) }
/// The tuned engine is the tug's.
pub(super) fn tuned(id: VesselId, fit: Fittings) -> bool { fit.engine && id == VesselId::Tug }
/// What the motor takes out of the tank a second at a throttle: a propeller's power goes as the cube of its speed.
pub(super) fn draw(s: &Spec, g: &Fig, throttle: f32) -> f32 { let t = throttle.abs().min(1.0); if t < 0.02 { 0.0 } else { s.burn * (g.idle + (1.0 - g.idle) * t * t * t) } }
/// Over this she is up on the plane.
pub(super) fn plane_speed(s: &Spec, g: &Fig) -> f32 { if s.flies { s.speed * g.lift * 0.75 } else { s.speed * 0.42 } }

/// What a sail makes of the wind at a heading. `from` is the heading the wind blows from. The share of full speed (none
/// head to wind, best on a broad reach), the point of sail, and where the boom swings: out on the side away from the
/// wind, further as it comes aft (+ to starboard).
pub fn point_of_sail(yaw: f32, from: f32) -> (f32, &'static str, f32) {
    let off = wrap(from - yaw); let a = off.abs();
    let share = if a < 0.7 { 0.0 } else if a < 1.1 { 0.8 * (a - 0.7) / 0.4 } else if a < 2.4 { 0.8 + 0.25 * ((a - 1.1) / 1.3 * PI * 0.5).sin() } else { 1.05 - 0.3 * (a - 2.4) / (PI - 2.4) };
    let name = if a < 0.7 { "In irons" } else if a < 1.2 { "Close-hauled" } else if a < 1.9 { "Beam reach" } else if a < 2.7 { "Broad reach" } else { "Running" };
    (share, name, -(if off < 0.0 { -1.0 } else { 1.0 }) * (0.15 + 1.25 * ((a - 0.6) / 2.3).clamp(0.0, 1.0)))
}

/// The ground as a hull at the sea's level meets it: under an arch or in a sea cave, where what is overhead is clear of her, it is open water.
fn bed(land: &Land, x: f32, z: f32) -> f32 {
    let h = land.height(x, z);
    if h > 2.5 && ![-0.5, 0.8, 2.2].iter().any(|&y| land.solid(Vec3::new(x, y, z))) { -3.0 } else { h }
}
/// The most the bottom stands into a hull, and where: over 0 she touches. Counted from the still sea.
fn touch(land: &Land, g: &Fig, at: Vec2, yaw: f32) -> (f32, Vec2) {
    let (f, r) = bow(yaw); let c = at + f * g.mid; let mut worst = (f32::MIN, c);
    let mut look = |p: Vec2| { let h = bed(land, p.x, p.y) + g.draft; if h > worst.0 { worst = (h, p); } };
    for k in [1.0, 0.5, 0.0, -0.5, -1.0] { look(c + f * (g.half * k)); }
    if g.hw > 1.5 { look(c + r * g.hw); look(c - r * g.hw); }
    worst
}
/// High and dry well inland, where no way of her own brought her: to be put back in the water.
pub(super) fn stranded(b: &Vessel, land: &Land) -> bool { let s = spec(b.id); !(b.airborne || s.hovers || s.floats || s.rolls || s.dives && b.st.depth > 0.5) && bed(land, b.pos.x, b.pos.z) > 1.2 }

/// Finds clear water for a boat: where she was asked for, or the nearest there is, clear of land, raft and other hulls.
pub(super) fn place(all: &mut [Vessel], n: usize, sea: &Sea) {
    let (id, at, yaw0) = { let b = &all[n]; (b.id, flat(b.pos), b.yaw) }; let g = fig(id);
    let clear = |p: Vec2, yaw: f32| {
        if touch(sea.land, g, p, yaw).0 > -0.45 { return false; }
        let (f, _) = bow(yaw); let l = (g.half - g.hw).max(0.0); let c = p + f * g.mid; let (a, b) = (c + f * l, c - f * l);
        if sea.keep_off.iter().any(|k| nearest(a, b, flat(k.0)).distance(flat(k.0)) < k.1 + g.hw + 0.8) { return false; }
        all.iter().enumerate().all(|(m, o)| m == n || { let (c, d) = o.spine(); let (x, y) = closest(a, b, c, d); x.distance(y) > g.hw + fig(o.id).hw + 0.8 })
    };
    let mut found = None;
    // Ring by ring, wider as they go.
    let (mut ring, mut tries) = (0.0f32, 0);
    'search: while ring < 1500.0 && tries < 4000 {
        let round = if ring == 0.0 { 1 } else { 16 };
        for k in 0..round { for turn in [0.0, PI * 0.5] {
            tries += 1; let (d, _) = bow(k as f32 * TAU / 16.0 + 0.2); let p = at + d * ring;
            if clear(p, yaw0 + turn) { found = Some((p, yaw0 + turn)); break 'search; }
        } }
        ring += 2.5 + ring * 0.12;
    }
    let b = &mut all[n]; b.st.place = false;
    if let Some((p, yaw)) = found { b.pos = Vec3::new(p.x, sea.water.height(p.x, p.y), p.y); b.yaw = wrap(yaw); b.speed = 0.0; b.st.lat = 0.0; b.st.kick = Vec2::ZERO; b.st.vy = 0.0; b.vel = Vec3::ZERO; b.airborne = false; }
}
/// The nearest points of two lines, one to the other.
fn closest(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> (Vec2, Vec2) {
    let cross = |u: Vec2, v: Vec2| u.x * v.y - u.y * v.x; let (u, v, w) = (b - a, d - c, c - a); let k = cross(u, v);
    if k.abs() > 1e-4 { let (s, t) = (cross(w, v) / k, cross(w, u) / k); if (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t) { let p = a + u * s; return (p, p); } }
    let all = [(a, nearest(c, d, a)), (b, nearest(c, d, b)), (nearest(a, b, c), c), (nearest(a, b, d), d)];
    let mut best = all[0]; for p in all { if p.0.distance_squared(p.1) < best.0.distance_squared(best.1) { best = p; } } best
}

impl Vessel {
    pub(super) fn course(&self) -> Vec2 { let (f, r) = bow(self.yaw); f * self.speed + r * self.st.lat }
    pub(super) fn set_course(&mut self, v: Vec2) { let (f, r) = bow(self.yaw); self.speed = v.dot(f); self.st.lat = v.dot(r); }
    pub(super) fn knock(&mut self, hard: f32, events: &mut Events) {
        if self.st.bumped > 0.0 || hard < 0.8 { return; }
        self.st.bumped = 0.6; let k = (hard / 12.0).clamp(0.1, 1.0);
        // A nudge is only a nudge; over about a jog it costs her hull.
        let hurt = ((hard - 5.0).max(0.0) * 0.018).min(0.4) * self.charm.harm(); self.hull = (self.hull - hurt).max(0.0);
        events.push(Event::Sound(if hurt > 0.0 { Cue::Hull } else { Cue::Bump }, Some(self.pos), k));
        if hard > 3.0 { events.push(Event::Shake((hard * 0.05).min(0.7))); }
    }
    /// Takes off the way she has into something whose face looks along `n`; returns how hard she met it.
    pub(super) fn check(&mut self, n: Vec2) -> f32 {
        let v = self.course(); let into = -v.dot(n); let shoved = -self.st.kick.dot(n); if shoved > 0.0 { self.st.kick += n * shoved; }
        if into <= 0.0 { return 0.0; } self.set_course(v + n * into); into
    }
    /// Set back off something round: how hard she met it.
    pub(super) fn fend(&mut self, c: Vec2, r: f32, dt: f32) -> f32 {
        let g = fig(self.id); let (a, b) = self.spine(); let on = nearest(a, b, c); let d = on - c; let l = d.length(); let room = r + g.hw;
        if l >= room { return 0.0; }
        let (f, side) = bow(self.yaw); let n = if l > 1e-3 { d / l } else { side };
        let hit = self.check(n);
        // Never thrown: what she is too far into, she is eased out of.
        let by = (room - l).min((hit + 5.0) * dt); self.pos.x += n.x * by; self.pos.z += n.y * by;
        // Met forward or aft of the middle, she is turned off it.
        let arm = (on - flat(self.pos)).dot(f) / g.half.max(1.0); self.turn += (arm * n.dot(side) * hit * 0.12).clamp(-0.4, 0.4);
        hit
    }
}

/// Hulls kept out of one another: the lighter gives way more.
pub(super) fn between(all: &mut [Vessel], dt: f32, land: &Land, events: &mut Events) {
    for i in 1..all.len() {
        let (before, rest) = all.split_at_mut(i); let Some(b) = rest.first_mut() else { continue };
        for a in before {
            let (ga, gb) = (fig(a.id), fig(b.id)); let reach = ga.half + gb.half + ga.mid + gb.mid + 2.0;
            if flat(a.pos).distance_squared(flat(b.pos)) > reach * reach || a.pos.y - ga.draft > b.pos.y + gb.tall || b.pos.y - gb.draft > a.pos.y + ga.tall { continue; }
            let ((p, q), (r, s)) = (a.spine(), b.spine()); let (x, y) = closest(p, q, r, s); let d = x - y; let l = d.length(); let room = ga.hw + gb.hw;
            if l >= room { continue; }
            let n = if l > 1e-3 { d / l } else { let m = flat(a.pos) - flat(b.pos); if m.length() > 1e-3 { m.normalize() } else { bow(a.yaw).1 } };
            let (ma, mb) = (ga.half * ga.hw * ga.draft.max(0.3), gb.half * gb.hw * gb.draft.max(0.3)); let share = mb / (ma + mb);
            let hit = a.check(n) + b.check(-n); let by = (room - l).min((hit + 5.0) * dt);
            for (v, way, part) in [(&mut *a, n, share), (&mut *b, -n, 1.0 - share)] {
                let g = fig(v.id); let to = flat(v.pos) + way * by * part;
                let free = if spec(v.id).hovers || spec(v.id).rolls || v.id == VesselId::Balloon { bed(land, to.x, to.y) < v.pos.y + 0.3 } else { let t = touch(land, g, to, v.yaw).0; t <= 0.0 || t <= touch(land, g, flat(v.pos), v.yaw).0 };
                if free { v.pos.x = to.x; v.pos.z = to.y; }
                if !v.airborne { v.st.kick += way * (hit * 0.25).min(1.5) * part; }
            }
            let hurt = ((hit - 5.0).max(0.0) * 0.01).min(0.2);
            if a.speed.abs() >= b.speed.abs() { a.knock(hit, events); b.hull = (b.hull - hurt).max(0.0); } else { b.knock(hit, events); a.hull = (a.hull - hurt).max(0.0); }
        }
    }
}

/// How the sea (and the ground, where it stands higher) lies under a hull: height, pitch, roll. `lift`: how far over the ground she is held.
fn rest(b: &Vessel, g: &Fig, sea: &Sea, lift: f32) -> (f32, f32, f32) {
    let (f, r) = bow(b.yaw); let c = flat(b.pos) + f * g.mid;
    let at = |p: Vec2| sea.water.height(p.x, p.y).max(bed(sea.land, p.x, p.y) + lift);
    let (l, w) = (g.half * 0.8, g.hw * 0.9); let (fore, aft, port, star, mid) = (at(c + f * l), at(c - f * l), at(c - r * w), at(c + r * w), at(c));
    let (pitch, roll) = (((fore - aft) / (2.0 * l)).atan(), ((port - star) / (2.0 * w)).atan());
    ((fore + aft + port + star + mid * 2.0) / 6.0 - pitch.tan() * g.mid, pitch.clamp(-0.5, 0.5), roll.clamp(-0.5, 0.5))
}

pub(super) fn step(b: &mut Vessel, dt: f32, input: Option<&Input>, sea: &Sea, events: &mut Events) {
    if spec(b.id).rolls { return super::wheels::step(b, dt, input, sea, events); }
    if b.id == VesselId::Balloon { return super::balloon::step(b, dt, input, sea, events); }
    let (s, g) = (spec(b.id), fig(b.id)); let was = b.pos; let was_yaw = b.yaw; let held = input.is_some();
    b.st.bumped = (b.st.bumped - dt).max(0.0); b.st.crack = (b.st.crack - dt).max(0.0); b.st.flap = (b.st.flap - dt).max(0.0); b.st.warn = "";
    if held { b.moored = false; }
    let num = |v: f32| if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
    let (mut ask, mut wheel, mut lift, run) = input.map_or((0.0, 0.0, 0.0, false), |i| (num(i.walk.y), num(i.walk.x), i.up as i32 as f32 - i.down as i32 as f32, i.run));
    if b.capsized { (ask, wheel, lift) = (0.0, 0.0, 0.0); }
    b.stick += (lift - b.stick) * ease(dt, 0.18);
    let by = QUAY + g.half; let home = sea.quay.is_some_and(|q| q.distance(b.pos) < by) || sea.keep_off.iter().any(|k| k.0.distance_squared(b.pos) < by * by);
    b.st.home = home && !b.airborne;
    if b.st.home && b.speed.abs() < 1.0 { b.hull = (b.hull + dt * 0.004).min(1.0); }

    // ── What the motor is asked for, and what it gives ──
    let aloft = b.airborne && s.flies;
    let mut want = if s.sails { ask } else if aloft {
        // In the air she keeps a steady throttle of herself: W opens it, S shuts it and she glides down. With nobody at the helm she comes down.
        if !held || ask < -0.05 { 0.0 } else if ask > 0.05 { if run { 1.0 } else { 0.62 + 0.23 * ask } } else { 0.62 }
    } else { ask * if run { 1.0 } else { CRUISE } };
    let working = if s.dives { want.abs().max(0.7 * lift.abs()) } else { want.abs() };
    let power = motor(b, s, g, working, dt, sea, held, events);
    want *= power; if s.dives && power <= 0.0 { lift = 0.0; }
    let mut top = s.speed * b.charm.speed() * if tuned(b.id, sea.fit) { 1.2 } else { 1.0 } * (1.0 - 0.2 * sea.air.rough);
    if b.hull < 0.3 { top *= 0.4 + 2.0 * b.hull; }
    // Oars, or a paddle, with the motor dead.
    b.st.rowing = b.st.dead && g.oars > 0.0 && ask.abs() > 0.05 && !b.airborne && want.abs() * top < g.oars;
    if b.st.rowing { want = ask.signum() * g.oars / top.max(1.0); }
    if !s.sails { b.throttle = if b.st.rowing { 0.0 } else { want.clamp(-1.0, 1.0) }; }
    let spin = if s.sails || b.capsized || b.st.rowing { 0.0 } else if b.airborne { if b.st.dead { 4.0 } else { 14.0 + 30.0 * want.abs() } } else if b.st.dead && want == 0.0 { 0.0 } else if s.hovers && held { 14.0 + 30.0 * want.abs() } else { 34.0 * want };
    b.prop = (b.prop + dt * spin).rem_euclid(TAU);
    // In a storm the wheel kicks in the hand.
    let t = sea.water.t; let kick = if held && !b.airborne { 0.22 * sea.air.rough * (0.7 * (t * 1.9 + 0.4).sin() + 0.3 * (t * 4.3).sin()) * (b.speed.abs() / 4.0).min(1.0) } else { 0.0 };
    b.rudder += (wheel - b.rudder) * ease(dt, g.helm * 0.8);

    if aloft && !g.cushion { fly(b, s, g, want, wheel, lift, dt, sea, events); }
    else if aloft { skim(b, s, g, want, lift, dt, sea, events); }
    else {
        if s.sails { (want, top) = sail(b, s, ask, held, dt, sea, events); }
        else if s.flies { let most = top.min(s.speed * g.lift * 1.6); want = (want * top / most.max(1.0)).clamp(-1.0, 1.0); top = most; }
        else if s.dives && b.st.depth > 0.5 { top *= 0.85; }
        steer(b, s, g, want, b.rudder + kick, top, dt, sea, held);
        if s.floats { airship(b, s, g, lift, held, dt, sea, events); } else if s.dives { dive(b, s, g, lift, held, dt, sea, events); } else { afloat(b, s, g, dt, sea, was, was_yaw, events); }
        if s.flies && !b.capsized && held { unstick(b, s, g, lift, events); }
        if !b.airborne { over(b, s, g, dt, sea, held, events); }
    }
    // ── What stands in the way ──
    if !b.airborne || b.st.clear < 6.0 {
        let near = g.half + g.mid + g.hw + 4.0; let (low, high) = (b.pos.y - g.draft, b.pos.y + g.tall); let mut hit = 0.0f32;
        for k in sea.keep_off { if flat(k.0).distance_squared(flat(b.pos)) < (near + k.1) * (near + k.1) && low < k.0.y + 2.0 && high > k.0.y - 2.5 { hit = hit.max(b.fend(flat(k.0), k.1.clamp(0.0, 40.0), dt)); } }
        // A skirt rides over a stone that a keel would not.
        if held { for k in sea.posts { if k.1 > 0.0 && !(s.hovers && k.2 < 0.8) && flat(k.0).distance_squared(flat(b.pos)) < (near + k.1) * (near + k.1) && low < k.0.y + k.2 && high > k.0.y { hit = hit.max(b.fend(flat(k.0), k.1.clamp(0.0, 60.0), dt)); } } }
        b.knock(hit, events);
    }
    // Nothing that shoves a hovercraft shoves her up a cliff.
    if s.hovers && bed(sea.land, b.pos.x, b.pos.z) > was.y + 0.4 + 1.6 * flat(b.pos - was).length().min(0.3) { b.pos.x = was.x; b.pos.z = was.z; }
    let sunk = s.dives && b.st.depth > 0.5;
    if !(b.airborne || s.floats || s.hovers || sunk) { shore(b, g, sea.land, flat(was), was_yaw, dt, events); }
    // Last of all: never under the ground. A sub in a cave has it over her, and asks whether she is inside it.
    if sunk { if sea.land.solid(b.pos) && !sea.land.solid(was) { b.pos = was; b.speed *= 0.5; b.st.vy = 0.0; } }
    else if aloft { b.pos.y = b.pos.y.max(sea.land.height(b.pos.x, b.pos.z) + 0.05); }
    else { b.pos.y = b.pos.y.max(bed(sea.land, b.pos.x, b.pos.z) + 0.05); }
    b.yaw = wrap(b.yaw);
    if b.pos.is_finite() && b.yaw.is_finite() && b.speed.is_finite() { b.vel = ((b.pos - was) / dt).clamp_length_max(s.speed * 1.5 + 10.0); }
    else { b.pos = was; b.yaw = was_yaw; b.vel = Vec3::ZERO; b.speed = 0.0; b.turn = 0.0; b.st.lat = 0.0; b.st.vy = 0.0; b.st.kick = Vec2::ZERO; }
}

/// Takes what a throttle draws out of the tank, puts in what the panel and the raft's lead make, and gives the share of it there was.
#[allow(clippy::too_many_arguments)]
pub(super) fn motor(b: &mut Vessel, s: &Spec, g: &Fig, ask: f32, dt: f32, sea: &Sea, held: bool, events: &mut Events) -> f32 {
    if s.drive == Drive::Wind || s.tank <= 0.0 { b.st.dead = false; return 1.0; }
    let need = draw(s, g, ask) * if tuned(b.id, sea.fit) { 1.2 } else { 1.0 } + if held && b.st.depth > 0.5 { g.hotel } else { 0.0 };
    let into = if s.drive == Drive::Electric { g.solar * sea.air.sun + if b.st.home { SHORE } else { 0.0 } } else { 0.0 };
    let mut given = 1.0; let left = b.fuel * s.tank + ((into - need) / b.litre().max(0.1)) * dt;
    if left <= 0.0 && (need > into || b.fuel <= 0.0 && into <= 0.0) {
        b.fuel = 0.0; b.bio = 0.0; b.st.dead = true;
        // Flat, the panel turns the motor as far as it can: the cube root of its share.
        given = if s.burn > 0.0 && ask > 0.02 { ((into / s.burn).cbrt() / ask).min(1.0) } else { 0.0 };
    } else {
        b.fuel = (left / s.tank).clamp(0.0, 1.0);
        if b.fuel > 0.004 || ask < 0.02 && b.fuel > 0.0 { b.st.dead = false; }
    }
    if held {
        if b.st.dead && !b.st.said_dry {
            b.st.said_dry = true; b.st.said_low = true; events.push(Event::Sound(Cue::EngineStop, Some(b.pos), 0.7));
            let t = if s.drive == Drive::Electric { if b.st.depth > 0.5 { "The battery is flat: coming up" } else if given > 0.05 { "The battery is flat: she runs on the panel alone" } else if g.oars > 0.0 { "The battery is flat: out oars" } else { "The battery is flat. Whistle for a tow" } }
                else if b.airborne && s.flies { "Out of fuel: the engine has stopped. Glide her down" } else if g.oars > 0.0 { "Out of fuel: the engine has stopped. Paddle, or whistle for a tow" } else { "Out of fuel: the engine has stopped. Whistle for a tow" };
            events.push(Event::News(t.into(), Tone::Bad));
        } else if !b.st.said_low && b.fuel < LOW && b.fuel > 0.0 {
            b.st.said_low = true; events.push(Event::News(if s.drive == Drive::Electric { "Battery low" } else { "Fuel low" }.into(), Tone::Bad));
        }
    }
    if b.fuel > LOW + 0.05 { b.st.said_low = false; b.st.said_dry = false; }
    given
}

/// Way and wheel on the water, or on a cushion of air: she gathers way along her bow, and what she has sideways dies as her keel bites.
#[allow(clippy::too_many_arguments)]
fn steer(b: &mut Vessel, s: &Spec, g: &Fig, want: f32, wheel: f32, top: f32, dt: f32, sea: &Sea, held: bool) {
    let to = if want >= 0.0 { want * top } else { want * top * g.astern };
    let free = b.airborne && s.floats; let (gather, coast) = if free { (g.air_gather, g.air_coast) } else { (g.gather, g.coast) };
    let mut secs = if want == 0.0 { coast } else if to * b.speed < 0.0 || to.abs() < b.speed.abs() { g.brake } else { gather };
    // Climbing her own bow wave is the slow part of getting on the plane.
    if g.planes && to > b.speed { let x = b.speed / plane_speed(s, g); secs *= 1.0 + 0.8 * smoothstep(0.25, 0.75, x) * (1.0 - smoothstep(0.85, 1.15, x)); }
    if !held && b.moored { secs = secs.min(0.8); }
    b.speed += (to - b.speed) * ease(dt, secs); if want == 0.0 && b.speed.abs() < 0.03 { b.speed = 0.0; }
    // The rudder wants water going past it, and works the other way astern; a fan's vanes are in its own wash.
    let grip = if s.hovers || s.floats { 0.75 + 0.25 * want.abs() } else if s.sails { 0.35 + 0.65 * (b.speed.abs() / 2.5).min(1.0) } else { (0.25 * want.abs()).max(0.08) + 0.75 * (b.speed.abs() / (s.speed * if s.flies { 0.12 } else { 0.35 })).min(1.0) };
    let way = if b.speed < -0.15 && !s.hovers && !s.floats { -1.0 } else { 1.0 };
    let swing = if held && !b.capsized { wheel.clamp(-1.0, 1.0) * g.turn * grip.min(1.0) * way } else { 0.0 };
    b.turn += (swing - b.turn) * ease(dt, g.helm); let d = b.turn * dt; b.yaw += d;
    // Her way is kept as she turns under it: what was ahead is now partly abeam.
    let (sn, c) = d.sin_cos(); (b.speed, b.st.lat) = (b.speed * c + b.st.lat * sn, b.st.lat * c - b.speed * sn);
    // A keel turns some of the slide back into way; a hovercraft has nothing to bite, and loses it.
    let lost = b.st.lat * ease(dt, if b.capsized { 0.8 } else { g.slip }); b.st.lat -= lost;
    if !s.hovers && !s.floats && !b.capsized && b.speed.abs() < to.abs() { b.speed += b.turn.abs().min(1.0) * lost.abs() * 0.35 * b.speed.signum(); }
    // Weed takes her way off; a hovercraft rides over it.
    if held && !s.hovers && !s.floats { b.speed *= (-dt * (1.0 - sea.air.weed) * 1.6).exp(); if sea.air.weed < 0.75 { b.st.warn = "Weed on the hull: she drags"; } }
    let mut v = b.course() + b.st.kick; b.st.kick *= (-dt / 0.45).exp();
    if held || free {
        v += sea.air.wind * g.windage * if s.floats && !free { 0.1 } else if b.capsized { 0.5 } else { 1.0 };
        if !(s.hovers || s.floats) { v += sea.air.current * if b.st.depth > 8.0 { 0.4 } else { 1.0 }; }
    }
    b.pos.x += v.x * dt; b.pos.z += v.y * dt;
    // Ice wears a hull that is not shod for it, the faster the more; but never to nothing.
    if held && sea.air.cold > 0.6 && !sea.fit.ice_hull && !s.hovers && !s.floats && b.st.depth < 1.0 && b.speed.abs() > 4.0 {
        b.st.warn = "Ice about: go slowly, or fit an ice hull"; b.hull = (b.hull - (sea.air.cold - 0.5) * 0.012 * b.charm.harm() * (b.speed.abs() / 10.0).min(2.0) * dt).max(b.hull.min(0.2));
        b.speed *= (-dt * 0.1).exp();
    }
}

/// The sail: what the wind makes of her heading, the boom over, the heel, and the gybe. Gives her throttle and her full speed.
fn sail(b: &mut Vessel, s: &Spec, ask: f32, held: bool, dt: f32, sea: &Sea, events: &mut Events) -> (f32, f32) {
    let w = if b.charm.windless() { 9.0 } else { sea.air.wind.length() };
    if !held || b.capsized { b.st.sail = ""; b.boom -= b.boom * ease(dt, 0.8); b.throttle = 0.0; b.st.over = 0.0; return (0.0, s.speed); }
    let from = if w > 0.01 { (-sea.air.wind.y).atan2(-sea.air.wind.x) } else { b.yaw }; let (share, name, boom) = point_of_sail(b.yaw, if b.charm.windless() { b.yaw + 2.4 } else { from });
    // W hauls the sheet in, hands off she is trimmed easy, S spills the wind.
    let sheet = if ask < -0.05 { 0.0 } else if ask > 0.05 { 1.0 } else { 0.8 }; let blow = 1.0 - (-w / 5.5).exp(); let irons = name == "In irons";
    b.st.sail = if sheet == 0.0 { "Wind spilled" } else { name }; b.throttle = share * blow * sheet;
    let to = if sheet == 0.0 { boom * 1.2 } else if irons { boom + 0.25 * (sea.water.t * 9.0).sin() } else { boom * if sheet < 1.0 { 1.1 } else { 1.0 } };
    let before = b.boom; b.boom += (to - b.boom) * ease(dt, 0.35);
    if before * b.boom < 0.0 && !irons {
        // Over it goes. From astern in a fresh wind it slams, and can take her with it.
        let hard = (w / 14.0).min(1.0) * (to.abs() / 1.4); events.push(Event::Sound(Cue::SailFlap, Some(b.pos), (0.3 + 0.7 * hard).min(1.0)));
        if to.abs() > 0.9 && w > 9.0 { b.st.tipping += (w - 9.0) * 0.05; }
    }
    if (irons || sheet == 0.0) && b.st.flap <= 0.0 && w > 2.0 { b.st.flap = 1.6; events.push(Event::Sound(Cue::SailFlap, Some(b.pos), (w / 20.0).min(0.6))); }
    if irons { b.st.warn = "Head to wind: turn her off it and she sails"; }
    // How hard she is pressed: how she heels, and over 1 for long, over she goes.
    b.st.over = boom.signum() * share * sheet * (w / 15.0).powi(2) * (-0.5 * (boom.abs() - 1.0).max(0.0)).exp();
    (share * sheet, s.speed * blow)
}

/// Riding the sea: heave, pitch and roll, and off a crest at speed.
#[allow(clippy::too_many_arguments)]
fn afloat(b: &mut Vessel, s: &Spec, g: &Fig, dt: f32, sea: &Sea, was: Vec3, was_yaw: f32, events: &mut Events) {
    b.st.depth = 0.0; b.st.clear = 0.0;
    if s.hovers { cushion(b, g, dt, sea, was, was_yaw, events); }
    let (h, pitch, roll) = rest(b, g, sea, if s.hovers { 0.05 } else { g.draft });
    let share = b.speed / plane_speed(s, g).max(1.0);
    // The trim she runs at: nose up over the hump of her bow wave, then down onto the step, a little lifted.
    let (trim, rise) = if g.planes { (0.13 * smoothstep(0.2, 0.8, share) - 0.085 * smoothstep(0.85, 1.4, share), smoothstep(0.6, 1.3, share) * if s.flies { 0.22 } else { 0.16 }) } else { (0.02 * b.speed / s.speed, 0.0) };
    let from = b.pos.y; let (y, vy) = spring(b.pos.y, b.st.vy, h + rise, 2.2 / g.ride, dt);
    // Faster over a crest than the sea falls away from under her, a light hull flies, and comes down with a smack.
    let fall = b.pos.y + b.st.vy * dt - 4.9 * dt * dt; let light = g.half < 4.5 && !s.hovers && !s.sails && !b.capsized;
    if light && b.speed > 0.5 * s.speed && fall > y + 0.02 && b.pos.y >= h - 0.15 && b.pos.y < h + 2.5 {
        b.st.vy = (b.st.vy - 9.8 * dt).min(4.0); b.pos.y = fall; b.st.air += dt; b.pitch += ((b.st.vy * 0.05).clamp(-0.3, 0.3) - b.pitch) * ease(dt, 0.4);
    } else {
        if b.st.air > 0.3 {
            let k = b.st.air.min(1.5); events.push(Event::Splash(b.pos, (0.4 + 0.4 * k).min(1.0))); events.push(Event::Sound(Cue::Bump, Some(b.pos), (0.3 * k + 0.2).min(0.8))); events.push(Event::Shake((0.25 * k).min(0.5)));
            // Down from a long flight with the helm hard over, she catches a chine.
            if b.st.air > 0.7 && b.turn.abs() > 0.55 * g.turn { b.st.tipping += 0.8; }
        }
        b.st.air = 0.0; b.pos.y = y; b.st.vy = vy.clamp(-12.0, 6.0); b.pitch += (pitch + trim - b.pitch) * ease(dt, g.ride);
    }
    // Never far off it, and never snapped to it: over a drop she falls.
    b.pos.y = b.pos.y.max(h - 1.5 - g.draft); b.pos.y = b.pos.y.min(h + 3.0); b.pos.y = b.pos.y.clamp(from - 14.0 * dt, from + 14.0 * dt);
    let lean = g.lean * (b.turn / g.turn) * (b.speed.abs() / s.speed).min(1.0) + if s.sails { (b.st.over * 0.55).clamp(-0.5, 0.5) } else { 0.0 };
    let tip = if b.st.tipping > 0.0 { 0.5 * b.st.tipping.min(1.0) * if s.sails { b.st.over.signum() } else if b.turn < 0.0 { 1.0 } else { -1.0 } } else { 0.0 };
    if b.capsized { let to = if b.roll < 0.0 { -PI } else { PI }; b.roll += (to - b.roll) * ease(dt, 0.7); b.pitch *= 1.0 - ease(dt, 0.5); }
    else { let to = roll * if s.sails { 0.7 } else { 0.85 } + lean + tip; b.roll += (to - b.roll) * ease(dt, if b.roll.abs() > 1.0 { 0.5 } else { g.ride * 1.1 }); }
}

/// What takes a hull over, and what brings her back: a hard turn at speed in a big sea, or too much wind in the sail.
fn over(b: &mut Vessel, s: &Spec, g: &Fig, dt: f32, sea: &Sea, held: bool, events: &mut Events) {
    if b.capsized {
        b.st.upset += dt; b.speed *= (-dt * 0.8).exp(); b.st.tipping = 0.0;
        // After a while she comes back up of herself.
        if b.st.upset > 14.0 { b.capsized = false; b.st.upset = 0.0; if held { events.push(Event::News("She has come back up".into(), Tone::Good)); } }
        return;
    }
    b.st.upset = 0.0;
    if s.floats || s.dives || !held { b.st.tipping = 0.0; return; }
    let strain = if s.sails { b.st.over.abs() } else { (b.turn.abs() / g.turn) * (b.speed.abs() / s.speed) * sea.water.calm.clamp(0.0, 8.0) * 2.0 / g.steady };
    let rate = if strain > 1.0 { ((strain - 1.0) * 1.1).min(0.8) } else { -0.8 };
    b.st.tipping = (b.st.tipping + rate * dt).max(0.0);
    if b.st.tipping > 0.3 { b.st.warn = if s.sails { "She is pressed: ease the sheet, or turn downwind" } else { "She is going over: ease the helm" }; }
    if b.st.tipping > 1.0 {
        b.capsized = true; b.st.tipping = 0.0; b.throttle = 0.0; b.st.air = 0.0; let side = if s.sails { b.st.over } else { -b.turn }; b.roll = b.roll.abs().max(0.3) * if side < 0.0 { -1.0 } else { 1.0 };
        events.push(Event::Splash(b.pos, 1.0)); events.push(Event::Sound(Cue::Splash, Some(b.pos), 1.0)); events.push(Event::Shake(0.6)); events.push(Event::News("Over she goes".into(), Tone::Bad));
    }
}

/// Land stops a hull: run up onto a beach she grinds to a stop, and put at a shore she cannot run up she slides off along it.
fn shore(b: &mut Vessel, g: &Fig, land: &Land, was: Vec2, was_yaw: f32, dt: f32, events: &mut Events) {
    let (now, at) = touch(land, g, flat(b.pos), b.yaw); b.st.aground = now > 0.0;
    // (ENCHANT) Featherweight: she floats in half the water, so a shoal that would hold her lets her over.
    if b.charm.draught() < 1.0 && now < g.draft * (1.0 - b.charm.draught()) { b.st.aground = false; return; }
    if now < -0.5 { return; }
    let mut n = flat(land.normal(at.x, at.y)); let steep = n.length();
    // The bottom drags at her over the last of it.
    if b.course().dot(n) < 0.0 { let k = (-dt * 3.0 * ((now + 0.5) / 0.5).clamp(0.0, 1.0)).exp(); b.speed *= k; b.st.lat *= k; }
    if now <= 0.0 { return; }
    n = if steep > 1e-3 { n / steep } else { (was - flat(b.pos)).normalize_or_zero() };
    let before = touch(land, g, was, was_yaw).0.max(0.0);
    if now > before + 1e-4 {
        // Not further in: along it if she can, and if not, where she was. She may still swing, if that takes no more bottom.
        let mv = flat(b.pos) - was; let slid = was + mv + n * (-mv.dot(n)).max(0.0); let most = before + 0.002;
        let (p, yaw) = if touch(land, g, slid, b.yaw).0 <= most { (slid, b.yaw) } else if touch(land, g, was, b.yaw).0 <= most { (was, b.yaw) } else if touch(land, g, slid, was_yaw).0 <= most { (slid, was_yaw) } else { (was, was_yaw) };
        if yaw != b.yaw { b.yaw = yaw; b.turn *= -0.2; }
        b.pos.x = p.x; b.pos.z = p.y;
        // Sand only stops her; rock and a steep shore hurt.
        let hit = b.check(n); b.knock(if steep < 0.35 { hit * 0.45 } else { hit }, events);
    }
    // And let lie, or put astern, she works herself free.
    if now > 0.02 { b.pos.x += n.x * 0.35 * dt; b.pos.z += n.y * 0.35 * dt; }
    if b.st.warn.is_empty() && b.speed.abs() < 1.0 { b.st.warn = "Aground: back her off"; }
}

/// A hovercraft over land: slowed by a slope, quickened down one, and turned along a cliff.
fn cushion(b: &mut Vessel, g: &Fig, dt: f32, sea: &Sea, was: Vec3, was_yaw: f32, events: &mut Events) {
    let top = |p: Vec2| bed(sea.land, p.x, p.y).max(0.0); let (from, to) = (flat(was), flat(b.pos)); let mv = to - from; let len = mv.length();
    let dir = if len > 1e-4 { mv / len } else { bow(b.yaw).0 }; let reach = g.half * 0.9; let base = top(from);
    let climb = |p: Vec2| (top(p + dir * reach) - base - 0.5) / reach;
    let wall = |p: Vec2| climb(p) > 0.9 || top(p) - base > 1.6 * len + 0.02;
    if wall(to) && len > 0.0 {
        let lead = to + dir * reach; let n = flat(sea.land.normal(lead.x, lead.y)).normalize_or_zero(); let slid = from + mv + n * (-mv.dot(n)).max(0.0);
        let hit = b.check(n); if !wall(slid) { b.pos.x = slid.x; b.pos.z = slid.y; } else { b.pos.x = from.x; b.pos.z = from.y; b.yaw = was_yaw; b.speed *= 0.6; b.st.lat *= 0.6; b.st.kick = n * 1.5; }
        b.knock(hit * 0.7, events);
    } else if top(to) > 0.05 {
        let n = flat(sea.land.normal(to.x, to.y)); let v = b.course() + n * 4.5 * dt; b.set_course(v * (-dt * 0.12).exp());
    }
}

/// The sub: down while down is held and up while up is, on her battery, as deep as her hull bears.
#[allow(clippy::too_many_arguments)]
fn dive(b: &mut Vessel, s: &Spec, g: &Fig, lift: f32, held: bool, dt: f32, sea: &Sea, events: &mut Events) {
    let sunk = b.st.depth > 0.5; let (h, pitch, roll) = if sunk { (sea.water.height(b.pos.x, b.pos.z), 0.0, 0.0) } else { rest(b, g, sea, g.draft) };
    let depth = (h - b.pos.y).max(0.0); let bears = s.holds as f32 * b.charm.depth() * if sea.fit.deep_hull { DEEP } else { 1.0 };
    let blown = held && b.st.dead || b.hull <= 0.02;
    if !sunk && (lift >= 0.0 || blown) {
        (b.pos.y, b.st.vy) = spring(b.pos.y, b.st.vy, h, 2.2 / g.ride, dt); b.st.depth = 0.0; b.st.clear = 0.0;
        b.pitch += (pitch - b.pitch) * ease(dt, g.ride); b.roll += (roll * 0.8 - b.roll) * ease(dt, g.ride); return;
    }
    let want = if blown { 3.2 } else { lift * 2.5 };
    b.st.vy += (want - b.st.vy) * ease(dt, 0.6); b.pos.y += b.st.vy * dt;
    // The bottom, and a cave's walls and roof: pushed off them, bow, middle and stern.
    let f = ahead(b.yaw); let mut hit = 0.0f32;
    for k in [0.65, 0.0, -0.65] {
        let p = b.pos + f * (g.half * k) + Vec3::Y * 0.4; let o = sea.land.push(p, 1.3); let l = o.length();
        if l > 1e-4 && l.is_finite() {
            let n = o / l; b.pos += n * l.min((3.0 + b.speed.abs() * 1.5) * dt + 0.02); let side = flat(n); let m = side.length();
            if m > 0.2 { hit = hit.max(b.check(side / m) * m); }
            if b.st.vy * n.y < 0.0 { hit = hit.max(b.st.vy.abs() * 0.4); b.st.vy = 0.0; }
        }
    }
    b.knock(hit, events);
    // Up through the surface she settles on it: let down to it, not snapped.
    if b.pos.y > h { b.pos.y = h.max(b.pos.y - 5.0 * dt); b.st.vy = b.st.vy.min(0.0); }
    let now = (h - b.pos.y).max(0.0); b.st.clear = 0.0;
    b.st.depth = if now <= 0.5 { 0.0 } else { now };
    if !sunk && now > 0.5 { events.push(Event::Sound(Cue::Dive, Some(b.pos), 0.8)); } else if sunk && now <= 0.5 { events.push(Event::Sound(Cue::Surface, Some(b.pos), 0.8)); events.push(Event::Splash(b.pos, 0.4)); }
    // Nose down as she dives and up as she climbs; and less of the swell the deeper she is.
    let still = (-now / 3.0).exp(); let to = (b.st.vy * 0.12).clamp(-0.35, 0.35) * (0.4 + 0.6 * (b.speed.abs() / 4.0).min(1.0)) + pitch * still;
    b.pitch += (to - b.pitch) * ease(dt, 0.5); b.roll += (roll * still + 0.12 * b.turn / g.turn * (b.speed / s.speed) - b.roll) * ease(dt, 0.5);
    // Past what she bears she groans, then gives. `depth` is the moment before: a deep drop in one step is still a drop.
    let at = now.max(depth.min(now + 1.0));
    if at > bears {
        let past = (at - bears) / bears; b.hull = (b.hull - (0.03 + 0.3 * past).min(0.3) * dt).max(0.0); b.st.warn = "Too deep: her hull is giving. Come up";
        if b.st.crack <= 0.0 { b.st.crack = (1.6 - 2.0 * past).max(0.5); events.push(Event::Sound(Cue::Crack, Some(b.pos), (0.4 + past).min(1.0))); if held { events.push(Event::Shake((0.15 + past * 0.5).min(0.6))); } }
        if b.hull <= 0.02 && !blown { events.push(Event::News("The hull gives: the tanks are blown, and up she comes".into(), Tone::Bad)); }
    } else if blown { b.st.warn = "Coming up"; } else if at > bears * 0.85 { b.st.warn = "Near as deep as her hull bears"; }
}

/// An airship rises on its gas and valves it down, at any speed or none, settles on the water or on open ground, and goes with the wind.
#[allow(clippy::too_many_arguments)]
fn airship(b: &mut Vessel, s: &Spec, g: &Fig, lift: f32, held: bool, dt: f32, sea: &Sea, events: &mut Events) {
    let (h, pitch, roll) = rest(b, g, sea, 0.05); let up = b.airborne;
    if !up && lift <= 0.0 {
        (b.pos.y, b.st.vy) = spring(b.pos.y, b.st.vy, h, 2.2 / g.ride, dt); b.st.clear = 0.0; b.pitch += (pitch * 0.6 - b.pitch) * ease(dt, g.ride); b.roll += (roll * 0.4 - b.roll) * ease(dt, g.ride);
        // Dragged on her gondola over the ground she soon stops.
        if sea.land.height(b.pos.x, b.pos.z) > h - 0.3 { let k = (-dt * 2.0).exp(); b.speed *= k; b.st.lat *= k; } return;
    }
    let want = if held { lift } else { -0.5 }; let high = (b.pos.y - h).max(0.0);
    // High up, where there is nothing to hit, she is let rise and sink faster; near the ground she is checked.
    let mut to = want * g.climb * b.charm.climb() * (1.0 + high / 120.0).min(2.5); if to < 0.0 { to = to.max(-(0.6 + high * 0.5)); } to = to.min((s.ceiling - b.pos.y).max(-5.0) * 0.5);
    b.st.vy += (to - b.st.vy) * ease(dt, 0.5 + 0.5 * g.weight); if !up { b.st.vy = b.st.vy.max(1.0); }
    b.pos.y += b.st.vy * dt;
    // Her envelope reaches far past the gondola: high ground under either end lifts her over it, and a cliff stops her.
    let (f, _) = bow(b.yaw); let c = flat(b.pos); let l = s.length * 0.45; let (fore, aft) = (c + f * l, c - f * l);
    let need = (sea.land.height(fore.x, fore.y).max(sea.land.height(aft.x, aft.y)) + 2.0).max(h);
    if b.pos.y < need && need > 2.0 {
        b.pos.y += (need - b.pos.y).min(7.0 * dt); b.st.vy = b.st.vy.max(0.0);
        for (p, way) in [(fore, 1.0f32), (aft, -1.0)] { if sea.land.height(p.x, p.y) > b.pos.y + 1.0 && b.speed * way > 0.0 { let back = b.speed * dt; b.pos.x -= f.x * back; b.pos.z -= f.y * back; let hit = b.speed.abs(); b.speed *= 0.5; b.knock(hit * 0.4, events); } }
    }
    let clear = b.pos.y - h; b.st.clear = clear.max(0.0);
    if !up && clear > 0.05 { b.airborne = true; events.push(Event::Flew); events.push(Event::News("Up ship".into(), Tone::Good)); }
    else if up && clear <= 0.02 && b.st.vy <= 0.0 {
        b.airborne = false; b.pos.y = h; b.st.vy = 0.0; b.st.clear = 0.0; events.push(Event::Sound(Cue::Bump, Some(b.pos), 0.2));
        if held { events.push(Event::News(if sea.land.height(b.pos.x, b.pos.z) > 0.0 { "Settled on the ground" } else { "Settled on the water" }.into(), Tone::Plain)); }
    }
    if held && s.ceiling - b.pos.y < 8.0 { b.st.warn = "As high as she goes"; }
    b.pitch += (b.st.vy / g.climb * 0.07 - b.pitch) * ease(dt, 1.2); b.roll += ((b.turn * 0.15).clamp(-0.08, 0.08) - b.roll) * ease(dt, 1.2);
}

/// Off the water, with her flying speed on and climb held.
fn unstick(b: &mut Vessel, s: &Spec, g: &Fig, lift: f32, events: &mut Events) {
    if lift <= 0.0 || b.st.aground { return; }
    let share = b.speed * b.charm.lift() / (s.speed * g.lift);
    if share < 1.0 { if share > 0.3 && b.st.warn.is_empty() { b.st.warn = "More speed, and she lifts"; } return; }
    b.airborne = true; b.st.tipping = 0.0; b.st.stall = false; b.st.air = 0.0; b.st.vy = b.st.vy.clamp(1.5, 3.0); b.st.lat = 0.0; b.st.kick = Vec2::ZERO; b.pitch = b.pitch.clamp(0.05, 0.2); b.roll = b.roll.clamp(-0.3, 0.3); b.pos.y += 0.1;
    events.push(Event::Flew); events.push(Event::Splash(b.pos, 0.8)); events.push(Event::Sound(Cue::Splash, Some(b.pos), 0.5)); events.push(Event::News(if g.cushion { "On the cushion" } else { "Airborne" }.into(), Tone::Good));
}

/// The highest of the land under a craft's nose, middle and tail, and just ahead; and the sea under her.
fn under(b: &Vessel, s: &Spec, g: &Fig, sea: &Sea) -> (f32, f32) {
    let (f, _) = bow(b.yaw); let c = flat(b.pos); let mut land = f32::MIN; let on = b.speed.max(0.0);
    for k in [g.half, 0.0, -g.half, g.half + on * 0.5, g.half + on * 1.1] { let p = c + f * k; land = land.max(sea.land.height(p.x, p.y)); }
    let mut sum = 0.0; let l = s.length * 0.35; for k in [l, 0.0, -l] { let p = c + f * k; sum += sea.water.height(p.x, p.y); }
    (land, sum / 3.0)
}
/// Keeps a flying craft over the land: lifted over what rises, and turned along a cliff too steep to rise over.
fn over_land(b: &mut Vessel, g: &Fig, land: f32, room: f32, dt: f32, sea: &Sea, events: &mut Events) {
    if land < -0.5 { return; }
    let need = land + g.draft + room; let (f, _) = bow(b.yaw);
    if b.pos.y < need { b.pos.y += (need - b.pos.y).min((8.0 + b.speed.abs() * 0.7) * dt); b.st.vy = b.st.vy.max(0.0); b.pitch += 0.6 * dt * (0.35 - b.pitch).max(0.0); if b.st.warn.is_empty() { b.st.warn = "Land: pull up"; } }
    let nose = flat(b.pos) + f * g.half; let wall = sea.land.height(nose.x, nose.y);
    if wall > b.pos.y - g.draft * 0.5 {
        let n = flat(sea.land.normal(nose.x, nose.y)).normalize_or_zero(); let n = if n == Vec2::ZERO { -f } else { n };
        let hit = b.speed * (-f.dot(n)).max(0.0); let back = hit * dt; b.pos.x += n.x * back; b.pos.z += n.y * back; b.pos.y += 14.0 * dt;
        let t = vec2(-n.y, n.x); let t = if t.dot(f) < 0.0 { -t } else { t }; b.yaw += wrap(t.y.atan2(t.x) - b.yaw) * ease(dt, 0.5);
        if hit > 8.0 { if b.st.bumped <= 0.0 { b.hull = (b.hull - (hit * 0.004).min(0.3)).max(0.0); } b.knock(hit * 0.3 + 3.0, events); b.speed *= (-dt * 1.2).exp(); }
    }
}

/// Flying, forgivingly: climb and dive pitch her, the wheel banks her and the bank turns her. Let go, she levels herself.
/// Too slow she settles into a glide that keeps her speed, and slower still her nose drops until she has it back.
#[allow(clippy::too_many_arguments)]
fn fly(b: &mut Vessel, s: &Spec, g: &Fig, want: f32, wheel: f32, stick: f32, dt: f32, sea: &Sea, events: &mut Events) {
    let lifts = s.speed * g.lift / b.charm.lift(); let share = (b.speed / lifts).max(0.0); let say = (0.35 + 0.65 * share).min(1.0);
    let to = want * s.speed * if b.hull < 0.3 { 0.8 } else { 1.0 }; b.speed += (to - b.speed) * ease(dt, if want == 0.0 { g.air_coast } else if to < b.speed { g.air_coast * 0.5 } else { g.air_gather });
    let (land, sea_y) = under(b, s, g, sea); let high = b.pos.y - sea_y.max(land); let v = b.speed.max(1.0);
    // ── Nose ── How steeply she may climb is her speed's to say, and how steeply dive, the room under her.
    let most = if share < 1.0 { 0.0 } else { (0.2 + 0.5 * (share - 1.0)).min((g.climb * 1.6 / v).clamp(0.1, 0.75).asin()) }.min(((s.ceiling - b.pos.y) / (v * 2.0)).clamp(-0.3, 1.0));
    let least = -((2.2 + high.max(0.0) * 0.55) / v.max(10.0)).clamp(0.02, 0.6); b.st.stall = share < STALL;
    let rate = 0.95 / g.weight.sqrt() * say * dt;
    b.pitch = if b.st.stall && stick > 0.0 { toward(b.pitch, GLIDE - 0.16, 0.7 * dt) }
        else if stick > 0.0 { toward(b.pitch, most, if b.pitch > most { 0.4 * dt } else { rate }) }
        else if stick < 0.0 { toward(b.pitch, least, rate) }
        else { toward(b.pitch, if share < 1.0 { GLIDE } else { most.min(0.0) }, 0.6 * dt) };
    // Let down near the water she flares, her nose eased up to settle onto it.
    if b.pitch < least { b.pitch = toward(b.pitch, least, 1.2 * dt); }
    // ── Wings ──
    b.roll += (wheel * g.bank * say - b.roll) * ease(dt, if wheel.abs() > 0.05 { 0.38 } else { 0.55 } * g.weight);
    if high < 4.0 { b.roll = b.roll.clamp(-0.45, 0.45); }
    let spin = b.roll.sin() * 0.8 / g.weight.sqrt() * share.min(1.0) * b.pitch.cos(); b.turn += (spin - b.turn) * ease(dt, 0.25); b.yaw += b.turn * dt;
    // Climbing costs speed and diving gives it; gliding, height is traded to hold her near flying speed.
    b.speed -= b.pitch.sin() * 6.0 * dt; if share < 0.95 && b.pitch < 0.0 { b.speed += lifts * (0.95 - share) * (2.2 * (b.pitch / GLIDE).min(1.5) * dt).min(1.0); }
    b.speed = b.speed.clamp(0.0, s.speed * 1.25);
    let sink = if share >= 1.0 { 0.0 } else { let k = ((1.0 - share) / (1.0 - STALL)).min(1.0); g.sink * (k * k + (2.0 * (STALL - share) / STALL).max(0.0)) };
    b.st.vy += (b.speed * b.pitch.sin() - sink - b.st.vy) * ease(dt, 0.22); b.pos.y += b.st.vy * dt;
    let v = bow(b.yaw).0 * b.speed * b.pitch.cos() + sea.air.wind * 0.1; b.pos.x += v.x * dt; b.pos.z += v.y * dt;
    over_land(b, g, land, 4.0, dt, sea, events);
    b.st.clear = (b.pos.y - sea_y.max(sea.land.height(b.pos.x, b.pos.z))).max(0.0); b.st.lat = 0.0;
    if b.st.stall { b.st.warn = "Stalling: let her nose down, and more throttle"; } else if b.st.warn.is_empty() && s.ceiling - b.pos.y < 15.0 { b.st.warn = "As high as she goes"; }
    if b.pos.y > sea_y || land > -g.draft { return; }
    // ── The water again ── kissed on, put down firmly, skipped off it, or dug in.
    let (down, bank) = (-b.st.vy, b.roll.abs()); b.pos.y = sea_y;
    let (kind, keep, said, tone) = if bank > 0.8 || down > 9.0 { (3, 0.35, "Dug in, far too fast", Tone::Bad) } else if down > 5.0 { (2, 0.82, "Bounced: down too hard", Tone::Plain) } else if down > 2.8 || bank > 0.3 { (1, 0.9, "Down on the water: a firm one", Tone::Plain) } else { (0, 0.97, "Down on the water", Tone::Good) };
    b.speed *= keep; let size = (0.25 + 0.08 * down + 0.2 * (share - 0.8).max(0.0)).clamp(0.2, 1.0);
    events.push(Event::Splash(b.pos, size)); events.push(Event::Sound(Cue::Splash, Some(b.pos), size)); events.push(Event::Shake((0.06 * down).clamp(0.0, 0.6))); events.push(Event::News(said.into(), tone));
    if kind == 3 { b.hull = (b.hull - 0.3).max(0.0); events.push(Event::Sound(Cue::Hull, Some(b.pos), 1.0)); }
    if kind == 2 { b.st.vy = 1.8; b.pitch = 0.08; b.pos.y += 0.1; } else { b.airborne = false; b.st.stall = false; b.st.vy = (b.st.vy * 0.4).max(-2.0); b.st.clear = 0.0; }
}

/// The ekranoplan on her cushion: a few metres over whatever is under her, and as wide in the turn as a ship.
#[allow(clippy::too_many_arguments)]
fn skim(b: &mut Vessel, s: &Spec, g: &Fig, want: f32, lift: f32, dt: f32, sea: &Sea, events: &mut Events) {
    let share = b.speed / (s.speed * g.lift); let to = want * s.speed * if b.hull < 0.3 { 0.8 } else { 1.0 };
    b.speed += (to - b.speed) * ease(dt, if want == 0.0 { g.air_coast } else if to < b.speed { g.air_coast * 0.5 } else { g.air_gather });
    b.turn += (b.rudder * g.turn - b.turn) * ease(dt, g.helm); b.yaw += b.turn * dt;
    let v = bow(b.yaw).0 * b.speed; b.pos.x += v.x * dt; b.pos.z += v.y * dt;
    let (land, sea_y) = under(b, s, g, sea); let floor = sea_y.max(land); let high = b.pos.y - floor; let flying = share >= 0.97;
    // Her cushion carries her over the swell: it rides up under her, and lets her down again.
    let mut vy = if !flying { -g.sink } else if lift != 0.0 { lift * g.climb } else if high < 2.0 { 0.8 } else { 0.0 };
    let above = high - s.ceiling; if above > -1.0 { vy = vy.min(-above * 1.5).max(-8.0); }
    if flying && lift >= 0.0 && high < 1.2 { vy = vy.max((1.2 - high) * 3.0); }
    b.st.vy += (vy - b.st.vy) * ease(dt, 0.35); b.pos.y += b.st.vy * dt;
    over_land(b, g, land, 1.5, dt, sea, events);
    b.st.clear = (b.pos.y - floor).max(0.0); b.st.lat = 0.0;
    b.pitch += ((b.st.vy * 0.02).clamp(-0.06, 0.06) + 0.02 - b.pitch) * ease(dt, 0.9); b.roll += (b.rudder * g.bank - b.roll) * ease(dt, 0.9);
    if share < 1.1 && want > 0.0 && b.st.warn.is_empty() { b.st.warn = "More speed, or the cushion lets her down"; }
    if b.pos.y > sea_y + 0.05 || land > -g.draft { return; }
    b.pos.y = sea_y; b.airborne = false; b.speed *= 0.95; b.st.clear = 0.0; b.st.vy = 0.0;
    events.push(Event::Splash(b.pos, 0.9)); events.push(Event::Sound(Cue::Splash, Some(b.pos), 0.9)); events.push(Event::Shake(0.25)); events.push(Event::News("Down on the water".into(), Tone::Good));
}
