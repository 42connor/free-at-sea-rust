//! The ground as triangles. Each chunk is 64 squares a side of the lattice. Where nothing is hollow the squares are the
//! height field itself (steep ones cut into level bands, so a cliff has corners to colour); where a cave, an arch or a dig
//! comes to the surface those squares are left out and the true solid is drawn there by marching tetrahedra, whose edge
//! falls exactly on the squares' own edges. Passages under whole ground are drawn the same way. Between one level of
//! detail and the next a skirt hangs from the border.
use super::{Dig, Ground, GroundMesh, GroundVertex, Land, hash::*, paint, plan::*, world::over};
use super::field::{PINCH, Probe, Stuff};
use glam::{Vec2, Vec3, vec2, vec3};

const N: i32 = 64;
const PAD: i32 = 4;
const W: i32 = N + 2 * PAD + 1;
const BRICK: i32 = 8;

enum Hole<'a> { Cut(&'a Sea, &'a Carve), Dug(&'a Dig) }
struct Prim<'a> { hole: Hole<'a>, lo: Vec3, hi: Vec3 }
impl Prim<'_> {
    /// The radius of its narrowest place, or 0 for a dig.
    fn wide(&self) -> f32 { match self.hole { Hole::Cut(_, c) => c.size(), Hole::Dug(_) => 0.0 } }
    #[inline] fn far(&self, l: &Land, p: Vec3) -> f32 {
        match self.hole {
            Hole::Cut(s, c) => c.far(s, vec3(p.x - s.mid.x, p.y, p.z - s.mid.y)),
            Hole::Dug(d) => { let c = d.far(p); if c < 1.0 { let deep = l.world.high(p.x, p.z) - p.y; if deep > 40.0 { return c.max(deep - super::bedrock(p.x, p.z)); } } c }
        }
    }
}
/// The nearest of some hollows; digs run softly into one another (as `Land::dug` has it).
fn hollow(l: &Land, list: &[&Prim], p: Vec3, most: f32) -> f32 {
    let (mut c, mut dug) = (most, f32::INFINITY);
    for q in list { let far = q.far(l, p); if matches!(q.hole, Hole::Dug(d) if d.kind == 0) { dug = super::soft(dug, far); } else { c = c.min(far); } }
    c.min(dug)
}
/// A corner of the drawn solid before it is painted: where, whether on the ground's own skin, and which brick's hollows are about it.
struct Raw { pos: Vec3, outer: bool, brick: u32 }
/// Whether a dig can change the near meshes (lod 0 and 1) of a chunk.
fn reaches(d: &Dig, s: f32, cx: i32, cz: i32) -> bool {
    let side = 64.0 * s; let (x0, z0) = (cx as f32 * side, cz as f32 * side); let m = 1.75 * s;
    if d.kind != 0 { let (lo, hi) = d.bounds(); return lo.x < x0 + side + m && hi.x > x0 - m && lo.z < z0 + side + m && hi.z > z0 - m; }
    let (dx, dz) = (d.at[0] - d.at[0].clamp(x0, x0 + side), d.at[2] - d.at[2].clamp(z0, z0 + side)); let m = d.r + m; dx * dx + dz * dz < m * m
}
pub fn touched(l: &Land, d: &Dig) -> Vec<(u8, i32, i32)> {
    let mut out = vec![]; let (lo, hi) = d.bounds();
    for lod in 0..super::LODS {
        let s = (1i32 << lod) as f32; let side = 64.0 * s;
        if lod < 2 {
            let m = 1.75 * s; let g = |v: f32| fl(v / side);
            for cz in g(lo.z - m)..=g(hi.z + m) { for cx in g(lo.x - m)..=g(hi.x + m) { if reaches(d, s, cx, cz) { out.push((lod, cx, cz)); } } }
        } else {
            for j in fl(lo.z / s)..=fl(hi.z / s) + 1 { for i in fl(lo.x / s)..=fl(hi.x / s) + 1 {
                let (x, z) = (i as f32 * s, j as f32 * s); let Some((a, b)) = d.span(x, z) else { continue };
                let h = l.height(x, z); if h < a - 0.1 || h > b + 0.1 { continue; }
                for cz in fl((j - PAD - N) as f32 / 64.0)..=fl((j + PAD) as f32 / 64.0) { for cx in fl((i - PAD - N) as f32 / 64.0)..=fl((i + PAD) as f32 / 64.0) {
                    let has = |k: i32, c: i32| k >= c * N - PAD && k <= c * N + N + PAD; if has(i, cx) && has(j, cz) && !out.contains(&(lod, cx, cz)) { out.push((lod, cx, cz)); }
                } }
            } }
        }
    }
    out
}

