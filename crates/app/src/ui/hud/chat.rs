//! The chat line: a one-line box at the bottom left and a short log over it. Its key (Tab) opens it, the command key
//! (/) opens it with the slash in; Enter sends, Escape shuts it, Up and Down walk what was sent before, Tab finishes
//! the word being typed. A line that begins with `/` is a command (`fas_core::command`); anything else is said.
//! While it is open the game hears no keys and the pointer is free; time goes on. Set out in web/chat.css.
//! (owner: COMMANDS)
//!
//! It keeps itself: the shell calls `frame` once a frame, `open` on the key, and asks `is_open`. It sits beside the HUD
//! under `#ui`, not in it, so that a click can put the caret in the box.
use super::*;
use crate::shell::{self, App, Phase};
use fas_core::command::HELP;
use std::cell::RefCell;
use wasm_bindgen::JsCast;
use web_sys::{HtmlInputElement, KeyboardEvent};

/// Lines kept in the log, how long one is read for (seconds), and how many sent lines are remembered.
const LINES: usize = 8;
const READ: f32 = 9.0;
const HISTORY: usize = 50;
const HINTS: usize = 12;

struct Line { el: HtmlElement, left: f32, old: bool }
/// A word being walked through: what stands before it, what it could be, which is in now.
struct Walk { stem: String, options: Vec<String>, n: usize }
struct Chat {
    log: HtmlElement, input: HtmlInputElement, hint: HtmlElement,
    away: Cls, wide: Cls, lines: Vec<Line>, open: bool,
    history: Vec<String>, at: Option<usize>, draft: String, walk: Option<Walk>,
    /// Sent, and waiting for the game to hear it at the next frame.
    sent: Vec<String>,
}
thread_local! { static CHAT: RefCell<Option<Chat>> = const { RefCell::new(None) }; }
/// The chat, if it is made and nobody up the stack has it already (a blur inside a close, say).
fn chat<R>(f: impl FnOnce(&mut Chat) -> R) -> Option<R> { CHAT.with(|c| c.try_borrow_mut().ok().and_then(|mut c| c.as_mut().map(f))) }

/// Where the word being typed begins.
fn word_at(line: &str) -> usize { line.rfind(char::is_whitespace).map_or(0, |n| n + line[n..].chars().next().map_or(1, char::len_utf8)) }
/// How a command is used, if the line's first word is one.
fn usage(line: &str) -> Option<&'static str> { let name = line.trim_start().strip_prefix('/')?.split_whitespace().next()?.to_lowercase(); HELP.iter().find(|c| c.name == name).map(|c| c.usage) }
fn tone_class(t: Tone) -> &'static str { match t { Tone::Plain => "chat-l", Tone::Good => "chat-l is-good", Tone::Bad => "chat-l is-bad", Tone::Grand => "chat-l is-grand" } }

