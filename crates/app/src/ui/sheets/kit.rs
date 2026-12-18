//! What every sheet is made with: the page patched to match new markup (so focus, scroll and a slider under the finger
//! live on), focus walked by arrows or a pad, a view that pans and zooms, and the small pieces of markup they share.
use crate::ui::dom::{self, esc, icon};
use fas_core::{ids::*, items::Item, kit};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, HtmlElement, HtmlInputElement, Node};

// ── Patching ──
fn elem(n: &Node) -> Option<&Element> { n.dyn_ref::<Element>() }
fn key(n: &Node) -> String { elem(n).and_then(|e| e.get_attribute("data-k")).unwrap_or_default() }
fn same(a: &Node, b: &Node) -> bool { a.node_type() == b.node_type() && a.node_name() == b.node_name() && key(a) == key(b) }
/// Makes what is in `at` say `html`, touching only what differs. An element with `data-own` is left to whoever draws in it.
pub fn morph(at: &Element, html: &str) {
    let new = dom::el("div", "");
    new.set_inner_html(html);
    children(at, &new);
}
fn children(old: &Node, new: &Node) {
    let mut at = old.first_child();
    let mut next = new.first_child();
    while let Some(n) = next {
        next = n.next_sibling();
        let mut hit = None;
        if at.as_ref().is_some_and(|o| same(o, &n)) { hit = at.clone(); }
        else if !key(&n).is_empty() { let mut s = at.as_ref().and_then(Node::next_sibling); while let Some(o) = s { if same(&o, &n) { hit = Some(o); break; } s = o.next_sibling(); } }
        match hit {
            Some(o) => { if at.as_ref().is_some_and(|a| a.is_same_node(Some(&o))) { at = o.next_sibling(); } else { let _ = old.insert_before(&o, at.as_ref()); } patch(&o, &n); }
            None => { let _ = old.insert_before(&n, at.as_ref()); }
        }
    }
    while let Some(o) = at { at = o.next_sibling(); let _ = old.remove_child(&o); }
}
fn patch(o: &Node, n: &Node) {
    let (Some(a), Some(b)) = (elem(o), elem(n)) else { if o.node_value() != n.node_value() { o.set_node_value(n.node_value().as_deref()); } return };
    if b.has_attribute("data-own") { return; }
    for name in b.get_attribute_names().iter().filter_map(|v| v.as_string()) { let v = b.get_attribute(&name); if a.get_attribute(&name) != v { let _ = a.set_attribute(&name, &v.unwrap_or_default()); } }
    for name in a.get_attribute_names().iter().filter_map(|v| v.as_string()) { if !b.has_attribute(&name) { let _ = a.remove_attribute(&name); } }
    if let Some(i) = a.dyn_ref::<HtmlInputElement>() {
        let busy = dom::document().active_element().is_some_and(|f| f.is_same_node(Some(o)));
        if let Some(v) = b.get_attribute("value") { if !busy && i.value() != v { i.set_value(&v); } }
    }
    children(o, n);
}

