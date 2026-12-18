//! The standing pieces of the HUD: each builds its own elements once and is told the frame.
use super::*;
use fas_core::{items::Item, kit::BarSlot, view::{Blip, Prompt}};
use std::collections::HashMap;
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;

/// A round gauge: a drawing with a line about it that empties.
const DIAL: &str = "<svg class=\"dial\" viewBox=\"0 0 40 40\" aria-hidden=\"true\"><circle class=\"back\" cx=\"20\" cy=\"20\" r=\"17\"/><circle class=\"fill\" cx=\"20\" cy=\"20\" r=\"17\" pathLength=\"100\"/></svg>";
fn unit(v: f32) -> f32 { if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 } }
pub(super) struct Ring { show: Show, fill: Var, tone: Pick, text: Txt, label: Attr, ic: Html }
impl Ring {
    pub fn new(parent: &HtmlElement, class: &str) -> Self {
        let e = add_html(parent, "div", class, DIAL);
        attr(&e, "role", "img");
        let ic = add(&e, "span", "ring-ic");
        let text = add(&e, "span", "ring-t num");
        Self { show: Show::new(&e), fill: Var::new(&e, "--v"), tone: Pick::new(&e), text: Txt::new(&text), label: Attr::new(&e, "aria-label"), ic: Html::new(&ic) }
    }
    pub fn set(&self, name: &str, ic: &str, v: f32, tone: &'static str) {
        let v = unit(v);
        self.show.set(true); self.ic.icon(ic); self.tone.set(tone);
        // Said in tenths, so a screen reader is not read every step of it.
        if self.fill.num(v, 100.0) { self.label.set(&format!("{name} {} in 10", (v * 10.0).ceil() as i32)); }
    }
    pub fn off(&self) { self.show.set(false); }
}

/// The day, its light and weather, and the lives left.
pub(super) struct Now { hand: Var, day: Txt, say: Txt, sky: Html, hearts: HtmlElement, was: Cell<Option<(u8, u8, u8)>> }
impl Now {
    pub fn new(p: &HtmlElement) -> Self {
        let row = add(p, "div", "now");
        // Dawn stands at the left, noon at the top, midnight at the foot; the dot goes round with the sun.
        let dial = add_html(&row, "span", "sun", "<svg viewBox=\"-20 -20 40 40\" aria-hidden=\"true\"><g transform=\"rotate(-198)\"><circle class=\"a-day\" r=\"16\" pathLength=\"100\"/><circle class=\"a-dusk\" r=\"16\" pathLength=\"100\"/><circle class=\"a-night\" r=\"16\" pathLength=\"100\"/><circle class=\"a-dawn\" r=\"16\" pathLength=\"100\"/></g></svg>");
        let hand = add(&dial, "i", "sun-hand");
        let sky = add(&dial, "span", "sun-ic");
        let words = add(&row, "div", "now-w");
        let day = add(&words, "div", "now-day display");
        let say = add(&words, "div", "now-say");
        let hearts = add(&row, "div", "hearts"); attr(&hearts, "role", "img");
        Self { hand: Var::new(&hand, "--turn"), day: Txt::new(&day), say: Txt::new(&say), sky: Html::new(&sky), hearts, was: Cell::new(None) }
    }
    pub fn frame(&self, h: &Hud) {
        self.hand.num((h.at - 0.3) * 360.0, 1.0);
        self.day.fmt(format_args!("Day {}", h.day));
        self.say.fmt(format_args!("{} · {}", h.phase, h.weather));
        self.sky.icon(match (h.weather, h.phase) { ("Storm", _) => "storm", ("Windy", _) => "windy", (_, "Night") => "night", (_, "Dusk" | "Dawn") => "dawn", _ => "day" });
        let now = (h.lives.min(12), h.lives_most.min(12), h.armour);
        let was = self.was.replace(Some(now));
        if was == Some(now) { return; }
        let mut s = String::new();
        for n in 0..now.1.max(now.0) { s.push_str(if n < now.0 { "<i class=\"heart\">" } else { "<i class=\"heart lost\">" }); s.push_str(&icon("lives")); s.push_str("</i>"); }
        if now.2 > 0 { s.push_str(&format!("<b class=\"armour num\">{}{}</b>", icon("armour"), now.2)); }
        set_html(&self.hearts, &s);
        attr(&self.hearts, "aria-label", &format!("{} of {} lives{}", now.0, now.1, if now.2 > 0 { format!(", armour {}", now.2) } else { String::new() }));
        if was.is_some_and(|w| now.0 < w.0) { replay(&self.hearts, "knock"); }
    }
}

