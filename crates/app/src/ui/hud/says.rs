//! What comes and goes: news, pickups, the big word for a new sea, the dark of sleep.
use super::*;

/// How many at once: a phone has room for two.
fn most() -> usize { if touch::on_glass() { 2 } else { 4 } }
/// News, a few at a time. The same thing said again is counted on the line already there; when there is no room the least
/// of them goes first, so that a warning is never pushed out by small talk.
pub(super) struct Toasts { el: HtmlElement, list: Vec<Toast> }
struct Toast { el: HtmlElement, n: Txt, text: String, tone: Tone, times: u32, left: f32, going: bool }
fn weight(t: Tone) -> u8 { match t { Tone::Plain => 0, Tone::Good => 1, Tone::Bad => 2, Tone::Grand => 3 } }
fn lasts(t: Tone, text: &str) -> f32 { (match t { Tone::Plain => 3.2, Tone::Good => 3.6, Tone::Bad => 4.4, Tone::Grand => 6.0 }) + (text.len() as f32 * 0.03).min(3.0) }
impl Toasts {
    pub fn new(p: &HtmlElement) -> Self { let e = add(p, "div", "toasts"); attr(&e, "role", "log"); attr(&e, "aria-live", "polite"); attr(&e, "aria-label", "News"); Self { el: e, list: vec![] } }
    pub fn say(&mut self, text: &str, tone: Tone) {
        if text.is_empty() { return; }
        if let Some(t) = self.list.iter_mut().find(|t| !t.going && t.text == text) {
            t.left = lasts(tone, text); t.times = t.times.saturating_add(1);
            if t.n.fmt(format_args!("×{}", t.times.min(99))) { replay(&t.n.el, "bump"); }
            return;
        }
        while self.list.iter().filter(|t| !t.going).count() >= most() {
            let Some(n) = self.list.iter().enumerate().filter(|(_, t)| !t.going).min_by_key(|(n, t)| (weight(t.tone), *n)).map(|x| x.0) else { break };
            self.list.remove(n).el.remove();
        }
        let (class, ic) = match tone { Tone::Plain => ("toast", "info"), Tone::Good => ("toast is-good", "check"), Tone::Bad => ("toast is-bad", "warn"), Tone::Grand => ("toast is-grand", "renown") };
        let e = add_html(&self.el, "div", class, &icon(ic));
        add_text(&e, "span", "toast-t", text);
        let n = add(&e, "span", "toast-n num");
        self.list.push(Toast { n: Txt::new(&n), el: e, text: text.into(), tone, times: 1, left: lasts(tone, text), going: false });
    }
    pub fn frame(&mut self, dt: f32) {
        if self.list.is_empty() { return; }
        self.list.retain_mut(|t| {
            t.left -= dt;
            if t.left <= 0.0 && !t.going { t.going = true; let _ = t.el.class_list().add_1("go"); }
            // The way out is 0.3 s long in hud.css.
            if t.left <= -0.35 { t.el.remove(); return false; }
            true
        });
    }
}

/// What was just taken, rising by the mark: more of the same adds to the number that is already up.
pub(super) struct Floats { pool: Vec<Rise>, next: usize }
struct Rise { el: HtmlElement, t: Txt, tone: Pick, name: String, n: u32, left: f32 }
/// "+2 Shells" as 2 and "Shells".
pub(super) fn count_of(t: &str) -> Option<(u32, &str)> { let (n, name) = t.strip_prefix('+')?.split_once(' ')?; Some((n.parse().ok()?, name)) }
/// One shell and two shells are the same thing.
pub(super) fn same_thing(a: &str, b: &str) -> bool { a.trim_end_matches('s') == b.trim_end_matches('s') }
impl Floats {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "floats"); attr(&e, "aria-hidden", "true");
        Self { pool: (0..4).map(|_| { let f = add(&e, "div", "float num"); Rise { t: Txt::new(&f), tone: Pick::new(&f), el: f, name: String::new(), n: 0, left: 0.0 } }).collect(), next: 0 }
    }
    pub fn up(&mut self, text: &str, tone: Tone) {
        let got = count_of(text);
        if let Some((n, name)) = got {
            if let Some(f) = self.pool.iter_mut().find(|f| f.left > 0.25 && f.n > 0 && same_thing(&f.name, name)) {
                f.n = f.n.saturating_add(n); f.name = name.into(); f.left = 1.5;
                f.t.fmt(format_args!("+{} {name}", f.n)); replay(&f.el, "up");
                return;
            }
        }
        let k = self.next % self.pool.len().max(1); self.next = k + 1;
        let Some(f) = self.pool.get_mut(k) else { return };
        f.left = 1.5; (f.n, f.name) = got.map_or((0, String::new()), |(n, s)| (n, s.into()));
        f.t.set(text); f.tone.set(match tone { Tone::Bad => "is-bad", Tone::Good => "is-good", Tone::Grand => "is-grand", Tone::Plain => "" });
        replay(&f.el, "up");
    }
    pub fn frame(&mut self, dt: f32) { for f in &mut self.pool { if f.left > 0.0 { f.left -= dt; } } }
}

/// A big word across the sky, one at a time.
pub(super) struct Banner { el: Show, on: Cls, big: Txt, small: Txt, wait: std::collections::VecDeque<(String, String)>, left: f32 }
impl Banner {
    pub fn new(p: &HtmlElement) -> Self {
        let e = add(p, "div", "banner"); attr(&e, "role", "status");
        let big = add(&e, "b", "display"); add(&e, "i", ""); let small = add(&e, "span", "");
        Self { on: Cls::new(&e, "on"), el: Show::new(&e), big: Txt::new(&big), small: Txt::new(&small), wait: Default::default(), left: 0.0 }
    }
    pub fn show(&mut self, big: &str, small: &str) { if self.wait.len() < 3 && !self.wait.iter().any(|w| w.0 == big) { self.wait.push_back((big.into(), small.into())); } }
    pub fn frame(&mut self, dt: f32) {
        if self.left > 0.0 {
            self.left -= dt;
            if self.left <= 0.9 { self.on.set(false); }
            if self.left <= 0.0 { self.el.set(false); }
            return;
        }
        if let Some((b, s)) = self.wait.pop_front() { self.el.set(true); self.big.set(&b); self.small.set(&s); let _ = self.el.el.offset_width(); self.on.set(true); self.left = 5.5; }
    }
}

/// The screen goes dark over a line, then clears.
pub(super) struct Fade { el: Show, dark: Var, t: Txt, hold: f32, now: f32 }
impl Fade {
    pub fn new(p: &HtmlElement) -> Self { let e = add(p, "div", "fade"); attr(&e, "role", "status"); let t = add(&e, "span", "display"); Self { dark: Var::new(&e, "opacity"), t: Txt::new(&t), el: Show::new(&e), hold: 0.0, now: 0.0 } }
    pub fn start(&mut self, text: &str, secs: f32) {
        // A second one with no words keeps the first one's.
        if !text.is_empty() || self.now <= 0.0 { self.t.set(text); }
        self.hold = self.hold.max(if secs.is_finite() { secs.clamp(0.1, 10.0) } else { 1.0 });
    }
    pub fn frame(&mut self, dt: f32) {
        if self.hold <= 0.0 && self.now <= 0.0 { return; }
        self.hold -= dt;
        self.now = if self.hold > 0.0 { (self.now + dt / 0.35).min(1.0) } else { (self.now - dt / 0.8).max(0.0) };
        self.el.set(self.now > 0.0); self.dark.num(self.now * self.now * (3.0 - 2.0 * self.now), 50.0);
        if self.now <= 0.0 { self.hold = 0.0; }
    }
}
