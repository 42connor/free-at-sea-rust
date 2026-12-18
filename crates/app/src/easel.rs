//! Small pictures of parts and boats, drawn by the processor: a few hundred pixels each, so the card need not be asked.
use fas_core::ids::{PartId, VesselId};
use fas_models::{Library, Name, craft};
use glam::{Mat4, Vec3, vec3};
pub struct Easel { lib: Library, size: usize, list: Vec<(String, Name)> }
impl Easel {
    pub fn new(size: usize) -> Self {
        let lib = Library::build();
        let list = PartId::ALL.iter().map(|&p| (format!("part:{}", p.id()), Name::Part(p, 0, 0))).chain(VesselId::ALL.iter().map(|&v| (format!("boat:{}", v.id()), Name::Vessel(v)))).filter(|n| lib.has(n.1)).collect();
        Self { lib, size, list }
    }
    pub fn count(&self) -> usize { self.list.len() }
    pub fn name(&self, n: usize) -> &str { self.list.get(n).map_or("", |l| &l.0) }
    /// rgba8, straight alpha, `size` square; None for a model with nothing in it.
    pub fn draw(&self, n: usize) -> Option<Vec<u8>> {
        let name = self.list.get(n)?.1;
        let mut tris: Vec<([Vec3; 3], [f32; 4])> = vec![];
        let mut add = |name: Name, at: Vec3| if let Some(m) = self.lib.mesh(self.lib.get(name)) { for t in m.indices.chunks_exact(3) { let Some(v) = t.iter().map(|&i| m.verts.get(i as usize)).collect::<Option<Vec<_>>>() else { continue }; let p = [0, 1, 2].map(|k| Vec3::from(v[k].pos) + at); let c = |k: usize| v.iter().map(|v| v.color[k] as f32).sum::<f32>() / 3.0; tris.push((p, [c(0), c(1), c(2), if v[0].kind[0] == 3 { 0.45 } else { 1.0 }])); } };
        add(name, Vec3::ZERO);
        if let Name::Vessel(v) = name { for p in craft::pieces(v) { add(Name::VesselPiece(v, p.n), p.pivot); } }
        if tris.is_empty() { return None; }
        Some(raster(&mut tris, self.size))
    }
}
fn raster(tris: &mut [([Vec3; 3], [f32; 4])], size: usize) -> Vec<u8> {
    // From ahead, to one side and above, with no perspective.
    let turn = Mat4::look_at_rh(vec3(1.0, 0.75, 1.25), Vec3::ZERO, Vec3::Y);
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    let sun = vec3(0.35, 0.85, 0.55).normalize();
    for (p, c) in tris.iter_mut() {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero(); let light = 0.55 + 0.55 * n.dot(sun).max(0.0);
        for v in &mut c[..3] { *v = (*v * light).min(255.0); }
        for q in p.iter_mut() { *q = turn.transform_point3(*q); lo = lo.min(*q); hi = hi.max(*q); }
    }
    let big = size * 2; let span = (hi - lo).truncate().max_element().max(1e-3); let k = big as f32 * 0.92 / span; let mid = (hi + lo) * 0.5; let half = big as f32 * 0.5;
    let mut color = vec![[0f32; 4]; big * big]; let mut depth = vec![f32::MIN; big * big];
    // What is seen through goes on last.
    for through in [false, true] { for (p, c) in tris.iter().filter(|t| (t.1[3] < 1.0) == through) {
        let s = p.map(|q| vec3(half + (q.x - mid.x) * k, half - (q.y - mid.y) * k, q.z));
        let area = (s[1].x - s[0].x) * (s[2].y - s[0].y) - (s[2].x - s[0].x) * (s[1].y - s[0].y);
        if !(area.abs() > 1e-6) { continue; }
        let (x0, x1) = (s.iter().map(|q| q.x).fold(f32::MAX, f32::min).max(0.0) as usize, (s.iter().map(|q| q.x).fold(f32::MIN, f32::max).min(big as f32 - 1.0)).max(0.0) as usize);
        let (y0, y1) = (s.iter().map(|q| q.y).fold(f32::MAX, f32::min).max(0.0) as usize, (s.iter().map(|q| q.y).fold(f32::MIN, f32::max).min(big as f32 - 1.0)).max(0.0) as usize);
        for y in y0..=y1 { for x in x0..=x1 {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let w = [0, 1, 2].map(|i| { let (a, b) = (s[(i + 1) % 3], s[(i + 2) % 3]); ((b.x - a.x) * (fy - a.y) - (b.y - a.y) * (fx - a.x)) / area });
            if w.iter().any(|w| *w < 0.0) { continue; }
            let z = w[0] * s[0].z + w[1] * s[1].z + w[2] * s[2].z; let at = y * big + x;
            if z <= depth[at] { continue; }
            if through { let a = c[3]; let o = &mut color[at]; for i in 0..3 { o[i] = c[i] * a + o[i] * (1.0 - a); } o[3] = a + o[3] * (1.0 - a); } else { depth[at] = z; color[at] = *c; }
        } }
    } }
    // Colours are already multiplied by how solid they are: four points make a pixel.
    let mut out = vec![0u8; size * size * 4];
    for y in 0..size { for x in 0..size {
        let mut sum = [0f32; 4]; for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let c = color[(y * 2 + dy) * big + x * 2 + dx]; for i in 0..4 { sum[i] += c[i]; } }
        if sum[3] > 0.0 { let o = &mut out[(y * size + x) * 4..][..4]; for i in 0..3 { o[i] = (sum[i] / sum[3]).min(255.0) as u8; } o[3] = (sum[3] * 0.25 * 255.0) as u8; }
    } }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_square_fills_the_middle_and_not_the_corner() {
        let q = |a, b, c| ([a, b, c], [200.0, 100.0, 50.0, 1.0]); let (a, b, c, d) = (vec3(-1.0, 0.0, -1.0), vec3(1.0, 0.0, -1.0), vec3(1.0, 0.0, 1.0), vec3(-1.0, 0.0, 1.0));
        let p = raster(&mut [q(a, c, b), q(a, d, c)], 32);
        assert_eq!(p[3], 0); let m = (16 * 32 + 16) * 4; assert_eq!(p[m + 3], 255); assert!(p[m] > p[m + 1] && p[m + 1] > p[m + 2]);
    }
    #[test]
    fn nonsense_draws_nothing_and_does_not_fall() { let n = f32::NAN; raster(&mut [([vec3(n, n, n), Vec3::ZERO, Vec3::X], [1.0; 4])], 16); }
}
