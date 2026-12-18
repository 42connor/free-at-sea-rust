//! Where each group is going: a middle that travels through deep enough water, near enough to the player to be met.
use super::{kinds::*, *};
impl Life {
    pub(super) fn lead(&mut self, c: &Ctx, ev: &mut Events) {
        let ball = self.groups.iter().find(|g| g.on && !g.leave && kind(g.sp).way == Way::Ball).map(|g| g.at);
        let near = |p: Vec3| c.scene.shelters.iter().filter(|s| s.is_finite()).min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))).copied();
        let adrift = near(c.p.pos).filter(|s| s.distance(c.p.pos) < 90.0);
        for gi in 0..self.groups.len() {
            let mut g = self.groups[gi];
            if !g.on { continue; }
            let k = kind(g.sp);
            match k.way {
                // Under a thing that floats and drifts: they go with it, and scatter if it goes.
                Way::Reef if g.shelter => match near(g.at) { Some(s) if s.distance(g.at) < 14.0 => g.at = s, _ => g.leave = true },
                Way::Ball | Way::Roam | Way::Jelly | Way::Seal | Way::Shark => {
                    let hunter = matches!(g.sp, Species::Tuna | Species::Sailfish | Species::Swordfish);
                    let pace = match k.way { Way::Ball => 0.45, Way::Jelly => 0.12, Way::Seal => 0.8, _ => k.slow };
                    let pace = if g.leave { (pace * 2.0).max(1.0).min(k.fast) } else { pace };
                    g.speed += (pace - g.speed) * ease(c.dt, 1.5);
                    let to = flat(g.goal) - flat(g.at);
                    if g.leave { let out = (flat(g.at) - flat(c.p.pos)).normalize_or_zero(); g.goal = g.at + vec3(out.x, 0.0, out.y) * 60.0; }
                    else if self.time > g.next || to.length() < 4.0 {
                        g.next = self.time + self.rng.range(18.0, 45.0);
                        let a = self.rng.f() * TAU; let r = self.rng.range(0.15, 0.85) * k.ring.1;
                        g.goal = c.p.pos + vec3(a.cos() * r, 0.0, a.sin() * r);
                        // What hunts in schools goes through the ball, and through it again.
                        if let (true, Some(b)) = (hunter, ball) { g.goal = b + (b - g.at).with_y(0.0).normalize_or_zero() * 14.0; g.next = self.time + 9.0; }
                        g.until = -self.rng.range(k.depth.0, k.depth.1);
                    }
                    self.course(gi, &mut g, k, 0.5, c);
                    let bed = c.about(g.at.x, g.at.z);
                    let room = if k.way == Way::Ball { shoal::girth(k, g.n) + 0.5 } else { k.size * 0.3 + 0.8 };
                    let mut y = g.until.min(-k.depth.0);
                    // What lives in the dark comes up with it.
                    let up = smoothstep(0.3, 0.9, c.scene.night);
                    if g.sp == Species::Lanternfish { y = lerp(-27.0, -5.0, up); } else if g.sp == Species::GiantSquid { y = lerp(-38.0, -12.0, up); }
                    if let (true, Some(b)) = (hunter, ball) { y = b.y; }
                    // Hunted from under, a ball is driven up against the top.
                    if k.way == Way::Ball && self.many[Species::Tuna.n()] + self.many[Species::Sailfish.n()] > 0 { y = y.max(-5.0); }
                    let y = y.max(bed + room).min(c.trough * 0.7 - room * 0.7);
                    g.at.y += ((y - g.at.y) * 0.25).clamp(-0.6, 0.6) * c.dt;
                }
                Way::Bird => {
                    // Over what is adrift, or over a ball at the top, or about the player.
                    let gull = g.sp == Species::Gull;
                    let over = if gull { adrift.unwrap_or(c.p.pos) } else if g.sp == Species::Albatross && c.p.aboard { c.p.pos - c.p.vel.with_y(0.0).normalize_or_zero() * 14.0 } else { ball.filter(|b| b.distance(c.p.pos) < 120.0).unwrap_or(c.p.pos) };
                    let t = c.time * 0.05 + g.seed * 60.0;
                    let mut to = over + vec3(t.cos(), 0.0, (t * 1.3).sin()) * if gull { 16.0 } else { 10.0 };
                    if g.leave { to = g.at + (g.at - c.p.pos).with_y(0.0).normalize_or(Vec3::X) * 50.0; }
                    let step = (to - g.at).with_y(0.0).clamp_length_max(7.0);
                    g.at += step * c.dt * if step.length() < 2.0 { 0.4 } else { 1.0 };
                    g.at.y += ((-k.depth.0 * (0.4 + 0.4 * g.seed) + c.about(g.at.x, g.at.z).max(0.0)) - g.at.y) * ease(c.dt, 3.0);
                }
                Way::Flier => if let Some(a) = self.animals.iter().zip(&self.minds).find(|(_, m)| m.group as usize == gi).map(|(a, _)| a.pos) { g.at = a; },
                _ => {}
            }
            self.groups[gi] = g;
        }
        self.gull -= c.dt;
        if self.gull <= 0.0 {
            self.gull = self.rng.range(7.0, 18.0);
            let far = |a: &Animal| a.pos.distance(c.p.pos);
            if c.scene.night < 0.5 && let Some(a) = self.animals.iter().filter(|a| a.species == Species::Gull && far(a) < 110.0).min_by(|a, b| far(a).total_cmp(&far(b))) { ev.push(Event::Sound(Cue::GullCry, Some(a.pos), (1.0 - far(a) / 120.0).clamp(0.1, 0.8))); }
        }
    }
    /// Takes a group's middle on toward its goal, turning away from the shallows before it is in them.
    pub(super) fn course(&mut self, gi: usize, g: &mut Group, k: &Kind, turn: f32, c: &Ctx) {
        let to = flat(g.goal) - flat(g.at);
        if to.length() > 0.5 { let off = wrap(to.y.atan2(to.x) - g.yaw); g.yaw = wrap(g.yaw + off.clamp(-turn * c.dt, turn * c.dt)); }
        if (gi as u32).wrapping_add(c.frame) & 7 == 0 {
            let far = 4.0 + g.speed * 3.5 + k.size; let need = -k.water * 0.75;
            let deep = |yaw: f32| { let q = g.at + ahead(yaw) * far; c.about(q.x, q.z) };
            if deep(g.yaw) > need {
                let mut best = (g.yaw + PI, deep(g.yaw + PI));
                for o in [2.3f32, -2.3, 1.5, -1.5, 0.7, -0.7] { let h = deep(g.yaw + o); if h < need || h < best.1 { best = (g.yaw + o, h); } }
                // Round to the nearest way that is deep, and on that way for a while.
                g.yaw = wrap(g.yaw + wrap(best.0 - g.yaw) * 0.35);
                g.goal = g.at + ahead(best.0) * 30.0; g.next = g.next.max(self.time + 5.0);
            }
            if k.way != Way::Jelly { if c.about(g.at.x, g.at.z) > -k.water * 0.55 { g.at.x = g.good.x; g.at.z = g.good.z; g.yaw = wrap(g.yaw + 1.3); } else { g.good = g.at; } }
        }
        g.at += ahead(g.yaw) * g.speed * c.dt;
    }
}
