//! Small help with the page, shared by the HUD and the sheets: making elements, and setters that remember what they last
//! said, so that asking for the same again costs one compare and never touches the page. (owner: HUD)
//!
//! ```ignore
//! let row = add(&root, "div", "row");                    // <div class="row"> put at the end of root
//! set_html(&row, &icon("part:floor"));                   // an inline <svg class="ic">, coloured by `currentColor`
//! let name = Txt::new(&add(&row, "span", "row-name"));   // a cached text
//! let on   = Cls::new(&row, "on");                       // a cached class
//! let fill = Var::new(&row, "--fill");                   // a cached custom property
//! on_click(&row, move || sink.borrow_mut().push(Out::Close));
//! // each frame, as often as you like:
//! name.set("Deck"); on.set(true); fill.num(0.5, 100.0);  // 0.50, in steps of a hundredth
//! ```
use std::cell::{Cell, RefCell};
use wasm_bindgen::{JsCast, closure::Closure, convert::FromWasmAbi};
use web_sys::{Document, Element, Event, EventTarget, HtmlElement};
mod icons;

pub fn document() -> Document { web_sys::window().and_then(|w| w.document()).expect("a page") }
/// A new element with its class ("" for none).
pub fn el(tag: &str, class: &str) -> HtmlElement {
    let e: HtmlElement = document().create_element(tag).expect("a plain tag").unchecked_into();
    if !class.is_empty() { e.set_class_name(class); }
    e
}
/// A new element at the end of `parent`.
pub fn add(parent: &Element, tag: &str, class: &str) -> HtmlElement { let e = el(tag, class); let _ = parent.append_child(&e); e }
/// The same, with words in it (safe: never read as HTML).
pub fn add_text(parent: &Element, tag: &str, class: &str, text: &str) -> HtmlElement { let e = add(parent, tag, class); e.set_text_content(Some(text)); e }
/// The same, with markup in it. Put names and other words that come from a save through `esc` first.
pub fn add_html(parent: &Element, tag: &str, class: &str, html: &str) -> HtmlElement { let e = add(parent, tag, class); e.set_inner_html(html); e }
/// A real `<button type="button">` with markup in it and a name for a screen reader.
pub fn button(parent: &Element, class: &str, html: &str, label: &str) -> HtmlElement {
    let e = add_html(parent, "button", class, html);
    attr(&e, "type", "button");
    if !label.is_empty() { attr(&e, "aria-label", label); }
    e
}
pub fn attr(e: &Element, name: &str, value: &str) { let _ = e.set_attribute(name, value); }
pub fn set_html(e: &Element, html: &str) { e.set_inner_html(html); }
/// Takes everything out of it.
pub fn clear(e: &Element) { e.set_text_content(None); }
/// Words made safe to put inside markup or an attribute.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() { match c { '&' => o.push_str("&amp;"), '<' => o.push_str("&lt;"), '>' => o.push_str("&gt;"), '"' => o.push_str("&quot;"), '\'' => o.push_str("&#39;"), _ => o.push(c) } }
    o
}
/// Listens for as long as the element lives (the browser lets go of the closure with it). `E` is the event's type, as
/// `web_sys::PointerEvent`: `on(&e, "pointerdown", |p: web_sys::PointerEvent| ..)`.
pub fn on<E: FromWasmAbi + 'static>(e: &EventTarget, name: &str, f: impl FnMut(E) + 'static) {
    let c = Closure::<dyn FnMut(E)>::new(f);
    let _ = e.add_event_listener_with_callback(name, c.into_js_value().unchecked_ref());
}
/// The same, and may call `prevent_default` on touch and wheel events, which browsers otherwise ignore.
pub fn on_active<E: FromWasmAbi + 'static>(e: &EventTarget, name: &str, f: impl FnMut(E) + 'static) {
    let c = Closure::<dyn FnMut(E)>::new(f);
    let o = web_sys::AddEventListenerOptions::new();
    o.set_passive(false);
    let _ = e.add_event_listener_with_callback_and_add_event_listener_options(name, c.into_js_value().unchecked_ref(), &o);
}
/// Pressed, by mouse, finger or key. The press goes no further, so the canvas under it never hears it.
pub fn on_click(e: &EventTarget, mut f: impl FnMut() + 'static) { on(e, "click", move |v: Event| { v.stop_propagation(); f(); }); }
/// Buttons in here are pressed without taking the keyboard: else Space, which jumps, would press the last one again.
pub fn no_focus(e: &EventTarget) { on(e, "mousedown", |v: Event| v.prevent_default()); }
/// Starts a CSS animation over: takes the class off and puts it back. It makes the page lay itself out once, so it is
/// for things that happen now and then, never for every frame.
pub fn replay(e: &HtmlElement, class: &str) { let l = e.class_list(); let _ = l.remove_1(class); let _ = e.offset_width(); let _ = l.add_1(class); }

/// An inline drawing, 22 units square, drawn with one round pen in `currentColor`; hidden from screen readers (say it in
/// words beside it). Ids: the interface's own ("home", "boat", "warn"...), and with a prefix "part:floor" (every `PartId`),
/// "item:wood" (every `Item`), "tool:pick" (every `Tool`), "node:mask" (the workbench's tree). Not known: a small dot.
pub fn icon(id: &str) -> String { format!("<svg class=\"ic\" viewBox=\"-11 -11 22 22\" aria-hidden=\"true\"><path d=\"{}\"/></svg>", icon_path(id)) }
/// Only the path of it, for an svg of your own (the chart).
pub fn icon_path(id: &str) -> &'static str { icons::path(id).or_else(|| id.split_once(':').and_then(|(_, rest)| icons::path(rest))).unwrap_or(icons::DOT) }
pub fn has_icon(id: &str) -> bool { icon_path(id) != icons::DOT }

/// Words that change. `set` gives true if the page was touched.
pub struct Txt { pub el: HtmlElement, was: RefCell<String> }
impl Txt {
    pub fn new(e: &HtmlElement) -> Self { Self { el: e.clone(), was: RefCell::new(String::new()) } }
    pub fn set(&self, s: &str) -> bool {
        if *self.was.borrow() == s { return false; }
        let mut w = self.was.borrow_mut(); w.clear(); w.push_str(s);
        self.el.set_text_content(Some(s));
        true
    }
    /// A formatted one without making a new String each time: `t.fmt(format_args!("{n} m"))`.
    pub fn fmt(&self, a: std::fmt::Arguments<'_>) -> bool {
        thread_local!(static B: RefCell<String> = const { RefCell::new(String::new()) });
        B.with(|b| { let mut b = b.borrow_mut(); b.clear(); let _ = std::fmt::Write::write_fmt(&mut *b, a); self.set(&b) })
    }
}
/// Markup that changes (an icon): compared by a key of your own, and only made when that changes.
pub struct Html { pub el: HtmlElement, was: RefCell<String> }
impl Html {
    pub fn new(e: &HtmlElement) -> Self { Self { el: e.clone(), was: RefCell::new("\u{0}".into()) } }
    pub fn set(&self, key: &str, make: impl FnOnce() -> String) -> bool {
        if *self.was.borrow() == key { return false; }
        let mut w = self.was.borrow_mut(); w.clear(); w.push_str(key);
        self.el.set_inner_html(&make());
        true
    }
    pub fn icon(&self, id: &str) -> bool { self.set(id, || icon(id)) }
}
/// A class that comes and goes. Starts off.
pub struct Cls { el: HtmlElement, name: &'static str, was: Cell<bool> }
impl Cls {
    pub fn new(e: &HtmlElement, name: &'static str) -> Self { Self { el: e.clone(), name, was: Cell::new(false) } }
    pub fn set(&self, on: bool) -> bool {
        if self.was.replace(on) == on { return false; }
        let l = self.el.class_list();
        let _ = if on { l.add_1(self.name) } else { l.remove_1(self.name) };
        true
    }
    pub fn get(&self) -> bool { self.was.get() }
}
/// One class out of several ("tone-good", "tone-bad"); "" for none.
pub struct Pick { el: HtmlElement, was: Cell<&'static str> }
impl Pick {
    pub fn new(e: &HtmlElement) -> Self { Self { el: e.clone(), was: Cell::new("") } }
    pub fn set(&self, name: &'static str) -> bool {
        let was = self.was.replace(name);
        if was == name { return false; }
        let l = self.el.class_list();
        if !was.is_empty() { let _ = l.remove_1(was); }
        if !name.is_empty() { let _ = l.add_1(name); }
        true
    }
}
/// An attribute that changes ("aria-label", "aria-pressed").
pub struct Attr { el: HtmlElement, name: &'static str, was: RefCell<String> }
impl Attr {
    pub fn new(e: &HtmlElement, name: &'static str) -> Self { Self { el: e.clone(), name, was: RefCell::new("\u{0}".into()) } }
    pub fn set(&self, s: &str) -> bool {
        if *self.was.borrow() == s { return false; }
        let mut w = self.was.borrow_mut(); w.clear(); w.push_str(s);
        let _ = self.el.set_attribute(self.name, s);
        true
    }
}
/// A style or custom property ("--fill", "transform", "opacity").
pub struct Var { el: HtmlElement, name: &'static str, was: Cell<i32>, text: RefCell<String> }
impl Var {
    pub fn new(e: &HtmlElement, name: &'static str) -> Self { Self { el: e.clone(), name, was: Cell::new(i32::MIN), text: RefCell::new(String::new()) } }
    /// A number, kept to `steps` to the unit (100.0: hundredths), so that a drift too small to see is not written. NaN is 0.
    pub fn num(&self, v: f32, steps: f32) -> bool {
        let k = (if v.is_finite() { v } else { 0.0 } * steps).round() as i32;
        if self.was.replace(k) == k { return false; }
        let _ = self.el.style().set_property(self.name, &format!("{}", k as f32 / steps));
        true
    }
    /// Anything else, as it stands. Use one or the other on a `Var`, not both.
    pub fn set(&self, s: &str) -> bool {
        if *self.text.borrow() == s { return false; }
        let mut w = self.text.borrow_mut(); w.clear(); w.push_str(s);
        let _ = self.el.style().set_property(self.name, s);
        true
    }
}
/// Shown or not, by the `hidden` attribute (base.css makes it win over any `display`). Starts hidden.
pub struct Show { pub el: HtmlElement, was: Cell<bool> }
impl Show {
    pub fn new(e: &HtmlElement) -> Self { e.set_hidden(true); Self { el: e.clone(), was: Cell::new(false) } }
    pub fn set(&self, on: bool) -> bool { if self.was.replace(on) == on { return false; } self.el.set_hidden(!on); true }
    pub fn get(&self) -> bool { self.was.get() }
}

/// Puts what the player chose on the page: the interface's size, strong contrast, less motion (see base.css). Cheap to
/// call every frame.
pub fn apply(s: &crate::settings::Settings) {
    thread_local!(static WAS: Cell<(i32, bool, bool)> = const { Cell::new((-1, false, false)) });
    let now = ((if s.ui.is_finite() { s.ui.clamp(0.6, 2.0) } else { 1.0 } * 100.0) as i32, s.contrast, s.calm);
    if WAS.replace(now) == now { return; }
    let Some(root) = document().document_element() else { return };
    if let Some(h) = root.dyn_ref::<HtmlElement>() { let _ = h.style().set_property("--ui", &format!("{}", now.0 as f32 / 100.0)); }
    let l = root.class_list();
    let _ = l.toggle_with_force("contrast", now.1);
    let _ = l.toggle_with_force("calm", now.2);
}

/// What the player has bound an action (an id in `settings::KEYS`) to, as it is written on a key: "E", "Space", "Alt".
pub fn key_of(s: &crate::settings::Settings, id: &str) -> String {
    let code = s.keys.get(id).map(String::as_str).or_else(|| crate::settings::KEYS.iter().find(|k| k.0 == id).map(|k| k.2)).unwrap_or("");
    key_name(code)
}
/// A `KeyboardEvent.code` in words.
pub fn key_name(code: &str) -> String {
    for p in ["Key", "Digit"] { if let Some(r) = code.strip_prefix(p) { if r.len() == 1 { return r.into(); } } }
    match code {
        "ControlLeft" | "ControlRight" => "Ctrl", "ShiftLeft" | "ShiftRight" => "Shift", "AltLeft" | "AltRight" => "Alt", "MetaLeft" | "MetaRight" => "Meta",
        "ArrowUp" => "Up", "ArrowDown" => "Down", "ArrowLeft" => "Left", "ArrowRight" => "Right", "Backquote" => "`", "Minus" => "-", "Equal" => "=",
        "BracketLeft" => "[", "BracketRight" => "]", "Semicolon" => ";", "Quote" => "'", "Comma" => ",", "Period" => ".", "Slash" => "/", "Backslash" => "\\",
        "Delete" => "Del", "Escape" => "Esc", "PageUp" => "PgUp", "PageDown" => "PgDn", "Mouse0" => "Click", "Mouse1" => "Wheel", "Mouse2" => "Right click", "" => "", c => return c.strip_prefix("Numpad").map_or_else(|| c.to_string(), |r| format!("Num {r}")),
    }.into()
}
#[cfg(test)]
mod tests {
    use super::*;
    use fas_core::{ids::*, items::Item};
    #[test]
    fn everything_has_a_drawing() {
        for p in PartId::ALL { assert!(has_icon(&format!("part:{}", p.id())), "{}", p.id()); }
        for p in Item::ALL { assert!(has_icon(&format!("item:{}", p.id())), "{}", p.id()); }
        for p in Tool::ALL { assert!(has_icon(&format!("tool:{}", p.id())), "{}", p.id()); }
        for p in ["home", "mark", "mission", "boat", "village", "warn"] { assert!(has_icon(p), "{p}"); }
        assert!(!has_icon("no such thing"));
    }
    #[test]
    fn keys_read_as_they_are_printed() {
        let mut s = crate::settings::Settings::default();
        assert_eq!(key_of(&s, "use"), "E");
        s.keys.insert("use".into(), "Numpad5".into());
        assert_eq!(key_of(&s, "use"), "Num 5");
        assert_eq!(key_of(&s, "nothing"), "");
        assert_eq!(esc("<b a='1'>&"), "&lt;b a=&#39;1&#39;&gt;&amp;");
    }
}