/// Folds the goals out and in: every letter is spoken for.
pub(super) const GOAL_KEY: &str = "Comma";
/// Words are being typed somewhere: keys are not ours.
fn typing(e: &KeyboardEvent) -> bool { e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|t| t.matches("input:not([type=range]):not([type=checkbox]):not([type=radio]), textarea, select").unwrap_or(false)) }
/// The one line that says what to do next and why; under it, the goals, folded away until one moves on or it is pressed.
pub(super) struct Goal { el: Show, line: Txt, why: Txt, why_on: Cls, how: HtmlElement, how_on: Show, how_was: String, need: HtmlElement, need_on: Show, need_was: Vec<(Item, u16, u16)>, hint: HtmlElement, hint_on: Show, hint_was: String, press: HtmlElement, mission: Show, m_title: Txt, m_step: Txt, m_n: Txt, list: HtmlElement, open: bool, flip: Rc<Cell<bool>>, shown: Rc<Cell<bool>>, free: Rc<Cell<bool>>, key: Show, is_open: Cls, said: Attr, was: Vec<GoalView>, hold: f32, fresh: f32, seen: bool }
impl Goal {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "goal");
        let b = button(&e, "goal-b", "", "");
        add_html(&b, "span", "goal-ic", &icon("goal"));
        let w = add(&b, "span", "goal-w");
        let line = add(&w, "span", "goal-line");
        let how = add(&w, "span", "goal-how");
        let need = add(&w, "span", "goal-need num");
        let why = add(&w, "span", "goal-why");
        let hint = add(&w, "span", "goal-hint"); attr(&hint, "role", "status");
        let key = add_text(&b, "kbd", "key goal-key", &key_name(GOAL_KEY)); attr(&key, "aria-hidden", "true");
        attr(&b, "aria-keyshortcuts", ",");
        add_html(&b, "span", "goal-more", "<svg class=\"ic\" viewBox=\"-11 -11 22 22\" aria-hidden=\"true\"><path d=\"M-6-3L0 3L6-3\"/></svg>");
        let list = add(&e, "ul", "goals");
        let m = add(&e, "div", "mission");
        add_html(&m, "span", "goal-ic", &icon("mission"));
        let mw = add(&m, "span", "goal-w");
        let (m_title, m_step, m_n) = (add(&mw, "span", "mission-t"), add(&mw, "span", "mission-s"), add(&m, "span", "mission-n num"));
        let (flip, shown, free) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(true)), Rc::new(Cell::new(true)));
        { let f = flip.clone(); on_click(&b, move || f.set(!f.get())); }
        // Its own listener: the key is not among `settings::KEYS`, and gives way if the player binds it to something.
        if let Some(w) = web_sys::window() {
            let (f, shown, free) = (flip.clone(), shown.clone(), free.clone());
            on_active(&w, "keydown", move |e: KeyboardEvent| {
                if e.code() != GOAL_KEY || !shown.get() || !free.get() || e.default_prevented() || e.ctrl_key() || e.meta_key() || e.alt_key() || typing(&e) { return; }
                e.prevent_default();
                if !e.repeat() { f.set(!f.get()); }
            });
        }
        Self { how_on: Show::new(&how), how, how_was: String::new(), need_on: Show::new(&need), need, need_was: vec![], hint_on: Show::new(&hint), hint, hint_was: String::new(), press: b.clone(), el: Show::new(&e), line: Txt::new(&line), why: Txt::new(&why), why_on: Cls::new(&e, "whys"), mission: Show::new(&m), m_title: Txt::new(&m_title), m_step: Txt::new(&m_step), m_n: Txt::new(&m_n), list, open: false, flip, shown, free, key: Show::new(&key), is_open: Cls::new(&e, "open"), said: Attr::new(&b, "aria-expanded"), was: vec![], hold: 0.0, fresh: 0.0, seen: false }
    }
    pub fn open(&mut self, on: bool) { self.open = on; self.hold = 0.0; }
    /// Whether the readouts are up: the key is only theirs then.
    pub fn shown(&self, on: bool) { self.shown.set(on); if !on { self.flip.set(false); } }
    pub fn frame(&mut self, h: &Hud, s: &Settings, fresh: bool, dt: f32) {
        if fresh { self.free.set(!s.keys.values().any(|k| k == GOAL_KEY)); }
        self.key.set(s.hints && self.free.get() && !h.goals.is_empty());
        // Pressed while a step's tick holds it open, it shuts.
        if self.flip.take() { let on = !self.is_open.get(); self.open(on); }
        self.el.set(!h.line.is_empty() || h.mission.is_some() || !h.goals.is_empty());
        // The next thing slides in; how it is done stands under it always, and why for a while or when asked.
        if self.line.set(&h.line) { self.fresh = 14.0; if self.seen { replay(&self.press, "next"); } }
        self.why.set(&h.why);
        self.fresh = (self.fresh - dt).max(0.0);
        self.why_on.set(!h.why.is_empty() && (self.fresh > 0.0 || self.open || h.how.is_empty() && s.hints));
        if fresh || self.how_was != h.how { self.how_was.clone_from(&h.how); set_html(&self.how, &keyed_html(s, &h.how)); self.how_on.set(!h.how.is_empty()); }
        if fresh || self.hint_was != h.hint { self.hint_was.clone_from(&h.hint); set_html(&self.hint, &format!("{}<span>{}</span>", icon("info"), keyed_html(s, &h.hint))); if self.hint_on.set(!h.hint.is_empty()) && !h.hint.is_empty() { replay(&self.hint, "drop-in"); } }
        if self.need_was != h.need {
            self.need_was.clone_from(&h.need);
            let t: String = h.need.iter().map(|&(i, need, have)| format!("<span class=\"{}\">{}{} <b>{}</b> of {need}</span>", if have >= need { "met" } else { "short" }, icon(&format!("item:{}", i.id())), if need == 1 { i.name() } else { i.plural() }, have.min(999))).collect();
            set_html(&self.need, &t); self.need_on.set(!h.need.is_empty());
        }
        if self.was != h.goals {
            // A step done opens the list for a moment, to be seen ticked.
            let moved = self.seen && self.was.len() == h.goals.len() && self.was.iter().zip(&h.goals).any(|(a, b)| a.label == b.label && (b.done > a.done || b.met && !a.met));
            if moved { self.hold = 5.0; replay(&self.el.el, "ticked"); }
            self.seen = true;
            let mut t = String::new();
            for g in &h.goals {
                let n = if g.of > 1 && !g.met { format!("<b class=\"num\">{}/{}</b>", g.done.min(g.of), g.of) } else { String::new() };
                let r = if g.reward.is_empty() || g.met { String::new() } else { format!("<em>{}</em>", esc(&g.reward)) };
                t.push_str(&format!("<li{}><span class=\"tick\">{}</span><span class=\"goal-l\">{}{r}</span>{n}</li>", if g.met { " class=\"met\"" } else { "" }, if g.met { icon("check") } else { String::new() }, esc(&g.label)));
            }
            set_html(&self.list, &t);
            self.was.clone_from(&h.goals);
        }
        self.hold = (self.hold - dt).max(0.0);
        let on = (self.open || self.hold > 0.0) && !h.goals.is_empty();
        self.is_open.set(on); self.said.set(if on { "true" } else { "false" });
        self.mission.set(h.mission.is_some());
        if let Some((t, step, n)) = &h.mission { self.m_title.set(t); self.m_step.set(step); self.m_n.set(n); }
    }
}

