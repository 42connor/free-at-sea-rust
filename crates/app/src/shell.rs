//! The whole page in one place: what is being done (title, making ready, playing), the loop, and who is told what.
use crate::{host, keys::{self, Press, Shared}, pad::{self, Pad, button as b}, quality::Governor, saves, settings::Settings, sound::Sound, ui::{Out, SaveCard, Sheet, Ui, dom, hud::key_for}, work::flat};
use fas_core::{event::{Cue, Event, Events}, game::Game, ids::*, input::*, math::{lerp, yaw_of}, view::{Hud, Over}};
use fas_draw::{Camera, ChunkKey, ChunkMesh, MeshData, SetKey, Upload, Vertex};
use fas_gfx::{Quality, Renderer};
use fas_models::Library;
use fas_view::{View, Want};
use glam::{Vec2, vec2, vec3};
use std::{cell::{Cell, RefCell}, collections::{HashSet, VecDeque}, rc::Rc, sync::Arc};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{HtmlCanvasElement, HtmlElement};

/// Radians of look to a pixel of mouse, and to a second of a stick held right over.
const MOUSE: f32 = 0.0022;
const STICK: f32 = 3.2;
const AUTOSAVE: f64 = 60.0;
/// The longest a world waits behind its loading line for the ground to be in.
const PATIENCE: f64 = 20.0;
/// How much of the near ground (260 m about, nearest first) must be in: about the nearest 150 m. Coarser ground lies under
/// the rest until it comes.
const ENOUGH: f32 = 0.7;
const CHART: usize = 512;

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Config { kind: String, dev: bool, drag: bool, /// Where the sound's two files are.
    audio: String, worklet: String }
pub enum Phase {
    Title,
    /// The loading line is shown for a frame or two before the long work of making a world.
    Make(u8, Box<dyn FnOnce() -> Game>),
    Fill(f64),
    Play,
}
/// What came back from something that was waited for.
enum Done { Mesh(u32, Want, ChunkMesh), Lost(u32, Want), Chart(u32, Vec<f32>), Picture(String, String), Saves(Vec<SaveCard>), Saved(bool, Result<(), String>), World(u32, String, String), File(String), Card(Result<Renderer, String>) }
type Post = Rc<RefCell<Vec<Done>>>;

pub struct App {
    cfg: Config, win: web_sys::Window, doc: web_sys::Document, stage: HtmlElement, canvas: HtmlCanvasElement, store: Option<web_sys::Storage>,
    lib: Arc<Library>, pub game: Game, view: View, gfx: Option<Renderer>, pub ui: Ui, pub settings: Settings, sound: Rc<RefCell<Sound>>, keys: Shared, pad: Pad, post: Post,
    pub phase: Phase, pub sheet: Option<Sheet>, over: Option<Over>, hud: Hud, hud_due: f32,
    /// What happened this frame, and what the interface has yet to be told.
    events: Events, told: Events,
    yaw: f32, pitch: f32, run: bool, wheel: f32,
    /// How far the deck had turned under the player at the last look.
    turned: f32,
    /// The boat they steer, and how she lay.
    hull: Option<(u32, f32)>,
    last: f64, /// When the world was last drawn.
    drawn: f64, size: (u32, u32), resized: Rc<Cell<bool>>, still: u32, governor: Governor, first: bool,
    /// Each world made is another: what was asked for an older one is let go by.
    epoch: u32, flying: usize, mine: VecDeque<Want>, dug: usize, charted: bool, pictured: bool,
    /// What the card holds, so that it can be dropped when the world is another.
    kept: HashSet<ChunkKey>, sets: HashSet<SetKey>, stale: Vec<Upload>,
    slot: u32, pub saves: Vec<SaveCard>, saved: f64, picture: String, due: Option<bool>, photo: bool, hinted: bool, sound_due: f32,
    /// Development: what is held down, set by a script.
    pub hold: Option<Input>,
    frames: u32, frame_ms: f32, work_ms: f32,
}
thread_local! { static APP: RefCell<Option<Rc<RefCell<App>>>> = const { RefCell::new(None) }; }
/// The app, for the page's events and the development handle.
pub fn with<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> { let a = APP.with_borrow(|a| a.clone())?; let mut a = a.try_borrow_mut().ok()?; Some(f(&mut a)) }

fn now(win: &web_sys::Window) -> f64 { win.performance().map_or(0.0, |p| p.now() / 1000.0) }
fn words(e: JsValue) -> String { js_sys::Reflect::get(&e, &"message".into()).ok().and_then(|m| m.as_string()).unwrap_or_else(|| format!("{e:?}")) }
fn title_world() -> NewWorld { NewWorld { seed: "free at sea".into(), sea: SeaId::Isles, difficulty: Difficulty::Creative, name: String::new(), look: 0, site: 0 } }

async fn card(canvas: HtmlCanvasElement, lib: Arc<Library>, s: fas_gfx::Settings) -> Result<Renderer, String> {
    let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
    d.backends = if cfg!(feature = "webgl") { wgpu::Backends::GL } else { wgpu::Backends::BROWSER_WEBGPU };
    let instance = wgpu::Instance::new(d);
    let size = (canvas.width().max(1), canvas.height().max(1));
    #[cfg(target_arch = "wasm32")]
    let surface = Some(instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas)).map_err(|e| e.to_string())?);
    #[cfg(not(target_arch = "wasm32"))]
    let surface = None;
    let mut g = Renderer::new(&instance, surface, size, &lib.models, s).await?;
    host::mark("fas-card");
    // What a first picture needs is compiled in the background where the browser can (host.js, `dry`), the title still moving.
    if host::dry(true) { g.rehearse(false); host::dry(false); host::step("Mixing the colours", 0.82).await; host::pipes(20000.0).await; }
    // Then made: the slow things one at a time, with a breath between for the page.
    loop { let k = g.warm(); if !(k < 1.0) { break; } host::step("Mixing the colours", 0.8 + 0.2 * k).await; }
    // The other pipelines likewise, while the game is already on the screen; the renderer does without them until then.
    if host::dry(true) { g.rehearse(true); host::dry(false); let held = g.hold(); wasm_bindgen_futures::spawn_local(async move { host::pipes(30000.0).await; held.store(false, std::sync::atomic::Ordering::Relaxed); }); }
    host::mark("fas-warm");
    Ok(g)
}

