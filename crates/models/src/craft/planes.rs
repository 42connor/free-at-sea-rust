//! What lands on the sea: the light floatplane, Beriev's MBR-2, Be-12 and Be-200, and the Lun. The flying boats are drawn
//! from the drawings' own frames in the aircraft's metres and brought to size by `s` (three quarters, six tenths), so
//! that a person of true size fits each cockpit; the cockpits themselves are drawn at a person's size.
use super::boats::{GREEN_LAMP, RED_LAMP, WHITE_LAMP};
use super::{mat, met, pane, she, shop::*};
use crate::shapes::Ink;
use fas_draw::Mat;
use glam::{Mat4, Quat, Vec3, vec2, vec3};
use std::{cell::RefCell, collections::BTreeMap, f32::consts::{FRAC_PI_2, PI, TAU}};

const DARK: u32 = 0x26292f;
const FACE: u32 = 0xf2ecd8;
const DIAL: u32 = 0x8f979e;

/// A hull's section: x, keel, chine (half breadth, height), beam, how far the flare rises over the chine, the side's top, the deck on the centreline.
type Frame = [f32; 8];
/// `seen` keeps the sections already worked out: the paint asks for the same ones over and over.
struct Body { f: Vec<Frame>, seen: RefCell<BTreeMap<u32, Frame>>, /// How many rows her skin was last built of.
    rows: std::cell::Cell<u32> }
impl Body {
    /// `deep`: how far under the water her keel goes, drawn down from where the drawings' frames, which stand on it, have it; the sides and deck stay.
    fn new(f: &[Frame], s: f32, deep: f32) -> Self { Self { f: f.iter().map(|f| { let mut f = f.map(|v| v * s); let top = f[6].max(0.1); for j in [1, 3] { f[j] -= deep * (1.0 - f[j] / top).clamp(0.0, 1.0); } f[5] = f[5].min(f[6] - f[3] - 0.01).max(0.0); f }).collect(), seen: RefCell::default(), rows: std::cell::Cell::new(40) } }
    /// The runs of frames between steps (two frames at one place).
    fn runs(&self) -> Vec<&[Frame]> { self.f.chunk_by(|a, b| (b[0] - a[0]).abs() > 1e-4).collect() }
    fn mix(run: &[Frame], x: f32) -> Frame { let mut o = [x; 8]; for (j, o) in o.iter_mut().enumerate().skip(1) { let mut v = [(0.0, 0.0); 32]; let n = run.len().min(32); for (v, f) in v.iter_mut().zip(run) { *v = (f[0], f[j]); } *o = curve(&v[..n], x); } o }
    fn at(&self, x: f32) -> Frame {
        *self.seen.borrow_mut().entry(x.to_bits()).or_insert_with(|| { let r = self.runs(); let run = r.iter().rev().find(|r| x >= r[0][0]).or(r.first()); run.map_or([0.0; 8], |r| Self::mix(r, x)) })
    }
    /// Keel to the middle of the deck, to starboard.
    fn half(f: &Frame, d: u8) -> Vec<Vec3> {
        let [x, keel, cz, cy, beam, flare, side, deck] = *f; let low = cy + flare; let (ns, na) = match d { 0 => (1, 5), 1 => (1, 2), _ => (1, 1) };
        let mut v = vec![vec3(x, keel, 0.0)]; if d == 0 { v.push(vec3(x, keel + (cy - keel) * 0.42, cz * 0.5)); } v.push(vec3(x, cy, cz)); v.push(vec3(x, low, beam));
        v.extend((1..=ns).map(|n| vec3(x, low + (side - low) * n as f32 / ns as f32, beam)));
        v.extend((1..=na).map(|n| { let (s, c) = (n as f32 / na as f32 * FRAC_PI_2).sin_cos(); vec3(x, side + (deck - side) * s, if n == na { 0.0 } else { beam * c }) })); v
    }
    fn ring(f: &Frame, d: u8) -> Vec<Vec3> { let h = Self::half(f, d); let mut v = h.clone(); v.extend(h.iter().rev().skip(1).take(h.len() - 2).map(|p| *p * vec3(1.0, 1.0, -1.0))); v }
    fn skin(&self, d: u8, n: u32) -> Skin {
        self.rows.set(n);
        let (a, b) = (self.f.first().map_or(0.0, |f| f[0]), self.f.last().map_or(1.0, |f| f[0])); let mut out = Skin::default(); let mut last: Option<Vec<Vec3>> = None;
        for run in self.runs() { let (x0, x1) = (run[0][0], run[run.len() - 1][0]); let m = (((x1 - x0) / (b - a) * n as f32).ceil() as u32).max(2); let rows: Vec<Vec<Vec3>> = (0..=m).map(|j| Self::ring(&Self::mix(run, x0 + (x1 - x0) * j as f32 / m as f32), d)).collect();
            // A step's face looks aft: from the section behind it out to the one before it.
            if let Some(l) = last { out = out.and(Skin::grid(&[l, rows[0].clone()], true, 20.0)); } else { out = out.cap(&rows[0], false); }
            out = out.and(Skin::grid(&rows, true, 33.0)); last = rows.last().cloned(); }
        match last { Some(l) => out.cap(&l, true), None => out }
    }
    /// How wide the hull is at (x, y).
    fn wide(&self, x: f32, y: f32) -> f32 { let h = Self::half(&self.at(x), 0); h.windows(2).rev().find(|w| w[0].y <= y && w[1].y >= y).map_or(self.at(x)[4], |w| w[0].lerp(w[1], ((y - w[0].y) / (w[1].y - w[0].y).max(1e-5)).clamp(0.0, 1.0)).z) }
    /// The section above a height, from starboard over to port, in so many even steps.
    fn over(&self, x: f32, y: f32, m: usize) -> Vec<Vec3> {
        let mut h = vec![vec3(x, y, self.wide(x, y))]; h.extend(Self::half(&self.at(x), 0).into_iter().filter(|p| p.y > y + 1e-3)); let p: Vec<Vec3> = h.iter().rev().skip(1).map(|p| *p * vec3(1.0, 1.0, -1.0)).collect(); h.extend(p); let long: f32 = h.windows(2).map(|w| w[0].distance(w[1])).sum();
        (0..=m).map(|j| { let mut l = long * j as f32 / m as f32; for w in h.windows(2) { let d = w[0].distance(w[1]); if l <= d + 1e-4 { return w[0].lerp(w[1], (l / d.max(1e-5)).min(1.0)); } l -= d; } h[h.len() - 1] }).collect()
    }
    /// How far up its side a point is, 0 at the flare to 1 at the shoulder: what livery lines follow.
    /// How far up her side a place is, 0 at the chine and 1 at the deck. It runs straight from row to row of her skin as that does, so that a line painted by it is straight too.
    fn up(&self, p: Vec3) -> f32 { let (low, top) = self.sides(p.x); (p.y - low) / (top - low).max(1e-3) }
    /// How far above the line so far up her side a place is, in metres: nought along the line.
    fn line(&self, p: Vec3, up: f32) -> f32 { let (low, top) = self.sides(p.x); p.y - low - up * (top - low) }
    fn sides(&self, x: f32) -> (f32, f32) {
        let (a, b) = (self.f.first().map_or(0.0, |f| f[0]), self.f.last().map_or(1.0, |f| f[0]));
        let runs = self.runs(); let Some(run) = runs.iter().rev().find(|r| x >= r[0][0]).or(runs.first()) else { return (0.0, 1.0) };
        let (x0, x1) = (run[0][0], run[run.len() - 1][0]); let m = (((x1 - x0) / (b - a) * self.rows.get() as f32).ceil()).max(2.0);
        let t = ((x - x0) / (x1 - x0) * m).clamp(0.0, m); let j = t.floor().min(m - 1.0); let at = |j: f32| { let f = self.at((x0 + (x1 - x0) * j / m).min(x1 - 1e-3)); (f[3] + f[5], f[6]) };
        let (c, d) = (at(j), at(j + 1.0)); let t = t - j; (c.0 + (d.0 - c.0) * t, c.1 + (d.1 - c.1) * t)
    }
}
/// A glazed cockpit let into a hull's back. Heights and places in metres, as built.
struct Cockpit { /// Where its fairing dies into the hull aft, its back wall, the windows' division, the windscreen's head, and its foot.
    fair: f32, back: f32, post: f32, head: f32, foot: f32,
    /// The sill, the roof, the roof's half width against the sill's, the floor.
    sill: f32, top: f32, narrow: f32, floor: f32, seat: Vec3 }
