//! Draws the game without a window, for looking at and for tests. `cargo run -p fas_shot --profile fast -- --help`.
use fas_core::{Vec3, game::Game, ids::*, kit::{BarSlot, Part}, input::{Act, Ask, Difficulty, Input, NewWorld}, land::Land, math::ahead, vec2, vec3, weather::Kind};
use glam::IVec3;
use fas_draw::{Camera, Upload};
use fas_gfx::{Quality, Renderer, Settings};
use fas_models::Library;
use fas_view::{Options, View, Want};
use std::{error::Error, sync::{Arc, atomic::{AtomicUsize, Ordering}}, time::Instant};

type Res<T> = Result<T, Box<dyn Error>>;

const HELP: &str = "fas_shot: a picture of the game, with no window.

  --seed WORD            the world (default \"shot\")        --sea ID       its home sea (isles, kelp, ice, karst, ...)
  --at X,Y,Z             where the player's feet are; Y may be _ for the ground or the water there
  --free                 --at is the eye itself, and the player stays on the raft
  --yaw R --pitch R      which way it looks, radians (0 is +x, turning toward +z; up is +)
  --aim X,Y,Z            looks at that point instead
  --hour H               0 dawn, 0.3 noon, 0.6 dusk, 0.8 night        --day N
  --weather W            clear, windy or storm, settled
  --size WxH             1280x720           --fov R    --reach R   0.5 to 2    --quality low|medium|high|ultra
  --helm ID              at the helm of one (skiff, tug, dinghy, sub, ...), put at --at    --third   seen from behind
  --tool ID  --lit       what is in the hand, and whether it burns    --scope P   the telescope up, P times
  --difficulty D         easy, medium, hard or creative (default)     --site N
  --ticks N              steps of 1/60 s to play before the picture (default 30)
  --script FILE          JSON: [{\"at\": s, \"walk\": [x, y], \"look\": [yaw, pitch], \"turn\": [yaw/s, pitch/s], \"run\"|\"up\"|\"down\"|\"main\"|\"alt\"|\"telescope\": bool,
                         \"act\": \"Jump\" or {\"Bar\": 0}, \"ask\": {...}, \"place\": [x, y|null, z], \"aim\": [x, y, z] or null, \"free\"|\"third\"|\"lit\": bool,
                         \"hour\": h, \"weather\": w, \"helm\": id or null, \"tool\": id, \"legend\": id, \"build\": [[part, x, y, z, turn, style, paint], ...], \"scope\": p or null, \"shot\": \"file.png\", \"home\": true}];
                         what is held stays held until said otherwise; with \"home\" places count from the raft; a place is kept to until \"walk\" or \"place\": null
  --out FILE             shots/shot.png     --bench N   then N frames more, timed
  --info                 says what is in the picture, and where things are";

struct Args { list: Vec<String> }
impl Args {
    fn has(&self, k: &str) -> bool { self.list.iter().any(|a| a == k) }
    fn get(&self, k: &str) -> Option<&str> { self.list.iter().position(|a| a == k).and_then(|n| self.list.get(n + 1)).map(String::as_str) }
    fn num(&self, k: &str) -> Res<Option<f32>> { self.get(k).map(|v| v.parse::<f32>().map_err(|_| format!("{k} wants a number, not {v}").into())).transpose() }
    fn check(&self) -> Res<()> {
        const FLAGS: [&str; 5] = ["--free", "--third", "--lit", "--info", "--help"];
        let mut n = 0;
        while n < self.list.len() {
            let a = self.list[n].as_str();
            if FLAGS.contains(&a) { n += 1; continue; }
            if !a.starts_with("--") || !HELP.contains(&format!("{a} ")) { return Err(format!("what is {a}? See --help").into()); }
            if n + 1 >= self.list.len() { return Err(format!("{a} wants something after it").into()); }
            n += 2;
        }
        Ok(())
    }
}
fn point(s: &str) -> Res<[Option<f32>; 3]> {
    let v: Vec<Option<f32>> = s.split(',').map(|p| if p.trim() == "_" { Ok(None) } else { p.trim().parse().map(Some) }).collect::<Result<_, _>>()?;
    match v[..] { [x, y, z] => Ok([x, y, z]), [x, z] => Ok([x, None, z]), _ => Err(format!("{s} is not X,Y,Z").into()) }
}

/// Meshes ground on every core but one.
fn mesh(land: &Land, wants: &[Want], view: &mut View) {
    let next = AtomicUsize::new(0);
    let n = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(1).clamp(1, 12);
    let made: Vec<_> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..n).map(|_| s.spawn(|| {
            let mut out = vec![];
            while let Some(w) = wants.get(next.fetch_add(1, Ordering::Relaxed)) { out.push((*w, fas_view::ground(land.mesh(w.key.lod, w.key.x, w.key.z)))); }
            out
        })).collect();
        hands.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    });
    for (w, m) in made { view.meshed(w, m); }
}
/// Brings in everything there is to see from here; gives what the renderer must be told.
fn settle(g: &Game, view: &mut View) -> Vec<Upload> {
    let mut up = vec![];
    for _ in 0..30_000 {
        let w = view.wanted(g, 64);
        if !w.is_empty() { mesh(&g.land, &w, view); }
        up.append(&mut view.frame(g, 0.0).uploads);
        if w.is_empty() && view.settled(g) { break; }
    }
    up
}

