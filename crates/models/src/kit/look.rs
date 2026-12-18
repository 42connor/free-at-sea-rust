//! For looking at what is made, and for proving it sound: a small painter of contact sheets (shadowed sun, baked
//! shade, PNG) and the checks every model of the kit, the props and the finds goes through. Tests only.
use crate::{Library, Name};
use fas_draw::MeshData;
use glam::{IVec3, Mat4, Vec3, vec3};
use std::collections::HashMap;
struct Canvas { w: usize, h: usize, rgb: Vec<Vec3>, z: Vec<f32> }
impl Canvas {
    fn new(w: usize, h: usize, c: Vec3) -> Self { Self { w, h, rgb: vec![c; w * h], z: vec![f32::MAX; w * h] } }
    /// Fills a triangle of screen points (x, y, depth); `f(weights, pixel)`.
    fn tri(&mut self, p: [Vec3; 3], mut f: impl FnMut(&mut Self, [f32; 3], usize, f32)) {
        let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[1].y - p[0].y) * (p[2].x - p[0].x); if area.abs() < 1e-9 { return; }
        let lo = p[0].min(p[1]).min(p[2]); let hi = p[0].max(p[1]).max(p[2]); if hi.x < 0.0 || hi.y < 0.0 { return; }
        for y in lo.y.max(0.0) as usize..=(hi.y as usize).min(self.h - 1) { for x in lo.x.max(0.0) as usize..=(hi.x as usize).min(self.w - 1) { let q = vec3(x as f32 + 0.5, y as f32 + 0.5, 0.0);
            let e = |a: Vec3, b: Vec3| ((b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x)) / area; let w = [e(p[1], p[2]), e(p[2], p[0]), e(p[0], p[1])]; if w.iter().any(|v| *v < 0.0) { continue; } let z = w[0] * p[0].z + w[1] * p[1].z + w[2] * p[2].z; f(self, w, y * self.w + x, z); } } }
}
/// One picture: meshes where they stand, seen from `yaw`, `pitch` degrees, all in frame. `cull`: faces turned away are not drawn, so a hole shows.
pub fn picture(list: &[(&MeshData, Mat4, Vec3)], size: usize, yaw: f32, pitch: f32, ground: Option<f32>) -> Vec<Vec3> {
    let s = size * 2; let tris: Vec<([Vec3; 3], [Vec3; 3], [Vec3; 3], [f32; 3], u8)> = list.iter().flat_map(|(m, t, tint)| m.indices.chunks_exact(3).map(move |i| { let v = [0, 1, 2].map(|k| m.verts[i[k] as usize]); let dec = |c: u8| { let c = c as f32 / 255.0; if c < 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } };
        (v.map(|v| t.transform_point3(v.pos.into())), v.map(|v| t.transform_vector3(vec3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32)).normalize_or_zero()), v.map(|v| vec3(dec(v.color[0]), dec(v.color[1]), dec(v.color[2])) * *tint), v.map(|v| v.color[3] as f32 / 255.0), v[0].kind[0]) })).collect();
    let (lo, hi) = tris.iter().flat_map(|t| t.0).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p))); let mid = (lo + hi) * 0.5; let r = ((hi - lo).length() * 0.5).max(1e-3);
    let sun = vec3(0.62, 0.72, 0.38).normalize(); let su = sun.cross(Vec3::Y).normalize(); let sv = su.cross(sun); const M: usize = 700; let light = |p: Vec3| { let d = p - mid; vec3((d.dot(su) / r * 0.49 + 0.5) * M as f32, (d.dot(sv) / r * 0.49 + 0.5) * M as f32, -d.dot(sun)) };
    let mut map = Canvas::new(M, M, Vec3::ZERO); for t in &tris { if t.4 == 3 { continue; } map.tri(t.0.map(light), |c, _, at, z| if z < c.z[at] { c.z[at] = z }); }
    let lit = |p: Vec3, n: Vec3| { let mut sum = 0.0; for (a, b) in [(-0.7, -0.4), (0.4, -0.7), (0.7, 0.4), (-0.4, 0.7)] { let q = light(p + n * r * 0.008); let (x, y) = (q.x + a, q.y + b); if x < 0.0 || y < 0.0 || x >= M as f32 || y >= M as f32 || map.z[y as usize * M + x as usize] > q.z - r * 0.004 { sum += 0.25; } } sum };
    let (yw, pt) = (yaw.to_radians(), pitch.to_radians()); let from = vec3(yw.cos() * pt.cos(), pt.sin(), yw.sin() * pt.cos()); let far = r * 3.6; let eye = mid + from * far; let fw = -from; let right = fw.cross(Vec3::Y).normalize(); let up = right.cross(fw); let k = s as f32 * 0.5 * 3.45;
    let cam = |p: Vec3| { let d = p - eye; let z = d.dot(fw).max(0.01); vec3(s as f32 * 0.5 + d.dot(right) / z * k, s as f32 * 0.5 - d.dot(up) / z * k, z) };
    let mut pic = Canvas::new(s, s, Vec3::ZERO); let shade = |p: Vec3, n: Vec3, c: Vec3, ao: f32, kind: u8| { let d = n.dot(sun); let leafy = kind >= 6; let d = if leafy { d.max(-d * 0.5) } else { d.max(0.0) }; let sky = vec3(0.42, 0.55, 0.72).lerp(vec3(0.3, 0.27, 0.22), 0.5 - 0.5 * n.y) * ao; let h = (sun + from).normalize().dot(n).max(0.0); let gl = match kind { 1 => h.powf(40.0) * 0.3, 2 => h.powf(24.0) * 0.5, _ => 0.0 }; let l = lit(p, n); let o = c * (vec3(2.3, 2.05, 1.7) * d * l + sky * 1.1) + Vec3::splat(gl * l); if kind == 5 { c * 2.2 } else if kind == 4 { o * 0.6 + c * 0.5 } else { o } };
    for y in 0..s { let t = y as f32 / s as f32; for x in 0..s { pic.rgb[y * s + x] = vec3(0.36, 0.5, 0.62).lerp(vec3(0.6, 0.68, 0.7), t); if let Some(g) = ground { let d = fw * k + right * (x as f32 + 0.5 - s as f32 * 0.5) - up * (y as f32 + 0.5 - s as f32 * 0.5); if d.y < -1e-3 { let q = eye + d * ((g - eye.y) / d.y); let fade = ((q - mid).length() / r / 1.4).min(1.0); let z = (q - eye).dot(fw); let base = shade(q, Vec3::Y, vec3(0.42, 0.4, 0.35), 1.0, 0); pic.rgb[y * s + x] = base.lerp(pic.rgb[y * s + x], fade * fade); if fade < 1.0 { pic.z[y * s + x] = z; } } } } }
    for glassy in [false, true] { for t in &tris { if (t.4 == 3) != glassy { continue; } let q = t.0.map(cam); let back = (q[1].x - q[0].x) * (q[2].y - q[0].y) - (q[1].y - q[0].y) * (q[2].x - q[0].x) > 0.0; if back { continue; }
        pic.tri(q, |c, w, at, _| { let iz = w[0] / q[0].z + w[1] / q[1].z + w[2] / q[2].z; let z = 1.0 / iz; if z >= c.z[at] { return; } let w = [w[0] / q[0].z * z, w[1] / q[1].z * z, w[2] / q[2].z * z]; let mix = |v: [Vec3; 3]| v[0] * w[0] + v[1] * w[1] + v[2] * w[2]; let o = shade(mix(t.0), mix(t.1).normalize_or_zero(), mix(t.2), t.3[0] * w[0] + t.3[1] * w[1] + t.3[2] * w[2], t.4); if glassy { c.rgb[at] = c.rgb[at] * 0.62 + o * 0.38; } else { c.rgb[at] = o; c.z[at] = z; } }); } }
    (0..size * size).map(|i| { let (x, y) = (i % size * 2, i / size * 2); let sum = pic.rgb[y * s + x] + pic.rgb[y * s + x + 1] + pic.rgb[(y + 1) * s + x] + pic.rgb[(y + 1) * s + x + 1]; let v = sum * 0.25 * 0.62; (v * (v * 2.51 + 0.03)) / (v * (v * 2.43 + 0.59) + 0.14) }).collect()
}
pub fn sheet(file: &str, cells: &[Vec<Vec3>], size: usize, across: usize) { let down = cells.len().div_ceil(across); let (w, h) = (size * across, size * down); let mut b = vec![30u8; w * h * 3]; for (n, c) in cells.iter().enumerate() { for (i, v) in c.iter().enumerate() { let at = ((n / across * size + i / size) * w + n % across * size + i % size) * 3; for (k, q) in v.to_array().iter().enumerate() { b[at + k] = fas_draw::srgb8(*q); } } } png(file, w, h, &b); }
fn png(file: &str, w: usize, h: usize, rgb: &[u8]) {
    let crc = |d: &[u8]| !d.iter().fold(!0u32, |c, b| (0..8).fold(c ^ *b as u32, |c, _| if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }));
    let mut raw = Vec::new(); for r in rgb.chunks(w * 3) { raw.push(0); raw.extend(r); } let mut z = vec![0x78, 1]; let last = raw.chunks(65535).count() - 1; for (n, c) in raw.chunks(65535).enumerate() { z.push((n == last) as u8); z.extend((c.len() as u16).to_le_bytes()); z.extend((!(c.len() as u16)).to_le_bytes()); z.extend(c); } let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), v| { let a = (a + *v as u32) % 65521; (a, (b + a) % 65521) }); z.extend((b << 16 | a).to_be_bytes());
    let mut o = b"\x89PNG\r\n\x1a\n".to_vec(); let mut chunk = |t: &[u8], d: &[u8]| { o.extend((d.len() as u32).to_be_bytes()); let mut v = t.to_vec(); v.extend(d); o.extend(&v); o.extend(crc(&v).to_be_bytes()); };
    let mut head = Vec::new(); head.extend((w as u32).to_be_bytes()); head.extend((h as u32).to_be_bytes()); head.extend([8, 2, 0, 0, 0]); chunk(b"IHDR", &head); chunk(b"IDAT", &z); chunk(b"IEND", &[]);
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shots/kitmodels"); let _ = std::fs::create_dir_all(dir); let _ = std::fs::write(format!("{dir}/{file}"), o);
}
/// What is wrong with a mesh, if anything: faces against their normals, holes (leaves excepted), shapes inside out, numbers that are none.
pub fn fault(m: &MeshData) -> Option<String> {
    if m.is_empty() { return Some("empty".into()); } if m.verts.iter().any(|v| !Vec3::from(v.pos).is_finite()) { return Some("not a number".into()); }
    let key = |p: [f32; 3]| (Vec3::from(p) * 20000.0).round().as_ivec3(); let mut at: HashMap<IVec3, usize> = HashMap::new(); let id: Vec<usize> = m.verts.iter().map(|v| { let n = at.len(); *at.entry(key(v.pos)).or_insert(n) }).collect(); let mut own: Vec<usize> = (0..at.len()).collect();
    fn root(o: &mut [usize], mut k: usize) -> usize { while o[k] != k { o[k] = o[o[k]]; k = o[k]; } k }
    let mut edges: HashMap<(usize, usize), i32> = HashMap::new(); let mut against = 0; let mut vol: HashMap<usize, f32> = HashMap::new();
    for t in m.indices.chunks_exact(3) { let v = [0, 1, 2].map(|k| &m.verts[t[k] as usize]); let p = v.map(|v| Vec3::from(v.pos)); let n = (p[1] - p[0]).cross(p[2] - p[0]); if n.length() < 1e-9 { continue; } if v.iter().any(|v| vec3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32).dot(n.normalize()) < -2.0) { against += 1; }
        if matches!(v[0].kind[0], 6..=8) { continue; } let q = [0, 1, 2].map(|k| id[t[k] as usize]); for k in 0..3 { let (a, b) = (q[k], q[(k + 1) % 3]); if a < b { *edges.entry((a, b)).or_default() += 1; } else { *edges.entry((b, a)).or_default() -= 1; } } let (a, b, c) = (root(&mut own, q[0]), root(&mut own, q[1]), root(&mut own, q[2])); own[b] = a; let c = root(&mut own, c); let a = root(&mut own, a); own[c] = a; }
    for t in m.indices.chunks_exact(3) { if matches!(m.verts[t[0] as usize].kind[0], 6..=8) { continue; } let p = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos)); let r = root(&mut own, id[t[0] as usize]); let o = Vec3::from(m.verts[t[0] as usize].pos); let _ = o; *vol.entry(r).or_default() += p[0].dot(p[1].cross(p[2])) / 6.0; }
    let open = edges.values().filter(|v| **v != 0).count(); let out = vol.values().filter(|v| **v < -1e-6).count();
    (against + open + out > 0).then(|| format!("{against} faces against their normals, {open} open edges, {out} shapes inside out"))
}
pub fn row(l: &Library, names: &[Name], size: usize, yaw: f32, pitch: f32, lod: usize) -> Vec<Vec<Vec3>> { names.iter().map(|n| { let lods = &l.models[l.get(*n).0 as usize].lods; let m = &lods[lod.min(lods.len() - 1)].0; let lo = m.bounds().0.y; picture(&[(m, Mat4::IDENTITY, Vec3::ONE)], size, yaw, pitch, Some(lo)) }).collect() }
/// Every model's triangles at each distance, for the log.
pub fn table(l: &Library) { let mut v: Vec<_> = l.names.iter().map(|(n, id)| (id.0, format!("{n:?}"))).collect(); v.sort(); v.dedup_by_key(|v| v.0); for (id, n) in v { let m = &l.models[id as usize]; println!("TRI {n} {}", m.lods.iter().map(|(d, f)| format!("{}/{}@{f}", d.triangles(), d.verts.len())).collect::<Vec<_>>().join(" ")); } }
/// Every version of every model within its budget (and a half more where `leave` says), whole as drawn, its corners all unlike.
pub fn sound(jobs: &[super::bits::Job], steps: &[[u8; 3]], l: &Library, leave: impl Fn(Name) -> bool) {
    assert_eq!(steps.len(), jobs.len(), "the steps are out of date"); let mut bad: Vec<String> = jobs.iter().zip(steps).flat_map(|(j, s)| j.faults(Some(s))).collect();
    for j in jobs { let n = j.names[0]; let m = &l.models[l.get(n).0 as usize];
        for (k, (d, _)) in m.lods.iter().enumerate() { let most = j.most[k] + if leave(n) { j.most[k] / 2 } else { 0 }; if d.triangles() > most || d.is_empty() { bad.push(format!("{n:?} at {k}: {} triangles", d.triangles())); } if d.verts.iter().any(|v| !Vec3::from(v.pos).is_finite()) { bad.push(format!("{n:?} at {k}: not a number")); } }
        if m.lods.len() < 2 && m.lods[0].0.triangles() > 75 { bad.push(format!("{n:?}: one version")); } }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
pub fn steps(what: &str, jobs: &[super::bits::Job]) {
    use std::sync::atomic::*; let next = AtomicUsize::new(0);
    let mut all: Vec<(usize, [u8; 3])> = std::thread::scope(|s| { let t: Vec<_> = (0..8).map(|_| s.spawn(|| { let mut o = vec![]; loop { let k = next.fetch_add(1, Ordering::Relaxed); let Some(j) = jobs.get(k) else { return o; }; o.push((k, j.seek())); } })).collect(); t.into_iter().flat_map(|t| t.join().unwrap()).collect() });
    all.sort(); println!("STEPS pub const {what}: &Steps = &[{}];", all.iter().map(|s| format!("[{}, {}, {}]", s.1[0], s.1[1], s.1[2])).collect::<Vec<_>>().join(", "));
}
/// How long one thread takes over them, each thing's best of fifteen, so that a busy machine counts for less.
pub fn clock(what: &str, jobs: &[super::bits::Job], steps: &[[u8; 3]]) {
    let mut all = [0.0; 3]; let mut each = vec![];
    for (j, s) in jobs.iter().zip(steps) { let t = j.clock(s, 15); for (a, t) in all.iter_mut().zip(t) { *a += t; } each.push((t.iter().sum::<f64>(), t, j.names[0])); }
    each.sort_by(|a, b| b.0.total_cmp(&a.0)); for (ms, t, n) in each.iter().take(8) { println!("CLOCK   {n:?} {ms:.2} ms {t:.2?}"); }
    println!("CLOCK {what}: {:.1} ms, drawing {:.1}, hiding {:.1}, shading {:.1}", all.iter().sum::<f64>(), all[0], all[1], all[2]);
}
