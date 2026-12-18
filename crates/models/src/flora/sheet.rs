//! A small painter in software, for looking at models without a window: sun with a shadow, sky, and the same paint. Only for tests.
use fas_draw::{Mat, MeshData, hex};
use glam::{Mat4, Vec3, Vec4Swizzles, vec3};

pub struct Shot { pub things: Vec<(MeshData, Mat4, Vec3)>, /// Middle and reach of what is seen, if not all of it.
    pub size: Option<(Vec3, f32)>, pub yaw: f32, pub pitch: f32, pub ground: bool }
impl Shot { pub fn new(things: Vec<(MeshData, Mat4, Vec3)>) -> Self { Self { things, size: None, yaw: 0.65, pitch: 0.2, ground: true } } }
struct Tri { p: [Vec3; 3], n: [Vec3; 3], c: [Vec3; 3], ao: [f32; 3], mat: u8 }
fn two_sided(m: u8) -> bool { m == Mat::Leaf as u8 || m == Mat::Cloth as u8 || m == Mat::Weed as u8 }
fn sweep(p: [Vec3; 3], w: usize, h: usize, mut f: impl FnMut(usize, usize, Vec3)) {
    let a = (p[1] - p[0]).truncate().perp_dot((p[2] - p[0]).truncate()); if a.abs() < 1e-9 { return; }
    let lo = p[0].min(p[1]).min(p[2]); let hi = p[0].max(p[1]).max(p[2]);
    for y in (lo.y.floor().max(0.0) as usize)..=(hi.y.ceil().clamp(0.0, h as f32 - 1.0) as usize) { for x in (lo.x.floor().max(0.0) as usize)..=(hi.x.ceil().clamp(0.0, w as f32 - 1.0) as usize) {
        let q = vec3(x as f32 + 0.5, y as f32 + 0.5, 0.0); let e = |i: usize, j: usize| (p[j] - p[i]).truncate().perp_dot((q - p[i]).truncate()) / a; let b = vec3(e(1, 2), e(2, 0), e(0, 1)); if b.min_element() >= 0.0 { f(x, y, b); }
    } }
}
pub fn render(s: &Shot, px: usize) -> Vec<Vec3> {
    const AA: usize = 2; let w = px * AA;
    let mut tris = vec![]; let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for (m, t, tint) in &s.things { let nm = glam::Mat3::from_mat4(*t).inverse().transpose(); for i in m.indices.chunks_exact(3) { let v = [0, 1, 2].map(|k| m.verts[i[k] as usize]); let p = v.map(|v| t.transform_point3(v.pos.into())); for p in p { lo = lo.min(p); hi = hi.max(p); }
        tris.push(Tri { p, n: v.map(|v| (nm * vec3(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32)).normalize_or_zero()), c: v.map(|v| hex((v.color[0] as u32) << 16 | (v.color[1] as u32) << 8 | v.color[2] as u32) * *tint), ao: v.map(|v| v.color[3] as f32 / 255.0), mat: v[0].kind[0] }); } }
    let (mid, r) = s.size.unwrap_or(((lo + hi) * 0.5, (hi - lo).length() * 0.5));
    if s.ground { let c = hex(0xd3c096); let o = vec3(mid.x, 0.0, mid.z); let g = r * 0.5; for i in -16..16 { for j in -16..16 { let p = |x: i32, z: i32| o + vec3(x as f32 * g, 0.0, z as f32 * g); for q in [[p(i, j), p(i, j + 1), p(i + 1, j + 1)], [p(i, j), p(i + 1, j + 1), p(i + 1, j)]] { tris.push(Tri { p: q, n: [Vec3::Y; 3], c: [c; 3], ao: [1.0; 3], mat: 0 }); } } } }
    let sun = vec3(0.75, 0.95, 0.5).normalize();
    // The sun's view.
    const SM: usize = 900; let lv = Mat4::look_to_rh(mid, -sun, Vec3::Y); let k = SM as f32 * 0.5 / (r * 1.25); let to = |p: Vec3| { let q = lv.transform_point3(p); vec3(q.x * k + SM as f32 * 0.5, q.y * k + SM as f32 * 0.5, -q.z) }; let mut shade = vec![f32::MAX; SM * SM];
    for t in &tris { if t.mat == Mat::Glass as u8 { continue; } let p = t.p.map(to); sweep(p, SM, SM, |x, y, b| { let z = b.dot(vec3(p[0].z, p[1].z, p[2].z)); let d = &mut shade[y * SM + x]; if z < *d { *d = z; } }); }
    let dir = vec3(s.yaw.cos() * s.pitch.cos(), s.pitch.sin(), s.yaw.sin() * s.pitch.cos()); let fov = 0.5f32; let eye = mid + dir * r / (fov * 0.5).sin() * 0.98; let view = Mat4::look_at_rh(eye, mid, Vec3::Y); let f = w as f32 * 0.5 / (fov * 0.5).tan();
    let mut depth = vec![f32::MAX; w * w]; let mut out: Vec<Vec3> = (0..w * w).map(|i| { let y = (i / w) as f32 / w as f32; hex(0x7fa8cc).lerp(hex(0xd6e2ea), y) * 1.0 }).collect();
    for t in &tris {
        let v = t.p.map(|p| (view * p.extend(1.0)).xyz()); if v.iter().any(|v| v.z > -0.05) { continue; }
        let p = v.map(|v| vec3(w as f32 * 0.5 + v.x / -v.z * f, w as f32 * 0.5 - v.y / -v.z * f, 1.0 / -v.z)); let g = (t.p[1] - t.p[0]).cross(t.p[2] - t.p[0]).normalize_or_zero(); let back = g.dot(eye - t.p[0]) < 0.0; let glass = t.mat == Mat::Glass as u8;
        if back && !two_sided(t.mat) { continue; }
        sweep(p, w, w, |x, y, b| { let iz = b.dot(vec3(p[0].z, p[1].z, p[2].z)); let z = 1.0 / iz; let i = y * w + x; if z >= depth[i] { return; } let b = vec3(b.x * p[0].z, b.y * p[1].z, b.z * p[2].z) / iz;
            let n = (t.n[0] * b.x + t.n[1] * b.y + t.n[2] * b.z).normalize_or(g); let c = t.c[0] * b.x + t.c[1] * b.y + t.c[2] * b.z; let ao = t.ao[0] * b.x + t.ao[1] * b.y + t.ao[2] * b.z; let at = t.p[0] * b.x + t.p[1] * b.y + t.p[2] * b.z;
            let mut lit = 0.0; let q = to(at + g * if back { -1.0 } else { 1.0 } * r * 0.004 + sun * r * 0.008); for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] { let (sx, sy) = (q.x + dx, q.y + dy); lit += if sx < 0.0 || sy < 0.0 || sx >= SM as f32 || sy >= SM as f32 || shade[sy as usize * SM + sx as usize] > q.z { 0.2 } else { 0.0 }; }
            let soft = two_sided(t.mat); let d = n.dot(sun); let sunl = if soft { (d * 0.75 + 0.25).max(0.0) + 0.16 * (1.0 - d.abs()) } else { d.max(0.0) }; let sky = hex(0xbfd4e6).lerp(hex(0x8fb2d8), n.y * 0.5 + 0.5) * (0.5 + 0.22 * n.y) + vec3(0.11, 0.085, 0.06) * (0.5 - 0.5 * n.y);
            let mut col = c * (vec3(2.3, 2.15, 1.9) * sunl * lit * 0.66 + sky * ao * 0.95); if t.mat == Mat::Lamp as u8 || t.mat == Mat::Glow as u8 { col = c * 1.6; }
            if t.mat == Mat::Sheen as u8 || t.mat == Mat::Metal as u8 { let h = (sun + (eye - at).normalize()).normalize(); col += Vec3::splat(n.dot(h).max(0.0).powf(48.0) * 0.7 * lit); }
            if glass { out[i] = out[i].lerp(hex(0xdff0f4), 0.25); return; } depth[i] = z; out[i] = col; });
    }
    let tone = |c: Vec3| (Vec3::ONE - (-c * 1.25).exp()).powf(1.0 / 2.2);
    (0..px * px).map(|i| { let (x, y) = (i % px, i / px); let mut c = Vec3::ZERO; for a in 0..AA { for b in 0..AA { c += tone(out[(y * AA + a) * w + x * AA + b]); } } c / (AA * AA) as f32 }).collect()
}
/// Paints shots side by side into shots/floramodels/<name>.bmp.
pub fn paint(name: &str, shots: &[Shot], across: usize, px: usize) {
    let tiles: Vec<Vec<Vec3>> = std::thread::scope(|s| { let h: Vec<_> = shots.iter().map(|q| s.spawn(move || render(q, px))).collect(); h.into_iter().map(|h| h.join().unwrap()).collect() });
    let (w, h) = (across * px, shots.len().div_ceil(across) * px); let row = (w * 3).div_ceil(4) * 4; let mut f = Vec::with_capacity(54 + row * h);
    f.extend(b"BM"); f.extend(((54 + row * h) as u32).to_le_bytes()); f.extend([0u8; 4]); f.extend(54u32.to_le_bytes()); f.extend(40u32.to_le_bytes()); f.extend((w as i32).to_le_bytes()); f.extend((h as i32).to_le_bytes()); f.extend(1u16.to_le_bytes()); f.extend(24u16.to_le_bytes()); f.extend([0u8; 24]);
    for y in (0..h).rev() { let start = f.len(); for x in 0..w { let t = y / px * across + x / px; let c = tiles.get(t).map_or(Vec3::splat(0.1), |t| t[(y % px) * px + x % px]); f.extend([c.z, c.y, c.x].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)); } while f.len() - start < row { f.push(0); } }
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shots/floramodels"); std::fs::create_dir_all(dir).unwrap(); std::fs::write(format!("{dir}/{name}.bmp"), f).unwrap();
}
