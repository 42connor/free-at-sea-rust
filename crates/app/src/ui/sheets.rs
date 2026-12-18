//! The sheets over the live scene, and the talk and cards over those. (owner: SHEETS)
//!
//! Each sheet is a function from `State` to markup, in its own file; here they are put on the page, patched rather than
//! replaced (`kit::morph`), and every press, key, wheel and drag is heard in one place. An element says what it asks
//! with `data-do="verb:rest"`, an input with `data-in`; a verb is answered here or by the sheet it belongs to.
use super::{dom::{self, esc, icon}, *};
use crate::settings::Settings;
use fas_core::items::Item;
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlCanvasElement, HtmlElement, HtmlInputElement, KeyboardEvent, PointerEvent, WheelEvent};
mod bench;
mod chart;
mod guide;
pub(crate) mod kit;
pub(crate) mod menu;
mod pack;
mod parts;
pub(crate) mod talk;
mod spells;
use kit::*;

/// What the sheets are drawn from, and what has been picked on each.
#[derive(Default)]
pub struct State {
    data: Option<Sheets>, set: Settings, saves: Vec<SaveCard>, pics: HashMap<String, String>, narrow: bool,
    /// Something asked twice ("quit", "delete:3"), waiting for its yes.
    confirm: String, said: String, /// The `data-k` to have in sight after the next drawing.
    scroll_to: Option<String>,
    bench: bench::Bench, chart: chart::ChartView, pack: pack::Pack, guide: guide::Guide, parts: parts::Parts, menu: menu::Menu, spells: spells::Spells,
    /// (UX) The two lines under a sheet's title that say what it is for have been shut with the "?".
    about_shut: bool,
}
/// In the bag and on the raft together: both pay.
pub fn have(d: &Sheets, i: Item) -> u32 { d.bag.iter().chain(&d.store).filter(|b| b.0 == i).map(|b| b.1 as u32).sum() }

const PLAY: [(Sheet, &str, &str, &str, &str); 7] = [(Sheet::Bench, "bench", "Workbench", "make", "bench"), (Sheet::Chart, "chart", "Chart", "chart", "chart"), (Sheet::Pack, "pack", "Pack", "bag", "pack"), (Sheet::Guide, "guide", "Logbook", "journal", "guide"), (Sheet::Parts, "parts", "Parts", "build", "parts"), (Sheet::Boats, "boats", "Boats", "boat", ""), (Sheet::Spells, "spells", "Spells", "legend", "spells")];
const MENU: [(Sheet, &str, &str, &str, &str); 4] = [(Sheet::Pause, "pause", "Paused", "menu", ""), (Sheet::Settings, "settings", "Settings", "settings", ""), (Sheet::Keys, "keys", "Keys", "keys", ""), (Sheet::Saves, "saves", "Worlds", "chest", "")];
fn about(s: Sheet) -> &'static (Sheet, &'static str, &'static str, &'static str, &'static str) { PLAY.iter().chain(&MENU).find(|p| p.0 == s).unwrap_or(&MENU[0]) }
fn named(id: &str) -> Option<Sheet> { PLAY.iter().chain(&MENU).find(|p| p.1 == id).map(|p| p.0) }