impl Chat {
    fn new(ui: &HtmlElement) -> Self {
        let root = add(ui, "div", "chat away");
        let log = add(&root, "div", "chat-log"); attr(&log, "role", "log"); attr(&log, "aria-live", "polite"); attr(&log, "aria-label", "Chat");
        let hint = add(&root, "div", "chat-hint"); attr(&hint, "aria-hidden", "true");
        let row = add(&root, "div", "chat-row");
        let input: HtmlInputElement = add(&row, "input", "chat-in").unchecked_into();
        for (k, v) in [("type", "text"), ("maxlength", "200"), ("autocomplete", "off"), ("autocapitalize", "off"), ("autocorrect", "off"), ("spellcheck", "false"), ("enterkeyhint", "send"), ("aria-label", "Say something, or / for a command"), ("placeholder", "Say something, or / for a command"), ("tabindex", "-1")] { attr(&input, k, v); }
        // A finger has its own button for it, by the others at the top.
        let b = button(ui, "chat-b t-b", &icon("talk"), "Chat");
        on(&b, "mousedown", |v: web_sys::Event| v.prevent_default());
        on_click(&b, || open(""));
        on(&input, "keydown", key);
        on(&input, "input", |_: web_sys::Event| { chat(|c| { c.walk = None; c.at = None; c.suggest(); }); });
        // Left by a click on the sea, or by the page itself: it shuts.
        on(&input, "blur", |_: web_sys::Event| { chat(|c| c.shut()); });
        // A press in the box stays in it.
        for name in ["pointerdown", "mousedown", "click"] { on(&root, name, |v: web_sys::Event| v.stop_propagation()); }
        let c = Self { away: Cls::new(&root, "away"), wide: Cls::new(&root, "open"), log, input, hint, lines: vec![], open: false, history: vec![], at: None, draft: String::new(), walk: None, sent: vec![] };
        c.away.set(true); // it was made with the class on: now the setter knows
        c
    }
    fn say(&mut self, text: &str, tone: Tone) {
        if text.is_empty() { return; }
        let el = add_text(&self.log, "div", tone_class(tone), text);
        self.lines.push(Line { el, left: READ + (text.len() as f32 * 0.04).min(6.0), old: false });
        while self.lines.len() > LINES { self.lines.remove(0).el.remove(); }
    }
    fn set(&mut self, text: &str) { self.input.set_value(text); let n = text.encode_utf16().count() as u32; let _ = self.input.set_selection_range(n, n); }
    fn show(&mut self, prefix: &str) {
        if self.open { return; }
        self.open = true; self.at = None; self.walk = None; self.draft.clear();
        self.away.set(false); self.wide.set(true);
        self.set(prefix); self.suggest();
        let _ = self.input.focus();
    }
    fn shut(&mut self) {
        if !self.open { return; }
        self.open = false; self.walk = None; self.at = None;
        self.wide.set(false); self.input.set_value(""); clear(&self.hint);
        // Every line is read afresh from now.
        for l in &mut self.lines { if !l.old { l.left = l.left.max(READ * 0.5); } }
        let _ = self.input.blur();
    }
    /// The row over the box: what the word could be, or how the command is used.
    fn suggest(&mut self) {
        let v = self.input.value();
        let options = if v.trim_start().starts_with('/') { shell::with(|a| a.game.complete(&v)).unwrap_or_default() } else { vec![] };
        self.hints(&options, usize::MAX, &v);
    }
    fn hints(&mut self, options: &[String], at: usize, line: &str) {
        clear(&self.hint);
        if options.is_empty() { if let Some(u) = usage(line).filter(|_| line.contains(char::is_whitespace)) { add_text(&self.hint, "span", "chat-use", u); } return; }
        // The one that is in is always among those shown.
        let from = if at == usize::MAX || at < HINTS { 0 } else { at + 1 - HINTS };
        for (n, o) in options.iter().enumerate().skip(from).take(HINTS) { add_text(&self.hint, "span", if n == at { "chat-o on" } else { "chat-o" }, o); }
        if options.len() > from + HINTS { add_text(&self.hint, "span", "chat-o more", &format!("+{}", options.len() - from - HINTS)); }
    }
    /// Tab: the next thing the word could be (Shift: the one before).
    fn complete(&mut self, back: bool) {
        let v = self.input.value();
        if let Some(w) = &mut self.walk { if !w.options.is_empty() && v == format!("{}{}", w.stem, w.options[w.n]) {
            let k = w.options.len(); w.n = (w.n + if back { k - 1 } else { 1 }) % k;
            let (text, options, n) = (format!("{}{}", w.stem, w.options[w.n]), w.options.clone(), w.n);
            self.set(&text); self.hints(&options, n, &text); return;
        } }
        let options = shell::with(|a| a.game.complete(&v)).unwrap_or_default();
        if options.is_empty() { self.walk = None; self.hints(&[], usize::MAX, &v); return; }
        let stem = v[..word_at(&v)].to_string();
        // The only one it could be is finished, with room for the next word.
        if options.len() == 1 { let text = format!("{stem}{} ", options[0]); self.set(&text); self.walk = None; self.suggest(); return; }
        let n = if back { options.len() - 1 } else { 0 };
        let text = format!("{stem}{}", options[n]);
        self.set(&text); self.hints(&options, n, &text);
        self.walk = Some(Walk { stem, options, n });
    }
    /// Up and Down: what was sent before, and back to what was being typed.
    fn recall(&mut self, up: bool) {
        if self.history.is_empty() { return; }
        let last = self.history.len() - 1;
        let to = match (self.at, up) { (None, true) => Some(last), (None, false) => return, (Some(n), true) => Some(n.saturating_sub(1)), (Some(n), false) => if n >= last { None } else { Some(n + 1) } };
        if self.at.is_none() { self.draft = self.input.value(); }
        self.at = to; self.walk = None;
        let text = match to { Some(n) => self.history[n].clone(), None => std::mem::take(&mut self.draft) };
        self.set(&text); self.suggest();
    }
}
/// A key in the box. Whatever is handled here goes no further: Escape would otherwise bring the menu up, and Tab would
/// take the caret out of the box.
fn key(e: KeyboardEvent) {
    // A phone's keyboard may name the key and not its place.
    let code = if e.code().is_empty() { e.key() } else { e.code() };
    let mine = matches!(code.as_str(), "Enter" | "NumpadEnter" | "Escape" | "Tab" | "ArrowUp" | "ArrowDown");
    if !mine || e.is_composing() { return; }
    e.prevent_default(); e.stop_propagation();
    let mut sent = false;
    chat(|c| match code.as_str() {
        "Enter" | "NumpadEnter" => {
            let line = c.input.value().trim().to_string();
            if !line.is_empty() { if c.history.last() != Some(&line) { c.history.push(line.clone()); if c.history.len() > HISTORY { c.history.remove(0); } } c.sent.push(line); }
            c.shut(); sent = true;
        }
        "Escape" => c.shut(),
        "Tab" => c.complete(e.shift_key()),
        "ArrowUp" => c.recall(true),
        _ => c.recall(false),
    });
    // Sent from inside a press of Enter, the browser lets the pointer be taken again at once. (After Escape it would not: a click does it.)
    if sent { shell::with(|a| a.retake()); }
}

