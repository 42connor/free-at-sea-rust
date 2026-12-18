//! The yard's tools: what hulls, wings and cabins are made with. A [`K`] gathers shapes at one level of detail and leaves
//! out by itself what is too small to be seen at the coarser ones; a [`Skin`] is a surface that can be cut along lines and
//! painted or opened between them, so that a boot top, a window or a cockpit has a crisp edge however the hull curves.
use crate::shapes::{Build, Ink};
use fas_draw::{Mat, MeshData, Vertex};
use glam::{Mat3, Mat3A, Mat4, Quat, Vec2, Vec3, Vec3A, Vec3Swizzles, vec2, vec3, vec3a};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Both sides of the centreline: starboard (+z), then port.
pub const SIDES: [f32; 2] = [1.0, -1.0];

pub struct K {
    pub b: Build,
    /// 0 the finest, 2 the coarsest.
    pub d: u8,
    small: f32,
    at: Mat4,
}
impl K {
    /// `long`: the vessel's length, which says what is too small for the coarser levels.
    pub fn new(d: u8, long: f32) -> Self { Self { b: Build::new(), d, small: match d { 0 => (long * 0.005).min(0.05), 1 => long * 0.06, _ => long * 0.2 }, at: Mat4::IDENTITY } }
    /// So many, fewer at the coarser levels.
    pub fn n(&self, full: u32) -> u32 { match self.d { 0 => (full * 5 / 9).max(5), 1 => (full * 3 / 10).max(4), _ => (full / 6).max(3) } }
    pub fn fine(&self) -> bool { self.d == 0 }
    fn on(&mut self, seen: f32, f: impl FnOnce(Build) -> Build) { if seen >= self.small { let at = self.at; self.b = std::mem::take(&mut self.b).within(at, f); } }
    /// What `f` adds is placed by `t`.
    pub fn put(&mut self, t: Mat4, f: impl FnOnce(&mut K)) { let old = self.at; self.at = old * t; f(self); self.at = old; }
    /// Up to the level `most`, what `f` adds is kept however small: the struts that hold something up.
    pub fn must(&mut self, most: u8, f: impl FnOnce(&mut K)) { let old = self.small; if self.d <= most { self.small = 0.0; } f(self); self.small = old; }
    pub fn move_to(&mut self, p: Vec3, f: impl FnOnce(&mut K)) { self.put(Mat4::from_translation(p), f); }
    /// What `f` adds to starboard, to port as well.
    pub fn both(&mut self, f: impl FnOnce(&mut K)) {
        // Made once and put in twice.
        let (b, at) = (std::mem::take(&mut self.b), std::mem::replace(&mut self.at, Mat4::IDENTITY));
        f(self);
        let m = std::mem::replace(&mut self.b, b).mesh();
        self.at = at;
        self.b = std::mem::take(&mut self.b).join(&m, at).join(&m, at * Mat4::from_scale(vec3(1.0, 1.0, -1.0)));
    }
    pub fn bx(&mut self, mid: Vec3, size: Vec3, bevel: f32, i: Ink) {
        let (a, b) = (size.max_element(), size.x + size.y + size.z - size.max_element() - size.min_element());
        let bevel = if self.d == 0 && bevel > 0.0 && a > self.small * 20.0 && size.min_element() > 0.08 { bevel } else { 0.0 };
        self.on(a.min(b * 4.0), |q| q.cube(mid, size, bevel, i));
    }
    /// A box turned by `q` about its middle.
    pub fn tilt(&mut self, mid: Vec3, q: Quat, size: Vec3, bevel: f32, i: Ink) { self.put(Mat4::from_rotation_translation(q, mid), |k| k.bx(Vec3::ZERO, size, bevel, i)); }
    /// A flat bar (a plank, a strut) from a to b, `w` across and `h` thick.
    pub fn plank(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, bevel: f32, i: Ink) {
        let d = b - a;
        let x = d.normalize_or(Vec3::X);
        let up = if x.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
        let z = x.cross(up).normalize_or(Vec3::Z);
        let y = z.cross(x);
        self.tilt((a + b) * 0.5, Quat::from_mat3(&Mat3::from_cols(x, y, z)), vec3(d.length(), h, w), bevel, i);
    }
    fn round(&self, full: u32) -> u32 { match self.d { 0 => (full * 5 / 8).max(3), 1 => (full / 2).clamp(3, 5), _ => 3 } }
    pub fn bar(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, i: Ink) { let n = self.round(match ra.max(rb) { r if r > 0.08 => 10, r if r > 0.028 => 6, _ => 4 }); self.on(a.distance(b).min(ra.max(rb) * 24.0), |q| q.bar(a, b, ra, rb, n, i)); }
    pub fn drum(&mut self, foot: Vec3, r: f32, h: f32, sides: u32, i: Ink) { let n = self.round(sides); self.on((2.0 * r).max(h).min(r * 24.0), |q| q.drum(foot, r, h, n, i)); }
    pub fn ball(&mut self, mid: Vec3, r: Vec3, i: Ink) {
        let big = r.max_element();
        let (a, b) = if big < 0.12 { (4, 6) } else if big < 0.6 { (6, 10) } else { (9, 16) };
        let (a, b) = match self.d { 0 => (a * 2 / 3 + 1, b * 2 / 3 + 1), 1 => (3, 5), _ => (2, 4) };
        self.on(big * 2.0, |q| q.ball(mid, r, a, b, i));
    }
    /// A rail, a pipe, a rope along a path, `r` thick all the way.
    pub fn pipe(&mut self, path: &[Vec3], r: f32, sides: u32, i: Ink) {
        if path.len() < 2 { return; }
        let long: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
        let n = self.round(sides.min(if r < 0.02 { 4 } else if r < 0.036 { 5 } else { 12 }));
        self.on(long.min(r * 24.0), |q| q.tube(path, n, |_| r, i));
    }
    /// Turned about an axis along +x: (x, radius) from aft to fore, squeezed `sy` high and `sz` wide, about `at`.
    pub fn pod(&mut self, at: Vec3, line: &[(f32, f32)], sy: f32, sz: f32, sides: u32, i: Ink) {
        let n = self.n(sides);
        let l: Vec<Vec2> = line.iter().map(|p| vec2(p.1, p.0)).collect();
        let long = line.last().map_or(0.0, |p| p.0) - line.first().map_or(0.0, |p| p.0);
        let wide = line.iter().map(|p| p.1).fold(0.0, f32::max) * 2.0;
        let t = Mat4::from_translation(at) * Mat4::from_scale(vec3(1.0, sy, sz)) * Mat4::from_rotation_z(-FRAC_PI_2);
        self.put(t, |k| k.on(long.max(wide), |q| q.lathe(&l, n, i)));
    }
    /// A ring about an axis: a lifebuoy, a tyre, a wheel's rim, a duct's lip.
    #[allow(clippy::too_many_arguments)]
    pub fn ring(&mut self, mid: Vec3, axis: Vec3, big: f32, r: f32, sides: u32, round: u32, i: Ink) {
        if big * 2.0 < self.small || r * 24.0 < self.small { return; }
        let (n, m) = (if self.d == 0 { (sides * 2 / 3).max(8) } else { self.n(sides).max(5) }, self.round(round));
        let q = Quat::from_rotation_arc(Vec3::X, axis.normalize_or(Vec3::X));
        let rows: Vec<Vec<Vec3>> = (0..=n).map(|j| { let (s, c) = (j as f32 / n as f32 * TAU).sin_cos(); (0..m).map(|k| { let (t, u) = (k as f32 / m as f32 * TAU).sin_cos(); mid + q * vec3(r * t, (big + r * u) * c, (big + r * u) * s) }).collect() }).collect();
        Skin::grid(&rows, true, 100.0).lay(self, |_, _| i);
    }
    /// A disc facing along `axis`.
    pub fn disc(&mut self, mid: Vec3, axis: Vec3, r: f32, sides: u32, i: Ink) {
        let n = if self.d == 0 { sides.min(12) } else { self.round(sides) };
        let q = Quat::from_rotation_arc(Vec3::X, axis.normalize_or(Vec3::X));
        let p = |j: u32| { let (s, c) = (j as f32 / n as f32 * TAU).sin_cos(); mid + q * vec3(0.0, c * r, s * r) };
        self.on(r * 2.0, |mut b| { for j in 0..n { b.put_tri(mid, p(j), p(j + 1), i); } b });
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, i: Ink) { self.on(a.distance(c), |q| q.quad(a, b, c, d, i)); }
    /// A pane or sheet seen from both its sides.
    pub fn sheet(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, i: Ink) { self.on(a.distance(c), |q| q.quad(a, b, c, d, i).quad(d, c, b, a, i)); }
    /// A flat shape in the x-y plane (corners counter-clockwise seen from +z), `thick` through about z = 0. It may be hollow: it is cut into ears.
    pub fn cutout(&mut self, shape: &[Vec2], thick: f32, i: Ink) {
        let big = shape.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        let h = Vec3::Z * thick * 0.5;
        let tris = ears(shape);
        self.on((big.1 - big.0).max_element(), |mut q| {
            for [a, b, c] in &tris { let (a, b, c) = (a.extend(0.0), b.extend(0.0), c.extend(0.0)); q.put_tri(a + h, b + h, c + h, i); q.put_tri(a - h, c - h, b - h, i); }
            for n in 0..shape.len() { let (a, b) = (shape[n].extend(0.0), shape[(n + 1) % shape.len()].extend(0.0)); q.put_quad(a - h, b - h, b + h, a + h, i.tone(0.92)); }
            q
        });
    }
    /// The same, standing about another plane than z = 0.
    pub fn cutout_at(&mut self, z: f32, shape: &[Vec2], thick: f32, i: Ink) { self.move_to(Vec3::Z * z, |k| k.cutout(shape, thick, i)); }
    /// A locker's door on a flat side: a thin panel, a shade off what it is set in, with its catch.
    pub fn patch_box(&mut self, mid: Vec3, w: f32, h: f32) { self.bx(mid, vec3(w, h, 0.014), 0.0, Ink::sheen(0xcfcec6)); self.bx(mid + vec3(w * 0.38, 0.0, 0.01), vec3(0.03, 0.07, 0.015), 0.0, Ink::metal(0x8f979e)); }
    /// A wing or a fin through its ribs: see [`Rib`]. A fin's thickness lies across z. Both ends are closed.
    pub fn foil(&mut self, ribs: &[Rib], fin: bool, ink: impl Fn(Vec3, Vec3) -> Ink) { self.foil_cut(ribs, fin, |s| s, ink); }
    /// The same, its skin cut first so that bands painted on it have crisp edges.
    pub fn foil_cut(&mut self, ribs: &[Rib], fin: bool, cut: impl Fn(Skin) -> Skin, ink: impl Fn(Vec3, Vec3) -> Ink) {
        if ribs.len() < 2 { return; }
        cut(foil(ribs, fin, match self.d { 0 => 4, 1 => 2, _ => 1 })).lay(self, ink);
    }
    /// A propeller about the origin, turning about +x: twisted blades with painted tips, and a spinner pointing along `nose` (1 fore, -1 aft).
    pub fn prop(&mut self, o: Prop) {
        let (d, m) = (self.d, if self.d == 0 { 3 } else { 1 });
        for n in 0..o.blades {
            let q = Quat::from_rotation_x(n as f32 / o.blades as f32 * TAU);
            let ring = |r: f32| {
                let t = r / o.r;
                let wide = o.chord * 0.5 * (1.0 - ((t - 0.62) / 0.62).powi(2) * 0.55).max(0.2) * if t > 0.97 { 0.45 } else { 1.0 };
                let thick = (o.chord * 0.13 * (1.15 - t)).max(o.chord * 0.02);
                let (s, c) = (0.95 - 0.62 * t).sin_cos();
                let (w, f) = (vec3(s, 0.0, c * o.nose), vec3(c, 0.0, -s * o.nose));
                // From afar a blade is a plain sheet with two sides.
                let round: &[Vec3] = if d == 0 { &[w * wide, f * thick, -w * wide, -f * thick] } else { &[w * wide, -w * wide] };
                round.iter().map(|p| q * (*p + Vec3::Y * r)).collect::<Vec<_>>()
            };
            let foot = o.hub * 0.6;
            let mut rows: Vec<Vec<Vec3>> = (0..=m).map(|j| ring(foot + (o.r - foot) * j as f32 / m as f32)).collect();
            if o.nose > 0.0 { for r in &mut rows { r.reverse(); } }
            let cut = o.r * 0.88;
            let mut s = Skin::grid(&rows, d == 0, 35.0);
            if d == 0 { s = s.cap(rows.last().map_or(&[], |r| r), true); } else { let back: Vec<_> = s.t.iter().map(|t| [t[0], t[2], t[1]].map(|mut c| { c.n = -c.n; c })).collect(); s.t.extend(back); }
            s.to(d, 1, |p| p.yz().length() - cut).lay(self, |p, _| if p.yz().length() > cut { o.tip } else { o.blade });
        }
        let h = o.hub;
        self.put(Mat4::from_rotation_y(if o.nose < 0.0 { PI } else { 0.0 }), |k| k.pod(Vec3::ZERO, &[(-h * 0.7, 0.0), (-h * 0.7, h * 0.92), (-h * 0.1, h), (h * 0.6, h * 0.8), (h * 1.15, h * 0.42), (h * 1.4, 0.0)], 1.0, 1.0, 12, o.spin));
    }
    /// A steering wheel, its middle at `at`, its axle pointing to whoever steers along `to`.
    pub fn wheel(&mut self, at: Vec3, to: Vec3, r: f32, rim: Ink, spokes: Ink, n: u32) {
        let q = Quat::from_rotation_arc(Vec3::X, to.normalize_or(-Vec3::X));
        self.ring(at, to, r, r * 0.085, 24, 7, rim);
        self.put(Mat4::from_rotation_translation(q, at), |k| {
            for j in 0..n { let (s, c) = (j as f32 / n as f32 * TAU + FRAC_PI_2).sin_cos(); let d = vec3(0.0, s, c); k.plank(d * r * 0.1 - Vec3::X * r * 0.1, d * r * 0.97, r * 0.11, r * 0.05, 0.0, spokes); }
            k.pod(Vec3::ZERO, &[(-r * 0.2, 0.0), (-r * 0.2, r * 0.2), (0.0, r * 0.2), (r * 0.06, r * 0.14), (r * 0.08, 0.0)], 1.0, 1.0, 12, spokes);
            k.bar(vec3(-r * 1.1, 0.0, 0.0), Vec3::ZERO, r * 0.13, r * 0.11, rim);
        });
    }
    /// A ship's wheel: a wooden rim and spokes run out to handles.
    pub fn ships_wheel(&mut self, at: Vec3, to: Vec3, r: f32, wood: Ink, brass: Ink) {
        let q = Quat::from_rotation_arc(Vec3::X, to.normalize_or(-Vec3::X));
        self.ring(at, to, r, r * 0.07, 20, 5, wood);
        self.disc(at + to * r * 0.185, to, r * 0.06, 8, brass);
        self.put(Mat4::from_rotation_translation(q, at), |k| {
            for j in 0..8 { let (s, c) = (j as f32 * TAU / 8.0).sin_cos(); let d = vec3(0.0, s, c); k.bar(d * r * 0.1, d * r * 1.38, r * 0.04, r * 0.06, wood); }
            k.pod(Vec3::ZERO, &[(-r * 0.14, 0.0), (-r * 0.14, r * 0.2), (r * 0.1, r * 0.2), (r * 0.1, 0.0)], 1.0, 1.0, 12, wood.tone(0.8));
            k.pod(Vec3::ZERO, &[(r * 0.1, r * 0.11), (r * 0.17, r * 0.08), (r * 0.18, 0.0)], 1.0, 1.0, 10, brass);
            k.bar(vec3(-r * 0.6, 0.0, 0.0), Vec3::ZERO, r * 0.09, r * 0.09, brass);
        });
    }
    /// An aircraft's yoke before whoever sits behind `at`: the column running forward, the bar and a horn for each hand.
    pub fn yoke(&mut self, at: Vec3, i: Ink) {
        self.bar(at + vec3(0.34, -0.03, 0.0), at, 0.018, 0.018, i);
        self.bx(at, vec3(0.04, 0.05, 0.1), 0.012, i);
        for s in SIDES { self.pipe(&[at + vec3(0.0, 0.0, s * 0.03), at + vec3(-0.01, 0.0, s * 0.13), at + vec3(-0.015, 0.05, s * 0.165), at + vec3(-0.015, 0.13, s * 0.16)], 0.014, 6, i); }
    }
    /// A dial let into a panel, facing `to`.
    pub fn dial(&mut self, at: Vec3, to: Vec3, r: f32, face: Ink, rim: Ink) {
        if self.d > 0 { return; }
        self.disc(at + to * r * 0.02, to, r * 1.12, 10, rim);
        self.disc(at + to * r * 0.07, to, r * 0.92, 10, face);
        let q = Quat::from_rotation_arc(-Vec3::X, to);
        let hand = [vec3(0.0, -0.1 * r, -0.1 * r), vec3(0.0, 0.5 * r, 0.62 * r), vec3(0.0, 0.12 * r, 0.06 * r)];
        self.put(Mat4::from_rotation_translation(q, at + to * r * 0.1), |k| k.on(r, |b| b.tri(hand[0], hand[1], hand[2], Ink::matte(0xd8452e)).tri(hand[0], hand[2], hand[1], Ink::matte(0xd8452e))));
    }
    /// A seat, its cushion's top middle at `at`, facing +x.
    pub fn seat(&mut self, at: Vec3, i: Ink, frame: Ink) {
        self.bx(at - Vec3::Y * 0.05, vec3(0.46, 0.1, 0.46), 0.035, i);
        self.tilt(at + vec3(-0.27, 0.3, 0.0), Quat::from_rotation_z(0.14), vec3(0.09, 0.6, 0.44), 0.035, i);
        self.bx(at - Vec3::Y * 0.125, vec3(0.4, 0.05, 0.4), 0.0, frame);
    }
    /// Cells of a grid as panes, panels or nothing, with a frame along every edge that has a pane beside it. Rows and columns as [`Skin::grid`] has them.
    #[allow(clippy::too_many_arguments)]
    pub fn house(&mut self, rows: &[Vec<Vec3>], wrap: bool, cell: impl Fn(usize, usize) -> Cell, frame: f32, f: Ink, lining: Ink, crease: f32) {
        let c = rows.first().map_or(0, Vec::len);
        if c < 2 || rows.len() < 2 { return; }
        let cells = if wrap { c } else { c - 1 };
        // The walls have an inside only about the windows, where it can be seen.
        let glazed: Vec<bool> = (0..rows.len() - 1).map(|r| (0..cells).any(|n| matches!(cell(r, n), Cell::Glass(_)))).collect();
        let lit: Vec<bool> = (0..glazed.len()).map(|r| self.d == 0 && glazed.iter().skip(r.saturating_sub(2)).take(r.min(2) + 3).any(|g| *g)).collect();
        for (n, t) in Skin::grid_cells(rows, wrap, crease) {
            match cell(n / cells, n % cells) {
                Cell::Solid(i) => { let s = Skin { t: vec![t] }; s.lay(self, |_, _| i); if lit.get(n / cells) == Some(&true) { s.turned(frame.max(0.02) * 0.6).lay(self, |_, _| lining); } }
                Cell::Glass(i) => Skin { t: vec![t] }.lay(self, |_, _| i),
            }
        }
        if frame <= 0.0 { return; }
        let pane = |r: isize, k: isize| {
            if r < 0 || r as usize >= rows.len() - 1 { return false; }
            let k = if wrap { k.rem_euclid(cells as isize) } else { k };
            k >= 0 && (k as usize) < cells && !matches!(cell(r as usize, k as usize), Cell::Solid(_))
        };
        let s = if self.d == 0 { 4 } else { 3 };
        for r in 0..rows.len() {
            for k in 0..c {
                let (ri, ki) = (r as isize, k as isize);
                let p = rows[r][k];
                if (wrap || k + 1 < c) && (pane(ri, ki) || pane(ri - 1, ki)) { let q = rows[r][(k + 1) % c]; if p.distance(q) > 0.01 { self.pipe(&[p, q], frame, s, f); } }
                if r + 1 < rows.len() && (pane(ri, ki) || pane(ri, ki - 1)) { let q = rows[r + 1][k]; if p.distance(q) > 0.01 { self.pipe(&[p, q], frame, s, f); } }
            }
        }
    }
    /// Figures painted on a side: `h` tall, the middle of their foot at `at`, read by whoever faces the side `s` (1 starboard, -1 port).
    pub fn figures(&mut self, text: &str, at: Vec3, h: f32, s: f32, i: Ink) {
        let (w, t) = (h * 0.52, h * 0.15);
        let n = text.len() as f32;
        for (j, c) in text.chars().enumerate() {
            let x0 = (j as f32 - (n - 1.0) * 0.5) * (w + h * 0.2);
            for (a, b) in strokes(c) {
                let p = |q: Vec2| at + vec3(s * (x0 + (q.x - 0.5) * (w - t)), t * 0.5 + q.y * 0.5 * (h - t), 0.0);
                let (a, b) = (p(a), p(b));
                let d = (b - a).normalize_or(Vec3::X) * t * 0.5;
                let o = vec3(-d.y, d.x, 0.0);
                let (a, b) = (a - d, b + d);
                if s > 0.0 { self.quad(a - o, b - o, b + o, a + o, i); } else { self.quad(a + o, b + o, b - o, a - o, i); }
            }
        }
    }
    /// A five-pointed star on a side.
    pub fn star(&mut self, at: Vec3, r: f32, s: f32, i: Ink) {
        let p: Vec<Vec3> = (0..10).map(|n| { let (sn, c) = (FRAC_PI_2 + n as f32 * PI / 5.0).sin_cos(); at + vec3(c, sn, 0.0) * if n % 2 == 0 { r } else { r * 0.39 } }).collect();
        self.on(r * 2.0, |mut b| { for n in 0..10 { let (u, v) = (p[n], p[(n + 1) % 10]); if s > 0.0 { b.put_tri(at, u, v, i) } else { b.put_tri(at, v, u, i) } } b });
    }
    /// A light.
    pub fn lamp(&mut self, at: Vec3, r: f32, c: u32) { self.ball(at, Vec3::splat(r), Ink::new(c, Mat::Lamp)); }
    pub fn mesh(self) -> MeshData { self.b.mesh() }
}
/// Each figure's strokes on a grid 1 wide and 2 high.
fn strokes(c: char) -> Vec<(Vec2, Vec2)> {
    const A: Vec2 = vec2(0.0, 0.0);
    const B: Vec2 = vec2(1.0, 0.0);
    const C: Vec2 = vec2(0.0, 1.0);
    const D: Vec2 = vec2(1.0, 1.0);
    const E: Vec2 = vec2(0.0, 2.0);
    const F: Vec2 = vec2(1.0, 2.0);
    const M: Vec2 = vec2(0.5, 1.0);
    match c {
        '0' | 'O' => vec![(A, B), (B, F), (F, E), (E, A)],
        '1' => vec![(vec2(0.5, 0.0), vec2(0.5, 2.0)), (vec2(0.5, 2.0), vec2(0.15, 1.65))],
        '2' => vec![(E, F), (F, D), (D, C), (C, A), (A, B)],
        '3' => vec![(E, F), (F, B), (B, A), (C, D)],
        '4' => vec![(E, C), (C, D), (F, B)],
        '5' | 'S' => vec![(F, E), (E, C), (C, D), (D, B), (B, A)],
        '6' => vec![(F, E), (E, A), (A, B), (B, D), (D, C)],
        '7' => vec![(E, F), (F, vec2(0.35, 0.0))],
        '8' => vec![(A, B), (B, F), (F, E), (E, A), (C, D)],
        '9' => vec![(D, C), (C, E), (E, F), (F, B), (B, A)],
        'A' => vec![(A, vec2(0.0, 1.5)), (vec2(0.0, 1.5), vec2(0.5, 2.0)), (vec2(0.5, 2.0), vec2(1.0, 1.5)), (vec2(1.0, 1.5), B), (C, D)],
        'R' => vec![(A, E), (E, F), (F, D), (D, C), (M, B)],
        'E' => vec![(F, E), (E, A), (A, B), (C, D)],
        'C' => vec![(F, E), (E, A), (A, B)],
        'F' | 'f' => vec![(F, E), (E, A), (C, D)],
        'T' => vec![(E, F), (vec2(0.5, 2.0), vec2(0.5, 0.0))],
        'U' => vec![(E, A), (A, B), (B, F)],
        'N' => vec![(A, E), (E, B), (B, F)],
        'V' => vec![(E, vec2(0.5, 0.0)), (vec2(0.5, 0.0), F)],
        'P' => vec![(A, E), (E, F), (F, D), (D, C)],
        '-' => vec![(C, D)],
        _ => vec![],
    }
}
#[derive(Clone, Copy)]
pub enum Cell { Solid(Ink), Glass(Ink) }
pub struct Prop { pub blades: u32, pub r: f32, pub chord: f32, pub hub: f32, pub nose: f32, pub blade: Ink, pub tip: Ink, pub spin: Ink }
/// A wing's section: its leading edge, its chord running aft of it, and its thickness.
#[derive(Clone, Copy)]
pub struct Rib { pub at: Vec3, pub c: f32, pub t: f32 }
pub const fn rib(x: f32, y: f32, z: f32, c: f32, t: f32) -> Rib { Rib { at: vec3(x, y, z), c, t } }
/// A whole wing, tip to tip, from the ribs of its starboard half (root first), with a rounded tip added.
pub fn span(half: &[Rib]) -> Vec<Rib> {
    let mut h = half.to_vec();
    if let Some(l) = half.last() { let o = l.t * 0.7; h.push(Rib { at: l.at + vec3(-l.c * 0.16, 0.0, o), c: l.c * 0.66, t: l.t * 0.3 }); }
    let mut v: Vec<Rib> = h.iter().rev().filter(|r| r.at.z > 1e-4).map(|r| Rib { at: vec3(r.at.x, r.at.y, -r.at.z), ..*r }).collect();
    v.extend(h);
    v
}
fn foil(ribs: &[Rib], fin: bool, m: usize) -> Skin {
    let half = |x: f32| (1.48 * x.sqrt() - 0.63 * x - 1.76 * x * x + 1.42 * x.powi(3) - 0.51 * x.powi(4)).max(0.0);
    let across = if fin { Vec3::Z } else { Vec3::Y };
    // From the trailing edge over the top to the leading edge and back beneath.
    let sec = |r: &Rib| (0..=2 * m).map(|j| {
        let a = j as f32 / m as f32 * PI;
        let x = 0.5 + 0.5 * a.cos();
        let s = match (j <= m, fin) { (true, false) => 1.2, (false, false) => -0.8, (true, true) => 1.0, (false, true) => -1.0 };
        r.at - Vec3::X * r.c * x + across * (half(x) * r.t * s)
    }).collect::<Vec<_>>();
    let mut rows: Vec<Vec<Vec3>> = ribs.iter().map(sec).collect();
    let (a, b) = (ribs[0].at, ribs[ribs.len() - 1].at);
    // Outside is the way of the rows crossed with that of the points: the rows of a wing must go to starboard, a fin's downward.
    if if fin { b.y > a.y } else { b.z < a.z } { rows.reverse(); }
    let l = rows.len() - 1;
    Skin::grid(&rows, false, 50.0).cap(&rows[0], false).cap(&rows[l], true)
}

