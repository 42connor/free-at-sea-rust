//! What animals are modelled with: skins lofted from a side-view outline whose seams follow the pattern's own edges,
//! foils for fins, tubes for limbs. Colour is given per patch and read a little inside its corners, so that an edge laid
//! on a seam stays crisp while a gradient stays smooth. Built at three levels of detail by the same code (`q` 0, 1, 2).
use fas_draw::{Mat, MeshData, Vertex};
use glam::{Affine3A, Mat3, Mat4, Vec3, vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub fn rgb(r: f32, g: f32, b: f32) -> Vec3 { vec3(r, g, b) }
pub fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 { a + (b - a) * t.clamp(0.0, 1.0) }
/// 0 at `lo` to 1 at `hi`, eased; `lo` may be the greater.
pub fn sm(lo: f32, hi: f32, v: f32) -> f32 { let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn hash(n: i32) -> f32 { let mut h = (n as u32).wrapping_mul(0x9E37_79B1) ^ 0x5bd1_e995; h ^= h >> 15; h = h.wrapping_mul(0x85EB_CA77); h ^= h >> 13; h = h.wrapping_mul(0xC2B2_AE3D); h ^= h >> 16; (h & 0xff_ffff) as f32 / 16_777_216.0 }
/// Soft lumps, 0 to 1, about one to a unit.
pub fn noise(p: Vec3) -> f32 {
    let f = p.floor(); let d = p - f; let w = d * d * (Vec3::splat(3.0) - 2.0 * d); let (i, j, k) = (f.x as i32, f.y as i32, f.z as i32);
    let h = |a: i32, b: i32, c: i32| hash((i + a).wrapping_mul(7919).wrapping_add((j + b).wrapping_mul(104_729)).wrapping_add((k + c).wrapping_mul(1_299_709)));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(l(h(0, 0, 0), h(1, 0, 0), w.x), l(h(0, 1, 0), h(1, 1, 0), w.x), w.y), l(l(h(0, 0, 1), h(1, 0, 1), w.x), l(h(0, 1, 1), h(1, 1, 1), w.x), w.y), w.z)
}
/// A smooth line through (x, y) points in rising x, never overshooting them.
pub fn curve(k: &[[f32; 2]], x: f32) -> f32 {
    let n = k.len(); if n == 0 { return 0.0; } if x <= k[0][0] { return k[0][1]; } if x >= k[n - 1][0] { return k[n - 1][1]; }
    let i = k.windows(2).position(|w| x < w[1][0]).unwrap_or(n - 2);
    let d = |j: usize| (k[j + 1][1] - k[j][1]) / (k[j + 1][0] - k[j][0]).max(1e-6);
    let m = |j: usize| if j == 0 { d(0) } else if j == n - 1 { d(n - 2) } else { let (a, b) = (d(j - 1), d(j)); if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) } };
    let h = k[i + 1][0] - k[i][0]; let t = (x - k[i][0]) / h; let (t2, t3) = (t * t, t * t * t);
    k[i][1] * (2.0 * t3 - 3.0 * t2 + 1.0) + m(i) * h * (t3 - 2.0 * t2 + t) + k[i + 1][1] * (3.0 * t2 - 2.0 * t3) + m(i + 1) * h * (t3 - t2)
}

