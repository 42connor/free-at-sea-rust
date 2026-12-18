//! Thins the ground as it comes in. A chunk is a lattice of 64 squares a side, plus whatever a cave, a floating raft, a
//! cliff or a skirt adds. Where the lattice is as good as flat (in height, light and colour) big triangles do for many
//! small ones: a right-triangulated net (after Mapbox's Martini), which has no gaps however unevenly it is cut. What is
//! not lattice stays as it came, and the squares about it whole.
//! And it finds the few triangles that can throw a shadow.
use fas_draw::{MeshData, Vertex};
use glam::Vec3;

const N: usize = 64;
const G: usize = N + 1;
const STEEPS: usize = 32;
/// Error 1: a twentieth of a square in height (a third of a pixel from where such a chunk is first seen), six steps of 255
/// in colour, or five degrees in the normal.
pub const FAIR: f32 = 1.0;
/// For what lies well under water seen from above it.
pub const ROUGH: f32 = 4.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Part { pub first: u32, pub count: u32 }
pub struct Lists { pub indices: Vec<u32>, pub full: Part, pub fair: Part, pub rough: Part,
    /// Every triangle that leans, the steepest first, and how many indices lean so much: what can shade, by the sun's height.
    pub steep: Part, pub steeps: [u32; STEEPS + 1] }
impl Default for Lists { fn default() -> Self { Self { indices: vec![], full: Part::default(), fair: Part::default(), rough: Part::default(), steep: Part::default(), steeps: [0; STEEPS + 1] } } }
impl Lists {
    /// What casts with the sun so high (`sun_y`: the sine). A ray to the sun can only enter solid ground through a face
    /// turned from the sun, and a face can be that only if it leans more than the sun stands high.
    pub fn casts(steep: Part, steeps: &[u32; STEEPS + 1], sun_y: f32) -> Part {
        let lean = (1.0 - sun_y * sun_y).max(0.0).sqrt() + 0.01;
        Part { first: steep.first, count: steeps[((lean * STEEPS as f32).ceil() as usize).min(STEEPS)] }
    }
}

fn pos(v: &Vertex) -> Vec3 { Vec3::from(v.pos) }
/// How wrong the middle is if it is drawn as the mean of the two ends.
fn wrong(a: &Vertex, b: &Vertex, m: &Vertex, cell: f32) -> f32 {
    let mut e = ((a.pos[1] + b.pos[1]) * 0.5 - m.pos[1]).abs() / (cell * 0.05);
    for k in 0..4 { e = e.max((a.color[k] as f32 + b.color[k] as f32 - 2.0 * m.color[k] as f32).abs() / 12.0); }
    for k in 0..3 { e = e.max((a.normal[k] as f32 + b.normal[k] as f32 - 2.0 * m.normal[k] as f32).abs() / 22.0); }
    if a.kind[0] != m.kind[0] || b.kind[0] != m.kind[0] { e = e.max(3.0); }
    if e.is_finite() { e } else { f32::MAX }
}
/// The corners of the net's triangle `i`, the right angle last.
fn tri(i: usize) -> [(usize, usize); 3] {
    let mut id = i + 2;
    let (mut a, mut b, mut c) = if id & 1 == 1 { ((0, 0), (N, N), (N, 0)) } else { ((N, N), (0, 0), (0, N)) };
    while id >> 1 > 1 {
        id >>= 1;
        let m = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
        if id & 1 == 1 { b = a; a = c; } else { a = b; b = c; }
        c = m;
    }
    [a, b, c]
}
fn mid(a: (usize, usize), b: (usize, usize)) -> (usize, usize) { ((a.0 + b.0) / 2, (a.1 + b.1) / 2) }
fn at(p: (usize, usize)) -> usize { p.1 * G + p.0 }

struct Net<'a> { wrong: &'a [f32], most: f32, /// The halves of each square that came out at full fineness: one, the other or both.
    halves: Vec<u8>, verts: &'a [Vertex], out: &'a mut Vec<u32> }
impl Net<'_> {
    fn put(&mut self, t: [usize; 3]) {
        let [a, b, c] = t; let (p, q, r) = (pos(&self.verts[a]), pos(&self.verts[b]), pos(&self.verts[c]));
        let up = (q.z - p.z) * (r.x - p.x) - (q.x - p.x) * (r.z - p.z) > 0.0;
        self.out.extend(if up { [a as u32, b as u32, c as u32] } else { [a as u32, c as u32, b as u32] });
    }
    fn cut(&mut self, a: (usize, usize), b: (usize, usize), c: (usize, usize)) {
        if a.0.abs_diff(c.0) + a.1.abs_diff(c.1) > 1 {
            let m = mid(a, b);
            if self.wrong[at(m)] > self.most { self.cut(c, a, m); self.cut(b, c, m); } else { self.put([at(a), at(b), at(c)]); }
            return;
        }
        // Half a square: kept back until it is known whether the other half is wanted too.
        let (x, y) = (a.0.min(b.0), a.1.min(b.1));
        self.halves[y * N + x] |= 1 << ((c.0 - x) + 2 * (c.1 - y));
    }
}

