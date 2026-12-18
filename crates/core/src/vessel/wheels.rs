//! What goes on wheels: the land rover, the quad bike and the truck. Four wheels each follow the ground (or a deck), the
//! body rides on them on its springs, the engine pulls against the slope and the surface, tyres hold until they cannot,
//! and thrown about badly she goes over. In water she wades to the axle, then stalls and floats.
use super::{CRUISE, QUAY, Sea, Vessel, fig, motion::{bow, flat, motor, spring, toward}, spec};
use crate::{event::*, ids::VesselId, input::Input, land::Ground, math::*};
use glam::{Vec2, Vec3, vec3};

const G: f32 = 9.81;
/// How a wagon is hung and pulled. Metres, seconds, radians.
pub struct Car {
    /// Between her axles, between her wheels across, a wheel's radius, and how far a wheel moves up or down from rest.
    pub base: f32, pub track: f32, pub r: f32, pub travel: f32,
    /// What her engine pulls at a stand, m/s²; her brakes; how high her weight sits; her front wheels hard over.
    pub pull: f32, pub brake: f32, pub high: f32, pub lock: f32,
    /// How deep she wades before the engine drowns.
    pub wade: f32,
}
static CARS: [Car; 3] = [
    Car { base: 2.6, track: 1.56, r: 0.42, travel: 0.2, pull: 5.6, brake: 8.5, high: 0.72, lock: 0.6, wade: 0.75 },
    Car { base: 1.3, track: 0.96, r: 0.3, travel: 0.14, pull: 5.2, brake: 8.0, high: 0.44, lock: 0.65, wade: 0.5 },
    Car { base: 4.2, track: 2.0, r: 0.55, travel: 0.22, pull: 4.7, brake: 6.5, high: 1.05, lock: 0.5, wade: 1.0 },
];
pub const fn car(id: VesselId) -> &'static Car { &CARS[match id { VesselId::Quad => 1, VesselId::Truck => 2, _ => 0 }] }
/// Each wheel's place against her middle, in halves of her wheelbase and track: front right, front left, rear right, rear left.
pub const WHEELS: [(f32, f32); 4] = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)];

/// What is under a point: how high, how it moves, and whether it is a deck.
pub(super) fn ground(sea: &Sea, p: Vec2, y: f32) -> (f32, Vec3, bool) {
    let top = sea.land.height(p.x, p.y);
    // Dug into, or under an overhang, the floor is what is under her and not the top of the hill.
    let h = if top > y + 1.5 { sea.land.floor_under(vec3(p.x, y + 1.2, p.y), 8.0).unwrap_or(top) } else { top };
    match (sea.decks)(vec3(p.x, y + 1.0, p.y), 3.5) { Some(f) if f.y.is_finite() && f.y > h => (f.y, f.vel, true), _ => (h, Vec3::ZERO, false) }
}
/// How the ground holds a tyre, how it drags at it, and how rough it is.
fn surface(g: Ground) -> (f32, f32, f32, u8) {
    match g {
        Ground::Sand => (0.66, 1.5, 0.25, 1), Ground::Snow => (0.5, 1.3, 0.2, 3), Ground::Mud | Ground::Clay => (0.6, 1.2, 0.35, 2), Ground::Grass | Ground::Soil => (1.0, 0.35, 0.3, 2),
        Ground::Ice => (0.22, 0.12, 0.1, 3), _ => (0.9, 0.55, 1.0, 4),
    }
}
/// What the helm says of her.
pub(super) fn says(b: &Vessel) -> &'static str {
    if b.capsized { "Rolled over" } else if b.st.sunk > 0.3 { "Flooded" } else if b.st.dead { "Out of fuel" } else if b.st.air > 0.25 { "In the air" }
    else if b.throttle.abs() < 0.03 { if b.speed.abs() > 0.6 { "Coasting" } else { "Stopped" } } else if b.throttle < 0.0 { "Reverse" } else if b.throttle > 0.8 { "Flat out" } else { "Ahead" }
}

