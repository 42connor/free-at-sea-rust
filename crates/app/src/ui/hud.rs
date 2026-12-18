//! The readouts over the sea. Nothing is shown that does not matter now, and the page is touched only where what it says
//! has changed: every setter is one of `dom`'s cached ones, so a still frame is a few dozen compares. What moves every
//! frame (the compass, rings, cues) moves by transform, opacity or a ring's dash. (owner: HUD)
//!
//! Regions: top left, the day, lives and what to do next; top middle, the compass, a warning, a legend's task; top right,
//! what is carried and news; middle, the mark, prompts and a shark's ring; bottom left, breath, hunger and warmth; bottom
//! middle, the part bar or the helm. With a finger (`touching`, touch.rs) hud.css sets the same pieces out for thumbs.
use super::{dom::*, *};
use fas_core::{event::{Cue, Tone}, kit::PAINTS, progress::GoalView};
use std::{cell::Cell, rc::Rc};
use web_sys::HtmlElement;
mod more;
mod parts;
mod says;
pub mod chat;
use more::*;
pub(crate) use more::{BOATS_KEY, key_cap, key_word, keyed_html, set_steps_done, tool_name};
use parts::*;
use says::*;

/// What key does a prompt's press, as an id in `settings::KEYS`; None is the main mouse button. For the two presses
/// with no key of their own (righting a boat, whistling for a tow) it names the one the shell should take them by, while
/// that prompt is up.
pub fn key_for(a: &Act) -> Option<&'static str> {
    Some(match a {
        Act::Use | Act::Sleep => "use", Act::Jump | Act::Right => "up", Act::NextTool | Act::Hold(_) => "tool", Act::Light => "light", Act::Fire => "fire", Act::Eat => "eat", Act::Stow => "stow",
        Act::Make => "make", Act::Grab | Act::Tow => "grab", Act::Feed => "feed", Act::Horn => "horn", Act::Refuel => "refuel", Act::EmptyHand => "empty", Act::Style => "style", Act::Paint(_) => "paint",
        Act::Turn => "turn", Act::Pass => "pass", Act::Remove => "remove", Act::Copy => "copy", Act::Undo => "undo", Act::Upgrade => "upgrade", Act::View => "view", Act::ScopeStep(_) => "scope", Act::Cast => "cast",
        _ => return None,
    })
}
/// The drawing for a press.
pub(super) fn act_icon(a: &Act, text: &str) -> &'static str {
    let starts = |w: &str| text.starts_with(w);
    match a {
        Act::Use if starts("Talk") => "talk", Act::Use if starts("Board") => "boat", Act::Use if starts("Sleep") => "sleep", Act::Use if starts("Step off") => "use",
        Act::Use if starts("Read") => "journal", Act::Use if starts("Open") => "chest", Act::Use => "hold", Act::Take if starts("Dig") => "work", Act::Take => "hold", Act::Place => "place",
        Act::Right => "turn", Act::Refuel => "fuel", Act::Tow => "horn", Act::Stow => "stow", Act::Eat => "eat", Act::Grab => "hold", Act::Upgrade => "upgrade", Act::Feed => "feed", Act::Fire => "fire", Act::Light => "light", Act::Make => "make", _ => "dot",
    }
}
/// "Cut kelp (hold)" is said without the hint: the key beside it says it.
pub(super) fn plain(text: &str) -> &str { text.strip_suffix(" (hold)").unwrap_or(text) }

