//! What walks the land after dark (lurkers.ts). At dusk they stand and watch; at night they come for anyone ashore, slower than a
//! walk, from more than one side. They will not stand in a light, nor go down to the wet sand, nor touch what floats; by day
//! there is nothing to see. Nobody is taken in the moment they land, and the way back to the water is left open.
use super::{kinds::*, *};
#[derive(Clone, Copy, Debug)]
pub(super) struct Haunt { /// Seconds the player has been ashore.
    ashore: f32, rest: f32, call: f32, try_in: f32 }
impl Default for Haunt { fn default() -> Self { Self { ashore: 0.0, rest: 0.0, call: 3.0, try_in: 0.0 } } }
/// The least land under them, metres over the sea; how near is a touch, and the seconds it takes to land. They stand still to
/// reach, so whoever keeps walking is past them.
pub(super) const DRY: f32 = 0.75;
const TOUCH: f32 = 1.15;
const REACHING: f32 = 0.8;
/// Seconds ashore before they come, seconds each stands first, and seconds the shore is left alone after a blow.
const GRACE: f32 = 9.0;
const RISE: f32 = 5.0;
const REST: f32 = 18.0;
/// Seconds they hang back when the light that held them goes out.
const DAZE: f32 = 1.5;
const APART: f32 = 2.6;
const SIGHT: f32 = 70.0;
const WATCH: u8 = 0;
const COME: u8 = 1;
const FLEE: u8 = 2;
/// Whether a point is inside somebody's light, the hand's own among them.
fn bright(c: &Ctx, p: Vec3, more: f32) -> bool { light(c, p, more).is_some() }
fn light(c: &Ctx, p: Vec3, more: f32) -> Option<(Vec3, f32)> {
    let held = (c.p.light > 0.0).then_some((c.p.pos, c.p.light));
    c.scene.lights.iter().copied().chain(held).find(|(q, r)| *r > 0.0 && flat(*q).distance_squared(flat(p)) < (r + more) * (r + more) && (q.y - p.y).abs() < r + 4.0)
}
impl Life {
    pub(super) fn haunting(&mut self, c: &Ctx, ev: &mut Events) -> Option<Blow> {
        self.haunt.ashore = if c.p.ashore { self.haunt.ashore + c.dt } else { 0.0 };
        let dark = c.scene.night > 0.55; let day = c.scene.night < 0.15;
        if self.many[Species::Gaunt.n()] == 0 {
            self.haunt.try_in -= c.dt;
            if !day && self.haunt.try_in <= 0.0 && self.time > self.haunt.rest && !c.p.aboard { self.haunt.try_in = 1.5; self.rise(c); }
            if self.many[Species::Gaunt.n()] == 0 { return None; }
        }
        let mut blow = None; let mut gone = None; let (mut near, mut nearest) = (None, 90.0f32);
        let k = kind(Species::Gaunt);
        for i in 0..self.animals.len() {
            if self.animals[i].species != Species::Gaunt { continue; }
            let (mut a, mut m) = (self.animals[i], self.minds[i]);
            m.since += c.dt;
            let to = c.p.pos - a.pos; let d = flat(to).length(); let dir = to.with_y(0.0).normalize_or(ahead(a.yaw));
            if (day || d > 110.0) && m.act != FLEE { m.act = FLEE; m.since = 0.0; }
            let was = a.pos; let pace;
            if m.act == FLEE {
                // Back up into the dark, and not there when looked for.
                let up = c.solid.land.normal(a.pos.x, a.pos.z).with_y(0.0).normalize_or_zero();
                let out = (-dir - up * 0.5).normalize_or(-dir);
                pace = k.fast * 1.6;
                for turn in [0.0f32, 0.6, -0.6, 1.2, -1.2] { if stride(&mut a, &mut m, ahead(yaw_of(out) + turn), pace * c.dt, c) { break; } }
                if (m.since > 3.0 && c.hidden(a.pos, (14.0, 45.0))) || m.since > 12.0 { gone = Some(i); }
                if m.since > 10.0 { a.scale *= 1.0 - ease(c.dt, 0.6); }
            } else {
                let hunting = dark && c.p.ashore && self.haunt.ashore > GRACE && m.since > RISE;
                // At night they come along the shore after someone in the water, as far as the land goes.
                let following = dark && !c.p.ashore && !c.p.aboard && d < SIGHT;
                m.act = if hunting || following { COME } else { WATCH };
                pace = if hunting { k.fast * (1.0 + 0.12 * c.scene.rough.clamp(0.0, 1.0)) } else if following { k.slow * 0.8 } else { 0.0 };
                // `fear` runs down the moment they hang back; `want.x` is whether a light is holding them.
                m.fear = (m.fear - c.dt).max(0.0);
                let lit = light(c, a.pos, 0.3);
                if m.want.x > 0.0 && lit.is_none() && !bright(c, a.pos, 1.2) { m.fear = DAZE; m.want.x = 0.0; }
                if let Some((q, r)) = lit {
                    // A light has come to them: they back out of it, to its edge and no farther.
                    m.want.x = 1.0;
                    if flat(q).distance(flat(a.pos)) < r { let out = (a.pos - q).with_y(0.0).normalize_or(-dir); let step = k.fast * 1.5 * c.dt; for turn in [0.0f32, 0.8, -0.8] { if stride(&mut a, &mut m, ahead(yaw_of(out) + turn), step, c) { break; } } }
                } else if pace > 0.0 && m.fear <= 0.0 && m.want.y <= 0.0 && d > TOUCH * 0.7 {
                    // Not all in a line: each from its own side until it is near.
                    let lean = (m.seed - 0.5) * 1.4 * smoothstep(5.0, 18.0, d);
                    for turn in [lean, lean + 0.7, lean - 0.7] {
                        let way = ahead(yaw_of(dir) + turn); let on = a.pos + way * pace * c.dt;
                        let crowd = self.animals.iter().enumerate().any(|(j, o)| j != i && o.species == Species::Gaunt && flat(o.pos).distance(flat(on)) < 0.9 && flat(o.pos).distance(flat(c.p.pos)) < d);
                        if bright(c, on, 0.3) { m.want.x = 1.0; continue; }
                        if !crowd && stride(&mut a, &mut m, way, pace * c.dt, c) { break; }
                    }
                }
                a.yaw = wrap(a.yaw + wrap(yaw_of(dir) - a.yaw) * ease(c.dt, 0.5));
                // It must stand over them for a moment: there is time to step away.
                let at = hunting && d < TOUCH && to.y.abs() < 1.5 && m.fear <= 0.0 && !bright(c, c.p.pos, 0.0) && !c.p.creative;
                m.want.y = if at { m.want.y + c.dt } else { (m.want.y - c.dt * 2.0).max(0.0) };
                if m.want.y > REACHING && blow.is_none() { blow = Some(Blow::Gaunt); }
                if d < nearest { nearest = d; near = Some(i); }
            }
            let went = a.pos.distance(was);
            a.phase = (a.phase + went * 2.4 + c.dt * 0.4).rem_euclid(TAU);
            let work = if m.want.y > 0.0 { 1.0 } else if went > 0.0 { 0.25 + 0.4 * (pace / k.fast).min(1.5) } else { 0.04 };
            a.stroke += (work - a.stroke) * ease(c.dt, 0.25);
            a.pitch = 0.0; a.roll = 0.04 * (c.time * 0.7 + m.seed * 20.0).sin();
            self.animals[i] = a; self.minds[i] = m;
            if let Some(g) = self.groups.get_mut(m.group as usize) { g.at = a.pos; }
        }
        self.haunt.call -= c.dt;
        if let Some(a) = near.and_then(|i| self.animals.get(i)) && self.haunt.call <= 0.0 {
            ev.push(Event::Sound(Cue::GauntCall, Some(a.pos), (1.0 - nearest / 100.0).clamp(0.15, 1.0)));
            self.haunt.call = self.rng.range(9.0, 19.0);
        }
        if blow.is_some() {
            // One blow and they draw back: the shore is left alone for a while.
            self.haunt.rest = self.time + REST; self.haunt.ashore = 0.0;
            for (a, m) in self.animals.iter().zip(&mut self.minds) { if a.species == Species::Gaunt { m.act = FLEE; m.since = 0.0; m.want = Vec3::ZERO; } }
        }
        if let Some(i) = gone { self.remove(i); if self.many[Species::Gaunt.n()] == 0 { self.haunt.rest = self.haunt.rest.max(self.time + 5.0); } }
        blow
    }
    /// Stands them up on the land round about, out of the light, inland of whoever is there.
    fn rise(&mut self, c: &Ctx) {
        let k = kind(Species::Gaunt);
        if self.animals.len() + k.n.1 as usize > MOST { return; }
        let h0 = c.ground(c.p.pos.x, c.p.pos.z);
        // Down the slope is the water, and the way out.
        let sea = c.solid.land.normal(c.p.pos.x, c.p.pos.z).with_y(0.0).normalize_or_zero();
        let mut spots = [Vec3::ZERO; 5]; let mut n = 0;
        let turn = self.rng.f() * TAU;
        for j in 0..48 {
            if n >= spots.len() { break; }
            let dir = ahead(turn + j as f32 * 2.399_963); let r = k.ring.0 + (j as f32 / 48.0) * 22.0;
            if c.p.ashore && dir.dot(sea) > 0.35 { continue; }
            let q = c.p.pos + dir * r; let h = c.ground(q.x, q.z); let p = q.with_y(h);
            if h < DRY + 0.4 || h - h0.max(0.0) > 30.0 || c.solid.land.normal(q.x, q.z).y < 0.7 || bright(c, p, 2.0) || c.solid.inside(p + Vec3::Y) || spots[..n].iter().any(|s| s.distance(p) < APART * 1.6) || !c.hidden(p, k.ring) { continue; }
            spots[n] = p; n += 1;
        }
        if n == 0 { return; }
        let gi = self.group(Species::Gaunt, spots[0], 0.0);
        for p in &spots[..n] { let yaw = yaw_of(c.p.pos - *p); self.add(gi, *p, yaw, p.y); }
    }
}
/// One step over the ground, if it is dry, not too steep and not into anything.
fn stride(a: &mut Animal, m: &mut Mind, dir: Vec3, step: f32, c: &Ctx) -> bool {
    let q = a.pos + dir * step; let h = c.ground(q.x, q.z);
    if h < DRY || (h - m.bed).abs() > step * 1.5 + 0.02 { return false; }
    // Walls are asked after only now and then: the ground every step.
    if (a.id.wrapping_add(c.frame)) % 5 == 0 { let on = q + dir * 0.5; if c.solid.works.inside(on.with_y(h + 1.0)) { return false; } }
    m.bed = h; a.pos = vec3(q.x, h, q.z);
    true
}