impl Cockpit {
    /// Opens the hull for it.
    fn open(&self, s: Skin) -> Skin { let (a, b, y) = (self.back, self.foot, self.sill); let (lo, hi) = (vec3(a - 0.5, y - 0.3, -9.0), vec3(b + 0.5, y + 9.0, 9.0)); s.cut_in(lo, hi, |p| p.x - a).cut_in(lo, hi, |p| p.x - b).cut_in(lo, hi, |p| p.y - y).keep(|p| !(p.x > a && p.x < b && p.y > y)) }
    fn build(&self, k: &mut K, body: &Body, skin: Ink, frame: Ink, thick: f32) {
        let c = self; let g = pane(k.d); let coarse = k.d > 0;
        let arch = |x: f32, t: f32| { let w = body.wide(x, c.sill); let n = w * c.narrow; let h = (c.top - c.sill) * t; let mut v = vec![vec3(x, c.sill, w), vec3(x, c.sill + h * 0.82, n + (w - n) * 0.12), vec3(x, c.sill + h, n * 0.42)]; let p: Vec<Vec3> = v.iter().rev().map(|p| *p * vec3(1.0, 1.0, -1.0)).collect(); v.extend(p); v };
        let rows = [body.over(c.fair, c.sill, 5), arch(c.back, 0.97), arch(c.post, 1.0), arch(c.head, 0.97), body.over(c.foot, c.sill, 5)];
        k.house(&rows, false, |r, col| { let side = col == 0 || col == 4; match r { 0 => Cell::Solid(skin), 1 if side => Cell::Glass(g), 1 => Cell::Solid(skin), 2 if side => Cell::Glass(g), 2 => Cell::Solid(skin), _ if coarse => Cell::Solid(g), _ => Cell::Glass(g) } }, if coarse { 0.0 } else { thick }, frame, mat(0x59626a), 24.0);
        if k.d > 0 { return; }
        Skin::default().cap(&body.over(c.foot - 0.02, c.sill - 0.01, 12), false).lay(k, |_, _| mat(0x1c1f23));
        // The tub: its floor, sides, the bulkhead behind and what is under the panel.
        let tub = mat(0x565f66); let (wa, wb) = (body.wide(c.back, c.sill) - 0.07, body.wide(c.foot, c.sill) - 0.07); let fl = |w: f32| w.min(body.wide(c.back, c.floor + 0.1) - 0.08);
        let (a, b) = (c.back + 0.02, c.foot - 0.03); let p = |x: f32, y: f32, z: f32| vec3(x, y, z);
        k.quad(p(a, c.floor, -fl(wa)), p(a, c.floor, fl(wa)), p(b, c.floor, fl(wb)), p(b, c.floor, -fl(wb)), mat(0x3d444b));
        k.quad(p(a, c.floor, fl(wa)), p(a, c.sill, wa), p(b, c.sill, wb), p(b, c.floor, fl(wb)), tub); k.quad(p(b, c.floor, -fl(wb)), p(b, c.sill, -wb), p(a, c.sill, -wa), p(a, c.floor, -fl(wa)), tub);
        k.quad(p(a, c.floor, -fl(wa)), p(a, c.top, -wa * 0.9), p(a, c.top, wa * 0.9), p(a, c.floor, fl(wa)), tub.tone(0.9)); k.quad(p(b, c.floor, fl(wb)), p(b, c.sill, wb), p(b, c.sill, -wb), p(b, c.floor, -fl(wb)), tub.tone(0.7));
        // The panel under its glare shield, dials before each seat, levers between them, the seats and yokes.
        let (px, y) = (c.foot - 0.30, c.sill - 0.02); let w = body.wide(px, c.sill) - 0.10; k.bx(p(px + 0.06, y - 0.22, 0.0), vec3(0.12, 0.44, w * 2.0), 0.0, mat(0x2d3238)); k.tilt(p(px + 0.04, y + 0.015, 0.0), Quat::from_rotation_z(-0.06), vec3(0.34, 0.04, w * 2.0 + 0.04), 0.015, mat(0x1c1f23));
        for s in if c.seat.z == 0.0 { &[0.0][..] } else { &[1.0, -1.0] } { let z = c.seat.z.abs() * s; for (dz, dy, r) in [(-0.17, -0.13, 0.055), (0.0, -0.12, 0.065), (0.17, -0.13, 0.055), (-0.09, -0.27, 0.042), (0.09, -0.27, 0.042)] { k.dial(p(px - 0.004, y + dy, z + dz), -Vec3::X, r, mat(FACE), met(DIAL)); } k.seat(vec3(c.seat.x, c.seat.y, z), mat(0x6e4a30), mat(DARK)); k.bx(vec3(c.seat.x, (c.seat.y + c.floor) * 0.5 - 0.07, z), vec3(0.3, (c.seat.y - c.floor - 0.14).max(0.02), 0.3), 0.0, mat(DARK)); k.yoke(vec3(c.seat.x + 0.52, c.seat.y + 0.33, z), mat(0x1c1f23)); }
        if c.seat.z != 0.0 { k.bx(p(px - 0.25, c.seat.y + 0.02, 0.0), vec3(0.55, 0.30, 0.20), 0.02, mat(0x2d3238)); for (n, z) in [-0.05, 0.0, 0.05].into_iter().enumerate() { let t = p(px - 0.28 + 0.02 * n as f32, c.seat.y + 0.33, z); k.bar(p(px - 0.22, c.seat.y + 0.15, z), t, 0.008, 0.008, met(DIAL)); k.ball(t, Vec3::splat(0.02), mat([0xc9302a, 0x1c1f23, 0xe0ac2c][n])); } }
        k.dial(p(px - 0.01, y - 0.08, 0.0), -Vec3::X, 0.04, mat(FACE), met(DIAL));
        // A compass on the shield, low.
        k.ball(p(px + 0.14, y + 0.05, 0.0), vec3(0.035, 0.035, 0.035), mat(0x1c1f23));
    }
}
fn sc(s: f32) -> Mat4 { Mat4::from_scale(Vec3::splat(s)) }
/// Lights at the wingtips and the tail: red to port, green to starboard.
fn lights(k: &mut K, tip: Vec3, tail: Vec3, r: f32) { k.lamp(tip, r, GREEN_LAMP); k.lamp(tip * vec3(1.0, 1.0, -1.0), r, RED_LAMP); k.lamp(tail, r, WHITE_LAMP); }
/// The seam of an aileron or a flap along a wing, on its top.
fn seam(k: &mut K, a: Vec3, b: Vec3, i: Ink) { if k.fine() { k.plank(a, b, 0.035, 0.012, 0.0, i); } }