#[derive(Clone, Copy, Debug)]
pub struct V { pub p: Vec3, pub n: Vec3 }
/// A surface as loose triangles, each corner with its own normal.
#[derive(Clone, Default, Debug)]
pub struct Skin { pub t: Vec<[V; 3]> }
impl Skin {
    /// A skin over rows of points, smooth where faces meet at less than `crease` degrees. Outside is where (row to row) x (point to point) looks.
    pub fn grid(rows: &[Vec<Vec3>], wrap: bool, crease: f32) -> Self { Self { t: Self::grid_cells(rows, wrap, crease).into_iter().map(|c| c.1).collect() } }
    /// The same, each triangle with the number of its cell (row by row).
    /// Lays planking: rows from side to side, each strip along them in one ink, asked for as if it lay where it is at its widest.
    fn strips(rows: &[Vec<Vec3>], crease: f32, k: &mut K, ink: impl Fn(Vec3) -> Ink) {
        let c = rows.first().map_or(0, Vec::len); if c < 2 { return; }
        let wide = |j: usize| rows.iter().map(|r| r[j].z).fold(0.0f32, |a, z| if z.abs() > a.abs() { z } else { a });
        let z: Vec<f32> = (0..c - 1).map(|j| (wide(j) + wide(j + 1)) * 0.5).collect();
        let all = Self::grid_cells(rows, false, crease);
        for (j, z) in z.iter().enumerate() { Self { t: all.iter().filter(|t| t.0 % (c - 1) == j).map(|t| t.1).collect() }.lay(k, |p, _| ink(p.with_z(*z))); }
    }
    fn grid_cells(rows: &[Vec<Vec3>], wrap: bool, crease: f32) -> Vec<(usize, [V; 3])> {
        let c = rows.first().map_or(0, Vec::len);
        if c < 2 || rows.len() < 2 || rows.iter().any(|r| r.len() != c) { return vec![]; }
        let cells = if wrap { c } else { c - 1 };
        let nr = rows.len() - 1;
        let lim = crease.to_radians().cos();
        let face: Vec<Vec3> = (0..nr * cells).map(|n| { let (r, k) = (n / cells, n % cells); let k1 = (k + 1) % c; (rows[r + 1][k1] - rows[r][k]).cross(rows[r][k1] - rows[r + 1][k]) }).collect();
        let unit: Vec<Vec3> = face.iter().map(|f| f.normalize_or_zero()).collect();
        let mut out = Vec::with_capacity(nr * cells * 2);
        for n in 0..nr * cells {
            let (r, k) = (n / cells, n % cells);
            if unit[n] == Vec3::ZERO { continue; }
            let corner = |dr: usize, dk: usize| {
                let mut s = Vec3::ZERO;
                for a in 0..2 {
                    let Some(rr) = (r + dr + a).checked_sub(1) else { continue };
                    if rr >= nr { continue; }
                    for b in 0..2 {
                        let kk = (k + dk + b) as isize - 1;
                        let kk = if wrap { kk.rem_euclid(cells as isize) } else { kk };
                        if kk < 0 || kk as usize >= cells { continue; }
                        let m = rr * cells + kk as usize;
                        if unit[m].dot(unit[n]) > lim { s += face[m]; }
                    }
                }
                V { p: rows[r + dr][(k + dk) % c], n: s.normalize_or(unit[n]) }
            };
            let v = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
            for t in [[v[0], v[1], v[2]], [v[0], v[2], v[3]]] { if area(&t) > 1e-8 { out.push((n, t)); } }
        }
        out
    }
    /// Closes an end with a flat fan; `ahead` if it looks the way the rows go.
    pub fn cap(mut self, row: &[Vec3], ahead: bool) -> Self {
        if row.len() < 3 { return self; }
        let mid = row.iter().copied().sum::<Vec3>() / row.len() as f32;
        for k in 0..row.len() {
            let (a, b) = (row[k], row[(k + 1) % row.len()]);
            let (a, b) = if ahead { (b, a) } else { (a, b) };
            let n = (a - mid).cross(b - mid).normalize_or_zero();
            let t = [mid, a, b].map(|p| V { p, n });
            if area(&t) > 1e-8 { self.t.push(t); }
        }
        self
    }
    /// Cuts every triangle where `f` is 0, so that what is either side can be told apart.
    pub fn cut(self, f: impl Fn(Vec3) -> f32) -> Self { self.cut_in(Vec3::MIN, Vec3::MAX, f) }
    /// The same, if this level of detail `d` is worth it: `most` is the last that is.
    pub fn to(self, d: u8, most: u8, f: impl Fn(Vec3) -> f32) -> Self { if d <= most { self.cut(f) } else { self } }
    /// The same, only of what reaches into a box.
    pub fn cut_in(self, lo: Vec3, hi: Vec3, f: impl Fn(Vec3) -> f32) -> Self {
        let mut out = Vec::with_capacity(self.t.len() * 5 / 4);
        for t in self.t {
            let (a, b) = bounds(&t);
            if a.cmpgt(hi).any() || b.cmplt(lo).any() { out.push(t); continue; }
            let v = t.map(|c| { let x = f(c.p); if x.abs() < 1e-4 { 0.0 } else { x } });
            if v.iter().all(|x| *x >= 0.0) || v.iter().all(|x| *x <= 0.0) { out.push(t); continue; }
            // The corner that is alone on its side (a corner on the line itself goes with either).
            let k = (0..3).find(|&k| { let (a, b) = (v[(k + 1) % 3], v[(k + 2) % 3]); v[k] != 0.0 && a * v[k] <= 0.0 && b * v[k] <= 0.0 }).unwrap_or(0);
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            let on = |i: usize, j: usize| { let s = (v[i] / (v[i] - v[j])).clamp(0.0, 1.0); V { p: t[i].p.lerp(t[j].p, s), n: t[i].n.lerp(t[j].n, s).normalize_or(t[i].n) } };
            let (p, q) = (on(k, i), on(k, j));
            for t in [[t[k], p, q], [p, t[i], t[j]], [p, t[j], q]] { if area(&t) > 1e-8 { out.push(t); } }
        }
        Self { t: out }
    }
    /// A skin's cells in two, by the number of their column: what is painted in segments.
    pub fn segments(rows: &[Vec<Vec3>], crease: f32, f: impl Fn(usize) -> bool) -> (Self, Self) {
        let c = rows.first().map_or(1, Vec::len).max(1);
        let (a, b): (Vec<_>, Vec<_>) = Self::grid_cells(rows, true, crease).into_iter().partition(|t| f(t.0 % c));
        (Self { t: a.into_iter().map(|t| t.1).collect() }, Self { t: b.into_iter().map(|t| t.1).collect() })
    }
    pub fn keep(mut self, f: impl Fn(Vec3) -> bool) -> Self { self.t.retain(|t| f(mid(t))); self }
    pub fn and(mut self, o: Self) -> Self { self.t.extend(o.t); self }
    /// The inside of it, `thick` in.
    pub fn turned(mut self, thick: f32) -> Self { for t in &mut self.t { for c in t.iter_mut() { c.p -= c.n * thick; c.n = -c.n; } t.swap(1, 2); } self }
    /// Onto the model, painted by each triangle's middle and the way it looks.
    pub fn lay(&self, k: &mut K, ink: impl Fn(Vec3, Vec3) -> Ink) {
        let at = k.at;
        // Which corners are in already: a plain table, always part empty, by a mixing of where, which way and what colour.
        let size = (self.t.len() * 3 + 1).next_power_of_two().max(16);
        let mut seen = vec![0u32; size];
        let mut keys: Vec<[u32; 4]> = Vec::with_capacity(self.t.len());
        // Turning a colour into bytes is the dear part, so it is done once for each that comes along, not for each corner.
        let mut inks: Vec<(u32, Vertex)> = vec![];
        let mut m = MeshData::default();
        m.indices.reserve(self.t.len() * 3);
        for t in &self.t {
            let i = ink(mid(t), (t[1].p - t[0].p).cross(t[2].p - t[0].p).normalize_or_zero());
            let key = i.color.x.to_bits() ^ i.color.y.to_bits().rotate_left(11) ^ i.color.z.to_bits().rotate_left(22) ^ i.mat as u32;
            let dry = match inks.iter().rev().find(|o| o.0 == key) { Some(o) => o.1, None => { let v = Vertex::new(Vec3::ZERO, Vec3::Y, i.color, i.mat).sway(i.sway); inks.push((key, v)); v } };
            let v = t.map(|c| {
                let n = c.n * 50.0 + Vec3::splat(128.5);
                let nk = n.x as u32 & 255 | (n.y as u32 & 255) << 8 | (n.z as u32 & 255) << 16;
                let w = [c.p.x.to_bits(), c.p.y.to_bits(), c.p.z.to_bits(), key ^ nk.rotate_left(5)];
                let h = (w[0] as u64 | (w[1] as u64) << 32).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(27) ^ (w[2] as u64 | (w[3] as u64) << 32).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
                let mut at = (h.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as usize & (size - 1);
                loop {
                    match seen[at] {
                        0 => {
                            let n = c.n.normalize_or_zero() * 127.0;
                            m.verts.push(Vertex { pos: c.p.to_array(), normal: [n.x as i8, n.y as i8, n.z as i8, 0], ..dry });
                            keys.push(w);
                            seen[at] = keys.len() as u32;
                            break keys.len() as u32 - 1;
                        }
                        o if keys[o as usize - 1] == w => break o - 1,
                        _ => at = (at + 1) & (size - 1),
                    }
                }
            });
            m.indices.extend(v);
        }
        k.b = std::mem::take(&mut k.b).join(&m, at);
    }
    /// Where a ray from `o` along `d` leaves it last, and which way the surface looks there.
    pub fn reach(&self, o: Vec3, d: Vec3) -> Option<(Vec3, Vec3)> {
        let mut best: Option<(f32, Vec3)> = None;
        for t in &self.t {
            let (e1, e2) = (t[1].p - t[0].p, t[2].p - t[0].p);
            let p = d.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-9 { continue; }
            let inv = 1.0 / det;
            let s = o - t[0].p;
            let u = s.dot(p) * inv;
            if !(-1e-4..=1.0001).contains(&u) { continue; }
            let q = s.cross(e1);
            let v = d.dot(q) * inv;
            if v < -1e-4 || u + v > 1.0001 { continue; }
            let l = e2.dot(q) * inv;
            if l > 0.0 && best.is_none_or(|b| l > b.0) { best = Some((l, (t[0].n * (1.0 - u - v) + t[1].n * u + t[2].n * v).normalize_or(d))); }
        }
        best.map(|(l, n)| (o + d * l, n))
    }
    /// What of it reaches into a box.
    pub fn near(&self, lo: Vec3, hi: Vec3) -> Self { Self { t: self.t.iter().filter(|t| { let (a, b) = bounds(t); !(a.cmpgt(hi).any() || b.cmplt(lo).any()) }).copied().collect() } }
    /// A patch with rounded corners laid on its side at (x, y), looking to the side `s`: a window, a hatch, a door. `out` off the surface.
    #[allow(clippy::too_many_arguments)]
    pub fn patch(&self, k: &mut K, at: Vec2, size: Vec2, r: f32, s: f32, out: f32, i: Ink) {
        if size.max_element() < k.small { return; }
        let h = size * 0.5;
        let near = self.near(vec3(at.x - h.x, at.y - h.y, if s > 0.0 { 0.0 } else { f32::MIN }), vec3(at.x + h.x, at.y + h.y, if s > 0.0 { f32::MAX } else { 0.0 }));
        let m = if k.d == 0 && r > 0.02 { 3 } else { 1 };
        let mut line = vec![];
        for (n, c) in [vec2(1.0, 1.0), vec2(-1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, -1.0)].into_iter().enumerate() {
            let r = if m > 1 { r.min(h.min_element()) } else { 0.0 };
            for j in 0..m { let a = (n as f32 + if m > 1 { j as f32 / (m - 1) as f32 } else { 0.5 }) * FRAC_PI_2; line.push(at + c * (h - r) + vec2(a.cos(), a.sin()) * r); }
        }
        let on = |p: Vec2| near.reach(vec3(p.x, p.y, 0.0), Vec3::Z * s).map(|(p, n)| V { p: p + n * out, n });
        let Some(mid) = on(at) else { return };
        let v: Vec<V> = line.into_iter().filter_map(on).collect();
        if v.len() < 3 { return; }
        let t = (0..v.len()).map(|n| { let (a, b) = (v[n], v[(n + 1) % v.len()]); if s > 0.0 { [mid, a, b] } else { [mid, b, a] } }).filter(|t| area(t) > 1e-8).collect();
        Skin { t }.lay(k, |_, _| i);
    }
}
fn bounds(t: &[V; 3]) -> (Vec3, Vec3) { (t[0].p.min(t[1].p).min(t[2].p), t[0].p.max(t[1].p).max(t[2].p)) }
fn mid(t: &[V; 3]) -> Vec3 { (t[0].p + t[1].p + t[2].p) / 3.0 }
fn area(t: &[V; 3]) -> f32 { (t[1].p - t[0].p).cross(t[2].p - t[0].p).length() }

/// A flat shape cut into triangles, ear by ear.
fn ears(s: &[Vec2]) -> Vec<[Vec2; 3]> {
    let mut v = s.to_vec();
    let mut out = vec![];
    let side = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a);
    while v.len() > 3 {
        let n = v.len();
        let Some(k) = (0..n).find(|&k| { let (a, b, c) = (v[(k + n - 1) % n], v[k], v[(k + 1) % n]); side(a, b, c) > 0.0 && !v.iter().any(|&p| p != a && p != b && p != c && side(a, b, p) >= 0.0 && side(b, c, p) >= 0.0 && side(c, a, p) >= 0.0) }) else { break };
        out.push([v[(k + n - 1) % n], v[k], v[(k + 1) % n]]);
        v.remove(k);
    }
    if v.len() == 3 { out.push([v[0], v[1], v[2]]); }
    out
}
/// A smooth line through (x, y) points that never overshoots them; flat beyond its ends.
pub fn curve(p: &[(f32, f32)], x: f32) -> f32 {
    let n = p.len();
    if n == 0 { return 0.0; }
    if x <= p[0].0 { return p[0].1; }
    if x >= p[n - 1].0 { return p[n - 1].1; }
    let k = p.windows(2).position(|w| x < w[1].0).unwrap_or(0);
    let (a, b) = (p[k], p[k + 1]);
    let h = b.0 - a.0;
    if h < 1e-6 { return b.1; }
    let sl = |i: usize| { let d = p[i + 1].0 - p[i].0; if d < 1e-6 { 0.0 } else { (p[i + 1].1 - p[i].1) / d } };
    let d = sl(k);
    let m = |o: f32| if o * d <= 0.0 { 0.0 } else { 2.0 * o * d / (o + d) };
    let (m0, m1) = (if k > 0 { m(sl(k - 1)) } else { d }, if k + 2 < n { m(sl(k + 1)) } else { d });
    let t = (x - a.0) / h;
    let (t2, t3) = (t * t, t * t * t);
    a.1 * (2.0 * t3 - 3.0 * t2 + 1.0) + h * m0 * (t3 - 2.0 * t2 + t) + b.1 * (3.0 * t2 - 2.0 * t3) + h * m1 * (t3 - t2)
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

/// A boat's lines, station by station from the stern to the stem: the keel (x, y), the chine (x, y, half breadth), the
/// sheer (x, y, half breadth), and how far the bottom bellies and the topsides swell (negative: flare) between them.
pub struct Lines(pub &'static [[f32; 10]]);
impl Lines {
    fn at(&self, u: f32) -> [f32; 10] {
        let n = self.0.len();
        if n < 2 { return [0.0; 10]; }
        let s = u.clamp(0.0, 1.0) * (n - 1) as f32;
        let k = (s as usize).min(n - 2);
        let t = s - k as f32;
        let (b, c) = (self.0[k], self.0[k + 1]);
        std::array::from_fn(|j| {
            let a = if k == 0 { 2.0 * b[j] - c[j] } else { self.0[k - 1][j] };
            let d = if k + 2 >= n { 2.0 * c[j] - b[j] } else { self.0[k + 2][j] };
            b[j] + 0.5 * t * (c[j] - a + t * (2.0 * a - 5.0 * b[j] + 4.0 * c[j] - d + t * (3.0 * (b[j] - c[j]) + d - a)))
        })
    }
    /// Keel to sheer to starboard, `nb` steps of bottom and `nt` of topside.
    pub fn half(&self, u: f32, nb: usize, nt: usize) -> Vec<Vec3> {
        let r = self.at(u);
        let (k, c, s) = (vec3(r[0], r[1], 0.0), vec3(r[2], r[3], r[4].max(0.0)), vec3(r[5], r[6], r[7].max(0.0)));
        let bow = |a: Vec3, b: Vec3, swell: f32, t: f32| { let n = vec3(0.0, -(b.z - a.z), b.y - a.y).normalize_or_zero(); let mut p = a.lerp(b, t) + n * swell * 4.0 * t * (1.0 - t); p.z = p.z.max(0.0); p };
        let mut v: Vec<Vec3> = (0..=nb).map(|j| bow(k, c, r[8], j as f32 / nb as f32)).collect();
        v.extend((1..=nt).map(|j| bow(c, s, r[9], j as f32 / nt as f32)));
        v
    }
    /// The whole section, sheer to sheer: port first, under the keel, up to starboard.
    pub fn section(&self, u: f32, nb: usize, nt: usize) -> Vec<Vec3> { let h = self.half(u, nb, nt); let mut v: Vec<Vec3> = h.iter().skip(1).rev().map(|p| vec3(p.x, p.y, -p.z)).collect(); v.extend(h); v }
    pub fn skin(&self, n: u32, nb: usize, nt: usize, crease: f32) -> Skin { let rows: Vec<Vec<Vec3>> = (0..=n).map(|j| self.section(j as f32 / n as f32, nb, nt)).collect(); Skin::grid(&rows, false, crease).cap(&rows[0], false) }
    /// The height (6) or breadth (7) of her sheer at a place along her.
    pub fn along(&self, j: usize, x: f32) -> f32 {
        let mut v = [(0.0, 0.0); 32];
        let n = self.0.len().min(32);
        for (v, r) in v.iter_mut().zip(self.0.iter()) { *v = (r[5], r[j.min(9)]); }
        curve(&v[..n], x)
    }
    pub fn sheer(&self, u: f32) -> Vec3 { let r = self.at(u); vec3(r[5], r[6], r[7].max(0.0)) }
    pub fn chine(&self, u: f32) -> Vec3 { let r = self.at(u); vec3(r[2], r[3], r[4].max(0.0)) }
    /// The hull's side at a height: where along and how wide.
    pub fn side(&self, u: f32, y: f32) -> Vec3 {
        let h = self.half(u, 6, 6);
        if y <= h[0].y { return h[0]; }
        for w in h.windows(2) { if w[1].y > y && w[0].y <= y { return w[0].lerp(w[1], (y - w[0].y) / (w[1].y - w[0].y)); } }
        h[h.len() - 1]
    }
    /// Where along the line a place x is, at a height.
    pub fn u_at(&self, x: f32, y: f32) -> f32 { let (mut a, mut b) = (0.0f32, 1.0f32); for _ in 0..14 { let m = (a + b) * 0.5; if self.side(m, y).x < x { a = m } else { b = m } } (a + b) * 0.5 }
    /// A line along the hull to starboard from u0 to u1, standing `out` off what `f` says.
    pub fn run(&self, u0: f32, u1: f32, n: u32, f: impl Fn(&Self, f32) -> Vec3, out: f32) -> Vec<Vec3> {
        stations(u0, u1, n).into_iter().map(|u| { let q = f(self, (u + 0.01).min(1.0)) - f(self, (u - 0.01).max(0.0)); let o = vec3(-q.z, 0.0, q.x).normalize_or(Vec3::Z); let mut p = f(self, u) + o * out; p.z = p.z.max(0.0); p }).collect()
    }
    /// The inside of an open hull: the cap along the sheer, the inner sides down to a sole at `sole` and the sole itself, from u0 to u1. `t`: how thick the sides are.
    #[allow(clippy::too_many_arguments)]
    pub fn inside(&self, k: &mut K, u0: f32, u1: f32, n: u32, sole: f32, t: f32, cap: Ink, side: Ink, deck: impl Fn(Vec3) -> Ink) {
        let inner = |u: f32, y: f32| { let e = 0.01; let q = self.side((u + e).min(1.0), y) - self.side((u - e).max(0.0), y); let p = self.side(u, y) + vec3(q.z, 0.0, -q.x).normalize_or(-Vec3::Z) * t; vec3(p.x, y, p.z.max(0.0)) };
        let (mut wall, mut floor, mut lip) = (vec![], vec![], vec![]);
        let m = [3, 2, 1][k.d.min(2) as usize];
        for u in stations(u0, u1, n) {
            let s = self.sheer(u);
            let e = inner(u, s.y - 0.001).with_y(s.y);
            // Where the keel rises towards the stem, the sole rises with it.
            let f = inner(u, sole.max(self.half(u, 6, 6)[0].y + 0.03));
            // An end between two of the skin's rows keeps well within, as the skin runs straight there.
            let off = u * n as f32; let f = if u > 0.5 && (off - off.round()).abs() > 0.02 { vec3(f.x, f.y + (s.y - f.y) * 0.4, f.z * 0.5) } else { f };
            lip.push(vec![s, e]);
            wall.push(vec![e, e.lerp(f, 0.5), f]);
            floor.push((-m..=m).rev().map(|j| vec3(f.x, f.y, f.z * j as f32 / m as f32)).collect::<Vec<_>>());
        }
        k.both(|k| { Skin::grid(&lip, false, 40.0).lay(k, |_, _| cap); Skin::grid(&wall, false, 40.0).lay(k, |_, _| side); });
        Skin::strips(&floor, 30.0, k, deck);
        // Where it stops short of the stem, a bulkhead.
        if u1 < 0.999 && let Some(w) = wall.last() {
            let m = vec3(1.0, 1.0, -1.0);
            Skin::default().cap(&[w[0], w[0] * m, w[1] * m, w[2] * m, w[2], w[1]], false).lay(k, |_, _| side);
        }
        // The inner face of the transom, if it runs to the stern.
        if u0 <= 0.0 {
            let s = self.section(0.0, 6, 6);
            let inr: Vec<Vec3> = s.iter().filter(|p| p.y >= sole - 0.02).map(|p| vec3(p.x + t, p.y.max(sole), p.z)).collect();
            Skin::default().cap(&inr, true).lay(k, |_, _| side);
            let (a, b) = (s[0], s[s.len() - 1]);
            k.quad(a, b, b + Vec3::X * t, a + Vec3::X * t, cap);
        }
    }
    /// A deck from side to side at the sheer, `crown` higher in the middle, let `drop` down.
    #[allow(clippy::too_many_arguments)]
    pub fn deck(&self, k: &mut K, u0: f32, u1: f32, n: u32, crown: f32, drop: f32, ink: impl Fn(Vec3) -> Ink) {
        let m = (k.n(10) as i32 / 2).max(1);
        let rows: Vec<Vec<Vec3>> = stations(u0, u1, n).into_iter().map(|u| { let s = self.sheer(u); (-m..=m).rev().map(|i| { let t = i as f32 / m as f32; vec3(s.x, s.y - drop + crown * (1.0 - t * t) * (s.z * 2.0).min(1.0), s.z * t) }).collect() }).collect();
        Skin::strips(&rows, 40.0, k, ink);
    }
}

/// Places along a hull from u0 to u1: where a skin of `n` rows has its own, so that what is fixed to it lies on it, and both ends.
fn stations(u0: f32, u1: f32, n: u32) -> Vec<f32> {
    let near = 0.2 / n as f32;
    std::iter::once(u0).chain((0..=n).map(|j| j as f32 / n as f32).filter(|u| *u > u0 + near && *u < u1 - near)).chain(std::iter::once(u1)).collect()
}
/// Puts together the corners that are alike in everything, and leaves out triangles that have closed up.
pub fn weld(m: &mut MeshData) {
    let size = (m.verts.len() + 1).next_power_of_two() * 2;
    let mut seen = vec![0u32; size];
    let mut kept: Vec<Vertex> = Vec::with_capacity(m.verts.len());
    let to: Vec<u32> = m.verts.iter().map(|v| {
        let w: [u32; 6] = [v.pos[0].to_bits(), v.pos[1].to_bits(), v.pos[2].to_bits(), u32::from_le_bytes(v.normal.map(|n| n as u8)), u32::from_le_bytes(v.color), u32::from_le_bytes(v.kind)];
        let h = w.iter().fold(0u64, |h, x| (h.rotate_left(23) ^ *x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut at = (h >> 32) as usize & (size - 1);
        loop {
            match seen[at] {
                0 => { kept.push(*v); seen[at] = kept.len() as u32; break kept.len() as u32 - 1; }
                o if kept[o as usize - 1] == *v => break o - 1,
                _ => at = (at + 1) & (size - 1),
            }
        }
    }).collect();
    m.verts = kept;
    let mut out = Vec::with_capacity(m.indices.len());
    for t in m.indices.chunks_exact(3) { let t = [t[0], t[1], t[2]].map(|i| to[i as usize]); if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] { out.extend(t); } }
    m.indices = out;
}
/// Leaves out the triangles `f` does not want, and the corners nobody has then.
fn thin(m: &mut MeshData, f: impl Fn([u32; 3]) -> bool) {
    let mut to = vec![u32::MAX; m.verts.len()];
    let mut verts = Vec::with_capacity(m.verts.len());
    let mut out = Vec::with_capacity(m.indices.len());
    for t in m.indices.chunks_exact(3) {
        let t = [t[0], t[1], t[2]];
        if f(t) { for i in t { let n = &mut to[i as usize]; if *n == u32::MAX { *n = verts.len() as u32; verts.push(m.verts[i as usize]); } out.push(*n); } }
    }
    m.verts = verts;
    m.indices = out;
}

/// Darkens every corner of the meshes by how shut in it is from the sky and the light off the sea, as `by` (a coarse
/// version of the same thing) stands in the way: a few pictures of depth, each from far off one way.
pub fn soot(to: &mut [MeshData], by: &MeshData, strength: f32) {
    const N: usize = 96;
    if by.is_empty() { return; }
    let (lo, hi) = by.bounds();
    let (mid, r) = ((lo + hi) * 0.5, (hi - lo).length() * 0.5 + 0.01);
    // Every corner read once: where it is and which way it looks.
    let all: Vec<(Vec3A, Vec3A)> = to.iter().flat_map(|m| &m.verts).map(|w| (Vec3A::from_array(w.pos) - Vec3A::from(mid), vec3a(w.normal[0] as f32, w.normal[1] as f32, w.normal[2] as f32) / 127.0)).collect();
    let mut sum = vec![(0.0f32, 0.0f32); all.len()];
    let stand: Vec<Vec3A> = by.verts.iter().map(|w| Vec3A::from_array(w.pos) - Vec3A::from(mid)).collect();
    let tris: Vec<[usize; 3]> = by.indices.chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).filter(|t| by.verts[t[0]].kind[0] != Mat::Glass as u8).collect();
    let mut pts = vec![Vec3A::ZERO; stand.len()];
    let mut map = vec![f32::MIN; N * N];
    for k in 0..9 {
        let (y, a) = if k < 6 { (0.18 + 0.14 * k as f32, k as f32 * 2.399) } else { (-0.35, k as f32 * TAU / 3.0 + 0.4) };
        let flat = (1.0f32 - y * y).sqrt();
        let d = vec3(flat * a.cos(), y, flat * a.sin());
        let u = d.cross(Vec3::Y).normalize_or(Vec3::X);
        let v = u.cross(d);
        // As big as the shape is each way, so that a long thin thing fills its picture.
        let (mut ru, mut rv) = (0.01f32, 0.01f32);
        for c in 0..8 { let p = vec3(if c & 1 > 0 { hi.x } else { lo.x }, if c & 2 > 0 { hi.y } else { lo.y }, if c & 4 > 0 { hi.z } else { lo.z }) - mid; ru = ru.max(p.dot(u).abs()); rv = rv.max(p.dot(v).abs()); }
        let half = N as f32 * 0.5;
        let (su, sv) = ((half - 1.0) / ru, (half - 1.0) / rv);
        let turn = Mat3A::from_cols((u * su).into(), (v * sv).into(), d.into()).transpose();
        let off = vec3a(half, half, 0.0);
        let bias = (1.6 / su).max(1.6 / sv).min(r * 0.05);
        map.fill(f32::MIN);
        for (o, p) in pts.iter_mut().zip(&stand) { *o = turn * *p + off; }
        for t in &tris {
            let [a, b, c] = t.map(|j| pts[j]);
            let (e1, e2) = (b - a, c - a);
            let det = e1.x * e2.y - e1.y * e2.x;
            // Those that look away are behind others of the same solid.
            if det > -1e-6 { continue; }
            let inv = 1.0 / det;
            let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
            let span = |a: f32, b: f32| ((a + 0.5).max(0.0) as usize, ((b + 0.5).max(0.0) as isize - 1).min(N as isize - 1));
            let ((x0, x1), (y0, y1)) = (span(lo.x, hi.x), span(lo.y, hi.y));
            // How the two weights and the depth go from one square to the next.
            let (sx, wx) = (e2.y * inv, -e1.y * inv);
            let zx = sx * e1.z + wx * e2.z;
            for y in y0 as isize..=y1 {
                let (px, py) = (x0 as f32 + 0.5 - a.x, y as f32 + 0.5 - a.y);
                let (mut s, mut w) = ((px * e2.y - py * e2.x) * inv, (e1.x * py - e1.y * px) * inv);
                let mut z = a.z + s * e1.z + w * e2.z;
                for x in x0 as isize..=x1 {
                    if s >= 0.0 && w >= 0.0 && s + w <= 1.0 { let m = &mut map[y as usize * N + x as usize]; if z > *m { *m = z; } }
                    s += sx; w += wx; z += zx;
                }
            }
        }
        let (d, most) = (Vec3A::from(d), N as f32 - 1.01);
        for ((p, n), s) in all.iter().zip(&mut sum) {
            let l = n.dot(d);
            if l <= 0.05 { continue; }
            let p = turn * (*p + *n * bias) + off;
            let (fx, fy) = ((p.x - 0.5).clamp(0.0, most), (p.y - 0.5).clamp(0.0, most));
            let (x, y) = (fx as usize, fy as usize);
            let (tx, ty) = (fx - x as f32, fy - y as f32);
            let z = p.z + bias * 0.5;
            let o = |i: usize| if map[i] < z { 1.0 } else { 0.0 };
            let i = y * N + x;
            let open = (o(i) * (1.0 - tx) + o(i + 1) * tx) * (1.0 - ty) + (o(i + N) * (1.0 - tx) + o(i + N + 1) * tx) * ty;
            s.0 += (l + 0.15) * open;
            s.1 += l + 0.15;
        }
    }
    let mut from = 0;
    for (d, m) in to.iter_mut().enumerate() {
        let sum = &sum[from..from + m.verts.len()];
        from += m.verts.len();
        for (w, s) in m.verts.iter_mut().zip(sum) {
            let open = if s.1 > 0.0 { s.0 / s.1 } else { 0.6 };
            let under = (-w.normal[1] as f32 / 127.0).max(0.0) * 0.15;
            w.color[3] = ((1.0 - strength * (1.0 - open) - under).clamp(0.2, 1.0) * 255.0) as u8;
        }
        // What nothing sees from anywhere is not worth drawing from afar.
        if d > 0 { thin(m, |t| t.iter().any(|i| sum[*i as usize].0 > 0.0)); }
    }
}