/// `keep_full`: whether the mesh as it came is wanted too (it is, right at the eye). `under`: whether any of it is under water.
pub fn lists(m: &MeshData, keep_full: bool, under: bool) -> Lists {
    let n = m.verts.len(); let mut out = Lists::default();
    let cell = if n >= G * G { m.verts[1].pos[0] - m.verts[0].pos[0] } else { 0.0 };
    let lattice = cell > 0.0 && (0..G * G).all(|i| { let p = &m.verts[i].pos; let o = &m.verts[0].pos; (p[0] - o[0] - (i % G) as f32 * cell).abs() < cell * 0.01 && (p[2] - o[2] - (i / G) as f32 * cell).abs() < cell * 0.01 });
    let part = |out: &Lists, from: usize| Part { first: from as u32, count: (out.indices.len() - from) as u32 };
    // Which squares are just their two triangles; everything else is passed on as it is.
    let mut own = vec![[u32::MAX; 2]; if lattice { N * N } else { 0 }]; let mut other = vec![];
    for (k, t) in m.indices.chunks_exact(3).enumerate() {
        let square = (|| {
            if !lattice || t.iter().any(|&i| i as usize >= G * G) { return None; }
            let x = t.iter().map(|i| *i as usize % G).min()?; let y = t.iter().map(|i| *i as usize / G).min()?;
            if x >= N || y >= N || t.iter().any(|i| *i as usize % G > x + 1 || *i as usize / G > y + 1) { return None; }
            Some(y * N + x)
        })();
        match square.map(|s| &mut own[s]) { Some(o) if o[0] == u32::MAX => o[0] = k as u32, Some(o) if o[1] == u32::MAX => o[1] = k as u32, _ => other.push(k as u32) }
    }
    if keep_full || !lattice { out.indices.extend_from_slice(&m.indices); out.full = part(&out, 0); }
    if lattice {
        let mut e = vec![0.0f32; G * G];
        for (s, o) in own.iter().enumerate() { if o[1] == u32::MAX {
            if o[0] != u32::MAX { other.push(o[0]); }
            let (x, y) = (s % N, s / N); for p in [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)] { e[at(p)] = f32::MAX; }
        } }
        let parents = 2 * N * N - 2 - N * N;
        for i in (0..2 * N * N - 2).rev() {
            let [a, b, c] = tri(i); let m0 = mid(a, b);
            let mut w = wrong(&m.verts[at(a)], &m.verts[at(b)], &m.verts[at(m0)], cell);
            // Along the border the next chunk may have cut otherwise: there it is to be truer.
            if m0.0 % N == 0 || m0.1 % N == 0 { w *= 3.0; }
            if i < parents { w = w.max(e[at(mid(a, c))]).max(e[at(mid(b, c))]); }
            e[at(m0)] = e[at(m0)].max(w);
        }
        let thin = |out: &mut Lists, most: f32| {
            let from = out.indices.len();
            for k in &other { out.indices.extend_from_slice(&m.indices[*k as usize * 3..][..3]); }
            let mut net = Net { wrong: &e, most, halves: vec![0; N * N], verts: &m.verts, out: &mut out.indices };
            net.cut((0, 0), (N, N), (N, 0)); net.cut((N, N), (0, 0), (0, N));
            let halves = std::mem::take(&mut net.halves);
            for (s, &h) in halves.iter().enumerate() {
                if h == 0 || own[s][1] == u32::MAX { continue; }
                // Whole squares as they came; half a one as the net has it.
                if h.count_ones() == 2 { for k in own[s] { net.out.extend_from_slice(&m.indices[k as usize * 3..][..3]); } continue; }
                let (x, y) = (s % N, s / N); let c = h.trailing_zeros() as usize; let (cx, cy) = (c & 1, c >> 1);
                net.put([at((x + 1 - cx, y + cy)), at((x + cx, y + 1 - cy)), at((x + cx, y + cy))]);
            }
            part(out, from)
        };
        out.fair = thin(&mut out, FAIR);
        out.rough = if under { thin(&mut out, ROUGH) } else { out.fair };
    } else { out.fair = out.full; out.rough = out.full; }
    if !keep_full { out.full = out.fair; }
    // What leans, the steepest first. Skirts hang inside the ground and shade nothing.
    let mut by: [Vec<u32>; STEEPS] = Default::default();
    for (k, t) in m.indices.chunks_exact(3).enumerate() {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| pos(&m.verts[i as usize]));
        if n > G * G && t.iter().any(|&i| i as usize >= G * G) { let same = |p: Vec3, q: Vec3| p.x == q.x && p.z == q.z; if same(a, b) || same(b, c) || same(c, a) { continue; } }
        let y = (b - a).cross(c - a).normalize_or(Vec3::Y).y;
        if y < 0.999 { by[((y.max(0.0) * STEEPS as f32) as usize).min(STEEPS - 1)].push(k as u32); }
    }
    let from = out.indices.len();
    for (i, l) in by.iter().enumerate() { for k in l { out.indices.extend_from_slice(&m.indices[*k as usize * 3..][..3]); } out.steeps[i + 1] = (out.indices.len() - from) as u32; }
    out.steep = part(&out, from);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use fas_draw::Mat;
    use std::collections::HashMap;
    fn land(h: impl Fn(f32, f32) -> f32) -> MeshData {
        let mut m = MeshData::default();
        for j in 0..G { for i in 0..G { let (x, z) = (i as f32 * 2.0, j as f32 * 2.0); m.verts.push(Vertex::new(Vec3::new(x, h(x, z), z), Vec3::Y, Vec3::splat(0.5), Mat::Matte)); } }
        for j in 0..N as u32 { for i in 0..N as u32 { let a = j * G as u32 + i; let (b, c, d) = (a + 1, a + G as u32, a + G as u32 + 1); m.indices.extend([a, c, b, b, c, d]); } }
        m
    }
    /// Every edge inside is shared by two triangles that run along it opposite ways; nothing is folded; it covers the whole.
    fn sound(m: &MeshData, l: &Lists, p: Part, hole: f32) {
        let ix = &l.indices[p.first as usize..(p.first + p.count) as usize];
        let mut edges: HashMap<(u32, u32), i32> = HashMap::new(); let mut area = 0.0;
        for t in ix.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| pos(&m.verts[i as usize])); let y = (b - a).cross(c - a).y; assert!(y > 0.0); area += y * 0.5;
            for k in 0..3 { *edges.entry((t[k], t[(k + 1) % 3])).or_default() += 1; }
        }
        assert!((area - (128.0 * 128.0 - hole)).abs() < 1.0, "{area}");
        if hole == 0.0 { for (&(a, b), n) in &edges {
            let (p, q) = (pos(&m.verts[a as usize]), pos(&m.verts[b as usize])); let rim = |v: f32, w: f32| v == w && (v == 0.0 || v == 128.0);
            assert!(*n == 1 && (edges.contains_key(&(b, a)) || rim(p.x, q.x) || rim(p.z, q.z)), "{p} {q}");
        } }
    }
    #[test]
    fn flat_land_is_thinned_and_has_no_gaps() {
        let flat = land(|_, _| 1.0); let l = lists(&flat, true, true); assert_eq!(l.full.count, 64 * 64 * 6); assert_eq!(l.fair.count, 6); sound(&flat, &l, l.fair, 0.0);
        for k in [0.3, 2.0, 9.0] {
            let m = land(|x, z| if x > 60.0 { (x * 0.11).sin() * (z * 0.07).cos() * k } else { 0.0 }); let l = lists(&m, false, true);
            sound(&m, &l, l.fair, 0.0); sound(&m, &l, l.rough, 0.0); assert!(l.rough.count <= l.fair.count && l.fair.count < 64 * 64 * 6);
        }
    }
    #[test]
    fn what_is_not_lattice_is_kept() {
        let mut m = land(|_, _| 0.0); let at = (20 * N + 30) * 6; m.indices.drain(at..at + 6);
        let l = lists(&m, false, false); sound(&m, &l, l.fair, 4.0);
        let odd = MeshData { verts: m.verts[..5].to_vec(), indices: vec![0, 1, 2] }; assert_eq!(lists(&odd, false, true).fair.count, 3);
        assert_eq!(lists(&MeshData::default(), false, true).fair.count, 0);
    }
    #[test]
    fn only_what_leans_past_the_sun_shades() {
        let m = land(|x, _| (x - 64.0).max(0.0)); let l = lists(&m, false, false);      // half flat, half at 45 degrees
        assert_eq!(Lists::casts(l.steep, &l.steeps, 0.85).count, 0);
        assert_eq!(Lists::casts(l.steep, &l.steeps, 0.5).count, 64 * 32 * 6);
    }
}