// ---- The light floatplane ----
pub const PLANE_PROP: Vec3 = vec3(6.36, 3.94, 0.0);
pub const PLANE_RUDDER: Vec3 = vec3(-6.22, 3.0, 0.0);
pub const PLANE_ELEVATOR: Vec3 = vec3(-6.05, 4.62, 0.0);
pub fn plane(k: &mut K) {
    let (yellow, navy, white, dark) = (she(0xf0bf2e), she(0x27406a), she(0xeeede6), mat(DARK));
    // The body: (x, middle, half height up, half height down, half width), squarish aft of the round cowl.
    let st: [(f32, f32, f32, f32, f32); 11] = [(-6.9, 4.50, 0.16, 0.14, 0.07), (-6.0, 4.36, 0.34, 0.30, 0.20), (-4.5, 4.16, 0.58, 0.55, 0.42), (-2.6, 4.02, 0.92, 0.80, 0.70), (-1.2, 3.96, 1.10, 0.92, 0.82), (0.4, 3.94, 1.02, 0.95, 0.84), (1.9, 3.94, 0.76, 0.93, 0.84), (3.2, 3.94, 0.74, 0.90, 0.83), (4.6, 3.94, 0.80, 0.84, 0.84), (5.5, 3.94, 0.80, 0.80, 0.80), (5.95, 3.94, 0.68, 0.68, 0.68)];
    let on = |x: f32, j: usize| { let v: Vec<(f32, f32)> = st.iter().map(|s| (s.0, [s.1, s.2, s.3, s.4][j])).collect(); curve(&v, x) };
    let (n, m) = (k.n(30), (k.n(24) / 2) * 2); let sq = |x: f32| curve(&[(-6.9, 2.0), (-2.0, 2.7), (1.5, 2.8), (3.8, 2.2), (4.6, 2.0)], x);
    let ring = |x: f32| -> Vec<Vec3> { (0..m).map(|i| { let (s, c) = (i as f32 / m as f32 * TAU).sin_cos(); let e = 2.0 / sq(x); let (z, y) = (s.signum() * s.abs().powf(e), -c.signum() * c.abs().powf(e)); vec3(x, on(x, 0) + y * if y > 0.0 { on(x, 1) } else { on(x, 2) }, z * on(x, 3)) }).collect() };
    let rows: Vec<Vec<Vec3>> = (0..=n).map(|j| ring(-6.9 + 12.85 * j as f32 / n as f32)).collect(); let sill = 4.52; let (back, foot, head) = (-0.15f32, 1.78f32, 1.12f32); let line = |x: f32| 3.92 + 0.10 * (-x - 1.0).max(0.0);
    let whole = Skin::grid(&rows, true, 40.0).cap(&rows[0], false).cap(&rows[n as usize], true);
    let mut s = whole.clone().to(k.d, 0, |p| p.y - line(p.x) - 0.16).to(k.d, 0, |p| p.y - line(p.x) + 0.10).cut(|p| p.x - 4.45).to(k.d, 0, |p| p.x - 4.30);
    let (lo, hi) = (vec3(back - 0.3, sill - 0.2, -2.0), vec3(foot + 0.3, 9.0, 2.0)); s = s.cut_in(lo, hi, |p| p.x - back).cut_in(lo, hi, |p| p.x - foot).cut_in(lo, hi, |p| p.y - sill).keep(|p| !(p.x > back && p.x < foot && p.y > sill));
    let d = k.d; s.lay(k, |p, n| { let l = p.y - line(p.x); if n.x > 0.95 { dark } else if p.x > 4.45 { navy } else if d == 0 && p.x > 4.30 { white } else if d == 0 && l > -0.10 && l < 0.16 { navy } else { yellow } });
    // The cockpit's glazing: the windscreen raked up from the cowl to the wing, doors with big windows, the roof under the wing.
    let wide = |x: f32, y: f32| { let t = ((y - on(x, 0)) / on(x, 1)).clamp(0.0, 1.0); on(x, 3) * (1.0 - t.powf(sq(x))).max(0.0).powf(1.0 / sq(x)) }; let top = 5.70;
    let arch = |x: f32, h: f32| { let w = wide(x, sill); let mut v = vec![vec3(x, sill, w), vec3(x, sill + (h - sill) * 0.86, w * 0.84), vec3(x, h, w * 0.46)]; let p: Vec<Vec3> = v.iter().rev().map(|p| *p * vec3(1.0, 1.0, -1.0)).collect(); v.extend(p); v };
    let over = |x: f32| { let w = wide(x, sill); let h = on(x, 0) + on(x, 1); let mut v: Vec<Vec3> = [0.0f32, 0.5, 1.08].iter().map(|a| { let (s, c) = a.sin_cos(); vec3(x, sill + (h - sill) * s, w * c) }).collect(); let p: Vec<Vec3> = v.iter().rev().map(|p| *p * vec3(1.0, 1.0, -1.0)).collect(); v.extend(p); v };
    if k.d < 1 { k.bx(vec3(foot + 0.45, on(foot, 0) + on(foot, 1) - 0.07, 0.0), vec3(0.9, 0.02, 0.8), 0.0, yellow); }
    let g = pane(k.d); let coarse = k.d > 0; let house = [over(-3.3), arch(-1.5, top - 0.04), arch(back, top), arch(head, top - 0.02), over(foot)];
    k.house(&house, false, |r, c| { let side = c == 0 || c == 4; match r { 1 | 2 if side => Cell::Glass(g), 3 if coarse => Cell::Solid(g), 3 => Cell::Glass(g), _ => Cell::Solid(yellow) } }, if coarse { 0.0 } else { 0.020 }, navy, mat(0x7d7466), 28.0);
    if k.d < 1 { for s in SIDES { for x in [-2.55f32, -3.15] { whole.patch(k, vec2(x, 4.48), vec2(0.42, 0.34), 0.09, s, 0.012, she(0x1d2a33)); } whole.patch(k, vec2(-1.1, 3.95), vec2(0.95, 1.10), 0.10, s, 0.008, yellow.tone(0.88)); whole.patch(k, vec2(0.62, 3.95), vec2(0.85, 1.05), 0.10, s, 0.008, yellow.tone(0.88));
        for (n, c) in "FAS7".chars().enumerate() { let x = -4.0 + (n as f32 - 1.5) * 0.36 * s; if let Some((p, nn)) = whole.near(vec3(x - 0.2, 3.5, if s > 0.0 { 0.0 } else { -2.0 }), vec3(x + 0.2, 5.0, if s > 0.0 { 2.0 } else { 0.0 })).reach(vec3(x, 4.62, 0.0), Vec3::Z * s) { k.put(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z * s, nn), p + nn * 0.012), |k| k.figures(&c.to_string(), vec3(0.0, -0.14, 0.0), 0.30, s, navy)); } } }
        // Inside: floor, sides, seats, panel, yoke.
        let fl = 3.62; let wv = 0.74; k.quad(vec3(-1.6, fl, -wv), vec3(-1.6, fl, wv), vec3(1.7, fl, wv), vec3(1.7, fl, -wv), mat(0x4a4238)); let tub = mat(0x7d7466);
        k.quad(vec3(-1.6, fl, wv), vec3(-1.6, sill, wv), vec3(1.7, sill, wv), vec3(1.7, fl, wv), tub); k.quad(vec3(1.7, fl, -wv), vec3(1.7, sill, -wv), vec3(-1.6, sill, -wv), vec3(-1.6, fl, -wv), tub); k.quad(vec3(-1.6, fl, -wv), vec3(-1.6, 5.6, -wv), vec3(-1.6, 5.6, wv), vec3(-1.6, fl, wv), tub.tone(0.85));
        k.quad(vec3(1.7, fl, wv), vec3(1.7, sill, wv), vec3(1.7, sill, -wv), vec3(1.7, fl, -wv), tub.tone(0.5)); Skin::default().cap(&over(foot - 0.02), false).lay(k, |_, _| mat(0x1c1f23));
        k.seat(vec3(0.78, 4.12, 0.0), mat(0x6e4a30), dark); k.bx(vec3(0.78, 3.80, 0.0), vec3(0.3, 0.34, 0.3), 0.0, dark); for z in [-0.4, 0.4] { k.seat(vec3(-0.75, 4.08, z), mat(0x6e4a30), dark); }
        k.bx(vec3(1.55, 4.38, 0.0), vec3(0.14, 0.40, 1.36), 0.02, mat(0x33363c)); k.tilt(vec3(1.56, 4.585, 0.0), Quat::from_rotation_z(-0.08), vec3(0.34, 0.035, 1.40), 0.012, mat(0x1c1f23)); for (z, y, r) in [(-0.22, 4.47, 0.06), (0.0, 4.48, 0.07), (0.22, 4.47, 0.06), (-0.42, 4.44, 0.045), (0.42, 4.44, 0.045), (-0.11, 4.32, 0.04), (0.11, 4.32, 0.04)] { k.dial(vec3(1.472, y, z), -Vec3::X, r, mat(FACE), met(DIAL)); }
        k.yoke(vec3(1.28, 4.43, 0.0), mat(0x1c1f23)); for (n, z) in [0.30, 0.36, 0.42].into_iter().enumerate() { k.bar(vec3(1.48, 4.26, z), vec3(1.34, 4.30, z), 0.008, 0.008, met(DIAL)); k.ball(vec3(1.335, 4.30, z), Vec3::splat(0.02), mat([0xc9302a, 0x1c1f23, 0xe0ac2c][n])); }
    }
    // The radial engine in its cowl: the lip, the dark within, cylinders round the crankcase, an exhaust.
    k.ring(vec3(5.95, 3.94, 0.0), Vec3::X, 0.63, 0.085, 28, 8, navy); k.disc(vec3(5.90, 3.94, 0.0), Vec3::X, 0.62, 20, mat(0x15171a)); if k.d < 1 { for j in 0..9 { let (s, c) = (j as f32 / 9.0 * TAU).sin_cos(); k.bar(vec3(5.96, 3.94 + c * 0.22, s * 0.22), vec3(5.96, 3.94 + c * 0.54, s * 0.54), 0.085, 0.085, met(0x6b7075)); } } k.ball(vec3(6.02, 3.94, 0.0), vec3(0.22, 0.24, 0.24), met(0x8f979e)); k.pipe(&[vec3(4.9, 3.25, 0.55), vec3(4.4, 3.02, 0.62), vec3(3.9, 2.95, 0.64)], 0.09, 8, met(0x7a5a44));
    // The wing over the cabin: yellow, its tips and a band navy; flaps, ailerons; a strut a side down to the body.
    let ribs = [rib(1.40, 5.86, 0.0, 2.45, 0.36), rib(1.40, 5.90, 5.4, 2.45, 0.34), rib(1.25, 5.98, 8.9, 2.05, 0.25), rib(1.00, 6.00, 9.5, 1.55, 0.16)];
    let d = k.d; k.foil_cut(&span(&ribs), false, |s| s.cut(|p| p.z.abs() - 8.35).to(d, 0, |p| p.z.abs() - 7.75).to(d, 0, |p| p.z.abs() - 7.50), |p, _| if p.z.abs() > 8.35 || d == 0 && p.z.abs() > 7.50 && p.z.abs() < 7.75 { navy } else { yellow }); k.foil(&[rib(0.9, 5.62, -0.62, 1.9, 0.1), rib(0.9, 5.62, 0.62, 1.9, 0.1)], false, |_, _| yellow);
    k.both(|k| { for (x, hx) in [(0.95f32, 0.70f32), (-0.55, -0.35)] { k.foil(&[rib(x + 0.12, 3.22, 0.0, 0.26, 0.09), rib(hx + 0.12, 5.80, 0.0, 0.24, 0.08)].map(|mut r| { r.at.z = if r.at.y < 4.0 { 0.80 } else { 4.70 }; r }), true, |_, _| yellow); } k.bar(vec3(0.85, 4.8, 3.1), vec3(0.75, 5.75, 3.1), 0.03, 0.03, yellow); k.plank(vec3(0.95, 3.23, 0.80), vec3(-0.55, 3.23, 0.80), 0.12, 0.14, 0.0, yellow.tone(0.9));
        seam(k, vec3(-0.40, 6.02, 0.9), vec3(-0.40, 6.06, 4.9), navy); seam(k, vec3(-0.40, 6.06, 5.1), vec3(-0.30, 6.08, 8.2), navy); seam(k, vec3(-0.40, 6.06, 5.0), vec3(-1.02, 5.93, 5.0), navy); });
    if k.d < 1 { for s in SIDES { k.put(Mat4::from_translation(vec3(0.15, 6.115, s * 6.3)) * Mat4::from_rotation_y(-FRAC_PI_2) * Mat4::from_rotation_x(-FRAC_PI_2), |k| k.figures(if s > 0.0 { "7" } else { "F" }, vec3(0.0, -0.5, 0.0), 1.0, 1.0, navy)); } }
    // The tail: fin with its fillet, tailplane with struts; their moving parts are pieces.
    k.foil_cut(&[rib(-3.6, 4.70, 0.0, 2.6, 0.08), rib(-4.72, 5.05, 0.0, 1.50, 0.15), rib(-5.25, 6.35, 0.0, 1.0, 0.11), rib(-5.42, 6.55, 0.0, 0.76, 0.05)], true, |s| s.cut(|p| p.y - 6.0), |p, _| if p.y > 6.0 { navy } else { yellow });
    k.foil(&span(&[rib(-4.75, 4.62, 0.0, 1.30, 0.16), rib(-5.15, 4.62, 2.75, 0.92, 0.10)]), false, |_, _| yellow); k.both(|k| k.bar(vec3(-5.4, 4.12, 0.22), vec3(-5.5, 4.58, 1.7), 0.03, 0.03, yellow)); lights(k, vec3(0.5, 6.0, 9.68), vec3(-6.98, 4.52, 0.0), 0.06); k.lamp(vec3(-5.85, 6.62, 0.0), 0.06, RED_LAMP);
    // The floats: boat-hulled, stepped, white over navy, with a walkway on top, on their struts and spreader bars.
    let float = Body::new(&[[-4.35, 0.42, 0.16, 0.46, 0.20, 0.02, 0.74, 0.80], [-3.0, 0.04, 0.34, 0.20, 0.38, 0.04, 0.80, 0.92], [-0.4, -0.22, 0.42, 0.02, 0.46, 0.04, 0.86, 0.98], [-0.4, -0.42, 0.42, -0.14, 0.46, 0.05, 0.86, 0.98], [2.0, -0.45, 0.42, -0.14, 0.46, 0.05, 0.86, 0.98], [3.9, -0.30, 0.36, 0.06, 0.40, 0.04, 0.88, 0.99], [5.0, 0.16, 0.20, 0.40, 0.24, 0.03, 0.90, 0.97], [5.45, 0.60, 0.03, 0.70, 0.05, 0.01, 0.88, 0.91]], 1.0, 0.0);
    let skin = float.skin(k.d.max(1), if k.d == 2 { 2 } else { k.n(18) }).to(k.d, 1, |p| p.y - 0.13);
    for s in SIDES { k.move_to(vec3(0.0, 0.0, s * 3.02), |k| { skin.lay(k, |p, _| if d < 2 && p.y < 0.13 { navy } else { white }); k.bx(vec3(0.4, 0.985, 0.0), vec3(3.4, 0.02, 0.42), 0.0, mat(0x3a3f47)); k.bx(vec3(-4.45, 0.35, 0.0), vec3(0.30, 0.75, 0.035), 0.0, navy); cleat(k, vec3(4.2, 1.0, 0.0)); cleat(k, vec3(-3.2, 0.92, 0.0)); for x in [-1.8f32, 3.0] { k.drum(vec3(x, 0.95, 0.0), 0.09, 0.05, 6, navy); } }); }
    let strut = met(0xb4bbc1); k.both(|k| { let z = 2.95; for (x, y, hx, hz) in [(2.55f32, 0.96f32, 2.1f32, 0.62f32), (-1.35, 0.94, -0.75, 0.62)] { k.must(2, |k| k.plank(vec3(x, y, z), vec3(hx, 3.14, hz), 0.05, 0.14, 0.0, strut)); } k.plank(vec3(2.45, 0.98, z), vec3(-0.75, 3.12, 0.62), 0.04, 0.09, 0.0, strut); for n in 0..4 { let t = 0.2 + n as f32 * 0.2; let p = vec3(-1.35, 0.94, z).lerp(vec3(-0.75, 3.14, 0.62), t); k.bar(p - Vec3::X * 0.02, p + vec3(0.34, 0.0, 0.0), 0.014, 0.014, strut); } });
    for x in [2.3, -1.2] { k.bar(vec3(x, 0.84, -2.75), vec3(x, 0.84, 2.75), 0.05, 0.05, strut); }
    k.bar(vec3(-0.2, 6.02, 0.0), vec3(-0.35, 6.45, 0.0), 0.012, 0.006, dark); k.bar(vec3(-0.35, 6.4, 0.0), vec3(-5.4, 6.5, 0.0), 0.004, 0.004, dark);
}
fn cleat(k: &mut K, at: Vec3) { k.bx(at + Vec3::Y * 0.02, vec3(0.06, 0.05, 0.04), 0.0, met(0xb4bbc1)); k.bar(at + vec3(-0.1, 0.05, 0.0), at + vec3(0.1, 0.05, 0.0), 0.014, 0.014, met(0xb4bbc1)); }
pub fn plane_prop(k: &mut K) { k.prop(Prop { blades: 3, r: 1.55, chord: 0.24, hub: 0.17, nose: 1.0, blade: mat(0x2a2d33), tip: mat(0xf0bf2e), spin: met(0xc3c9ce) }); }
/// The rudder about its hinge, y from the hull's own waterline less the pivot's.
pub fn plane_rudder(k: &mut K) { let (y, n) = (she(0xf0bf2e), she(0x27406a)); let p = PLANE_RUDDER.y; k.foil_cut(&[rib(0.02, 4.42 - p, 0.0, 0.72, 0.09), rib(0.0, 5.05 - p, 0.0, 0.86, 0.13), rib(0.0, 6.35 - p, 0.0, 0.62, 0.10), rib(-0.02, 6.55 - p, 0.0, 0.42, 0.05)], true, |s| s.cut(|q| q.y + p - 6.0), |q, _| if q.y + p > 6.0 { n } else { y }); }
pub fn plane_elevator(k: &mut K) { for s in SIDES { let r = [rib(0.0, 0.0, 0.22 * s, 0.55, 0.12), rib(-0.02, 0.0, 2.6 * s, 0.50, 0.09), rib(-0.04, 0.0, 2.80 * s, 0.34, 0.04)]; k.foil(&r, false, |_, _| she(0xf0bf2e)); } }

