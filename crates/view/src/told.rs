//! What happened, as it is seen: every event that has a picture, and what goes on by itself (breath, spray, smoke, steps in the shallows).
use crate::View;
use fas_core::{body::Mode, event::{Cue, Event}, game::Game, ids::{Tool, VesselId, VillageProp}, math::{PI, ahead}, solid::On, vessel};
use glam::{Vec3, vec2, vec3, vec4};

const GOLD: Vec3 = vec3(1.0, 0.78, 0.35);

impl View {
    fn glitter(&mut self, at: Vec3, n: usize, color: Vec3) {
        for _ in 0..n { let v = self.spray.jit(0.7); self.spray.mote(at + v * 0.3, vec3(v.x, v.y.abs() + 0.5, v.z), 0.022, color.extend(0.9), 1.4); }
    }
    fn bubbles(&mut self, at: Vec3, n: usize, fast: f32, size: f32) {
        for _ in 0..n { let v = self.spray.jit(fast); self.spray.bubble(at + v * 0.2, v, size); }
    }
    fn sparks(&mut self, at: Vec3, n: usize, size: f32) {
        for _ in 0..n { let v = self.spray.jit(0.8); self.spray.spark(at, vec3(v.x, 0.9 + v.y, v.z), size, 1.1); }
    }
    pub(crate) fn told(&mut self, g: &Game, events: &[Event]) {
        let b = &g.body;
        let front = b.eye() + b.look() * 0.9;
        let top = |p: Vec3| p.with_y(g.water().height(p.x, p.z));
        for e in events {
            match e {
                Event::Splash(at, f) => self.spray.splash(*at, *f),
                Event::Burst(at, c, n) => { let under = at.y < top(*at).y; self.spray.burst(*at, *c, *n, under); }
                Event::Shake(k) => self.eye.knock(*k),
                Event::Fade(_, s) => self.fade = (s.clamp(0.2, 8.0), s.clamp(0.2, 8.0)),
                Event::Took(_, _, at) => { self.fist.take(); self.glitter(*at, 5, vec3(0.95, 0.92, 0.8)); }
                Event::Ate(_) | Event::Stowed => self.fist.take(),
                Event::Planted => {
                    self.fist.take();
                    let p = b.pos + ahead(b.yaw);
                    self.spray.burst(p.with_y(g.land.height(p.x, p.z) + 0.05), vec3(0.22, 0.14, 0.08), 10, b.under);
                }
                Event::LitLight => self.sparks(front + Vec3::Y * 0.1, 8, 0.015),
                Event::DrainedRoom => self.bubbles(front, 24, 1.5, 0.03),
                Event::GotRelic(_) | Event::MythDone(_) | Event::ChapterClosed(_) => self.glitter(front, 40, GOLD),
                Event::MythMet(_) => self.eye.knock(0.35),
                Event::Upgraded(..) | Event::Learned(_) | Event::Made(_) => self.glitter(front + b.look(), 14, GOLD),
                Event::ClearedTrash(_) => self.glitter(front, 6, vec3(0.5, 0.9, 0.7)),
                Event::SharkTurned => { self.bubbles(front, 18, 1.8, 0.03); self.eye.knock(0.4); }
                Event::LostLife(_) => self.eye.knock(0.6),
                Event::Sound(cue, at, k) => self.heard(g, *cue, *at, *k),
                _ => {}
            }
        }
    }
    /// Sounds that are seen too.
    fn heard(&mut self, g: &Game, cue: Cue, at: Option<Vec3>, k: f32) {
        let b = &g.body;
        let front = b.eye() + b.look() * 0.9;
        let top = |p: Vec3| p.with_y(g.water().height(p.x, p.z));
        match (cue, at) {
            (Cue::Thunder, _) => self.stroke = (0.0, (0.35 + 0.65 * k).clamp(0.0, 1.0)),
            (Cue::Breach, Some(p)) => self.spray.splash(top(p), 1.8),
            // A whale's blow: a tall soft plume.
            (Cue::Whale, Some(p)) if p.y > -3.0 => for _ in 0..14 { let v = self.spray.jit(0.5); self.spray.smoke(top(p) + Vec3::Y * 0.5, vec3(v.x, 4.5 + v.y * 3.0, v.z), 1.1, vec4(0.92, 0.95, 1.0, 0.35), 2.2); },
            (Cue::Dive, _) => self.bubbles(b.eye(), 22, 1.0, 0.03),
            (Cue::Surface, _) => self.spray.splash(top(b.pos), 0.3),
            (Cue::Stroke, _) => if b.under { self.bubbles(front, 3, 0.4, 0.015) } else { self.spray.ring(vec2(b.pos.x, b.pos.z), 0.35) },
            (Cue::Bump | Cue::Hull | Cue::Crack, _) => {
                if let Some(p) = at { self.spray.burst(p, vec3(0.5, 0.38, 0.25), (10.0 * k) as u8 + 4, false); }
                self.eye.knock(0.4 * k);
            }
            (Cue::Bite, _) => self.bubbles(front, 16, 1.4, 0.03),
            (Cue::Leak, Some(p)) => for _ in 0..8 { let v = self.spray.jit(0.8); self.spray.drop(p, v + Vec3::Y, 0.03, 0.9); },
            (Cue::Net | Cue::Spear | Cue::Strike, _) if b.wet => self.bubbles(front, 8, 0.9, 0.02),
            (Cue::FireLit, _) => if let Some(f) = g.fires.iter().min_by(|x, y| x.0.distance_squared(b.pos).total_cmp(&y.0.distance_squared(b.pos))) { self.sparks(f.0 + Vec3::Y * 0.3, 26, 0.025); },
            (Cue::Cut | Cue::Pry | Cue::Chip, None) => self.spray.burst(front, vec3(0.45, 0.42, 0.36), 5, b.under),
            _ => {}
        }
    }
    /// What goes on of itself.
    pub(crate) fn breathe(&mut self, g: &Game, dt: f32) {
        let b = &g.body;
        let wind = g.weather.wind();
        let camera = self.camera(g);
        let eye = camera.eye;
        // ── The diver's breath ──
        if b.under && g.helm().is_none() {
            self.breath -= dt * if b.pace > 2.5 { 1.6 } else { 1.0 };
            if self.breath <= 0.0 {
                self.breath = 2.6 + self.spray.rng.f() * 1.4;
                let mouth = b.eye() + b.look() * 0.25 - Vec3::Y * 0.12;
                for _ in 0..9 { let v = self.spray.jit(0.25); self.spray.bubble(mouth + v * 0.2, v, 0.008 + 0.018 * (v.x + 0.25)); }
            }
        }
        // ── A step in the shallows ──
        let beat = (b.stride / PI).floor();
        if beat != self.stepped {
            self.stepped = beat;
            if b.mode == Mode::Foot && b.wet && b.pace > 0.3 {
                let h = g.water().height(b.pos.x, b.pos.z);
                self.spray.ring(vec2(b.pos.x, b.pos.z), 0.3);
                for _ in 0..4 { let v = self.spray.jit(0.7); self.spray.drop(b.pos.with_y(h), vec3(v.x, 1.0 + v.y, v.z) + b.vel * 0.4, 0.025, 0.8); }
            }
        }
        // ── Fires, and a torch in the hand ──
        for f in &g.fires { if f.0.distance_squared(eye) < 160.0 * 160.0 { self.spray.fire(f.0 + Vec3::Y * 0.25, (f.1 / 15.0).clamp(0.2, 1.0), wind, dt); } }
        if b.lit && b.tool == Tool::Torch && b.mode == Mode::Foot {
            // In the hand before the eyes, or in the hand of whoever is seen from behind.
            let at = match self.fist.flame { Some(p) if self.eye.back <= 0.3 && self.from.is_none() => eye + crate::world(&camera) * p, _ => b.pos + ahead(b.yaw) * 0.25 + ahead(b.yaw + PI * 0.5) * 0.24 + Vec3::Y * 1.2 };
            for _ in 0..self.spray.n(9.0, dt) { let v = self.spray.jit(0.2); self.spray.spark(at, vec3(v.x, 0.8, v.z) + b.vel, 0.007, 0.8); }
        }
        // ── Hulls ──
        for v in &g.fleet.boats {
            if v.pos.distance_squared(eye) > 500.0 * 500.0 { continue; }
            let s = vessel::spec(v.id);
            let top = g.water().height(v.pos.x, v.pos.z);
            let (up, at, half) = (v.pos.y - top, v.pos.with_y(top), s.length * 0.5);
            if up < -1.5 {
                for _ in 0..self.spray.n(2.0 + 14.0 * v.throttle.abs(), dt) { let j = self.spray.jit(0.5); self.spray.bubble(v.pos + v.rotation() * vec3(-half, 0.2, 0.0) + j, j - ahead(v.yaw) * v.throttle * 1.5, 0.03); }
                continue;
            }
            if v.airborne { if up < 12.0 { self.spray.wash(at, v.yaw, half, s.beam.max(half * 0.6), 60.0 * (1.0 - up / 12.0), dt); } }
            else if s.hovers { self.spray.wash(at, v.yaw, half, s.beam * 0.5, 14.0 * v.throttle.abs() + v.speed.abs() * 4.0, dt); }
            else if v.speed.abs() > 2.0 && !s.rolls { self.spray.hull(at, v.yaw, v.speed, half, s.beam, dt); }
            // What burns oil smokes: more when she is worked.
            if s.drive == vessel::Drive::Liquid && !v.moored && v.fuel > 0.0 && !v.airborne {
                let tug = v.id == VesselId::Tug;
                let funnel = if tug { vec3(-0.12 * s.length, s.deck + 3.6, 0.0) } else { vec3(-0.45 * s.length, s.deck + 0.5, 0.0) };
                let (big, dark) = (if tug { 0.9 } else { 0.45 }, 0.16 + 0.2 * (1.0 - v.throttle.abs()));
                for _ in 0..self.spray.n((1.5 + 9.0 * v.throttle.abs()) * big, dt) { let j = self.spray.jit(0.2); self.spray.smoke(v.pos + v.rotation() * funnel, v.vel * 0.5 + vec3(j.x, 1.8, j.z), big, vec4(dark, dark, dark * 1.02, 0.32), 3.4); }
            }
            // A broken hull smoulders.
            if v.hull < 0.35 { for _ in 0..self.spray.n(5.0, dt) { let j = self.spray.jit(0.5); self.spray.smoke(v.pos + Vec3::Y * 1.2 + j, vec3(j.x, 1.4, j.z), 0.8, vec4(0.1, 0.1, 0.1, 0.4), 3.0); } }
        }
        // ── Drones at work ──
        for d in g.works.drones.iter().filter(|d| d.working && d.pos.distance_squared(eye) < 80.0 * 80.0) {
            let under = d.pos.y < g.water().height(d.pos.x, d.pos.z);
            let p = d.pos + ahead(d.yaw) * 0.6 - Vec3::Y * 0.3;
            for _ in 0..self.spray.n(9.0, dt) { let v = self.spray.jit(0.9); if under && v.x > 0.0 { self.spray.bubble(p, v, 0.02); } else { self.spray.spark(p, v, 0.014, 0.5); } }
        }
        // ── Smoke over a village's hearth ──
        for v in g.villages.list.iter().filter(|v| v.pos.distance(vec2(eye.x, eye.z)) < 420.0) {
            for p in v.props.iter().filter(|p| p.kind == VillageProp::Hearth) {
                for _ in 0..self.spray.n(2.2, dt) { let j = self.spray.jit(0.12); self.spray.smoke(p.pos + Vec3::Y * 0.8 + j, vec3(j.x, 1.1, j.z), 0.8, vec4(0.55, 0.54, 0.53, 0.25), 6.0); }
                if g.clock.night() > 0.3 { for _ in 0..self.spray.n(3.0, dt) { let j = self.spray.jit(0.3); self.spray.spark(p.pos + Vec3::Y * 0.6, vec3(j.x, 1.2, j.z), 0.02, 1.2); } }
            }
        }
        // ── Leaves in a wind, ashore ──
        let ashore = matches!(b.floor, Some(f) if f.on == On::Ground) && b.pos.y > 1.5 && g.climate.cold < 0.5 && !g.land.in_cave(b.eye());
        if ashore { for _ in 0..self.spray.n(0.4 + 7.0 * g.weather.rough, dt) { let j = self.spray.jit(9.0); self.spray.leaf(eye + vec3(j.x - wind.x * 0.8, 1.5 + j.y * 0.2, j.z - wind.y * 0.8), vec3(wind.x * 0.3, -0.2, wind.y * 0.3)); } }
    }
}