/// Top right: what is carried, Renown, and at home what the base makes and needs.
pub(super) struct Purse { bag: Txt, bag_tone: Pick, bag_el: HtmlElement, was: Cell<u32>, renown: Txt, ren_el: Show, flows: Show, rows: Vec<(Show, Txt, Pick)> }
impl Purse {
    pub fn new(p: &HtmlElement) -> Self {
        let chip = |to: &HtmlElement, id: &str, name: &str| { let c = add_html(to, "span", "chip num", &icon(id)); add_text(&c, "span", "sr", name); let t = add(&c, "span", ""); (c, t) };
        let row = add(p, "div", "purse");
        let ((r, rt), (b, bt)) = (chip(&row, "renown", "Renown "), chip(&row, "bag", "Bag "));
        let f = add(p, "div", "purse flows");
        let rows = [("power", "Power made and needed "), ("water", "Water made and needed "), ("food", "Food made and needed ")].iter().map(|(id, name)| { let (c, t) = chip(&f, id, name); (Show::new(&c), Txt::new(&t), Pick::new(&c)) }).collect();
        Self { bag: Txt::new(&bt), bag_tone: Pick::new(&b), bag_el: b, was: Cell::new(u32::MAX), renown: Txt::new(&rt), ren_el: Show::new(&r), flows: Show::new(&f), rows }
    }
    pub fn frame(&self, h: &Hud) {
        let (n, of) = h.bag;
        self.bag.fmt(format_args!("{n}/{of}"));
        self.bag_tone.set(if of > 0 && n >= of { "is-bad" } else { "" });
        let was = self.was.replace(n);
        if was != u32::MAX && n > was { replay(&self.bag_el, "bump"); }
        self.ren_el.set(h.renown > 0); self.renown.fmt(format_args!("{}", h.renown));
        let home = h.at_home && h.dials.is_none();
        let mut any = false;
        for ((show, t, tone), (make, need)) in self.rows.iter().zip([h.power, h.water, h.food]) {
            let on = home && (make > 0.05 || need > 0.05);
            any |= on; show.set(on);
            if on { let (a, b) = (tenths(make), tenths(need)); t.fmt(format_args!("{a}/{b}")); tone.set(if make + 0.05 < need { "is-bad" } else { "is-good" }); }
        }
        self.flows.set(any);
    }
}
/// Whole numbers when they are, else one place.
fn tenths(v: f32) -> f32 { if !v.is_finite() { 0.0 } else if v.abs() >= 10.0 { v.round() } else { (v * 10.0).round() / 10.0 } }