// ---- The MBR-2 ----
const MBR: [Frame; 12] = [
    [-6.75, 1.5, 0.1, 1.52, 0.14, 0.02, 1.64, 1.74], [-5.5, 1.15, 0.3, 1.22, 0.36, 0.05, 1.58, 1.74], [-3.5, 0.72, 0.62, 0.86, 0.72, 0.1, 1.52, 1.78], [-1.6, 0.4, 0.86, 0.55, 0.94, 0.12, 1.5, 1.82], [0.0, 0.24, 0.92, 0.44, 1.0, 0.12, 1.5, 1.84],
    [0.0, 0.0, 0.95, 0.3, 1.0, 0.12, 1.5, 1.84], [2.0, 0.0, 0.95, 0.3, 1.0, 0.12, 1.5, 1.86], [3.1, 0.01, 0.95, 0.31, 0.99, 0.12, 1.5, 1.86], [5.0, 0.12, 0.85, 0.38, 0.92, 0.1, 1.48, 1.78], [5.85, 0.3, 0.70, 0.52, 0.78, 0.08, 1.42, 1.68], [6.4, 0.6, 0.45, 0.74, 0.52, 0.06, 1.35, 1.55], [6.75, 1.0, 0.1, 1.05, 0.14, 0.02, 1.25, 1.35],
];
pub const MBR_PROP: Vec3 = vec3(-1.98, 4.25, 0.0);
pub const MBR_RUDDER: Vec3 = vec3(-6.02, 1.9, 0.0);
pub const MBR_ELEVATOR: Vec3 = vec3(-6.40, 3.5, 0.0);
pub fn mbr2(k: &mut K) {
    let b = Body::new(&MBR, 1.0, 0.6); let (olive, pale, cream, red, dark, wood, leather) = (mat(0x66734f), mat(0xaebfcb), mat(0xf2ead0), mat(0xc22e22), mat(DARK), she(0x8a5a32), mat(0x6b4530));
    let holes: [(f32, f32, f32); 2] = [(1.98, 3.06, 0.43), (5.03, 5.80, 0.34)];
    let whole = b.skin(k.d, k.n(32)); let mut s = whole.clone().to(k.d, 1, |p| b.line(p, 0.30)).to(k.d, 0, |p| b.line(p, 0.37)); if k.d < 1 { for (a, f, w) in holes { let (lo, hi) = (vec3(a - 0.2, 1.4, -1.0), vec3(f + 0.2, 9.0, 1.0)); s = s.cut_in(lo, hi, |p| p.x - a).cut_in(lo, hi, |p| p.x - f).cut_in(lo, hi, |p| p.z - w).cut_in(lo, hi, |p| p.z + w).keep(|p| !(p.x > a && p.x < f && p.z.abs() < w && p.y > 1.4)); } }
    let d = k.d; s.lay(k, |p, _| { let u = b.up(p); if d > 1 { olive } else if u < 0.30 { pale } else if d == 0 && u < 0.37 { cream } else { olive } });
    // Two open cockpits let into her back: coamings padded in leather, tubs within, the pilot's panel and wheel, a little screen.
    if k.d < 1 { for (n, (a, f, w)) in holes.into_iter().enumerate() { let y = |x: f32, z: f32| { let q = b.at(x); let t = (z / q[4]).clamp(0.0, 1.0); q[6] + (q[7] - q[6]) * (1.0 - t * t).sqrt() }; let fl = if n == 0 { 0.62 } else { 0.85 }; let tub = mat(0x7a6b50); let (c, d, e, g) = (vec3(a, y(a, w), w), vec3(f, y(f, w), w), vec3(f, y(f, w), -w), vec3(a, y(a, w), -w)); let dn = |p: Vec3| p.with_y(fl); k.quad(dn(c), c, d, dn(d), tub); k.quad(dn(d), d, e, dn(e), tub.tone(0.8)); k.quad(dn(e), e, g, dn(g), tub); k.quad(dn(g), g, c, dn(c), tub.tone(0.85)); k.quad(dn(g), dn(c), dn(d), dn(e), mat(0x5a4630)); k.bx(vec3(f + 0.14, y(f, w) - 0.01, 0.0), vec3(0.32, 0.02, w * 1.8), 0.0, olive); let up = Vec3::Y * 0.012; let (ca, cf) = (vec3(a, y(a, 0.0), 0.0), vec3(f, y(f, 0.0), 0.0)); for q in [[g, ca, c], [d, cf, e]] { k.pipe(&q.map(|p| p + up), 0.035, 7, leather); } k.pipe(&[c + up, d + up], 0.035, 7, leather); k.pipe(&[e + up, g + up], 0.035, 7, leather); } }
    let seat = vec3(2.40, 1.45, 0.0); k.seat(seat, leather, dark); k.bx(vec3(2.4, 1.0, 0.0), vec3(0.26, 0.74, 0.26), 0.0, mat(0x5a4630)); if k.d < 1 { k.bx(vec3(3.00, 1.58, 0.0), vec3(0.06, 0.36, 0.80), 0.0, dark); for (z, y, r) in [(-0.22, 1.66, 0.06), (0.0, 1.67, 0.07), (0.22, 1.66, 0.06), (-0.12, 1.50, 0.04), (0.12, 1.50, 0.04)] { k.dial(vec3(2.965, y, z), -Vec3::X, r, mat(FACE), met(0xd6a842)); } k.wheel(vec3(2.84, 1.76, 0.0), vec3(-0.96, 0.28, 0.0), 0.16, wood, met(0xd6a842), 4); k.bar(vec3(2.72, 1.22, -0.34), vec3(2.66, 1.42, -0.34), 0.012, 0.012, met(DIAL)); k.ball(vec3(2.66, 1.43, -0.34), Vec3::splat(0.026), red); }
    let (a, m, u, w) = (vec3(3.22, 1.855, 0.0), vec3(3.10, 1.80, 0.34), vec3(3.04, 2.10, 0.0), vec3(2.96, 2.06, 0.31)); let f = vec3(1.0, 1.0, -1.0); for q in [Vec3::ONE, f] { k.sheet(a * q, m * q, w * q, u * q, super::glass()); k.pipe(&[u * q, w * q, m * q], 0.010, 5, dark); } k.bar(a, u, 0.008, 0.008, dark);
    if k.d < 1 { k.ring(vec3(5.42, 1.80, 0.0), Vec3::Y, 0.36, 0.035, 20, 6, olive.tone(0.8)); } k.drum(vec3(6.22, 1.50, 0.0), 0.05, 0.2, 8, dark); k.drum(vec3(6.22, 1.69, 0.0), 0.08, 0.04, 8, dark);
    // The pylon, the wing on it over the hull, and its struts.
    k.foil(&[rib(1.95, 1.72, 0.0, 2.5, 0.60), rib(1.75, 3.0, 0.0, 2.7, 0.46)], true, |_, _| olive);
    let ribs = [rib(1.6, 3.08, 0.0, 2.9, 0.42), rib(1.6, 3.12, 6.0, 2.85, 0.36), rib(1.5, 3.14, 8.7, 2.5, 0.27), rib(1.2, 3.14, 9.35, 1.7, 0.15)]; k.foil(&span(&ribs), false, |_, n| if n.y > -0.15 { olive } else { pale });
    k.both(|k| { for (x, hx) in [(1.4, 1.25), (-0.6, -0.80)] { k.must(1, |k| k.plank(vec3(x, 1.42, 0.97), vec3(hx, 3.02, 3.6), 0.05, 0.11, 0.0, dark)); } k.bar(vec3(1.4, 1.42, 0.97), vec3(-0.80, 3.02, 3.6), 0.014, 0.014, dark); k.bar(vec3(-0.6, 1.42, 0.97), vec3(1.25, 3.02, 3.6), 0.014, 0.014, dark); seam(k, vec3(-0.50, 3.265, 5.2), vec3(-0.45, 3.24, 8.6), olive.tone(0.6)); seam(k, vec3(-0.50, 3.265, 5.2), vec3(-1.2, 3.19, 5.2), olive.tone(0.6)); for z in [1.8, 3.2, 4.6, 6.0, 7.4] { if k.fine() { k.plank(vec3(1.2, 3.335, z), vec3(-0.45, 3.28, z), 0.05, 0.012, 0.0, olive.tone(0.9)); } }
        // A float under each wing on its struts.
        k.pod(vec3(0.7, 0.34, 6.3), &[(-1.45, 0.0), (-1.2, 0.12), (-0.7, 0.25), (0.1, 0.33), (0.8, 0.31), (1.25, 0.17), (1.45, 0.0)], 0.95, 0.80, 14, pale); k.bx(vec3(0.75, 0.64, 6.3), vec3(1.5, 0.03, 0.16), 0.0, olive); for (x, hx) in [(1.2, 1.0), (0.2, 0.0)] { k.must(1, |k| k.plank(vec3(x, 0.58, 6.3), vec3(hx, 2.98, 6.15), 0.04, 0.09, 0.0, dark)); } k.bar(vec3(1.2, 0.58, 6.3), vec3(0.0, 2.98, 6.15), 0.014, 0.014, dark); k.bar(vec3(0.7, 0.6, 6.3), vec3(0.8, 2.98, 4.2), 0.02, 0.02, dark); });
    for s in SIDES { let at = vec3(0.35, 3.345, s * 5.2); if k.d < 1 { k.put(Mat4::from_translation(at) * Mat4::from_rotation_y(-FRAC_PI_2) * Mat4::from_rotation_x(-FRAC_PI_2), |k| { k.star(vec3(0.0, 0.0, 0.0), 0.78, 1.0, cream); k.star(vec3(0.0, 0.0, 0.012), 0.64, 1.0, red); }); } }
    // Over it all the engine: a long cowl, a square radiator with its shutters, exhaust stubs, N-struts, an oil tank.
    let cowl = [(-1.72f32, 0.10f32, 0.10f32), (-1.5, 0.26, 0.24), (-0.8, 0.44, 0.36), (0.6, 0.54, 0.42), (2.0, 0.56, 0.44), (2.42, 0.50, 0.40)]; let cr = |x: f32, j: usize| { let v: Vec<(f32, f32)> = cowl.iter().map(|c| (c.0, if j == 0 { c.1 } else { c.2 })).collect(); curve(&v, x) }; let (n, m) = (k.n(12), k.n(18));
    let rows: Vec<Vec<Vec3>> = (0..=n).map(|j| { let x = -1.72 + 4.14 * j as f32 / n as f32; (0..m).map(|i| { let (s, c) = (i as f32 / m as f32 * TAU).sin_cos(); let e = 0.72; vec3(x, 4.25 - c.signum() * c.abs().powf(e) * cr(x, 0), s.signum() * s.abs().powf(e) * cr(x, 1)) }).collect() }).collect(); Skin::grid(&rows, true, 44.0).cap(&rows[0], false).cap(&rows[n as usize], true).to(k.d, 0, |p| p.y - 4.25 + 0.16).lay(k, |p, n| if n.x > 0.95 { mat(0x1c1f23) } else if p.y < 4.09 { olive.tone(0.85) } else { olive });
    if k.fine() { for j in 0..7 { k.bx(vec3(2.435, 3.90 + j as f32 * 0.115, 0.0), vec3(0.03, 0.028, 0.70), 0.0, met(0x8f979e)); } } k.bx(vec3(2.43, 4.25, 0.0), vec3(0.04, 0.92, 0.05), 0.0, met(0x8f979e)); k.both(|k| { for n in 0..6 { let x = 1.75 - n as f32 * 0.34; k.pipe(&[vec3(x, 4.36, cr(x, 1) * 0.95), vec3(x - 0.02, 4.37, cr(x, 1) + 0.07), vec3(x - 0.14, 4.39, cr(x, 1) + 0.12)], 0.036, 6, met(0x5a4a40)); } for (x0, x1) in [(1.65, 1.55), (-0.35, -0.45), (1.65, -0.45)] { k.plank(vec3(x0, 3.28, 0.40), vec3(x1, 3.80, 0.32), 0.04, 0.08, 0.0, dark); } });
    // The tall fin with its star, the tailplane braced high on it, wires from a mast on the wing.
    k.foil(&[rib(-4.1, 1.72, 0.0, 2.2, 0.12), rib(-4.85, 2.1, 0.0, 1.25, 0.20), rib(-5.50, 5.0, 0.0, 0.62, 0.12), rib(-5.62, 5.28, 0.0, 0.46, 0.05)], true, |_, _| olive); let tp = [rib(-5.1, 3.5, 0.0, 1.32, 0.16), rib(-5.40, 3.5, 2.7, 1.02, 0.10)]; k.foil(&span(&tp), false, |_, n| if n.y > -0.15 { olive } else { pale }); k.both(|k| { k.plank(vec3(-5.1, 1.60, 0.30), vec3(-5.7, 3.46, 1.75), 0.03, 0.07, 0.0, dark); k.bar(vec3(-5.6, 4.6, 0.04), vec3(-5.7, 3.56, 1.9), 0.010, 0.010, dark); });
    k.bar(vec3(0.95, 3.24, 0.0), vec3(0.9, 4.95, 0.0), 0.02, 0.012, dark); for p in [vec3(-5.6, 5.22, 0.0), vec3(0.4, 3.28, 7.8), vec3(0.4, 3.28, -7.8)] { k.bar(vec3(0.9, 4.92, 0.0), p, 0.005, 0.005, dark); }
    if k.d < 1 { for s in SIDES { whole.patch(k, vec2(-2.6, 1.25), vec2(0.34, 0.24), 0.10, s, 0.012, she(0x1d2a33)); if let Some((p, n)) = whole.reach(vec3(4.1, 1.22, 0.0), Vec3::Z * s) { k.put(Mat4::from_translation(p + n * 0.016), |k| k.figures("2", vec3(0.0, -0.22, 0.0), 0.48, s, cream)); } } }
    lights(k, vec3(0.9, 3.14, 9.50), vec3(-6.80, 1.72, 0.0), 0.06);
}
pub fn mbr_prop(k: &mut K) { k.prop(Prop { blades: 4, r: 1.50, chord: 0.25, hub: 0.17, nose: -1.0, blade: she(0x9a6a3c), tip: mat(0xe8b93a), spin: mat(0x66734f) }); }
pub fn mbr_rudder(k: &mut K) { let i = mat(0x66734f); let p = MBR_RUDDER.y; k.foil(&[rib(0.0, 1.80 - p, 0.0, 0.62, 0.12), rib(0.02, 3.2 - p, 0.0, 0.86, 0.13), rib(-0.04, 4.8 - p, 0.0, 0.70, 0.10), rib(-0.10, 5.28 - p, 0.0, 0.40, 0.05)], true, |_, _| i); for s in SIDES { let z = s * 0.075; k.star(vec3(-0.36, 3.95 - p, z), 0.36, s, mat(0xf2ead0)); k.star(vec3(-0.36, 3.95 - p, z + s * 0.008), 0.29, s, mat(0xc22e22)); } }
pub fn mbr_elevator(k: &mut K) { for s in SIDES { k.foil(&[rib(0.0, 0.0, 0.42 * s, 0.46, 0.11), rib(0.0, 0.0, 2.55 * s, 0.42, 0.08), rib(-0.04, 0.0, 2.8 * s, 0.26, 0.04)], false, |_, n| if n.y > -0.15 { mat(0x66734f) } else { mat(0xaebfcb) }); } }

