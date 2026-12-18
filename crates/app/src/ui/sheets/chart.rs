//! The chart: the ground's heights painted once as depth and hills, what is not yet known left dark, and over it the marks,
//! the way to steer and how far the fuel goes. Pans, zooms, and a press on the water marks where to go.
use super::{State, kit::*};
use crate::ui::{Out, dom::{self, esc, icon, icon_path}};
use fas_core::{input::Ask, seas, view::{Chart, Sheets}};
use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d as Pen, HtmlCanvasElement};

/// Pixels to a metre, from all the seas to one beach.
pub const LO: f64 = 0.012;
pub const HI: f64 = 2.4;
pub struct Ground { pub x0: f32, pub z0: f32, pub step: f32, pub n: usize, pub h: Vec<f32> }
#[derive(Default)]
pub struct ChartView { pub view: View, pub placed: bool, pub pick: Option<Mark>, pub grounds: Vec<Ground>, pub rev: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Me, Home, Way, Mission, Village, Boat, Sea, Hint, Spot }
#[derive(Clone, Debug, PartialEq)]
pub struct Mark { pub kind: Kind, pub name: String, pub pos: [f32; 2], pub about: String }
impl Mark {
    fn icon(&self) -> &'static str { match self.kind { Kind::Me => "heading", Kind::Home => "home", Kind::Way | Kind::Spot => "mark", Kind::Mission => "mission", Kind::Village => "village", Kind::Boat => "boat", Kind::Sea => "sea", Kind::Hint => "found" } }
    fn tint(&self) -> &'static str { match self.kind { Kind::Me => "#ffffff", Kind::Home => "#ffd27a", Kind::Way | Kind::Spot => "#ff9c86", Kind::Mission => "#ffe9a8", Kind::Village => "#f2c6a0", Kind::Boat => "#bfe3ef", Kind::Sea | Kind::Hint => "#cfe6ea" } }
}
/// Everything with a place on the chart, what matters most first.
pub fn marks(c: &Chart) -> Vec<Mark> {
    let m = |kind, name: &str, pos, about: &str| Mark { kind, name: name.into(), pos, about: about.into() };
    let mut v = vec![m(Kind::Home, "Home", c.home, "Your raft")];
    if let Some(w) = c.waypoint { v.push(m(Kind::Way, "Your mark", w, "Where you are steering for")); }
    for (t, p) in &c.missions { v.push(m(Kind::Mission, t, *p, "Somebody asked this of you")); }
    for (_, name, kind, p) in &c.villages { v.push(m(Kind::Village, name, *p, &village(kind))); }
    for (name, p) in &c.boats { v.push(m(Kind::Boat, name, *p, "Moored here")); }
    for &(id, p, known, hinted) in &c.seas {
        let s = seas::spec(id);
        if known { v.push(m(Kind::Sea, s.label, p, "")); } else if hinted { v.push(m(Kind::Hint, s.label, p, "")); }
    }
    v.retain(|m| m.pos[0].is_finite() && m.pos[1].is_finite());
    v
}
fn village(kind: &str) -> String { match kind { "fishing" => "A fishing village", "post" => "A trading post", "boatyard" => "A boatyard", "salt" => "A salt works", "pearl" => "Pearl divers", "light" => "Keepers of a light", "station" => "A research station", _ => "A village" }.into() }
/// The same for the list beside it: near things first, and the seas after them.
fn places(c: &Chart) -> Vec<Mark> {
    let key = |m: &Mark| (matches!(m.kind, Kind::Sea | Kind::Hint), (m.pos[0] - c.me[0]).hypot(m.pos[1] - c.me[1]));
    let mut v = marks(c);
    v.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal));
    v
}
/// The box of everything there is (x0, z0, x1, z1), for the furthest view.
pub fn bounds(c: &Chart) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in marks(c).iter().map(|m| (m.pos, if matches!(m.kind, Kind::Sea | Kind::Hint) { 1100.0 } else { 120.0 })).chain([(c.me, 200.0)]) { let (x, z, r) = (p.0[0] as f64, p.0[1] as f64, p.1); if x.is_finite() && z.is_finite() { b = [b[0].min(x - r), b[1].min(z - r), b[2].max(x + r), b[3].max(z + r)]; } }
    if b[0] > b[2] { [-1500.0, -1500.0, 1500.0, 1500.0] } else { b }
}