/// The ribbon: the way faced, and what lies which way.
pub(super) struct Compass { strip: Var, said: Attr, blips: Vec<BlipUi>, rail: HtmlElement, name: Txt, name_on: Cls }
struct BlipUi { show: Show, at: Var, out: Cls, strong: Cls, ic: Html }
const WAYS: [&str; 8] = ["north", "north east", "east", "south east", "south", "south west", "west", "north west"];
impl Compass {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "compass"); attr(&e, "role", "img");
        let band = add(&e, "div", "band");
        let strip = add(&band, "div", "strip");
        // Two turns of it, from a half turn before north, so that it never runs out at an edge.
        let mut t = String::new();
        for k in -12..=36 {
            let (d, deg) = (k * 15, (k * 15 + 360) % 360);
            if deg % 45 == 0 { t.push_str(&format!("<b{} style=\"--a:{d}\">{}</b>", if deg % 90 == 0 { " class=\"main\"" } else { "" }, ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][(deg / 45) as usize])); } else { t.push_str(&format!("<i style=\"--a:{d}\"></i>")); }
        }
        set_html(&strip, &t);
        add(&e, "i", "needle");
        let rail = add(&e, "div", "rail");
        let name = add(p, "div", "where num");
        Self { strip: Var::new(&strip, "--h"), said: Attr::new(&e, "aria-label"), blips: vec![], rail, name: Txt::new(&name), name_on: Cls::new(&name, "on") }
    }
    pub fn frame(&mut self, h: &Hud) {
        // A yaw of 0 looks east and turns toward the south.
        let deg = (if h.yaw.is_finite() { h.yaw.to_degrees() } else { 0.0 } + 90.0).rem_euclid(360.0);
        self.strip.num(deg, 5.0);
        let way = WAYS[((deg / 45.0).round() as usize) % 8];
        self.said.set(way);
        while self.blips.len() < h.blips.len().min(16) {
            let b = add(&self.rail, "span", "blip");
            self.blips.push(BlipUi { at: Var::new(&b, "--a"), out: Cls::new(&b, "out"), strong: Cls::new(&b, "strong"), ic: Html::new(&b), show: Show::new(&b) });
        }
        let mut best: Option<(&Blip, f32)> = None;
        for (n, v) in self.blips.iter().enumerate() {
            let Some(b) = h.blips.get(n) else { v.show.set(false); continue };
            let a = if b.angle.is_finite() { b.angle.to_degrees() } else { 0.0 };
            v.show.set(true); v.ic.icon(b.icon); v.at.num(a, 5.0); v.out.set(a.abs() > 50.0); v.strong.set(b.strong);
            let off = a.abs() - if b.strong { 2.0 } else { 0.0 };
            if a.abs() < 9.0 && best.is_none_or(|w| off < w.1) { best = Some((b, off)); }
        }
        self.name_on.set(best.is_some());
        if let Some((b, _)) = best { if b.far.is_finite() { self.name.fmt(format_args!("{} · {}", b.label, metres(b.far))); } else { self.name.set(&b.label); } }
    }
}

/// What a legend asks, while it is near.
pub(super) struct Myth { show: Show, t: Txt, v: Var }
impl Myth {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "myth"); attr(&e, "role", "status");
        add_html(&e, "span", "myth-ic", &icon("myth"));
        let t = add(&e, "span", "myth-t"); let b = add(&e, "i", "line"); add(&b, "i", "");
        Self { show: Show::new(&e), t: Txt::new(&t), v: Var::new(&b, "--v") }
    }
    pub fn frame(&self, h: &Hud) {
        self.show.set(h.myth.as_ref().is_some_and(|m| !m.0.is_empty()));
        if let Some((t, v)) = &h.myth { self.t.set(t); self.v.num(unit(*v), 100.0); }
    }
}

/// The mark in the middle: it changes with what is under it, fills as work is done, and gives way to a shark's ring.
pub(super) struct Aim { el: HtmlElement, show: Show, kind: Pick, work: Var, busy: Cls, bite: Show, ring: Var, inner: Var, wide: Var, hit: Cls }
impl Aim {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add_html(p, "div", "aim", &format!("<i class=\"aim-dot\"></i><svg class=\"aim-no\" viewBox=\"-11 -11 22 22\"><path d=\"M-5-5L5 5M5-5L-5 5\"/></svg><svg class=\"aim-box\" viewBox=\"-20 -20 40 40\"><path d=\"M-14-8V-14H-8M8-14H14V-8M14 8V14H8M-8 14H-14V8\"/></svg><svg class=\"aim-ring\" viewBox=\"-20 -20 40 40\"><circle r=\"11\"/></svg><span class=\"aim-work\">{DIAL}</span>"));
        attr(&e, "aria-hidden", "true");
        let b = add_html(p, "div", "bite", "<svg viewBox=\"-60 -60 120 120\" aria-hidden=\"true\"><circle class=\"bite-band\"/><circle class=\"bite-in\" r=\"50\"/></svg><b class=\"display\">Strike</b>");
        attr(&b, "role", "alert");
        Self { show: Show::new(&e), kind: Pick::new(&e), work: Var::new(&e, "--v"), busy: Cls::new(&e, "busy"), bite: Show::new(&b), ring: Var::new(&b, "--ring"), inner: Var::new(&b, "--r"), wide: Var::new(&b, "--w"), hit: Cls::new(&b, "hit"), el: e }
    }
    pub fn deny(&self) { replay(&self.el, "shake"); }
    pub fn pop(&self) { replay(&self.el, "pop"); }
    pub fn frame(&self, h: &Hud, scoped: bool) {
        let p = h.prompts.first();
        self.show.set(h.dials.is_none() && !scoped && h.attack.is_none());
        let hand = h.bar.as_ref().filter(|b| b.at >= 0);
        self.kind.set(match (hand, p) {
            (Some(b), _) if !b.refusal.is_empty() => "k-bad",
            (Some(_), Some(p)) if p.act == Act::Place => if p.no.is_empty() { "k-place" } else { "k-bad" },
            (Some(_), _) => "k-build",
            (_, Some(p)) if matches!(p.act, Act::Use | Act::Take | Act::Upgrade) => if p.no.is_empty() { "k-use" } else { "k-no" },
            // (COMBAT) A bow or a crossbow in hand: the mark is up, and its ring fills as it is drawn or wound.
            _ if h.aim.is_some() => "k-use",
            _ => "",
        });
        let w = unit(p.map_or(0.0, |p| p.work).max(h.work).max(h.aim.unwrap_or(0.0)));
        self.busy.set(w > 0.01); self.work.num(w, 100.0);
        self.bite.set(h.attack.is_some());
        if let Some((ring, a, b)) = h.attack {
            let (ring, lo, hi) = (unit(ring), unit(a.min(b)), unit(a.max(b)));
            self.ring.num(ring, 200.0); self.inner.num((lo + hi) * 25.0, 10.0); self.wide.num((hi - lo).max(0.04) * 50.0, 10.0);
            self.hit.set(ring >= lo && ring <= hi);
        }
    }
}

