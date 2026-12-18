//! Working what stands on the land: a tree felled with the axe (or the knife, slowly), a bush gathered by hand, a boulder
//! broken with the pick, kelp cut. What is taken is remembered by its place in its chunk's growth and stays gone until its
//! time to grow back; `posts` (what a body runs into) and the view both leave it out.
use super::{CHUNK, Land, fl, grow, sane};
use crate::{clock::day_length, event::{Cue, Event, Events, Tone}, ids::{Scatter, Tool}, items::Item};
use glam::{Vec3, vec3};

/// One thing that grows or stands, as the hand finds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grown { pub id: u64, pub kind: Scatter, pub pos: Vec3, pub scale: f32, pub tall: f32 }
/// How a thing is worked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reap { Fell, Gather, Break, Cut }
/// What has been taken, with the moment each grows back (seconds played), and the chunks changed of late for whoever draws them.
#[derive(Clone, Default)]
pub struct Reaped { back: super::Map<u64, f32>, log: Vec<(u32, i32, i32)> }

/// How a kind of growth is worked, if it can be.
pub fn reap_of(k: Scatter) -> Option<Reap> {
    use Scatter::*;
    match k { PalmTree | Broadleaf | Pine | Mangrove | DeadTree | Bamboo | Cactus => Some(Reap::Fell), Shrub | Fern | FlowerPatch | Driftwood => Some(Reap::Gather), Boulder | Basalt | SeaRock => Some(Reap::Break), KelpPlant => Some(Reap::Cut), _ => None }
}
/// What a player calls it.
pub fn grown_name(k: Scatter) -> &'static str {
    use Scatter::*;
    match k { PalmTree => "palm", Broadleaf => "tree", Pine => "pine", Mangrove => "mangrove", DeadTree => "dead tree", Bamboo => "bamboo", Cactus => "cactus", Shrub => "bush", Fern => "fern", FlowerPatch => "flowers", Driftwood => "driftwood", Boulder => "boulder", Basalt => "basalt", SeaRock => "rock", KelpPlant => "kelp", _ => "growth" }
}
fn id_of(cx: i32, cz: i32, n: usize) -> u64 { ((cx + (1 << 19)) as u64 & 0xf_ffff) << 44 | ((cz + (1 << 19)) as u64 & 0xf_ffff) << 24 | (n as u64 & 0xff_ffff) }
fn chunk_of(id: u64) -> (i32, i32) { ((id >> 44 & 0xf_ffff) as i32 - (1 << 19), (id >> 24 & 0xf_ffff) as i32 - (1 << 19)) }

