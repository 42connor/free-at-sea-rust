//! What the first playtest asked for (owner: UX): keys written into words, the tools owned in a row, a boss's bar, every
//! key for what you are doing now (held F1), the first steps of a first run, and the key that opens Boats.
use super::*;
use fas_core::{ids::Tool, progress};
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;

/// Opens the Boats sheet, and shows every key while held. Neither is among `settings::KEYS`: each has its own listener.
pub(crate) const BOATS_KEY: &str = "F2";
pub(crate) const HELP_KEY: &str = "F1";
const SKIP_KEY: &str = "Enter";

/// What a key written `{id}` in a text reads as: the player's own binding, or one of the few that are not bindings.
pub(crate) fn key_word(s: &Settings, id: &str) -> String {
    match id { "boats" => key_name(BOATS_KEY), "keys" => key_name(HELP_KEY), "goals" => key_name(GOAL_KEY), "click" => "Click".into(), "hold" => "Hold click".into(), "rclick" => "Right click".into(), "wheel" => "Wheel".into(), "mouse" => "Mouse".into(), "digits" => "1 to 9".into(), "esc" => "Esc".into(), "skip" => key_name(SKIP_KEY), _ => key_of(s, id) }
}
/// One key on its cap, or nothing if nothing is bound.
pub(crate) fn key_cap(s: &Settings, id: &str) -> String { let k = key_word(s, id); if k.is_empty() { String::new() } else { format!("<kbd class=\"key\">{}</kbd>", esc(&k)) } }
/// Words with `{id}` keys in them, as markup: each key on a cap. Safe for words from anywhere.
pub(crate) fn keyed_html(s: &Settings, text: &str) -> String {
    progress::keyed(&esc(text), |id| key_cap(s, id))
}
fn unit(v: f32) -> f32 { if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 } }
fn typing(e: &KeyboardEvent) -> bool { e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|t| t.matches("input:not([type=range]):not([type=checkbox]):not([type=radio]), textarea, select").unwrap_or(false)) }
/// A tool's name, whoever added it.
pub(crate) fn tool_name(t: Tool) -> String { let n = progress::tool_about(t).0; if n.is_empty() { let id = t.id(); let mut c = id.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) } else { n.into() } }

// ── The tools owned ──
/// Bottom right: what is in hand by name, every tool owned, and the key that goes round them.
pub(super) struct Kit { show: Show, key: Txt, name: Txt, list: HtmlElement, more: Show, tools: Vec<Tool>, now: Option<Tool> }
impl Kit {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "kit"); attr(&e, "role", "group"); attr(&e, "aria-label", "Tools");
        let more = add(&e, "div", "kit-more");
        let head = add(&e, "div", "kit-head");
        add_text(&head, "span", "kit-say", "In hand");
        let name = add(&head, "b", "kit-name");
        let row = add(&e, "div", "kit-row");
        let key = add(&row, "kbd", "key"); attr(&key, "title", "Next tool");
        let list = add(&row, "div", "kit-list");
        Self { show: Show::new(&e), key: Txt::new(&key), name: Txt::new(&name), list, more: Show::new(&more), tools: vec![], now: None }
    }
    pub fn frame(&mut self, h: &Hud, s: &Settings, fresh: bool, scoped: bool) {
        let on = h.dials.is_none() && !scoped && h.can_build && !h.tools.is_empty();
        self.show.set(on);
        if !on { return; }
        if fresh { self.key.set(&key_of(s, "tool")); set_html(&self.more.el, &keyed_html(s, "More tools are made at the workbench {bench}")); }
        // With only what there was at the start, it says where the rest come from.
        self.more.set(s.hints && h.tools.iter().filter(|t| !matches!(t, Tool::Hand | Tool::Shovel)).count() == 0);
        let now = h.tool.unwrap_or(Tool::Hand);
        if self.now == Some(now) && self.tools == h.tools { return; }
        self.now = Some(now); self.tools.clone_from(&h.tools);
        self.name.set(&tool_name(now));
        let t: String = h.tools.iter().map(|&t| { let n = tool_name(t); format!("<span class=\"kit-i{}\" title=\"{}\">{}<span class=\"sr\">{}{}</span></span>", if t == now { " on" } else { "" }, esc(&n), icon(&format!("tool:{}", t.id())), esc(&n), if t == now { ", in hand" } else { "" }) }).collect();
        set_html(&self.list, &t);
    }
}