// ── Focus ──
const CAN: &str = "button:not([disabled]),input:not([disabled]),a[href],[tabindex='0']";
pub fn focusables(root: &Element) -> Vec<Element> {
    let Ok(l) = root.query_selector_all(CAN) else { return vec![] };
    (0..l.length()).filter_map(|n| l.item(n)?.dyn_into::<Element>().ok()).filter(|e| { let r = e.get_bounding_client_rect(); r.width() > 0.0 && r.height() > 0.0 && e.get_attribute("tabindex").as_deref() != Some("-1") }).collect()
}
pub fn focus(e: &Element) { let _ = e.unchecked_ref::<HtmlElement>().focus(); }
pub fn focused(root: &Element) -> Option<Element> { dom::document().active_element().filter(|e| root.contains(Some(e))) }
/// Tab goes round inside the sheet and not out of it.
pub fn trap(root: &Element, back: bool) {
    let l = focusables(root);
    let n = l.len();
    if n == 0 { return; }
    let at = focused(root).and_then(|f| l.iter().position(|e| e.is_same_node(Some(&f))));
    focus(&l[match at { Some(k) => if back { (k + n - 1) % n } else { (k + 1) % n }, None => if back { n - 1 } else { 0 } }]);
}
/// The best of some boxes (middle x, y) to step to from `from` in a direction: near along it, and not far to the side.
pub fn toward(from: (f64, f64), dir: (i32, i32), to: impl Iterator<Item = (f64, f64)>) -> Option<usize> {
    let (dx, dy) = (dir.0 as f64, dir.1 as f64);
    to.enumerate().filter_map(|(n, (x, y))| { let (vx, vy) = (x - from.0, y - from.1); let along = vx * dx + vy * dy; let side = (vx * dy - vy * dx).abs(); (along > 4.0).then_some((n, along + side * 2.4)) }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|b| b.0)
}
/// Walks the focus the way an arrow or a pad's stick points. False if nothing lies that way.
pub fn step(root: &Element, dir: (i32, i32)) -> bool {
    let l = focusables(root);
    let Some(f) = focused(root) else { if let Some(e) = l.first() { focus(e); } return !l.is_empty() };
    let mid = |e: &Element| { let r = e.get_bounding_client_rect(); (r.left() + r.width() * 0.5, r.top() + r.height() * 0.5) };
    let rest: Vec<_> = l.into_iter().filter(|e| !e.is_same_node(Some(&f))).collect();
    match toward(mid(&f), dir, rest.iter().map(mid)) { Some(n) => { focus(&rest[n]); true } None => false }
}
/// The element that answers a press, and what it asks: `data-do="verb:rest"`.
pub fn asked(target: Option<web_sys::EventTarget>) -> Option<(Element, String)> {
    let e = target?.dyn_into::<Element>().ok()?.closest("[data-do]").ok()??;
    if e.has_attribute("disabled") || e.get_attribute("aria-disabled").as_deref() == Some("true") { return None; }
    let d = e.get_attribute("data-do")?;
    Some((e, d))
}
pub fn verb(d: &str) -> (&str, &str) { d.split_once(':').unwrap_or((d, "")) }
/// Typing goes into it.
pub fn types(e: &Element) -> bool { e.dyn_ref::<HtmlInputElement>().is_some_and(|i| !matches!(i.type_().as_str(), "range" | "checkbox" | "radio" | "button" | "file")) }
pub fn width() -> f64 { web_sys::window().and_then(|w| w.inner_width().ok()).and_then(|v: JsValue| v.as_f64()).unwrap_or(1280.0) }
pub fn arrow(key: &str) -> Option<(i32, i32)> { Some(match key { "ArrowLeft" => (-1, 0), "ArrowRight" => (1, 0), "ArrowUp" => (0, -1), "ArrowDown" => (0, 1), _ => return None }) }

