//! What is kept of a world, and reading it back without ever trusting it.
use crate::ui::SaveCard;
use fas_core::game::{Game, SAVE_VERSION, Save};
use serde::{Deserialize, Serialize};
/// A world as a file.
#[derive(Serialize, Deserialize)]
pub struct File { pub game: String, pub format: u32, pub card: SaveCard, pub save: serde_json::Value }
pub const GAME: &str = "free-at-sea";
pub const UNREADABLE: &str = "This world cannot be read. It is still kept, and nothing has been changed.";
pub const NEWER: &str = "This world was saved by a newer Free at Sea. Load the page again to have the newest.";
pub const NOT_OURS: &str = "This file is not a Free at Sea world.";
pub const OLD_GAME: &str = "This world is from the first Free at Sea. Its seas were laid out another way, so it cannot be sailed here.";
pub fn card(g: &Game, slot: u32, picture: String, when: f64) -> SaveCard {
    SaveCard { slot, name: g.world.name.clone(), sea: fas_core::seas::spec(g.sea).label.into(), day: g.clock.day, chapter: g.progress.chapter, renown: g.progress.renown, hours: (g.played / 3600.0) as f32, when, picture }
}
pub fn write(g: &Game) -> Result<String, String> { serde_json::to_string(&g.save()).map_err(|e| e.to_string()) }
/// Steps a save from one version to the next. Version 1 is the first: there is nothing to step yet.
fn migrate(v: serde_json::Value, from: u64) -> Option<serde_json::Value> { match from { 1 => Some(v), _ => None } }
pub fn read(text: &str) -> Result<Save, &'static str> { read_value(serde_json::from_str(text).map_err(|_| UNREADABLE)?) }
fn read_value(v: serde_json::Value) -> Result<Save, &'static str> {
    let from = v.get("version").and_then(|v| v.as_u64()).ok_or(UNREADABLE)?;
    if from > SAVE_VERSION as u64 { return Err(NEWER); }
    let s: Save = serde_json::from_value(migrate(v, from).ok_or(UNREADABLE)?).map_err(|_| UNREADABLE)?;
    // A place that is no place would take the whole world with it.
    if !s.body.pos.is_finite() || s.body.pos.abs().max_element() > 1e6 || !s.time.is_finite() || !s.played.is_finite() || !s.clock.at.is_finite() || s.digs.iter().any(|d| !d.r.is_finite() || d.at.iter().any(|a| !a.is_finite())) { return Err(UNREADABLE); }
    Ok(s)
}
pub fn export(text: &str, card: &SaveCard) -> Option<String> { serde_json::to_string(&File { game: GAME.into(), format: 1, card: card.clone(), save: serde_json::from_str(text).ok()? }).ok() }
pub fn import(text: &str) -> Result<(Save, SaveCard), &'static str> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| NOT_OURS)?;
    if v.get("game").and_then(|g| g.as_str()) != Some(GAME) { return Err(if v.get("bases").is_some() || v.get("works").is_some() || v.get("berths").is_some() { OLD_GAME } else { NOT_OURS }); }
    let f: File = serde_json::from_value(v).map_err(|_| UNREADABLE)?;
    if f.format > 1 { return Err(NEWER); }
    Ok((read_value(f.save)?, f.card))
}
/// The first number not in use.
pub fn free_slot(cards: &[SaveCard]) -> u32 { (1..).find(|n| !cards.iter().any(|c| c.slot == *n)).unwrap_or(1) }
pub fn file_name(card: &SaveCard) -> String { let n: String = card.name.chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect::<String>().trim().replace(' ', "-").to_lowercase(); format!("{}-day-{}.json", if n.is_empty() { "free-at-sea" } else { &n }, card.day) }
#[cfg(test)]
mod tests {
    use super::*;
    use fas_core::{ids::SeaId, input::*};
    fn game() -> Game { let mut g = Game::new(NewWorld { seed: "test".into(), sea: SeaId::Isles, difficulty: Difficulty::Medium, name: "Ada's raft".into(), look: 0, site: 0 }); for _ in 0..30 { g.tick(0.05, &Input::default()); } g }
    #[test]
    fn a_world_comes_back_as_it_was() {
        let g = game(); let t = write(&g).unwrap(); let s = read(&t).unwrap(); let b = Game::load(s);
        assert_eq!(b.body.pos, g.body.pos); assert_eq!(b.clock, g.clock); assert_eq!(write(&b).unwrap().len(), t.len());
        let c = card(&g, 3, String::new(), 1.0); let f = export(&t, &c).unwrap(); let (s, d) = import(&f).unwrap(); assert_eq!(d, c); assert_eq!(s.world, g.world); assert_eq!(file_name(&c), "adas-raft-day-1.json");
    }
    #[test]
    fn what_is_broken_is_refused_and_says_why() {
        let t = write(&game()).unwrap();
        assert_eq!(read(&t[..t.len() / 2]).err(), Some(UNREADABLE)); assert_eq!(read("").err(), Some(UNREADABLE)); assert_eq!(read("{}").err(), Some(UNREADABLE));
        let mut v: serde_json::Value = serde_json::from_str(&t).unwrap(); v["version"] = 99.into(); assert_eq!(read(&v.to_string()).err(), Some(NEWER));
        v["version"] = 1.into(); v["body"]["pos"] = serde_json::json!([1e30, 0.0, 0.0]); assert_eq!(read(&v.to_string()).err(), Some(UNREADABLE));
        assert_eq!(import("hello").err(), Some(NOT_OURS)); assert_eq!(import("{\"bases\":[]}").err(), Some(OLD_GAME));
    }
    #[test]
    fn slots_are_filled_from_the_first() { let c = |slot| SaveCard { slot, ..Default::default() }; assert_eq!(free_slot(&[]), 1); assert_eq!(free_slot(&[c(1), c(3)]), 2); }
}