// ── A boss ──
/// Top middle, under the compass: the name, a wide bar, the damage just done draining after it, a flash on a blow. It
/// slides away when the fight is over.
pub(super) struct Boss { show: Show, gone: Cls, name: Txt, phase: Txt, bar: HtmlElement, v: Var, ghost: Var, said: Attr, on: bool, was: f32, lag: f32, hold: f32, left: f32 }
impl Boss {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "boss"); attr(&e, "role", "img");
        let head = add(&e, "div", "boss-head");
        let name = add(&head, "b", "boss-name display"); let phase = add(&head, "span", "boss-phase");
        let bar = add(&e, "div", "boss-bar");
        let ghost = add(&bar, "i", "boss-ghost"); let fill = add(&bar, "i", "boss-fill");
        Self { show: Show::new(&e), gone: Cls::new(&e, "gone"), name: Txt::new(&name), phase: Txt::new(&phase), v: Var::new(&fill, "--v"), ghost: Var::new(&ghost, "--v"), said: Attr::new(&e, "aria-label"), bar, on: false, was: 1.0, lag: 1.0, hold: 0.0, left: 0.0 }
    }
    pub fn frame(&mut self, h: &Hud, dt: f32) {
        let Some((name, v, phase)) = &h.boss else {
            if self.on { self.on = false; self.gone.set(true); self.left = 0.7; }
            if self.left > 0.0 { self.left -= dt; if self.left <= 0.0 { self.show.set(false); } }
            return;
        };
        let v = unit(*v);
        if !self.on { self.on = true; self.was = v; self.lag = v; self.hold = 0.0; self.show.set(true); let _ = self.show.el.offset_width(); self.gone.set(false); }
        self.name.set(name); self.phase.set(phase);
        if v < self.was - 0.0005 { replay(&self.bar, "hit"); self.hold = 0.55; }
        self.was = v;
        // The ghost waits a moment after a blow, then drains to where the health is. Healing takes it along at once.
        self.hold = (self.hold - dt).max(0.0);
        self.lag = if self.hold > 0.0 { self.lag.max(v) } else { (self.lag - dt * 0.3).max(v) };
        self.v.num(v, 500.0); self.ghost.num(self.lag, 500.0);
        // Named, not counted: its health is not read out at every blow.
        self.said.set(name);
    }
}