impl Land {
    /// Whether the `n`th thing of a chunk's growth (as `scatter` lists it) has been taken and is not back yet.
    #[inline] pub fn gone(&self, cx: i32, cz: i32, n: usize) -> bool { !self.reaped.back.is_empty() && self.reaped.back.contains_key(&id_of(cx, cz, n)) }
    /// What can be worked along a look, within `reach`: how well it is aimed at (as finds are scored: less is better), and the thing.
    /// Only growth that is laid already (within some 60 m of where `tick` was last told the player is).
    pub fn grown_at(&self, eye: Vec3, dir: Vec3, reach: f32) -> Option<(f32, Grown)> {
        let dir = dir.normalize_or_zero(); if !sane(eye) || dir == Vec3::ZERO || !(reach > 0.0) { return None; }
        let reach = reach.min(12.0); let m = reach + 3.0; let g = |v: f32| fl(v / CHUNK); let mut best: Option<(f32, Grown)> = None;
        for cz in g(eye.z - m)..=g(eye.z + m) { for cx in g(eye.x - m)..=g(eye.x + m) {
            grow::laid_each(self, cx, cz, |n, p| {
                let Some(how) = reap_of(p.kind) else { return }; let d = p.pos - eye; if d.x * d.x + d.z * d.z > m * m || d.y.abs() > m + 20.0 { return; }
                let (r, lo, hi) = match how { Reap::Fell => (p.solid.max(0.25) + 0.2, 0.1, p.tall.clamp(1.0, 3.2)), Reap::Break => (p.solid.max(0.35) + 0.05, 0.1 * p.tall, (p.tall * 0.7).max(0.3)), Reap::Gather => (0.3 + 0.3 * p.scale, 0.15, 0.2 + 0.45 * p.scale), Reap::Cut => (0.45, 0.2, (p.tall * p.scale).max(1.0)) };
                // The nearest the look comes to its middle line.
                let mut near = (f32::INFINITY, 0.0f32, Vec3::ZERO);
                for k in 0..6 { let q = p.pos + Vec3::Y * (lo + (hi - lo) * k as f32 / 5.0); let t = (q - eye).dot(dir).clamp(0.0, reach); let off = (eye + dir * t).distance(q); if off < near.0 { near = (off, t, q); } }
                if near.0 > r || near.1 <= 0.0 { return; }
                if self.gone(cx, cz, n) || (!self.digs.is_empty() && self.dug(p.pos - Vec3::Y * 0.1) <= 0.0) { return; }
                let far = (near.1 - r).max(0.0); let score = (1.0 - (near.2 - eye).normalize_or_zero().dot(dir)) * 4.0 + far * 0.1 + 0.12;
                if best.as_ref().is_none_or(|b| score < b.0) { best = Some((score, Grown { id: id_of(cx, cz, n), kind: p.kind, pos: p.pos, scale: p.scale, tall: p.tall })); }
            });
        } }
        best
    }
    /// Takes a thing away until `back` (seconds played).
    pub fn reap(&mut self, id: u64, back: f32) {
        if !back.is_finite() { return; } let r = std::sync::Arc::make_mut(&mut self.reaped); r.back.insert(id, back);
        self.crop = self.crop.wrapping_add(1).max(1); let c = chunk_of(id); r.log.push((self.crop, c.0, c.1)); if r.log.len() > 96 { r.log.drain(..32); }
    }
    /// Everything taken, for a save; and put back from one.
    pub fn reaped(&self) -> Vec<(u64, f32)> { self.reaped.back.iter().map(|(&a, &b)| (a, b)).collect() }
    pub fn reap_all(&mut self, list: impl IntoIterator<Item = (u64, f32)>) { for (id, back) in list { self.reap(id, back); } }
    /// Lets what has had its time grow back. `now`: seconds played.
    pub fn regrow(&mut self, now: f32) {
        if self.reaped.back.is_empty() || !self.reaped.back.values().any(|b| *b <= now) { return; }
        let r = std::sync::Arc::make_mut(&mut self.reaped); let mut crop = self.crop;
        let due: Vec<u64> = r.back.iter().filter(|(_, b)| **b <= now).map(|(&id, _)| id).collect();
        for id in due { r.back.remove(&id); crop = crop.wrapping_add(1).max(1); let c = chunk_of(id); r.log.push((crop, c.0, c.1)); }
        if r.log.len() > 96 { let n = r.log.len() - 64; r.log.drain(..n); }
        self.crop = crop;
    }
    /// The chunks whose growth has changed since `crop` stood at `since`; None if that is too long ago to say (draw them all again).
    pub fn cropped(&self, since: u32) -> Option<Vec<(i32, i32)>> {
        if since == self.crop { return Some(vec![]); }
        let log = &self.reaped.log; if log.first().is_none_or(|f| f.0 > since.wrapping_add(1)) || since > self.crop { return None; }
        let mut out: Vec<(i32, i32)> = vec![]; for e in log { if e.0 > since && !out.contains(&(e.1, e.2)) { out.push((e.1, e.2)); } } Some(out)
    }
}

