//! Where the fire meets the game: what there is to burn about a point, what becomes of a thing burnt out, who is hurt and told.
use super::*;
use crate::{land::CHUNK, weather::Kind};

/// Whether a part burns: KIT says which are of wood.
pub fn wooden(id: PartId, style: u8) -> bool { kit::wooden(id, style) }
/// How long a growth burns, how big, how readily; None for what does not burn (stone, coral, ice, what stands in the sea).
fn growth(k: Scatter, scale: f32) -> Option<(f32, f32, f32, bool)> {
    let s = scale.clamp(0.3, 3.0);
    Some(match k {
        Scatter::PalmTree | Scatter::Broadleaf | Scatter::Pine | Scatter::Mangrove => (50.0 * s, 1.6 * s, 0.6, false),
        Scatter::DeadTree | Scatter::Bamboo => (30.0 * s, 1.4 * s, 1.3, false),
        Scatter::Shrub | Scatter::Driftwood => (14.0 * s, 0.9 * s, 1.0, false),
        Scatter::Grass | Scatter::Fern | Scatter::FlowerPatch => (9.0, 0.6, 1.5, true),
        _ => return None,
    })
}
/// The trees, brush and grass of the chunks last asked about, kept so a fire does not ask the land twice a second.
#[derive(Clone, Debug, Default)]
pub(crate) struct Grown { list: Vec<((i32, i32), f32, Vec<(usize, Thing)>)> }
/// The land's own number for the `n`th growth of a chunk, as land/reap.rs makes it (its `id_of` is not public: keep the two alike).
fn grown_id(cx: i32, cz: i32, n: usize) -> u64 { ((cx + (1 << 19)) as u64 & 0xf_ffff) << 44 | ((cz + (1 << 19)) as u64 & 0xf_ffff) << 24 | (n as u64 & 0xff_ffff) }
impl Grown {
    fn of(&mut self, g: &Game, c: (i32, i32)) -> &[(usize, Thing)] {
        let now = g.played as f32;
        if let Some(n) = self.list.iter().position(|e| e.0 == c && now - e.1 < 20.0 && now >= e.1) { return &self.list[n].2; }
        self.list.retain(|e| e.0 != c);
        if self.list.len() >= 6 { self.list.remove(0); }
        let things = g.land.scatter(c.0, c.1).iter().enumerate().filter_map(|(n, q)| { let (fuel, size, quick, small) = growth(q.kind, q.scale)?; let k = grown_id(c.0, c.1, n); Some((n, Thing { pos: q.pos + Vec3::Y * if small { 0.1 } else { 0.5 }, what: if small { What::Grass(k) } else { What::Growth(k) }, fuel, size, quick })) }).collect();
        self.list.push((c, now, things));
        &self.list[self.list.len() - 1].2
    }
}
/// Everything that could catch within `r` of `p`: wooden parts, growth, huts. Nothing under the water.
fn things(g: &Game, grown: &mut Grown, p: Vec3, r: f32, out: &mut Vec<Thing>) {
    if !p.is_finite() || !(r > 0.0) { return; }
    let water = g.water();
    let dry = |q: Vec3| q.y > water.height(q.x, q.z) + 0.05;
    // ── What is built ── (As KIT's `Works::wooden_near` finds them, but by the cell, which is what a flame is kept by.)
    for s in &g.works.list {
        if s.pos.distance_squared(p) > 120.0 * 120.0 { continue; }
        let root = s.root();
        let own = root.inverse().transform_point3(p);
        for q in &s.parts {
            if q.built < 1.0 || !wooden(q.id, q.style) { continue; }
            let at = seat(q.cell, q.turn, q.id);
            if at.distance_squared(own) > r * r { continue; }
            let pos = root.transform_point3(at);
            if dry(pos) { out.push(Thing { pos, what: What::Part { of: s.id, cell: q.cell, id: q.id }, fuel: 34.0, size: 1.1, quick: 1.0 }); }
        }
    }
    // ── What grows ──
    let f = |v: f32| (v / CHUNK).floor() as i32;
    if p.x.abs() < 3.0e5 && p.z.abs() < 3.0e5 {
        for cz in f(p.z - r)..=f(p.z + r) { for cx in f(p.x - r)..=f(p.x + r) {
            for (n, t) in grown.of(g, (cx, cz)) { let m = r + t.size * 0.3; if t.pos.distance_squared(p) <= m * m && dry(t.pos) && !g.land.gone(cx, cz, *n) { out.push(*t); } }
        } }
    }
    // ── Huts ──
    for v in &g.villages.list {
        if v.pos.distance(glam::vec2(p.x, p.z)) > v.radius + 12.0 + r { continue; }
        for (n, q) in v.props.iter().enumerate() {
            if !matches!(q.kind, VillageProp::HutThatch | VillageProp::HutRound | VillageProp::HutGable | VillageProp::HutShed | VillageProp::HutCabin | VillageProp::HutTent) { continue; }
            let pos = q.pos + Vec3::Y * 1.6;
            if pos.distance(p) <= r + 2.0 && dry(pos) { out.push(Thing { pos, what: What::Hut { village: v.id, prop: n as u16 }, fuel: 26.0, size: 2.4, quick: 0.5 }); }
        }
    }
}
fn air(g: &Game) -> Air { Air { wind: g.weather.wind(), rain: g.weather.rain, pace: pace(g.world.difficulty) } }
/// Tells of what has just caught: once for each kind of thing, then not again for a while.
fn tell(g: &mut Game, ev: &mut Events) {
    let fresh = std::mem::take(&mut g.blaze.fresh);
    for f in &fresh {
        ev.push(Event::Sound(Cue::FireLit, Some(f.pos), 0.6));
        let (slot, line) = match f.what {
            What::Part { id, .. } => (0, if matches!(id, PartId::Floor | PartId::Stair) { "Your deck is alight".to_string() } else { format!("Your {} is alight", kit::spec(id).label.to_lowercase()) }),
            What::Growth(_) | What::Grass(_) => (1, "The brush has caught fire".to_string()),
            What::Hut { village, .. } => (2, g.villages.list.iter().find(|v| v.id == village).map_or("A hut is alight".to_string(), |v| format!("A hut is alight at {}", v.name))),
        };
        if g.blaze.told[slot] <= 0.0 && f.pos.distance(g.body.pos) < 150.0 {
            g.blaze.told[slot] = 40.0;
            ev.push(Event::News(line, Tone::Bad));
            if slot == 0 { ev.push(Event::News("Strike the flames to beat them out. A bucket puts them out at a blow, and so does rain".into(), Tone::Plain)); }
        }
    }
    let mut fresh = fresh; fresh.clear(); g.blaze.fresh = fresh;
}
/// Sets alight the nearest thing that can burn within `r` of `p`. False if there is nothing, or it is too wet.
pub fn ignite(g: &mut Game, p: Vec3, r: f32, ev: &mut Events) -> bool {
    if g.weather.rain > 0.75 || g.solid().wet(p) { return false; }
    let mut blaze = std::mem::take(&mut g.blaze);
    let mut grown = std::mem::take(&mut blaze.grown);
    let mut list = std::mem::take(&mut blaze.near);
    list.clear();
    things(g, &mut grown, p, r, &mut list);
    list.sort_by(|a, b| a.pos.distance_squared(p).total_cmp(&b.pos.distance_squared(p)));
    let lit = list.iter().any(|t| blaze.light(*t, 0.35));
    blaze.near = list; blaze.grown = grown; g.blaze = blaze;
    tell(g, ev);
    lit
}
/// A blow at the flames: knocks them down, and out if they are low. True if there were any in reach.
pub fn beat(g: &mut Game, p: Vec3, r: f32, ev: &mut Events) -> bool {
    let Some((n, _)) = g.blaze.nearest(p, r + 1.0) else { return false };
    let at = g.blaze.flames[n].pos;
    g.blaze.cool(at, 0.6, 0.55);
    ev.push(Event::Burst(at + Vec3::Y * 0.4, vec3(0.2, 0.19, 0.18), 12));
    ev.push(Event::Sound(Cue::Bump, Some(at), 0.5));
    true
}
/// Water thrown over a place (a bucket, a hose, a wave): everything burning within `r` is out.
pub fn douse(g: &mut Game, p: Vec3, r: f32, ev: &mut Events) -> bool {
    let any = g.blaze.cool(p, r, 2.0);
    if any { ev.push(Event::Burst(p + Vec3::Y * 0.4, vec3(0.85, 0.88, 0.9), 16)); ev.push(Event::Sound(Cue::Splash, Some(p), 0.5)); }
    any
}
/// What becomes of a thing burnt right out.
fn burnt(g: &mut Game, f: Flame, ev: &mut Events) {
    ev.push(Event::Burst(f.pos + Vec3::Y * 0.3, vec3(0.09, 0.08, 0.07), 22));
    ev.push(Event::Sound(Cue::Crack, Some(f.pos), 0.5));
    match f.what {
        // Gone with nothing given back, and what only it held up with it. The last floor there is to stand on stays, charred.
        What::Part { of, cell, id } => {
            let Some(part) = g.works.get(of).and_then(|s| s.parts.iter().position(|q| q.cell == cell && q.id == id)) else { return };
            let _ = g.works.burn(of, part);
        }
        // Burnt growth is taken, as if it had been felled: the land grows it back in its own time, and then it can burn again.
        What::Growth(k) | What::Grass(k) => { let back = g.played as f32 + if f.what.small() { 900.0 } else { 3600.0 }; g.land.reap(k, back); g.blaze.burnt.retain(|b| *b != k); }
        // The people get to it before it is all gone, and they know who lit it.
        What::Hut { village, .. } => {
            if let Some(k) = g.villages.friend.iter_mut().find(|k| k.0 == village) { k.1 = k.1.saturating_sub(15); }
            let name = g.villages.list.iter().find(|v| v.id == village).map_or(String::new(), |v| v.name.clone());
            if f.pos.distance(g.body.pos) < 200.0 { ev.push(Event::News(if name.is_empty() { "They have put the fire out. They will not forget it".into() } else { format!("They have put the fire out at {name}. They will not forget it") }, Tone::Bad)); }
        }
    }
}
/// Moves the fire on with the game.
pub fn tick(g: &mut Game, dt: f32, ev: &mut Events) {
    for t in &mut g.blaze.told { *t = (*t - dt).max(0.0); }
    let struck = g.weather.struck;
    if g.blaze.flames.is_empty() && g.fires.is_empty() && struck.is_none() { g.blaze.sting = 0.0; return; }
    // What is built heaves on the swell: its flames go with it, and with whatever became of it.
    for n in (0..g.blaze.flames.len()).rev() {
        let What::Part { of, cell, id } = g.blaze.flames[n].what else { continue };
        match g.works.get(of).and_then(|s| Some((s.root(), s.parts.iter().find(|q| q.cell == cell && q.id == id)?))) {
            Some((root, q)) => g.blaze.flames[n].pos = root.transform_point3(seat(cell, q.turn, id)),
            None => { g.blaze.flames.swap_remove(n); }
        }
    }
    let (air, water) = (air(g), g.water());
    let mut blaze = std::mem::take(&mut g.blaze);
    let mut grown = std::mem::take(&mut blaze.grown);
    let mut done = vec![];
    {
        let mut rng = std::mem::replace(&mut g.rng, Rng::new(0));
        let game = &*g;
        blaze.step(dt, &air, &mut rng, &mut |p, r, out| things(game, &mut grown, p, r, out), &|p| p.y < water.height(p.x, p.z) - 0.1 && !game.works.dry(p), &mut done);
        g.rng = rng;
    }
    // A camp fire laid by something wooden; never the grass it sits in.
    blaze.crackle -= dt;
    if blaze.crackle <= 0.0 {
        blaze.crackle = 1.0;
        let mut list = std::mem::take(&mut blaze.near);
        for k in 0..g.fires.len() {
            let at = g.fires[k].0;
            list.clear();
            things(g, &mut grown, at, 1.7, &mut list);
            for t in list.iter().filter(|t| !t.what.small()) { if air.rain < 0.4 && g.rng.chance(0.045 * air.pace * t.quick) { blaze.light(*t, 0.2); } }
        }
        // Lightning finds a tree now and then, and on the harder games a roof.
        if let Some(far) = struck.filter(|f| *f < 1500.0) { if g.weather.kind == Kind::Storm && g.rng.chance(0.3) {
            let a = g.rng.range(0.0, TAU); let p = g.body.pos + vec3(a.cos(), 0.0, a.sin()) * g.rng.range(18.0, 60.0).min(far.max(18.0));
            list.clear();
            things(g, &mut grown, p, 14.0, &mut list);
            let home = !matches!(g.world.difficulty, Difficulty::Easy | Difficulty::Creative);
            if let Some(t) = list.iter().find(|t| matches!(t.what, What::Growth(_)) || home && matches!(t.what, What::Part { id: PartId::Roof | PartId::Post | PartId::Awning, .. })) {
                if blaze.light(*t, 1.0) { ev.push(Event::News("Lightning has set something alight".into(), Tone::Bad)); ev.push(Event::Burst(t.pos + Vec3::Y, vec3(1.0, 0.9, 0.6), 30)); }
            }
        } }
        blaze.near = list;
        // The sound of it, from the nearest.
        if let Some((n, far)) = blaze.nearest(g.body.pos, 40.0) { ev.push(Event::Sound(Cue::FireLit, Some(blaze.flames[n].pos), (0.35 * (1.0 - far / 40.0)).max(0.05))); }
        // Whatever lives and stands in it is burnt.
        if !blaze.flames.is_empty() { blaze.turn = (blaze.turn + 1) % blaze.flames.len(); let f = blaze.flames[blaze.turn]; if f.heat > 0.5 { crate::fight::hurt(g, f.pos - Vec3::Y * 0.3, Vec3::Y, 1.0 + f.size * 0.5, 1.0, ev); } }
    }
    blaze.grown = grown;
    g.blaze = blaze;
    for f in done { burnt(g, f, ev); }
    tell(g, ev);
    // ── Standing in it ──
    let b = &g.body;
    let mid = b.pos + Vec3::Y * 0.8;
    let hot = g.blaze.flames.iter().any(|f| f.heat > 0.4 && (f.pos - mid).with_y(0.0).length() < 0.45 + f.size * 0.45 && (f.pos.y - mid.y).abs() < 1.6);
    if hot && !b.wet && g.helm().is_none() {
        if g.blaze.sting == 0.0 { ev.push(Event::News("You are in the fire: get out of it".into(), Tone::Bad)); }
        g.blaze.sting += dt;
        g.body.hurt = g.body.hurt.max(0.5);
        if g.blaze.sting > 1.2 && !g.creative() {
            g.blaze.sting = 0.2;
            if g.body.wound(ev) { ev.push(Event::LostLife("The fire".into())); }
            ev.push(Event::Shake(0.5));
        }
    } else { g.blaze.sting = (g.blaze.sting - dt * 0.5).max(0.0); }
}