/// Puts a wagon where it can stand: on a deck beside where it was asked for, if there is one big enough, or on the nearest shore.
pub(super) fn place(all: &mut [Vessel], n: usize, sea: &Sea, events: &mut Events) {
    let (id, at, yaw) = { let b = &all[n]; (b.id, flat(b.pos), b.yaw) }; let (g, s) = (fig(id), spec(id));
    let clear = |p: Vec2| all.iter().enumerate().all(|(m, o)| m == n || flat(o.pos).distance(p) > g.half + fig(o.id).half.min(4.0) + 0.5);
    let spots = |p: Vec2, yaw: f32| { let (f, r) = bow(yaw); let (l, w) = (g.half + 0.35, g.hw + 0.35); [p, p + f * l + r * w, p + f * l - r * w, p - f * l + r * w, p - f * l - r * w] };
    let mut found: Option<(Vec2, f32, f32, bool)> = None;
    // A deck first: every corner on it, and level.
    'deck: for ring in 0..9 { for k in 0..if ring == 0 { 1 } else { 12 } { for turn in [0.0, PI * 0.5] {
        let p = at + bow(k as f32 * TAU / 12.0).0 * ring as f32 * 2.5; let hs = spots(p, yaw + turn).map(|q| (sea.decks)(vec3(q.x, 2.6, q.y), 4.2).map(|f| f.y));
        if let Some(y) = hs[0] && hs.iter().all(|h| h.is_some_and(|h| (h - y).abs() < 0.12)) && clear(p) { found = Some((p, y, yaw + turn, true)); break 'deck; }
    } } }
    // Then the land, ring by ring: dry, and near enough level.
    let (mut ring, mut tries) = (0.0f32, 0);
    'land: while found.is_none() && ring < 3000.0 && tries < 6000 {
        for k in 0..if ring == 0.0 { 1 } else { 16 } {
            tries += 1; let p = at + bow(k as f32 * TAU / 16.0 + 0.2).0 * ring; let h = sea.land.height(p.x, p.y);
            if !(0.7..80.0).contains(&h) || sea.land.normal(p.x, p.y).y < 0.95 || !clear(p) { continue; }
            if spots(p, yaw).iter().any(|q| (sea.land.height(q.x, q.y) - h).abs() > 0.45) || sea.land.posts(vec3(p.x, h, p.y), g.half + 1.0).iter().any(|k| k.1 > 0.0) { continue; }
            found = Some((p, h, yaw, false)); break 'land;
        }
        ring += 2.5 + ring * 0.1;
    }
    let b = &mut all[n]; b.st.place = false; b.st.still = false; b.speed = 0.0; b.st.lat = 0.0; b.st.kick = Vec2::ZERO; b.st.vy = 0.0; b.vel = Vec3::ZERO; b.st.sunk = 0.0; b.pitch = 0.0; b.roll = 0.0; b.airborne = false; b.st.ground = None;
    let name = s.name;
    match found {
        Some((p, y, yaw, deck)) => {
            b.pos = vec3(p.x, y, p.y); b.yaw = wrap(yaw); let far = p.distance(at);
            events.push(Event::News(if deck { format!("The {} is on your deck", name.to_lowercase()) } else if far < 30.0 { format!("The {} is ashore beside you", name.to_lowercase()) } else { format!("The {} is ashore, {:.0} m to the {}", name.to_lowercase(), far, compass(p - at)) }, Tone::Good));
        }
        None => events.push(Event::News(format!("No land near: the {} floats here until there is", name.to_lowercase()), Tone::Bad)),
    }
}
fn compass(d: Vec2) -> &'static str { ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"][((d.x.atan2(-d.y).to_degrees().rem_euclid(360.0) / 45.0).round() as usize) % 8] }

