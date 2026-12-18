//! Schools by the old three rules (Reynolds' boids, from boids.ts): keep off the one next to you, swim the way they swim, stay
//! with them; and turn about the middle of the ball, part round whatever comes through it, and keep to the patch that is home.
//! Neighbours come from a hashed grid, only the nearest few are heeded, and only a share of the school thinks each step.
use super::{kinds::*, *};
const CELLS: usize = 4096;
pub(super) struct Grid { head: Vec<i16>, next: Vec<i16> }
impl Grid { pub fn new() -> Self { Self { head: vec![-1; CELLS], next: Vec::with_capacity(MOST) } } }
fn cell(x: i32, y: i32, z: i32) -> usize { ((x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663) ^ z.wrapping_mul(83_492_791)) as usize) & (CELLS - 1) }
const SIDE: f32 = 1.0;
fn at(p: Vec3) -> (i32, i32, i32) { ((p.x / SIDE).floor() as i32, (p.y / SIDE).floor() as i32, (p.z / SIDE).floor() as i32) }
/// How wide a ball of `n` is, calm.
pub(super) fn girth(k: &Kind, n: u16) -> f32 { 0.62 * k.apart * (n as f32).cbrt() + 0.3 }
impl Life {
    /// What fish part round: the diver, and everything that hunts.
    pub(super) fn threats(&mut self, c: &Ctx) {
        self.threats.clear();
        if c.p.swimming { self.threats.push((c.mid, 2.4 + (c.p.vel.length() * 0.35).min(1.6))); }
        if self.time < self.scare.1 { self.threats.push((self.scare.0, 5.0)); }
        for a in &self.animals {
            if self.threats.len() >= 32 { break; }
            let k = kind(a.species);
            let hunts = matches!(k.way, Way::Pod | Way::Seal | Way::Shark | Way::Whale) || matches!(a.species, Species::Tuna | Species::Sailfish | Species::Barracuda | Species::Hammerhead | Species::Swordfish | Species::GiantGrouper) || (k.way == Way::Bird && a.pos.y < 0.5);
            if hunts && a.pos.distance_squared(c.p.pos) < 90.0 * 90.0 { self.threats.push((a.pos, 1.6 + k.size * 0.55)); }
        }
    }
    /// Moves everything that schools.
    pub(super) fn school(&mut self, c: &Ctx) {
        let Self { animals, minds, groups, grid, threats, .. } = self;
        grid.head.fill(-1);
        grid.next.clear();
        grid.next.resize(animals.len(), -1);
        for (i, a) in animals.iter().enumerate() {
            if !matches!(kind(a.species).way, Way::Ball | Way::Reef) { continue; }
            let (x, y, z) = at(a.pos); let h = cell(x, y, z);
            grid.next[i] = grid.head[h]; grid.head[h] = i as i16;
        }
        let sleepy = smoothstep(0.5, 0.9, c.scene.night);
        for i in 0..animals.len() {
            let sp = animals[i].species; let k = kind(sp);
            let ball = k.way == Way::Ball;
            if !ball && k.way != Way::Reef { continue; }
            let Some(g) = groups.get(minds[i].group as usize) else { continue };
            let turn = (i as u32).wrapping_add(c.frame);
            let p = animals[i].pos;
            let away = p.distance_squared(c.p.pos);
            let share = if away > 45.0 * 45.0 { 16 } else if away > 25.0 * 25.0 { 8 } else { 4 };
            // By night most of the reef goes down into it and is still.
            let sleep = if ball || matches!(sp, Species::Silverside | Species::Snapper | Species::Cod | Species::Pollock | Species::Grouper) { 0.0 } else { sleepy };
            let home = if ball { g.at } else if g.shelter { g.at + minds[i].home } else { vec3(minds[i].home.x, minds[i].bed + minds[i].home.y * (1.0 - 0.75 * sleep) + 0.05, minds[i].home.z) };
            if turn % share == 0 {
                let think = c.dt * share as f32;
                let (mut off, mut with, mut mid) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
                let (mut n, mut caught) = (0, 0.0f32);
                let sight = (k.apart * 2.6).min(SIDE); let (s2, a2) = (sight * sight, k.apart * k.apart);
                let (x, y, z) = at(p);
                'look: for dx in [0, -1, 1] { for dy in [0, -1, 1] { for dz in [0, -1, 1] {
                    let mut j = grid.head[cell(x.wrapping_add(dx), y.wrapping_add(dy), z.wrapping_add(dz))];
                    while j >= 0 {
                        let o = j as usize; j = grid.next[o];
                        if o == i || animals[o].species != sp { continue; }
                        let to = animals[o].pos - p; let d2 = to.length_squared();
                        if d2 > s2 { continue; }
                        if d2 < a2 { off -= to * ((a2 - d2) / a2 / d2.sqrt().max(0.02)); }
                        caught = caught.max(minds[o].fear);
                        with += minds[o].vel; mid += to; n += 1;
                        if n >= 10 { break 'look; }
                    }
                } } }
                let m = &mut minds[i];
                let (mut flee, mut fright) = (Vec3::ZERO, 0.0f32);
                for &(q, r) in threats.iter() {
                    let to = p - q; let d2 = to.length_squared();
                    if d2 >= r * r { continue; }
                    let d = d2.sqrt().max(0.05); let f = (r - d) / r; let out = to / d;
                    // Round it, not only off from it: the ball opens and closes again behind.
                    let side = out.cross(Vec3::Y) * if out.cross(m.vel).y > 0.0 { -1.0 } else { 1.0 };
                    flee += (out + side * 0.6) * f; fright = fright.max(f);
                }
                m.fear = if fright > 0.0 { (fright * 1.6).min(1.0) } else { (m.fear - think * 0.7).max(caught * 0.8 - 0.1).max(0.0) };
                let mut want = off * 1.7 + flee * 6.0;
                if n > 0 { want += with.normalize_or_zero() * 0.9 + (mid / n as f32) / sight * 0.5; }
                let to = home - p; let d = to.length();
                if ball {
                    // About the middle, level; tighter and faster when there is something to fear.
                    let r = girth(k, g.n) * (1.0 - 0.25 * m.fear);
                    let round = vec3(-to.z, 0.0, to.x).normalize_or_zero() * if g.seed > 0.5 { 1.0 } else { -1.0 };
                    want += round * 0.95 + to / d.max(0.01) * ((d - r) / r).clamp(-0.4, 3.0) * 1.4 + ahead(g.yaw) * g.speed * 0.4;
                    want.y *= 0.8;
                } else {
                    // Its own small wander about its home, the pull back growing with how far it has gone.
                    let t = c.time * (0.35 + 0.4 * m.seed) + m.seed * 90.0;
                    let idle = vec3(t.sin(), 0.25 * (t * 0.7).sin(), (t * 0.83 + m.seed * 7.0).cos());
                    let far = d / k.reach.max(0.2);
                    want += idle * 0.8 * (1.0 - 0.8 * sleep) + to / d.max(0.01) * (far * far).min(6.0) * 1.2;
                    want.y += (home.y - p.y) * 0.8;
                }
                let pace = k.slow * (1.0 - 0.7 * sleep) * (0.75 + 0.5 * m.seed) + (k.fast - k.slow) * m.fear * m.fear.sqrt();
                // Left behind by a ball that moves on, it swims to catch up.
                let pace = if ball { pace.max((d * 0.35).min(k.fast)) + g.speed * 0.5 } else { pace };
                m.want = want.normalize_or_zero() * pace;
            }
            let (a, m) = (&mut animals[i], &mut minds[i]);
            swim::grow(a, m, k, c.dt);
            m.vel += (m.want - m.vel) * ease(c.dt, if m.fear > 0.2 { 0.18 } else { 0.5 });
            let prev = a.pos;
            a.pos += m.vel * c.dt;
            if swim::hold(a, m, prev, (k.size * 0.35 + 0.08, k.size * 0.3 + 0.12), if ball { 15 } else { 7 }, i, c) { m.want = (home - a.pos).normalize_or_zero() * k.slow; }
            swim::face(a, m, k, c.dt);
        }
    }
}
