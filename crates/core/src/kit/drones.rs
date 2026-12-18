//! Builder drones: small machines that build what is marked under the water, where no hand can (drones.ts).
use super::{index::{foot, part_slot}, *};
use crate::{event::{Cue, Event, Tone}, math::ease};

/// Metres and seconds: how fast one swims, how long a part takes it, how long it loads, how far from
/// a dock it works, how far off its work it hangs.
const SPEED: f32 = 6.6;
const WORK: f32 = 5.0;
const LOAD: f32 = 1.2;
const REACH: f32 = 168.0;
const STAND: f32 = 1.8;
/// Parts of one trip lie within this of the first.
const CLUSTER: f32 = 48.0;
const MOST: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing { Docked, Fetch, Load, Carry, Home }
#[derive(Clone, Copy, Debug, PartialEq)]
struct Job { of: u32, cell: IVec3, slot: usize }
/// What a drone is about, beside where it is.
#[derive(Clone, Debug)]
pub struct Crew { doing: Doing, jobs: Vec<Job>, t: f32, vel: Vec3, /// How long it has been on its way.
    out: f32 }
impl Crew {
    fn new() -> Self { Self { doing: Doing::Docked, jobs: vec![], t: 0.0, vel: Vec3::ZERO, out: 0.0 } }
    pub(super) fn rename(&mut self, from: u32, to: u32) { for j in &mut self.jobs { if j.of == from { j.of = to; } } }
    fn turn_to(&mut self, d: Doing) { (self.doing, self.t, self.out) = (d, 0.0, 0.0); }
}