// ── Every key, for what you are doing ──
type Rows = &'static [(&'static str, &'static str)];
const FOOT: Rows = &[("ahead left back right", "Walk"), ("mouse", "Look about"), ("up", "Jump"), ("down", "Crouch"), ("run", "Run"), ("use", "Take, use, board, talk, sleep"), ("hold", "Work with the tool in hand: dig, cut, pry"), ("tool", "Next tool"), ("light", "Light the torch or the lamp"), ("fire", "Lay a fire, or feed one"), ("eat", "Eat from the bag"), ("stow", "Stow the bag, at your raft"), ("scope", "Raise the telescope (hold)"), ("view", "See yourself from behind")];
const SWIM: Rows = &[("ahead left back right", "Swim the way you look"), ("mouse", "Look about"), ("up", "Rise"), ("down", "Dive"), ("run", "Swim hard"), ("use", "Take what you look at, board a boat"), ("hold", "Cut kelp, pry oysters, net fish"), ("tool", "Next tool"), ("grab", "Take a dolphin's fin"), ("horn", "Blow the conch"), ("eat", "Eat from the bag")];
const BUILD: Rows = &[("digits", "Take a part from the bar"), ("wheel", "The next part along"), ("click", "Place it where the outline is green"), ("turn", "Turn it"), ("style", "Another style of it"), ("paint", "Another paint"), ("pass", "Let it go through what is there"), ("rclick", "Take apart what you look at"), ("remove", "Take apart"), ("copy", "Take in hand the part you look at"), ("undo", "Undo the last"), ("upgrade", "Raise a machine a mark"), ("empty", "Put the part away"), ("parts", "Every part there is")];
const HELM: Rows = &[("ahead back", "Throttle: ahead and astern"), ("left right", "The wheel"), ("run", "Full power"), ("mouse", "Look about"), ("up", "Lift off, once an aircraft has way on. A sub rises"), ("down", "A sub dives"), ("use", "Step off"), ("refuel", "Fill the tank, beside your raft"), ("view", "See her from behind"), ("chart", "The chart")];
const FLY: Rows = &[("ahead back", "Throttle"), ("left right", "Bank and turn"), ("up", "Climb"), ("down", "Come down"), ("run", "Full power"), ("mouse", "Look about"), ("view", "See her from behind"), ("chart", "The chart")];
const ALWAYS: Rows = &[("bench", "Workbench: make tools, gear, boats"), ("pack", "Bag, gear and tools"), ("boats", "Boats: bring one alongside"), ("parts", "Parts to build with"), ("chart", "Chart"), ("guide", "Logbook: the chapters, the creatures"), ("spells", "Spells: the books found, what is enchanted"), ("cast", "Hold to cast the spell made ready"), ("goals", "The chapter's steps"), ("esc", "Pause, save, settings"), ("keys", "These keys")];
/// Which of them: (a word for it, its rows).
fn mode(h: &Hud) -> (&'static str, Rows) {
    match &h.dials { Some(d) if d.altitude > 1.5 => ("Flying", FLY), Some(_) => ("At the helm", HELM), None if h.bar.as_ref().is_some_and(|b| b.at >= 0) => ("Building", BUILD), None if h.swimming => ("Swimming", SWIM), None => ("On foot", FOOT) }
}
fn rows_html(s: &Settings, rows: Rows) -> String {
    rows.iter().filter_map(|(ids, what)| { let caps: String = ids.split(' ').map(|id| key_word(s, id)).filter(|k| !k.is_empty()).map(|k| format!("<kbd class=\"key\">{}</kbd>", esc(&k))).collect(); (!caps.is_empty()).then(|| format!("<li><span class=\"kh-k\">{caps}</span><span>{what}</span></li>")) }).collect()
}
/// The keys' sheet over the sea, as markup.
fn keys_card(s: &Settings, title: &str, rows: Rows) -> String {
    format!("<div class=\"kh-col\"><h3 class=\"display\">{title}</h3><ul>{}</ul></div><div class=\"kh-col\"><h3 class=\"display\">Always</h3><ul>{}</ul></div>", rows_html(s, rows), rows_html(s, ALWAYS))
}
#[cfg(test)]
fn all_modes() -> [(&'static str, Rows); 5] { [("On foot", FOOT), ("Swimming", SWIM), ("Building", BUILD), ("At the helm", HELM), ("Flying", FLY)] }
/// Held, it shows; let go, it goes. A quick tap leaves it up until the next.
pub(super) struct KeysHelp { show: Show, body: HtmlElement, want: Rc<Cell<bool>>, live: Rc<Cell<bool>>, was: &'static str }
impl KeysHelp {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "keys-help"); attr(&e, "role", "dialog"); attr(&e, "aria-label", "Keys");
        let body = add(&e, "div", "kh-body");
        add_text(&e, "p", "kh-foot", "Let go to shut it. Every key can be changed under Pause, Keys.");
        let (want, live) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(true)));
        if let Some(w) = web_sys::window() {
            // Down: up it comes (or, tapped up before, down it goes). Up after a real hold: down it goes.
            let at = Rc::new(Cell::new(0.0f64));
            { let (want, live, at) = (want.clone(), live.clone(), at.clone());
              on(&w, "keydown", move |e: KeyboardEvent| { if e.code() != HELP_KEY || e.repeat() || typing(&e) { return; } if want.get() { want.set(false); } else if live.get() { want.set(true); at.set(e.time_stamp()); } }); }
            { let (want, at) = (want.clone(), at.clone());
              on(&w, "keyup", move |e: KeyboardEvent| { if e.code() != HELP_KEY { return; } if want.get() && e.time_stamp() - at.get() > 320.0 { want.set(false); } }); }
        }
        Self { show: Show::new(&e), body, want, live, was: "" }
    }
    pub fn shown(&self, on: bool) { self.live.set(on); if !on { self.want.set(false); } }
    pub fn frame(&mut self, h: &Hud, s: &Settings, fresh: bool) {
        let on = self.want.get();
        if self.show.set(on) && on { self.was = ""; }
        if !on { return; }
        let (title, rows) = mode(h);
        if fresh || self.was != title { self.was = title; set_html(&self.body, &keys_card(s, title, rows)); }
    }
}