// ── A view that pans and zooms ──
/// Screen = world * k + (x, y), in css pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View { pub x: f64, pub y: f64, pub k: f64 }
impl Default for View { fn default() -> Self { Self { x: 0.0, y: 0.0, k: 1.0 } } }
impl View {
    pub fn to(&self, x: f64, y: f64) -> (f64, f64) { (x * self.k + self.x, y * self.k + self.y) }
    pub fn from(&self, x: f64, y: f64) -> (f64, f64) { ((x - self.x) / self.k, (y - self.y) / self.k) }
    /// Zooms about a point of the screen, held between two scales.
    pub fn zoom(&mut self, by: f64, x: f64, y: f64, lo: f64, hi: f64) {
        if !by.is_finite() || by <= 0.0 { return; }
        let w = self.from(x, y);
        self.k = (self.k * by).clamp(lo.min(hi), hi.max(lo));
        self.x = x - w.0 * self.k; self.y = y - w.1 * self.k;
    }
    /// Puts a point of the world at a point of the screen.
    pub fn put(&mut self, w: (f64, f64), at: (f64, f64)) { self.x = at.0 - w.0 * self.k; self.y = at.1 - w.1 * self.k; }
    /// Keeps some of a box (x0, y0, x1, y1 of the world) on a screen of w by h: the screen's middle never leaves it.
    pub fn hold(&mut self, b: [f64; 4], w: f64, h: f64) {
        self.x = self.x.min(w * 0.5 - b[0] * self.k).max(w * 0.5 - b[2] * self.k);
        self.y = self.y.min(h * 0.5 - b[1] * self.k).max(h * 0.5 - b[3] * self.k);
    }
}
/// Fingers and the mouse on a view: one drags, two pinch. Says when a press was a drag, so that it is not a click too.
#[derive(Default)]
pub struct Grip { at: Vec<(i32, f64, f64)>, gone: f64, pub dragged: bool }
impl Grip {
    pub fn down(&mut self, id: i32, x: f64, y: f64) { if self.at.is_empty() { self.gone = 0.0; self.dragged = false; } self.at.retain(|p| p.0 != id); if self.at.len() < 2 { self.at.push((id, x, y)); } }
    pub fn up(&mut self, id: i32) { self.at.retain(|p| p.0 != id); }
    pub fn held(&self) -> bool { !self.at.is_empty() }
    /// Moves the view by what a finger moved. True if it did.
    pub fn moved(&mut self, id: i32, x: f64, y: f64, v: &mut View, lo: f64, hi: f64) -> bool {
        let Some(n) = self.at.iter().position(|p| p.0 == id) else { return false };
        let (_, ox, oy) = self.at[n];
        self.gone = self.gone.max((x - ox).hypot(y - oy));
        if self.gone < 6.0 && !self.dragged { return false; }
        self.dragged = true;
        if let Some(&(_, ax, ay)) = self.at.iter().find(|p| p.0 != id) {
            let (was, is) = ((ox - ax).hypot(oy - ay), (x - ax).hypot(y - ay));
            if was > 1.0 { v.zoom(is / was, (x + ax) * 0.5, (y + ay) * 0.5, lo, hi); }
            v.x += (x - ox) * 0.5; v.y += (y - oy) * 0.5;
        } else { v.x += x - ox; v.y += y - oy; }
        self.at[n] = (id, x, y);
        true
    }
}