/// Every model, from the parts the workers have been making since before this began. A part that did not come, or came
/// broken, is made here.
async fn library() -> Library {
    let got = js_sys::Array::from(&host::parts().await);
    let mut parts = Vec::with_capacity(fas_models::PARTS);
    for k in 0..fas_models::PARTS {
        let sent = got.get(k as u32).dyn_into::<js_sys::Uint8Array>().ok().and_then(|b| Library::unpack(&b.to_vec()));
        got.set(k as u32, JsValue::NULL);
        parts.push(match sent { Some(l) => l, None => { host::step("Building what floats", 0.5 + 0.02 * k as f32).await; Library::part(k) } });
    }
    Library::of(parts)
}

#[wasm_bindgen]
pub async fn start(config: String) -> Result<(), JsError> {
    std::panic::set_hook(Box::new(|p| { console_error_panic_hook::hook(p); host::crashed(&p.to_string()); }));
    let cfg: Config = serde_json::from_str(&config).unwrap_or_default();
    let win = web_sys::window().ok_or_else(|| JsError::new("No page"))?;
    let doc = win.document().ok_or_else(|| JsError::new("No page"))?;
    let find = |q: &str| doc.query_selector(q).ok().flatten().ok_or_else(|| JsError::new("The page is not whole"));
    let stage: HtmlElement = find("#stage")?.unchecked_into();
    let root: HtmlElement = find("#ui")?.unchecked_into();
    let canvas: HtmlCanvasElement = find("#stage canvas")?.unchecked_into();
    let store = win.local_storage().ok().flatten();
    let kept = |k: &str| store.as_ref().and_then(|s| s.get_item(k).ok().flatten());
    let settings = Settings::read(&kept("fas-settings").unwrap_or_default());
    let coarse = win.match_media("(pointer: coarse)").ok().flatten().is_some_and(|m| m.matches());
    let guess = kept("fas-quality").and_then(|q| q.parse().ok()).unwrap_or(if coarse { 0 } else if cfg.kind == "webgl" { 1 } else { 2 });
    let post: Post = Default::default();
    listen_pool(&post);
    // The world is laid out here while the workers make the models.
    host::step("Laying out the seas", 0.3).await;
    let mut game = Game::new(title_world());
    game.clock.at = 0.07;
    host::mark("fas-world");
    let lib = Arc::new(library().await);
    host::mark("fas-models");
    let sound = Rc::new(RefCell::new(Sound::from(&cfg.worklet, &cfg.audio)));
    sound.borrow_mut().volumes(&settings);
    let keys: Shared = Default::default();
    { let mut k = keys.borrow_mut(); k.bind(&settings); k.drag = cfg.drag; }
    keys::attach(&keys, &stage, &win, &doc);
    let mut app = App {
        ui: Ui::new(&root), view: View::new(lib.clone()), lib: lib.clone(), hud: game.hud(), yaw: 0.0, pitch: 0.0, game, gfx: None, settings, sound: sound.clone(), keys: keys.clone(), pad: Pad::default(), post,
        phase: Phase::Title, sheet: None, over: None, hud_due: 0.0, events: vec![], told: vec![], run: false, wheel: 0.0, turned: 0.0, hull: None, drawn: 0.0,
        last: now(&win), size: (0, 0), resized: Rc::new(Cell::new(true)), still: 0, governor: Governor::new(guess), first: true,
        epoch: 0, flying: 0, mine: Default::default(), dug: 0, charted: false, pictured: false, kept: Default::default(), sets: Default::default(), stale: vec![],
        slot: 0, saves: vec![], saved: 0.0, picture: String::new(), due: None, photo: false, hinted: false, sound_due: 0.0, hold: None, frames: 0, frame_ms: 0.0, work_ms: 0.0,
        cfg, win: win.clone(), doc: doc.clone(), stage, canvas, store,
    };
    app.measure();
    dom::apply(&app.settings);
    app.ui.hud.visible(false);
    app.enter();
    // The workers begin on the ground while the card is being made ready.
    app.ask_ground();
    host::step("Mixing the colours", 0.8).await;
    app.gfx = Some(card(app.canvas.clone(), lib, app.gfx_settings()).await.map_err(|e| JsError::new(&e))?);
    let app = Rc::new(RefCell::new(app));
    APP.set(Some(app.clone()));
    app.borrow().list_saves();
    // ── The page's own moments ──
    for name in ["resize", "orientationchange"] { let r = app.borrow().resized.clone(); keys::on(&win, name, move |_: web_sys::Event| r.set(true)); }
    keys::on(&win, "blur", |_: web_sys::Event| { with(|a| a.away()); });
    keys::on(&win, "pagehide", |_: web_sys::Event| { with(|a| a.autosave()); });
    let d = doc.clone();
    keys::on(&doc, "visibilitychange", move |_: web_sys::Event| {
        let hidden = d.hidden();
        with(|a| { if hidden { a.autosave(); a.away(); } a.sound.borrow_mut().suspend(hidden); a.last = now(&a.win); a.governor.wait(2.0); });
    });
    // A browser lets sound begin only from inside a press.
    for name in ["pointerdown", "keydown", "touchend"] { let s = sound.clone(); keys::on(&win, name, move |_: web_sys::Event| if let Ok(mut s) = s.try_borrow_mut() { s.resume(); }); }
    // A browser that will not give the pointer at all: the view is dragged instead.
    let refused = Cell::new(0);
    keys::on(&doc, "pointerlockerror", move |_: web_sys::Event| { refused.set(refused.get() + 1); if refused.get() > 4 { keys.borrow_mut().drag = true; } });
    let tick: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Default::default();
    let again = tick.clone();
    *tick.borrow_mut() = Some(Closure::new(move |t: f64| {
        if let Ok(mut a) = app.try_borrow_mut() { a.frame(t / 1000.0); }
        if let (Some(w), Some(c)) = (web_sys::window(), &*again.borrow()) { let _ = w.request_animation_frame(c.as_ref().unchecked_ref()); }
    }));
    if let Some(c) = &*tick.borrow() { let _ = win.request_animation_frame(c.as_ref().unchecked_ref()); }
    Ok(())
}
fn listen_pool(post: &Post) {
    let want = |lod, x, z, rev| Want { key: ChunkKey { lod, x, z }, rev };
    let p = post.clone();
    let mesh: Closure<host::MeshFn> = Closure::new(move |epoch, lod, x, z, rev, origin: js_sys::Float32Array, verts: js_sys::Uint8Array, indices: js_sys::Uint8Array| {
        let mut v = vec![<Vertex as bytemuck::Zeroable>::zeroed(); verts.length() as usize / size_of::<Vertex>()];
        verts.copy_to(bytemuck::cast_slice_mut(&mut v));
        let mut i = vec![0u32; indices.length() as usize / 4];
        indices.copy_to(bytemuck::cast_slice_mut(&mut i));
        let mut o = [0f32; 3];
        origin.copy_to(&mut o);
        p.borrow_mut().push(Done::Mesh(epoch, want(lod, x, z, rev), ChunkMesh { origin: o.into(), mesh: MeshData { verts: v, indices: i } }));
    });
    let p = post.clone();
    let chart = Closure::new(move |epoch, h| p.borrow_mut().push(Done::Chart(epoch, h)));
    let p = post.clone();
    let picture = Closure::new(move |id, url| p.borrow_mut().push(Done::Picture(id, url)));
    let p = post.clone();
    let lost = Closure::new(move |epoch, lod, x, z, rev| p.borrow_mut().push(Done::Lost(epoch, want(lod, x, z, rev))));
    host::pool_listen(&mesh, &chart, &picture, &lost);
    mesh.forget(); chart.forget(); picture.forget(); lost.forget();
}