// ── The first steps ──
const KEPT: &str = "fas.firststeps";
fn kept() -> Option<web_sys::Storage> {
    #[cfg(target_arch = "wasm32")]
    { web_sys::window()?.local_storage().ok().flatten() }
    #[cfg(not(target_arch = "wasm32"))]
    { None }
}
/// Whether the first steps have been seen through, or skipped, on this machine.
pub(crate) fn steps_done() -> bool { kept().and_then(|s| s.get_item(KEPT).ok().flatten()).is_some() }
/// Marks them done, or (false) asks for them again on the next new world.
pub(crate) fn set_steps_done(done: bool) { if let Some(s) = kept() { let _ = if done { s.set_item(KEPT, "done") } else { s.remove_item(KEPT) }; } }
const STEPS: [&str; 3] = [
    "Move the mouse to look about",
    "{ahead} {left} {back} {right} walk and swim. {up} jumps and rises, {down} dives",
    "What to do next is always at the top left, with how. {goals} lists the steps, and holding {keys} shows every key",
];
/// A first run's first minute: look, move, and where to read what is next. After that the line at the top left leads
/// (take driftwood, the workbench, the knife, a deck, food, the bunk). Shown once; Enter skips it; Hints off hides it.
pub(super) struct Tour { show: Show, text: HtmlElement, n: Txt, stage: usize, said: usize, yaw: Option<f32>, turned: f32, moved: f32, left: f32, done: bool, /// Asked for again in Settings: shown whatever the day.
    asked: bool, skip: Rc<Cell<bool>>, up: Rc<Cell<bool>> }
