//! For the eye and the tests: paints models onto contact sheets with no GPU, and checks that they are well made.
use fas_draw::{Anim, Mat, MeshData, Model, srgb8};
use glam::{Mat3, Vec3, vec3};
use std::collections::HashMap;

pub struct Paper { w: usize, h: usize, px: Vec<Vec3>, z: Vec<f32> }
impl Paper {
    pub fn new(w: usize, h: usize, c: Vec3) -> Self { Self { w, h, px: vec![c; w * h], z: vec![f32::MIN; w * h] } }
    /// One model in the box (x, y, w, h), turned by `m` (its rows: right, up, toward the eye), fitted.
    pub fn draw(&mut self, (bx, by, bw, bh): (usize, usize, usize, usize), mesh: &MeshData, m: Mat3, scale: Option<f32>) {
        let p: Vec<Vec3> = mesh.verts.iter().map(|v| m * Vec3::from(v.pos)).collect(); let (lo, hi) = p.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), q| (a.min(*q), b.max(*q)));
        let s = scale.unwrap_or(0.94 * (bw as f32 / (hi.x - lo.x)).min(bh as f32 / (hi.y - lo.y))); let mid = (lo + hi) * 0.5; let sun = vec3(0.45, 0.8, 0.4).normalize();
        for glass in [false, true] { for t in mesh.indices.chunks_exact(3) {
            let v = [0, 1, 2].map(|k| &mesh.verts[t[k] as usize]); if (v[0].kind[0] == Mat::Glass as u8) != glass { continue; }
            let q = [0, 1, 2].map(|k| { let q = (p[t[k] as usize] - mid) * s; vec3(bx as f32 + bw as f32 * 0.5 + q.x, by as f32 + bh as f32 * 0.5 - q.y, q.z) });
            let area = (q[1].x - q[0].x) * (q[2].y - q[0].y) - (q[1].y - q[0].y) * (q[2].x - q[0].x); if area >= -1e-9 { continue; }
            let (x0, x1) = (q.iter().map(|q| q.x).fold(f32::MAX, f32::min).floor().max(bx as f32) as usize, q.iter().map(|q| q.x).fold(f32::MIN, f32::max).ceil().min((bx + bw) as f32 - 1.0).max(0.0) as usize); let (y0, y1) = (q.iter().map(|q| q.y).fold(f32::MAX, f32::min).floor().max(by as f32) as usize, q.iter().map(|q| q.y).fold(f32::MIN, f32::max).ceil().min((by + bh) as f32 - 1.0).max(0.0) as usize);
            for y in y0..=y1 { for x in x0..=x1 { let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5); let e = |a: Vec3, b: Vec3| ((b.x - a.x) * (fy - a.y) - (b.y - a.y) * (fx - a.x)) / area; let (w2, w0, w1) = (e(q[0], q[1]), e(q[1], q[2]), e(q[2], q[0])); if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 { continue; }
                let z = q[0].z * w0 + q[1].z * w1 + q[2].z * w2; let i = y * self.w + x; if z <= self.z[i] { continue; }
                let c: Vec3 = (0..3).map(|k| { let c = v[k].color; fas_draw::hex((c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32) * [w0, w1, w2][k] }).sum(); let n = (0..3).map(|k| Vec3::from(v[k].normal.map(|n| n as f32)[..3].iter().copied().collect::<Vec<_>>().try_into().unwrap_or([0.0f32; 3])) * [w0, w1, w2][k]).sum::<Vec3>().normalize_or_zero();
                let seen = (m * n).z; let lit = c * (vec3(0.28, 0.36, 0.42) * (0.65 + 0.35 * n.y) + vec3(1.15, 1.08, 0.95) * n.dot(sun).max(0.0)) + Vec3::splat(0.03) * (1.0 - seen.max(0.0)).powi(3);
                let lit = if v[0].kind[0] == Mat::Glow as u8 { c } else { lit }; if glass { self.px[i] = self.px[i].lerp(lit, 0.5); } else { self.px[i] = lit; self.z[i] = z; } } } } }
    }
    /// Written half size, as a PNG with nothing packed.
    pub fn save(&self, name: &str) {
        let (w, h) = (self.w / 2, self.h / 2); let mut raw = Vec::with_capacity((w * 3 + 1) * h);
        for y in 0..h { raw.push(0); for x in 0..w { let c = (self.px[y * 2 * self.w + x * 2] + self.px[y * 2 * self.w + x * 2 + 1] + self.px[(y * 2 + 1) * self.w + x * 2] + self.px[(y * 2 + 1) * self.w + x * 2 + 1]) * 0.25; raw.extend([srgb8(c.x), srgb8(c.y), srgb8(c.z)]); } }
        let mut z = vec![0x78, 1]; let n = raw.chunks(65535).count(); for (i, c) in raw.chunks(65535).enumerate() { z.push(u8::from(i + 1 == n)); z.extend((c.len() as u16).to_le_bytes()); z.extend((!(c.len() as u16)).to_le_bytes()); z.extend(c); }
        let (mut a, mut b) = (1u32, 0u32); for d in &raw { a = (a + *d as u32) % 65521; b = (b + a) % 65521; } z.extend((b << 16 | a).to_be_bytes());
        let crc = |d: &[u8]| { let mut c = !0u32; for x in d { c ^= *x as u32; for _ in 0..8 { c = if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }; } } !c };
        let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10]; let mut put = |kind: &[u8], d: &[u8]| { out.extend((d.len() as u32).to_be_bytes()); let mut k = kind.to_vec(); k.extend(d); out.extend(&k); out.extend(crc(&k).to_be_bytes()); };
        let mut head = Vec::new(); head.extend((w as u32).to_be_bytes()); head.extend((h as u32).to_be_bytes()); head.extend([8, 2, 0, 0, 0]); put(b"IHDR", &head); put(b"IDAT", &z); put(b"IEND", &[]);
        let dir = std::env::var("FAS_SHOTS").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../shots/lifemodels").into()); let dir = dir.as_str(); std::fs::create_dir_all(dir).unwrap(); std::fs::write(format!("{dir}/{name}.png"), out).unwrap();
    }
}
/// As solid.wgsl moves it.
pub fn moved(m: &MeshData, (kind, amp): (Anim, f32), ph: f32) -> MeshData {
    let (lo, hi) = m.bounds(); let (lo, hi) = (lo.abs().max(hi.abs()), 0.0); let _: f32 = hi; let mut m = m.clone();
    for v in &mut m.verts { let p = &mut v.pos; match kind {
        Anim::Swim | Anim::Fluke => { let h = lo.x; let u = (0.5 - 0.5 * p[0] / h).clamp(0.0, 1.0); let k = if kind == Anim::Swim { 4.6 } else { 2.6 }; p[if kind == Anim::Swim { 2 } else { 1 }] += amp * h * (0.05 + 0.34 * u * u) * (ph - k * u).sin(); }
        Anim::Flap => { let s = (p[2].abs() / lo.z).min(1.0); let a = amp * 1.1 * s * (ph - 1.1 * s).sin() * p[2].signum(); let (sn, c) = a.sin_cos(); (p[2], p[1]) = (c * p[2] - sn * p[1], sn * p[2] + c * p[1]); }
        Anim::Pulse => { let low = (0.5 - 0.5 * p[1] / lo.y).clamp(0.0, 1.0); let s = (ph - low * 1.2).sin() * amp; let w = 1.0 - s * 0.35 * (0.3 + low); p[0] *= w; p[2] *= w; p[1] *= 1.0 + s * 0.16; }
        _ => {} } }
    m
}
pub fn view(yaw: f32, pitch: f32) -> Mat3 { let e = vec3(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()); let r = Vec3::Y.cross(e).normalize(); Mat3::from_cols(r, e.cross(r), e).transpose() }
const WATER: Vec3 = Vec3::new(0.16, 0.3, 0.36);
/// A row to each: side, top, three-quarter from before, three-quarter bent by its stroke.
pub fn page(name: &str, all: &[(String, Model, (Anim, f32))]) {
    let (w, h) = (700, 470); let mut s = Paper::new(w * 4, h * all.len(), WATER);
    for (i, (id, m, how)) in all.iter().enumerate() { println!("{name} row {i}: {id}"); let Some((mesh, _)) = m.lods.first() else { continue }; let y = i * h;
        s.draw((0, y, w, h), mesh, view(0.0, 0.0), None); s.draw((w, y, w, h), mesh, view(0.0, 1.5), None); s.draw((w * 2, y, w, h), mesh, view(0.85, 0.3), None); s.draw((w * 3, y, w, h), &moved(mesh, *how, 1.2), view(if matches!(how.0, Anim::Flap | Anim::None) { 1.5 } else { 0.35 }, if how.0 == Anim::Swim { 0.75 } else { 0.1 }), None); }
    s.save(name);
}
/// One of them large, from three sides.
pub fn portrait(name: &str, m: &MeshData) { let mut s = Paper::new(2700, 1500, WATER * 0.5); for (i, v) in [view(1.57, 0.0), view(0.9, 0.1), view(0.0, 0.0)].into_iter().enumerate() { s.draw((i * 900, 0, 900, 1500), m, v, None); } s.save(name); }
/// Every animal's three levels, side by side.
pub fn lods(name: &str, all: &[(String, Model, (Anim, f32))]) {
    let (w, h, cols) = (230, 170, 4); let mut s = Paper::new(w * 3 * cols, h * all.len().div_ceil(cols), WATER);
    for (i, (_, m, _)) in all.iter().enumerate() { for (q, (mesh, _)) in m.lods.iter().enumerate() { s.draw(((i % cols * 3 + q) * w, i / cols * h, w, h), mesh, view(0.4, 0.35), None); } }
    s.save(name);
}
/// Finite, unit normals that agree with the faces, and every closed piece the right way out.
pub fn sound(name: &str, m: &Model) -> Vec<String> {
    let mut bad = Vec::new();
    assert!(!m.lods.is_empty(), "{name} empty"); let mut last = 0.0;
    for (q, (mesh, far)) in m.lods.iter().enumerate() {
        assert!(*far > last, "{name} far"); last = *far; assert!(!mesh.is_empty() && mesh.indices.iter().all(|i| (*i as usize) < mesh.verts.len()));
        assert!(mesh.verts.iter().all(|v| Vec3::from(v.pos).is_finite() && v.normal != [0; 4]), "{name} {q}: a bad corner");
        let size = { let (a, b) = mesh.bounds(); (b - a).max_element() }; let key = |p: [f32; 3]| p.map(|v| (v / size * 2e4).round() as i32);
        let mut root: Vec<usize> = Vec::new(); let mut ids = HashMap::new(); let mut tri = Vec::new(); fn find(r: &mut [usize], mut i: usize) -> usize { while r[i] != i { r[i] = r[r[i]]; i = r[i]; } i }
        let (mut wrong, mut n) = (0, 0);
        for t in mesh.indices.chunks_exact(3) { let p = [0, 1, 2].map(|k| Vec3::from(mesh.verts[t[k] as usize].pos)); let f = (p[1] - p[0]).cross(p[2] - p[0]); if f.length() > 1e-6 * size * size { n += 1; let v: Vec3 = t.iter().map(|k| { let n = mesh.verts[*k as usize].normal; vec3(n[0] as f32, n[1] as f32, n[2] as f32) }).sum(); if v.dot(f) < 0.0 { wrong += 1; } }
            let a = [0, 1, 2].map(|k| *ids.entry(key(p[k].to_array())).or_insert_with(|| { root.push(root.len()); root.len() - 1 })); let r = a.map(|i| find(&mut root, i)); root[r[1]] = r[0]; let r2 = find(&mut root, r[2]); root[r2] = r[0]; tri.push((a, p)); }
        if wrong * [20, 12, 5][q.min(2)] > n { bad.push(format!("{name} {q}: {wrong} of {n} normals against their faces")); }
        // Pieces whose every edge is met by another, and how much they hold.
        let mut held: HashMap<usize, (f32, HashMap<(usize, usize), i32>)> = HashMap::new();
        for (a, p) in &tri { let e = held.entry(find(&mut root, a[0])).or_default(); e.0 += p[0].dot(p[1].cross(p[2])) / 6.0; for k in 0..3 { let (i, j) = (a[k], a[(k + 1) % 3]); if i != j { *e.1.entry((i.min(j), i.max(j))).or_default() += if i < j { 1 } else { -1 }; } } }
        let open = held.values().filter(|h| h.1.values().any(|c| *c != 0)).count();
        for (v, e) in held.values() { if e.values().all(|c| *c == 0) { if *v < -1e-7 * size.powi(3) { bad.push(format!("{name} {q}: a piece inside out, {v}")); } } }
        if std::env::var("OPEN").is_ok() { println!("{name} {q}: {} pieces, {open} open", held.len()); }
    }
    bad
}
