//! The title over the sea, a new world, the worlds kept, the loading and what went wrong. (owner: SHEETS)
use super::{dom::{self, esc, icon}, sheets::{first, kit::*, menu, talk}, *};
use fas_core::{game::Game, ids::SeaId, land::Site, seas, village};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, HtmlInputElement, KeyboardEvent};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page { #[default] Title, New, Worlds }
#[derive(Default)]
struct State { page: Page, saves: Vec<SaveCard>, confirm: String, name: String, seed: String, sea: Option<SeaId>, hard: usize, look: usize, site: usize, /// The land surveyed for a seed and a sea, kept while they stay the same.
    sites: Vec<Site>, of: (String, Option<SeaId>) }
const HARD: [(Difficulty, &str, &str, &str); 4] = [
    (Difficulty::Easy, "Easy", "Time to look about", "You get hungry at little more than half the pace, and every night's rest mends you."),
    (Difficulty::Medium, "Medium", "As it was meant", "You eat about once a day, and need a cot on the raft to mend by sleeping."),
    (Difficulty::Hard, "Hard", "The sea gives nothing", "You get hungry a third faster, and need a cot on the raft to mend by sleeping."),
    (Difficulty::Creative, "Creative", "Only to build", "Parts cost nothing, you can carry anything, and nothing can kill you."),
];
/// True things about the sea, for the time it takes to lay one out: from docs/sea-facts.md and what is in the game's logbook.
const FACTS: [&str; 12] = [
    "Giant kelp can grow half a metre in a day.",
    "One millimetre of rain on one square metre of roof is a litre to drink.",
    "Making a cubic metre of sea water fit to drink takes two to four kilowatt hours.",
    "Mussels on a line give about eleven kilos for every metre of rope.",
    "Seagrass covers a thousandth of the sea floor and holds near a fifth of the carbon stored there.",
    "A small wind turbine on a boat starts to turn at about six knots of wind.",
    "Concrete floats last the longest of any, and are the hardest to mend.",
    "The water a kilometre down is some twenty degrees colder than at the top, and that alone can run a generator.",
    "In Amsterdam, forty-six households live on thirty floating plots and share one cable to the shore.",
    "A wave buoy off Portugal has ridden out waves of eighteen metres.",
    "A chain holds a boat by its weight on the bottom more than by its anchor.",
    "Staghorn coral grows about four centimetres in a year.",
];
fn seas_to_start() -> Vec<SeaId> { let mut v: Vec<SeaId> = SeaId::ALL.iter().copied().filter(|&s| seas::spec(s).start).collect(); if v.is_empty() { v.push(SeaId::ALL[0]); } v }
impl State {
    fn sea(&self) -> SeaId { self.sea.unwrap_or_else(|| seas_to_start()[0]) }
    fn world(&self) -> NewWorld { NewWorld { seed: self.seed.trim().into(), sea: self.sea(), difficulty: HARD[self.hard.min(3)].0, name: if self.name.trim().is_empty() { seas::spec(self.sea()).label.into() } else { self.name.trim().into() }, look: self.look as u8, site: self.site as u8 } }
    /// Surveys the land if it is not the one surveyed last.
    fn survey(&mut self) { let k = (self.seed.trim().to_string(), Some(self.sea())); if self.of != k { self.sites = Game::surveyed(&self.world()).sites(); self.sites.truncate(6); self.of = k; self.site = self.site.min(self.sites.len().saturating_sub(1)); } }
}
fn title(s: &State) -> String {
    let v = menu::sorted(&s.saves);
    let go = v.first().map_or(String::new(), |c| format!("<button type=\"button\" class=\"btn main big go\" data-do=\"load:{}\" data-k=\"go\" data-first>{}<span><b>Continue</b><small>{}, day {}</small></span></button>", c.slot, icon("sea"), esc(if c.name.trim().is_empty() { &c.sea } else { &c.name }), c.day));
    format!("<div class=\"title\" data-k=\"title\"><h1 class=\"display\">Free at Sea</h1><p class=\"strap\">Build a home on the water, dive, sail, and find out what is under it all.</p><div class=\"doors\">{go}<button type=\"button\" class=\"btn big{}\" data-do=\"page:new\" data-k=\"new\"{}>{}<span><b>New world</b></span></button>{}<div class=\"small-doors\">{}{}{}</div></div></div>", if go.is_empty() { " main go" } else { "" }, if go.is_empty() { " data-first" } else { "" }, icon("plus"),
        if v.is_empty() { String::new() } else { format!("<button type=\"button\" class=\"btn big\" data-do=\"page:worlds\" data-k=\"worlds\">{}<span><b>Worlds</b><small>{} kept</small></span></button>", icon("chest"), v.len()) },
        button("plain", "open:settings", &format!("{}Settings", icon("settings"))), button("plain", "open:keys", &format!("{}Keys", icon("keys"))), if v.is_empty() { button("plain", "import", &format!("{}Bring a world in", icon("save"))) } else { String::new() })
}
/// Where the sites lie about the middle of the sea, seen from above.
fn plot(v: &[Site], at: usize) -> String {
    let far = v.iter().map(|s| s.pos.x.hypot(s.pos.z)).filter(|d| d.is_finite()).fold(60.0f32, f32::max);
    let dots: String = v.iter().enumerate().filter(|(_, s)| s.pos.is_finite()).map(|(n, s)| format!("<g class=\"{}\" transform=\"translate({:.1} {:.1})\"><circle r=\"7\"/><text y=\"3.4\">{}</text></g>", if n == at { "on" } else { "" }, s.pos.x / far * 40.0, s.pos.z / far * 40.0, n + 1)).collect();
    format!("<svg class=\"plot\" viewBox=\"-50 -50 100 100\" aria-hidden=\"true\"><circle class=\"orbit\" r=\"46\"/><circle class=\"orbit\" r=\"23\"/><path class=\"orbit\" d=\"M0-46V46M-46 0H46\"/>{dots}</svg>")
}
fn new(s: &State) -> String {
    let sea = s.sea(); let p = seas::spec(sea);
    let seas_row: String = seas_to_start().iter().map(|&q| { let t = seas::spec(q); format!("<button type=\"button\" class=\"sea-pick\" role=\"radio\" aria-checked=\"{}\" data-do=\"sea:{}\" data-k=\"sea:{}\"><i style=\"--c:{}\"></i>{}</button>", q == sea, q.id(), q.id(), hue(&t), esc(t.label)) }).collect();
    let fact = |ic: &str, k: &str, t: &str| if t.is_empty() { String::new() } else { format!("<li>{}<span><b>{k}</b>{}</span></li>", icon(ic), esc(t)) };
    let hard: String = HARD.iter().enumerate().map(|(n, h)| format!("<button type=\"button\" class=\"hard\" role=\"radio\" aria-checked=\"{}\" data-do=\"hard:{n}\" data-k=\"hard:{n}\"><b>{}</b><small>{}</small></button>", n == s.hard, h.1, h.2)).collect();
    let looks: String = village::looks().iter().enumerate().map(|(n, (name, l))| format!("<button type=\"button\" class=\"look\" role=\"radio\" aria-checked=\"{}\" data-do=\"look:{n}\" data-k=\"look:{n}\">{}<span>{}</span></button>", n == s.look, talk::face(l), esc(name))).collect();
    let sites: String = s.sites.iter().enumerate().map(|(n, t)| format!("<li><button type=\"button\" class=\"row{}\" role=\"radio\" aria-checked=\"{}\" data-do=\"site:{n}\" data-k=\"site:{n}\"><span class=\"row-ic num\">{}</span><span class=\"row-t\"><b>{}</b><small>{}{}</small></span></button></li>", if n == s.site { " on" } else { "" }, n == s.site, n + 1, esc(&t.name), if t.about.is_empty() { String::new() } else { format!("{}. ", esc(t.about.trim_end_matches('.'))) }, format_args!("{} {}", far(t.pos.x.hypot(t.pos.z)), bearing(t.pos.x, t.pos.z)))).collect();
    let part = |id: &str, name: &str, body: String| format!("<section class=\"step-{id}\"><h3>{name}</h3>{body}</section>");
    format!("<section class=\"sh sh-mid newworld\" role=\"region\" aria-labelledby=\"nw\" data-k=\"newworld\"><header class=\"sh-head\"><h2 id=\"nw\" class=\"display\">New world</h2><button type=\"button\" class=\"sh-x\" data-do=\"page:title\" data-k=\"close\" aria-label=\"Back to the title\">{}</button></header><div class=\"sh-body\"><div class=\"pane wide\" data-scroll data-k=\"new\">{}{}{}{}{}</div><footer class=\"sh-foot\"><p>{}, {}</p>{}</footer></div></section>", icon("cross"),
        part("name", "What it is called", format!("<div class=\"two\"><label><span>Name</span><input type=\"text\" maxlength=\"32\" autocomplete=\"off\" spellcheck=\"false\" placeholder=\"{}\" value=\"{}\" data-in=\"name\" data-k=\"name\" data-first></label><label><span>Seed</span><span class=\"with\"><input type=\"text\" maxlength=\"24\" autocomplete=\"off\" autocapitalize=\"off\" spellcheck=\"false\" value=\"{}\" data-in=\"seed\" data-k=\"seed\">{}</span><small>The same seed lays out the same seas.</small></label></div>", esc(p.label), esc(&s.name), esc(&s.seed), button("", "roll", &format!("{}<span class=\"sr\">Another seed</span>", icon("turn"))))),
        part("sea", "Which sea", format!("<div class=\"sea-picks\" role=\"radiogroup\" aria-label=\"Which sea\">{seas_row}</div><div class=\"paper sea-said\" aria-live=\"polite\"><h4 class=\"display\">{}</h4><ul class=\"facts\">{}</ul></div>", esc(p.label), [fact("town", "Land", p.land), fact("collect", "Yields", p.yields), fact("warn", "Hazards", p.hazards), fact("bag", "Needs", if p.needs.is_empty() { "Nothing special" } else { p.needs })].concat())),
        part("hard", "How hard", format!("<div class=\"hards\" role=\"radiogroup\" aria-label=\"How hard\">{hard}</div><p class=\"quiet\" aria-live=\"polite\">{}</p>", HARD[s.hard.min(3)].3)),
        part("look", "Who you are", format!("<div class=\"looks\" role=\"radiogroup\" aria-label=\"Who you are\">{looks}</div>")),
        part("site", "Where to anchor", if s.sites.is_empty() { "<p class=\"quiet\">No land was found to survey. You start on open water.</p>".into() } else { format!("<div class=\"sites\">{}<ul class=\"rows\" role=\"radiogroup\" aria-label=\"Where to anchor\">{sites}</ul></div>", plot(&s.sites, s.site)) }),
        esc(p.label), HARD[s.hard.min(3)].1.to_lowercase(), button("main big", "sail", &format!("{}Set sail", icon("sea"))))
}
/// The sea's own water, as a spot of colour.
fn hue(t: &seas::SeaSpec) -> String {
    let c = t.climate.deep.max(glam::Vec3::ZERO); let base = glam::vec3(0.10, 0.36, 0.46) * glam::vec3(c.x.powf(0.6), c.y.powf(0.6), c.z.powf(0.6)) * 1.35;
    let b = |v: f32| if v.is_finite() { (v.clamp(0.0, 1.0) * 255.0) as u8 } else { 90 };
    format!("rgb({} {} {})", b(base.x), b(base.y), b(base.z))
}
fn worlds(s: &State) -> String {
    let v = menu::sorted(&s.saves);
    let list = if v.is_empty() { empty("chest", "No worlds kept yet", "Start one, and it will be here.") } else { format!("<ul class=\"saves\">{}</ul>", v.iter().enumerate().map(|(n, c)| menu::card(c, &s.confirm, n == 0)).collect::<String>()) };
    format!("<section class=\"sh sh-mid\" role=\"region\" aria-labelledby=\"ws\" data-k=\"worlds\"><header class=\"sh-head\"><h2 id=\"ws\" class=\"display\">Worlds</h2><button type=\"button\" class=\"sh-x\" data-do=\"page:title\" data-k=\"close\" aria-label=\"Back to the title\">{}</button></header><div class=\"sh-body\"><div class=\"pane wide\" data-scroll data-k=\"ws\"><div class=\"tools acts\">{}{}</div>{list}</div></div></section>", icon("cross"), button("", "page:new", &format!("{}New world", icon("plus"))), menu::IMPORT)
}
fn html(s: &State) -> String { match s.page { Page::Title => title(s), Page::New => new(s), Page::Worlds => worlds(s) } }
fn loading(r: f32, what: &str, fact: &str) -> String {
    let r = if r.is_finite() { r.clamp(0.0, 1.0) } else { 0.0 };
    format!("<div class=\"load\" data-k=\"load\"><h1 class=\"display\">Free at Sea</h1><div class=\"bar-load\" role=\"progressbar\" aria-label=\"Getting ready\" aria-valuemin=\"0\" aria-valuemax=\"100\" aria-valuenow=\"{:.0}\"><i style=\"--f:{r:.3}\"></i></div><p class=\"today\">{}<b class=\"num\">{:.0}%</b></p><p class=\"fact\">{}</p></div>", r * 100.0, esc(what), r * 100.0, esc(fact))
}
fn failure(why: &str, saves: bool) -> String {
    format!("<div class=\"fail\" role=\"alertdialog\" aria-labelledby=\"fl\" data-k=\"fail\"><div class=\"paper\"><h1 id=\"fl\" class=\"display\">That did not work</h1><p class=\"text\">{}</p><p class=\"quiet\">Worlds you have kept are still in this browser.</p><div class=\"acts\">{}{}{}</div></div></div>", esc(why), button("main", "reload", "Load the page again"), button("", "fail-close", "Back to the title"), if saves { button("", "fail-worlds", "Worlds") } else { String::new() })
}

struct Inner { s: State, on: bool, loading: bool, failed: Option<String>, fact: usize, was: String, el: HtmlElement, out: Sink }
impl Inner {
    fn render(&mut self, h: String) { self.el.set_hidden(false); if h != self.was { morph(&self.el, &h); self.was = h; } }
    fn draw(&mut self) {
        if let Some(w) = &self.failed { let h = failure(w, !self.s.saves.is_empty()); return self.render(h); }
        if self.loading { return; }
        if !self.on { self.el.set_hidden(true); dom::clear(&self.el); self.was.clear(); return; }
        if self.s.page == Page::New { self.s.survey(); }
        let had = focused(&self.el); let h = html(&self.s); self.render(h);
        if had.is_some() && focused(&self.el).is_none() { self.focus(); }
    }
    fn focus(&self) {
        let find = |q: &str| self.el.query_selector(q).ok().flatten();
        if let Some(e) = find(".sure button").or_else(|| find("[data-first]").filter(|e| !(types(e) && width() < 760.0))).or_else(|| focusables(&self.el).into_iter().next()) { kit_focus(&e); }
    }
    fn send(&self, o: Out) { self.out.borrow_mut().push(o); }
    fn act(&mut self, what: &str) {
        if let Some(a) = what.strip_prefix("sure:") { self.s.confirm = a.into(); return self.draw(); }
        let sure = std::mem::take(&mut self.s.confirm);
        let (v, a) = verb(what); let n = a.parse::<usize>().unwrap_or(0);
        match v {
            "page" => { self.s.page = match a { "new" => Page::New, "worlds" => Page::Worlds, _ => Page::Title }; if a == "new" && self.s.seed.is_empty() { self.s.seed = seed(); } self.draw(); return self.focus(); }
            "load" => if let Ok(n) = a.parse() { self.send(Out::Load(n)); },
            "delete" => if sure == what { if let Ok(n) = a.parse() { self.send(Out::Delete(n)); } },
            "import" => self.send(Out::Import(String::new())),
            "open" => self.send(Out::Open(if a == "keys" { Sheet::Keys } else { Sheet::Settings })),
            "name" => self.s.name = a.into(), "seed" => self.s.seed = a.into(), "roll" => self.s.seed = seed(),
            "sea" => self.s.sea = SeaId::from_id(a), "hard" => self.s.hard = n.min(3), "look" => self.s.look = n, "site" => self.s.site = n,
            "sail" => { if self.s.seed.trim().is_empty() { self.s.seed = seed(); } let w = self.s.world(); self.s.seed.clear(); self.s.name.clear(); self.send(Out::New(w)); return; }
            "reload" => { if let Some(w) = web_sys::window() { let _ = w.location().reload(); } }
            "fail-close" | "fail-worlds" => { self.failed = None; self.on = true; self.loading = false; self.s.page = if v == "fail-close" { Page::Title } else { Page::Worlds }; self.draw(); return self.focus(); }
            _ => {}
        }
        self.draw();
    }
    fn key(&mut self, e: &KeyboardEvent) -> bool {
        if !self.on && self.failed.is_none() || self.loading && self.failed.is_none() || e.ctrl_key() || e.meta_key() { return false; }
        let at = focused(&self.el);
        match e.key().as_str() {
            "Tab" if at.is_some() => { e.prevent_default(); trap(&self.el, e.shift_key()); }
            "Escape" => { e.prevent_default(); if !self.s.confirm.is_empty() { self.act("no"); } else if self.failed.is_some() { self.act("fail-close"); } else if self.s.page != Page::Title { self.act("page:title"); } }
            k => {
                let Some(d) = arrow(k) else { return at.is_some() };
                if at.as_ref().is_some_and(types) && d.0 != 0 { return true; }
                e.prevent_default();
                if !step(&self.el, d) { if let Ok(Some(s)) = self.el.query_selector("[data-scroll]") { s.set_scroll_top((s.scroll_top() as f64 + d.1 as f64 * 90.0) as _); } }
            }
        }
        true
    }
}
fn kit_focus(e: &Element) { super::sheets::kit::focus(e); }
/// Six letters that can be read out to somebody.
fn seed() -> String { const A: &[u8] = b"abcdefghjkmnprstuvwxyz"; (0..6).map(|_| A[(js_sys::Math::random() * A.len() as f64) as usize % A.len()] as char).collect() }

pub struct StartUi { at: Rc<RefCell<Inner>> }
impl StartUi {
    pub fn new(root: &web_sys::HtmlElement, out: Sink) -> Self {
        let el = dom::add(root, "div", "start"); el.set_hidden(true);
        let at = Rc::new(RefCell::new(Inner { s: State { hard: 1, ..Default::default() }, on: false, loading: false, failed: None, fact: 0, was: String::new(), el: el.clone(), out }));
        let a = at.clone(); dom::on(&el, "click", move |e: web_sys::Event| { e.stop_propagation(); if let (Some((_, w)), Ok(mut i)) = (asked(e.target()), a.try_borrow_mut()) { i.act(&w); } });
        let a = at.clone(); dom::on(&el, "input", move |e: web_sys::Event| { let Some(t) = e.target().and_then(|t| t.dyn_into::<HtmlInputElement>().ok()) else { return }; let Some(w) = t.get_attribute("data-in") else { return }; if let Ok(mut i) = a.try_borrow_mut() { i.act(&format!("{w}:{}", t.value())); } });
        if let Some(w) = web_sys::window() { let a = at.clone(); first(&w, "keydown", move |e: KeyboardEvent| if let Ok(mut i) = a.try_borrow_mut() { if i.key(&e) { e.stop_immediate_propagation(); } }); }
        Self { at }
    }
    /// None hides it.
    pub fn show(&mut self, saves: Option<&[SaveCard]>) {
        let Ok(mut i) = self.at.try_borrow_mut() else { return };
        let new = saves.is_some() && !i.on;
        i.on = saves.is_some();
        if let Some(v) = saves { i.s.saves = v.to_vec(); }
        if new { i.s.page = Page::Title; i.s.confirm.clear(); }
        i.draw();
        if new && !i.loading && i.failed.is_none() && dom::document().active_element().is_none_or(|e| e.tag_name() == "BODY" || e.id() == "stage") { i.focus(); }
    }
    /// 0..1 and what is being done; None when ready.
    pub fn loading(&mut self, p: Option<(f32, &str)>) {
        let Ok(mut i) = self.at.try_borrow_mut() else { return };
        match p {
            Some((r, what)) => { if !i.loading { i.loading = true; i.failed = None; i.fact = (js_sys::Math::random() * FACTS.len() as f64) as usize % FACTS.len(); } let h = loading(r, what, FACTS[i.fact]); i.render(h); }
            None => if i.loading { i.loading = false; i.draw(); },
        }
    }
    /// Something could not be done: said plainly, with a way on.
    pub fn failed(&mut self, why: &str) { let Ok(mut i) = self.at.try_borrow_mut() else { return }; i.loading = false; i.failed = Some(why.into()); i.draw(); i.focus(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::sheets::tests::whole;
    #[test]
    fn every_page_is_whole_markup() {
        let mut s = State { name: "<i>x\"".into(), seed: "a&b".into(), ..Default::default() };
        for page in [Page::Title, Page::New, Page::Worlds] { for saves in [vec![], vec![SaveCard { slot: 1, name: "<u>".into(), ..Default::default() }]] { for sea in SeaId::ALL { s.page = page; s.saves = saves.clone(); s.sea = Some(*sea); s.confirm = "delete:1".into(); if page == Page::New { s.sites = vec![Site { pos: glam::Vec3::NAN, name: "<u>".into(), about: "Deep.".into() }]; } let h = html(&s); whole(&h).unwrap(); assert!(!h.contains("<u>") && !h.contains("<i>x") && !h.contains("NaN")); } } }
        whole(&loading(f32::NAN, "<u>", FACTS[0])).unwrap(); whole(&failure("<u>", true)).unwrap();
    }
    #[test]
    fn the_world_asked_for_is_the_one_shown() {
        let mut s = State { hard: 3, look: 2, site: 4, seed: " kelp ".into(), ..Default::default() }; s.sea = Some(seas_to_start()[0]);
        let w = s.world(); assert_eq!((w.seed.as_str(), w.look, w.site, w.difficulty), ("kelp", 2, 4, Difficulty::Creative)); assert_eq!(w.name, seas::spec(w.sea).label);
        s.survey(); let n = s.sites.len(); assert!(n > 0 && n <= 6); assert!(s.site < n);
    }
}
