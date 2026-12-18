//! Sticks and buttons for fingers, shown once a finger is used and put away when a mouse is. The left of the glass is a
//! stick that stands wherever the thumb lands, pushed past its edge to run; the rest of it looks about, and a tap there
//! does what a click does. By the right thumb, one wide button for the thing most wanted now and small ones round it.
//! Everything is set out in hud.css under `html.touching`. (owner: HUD)
use super::{dom::*, hud::{act_icon, plain}, *};
use fas_core::{ids::{Tool, VesselId}, view::Prompt};
use glam::{Vec2, vec2};
use std::{cell::{Cell, RefCell}, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, PointerEvent};

/// How far the stick's knob goes, CSS pixels; past `RUN` of it one runs.
const REACH: f32 = 56.0;
const RUN: f32 = 1.12;
const DEAD: f32 = 0.14;
/// Radians turned for a pixel dragged, before the player's own setting.
const LOOK: f32 = 0.0052;
/// A press this short and still is a tap; it holds the main button this long, enough to take a shell.
const TAP_MS: f64 = 240.0;
const TAP_PX: f32 = 10.0;

#[derive(Default)]
struct Held { stick: Option<(i32, Vec2)>, walk: Vec2, run: bool, eye: Option<(i32, Vec2, f32, f64)>, look: Vec2, up: bool, down: bool, main: bool, scope: bool, tap_till: f64, placing: bool }
thread_local! { static HELD: RefCell<Held> = RefCell::default(); static ACTIVE: Cell<bool> = const { Cell::new(false) }; }
fn held<R>(f: impl FnOnce(&mut Held) -> R) -> R { HELD.with(|h| f(&mut h.borrow_mut())) }
fn now() -> f64 { web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now()) }
/// A finger is what is being used.
pub(super) fn on_glass() -> bool { ACTIVE.get() }
/// Lets go of everything: a sheet came up with fingers still on the glass.
pub(super) fn let_go() { held(|h| *h = Held { scope: false, placing: h.placing, ..Default::default() }); }