/// A body from its outline: at each x (tail first) its top, its bottom and half its width. Sections are ovals, squarer as `sq` falls below 1.
pub struct Shape { top: Vec<[f32; 2]>, bot: Vec<[f32; 2]>, wide: Vec<[f32; 2]>, sq: f32 }
impl Shape {
    pub fn new(k: &[[f32; 4]]) -> Self { let f = |j: usize| k.iter().map(|r| [r[0], r[j]]).collect(); Self { top: f(1), bot: f(2), wide: f(3), sq: 1.0 } }
    pub fn square(mut self, sq: f32) -> Self { self.sq = sq; self }
    pub fn top(&self, x: f32) -> f32 { curve(&self.top, x) }
    pub fn bot(&self, x: f32) -> f32 { curve(&self.bot, x) }
    pub fn wide(&self, x: f32) -> f32 { curve(&self.wide, x) }
    pub fn mid(&self, x: f32) -> f32 { (self.top(x) + self.bot(x)) * 0.5 }
    /// On the skin: `a` 0 the flank, π/2 the spine, -π/2 the belly; `side` 1 toward +z, -1 toward -z.
    pub fn at(&self, x: f32, a: f32, side: f32) -> Vec3 {
        let (s, c) = a.sin_cos(); let p = |v: f32| v.abs().powf(self.sq).copysign(v); let (t, b) = (self.top(x), self.bot(x));
        vec3(x, (t + b) * 0.5 + p(s) * (t - b) * 0.5, p(c) * self.wide(x) * side)
    }
    pub fn out(&self, x: f32, a: f32, side: f32) -> Vec3 {
        let e = 0.004; let dx = self.at(x + e, a, side) - self.at(x - e, a, side); let da = self.at(x, a + 0.02, side) - self.at(x, a - 0.02, side);
        let n = dx.cross(da).normalize_or(Vec3::Y); let c = vec3(x, self.mid(x), 0.0); if n.dot(self.at(x, a, side) - c) < 0.0 { -n } else { n }
    }
}
/// `n` + 1 places from a to b, closer together toward both ends.
pub fn spread(a: f32, b: f32, n: usize) -> Vec<f32> { (0..=n).map(|k| { let t = k as f32 / n as f32; let e = (1.0 - (t * PI).cos()) * 0.5; a + (b - a) * (t * 0.55 + e * 0.45) }).collect() }
pub fn even(a: f32, b: f32, n: usize) -> Vec<f32> { (0..=n).map(|k| a + (b - a) * k as f32 / n as f32).collect() }
pub type Line<'a> = &'a dyn Fn(f32) -> f32;
pub type Two<'a> = &'a dyn Fn(f32, f32) -> Vec3;
/// A fin's make-up: rows from root to tip, columns front to back, thickness, how it is cupped and how its tip curls.
#[derive(Clone, Copy)]
pub struct Foil { pub rows: usize, pub cols: usize, pub thick: f32, pub cup: f32, pub curl: f32, pub sink: f32 }
impl Foil { pub fn new(rows: usize, cols: usize, thick: f32) -> Self { Self { rows: rows.max(1), cols: cols.max(1), thick, cup: 0.0, curl: 0.0, sink: thick * 1.2 } } }

pub struct Clay { pub m: MeshData, pub q: usize, pub mat: Mat, pub at: Affine3A, /// How far it sways, by how far down its own y goes: (from, to, most).
    pub sway: Option<(f32, f32, f32)> }