pub struct HudUi {
    hidden: Cls, scoped: Cls, unsaid: Attr, cues: Cues, now: Now, goal: Goal, purse: Purse, compass: Compass, warn: Show, warn_t: Txt, myth: Myth,
    aim: Aim, prompts: Vec<PromptRow>, keys: u32, vitals: Vitals, bar: BarUi, helm: Helm,
    toasts: Toasts, floats: Floats, banner: Banner, fade: Fade, scope: Scope, fps: Show, fps_t: Txt,
    /// (UX) The tools owned, a boss's bar, every key while F1 is held, the first steps, and the key for Boats.
    kit: Kit, boss: Boss, help: KeysHelp, tour: Tour, doors: Doors,
}
impl HudUi {
    pub fn new(root: &web_sys::HtmlElement, out: Sink) -> Self {
        let hud = add(root, "div", "hud"); no_focus(&hud);
        let cues = Cues::new(&hud);
        let scope = Scope::new(&hud);
        let left = add(&hud, "section", "tl"); attr(&left, "aria-label", "Day and goals");
        let now = Now::new(&left);
        let goal = Goal::new(&left);
        let mid = add(&hud, "div", "tm");
        let compass = Compass::new(&mid);
        let warn = add_html(&mid, "div", "warn", &icon("warn")); attr(&warn, "role", "alert");
        let warn_t = Txt::new(&add(&warn, "span", ""));
        let myth = Myth::new(&mid);
        let right = add(&hud, "div", "tr");
        let purse = Purse::new(&right);
        let toasts = Toasts::new(&right);
        let aim = Aim::new(&hud);
        let list = add(&hud, "div", "prompts");
        let prompts = (0..4).map(|n| PromptRow::new(&list, n, &out)).collect();
        let floats = Floats::new(&hud);
        let vitals = Vitals::new(&hud);
        let low = add(&hud, "div", "low");
        let bar = BarUi::new(&low, &out);
        let helm = Helm::new(&low);
        let banner = Banner::new(&hud);
        let (kit, boss, tour, help, doors) = (Kit::new(&hud), Boss::new(&hud), Tour::new(&hud), KeysHelp::new(&hud), Doors::new(&out));
        let fps = add(&hud, "div", "fps num"); attr(&fps, "aria-hidden", "true");
        let fade = Fade::new(root);
        Self { hidden: Cls::new(&hud, "away"), scoped: Cls::new(&hud, "scoped"), unsaid: Attr::new(&hud, "aria-hidden"), cues, now, goal, purse, compass, warn: Show::new(&warn), warn_t, myth, aim, prompts, keys: 0, vitals, bar, helm, toasts, floats, banner, fade, scope, fps_t: Txt::new(&fps), fps: Show::new(&fps), kit, boss, help, tour, doors }
    }
    pub fn frame(&mut self, h: &Hud, events: &[Event], s: &Settings, dt: f32) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        apply(s);
        for e in events { self.hear(e); }
        // Names of keys are looked up again only when a binding changes.
        let k = key_stamp(s);
        let fresh = std::mem::replace(&mut self.keys, k) != k;
        let scoped = h.scope.as_ref().is_some_and(|c| c.2 > 0.5);
        self.scoped.set(scoped);
        self.now.frame(h);
        self.goal.frame(h, s, fresh, dt);
        self.purse.frame(h);
        self.compass.frame(h);
        // One warning at a time: the body's, then the boat's.
        let warn = if h.warn.is_empty() { h.dials.as_ref().map_or("", |d| d.warn.as_str()) } else { &h.warn };
        self.warn.set(!warn.is_empty());
        if !warn.is_empty() { self.warn_t.set(warn); }
        self.myth.frame(h);
        self.aim.frame(h, scoped);
        for (n, row) in self.prompts.iter_mut().enumerate() { row.frame(h.prompts.get(n).filter(|_| !scoped), s, fresh); }
        self.vitals.frame(h);
        self.bar.frame(h, s, fresh);
        self.helm.frame(h);
        self.scope.frame(h);
        self.cues.frame(h, dt);
        self.toasts.frame(dt);
        self.floats.frame(dt);
        self.banner.frame(dt);
        self.fade.frame(dt);
        self.kit.frame(h, s, fresh, scoped);
        self.boss.frame(h, dt);
        self.tour.frame(h, s, fresh, dt);
        self.help.frame(h, s, fresh);
        self.doors.frame(s, fresh);
    }
    fn hear(&mut self, e: &Event) {
        match e {
            Event::News(t, tone) => self.toasts.say(t, *tone),
            Event::Banner(big, small) => self.banner.show(big, small),
            Event::Float(_, t, tone) => self.floats.up(t, *tone),
            Event::Fade(t, secs) => self.fade.start(t, *secs),
            Event::Sound(Cue::Bite | Cue::Hurt, ..) => self.cues.hurt(),
            Event::Sound(Cue::Deny, ..) => self.aim.deny(),
            Event::Sound(Cue::Take | Cue::Place | Cue::Strike, ..) => self.aim.pop(),
            _ => {}
        }
    }
    /// Off while a sheet or the start screen is up, and for pictures. The fade stays.
    pub fn visible(&mut self, on: bool) { if !on && !self.hidden.get() { touch::let_go(); } self.hidden.set(!on); self.goal.shown(on); self.help.shown(on); self.doors.shown(on); if on { self.tour.again(); } self.unsaid.set(if on { "false" } else { "true" }); }
    /// The small counter in the corner, when asked for.
    pub fn stats(&mut self, text: &str) { self.fps.set(!text.is_empty()); self.fps_t.set(text); }
    /// Words from the shell ("Saved").
    pub fn note(&mut self, text: &str) { self.toasts.say(text, Tone::Plain); }
    /// A drawn picture for a part in the bar ("part:floor", a data url), in place of its line drawing.
    pub fn picture(&mut self, id: &str, url: &str) { self.bar.picture(id, url); }
    /// Opens or shuts the list of goals (the comma key does too, and it opens by itself for a while when one of them moves on).
    pub fn goals(&mut self, open: bool) { self.goal.open(open); }
}
/// A number that changes when a binding does.
fn key_stamp(s: &Settings) -> u32 {
    let mut n = 2166136261u32;
    for (a, b) in &s.keys { for c in a.bytes().chain(b.bytes()) { n = (n ^ c as u32).wrapping_mul(16777619); } }
    n.max(1)
}
/// "340 m", "1.2 km".
pub(super) fn metres(m: f32) -> String {
    let m = if m.is_finite() { m.max(0.0) } else { 0.0 };
    if m < 100.0 { format!("{m:.0} m") } else if m < 995.0 { format!("{:.0} m", (m / 10.0).round() * 10.0) } else if m < 10_000.0 { format!("{:.1} km", m / 1000.0) } else { format!("{:.0} km", m / 1000.0) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distances_read_plainly() {
        assert_eq!(metres(8.4), "8 m"); assert_eq!(metres(344.0), "340 m"); assert_eq!(metres(998.0), "1.0 km"); assert_eq!(metres(1240.0), "1.2 km"); assert_eq!(metres(f32::NAN), "0 m");
    }
    #[test]
    fn every_prompt_key_can_be_bound() {
        for a in [Act::Use, Act::Right, Act::Tow, Act::Refuel, Act::Grab, Act::Stow, Act::Eat, Act::Upgrade, Act::Horn, Act::Make] {
            let k = key_for(&a).expect("a key");
            assert!(crate::settings::KEYS.iter().any(|x| x.0 == k), "{k}");
        }
        assert_eq!(plain("Cut kelp (hold)"), "Cut kelp");
    }
    #[test]
    fn the_goals_key_is_nobody_elses() { assert!(!crate::settings::KEYS.iter().any(|k| k.2 == GOAL_KEY)); }
    #[test]
    fn a_pickup_joins_the_last_of_its_kind() {
        assert_eq!(count_of("+2 Shells"), Some((2, "Shells"))); assert_eq!(count_of("Stowed"), None);
        assert!(same_thing("Shell", "Shells")); assert!(!same_thing("Shell", "Stone"));
    }
}