/// A turned nacelle's line: thickest before its middle, its mouth open.
fn float(k: &mut K, at: Vec3, long: f32, r: f32, i: Ink, cap: Ink) {
    let b = [(-0.5f32, 0.0f32), (-0.44, 0.28), (-0.25, 0.72), (0.05, 1.0), (0.28, 0.94), (0.42, 0.55), (0.5, 0.0)]; k.pod(at, &b.map(|p| (p.0 * long, p.1 * r)), 0.95, 0.82, 14, i); k.bx(at + vec3(long * 0.06, r * 0.93, 0.0), vec3(long * 0.46, 0.03, r * 0.4), 0.0, cap); k.plank(at + vec3(-long * 0.1, -r * 0.93, 0.0), at + vec3(long * 0.36, -r * 0.72, 0.0), 0.05, 0.09, 0.0, i.tone(0.7));
}

// ---- The Be-12 ----
const BE12: [Frame; 13] = [
    [-15.0, 4.0, 0.1, 4.05, 0.16, 0.02, 4.35, 4.45], [-13.0, 3.2, 0.45, 3.32, 0.55, 0.05, 4.3, 4.72], [-10.0, 2.15, 0.9, 2.3, 1.0, 0.1, 4.1, 4.72], [-6.0, 1.0, 1.25, 1.18, 1.36, 0.15, 3.8, 4.5], [-1.5, 0.42, 1.42, 0.74, 1.5, 0.18, 3.6, 4.38],
    [-1.5, 0.0, 1.42, 0.4, 1.5, 0.18, 3.6, 4.38], [2.5, 0.0, 1.45, 0.36, 1.52, 0.18, 3.55, 4.36], [6.0, 0.03, 1.45, 0.38, 1.5, 0.17, 3.5, 4.2], [8.8, 0.1, 1.4, 0.44, 1.46, 0.16, 3.35, 4.02], [11.65, 0.33, 1.25, 0.63, 1.34, 0.14, 2.95, 3.62], [13.2, 0.85, 0.95, 1.05, 1.04, 0.1, 2.65, 3.26], [14.5, 1.5, 0.5, 1.62, 0.6, 0.06, 2.35, 2.84], [15.2, 2.0, 0.1, 2.05, 0.14, 0.02, 2.2, 2.36],
];
pub const BE12_S: f32 = 0.75;
pub const BE12_PROPS: [Vec3; 2] = [vec3(5.66, 4.69, 3.45), vec3(5.66, 4.69, -3.45)];
pub const BE12_RUDDERS: [Vec3; 2] = [vec3(-9.45, 4.5, 3.75), vec3(-9.45, 4.5, -3.75)];
pub fn be12(k: &mut K) {
    let s = BE12_S; let b = Body::new(&BE12, s, 0.9); let (light, under, bottom, blue, rescue, dark) = (she(0xdcdfe2), she(0xb9bfc5), mat(0x757c84), she(0x35507a), she(0xe8602a), mat(DARK)); let glaze = she(0x1b2832);
    let c = Cockpit { fair: 4.7, back: 6.75, post: 7.35, head: 8.12, foot: 8.74, sill: 2.60, top: 3.52, narrow: 0.74, floor: 1.60, seat: vec3(7.61, 2.06, -0.47) };
    let whole = b.skin(k.d, k.n(30)); let d = k.d; let mut h = c.open(whole.clone()).to(d, 0, |p| b.line(p, 0.42)).to(d, 0, |p| b.line(p, 0.51)).to(d, 1, |p| b.line(p, 0.02)).cut(|p| p.x + 7.4 * s).cut(|p| p.x + 5.6 * s); if d < 2 { h = h.cut_in(vec3(8.6, 0.0, -9.0), Vec3::splat(99.0), |p| p.x - 13.1 * s).cut_in(vec3(8.0, 0.0, -9.0), Vec3::splat(99.0), |p| p.y - 2.36 - (9.8 - p.x).max(0.0) * 0.12).cut_in(vec3(8.0, 0.0, -9.0), Vec3::splat(99.0), |p| p.x - c.foot); }
    h.lay(k, |p, _| { let u = b.up(p); if d < 2 && u < 0.02 { bottom } else if d < 2 && p.x > 13.1 * s && u > 0.42 && p.y < 2.36 { glaze } else if d < 2 && p.x > c.foot && p.y > 2.36 + (9.8 - p.x).max(0.0) * 0.12 { mat(0x33383e) } else if p.x > -7.4 * s && p.x < -5.6 * s { rescue } else if d == 0 && u > 0.42 && u < 0.51 { blue } else { light } });
    c.build(k, &b, light, mat(0x3c434a), 0.020);
    if k.d < 1 { for q in SIDES { for x in [-0.6, 0.6, 1.8, 3.0] { whole.patch(k, vec2(x * s, 2.82 * s), vec2(0.36, 0.36), 0.18, q, 0.012, glaze); } if let Some((p, _)) = whole.reach(vec3(-3.4 * s, 3.1 * s, 0.0), Vec3::Z * q) { k.ball(p - vec3(0.0, 0.0, q * 0.06), vec3(0.36, 0.32, 0.20), glaze); } if let Some((p, n)) = whole.reach(vec3(5.2, 1.35, 0.0), Vec3::Z * q) { k.put(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z * q, n), p + n * 0.015), |k| k.figures("12", vec3(0.0, -0.3, 0.0), 0.62, q, blue)); } } whole.patch(k, vec2(-8.9 * s, 3.0 * s), vec2(0.62, 1.02), 0.12, -1.0, 0.012, light.tone(0.78));
        // Ribs in the navigator's glazed nose.
        for x in [13.6 * s, 14.2 * s] { k.both(|k| { let v: Vec<Vec3> = [0.35f32, 0.6, 0.8, 0.95].iter().map(|t| { let f = b.at(x); let y = f[3] + f[5] + (f[6] - f[3] - f[5]) * t; vec3(x, y, b.wide(x, y) + 0.008) }).collect(); k.pipe(&v, 0.016, 4, light); }); } }
    k.put(sc(s), |k| {
        // The gull wing, kinked up to its engines and out level, orange bands near the tips.
        let w = [rib(3.2, 3.9, 0.0, 5.0, 0.9), rib(3.15, 4.35, 1.6, 4.9, 0.82), rib(3.0, 5.38, 4.6, 4.6, 0.7), rib(2.4, 5.12, 11.0, 3.2, 0.42), rib(1.75, 4.96, 14.6, 2.0, 0.22)];
        k.foil_cut(&span(&w), false, |s| s.cut(|p| p.z.abs() - 12.2).cut(|p| p.z.abs() - 13.5), |p, n| if p.z.abs() > 12.2 && p.z.abs() < 13.5 { rescue } else if n.y > -0.15 { light } else { under });
        k.both(|k| {
            let (y, z) = (6.25, 4.6); k.pod(vec3(0.0, y, z), &[(-2.5, 0.0), (-2.3, 0.18), (-1.2, 0.5), (1.5, 0.78), (4.6, 0.84), (6.4, 0.78), (7.1, 0.62), (7.3, 0.5)], 1.0, 0.95, 18, light); k.ring(vec3(7.1, y, z), Vec3::X, 0.60, 0.07, 18, 6, under); k.disc(vec3(7.31, y, z), Vec3::X, 0.50, 16, dark); k.ball(vec3(6.5, 5.52, z), vec3(0.62, 0.26, 0.40), dark); k.ball(vec3(6.2, 5.50, z), vec3(0.95, 0.30, 0.46), light); k.pipe(&[vec3(1.6, 6.5, z + 0.62), vec3(0.6, 6.62, z + 0.86), vec3(-0.3, 6.68, z + 0.95)], 0.2, 10, met(0x5a4a40)); k.plank(vec3(5.8, 7.05, z), vec3(4.6, 7.10, z), 0.16, 0.14, 0.0, under); if k.fine() { for x in [1.9, 4.4] { k.ring(vec3(x, y, z), Vec3::X, curve(&[(1.5, 0.78), (4.6, 0.84)], x) * 0.975, 0.02, 18, 3, under); } }
            float(k, vec3(1.5, 0.62, 11.4), 4.7, 0.58, light, rescue); k.foil(&[rib(2.6, 0.95, 11.4, 1.6, 0.18), rib(2.6, 4.95, 11.4, 1.8, 0.16)], true, |_, _| light); k.bar(vec3(1.4, 1.0, 11.4), vec3(1.0, 4.9, 10.0), 0.05, 0.05, dark);
            seam(k, vec3(-1.05, 5.43, 5.8), vec3(-0.35, 5.22, 11.0), under.tone(0.6)); seam(k, vec3(-0.35, 5.22, 11.2), vec3(0.0, 5.08, 14.2), under.tone(0.6)); seam(k, vec3(-0.35, 5.22, 11.1), vec3(-0.8, 5.12, 11.1), under.tone(0.6));
            k.foil_cut(&[rib(-10.4, 4.7, 5.0, 1.75, 0.20), rib(-10.0, 6.0, 5.0, 2.45, 0.28), rib(-10.5, 7.0, 5.0, 1.95, 0.22), rib(-11.1, 7.5, 5.0, 1.15, 0.10)], true, |s| s.cut(|p| p.y - 6.75), |p, _| if p.y > 6.75 { rescue } else { light });
        });
        // The tail: a fairing, the tailplane rising to a fin at each end.
        k.foil(&[rib(-8.6, 4.5, 0.0, 4.8, 0.3), rib(-9.9, 5.05, 0.0, 3.6, 0.5)], true, |_, _| light); k.foil(&span(&[rib(-10.3, 4.95, 0.0, 3.2, 0.36), rib(-11.1, 6.05, 5.0, 2.3, 0.20)])[1..4], false, |_, n| if n.y > -0.15 { light } else { under }); k.ball(vec3(5.0, 4.38, 0.0), vec3(0.16, 0.12, 0.12), Ink::new(RED_LAMP, Mat::Lamp)); k.bar(vec3(4.2, 4.3, 0.0), vec3(3.9, 5.5, 0.0), 0.04, 0.02, dark); k.bar(vec3(3.9, 5.45, 0.0), vec3(-10.2, 5.4, 0.0), 0.008, 0.008, dark);
        lights(k, vec3(1.3, 4.96, 14.86), vec3(-15.05, 4.25, 0.0), 0.10);
    });
}
pub fn be12_prop(k: &mut K) { k.prop(Prop { blades: 4, r: 1.80, chord: 0.34, hub: 0.33, nose: 1.0, blade: mat(0x2a2d33), tip: mat(0xe8b93a), spin: she(0xb0b6bc) }); }
pub fn be12_rudder(k: &mut K) { let (i, r) = (she(0xdcdfe2), she(0xe8602a)); let p = BE12_RUDDERS[0].y; let s = BE12_S; k.foil_cut(&[rib(0.30, 4.72 * s - p, 0.0, 0.62, 0.13), rib(0.02, 6.0 * s - p, 0.0, 0.70, 0.15), rib(0.05, 7.0 * s - p, 0.0, 0.56, 0.12), rib(0.15, 7.5 * s - p, 0.0, 0.30, 0.05)], true, |k| k.cut(|q| q.y + p - 6.75 * s), |q, _| if q.y + p > 6.75 * s { r } else { i }); }