impl Works {
    /// Where drones live: the cradle under the first raft (one), and every dock (four, six, eight); how many, and how far they work.
    fn docks(&self) -> impl Iterator<Item = (Vec3, usize, f32)> + '_ {
        let cradle = self.list.first().filter(|s| !s.ix().empty).map(|s| {
            let (a, b) = s.ix().bounds();
            let p = s.root().transform_point3(((a + b) / 2.0).with_y(a.y - 0.6));
            (p.with_y(p.y.min(-1.2)), 1, REACH)
        });
        cradle.into_iter().chain(self.list.iter().flat_map(|s| {
            let root = s.root();
            s.ix().docks.iter().map(move |&(at, mark)| { let p = root.transform_point3(at - Vec3::Y * 2.0); let k = (mark.max(1) as usize - 1).min(2); (p.with_y(p.y.min(-1.2)), [4, 6, 8][k], REACH * [1.0, 1.5, 2.0][k]) })
        }))
    }
    /// Whether a place is near enough to a dock to be built at.
    pub fn drones_reach(&self, p: Vec3) -> bool { self.docks().any(|d| d.0.distance(p) <= d.2) }
    fn marked(&self, j: &Job) -> Option<usize> { let s = self.get(j.of)?; let n = s.find(j.cell, j.slot)?; (s.parts.get(n)?.built < 1.0).then_some(n) }
    fn work_at(&self, j: &Job) -> Option<Vec3> { Some(self.get(j.of)?.root().transform_point3(foot(j.cell) + Vec3::Y * (RISE / 2.0))) }
    pub(super) fn fly(&mut self, dt: f32, land: &Land, events: &mut Events) {
        // One to a berth.
        let mut berths: Vec<(Vec3, f32)> = Vec::with_capacity(MOST);
        for d in self.docks() { for k in 0..d.1 { if berths.len() < MOST { berths.push((d.0 + vec3((k % 4) as f32 * 0.7 - 1.0, -((k / 4) as f32) * 0.6, 0.0), d.2)); } } }
        let Some(&(supply, _)) = berths.first() else { self.drones.clear(); self.crew.clear(); return };
        self.drones.truncate(berths.len());
        for b in berths.iter().skip(self.drones.len()) { self.drones.push(Drone { pos: b.0, yaw: 0.0, carrying: false, working: false }); }
        self.crew.resize_with(self.drones.len(), Crew::new);
        let mut open: Vec<Job> = vec![];
        for s in &self.list { for &n in &s.ix().marks { if let Some(p) = s.parts.get(n as usize) {
            let j = Job { of: s.id, cell: p.cell, slot: part_slot(p) };
            if !self.crew.iter().any(|c| c.jobs.contains(&j)) { open.push(j); }
        } } }
        if !open.is_empty() && !self.run.told { self.run.told = true; events.push(Event::News("Marked: the drones build what is under the water".into(), Tone::Good)); }
        // Short of power they are slower, never still.
        let pace = if self.fit.pace.is_finite() { self.fit.pace.clamp(0.1, 4.0) } else { 1.0 };
        let dt = dt * pace * (0.4 + 0.6 * self.run.power);
        let carry = self.fit.carry.clamp(1, 12) as usize;
        let mut done: Vec<(Job, Vec3)> = vec![];
        for (k, &(berth, reach)) in berths.iter().enumerate() {
            let (Some(mut d), Some(c)) = (self.drones.get(k).copied(), self.crew.get_mut(k)) else { continue };
            let mut c = std::mem::replace(c, Crew::new());
            c.jobs.retain(|j| self.marked(j).is_some());
            d.working = false;
            if matches!(c.doing, Doing::Docked | Doing::Home) && !open.is_empty() {
                // The nearest first, then whichever is nearest that.
                let (mut from, mut first) = (supply, None::<Vec3>);
                while c.jobs.len() < carry {
                    let near = open.iter().enumerate().filter_map(|(n, j)| Some((n, self.work_at(j)?))).filter(|(_, p)| p.distance(berth) <= reach + 4.0 && first.is_none_or(|f| f.distance(*p) <= CLUSTER));
                    let Some((n, p)) = near.min_by(|a, b| a.1.distance_squared(from).total_cmp(&b.1.distance_squared(from))) else { break };
                    (from, first) = (p, first.or(Some(p)));
                    c.jobs.push(open.swap_remove(n));
                }
                if !c.jobs.is_empty() { c.turn_to(Doing::Fetch); }
            }
            match c.doing {
                Doing::Docked => { c.vel = Vec3::ZERO; d.pos = berth; }
                Doing::Fetch => if self.swim(&mut d, &mut c, supply - Vec3::Y * 0.5, None, dt, land) < 1.5 { c.turn_to(Doing::Load); },
                Doing::Load => { c.vel *= 1.0 - ease(dt, 0.2); c.t += dt; if c.t >= LOAD { c.turn_to(Doing::Carry); d.carrying = true; } }
                Doing::Carry => match c.jobs.first().and_then(|j| Some((*j, self.work_at(j)?))) {
                    None => { c.turn_to(Doing::Home); d.carrying = false; }
                    Some((j, at)) => {
                        // On the side the parts come from, or whichever side the water is open.
                        let off = (supply - at).with_y(0.0).normalize_or(Vec3::X) * STAND;
                        let sides = [off, vec3(-off.z, 0.0, off.x), vec3(off.z, 0.0, -off.x), -off, Vec3::NEG_Y * STAND, Vec3::Y * STAND];
                        let side = sides.into_iter().find(|o| (at + *o).y < -0.4 && !self.inside(at + *o) && !land.solid(at + *o - Vec3::Y * 0.4)).unwrap_or(off);
                        if self.swim(&mut d, &mut c, at + side, Some(at), dt, land) < 0.6 {
                            (d.working, c.out) = (true, 0.0);
                            let n = self.marked(&j);
                            if let Some(p) = self.slot(j.of).and_then(|s| self.list.get_mut(s)?.parts.get_mut(n?)) {
                                p.built += dt / WORK;
                                // Not quite whole until it is counted with the rest, below.
                                if p.built >= 1.0 { p.built = 0.999; done.push((j, at)); c.jobs.remove(0); d.carrying = !c.jobs.is_empty(); }
                            }
                        }
                    }
                },
                Doing::Home => if self.swim(&mut d, &mut c, berth, None, dt, land) < 0.4 { c.turn_to(Doing::Docked); },
            }
            self.drones[k] = d;
            self.crew[k] = c;
        }
        if done.is_empty() { return; }
        for (j, at) in &done {
            if let (Some(k), Some(n)) = (self.slot(j.of), self.marked(j)) { self.list[k].edit(|parts| if let Some(p) = parts.get_mut(n) { p.built = 1.0; }); }
            events.push(Event::Sound(Cue::Place, Some(*at), 0.5));
        }
        self.sum();
        if self.list.iter().all(|s| s.ix().marks.is_empty()) { self.run.told = false; events.push(Event::News("The drones have built all that was marked".into(), Tone::Good)); }
    }
    /// Swims one toward a place, round what stands in its way; how far it still has to go.
    fn swim(&self, d: &mut Drone, c: &mut Crew, to: Vec3, face: Option<Vec3>, dt: f32, land: &Land) -> f32 {
        let to = to.with_y(to.y.min(-0.4));
        let way = to - d.pos;
        let far = way.length();
        let mut go = way.normalize_or_zero();
        c.out += dt;
        // Long about it, it goes straight there whatever is between: nothing marked is left for want of a way round.
        let free = c.out > 25.0 || far < 2.2;
        if !free && self.inside(d.pos + go * 1.6) {
            let round = [go.with_y(0.0).normalize_or_zero(), Vec3::NEG_Y, vec3(-go.z, 0.0, go.x).normalize_or_zero(), vec3(go.z, 0.0, -go.x).normalize_or_zero(), Vec3::Y];
            if let Some(w) = round.into_iter().find(|w| *w != Vec3::ZERO && !self.inside(d.pos + *w * 1.6) && !land.solid(d.pos + *w * 1.2)) { go = w; }
        }
        c.vel += (go * SPEED.min(far * 2.2 + 0.2) - c.vel) * ease(dt, 0.3);
        let next = d.pos + c.vel * dt;
        if free || !self.inside(next) { d.pos = next; } else { c.vel = Vec3::NEG_Y; }
        // Nor out of the water, nor into the seabed.
        d.pos.y = d.pos.y.min(-0.4);
        if !free && land.solid(d.pos - Vec3::Y * 0.5) { d.pos.y = (d.pos.y + SPEED * dt).min(-0.4); c.vel.y = c.vel.y.max(0.0); }
        let look = face.map_or(c.vel, |f| f - d.pos).with_y(0.0);
        if look.length() > 0.1 { d.yaw = wrap(d.yaw + wrap(yaw_of(look) - d.yaw) * ease(dt, 0.4)); }
        if !d.pos.is_finite() { d.pos = to; c.vel = Vec3::ZERO; }
        d.pos.distance(to)
    }
}
