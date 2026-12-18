//! Keys and mouse: what is held, what was pressed, how far the mouse went. Filled by the page's events, emptied once a frame.
use crate::{host, settings::{KEYS, Settings}};
use glam::{Vec2, vec2};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{AddEventListenerOptions, EventTarget, HtmlElement, KeyboardEvent, MouseEvent, PointerEvent, WheelEvent};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press { /// What is bound to it, and whether Shift was down.
    Key(&'static str, bool), Digit(u8), Escape, /// The mouse: 1 the middle button, 2 the right.
    Button(i16), /// The browser gave the pointer back though nobody here asked.
    Unlocked, Hints, Counter }
#[derive(Default)]
pub struct Keys {
    table: Vec<(String, &'static str)>, held: Vec<&'static str>, pub presses: Vec<Press>, /// Mouse travel, pixels.
    pub turn: Vec2, pub wheel: f32, pub main: bool, pub alt: bool,
    pub locked: bool, /// Set by the shell: a click on the scene takes the pointer; the game is being played.
    pub may_lock: bool, pub playing: bool, /// `?mouse=drag`: the mouse is never taken.
    pub drag: bool, /// The shell is letting go of the pointer itself.
    pub letting: bool, /// A finger, a key or a button has been used since last asked: sound may start.
    pub touched: bool, dragging: bool,
}
pub type Shared = Rc<RefCell<Keys>>;
impl Keys {
    pub fn bind(&mut self, s: &Settings) { self.table = KEYS.iter().filter_map(|k| Some((s.key(k.0)?.to_string(), k.0))).collect(); self.held.clear(); }
    pub fn held(&self, id: &str) -> bool { self.held.contains(&id) }
    pub fn axis(&self, less: &str, more: &str) -> f32 { self.held(more) as i8 as f32 - self.held(less) as i8 as f32 }
    pub fn clear(&mut self) { self.held.clear(); self.main = false; self.alt = false; self.turn = Vec2::ZERO; self.wheel = 0.0; self.dragging = false; }
}
/// Listens for as long as the page lives.
pub fn on<E: JsCast + 'static>(at: &EventTarget, name: &str, f: impl FnMut(E) + 'static) { listen(at, name, true, f) }
fn listen<E: JsCast + 'static>(at: &EventTarget, name: &str, passive: bool, mut f: impl FnMut(E) + 'static) {
    let c = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| f(e.unchecked_into()));
    let o = AddEventListenerOptions::new(); o.set_passive(passive);
    let _ = at.add_event_listener_with_callback_and_add_event_listener_options(name, c.as_ref().unchecked_ref(), &o);
    c.forget();
}
fn typing(e: &web_sys::Event) -> bool { e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|t| t.matches("input:not([type=range]):not([type=checkbox]):not([type=radio]), textarea, select").unwrap_or(false)) }
pub fn attach(keys: &Shared, stage: &HtmlElement, win: &web_sys::Window, doc: &web_sys::Document) {
    let k = keys.clone();
    listen(win, "keydown", false, move |e: KeyboardEvent| {
        let mut k = k.borrow_mut(); k.touched = true;
        if e.default_prevented() || typing(&e) && e.code() != "Escape" { return; }
        let code = e.code();
        if code == "Escape" { if !e.repeat() { k.presses.push(Press::Escape); } return; }
        // A word that has the keyboard takes these for itself.
        let word = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|t| t.matches("button, a, input").unwrap_or(false));
        if word && !k.playing && matches!(code.as_str(), "Space" | "Enter" | "Tab") { return; }
        if code == "F1" || code == "F3" { e.prevent_default(); if !e.repeat() { k.presses.push(if code == "F1" { Press::Hints } else { Press::Counter }); } return; }
        if e.ctrl_key() || e.meta_key() { if k.playing && code == "KeyZ" { e.prevent_default(); if !e.repeat() { k.presses.push(Press::Key("undo", false)); } } return; }
        let bound = k.table.iter().find(|t| t.0 == code).map(|t| t.1);
        if k.playing && (bound.is_some() || e.alt_key()) { e.prevent_default(); }
        if e.repeat() { return; }
        if let Some(id) = bound { if !k.held(id) { k.held.push(id); } k.presses.push(Press::Key(id, e.shift_key())); }
        else if let Some(n) = code.strip_prefix("Digit").and_then(|d| d.parse::<u8>().ok()) { k.presses.push(Press::Digit(n)); }
    });
    let k = keys.clone();
    listen(win, "keyup", false, move |e: KeyboardEvent| { let mut k = k.borrow_mut(); let code = e.code(); if let Some(id) = k.table.iter().find(|t| t.0 == code).map(|t| t.1) { k.held.retain(|h| *h != id); if k.playing { e.prevent_default(); } } });
    let k = keys.clone(); let s = stage.clone();
    listen(stage, "pointerdown", false, move |e: PointerEvent| {
        let mut k = k.borrow_mut(); k.touched = true;
        if e.pointer_type() == "touch" || !k.playing { return; }
        e.prevent_default();
        if !k.locked { if k.may_lock && !k.drag && e.button() == 0 { host::lock(&s); return; } k.dragging = true; let _ = s.set_pointer_capture(e.pointer_id()); }
        match e.button() { 0 => k.main = true, 2 => k.alt = true, _ => {} }
        if e.button() != 0 { let b = e.button(); k.presses.push(Press::Button(b)); }
    });
    let k = keys.clone();
    on(win, "pointerdown", move |_: PointerEvent| k.borrow_mut().touched = true);
    for name in ["pointerup", "pointercancel"] { let k = keys.clone(); on(win, name, move |e: PointerEvent| { let mut k = k.borrow_mut(); match e.button() { 2 => k.alt = false, 0 => { k.main = false; k.dragging = false; } _ => { if name == "pointercancel" { k.main = false; k.alt = false; } k.dragging = false; } } }); }
    let k = keys.clone();
    on(win, "mousemove", move |e: MouseEvent| {
        let mut k = k.borrow_mut(); if !k.locked && !k.dragging { return; }
        let m: &host::Moved = e.unchecked_ref(); let d = vec2(m.x() as f32, m.y() as f32);
        // A browser now and then reports one wild count: it is let go by.
        if d.abs().max_element() < 400.0 { k.turn += d; }
    });
    let k = keys.clone();
    listen(stage, "wheel", false, move |e: WheelEvent| { e.prevent_default(); k.borrow_mut().wheel += e.delta_y() as f32 * match e.delta_mode() { 1 => 33.0, 2 => 400.0, _ => 1.0 }; });
    listen(stage, "contextmenu", false, |e: MouseEvent| e.prevent_default());
    listen(stage, "mousedown", false, |e: MouseEvent| if e.button() == 1 { e.prevent_default() });
    let k = keys.clone(); let d = doc.clone();
    on(doc, "pointerlockchange", move |_: web_sys::Event| { let mut k = k.borrow_mut(); let now = d.pointer_lock_element().is_some(); if k.locked && !now && !k.letting { k.presses.push(Press::Unlocked); } k.locked = now; k.letting = false; k.main = false; k.alt = false; });
}