struct Work<'a> {
    l: &'a Land, s: i32, sf: f32, ox: i32, oz: i32,
    grid: Vec<(Probe, u8)>, v: Vec<GroundVertex>, ix: Vec<u32>,
    /// The corners' numbers of the floating layer's top and underside (`u32::MAX`: none).
    top: Vec<u32>, under: Vec<u32>,
    open: Vec<bool>,
    /// Corners put along an edge between two others: by the lower and the higher number, in that order.
    extra: Map<(u32, u32), Vec<u32>>, bands: Map<(u32, u32), Vec<u32>>,
}
impl Work<'_> {
    #[inline] fn g(&self, i: i32, j: i32) -> &Probe { &self.grid[((j + PAD) * W + i + PAD) as usize].0 }
    #[inline] fn sea(&self, i: i32, j: i32) -> &Sea { self.l.world.sea(self.grid[((j + PAD) * W + i + PAD) as usize].1 as usize) }
    #[inline] fn corner(i: i32, j: i32) -> u32 { (j * (N + 1) + i) as u32 }
    /// Uneven light on bare rock, so a cliff is not one smooth sheet.
    fn rough(&self, n: Vec3, p: Vec3) -> Vec3 {
        let k = smooth(0.85, 0.6, n.y) * 0.42; if k <= 0.0 || self.s > 8 { return n; } let f = 0.34 / self.sf.min(3.0);
        (n + vec3(vn3(p.x * f, p.y * f * 1.6, p.z * f, 401), vn3(p.x * f, p.y * f * 2.2, p.z * f, 402) * 1.2, vn3(p.x * f, p.y * f * 1.6, p.z * f, 403)) * k).normalize()
    }
    fn vertex(&self, i: i32, j: i32, layer: u8) -> GroundVertex {
        let y = |a: i32, b: i32| { let p = self.g(i + a, j + b); match layer { 0 => p.h, 1 => p.top, _ => p.under } }; let here = y(0, 0);
        let near = |a: i32, b: i32| if layer == 0 || self.g(i + a, j + b).slab { y(a, b) } else { here - if layer == 1 { self.sf * 0.5 } else { -self.sf * 0.5 } };
        let g = vec2(near(1, 0) - near(-1, 0), near(0, 1) - near(0, -1)) / (2.0 * self.sf);
        let n = vec3(-g.x, 1.0, -g.y).normalize(); let n = if layer == 2 { -n } else { n };
        let (wx, wz) = ((self.ox + i * self.s) as f32, (self.oz + j * self.s) as f32); let pos = vec3((i * self.s) as f32, here, (j * self.s) as f32);
        let mut shut = 0.0; if layer < 2 { for (a, b) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)] { let k = if a * b == 0 { 1.0 } else { 0.707 }; for r in [2, 4] { shut += ((y(a * r, b * r) - here) * k / (r as f32 * self.sf)).clamp(0.0, 1.5); } } }
        let mut p = self.g(i, j); if layer > 0 && !p.slab { for (a, b) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)] { let q = self.g(i + a, j + b); if q.slab { p = q; break; } } }
        let sea = self.sea(i, j); let (mut color, sheen) = paint::paint(sea, p, layer > 0, wx, here, wz, n.y.abs());
        // The drowned rim of a raft is dark with weed, so its edge does not show.
        if layer == 1 && p.stuff != Stuff::Ice { color *= mix(1.0, 0.22, smooth(0.12, -0.35, here)); }
        GroundVertex { pos, normal: self.rough(n, vec3(wx, here, wz)), color, sheen, ao: if layer == 2 { 0.45 } else { 1.0 - 0.5 * (shut * 0.075).min(1.0) } - if layer == 0 && p.slab { 0.35 } else { 0.0 } }
    }
    /// The corners along an edge from a to b, not counting a and b: where something hollow meets it, or a steep one's bands.
    fn along(&mut self, a: u32, b: u32) -> (Vec<u32>, bool) {
        let key = (a.min(b), a.max(b)); let turn = |mut v: Vec<u32>| { if a > b { v.reverse(); } v };
        if let Some(e) = self.extra.get(&key) { return (turn(e.clone()), true); }
        let (p, q) = (self.v[key.0 as usize], self.v[key.1 as usize]); let band = 3.0 * self.sf; let dy = q.pos.y - p.pos.y;
        if dy.abs() <= band * 1.6 { return (vec![], false); }
        if let Some(e) = self.bands.get(&key) { return (turn(e.clone()), false); }
        let (lo, hi) = (p.pos.y.min(q.pos.y), p.pos.y.max(q.pos.y)); let mut list = vec![]; let (k0, k1) = (fl((lo + band * 0.3) / band) + 1, fl((hi - band * 0.3) / band));
        for k in k0..=k1.min(k0 + 60) {
            let y = k as f32 * band; let t = (y - p.pos.y) / dy; let pos = p.pos.lerp(q.pos, t).with_y(y); let w = vec3(pos.x + self.ox as f32, y, pos.z + self.oz as f32);
            let near = if t < 0.5 { p } else { q }; let (i, j) = ((near.pos.x / self.sf).round() as i32, (near.pos.z / self.sf).round() as i32);
            let n = p.normal.lerp(q.normal, t).normalize_or(Vec3::Y); let flat = n.y.abs().min(0.5);
            let (color, sheen) = paint::paint(self.sea(i, j), self.g(i, j), self.g(i, j).slab, w.x, y, w.z, flat);
            list.push(self.v.len() as u32); self.v.push(GroundVertex { pos, normal: self.rough(n.with_y(flat).normalize(), w), color, sheen, ao: mix(p.ao, q.ao, t) });
        }
        if dy < 0.0 { list.reverse(); }
        self.bands.insert(key, list.clone()); (turn(list), false)
    }
    /// One triangle, its corners counter-clockwise from outside, with whatever lies along its edges.
    fn tri(&mut self, a: u32, b: u32, c: u32, seam: bool) {
        let y = |w: &Self, k: u32| w.v[k as usize].pos.y; let (ya, yb, yc) = (y(self, a), y(self, b), y(self, c));
        if !seam && (ya - yb).abs().max((yb - yc).abs()).max((yc - ya).abs()) <= 4.8 * self.sf { self.ix.extend([a, b, c]); return; }
        let (e, f, g) = (self.along(a, b), self.along(b, c), self.along(c, a));
        if e.0.is_empty() && f.0.is_empty() && g.0.is_empty() { self.ix.extend([a, b, c]); return; }
        if e.1 || f.1 || g.1 {
            let (p, q, r) = (self.v[a as usize], self.v[b as usize], self.v[c as usize]); let m = self.v.len() as u32;
            self.v.push(GroundVertex { pos: (p.pos + q.pos + r.pos) / 3.0, normal: (p.normal + q.normal + r.normal).normalize_or(Vec3::Y), color: (p.color + q.color + r.color) / 3.0, sheen: (p.sheen + q.sheen + r.sheen) / 3.0, ao: (p.ao + q.ao + r.ao) / 3.0 });
            let mut round = vec![a]; round.extend(e.0); round.push(b); round.extend(f.0); round.push(c); round.extend(g.0);
            for k in 0..round.len() { self.ix.extend([round[k], round[(k + 1) % round.len()], m]); }
            return;
        }
        // Down both sides from the top corner to the bottom one.
        let mut o = [(ya, a), (yb, b), (yc, c)]; o.sort_by(|p, q| q.0.total_cmp(&p.0)); let (t, m, d) = (o[0].1, o[1].1, o[2].1);
        let even = (t, m, d) == (a, b, c) || (t, m, d) == (b, c, a) || (t, m, d) == (c, a, b);
        let mut left = vec![t]; left.extend(self.along(t, d).0); left.push(d); let mut right = vec![t]; right.extend(self.along(t, m).0); right.push(m); right.extend(self.along(m, d).0); right.push(d);
        let (mut i, mut j) = (0, 0);
        while i + 1 < left.len() || j + 1 < right.len() {
            let goes = j + 1 >= right.len() || (i + 1 < left.len() && y(self, left[i + 1]) >= y(self, right[j + 1]));
            let next = if goes { left[i + 1] } else { right[j + 1] }; let t = [left[i], right[j], next]; if goes { i += 1; } else { j += 1; }
            if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] { self.ix.extend(if even { t } else { [t[0], t[2], t[1]] }); }
        }
    }
    /// A border's skirt under the corners a to b, hung `drop` down (or up, for an underside).
    fn skirt(&mut self, a: u32, b: u32, drop: f32, flip: bool) {
        let mut line = vec![a]; line.extend(self.along(a, b).0); line.push(b); let base = self.v.len() as u32;
        for &k in &line { let mut v = self.v[k as usize]; v.pos.y -= drop; self.v.push(v); }
        for k in 0..line.len() - 1 { let (p, q, r, s) = (line[k], line[k + 1], base + k as u32 + 1, base + k as u32); self.ix.extend(if flip { [p, r, q, p, s, r] } else { [p, q, r, p, r, s] }); }
    }
    /// The layers over a square, as their least and most height.
    fn spans(&self, i: i32, j: i32) -> [Option<(f32, f32)>; 3] {
        let n = [self.g(i, j), self.g(i + 1, j), self.g(i, j + 1), self.g(i + 1, j + 1)]; let f = |v: [f32; 4]| Some((v[0].min(v[1]).min(v[2]).min(v[3]), v[0].max(v[1]).max(v[2]).max(v[3])));
        let floats = n.iter().any(|p| p.slab); [f(n.map(|p| p.h)), if floats { f(n.map(|p| p.top)) } else { None }, if floats { f(n.map(|p| p.under)) } else { None }]
    }
}

