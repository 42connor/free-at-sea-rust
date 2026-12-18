//! For looking at the vessels without a window: a small painter of triangles that writes PNGs to shots/craftmodels.
use fas_draw::{Mat, MeshData};
use glam::{Mat4, Vec3, vec3};

pub struct Shot { pub eye: Vec3, pub at: Vec3, pub fov: f32 }
pub struct Pic { pub w: usize, pub h: usize, pub px: Vec<Vec3> }
const SEA: Vec3 = vec3(0.03, 0.16, 0.22);
fn lin(c: u8) -> f32 { let c = c as f32 / 255.0; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
fn sky(d: Vec3) -> Vec3 { let t = d.y.clamp(0.0, 1.0).sqrt(); vec3(0.62, 0.74, 0.80).lerp(vec3(0.18, 0.38, 0.66), t) }

/// Draws the meshes as seen, twice as fine and then halved. `sea`: with the water at y = 0.
pub fn draw(things: &[(&MeshData, Mat4)], s: &Shot, w: usize, h: usize, sea: bool) -> Pic {
    let (w2, h2) = (w * 2, h * 2);
    let f = (s.at - s.eye).normalize_or(Vec3::X);
    let r = f.cross(Vec3::Y).normalize_or(Vec3::Z);
    let u = r.cross(f);
    let foc = h2 as f32 * 0.5 / (s.fov.to_radians() * 0.5).tan();
    let near = 0.05;
    let mut depth = vec![f32::MAX; w2 * h2];
    let ray = |x: usize, y: usize| (f + r * ((x as f32 + 0.5 - w2 as f32 * 0.5) / foc) - u * ((y as f32 + 0.5 - h2 as f32 * 0.5) / foc)).normalize();
    let mut px: Vec<Vec3> = (0..w2 * h2).map(|i| sky(ray(i % w2, i / w2))).collect();
    let sun = vec3(0.45, 0.72, 0.53).normalize();
    for pass in 0..2 {
        if pass == 1 && sea {
            for y in 0..h2 { for x in 0..w2 {
                let d = ray(x, y); if d.y >= -1e-4 || s.eye.y <= 0.0 { continue; }
                let t = -s.eye.y / d.y; let z = t * d.dot(f); let i = y * w2 + x;
                if z < depth[i] { let thick = (depth[i] - z).min(60.0); let see = (-thick * 0.9).exp() * 0.8; let refl = sky(vec3(d.x, -d.y, d.z)); let fr = 0.04 + 0.7 * (1.0 + d.y).powi(5); px[i] = (px[i] * see * vec3(0.5, 0.9, 0.95) + SEA * (1.0 - see)).lerp(refl, fr); depth[i] = z; }
            } }
        }
        for (m, t) in things {
            let n3 = glam::Mat3::from_mat4(*t).inverse().transpose();
            for tri in m.indices.chunks_exact(3) {
                let v = [0, 1, 2].map(|j| &m.verts[tri[j] as usize]);
                let glass = v[0].kind[0] == Mat::Glass as u8;
                if glass != (pass == 1) { continue; }
                let p = v.map(|v| t.transform_point3(v.pos.into()));
                if (p[1] - p[0]).cross(p[2] - p[0]).dot(p[0] - s.eye) >= 0.0 { continue; }
                // To the eye's own axes, clipped at the near plane.
                let cam: Vec<(Vec3, Vec3, Vec3, f32)> = (0..3).map(|j| { let q = p[j] - s.eye; let n = v[j].normal; (vec3(q.dot(r), q.dot(u), q.dot(f)), n3 * vec3(n[0] as f32, n[1] as f32, n[2] as f32), vec3(lin(v[j].color[0]), lin(v[j].color[1]), lin(v[j].color[2])), v[j].color[3] as f32 / 255.0) }).collect();
                let mut poly = vec![];
                for j in 0..3 { let (a, b) = (cam[j], cam[(j + 1) % 3]); if a.0.z >= near { poly.push(a); } if (a.0.z >= near) != (b.0.z >= near) { let k = (near - a.0.z) / (b.0.z - a.0.z); poly.push((a.0.lerp(b.0, k), a.1.lerp(b.1, k), a.2.lerp(b.2, k), a.3 + (b.3 - a.3) * k)); } }
                if poly.len() < 3 { continue; }
                for j in 1..poly.len() - 1 {
                    let c = [poly[0], poly[j], poly[j + 1]];
                    let q = c.map(|c| (w2 as f32 * 0.5 + c.0.x / c.0.z * foc, h2 as f32 * 0.5 - c.0.y / c.0.z * foc, 1.0 / c.0.z));
                    let det = (q[1].0 - q[0].0) * (q[2].1 - q[0].1) - (q[2].0 - q[0].0) * (q[1].1 - q[0].1);
                    if det.abs() < 1e-9 { continue; }
                    let lo = |a: f32, b: f32, c: f32| a.min(b).min(c).max(0.0) as usize;
                    let (x0, y0) = (lo(q[0].0, q[1].0, q[2].0), lo(q[0].1, q[1].1, q[2].1));
                    let (x1, y1) = ((q[0].0.max(q[1].0).max(q[2].0).max(0.0) as usize + 1).min(w2), (q[0].1.max(q[1].1).max(q[2].1).max(0.0) as usize + 1).min(h2));
                    for y in y0..y1 { for x in x0..x1 {
                        let (dx, dy) = (x as f32 + 0.5 - q[0].0, y as f32 + 0.5 - q[0].1);
                        let b1 = (dx * (q[2].1 - q[0].1) - (q[2].0 - q[0].0) * dy) / det;
                        let b2 = ((q[1].0 - q[0].0) * dy - dx * (q[1].1 - q[0].1)) / det;
                        if b1 < 0.0 || b2 < 0.0 || b1 + b2 > 1.0 { continue; }
                        let b0 = 1.0 - b1 - b2;
                        let iz = b0 * q[0].2 + b1 * q[1].2 + b2 * q[2].2; let z = 1.0 / iz; let i = y * w2 + x;
                        if z >= depth[i] { continue; }
                        let k = [b0 * q[0].2 * z, b1 * q[1].2 * z, b2 * q[2].2 * z];
                        let n = (c[0].1 * k[0] + c[1].1 * k[1] + c[2].1 * k[2]).normalize_or(Vec3::Y);
                        let col = c[0].2 * k[0] + c[1].2 * k[1] + c[2].2 * k[2]; let ao = c[0].3 * k[0] + c[1].3 * k[1] + c[2].3 * k[2];
                        let d = ray(x, y); let refl = d - n * 2.0 * d.dot(n); let kind = v[0].kind[0];
                        let spec = refl.dot(sun).max(0.0).powi(40);
                        if glass { let fr = 0.10 + 0.5 * (1.0 + d.dot(n)).clamp(0.0, 1.0).powi(4); px[i] = (px[i] * (Vec3::ONE.lerp(col, 0.35))).lerp(sky(refl) + spec, fr); continue; }
                        depth[i] = z;
                        let hemi = vec3(0.16, 0.20, 0.22).lerp(vec3(0.42, 0.52, 0.62), n.y * 0.5 + 0.5) * ao;
                        let mut out = col * (hemi + vec3(1.25, 1.16, 1.0) * n.dot(sun).max(0.0) * (0.35 + 0.65 * ao));
                        if kind == Mat::Sheen as u8 { out += (sky(refl) * 0.05 + spec * 0.35) * ao; }
                        if kind == Mat::Metal as u8 { out = out * 0.7 + col * sky(refl) * 0.4 * ao + spec * 0.5; }
                        if kind == Mat::Lamp as u8 || kind == Mat::Glow as u8 { out += col * 0.35; }
                        px[i] = out;
                    } }
                }
            }
        }
    }
    let mut o = Pic { w, h, px: vec![Vec3::ZERO; w * h] };
    for y in 0..h { for x in 0..w { let i = |a: usize, b: usize| px[(y * 2 + b) * w2 + x * 2 + a].min(Vec3::ONE); o.px[y * w + x] = (i(0, 0) + i(1, 0) + i(0, 1) + i(1, 1)) * 0.25; } }
    o
}
/// Several pictures of one size, `across` to a row.
pub fn sheet(p: &[Pic], across: usize) -> Pic {
    let (w, h) = (p[0].w, p[0].h); let rows = p.len().div_ceil(across); let mut o = Pic { w: w * across, h: h * rows, px: vec![Vec3::ZERO; w * across * h * rows] };
    for (n, q) in p.iter().enumerate() { let (x0, y0) = (n % across * w, n / across * h); for y in 0..h { for x in 0..w { o.px[(y0 + y) * o.w + x0 + x] = q.px[y * w + x]; } } }
    o
}
pub fn save(p: &Pic, name: &str) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shots/craftmodels"); std::fs::create_dir_all(dir).unwrap();
    let mut raw = Vec::with_capacity((p.w * 3 + 1) * p.h);
    for y in 0..p.h { raw.push(0u8); for x in 0..p.w { let c = p.px[y * p.w + x]; raw.extend([fas_draw::srgb8(c.x), fas_draw::srgb8(c.y), fas_draw::srgb8(c.z)]); } }
    let mut z = vec![0x78, 1]; let n = raw.chunks(65535).count();
    for (i, c) in raw.chunks(65535).enumerate() { z.push((i + 1 == n) as u8); z.extend((c.len() as u16).to_le_bytes()); z.extend((!(c.len() as u16)).to_le_bytes()); z.extend(c); }
    let (mut a, mut b) = (1u32, 0u32); for c in &raw { a = (a + *c as u32) % 65521; b = (b + a) % 65521; } z.extend((b << 16 | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut chunk = |t: &[u8; 4], d: &[u8]| { out.extend((d.len() as u32).to_be_bytes()); let mut v = t.to_vec(); v.extend(d); let mut c = !0u32; for x in &v { c ^= *x as u32; for _ in 0..8 { c = if c & 1 > 0 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }; } } out.extend(&v); out.extend((!c).to_be_bytes()); };
    let mut head = vec![]; head.extend((p.w as u32).to_be_bytes()); head.extend((p.h as u32).to_be_bytes()); head.extend([8, 2, 0, 0, 0]);
    chunk(b"IHDR", &head); chunk(b"IDAT", &z); chunk(b"IEND", &[]);
    std::fs::write(format!("{dir}/{name}.png"), out).unwrap();
}