// ---- The Be-200 ----
const BE200: [Frame; 14] = [
    [-16.0, 3.55, 0.1, 3.6, 0.14, 0.02, 3.85, 3.98], [-13.5, 2.65, 0.5, 2.8, 0.6, 0.05, 3.85, 4.34], [-9.5, 1.55, 1.05, 1.75, 1.2, 0.1, 3.55, 4.42], [-5.0, 0.68, 1.4, 0.98, 1.5, 0.15, 3.2, 4.36], [-1.6, 0.38, 1.45, 0.72, 1.52, 0.15, 3.1, 4.32],
    [-1.6, 0.0, 1.45, 0.4, 1.52, 0.15, 3.1, 4.32], [4.0, 0.0, 1.47, 0.36, 1.52, 0.15, 3.1, 4.3], [9.0, 0.06, 1.42, 0.4, 1.48, 0.14, 3.0, 4.24], [11.2, 0.16, 1.36, 0.48, 1.44, 0.13, 2.95, 4.14], [13.05, 0.54, 1.13, 0.83, 1.23, 0.11, 2.6, 3.50], [14.2, 0.98, 0.86, 1.18, 0.96, 0.09, 2.45, 3.18], [15.1, 1.48, 0.55, 1.62, 0.64, 0.06, 2.38, 2.92], [15.7, 1.88, 0.28, 1.98, 0.34, 0.03, 2.36, 2.68], [16.05, 2.2, 0.05, 2.24, 0.07, 0.01, 2.34, 2.44],
];
pub const BE200_S: f32 = 0.75;
pub const BE200_RUDDER: Vec3 = vec3(-10.35, 5.0, 0.0);
pub const BE200_ELEVATOR: Vec3 = vec3(-11.63, 6.54, 0.0);
pub fn be200(k: &mut K) {
    let s = BE200_S; let b = Body::new(&BE200, s, 1.0); let (white, under, bottom, blue, orange, dark) = (she(0xf2f4f5), she(0xc9ced4), mat(0x9aa1a9), she(0x2a4f94), she(0xf08428), mat(DARK)); let glaze = she(0x1b2832);
    let c = Cockpit { fair: 6.6, back: 8.35, post: 8.95, head: 9.45, foot: 10.12, sill: 2.24, top: 3.28, narrow: 0.78, floor: 1.40, seat: vec3(9.04, 2.02, -0.53) };
    let whole = b.skin(k.d, k.n(30)); let d = k.d; let mut h = c.open(whole.clone()).to(d, 0, |p| b.line(p, 0.02)).to(d, 1, |p| b.line(p, 0.30)).to(d, 0, |p| b.line(p, 0.39)); if d < 2 { h = h.cut_in(vec3(8.0, 0.0, -9.0), Vec3::splat(99.0), |p| p.y - 2.26 + (p.x - c.foot) * 0.08).cut_in(vec3(8.0, 0.0, -9.0), Vec3::splat(99.0), |p| p.x - c.foot).cut_in(vec3(8.0, 0.0, -9.0), Vec3::splat(99.0), |p| p.x - 10.75); }
    h.lay(k, |p, _| { let u = b.up(p); if d == 0 && u < 0.02 { bottom } else if d < 2 && p.x > c.foot && p.x < 10.75 && p.y > 2.26 - (p.x - c.foot) * 0.08 { mat(0x33383e) } else if p.x > 15.7 * s { under } else if d < 2 && u < 0.30 { blue } else if d == 0 && u < 0.39 { orange } else { white } });
    c.build(k, &b, white, mat(0x3c434a), 0.020);
    if k.d < 1 { for q in SIDES { for n in 0..12 { whole.patch(k, vec2((-6.5 + n as f32 * 1.35) * s, 2.85 * s), vec2(0.26, 0.34), 0.10, q, 0.010, Ink::new(0x2b3d4c, if n % 4 == 1 { Mat::Lamp } else { Mat::Sheen })); } if let Some((p, n)) = whole.reach(vec3(-7.2, 2.55, 0.0), Vec3::Z * q) { k.put(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z * q, n), p + n * 0.015), |k| k.figures("RESCUE", vec3(0.0, -0.17, 0.0), 0.36, q, blue)); } whole.patch(k, vec2(7.3, 1.95), vec2(0.66, 1.20), 0.12, q, 0.010, white.tone(0.86)); whole.patch(k, vec2(7.3, 2.28), vec2(0.22, 0.28), 0.08, q, 0.018, glaze); } }
    k.put(sc(s), |k| {
        let w = [rib(3.4, 4.45, 0.0, 6.0, 0.8), rib(2.4, 4.42, 2.2, 5.4, 0.72), rib(-1.66, 4.26, 11.0, 3.0, 0.42), rib(-2.86, 4.20, 13.6, 2.4, 0.34), rib(-4.0, 4.14, 16.1, 1.65, 0.2)];
        k.ball(vec3(0.5, 4.35, 0.0), vec3(4.6, 0.62, 1.52), white); k.foil_cut(&span(&w), false, |s| s.cut(|p| p.z.abs() - 15.2).to(d, 0, |p| p.z.abs() - 14.8), |p, n| if p.z.abs() > 15.2 { blue } else if d == 0 && p.z.abs() > 14.8 { orange } else if n.y > -0.15 { white } else { under });
        k.both(|k| {
            // A turbofan on its pylon over the root: the lip, the fan's face, the cowl's break, the exhaust cone.
            let (y, z) = (6.35, 2.3); k.pod(vec3(0.0, y, z), &[(-4.3, 0.50), (-3.4, 0.66), (-1.6, 0.86), (0.2, 0.90), (0.75, 0.84)], 1.0, 1.0, 22, white); k.pod(vec3(0.0, y, z), &[(-5.5, 0.30), (-5.0, 0.42), (-4.2, 0.48)], 1.0, 1.0, 16, met(0x8f979e)); k.pod(vec3(0.0, y, z), &[(-6.1, 0.0), (-5.6, 0.16), (-5.2, 0.24)], 1.0, 1.0, 12, met(0x5a4a40)); k.disc(vec3(-5.45, y, z), -Vec3::X, 0.30, 14, dark); k.ring(vec3(0.76, y, z), Vec3::X, 0.80, 0.085, 24, 8, blue); k.disc(vec3(0.52, y, z), Vec3::X, 0.79, 20, mat(0x24272c)); k.ball(vec3(0.55, y, z), vec3(0.26, 0.2, 0.2), met(0xb4bbc1)); if k.fine() { for j in 0..8 { let (a, b) = (j as f32 / 14.0 * TAU).sin_cos(); k.plank(vec3(0.56, y + b * 0.18, z + a * 0.18), vec3(0.56, y + b * 0.77, z + a * 0.77), 0.10, 0.02, 0.0, met(0x6b7580)); } k.ring(vec3(-1.6, y, z), Vec3::X, 0.855, 0.02, 24, 4, orange); }
            k.foil(&[rib(0.1, 4.75, 2.3, 4.2, 0.35), rib(-0.4, 5.62, 2.3, 3.4, 0.3)], true, |_, _| white);
            float(k, vec3(-3.55, 0.60, 13.6), 3.9, 0.52, white, blue); k.foil(&[rib(-2.9, 0.95, 13.6, 1.5, 0.2), rib(-3.0, 4.06, 13.6, 1.8, 0.18)], true, |_, _| white);
            seam(k, vec3(-2.2, 4.76, 2.6), vec3(-4.0, 4.44, 10.6), under.tone(0.6)); seam(k, vec3(-4.05, 4.43, 10.8), vec3(-5.05, 4.27, 14.6), under.tone(0.6));
            // The scoops let down aft of the step, the tanks' doors before it.
            k.plank(vec3(-2.0, -0.6, 0.55), vec3(-2.45, -1.15, 0.55), 0.26, 0.10, 0.0, bottom); k.bx(vec3(-2.36, -1.15, 0.55), vec3(0.26, 0.06, 0.24), 0.0, dark);
            if k.d < 1 { for x in [0.05, 1.95] { k.tilt(vec3(x, -1.09, 0.72), Quat::from_rotation_x(-0.33), vec3(1.75, 0.03, 0.55), 0.0, mat(0x5c636b)); } }
        });
        // The swept fin under its tailplane, banded blue and orange.
        k.foil(&[rib(-6.4, 4.32, 0.0, 3.2, 0.2), rib(-9.5, 5.5, 0.0, 1.0, 0.2)], true, |_, _| white);
        k.foil_cut(&[rib(-9.2, 4.25, 0.0, 4.4, 0.55), rib(-11.55, 6.67, 0.0, 2.9, 0.43), rib(-13.35, 8.62, 0.0, 1.9, 0.3)], true, |s| s.cut(|p| p.y - 6.5).cut(|p| p.y - 7.5), |p, _| if p.y > 7.5 { orange } else if p.y > 6.5 { blue } else { white });
        k.foil(&span(&[rib(-12.9, 8.72, 0.0, 2.6, 0.32), rib(-15.3, 8.78, 5.0, 0.95, 0.14)]), false, |_, n| if n.y > -0.15 { white } else { under }); k.pod(vec3(-13.9, 8.72, 0.0), &[(-2.0, 0.0), (-1.5, 0.16), (0.2, 0.28), (1.2, 0.16), (1.6, 0.0)], 1.0, 1.0, 12, white); k.ball(vec3(-3.4, 4.40, 0.0), vec3(0.17, 0.12, 0.12), Ink::new(RED_LAMP, Mat::Lamp)); k.foil(&[rib(6.2, 4.28, 0.0, 0.6, 0.06), rib(6.0, 4.75, 0.0, 0.35, 0.04)], true, |_, _| dark);
        lights(k, vec3(-4.3, 4.15, 16.28), vec3(-16.06, 3.8, 0.0), 0.10);
    });
}
pub fn be200_rudder(k: &mut K) { let s = BE200_S; let p = BE200_RUDDER; let q = |x: f32, y: f32, c: f32, t: f32| rib(x * s - p.x, y * s - p.y, 0.0, c * s, t * s); k.foil_cut(&[q(-13.55, 4.55, 1.2, 0.26), q(-14.40, 6.67, 1.3, 0.22), q(-15.20, 8.45, 0.95, 0.15)], true, |k| k.cut(|r| r.y + p.y - 6.5 * s).cut(|r| r.y + p.y - 7.5 * s), |r, _| { let y = (r.y + p.y) / s; if y > 7.5 { she(0xf08428) } else if y > 6.5 { she(0x2a4f94) } else { she(0xf2f4f5) } }); }
pub fn be200_elevator(k: &mut K) { for s in SIDES { k.foil(&[rib(-0.02, 0.0, 0.30 * s, 0.52, 0.13), rib(-0.64, 0.04, 3.70 * s, 0.30, 0.06)], false, |_, n| if n.y > -0.15 { she(0xf2f4f5) } else { she(0xc9ced4) }); } }