/// A thing that can be done now: its key, what it does, and why not.
pub(super) struct PromptRow { show: Show, key: Html, t: Txt, no: Txt, off: Cls, act: Rc<Cell<Option<Act>>>, was: Option<(Option<&'static str>, bool)> }
impl PromptRow {
    /// The first two are on the thumb's own buttons when a finger is used (touch.rs), so `thumbed` ones hide here then.
    pub fn new(p: &HtmlElement, n: usize, out: &Sink) -> Self {
        let e = button(p, if n < 2 { "prompt thumbed" } else { "prompt" }, "", "");
        let key = add(&e, "span", "key"); let w = add(&e, "span", "prompt-w"); let t = add(&w, "span", "prompt-t"); let no = add(&w, "span", "prompt-no");
        let act: Rc<Cell<Option<Act>>> = Rc::default();
        touch::press(&e, act.clone(), out.clone());
        Self { show: Show::new(&e), key: Html::new(&key), t: Txt::new(&t), no: Txt::new(&no), off: Cls::new(&e, "no"), act, was: None }
    }
    pub fn frame(&mut self, p: Option<&Prompt>, s: &Settings, fresh: bool) {
        self.show.set(p.is_some());
        let Some(p) = p else { self.act.set(None); return };
        self.act.set(Some(p.act));
        let k = (key_for(&p.act), p.text.ends_with("(hold)"));
        if fresh || self.was != Some(k) {
            self.was = Some(k);
            match k {
                (Some(id), _) => { let n = key_of(s, id); self.key.set(&n, || esc(&n)); }
                (None, held) => { self.key.set(if held { "*hold" } else { "*click" }, || format!("{}{}", icon("mouse"), if held { "Hold" } else { "<span class=\"sr\">Click</span>" })); }
            }
        }
        self.t.set(plain(&p.text)); self.no.set(&p.no); self.off.set(!p.no.is_empty());
    }
}

/// Breath, hunger, warmth, and whatever else is running down.
pub(super) struct Vitals { breath: Ring, fed: Ring, warm: Ring, meters: Vec<Ring>, deep: Show, deep_t: Txt, layer: Txt }
impl Vitals {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "vitals"); attr(&e, "role", "group"); attr(&e, "aria-label", "Body");
        let breath = Ring::new(&e, "ring big");
        let d = add(&e, "div", "deep"); let t = add(&d, "b", "display num"); let l = add(&d, "span", "");
        let fed = Ring::new(&e, "ring"); let warm = Ring::new(&e, "ring");
        Self { breath, fed, warm, meters: (0..4).map(|_| Ring::new(&e, "ring")).collect(), deep: Show::new(&d), deep_t: Txt::new(&t), layer: Txt::new(&l) }
    }
    pub fn frame(&self, h: &Hud) {
        match h.breath {
            Some((left, of)) if of > 0.0 && left.is_finite() => { self.breath.set("Breath", "breath", left / of, if left < 7.0 || left / of < 0.25 { "is-bad" } else { "is-cold" }); self.breath.text.fmt(format_args!("{}", left.max(0.0).ceil() as u32)); }
            _ => self.breath.off(),
        }
        let deep = h.depth.filter(|d| d.is_finite() && *d >= 0.5 && h.dials.is_none());
        self.deep.set(deep.is_some());
        if let Some(d) = deep { self.deep_t.fmt(format_args!("{d:.0} m")); self.layer.set(h.layer); }
        if h.fed < 45.0 { self.fed.set("Fed", "fed", h.fed / 100.0, if h.fed < 20.0 { "is-bad" } else { "" }); } else { self.fed.off(); }
        match h.warmth { Some(w) if w < 0.8 => self.warm.set("Warmth", "cold", w, if w < 0.35 { "is-bad" } else { "is-cold" }), _ => self.warm.off() }
        let mut left = self.meters.iter();
        // Warmth has its own ring above.
        for m in h.meters.iter().filter(|m| !matches!(m.id, "warmth" | "breath" | "fed")) {
            let Some(r) = left.next() else { break };
            r.set(m.label, if has_icon(m.id) { m.id } else { "more" }, m.value, match m.tone { Tone::Bad => "is-bad", Tone::Good => "is-good", _ => "" });
        }
        for r in left { r.off(); }
    }
}

