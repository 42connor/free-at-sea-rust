//! The handle playtests drive the game by: `window.fas`, put there by boot.js with `?dev=1`. Everything goes in and out as JSON.
use crate::{shell::{self, App, Phase}, ui::Sheet};
use fas_core::{body::Mode, game::Target, ids::*, input::*, items::{Item, Stock}, weather::Kind};
use glam::{Vec2, Vec3, vec3};
use serde::Deserialize;
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;
fn with<T>(f: impl FnOnce(&mut App) -> T) -> Result<T, JsError> { shell::with(f).ok_or_else(|| JsError::new("The game is not there yet")) }
fn bag(s: &Stock) -> Value { Value::Object(s.iter().map(|(i, n)| (i.id().to_string(), json!(n))).collect()) }
fn state(a: &App) -> Value {
    let g = &a.game; let b = &g.body; let h = g.hud();
    let target = match &g.target {
        None => Value::Null,
        Some(Target::Find(f)) => json!({ "find": format!("{:?}", f.kind), "at": f.pos.to_array() }),
        Some(Target::Person(n)) => json!({ "person": n }), Some(Target::Boat(n)) => json!({ "boat": n }),
        Some(Target::Part(s, k, p)) => json!({ "part": p.id(), "structure": s, "n": k }),
        Some(Target::Ground(p, _)) => json!({ "ground": p.to_array() }), Some(Target::Water(p)) => json!({ "water": p.to_array() }),
        Some(Target::Growth(w)) => json!({ "growth": w.kind.id(), "at": w.pos.to_array() }),
    };
    let mut finds: Vec<_> = g.finds_now().map(|f| (f.pos.distance(b.pos), f)).collect(); finds.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut v = json!({
        "phase": a.phase_name(), "sheet": a.sheet.map(|s| format!("{s:?}")), "over": g.over().map(|o| format!("{o:?}")), "world": g.world, "saves": a.saves.len(),
        "pos": b.pos.to_array(), "vel": b.vel.to_array(), "yaw": b.yaw, "pitch": b.pitch, "mode": b.mode, "under": b.under, "wet": b.wet, "on": b.floor.map(|f| format!("{:?}", f.on)),
        "ground": g.land.height(b.pos.x, b.pos.z), "swell": g.water().height(b.pos.x, b.pos.z),
        "lives": b.lives, "armour": b.armour, "breath": b.breath, "fed": b.fed, "warmth": b.warmth, "tool": b.tool.id(), "lit": b.lit, "bag": bag(&b.bag), "store": bag(&b.store),
        "day": g.clock.day, "at": g.clock.at, "hour": g.clock.phase(), "weather": g.weather.kind.name(), "rough": g.weather.rough, "sea": g.sea.id(), "time": g.time, "played": g.played,
    });
    let more = json!({
        "seas": g.progress.seas, "chapter": g.progress.chapter, "line": h.line, "why": h.why, "goals": h.goals.iter().map(|g| json!([g.label, g.done, g.of, g.met])).collect::<Vec<_>>(),
        "renown": g.progress.renown, "learned": g.progress.learned, "species": g.progress.species, "pages": g.progress.pages, "relics": g.progress.relics,
        "prompts": h.prompts.iter().map(|p| json!({ "act": p.act, "text": p.text, "work": p.work, "no": p.no })).collect::<Vec<_>>(), "warn": h.warn, "target": target, "work": g.work, "hand": g.at,
        "ghost": g.ghost.as_ref().map(|g| json!({ "part": g.part.id.id(), "refusal": g.refusal })), "home": g.home().to_array(), "size": g.works.size(),
        "structures": g.works.list.iter().map(|s| json!({ "pos": s.pos.to_array(), "parts": s.parts.len() })).collect::<Vec<_>>(),
        "boats": g.fleet.boats.iter().map(|v| json!({ "id": v.id.id(), "pos": v.pos.to_array(), "yaw": v.yaw, "speed": v.speed, "fuel": v.fuel, "hull": v.hull })).collect::<Vec<_>>(),
        "villages": g.villages.list.iter().map(|v| json!({ "id": v.id, "name": v.name, "pos": [v.pos.x, v.pos.y], "found": g.villages.found.contains(&v.id) })).collect::<Vec<_>>(),
        "digs": g.land.digs.len(), "finds": finds.iter().take(8).map(|(d, f)| json!([format!("{:?}", f.kind), d, f.pos.to_array()])).collect::<Vec<_>>(),
    });
    if let (Value::Object(v), Value::Object(m)) = (&mut v, more) { v.extend(m); }
    v
}
#[wasm_bindgen]
pub fn dev_state() -> Result<String, JsError> { with(|a| state(a).to_string()) }
#[wasm_bindgen]
pub fn dev_stats() -> Result<String, JsError> { with(|a| a.stats().to_string()) }
#[wasm_bindgen]
pub fn dev_act(a: &str) -> Result<(), JsError> { let x: Act = serde_json::from_str(a)?; with(|a| a.act(x)) }
#[wasm_bindgen]
pub fn dev_ask(a: &str) -> Result<(), JsError> { let x: Ask = serde_json::from_str(a)?; with(|a| a.ask(x)) }
/// Puts the player's feet there.
#[wasm_bindgen]
pub fn dev_teleport(x: f32, y: f32, z: f32) -> Result<(), JsError> {
    let p = vec3(x, y, z); if !p.is_finite() { return Err(JsError::new("Three numbers")); }
    with(|a| { let b = &mut a.game.body; b.pos = p; b.vel = Vec3::ZERO; b.floor = None; b.mode = Mode::Foot; })
}
/// A line as the chat box would send it ("/time set night"): the answers, as [words, tone].
#[wasm_bindgen]
pub fn dev_cmd(line: &str) -> Result<String, JsError> { with(|a| json!(crate::ui::hud::chat::run(a, line).iter().map(|(t, tone)| json!([t, format!("{tone:?}")])).collect::<Vec<_>>()).to_string()) }
#[wasm_bindgen]
pub fn dev_look(yaw: f32, pitch: f32) -> Result<(), JsError> { if !(yaw + pitch).is_finite() { return Err(JsError::new("Two numbers")); } with(|a| a.look(yaw, pitch)) }
/// 0 dawn, 0.6 dusk, 0.72 night, 0.93 first light.
#[wasm_bindgen]
pub fn dev_hour(at: f32) -> Result<(), JsError> { if !at.is_finite() { return Err(JsError::new("A number, 0 to 1")); } with(|a| a.game.clock.at = at.clamp(0.0, 0.999)) }
#[wasm_bindgen]
pub fn dev_weather(kind: &str, seconds: Option<f32>) -> Result<(), JsError> {
    let k = match kind { "clear" => Kind::Clear, "windy" => Kind::Windy, "storm" => Kind::Storm, _ => return Err(JsError::new("clear, windy or storm")) };
    with(|a| a.game.weather.set(k, seconds.unwrap_or(600.0)))
}
#[wasm_bindgen]
pub fn dev_give(item: &str, n: u16) -> Result<(), JsError> { let i = Item::from_id(item).ok_or_else(|| JsError::new("No such thing"))?; with(|a| { a.game.body.bag.add(i, n); }) }
#[wasm_bindgen]
pub fn dev_new(w: &str) -> Result<(), JsError> { let w: NewWorld = serde_json::from_str(w)?; with(|a| a.new_world(w)) }
#[derive(Deserialize, Default)]
#[serde(default)]
struct Held { walk: [f32; 2], up: bool, down: bool, run: bool, main: bool, alt: bool, telescope: bool }
#[wasm_bindgen]
pub fn dev_hold(i: &str) -> Result<(), JsError> {
    let h = if i.is_empty() { None } else { let h: Held = serde_json::from_str(i)?; Some(Input { walk: Vec2::from(h.walk).clamp_length_max(1.0), up: h.up, down: h.down, run: h.run, main: h.main, alt: h.alt, telescope: h.telescope, ..Default::default() }) };
    with(|a| a.hold = h)
}
#[wasm_bindgen]
pub fn dev_run(seconds: f32) -> Result<String, JsError> { with(|a| { if matches!(a.phase, Phase::Play) { a.skip(seconds); } state(a).to_string() }) }
#[wasm_bindgen]
pub fn dev_frame() -> Result<(), JsError> { with(|a| a.frame_now()) }
#[wasm_bindgen]
pub fn dev_title() -> Result<(), JsError> { with(|a| a.title()) }
#[wasm_bindgen]
pub fn dev_save() -> Result<(), JsError> { with(|a| a.keep(true)) }
/// By its name in `Sheet`, or "" to shut it.
#[wasm_bindgen]
pub fn dev_sheet(name: &str) -> Result<(), JsError> {
    use Sheet::*;
    let s = if name.is_empty() { None } else { Some([Pause, Bench, Chart, Pack, Guide, Parts, Settings, Keys, Saves, Boats, Spells].into_iter().find(|s| format!("{s:?}").eq_ignore_ascii_case(name)).ok_or_else(|| JsError::new("No such sheet"))?) };
    with(|a| a.open(s))
}