/// The stick's push as a walk: nothing in the middle, then evenly up to 1 at its edge; and whether it is a run.
fn push(d: Vec2) -> (Vec2, bool) {
    let far = d.length() / REACH;
    if !far.is_finite() || far < DEAD { return (Vec2::ZERO, false); }
    let dir = d.normalize_or_zero();
    (vec2(dir.x, -dir.y) * ((far - DEAD) / (1.0 - DEAD)).min(1.0), far > RUN)
}
fn grip(e: &HtmlElement, p: &PointerEvent) { p.prevent_default(); p.stop_propagation(); let _ = e.set_pointer_capture(p.pointer_id()); }
/// Every way a finger can leave.
fn on_leave(e: &HtmlElement, f: impl Fn(&PointerEvent) + 'static) { let f = Rc::new(f); for n in ["pointerup", "pointercancel", "lostpointercapture"] { let f = f.clone(); on(e, n, move |p: PointerEvent| f(&p)); } }
/// A button that does `act` when pressed; work that is held (cutting, digging) goes on for as long as the finger stays.
pub(super) fn press(e: &HtmlElement, act: Rc<Cell<Option<Act>>>, out: Sink) {
    { let (e2, act) = (e.clone(), act.clone()); on(e, "pointerdown", move |p: PointerEvent| if act.get() == Some(Act::Take) { grip(&e2, &p); held(|h| h.main = true); }); }
    on_leave(e, |_| held(|h| h.main = false));
    on_click(e, move || if let Some(a) = act.get().filter(|a| *a != Act::Take) { out.borrow_mut().push(Out::Act(a)); });
}
fn hold(e: &HtmlElement, set: fn(&mut Held, bool)) {
    { let e2 = e.clone(); on(e, "pointerdown", move |p: PointerEvent| { grip(&e2, &p); held(|h| set(h, true)); }); }
    on_leave(e, move |_| held(|h| set(h, false)));
}

/// A button whose sign and word change with what it does.
struct Thumb { show: Show, ic: Html, t: Txt, label: Attr, act: Rc<Cell<Option<Act>>>, no: Cls, why: Txt, work: Var, busy: Cls }
impl Thumb {
    fn new(p: &HtmlElement, class: &str, out: &Sink) -> Self {
        let e = button(p, class, "", "");
        let ic = add(&e, "span", "t-ic"); let w = add(&e, "span", "t-w"); let t = add(&w, "span", "t-t"); let why = add(&w, "span", "t-no"); let l = add(&e, "i", "t-work");
        let act: Rc<Cell<Option<Act>>> = Rc::default();
        press(&e, act.clone(), out.clone());
        Self { show: Show::new(&e), ic: Html::new(&ic), t: Txt::new(&t), label: Attr::new(&e, "aria-label"), act, no: Cls::new(&e, "no"), why: Txt::new(&why), work: Var::new(&l, "--v"), busy: Cls::new(&e, "busy") }
    }
    fn frame(&self, p: Option<&Prompt>) {
        self.show.set(p.is_some());
        let Some(p) = p else { if self.act.take() == Some(Act::Take) { held(|h| h.main = false); } return };
        self.act.set(Some(p.act));
        let t = plain(&p.text);
        self.ic.icon(act_icon(&p.act, t)); self.t.set(t); self.label.set(t); self.no.set(!p.no.is_empty()); self.why.set(&p.no);
        self.busy.set(p.work > 0.01); self.work.num(p.work.clamp(0.0, 1.0), 50.0);
    }
}
pub struct TouchUi {
    main: Thumb, second: Thumb, strike: Show, work: Show, work_ic: Html, rise: Show, rise_ic: Cls, rise_is: Attr, dive: Show, tool: Show, tool_ic: Html, build: Show, build_on: Cls, light: Show, horn: Show, view: Show, scope: Show, zoom: Show, part: Show,
    first: Rc<Cell<u8>>, hand: Rc<Cell<bool>>, stick_x: Var, stick_on: Cls, knob: Var, building: Cls, boat: (String, bool),
}
impl TouchUi {
    pub fn new(root: &web_sys::HtmlElement, out: Sink) -> Self {
        let html: HtmlElement = document().document_element().map_or_else(|| root.clone(), |e| e.unchecked_into());
        let e = add(root, "div", "touch"); no_focus(&e);
        let zone = add(&e, "div", "t-zone"); attr(&zone, "aria-hidden", "true");
        let stick = add(&zone, "div", "t-stick"); let knob = add(&stick, "i", "");
        Self::feel(&zone, &out);

        let top = add(&e, "nav", "t-top"); attr(&top, "aria-label", "Open");
        for (id, name, sheet) in [("node:bench", "Workbench", Sheet::Bench), ("bag", "Bag and gear", Sheet::Pack), ("chart", "Chart", Sheet::Chart), ("journal", "Logbook", Sheet::Guide), ("menu", "Menu", Sheet::Pause)] {
            let b = button(&top, "t-b", &icon(id), name); let o = out.clone();
            on_click(&b, move || { let_go(); o.borrow_mut().push(Out::Open(sheet)); });
        }
        let pad = add(&e, "div", "t-pad");
        let small = |area: &'static str, id: &str, name: &str| { let b = button(&pad, "t-b", &icon(id), name); let _ = b.style().set_property("grid-area", area); b };
        let tap = |b: &HtmlElement, act: Act| { let o = out.clone(); on_click(b, move || o.borrow_mut().push(Out::Act(act))); };
        let main = Thumb::new(&pad, "t-main", &out);
        let second = Thumb::new(&pad, "t-second", &out);
        let strike = button(&pad, "t-main t-strike", &format!("<span class=\"t-ic\">{}</span><span class=\"t-w\"><span class=\"t-t\">Strike</span></span>", icon("tool:spear")), "Strike");
        hold(&strike, |h, on| h.main = on);
        let rise = small("up", "rise", "Up"); hold(&rise, |h, on| h.up = on);
        let dive = small("down", "dive", "Down"); hold(&dive, |h, on| h.down = on);
        let work = small("work", "work", "Work"); hold(&work, |h, on| h.main = on);
        let tool = small("tool", "tool:hand", "Next tool"); tap(&tool, Act::NextTool);
        let light = small("work", "light", "Light"); tap(&light, Act::Light);
        let horn = small("work", "horn", "Horn"); tap(&horn, Act::Horn);
        let view = small("tool", "eyes", "Change the view"); tap(&view, Act::View);
        // The glass is put up by one press and down by the next: a thumb is wanted for looking.
        let scope = small("work", "tool:telescope", "Telescope"); on_click(&scope, || held(|h| h.scope = !h.scope));
        let zoom = add(&pad, "div", "t-zoom"); for (id, name, d) in [("plus", "Closer", 1i8), ("minus", "Wider", -1)] { let b = button(&zoom, "t-b", &icon(id), name); tap(&b, Act::ScopeStep(d)); }
        let build = small("build", "build", "Build");
        let (first, hand) = (Rc::new(Cell::new(0u8)), Rc::new(Cell::new(false)));
        { let (o, first, hand) = (out.clone(), first.clone(), hand.clone()); on_click(&build, move || o.borrow_mut().push(Out::Act(if hand.get() { Act::EmptyHand } else { Act::Bar(first.get()) }))); }
        let part = add(&pad, "div", "t-part");
        for (id, name, act) in [("turn", "Turn", Act::Turn), ("paint", "Paint", Act::Paint(1)), ("style", "Style", Act::Style), ("remove", "Take apart", Act::Remove), ("undo", "Undo", Act::Undo)] { let b = button(&part, "t-b", &icon(id), name); tap(&b, act); }
        { let b = button(&part, "t-b", &icon("more"), "All parts"); let o = out.clone(); on_click(&b, move || { let_go(); o.borrow_mut().push(Out::Open(Sheet::Parts)); }); }

        // A finger brings them up and a mouse puts them away; a phone has them from the start.
        let touching = Rc::new(Cls::new(&html, "touching"));
        let switch = move |on: bool| { if touching.set(on) { ACTIVE.set(on); if !on { let_go(); } } };
        if let Some(w) = web_sys::window() {
            if w.match_media("(hover: none) and (pointer: coarse)").ok().flatten().is_some_and(|m| m.matches()) { switch(true); }
            on(&w, "pointerdown", move |p: PointerEvent| switch(p.pointer_type() != "mouse"));
            on(&w, "blur", |_: web_sys::Event| let_go());
        }
        // No pinch, no long-press menu over the game.
        for n in ["gesturestart", "contextmenu"] { on_active(&html, n, |v: web_sys::Event| v.prevent_default()); }
        Self {
            main, second, strike: Show::new(&strike), work_ic: Html::new(&work), work: Show::new(&work), rise_ic: Cls::new(&rise, "t-jump"), rise_is: Attr::new(&rise, "aria-label"), rise: Show::new(&rise), dive: Show::new(&dive), tool_ic: Html::new(&tool), tool: Show::new(&tool), build_on: Cls::new(&build, "on"), build: Show::new(&build), light: Show::new(&light), horn: Show::new(&horn), view: Show::new(&view), scope: Show::new(&scope), zoom: Show::new(&zoom), part: Show::new(&part),
            first, hand, stick_x: Var::new(&stick, "transform"), stick_on: Cls::new(&stick, "on"), knob: Var::new(&knob, "transform"), building: Cls::new(root, "building"), boat: (String::new(), false),
        }
    }
    /// The glass itself: stick on the left, looking on the rest.
    fn feel(zone: &HtmlElement, out: &Sink) {
        { let z = zone.clone(); on(zone, "pointerdown", move |p: PointerEvent| {
            grip(&z, &p);
            let at = vec2(p.client_x() as f32, p.client_y() as f32);
            let left = at.x < z.client_width() as f32 * 0.45;
            held(|h| if left && h.stick.is_none() { h.stick = Some((p.pointer_id(), at)); h.walk = Vec2::ZERO; } else { h.eye = Some((p.pointer_id(), at, 0.0, now())); });
        }); }
        on(zone, "pointermove", |p: PointerEvent| {
            let at = vec2(p.client_x() as f32, p.client_y() as f32);
            held(|h| {
                if let Some((id, from)) = h.stick.filter(|s| s.0 == p.pointer_id()) {
                    (h.walk, h.run) = push(at - from);
                    // Pushed well past its edge, the stick comes along, so that turning back answers at once.
                    let over = (at - from).length() - REACH * 1.5;
                    if over > 0.0 { h.stick = Some((id, from + (at - from).normalize_or_zero() * over)); }
                } else if let Some((id, was, far, t)) = h.eye.filter(|s| s.0 == p.pointer_id()) {
                    h.look += (at - was) * LOOK;
                    h.eye = Some((id, at, far + (at - was).length(), t));
                }
            });
        });
        let out = out.clone();
        on_leave(zone, move |p| {
            let place = held(|h| {
                if h.stick.is_some_and(|s| s.0 == p.pointer_id()) { h.stick = None; h.walk = Vec2::ZERO; h.run = false; }
                let Some((_, _, far, t)) = h.eye.filter(|s| s.0 == p.pointer_id()) else { return false };
                h.eye = None;
                if p.type_() != "pointerup" || far > TAP_PX || now() - t > TAP_MS { return false; }
                if !h.placing { h.tap_till = now() + TAP_MS; }
                h.placing
            });
            if place { out.borrow_mut().push(Out::Act(Act::Place)); }
        });
    }
    pub fn frame(&mut self, h: &Hud) {
        if !ACTIVE.get() { return; }
        let helm = h.dials.is_some();
        let hand = !helm && h.bar.as_ref().is_some_and(|b| b.at >= 0);
        let attack = h.attack.is_some() && !helm;
        let glass = h.tool == Some(Tool::Telescope) && !helm && !hand;
        let scoped = held(|s| { s.placing = hand; if !glass { s.scope = false; } s.scope });
        if let Some(d) = &h.dials { if self.boat.0 != d.name { self.boat = (d.name.clone(), VesselId::ALL.iter().map(|&v| fas_core::vessel::spec(v)).any(|s| s.name == d.name && (s.flies || s.dives || s.ceiling > 0.0))); } }
        self.strike.set(attack);
        self.main.frame(h.prompts.first().filter(|_| !attack));
        self.second.frame(h.prompts.get(1).filter(|_| !scoped));
        let light = matches!(h.tool, Some(Tool::Torch | Tool::Lamp));
        // With the main button already the work in hand, a second one for it would only be in the way.
        let taking = h.prompts.first().is_some_and(|p| p.act == Act::Take);
        self.work.set(!helm && !hand && !attack && !light && !glass && !taking && h.tool.is_some_and(|t| t != Tool::Hand));
        if let Some(t) = h.tool { let id = t.id(); self.work_ic.set(id, || icon(&format!("tool:{id}"))); self.tool_ic.set(id, || icon(&format!("tool:{id}"))); } else { self.tool_ic.set("hand", || icon("tool:hand")); }
        self.light.set(light && !helm && !hand); self.scope.set(glass); self.zoom.set(scoped);
        // Up and down in water and air; on foot there is only a jump, in the nearer place.
        let floats = if helm { self.boat.1 } else { h.swimming };
        let (up, down) = (!scoped && (!helm || floats), !scoped && floats);
        self.rise.set(up); self.dive.set(down); self.rise_ic.set(!floats); self.rise_is.set(if floats { "Up" } else { "Jump" });
        // A button put away under a finger never hears it leave.
        held(|s| { s.up &= up; s.down &= down; });
        self.tool.set(!helm && !hand && !scoped); self.view.set(helm); self.horn.set(helm);
        self.build.set(h.can_build && !helm && h.bar.is_some() && !scoped); self.build_on.set(hand); self.part.set(hand); self.building.set(hand);
        self.hand.set(hand);
        if let Some(b) = &h.bar { if b.at >= 0 { self.first.set(b.at as u8); } else if b.slots.get(self.first.get() as usize).is_none_or(Option::is_none) { self.first.set(b.slots.iter().position(Option::is_some).unwrap_or(0) as u8); } }
        let (stick, walk, run) = held(|s| (s.stick, s.walk, s.run));
        self.stick_on.set(stick.is_some());
        if let Some((_, at)) = stick {
            self.stick_x.set(&format!("translate3d({:.0}px,{:.0}px,0)", at.x, at.y));
            let k = vec2(walk.x, -walk.y) * REACH * if run { 1.15 } else { 1.0 };
            self.knob.set(&format!("translate3d({:.0}px,{:.0}px,0)", k.x, k.y));
        }
    }
    /// Held state; `look` is radians moved since last read.
    pub fn read(&mut self) -> Touch {
        if !ACTIVE.get() { return Touch::default(); }
        let t = now();
        held(|h| Touch { walk: h.walk, look: std::mem::take(&mut h.look), up: h.up, down: h.down, run: h.run, main: h.main || t < h.tap_till, scope: h.scope })
    }
    pub fn active(&self) -> bool { ACTIVE.get() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_stick_walks_then_runs() {
        assert_eq!(push(vec2(3.0, 3.0)), (Vec2::ZERO, false));
        let (w, run) = push(vec2(0.0, -REACH));
        assert!((w.y - 1.0).abs() < 1e-4 && w.x.abs() < 1e-4 && !run);
        let (w, run) = push(vec2(REACH * 2.0, 0.0));
        assert!((w.x - 1.0).abs() < 1e-4 && run);
        assert_eq!(push(vec2(f32::NAN, 0.0)).0, Vec2::ZERO);
    }
}