type Slots = Vec<Option<(BarSlot, u16, bool)>>;
/// Nine parts to hand; when one is held, what it is, what it costs, which way it faces and why it will not go there.
pub(super) struct BarUi { tip: Show, show: Show, idle: Cls, slots: Vec<SlotUi>, hand: Hand, tool: Show, tool_ic: Html, tool_key: Txt, tool_name: Attr, pics: HashMap<String, String>, was: Slots }
struct SlotUi { el: HtmlElement, on: Cls, pic: Html, n: Txt, few: Cls, locked: Cls, empty: Cls, paint: Var, painted: Cls, label: Attr, pressed: Attr }
struct Hand { show: Show, label: Txt, turn: Var, paint: Txt, swatch: Var, why: Txt, refused: Show, cost: HtmlElement, was: Vec<(Item, u16, u16)>, keys: Show, made: bool }
impl BarUi {
    pub fn new(p: &HtmlElement, out: &Sink) -> Self {
        let e = add(p, "div", "build");
        let hand = Hand::new(&e);
        let line = add(&e, "div", "bar-row");
        let tool = add(&line, "div", "tool"); attr(&tool, "role", "img"); let tool_ic = add(&tool, "span", ""); let tool_key = add(&tool, "span", "key");
        let bar = add(&line, "div", "bar"); attr(&bar, "role", "toolbar"); attr(&bar, "aria-label", "Parts to hand");
        let slots = (0..9u8).map(|n| {
            let b = button(&bar, "slot", "", "");
            add_text(&b, "span", "slot-k num", &format!("{}", n + 1));
            let pic = add(&b, "span", "slot-pic"); let c = add(&b, "span", "slot-n num");
            add_html(&b, "span", "slot-lock", &icon("lock"));
            let o = out.clone(); on_click(&b, move || o.borrow_mut().push(Out::Act(Act::Bar(n))));
            SlotUi { on: Cls::new(&b, "on"), pic: Html::new(&pic), n: Txt::new(&c), few: Cls::new(&b, "few"), locked: Cls::new(&b, "locked"), empty: Cls::new(&b, "empty"), paint: Var::new(&b, "--paint"), painted: Cls::new(&b, "painted"), label: Attr::new(&b, "aria-label"), pressed: Attr::new(&b, "aria-pressed"), el: b }
        }).collect();
        // (UX) With nothing in hand, what the row of pictures is and how one is taken.
        let tip = add(&e, "div", "hand-keys bar-tip");
        Self { tip: Show::new(&tip), show: Show::new(&e), idle: Cls::new(&e, "idle"), slots, hand, tool_ic: Html::new(&tool_ic), tool_key: Txt::new(&tool_key), tool_name: Attr::new(&tool, "aria-label"), tool: Show::new(&tool), pics: HashMap::new(), was: vec![] }
    }
    pub fn picture(&mut self, id: &str, url: &str) { if url.starts_with("data:image/") || url.starts_with("blob:") { self.pics.insert(id.into(), url.into()); self.was.clear(); } }
    pub fn frame(&mut self, h: &Hud, s: &Settings, fresh: bool) {
        let bar = h.bar.as_ref().filter(|_| h.can_build && h.dials.is_none());
        self.show.set(bar.is_some());
        if fresh { self.tool_key.set(&key_of(s, "tool")); self.hand.keys(s); set_html(&self.tip.el, &format!("<span>{}Take a part to build with</span><span>{}Every part</span>", key_cap(s, "digits"), key_cap(s, "parts"))); }
        let Some(b) = bar else { return };
        self.tip.set(s.hints && b.at < 0 && b.slots.iter().any(|v| v.is_some()));
        self.tool.set(h.tool.is_some());
        if let Some(t) = h.tool { if self.tool_ic.set(t.id(), || icon(&format!("tool:{}", t.id()))) { self.tool_name.set(&format!("In hand: {}", t.id())); } }
        self.idle.set(b.at < 0);
        if self.was != b.slots { self.fill(b); }
        for (n, u) in self.slots.iter().enumerate() {
            let on = b.at == n as i8;
            if u.on.set(on) && on { replay(&u.el, "pick"); }
            u.pressed.set(if on { "true" } else { "false" });
        }
        self.hand.frame(b, s, h.prompts.first().map_or("", |p| p.no.as_str()));
    }
    fn fill(&mut self, b: &fas_core::view::BarView) {
        for (n, u) in self.slots.iter().enumerate() {
            let v = b.slots.get(n).copied().flatten();
            u.empty.set(v.is_none());
            let Some((slot, can, open)) = v else { u.pic.set("", String::new); u.n.set(""); u.label.set(&format!("{}: empty", n + 1)); u.locked.set(false); u.few.set(false); u.painted.set(false); continue };
            let id = format!("part:{}", slot.id.id());
            let pic = self.pics.get(&id);
            u.pic.set(&format!("{id}{}", pic.map_or(0, |p| p.len())), || pic.map_or_else(|| icon(&id), |p| format!("<img alt=\"\" src=\"{}\">", esc(p))));
            // Past ninety-nine it is as good as no end of them, and not worth a number.
            if can > 99 || !open { u.n.set(""); } else { u.n.fmt(format_args!("{can}")); }
            u.few.set(open && can == 0); u.locked.set(!open);
            let c = PAINTS.get(slot.paint as usize).and_then(|p| p.1);
            u.painted.set(c.is_some());
            if let Some(c) = c { u.paint.set(&rgb(c)); }
            attr(&u.el, "title", fas_core::kit::spec(slot.id).label);
            u.label.set(&format!("{}: {}{}", n + 1, fas_core::kit::spec(slot.id).label, if !open { ", locked".into() } else if can > 99 { String::new() } else { format!(", {can} can be made") }));
        }
        self.was.clone_from(&b.slots);
    }
}
impl Hand {
    fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "hand");
        let refused = add_html(&e, "div", "refusal", &icon("warn")); attr(&refused, "role", "status"); let why = add(&refused, "span", "");
        let row = add(&e, "div", "hand-row");
        let turn = add_html(&row, "span", "hand-turn", &icon("rise"));
        let label = add(&row, "span", "hand-t display");
        let sw = add(&row, "span", "hand-paint"); let swatch = add(&sw, "i", ""); let paint = add(&sw, "span", "");
        let cost = add(&row, "span", "cost num");
        let keys = add(&e, "div", "hand-keys");
        Self { show: Show::new(&e), label: Txt::new(&label), turn: Var::new(&turn, "--turn"), paint: Txt::new(&paint), swatch: Var::new(&swatch, "background-color"), why: Txt::new(&why), refused: Show::new(&refused), cost, was: vec![], keys: Show::new(&keys), made: false }
    }
    fn keys(&mut self, s: &Settings) {
        self.made = true;
        let t: String = [("turn", "Turn"), ("paint", "Paint"), ("style", "Style"), ("remove", "Take apart"), ("empty", "Put away")].iter().map(|(id, w)| format!("<span><span class=\"key\">{}</span>{w}</span>", esc(&key_of(s, id)))).collect();
        set_html(&self.keys.el, &t);
    }
    fn frame(&mut self, b: &fas_core::view::BarView, s: &Settings, said: &str) {
        let held = usize::try_from(b.at).ok().and_then(|n| b.slots.get(n).copied().flatten());
        self.show.set(held.is_some());
        let Some((slot, _, open)) = held else { return };
        self.label.set(b.label.trim_end_matches(" · ")); self.turn.num(b.turn as f32 * 90.0, 1.0);
        let (name, c) = PAINTS.get(slot.paint as usize).copied().unwrap_or(PAINTS[0]);
        if self.paint.set(name) { self.swatch.set(&c.map_or("transparent".into(), rgb)); }
        let locked; let no = if open { b.refusal } else { locked = fas_core::progress::node(fas_core::kit::spec(slot.id).plan).map_or_else(|| "Make its plan at the workbench first".to_string(), |n| format!("Make {} at the workbench first", n.name)); locked.as_str() };
        // Not twice: the prompt by the mark says it too.
        self.refused.set(!no.is_empty() && no != said);
        if !no.is_empty() { self.why.set(no); }
        if self.was != b.cost {
            let mut t = String::new();
            for &(i, need, have) in &b.cost { t.push_str(&format!("<span{}>{}<b>{}</b>/{need}<span class=\"sr\"> {}</span></span>", if have < need { " class=\"short\"" } else { "" }, icon(&format!("item:{}", i.id())), have.min(999), i.name())); }
            set_html(&self.cost, &t); self.was.clone_from(&b.cost);
        }
        self.keys.set(s.hints && self.made);
    }
}
fn rgb(c: [f32; 3]) -> String { let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8; format!("rgb({} {} {})", b(c[0]), b(c[1]), b(c[2])) }