pub fn chunk(l: &Land, lod: u8, cx: i32, cz: i32) -> GroundMesh {
    let s = 1i32 << lod; let sf = s as f32; if cx.unsigned_abs().max(cz.unsigned_abs()) > 6000 { return GroundMesh::default(); }
    let (ox, oz) = (cx * N * s, cz * N * s); if l.world.count() == 0 { return GroundMesh::default(); }
    let bare = l.bare(); let mut grid = Vec::with_capacity((W * W) as usize);
    for j in -PAD..=N + PAD { for i in -PAD..=N + PAD {
        let (x, z) = ((ox + i * s) as f32, (oz + j * s) as f32); let (mut p, sea) = l.world.probe(x, z);
        // Far off, what is dug is only a lower ground.
        if lod >= 2 && !l.digs.is_empty() && l.digs_by(x, z).next().is_some() { let h = l.height(x, z); if h > bare.height(x, z) - 0.01 { } else if p.slab { p.top = p.top.min(h).max(p.under); } else { p.h = p.h.min(h); } }
        grid.push((p, sea as u8));
    } }
    let mut w = Work { l, s, sf, ox, oz, grid, v: Vec::with_capacity(5200), ix: Vec::with_capacity(27000), top: vec![], under: vec![], open: vec![false; (N * N) as usize], extra: Map::default(), bands: Map::default() };
    for j in 0..=N { for i in 0..=N { let v = w.vertex(i, j, 0); w.v.push(v); } }
    if (-1..=N + 1).any(|j| (-1..=N + 1).any(|i| w.g(i, j).slab)) {
        w.top = vec![u32::MAX; ((N + 1) * (N + 1)) as usize]; w.under = w.top.clone();
        for j in 0..=N { for i in 0..=N { if (-1..=1).any(|b| (-1..=1).any(|a| w.g(i + a, j + b).slab)) { for layer in [1, 2] { let v = w.vertex(i, j, layer); let k = w.v.len() as u32; w.v.push(v); if layer == 1 { w.top[Work::corner(i, j) as usize] = k; } else { w.under[Work::corner(i, j) as usize] = k; } } } } }
    }
    let (lo, hi) = (vec2(ox as f32, oz as f32), vec2((ox + N * s) as f32, (oz + N * s) as f32));
    let mut prims: Vec<Prim> = vec![];
    for i in 0..l.world.count() {
        // Only seas near enough to have land here.
        let c = (lo + hi) * 0.5; let reach = 1500.0 + sf * 46.0; let mid = l.atlas.seas.get(i).map_or(Vec2::INFINITY, |m| m.1); if mid.distance(c) > reach { continue; }
        let sea = l.world.sea(i); let (a, b) = (lo - sea.mid - 3.0 * sf, hi - sea.mid + 3.0 * sf);
        for (k, c) in sea.carves.iter().enumerate() { if c.size() < sf * 0.9 { continue; } let (p, q) = sea.carve_box(k); if p.x > b.x || q.x < a.x || p.z > b.y || q.z < a.y { continue; } let m = vec3(sea.mid.x, 0.0, sea.mid.y); prims.push(Prim { hole: Hole::Cut(sea, c), lo: p + m, hi: q + m }); }
    }
    let mut dug = false;
    if lod < 2 && !l.digs.is_empty() { for d in &l.digs { if reaches(d, sf, cx, cz) { dug = true; let c: Vec3 = d.at.into(); let (lo, hi) = d.bounds(); let _ = c; prims.push(Prim { hole: Hole::Dug(d), lo, hi }); } } }
    if !prims.is_empty() { holes(&mut w, &prims, if dug { 2 } else { 1 }); }
    for j in 0..N { for i in 0..N {
        if w.open[(j * N + i) as usize] { continue; }
        let (a, b, c, d) = (Work::corner(i, j), Work::corner(i + 1, j), Work::corner(i, j + 1), Work::corner(i + 1, j + 1)); let seam = !w.extra.is_empty() && (-1..=1).any(|y| (-1..=1).any(|x| (0..N).contains(&(i + x)) && (0..N).contains(&(j + y)) && w.open[((j + y) * N + i + x) as usize])); w.tri(a, c, b, seam); w.tri(b, c, d, seam);
        if !w.top.is_empty() && w.spans(i, j)[1].is_some() { let k = [a, b, c, d].map(|k| k as usize); let (t, u) = (k.map(|k| w.top[k]), k.map(|k| w.under[k])); if t.contains(&u32::MAX) { continue; } w.tri(t[0], t[2], t[1], seam); w.tri(t[1], t[2], t[3], seam); w.tri(u[0], u[1], u[2], seam); w.tri(u[1], u[3], u[2], seam); }
    } }
    // Skirts: as deep as the border could stand off a coarser or finer neighbour's.
    for k in 0..N { for (a, b, cell, flip) in [((k, 0), (k + 1, 0), (k, 0), false), ((k, N), (k + 1, N), (k, N - 1), true), ((0, k), (0, k + 1), (0, k), true), ((N, k), (N, k + 1), (N - 1, k), false)] {
        if w.open[(cell.1 * N + cell.0) as usize] { continue; }
        let step = (b.0 - a.0, b.1 - a.1); let mut range = (f32::INFINITY, f32::NEG_INFINITY); for n in -2..=3 { let h = w.g(a.0 + step.0 * n, a.1 + step.1 * n).h; range = (range.0.min(h), range.1.max(h)); }
        let drop = ((range.1 - range.0) * 1.05 + sf * 0.5).min(160.0); let (p, q) = (Work::corner(a.0, a.1), Work::corner(b.0, b.1)); let mut drop = drop;
        if !prims.is_empty() { let (m0, m1) = (w.v[p as usize].pos + vec3(ox as f32, 0.0, oz as f32), w.v[q as usize].pos + vec3(ox as f32, 0.0, oz as f32)); let mut y = 0.0; while y < drop { if [0.0, 0.5, 1.0].iter().any(|t| { let at = m0.lerp(m1, *t) - Vec3::Y * y; prims.iter().any(|h| at.cmpgt(h.lo - 1.0).all() && at.cmplt(h.hi + 1.0).all() && h.far(l, at) < 0.3 * sf) }) { drop = y; } y += sf; } }
        if drop > 0.0 { w.skirt(p, q, drop, flip); }
        if !w.top.is_empty() { let (t0, t1, u0, u1) = (w.top[p as usize], w.top[q as usize], w.under[p as usize], w.under[q as usize]); if t0 != u32::MAX && t1 != u32::MAX && (w.g(a.0, a.1).slab || w.g(b.0, b.1).slab) { let thick = ((w.v[t0 as usize].pos.y - w.v[u0 as usize].pos.y).max(w.v[t1 as usize].pos.y - w.v[u1 as usize].pos.y) * 0.5).min(sf * 1.5); w.skirt(t0, t1, thick, flip); w.skirt(u0, u1, -thick, !flip); } }
    } }
    GroundMesh { origin: vec3(ox as f32, 0.0, oz as f32), verts: w.v, indices: w.ix }
}

