//! Founding the villages: the home sea's at once, the others a little at a time as the game runs, always in the same order,
//! so that the same seed founds the same ones. Where each came to stand is saved, and only stood up again when a game is loaded.
use super::{CHAIN, Built, Site, Village, Villages, folk, name_for, plan::{self, Lay, flat, rot}, story_name};
use crate::{ids::*, land::Land, math::*, seas::Atlas};
use glam::{Vec2, Vec3, vec2, vec3};
use serde::{Deserialize, Serialize};

/// Where a village stands and what it was laid out from: all that its bones need to be put together again.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plot { id: u32, kind: VillageKind, style: VillageStyle, seed: u64, name: String, at: Vec2, yaw: f32, top: f32, dive: Vec3, drift: Vec2, story: bool }
/// A sea that may have villages, as the planning needs it.
#[derive(Clone, Copy, Debug)]
pub struct Sea { pub id: SeaId, pub mid: Vec2, pub style: Option<VillageStyle>, pub rumour: bool }
/// A village that may come to be: the sea it is for, and which of that sea's it is.
#[derive(Clone, Copy, Debug)]
struct Slot { sea: Sea, k: usize }
/// The founding in hand.
#[derive(Clone, Debug)]
struct Now { slot: Slot, kind: VillageKind, story: bool, own: u64, r: Rng, go: u64, goes: u64, clear: Vec<(Vec2, f32)>, hunt: Option<(u64, Lay, plan::Hunt)> }
#[derive(Clone, Default)]
struct Ground(Option<Land>);
impl std::fmt::Debug for Ground { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("Ground") } }
#[derive(Clone, Debug, Default)]
pub struct Founding { seas: Vec<Sea>, slots: Vec<Slot>, now: Option<Box<Now>>, ground: Ground }

/// What a step may spend on founding, in askings after the ground's height (about a microsecond each).
const SPEND: u32 = 500;

