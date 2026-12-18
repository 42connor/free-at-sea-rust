//! How everything moves that is not a school, a pod or a whale: the swimmers, the drifters, what lies and walks on the bottom,
//! and the birds.
use super::{kinds::*, *};
/// Comes up to its full size: nothing is there all at once.
pub(super) fn grow(a: &mut Animal, m: &mut Mind, k: &Kind, dt: f32) {
    if m.grown >= 1.0 { return; }
    m.grown = (m.grown + dt / 1.2).min(1.0);
    let full = if k.size > 1.0 { 0.88 + 0.24 * m.seed } else { 0.8 + 0.4 * m.seed };
    a.scale = full * smoothstep(-0.1, 1.0, m.grown).max(0.05);
}
/// Faces an animal the way it goes, banks it, and moves its stroke on.
pub(super) fn face(a: &mut Animal, m: &Mind, k: &Kind, dt: f32) {
    let level = m.vel.x.hypot(m.vel.z);
    let quick = (0.12 + k.size * 0.045).min(0.7);
    let mut turn = 0.0;
    if level > 0.02 { turn = wrap(yaw_of(m.vel) - a.yaw); a.yaw = wrap(a.yaw + turn * ease(dt, quick)); }
    a.pitch += (m.vel.y.atan2(level.max(k.slow * 0.6 + 0.05)).clamp(-1.1, 1.1) - a.pitch) * ease(dt, quick * 1.2);
    a.roll += ((turn * 0.6).clamp(-0.6, 0.6) - a.roll) * ease(dt, 0.3);
    beat(a, k, m.vel.length(), dt);
}
pub(super) fn beat(a: &mut Animal, k: &Kind, speed: f32, dt: f32) {
    let per = (1.1 * speed / k.size.max(0.05)).clamp(0.25, 6.0) / (1.0 + k.size * 0.05);
    a.phase = (a.phase + dt * TAU * per).rem_euclid(TAU);
    a.stroke += ((speed / k.fast.max(0.05)).sqrt().clamp(0.12, 1.0) - a.stroke) * ease(dt, 0.4);
}
/// Keeps a swimmer off the bottom and under the top: `gap` is how far over the one and under the other. Where there is not the
/// water for it, it is put back where it was and turned about: true then. The ground is asked only every `every` + 1 steps.
pub(super) fn hold(a: &mut Animal, m: &mut Mind, prev: Vec3, gap: (f32, f32), every: u32, i: usize, c: &Ctx) -> bool {
    if !a.pos.is_finite() || !m.vel.is_finite() { a.pos = if prev.is_finite() { prev } else { c.p.pos }; m.vel = Vec3::ZERO; m.want = Vec3::ZERO; a.yaw = 0.0; a.pitch = 0.0; a.roll = 0.0; }
    let mut back = false;
    // Near the bottom, or going fast, it is asked oftener.
    let full = every; let every = if a.pos.y - m.bed < 1.2 + m.vel.length() * 0.3 { every >> 1 } else { every };
    if (i as u32).wrapping_add(c.frame) & every == 0 {
        let on = a.pos + m.vel * (c.dt * (full + 2) as f32);
        m.bed = if full >= 7 { c.about(a.pos.x, a.pos.z).max(c.about(on.x, on.z)) } else { f32::MAX };
        if a.pos.y - m.bed < 2.0 && kind(a.species).way != Way::Ball { m.bed = c.ground(a.pos.x, a.pos.z).max(c.ground(on.x, on.z)); }
    }
    if m.bed + gap.0 + gap.1 > -0.25 {
        a.pos.x = prev.x; a.pos.z = prev.z;
        m.bed = c.ground(prev.x, prev.z);
        // Where it was is no better (a stack's foot, a floe come over): the nearest water that will do.
        if m.bed + gap.0 + gap.1 > -0.25 && let Some(q) = (0..32).map(|j| prev + ahead(j as f32 * TAU / 8.0) * [0.7, 1.6, 3.5, 8.0][j / 8]).find(|q| c.ground(q.x, q.z) + gap.0 + gap.1 < -0.35) { a.pos.x = q.x; a.pos.z = q.z; m.bed = c.ground(q.x, q.z); }
        let out = c.solid.land.normal(prev.x, prev.z).with_y(0.0).normalize_or_zero();
        let toward = m.vel.dot(out).min(0.0);
        m.vel += out * (0.15 - toward * 1.6);
        back = true;
    }
    if a.pos.y > c.trough - gap.1 { let top = c.sea(a.pos.x, a.pos.z) - gap.1; if a.pos.y > top { a.pos.y = top; m.vel.y = m.vel.y.min(0.0); } }
    // In a trough over the shallows it is the ground that gives way last.
    // A ball of fish knows the bottom only roughly, and keeps the further off it.
    let low = m.bed + gap.0 + if kind(a.species).way == Way::Ball { 0.3 } else { 0.0 };
    if a.pos.y < low { a.pos.y = low.min((m.bed + 0.05).max(c.sea(a.pos.x, a.pos.z) - gap.1)); m.vel.y = m.vel.y.max(0.0); }
    back
}
/// Goes after a point that is itself going at `with`, no faster than `most`. Returns where it was.
pub(super) fn pursue(a: &mut Animal, m: &mut Mind, to: Vec3, with: Vec3, most: f32, grip: f32, c: &Ctx) -> Vec3 {
    let want = (with + (to - a.pos) * grip).clamp_length_max(most);
    m.vel += (want - m.vel) * ease(c.dt, 0.3);
    let prev = a.pos;
    a.pos += m.vel * c.dt;
    prev
}
impl Life {
    pub(super) fn move_all(&mut self, c: &Ctx, ev: &mut Events) {
        // The ball a plunge diver would go for, if one is near enough the top.
        let shoal = if c.scene.night < 0.4 { self.groups.iter().find(|g| g.on && kind(g.sp).way == Way::Ball && g.at.y > -8.0).map(|g| g.at) } else { None };
        let mut ended = None;
        for i in 0..self.animals.len() {
            let (a, m) = (&mut self.animals[i], &mut self.minds[i]);
            let k = kind(a.species);
            if matches!(k.way, Way::Ball | Way::Reef) { continue; }
            let Some(g) = self.groups.get(m.group as usize) else { continue };
            grow(a, m, k, c.dt);
            match k.way {
                Way::Roam => roam(a, m, k, g, i, c),
                Way::Jelly => jelly(a, m, k, g, i, c),
                Way::Bottom => bottom(a, m, k, g, i, c),
                Way::Ray => ray(a, m, k, g, i, c),
                Way::Den => {
                    // Its head out, its mouth opening and shutting: back in when someone comes close.
                    let near = c.p.swimming && a.pos.distance(c.mid) < 2.0;
                    let out = if near { 0.0 } else { 0.55 + 0.35 * (c.time * 0.5 + m.seed * 20.0).sin() };
                    m.since += (out - m.since) * ease(c.dt, if near { 0.15 } else { 1.4 });
                    let q = m.home + ahead(a.yaw) * m.since * 0.4;
                    if (i as u32).wrapping_add(c.frame) & 15 == 0 { m.bed = c.ground(m.home.x, m.home.z).max(c.ground(q.x, q.z)); }
                    a.pos = vec3(q.x, m.bed + 0.16, q.z);
                    a.phase = (a.phase + c.dt * 2.2).rem_euclid(TAU); a.stroke = 0.15 + 0.2 * m.since; a.pitch = 0.12 * m.since;
                }
                Way::Eel => {
                    // Up out of the sand and leaning to the current; down into it as anything comes near, the nearest first.
                    let hole = vec3(m.home.x, m.bed, m.home.z); let safe = 3.4 + 2.0 * m.seed;
                    let near = self.threats.iter().any(|t| t.0.distance_squared(hole) < safe * safe);
                    let up = if near || c.scene.night > 0.75 { 0.0 } else { 1.0 };
                    m.since += (up - m.since) * ease(c.dt, if up < 0.5 { 0.18 } else { 2.2 + 2.0 * m.seed });
                    a.pos = hole - Vec3::Y * (k.size * a.scale * (1.0 - m.since));
                    a.phase = (a.phase + c.dt * (1.1 + 0.5 * m.seed)).rem_euclid(TAU); a.stroke = m.since * 0.5; a.roll = 0.06 * a.phase.sin();
                }
                Way::Seal => seal(a, m, k, g, i, c, ev),
                Way::Bird => bird(a, m, k, g, i, c, shoal, ev),
                Way::Flier => if flier(a, m, k, i, c, ev) { ended = Some(i); },
                _ => {}
            }
        }
        if let Some(i) = ended { self.remove(i); }
    }
}
/// A lone traveller, or one of a loose school.
fn roam(a: &mut Animal, m: &mut Mind, k: &Kind, g: &Group, i: usize, c: &Ctx) {
    let sp = a.species;
    let round = part(mix(m.member as u64 + 1, (g.seed * 1e6) as u64)) * TAU;
    let wide = if g.n > 1 { k.apart * 0.62 * (g.n as f32).cbrt() * (0.5 + 0.5 * m.seed) } else { 0.0 };
    let mut to = g.at + vec3(round.cos() * wide, (m.seed - 0.5) * wide + 0.3 * (c.time * 0.4 + m.seed * 40.0).sin(), round.sin() * wide);
    let mut most = k.fast * 0.5 + k.slow;
    // Mantas in a train, nose to tail.
    if sp == Species::Manta && g.n > 2 { to = g.at - ahead(g.yaw) * (m.member as f32 * 6.5) + Vec3::Y * (0.6 * (c.time * 0.5 + m.member as f32).sin()); }
    if matches!(sp, Species::Turtle | Species::Sunfish) {
        // It must breathe: up, to lie with its shell awash, and down.
        m.since += c.dt;
        match m.act {
            0 if m.since > 45.0 + 45.0 * m.seed => { m.act = 1; m.since = 0.0; }
            1 if m.since > 60.0 || a.pos.y > c.sea(a.pos.x, a.pos.z) - 0.4 => { m.act = 2; m.since = 0.0; }
            2 if m.since > if sp == Species::Sunfish { 40.0 } else { 6.0 } => { m.act = 0; m.since = 0.0; }
            _ => {}
        }
        if m.act > 0 { to.y = 0.6; }
    }
    if c.p.swimming {
        let off = a.pos - c.mid; let d = off.length();
        // Curious: it keeps a few metres off a diver and watches.
        if sp == Species::Barracuda && d < 16.0 && m.fear < 0.1 { to = c.mid + off.normalize_or_zero() * (4.5 + m.seed * 2.0); most = k.slow * 1.6; }
        if d < 2.2 + k.size * 0.3 && k.size < 5.0 { m.fear = 1.0; }
        if m.fear > 0.05 { to = a.pos + off.normalize_or_zero() * 6.0; most = k.fast; }
    }
    m.fear = (m.fear - c.dt * 0.5).max(0.0);
    let prev = pursue(a, m, to, ahead(g.yaw) * g.speed, most, if k.size > 5.0 { 0.35 } else { 0.8 }, c);
    hold(a, m, prev, (k.size * 0.12 + 0.3, if m.act > 0 { 0.08 } else { k.size * 0.12 + 0.15 }), 7, i, c);
    face(a, m, k, c.dt);
    if m.act == 2 { a.pitch += (0.25 - a.pitch) * ease(c.dt, 0.15); }
    // The sunfish lies on its side at the top, to be warmed and picked clean.
    if sp == Species::Sunfish && m.act == 2 { a.pitch = 0.0; a.roll += (1.35 - a.roll) * ease(c.dt, 0.5); }
}
/// Drifts, and keeps itself up by its own pulse.
fn jelly(a: &mut Animal, m: &mut Mind, k: &Kind, g: &Group, i: usize, c: &Ctx) {
    // By day the mauve stinger keeps deep, and comes up at night.
    let y = if a.species == Species::Stinger { lerp(-24.0, -3.5, smoothstep(0.3, 0.9, c.scene.night)) } else { g.at.y };
    let pulse = a.phase.sin().max(0.0);
    let to = g.at.with_y(y) + (m.home - g.good);
    let want = vec3((to.x - a.pos.x) * 0.1, (to.y - a.pos.y).clamp(-2.0, 2.0) * 0.12 + 0.25 * pulse - 0.08, (to.z - a.pos.z) * 0.1).clamp_length_max(k.fast);
    m.vel += (want - m.vel) * ease(c.dt, 0.8);
    let prev = a.pos;
    a.pos += m.vel * c.dt;
    hold(a, m, prev, (k.size * 0.8 + 0.5, k.size * 0.5 + 0.15), 15, i, c);
    a.phase = (a.phase + c.dt * TAU * 0.9 / (1.0 + k.size) * (0.8 + 0.4 * m.seed)).rem_euclid(TAU);
    a.stroke = 0.4 + 0.4 * pulse;
    a.pitch = 0.18 * (c.time * 0.23 + m.seed * 30.0).sin(); a.roll = 0.18 * (c.time * 0.19 + m.seed * 50.0).sin();
    a.yaw = wrap(a.yaw + c.dt * 0.05 * (m.seed - 0.5));
}
/// Lays an animal to the slope it is on.
pub(super) fn lie(a: &mut Animal, c: &Ctx) {
    let n = c.solid.land.normal(a.pos.x, a.pos.z);
    if !n.is_finite() || n.y < 0.2 { return; }
    let f = ahead(a.yaw); let r = vec3(-f.z, 0.0, f.x);
    a.pitch = (-n.dot(f) / n.y).atan().clamp(-1.0, 1.0); a.roll = (-n.dot(r) / n.y).atan().clamp(-1.0, 1.0);
}
/// Lies in the sand until someone is all but on it; then off, and down again elsewhere.
fn ray(a: &mut Animal, m: &mut Mind, k: &Kind, g: &Group, i: usize, c: &Ctx) {
    let dt = c.dt;
    m.since += dt; m.fear = (m.fear - dt * 0.3).max(0.0);
    let near = c.p.swimming && a.pos.distance(c.mid) < 2.6;
    if m.act == 0 {
        a.stroke *= 1.0 - ease(dt, 0.5);
        if near || m.since > 50.0 + 60.0 * m.seed {
            m.act = 1; m.since = 0.0; m.fear = if near { 1.0 } else { 0.0 };
            let way = if near { yaw_of(a.pos - c.mid) } else { m.seed * 40.0 + c.time };
            m.vel = ahead(way) * 0.5 + Vec3::Y * 0.4;
        } else if m.want == Vec3::ZERO { m.want = Vec3::Y; a.pos.y = m.bed + 0.06; lie(a, c); }
        return;
    }
    let back = (g.at - a.pos).with_y(0.0);
    let mut dir = m.vel.with_y(0.0).normalize_or_zero();
    if back.length() > 12.0 { dir = (dir + back.normalize_or_zero() * 2.0 * dt).normalize_or_zero(); }
    let down = m.since > 5.0 + 3.0 * m.seed;
    let (pace, over) = if down { (0.5, 0.0) } else { (1.0, 0.9) };
    let want = dir * lerp(k.slow, k.fast, m.fear) * pace + Vec3::Y * ((m.bed + over - a.pos.y) * 1.2).clamp(-0.6, 0.8);
    m.vel += (want - m.vel) * ease(dt, 0.4);
    let prev = a.pos;
    a.pos += m.vel * dt;
    hold(a, m, prev, (0.08, 0.4), 3, i, c);
    face(a, m, k, dt);
    if down && a.pos.y - m.bed < 0.12 { m.bed = c.ground(a.pos.x, a.pos.z); a.pos.y = m.bed + 0.06; m.act = 0; m.since = 0.0; m.vel = Vec3::ZERO; lie(a, c); }
}
/// What walks and sits on the ground: a while still, a while going.
fn bottom(a: &mut Animal, m: &mut Mind, k: &Kind, g: &Group, i: usize, c: &Ctx) {
    let dt = c.dt;
    let rest = match a.species { Species::Seahorse => 0.3, Species::Octopus | Species::CurledOctopus => 0.12, _ => 0.04 };
    if m.act == 0 { m.act = 1; m.since = m.seed * 6.0; a.pos.y = m.bed + rest; lie(a, c); }
    m.since -= dt; m.fear = (m.fear - dt * 0.5).max(0.0);
    let d = a.pos.distance_squared(c.mid);
    match a.species {
        // Shuts as a shadow falls on it.
        Species::Clam => { let open = if c.p.swimming && d < 2.2 * 2.2 { 0.0 } else { 1.0 }; a.stroke += (open - a.stroke) * ease(dt, if open < 0.5 { 0.15 } else { 2.5 }); return; }
        Species::Seahorse => { a.phase = (a.phase + dt * 5.0).rem_euclid(TAU); a.stroke = 0.3; a.pos = vec3(m.home.x, m.bed + rest + 0.06 * (c.time * 0.5 + m.seed * 20.0).sin(), m.home.z); a.pitch = 0.0; a.roll = 0.08 * (c.time * 0.7 + m.seed * 9.0).sin(); return; }
        _ => {}
    }
    if d > 40.0 * 40.0 { a.stroke = 0.0; return; }
    if c.p.swimming && d < 1.8 * 1.8 && k.fast > 0.1 { m.fear = 1.0; if m.act != 3 { m.act = 3; m.since = 1.5; a.yaw = wrap(yaw_of(a.pos - c.mid)); lie(a, c); } }
    if m.since <= 0.0 {
        let r = part(mix(i as u64, c.frame as u64));
        if m.act >= 2 { m.act = 1; m.since = 3.0 + 9.0 * r; } else {
            m.act = 2; m.since = 2.0 + 4.0 * r;
            let back = g.at - a.pos;
            a.yaw = if flat(back).length() > 5.0 { yaw_of(back) } else { wrap(part(mix(c.frame as u64, i as u64)) * TAU) };
            lie(a, c);
        }
    }
    if m.act < 2 { a.stroke *= 1.0 - ease(dt, 0.2); return; }
    let speed = lerp(k.slow, k.fast, m.fear);
    // A crab goes sideways.
    let crab = matches!(a.species, Species::ReefCrab | Species::RockCrab | Species::KingCrab);
    let q = a.pos + ahead(a.yaw + if crab { PI * 0.5 } else { 0.0 }) * speed * dt;
    let h = c.ground(q.x, q.z);
    if h > -1.0 || (h - m.bed).abs() > speed * dt * 1.6 + 0.01 { m.since = 0.0; return; }
    m.bed = h;
    a.pos = vec3(q.x, h + rest, q.z);
    if (i as u32).wrapping_add(c.frame) % 10 == 0 { let (p, r) = (a.pitch, a.roll); lie(a, c); a.pitch = lerp(p, a.pitch, 0.5); a.roll = lerp(r, a.roll, 0.5); }
    a.phase = (a.phase + dt * (3.0 + speed * 14.0)).rem_euclid(TAU);
    a.stroke += (1.0 - a.stroke) * ease(dt, 0.2);
}
/// Seals: round and about each other under the water, and up to hang upright at the top, looking.
fn seal(a: &mut Animal, m: &mut Mind, k: &Kind, g: &Group, i: usize, c: &Ctx, ev: &mut Events) {
    let dt = c.dt;
    m.since += dt;
    if m.act == 0 && m.since > 14.0 + 22.0 * m.seed { m.act = 1; m.since = 0.0; m.fear = 0.0; }
    if m.act == 1 {
        let top = c.sea(a.pos.x, a.pos.z);
        let prev = pursue(a, m, a.pos.with_y(top - 0.3), Vec3::ZERO, 2.4, 1.2, c);
        hold(a, m, prev, (0.4, 0.12), 7, i, c);
        let high = a.pos.y > top - 0.6;
        // A seal hangs upright to look; an otter lies on its back.
        let (nose, over) = if a.species == Species::Otter { (0.05, 3.0) } else { (if high { 1.25 } else { 0.8 }, 0.0) };
        a.pitch += (nose - a.pitch) * ease(dt, 0.5); a.roll += (over - a.roll) * ease(dt, 0.4);
        if high {
            a.yaw = wrap(a.yaw + wrap(yaw_of(c.p.eye - a.pos) - a.yaw) * ease(dt, 0.9));
            if m.fear == 0.0 { m.fear = 1.0; m.since = 0.0; ev.push(Event::Splash(a.pos.with_y(top), 0.12)); }
        }
        beat(a, k, 0.5, dt);
        if m.since > if m.fear > 0.0 { 6.0 } else { 14.0 } { m.act = 0; m.since = 0.0; m.vel.y = -1.5; }
        return;
    }
    let t = c.time * (0.5 + 0.2 * m.seed) + m.seed * 50.0;
    let mut to = g.at + vec3(t.cos() * k.reach, 1.6 * (t * 1.7).sin(), (t * 1.3).sin() * k.reach);
    if c.p.swimming && a.pos.distance(c.mid) < 2.5 { to = a.pos + (a.pos - c.mid) * 3.0; }
    let prev = pursue(a, m, to, ahead(g.yaw) * g.speed, k.fast * 0.7, 0.9, c);
    hold(a, m, prev, (0.5, 0.35), 7, i, c);
    face(a, m, k, dt);
}
/// Flying fish: hard for the top, out on spread fins, a long flat glide, and in again. True once it is done with.
fn flier(a: &mut Animal, m: &mut Mind, k: &Kind, i: usize, c: &Ctx, ev: &mut Events) -> bool {
    let dt = c.dt;
    m.since += dt;
    let top = c.sea(a.pos.x, a.pos.z); let prev = a.pos;
    let off = m.since > 0.0;
    match m.act {
        0 => m.vel = ahead(a.yaw) * if off { 7.0 } else { 2.0 } + Vec3::Y * if off { 5.5 } else { 0.0 },
        1 => { let lift = if m.since < 2.0 + 2.5 * m.seed { (top + 0.7 + 0.5 * m.seed - a.pos.y) * 3.0 } else { -2.0 }; m.vel.y += (lift.clamp(-2.0, 2.4) - m.vel.y) * ease(dt, 0.35); }
        _ => { m.vel += (ahead(a.yaw) * 3.0 - Vec3::Y * 1.2 - m.vel) * ease(dt, 0.3); a.scale *= 1.0 - ease(dt, 0.9); }
    }
    a.pos += m.vel * dt;
    if m.act == 0 && a.pos.y > top { m.act = 1; m.since = 0.0; m.vel = ahead(a.yaw) * (10.0 + 3.0 * m.seed) + Vec3::Y * 2.4; ev.push(Event::Splash(a.pos, 0.12)); }
    else if m.act == 1 && a.pos.y < top { m.act = 2; m.since = 0.0; m.vel *= 0.5; ev.push(Event::Splash(a.pos, 0.12)); }
    face(a, m, k, dt);
    if m.act == 1 { a.stroke = 0.05; }
    if m.act != 1 || (i as u32).wrapping_add(c.frame) & 1 == 0 { let h = c.ground(a.pos.x, a.pos.z); if h > -0.8 { a.pos = prev; return true; } a.pos.y = a.pos.y.max(h + 0.3); }
    m.act == 2 && m.since > 2.5
}
/// Birds: wheel over whatever is adrift, plunge on a ball near the top, and sit out the night on the water or the shore.
#[allow(clippy::too_many_arguments)]
fn bird(a: &mut Animal, m: &mut Mind, k: &Kind, g: &Group, i: usize, c: &Ctx, shoal: Option<Vec3>, ev: &mut Events) {
    let dt = c.dt;
    m.since += dt;
    if (i as u32).wrapping_add(c.frame) & 7 == 0 { let on = a.pos + m.vel * 0.4; m.bed = c.ground(a.pos.x, a.pos.z).max(c.ground(on.x, on.z)); }
    let sea = c.sea(a.pos.x, a.pos.z); let under = m.bed.max(sea);
    let night = c.scene.night > 0.6 && !g.leave;
    match m.act {
        // Folded, and down like a dart.
        1 => {
            let Some(at) = shoal.filter(|_| m.since < 8.0 && m.bed < -2.5) else { m.act = 0; m.since = 0.0; return };
            let aim = vec3(at.x + (m.seed - 0.5) * 3.0, -3.0, at.z + (part(mix(m.member as u64, 9)) - 0.5) * 3.0);
            let speed = (m.vel.length() + 12.0 * dt).min(k.fast);
            m.vel += ((aim - a.pos).normalize_or_zero() * speed - m.vel) * ease(dt, 0.15);
            a.pos += m.vel * dt;
            if a.pos.y < sea { ev.push(Event::Splash(a.pos.with_y(sea), 0.35)); m.act = 2; m.since = 0.0; m.vel *= 0.35; }
            face(a, m, k, dt); a.stroke = 0.0;
            return;
        }
        // Under, a moment, and up to the top.
        2 => {
            m.vel += (ahead(a.yaw) * 0.6 + Vec3::Y * if m.since < 0.5 { -0.6 } else { 2.6 } - m.vel) * ease(dt, 0.35);
            a.pos += m.vel * dt;
            a.pos.y = a.pos.y.max(m.bed + 0.4);
            if (m.since > 0.5 && a.pos.y >= sea) || m.since > 4.0 { a.pos.y = sea + 0.05; m.act = 3; m.since = 0.0; }
            return face(a, m, k, dt);
        }
        // Sits: on the water it rides the swell, on the land it stands.
        3 => {
            let dry = m.bed > 0.25;
            m.vel = if dry { Vec3::ZERO } else { ahead(a.yaw) * 0.1 };
            a.pos += m.vel * dt;
            a.pos.y = if dry { m.bed } else { sea.max(m.bed) } + 0.05;
            a.pitch *= 1.0 - ease(dt, 0.3); a.roll *= 1.0 - ease(dt, 0.3); a.stroke *= 1.0 - ease(dt, 0.15);
            if (!night && m.since > 5.0 + 6.0 * m.seed) || a.pos.distance(c.p.pos) < 5.0 { m.act = 0; m.since = -8.0; m.vel = ahead(a.yaw) * 4.0 + Vec3::Y * 3.0; }
            return;
        }
        _ => {}
    }
    // Wheeling.
    let land = night && m.since > 0.0;
    let t = c.time * (0.42 + 0.12 * m.seed) * if g.seed > 0.5 { 1.0 } else { -1.0 } + m.member as f32 * 1.9;
    let r = k.reach * (0.55 + 0.6 * m.seed) * if land { 0.5 } else { 1.0 };
    let y = if land { under - 1.0 } else { (g.at.y + 4.0 * (c.time * 0.21 + m.seed * 20.0).sin()).max(under + 4.0) };
    let to = vec3(g.at.x + t.cos() * r, y, g.at.z + t.sin() * r);
    let want = ((to - a.pos) * 0.9).clamp_length(k.slow * 0.75, k.slow * 1.25);
    m.vel += (want - m.vel) * ease(dt, 0.7);
    m.vel.y = m.vel.y.clamp(-4.0, 3.0);
    a.pos += m.vel * dt;
    // Not into the top of a hill, nor the sea.
    let least = under + if land { 0.05 } else { 1.5 };
    if a.pos.y < least { a.pos.y = (a.pos.y + 4.0 * dt).min(least).max(under + 0.05); m.vel.y = m.vel.y.max(0.0); }
    if land && a.pos.y < under + 0.4 { m.act = 3; m.since = 0.0; }
    let climb = m.vel.y;
    face(a, m, k, dt);
    // It beats its wings to climb, and glides the rest.
    let work = if climb > 0.3 || (c.time * 0.3 + m.seed * 9.0).sin() > 0.75 { 0.9 } else { 0.06 };
    a.stroke += (work - a.stroke) * ease(dt, 0.2);
    if let Some(at) = shoal && a.species != Species::Gull && m.since > 5.0 && a.pos.y > 7.0 && m.bed < -5.0 && flat(a.pos).distance(flat(at)) < 14.0 && part(mix(i as u64, c.frame as u64)) < dt * 0.7 { m.act = 1; m.since = 0.0; }
}