/// Finds which squares something hollow breaks through, and draws the true solid there and down every passage. `m` voxels to a square's side.
fn holes(w: &mut Work, prims: &[Prim], m: i32) {
    let (l, s, sf) = (w.l, w.s, w.sf); let v = sf / m as f32; let reach = sf * 1.21 + v;
    let o = vec2(w.ox as f32, w.oz as f32); let side = (BRICK * s) as f32;
    let near = |bx: i32, bz: i32| -> Vec<&Prim> { let a = o + vec2(bx as f32, bz as f32) * side - 1.5 * sf; let b = a + side + 3.0 * sf; prims.iter().filter(|p| p.lo.x < b.x && p.hi.x > a.x && p.lo.z < b.y && p.hi.z > a.y).collect() };
    let bricks: Vec<(i32, i32, Vec<&Prim>)> = (0..N / BRICK).flat_map(|z| (0..N / BRICK).map(move |x| (x, z))).map(|(x, z)| (x, z, near(x, z))).filter(|b| !b.2.is_empty()).collect();
    for (bx, bz, list) in &bricks { for j in bz * BRICK..(bz + 1) * BRICK { for i in bx * BRICK..(bx + 1) * BRICK {
        let mid = o + vec2(i as f32 + 0.5, j as f32 + 0.5) * sf; let mut hit = false;
        'spans: for (lo, hi) in w.spans(i, j).into_iter().flatten() { for p in list {
            if p.lo.x > mid.x + reach || p.hi.x < mid.x - reach || p.lo.z > mid.y + reach || p.hi.z < mid.y - reach { continue; }
            let (a, b) = ((lo - 0.3 * sf).max(p.lo.y - reach), (hi + 0.3 * sf).min(p.hi.y + reach)); if a > b { continue; }
            let n = ((b - a) / sf).ceil() as i32; for k in 0..=n { if p.far(l, vec3(mid.x, (a + k as f32 * sf).min(b), mid.y)) < reach { hit = true; break 'spans; } }
        } }
        w.open[(j * N + i) as usize] = hit;
    } } }
    let n = BRICK * m; let e = (n + 1) as usize; let mut d = vec![(0.0f32, 0.0f32); e * e * e]; let mut cols = vec![(0.0f32, 0.0f32, 0.0f32, false); e * e]; let mut high = vec![0.0f32; e * e];
    let mut heres: Vec<Vec<&Prim>> = vec![]; let sub = n as usize / 4; let mut whole = vec![f32::NAN; sub * sub * sub]; let (mut raw, mut faces, mut to): (Vec<Raw>, Vec<[u32; 3]>, Vec<u32>) = (vec![], vec![], vec![]);
    // This brick's own corners by place, marked with its number: only a new one has to be sought among its neighbours'.
    let mut own = vec![(0u32, 0u32); e * e * e * 8]; let mut solid = vec![0u8; e * e * e]; let mut mark = 0u32;
    let mut made: Map<u64, u32> = Map::default(); let mut kind: Map<u32, (u8, u8, u64)> = Map::default(); let base = w.v.len() as u32;
    for (bx, bz, list) in &bricks {
        let (ci, cj) = (bx * BRICK, bz * BRICK);
        // The heights these bricks must cover.
        let (mut a, mut b) = (f32::INFINITY, f32::NEG_INFINITY); let mut ceiling = f32::NEG_INFINITY; let mut any: Vec<(f32, f32)> = vec![]; let mut flat = [[None; 3]; (BRICK * BRICK) as usize];
        for j in 0..BRICK { for i in 0..BRICK { let sp = w.spans(ci + i, cj + j); flat[(j * BRICK + i) as usize] = sp; let open = w.open[((cj + j) * N + ci + i) as usize]; for q in sp.into_iter().flatten() { ceiling = ceiling.max(q.1); if open { a = a.min(q.0 - v); b = b.max(q.1 + v); any.push(q); } } } }
        for p in list { a = a.min(p.lo.y - v); b = b.max((p.hi.y + v).min(ceiling + v)); }
        if a > b { continue; }
        for c in 0..e as i32 { for k in 0..e as i32 {
            let (i, j) = ((k / m).min(BRICK - 1), (c / m).min(BRICK - 1)); let (fx, fz) = (k as f32 / m as f32 - i as f32, c as f32 / m as f32 - j as f32);
            let q = [w.g(ci + i, cj + j), w.g(ci + i + 1, cj + j), w.g(ci + i, cj + j + 1), w.g(ci + i + 1, cj + j + 1)]; let f = |v: [f32; 4]| over(v[0], v[1], v[2], v[3], fx, fz).0; let floats = q.iter().any(|p| p.slab);
            cols[c as usize * e + k as usize] = (f(q.map(|p| p.h)), if floats { f(q.map(|p| p.top)) } else { PINCH }, if floats { f(q.map(|p| p.under)) } else { PINCH }, floats);
        } }
        // How far over the ground its walls can still matter: more where it stands steep.
        for c in 0..e { for k in 0..e { let h = |c: usize, k: usize| { let q = cols[c * e + k]; q.0.max(q.1) }; let me = h(c, k); let mut up = 0.0f32; for (a, b) in [(c.saturating_sub(1), k), ((c + 1).min(e - 1), k), (c, k.saturating_sub(1)), (c, (k + 1).min(e - 1)), (c.saturating_sub(1), (k + 1).min(e - 1)), ((c + 1).min(e - 1), k.saturating_sub(1))] { up = up.max(h(a, b) - me); } high[c * e + k] = v * 1.5 + up; } }
        let corner = o + vec2(*bx as f32, *bz as f32) * side;
        for by in fl(a / side)..=fl(b / side) {
            let y0 = by as f32 * side; let mid = vec3(corner.x, y0, corner.y) + side * 0.5; let round = side * 0.87 + v;
            // All solid or all open, and no broken ground in it: nothing to draw.
            if !any.iter().any(|q| q.0 - v < y0 + side && q.1 + v > y0) { let c = list.iter().fold(f32::INFINITY, |a, p| a.min(p.far(l, mid))); if c.abs() > round * 1.15 + 0.9 { continue; } }
            // Only the hollows near enough to turn anything here; the rest are too far to change where a wall falls.
            let now: Vec<&Prim> = list.iter().copied().filter(|p| p.far(l, mid) < round * 1.15 + 0.9 + 4.0 * v).collect(); heres.push(now); let brick = heres.len() - 1; let here = &heres[brick];
            // Quarters of it that are all rock or all air need no closer look.
            for (q, w) in whole.iter_mut().enumerate() { let at = vec3(corner.x, y0, corner.y) + vec3((q % sub) as f32 + 0.5, (q / sub / sub) as f32 + 0.5, (q / sub % sub) as f32 + 0.5) * 4.0 * v; let c = hollow(l, here, at, 1e3); *w = if c.abs() > 4.9 * v + 1.1 { c.clamp(-4.0 * sf, 4.0 * sf) } else { f32::NAN }; }
            let mut signs = (false, false);
            for c0 in 0..e { for k in 0..e {
                let (h, t, u, floats) = cols[c0 * e + k]; let (x, z) = (corner.x + k as f32 * v, corner.y + c0 as f32 * v);
                for r in 0..e {
                    let y = y0 + r as f32 * v; let mut g = y - h; if floats { g = g.min((y - t).max(u - y)); }
                    let mut c = 4.0 * sf; if g < high[c0 * e + k] { let a = whole[((r / 4).min(sub - 1) * sub + (c0 / 4).min(sub - 1)) * sub + (k / 4).min(sub - 1)]; c = if a.is_nan() { hollow(l, here, vec3(x, y, z), 4.0 * sf) } else { a }; }
                    d[(r * e + c0) * e + k] = (g, c); if g < 0.0 && c > 0.0 { signs.0 = true; } else { signs.1 = true; }
                }
            } }
            if !(signs.0 && signs.1) { continue; }
            mark += 1;
            for (s, q) in solid.iter_mut().zip(&d) { *s = (q.0 < 0.0 && q.1 > 0.0) as u8; }
            let at = |x: i32, y: i32, z: i32| d[(y as usize * e + z as usize) * e + x as usize];
            for z in 0..n { for x in 0..n {
                let cell = (z / m * BRICK + x / m) as usize; let open = w.open[((cj + z / m) * N + ci + x / m) as usize];
                for y in 0..n {
                    { let k = (y as usize * e + z as usize) * e + x as usize; let up = k + e * e; let s = |k: usize| solid[k] + solid[k + 1] + solid[k + e] + solid[k + e + 1]; let n = s(k) + s(up); if n == 0 || n == 8 { continue; } }
                    let both: [(f32, f32); 8] = std::array::from_fn(|k| at(x + (k as i32 & 1), y + (k as i32 >> 1 & 1), z + (k as i32 >> 2)));
                    let c = both.map(|b| if b.1 > 0.0 { b.0 } else { b.0.max(1e-6) }); let neg = c.iter().filter(|v| **v < 0.0).count(); if neg == 0 || neg == 8 { continue; }
                    // Whole ground is drawn by its squares.
                    let (ya, yb) = (y0 + y as f32 * v, y0 + (y + 1) as f32 * v); if !open && flat[cell].iter().flatten().any(|q| ya < q.1 + 1e-3 && yb > q.0 - 1e-3) { continue; }
                    let mut point = |w: &mut Work, raw: &mut Vec<Raw>, a: usize, b: usize| -> u32 {
                        let (a, b) = if a < b { (a, b) } else { (b, a) }; let dirs = (a ^ b) as u64; let off = |k: usize| (k as i32 & 1, k as i32 >> 1 & 1, k as i32 >> 2);
                        let (p, q) = (off(a), off(b)); let gx = (bx * n + x + p.0) as u64; let gy = (by * n + y + p.1 + (1 << 18)) as u64; let gz = (bz * n + z + p.2) as u64; let key = gx << 48 | gz << 32 | gy << 3 | dirs;
                        let slot = ((((y + p.1) as usize * e + (z + p.2) as usize) * e + (x + p.0) as usize) << 3) | dirs as usize; if own[slot].0 == mark { return own[slot].1; }
                        let mut make = || {
                            // From the solid end, the first of the two ways out: through the ground's skin or into the hollow.
                            let (i, o) = if c[a] < 0.0 { (a, b) } else { (b, a) }; let ((gi, hi), (go, ho)) = (both[i], both[o]);
                            let skin = if go >= 0.0 { c01(gi / (gi - go)) } else { 2.0 }; let wall = if ho <= 0.0 { c01(hi / (hi - ho)) } else { 2.0 }; let t = skin.min(wall).min(1.0); let t = if i == a { t } else { 1.0 - t }; let f = |p: i32, q: i32| p as f32 + (q - p) as f32 * t;
                            let (fx, fy, fz) = (f(x + p.0, x + q.0) * v, f(y + p.1, y + q.1) * v, f(z + p.2, z + q.2) * v);
                            let local = vec3((ci * s) as f32 + fx, y0 + fy, (cj * s) as f32 + fz); let outer = skin <= wall; let id = raw.len() as u32; raw.push(Raw { pos: local, outer, brick: brick as u32 }); to.push(u32::MAX);
                            // Which of the chunk's planes it lies in, and which edge of the squares, if any. Those stay where they are; the rest may be run together.
                            let (ix, iz) = (gx as i32, gz as i32); let (fixed_x, fixed_z) = (dirs & 1 == 0, dirs & 4 == 0); let all = N * m;
                            let plane = (fixed_x && ix == 0) as u8 | ((fixed_x && ix == all) as u8) << 1 | ((fixed_z && iz == 0) as u8) << 2 | ((fixed_z && iz == all) as u8) << 3;
                            let (on_x, on_z) = (fixed_x && ix % m == 0, fixed_z && iz % m == 0); let rim = |i: i32, j: i32| i < 0 || j < 0 || i >= N || j >= N || !w.open[(j * N + i) as usize];
                            let (ei, ej) = ((bx * n + x + p.0.min(q.0)) / m, (bz * n + z + p.2.min(q.2)) / m); let seam = outer && ((on_x && (rim(ei - 1, ej) || rim(ei, ej))) || (on_z && (rim(ei, ej - 1) || rim(ei, ej))) || (on_x && on_z && (rim(ei - 1, ej - 1) || rim(ei, ej - 1) || rim(ei - 1, ej) || rim(ei, ej))));
                            if plane != 0 || seam {
                                let (mut vert, layer) = w.skin(local, here, v, outer);
                                // On a corner of the squares it is that corner.
                                if layer < 3 && dirs == 2 && ix % m == 0 && iz % m == 0 { let k = Work::corner(ix / m, iz / m) as usize; let k = match layer { 0 => k as u32, 1 => w.top[k], _ => w.under[k] }; if let Some(at) = w.v.get(k as usize) && (at.pos.y - vert.pos.y).abs() < 0.02 * sf { vert = *at; } }
                                let edge = if layer < 3 && on_x != on_z { 1 | (on_x as u64) << 1 | (ei as u64) << 8 | (ej as u64) << 24 } else { 0 };
                                to[id as usize] = w.v.len() as u32; if plane != 0 || edge != 0 { kind.insert(w.v.len() as u32, (plane, layer, edge)); } w.v.push(vert);
                            }
                            id
                        };
                        // Only what lies on the brick's own faces can be another's too.
                        let face = |p: i32, q: i32| (p == 0 && q == 0) || (p == n && q == n); let id = if face(x + p.0, x + q.0) || face(y + p.1, y + q.1) || face(z + p.2, z + q.2) { *made.entry(key).or_insert_with(make) } else { make() };
                        own[slot] = (mark, id); id
                    };
                    for t in [[1usize, 0, 2, 6], [1, 0, 4, 6], [1, 3, 2, 6], [1, 3, 7, 6], [1, 5, 4, 6], [1, 5, 7, 6]] {
                        let (mut ins, mut outs, mut ni, mut no) = ([0usize; 4], [0usize; 4], 0, 0); for k in t { if c[k] < 0.0 { ins[ni] = k; ni += 1; } else { outs[no] = k; no += 1; } }
                        if ni == 0 || no == 0 { continue; } let (ins, outs) = (&ins[..ni], &outs[..no]);
                        let tris: [[u32; 3]; 2] = match (ins.len(), outs.len()) {
                            (1, 3) => { let i = ins[0]; [[point(w, &mut raw, i, outs[0]), point(w, &mut raw, i, outs[1]), point(w, &mut raw, i, outs[2])], [0; 3]] }
                            (3, 1) => { let i = outs[0]; [[point(w, &mut raw, i, ins[0]), point(w, &mut raw, i, ins[1]), point(w, &mut raw, i, ins[2])], [0; 3]] }
                            (2, 2) => { let q = [point(w, &mut raw, ins[0], outs[0]), point(w, &mut raw, ins[0], outs[1]), point(w, &mut raw, ins[1], outs[1]), point(w, &mut raw, ins[1], outs[0])]; [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] }
                            _ => continue,
                        };
                        // Outward is from the solid corners to the open ones.
                        let pos = |k: usize| vec3((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32); let mean = |v: &[usize]| v.iter().fold(Vec3::ZERO, |a, &k| a + pos(k)) / v.len() as f32; let out = mean(outs) - mean(ins);
                        for q in tris { if q[0] == q[1] || q[1] == q[2] || q[0] == q[2] { continue; } let [a, b, c] = q.map(|k| raw[k as usize].pos); let n = (b - a).cross(c - a); faces.push(if n.dot(out) >= 0.0 { q } else { [q[0], q[2], q[1]] }); }
                    }
                }
            } }
        }
    }
    // The corners are run together by blocks: a cell on the ground's skin and in narrow places, two on the wide walls of a cave.
    // A closed surface stays closed however its corners are joined, so this opens nothing.
    let mut blocks: Map<u64, u32> = Map::default(); let mut sums: Vec<(Vec3, f32, bool, u32)> = vec![]; let mut which = vec![u32::MAX; raw.len()];
    for (k, p) in raw.iter().enumerate() {
        if to[k] != u32::MAX { continue; } let least = if p.outer { 0.0 } else { heres[p.brick as usize].iter().fold(f32::INFINITY, |a, q| a.min(q.wide())) / sf }; let (g, wide) = if p.outer { (sf, 0) } else if least > 9.0 { (3.0 * sf, 1) } else if least > 2.9 { (2.0 * sf, 2) } else { (v.max(0.75 * sf), 3) };
        let q = p.pos / g; let key = ((fl(q.x) + 8) as u64) << 48 | ((fl(q.z) + 8) as u64) << 32 | ((fl(q.y) + (1 << 20)) as u64) << 2 | wide;
        let b = *blocks.entry(key).or_insert_with(|| { sums.push((Vec3::ZERO, 0.0, p.outer, p.brick)); sums.len() as u32 - 1 }); let s = &mut sums[b as usize]; s.0 += p.pos; s.1 += 1.0; which[k] = b;
    }
    let first = w.v.len() as u32; for (sum, n, outer, brick) in sums { let vert = w.skin(sum / n, &heres[brick as usize], v, outer).0; w.v.push(vert); }
    for (t, b) in to.iter_mut().zip(&which) { if *b != u32::MAX { *t = first + b; } }
    for f in &faces { let t = f.map(|k| to[k as usize]); if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] { w.ix.extend(t); } }
    // What lies along the edges of the squares left whole is sewn into them.
    let mut list: Vec<(u32, (u8, u8, u64))> = kind.iter().map(|(a, b)| (*a, *b)).collect(); list.sort_by_key(|k| k.0);
    for (id, (_, layer, edge)) in &list {
        if *edge == 0 { continue; } let on_x = edge >> 1 & 1 == 1; let (i, j) = ((edge >> 8 & 0xffff) as i32, (edge >> 24 & 0xffff) as i32);
        let open = |i: i32, j: i32| if i < 0 || j < 0 || i >= N || j >= N { None } else { Some(w.open[(j * N + i) as usize]) };
        let (p, q) = if on_x { (open(i - 1, j), open(i, j)) } else { (open(i, j - 1), open(i, j)) }; if !matches!((p, q), (Some(true), Some(false)) | (Some(false), Some(true))) { continue; }
        let (a, b) = (Work::corner(i, j), if on_x { Work::corner(i, j + 1) } else { Work::corner(i + 1, j) });
        let (a, b) = match layer { 0 => (a, b), 1 => (w.top[a as usize], w.top[b as usize]), _ => (w.under[a as usize], w.under[b as usize]) }; if a == u32::MAX || b == u32::MAX { continue; }
        let (pa, pb) = (w.v[a as usize].pos, w.v[b as usize].pos); let t = { let p = w.v[*id as usize].pos; if on_x { (p.z - pa.z) / (pb.z - pa.z) } else { (p.x - pa.x) / (pb.x - pa.x) } };
        if t < 1e-3 { w.v[*id as usize].pos = pa; continue; } if t > 1.0 - 1e-3 { w.v[*id as usize].pos = pb; continue; }
        if (w.v[*id as usize].pos.y - mix(pa.y, pb.y, t)).abs() > 0.02 + (pb.y - pa.y).abs() * 0.02 { continue; }
        w.v[*id as usize].pos.y = mix(pa.y, pb.y, t); w.extra.entry((a, b)).or_default().push(*id);
    }
    for ((a, b), list) in w.extra.iter_mut() { let (p, q) = (w.v[*a as usize].pos, w.v[*b as usize].pos); let t = |k: &u32| (w.v[*k as usize].pos - p).with_y(0.0).dot((q - p).with_y(0.0)); list.sort_by(|a, b| t(a).total_cmp(&t(b))); }
    // Where a hollow crosses the chunk's own border, its edge is turned back into the rock, to cover a neighbour drawn coarser.
    let end = w.ix.len(); let mut k = 0; while k < end { let t = [w.ix[k], w.ix[k + 1], w.ix[k + 2]]; k += 3; if t.iter().any(|i| *i < base) { continue; }
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] { let (Some(p), Some(q)) = (kind.get(&a), kind.get(&b)) else { continue }; if p.0 & q.0 == 0 { continue; }
            let m = w.v.len() as u32; for i in [a, b] { let mut v = w.v[i as usize]; v.pos -= v.normal * sf * 0.5; w.v.push(v); } w.ix.extend([b, a, m, b, m, m + 1, a, b, m, b, m + 1, m]); } }
}
impl Work<'_> {
    /// How a corner on the true solid looks: the ground's own skin where it lies on it (0 to 2 by layer), else the side of the hollow (3).
    fn skin(&self, p: Vec3, list: &[&Prim], _v: f32, outer: bool) -> (GroundVertex, u8) {
        let (fi, fj) = (p.x / self.sf, p.z / self.sf); let (i, j) = (fl(fi).clamp(0, N - 1), fl(fj).clamp(0, N - 1)); let (fx, fz) = (fi - i as f32, fj - j as f32);
        let q = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)]; let n = q.map(|k| self.g(k.0, k.1)); let f = |v: [f32; 4]| over(v[0], v[1], v[2], v[3], fx, fz);
        let (h, rise) = f(n.map(|p| p.h)); let floats = n.iter().any(|p| p.slab); let world = vec3(p.x + self.ox as f32, p.y, p.z + self.oz as f32);
        let hollow = |p: Vec3| hollow(self.l, list, p, 8.0);
        let mut on = Some(((p.y - h).abs() / (1.0 + rise.length()), 0u8));
        if floats { let ((t, gt), (u, gu)) = (f(n.map(|p| p.top)), f(n.map(|p| p.under))); for (d, k) in [((p.y - t).abs() / (1.0 + gt.length()), 1), ((p.y - u).abs() / (1.0 + gu.length()), 2)] { if on.is_none_or(|o| d < o.0) { on = Some((d, k)); } } }
        // Its share of wall: none on the skin itself, all of it a little way in.
        let wall = if outer { 0.0 } else { on.map_or(1.0, |(d, _)| smooth(0.0, 1.4 * self.sf.min(2.0), d)).max(0.15) }; let mut skin = None;
        if let Some((_, layer)) = on && wall < 1.0 {
            let from = |k: usize| { let c = Work::corner(q[k].0, q[k].1) as usize; let id = match layer { 0 => c as u32, 1 => self.top[c], _ => self.under[c] }; self.v.get(id as usize).copied() };
            if let (Some(a), Some(b), Some(c), Some(e)) = (from(0), from(1), from(2), from(3)) {
                let k = if fx + fz <= 1.0 { [1.0 - fx - fz, fx, fz, 0.0] } else { [0.0, 1.0 - fz, 1.0 - fx, fx + fz - 1.0] }; let sum = |g: fn(&GroundVertex) -> Vec3| g(&a) * k[0] + g(&b) * k[1] + g(&c) * k[2] + g(&e) * k[3]; let one = |g: fn(&GroundVertex) -> f32| g(&a) * k[0] + g(&b) * k[1] + g(&c) * k[2] + g(&e) * k[3];
                let mut g = GroundVertex { pos: p, normal: sum(|v| v.normal).normalize_or(Vec3::Y), color: sum(|v| v.color), sheen: one(|v| v.sheen), ao: one(|v| v.ao) };
                // A cliff's own colour by height, where its corners stand far apart.
                if rise.length() > 2.0 { let k = (fx > 0.5) as usize + 2 * (fz > 0.5) as usize; let (color, sheen) = paint::paint(self.sea(q[k].0, q[k].1), n[k], layer > 0, world.x, p.y, world.z, g.normal.y.abs().min(0.5)); g.color = color; g.sheen = sheen; }
                if wall <= 0.0 { return (g, layer); } skin = Some(g);
            }
        }
        // Four looks at the corners of a small tetrahedron give the way in.
        let normal = -[vec3(1.0, -1.0, -1.0), vec3(-1.0, -1.0, 1.0), vec3(-1.0, 1.0, -1.0), vec3(1.0, 1.0, 1.0)].into_iter().fold(Vec3::ZERO, |a, d| a + d * hollow(world + d * 0.12)).normalize_or(Vec3::NEG_Y);
        // Set it truly on the wall: where corners were run together their middle lies a little off it.
        let p = if !outer && on.is_some_and(|o| o.0 > 1.5 * self.sf) { p + normal * hollow(world).clamp(-0.6 * self.sf, 0.6 * self.sf) } else { p };
        let k = (fx > 0.5) as usize + 2 * (fz > 0.5) as usize; let pr = n[k]; let sea = self.sea(q[k].0, q[k].1); let on_slab = floats && p.y > pr.under - 1.0 && pr.slab; let high = if on_slab { pr.top } else { h }; let deep = (high - p.y).max(0.0);
        let top = paint::cover(sea, pr, on_slab, world.x, world.z, 1.0 / (1.0 + rise.length_squared()).sqrt(), high); let ground = if top == Ground::Ice { top } else { super::layer(top, deep, sea, world) };
        let dug = list.iter().any(|q| matches!(q.hole, Hole::Dug(_)) && q.far(self.l, world) < 0.3); let (color, sheen) = if dug { paint::inner(ground, pr.stuff == Stuff::Lime, world.x, world.y, world.z, deep) } else { paint::cave(sea, if pr.slab && !on_slab { Stuff::Plain } else { pr.stuff }, ground, world) };
        // How much sky it has: what is open round about it.
        let sky = |d: Vec3| { let q = p + d; let (a, b) = ((q.x / self.sf).round() as i32, (q.z / self.sf).round() as i32); let g = self.g(a.clamp(-PAD, N + PAD), b.clamp(-PAD, N + PAD)); (q.y > g.h && !(g.slab && q.y < g.top && q.y > g.under)) as u8 as f32 };
        let r = 6.0; let seen = [vec3(0.0, 3.0, 0.0), vec3(0.0, 9.0, 0.0), vec3(r, 1.0, 0.0), vec3(-r, 1.0, 0.0), vec3(0.0, 1.0, r), vec3(0.0, 1.0, -r), normal * 4.0, normal * 10.0].into_iter().map(sky).sum::<f32>() / 8.0;
        let w = GroundVertex { pos: p, normal: self.rough(normal, world), color, sheen, ao: if pr.stuff == Stuff::Ice { 0.55 + 0.42 * seen.sqrt() } else { 0.24 + 0.74 * seen.sqrt() } };
        (match skin { Some(g) => GroundVertex { pos: p, normal: g.normal.lerp(w.normal, wall).normalize_or(Vec3::Y), color: g.color.lerp(w.color, wall), sheen: mix(g.sheen, w.sheen, wall), ao: mix(g.ao, w.ao, wall) }, None => w }, 3)
    }
}