// ── The picture under it ──
type Rgb = [f32; 3];
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) }
fn ramp(stops: &[(f32, Rgb)], v: f32) -> Rgb {
    if v <= stops[0].0 { return stops[0].1; }
    for w in stops.windows(2) { if v <= w[1].0 { return mix(w[0].1, w[1].1, (v - w[0].0) / (w[1].0 - w[0].0)); } }
    stops[stops.len() - 1].1
}
const WATER: [(f32, Rgb); 6] = [(0.0, [126.0, 205.0, 196.0]), (5.0, [78.0, 172.0, 178.0]), (18.0, [44.0, 126.0, 152.0]), (50.0, [28.0, 84.0, 118.0]), (140.0, [17.0, 52.0, 82.0]), (420.0, [10.0, 30.0, 50.0])];
const EARTH: [(f32, Rgb); 6] = [(0.0, [236.0, 216.0, 166.0]), (2.5, [222.0, 203.0, 146.0]), (6.0, [160.0, 180.0, 110.0]), (28.0, [108.0, 142.0, 92.0]), (70.0, [152.0, 143.0, 126.0]), (150.0, [226.0, 220.0, 208.0])];
pub const DARK: Rgb = [11.0, 27.0, 40.0];
fn smooth(a: f32, b: f32, v: f32) -> f32 { let t = ((v - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// The ground as a picture `side` pixels square: depth in tints with a faint line where one band meets the next, hills lit from
/// the north-west, and the water of a sea not yet known left dark. The heights are taken between their points, so a coast stays a line.
pub fn paint(g: &Ground, seas: &[([f32; 2], bool)], side: usize) -> Vec<u8> {
    let n = g.n;
    let mut out = vec![0u8; side * side * 4];
    if n < 2 || g.h.len() < n * n || side == 0 { return out; }
    let h = |i: usize, j: usize| { let v = g.h[j.min(n - 1) * n + i.min(n - 1)]; if v.is_finite() { v } else { -200.0 } };
    let scale = (n - 1) as f32 / side as f32;
    let cell = g.step.max(0.01);
    for y in 0..side { for x in 0..side {
        let (u, v) = ((x as f32 + 0.5) * scale, (y as f32 + 0.5) * scale);
        let (i, j) = (u as usize, v as usize);
        let (fu, fv) = (u - i as f32, v - j as f32);
        let (a, b, c, d) = (h(i, j), h(i + 1, j), h(i, j + 1), h(i + 1, j + 1));
        let top = a + (b - a) * fu; let low = c + (d - c) * fu;
        let z = top + (low - top) * fv;
        let (gx, gz) = (((b - a) * (1.0 - fv) + (d - c) * fv) / cell, (low - top) / cell);
        let mut rgb = if z < 0.0 {
            let deep = -z;
            let mut c = ramp(&WATER, deep);
            // A paler line at each of the depths a chart prints.
            let wide = (gx * gx + gz * gz).sqrt() * cell * scale * 0.8 + 0.02;
            for line in [10.0, 25.0, 50.0, 100.0, 200.0] { c = mix(c, [190.0, 224.0, 222.0], 0.22 * (1.0 - smooth(0.0, wide, (deep - line).abs()))); }
            let lit = ((gx + gz) * 0.5).clamp(-0.35, 0.35);
            c = mix(c, if lit > 0.0 { [200.0, 235.0, 235.0] } else { [4.0, 16.0, 30.0] }, lit.abs() * 0.45);
            mix(c, [244.0, 248.0, 238.0], 0.7 * (1.0 - smooth(0.0, 0.9, deep)))
        } else {
            let lit = ((gx + gz) * 0.9).clamp(-0.6, 0.6);
            let c = mix(ramp(&EARTH, z), if lit > 0.0 { [255.0, 246.0, 214.0] } else { [44.0, 58.0, 54.0] }, lit.abs());
            mix([72.0, 74.0, 66.0], c, smooth(0.0, 0.35, z))
        };
        let (wx, wz) = (g.x0 + u * cell, g.z0 + v * cell);
        let near = |known: bool| seas.iter().filter(|s| s.1 == known).map(|s| (s.0[0] - wx).hypot(s.0[1] - wz)).fold(f32::INFINITY, f32::min);
        let (yes, no) = (near(true), near(false));
        let fog = if seas.is_empty() || no == f32::INFINITY { 0.0 } else if yes == f32::INFINITY { 1.0 } else { let rough = ((wx * 0.011).sin() + (wz * 0.013 + 1.0).sin() + ((wx + wz) * 0.027).sin()) * 45.0; smooth(-260.0, 220.0, yes - no + rough) };
        rgb = mix(rgb, DARK, fog * 0.94);
        // The edge of what was surveyed thins out into the dark.
        let edge = u.min(v).min((n - 1) as f32 - u).min((n - 1) as f32 - v) / (n as f32 * 0.04).max(1.0);
        let k = (y * side + x) * 4;
        for q in 0..3 { out[k + q] = rgb[q].clamp(0.0, 255.0) as u8; }
        out[k + 3] = (edge.clamp(0.0, 1.0) * 255.0) as u8;
    } }
    out
}

// ── Drawing ──
/// The painted ground, kept between drawings.
#[derive(Default)]
pub struct Art { made: Vec<(HtmlCanvasElement, f64, f64, f64)>, key: (u32, u64) }
fn pen(c: &HtmlCanvasElement) -> Option<Pen> { c.get_context("2d").ok()??.dyn_into().ok() }
impl Art {
    fn make(&mut self, s: &ChartView, c: &Chart) {
        let known = c.seas.iter().enumerate().fold(0u64, |k, (n, s)| if s.2 { k | 1 << (n % 64) } else { k });
        if self.key == (s.rev, known) { return; }
        self.key = (s.rev, known); self.made.clear();
        let seas: Vec<_> = c.seas.iter().map(|s| (s.1, s.2)).collect();
        for g in &s.grounds {
            let side = (g.n * 4).clamp(256, 1024);
            let px = paint(g, &seas, side);
            let Ok(cv) = dom::document().create_element("canvas").map(|e| e.unchecked_into::<HtmlCanvasElement>()) else { continue };
            cv.set_width(side as u32); cv.set_height(side as u32);
            if let (Some(p), Ok(im)) = (pen(&cv), web_sys::ImageData::new_with_u8_clamped_array_and_sh(Clamped(&px), side as u32, side as u32)) { let _ = p.put_image_data(&im, 0 as _, 0 as _); }
            self.made.push((cv, g.x0 as f64, g.z0 as f64, (g.step * (g.n.max(1) - 1) as f32) as f64));
        }
    }
    pub fn draw(&mut self, s: &State, cv: &HtmlCanvasElement) {
        let Some(d) = &s.data else { return };
        let c = &d.chart;
        self.make(&s.chart, c);
        let (w, h) = (cv.client_width() as f64, cv.client_height() as f64);
        if w < 4.0 || h < 4.0 { return; }
        let dpr = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio()).clamp(1.0, 2.0);
        let (pw, ph) = ((w * dpr) as u32, (h * dpr) as u32);
        if cv.width() != pw { cv.set_width(pw); }
        if cv.height() != ph { cv.set_height(ph); }
        let Some(p) = pen(cv) else { return };
        let v = s.chart.view;
        let rem = 16.0 * s.set.ui.clamp(0.6, 2.0) as f64;
        let _ = p.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        p.set_fill_style_str("#0b1b28"); p.fill_rect(0.0, 0.0, w, h);
        for (im, x, z, side) in &self.made { let a = v.to(*x, *z); let _ = p.draw_image_with_html_canvas_element_and_dw_and_dh(im, a.0, a.1, side * v.k, side * v.k); }
        grid(&p, v, w, h, rem);
        // How far the fuel goes: there and back inside, one way outside.
        let me = v.to(c.me[0] as f64, c.me[1] as f64);
        if c.reach_m.is_finite() && c.reach_m > 1.0 {
            for (r, a) in [(c.reach_m as f64 * 0.5, 0.85), (c.reach_m as f64, 0.45)] { p.begin_path(); let _ = p.arc(me.0, me.1, r * v.k, 0.0, std::f64::consts::TAU); p.set_stroke_style_str(&format!("rgba(255,210,122,{a})")); p.set_line_width(1.6); dash(&p, &[7.0, 6.0]); p.stroke(); }
            dash(&p, &[]);
        }
        if let Some(t) = c.waypoint { let t = v.to(t[0] as f64, t[1] as f64); p.begin_path(); p.move_to(me.0, me.1); p.line_to(t.0, t.1); p.set_stroke_style_str("#ff9c86"); p.set_line_width(2.0); dash(&p, &[2.0, 7.0]); p.set_line_cap("round"); p.stroke(); dash(&p, &[]); }
        let all = marks(c);
        for m in all.iter().filter(|m| !matches!(m.kind, Kind::Sea | Kind::Hint)).collect::<Vec<_>>().into_iter().rev() { sign(&p, m, v.to(m.pos[0] as f64, m.pos[1] as f64), rem, s.chart.pick.as_ref() == Some(m)); }
        if let Some(m) = s.chart.pick.as_ref().filter(|m| m.kind == Kind::Spot) { sign(&p, m, v.to(m.pos[0] as f64, m.pos[1] as f64), rem, true); }
        p.set_text_align("center");
        for (m, b) in labels(&all, s.chart.pick.as_ref(), me, v, (w, h), rem) {
            let x = (b[0] + b[2]) * 0.5;
            match m.kind {
                Kind::Sea => { p.set_font(&format!("400 {:.1}px Anton, Impact, sans-serif", rem * 1.15)); halo(&p, &m.name, x, b[3] - rem * 0.3, "#f6f2e9"); }
                Kind::Hint => { p.set_font(&format!("500 {:.1}px system-ui, sans-serif", rem * 0.85)); halo(&p, &m.name, x, b[1] + rem * 0.85, "#a9bcc6"); p.set_font(&format!("400 {:.1}px system-ui, sans-serif", rem * 0.72)); halo(&p, "not yet seen", x, b[3] - rem * 0.2, "#93a5ad"); }
                _ => { p.set_font(&format!("600 {:.1}px system-ui, sans-serif", rem * 0.8)); halo(&p, &m.name, x, b[3] - rem * 0.25, "#f6f2e9"); }
            }
        }
        // The player, pointing where they look.
        p.save(); let _ = p.translate(me.0, me.1); let _ = p.rotate(if c.yaw.is_finite() { c.yaw as f64 } else { 0.0 });
        let r = rem * 0.62; p.begin_path(); p.move_to(r * 1.35, 0.0); p.line_to(-r * 0.85, r * 0.85); p.line_to(-r * 0.4, 0.0); p.line_to(-r * 0.85, -r * 0.85); p.close_path();
        p.set_line_join("round"); p.set_stroke_style_str("#07141f"); p.set_line_width(5.0); p.stroke(); p.set_fill_style_str("#fff"); p.fill(); p.restore();
        rule(&p, v.k, h, rem);
    }
}
/// Which names there is room for and where: what matters most is placed first, each beside its mark where it covers nothing,
/// and one with nowhere to go waits until the chart is nearer.
fn labels<'a>(all: &'a [Mark], pick: Option<&Mark>, me: (f64, f64), v: View, (w, h): (f64, f64), rem: f64) -> Vec<(&'a Mark, [f64; 4])> {
    let at = |m: &Mark| v.to(m.pos[0] as f64, m.pos[1] as f64);
    let place = |m: &&Mark| !matches!(m.kind, Kind::Sea | Kind::Hint);
    let round = |a: (f64, f64), r: f64| [a.0 - r, a.1 - r, a.0 + r, a.1 + r];
    // The marks themselves, the player, the buttons down the side and the scale are not to be written over.
    let mut taken: Vec<[f64; 4]> = all.iter().filter(place).map(|m| round(at(m), rem * 0.7)).chain([round(me, rem * 0.7), [w - rem * 3.6, 0.0, w, h], [0.0, h - rem * 2.8, rem * 12.0, h]]).collect();
    let rank = |m: &Mark| if pick == Some(m) { 0 } else { match m.kind { Kind::Home => 1, Kind::Sea => 2, Kind::Mission => 3, Kind::Village => 4, Kind::Boat => 5, _ => 6 } };
    let mut by: Vec<&Mark> = all.iter().filter(|m| m.kind != Kind::Way).collect();
    by.sort_by_key(|m| rank(m));
    let mut out = vec![];
    for m in by {
        let (x, y) = at(m); if !(x > 0.0 && x < w && y > 0.0 && y < h) { continue; }
        let n = m.name.chars().count() as f64; let r = rem * 0.82;
        let (hw, hh) = match m.kind { Kind::Sea => (rem * 0.27 * n, rem * 0.75), Kind::Hint => (rem * (0.24 * n).max(2.4), rem * 1.1), _ => (rem * 0.235 * n, rem * 0.5) };
        let spots: &[(f64, f64)] = if place(&m) { &[(x + r + hw, y), (x - r - hw, y), (x, y + r + hh), (x, y - r - hh)] } else { &[(x, y - rem * 2.0), (x, y + rem * 2.0), (x, y - rem * 3.6), (x, y + rem * 3.6)] };
        if let Some(b) = spots.iter().map(|s| [s.0 - hw, s.1 - hh, s.0 + hw, s.1 + hh]).find(|b| b[0] >= 0.0 && b[1] >= 0.0 && b[2] <= w && b[3] <= h && !taken.iter().any(|t| b[0] < t[2] && b[2] > t[0] && b[1] < t[3] && b[3] > t[1])) { taken.push(b); out.push((m, b)); }
    }
    out
}
fn dash(p: &Pen, of: &[f64]) { let a = js_sys::Array::new(); for d in of { a.push(&JsValue::from_f64(*d)); } let _ = p.set_line_dash(&a); }
fn halo(p: &Pen, t: &str, x: f64, y: f64, tint: &str) { p.set_line_join("round"); p.set_stroke_style_str("rgba(7,20,31,0.82)"); p.set_line_width(4.0); let _ = p.stroke_text(t, x, y); p.set_fill_style_str(tint); let _ = p.fill_text(t, x, y); }
/// A round length of metres that takes at least `px` at this scale.
pub fn round(px: f64, k: f64) -> f64 { let m = (px / k.max(1e-9)).max(1.0); let ten = 10f64.powf(m.log10().floor()); for s in [1.0, 2.0, 5.0, 10.0] { if ten * s >= m * 0.999 { return ten * s; } } ten * 10.0 }
fn grid(p: &Pen, v: View, w: f64, h: f64, rem: f64) {
    let gap = round(rem * 8.0, v.k);
    let (a, b) = (v.from(0.0, 0.0), v.from(w, h));
    p.set_stroke_style_str("rgba(214,236,240,0.09)"); p.set_line_width(1.0); p.begin_path();
    let mut x = (a.0 / gap).ceil() * gap; while x < b.0 { let s = v.to(x, 0.0).0.round() + 0.5; p.move_to(s, 0.0); p.line_to(s, h); x += gap; }
    let mut z = (a.1 / gap).ceil() * gap; while z < b.1 { let s = v.to(0.0, z).1.round() + 0.5; p.move_to(0.0, s); p.line_to(w, s); z += gap; }
    p.stroke();
}
fn rule(p: &Pen, k: f64, h: f64, rem: f64) {
    let m = round(rem * 5.0, k); let (x, y, l) = (rem, h - rem * 1.1, m * k);
    for (tint, wide) in [("rgba(7,20,31,0.8)", 5.0), ("#f6f2e9", 2.0)] { p.begin_path(); p.move_to(x, y - 5.0); p.line_to(x, y); p.line_to(x + l, y); p.line_to(x + l, y - 5.0); p.set_stroke_style_str(tint); p.set_line_width(wide); p.stroke(); }
    p.set_text_align("left"); p.set_font(&format!("600 {:.1}px system-ui, sans-serif", rem * 0.75));
    halo(p, &if m >= 1000.0 { format!("{:.0} km", m / 1000.0) } else { format!("{m:.0} m") }, x + 6.0, y - 8.0, "#f6f2e9");
}
fn sign(p: &Pen, m: &Mark, at: (f64, f64), rem: f64, on: bool) {
    let r = rem * if on { 0.86 } else { 0.7 };
    p.begin_path(); let _ = p.arc(at.0, at.1, r, 0.0, std::f64::consts::TAU);
    p.set_fill_style_str(if on { m.tint() } else { "rgba(9,25,37,0.92)" }); p.fill(); p.set_stroke_style_str(m.tint()); p.set_line_width(1.8); p.stroke();
    let k = r * 0.062;
    // No Path2d here: the drawings' paths are walked by hand.
    p.save(); let _ = p.translate(at.0, at.1); let _ = p.scale(k, k); p.set_stroke_style_str(if on { "#07141f" } else { m.tint() }); p.set_line_width(2.1); p.set_line_cap("round"); p.set_line_join("round"); p.begin_path();
    trace(icon_path(m.icon()), |t| match t { Stroke::Move(x, y) => p.move_to(x, y), Stroke::Line(x, y) => p.line_to(x, y), Stroke::Quad(a, b, x, y) => p.quadratic_curve_to(a, b, x, y), Stroke::Cube(a, b, c, d, x, y) => p.bezier_curve_to(a, b, c, d, x, y), Stroke::Close => p.close_path() });
    p.stroke(); p.restore();
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stroke { Move(f64, f64), Line(f64, f64), Quad(f64, f64, f64, f64), Cube(f64, f64, f64, f64, f64, f64), Close }
/// Reads an svg path (arcs become curves) and gives its strokes one by one. Anything odd ends it.
pub fn trace(d: &str, mut f: impl FnMut(Stroke)) {
    let b = d.as_bytes();
    let mut i = 0;
    let num = |i: &mut usize, flag: bool| -> Option<f64> {
        while *i < b.len() && (b[*i] == b' ' || b[*i] == b',') { *i += 1; }
        let from = *i;
        if flag { *i += 1; return match b.get(from) { Some(b'0') => Some(0.0), Some(b'1') => Some(1.0), _ => None }; }
        if *i < b.len() && (b[*i] == b'-' || b[*i] == b'+') { *i += 1; }
        let mut dot = false;
        while *i < b.len() && (b[*i].is_ascii_digit() || (b[*i] == b'.' && !dot)) { dot |= b[*i] == b'.'; *i += 1; }
        d.get(from..*i)?.parse().ok()
    };
    let (mut x, mut y, mut sx, mut sy, mut cx, mut cy) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let mut cmd = b' '; let mut was = b' ';
    loop {
        while i < b.len() && (b[i] == b' ' || b[i] == b',') { i += 1; }
        if i >= b.len() { return; }
        if b[i].is_ascii_alphabetic() { cmd = b[i]; i += 1; } else if cmd == b'M' { cmd = b'L'; } else if cmd == b'm' { cmd = b'l'; }
        let rel = cmd.is_ascii_lowercase(); let (ox, oy) = if rel { (x, y) } else { (0.0, 0.0) };
        macro_rules! n { () => { match num(&mut i, false) { Some(v) => v, None => return } }; (flag) => { match num(&mut i, true) { Some(v) => v, None => return } }; }
        let up = cmd.to_ascii_uppercase();
        match up {
            b'M' => { x = ox + n!(); y = oy + n!(); sx = x; sy = y; f(Stroke::Move(x, y)); }
            b'L' => { x = ox + n!(); y = oy + n!(); f(Stroke::Line(x, y)); }
            b'H' => { x = ox + n!(); f(Stroke::Line(x, y)); }
            b'V' => { y = oy + n!(); f(Stroke::Line(x, y)); }
            b'Q' => { cx = ox + n!(); cy = oy + n!(); x = ox + n!(); y = oy + n!(); f(Stroke::Quad(cx, cy, x, y)); }
            b'T' => { if matches!(was, b'Q' | b'T') { cx = 2.0 * x - cx; cy = 2.0 * y - cy; } else { cx = x; cy = y; } x = ox + n!(); y = oy + n!(); f(Stroke::Quad(cx, cy, x, y)); }
            b'C' => { let (a, c) = (ox + n!(), oy + n!()); cx = ox + n!(); cy = oy + n!(); x = ox + n!(); y = oy + n!(); f(Stroke::Cube(a, c, cx, cy, x, y)); }
            b'S' => { let (a, c) = if matches!(was, b'C' | b'S') { (2.0 * x - cx, 2.0 * y - cy) } else { (x, y) }; cx = ox + n!(); cy = oy + n!(); x = ox + n!(); y = oy + n!(); f(Stroke::Cube(a, c, cx, cy, x, y)); }
            b'A' => { let (rx, ry, _turn, large, sweep) = (n!(), n!(), n!(), n!(flag), n!(flag)); let (tx, ty) = (ox + n!(), oy + n!()); arc((x, y), (tx, ty), rx, ry, large > 0.5, sweep > 0.5, &mut f); x = tx; y = ty; }
            b'Z' => { x = sx; y = sy; f(Stroke::Close); }
            _ => return,
        }
        was = up;
    }
}
fn arc(a: (f64, f64), b: (f64, f64), rx: f64, ry: f64, large: bool, sweep: bool, f: &mut impl FnMut(Stroke)) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx < 1e-6 || ry < 1e-6 { f(Stroke::Line(b.0, b.1)); return; }
    let (px, py) = ((a.0 - b.0) * 0.5, (a.1 - b.1) * 0.5);
    let l = (px / rx).powi(2) + (py / ry).powi(2);
    if l < 1e-12 { return; }
    if l > 1.0 { rx *= l.sqrt(); ry *= l.sqrt(); }
    let q = (((rx * ry).powi(2) - (rx * py).powi(2) - (ry * px).powi(2)) / ((rx * py).powi(2) + (ry * px).powi(2))).max(0.0).sqrt() * if large == sweep { -1.0 } else { 1.0 };
    let (cx, cy) = (q * rx * py / ry, -q * ry * px / rx);
    let (mx, my) = (cx + (a.0 + b.0) * 0.5, cy + (a.1 + b.1) * 0.5);
    let t0 = ((py - cy) / ry).atan2((px - cx) / rx);
    let mut dt = ((-py - cy) / ry).atan2((-px - cx) / rx) - t0;
    let tau = std::f64::consts::TAU;
    if sweep && dt < 0.0 { dt += tau; } else if !sweep && dt > 0.0 { dt -= tau; }
    let n = (dt.abs() / 1.5).ceil().max(1.0); let s = dt / n; let k = 4.0 / 3.0 * (s * 0.25).tan();
    for i in 0..n as usize { let (u, w) = (t0 + s * i as f64, t0 + s * (i + 1) as f64); f(Stroke::Cube(mx + rx * (u.cos() - k * u.sin()), my + ry * (u.sin() + k * u.cos()), mx + rx * (w.cos() + k * w.sin()), my + ry * (w.sin() - k * w.cos()), mx + rx * w.cos(), my + ry * w.sin())); }
}

// ── The words beside it ──
pub fn html(s: &State, d: &Sheets) -> String {
    let c = &d.chart;
    let dist = |p: [f32; 2]| (p[0] - c.me[0]).hypot(p[1] - c.me[1]);
    let way = |p: [f32; 2]| format!("{} {}", far(dist(p)), bearing(p[0] - c.me[0], p[1] - c.me[1]));
    let picked = s.chart.pick.as_ref().map_or(String::new(), |m| {
        let more = c.seas.iter().find(|q| matches!(m.kind, Kind::Sea | Kind::Hint) && q.1 == m.pos).map(|q| { let p = seas::spec(q.0); let row = |ic: &str, k: &str, t: &str| if t.is_empty() { String::new() } else { format!("<li>{}<span><b>{k}</b>{}</span></li>", icon(ic), esc(t)) }; format!("<ul class=\"facts\">{}</ul>", if q.2 { [row("town", "Land", p.land), row("collect", "Yields", p.yields), row("warn", "Hazards", p.hazards), row("eyes", "Look for", p.landmark), row("bag", "Needs", p.needs)].concat() } else { [row("bag", "Needs", if p.needs.is_empty() { "Nothing you do not have" } else { p.needs }), row("warn", "Said of it", p.hazards), row("eyes", "Found", p.found)].concat() }) }).unwrap_or_default();
        let here = c.waypoint == Some(m.pos);
        let fuel = if c.reach_m > 1.0 && m.kind != Kind::Way { let r = dist(m.pos); if r > c.reach_m { "<p class=\"warn-line\">Further than your fuel goes.</p>" } else if r * 2.0 > c.reach_m { "<p class=\"warn-line\">You can get there, but not back, on what is in the tank.</p>" } else { "" } } else { "" };
        format!("<div class=\"detail\" data-k=\"picked\"><header><span class=\"big-ic\" style=\"--c:{}\">{}</span><div><h3 class=\"display\">{}</h3><p class=\"quiet\">{}</p></div></header>{}{more}{fuel}{}</div>", m.tint(), icon(m.icon()), esc(&m.name), way(m.pos), if m.about.is_empty() { String::new() } else { format!("<p>{}</p>", esc(&m.about)) }, if here || m.kind == Kind::Way { button("big", "c-clear", "Take the mark off") } else { button("big main", "c-steer", &format!("{}Steer for it", icon("steer"))) })
    });
    let rows: String = places(c).iter().enumerate().map(|(n, m)| format!("<li><button type=\"button\" class=\"row{}\" data-do=\"c-pick:{n}\" data-k=\"c-pick:{}{}\"><span class=\"row-ic\" style=\"--c:{}\">{}</span><span class=\"row-t\"><b>{}</b><small>{}</small></span></button></li>", if s.chart.pick.as_ref() == Some(m) { " on" } else { "" }, m.kind as u8, esc(&m.name), m.tint(), icon(m.icon()), esc(&m.name), way(m.pos))).collect();
    let moon = format!("<p class=\"moon\">{}<span><b>{}</b>{}</span></p>", moon(&c.moon), esc(&c.moon), if c.moon.starts_with("Full") { "Some waters only show themselves tonight" } else { "" });
    let rumour = if c.rumour.is_empty() { String::new() } else { format!("<blockquote>{}{}</blockquote>", icon("talk"), esc(&c.rumour)) };
    let reach = if c.reach_m > 1.0 { format!("<p class=\"key-line\"><i class=\"dash\"></i>There and back on this fuel: {}. The outer ring is one way.</p>", far(c.reach_m * 0.5)) } else { String::new() };
    format!("<div class=\"chart\"><div class=\"chart-box\" data-k=\"map\"><canvas data-own data-map tabindex=\"0\" role=\"application\" aria-label=\"Chart. Arrow keys move it, plus and minus zoom, Enter marks the middle\"></canvas><span class=\"rose\" aria-hidden=\"true\">N</span><span class=\"middle\" aria-hidden=\"true\"></span><div class=\"zoomers\">{}{}{}{}</div></div><aside class=\"side\" data-scroll data-k=\"side\">{picked}<div class=\"sky\">{moon}{rumour}</div>{reach}<h3 class=\"list-h\">Places</h3><ul class=\"rows\">{rows}</ul><p class=\"quiet tip\">Press anywhere on the chart to set a mark. The dark parts are seas nobody here has sailed.</p></aside></div>",
        zoomer("c-zoom:in", "plus", "Closer"), zoomer("c-zoom:out", "minus", "Further out"), zoomer("c-zoom:me", "me", "Where you are"), zoomer("c-zoom:all", "fit", "All the seas"))
}
/// The moon as it stands tonight.
fn moon(said: &str) -> String {
    let lit = if said.starts_with("Full") { "<circle r=\"9\"/>" } else if said.starts_with("New") { "" } else if said.starts_with("Wan") { "<path d=\"M0-9A9 9 0 0 0 0 9Z\"/>" } else { "<path d=\"M0-9A9 9 0 0 1 0 9Z\"/>" };
    format!("<svg class=\"luna\" viewBox=\"-11 -11 22 22\" aria-hidden=\"true\"><circle class=\"dim\" r=\"9\"/>{lit}</svg>")
}
/// The view first put about the player, with the nearest of what matters in it.
pub fn place(s: &mut State, size: (f64, f64)) {
    let Some(d) = &s.data else { return };
    if s.chart.placed || size.0 < 10.0 { return; }
    s.chart.placed = true;
    s.chart.view.k = (size.0.min(size.1) / 1900.0).clamp(LO, HI);
    s.chart.view.put((d.chart.me[0] as f64, d.chart.me[1] as f64), (size.0 * 0.5, size.1 * 0.5));
}
/// A press on the map at a point of it: the mark there, or a new one.
pub fn press(s: &mut State, x: f64, y: f64, out: &mut Vec<Out>) {
    let Some(d) = &s.data else { return };
    let v = s.chart.view;
    let reach = 22.0 * s.set.ui.clamp(0.8, 1.6) as f64;
    let hit = marks(&d.chart).into_iter().filter_map(|m| { let a = v.to(m.pos[0] as f64, m.pos[1] as f64); let r = (a.0 - x).hypot(a.1 - y); (r < reach).then_some((m, r)) }).min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((m, _)) = hit { s.chart.pick = Some(m); return; }
    let w = v.from(x, y); let p = [w.0 as f32, w.1 as f32];
    s.chart.pick = Some(Mark { kind: Kind::Way, name: "Your mark".into(), pos: p, about: "Where you are steering for".into() });
    out.push(Out::Ask(Ask::Waypoint(Some(p))));
}
pub fn act(s: &mut State, v: &str, a: &str, size: (f64, f64), out: &mut Vec<Out>) -> bool {
    if !v.starts_with("c-") { return false; }
    let Some(d) = s.data.clone() else { return true };
    let c = &d.chart; let mid = (size.0 * 0.5, size.1 * 0.5);
    match v {
        "c-pick" => {
            if let Some(m) = a.parse::<usize>().ok().and_then(|n| places(c).into_iter().nth(n)) { let w = (m.pos[0] as f64, m.pos[1] as f64); s.chart.view.put(w, mid); s.chart.pick = Some(m); s.scroll_to = Some("picked".into()); }
        }
        "c-steer" => if let Some(m) = &s.chart.pick { out.push(Out::Ask(Ask::Waypoint(Some(m.pos)))); },
        "c-clear" => { if s.chart.pick.as_ref().is_some_and(|m| m.kind == Kind::Way) { s.chart.pick = None; } out.push(Out::Ask(Ask::Waypoint(None))); }
        "c-mark" => press(s, mid.0, mid.1, out),
        "c-zoom" => { let w = &mut s.chart.view; match a {
            "in" => w.zoom(1.5, mid.0, mid.1, LO, HI), "out" => w.zoom(1.0 / 1.5, mid.0, mid.1, LO, HI),
            "me" => { w.k = w.k.max(0.35); w.put((c.me[0] as f64, c.me[1] as f64), mid); }
            _ => { let b = bounds(c); w.k = (size.0 / (b[2] - b[0])).min(size.1 / (b[3] - b[1])).clamp(LO, HI); w.put(((b[0] + b[2]) * 0.5, (b[1] + b[3]) * 0.5), mid); }
        } }
        _ => {}
    }
    s.chart.view.hold(bounds(c), size.0, size.1);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(p: &[u8], side: usize, x: usize, y: usize) -> [u8; 4] { let k = (y * side + x) * 4; [p[k], p[k + 1], p[k + 2], p[k + 3]] }
    #[test]
    fn land_is_warm_water_is_blue_and_the_unknown_is_dark() {
        let n = 33;
        let h = (0..n * n).map(|k| { let (x, z) = ((k % n) as f32 - 16.0, (k / n) as f32 - 16.0); 12.0 - x.hypot(z) * 2.0 }).collect();
        let g = Ground { x0: -1600.0, z0: -1600.0, step: 100.0, n, h };
        let p = paint(&g, &[([0.0, 0.0], true)], 256);
        let (land, sea) = (at(&p, 256, 128, 128), at(&p, 256, 128, 20));
        assert!(land[0] > land[2], "{land:?}"); assert!(sea[2] > sea[0], "{sea:?}");
        let q = paint(&g, &[([0.0, 1600.0], true), ([0.0, -1600.0], false)], 256);
        assert!(at(&q, 256, 128, 30)[2] < 60, "{:?}", at(&q, 256, 128, 30));
        assert_eq!(at(&p, 256, 0, 0)[3] < 60, true);
    }
    #[test]
    fn bad_ground_is_borne() { for (n, h) in [(0, vec![]), (1, vec![1.0]), (4, vec![f32::NAN; 16]), (9, vec![1.0; 4])] { let g = Ground { x0: 0.0, z0: f32::NAN, step: 0.0, n, h }; assert_eq!(paint(&g, &[([0.0, 0.0], true), ([1.0, 1.0], false)], 16).len(), 1024); } }
    #[test]
    fn round_lengths() { assert_eq!(round(100.0, 1.0), 100.0); assert_eq!(round(100.0, 0.3), 500.0); assert_eq!(round(80.0, 0.05), 2000.0); }
    #[test]
    fn paths_are_read() {
        let mut v = vec![]; trace("M-3 0a3 3 0 1 0 6 0a3 3 0 1 0-6 0ZM0-5V2H.5", |s| v.push(s));
        assert_eq!(v[0], Stroke::Move(-3.0, 0.0));
        assert!(v.contains(&Stroke::Close)); assert_eq!(v[v.len() - 1], Stroke::Line(0.5, 2.0));
        let end = v.iter().filter_map(|s| if let Stroke::Cube(.., x, y) = s { Some((*x, *y)) } else { None }).next_back().unwrap();
        assert!((end.0 + 3.0).abs() < 1e-6 && end.1.abs() < 1e-6, "{end:?}");
        for k in ["home", "mark", "mission", "village", "boat", "sea", "found"] { let mut n = 0; trace(icon_path(k), |_| n += 1); assert!(n > 2, "{k}"); }
    }
    #[test]
    fn names_never_cover_each_other() {
        let m = |kind, name: &str, x: f32, z: f32| Mark { kind, name: name.into(), pos: [x, z], about: String::new() };
        let all = vec![m(Kind::Home, "Home", 0.0, 0.0), m(Kind::Way, "Your mark", 90.0, 0.0), m(Kind::Mission, "The nets at Low Stair", 60.0, 20.0), m(Kind::Village, "Low Stair", 64.0, 30.0), m(Kind::Village, "Tern Rock", 300.0, 90.0), m(Kind::Boat, "Skiff", 4.0, 6.0), m(Kind::Sea, "Coral Isles", 0.0, 0.0), m(Kind::Hint, "Blue Water", 40.0, 40.0)];
        let mut seen = vec![];
        for k in [0.02, 0.1, 0.5, 1.0, 2.4] {
            let v = View { x: 400.0, y: 300.0, k, ..Default::default() };
            let l = labels(&all, None, (400.0, 300.0), v, (900.0, 640.0), 16.0);
            for (n, (_, a)) in l.iter().enumerate() { for (_, b) in &l[..n] { assert!(!(a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1]), "at {k}"); } }
            assert!(l.iter().any(|q| q.0.kind == Kind::Home), "home is always named");
            seen.push(l.len());
        }
        assert!(seen[0] < seen[4], "nearer shows more: {seen:?}");
        let v = View { x: 400.0, y: 300.0, k: 0.02, ..Default::default() };
        assert!(labels(&all, Some(&all[4]), (400.0, 300.0), v, (900.0, 640.0), 16.0).iter().any(|q| q.0 == &all[4]), "what is picked is named");
    }
}