impl Villages {
    /// Stands up the villages the save has, founds the home sea's if it has none, and leaves the rest to be founded as the game runs.
    pub fn plan(&mut self, atlas: &Atlas, land: &Land) {
        // Founded on the ground as it was before anybody dug in it, or a spade would move a village.
        let mut land = land.clone(); land.digs.clear();
        let seas: Vec<Sea> = atlas.seas.iter().map(|&(id, mid)| { let s = crate::seas::spec(id); Sea { id, mid, style: s.village, rumour: s.mythical } }).collect();
        // A game saved before plots were kept knows its villages by number: all of them are wanted at once.
        let old = self.next == 0 && self.plots.is_empty() && !(self.found.is_empty() && self.held.is_empty());
        self.survey(atlas.seed, &seas, atlas.middle(atlas.home).unwrap_or(Vec2::ZERO));
        let here = |s: &Slot| s.sea.id == atlas.home;
        let wants = |v: &Self| v.founding.slots.get(v.next as usize).is_some_and(|s| old || here(s));
        let clear: Vec<(Vec2, f32)> = if wants(self) { land.sites().iter().map(|s| (flat(s.pos), 130.0)).collect() } else { vec![] };
        on_ground(&land, &clear, |w| { self.stand(w); while wants(self) { self.found_some(w); } });
        if self.more() { self.founding.ground = Ground(Some(land)); }
        self.settle_in();
    }
    /// All of them at once, on any ground.
    #[cfg(test)]
    pub fn plan_on(&mut self, seed: u64, seas: &[Sea], home: Vec2, water: &plan::Water) {
        self.survey(seed, seas, home); self.stand(water); while self.more() { self.found_some(water); } self.settle_in();
    }
    fn settle_in(&mut self) { for h in &mut self.held { h.quest = None; } self.sync(); }
    pub(super) fn more(&self) -> bool { (self.next as usize) < self.founding.slots.len() }
    /// A step's worth of founding, while there is any left to do.
    pub(super) fn found_more(&mut self) {
        let Some(land) = self.founding.ground.0.take() else { return };
        on_ground(&land, &[], |w| { let mut spent = 0; while spent < SPEND && self.more() { spent += self.found_some(w); } });
        if self.more() { self.founding.ground.0 = Some(land); }
    }
    fn survey(&mut self, seed: u64, seas: &[Sea], home: Vec2) {
        self.seed = seed; self.list.clear(); self.people.clear(); self.sites.clear(); self.minds.clear(); self.chat = None; self.aboard = None;
        let mut order: Vec<Sea> = seas.iter().copied().filter(|s| s.style.is_some()).collect();
        order.sort_by(|a, b| (a.rumour, a.mid.distance_squared(home)).partial_cmp(&(b.rumour, b.mid.distance_squared(home))).unwrap_or(std::cmp::Ordering::Equal));
        let slots = order.iter().flat_map(|&sea| { let many = if sea.mid.distance(home) < 1.0 { 3 } else { 1 + Rng::new(seed ^ (sea.id.n() as u64 + 1).wrapping_mul(0xA24B_AED4_963E_E407)).below(3) }; (0..many).map(move |k| Slot { sea, k }) }).collect();
        self.founding = Founding { seas: seas.to_vec(), slots, now: None, ground: Ground(None) };
    }
    /// Stands up again what was founded before.
    fn stand(&mut self, w: &plan::Water) {
        for p in std::mem::take(&mut self.plots) { if let Some(l) = plan::lay(p.seed, p.kind, p.style) { let b = plan::build(&l, p.at, p.yaw, p.top, w.height); self.add(p, b); } }
    }
    /// The least that can be done at a time toward the next village: what it cost.
    fn found_some(&mut self, w: &plan::Water) -> u32 {
        let Some(mut now) = self.founding.now.take().or_else(|| self.start(w)) else { self.next += 1; return 1 };
        let sea = now.slot.sea; let Some(style) = sea.style else { self.next += 1; return 1 };
        let Some((seed, l, hunt)) = &mut now.hunt else {
            // Where land is scarce the first layout may not fit anywhere: a few others are tried before a sea goes without.
            if now.go >= now.goes { self.next += 1; return 1; }
            let own = now.own ^ now.go.wrapping_mul(0x9E37_79B9_7F4A_7C15); now.go += 1;
            let ring = [(150.0, 480.0), (380.0, 800.0), (600.0, 1050.0)][now.slot.k.min(2)];
            now.hunt = plan::lay_out(own, now.kind, style).map(|(seed, l)| (seed, l, plan::Hunt::new(sea.mid, ring.0, ring.1, own ^ 0x517e)));
            self.founding.now = Some(now); return 1500;
        };
        let (cost, got) = hunt.step(l, &plan::Water { height: w.height, posts: w.posts, clear: &now.clear });
        match got {
            plan::Got::Nothing => now.hunt = None,
            plan::Got::Yet => {}
            plan::Got::Here(at, yaw, top) => {
                let b = plan::build(l, at, yaw, top, w.height);
                if plan::whole(l, &b) {
                    let r = &mut now.r; let mut name = if now.story { story_name(now.kind).to_string() } else { name_for(r, now.kind) };
                    for _ in 0..30 { if self.list.iter().all(|v| v.name != name) { break; } name = name_for(r, now.kind); }
                    if self.list.iter().any(|v| v.name == name) { name = format!("{} {name}", r.pick(&["Old", "Outer", "Little"])); }
                    let (dive, drift) = lost_places(&b, at, w, r);
                    self.add(Plot { id: sea.id.n() as u32 * 4 + now.slot.k as u32, kind: now.kind, style, seed: *seed, name, at, yaw, top, dive, drift, story: now.story }, b);
                    self.next += 1; return cost + 2500;
                }
                now.hunt = None; self.founding.now = Some(now); return cost + 1000;
            }
        }
        self.founding.now = Some(now); cost
    }
    /// The next village that may be: its kind, and what it must keep clear of.
    fn start(&self, w: &plan::Water) -> Option<Box<Now>> {
        let slot = *self.founding.slots.get(self.next as usize)?; let n = slot.sea.id.n() as u32; let id = n * 4 + slot.k as u32; if self.plots.iter().any(|p| p.id == id) { return None; }
        let mut r = Rng::new(self.seed ^ (n as u64 + 1).wrapping_mul(0xA24B_AED4_963E_E407) ^ (slot.k as u64 + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93));
        let kinds: Vec<VillageKind> = self.plots.iter().filter(|p| p.id / 4 == n).map(|p| p.kind).collect();
        // The first seven, from home outward, are one of each in the order the missions run; after those, as chance has it.
        let made = self.plots.iter().filter(|p| p.story).count(); let story = made < CHAIN.len() && !slot.sea.rumour;
        let kind = if story { CHAIN[made] } else { let rest: Vec<_> = CHAIN.iter().copied().filter(|c| !kinds.contains(c)).collect(); *r.pick(&rest) };
        let own = r.next() as u64 | (n as u64) << 32 | (slot.k as u64) << 48; let mut clear = w.clear.to_vec(); clear.extend(self.plots.iter().map(|p| (p.at, 260.0)));
        Some(Box::new(Now { slot, kind, story, own, r, go: 0, goes: if kinds.is_empty() { 5 } else { 2 }, clear, hunt: None }))
    }
    /// A village among the others, with the people in it.
    fn add(&mut self, p: Plot, mut b: Built) {
        let v = Village { id: p.id, kind: p.kind, style: p.style, name: p.name.clone(), pos: p.at, radius: b.radius, props: std::mem::take(&mut b.props), jetty: b.jetty };
        let mut near: Vec<_> = self.founding.seas.iter().filter(|o| o.id.n() as u32 != p.id / 4).map(|o| { let d = o.mid - p.at; (o.id, bearing(vec3(d.x, 0.0, d.y)).1, d.length() / 1000.0, o.rumour) }).collect();
        near.sort_by(|a, b| a.2.total_cmp(&b.2)); near.truncate(4);
        let mut site = Site { base: v.props.len(), b, nav: None, dive: p.dive, drift: p.drift, near, story: p.story, folk: (self.people.len(), 0), awake: false };
        folk::people(&v, &site, self.seed, &mut self.people, &mut self.minds); site.folk.1 = self.people.len();
        self.list.push(v); self.sites.push(site); self.plots.push(p);
    }
}
/// One point of a chart is worked out alone, where `height` would work out a whole tile round it.
fn on_ground(land: &Land, clear: &[(Vec2, f32)], f: impl FnOnce(&plan::Water)) {
    f(&plan::Water { height: &|x, z| land.chart(x, z, 4.0, 1).first().copied().unwrap_or(-99.0), posts: &|p, r| land.posts(p, r), clear });
}
fn lost_places(b: &Built, at: Vec2, w: &plan::Water, r: &mut Rng) -> (Vec3, Vec2) {
    let tip = flat(b.end); let h = |p: Vec2| (w.height)(p.x, p.y); let out = flat(b.jetty);
    let a = (tip - at).to_angle(); let mut dive = vec3(out.x, h(out), out.y); let mut best = 0.0;
    for k in 0..28 { let p = tip + rot(vec2(5.0 + (k / 7) as f32 * 3.0, 0.0), a + ((k % 7) as f32 - 3.0) * 0.28); let y = h(p); if (-9.0..-1.6).contains(&y) && -y > best && b.slabs.iter().all(|s| s.top_at(p).is_none()) { best = -y; dive = vec3(p.x, y, p.y); } }
    let first = r.f() * TAU;
    for d in [300.0, 240.0, 180.0, 120.0, 80.0] { for k in 0..24 { let p = out + rot(vec2(d, 0.0), first + k as f32 / 24.0 * TAU); if (1..=16).all(|n| h(out.lerp(p, n as f32 / 16.0)) < -0.9) { return (dive, p); } } }
    (dive, tip + rot(vec2(45.0, 0.0), a))
}