/// (UX) What each sheet is for, in two lines: under its title until the "?" shuts it. A new sheet gets its words here.
fn what_for(s: Sheet) -> &'static str {
    match s {
        Sheet::Pause => "Every sheet is reached from here, each with its key. Under them: saving, settings, and the keys themselves.",
        Sheet::Bench => "Everything that can be made. Make lists the recipes by kind: each says what it takes, what you have, and which bench it wants. Plans is the workbench's tree. At a smelter, Smelter is where you load it, feed the fire and take what it made.",
        Sheet::Chart => "The seas you know of, your raft, your boats and the villages found. Press a place to set a mark: it then shows on the compass, with how far it is.",
        Sheet::Pack => "What you carry, what is stowed on the raft, what you wear, and the tools you own. Pick a thing to eat it, drop it, plant it or move it.",
        Sheet::Guide => "The six chapters and why each matters, what people have asked of you, every creature seen, the pages found, and the legends.",
        Sheet::Parts => "Every part you can build with. Put up to nine on the bar. Out at sea, 1 to 9 take one in hand, and a click sets it down where its outline is green.",
        Sheet::Boats => "Every boat and aircraft. One you have is brought alongside your raft from here. The others say what they take, and can be built here once you have it.",
        Sheet::Settings => "How the game looks, sounds, moves and reads. Each one can be put back as it was.",
        Sheet::Keys => "Every key, and a button to change it. Out at sea, hold F1 to see the keys for what you are doing.",
        Sheet::Saves => "The worlds you have kept. Save this one, sail another, or keep a copy as a file.",
        Sheet::Spells => "The spells you have books for, and what each does, costs and is cast on. Make one ready here, then out at sea hold the cast key on a tool, a boat, a part of your home or yourself. Below: what is enchanted, and lifting it.",
    }
}
/// A whole sheet, as markup.
pub fn html(s: &State, open: Sheet) -> String {
    let (_, id, title, ..) = *about(open);
    let (kind, family): (&str, &[_]) = match open { Sheet::Bench | Sheet::Chart => ("sh-wide", &PLAY), Sheet::Pack | Sheet::Guide | Sheet::Parts | Sheet::Boats | Sheet::Spells => ("sh-mid", &PLAY), _ => ("sh-side", &MENU) };
    let d = s.data.as_ref();
    let body = match (open, d) {
        (Sheet::Pause, _) => menu::pause(s), (Sheet::Settings, _) => menu::settings(s), (Sheet::Keys, _) => menu::keys(s), (Sheet::Saves, _) => menu::saves(s),
        (_, None) => empty("sea", "Nothing to show yet", "This opens once you are out at sea."),
        (Sheet::Bench, Some(d)) => bench::html(s, d), (Sheet::Chart, Some(d)) => chart::html(s, d), (Sheet::Pack, Some(d)) => pack::html(s, d), (Sheet::Guide, Some(d)) => guide::html(s, d), (Sheet::Parts, Some(d)) => parts::html(s, d), (Sheet::Boats, Some(d)) => parts::boats(s, d), (Sheet::Spells, Some(d)) => spells::html(s, d),
    };
    // From the title there is no world to pause or to save.
    let nav: String = family.iter().filter(|p| d.is_some() || matches!(p.0, Sheet::Settings | Sheet::Keys)).map(|p| { let key = if !s.set.hints { String::new() } else if p.0 == Sheet::Boats { dom::key_name(crate::ui::hud::BOATS_KEY) } else if p.4.is_empty() { String::new() } else { dom::key_name(menu::code(&s.set, p.4)) }; format!("<button type=\"button\" data-do=\"open:{}\" data-k=\"nav:{}\"{}{}>{}<span>{}</span>{}</button>", p.1, p.1, if p.0 == open { " aria-current=\"page\"" } else { "" }, if key.is_empty() { String::new() } else { format!(" title=\"{} ({})\"", p.2, esc(&key)) }, icon(p.3), if p.0 == Sheet::Pause { "Pause" } else { p.2 }, if key.is_empty() { String::new() } else { format!("<kbd class=\"key nav-k\" aria-hidden=\"true\">{}</kbd>", esc(&key)) }) }).collect();
    // (UX) What the sheet is for, and the "?" that shuts and opens it.
    // With hints on it is there until shut; with hints off, only when asked for.
    let told = s.set.hints != s.about_shut;
    let about = if !told { String::new() } else { format!("<p class=\"sh-about\" id=\"sh-about\" data-k=\"about-p\">{}</p>", what_for(open)) };
    let q = format!("<button type=\"button\" class=\"sh-q\" data-do=\"about\" data-k=\"about\" aria-expanded=\"{}\" aria-label=\"What this sheet is for\" title=\"What this sheet is for\">?</button>", told);
    format!("<section class=\"sh {kind}\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"sh-title\" data-k=\"{id}\"><header class=\"sh-head\"><h2 id=\"sh-title\" class=\"display\">{title}</h2>{q}<nav class=\"sh-nav\" aria-label=\"Sheets\">{nav}</nav><button type=\"button\" class=\"sh-x\" data-do=\"close\" data-k=\"close\" aria-label=\"Close\">{}</button></header>{about}<div class=\"sh-body\">{body}</div></section>", icon("cross"))
}