/// The seconds a thing takes with what the worker has, or what it wants that they have not.
fn toil(g: &Grown, axe: bool, knife: bool, pick: bool, drill: bool) -> Result<f32, &'static str> {
    match reap_of(g.kind) {
        Some(Reap::Fell) => if axe { Ok(1.2 + 1.0 * g.scale) } else if knife { Ok(4.5 + 3.5 * g.scale) } else { Err("Wants an axe, or a knife and patience") },
        Some(Reap::Gather) => Ok(0.6),
        Some(Reap::Break) => if drill { Ok(0.8 + 0.5 * g.scale) } else if pick { Ok(1.6 + 1.2 * g.scale) } else { Err("Wants the pick") },
        Some(Reap::Cut) => Ok(if knife { 0.8 } else { 2.2 }),
        None => Err("Nothing to take from that"),
    }
}
impl crate::game::Game {
    fn reap_toil(&self, g: &Grown) -> Result<f32, &'static str> {
        let has = |t: Tool| self.creative() || self.body.tool == t || self.progress.knows(t.id());
        toil(g, has(Tool::Axe), has(Tool::Knife), has(Tool::Pick), has(Tool::Drill)).map(|s| s * self.progress.work())
    }
    /// The words by the mark for something that grows: what will be done to it, and why not if it cannot be.
    pub(crate) fn reap_prompt(&self, g: &Grown) -> (String, String) {
        let name = grown_name(g.kind); let axe = self.creative() || self.body.tool == Tool::Axe || self.progress.knows(Tool::Axe.id());
        let text = match reap_of(g.kind) { Some(Reap::Fell) if axe => format!("Fell the {name} with the axe (hold)"), Some(Reap::Fell) => format!("Fell the {name} with the knife (hold, slow)"), Some(Reap::Break) => format!("Break the {name} with the pick (hold)"), Some(Reap::Cut) => format!("Cut the {name} (hold)"), _ => if g.kind == Scatter::FlowerPatch { "Pick the flowers (hold)".into() } else { format!("Gather the {name} (hold)") } };
        let no = match self.reap_toil(g) { Err(why) => why.into(), Ok(_) if self.body.room() == 0 && !self.creative() => "The bag is full".into(), Ok(_) => String::new() };
        (text, no)
    }
    /// The held button on something that grows: blows that tell, then it comes down and gives what it has.
    pub(crate) fn reap(&mut self, dt: f32, g: Grown, ev: &mut Events) {
        let secs = match self.reap_toil(&g) { Ok(s) => s.max(0.1), Err(why) => { if self.work == 0.0 { ev.push(Event::Sound(Cue::Deny, None, 0.5)); ev.push(Event::News(why.into(), Tone::Bad)); } self.work = 1e-4; return; } };
        if self.body.room() == 0 && !self.creative() { if self.work == 0.0 { ev.push(Event::Sound(Cue::Deny, None, 0.5)); ev.push(Event::News("The bag is full: stow it at the raft".into(), Tone::Bad)); } self.work = 1e-4; return; }
        let how = reap_of(g.kind).unwrap_or(Reap::Gather); let was = self.work; self.work += dt / secs;
        self.body.swing = self.body.swing.max((self.played as f32 * 9.0).sin() * 0.5 + 0.5);
        let (wood, leaf, rock) = (vec3(0.52, 0.38, 0.22), vec3(0.22, 0.46, 0.16), vec3(0.5, 0.5, 0.52));
        let mid = g.pos + Vec3::Y * match how { Reap::Fell => 1.0, Reap::Break => 0.5 * g.tall, _ => 0.4 };
        // A blow every half second or so, heard and seen.
        let blows = (secs / 0.5).ceil().max(1.0); if (was * blows).floor() != (self.work * blows).floor() && self.work < 1.0 {
            match how { Reap::Fell => { ev.push(Event::Sound(Cue::Chip, Some(mid), 0.7)); ev.push(Event::Burst(mid, wood, 5)); } Reap::Break => { ev.push(Event::Sound(Cue::Chip, Some(mid), 0.9)); ev.push(Event::Burst(mid, rock, 6)); } _ => { ev.push(Event::Sound(Cue::Cut, Some(mid), 0.4)); ev.push(Event::Burst(mid, leaf, 3)); } }
        }
        if self.work < 1.0 { return; }
        self.work = 0.0; let day = day_length();
        self.land.reap(g.id, self.played as f32 + match how { Reap::Fell => 3.0 * day, Reap::Break => 5.0 * day, _ => day });
        let s = g.scale.clamp(0.3, 3.0); let r = self.rng.f(); let q = self.rng.f(); let n = |v: f32| v.round().max(1.0) as u16; use Scatter::*;
        let got: Vec<(Item, u16)> = match g.kind {
            PalmTree => vec![(Item::Wood, n(2.0 + 2.5 * s)), (Item::Fruit, 1 + (r < 0.5) as u16), (Item::Seed, (q < 0.5) as u16)],
            Broadleaf => vec![(Item::Wood, n(3.0 + 3.5 * s)), (Item::Fruit, (r < 0.6) as u16), (Item::Seed, 1)],
            Pine => vec![(Item::Wood, n(3.0 + 3.5 * s)), (Item::Seed, (r < 0.5) as u16)],
            Mangrove => vec![(Item::Wood, n(2.0 + 2.5 * s)), (Item::Seed, (r < 0.3) as u16)],
            DeadTree => vec![(Item::Wood, n(1.5 + 2.0 * s))], Bamboo => vec![(Item::Wood, n(2.0 + 1.5 * s))],
            Cactus => vec![(Item::Fruit, 1), (Item::Seed, (r < 0.5) as u16)],
            Shrub => vec![(Item::Wood, 1), (Item::Seed, (r < 0.35) as u16), (Item::Fruit, (q < 0.2) as u16)],
            Fern => vec![(Item::Seed, 1)], FlowerPatch => vec![(Item::Seed, 1 + (r < 0.3) as u16)], Driftwood => vec![(Item::Wood, 1 + (r < 0.6) as u16)],
            Boulder => vec![(Item::Stone, n(1.5 + 2.5 * s)), (Item::Ore, (r < 0.25) as u16)],
            Basalt => vec![(Item::Stone, n(2.0 + 2.0 * s)), (Item::Ore, (r < 0.5) as u16 + (q < 0.15) as u16)],
            SeaRock => vec![(Item::Stone, n(2.0 + 1.5 * s)), (Item::Shell, 1 + (r < 0.5) as u16), (Item::Ore, (q < 0.15) as u16)],
            KelpPlant => vec![(Item::Kelp, 2 + (r < 0.5) as u16)],
            _ => vec![],
        };
        match how {
            Reap::Fell => { let crown = g.pos + Vec3::Y * (g.tall * 0.8).max(1.5); ev.push(Event::Sound(Cue::Crack, Some(g.pos), 1.0)); ev.push(Event::Burst(mid, wood, 16)); ev.push(Event::Burst(g.pos + Vec3::Y * (g.tall * 0.45), wood, 10)); if g.kind != DeadTree { ev.push(Event::Burst(crown, leaf, 26)); } ev.push(Event::Shake(0.25)); }
            Reap::Break => { ev.push(Event::Sound(Cue::Crack, Some(g.pos), 0.9)); ev.push(Event::Burst(mid, rock, 24)); ev.push(Event::Shake(0.2)); }
            _ => { ev.push(Event::Sound(Cue::Cut, Some(g.pos), 0.7)); ev.push(Event::Burst(mid, leaf, 10)); }
        }
        for (i, k) in got {
            if k == 0 { continue; } let t = if self.creative() { self.body.bag.add(i, 0); k } else { self.body.take(i, k) }; if t == 0 { continue; }
            ev.push(Event::Took(i, t, mid)); ev.push(Event::Sound(Cue::Take, None, 0.6)); ev.push(Event::Float(mid, format!("+{t} {}", if t == 1 { i.name() } else { i.plural() }), Tone::Good));
        }
    }
}