impl Clay {
    pub fn new(q: usize) -> Self { Self { m: MeshData::default(), q, mat: Mat::Sheen, at: Affine3A::IDENTITY, sway: None } }
    /// One of three by the level of detail.
    pub fn n<T: Copy>(&self, a: T, b: T, c: T) -> T { match self.q { 0 => a, 1 => b, _ => c } }
    pub fn within(&mut self, t: Mat4, f: impl FnOnce(&mut Self)) { let old = self.at; self.at = old * Affine3A::from_mat4(t); f(self); self.at = old; }
    /// Bends what was made since vertex `from` sideways, by how far along it is (both in the model's own lengths).
    pub fn snake(&mut self, from: usize, f: &dyn Fn(f32) -> f32) { let l = self.at.matrix3.x_axis.x; for v in &mut self.m.verts[from..] { let x = v.pos[0] / l; v.pos[2] += l * f(x); let k = (f(x + 0.005) - f(x - 0.005)) * 100.0; let n = vec3(v.normal[0] as f32 - k * v.normal[2] as f32, v.normal[1] as f32, v.normal[2] as f32).normalize_or_zero() * 127.0; v.normal = [n.x as i8, n.y as i8, n.z as i8, 0]; } }
    /// The same on both sides: drawn for +z, then mirrored.
    pub fn both(&mut self, f: impl Fn(&mut Self)) { f(self); self.within(Mat4::from_scale(vec3(1.0, 1.0, -1.0)), |s| f(s)); }
    pub fn of(&mut self, m: Mat, f: impl FnOnce(&mut Self)) { let old = self.mat; self.mat = m; f(self); self.mat = old; }
    /// A sheet over rows of points; `col(row, column)` takes fractions between. Faces look along (next column) × (next row), or the other way if `flip`.
    pub fn grid(&mut self, p: &[Vec<Vec3>], wrap: bool, flip: bool, col: Two) {
        let (rows, n) = (p.len(), p.first().map_or(0, Vec::len)); if rows < 2 || n < 2 { return; }
        let cells = if wrap { n } else { n - 1 }; let flip = flip ^ (self.at.matrix3.determinant() < 0.0); let nm = Mat3::from(self.at.matrix3).inverse().transpose();
        let mut norm = vec![Vec3::ZERO; rows * n];
        for r in 0..rows - 1 { for k in 0..cells { let k1 = (k + 1) % n; let (a, b, c, d) = (p[r][k], p[r][k1], p[r + 1][k1], p[r + 1][k]); let f = (c - a).cross(d - b); for i in [r * n + k, r * n + k1, (r + 1) * n + k, (r + 1) * n + k1] { norm[i] += f; } } }
        for r in 0..rows { if p[r].iter().all(|q| (*q - p[r][0]).length_squared() < 1e-14) { let s: Vec3 = norm[r * n..(r + 1) * n].iter().copied().sum(); norm[r * n..(r + 1) * n].fill(s); } }
        let sgn = if flip ^ (self.at.matrix3.determinant() < 0.0) { -1.0 } else { 1.0 };
        for r in 0..rows - 1 { for k in 0..cells { let k1 = (k + 1) % n;
            let c = [(r, k, 0.0, 0.0), (r, k1, 0.0, 1.0), (r + 1, k1, 1.0, 1.0), (r + 1, k, 1.0, 0.0)]; let q = c.map(|(r, k, ..)| p[r][k]); let base = self.m.verts.len() as u32;
            let near = |a: Vec3, b: Vec3| (a - b).length_squared() < 1e-14; let (t1, t2) = (!near(q[0], q[1]) && !near(q[1], q[2]), !near(q[2], q[3]) && !near(q[3], q[0])); let (t1, t2) = (t1 && !near(q[0], q[2]), t2 && !near(q[0], q[2])); if !t1 && !t2 { continue; }
            for (i, (rr, kk, fr, fk)) in c.into_iter().enumerate() {
                let read = |s: f32| col(r as f32 + fr + (0.5 - fr) * s, k as f32 + fk + (0.5 - fk) * s); let ink = if self.q == 0 { read(0.14) } else { (read(0.2) + read(0.55) + read(0.9)) / 3.0 };
                let v = Vertex::new(self.at.transform_point3(q[i]), nm * norm[rr * n + kk] * sgn, ink, self.mat); let sw = self.sway.map_or(0.0, |(a, b, m)| sm(a, b, q[i].y) * m); self.m.verts.push(v.sway(sw)); }
            for (go, t) in [(t1, [0, 1, 2]), (t2, [0, 2, 3])] { if go { let t = if flip { [t[0], t[2], t[1]] } else { t }; self.m.indices.extend(t.map(|i| base + i)); } } } }
    }
    /// A body's skin through rings at `xs`, drawn to a point at each of `ends`. `seams` are heights (-1 belly to 1 back) that lines of
    /// corners follow, lowest first; `divs` how many patches between belly, seams and back, up one side. `col(x, height)`.
    pub fn hull(&mut self, s: &Shape, xs: &[f32], seams: &[Line], divs: &[usize], ends: (f32, f32), col: Two) {
        let total: usize = divs.iter().sum(); if total == 0 { return; }
        let rows: Vec<f32> = std::iter::once(ends.0).chain(xs.iter().copied()).chain(std::iter::once(ends.1)).collect();
        let lines = |x: f32| -> Vec<f32> { let mut v = vec![-FRAC_PI_2]; let mut from = -FRAC_PI_2; for (i, d) in divs.iter().enumerate() { let to = seams.get(i).filter(|_| i + 1 < divs.len()).map_or(FRAC_PI_2, |f| f(x).clamp(-0.999, 0.999).asin().max(from + 0.02)); for k in 1..=*d { v.push(from + (to - from) * k as f32 / *d as f32); } from = to; } v };
        let ang: Vec<Vec<f32>> = rows.iter().map(|x| lines(*x)).collect(); let last = rows.len() - 1;
        let p: Vec<Vec<Vec3>> = rows.iter().enumerate().map(|(r, x)| (0..2 * total).map(|k| if r == 0 || r == last { vec3(*x, s.mid(*x), 0.0) } else if k <= total { s.at(*x, ang[r][total - k], 1.0) } else { s.at(*x, ang[r][k - total], -1.0) }).collect()).collect();
        let c = |r: f32, k: f32| { let i = (r as usize).min(last - 1); let f = r - i as f32; let x = rows[i] + (rows[i + 1] - rows[i]) * f; let j = (k - total as f32).abs().min(total as f32); let (j0, g) = ((j as usize).min(total - 1), j); let g = g - j0 as f32;
            let at = |r: usize| ang[r][j0] + (ang[r][j0 + 1] - ang[r][j0]) * g; let a = at(i) + (at(i + 1) - at(i)) * f; col(x, a.sin()) };
        self.grid(&p, true, false, &c);
    }
    /// A fin: its outline in the x–y plane from the front of the root (y = 0) round the tip to the back of the root. Lens-shaped, fine at its edges.
    /// `col(reach 0..1, 0 front to 1 back)`, told by `self.at` which way up it is.
    pub fn fin(&mut self, o: &[[f32; 2]], f: Foil, col: Two) { self.fin2(o, f, &|u, v, _| col(u, v)); }
    /// As `fin`, its colour told the face as well: 1 toward +z, -1 toward -z.
    pub fn fin2(&mut self, o: &[[f32; 2]], f: Foil, col: &dyn Fn(f32, f32, f32) -> Vec3) {
        let mut tip = 0; for (i, p) in o.iter().enumerate() { if p[1].abs() > o[tip][1].abs() { tip = i; } } if tip == 0 || o.len() < 3 { return; }
        let (span, up) = (o[tip][1].abs(), o[tip][1].signum());
        let edge = |c: &mut dyn Iterator<Item = &[f32; 2]>, s: f32| { let mut last: Option<[f32; 2]> = None; for p in c { let h = p[1].abs(); if h >= s { return last.map_or(p[0], |l: [f32; 2]| { let d = h - l[1].abs(); if d < 1e-6 { p[0] } else { l[0] + (p[0] - l[0]) * (s - l[1].abs()) / d } }); } last = Some([p[0], h.max(last.map_or(0.0, |l| l[1]))]); } o[tip][0] };
        let us: Vec<f32> = (0..=f.rows).map(|r| (r as f32 / f.rows as f32 * FRAC_PI_2).sin()).collect();
        for face in [1.0f32, -1.0] {
            let p: Vec<Vec<Vec3>> = us.iter().enumerate().map(|(r, u)| { let s = span * u; let (a, b) = if r == f.rows { (o[tip][0], o[tip][0]) } else { (edge(&mut o[..=tip].iter(), s), edge(&mut o[tip..].iter().rev(), s)) }; let half = if f.cols > 1 { 0.5 * f.thick * (1.0 - u).max(0.0).sqrt().max(if r < f.rows { 0.25 } else { 0.0 }) } else { 0.0 };
                (0..=f.cols).map(|c| { let v = c as f32 / f.cols as f32; let w = if f.cols > 2 { v * v * 0.35 + v * 0.65 } else if f.cols == 2 { v * 0.8 + v * v * 0.2 } else { v }; let chord = (a - b).abs(); vec3(a + (b - a) * w, up * if r == 0 { -f.sink } else { s }, face * half * (PI * w.powf(0.6)).sin().max(0.0).powf(0.8) + f.cup * chord * 4.0 * w * (1.0 - w) + f.curl * span * u * u) }).collect() }).collect();
            let c = |r: f32, k: f32| { let i = (r as usize).min(f.rows - 1); col(us[i] + (us[i + 1] - us[i]) * (r - i as f32), k / f.cols as f32, face) };
            self.grid(&p, false, (face > 0.0) ^ (up < 0.0), &c);
        }
    }
    /// Both of a pair of fins set at `p` (on the +z side), swept back and drooping by so much (radians): `col(reach, 0 front to 1 back, whether the upper face)`.
    pub fn flipper(&mut self, p: Vec3, sweep: f32, droop: f32, o: &[[f32; 2]], f: Foil, col: &dyn Fn(f32, f32, bool) -> Vec3) { self.both(|c| c.within(Mat4::from_translation(p) * Mat4::from_rotation_y(-sweep) * Mat4::from_rotation_x(FRAC_PI_2 + droop), |c| c.fin2(o, f, &|u, v, face| col(u, v, face < 0.0)))); }
    /// A fin standing up at `p`.
    pub fn upright(&mut self, p: Vec3, o: &[[f32; 2]], f: Foil, col: Two) { self.within(Mat4::from_translation(p), |c| c.fin(o, f, col)); }
    /// A long fin standing on the back (`dir` 1) or under the belly (-1) from x0 back to x1, `n` pieces: its foot and its height by how far along (0 front to 1 back).
    #[allow(clippy::too_many_arguments)]
    pub fn crest(&mut self, (x0, x1): (f32, f32), n: usize, dir: f32, foot: Line, tall: Line, lean: f32, thick: f32, col: Two) {
        for face in [1.0f32, -1.0] {
            let p: Vec<Vec<Vec3>> = (0..=n).map(|k| { let t = k as f32 / n as f32; let x = x0 + (x1 - x0) * t; let h = tall(t); let y = foot(x); let w = if k == 0 || k == n { 0.0 } else { thick * 0.5 * face }; vec![vec3(x, y - dir * thick.max(0.004), w), vec3(x - lean * h, y + dir * h, 0.0)] }).collect();
            let c = |r: f32, k: f32| col(r / n as f32, k); self.grid(&p, false, (face < 0.0) ^ (dir < 0.0), &c);
        }
    }
    /// A round limb along a path, drawn to a point at both ends; `r` and `col` by how far along, `col`'s second how far round (0..1 from its top).
    pub fn tube(&mut self, path: &[Vec3], sides: usize, r: Line, col: Two) {
        let l = path.len(); if l < 2 { return; } let mut up = Vec3::Y; let mut p = vec![vec![path[0]; sides]];
        for k in 0..l { let d = (path[(k + 1).min(l - 1)] - path[k.saturating_sub(1)]).normalize_or(Vec3::X); let s = d.cross(up).try_normalize().unwrap_or_else(|| d.any_orthonormal_vector()); up = s.cross(d); let rr = r(k as f32 / (l - 1) as f32);
            p.push((0..sides).map(|j| { let (sn, cs) = (j as f32 / sides as f32 * TAU).sin_cos(); path[k] + (up * cs + s * sn) * rr }).collect()); }
        p.push(vec![path[l - 1]; sides]); let c = |row: f32, k: f32| col(((row - 1.0) / (l - 1) as f32).clamp(0.0, 1.0), k / sides as f32); self.grid(&p, true, false, &c);
    }
    pub fn limb(&mut self, path: &[Vec3], sides: usize, ra: f32, rb: f32, ink: Vec3) { self.tube(path, sides, &|t| ra + (rb - ra) * t, &|_, _| ink); }
    /// An egg of a thing: rows from its foot up. `col` takes the direction from its middle.
    pub fn blob(&mut self, mid: Vec3, r: Vec3, rows: usize, sides: usize, col: &dyn Fn(Vec3) -> Vec3) {
        let dir = |a: f32, b: f32| { let (s, c) = ((a / rows as f32 - 0.5) * PI).sin_cos(); let (sn, cs) = (b / sides as f32 * TAU).sin_cos(); vec3(c * cs, s, -c * sn) };
        let p: Vec<Vec<Vec3>> = (0..=rows).map(|a| (0..sides).map(|b| if a == 0 { mid - Vec3::Y * r.y } else if a == rows { mid + Vec3::Y * r.y } else { mid + dir(a as f32, b as f32) * r }).collect()).collect();
        self.grid(&p, true, false, &|a, b| col(dir(a, b)));
    }
    /// A spike from `a` to its point at `b`.
    pub fn spike(&mut self, a: Vec3, b: Vec3, r: f32, sides: usize, ink: Vec3) {
        let d = (b - a).normalize_or(Vec3::Y); let u = d.any_orthonormal_vector(); let w = d.cross(u); let ring = (0..sides).map(|k| { let (s, c) = (k as f32 / sides as f32 * TAU).sin_cos(); a + (u * c + w * s) * r }).collect(); self.grid(&[ring, vec![b; sides]], true, false, &|_, _| ink);
    }
    /// Rings of a low dome set on a skin at `p` facing `n`: (radius, height) from its crown out; `ink` for each ring between.
    pub fn dome(&mut self, p: Vec3, n: Vec3, sides: usize, rings: &[(f32, f32)], ink: &[Vec3]) {
        let u = (Vec3::X - n * n.x).try_normalize().unwrap_or_else(|| n.any_orthonormal_vector()); let w = n.cross(u); let g: Vec<Vec<Vec3>> = rings.iter().map(|(r, h)| (0..sides).map(|k| { let (s, c) = ((k as f32 + 0.5) / sides as f32 * TAU).sin_cos(); p + n * *h + (u * c + w * s) * *r }).collect()).collect();
        self.grid(&g, true, true, &|r, _| ink.get(r as usize).copied().unwrap_or(Vec3::ZERO));
    }
    /// Both eyes, at height `e` on the skin: a dark pupil in an iris. Level 2 has none.
    pub fn eyes(&mut self, s: &Shape, x: f32, e: f32, r: f32, sides: usize, iris: Vec3) {
        if self.q > 1 { return; } let a = e.clamp(-1.0, 1.0).asin(); let (p, n) = (s.at(x, a, 1.0), s.out(x, a, 1.0)); let black = rgb(0.008, 0.008, 0.01); let k = self.n(sides, 4, 3);
        self.both(|c| if c.q == 0 { c.dome(p, n, k, &[(0.0, r * 0.42), (r * 0.58, r * 0.34), (r, -r * 0.3)], &[black, iris]) } else { c.dome(p, n, k, &[(0.0, r * 0.4), (r, -r * 0.2)], &[black]) });
    }
    /// A line drawn on both flanks through (x, height) points: a mouth, a gill.
    pub fn line(&mut self, s: &Shape, path: &[[f32; 2]], width: f32, steps: usize, ink: Vec3) { self.both(|c| c.line1(s, path, width, steps, ink)); }
    fn line1(&mut self, s: &Shape, path: &[[f32; 2]], width: f32, steps: usize, ink: Vec3) {
        let seg = path.len().saturating_sub(1); if seg == 0 { return; }
        let pts: Vec<(Vec3, Vec3)> = (0..=steps).map(|k| { let t = k as f32 / steps as f32 * seg as f32; let i = (t as usize).min(seg - 1); let f = t - i as f32; let at = |j: usize| (path[j][0], path[j][1].clamp(-1.0, 1.0).asin()); let (a, b) = (at(i), at(i + 1)); let (x, a) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f); (s.at(x, a, 1.0), s.out(x, a, 1.0)) }).collect();
        self.ribbon(&pts, width, ink);
    }
    /// A narrow strip lying along places on a skin (each with the way it faces).
    pub fn ribbon(&mut self, p: &[(Vec3, Vec3)], width: f32, ink: Vec3) {
        let l = p.len(); if l < 2 { return; } let mut rows = Vec::with_capacity(l);
        for k in 0..l { let d = (p[(k + 1).min(l - 1)].0 - p[k.saturating_sub(1)].0).normalize_or(Vec3::X); let w = d.cross(p[k].1).normalize_or(Vec3::Y) * width * 0.5 * (PI * (0.1 + 0.8 * k as f32 / (l - 1) as f32)).sin().sqrt(); let q = p[k].0 + p[k].1 * width * 0.3; rows.push(vec![q + w, q - w]); }
        let o = (rows[0][1] - rows[0][0]).cross(rows[1][0] - rows[0][0]); self.grid(&rows, false, o.dot(p[0].1) < 0.0, &|_, _| ink);
    }
    /// A round mark on both flanks, its half-lengths along the body and round it, turned by `tilt`.
    #[allow(clippy::too_many_arguments)]
    pub fn mark(&mut self, s: &Shape, x: f32, e: f32, along: f32, round: f32, tilt: f32, sides: usize, ink: Vec3) { self.both(|c| c.mark1(s, x, e.clamp(-1.0, 1.0).asin(), 1.0, along, round, tilt, sides, ink)); }
    #[allow(clippy::too_many_arguments)]
    pub fn mark1(&mut self, s: &Shape, x: f32, a: f32, side: f32, along: f32, round: f32, tilt: f32, sides: usize, ink: Vec3) {
        let per = (s.at(x, a + 0.05, side) - s.at(x, a - 0.05, side)).length() * 10.0; let (ts, tc) = tilt.sin_cos(); let lift = along.min(round) * 0.1; let big = along.max(round) > 0.03;
        let at = |k: usize, f: f32| { let (sn, cs) = (k as f32 / sides as f32 * TAU).sin_cos(); let (u, v) = (cs * along * f, sn * round * f); let (u, v) = (u * tc - v * ts, u * ts + v * tc); let (x, a) = (x + u, a + v / per.max(1e-4)); s.at(x, a, side) + s.out(x, a, side) * lift };
        let mut g = vec![vec![at(0, 0.0); sides]]; if big { g.push((0..sides).map(|k| at(k, 0.55)).collect()); } g.push((0..sides).map(|k| at(k, 1.0)).collect()); self.grid(&g, true, side > 0.0, &|_, _| ink);
    }
}
/// The three levels of one animal `l` metres long, drawn by `f` in lengths of its own, with the distances each is good to.
pub fn levels(l: f32, f: impl Fn(&mut Clay)) -> fas_draw::Model {
    let far = [7.0 + 9.0 * l, 20.0 + 30.0 * l, (40.0 + 260.0 * l).min(2600.0)];
    fas_draw::Model { lods: (0..3).map(|q| { let mut c = Clay::new(q); c.at = Affine3A::from_scale(Vec3::splat(l)); f(&mut c); (c.m, far[q]) }).collect() }
}