struct Inner {
    s: State, open: Option<Sheet>, over: Option<Over>, /// The words of the talk are all out.
    whole: bool, layer: HtmlElement, top: HtmlElement, ghost: HtmlElement, art: chart::Art, grip: Grip, out: Sink, /// Where the focus was before anything was up.
    back: Option<Element>, /// A part under a finger that may become a drag: what, where it was pressed.
    press: Option<(fas_core::ids::PartId, f64, f64)>,
}
type Shared = Rc<RefCell<Inner>>;
impl Inner {
    fn room(&self) -> (f64, f64) { self.layer.query_selector(".tree-box,.chart-box").ok().flatten().map_or((0.0, 0.0), |e| (e.client_width() as f64, e.client_height() as f64)) }
    fn map(&self) -> Option<HtmlCanvasElement> { self.layer.query_selector("[data-map]").ok().flatten()?.dyn_into().ok() }
    fn draw_map(&mut self) { if let Some(c) = self.map() { self.art.draw(&self.s, &c); } }
    fn root(&self) -> Option<&HtmlElement> { if self.over.is_some() { Some(&self.top) } else if self.open.is_some() { Some(&self.layer) } else { None } }
    /// Puts the open sheet on the page as it is now.
    fn render(&mut self) {
        let Some(open) = self.open else { return };
        self.s.narrow = kit::width() < 760.0 * self.s.set.ui.clamp(0.8, 1.6) as f64;
        let was = focused(&self.layer).map(|f| f.get_attribute("data-k").unwrap_or_default());
        morph(&self.layer, &html(&self.s, open));
        let room = self.room();
        if open == Sheet::Bench && room.0 > 10.0 && !self.s.bench.placed {
            if self.s.bench.pick.is_empty() { if let Some(r) = self.s.data.as_ref().and_then(|d| bench::next(d).or(d.tree.first())) { self.s.bench.pick = r.node.id.into(); } }
            let pick = self.s.bench.pick.clone(); bench::look_at(&mut self.s, &pick, room);
            morph(&self.layer, &html(&self.s, open));
        }
        if open == Sheet::Chart { chart::place(&mut self.s, room); self.draw_map(); }
        if let Some(k) = self.s.scroll_to.take() { if let Some(e) = self.keyed(&k) {
            // What has been picked is read from its top; a row of a list is only brought in sight.
            match e.closest(".side").ok().flatten() { Some(s) => s.set_scroll_top(0 as _), None => if let Some(s) = e.closest("[data-scroll]").ok().flatten() {
                let (a, b) = (e.get_bounding_client_rect(), s.get_bounding_client_rect());
                let by = if a.top() < b.top() || a.height() > b.height() { a.top() - b.top() } else { (a.bottom() - b.bottom()).max(0.0) };
                if by != 0.0 { s.set_scroll_top((s.scroll_top() as f64 + by) as _); }
            } }
        } }
        // What had the focus may have gone with what it did: the yes and no that took its place, or the sheet's first.
        if let Some(k) = was { if self.over.is_none() && focused(&self.layer).is_none() { let to = self.layer.query_selector(".sure button").ok().flatten().or_else(|| self.keyed(&k)).or_else(|| self.keyed(verb(&k).0)); self.focus_first(to); } }
    }
    fn keyed(&self, k: &str) -> Option<Element> { self.layer.query_selector(&format!("[data-k=\"{}\"]", k.replace(['"', '\\'], ""))).ok().flatten() }
    fn focus_first(&self, to: Option<Element>) {
        let Some(root) = self.root() else { return };
        let first = to.or_else(|| root.query_selector("[data-first]").ok().flatten().filter(|e| !(self.s.narrow && types(e)))).or_else(|| root.query_selector("[aria-current]").ok().flatten()).or_else(|| focusables(root).into_iter().next());
        if let Some(e) = first { kit::focus(&e); }
    }
    fn render_over(&mut self) {
        let Some(o) = &self.over else { return };
        let was = focused(&self.top).is_some();
        morph(&self.top, &talk::html(o, self.whole || self.s.set.calm, self.s.data.as_ref()));
        // A trade may be the last there was enough for, and its button goes dead under the focus.
        if was && focused(&self.top).is_none_or(|f| f.has_attribute("disabled")) { self.focus_first(None); }
    }
    /// Before the first thing goes up: who had the focus. After the last comes down: back to them.
    fn keep_focus(&mut self) { if self.open.is_none() && self.over.is_none() && self.back.is_none() { self.back = dom::document().active_element().filter(|e| e.tag_name() != "BODY"); } }
    fn give_back(&mut self) {
        if self.over.is_some() || self.open.is_some() { self.focus_first(None); return; }
        let at = self.back.take().filter(|e| e.is_connected());
        if let Some(f) = dom::document().active_element() { let _ = f.unchecked_ref::<HtmlElement>().blur(); }
        if let Some(e) = at { kit::focus(&e); }
    }
    fn send(&self, o: Out) { self.out.borrow_mut().push(o); }
    /// Does what an element asks.
    fn act(&mut self, what: &str) {
        let (v, a) = verb(what);
        if let Some(a) = what.strip_prefix("sure:") { self.s.confirm = a.into(); return self.render(); }
        let sure = std::mem::take(&mut self.s.confirm);
        match v {
            "answer" => { if let Some(x) = self.over.as_ref().and_then(|o| talk::answer(o, a.parse().unwrap_or(usize::MAX))) { self.send(Out::Ask(x)); } return; }
            "hush" => return self.send(Out::Ask(Ask::CloseCard)),
            "all" => { if !self.whole { self.whole = true; self.render_over(); } return; }
            "close" => return self.send(Out::Close), "resume" => return self.send(Out::Resume),
            "open" => { if let Some(s) = named(a) { self.send(Out::Open(s)); } return; }
            "quit" => return self.send(Out::Quit), "save" => self.send(Out::Save), "export" => self.send(Out::Export), "import" => self.send(Out::Import(String::new())), "photo" => { self.send(Out::Close); self.send(Out::Photo); return; }
            "load" => if let Ok(n) = a.parse() { self.send(Out::Load(n)); },
            "delete" => if sure == what { if let Ok(n) = a.parse() { self.send(Out::Delete(n)); } },
            "boat" => if let Some(b) = fas_core::ids::VesselId::from_id(a) { self.send(Out::Ask(Ask::Boat(b))); self.send(Out::Close); return; },
            "creative" => if a == "off" || sure == what { self.send(Out::Ask(Ask::Creative(a == "on"))); },
            // (UX) The "?" of a sheet; and a boat built and brought alongside in one press (the node, then the boat).
            "about" => self.s.about_shut = !self.s.about_shut,
            "boat-make" => if let Some((node, b)) = a.split_once(':').and_then(|(n, b)| Some((n, fas_core::ids::VesselId::from_id(b)?))) { self.send(Out::Ask(Ask::Learn(node.into()))); self.send(Out::Ask(Ask::Boat(b))); self.send(Out::Close); return; },
            "no" => {}
            _ => {
                let room = self.room(); let out = self.out.clone(); let mut out = out.borrow_mut(); let s = &mut self.s;
                let _ = bench::act(s, v, a, room, &mut out) || chart::act(s, v, a, room, &mut out) || pack::act(s, v, a, &mut out) || guide::act(s, v, a, &mut out) || parts::act(s, v, a, &mut out) || spells::act(s, v, a, &mut out) || menu::act(s, v, a, &mut out);
            }
        }
        self.render();
    }
    /// A key while something is up. True if it was for us.
    fn key(&mut self, e: &KeyboardEvent) -> bool {
        let (code, key) = (e.code(), e.key());
        if self.root().is_none() || matches!(code.as_str(), "F1" | "F3" | "F5" | "F11" | "F12") { return false; }
        if self.over.is_none() && !self.s.menu.hear.is_empty() {
            if e.repeat() { return true; }
            e.prevent_default();
            // Control held with W shuts the tab, and no page can stop that.
            if code == "Escape" { self.s.menu.hear.clear(); } else if !code.is_empty() && !code.starts_with("Control") && !code.starts_with("Meta") { let id = std::mem::take(&mut self.s.menu.hear); menu::bind(&mut self.s.set, &id, &code); self.send(Out::Settings(self.s.set.clone())); }
            self.render();
            return true;
        }
        if e.ctrl_key() || e.meta_key() { return false; }
        // (UX) The key for Boats is not one of the bound ones: it opens and shuts its sheet from any other.
        if code == crate::ui::hud::BOATS_KEY && self.over.is_none() && self.s.data.is_some() && !self.s.set.keys.values().any(|k| k == crate::ui::hud::BOATS_KEY) { e.prevent_default(); if !e.repeat() { self.send(if self.open == Some(Sheet::Boats) { Out::Close } else { Out::Open(Sheet::Boats) }); } return true; }
        let root = if self.over.is_some() { self.top.clone() } else { self.layer.clone() };
        let at = focused(&root);
        if code == "Tab" { e.prevent_default(); trap(&root, e.shift_key()); return true; }
        if code == "Escape" {
            e.prevent_default();
            if e.repeat() { return true; }
            if self.over.is_some() { self.act("hush"); } else if self.s.confirm.is_empty() { self.send(Out::Close); } else { self.act("no"); }
            return true;
        }
        let typing = at.as_ref().is_some_and(types);
        if typing && !matches!(key.as_str(), "ArrowDown" | "ArrowUp") { return true; }
        let go = matches!(key.as_str(), "Enter" | " ");
        if self.over.is_some() {
            if let Some(n) = code.strip_prefix("Digit").or_else(|| code.strip_prefix("Numpad")).and_then(|d| d.parse::<usize>().ok()).filter(|n| *n > 0) { if !e.repeat() { self.act(&format!("answer:{}", n - 1)); } return true; }
            // The first press has the words out; the next answers.
            if go && !self.whole && !self.s.set.calm && matches!(self.over, Some(Over::Talk(_))) { e.prevent_default(); self.act("all"); return true; }
            if go && e.repeat() { e.prevent_default(); return true; }
            if let Some(d) = arrow(&key) { e.prevent_default(); if !step(&root, d) { slide(&root, at.as_ref(), d); } }
            return true;
        }
        let map = at.as_ref().is_some_and(|f| f.has_attribute("data-map"));
        let node = at.as_ref().filter(|f| f.tag_name().eq_ignore_ascii_case("g")).and_then(|f| f.get_attribute("data-do"));
        if let Some(dir) = arrow(&key) {
            if at.as_ref().is_some_and(|f| f.get_attribute("type").as_deref() == Some("range")) && dir.0 != 0 { return true; }
            e.prevent_default();
            if map { let v = &mut self.s.chart.view; v.x -= dir.0 as f64 * 60.0; v.y -= dir.1 as f64 * 60.0; let room = self.room(); if let Some(d) = &self.s.data { self.s.chart.view.hold(chart::bounds(&d.chart), room.0, room.1); } self.draw_map(); return true; }
            if let (Some(n), Some(d)) = (&node, &self.s.data) { if let Some(to) = bench::walk(d, verb(n).1, dir) { let w = format!("b-pick:{to}"); self.act(&w); if let Some(x) = self.keyed(&w) { kit::focus(&x); } return true; } }
            if !step(&root, dir) { slide(&root, at.as_ref(), dir); }
            return true;
        }
        if map { match key.as_str() { "+" | "=" => { self.act("c-zoom:in"); return true; } "-" => { self.act("c-zoom:out"); return true; } "Enter" | " " => { e.prevent_default(); self.act("c-mark"); return true; } _ => {} } }
        if go { if let Some(n) = node { e.prevent_default(); self.act(&n); } return true; }
        if self.open == Some(Sheet::Parts) { if let (Some(n), Some(p)) = (code.strip_prefix("Digit").and_then(|d| d.parse::<usize>().ok()).filter(|n| *n > 0), self.s.parts.pick) { let mut o = vec![]; parts::put(&self.s, n - 1, p, &mut o); self.out.borrow_mut().append(&mut o); self.render(); return true; } }
        if !e.repeat() && self.s.data.is_some() { if let Some(to) = menu::sheet_of(&self.s.set, &code) { e.prevent_default(); self.send(if self.open == Some(to) { Out::Close } else { Out::Open(to) }); } }
        true
    }
    fn wheel(&mut self, e: &WheelEvent) {
        let Some(t) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let Some(b) = t.closest(".tree-box,.chart-box").ok().flatten() else { return };
        e.prevent_default();
        let r = b.get_bounding_client_rect();
        let by = (-e.delta_y() * match e.delta_mode() { 1 => 33.0, 2 => 400.0, _ => 1.0 } * if e.ctrl_key() { 0.01 } else { 0.0016 }).clamp(-1.0, 1.0).exp();
        self.seen(|v, lo, hi| { v.zoom(by, e.client_x() as f64 - r.left(), e.client_y() as f64 - r.top(), lo, hi); true });
    }
    /// Changes the view of whichever map is open, and shows it.
    fn seen(&mut self, f: impl FnOnce(&mut View, f64, f64) -> bool) {
        let (w, h) = self.room();
        let Some(d) = &self.s.data else { return };
        match self.open {
            Some(Sheet::Chart) => { if f(&mut self.s.chart.view, chart::LO, chart::HI) { self.s.chart.view.hold(chart::bounds(&d.chart), w, h); self.draw_map(); } }
            Some(Sheet::Bench) => { if f(&mut self.s.bench.view, bench::LO, bench::HI) { let v = &mut self.s.bench.view; v.hold(bench::bounds(d), w, h); if let Ok(Some(g)) = self.layer.query_selector("[data-world]") { dom::attr(&g, "transform", &format!("translate({:.1} {:.1}) scale({:.4})", v.x, v.y, v.k)); } } }
            _ => {}
        }
    }
    fn down(&mut self, e: &PointerEvent) {
        let Some(t) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        self.press = None;
        if t.closest(".zoomers").ok().flatten().is_some() { return; }
        if t.closest("[data-map],[data-tree]").ok().flatten().is_some() { self.grip.down(e.pointer_id(), e.client_x() as f64, e.client_y() as f64); }
        // A finger scrolls the list: it picks a part and then a place.
        else if e.pointer_type() != "touch" && e.button() == 0 { self.press = t.closest("[data-drag]").ok().flatten().and_then(|c| fas_core::ids::PartId::from_id(&c.get_attribute("data-drag")?)).map(|p| (p, e.client_x() as f64, e.client_y() as f64)); }
    }
    fn moved(&mut self, e: &PointerEvent) {
        let (x, y) = (e.client_x() as f64, e.client_y() as f64);
        if self.grip.held() { let (mut g, id) = (std::mem::take(&mut self.grip), e.pointer_id()); if let Some(r) = self.layer.query_selector(".tree-box,.chart-box").ok().flatten().map(|b| b.get_bounding_client_rect()) { let _ = r; self.seen(|v, lo, hi| g.moved(id, x, y, v, lo, hi)); } self.grip = g; return; }
        let Some((p, x0, y0)) = self.press else { return };
        if self.s.parts.drag.is_none() && (x - x0).hypot(y - y0) < 8.0 { return; }
        if self.s.parts.drag.is_none() { self.ghost.set_inner_html(&picture(&self.s.pics, &format!("part:{}", p.id()))); self.ghost.set_hidden(false); let _ = self.layer.class_list().add_1("dragging"); }
        self.s.parts.drag = Some((p, x, y));
        let _ = self.ghost.style().set_property("transform", &format!("translate({x:.0}px,{y:.0}px)"));
        let over = spot(x, y).map(|s| s.0);
        if let Ok(l) = self.layer.query_selector_all("[data-spot]") { for n in 0..l.length() { if let Some(b) = l.item(n).and_then(|b| b.dyn_into::<Element>().ok()) { let _ = b.class_list().toggle_with_force("under", over.as_ref().is_some_and(|o| o.is_same_node(Some(&b)))); } } }
    }
    fn up(&mut self, e: &PointerEvent, kept: bool) {
        self.grip.up(e.pointer_id()); self.press = None;
        let Some((p, ..)) = self.s.parts.drag.take() else { return };
        self.ghost.set_hidden(true); let _ = self.layer.class_list().remove_1("dragging");
        if let Some((_, n)) = spot(e.client_x() as f64, e.client_y() as f64).filter(|_| kept) { let mut o = vec![]; parts::put(&self.s, n, p, &mut o); self.out.borrow_mut().append(&mut o); }
        self.render();
    }
    fn click(&mut self, e: &web_sys::MouseEvent) {
        let Some(t) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        if t.is_same_node(Some(&self.layer)) { self.send(Out::Close); return; }
        if std::mem::take(&mut self.grip.dragged) { return; }
        if t.has_attribute("data-map") { let mut o = vec![]; chart::press(&mut self.s, e.offset_x() as f64, e.offset_y() as f64, &mut o); self.out.borrow_mut().append(&mut o); return self.render(); }
        if let Some((_, what)) = asked(Some(t.into())) { self.act(&what); }
    }
}
/// The place of the bar under a point.
fn spot(x: f64, y: f64) -> Option<(Element, usize)> { let e = dom::document().element_from_point(x as f32, y as f32)?.closest("[data-spot]").ok()??; let n = e.get_attribute("data-spot")?.parse().ok()?; Some((e, n)) }
/// Scrolls what the focus is in, when there is nothing further that way to step to.
fn slide(root: &Element, at: Option<&Element>, d: (i32, i32)) {
    if let Some(s) = at.and_then(|a| a.closest("[data-scroll]").ok().flatten()).or_else(|| root.query_selector("[data-scroll]").ok().flatten()) { s.set_scroll_top((s.scroll_top() as f64 + d.1 as f64 * 90.0) as _); }
}