/// Opens the box, with `prefix` in it ("" or "/"). Nothing happens if it is open already or there is no page yet.
pub fn open(prefix: &str) { chat(|c| if !c.away.get() && !c.open { c.show(prefix) }); }
pub fn is_open() -> bool { chat(|c| c.open).unwrap_or(false) }
/// A line for the log, from anywhere.
pub fn say(text: &str, tone: Tone) { chat(|c| c.say(text, tone)); }
/// Does a line as if it had been typed and sent, and shows its answers. For the development handle.
pub fn run(app: &mut App, line: &str) -> Vec<(String, Tone)> {
    let out = app.game.command(line);
    for (t, tone) in &out { say(t, *tone); }
    if std::mem::take(&mut app.game.cheats.save) { app.keep(true); }
    out
}
/// Once a frame, from the shell: what was sent is done, old lines fade, and the whole of it is put away when the game is
/// not being played.
pub fn frame(app: &mut App, dt: f32) {
    if CHAT.with(|c| c.try_borrow().is_ok_and(|c| c.is_none())) {
        let Some(ui) = document().query_selector("#ui").ok().flatten().and_then(|e| e.dyn_into::<HtmlElement>().ok()) else { return };
        CHAT.with(|c| if let Ok(mut c) = c.try_borrow_mut() { *c = Some(Chat::new(&ui)); });
    }
    let playing = matches!(app.phase, Phase::Play) && app.sheet.is_none() && app.game.over().is_none();
    let sent = chat(|c| { if !playing && c.open { c.shut(); } c.away.set(!playing); std::mem::take(&mut c.sent) }).unwrap_or_default();
    if matches!(app.phase, Phase::Play) { for line in sent { run(app, &line); } }
    let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
    chat(|c| for l in &mut c.lines { if l.old { continue; } l.left -= dt; if l.left <= 0.0 { l.old = true; let _ = l.el.class_list().add_1("old"); } });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_word_being_typed_is_found() {
        assert_eq!((word_at(""), word_at("/we"), word_at("/weather st"), word_at("/weather "), word_at("/tp é ~")), (0, 0, 9, 9, 7));
        assert_eq!(usage("/tp home"), HELP.iter().find(|c| c.name == "tp").map(|c| c.usage)); assert_eq!(usage("hello"), None); assert_eq!(usage("/nothing"), None);
    }
}