impl App {
    // ── Worlds ──
    /// Shows a world just made: a new view of it, and the workers told. What the card holds of the last one is dropped.
    fn enter(&mut self) {
        self.epoch += 1; self.flying = 0; self.mine.clear(); self.dug = self.game.land.digs.len(); self.charted = false;
        self.view = View::new(self.lib.clone());
        self.stale.extend(self.kept.drain().map(Upload::DropChunk));
        self.stale.extend(self.sets.drain().map(Upload::DropSet));
        host::pool_world(&serde_json::to_string(&self.game.world).unwrap_or_default(), flat(&self.game.land.digs));
        self.yaw = self.game.body.yaw; self.pitch = self.game.body.pitch; self.turned = self.game.body.turned; self.hull = None;
        self.events.clear(); self.told.clear(); self.game.events.clear();
        self.over = None; self.ui.over(None); self.run = false; self.keys.borrow_mut().clear(); self.governor.wait(5.0);
    }
    fn make(&mut self, slot: u32, f: impl FnOnce() -> Game + 'static) {
        self.open(None); self.slot = slot; self.picture.clear(); self.phase = Phase::Make(2, Box::new(f));
        self.ui.start.show(None); self.ui.hud.visible(false); self.ui.start.loading(Some((0.0, "Laying out the seas")));
    }
    pub fn new_world(&mut self, mut w: NewWorld) {
        if w.seed.trim().is_empty() { w.seed = (0..6).map(|_| (b'a' + (js_sys::Math::random() * 26.0) as u8 % 26) as char).collect(); }
        let slot = saves::free_slot(&self.saves);
        self.make(slot, move || Game::new(w));
    }
    pub fn title(&mut self) {
        self.keep(false); self.open(None);
        // Slot 0 is the title's own world: when it is made, the title comes up.
        self.make(0, || { let mut g = Game::new(title_world()); g.clock.at = 0.07; g });
    }
    /// Something could not be done, said where it will be seen.
    fn refuse(&mut self, why: &str) { if matches!(self.phase, Phase::Play) { self.ui.hud.note(why); } else { self.ui.start.failed(why); } }

