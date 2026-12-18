//! What the player has chosen: kept in localStorage by the shell, changed by the settings sheet. (owner: SHELL; SHEETS reads and writes the fields)
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings { /// 0 low to 3 ultra; -1 chosen by the machine.
    pub quality: i8, pub scale: f32, pub dynamic: bool, pub reach: f32, pub fov: f32, pub look: f32, pub invert: bool, pub bob: f32, pub shake: f32, pub master: f32, pub effects: f32, pub ambience: f32, pub music: f32, /// Interface size 0.8 to 1.6, big contrast, less motion.
    pub ui: f32, pub contrast: bool, pub calm: bool, pub hints: bool, pub fps: bool, pub hold_run: bool, pub autosave: bool, /// Action id to key code (`KeyboardEvent.code`): only what differs from `keys::DEFAULTS`.
    pub keys: std::collections::BTreeMap<String, String> }
impl Default for Settings { fn default() -> Self { Self { quality: -1, scale: 1.0, dynamic: true, reach: 1.0, fov: 75.0, look: 1.0, invert: false, bob: 1.0, shake: 1.0, master: 0.8, effects: 1.0, ambience: 0.8, music: 0.6, ui: 1.0, contrast: false, calm: false, hints: true, fps: false, hold_run: true, autosave: true, keys: Default::default() } } }
/// What can be bound: id, what it says, default code. Never Control: held with W it shuts the tab, and no page can stop that.
pub const KEYS: &[(&str, &str, &str)] = &[("ahead", "Ahead", "KeyW"), ("back", "Back", "KeyS"), ("left", "Left", "KeyA"), ("right", "Right", "KeyD"), ("up", "Jump, rise", "Space"), ("down", "Crouch, dive", "KeyC"), ("run", "Run", "ShiftLeft"), ("use", "Use, board, talk", "KeyE"), ("tool", "Next tool", "KeyQ"), ("light", "Light", "KeyL"), ("fire", "Lay a fire", "KeyF"), ("eat", "Eat", "KeyX"), ("stow", "Stow the bag", "KeyV"), ("turn", "Turn the part", "KeyR"), ("style", "Style", "KeyG"), ("paint", "Paint", "KeyH"), ("pass", "Walk through it", "KeyJ"), ("remove", "Take apart", "Delete"), ("undo", "Undo", "KeyZ"), ("copy", "Copy a part", "Period"), ("upgrade", "Raise a machine", "KeyU"), ("empty", "Empty hand", "Backquote"), ("grab", "Take a dolphin's fin", "KeyB"), ("feed", "Feed", "KeyY"), ("horn", "Horn", "KeyN"), ("make", "Make fuel", "KeyK"), ("refuel", "Refuel", "KeyO"), ("view", "Third person", "KeyT"), ("scope", "Telescope", "AltLeft"), ("bench", "Workbench", "BracketLeft"),("chart", "Chart", "KeyM"), ("pack", "Bag and gear", "KeyI"), ("guide", "Logbook", "KeyP"), ("parts", "All parts", "Digit0"), ("chat", "Chat", "Tab"), ("command", "Type a command", "Slash"), ("cast", "Cast the ready spell (hold)", "Quote"), ("spells", "Spells", "BracketRight")];

impl Settings {
    /// From what was kept, with anything out of reason put right.
    pub fn read(text: &str) -> Self {
        let mut s: Self = serde_json::from_str(text).unwrap_or_default(); let d = Self::default();
        let fit = |v: &mut f32, a: f32, b: f32, plain: f32| *v = if v.is_finite() { v.clamp(a, b) } else { plain };
        fit(&mut s.scale, 0.4, 1.0, d.scale); fit(&mut s.reach, 0.5, 2.0, d.reach); fit(&mut s.fov, 50.0, 110.0, d.fov); fit(&mut s.look, 0.1, 5.0, d.look);
        for v in [&mut s.bob, &mut s.shake, &mut s.master, &mut s.effects, &mut s.ambience, &mut s.music] { fit(v, 0.0, 1.0, 1.0); }
        fit(&mut s.ui, 0.8, 1.6, d.ui); s.quality = s.quality.clamp(-1, 3); s
    }
    /// The code of a key now.
    pub fn key(&self, id: &str) -> Option<&str> { self.keys.get(id).map(String::as_str).or_else(|| KEYS.iter().find(|k| k.0 == id).map(|k| k.2)) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_what_it_wrote_and_mends_what_it_cannot() {
        let mut s = Settings { fov: 90.0, ..Default::default() }; s.keys.insert("use".into(), "KeyF".into());
        assert_eq!(Settings::read(&serde_json::to_string(&s).unwrap()), s);
        assert_eq!(Settings::read("not json"), Settings::default());
        assert_eq!(Settings::read(r#"{"fov":9000,"quality":77}"#).fov, 110.0);
        assert_eq!((s.key("use"), s.key("ahead"), s.key("nothing")), (Some("KeyF"), Some("KeyW"), None));
    }
    #[test]
    fn no_two_keys_start_alike() { let mut k: Vec<_> = KEYS.iter().map(|k| k.2).collect(); k.sort(); k.dedup(); assert_eq!(k.len(), KEYS.len()); assert!(!k.iter().any(|k| k.starts_with("Control"))); }
}