/// What the helm shows: way on, heading, what is in the tank and how far it goes, height or depth.
pub(super) struct Helm { show: Show, name: Txt, engine: Txt, knots: Txt, head: Txt, point: Txt, fuel: Show, fuel_v: Var, fuel_t: Txt, fuel_tone: Pick, deep: Show, deep_t: Txt, deep_w: Txt, hull: Show, hull_v: Var }
impl Helm {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "helm"); attr(&e, "role", "group"); attr(&e, "aria-label", "Helm");
        let a = add(&e, "div", "helm-c helm-name"); let name = add(&a, "b", ""); let engine = add(&a, "span", "");
        let k = add(&e, "div", "helm-c helm-kn"); let knots = add(&k, "b", "display num"); add_text(&k, "span", "", "knots");
        let d = add(&e, "div", "helm-c"); let head = add(&d, "b", "display num"); let point = add(&d, "span", "");
        let v = add(&e, "div", "helm-c"); let deep_t = add(&v, "b", "display num"); let deep_w = add(&v, "span", "");
        let f = add(&e, "div", "helm-c helm-fuel"); let fuel_t = add(&f, "b", "num"); let fl = add(&f, "i", "line"); add(&fl, "i", ""); add_text(&f, "span", "", "in the tank");
        let u = add(&e, "div", "helm-c helm-fuel is-bad"); add_text(&u, "b", "", "Hull"); let ul = add(&u, "i", "line"); add(&ul, "i", ""); add_text(&u, "span", "", "holed");
        Self { name: Txt::new(&name), engine: Txt::new(&engine), knots: Txt::new(&knots), head: Txt::new(&head), point: Txt::new(&point), fuel_v: Var::new(&fl, "--v"), fuel_t: Txt::new(&fuel_t), fuel_tone: Pick::new(&f), fuel: Show::new(&f), deep_t: Txt::new(&deep_t), deep_w: Txt::new(&deep_w), deep: Show::new(&v), hull_v: Var::new(&ul, "--v"), hull: Show::new(&u), show: Show::new(&e) }
    }
    pub fn frame(&self, h: &Hud) {
        self.show.set(h.dials.is_some());
        let Some(d) = &h.dials else { return };
        self.name.set(&d.name); self.engine.set(&d.engine);
        self.knots.fmt(format_args!("{:.0}", if d.knots.is_finite() { d.knots.abs() } else { 0.0 }));
        self.head.fmt(format_args!("{:03}°", d.heading % 360)); self.point.set(d.point);
        // Under sail there is no tank, and the range has no end.
        self.fuel.set(d.range_m.is_finite() && d.fuel.is_finite() && (d.range_m > 0.0 || d.fuel < 0.999));
        self.fuel_v.num(unit(d.fuel), 100.0); self.fuel_tone.set(if d.fuel < 0.2 { "is-bad" } else { "" });
        if d.range_m > 0.0 && d.range_m.is_finite() { self.fuel_t.set(&metres(d.range_m)); } else { self.fuel_t.fmt(format_args!("{:.0}%", unit(d.fuel) * 100.0)); }
        let (v, w) = if d.depth > 0.5 { (d.depth, "deep") } else { (d.altitude, "up") };
        self.deep.set(v > 0.5 && v.is_finite());
        if v > 0.5 { self.deep_t.set(&metres(v)); self.deep_w.set(w); }
        // 0 is a helm that does not say: a hull with nothing left would be under the water.
        self.hull.set(d.hull > 0.0 && d.hull < 0.85); self.hull_v.num(unit(d.hull), 50.0);
    }
}