fn weather(g: &mut Game, w: &str) -> Res<()> {
    let (kind, rough, over, rain) = match w { "clear" => (Kind::Clear, 0.0, 0.0, 0.0), "windy" => (Kind::Windy, 0.4, 0.35, 0.0), "storm" => (Kind::Storm, 1.0, 1.0, 1.0), _ => return Err("weather is clear, windy or storm".into()) };
    g.weather.set(kind, 1e6);
    (g.weather.rough, g.weather.overcast, g.weather.rain) = (rough, over, rain);
    Ok(())
}
/// A place as it was asked for: where no height is given, on the ground or in the water there.
fn place(g: &Game, [x, y, z]: [Option<f32>; 3], free: bool) -> Vec3 {
    let (x, z) = (x.unwrap_or(g.body.pos.x), z.unwrap_or(g.body.pos.z));
    vec3(x, y.unwrap_or(g.land.height(x, z).max(if free { 1.6 } else { -1.2 }) + 0.02), z)
}
/// Calls a vessel there and takes her helm.
fn take(g: &mut Game, id: &str, at: Option<Vec3>, yaw: f32) -> Res<()> {
    let id = VesselId::from_id(id).ok_or_else(|| format!("no vessel called {id}"))?;
    let beside = at.unwrap_or(g.home() + ahead(g.body.yaw) * 14.0);
    let n = g.fleet.call(id, beside);
    let b = g.fleet.boats.get_mut(n as usize).ok_or("she did not come")?;
    if at.is_some() { b.pos = beside; }
    (b.yaw, b.moored, b.fuel) = (yaw, false, 1.0);
    g.body.mode = fas_core::body::Mode::Helm(n);
    Ok(())
}
fn tool(g: &mut Game, t: &str) -> Res<()> { g.body.tool = Tool::from_id(t).ok_or_else(|| format!("no tool called {t}"))?; Ok(()) }

/// A line of the script.
struct Cue { at: f32, what: serde_json::Map<String, serde_json::Value> }
fn script(path: &str) -> Res<Vec<Cue>> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let mut list = vec![];
    for e in v.as_array().ok_or("the script is not a list")? { let what = e.as_object().ok_or("a line of the script is not an object")?.clone(); list.push(Cue { at: what.get("at").and_then(|a| a.as_f64()).unwrap_or(0.0) as f32, what }); }
    list.sort_by(|a, b| a.at.total_cmp(&b.at));
    Ok(list)
}
fn pair(v: &serde_json::Value) -> Res<[f32; 2]> { Ok(serde_json::from_value(v.clone())?) }