    // ── Saves ──
    fn list_saves(&self) {
        let p = self.post.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let mut v: Vec<SaveCard> = match host::saves_list().await { Ok(t) => serde_json::from_str(&t.as_string().unwrap_or_default()).unwrap_or_default(), Err(e) => { web_sys::console::warn_1(&e); vec![] } };
            v.sort_by(|a, b| b.when.total_cmp(&a.when));
            p.borrow_mut().push(Done::Saves(v));
        });
    }
    fn autosave(&mut self) { if self.settings.autosave { self.keep(false); } }
    /// Keeps the world now; `loud` says so on the screen.
    pub fn keep(&mut self, loud: bool) {
        if !matches!(self.phase, Phase::Play) || self.slot == 0 { return; }
        self.saved = now(&self.win);
        let card = saves::card(&self.game, self.slot, self.picture.clone(), js_sys::Date::now());
        let (Ok(text), Ok(c)) = (saves::write(&self.game), serde_json::to_string(&card)) else { return self.refuse("This world could not be written down") };
        self.saves.retain(|s| s.slot != self.slot); self.saves.insert(0, card); self.ui.sheets.saves(&self.saves);
        let (p, slot) = (self.post.clone(), self.slot);
        wasm_bindgen_futures::spawn_local(async move { let r = host::save_put(slot, c, text).await.map(|_| ()).map_err(words); p.borrow_mut().push(Done::Saved(loud, r)); });
    }
    fn fetch(&self, slot: u32) {
        let p = self.post.clone();
        wasm_bindgen_futures::spawn_local(async move { let t = host::save_get(slot).await.map(|t| js_sys::Array::from(&t)).unwrap_or_default(); p.borrow_mut().push(Done::World(slot, t.get(0).as_string().unwrap_or_default(), t.get(1).as_string().unwrap_or_default())); });
    }
    /// From the words of a file, or with none, from a file to be chosen.
    fn import(&mut self, text: String) {
        if text.is_empty() {
            let p = self.post.clone();
            wasm_bindgen_futures::spawn_local(async move { if let Some(t) = host::pick_file().await.ok().and_then(|t| t.as_string()).filter(|t| !t.is_empty()) { p.borrow_mut().push(Done::File(t)); } });
            return;
        }
        match saves::import(&text) { Ok((s, _)) => { self.keep(false); let slot = saves::free_slot(&self.saves); self.make(slot, move || Game::load(s)); } Err(why) => self.refuse(why) }
    }
    fn export(&mut self) {
        let c = saves::card(&self.game, self.slot, self.picture.clone(), js_sys::Date::now());
        match saves::write(&self.game).ok().and_then(|t| saves::export(&t, &c)) { Some(t) if matches!(self.phase, Phase::Play) => host::download(&saves::file_name(&c), &t), _ => self.refuse("There is no world to put in a file") }
    }

    // ── What the interface asks ──
    pub fn open(&mut self, s: Option<Sheet>) {
        if s.is_none() && self.sheet.is_none() { return; }
        self.sheet = s; self.keys.borrow_mut().clear();
        if s == Some(Sheet::Saves) { self.ui.sheets.saves(&self.saves); }
        self.refill();
    }
    fn refill(&mut self) { let data = matches!(self.phase, Phase::Play).then(|| self.game.sheets()); self.ui.sheet(self.sheet, data.as_ref(), &self.settings); self.still = 0; }
    fn close(&mut self) { self.open(None); if matches!(self.phase, Phase::Play) && self.over.is_none() { self.take_pointer(); } }
    fn toggle(&mut self, s: Sheet) { if self.sheet == Some(s) { self.close(); } else { self.open(Some(s)); } }
    fn take_pointer(&self) { if !self.keys.borrow().drag && !self.ui.touch.active() && !self.cfg.dev { host::lock(&self.stage); } }
    pub fn act(&mut self, a: Act) { self.game.act(a); self.still = 0; }
    pub fn ask(&mut self, a: Ask) { self.game.ask(a); if self.sheet.is_some() || self.over.is_some() { self.refill(); } self.still = 0; }
    fn out(&mut self, o: Out) {
        let play = matches!(self.phase, Phase::Play);
        match o {
            Out::Act(a) => if play { self.act(a) },
            Out::Ask(a) => if play { self.ask(a) },
            Out::Open(s) => self.open(Some(s)),
            Out::Close | Out::Resume => self.close(),
            Out::Settings(s) => self.set(s),
            Out::New(w) => { self.keep(false); self.new_world(w); }
            // The world being played goes back to how it was kept; another is kept first.
            Out::Load(n) => { if n != self.slot { self.keep(false); } self.fetch(n); }
            Out::Delete(n) => {
                self.saves.retain(|s| s.slot != n);
                wasm_bindgen_futures::spawn_local(async move { let _ = host::save_delete(n).await; });
                self.ui.sheets.saves(&self.saves); if !play { self.ui.start.show(Some(&self.saves)); }
            }
            Out::Save => { self.due = Some(true); self.still = 0; }
            Out::Export => self.export(), Out::Import(t) => self.import(t), Out::Quit => self.title(),
            Out::Photo => { self.photo = true; self.still = 0; }
        }
    }
    fn set(&mut self, s: Settings) {
        let of = |s: &Settings| (s.quality, s.scale, s.dynamic);
        let fine = of(&s) != of(&self.settings); let bound = s.keys != self.settings.keys;
        self.settings = s; dom::apply(&self.settings);
        if let (Some(l), Ok(t)) = (&self.store, serde_json::to_string(&self.settings)) { let _ = l.set_item("fas-settings", &t); }
        if bound { self.keys.borrow_mut().bind(&self.settings); }
        if fine { self.regrade(); }
        if !self.settings.fps { self.ui.hud.stats(""); }
        self.sound.borrow_mut().volumes(&self.settings);
        if self.sheet.is_some() { self.refill(); }
    }
    fn level(&self) -> i8 { if self.settings.quality >= 0 { self.settings.quality } else { self.governor.level } }
    fn gfx_settings(&self) -> fas_gfx::Settings {
        let q = self.level();
        fas_gfx::Settings { quality: match q { 0 => Quality::Low, 1 => Quality::Medium, 2 => Quality::High, _ => Quality::Ultra }, scale: self.settings.scale, dynamic: self.settings.dynamic, shadows: q >= 1, bloom: q >= 1, ao: q >= 2 }
    }
    fn regrade(&mut self) { let s = self.gfx_settings(); if let Some(g) = &mut self.gfx { g.set(s); } self.governor.wait(3.0); self.still = 0; }

    // ── Moments ──
    /// The player has gone: time stops for them.
    fn away(&mut self) { self.keys.borrow_mut().clear(); if matches!(self.phase, Phase::Play) && self.sheet.is_none() && !self.cfg.dev { self.open(Some(Sheet::Pause)); } }
    fn measure(&mut self) {
        self.resized.set(false);
        let n = |v: Result<JsValue, JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or(1.0);
        let k = self.win.device_pixel_ratio().clamp(0.5, 2.0);
        let px = |v: f64| (v * k).round().clamp(1.0, 8192.0) as u32;
        let s = (px(n(self.win.inner_width())), px(n(self.win.inner_height())));
        if s == self.size { return; }
        self.size = s; self.canvas.set_width(s.0); self.canvas.set_height(s.1); self.still = 0;
        if let Some(g) = &mut self.gfx { g.resize(s); }
    }
    /// The card was taken away (a driver's reset, a laptop asleep): a new canvas, a new renderer, and everything put on it again.
    fn rebuild(&mut self) {
        self.gfx = None; self.kept.clear(); self.sets.clear();
        if let Ok(c) = self.canvas.clone_node() { let c: HtmlCanvasElement = c.unchecked_into(); let _ = self.stage.replace_child(&c, &self.canvas); self.canvas = c; self.canvas.set_width(self.size.0); self.canvas.set_height(self.size.1); }
        let (yaw, pitch, told) = (self.yaw, self.pitch, std::mem::take(&mut self.told));
        self.enter(); self.stale.clear(); self.yaw = yaw; self.pitch = pitch; self.told = told;
        let (p, c, l, s) = (self.post.clone(), self.canvas.clone(), self.lib.clone(), self.gfx_settings());
        wasm_bindgen_futures::spawn_local(async move { let r = card(c, l, s).await; p.borrow_mut().push(Done::Card(r)); });
    }
    fn ask_ground(&mut self) {
        if self.game.land.digs.len() > self.dug { host::pool_digs(flat(&self.game.land.digs[self.dug..])); }
        self.dug = self.game.land.digs.len();
        let hands = host::pool_size();
        if hands == 0 { if self.mine.is_empty() { let w = self.view.wanted(&self.game, 1); self.mine.extend(w); } }
        else { // Behind the loading line much is asked for at once, so that slow frames do not hold it up.
            let deep = if matches!(self.phase, Phase::Fill(_)) { 10 } else { 3 }; let room = (hands * deep).saturating_sub(self.flying); if room > 0 { for w in self.view.wanted(&self.game, room) { self.flying += 1; host::pool_mesh(self.epoch, w.key.lod, w.key.x, w.key.z, w.rev); } } }
        // With no worker left the page meshes for itself, a piece a frame.
        if let Some(w) = self.mine.pop_front() { let m = fas_view::ground(self.game.land.mesh(w.key.lod, w.key.x, w.key.z)); self.view.meshed(w, m); }
    }
    fn arrived(&mut self) {
        let list = std::mem::take(&mut *self.post.borrow_mut());
        for d in list { match d {
            Done::Mesh(e, w, m) => if e == self.epoch { self.flying = self.flying.saturating_sub(1); self.view.meshed(w, m); self.still = 0; },
            Done::Lost(e, w) => if e == self.epoch { self.flying = self.flying.saturating_sub(1); self.mine.push_back(w); },
            Done::Chart(e, h) => if e == self.epoch { let (x, z, step) = self.chart_square(); self.ui.sheets.chart_ground(x, z, step, CHART, &h); },
            Done::Picture(id, url) => { self.ui.sheets.picture(&id, &url); self.ui.hud.picture(&id, &url); }
            Done::Saves(v) => { self.saves = v; self.ui.sheets.saves(&self.saves); if matches!(self.phase, Phase::Title) { self.ui.start.show(Some(&self.saves)); } }
            Done::Saved(loud, Ok(())) => if loud { self.ui.hud.note("Saved"); },
            Done::Saved(_, Err(e)) => { web_sys::console::warn_1(&e.into()); self.ui.hud.note("This world could not be saved: the browser has no room for it, or keeps none"); }
            // The one kept before it stands in for one that cannot be read.
            Done::World(slot, text, before) => match saves::read(&text).or_else(|why| if why == saves::NEWER { Err(why) } else { saves::read(&before).map_err(|_| why) }) { Ok(s) => self.make(slot, move || Game::load(s)), Err(why) => self.refuse(why) },
            Done::File(t) => self.import(t),
            Done::Card(Ok(g)) => { self.gfx = Some(g); self.still = 0; }
            Done::Card(Err(e)) => host::crashed(&format!("The card was lost and could not be had again: {e}")),
        } }
    }
    /// The chart's corner and step: every sea, and the water about them.
    fn chart_square(&self) -> (f32, f32, f32) {
        let (lo, hi) = self.game.atlas.seas.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), s| (a.min(s.1), b.max(s.1)));
        let side = (hi - lo).max_element().max(0.0) + 3000.0; let c = (lo + hi) * 0.5 - side * 0.5;
        (c.x, c.y, side / (CHART - 1) as f32)
    }

    // ── Input ──
    fn asked(&self, a: Act) -> bool { self.hud.prompts.iter().any(|p| p.act == a) }
    fn key(&mut self, id: &'static str, shift: bool) {
        // The chat line (ui/hud/chat.rs): it takes the keyboard until it is sent or shut.
        if id == "chat" || id == "command" { if matches!(self.phase, Phase::Play) && self.sheet.is_none() && self.over.is_none() { self.keys.borrow_mut().clear(); crate::ui::hud::chat::open(if id == "command" { "/" } else { "" }); } return; }
        let sheet = match id { "bench" => Some(Sheet::Bench), "chart" => Some(Sheet::Chart), "pack" => Some(Sheet::Pack), "guide" => Some(Sheet::Guide), "parts" => Some(Sheet::Parts), "spells" => Some(Sheet::Spells), _ => None };
        if let Some(s) = sheet { if self.over.is_none() && !matches!(self.sheet, Some(Sheet::Keys | Sheet::Settings | Sheet::Saves)) { self.toggle(s); } return; }
        if self.stopped() { return; }
        // What the screen says a key does is what it does: that is how righting a boat and whistling for a tow are asked.
        if let Some(a) = self.hud.prompts.iter().find(|p| key_for(&p.act) == Some(id)).map(|p| p.act) { return self.act(a); }
        let a = match id {
            "use" => Act::Use, "refuel" => Act::Refuel,
            "up" => Act::Jump, "tool" => Act::NextTool, "light" => Act::Light, "fire" => Act::Fire, "eat" => Act::Eat, "stow" => Act::Stow, "turn" => Act::Turn, "style" => Act::Style,
            "paint" => Act::Paint(if shift { -1 } else { 1 }), "pass" => Act::Pass, "remove" => Act::Remove, "undo" => Act::Undo, "copy" => Act::Copy, "upgrade" => Act::Upgrade, "empty" => Act::EmptyHand,
            "grab" => Act::Grab, "feed" => Act::Feed, "horn" => Act::Horn, "make" => Act::Make, "view" => Act::View,
            "run" => { if !self.settings.hold_run { self.run = !self.run; } return; }
            _ => return,
        };
        self.act(a);
    }
    fn press(&mut self, p: Press) {
        let play = matches!(self.phase, Phase::Play);
        match p {
            Press::Escape => if self.sheet.is_some() { self.close(); } else if play && self.over.is_some() { self.ask(Ask::CloseCard); } else if play { self.open(Some(Sheet::Pause)); },
            Press::Unlocked => if play && self.sheet.is_none() && self.over.is_none() { self.open(Some(Sheet::Pause)); },
            // (UX) F1 held shows every key for what you are doing (ui/hud/more.rs): hints are switched in Settings.
            Press::Hints => {}
            Press::Counter => { let mut s = self.settings.clone(); s.fps = !s.fps; self.set(s); }
            _ if !play => {}
            Press::Digit(n) => if n > 0 && self.sheet.is_none() { if self.over.is_none() { self.act(Act::Bar(n - 1)); } else if n as usize <= self.answers() { self.ask(Ask::Answer(n - 1)); } },
            Press::Button(n) => if !self.stopped() { if n == 1 { self.act(Act::Copy); } else if n == 2 && self.game.at >= 0 && self.game.helm().is_none() { self.act(Act::Remove); } },
            Press::Key(id, shift) => self.key(id, shift),
        }
    }
    fn answers(&self) -> usize { match &self.over { Some(Over::Card(c)) => c.answers.len(), Some(Over::Talk(t)) => t.answers.len(), None => 0 } }
    /// Time stands still for a sheet and for a card, not for talk.
    fn stopped(&self) -> bool { !matches!(self.phase, Phase::Play) || self.sheet.is_some() || matches!(self.over, Some(Over::Card(_))) }
    fn pad_presses(&mut self, r: &pad::Read) {
        let hit = |n: usize| r.pressed & (1 << n) != 0;
        let play = matches!(self.phase, Phase::Play);
        if hit(b::START) { if self.sheet.is_some() { self.close(); } else if play { self.open(Some(Sheet::Pause)); } return; }
        // Over a sheet, a card or the title the pad walks the words.
        if self.sheet.is_some() || self.over.is_some() || !play {
            if hit(b::DOWN) || hit(b::RIGHT) { host::focus_step(1); }
            if hit(b::UP) || hit(b::LEFT) { host::focus_step(-1); }
            if hit(b::SOUTH) { host::focus_step(0); }
            if hit(b::EAST) && (self.sheet.is_some() || self.over.is_some()) { self.press(Press::Escape); }
            return;
        }
        if hit(b::BACK) { return self.open(Some(Sheet::Chart)); }
        let helm = self.game.helm().is_some(); let build = self.game.at >= 0 && !helm; let either = |a, b| if build { a } else { b };
        let south = if self.asked(Act::Right) { Act::Right } else { Act::Jump };
        let left = if helm { if self.asked(Act::Tow) { Act::Tow } else { Act::Refuel } } else { either(Act::Remove, Act::Stow) };
        for (n, a) in [(b::SOUTH, south), (b::WEST, Act::Use), (b::NORTH, either(Act::Turn, Act::NextTool)), (b::LB, Act::BarStep(-1)), (b::RB, Act::BarStep(1)), (b::R3, Act::View), (b::UP, either(Act::Style, Act::Light)), (b::DOWN, either(Act::EmptyHand, Act::Eat)), (b::LEFT, left), (b::RIGHT, either(Act::Paint(1), Act::Horn))] { if hit(n) { self.act(a); } }
    }
    fn input(&mut self, dt: f32) -> Input {
        let pad = if host::pad(&mut self.pad.raw) { self.pad.read() } else { self.pad.gone(); pad::Read::default() };
        let touch = self.ui.touch.read();
        let mut presses = std::mem::take(&mut self.keys.borrow_mut().presses);
        for p in presses.drain(..) { self.press(p); }
        { let mut k = self.keys.borrow_mut(); if k.presses.is_empty() { k.presses = presses; } }
        if pad.pressed != 0 { self.pad_presses(&pad); }
        let (turn, wheel, main, alt) = { let mut k = self.keys.borrow_mut(); (std::mem::take(&mut k.turn), std::mem::take(&mut k.wheel), k.main, k.alt) };
        if self.stopped() { return Input { yaw: self.yaw, pitch: self.pitch, ..Default::default() }; }
        // A notch of the wheel goes a place along the bar, or a step of the glass; a trackpad's slide, one for each notch's worth.
        if wheel != 0.0 {
            self.wheel = if wheel.signum() == self.wheel.signum() { self.wheel + wheel } else { wheel };
            if self.wheel.abs() >= 40.0 { let d = self.wheel.signum() as i8; self.wheel = 0.0; self.act(if self.game.scope > 0.5 { Act::ScopeStep(-d) } else { Act::BarStep(d) }); }
        }
        let flip = if self.settings.invert { -1.0 } else { 1.0 };
        let near = lerp(1.0, 1.0 / self.game.scope_power.max(1.0), self.game.scope); let k = self.settings.look * near;
        let (d, s) = (turn * MOUSE * k, pad.look * STICK * dt * k);
        self.yaw += d.x + s.x + touch.look.x * near;
        self.pitch = (self.pitch + (s.y - d.y) * flip + touch.look.y * near).clamp(-1.53, 1.53);
        let keys = self.keys.borrow(); let helm = self.game.helm().is_some(); let build = self.game.at >= 0 && !helm;
        let held = |n: usize| pad.held & (1 << n) != 0;
        let mut walk = vec2(keys.axis("left", "right"), keys.axis("back", "ahead")) + pad.walk + touch.walk;
        if helm { walk.y += pad.right - pad.left; }
        Input {
            walk: walk.clamp_length_max(1.0), up: keys.held("up") || touch.up || held(b::SOUTH), down: keys.held("down") || touch.down || held(b::EAST),
            run: touch.run || pad.run || held(b::L3) || if self.settings.hold_run { keys.held("run") } else { self.run },
            main: main || touch.main || if helm { held(b::RB) } else { pad.right > 0.5 }, alt, yaw: self.yaw, pitch: self.pitch,
            telescope: keys.held("scope") || touch.scope || alt && !build || !helm && pad.left > 0.5,
            cast: keys.held("cast"),
        }
    }

    // ── The loop ──
    pub fn frame(&mut self, t: f64) {
        let began = now(&self.win); let gap = (t - self.last).max(0.0) as f32; self.last = t; let dt = gap.min(0.1);
        if self.resized.get() { self.measure(); }
        self.arrived();
        for o in self.ui.drain() { self.out(o); }
        if self.gfx.as_ref().is_some_and(|g| g.lost()) { self.rebuild(); }
        let mut input = self.input(dt);
        if let Some(h) = self.hold { input = Input { yaw: self.yaw, pitch: self.pitch, ..h }; }
        match std::mem::replace(&mut self.phase, Phase::Play) {
            Phase::Title => { self.phase = Phase::Title; self.game.tick(dt, &Input::default()); self.game.events.clear(); self.title_look(t); }
            Phase::Make(0, f) => {
                self.game = f(); self.enter(); self.phase = Phase::Fill(t);
                if self.slot == 0 { self.phase = Phase::Title; self.ui.start.loading(None); self.ui.start.show(Some(&self.saves)); }
            }
            Phase::Make(n, f) => self.phase = Phase::Make(n - 1, f),
            Phase::Fill(since) => {
                let r = self.view.ready().clamp(0.0, 1.0);
                if r < ENOUGH && t - since < PATIENCE { self.phase = Phase::Fill(since); self.ui.start.loading(Some((0.1 + 0.9 * (r / ENOUGH).min(1.0), "Raising the land"))); }
                else { self.ui.start.loading(None); self.ui.hud.visible(true); self.saved = t; self.due = Some(false); self.hud_due = 1.0; self.governor.wait(4.0); self.take_pointer(); }
            }
            Phase::Play => {}
        }
        let (stopped, playing, title) = (self.stopped(), matches!(self.phase, Phase::Play), matches!(self.phase, Phase::Title));
        if playing && !stopped { self.advance(dt, &input); }
        if playing { self.watch_over(); }
        crate::ui::hud::chat::frame(self, dt);
        self.pointer(playing);
        self.ask_ground();
        if playing && self.flying == 0 && self.view.ready() >= 1.0 { self.asides(); }
        // ── The picture ── A world that stands still is drawn until it has settled, and then only now and then.
        self.still = if playing && stopped { self.still + 1 } else { 0 };
        if self.still < 12 || t - self.drawn > 0.2 || self.due.is_some() || self.photo { self.drawn = t; self.draw(if stopped && !title { 0.0 } else { dt }, gap > 0.1); }
        if self.first && self.gfx.is_some() && (self.view.ready() >= 0.5 || t > 8.0) { self.first = false; host::ready(); }
        // A canvas can be read only in the turn it was drawn in.
        if let Some(loud) = self.due.take() { self.picture = host::picture(&self.canvas); self.keep(loud); }
        if std::mem::take(&mut self.photo) { host::photo(&self.canvas); }
        if playing { self.say(dt, stopped); }
        self.sound_due -= dt;
        if self.sound_due <= 0.0 { self.sound_due = 0.15; let mut s = self.sound.borrow_mut(); s.title(title); s.scene(&self.game); }
        self.pace(gap, (now(&self.win) - began) as f32, stopped);
    }
    /// The title's camera goes slowly round a raft on a living sea.
    fn title_look(&mut self, t: f64) {
        let t = t as f32; let a = t * 0.021 + 0.9; let c = self.game.home();
        let mut eye = c + vec3(a.cos() * 23.0, 5.2 + (t * 0.11).sin() * 1.4, a.sin() * 23.0);
        eye.y = eye.y.max(self.game.land.height(eye.x, eye.z) + 2.5);
        self.view.look_from(Some(Camera { eye, yaw: yaw_of(c - eye) + 0.26, pitch: -0.11, roll: 0.0, fov: 0.95, near: 0.1 }));
    }
    /// Time goes on.
    fn advance(&mut self, dt: f32, input: &Input) {
        self.game.tick(dt, input);
        // Something else turned the body (a wake-up, a rescue): the eyes go with it.
        let b = &self.game.body;
        if b.yaw != input.yaw || b.pitch != input.pitch { self.yaw = b.yaw; self.pitch = b.pitch; }
        // And the view turns with the deck it stands on.
        let d = b.turned - std::mem::replace(&mut self.turned, b.turned);
        if d.is_finite() { self.yaw += d; }
        // Or with the hull, at her wheel.
        let hull = self.game.helm().and_then(|n| Some((n, self.game.fleet.boats.get(n as usize)?.yaw)));
        if let (Some((n, now)), Some((m, was))) = (hull, std::mem::replace(&mut self.hull, hull)) && n == m && (now - was).is_finite() { self.yaw += (now - was).sin().atan2((now - was).cos()); }
        self.heed();
    }
    fn heed(&mut self) {
        let from = self.events.len(); self.events.append(&mut self.game.events);
        let (ear, yaw) = (self.game.body.eye(), self.yaw); let mut dawn = false; let mut bench = false; let mut sound = self.sound.borrow_mut();
        for e in &self.events[from..] {
            sound.hear(e, ear, yaw);
            match e {
                Event::Shake(f) => host::rumble(f.clamp(0.0, 1.0), f.clamp(0.0, 1.0) * 0.6, 120.0 + 180.0 * f.clamp(0.0, 1.0)),
                Event::Sound(Cue::Hurt | Cue::Bite, ..) => host::rumble(1.0, 1.0, 220.0),
                Event::Sound(Cue::Place | Cue::Chip | Cue::Strike, _, f) => host::rumble(0.0, 0.35 * f.clamp(0.0, 1.0), 45.0),
                Event::Dawn(_) => dawn = true, Event::Open(_) => bench = true, _ => {}
            }
        }
        if dawn && self.settings.autosave { self.due = Some(false); }
        drop(sound);
        if bench && self.sheet.is_none() && self.over.is_none() { self.open(Some(Sheet::Bench)); }
    }
    fn watch_over(&mut self) {
        if self.game.talk.is_none() && self.game.progress.cards.is_empty() { if self.over.take().is_some() { self.ui.over(None); if self.sheet.is_none() { self.take_pointer(); } } return; }
        let o = self.game.over();
        if o != self.over { if self.over.is_none() { self.keys.borrow_mut().clear(); } self.refill(); self.ui.over(o.as_ref()); self.over = o; self.still = 0; }
    }
    fn pointer(&mut self, playing: bool) {
        let free = !playing || self.sheet.is_some() || self.over.is_some() || crate::ui::hud::chat::is_open(); let fingers = self.ui.touch.active();
        let mut k = self.keys.borrow_mut(); k.playing = !free; k.may_lock = !free && !fingers;
        if free && k.locked && !k.letting { k.letting = true; drop(k); self.doc.exit_pointer_lock(); return; }
        if self.hinted || free { return; }
        let say = !k.locked && k.may_lock && !k.drag; drop(k);
        self.hinted = true; if say { self.ui.hud.note("Click to look about"); }
    }
    /// What can wait until the ground is in: the chart's heights, and once in a visit the catalogue's pictures.
    fn asides(&mut self) {
        if host::pool_size() == 0 { return; }
        if !self.charted { self.charted = true; let (x, z, step) = self.chart_square(); host::pool_chart(self.epoch, x, z, step, CHART as u32); }
        if !self.pictured { self.pictured = true; host::pool_pictures(); }
    }
    /// `held`: the browser kept this frame back, so its length says nothing of how hard the picture is.
    fn draw(&mut self, dt: f32, held: bool) {
        let s = &self.settings; let reach = s.reach * [0.65, 0.85, 1.0, 1.25][self.level().clamp(0, 3) as usize];
        self.view.options = fas_view::Options { fov: s.fov.to_radians(), reach, bob: if s.calm { 0.0 } else { s.bob }, shake: if s.calm { 0.0 } else { s.shake }, aspect: self.size.0 as f32 / self.size.1.max(1) as f32 };
        if !matches!(self.phase, Phase::Title) { self.view.look_from(None); }
        self.view.tick(&self.game, &self.events, dt);
        self.told.append(&mut self.events);
        let Some(g) = &mut self.gfx else { return };
        let mut f = self.view.frame(&self.game, dt);
        for u in &f.uploads { match u { Upload::Chunk(k, _) => { self.kept.insert(*k); } Upload::DropChunk(k) => { self.kept.remove(k); } Upload::Set(k, _) => { self.sets.insert(*k); } Upload::DropSet(k) => { self.sets.remove(k); } } }
        if !self.stale.is_empty() { let mut all = std::mem::take(&mut self.stale); all.append(&mut f.uploads); f.uploads = all; }
        if held { f.dt = 0.0; }
        g.render(f);
        self.frames = self.frames.wrapping_add(1);
    }
    /// The interface: each frame at a screen's usual pace, every other one on a fast screen.
    fn say(&mut self, dt: f32, stopped: bool) {
        self.hud_due += dt;
        if stopped && self.told.is_empty() && self.still > 2 || !stopped && self.hud_due < 1.0 / 75.0 { return; }
        self.hud = self.game.hud();
        self.ui.frame(&self.hud, &self.told, &self.settings, std::mem::take(&mut self.hud_due));
        self.told.clear();
        if !stopped && self.settings.autosave && self.last - self.saved > AUTOSAVE { self.due = Some(false); self.saved = self.last; }
    }
    fn pace(&mut self, gap: f32, work: f32, stopped: bool) {
        if gap < 0.25 { self.frame_ms += (gap * 1000.0 - self.frame_ms) * 0.06; self.work_ms += (work * 1000.0 - self.work_ms) * 0.06; }
        let Some(s) = self.gfx.as_ref().map(|g| g.stats) else { return };
        if !stopped && self.settings.quality < 0 && self.governor.frame(gap, work.max(s.gpu_ms / 1000.0), s.gpu_ms > 0.0) { self.regrade(); if let Some(l) = &self.store { let _ = l.set_item("fas-quality", &self.governor.level.to_string()); } }
        if self.settings.fps && self.frames % 30 == 0 { self.ui.hud.stats(&format!("{:.0} fps  {:.1} ms  gpu {:.1}  {} draws  {}k tris  x{:.2}", 1000.0 / self.frame_ms.max(0.1), self.work_ms, s.gpu_ms, s.draws, s.triangles / 1000, s.scale)); }
    }

    // ── For playtests (window.fas) ──
    pub fn stats(&self) -> serde_json::Value {
        let g = self.gfx.as_ref(); let s = g.map(|g| g.stats).unwrap_or_default();
        serde_json::json!({ "marks": serde_json::from_str::<serde_json::Value>(&host::marks()).unwrap_or_default(), "kind": self.cfg.kind, "adapter": g.map_or(String::new(), |g| g.adapter()), "size": [self.size.0, self.size.1], "frames": self.frames, "frame_ms": self.frame_ms, "work_ms": self.work_ms, "cpu_ms": s.cpu_ms, "gpu_ms": s.gpu_ms, "draws": s.draws, "triangles": s.triangles, "instances": s.instances, "scale": s.scale, "vram_mb": s.vram_mb, "wasm_mb": heap(), "quality": self.level(), "ready": self.view.ready(), "workers": host::pool_size(), "meshing": self.flying, "chunks": self.kept.len(), "models": self.lib.models.len() })
    }
    pub fn phase_name(&self) -> &'static str { match self.phase { Phase::Title => "title", Phase::Make(..) | Phase::Fill(_) => "loading", Phase::Play if self.over.is_some() => "over", Phase::Play if self.sheet.is_some() => "paused", Phase::Play => "playing" } }
    pub fn look(&mut self, yaw: f32, pitch: f32) { self.yaw = yaw; self.pitch = pitch.clamp(-1.53, 1.53); self.game.body.yaw = self.yaw; self.game.body.pitch = self.pitch; }
    /// On by many steps at once, for a script. Stops at a card, as the clock does.
    pub fn skip(&mut self, seconds: f32) {
        let h = self.hold.unwrap_or_default(); let mut left = seconds.clamp(0.0, 3600.0); let mut since = 0.0;
        while left > 0.0 && !matches!(self.over, Some(Over::Card(_))) {
            let dt = left.min(1.0 / 30.0); left -= dt;
            self.advance(dt, &Input { yaw: self.yaw, pitch: self.pitch, ..h }); self.watch_over();
            // The notices live by the same time: what is long past is not told, and the rest is told when it was.
            since += dt;
            if left > 12.0 { self.events.clear(); since = 0.0; }
            else if since >= 0.25 || left <= 0.0 { self.told.append(&mut self.events); self.hud = self.game.hud(); self.ui.frame(&self.hud, &self.told, &self.settings, since); self.told.clear(); since = 0.0; }
        }
    }
    /// A frame now, whether or not the browser would draw one.
    pub fn frame_now(&mut self) { self.frame(self.last + 1.0 / 60.0); }
    /// The chat line was sent: the pointer is taken back, if the game is what is up.
    pub fn retake(&mut self) { if matches!(self.phase, Phase::Play) && self.sheet.is_none() && self.over.is_none() { self.take_pointer(); } }
}
#[cfg(target_arch = "wasm32")]
fn heap() -> f32 { core::arch::wasm32::memory_size(0) as f32 / 16.0 }
#[cfg(not(target_arch = "wasm32"))]
fn heap() -> f32 { 0.0 }