pub struct SheetsUi { at: Shared }
impl SheetsUi {
    pub fn new(root: &web_sys::HtmlElement, out: Sink) -> Self {
        let layer = dom::add(root, "div", "sheets"); layer.set_hidden(true);
        let top = dom::add(root, "div", "overs"); top.set_hidden(true);
        let ghost = dom::add(root, "div", "ghost-part"); ghost.set_hidden(true);
        let at: Shared = Rc::new(RefCell::new(Inner { s: State::default(), open: None, over: None, whole: false, layer: layer.clone(), top: top.clone(), ghost, art: Default::default(), grip: Default::default(), out, back: None, press: None }));
        // The page tells of a change of focus in the middle of making it: such a call finds the state in use, and goes by.
        for e in [&layer, &top] {
            let a = at.clone(); dom::on(e, "click", move |e: web_sys::MouseEvent| { e.stop_propagation(); if let Ok(mut i) = a.try_borrow_mut() { i.click(&e); } });
            let a = at.clone(); dom::on(e, "input", move |e: web_sys::Event| { let Some(t) = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) else { return }; let Some(w) = t.get_attribute("data-in") else { return }; if let Ok(mut i) = a.try_borrow_mut() { i.act(&format!("{w}:{}", t.value())); } });
        }
        let a = at.clone(); dom::on(&layer, "pointerdown", move |e: PointerEvent| if let Ok(mut i) = a.try_borrow_mut() { i.down(&e); });
        let a = at.clone(); dom::on_active(&layer, "wheel", move |e: WheelEvent| if let Ok(mut i) = a.try_borrow_mut() { i.wheel(&e); });
        if let Some(w) = web_sys::window() {
            let a = at.clone(); dom::on(&w, "pointermove", move |e: PointerEvent| if let Ok(mut i) = a.try_borrow_mut() { i.moved(&e); });
            let a = at.clone(); dom::on(&w, "pointerup", move |e: PointerEvent| if let Ok(mut i) = a.try_borrow_mut() { i.up(&e, true); });
            let a = at.clone(); dom::on(&w, "pointercancel", move |e: PointerEvent| if let Ok(mut i) = a.try_borrow_mut() { i.up(&e, false); });
            let a = at.clone(); dom::on(&w, "resize", move |_: web_sys::Event| if let Ok(mut i) = a.try_borrow_mut() { i.s.bench.placed = false; i.render(); });
            let a = at.clone(); first(&w, "keydown", move |e: KeyboardEvent| if let Ok(mut i) = a.try_borrow_mut() { if i.key(&e) { e.stop_immediate_propagation(); } });
        }
        Self { at }
    }
    /// Opens, fills again or (None) shuts the sheet.
    pub fn show(&mut self, open: Option<Sheet>, d: Option<&Sheets>, s: &Settings) {
        let Ok(mut i) = self.at.try_borrow_mut() else { return };
        let new = open != i.open;
        if i.s.set != *s { i.s.set = s.clone(); }
        // With no sheet up the world is still wanted under a talk, for what can be traded; but not what a closing sheet leaves.
        i.s.data = if open.is_some() || i.over.is_some() || !new { d.cloned() } else { None };
        i.render_over();
        if new { i.keep_focus(); }
        let first = i.open.is_none();
        i.open = open;
        i.layer.set_hidden(open.is_none());
        if open.is_none() { if new { dom::clear(&i.layer); i.s.confirm.clear(); i.s.menu.hear.clear(); i.s.said.clear(); i.s.bench.placed = false; i.s.chart.placed = false; i.give_back(); } return; }
        if new { i.s.confirm.clear(); i.s.menu.hear.clear(); if first { i.s.pack.tab.clear(); } if open == Some(Sheet::Chart) { i.s.chart.placed = false; } if open == Some(Sheet::Bench) { i.s.bench.placed = false; } }
        i.render();
        if new && i.over.is_none() { i.focus_first(None); }
    }
    /// Talk or a card over everything; None takes it down. May be called as often as you like.
    pub fn over(&mut self, o: Option<&Over>) {
        let Ok(mut i) = self.at.try_borrow_mut() else { return };
        if i.over.as_ref() == o { return; }
        i.keep_focus();
        let calm = i.s.set.calm;
        i.over = o.cloned(); i.whole = calm;
        if o.is_none() && i.open.is_none() { i.s.data = None; }
        i.top.set_hidden(o.is_none());
        // Emptied first, so that the same person's next words are typed from their start.
        dom::clear(&i.top);
        i.render_over();
        i.give_back();
    }
    /// The chart's ground: n×n heights from (x0, z0), `step` metres apart (the shell asks a worker for it once).
    pub fn chart_ground(&mut self, x0: f32, z0: f32, step: f32, n: usize, heights: &[f32]) {
        let Ok(mut i) = self.at.try_borrow_mut() else { return };
        if n < 2 || heights.len() < n * n || !(x0.is_finite() && z0.is_finite() && step > 0.0) { return; }
        let c = &mut i.s.chart;
        c.grounds = vec![chart::Ground { x0, z0, step, n, h: heights[..n * n].to_vec() }]; c.rev = c.rev.wrapping_add(1);
        if i.open == Some(Sheet::Chart) { i.draw_map(); }
    }
    /// Small pictures of parts and boats, as data urls by id ("part:floor", "boat:tug"), as the shell gets them drawn.
    pub fn picture(&mut self, id: &str, url: &str) {
        let Ok(mut i) = self.at.try_borrow_mut() else { return };
        i.s.pics.insert(id.into(), url.into());
        if matches!(i.open, Some(Sheet::Parts | Sheet::Boats)) { i.render(); }
    }
    pub fn saves(&mut self, s: &[SaveCard]) { let Ok(mut i) = self.at.try_borrow_mut() else { return }; if i.s.saves != s { i.s.saves = s.to_vec(); if i.open == Some(Sheet::Saves) { i.render(); } } }
}
/// Hears a key before anything else on the page does.
pub(crate) fn first(w: &web_sys::Window, name: &str, f: impl FnMut(KeyboardEvent) + 'static) {
    let c = wasm_bindgen::closure::Closure::<dyn FnMut(KeyboardEvent)>::new(f);
    let _ = w.add_event_listener_with_callback_and_bool(name, c.into_js_value().unchecked_ref(), true);
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use fas_core::{ids::*, life, progress::{self, GoalView, NodeState}, view::{Chart, PartRow, TreeRow}, village::{MissionView, Offer}};
    /// A world some days in, with a little of everything.
    pub fn sheets() -> Sheets {
        Sheets {
            bag: vec![(Item::Wood, 23), (Item::Scrap, 4), (Item::Fish, 3), (Item::Seed, 2)], store: vec![(Item::Wood, 40), (Item::Pearl, 1)],
            tree: progress::tree().iter().enumerate().map(|(n, node)| TreeRow { node, state: [NodeState::Learned, NodeState::Payable, NodeState::Open, NodeState::Locked][n % 4] }).collect(),
            worn: vec![], parts: PartId::ALL.iter().enumerate().map(|(n, &id)| PartRow { id, locked: (n % 5 == 4).then_some("solar"), can: n as u16 % 3 }).collect(),
            chapters: progress::ChapterView { n: 2, title: "The Shelf".into(), goal: "Bring up a pearl".into(), why: "Because <it> is there & lit".into(), opens: "Pearls".into(), steps: vec![GoalView { label: "Dive".into(), done: 1, of: 3, met: false, reward: String::new() }], closed: 1 },
            missions: (0..3).map(|n| MissionView { id: format!("m{n}"), title: "A lost net".into(), from: "Mara".into(), brief: "Find it".into(), step: "Look east".into(), done: 1, of: 2, reward: "Two pearls".into(), place: Some([400.0, -90.0]), tracked: n == 1, state: n }).collect(),
            species: life::guide().iter().step_by(2).map(|g| g.species).collect(), pages: progress::lore().iter().step_by(3).map(|p| p.id.to_string()).collect(), relics: Relic::ALL.iter().take(2).map(|&r| (r, true)).collect(),
            fleet: VesselId::ALL.iter().enumerate().map(|(n, &v)| (v, (n > 3).then_some("hull"), if n == 0 { 0.6 } else { -1.0 })).collect(),
            chart: Chart { me: [0.0, 0.0], yaw: 0.4, seas: SeaId::ALL.iter().take(4).enumerate().map(|(n, &s)| (s, [n as f32 * 3000.0, 100.0], n < 2, n == 2)).collect(), villages: vec![(7, "Salt Stairs".into(), "lagoon", [300.0, 40.0])], home: [10.0, 5.0], boats: vec![("Skiff".into(), [12.0, 9.0])], waypoint: Some([90.0, 90.0]), missions: vec![("A lost net".into(), [400.0, -90.0])], reach_m: 2400.0, moon: "Waxing half".into(), rumour: "They say the bell rings".into() },
            offers: vec![Offer { give: vec![(Item::Wood, 5)], get: vec![(Item::Pearl, 1)], note: "For the roof".into() }], village: Some(7), flow: Default::default(), charge: 1.0, fresh: 0.5, oil: 20.0, bio: 0.0, anchored: true, next: ("Make <the> knife".into(), "Press {bench} & pick it".into(), vec![(Item::Wood, 2, 1)], "bench"),
            carry: 40, bar: std::array::from_fn(|n| (n == 2).then_some(fas_core::kit::BarSlot { id: PartId::ALL[1], style: 0, paint: 3 })), difficulty: fas_core::input::Difficulty::Hard, at_home: true, arc: progress::arc_words(), make: Default::default(), spells: spells_for_tests(),
        }
    }
    /// Whether every tag opened is shut, in order: `morph` would put anything else in the wrong place.
    pub fn whole(h: &str) -> Result<(), String> {
        let mut up: Vec<String> = vec![]; let mut rest = h;
        while let Some(a) = rest.find('<') {
            let b = rest[a..].find('>').ok_or("a tag never ends")? + a; let t = &rest[a + 1..b]; rest = &rest[b + 1..];
            if let Some(n) = t.strip_prefix('/') { if up.pop().as_deref() != Some(n) { return Err(format!("{n} shut out of turn near {}", &rest.chars().take(80).collect::<String>())); } }
            else { let n = t.split([' ', '/']).next().unwrap_or(""); if t.matches('"').count() % 2 == 1 { return Err(format!("quotes in <{t}>")); } if !t.ends_with('/') && !matches!(n, "input" | "img" | "br") { up.push(n.into()); } }
        }
        if up.is_empty() { Ok(()) } else { Err(format!("left open: {up:?}")) }
    }
    /// (ENCHANT) Some spells known, one ready, two things enchanted, a clue with markup in it.
    fn spells_for_tests() -> fas_core::enchant::SpellSheet {
        use fas_core::enchant::{SPELLS, SpellRow, SpellSheet};
        SpellSheet { rows: SPELLS.iter().enumerate().map(|(n, s)| SpellRow { spell: s, known: n % 3 != 2, can_pay: n % 2 == 0 }).collect(), chosen: SPELLS[0].id.into(), on: vec![(0, "Shovel".into(), vec![(SPELLS[0].id, SPELLS[0].name), (SPELLS[1].id, SPELLS[1].name)]), (1, "Skiff <b>".into(), vec![(SPELLS[7].id, SPELLS[7].name)])], opened: 2, clues: vec!["A chest under the sand of a beach, 240 m to the <north>".into()], now: "The cast key will put Keen on the shovel".into() }
    }
    #[test]
    fn spells_ask_for_the_right_thing() {
        let mut s = State { data: Some(sheets()), ..Default::default() }; let mut o = vec![];
        assert!(spells::act(&mut s, "sp-pick", "swift", &mut o)); assert!(matches!(o.pop(), Some(Out::Ask(Ask::Spell(id))) if id == "swift"));
        assert!(spells::act(&mut s, "sp-lift", "1:swift", &mut o)); assert!(o.is_empty() && s.spells.lift == "1:swift");
        let h = html(&s, Sheet::Spells); whole(&h).unwrap(); assert!(h.contains("sp-lift-yes") && h.contains("Nothing comes back for it") && !h.contains("Skiff <b>"));
        spells::act(&mut s, "sp-lift-no", "", &mut o); assert!(o.is_empty() && s.spells.lift.is_empty());
        spells::act(&mut s, "sp-lift", "1:swift", &mut o); spells::act(&mut s, "sp-lift-yes", "", &mut o); assert!(matches!(o.pop(), Some(Out::Ask(Ask::Lift(1, id))) if id == "swift"));
        assert!(!spells::act(&mut s, "p-drop", "wood:1", &mut o));
        let h = html(&s, Sheet::Spells); for sp in fas_core::enchant::SPELLS { assert!(h.contains(&esc(sp.name)), "{}", sp.name); } assert!(h.contains("Make it ready") && h.contains("Put it away") && h.contains("Its book is not found yet"));
    }
    #[test]
    fn every_sheet_is_whole_markup() {
        let mut s = State { data: Some(sheets()), ..Default::default() };
        s.saves = vec![SaveCard { slot: 3, name: "<b>Bad\"name".into(), sea: "High Seas".into(), day: 4, chapter: 2, renown: 9, hours: 1.5, when: 1.0, picture: "\"><script>".into() }];
        s.chart.pick = chart::marks(&s.data.as_ref().unwrap().chart).into_iter().next();
        s.pack.pick = Some((pack::From::Bag, Item::Seed)); s.parts.pick = Some(PartId::ALL[0]);
        let all = [Sheet::Pause, Sheet::Bench, Sheet::Chart, Sheet::Pack, Sheet::Guide, Sheet::Parts, Sheet::Settings, Sheet::Keys, Sheet::Saves, Sheet::Boats, Sheet::Spells];
        for narrow in [false, true] { for list in [None, Some(true)] { for tab in ["", "gear", "tools", "relics", "trade", "jobs", "life", "pages", "legends", "move", "sound", "read"] { for confirm in ["", "quit", "reset", "keys", "delete:3", "creative:on"] {
            s.narrow = narrow; s.bench.list = list; s.confirm = confirm.into(); s.bench.pick = progress::tree().first().map_or("", |n| n.id).into();
            s.pack.tab = tab.into(); s.guide.tab = tab.into(); s.menu.part = tab.into();
            for o in all { let h = html(&s, o); if let Err(e) = whole(&h) { panic!("{o:?} {tab}: {e}"); } assert!(!h.contains("<script>") && !h.contains("<b>Bad") && !h.contains("NaN"), "{o:?}"); }
        } } } }
        s.data = None; for o in all { whole(&html(&s, o)).unwrap(); }
    }
    #[test]
    fn empty_worlds_have_sheets_too() {
        let mut d = sheets(); d.bag.clear(); d.store.clear(); d.tree.clear(); d.parts.clear(); d.missions.clear(); d.species.clear(); d.pages.clear(); d.relics.clear(); d.fleet.clear(); d.offers.clear(); d.chart.seas.clear(); d.chart.villages.clear(); d.chapters = Default::default(); d.arc.clear(); d.bar = [None; 9]; d.carry = 0; d.charge = f32::NAN;
        let mut s = State { data: Some(d), ..Default::default() };
        for tab in ["", "gear", "tools", "relics", "trade", "jobs", "life", "pages", "legends"] { s.pack.tab = tab.into(); s.guide.tab = tab.into(); for o in [Sheet::Pause, Sheet::Bench, Sheet::Chart, Sheet::Pack, Sheet::Guide, Sheet::Parts, Sheet::Boats] { whole(&html(&s, o)).unwrap(); } }
    }
    #[test]
    fn talk_is_whole_markup() {
        use fas_core::village::{Look, Talk};
        let l = Look { female: true, skin: 3, hair: 4, hair_tint: 2, jacket: [1, 2, 3], trousers: 0, beard: false };
        for a in [vec![], vec![("Yes".to_string(), String::new()), ("No & <never>".into(), "Because".into())]] { for done in [false, true] { for d in [None, Some(&sheets())] { whole(&talk::html(&Over::Talk(Talk { who: "Mara \"Salt\"".into(), trade: "Smoker".into(), look: l, says: "Come <in>, it's wet.".into(), answers: a.clone() }), done, d)).unwrap(); } } }
    }
    #[test]
    fn presses_ask_for_the_right_thing() {
        let mut s = State { data: Some(sheets()), ..Default::default() }; let mut o = vec![];
        assert!(pack::act(&mut s, "p-drop", "wood:23", &mut o)); assert!(matches!(o.pop(), Some(Out::Ask(Ask::DropItem(Item::Wood, 23)))));
        pack::act(&mut s, "p-take", "wood:5", &mut o); assert!(matches!(o.pop(), Some(Out::Ask(Ask::TakeFromStore(Item::Wood, 5)))));
        pack::act(&mut s, "p-trade", "7:0", &mut o); assert!(matches!(o.pop(), Some(Out::Ask(Ask::Trade { village: 7, offer: 0 }))));
        parts::act(&mut s, "t-pick", PartId::ALL[0].id(), &mut o); parts::act(&mut s, "t-put", "8", &mut o); assert!(matches!(o.pop(), Some(Out::Ask(Ask::SetBar(8, Some(b)))) if b.id == PartId::ALL[0]));
        parts::act(&mut s, "t-put", "9", &mut o); assert!(o.is_empty());
        parts::act(&mut s, "t-pick", PartId::ALL[4].id(), &mut o); parts::act(&mut s, "t-put", "1", &mut o); assert!(o.is_empty(), "locked");
        s.parts.pick = None; parts::act(&mut s, "t-put", "2", &mut o); assert!(o.is_empty() && s.parts.pick == Some(PartId::ALL[1]) && s.parts.paint == 3, "a full place shows what it holds");
        parts::act(&mut s, "t-put", "2", &mut o); assert!(matches!(o.pop(), Some(Out::Ask(Ask::SetBar(2, None)))), "and again takes it off");
        guide::act(&mut s, "g-track", "", &mut o); assert!(matches!(o.pop(), Some(Out::Ask(Ask::TrackMission(None)))));
        menu::act(&mut s, "s-set", "fov:100", &mut o); assert!(matches!(o.pop(), Some(Out::Settings(x)) if x.fov == 100.0));
    }
    #[test]
    fn trades_are_shown_once() {
        use fas_core::{items::bill_text, village::{Look, Talk}};
        let d = sheets(); let o = &d.offers[0];
        let t = |say: String| Over::Talk(Talk { who: "Mara".into(), trade: String::new(), look: Look { female: true, skin: 3, hair: 4, hair_tint: 2, jacket: [1, 2, 3], trousers: 0, beard: false }, says: "Well".into(), answers: vec![(say, String::new())] });
        assert!(talk::html(&t("What will you trade?".into()), true, Some(&d)).contains("p-trade:7:0"));
        assert!(!talk::html(&t(format!("{} for {}", bill_text(&o.give), bill_text(&o.get))), true, Some(&d)).contains("p-trade"));
        let mut far = sheets(); far.village = None; assert!(!talk::html(&t("Hello".into()), true, Some(&far)).contains("p-trade"));
    }
}
