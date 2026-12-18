//! What flies over the land. Parrots keep to two trees and go between them in a flock, at their hour or when someone comes
//! under them; bats pour out of their roost at dusk, one after another, hunt the dark over whoever is about, and are gone by day.
use super::{kinds::*, swim::{face, grow}, *};
const PERCHED: u8 = 0;
const FLYING: u8 = 1;
/// Not yet out of the roost.
const WAITING: u8 = 2;
impl Life {
    /// Puts a flock on its perch, or a colony in its roost: `perch` is the two places it knows.
    pub(super) fn roost(&mut self, gi: usize, count: u16, perch: [Vec3; 2], c: &Ctx) {
        let Some(g) = self.groups.get_mut(gi) else { return };
        let bat = g.sp == Species::Bat;
        g.at = perch[0]; g.good = perch[0]; g.goal = perch[1]; g.act = 0; g.since = self.time; g.next = self.time + 12.0 + 30.0 * g.seed;
        for n in 0..count {
            let p = perch[0] + if bat { Vec3::ZERO } else { self.ball() * vec3(1.3, 0.6, 1.3) };
            let bed = c.ground(p.x, p.z); let yaw = self.rng.f() * TAU;
            if self.add(gi, p.with_y(p.y.max(bed + 0.3)), yaw, bed) { self.newest(|m| { m.home = p - perch[0]; m.want = p; m.act = if bat { WAITING } else { PERCHED }; m.since = -(n as f32) * 0.22; }); }
        }
    }
    pub(super) fn wings(&mut self, c: &Ctx) {
        let dt = c.dt; let mut gone = None;
        let fire = (self.fright.2 > self.time).then_some((self.fright.0, self.fright.1));
        for gi in 0..self.groups.len() {
            let mut g = self.groups[gi];
            if !g.on || kind(g.sp).way != Way::Wing { continue; }
            if g.sp == Species::Bat {
                // Out over whoever is about, never far from home; and home with the light.
                if c.scene.night < 0.35 && !g.kept { g.leave = true; }
                let over = if g.leave { g.good } else { let to = (c.p.pos + Vec3::Y * 8.0 - g.good).clamp_length_max(70.0); g.good + to.with_y(to.y.max(5.0)) };
                g.at += (over - g.at).clamp_length_max(6.0 * dt);
            } else {
                // From one tree to the other: at their hour, or when someone comes under them, or at a fire.
                let under = flat(c.p.pos).distance(flat(g.at)) < 6.0 && c.p.vel.length() > 1.5 && !c.p.aboard;
                let burnt = fire.is_some_and(|(q, r)| q.distance(g.at) < r + 6.0);
                if g.act == 0 && (self.time > g.next || under || burnt) && c.scene.night < 0.7 { g.act = 1; g.since = self.time; std::mem::swap(&mut g.at, &mut g.goal); g.next = self.time + 25.0 + 40.0 * self.rng.f(); }
                if g.act == 1 && self.time - g.since > 4.0 && !self.minds.iter().zip(&self.animals).any(|(m, a)| m.group as usize == gi && m.act == FLYING && kind(a.species).way == Way::Wing) { g.act = 0; }
            }
            self.groups[gi] = g;
        }
        for i in 0..self.animals.len() {
            let sp = self.animals[i].species; let k = kind(sp);
            if k.way != Way::Wing { continue; }
            let (mut a, mut m) = (self.animals[i], self.minds[i]);
            let Some(g) = self.groups.get(m.group as usize).copied() else { continue };
            m.since += dt;
            // What is under it, and what it is about to be over: a hill comes up fast.
            let on = m.act != WAITING && m.act != PERCHED;
            if on && (i as u32).wrapping_add(c.frame) & 1 == 0 { let (p, q, r) = (a.pos, a.pos + m.vel * 0.18, a.pos + m.vel * 0.42); m.bed = c.ground(p.x, p.z).max(c.ground(q.x, q.z)).max(c.ground(r.x, r.z)).max(c.sea(p.x, p.z)); }
            let bat = sp == Species::Bat;
            if m.act == WAITING {
                // In the dark of the roost: not to be seen until its turn comes.
                a.pos = g.good; a.scale = 0.05; a.pose = FLY;
                if m.since > 0.0 && !g.leave { m.act = FLYING; m.since = 0.0; m.vel = ahead(m.seed * TAU) * 3.0 + Vec3::Y * 4.0; }
                if g.leave { gone = Some(i); }
                self.animals[i] = a; self.minds[i] = m; continue;
            }
            grow(&mut a, &mut m, k, dt);
            if m.act == PERCHED {
                a.pos = m.want; a.pose = STAND; a.pitch = 0.0; a.roll = 0.0;
                a.stroke *= 1.0 - ease(dt, 0.2);
                // It shifts about, and looks down at who is there.
                a.yaw = wrap(a.yaw + wrap(yaw_of(c.p.pos - a.pos) + (m.seed - 0.5) * 2.0 - a.yaw) * ease(dt, 2.0));
                if g.act == 1 && self.time - g.since > 0.25 * m.member as f32 && m.want.distance(g.at + m.home) > 1.0 { m.act = FLYING; m.since = 0.0; m.vel = Vec3::Y * 3.0 + ahead(a.yaw) * 2.0; }
                self.animals[i] = a; self.minds[i] = m; continue;
            }
            let to = if bat {
                // Round and about, never straight for long.
                let t = c.time * (0.9 + 0.5 * m.seed) + m.member as f32 * 1.7; let r = k.reach * (0.3 + 0.7 * m.seed);
                if g.leave { g.good } else { g.at + vec3(t.cos() * r, 2.5 * (t * 2.3).sin() + 1.5 * (t * 5.1 + m.seed * 9.0).sin(), (t * 1.3).sin() * r) }
            } else { g.at + m.home };
            let off = to - a.pos; let d = off.length();
            let most = if bat { lerp(k.slow, k.fast, m.seed) } else { k.fast.min(k.slow + d * 0.6) };
            let want = (off * 1.4).clamp_length(k.slow.min(d * 2.0), most);
            m.vel += (want - m.vel) * ease(dt, if bat { 0.35 } else { 0.5 });
            a.pos += m.vel * dt;
            // Not into the hill, nor the sea.
            if a.pos.y < m.bed + 1.2 { a.pos.y = (a.pos.y + 6.0 * dt).min(m.bed + 1.2).max(m.bed + 0.3); m.vel.y = m.vel.y.max(1.0); }
            face(&mut a, &m, k, dt);
            a.pose = FLY; a.stroke += (0.95 - a.stroke) * ease(dt, 0.2);
            a.phase = (a.phase + dt * if bat { 22.0 } else { 14.0 }).rem_euclid(TAU);
            if !bat && d < 0.7 && g.act == 1 { m.act = PERCHED; m.since = 0.0; m.vel = Vec3::ZERO; m.want = to; }
            if bat && g.leave && d < 2.5 { gone = Some(i); }
            self.animals[i] = a; self.minds[i] = m;
        }
        if let Some(i) = gone { self.remove(i); }
    }
}