/// The telescope's round of view.
pub(super) struct Scope { show: Show, open: Var, t: Txt, power: Txt }
impl Scope {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "scope"); add(&e, "div", "scope-hole");
        let w = add(&e, "div", "scope-w"); let power = add(&w, "span", "scope-p num"); let t = add(&w, "span", "scope-t display"); attr(&t, "role", "status");
        Self { show: Show::new(&e), open: Var::new(&e, "opacity"), t: Txt::new(&t), power: Txt::new(&power) }
    }
    pub fn frame(&self, h: &Hud) {
        self.show.set(h.scope.is_some());
        if let Some((t, power, open)) = &h.scope { self.t.set(t); self.power.fmt(format_args!("×{power:.0}")); self.open.num(unit(*open), 50.0); }
    }
}

/// The edges of the view: red for a blow, blue for the cold, dark as breath runs out.
pub(super) struct Cues { hurt: Var, cold: Var, air: Var, now: f32, lives: u8 }
impl Cues {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "cues"); attr(&e, "aria-hidden", "true");
        let v = |c: &str| { let v = Var::new(&add(&e, "i", c), "opacity"); v.num(0.0, 50.0); v };
        Self { cold: v("cue-cold"), air: v("cue-air"), hurt: v("cue-hurt"), now: 0.0, lives: 0 }
    }
    pub fn hurt(&mut self) { self.now = 1.0; }
    pub fn frame(&mut self, h: &Hud, dt: f32) {
        if h.lives < self.lives { self.now = 1.0; }
        self.lives = h.lives;
        self.hurt.num(self.now * self.now, 50.0); self.now = (self.now - dt * 1.4).max(0.0);
        self.cold.num(h.warmth.map_or(0.0, |w| unit((0.6 - w) / 0.6)), 50.0);
        self.air.num(h.breath.map_or(0.0, |(b, _)| unit((9.0 - b) / 9.0)), 50.0);
    }
}