// ── Markup ──
/// Each thing's own colour: wood is brown, kelp green, a gem sea-blue.
pub fn tint(i: Item) -> &'static str { match i { Item::Wood => "#d6a673", Item::Scrap => "#b9c6d2", Item::Stone => "#bdb6a6", Item::Shell => "#f3c3b8", Item::Kelp => "#86d08a", Item::Ore => "#e09a63", Item::Pearl => "#f4eefb", Item::Gem => "#6fe0e6", Item::Fish => "#8cc9ee", Item::Fruit => "#ff9a86", Item::Seed => "#dfd58a", Item::Iron => "#aeb9c6", Item::Copper => "#e8975c", Item::Plastic => "#9fd6e8", Item::Glass => "#c9f0ee", Item::Rope => "#d9c08a", Item::Cloth => "#cfe3b4", Item::Charcoal => "#8d8a92", Item::Sand => "#ecd9a0", Item::Clay => "#d99a78", Item::Brick => "#e07f5f", Item::Plank => "#e0b684", Item::Cog => "#c7ccd4", Item::Wire => "#f0a868", Item::Circuit => "#8fe0a8", Item::CookedFish => "#f2b56b", Item::Trash => "#a9b3a6", Item::Stew => "#f0a070", #[allow(unreachable_patterns)] _ => "#d8d8d8" } }
pub fn item(i: Item) -> String { format!("<span class=\"tint\" style=\"--c:{}\">{}</span>", tint(i), icon(&format!("item:{}", i.id()))) }
pub fn name(i: Item, n: u32) -> &'static str { if n == 1 { i.name() } else { i.plural() } }
/// A bill as rows: what it takes, what there is, and a bar that fills.
pub fn bill(b: &[(Item, u16)], have: impl Fn(Item) -> u32) -> String {
    if b.is_empty() { return "<p class=\"quiet\">Costs nothing.</p>".into(); }
    let rows: String = b.iter().map(|&(i, n)| { let h = have(i); let n = n as u32; format!("<li class=\"{}\">{}<span class=\"bill-n\">{}</span><span class=\"bill-have num\">{} of {n}</span><i style=\"--f:{:.2}\"></i></li>", if h >= n { "met" } else { "short" }, item(i), name(i, 2), h.min(9999), (h as f32 / n.max(1) as f32).min(1.0)) }).collect();
    format!("<ul class=\"bill\" aria-label=\"What it takes\">{rows}</ul>")
}
/// The same on one line, for a card.
pub fn price(b: &[(Item, u16)], have: impl Fn(Item) -> u32) -> String { b.iter().map(|&(i, n)| format!("<span class=\"price{}\" title=\"{}\">{}<b class=\"num\">{n}</b><span class=\"sr\">{}</span></span>", if have(i) >= n as u32 { "" } else { " short" }, name(i, 2), item(i), name(i, n as u32))).collect() }
/// A button that asks `what` when pressed.
pub fn button(class: &str, what: &str, inner: &str) -> String { let w = esc(what); format!("<button type=\"button\" class=\"btn {class}\" data-do=\"{w}\" data-k=\"{w}\">{inner}</button>") }
/// A row of words with one chosen.
pub fn choose(label: &str, verb: &str, now: &str, of: &[(&str, &str)]) -> String {
    format!("<div class=\"seg\" role=\"radiogroup\" aria-label=\"{}\">{}</div>", esc(label), of.iter().map(|(id, said)| format!("<button type=\"button\" role=\"radio\" aria-checked=\"{}\" data-do=\"{verb}:{id}\" data-k=\"{verb}:{id}\">{}</button>", now == *id, esc(said))).collect::<String>())
}
pub fn tabs(label: &str, verb: &str, now: &str, of: &[(&str, &str, usize)]) -> String {
    format!("<div class=\"tabs scroll-x\" role=\"tablist\" aria-label=\"{}\">{}</div>", esc(label), of.iter().map(|(id, said, n)| format!("<button type=\"button\" role=\"tab\" aria-selected=\"{}\" data-do=\"{verb}:{id}\" data-k=\"{verb}:{id}\">{}{}</button>", now == *id, esc(said), if *n > 0 { format!("<b class=\"count num\">{n}</b>") } else { String::new() })).collect::<String>())
}
/// Two drawings of our own beside the shared ones: the whole of it, and where you are.
pub fn sign(ic: &str) -> String { let d = match ic { "fit" => "M-8-3V-8H-3M3-8H8V-3M8 3V8H3M-3 8H-8V3", "me" => "M0-9V-5M0 9V5M-9 0H-5M9 0H5M-5 0a5 5 0 1 0 10 0a5 5 0 1 0-10 0", _ => return icon(ic) }; format!("<svg class=\"ic\" viewBox=\"-11 -11 22 22\" aria-hidden=\"true\"><path d=\"{d}\"/></svg>") }
/// The drawing of a thing on the workbench's tree: its own, or of its sort.
pub fn node_icon(id: &str) -> String {
    let own = format!("node:{id}");
    if dom::has_icon(&own) { return own; }
    match id { "longfins" => "node:fins", "twintank" => "node:tank", "ropebag" | "netsack" | "framepack" | "basket" => "bag", "medchest" => "lives", "tug" | "dinghy" | "jetski" | "icehull" | "hull" => "boat", "speedboat" => "speed", "hover" => "windy", "sub" => "dive", "plane" | "lun" => "plane", "blimp" => "cloud", _ => "make" }.into()
}
/// A round button over a view: closer, further out, all of it.
pub fn zoomer(what: &str, ic: &str, said: &str) -> String { format!("<button type=\"button\" class=\"round\" data-do=\"{what}\" data-k=\"{what}\" aria-label=\"{said}\" title=\"{said}\">{}</button>", sign(ic)) }
pub fn empty(ic: &str, title: &str, text: &str) -> String { format!("<div class=\"empty\">{}<h3>{}</h3><p>{}</p></div>", icon(ic), esc(title), esc(text)) }
/// A picture as the shell gave it, or the thing's drawing.
pub fn picture(pics: &std::collections::HashMap<String, String>, id: &str) -> String { match pics.get(id) { Some(u) if !u.is_empty() => format!("<img src=\"{}\" alt=\"\" draggable=\"false\">", esc(u)), _ => icon(if id.starts_with("boat:") { "boat" } else { id }) } }
/// What a part or a boat waits for, in words: the node's name.
pub fn waits(node: &str) -> String { match fas_core::progress::tree().iter().find(|n| n.id == node) { Some(n) => format!("Learn {} at the workbench", n.name), None if node.is_empty() => "Not yet".into(), None => "Learn it at the workbench".into() } }
pub fn part(id: PartId) -> &'static kit::PartSpec { kit::spec(id) }
/// Metres as somebody at sea says them.
pub fn far(m: f32) -> String { if !m.is_finite() { "far".into() } else if m < 995.0 { format!("{:.0} m", (m / 5.0).round() * 5.0) } else { format!("{:.1} km", m / 1000.0) } }
pub fn bearing(dx: f32, dz: f32) -> &'static str {
    const P: [&str; 8] = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];
    if !(dx.is_finite() && dz.is_finite()) { return P[0]; }
    P[((dx.atan2(-dz).to_degrees().rem_euclid(360.0) + 22.5) / 45.0) as usize % 8]
}
pub fn roman(n: usize) -> &'static str { ["", "I", "II", "III", "IV", "V", "VI"].get(n).copied().unwrap_or("") }
pub fn cap(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) }
pub fn hours(h: f32) -> String { let h = if h.is_finite() { h.max(0.0) } else { 0.0 }; if h < 1.0 { format!("{:.0} min", h * 60.0) } else { format!("{h:.1} h") } }
pub fn many(n: usize, one: &str, more: &str) -> String { format!("{n} {}", if n == 1 { one } else { more }) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_keeps_the_point_under_the_finger() {
        let mut v = View { x: 30.0, y: -12.0, k: 0.7 };
        let w = v.from(200.0, 90.0);
        v.zoom(2.0, 200.0, 90.0, 0.1, 5.0);
        let s = v.to(w.0, w.1);
        assert!((s.0 - 200.0).abs() < 1e-9 && (s.1 - 90.0).abs() < 1e-9);
        v.zoom(f64::NAN, 0.0, 0.0, 0.1, 5.0); v.zoom(100.0, 0.0, 0.0, 0.1, 5.0);
        assert_eq!(v.k, 5.0);
    }
    #[test]
    fn a_small_press_is_a_click_and_a_long_one_a_drag() {
        let (mut g, mut v) = (Grip::default(), View::default());
        g.down(1, 0.0, 0.0);
        assert!(!g.moved(1, 3.0, 0.0, &mut v, 0.5, 2.0) && !g.dragged);
        g.moved(1, 30.0, 0.0, &mut v, 0.5, 2.0);
        assert!(g.dragged && v.x > 20.0);
        g.up(1); assert!(!g.held());
        g.down(1, 0.0, 0.0); assert!(!g.dragged);
    }
    #[test]
    fn two_fingers_pinch() { let (mut g, mut v) = (Grip::default(), View::default()); g.down(1, 0.0, 0.0); g.down(2, 100.0, 0.0); g.moved(2, 200.0, 0.0, &mut v, 0.5, 4.0); assert!((v.k - 2.0).abs() < 1e-6); }
    #[test]
    fn arrows_go_where_they_point() { let l = [(100.0, 5.0), (40.0, 90.0), (0.0, 50.0)]; assert_eq!(toward((0.0, 0.0), (1, 0), l.into_iter()), Some(0)); assert_eq!(toward((0.0, 0.0), (0, 1), l.into_iter()), Some(2)); assert_eq!(toward((0.0, 0.0), (0, -1), l.into_iter()), None); }
    #[test]
    fn bearings_and_lengths() { assert_eq!(bearing(0.0, -5.0), "north"); assert_eq!(bearing(5.0, 0.0), "east"); assert_eq!(bearing(-1.0, 1.0), "south-west"); assert_eq!(bearing(f32::NAN, 1.0), "north"); assert_eq!(far(1234.0), "1.2 km"); assert_eq!(far(43.0), "45 m"); assert_eq!(far(f32::NAN), "far"); }
}