fn save(r: &mut Renderer, (w, h): (u32, u32), path: &str) -> Res<()> {
    if let Some(d) = std::path::Path::new(path).parent() { std::fs::create_dir_all(d)?; }
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut p = r.pixels();
    for a in p.iter_mut().skip(3).step_by(4) { *a = 255; }
    e.write_header()?.write_image_data(&p)?;
    println!("{path}");
    Ok(())
}
fn spread(name: &str, v: &mut [f32]) {
    if v.is_empty() { return; }
    v.sort_by(f32::total_cmp);
    println!("{name:12} median {:6.3} ms   p95 {:6.3}   worst {:6.3}", v[v.len() / 2], v[v.len() * 95 / 100], v[v.len() - 1]);
}

fn main() -> Res<()> {
    let a = Args { list: std::env::args().skip(1).collect() };
    if a.has("--help") || a.list.is_empty() { println!("{HELP}"); return Ok(()); }
    a.check()?;
    let began = Instant::now();
    let said = |what: &str| eprintln!("{:7.2} s  {what}", began.elapsed().as_secs_f32());

    // ── The world ──
    let sea = match a.get("--sea") { Some(s) => SeaId::from_id(s).ok_or_else(|| format!("no sea called {s}: {}", SeaId::ALL.iter().map(|s| s.id()).collect::<Vec<_>>().join(", ")))?, None => SeaId::Isles };
    let difficulty = match a.get("--difficulty").unwrap_or("creative") { "easy" => Difficulty::Easy, "medium" => Difficulty::Medium, "hard" => Difficulty::Hard, _ => Difficulty::Creative };
    let mut g = Game::new(NewWorld { seed: a.get("--seed").unwrap_or("shot").into(), sea, difficulty, name: "Shot".into(), look: 0, site: a.num("--site")?.unwrap_or(0.0) as u8 });
    g.clock.at = a.num("--hour")?.unwrap_or(0.25).clamp(0.0, 0.999);
    if let Some(d) = a.num("--day")? { g.clock.day = d as u32; }
    if let Some(w) = a.get("--weather") { weather(&mut g, w)?; }
    let mut yaw = a.num("--yaw")?.unwrap_or(g.body.yaw);
    let mut pitch = a.num("--pitch")?.unwrap_or(0.0);
    let mut free = a.has("--free");
    let mut at = a.get("--at").map(point).transpose()?.map(|p| place(&g, p, free));
    if let (Some(p), false) = (at, free) { g.body.pos = p; }
    if let Some(id) = a.get("--helm") { take(&mut g, id, at.filter(|_| !free), yaw)?; if !free { at = None; } }
    if let Some(t) = a.get("--tool") { tool(&mut g, t)?; }
    if a.has("--lit") { (g.body.torch, g.body.lamp, g.body.lit) = (90.0, 260.0, true); }
    g.third = a.has("--third");
    let mut power = a.num("--scope")?;
    said("the world is made");

    // ── The view and the renderer ──
    let lib = Arc::new(Library::build());
    said(&format!("{} models", lib.models.len()));
    let size = match a.get("--size") { Some(s) => { let (w, h) = s.split_once('x').ok_or("--size is WxH")?; (w.parse::<u32>()?.clamp(16, 7680), h.parse::<u32>()?.clamp(16, 4320)) } None => (1280, 720) };
    let mut view = View::new(lib.clone());
    view.options = Options { fov: a.num("--fov")?.unwrap_or(1.2), reach: a.num("--reach")?.unwrap_or(1.0), aspect: size.0 as f32 / size.1 as f32, ..Default::default() };
    let quality = match a.get("--quality").unwrap_or("high") { "low" => Quality::Low, "medium" => Quality::Medium, "ultra" => Quality::Ultra, _ => Quality::High };
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let mut r = pollster::block_on(Renderer::new(&instance, None, size, &lib.models, Settings { quality, dynamic: false, ..Default::default() }))?;
    said(&format!("drawing with {}", r.adapter()));

    // ── Played on to the moment ──
    let mut aim = a.get("--aim").map(point).transpose()?.map(|p| p.map(|v| v.unwrap_or(0.0))).map(Vec3::from);
    let mut input = Input { telescope: power.is_some(), ..Default::default() };
    let mut turn = [0.0f32; 2];
    let cues = a.get("--script").map(script).transpose()?.unwrap_or_default();
    let dt = 1.0 / 60.0;
    let last = cues.iter().map(|c| c.at).fold(0.0, f32::max);
    let ticks = a.num("--ticks")?.map_or(30.max((last / dt) as usize + 2), |n| n.max(0.0) as usize);
    let mut cue = cues.iter().peekable();
    let mut up = settle(&g, &mut view);
    for n in 0..=ticks {
        let t = n as f32 * dt;
        let mut shots = vec![];
        while let Some(c) = cue.next_if(|c| c.at <= t) {
            // What sort of place it is comes before the place, and that before the helm taken there.
            let mut what: Vec<_> = c.what.iter().collect();
            what.sort_by_key(|(k, _)| match k.as_str() { "free" => 0, "look" => 1, "place" => 2, _ => 3 });
            // With "home", places and what is looked at are counted from the raft.
            let base = if c.what.get("home").is_some() { g.home().with_y(0.0) } else { Vec3::ZERO };
            for (k, v) in what {
                let on = v.as_bool().unwrap_or(false);
                match k.as_str() {
                    "at" | "home" => {}
                    "walk" => { input.walk = vec2(pair(v)?[0], pair(v)?[1]); if !free { at = None; } }
                    "place" => { at = serde_json::from_value::<Option<[Option<f32>; 3]>>(v.clone())?.map(|p| place(&g, [p[0].map(|x| x + base.x), p[1], p[2].map(|z| z + base.z)], free)); if let (Some(p), false) = (at, free) { g.body.pos = p; g.body.vel = Vec3::ZERO; } }
                    "aim" => aim = serde_json::from_value::<Option<[f32; 3]>>(v.clone())?.map(|p| base + Vec3::from(p)),
                    "free" => { free = on; at = None; view.look_from(None); }
                    "third" => g.third = on,
                    "lit" => (g.body.torch, g.body.lamp, g.body.lit) = (90.0, 260.0, on),
                    "hour" => g.clock.at = v.as_f64().unwrap_or(0.25).clamp(0.0, 0.999) as f32,
                    "weather" => weather(&mut g, v.as_str().unwrap_or(""))?,
                    "helm" => if let Some(id) = v.as_str() { take(&mut g, id, at.filter(|_| !free), yaw)?; if !free { at = None; } } else { g.body.mode = fas_core::body::Mode::Foot; },
                    "build" => if let Some(h) = g.works.list.first_mut() {
                        for l in v.as_array().into_iter().flatten() {
                            let id = l.get(0).and_then(|i| i.as_str()).and_then(PartId::from_id).ok_or_else(|| format!("no part called {l}"))?;
                            let n = |k: usize| l.get(k).and_then(|n| n.as_i64()).unwrap_or(0);
                            h.parts.push(Part::new(BarSlot { id, style: n(5) as u8, paint: n(6) as u8 }, IVec3::new(n(1) as i32, n(2) as i32, n(3) as i32), n(4) as u8));
                        }
                        h.rev += 1;
                    },
                    "legend" => { let id = v.as_str().and_then(MythId::from_id).ok_or("no such legend")?; let p = (if free { at.unwrap_or(g.body.pos) } else { g.body.pos }) + ahead(yaw) * 35.0; g.myths.force(id, p.with_y(0.0)); }
                    "tool" => tool(&mut g, v.as_str().unwrap_or(""))?,
                    // (BOSSES) "boss": id wakes one 30 m ahead, as /spawnboss does.
                    "boss" => { let p = (if free { at.unwrap_or(g.body.pos) } else { g.body.pos }) + ahead(yaw) * 30.0; let mut ev = vec![]; g.bosses.spawn(v.as_str().unwrap_or(""), p, &mut ev)?; }
                    "scope" => { power = v.as_f64().map(|p| p as f32); input.telescope = power.is_some(); if power.is_none() { g.scope = 0.0; } }
                    "look" => [yaw, pitch] = pair(v)?,
                    "turn" => turn = pair(v)?,
                    "run" => input.run = on, "up" => input.up = on, "down" => input.down = on, "main" => input.main = on, "alt" => input.alt = on, "telescope" => input.telescope = on,
                    "act" => g.act(serde_json::from_value::<Act>(v.clone())?),
                    "ask" => g.ask(serde_json::from_value::<Ask>(v.clone())?),
                    "shot" => shots.push(v.as_str().ok_or("a shot wants a file's name")?.to_string()),
                    _ => return Err(format!("the script says {k}, which is nothing").into()),
                }
            }
        }
        yaw += turn[0] * dt; pitch = (pitch + turn[1] * dt).clamp(-1.5, 1.5);
        let from = if free { at.unwrap_or(g.body.eye()) } else { g.body.eye() };
        if let Some(p) = aim { let d = (p - from).normalize_or(Vec3::X); yaw = fas_core::math::yaw_of(d); pitch = d.y.clamp(-1.0, 1.0).asin(); }
        (input.yaw, input.pitch) = (yaw, pitch);
        if n > 0 { g.tick(dt, &input); }
        // Held where it was asked for, unless it was told to move.
        if let (Some(p), false) = (at, free) { if g.body.pos.distance(p) > 0.6 { g.body.pos = p; g.body.vel = Vec3::ZERO; } }
        if let Some(p) = power { g.scope = 1.0; g.scope_power = p.clamp(1.0, 16.0); }
        if free { view.look_from(Some(Camera { eye: from, yaw, pitch, roll: 0.0, fov: view.options.fov, near: 0.08 })); }
        let ev = std::mem::take(&mut g.events);
        view.tick(&g, &ev, dt);
        // The last few frames are truly drawn: what is gathered over time (shade, exposure) settles.
        if !shots.is_empty() || n == ticks {
            up.append(&mut settle(&g, &mut view));
            for _ in 0..8 { let mut f = view.frame(&g, dt); if !up.is_empty() { up.append(&mut f.uploads); f.uploads = std::mem::take(&mut up); } r.render(f); }
            for s in shots { save(&mut r, size, &s)?; }
        } else {
            let w = view.wanted(&g, 8);
            if !w.is_empty() { mesh(&g.land, &w, &mut view); }
            up.append(&mut view.frame(&g, dt).uploads);
        }
    }
    said("played and drawn");
    save(&mut r, size, a.get("--out").unwrap_or("shots/shot.png"))?;

    if a.has("--info") {
        let c = view.camera(&g);
        let (chunks, grown, bits) = view.counts();
        println!("eye {:.1} {:.1} {:.1}  yaw {:.3}  pitch {:.3}  sea {}  day {} at {:.3}", c.eye.x, c.eye.y, c.eye.z, c.yaw, c.pitch, g.sea.id(), g.clock.day, g.clock.at);
        println!("{chunks} chunks of ground, {grown} with growth, {bits} bits in the air, {} animals, {} finds, {} people near", g.life.animals.len(), g.finds_now().count(), g.villages.people.iter().filter(|p| p.pos.distance(c.eye) < 200.0).count());
        println!("home {:?}", g.home());
        let sun = g.light().sun_dir;
        println!("sun or moon: up {:.2}, yaw {:.2}", sun.y.clamp(-1.0, 1.0).asin(), fas_core::math::yaw_of(sun));
        // What is looked at, and what stands about it.
        let d = c.forward();
        let seen = g.land.raycast(c.eye, d, 2000.0).map(|h| c.eye + d * h.0).unwrap_or(c.eye + d * 20.0);
        let k = |v: f32| (v / fas_core::land::CHUNK).floor() as i32;
        println!("looks at {seen:.1}, ground normal {:.2}", g.land.normal(seen.x, seen.z));
        let mut about = g.land.scatter(k(seen.x), k(seen.z));
        about.sort_by(|a, b| a.pos.distance_squared(seen).total_cmp(&b.pos.distance_squared(seen)));
        for p in g.villages.people.iter().filter(|p| p.pos.distance(c.eye) < 60.0).take(8) { println!("  {} the {} at {:.1}", p.name, p.trade, p.pos); }
        for p in about.iter().take(6) { println!("  {:?} at {:.1}, scale {:.2}, tall {:.1}", p.kind, p.pos, p.scale, p.tall); }
        for v in &g.villages.list { println!("village {} {} at {:.0},{:.0}, {} props", v.name, v.kind.id(), v.pos.x, v.pos.y, v.props.len()); }
        for (id, p) in &g.atlas.seas { println!("sea {} at {:.0},{:.0}", id.id(), p.x, p.y); }
        let s = r.stats;
        println!("{} draws, {} triangles, {} instances, {:.0} MB", s.draws, s.triangles, s.instances, s.vram_mb);
    }

    // ── Timed ──
    if let Some(n) = a.num("--bench")? {
        let (mut rules, mut seen, mut drawn, mut gpu) = (vec![], vec![], vec![], vec![]);
        for n in 0..n as usize {
            let t0 = Instant::now();
            g.tick(dt, &input);
            if power.is_some() { g.scope = 1.0; }
            let ev = std::mem::take(&mut g.events);
            let t1 = Instant::now();
            view.tick(&g, &ev, dt);
            let w = view.wanted(&g, 2);
            let f = view.frame(&g, dt);
            let t2 = Instant::now();
            r.render(f);
            let t3 = Instant::now();
            if !w.is_empty() { mesh(&g.land, &w, &mut view); }
            let ms = |a: Instant, b: Instant| (b - a).as_secs_f32() * 1000.0;
            // A long step, named: what its ground costs now that it has been asked of once.
            if n > 0 && ms(t0, t1).max(ms(t1, t2)) > 4.0 {
                let (p, c) = (g.body.pos, fas_core::land::CHUNK);
                let again = |f: &dyn Fn()| { let t = Instant::now(); f(); ms(t, Instant::now()) };
                let (x, z) = ((p.x / c).floor() as i32, (p.z / c).floor() as i32);
                println!("spike, frame {n}: rules {:.1} ms, view {:.1} ms at {:.0},{:.0} in {}; again here, height {:.2}, posts {:.2}, finds {:.2}, scatter {:.2}", ms(t0, t1), ms(t1, t2), p.x, p.z, g.sea.id(),
                    again(&|| { std::hint::black_box(g.land.height(p.x, p.z)); }), again(&|| { std::hint::black_box(g.land.posts(p, 2.0)); }), again(&|| { std::hint::black_box(g.land.finds(x, z)); }), again(&|| { std::hint::black_box(g.land.scatter(x, z)); }));
            }
            rules.push(ms(t0, t1)); seen.push(ms(t1, t2)); drawn.push(ms(t2, t3)); gpu.push(r.stats.gpu_ms);
        }
        spread("rules", &mut rules); spread("view", &mut seen); spread("render cpu", &mut drawn); spread("gpu", &mut gpu);
        let s = r.stats;
        println!("{} draws, {} triangles, {} instances", s.draws, s.triangles, s.instances);
    }
    Ok(())
}
