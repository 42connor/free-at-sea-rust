//! The hot air balloon: an envelope of hot air over a wicker basket. The burner heats the air and she rises after a
//! while, the vent lets it out and she sinks; there is no helm but the wind, and the wind blows another way at each height.
use super::{Sea, Vessel, fig, motion::{bow, flat, motor, spring, toward}, spec, wheels::ground};
use crate::{event::*, input::Input, math::*};
use glam::{Vec2, Vec3, vec2};

/// Sandbags she carries.
pub const BAGS: u8 = 3;
/// How much rope her anchor has.
const ROPE: f32 = 28.0;
/// The floors of the air: over so many metres the wind is turned so far from what blows on the sea, and so much stronger.
const LAYERS: [(f32, f32, f32); 5] = [(0.0, 0.0, 0.6), (60.0, 0.9, 1.0), (150.0, 2.0, 1.25), (260.0, 3.2, 1.5), (380.0, -1.8, 1.8)];
/// The wind at a height over the sea: where the air goes, m/s. A calm below is still a breeze aloft.
pub fn aloft(wind: Vec2, high: f32) -> Vec2 {
    let w = if wind.is_finite() { wind } else { Vec2::ZERO }; let l = w.length(); let (dir, l) = if l > 0.3 { (w / l, l.max(2.5)) } else { (vec2(0.8, 0.6), 2.5) };
    let high = if high.is_finite() { high } else { 0.0 }; let n = LAYERS.iter().rposition(|k| high >= k.0).unwrap_or(0); let (a, b) = (LAYERS[n], LAYERS[(n + 1).min(LAYERS.len() - 1)]);
    // Each floor keeps its wind, and they are mixed only over the last of it under the next.
    let t = if b.0 > a.0 { smoothstep(b.0 - 25.0, b.0, high) } else { 0.0 }; let (turn, k) = (a.1 + wrap(b.1 - a.1) * t, lerp(a.2, b.2, t));
    Vec2::from_angle(turn).rotate(dir) * l * k
}
fn to(v: Vec2) -> &'static str { bearing(Vec3::new(v.x, 0.0, v.y)).1 }
/// What the basket's card says: the burner, where she drifts, and where the air goes on the floors over and under her.
pub(super) fn says(b: &Vessel, wind: Vec2) -> String {
    let high = b.pos.y.max(0.0); let here = flat(b.vel); let n = LAYERS.iter().rposition(|k| high >= k.0).unwrap_or(0);
    let mut s = String::from(if b.throttle > 0.3 { "Burning" } else if !b.airborne { if b.st.wet > 0.0 { "Afloat" } else { "Down" } } else if b.anchor && b.st.tether.is_some() { "At anchor" } else if b.st.vy > 0.4 { "Rising" } else if b.st.vy < -0.4 { "Sinking" } else { "Level" });
    if b.airborne { s.push_str(&format!(" · drifting {} {:.0} kn", to(here), here.length() * 1.944)); }
    if let Some(k) = LAYERS.get(n + 1) { s.push_str(&format!(" · over {:.0} m the wind goes {}", k.0, to(aloft(wind, k.0 + 1.0)))); }
    if n > 0 { s.push_str(&format!(" · under {:.0} m, {}", LAYERS[n].0, to(aloft(wind, LAYERS[n].0 - 30.0)))); }
    s
}