pub(super) fn step(b: &mut Vessel, dt: f32, input: Option<&Input>, sea: &Sea, events: &mut Events) {
    let (s, g, c) = (spec(b.id), fig(b.id), car(b.id)); let (was, was_yaw) = (b.pos, b.yaw); let held = input.is_some();
    b.st.bumped = (b.st.bumped - dt).max(0.0); b.st.warn = ""; b.airborne = false; b.st.depth = 0.0; b.st.clear = 0.0;
    if held { b.moored = false; b.st.still = false; }
    if b.st.kick.length_squared() > 1e-4 { b.st.still = false; }
    // Parked on the ground and let alone, she is not gone over again.
    if b.st.still && !held { b.vel = Vec3::ZERO; b.throttle = 0.0; return; }
    let num = |v: f32| if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
    let (mut ask, mut wheel, mut hand, run) = input.map_or((0.0, 0.0, false, false), |i| (num(i.walk.y), num(i.walk.x), i.up, i.run));
    if b.capsized { (ask, wheel, hand) = (0.0, 0.0, false); }
    let by = QUAY + g.half; let home = sea.quay.is_some_and(|q| q.distance(b.pos) < by) || sea.keep_off.iter().any(|k| k.0.distance_squared(b.pos) < by * by);
    b.st.home = home; if home && b.speed.abs() < 1.0 { b.hull = (b.hull + dt * 0.004).min(1.0); }

    // ── What is under each wheel ──
    let (f, r) = bow(b.yaw); let at = flat(b.pos); let (hb, ht) = (c.base * 0.5, c.track * 0.5);
    let mut hs = [0.0f32; 4]; let mut carry = Vec3::ZERO; let mut decks = 0;
    for (i, w) in WHEELS.iter().enumerate() { let (h, v, d) = ground(sea, at + f * (w.0 * hb) + r * (w.1 * ht), b.pos.y); hs[i] = h; if d { carry += v; decks += 1; } }
    let on_deck = decks >= 2; if decks > 0 { carry /= decks as f32; }
    let (fore, aft, star, port) = ((hs[0] + hs[1]) * 0.5, (hs[2] + hs[3]) * 0.5, (hs[0] + hs[2]) * 0.5, (hs[1] + hs[3]) * 0.5);
    let rest = (fore + aft) * 0.5; let (slope, side) = (((fore - aft) / c.base).atan(), ((port - star) / c.track).atan());
    let level = sea.water.height(b.pos.x, b.pos.z); let deep = if on_deck { 0.0 } else { (level - rest).max(0.0) };
    let (mu, drag, rough, kind) = if on_deck { (1.0, 0.3, 0.0, 0) } else { surface(sea.land.ground_at(vec3(b.pos.x, rest - 0.05, b.pos.z))) };
    b.st.on = kind;

    // ── The engine, and the water ──
    let afloat = deep > c.wade * 1.35; let drowned = deep > c.wade || b.st.sunk > 0.3;
    if afloat { b.st.sunk = (b.st.sunk + dt * 0.03).min(c.wade + 0.9); } else if deep < c.wade * 0.5 { b.st.sunk = (b.st.sunk - dt * 0.5).max(0.0); }
    let want = ask * if run { 1.0 } else { CRUISE };
    // Asked the other way from the way she goes, it is the brakes; unless it is the hill that has her, and then the engine fights it.
    let hill = -G * slope.sin() * ask.signum() < -c.pull * 0.8;
    let braking = !b.capsized && (hand || ask != 0.0 && b.speed * ask < -0.4 && !hill);
    let power = motor(b, s, g, if braking || drowned { 0.0 } else { want.abs() }, dt, sea, held, events);
    let wet = 1.0 - smoothstep(c.wade * 0.55, c.wade, deep); let want = if drowned || braking { 0.0 } else { want * power * wet };
    b.throttle = want.clamp(-1.0, 1.0);
    if drowned && held { b.st.warn = if afloat || b.st.sunk > 0.3 { "Flooded, and afloat: winch her ashore" } else { "Too deep: the engine is drowning. Back her out" }; }
    let flying = b.st.air > 0.0; let grip = if flying || afloat || b.capsized { 0.0 } else { mu * G * slope.cos() * side.cos() };
    let mut top = s.speed * (1.0 - 0.3 * (1.0 - mu).max(0.0)) * (1.0 - 0.25 * rough * rough); if b.hull < 0.3 { top *= 0.4 + 2.0 * b.hull; }

    // ── Along her length: pull, brakes, the slope, and what drags ──
    let way = (if want >= 0.0 { top } else { top * g.astern } * want.abs()).max(0.5); let x = (b.speed * want.signum() / way).max(0.0);
    let mut a = if want.abs() > 0.02 { (c.pull * want.signum() * (1.0 - x * x).max(-1.0)).clamp(-grip * 0.95, grip * 0.95) } else { 0.0 };
    if braking { a = -b.speed.signum() * (if hand { c.brake * 0.6 } else { c.brake }).min(grip) * (b.speed.abs() / 0.5).min(1.0); }
    let down = -G * slope.sin();
    // Stood on a slope her brakes hold, until it is steeper than her tyres can.
    let parked = want.abs() < 0.02 && b.speed.abs() < 0.35 && grip > 0.0;
    if parked && down.abs() <= grip * 0.9 { b.speed = toward(b.speed, 0.0, 6.0 * dt); }
    else if grip > 0.0 {
        let roll = drag + 0.9 * (1.0 - want.abs().min(1.0)) + 0.0015 * b.speed * b.speed + 6.0 * (1.0 - wet);
        let before = b.speed; b.speed += (a + down) * dt; b.speed = toward(b.speed, 0.0, roll.min(grip + 2.0) * dt);
        // Asked to climb what she cannot, she says so.
        if want > 0.3 && b.speed < 0.6 && before < 0.6 && slope > 0.3 && held { b.st.warn = "Too steep: she will not climb it. Take it at a slant, or go round"; }
    } else if afloat { b.speed *= (-dt * 1.2).exp(); b.st.lat *= (-dt * 1.2).exp(); }
    if b.capsized { let k = toward(1.0, 0.0, 7.0 * dt / b.course().length().max(0.5)); b.speed *= k; b.st.lat *= k; }

    // ── The wheel: the front wheels turn her as fast as she goes, and no faster than her tyres can hold ──
    b.rudder += (wheel - b.rudder) * ease(dt, g.helm * (1.0 + b.speed.abs() / s.speed));
    // On the level the wheel is never put over harder than would have her on her side: it is slopes and slides that tip her.
    let most = if b.speed.abs() > 1.0 { ((grip * if hand { 1.5 } else { 1.0 }).min(0.86 * G * ht / c.high) * c.base / (b.speed * b.speed)).min(c.lock.tan()) } else { c.lock.tan() };
    let spin = if grip > 0.0 { b.speed / c.base * (b.rudder * c.lock).tan().clamp(-most, most) } else { b.turn * (1.0 - ease(dt, 1.5)) };
    b.turn += (spin - b.turn) * ease(dt, 0.08); let d = b.turn * dt; b.yaw += d;
    // Her way is kept as she turns under it; the tyres bring it round, as hard as they hold. The handbrake lets the tail go.
    let (sn, cs) = d.sin_cos(); (b.speed, b.st.lat) = (b.speed * cs + b.st.lat * sn, b.st.lat * cs - b.speed * sn);
    let across = G * side.sin(); let hold = grip * if hand { 0.35 } else { 1.0 };
    let lat0 = b.st.lat; let slides = across.abs() > hold * 0.8;
    if grip > 0.0 { if slides { b.st.lat += (across - across.signum() * hold * 0.55) * dt; } else { b.st.lat = toward(b.st.lat, 0.0, (hold - across.abs() * 0.5).max(0.5) * dt); } }
    let held_by = (lat0 - b.st.lat) / dt.max(1e-4) + if slides { 0.0 } else { across };
    b.st.slip = (b.st.lat.abs() / 3.0 + if braking && b.speed.abs() > 3.0 { 0.5 } else { 0.0 } + (a.abs() / grip.max(0.1) - 0.8).max(0.0) * 2.0).min(1.0);
    if slides && held && b.st.warn.is_empty() { b.st.warn = "She is sliding: too steep across the slope"; }

    // ── Over she goes: held too hard by her tyres for how high she sits, or too far over on a slope ──
    if !b.capsized && !afloat {
        let strain = (held_by.abs() * c.high / (G * ht)).max(side.abs() / (ht / c.high).atan()).max(slope.abs() / 1.15);
        b.st.tipping = (b.st.tipping + if strain > 1.0 { (strain - 1.0) * 3.0 + 0.3 } else { -1.5 } * dt).max(0.0);
        if b.st.tipping > 0.25 && held { b.st.warn = "She is going over: ease the wheel"; }
        if b.st.tipping > 0.6 { tumble(b, if held_by.abs() > 0.5 { held_by } else { side }, events); }
    }
    if b.capsized { b.st.upset += dt; b.st.tipping = 0.0; if held { b.st.warn = "On her side: right her"; } } else { b.st.upset = 0.0; }

    // ── On she goes ──
    let mut v = b.course() + b.st.kick + flat(carry); b.st.kick *= (-dt / 0.3).exp();
    if afloat { v += sea.air.current * 0.6 + sea.air.wind * 0.01; }
    let to = at + v * dt; let (h1, _, _) = ground(sea, to, b.pos.y.max(rest));
    // A wall is not climbed: what rises faster than a wheel can mount stops her, hard.
    let step = (to - at).length();
    if h1 - rest > 0.55 + 1.3 * step && !afloat {
        let n = flat(sea.land.normal(to.x, to.y)).normalize_or_zero(); let n = if n == Vec2::ZERO { -v.normalize_or_zero() } else { n };
        let hit = b.check(n); b.knock(hit, events); let slid = at + (v + n * (-v.dot(n)).max(0.0)) * dt;
        if ground(sea, slid, b.pos.y.max(rest)).0 - rest <= 0.55 + 1.3 * step { b.pos.x = slid.x; b.pos.z = slid.y; }
    } else { b.pos.x = to.x; b.pos.z = to.y; }
    // A crest between her axles lifts her: her belly is never in the ground.
    let belly = ground(sea, flat(b.pos), b.pos.y.max(rest)).0;
    // Trees, rocks and ruins; and the raft's side, met from the ground.
    let near = g.half + g.hw + 4.0; let (low, high) = (b.pos.y, b.pos.y + g.tall); let mut hit = 0.0f32;
    if held || b.course().length_squared() > 0.01 {
        for k in sea.posts { if k.1 > 0.0 && k.2 > 0.5 && flat(k.0).distance_squared(flat(b.pos)) < (near + k.1) * (near + k.1) && low < k.0.y + k.2 && high > k.0.y { hit = hit.max(b.fend(flat(k.0), k.1.clamp(0.0, 60.0), dt)); } }
        if decks == 0 { for k in sea.keep_off { if flat(k.0).distance_squared(flat(b.pos)) < (near + k.1) * (near + k.1) && low < k.0.y + 1.0 && high > k.0.y - 0.5 { hit = hit.max(b.fend(flat(k.0), k.1.clamp(0.0, 40.0), dt)); } } }
    }
    b.knock(hit, events);

    // ── Up and down: on her springs, or through the air ──
    let floor = if afloat || b.st.sunk > 0.0 { rest.max(level - c.wade * 1.2 - b.st.sunk) } else { rest }.max(belly);
    // The body is its own weight on its springs: it is the ground's changes of mind it feels, not its slope.
    let last = b.st.ground.filter(|v| v.is_finite()).unwrap_or(floor); b.st.ground = Some(floor); let vf = ((floor - last) / dt).clamp(-40.0, 40.0);
    let (o, vo) = spring(b.pos.y - last, b.st.vy - vf, 0.0, if afloat { 3.0 } else { 13.0 }, dt); let (ys, vs) = (floor + o, vf + vo);
    let (yb, vb) = (b.pos.y + b.st.vy * dt - 0.5 * G * dt * dt, b.st.vy - G * dt);
    if yb > ys + 0.004 && yb > floor + 0.06 && !afloat {
        b.pos.y = yb; b.st.vy = vb; b.st.air += dt;
        b.pitch = toward(b.pitch, -0.25, 0.35 * dt); for w in &mut b.susp { *w = toward(*w, -c.travel, 1.6 * dt); }
    } else {
        if b.st.air > 0.12 {
            let hard = -b.st.vy; events.push(Event::Sound(Cue::Bump, Some(b.pos), (0.2 + hard * 0.1).min(1.0))); if hard > 3.0 { events.push(Event::Shake((hard * 0.05).min(0.6))); }
            if hard > 7.5 { b.st.bumped = 0.0; b.knock(hard * 1.4, events); }
            // Down on one side from a long way up, over she goes.
            if b.st.air > 0.5 && !b.capsized && ((b.roll - side).abs() > 0.5 || (b.pitch - slope).abs() > 0.8 || hard > 13.0) { tumble(b, b.roll - side, events); }
        }
        b.st.air = 0.0; b.pos.y = ys.max(floor - c.travel * 0.8); b.st.vy = vs.clamp(-30.0, 12.0);
        let (squat, lean) = (-a * 0.012, held_by.clamp(-12.0, 12.0) * 0.016 * c.high / 0.7);
        if b.capsized { let over = if b.roll < 0.0 { -1.75 } else { 1.75 }; b.roll += (side + over - b.roll) * ease(dt, 0.25); b.pitch += (slope - b.pitch) * ease(dt, 0.3); b.pos.y = b.pos.y.max(floor + g.hw * 0.75); }
        else if afloat { b.pitch += (0.04 - b.pitch) * ease(dt, 0.8); b.roll += (0.06 * (sea.water.t * 1.3).sin() - b.roll) * ease(dt, 0.8); }
        else { b.pitch += (slope + squat - b.pitch) * ease(dt, 0.14); b.roll += (side + lean - b.roll) * ease(dt, 0.16); }
        // Each wheel stands where the ground is, against the body on its springs.
        let shake = rough * 0.035 * (b.speed.abs() / 6.0).min(1.0);
        for (i, w) in WHEELS.iter().enumerate() {
            let body = b.pos.y + b.pitch.sin() * w.0 * hb - b.roll.sin() * w.1 * ht; let bump = shake * (b.prop * 3.0 + i as f32 * 1.9 + b.pos.x * 2.3).sin();
            let to = if afloat || b.capsized { -c.travel * 0.6 } else { (hs[i] - body + bump).clamp(-c.travel, c.travel) }; b.susp[i] += (to - b.susp[i]) * ease(dt, 0.04);
        }
    }
    b.prop = (b.prop + b.speed / c.r * dt).rem_euclid(TAU);
    // Never under the ground.
    b.pos.y = b.pos.y.max(floor - c.travel).max(belly);
    b.yaw = wrap(b.yaw);
    if b.pos.is_finite() && b.yaw.is_finite() && b.speed.is_finite() { b.vel = ((b.pos - was) / dt).clamp_length_max(s.speed * 1.5 + 30.0); }
    else { b.pos = was; b.yaw = was_yaw; b.vel = Vec3::ZERO; b.speed = 0.0; b.turn = 0.0; b.st.lat = 0.0; b.st.vy = 0.0; b.st.kick = Vec2::ZERO; }
    // Stopped on the ground with nobody aboard, she is left be until something moves her.
    b.st.still = !held && !on_deck && decks == 0 && deep <= 0.0 && b.st.air == 0.0 && b.speed == 0.0 && b.st.lat.abs() < 0.01 && (b.pos.y - floor).abs() < 0.01 && b.st.vy.abs() < 0.02 && (!b.capsized || b.st.upset > 3.0);
    if b.st.still { b.st.lat = 0.0; b.turn = 0.0; b.vel = Vec3::ZERO; }
}
/// Over, to the side given (+ to starboard).
fn tumble(b: &mut Vessel, side: f32, events: &mut Events) {
    b.capsized = true; b.st.tipping = 0.0; b.throttle = 0.0; b.roll = b.roll.abs().max(0.5) * if side < 0.0 { -1.0 } else { 1.0 };
    let hard = b.course().length(); b.hull = (b.hull - (hard * 0.012).min(0.25)).max(0.0);
    events.push(Event::Sound(Cue::Hull, Some(b.pos), (0.4 + hard * 0.05).min(1.0))); events.push(Event::Shake((0.3 + hard * 0.03).min(0.8))); events.push(Event::News("Over she goes".into(), Tone::Bad));
}
/// How much dust her wheels throw up, 0 to 1, and what from: 1 sand, 2 earth, 3 snow, 4 stone, 0 none (a deck, the air, the water).
pub fn dust(b: &Vessel) -> (f32, u8) {
    if !spec(b.id).rolls || b.st.on == 0 || b.st.air > 0.0 || b.st.sunk > 0.0 || b.st.still { return (0.0, 0); }
    (((b.speed.abs() / 14.0).powi(2) + b.st.slip * 0.8).min(1.0), b.st.on)
}