impl Tour {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "tour"); attr(&e, "role", "status");
        add_text(&e, "span", "tour-k", "First steps");
        let text = add(&e, "p", "tour-t");
        let n = add(&e, "span", "tour-n");
        let (skip, up) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(false)));
        if let Some(w) = web_sys::window() { let (skip, up) = (skip.clone(), up.clone()); on(&w, "keydown", move |e: KeyboardEvent| { if e.code() == SKIP_KEY && up.get() && !e.repeat() && !e.default_prevented() && !typing(&e) { skip.set(true); } }); }
        Self { show: Show::new(&e), text, n: Txt::new(&n), stage: 0, said: usize::MAX, yaw: None, turned: 0.0, moved: 0.0, left: 14.0, done: steps_done(), asked: false, skip, up }
    }
    /// The readouts have come back: the player may have asked for the steps again in Settings.
    pub fn again(&mut self) { let d = steps_done(); if self.done && !d { self.asked = true; self.stage = 0; self.said = usize::MAX; self.turned = 0.0; self.moved = 0.0; self.left = 14.0; self.yaw = None; } self.done = d; }
    fn finish(&mut self) { self.done = true; set_steps_done(true); self.show.set(false); self.up.set(false); }
    pub fn frame(&mut self, h: &Hud, s: &Settings, fresh: bool, dt: f32) {
        if self.done { self.show.set(false); return; }
        // Only on the first day of a first chapter, on your own feet: an old world needs no telling.
        let on = s.hints && (self.asked || h.chapter <= 1 && h.day <= 1) && h.dials.is_none() && h.boss.is_none();
        self.up.set(on); self.show.set(on);
        if !on { self.skip.set(false); return; }
        if self.skip.take() { return self.finish(); }
        let yaw = if h.yaw.is_finite() { h.yaw } else { 0.0 };
        if let Some(was) = self.yaw.replace(yaw) { let d = (yaw - was).rem_euclid(std::f32::consts::TAU); self.turned += d.min(std::f32::consts::TAU - d); }
        match self.stage {
            0 => if self.turned > 2.0 { self.stage = 1; },
            1 => { if h.pace > 0.8 { self.moved += dt; } if self.moved > 1.5 { self.stage = 2; } }
            _ => { self.left -= dt; if self.left <= 0.0 { return self.finish(); } }
        }
        if fresh || self.said != self.stage {
            self.said = self.stage;
            set_html(&self.text, &keyed_html(s, STEPS[self.stage.min(STEPS.len() - 1)]));
            self.n.fmt(format_args!("{} of {} · {} skips", self.stage.min(STEPS.len() - 1) + 1, STEPS.len(), key_name(SKIP_KEY)));
            replay(&self.show.el, "drop-in");
        }
    }
}

// ── The key that opens Boats ──
/// Its own listener, as the goals' key has: it gives way if the player binds F2 to something.
pub(super) struct Doors { live: Rc<Cell<bool>>, free: Rc<Cell<bool>> }
impl Doors {
    pub fn new(out: &Sink) -> Self {
        let (live, free) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(true)));
        if let Some(w) = web_sys::window() {
            let (live, free, out) = (live.clone(), free.clone(), out.clone());
            on_active(&w, "keydown", move |e: KeyboardEvent| {
                if e.code() != BOATS_KEY || !live.get() || !free.get() || e.default_prevented() || e.ctrl_key() || e.meta_key() || e.alt_key() || typing(&e) { return; }
                e.prevent_default();
                if !e.repeat() { out.borrow_mut().push(Out::Open(Sheet::Boats)); }
            });
        }
        Self { live, free }
    }
    pub fn shown(&self, on: bool) { self.live.set(on); }
    pub fn frame(&self, s: &Settings, fresh: bool) { if fresh { self.free.set(!s.keys.values().any(|k| k == BOATS_KEY)); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_key_named_in_the_overlay_is_one() {
        let s = Settings::default();
        for (_, rows) in all_modes().into_iter().chain([("Always", ALWAYS)]) { for (ids, what) in rows { assert!(!what.is_empty()); for id in ids.split(' ') { assert!(!key_word(&s, id).is_empty(), "{id} is no key"); } } }
        for t in STEPS { for id in progress::keys_in(t) { assert!(!key_word(&s, id).is_empty(), "{id}"); } }
    }
    #[test]
    fn keys_go_into_words_safely() {
        let s = Settings::default();
        assert_eq!(keyed_html(&s, "Press {use} <now>"), "Press <kbd class=\"key\">E</kbd> &lt;now&gt;");
        assert_eq!(keyed_html(&s, "Open {boats}, {nothing} or {"), "Open <kbd class=\"key\">F2</kbd>,  or {");
        assert_eq!(tool_name(Tool::Shovel), "Shovel"); assert_eq!(tool_name(Tool::Knife), "Knife");
    }
    #[test]
    fn each_mode_has_its_keys() {
        let mut h = Hud::default(); assert_eq!(mode(&h).0, "On foot");
        h.swimming = true; assert_eq!(mode(&h).0, "Swimming");
        let s = Settings::default(); let t = keys_card(&s, "On foot", FOOT); assert!(t.contains(">W<") && t.contains("Workbench") && crate::ui::sheets::tests::whole(&t).is_ok());
    }
}