pub(super) fn step(b: &mut Vessel, dt: f32, input: Option<&Input>, sea: &Sea, events: &mut Events) {
    let (s, g) = (spec(b.id), fig(b.id)); let (was, was_yaw) = (b.pos, b.yaw); let held = input.is_some();
    b.st.bumped = (b.st.bumped - dt).max(0.0); b.st.flap = (b.st.flap - dt).max(0.0); b.st.warn = ""; b.st.depth = 0.0; b.capsized = false;
    if held { b.moored = false; }
    let (burn, vent, wheel) = input.map_or((false, false, 0.0), |i| (i.up || i.walk.y > 0.5, i.down || i.walk.y < -0.5, if i.walk.x.is_finite() { i.walk.x.clamp(-1.0, 1.0) } else { 0.0 }));
    b.stick += (burn as i32 as f32 - vent as i32 as f32 - b.stick) * ease(dt, 0.12); b.rudder += (wheel - b.rudder) * ease(dt, 0.3);
    let by = super::QUAY + g.half; let home = sea.quay.is_some_and(|q| q.distance(b.pos) < by) || sea.keep_off.iter().any(|k| k.0.distance_squared(b.pos) < by * by);
    b.st.home = home && !b.airborne; if b.st.home { b.hull = (b.hull + dt * 0.004).min(1.0); if !held { b.bags = 0; } }

    // ── What is under the basket ──
    let at = flat(b.pos); let (solid, carry, deck) = ground(sea, at, b.pos.y); let level = sea.water.height(at.x, at.y); let (floor, on_water) = (solid.max(level), level > solid);
    // ── The burner and the vent: the air in her warms slowly and cools slowly ──
    let power = motor(b, s, g, if burn { 1.0 } else { 0.0 }, dt, sea, held, events); let lit = burn && power > 0.5;
    b.throttle = toward(b.throttle, if lit { 1.0 } else { 0.0 }, dt * 5.0);
    if lit && b.st.flap <= 0.0 { b.st.flap = 1.1; events.push(Event::Sound(Cue::FireLit, Some(b.pos + Vec3::Y * 3.0), 0.55)); }
    let heat = &mut b.st.heat; *heat = (*heat + dt * (if lit { 0.085 } else { 0.0 } - if vent { 0.12 } else { 0.0 } - 0.009 * *heat)).clamp(0.0, 1.3);
    // What she must be at to hang where she is: more the higher, less for each bag gone.
    let need = 0.5 - 0.045 * b.bags.min(BAGS) as f32 + 0.3 * (b.pos.y / s.ceiling).clamp(0.0, 1.2); let high = b.pos.y - floor;
    let mut rise = ((b.st.heat - need) * 16.0).clamp(-5.0, 5.0).min((s.ceiling - b.pos.y) * 0.3);
    // Near the ground she is let down gently, whatever is asked.
    if rise < 0.0 { rise = rise.max(-(0.9 + high * 0.22)); }
    let up = b.airborne;
    if !up && rise <= 0.05 {
        // Down: on the ground or a deck she stands, and goes with it; on the water the basket floats a while.
        (b.pos.y, b.st.vy) = spring(b.pos.y, b.st.vy, floor, 5.0, dt); b.st.clear = 0.0;
        let drift = if on_water { sea.air.current + sea.air.wind * 0.04 } else { flat(carry) }; let v = flat(b.vel); let v = v + (drift - v) * ease(dt, if on_water { 1.5 } else { 0.15 });
        if !(b.anchor && on_water) || deck { b.pos.x += v.x * dt; b.pos.z += v.y * dt; }
        if on_water { b.st.wet += dt; if held && b.st.wet > 50.0 { b.st.warn = "The basket is taking water: burn, and lift her off"; b.hull = (b.hull - dt * 0.004).max(0.05); } } else { b.st.wet = 0.0; }
        b.pitch += (0.0 - b.pitch) * ease(dt, 0.5); b.roll += (if on_water { 0.05 * (sea.water.t * 1.1).sin() } else { 0.0 } - b.roll) * ease(dt, 0.5);
        if held && b.st.warn.is_empty() && b.st.heat < need - 0.02 && lit { b.st.warn = "Keep burning: she lifts when the air in her is hot"; }
    } else {
        b.st.wet = 0.0; b.st.vy += (rise - b.st.vy) * ease(dt, 1.6); if !up { b.st.vy = b.st.vy.max(0.4); }
        b.pos.y += b.st.vy * dt;
        // The wind has her, and only the wind.
        let wind = aloft(sea.air.wind, b.pos.y); let mut v = flat(b.vel); v += (wind - v) * ease(dt, 2.5);
        // The anchor: once it has bitten she swings on her rope, and can go no higher than it is long.
        if b.anchor {
            if b.st.tether.is_none() && high < ROPE { b.st.tether = Some(at); events.push(Event::Sound(Cue::Bump, Some(b.pos.with_y(floor)), 0.4)); if held { events.push(Event::News("The anchor has bitten".into(), Tone::Good)); } }
            if let Some(t) = b.st.tether {
                let off = at - t; let l = off.length(); let reach = (ROPE * ROPE - high.min(ROPE) * high.min(ROPE)).max(0.0).sqrt();
                if l > reach && l > 1e-3 { let n = off / l; v -= n * v.dot(n).max(0.0); v -= n * (l - reach).min(6.0) * 0.8; }
                if high > ROPE { b.pos.y = toward(b.pos.y, floor + ROPE, 3.0 * dt + (high - ROPE) * 0.2); b.st.vy = b.st.vy.min(0.0); }
                if held && b.st.warn.is_empty() { b.st.warn = "At anchor"; }
            } else if held && b.st.warn.is_empty() { b.st.warn = "The anchor hangs clear: come lower and it bites"; }
        } else { b.st.tether = None; }
        // Land that stands higher than the basket ahead of her: she is carried up it if it is a slope, and stopped by a cliff.
        let to = at + v * dt; let ahead = ground(sea, to + v.normalize_or_zero() * 1.5, b.pos.y).0;
        if ahead > b.pos.y + 2.5 { let hit = v.length(); v = Vec2::ZERO; if hit > 2.0 { b.knock(hit * 0.6, events); } if held { b.st.warn = "A cliff: burn, and rise over it"; } }
        b.pos.x += v.x * dt; b.pos.z += v.y * dt;
        // The basket leans a little into a change of wind.
        let (f, r) = bow(b.yaw); let pull = (wind - v) * 0.02; b.pitch += ((pull.dot(f)).clamp(-0.12, 0.12) - b.pitch) * ease(dt, 1.2); b.roll += ((pull.dot(r)).clamp(-0.12, 0.12) - b.roll) * ease(dt, 1.2);
        let (solid, _, _) = ground(sea, flat(b.pos), b.pos.y); let level = sea.water.height(b.pos.x, b.pos.z); let floor = solid.max(level); let clear = b.pos.y - floor; b.st.clear = clear.max(0.0);
        if !up && clear > 0.05 { b.airborne = true; events.push(Event::Flew); if held { events.push(Event::News("Up she goes".into(), Tone::Good)); } }
        else if clear <= 0.0 {
            // Down again: softly, if she was let down and not dropped.
            let hard = -b.st.vy; b.pos.y = floor; b.airborne = false; b.st.vy = 0.0; b.st.clear = 0.0; b.vel = Vec3::ZERO;
            events.push(Event::Sound(Cue::Bump, Some(b.pos), (0.15 + hard * 0.12).min(1.0)));
            if level > solid { events.push(Event::Splash(b.pos, (0.2 + hard * 0.1).min(0.8))); }
            if hard > 3.2 { b.st.bumped = 0.0; b.knock(hard * 2.4, events); }
            if held { events.push(Event::News(if hard > 3.2 { "Down, and hard" } else if level > solid { "Down on the water: the basket floats a while" } else if deck { "Down on the deck" } else { "Down, softly" }.into(), if hard > 3.2 { Tone::Bad } else { Tone::Good })); }
        }
        if held && b.st.warn.is_empty() && s.ceiling - b.pos.y < 10.0 { b.st.warn = "As high as she goes"; }
    }
    // She can be turned about, slowly, by the vents in her side.
    b.turn += (b.rudder * g.turn - b.turn) * ease(dt, g.helm); b.yaw = wrap(b.yaw + b.turn * dt); b.speed = 0.0; b.st.lat = 0.0;
    b.st.kick *= (-dt / 0.45).exp(); b.pos.x += b.st.kick.x * dt; b.pos.z += b.st.kick.y * dt;
    b.prop = (b.prop + dt * 9.0 * b.throttle).rem_euclid(TAU);
    b.pos.y = b.pos.y.max(ground(sea, flat(b.pos), b.pos.y).0).max(sea.water.height(b.pos.x, b.pos.z) - 0.3);
    if b.pos.is_finite() && b.yaw.is_finite() { b.vel = ((b.pos - was) / dt).clamp_length_max(60.0); } else { b.pos = was; b.yaw = was_yaw; b.vel = Vec3::ZERO; b.turn = 0.0; b.st.vy = 0.0; b.st.kick = Vec2::ZERO; }
}