// ---- The Lun ----
const LUN: [Frame; 14] = [
    [-37.0, 6.4, 0.3, 6.5, 0.4, 0.05, 8.5, 8.9], [-31.0, 4.1, 1.6, 4.3, 2.0, 0.2, 8.6, 9.9], [-22.0, 1.8, 2.9, 2.1, 3.2, 0.3, 8.5, 10.35], [-12.0, 0.75, 3.4, 1.05, 3.6, 0.35, 8.4, 10.4],
    [-12.0, 0.0, 3.4, 0.5, 3.6, 0.35, 8.4, 10.4], [6.0, 0.0, 3.45, 0.45, 3.6, 0.35, 8.3, 10.3], [15.0, 0.2, 3.3, 0.7, 3.5, 0.3, 8.1, 10.1], [24.0, 1.0, 2.9, 1.6, 3.2, 0.25, 7.8, 9.8], [26.8, 1.4, 2.7, 2.0, 3.0, 0.22, 7.7, 9.5], [30.1, 2.22, 2.2, 2.82, 2.58, 0.2, 7.2, 8.75], [33.0, 3.2, 1.5, 3.8, 1.9, 0.15, 6.7, 7.85], [35.2, 4.2, 0.85, 4.68, 1.08, 0.08, 6.2, 7.0], [36.3, 4.75, 0.35, 5.0, 0.5, 0.05, 5.95, 6.4], [36.8, 5.1, 0.1, 5.2, 0.14, 0.02, 5.8, 6.0],
];
pub const LUN_S: f32 = 0.6;
pub const LUN_RUDDER: Vec3 = vec3(-21.15, 8.0, 0.0);
pub const LUN_ELEVATOR: Vec3 = vec3(-21.65, 11.04, 0.0);
pub fn lun(k: &mut K) {
    let s = LUN_S; let b = Body::new(&LUN, s, 1.6); let (upper, lower, white, boat, dark) = (she(0x8496a8), mat(0x525c6b), she(0xf0f2f3), she(0xee7a24), mat(DARK)); let glaze = she(0x1b2832);
    let c = Cockpit { fair: 13.6, back: 15.95, post: 16.75, head: 17.35, foot: 18.12, sill: 5.08, top: 6.12, narrow: 0.80, floor: 4.28, seat: vec3(16.94, 4.74, -0.66) };
    let whole = b.skin(k.d, k.n(30)); let d = k.d; let mut h = c.open(whole.clone()).to(d, 1, |p| b.line(p, 0.36)).to(d, 0, |p| b.line(p, 0.405)); if d < 2 { h = h.cut_in(vec3(17.5, 0.0, -9.0), Vec3::splat(99.0), |p| p.x - c.foot).cut_in(vec3(17.5, 0.0, -9.0), Vec3::splat(99.0), |p| p.x - 19.6).cut_in(vec3(17.5, 0.0, -9.0), Vec3::splat(99.0), |p| p.y - 5.02 + (p.x - 18.1) * 0.28); }
    h.lay(k, |p, _| { let u = b.up(p); if d > 1 { upper } else if p.x > c.foot && p.x < 19.6 && p.y > 5.02 - (p.x - 18.1) * 0.28 { mat(0x33383e) } else if u < 0.36 { lower } else if d == 0 && u < 0.405 { white } else { upper } });
    c.build(k, &b, upper, mat(0x3c434a), 0.022);
    if k.d < 1 { for q in SIDES {
        for n in 0..9 { whole.patch(k, vec2((-10.0 + n as f32 * 3.2) * s, 6.4 * s), vec2(0.46, 0.46), 0.14, q, 0.015, Ink::new(0x2b3d4c, if n % 3 == 1 { Mat::Lamp } else { Mat::Sheen })); }
        whole.patch(k, vec2(21.5 * s, 5.6 * s), vec2(1.9, 2.1), 0.2, q, 0.012, boat); whole.patch(k, vec2(21.5 * s, 5.6 * s), vec2(1.55, 1.78), 0.2, q, 0.024, upper.tone(0.75)); whole.patch(k, vec2(21.5 * s, 6.25 * s), vec2(0.45, 0.42), 0.12, q, 0.034, glaze);
        for (text, x, y, hgt, i) in [("01", 31.4 * s, 5.35 * s, 0.9, white), ("RESCUE", -14.5 * s, 6.5 * s, 1.0, boat)] { let m = text.len() as f32; for (n, ch) in text.chars().enumerate() { let x = x + q * (n as f32 - (m - 1.0) * 0.5) * hgt * 0.74; if let Some((p, nn)) = whole.near(vec3(x - 0.2, y - 0.5, if q > 0.0 { 0.0 } else { -9.0 }), vec3(x + 0.2, y + 1.0, if q > 0.0 { 9.0 } else { 0.0 })).reach(vec3(x, y, 0.0), Vec3::Z * q) { k.put(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z * q, nn), p + nn * 0.07), |k| k.figures(&ch.to_string(), vec3(0.0, -hgt * 0.5, 0.0), hgt, q, i)); } } }
    } }
    k.put(sc(s), |k| {
        // The smooth spine, a rescue boat in its cradle either side of it.
        k.pod(vec3(0.0, 10.15, 0.0), &[(-21.0, 0.0), (-19.0, 0.5), (-15.0, 1.0), (8.0, 1.1), (15.0, 0.8), (18.5, 0.35), (20.0, 0.0)], 0.6, 1.0, 14, upper);
        k.both(|k| {
            k.bx(vec3(-4.5, 10.02, 2.0), vec3(7.6, 0.35, 1.7), 0.05, dark); k.ball(vec3(-4.5, 10.42, 2.0), vec3(3.4, 0.5, 0.78), boat); k.bx(vec3(-4.3, 10.86, 2.0), vec3(2.6, 0.42, 1.0), 0.12, white); k.bx(vec3(-3.1, 10.88, 2.0), vec3(0.3, 0.26, 0.86), 0.03, glaze);
            // Broad drooping wings, endplates and floats at their tips.
            k.pod(vec3(-5.7, 1.4, 20.8), &[(-8.0, 0.0), (-7.4, 0.35), (-6.0, 0.9), (0.0, 1.35), (5.0, 1.2), (7.3, 0.5), (8.0, 0.0)], 1.0, 0.85, 16, lower); k.foil(&[rib(1.6, 1.8, 20.8, 13.0, 0.5), rib(-2.0, 4.8, 20.8, 8.0, 0.3)], true, |p, _| if p.y > 99.0 { white } else { upper }); k.bx(vec3(-6.0, 2.78, 20.8), vec3(5.0, 0.12, 0.9), 0.0, white);
            if k.d < 1 { k.plank(vec3(2.6, 4.56, 4.0), vec3(-0.6, 3.06, 16.0), 0.18, 0.05, 0.0, white); k.plank(vec3(-12.0, 3.92, 4.0), vec3(-10.6, 2.56, 16.5), 0.16, 0.05, 0.0, dark); for t in [0.33f32, 0.66] { let z = 4.0 + 12.5 * t; k.plank(vec3(-12.0 + 1.4 * t, 3.92 - 1.36 * t, z), vec3(-15.6 + 2.9 * t, 3.50 - 1.25 * t, z), 0.12, 0.05, 0.0, dark); } }
            // Eight turbofans on the pylons by her nose, four a side in pairs, tipped to blow under the wings.
            for z in [5.4, 7.8] { for y in [6.75, 8.95] { k.put(Mat4::from_translation(vec3(26.0, y, z)) * Mat4::from_rotation_z(0.14), |k| { k.pod(Vec3::ZERO, &[(-3.4, 0.42), (-3.2, 0.60), (-2.4, 0.86), (1.0, 1.0), (3.2, 0.92)], 1.0, 1.0, 16, upper); k.ring(vec3(3.2, 0.0, 0.0), Vec3::X, 0.86, 0.09, 14, 3, met(0xc3c9ce)); k.disc(vec3(2.95, 0.0, 0.0), Vec3::X, 0.86, 14, mat(0x1c1f23)); k.pod(vec3(2.95, 0.0, 0.0), &[(0.0, 0.28), (0.22, 0.2), (0.4, 0.0)], 1.0, 1.0, 10, met(0x8f979e)); k.disc(vec3(-3.3, 0.0, 0.0), -Vec3::X, 0.46, 12, mat(0x1c1f23));  }); } k.bx(vec3(25.6, 7.85, z), vec3(4.2, 0.5, 0.36), 0.0, upper); }
        });
        k.foil(&span(&[rib(6.0, 3.4, 0.0, 22.0, 2.4), rib(5.4, 3.1, 3.6, 21.0, 2.2), rib(1.5, 1.95, 17.5, 14.0, 1.4), rib(0.8, 1.8, 20.2, 13.0, 1.2)]), false, |_, n| if n.y > -0.1 { upper } else { lower });
        k.foil(&span(&[rib(27.6, 7.5, 0.0, 8.6, 1.4), rib(27.0, 7.6, 2.6, 8.0, 1.2), rib(25.8, 7.9, 9.4, 5.6, 0.8)]), false, |_, n| if n.y > -0.1 { upper } else { lower });
        // The ski under the bow, the great fin and the tailplane across its top with the bullet between.
        k.bx(vec3(21.0, -2.75, 0.0), vec3(9.0, 0.25, 2.6), 0.08, lower); for x in [17.5, 24.0] { k.bx(vec3(x, -2.0, 0.0), vec3(0.6, 1.6, 0.5), 0.0, lower); }
        k.foil(&[rib(-13.5, 9.9, 0.0, 14.0, 0.5), rib(-21.0, 12.0, 0.0, 8.0, 1.1)], true, |_, _| upper); k.foil_cut(&[rib(-18.6, 9.6, 0.0, 14.2, 1.5), rib(-29.2, 18.2, 0.0, 6.0, 0.8)], true, |s| s.cut(|p| p.y - 15.6).cut(|p| p.y - 16.8), |p, _| if p.y > 15.6 && p.y < 16.8 { boat } else { upper });
        k.foil(&span(&[rib(-27.6, 18.4, 0.0, 8.2, 0.8), rib(-31.3, 18.6, 7.6, 3.6, 0.4)]), false, |_, n| if n.y > -0.1 { upper } else { lower }); k.pod(vec3(-31.0, 18.45, 0.0), &[(-5.8, 0.0), (-5.0, 0.25), (-3.8, 0.55), (0.0, 0.76), (2.6, 0.5), (3.8, 0.0)], 1.0, 1.0, 14, upper);
        k.ball(vec3(0.0, 10.85, 0.0), vec3(0.28, 0.22, 0.22), Ink::new(RED_LAMP, Mat::Lamp)); k.bar(vec3(12.0, 10.6, 0.0), vec3(11.6, 12.4, 0.0), 0.06, 0.03, dark); k.drum(vec3(17.5, 10.2, 0.0), 0.7, 0.5, 16, white); lights(k, vec3(1.2, 3.3, 21.1), vec3(-37.1, 8.6, 0.0), 0.2);
    });
}
pub fn lun_rudder(k: &mut K) { let s = LUN_S; let p = LUN_RUDDER; let q = |x: f32, y: f32, c: f32, t: f32| rib(x * s - p.x, y * s - p.y, 0.0, c * s, t * s); k.foil_cut(&[q(-32.6, 10.6, 2.6, 0.66), q(-35.0, 17.7, 1.7, 0.36)], true, |k| k.cut(|r| r.y + p.y - 15.6 * s).cut(|r| r.y + p.y - 16.8 * s), |r, _| { let y = (r.y + p.y) / s; if y > 15.6 && y < 16.8 { she(0xee7a24) } else { she(0x8496a8).tone(0.92) } }); }
pub fn lun_elevator(k: &mut K) { for s in SIDES { k.foil(&[rib(0.10, 0.0, 0.5 * s, 0.95, 0.24), rib(0.62, 0.12, 4.5 * s, 0.56, 0.10)], false, |_, n| if n.y > -0.1 { she(0x8496a8).tone(0.92) } else { mat(0x525c6b) }); } }
#[allow(dead_code)]
const _: f32 = PI;
