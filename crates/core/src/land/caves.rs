//! What is hollow: arches and the way into the hong, the ice nave, sea caves in the cliffs, caves in the hills and holes in
//! the drop-offs, and how far any point is from them.
use super::{hash::*, plan::*};
use crate::{ids::SeaId, math::{Rng, TAU}};
use glam::{Vec2, Vec3, vec2, vec3};

fn tube(a: Vec3, b: Vec3, ra: f32, rb: f32, tall: f32, rough: f32, cave: bool, seed: u32) -> Carve { Carve::Tube { a, b, ra, rb, tall, rough, cave, seed } }

pub fn cut(sea: &mut Sea, rng: &mut Rng) {
    let mut out: Vec<Carve> = vec![];
    for (i, t) in sea.towers.iter().enumerate() {
        if t.notch > 0.0 { out.push(Carve::Notch { tower: i }); }
        // A long thin headland standing alone is the arch.
        if t.stretch > 3.2 && t.ring == 0.0 { let n = vec3(-t.sin, 0.0, t.cos); let m = vec3(t.x, 1.5, t.z); out.push(tube(m - n * 32.0, m + n * 32.0, 12.5, 12.5, 1.75, 0.7, false, 5)); }
        // A ring of cliff has a way in for a boat, and a smaller one.
        if t.ring > 0.0 {
            let a = rng.f() * TAU;
            for (a, r) in [(a, 7.0f32), (a + 2.4, 4.2)] {
                let p = |k: f32| { let (x, z) = (a.cos() * k * t.stretch, a.sin() * k); vec3(t.x + x * t.cos - z * t.sin, 0.3, t.z + x * t.sin + z * t.cos) };
                out.push(tube(p(t.ring - 46.0), p(t.ring + 48.0), r, r * 1.15, 1.0, 0.8, true, 9));
            }
        }
    }
    if let (SeaId::Cathedral, Some(i)) = (sea.id, sea.isles.first()) {
        let (f, s) = (vec3(i.cos, 0.0, i.sin), vec3(-i.sin, 0.0, i.cos)); let m = vec3(i.x, 0.0, i.z);
        out.push(tube(m - f * 225.0, m + f * 110.0, 19.0, 17.0, 1.55, 0.7, true, 3));
        for k in 0..5u32 { let c = m + f * (-110.0 + 52.0 * k as f32) + Vec3::Y * 3.0; out.push(tube(c - s * 130.0, c + s * 130.0, 7.0, 7.0, 1.5, 0.5, false, 11 + k)); }
        out.push(tube(m + f * 108.0 + Vec3::Y * 2.0, m + f * 112.0 + Vec3::Y * 2.0, 26.0, 26.0, 1.1, 0.8, true, 21));
    }
    // Where the land stands steep behind the waterline, the sea has been at it.
    for n in 0..sea.isles.len() {
        let isle = &sea.isles[n];
        let want = match isle.style { Style::Hill | Style::Cone | Style::Crescent | Style::Rock if isle.rug > 0.4 => (isle.r / 45.0) as usize + 2, Style::Wall => 6, _ => continue };
        let mut had = [0usize; 3];
        for _ in 0..want * 14 { let kind = rng.below(3); let most = [want / 2 + 1, want / 3 + 1, want / 3][kind]; if had[kind] < most && let Some(mut legs) = passage(sea, &sea.isles[n], kind, rng) { had[kind] += 1; out.append(&mut legs); } }
    }
    sea.carves = out;
}
/// One passage into an island: 0 at the tide line, 1 up in a hill, 2 in a wall under the water. None where the ground will not take it.
fn passage(sea: &Sea, isle: &Isle, kind: usize, rng: &mut Rng) -> Option<Vec<Carve>> {
    let at = |x: f32, z: f32| sea.probe(x, z, -sea.dial.depth).h;
    let t = rng.f();
    let (mut p, o) = if isle.style == Style::Wall { let d = vec2((t * TAU).cos(), (t * TAU).sin()); (d * 500.0, -d) } else { let p = isle.shore(t, if isle.style == Style::Crescent { isle.ring } else { 0.0 }); (p, (isle.shore(t, 60.0) - p).normalize_or(Vec2::X)) };
    let want = match kind { 0 => 0.0, 1 => rng.range(9.0, 26.0), _ => rng.range(-24.0, -11.0) };
    // In from the water to where the ground comes up through the height its mouth wants.
    p += o * 46.0; (0..60).find(|_| { if at(p.x, p.y) > want { true } else { p -= o * 2.0; false } })?;
    if at(p.x - o.x * 9.0, p.y - o.y * 9.0) - at(p.x + o.x * 3.0, p.y + o.y * 3.0) < if kind == 0 { 9.0 } else { 8.0 } { return None; }
    let (r0, tall): (f32, f32) = match kind { 0 => (rng.range(3.6, 5.6), 1.15), 1 => (rng.range(2.0, 2.9), 1.1), _ => (rng.range(2.4, 3.6), 1.0) };
    let y = match kind { 0 => 0.9, 1 => want + r0 * 0.75, _ => want };
    let mut from = vec3(p.x + o.x * 5.0, y, p.y + o.y * 5.0); let mut way = -o; let mut legs = vec![]; let steps = 3 + rng.below(4);
    let roofed = |p: Vec3, r: f32| [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)].iter().all(|&(x, z)| at(p.x + x, p.z + z) > p.y + r * tall + 2.2);
    for leg in 0..steps {
        let (s, c) = rng.range(-0.55, 0.55).sin_cos(); way = vec2(way.x * c - way.y * s, way.x * s + way.y * c);
        let step = if leg == 0 { 15.0 } else { rng.range(8.0, 13.0) };
        let fall = match kind { 0 => if leg == 0 { 0.0 } else { rng.range(-0.2, 1.2) }, 1 => rng.range(-2.6, -0.4), _ => rng.range(-1.0, 2.0) };
        let r = r0 * rng.range(0.75, 1.1); let wide = r0 * rng.range(1.5, 2.1); let to = vec3(from.x + way.x * step, from.y + fall, from.z + way.y * step);
        let end = if leg + 1 == steps && roofed(to, wide) { wide } else if roofed(to, r) { r } else { break };
        legs.push(tube(from, to, if leg == 0 { r0 } else { r }, end, tall, 0.55, true, 100 + leg as u32)); from = to;
    }
    (legs.len() >= 2).then_some(legs)
}

impl Carve {
    /// How far a point is from the hollow's wall: under 0 inside it. Never more than the true distance, near enough.
    #[inline] pub fn far(&self, sea: &Sea, p: Vec3) -> f32 {
        match self {
            Carve::Tube { a, b, ra, rb, tall, rough, seed, .. } => {
                let k = 1.0 / tall; let q = vec3(p.x - a.x, (p.y - a.y) * k, p.z - a.z); let d = vec3(b.x - a.x, (b.y - a.y) * k, b.z - a.z);
                let t = c01(q.dot(d) / d.length_squared().max(1e-6)); let r = mix(*ra, *rb, t); let l = (q - d * t).length() - r;
                if l.abs() < 2.2 { l + vn3(p.x * 0.31, p.y * 0.43, p.z * 0.31, *seed) * rough } else { l }
            }
            Carve::Notch { tower } => {
                let t = &sea.towers[*tower]; let e = t.inland(p.x, p.z).0; let q = (p.y - 0.4) * (1.0 / 1.7);
                ((e - t.notch * (1.0 - (q * q).min(1.3))) * 0.3).max((q.abs() - 1.0) * 1.7).max((-0.6 - e) * 0.65)
            }
        }
    }
    /// Whether a point is in the hollow: what `far` under 0 says, with far less to work out for most points.
    #[inline] pub fn open(&self, sea: &Sea, p: Vec3) -> bool {
        match self {
            Carve::Tube { a, b, ra, rb, tall, rough, .. } => {
                let k = 1.0 / tall; let q = vec3(p.x - a.x, (p.y - a.y) * k, p.z - a.z); let d = vec3(b.x - a.x, (b.y - a.y) * k, b.z - a.z);
                let t = c01(q.dot(d) / d.length_squared().max(1e-6)); let r = mix(*ra, *rb, t); let l = (q - d * t).length_squared(); let m = rough * 1.01 + 0.01;
                if l > (r + m) * (r + m) { false } else if r > m && l < (r - m) * (r - m) { true } else { self.far(sea, p) < 0.0 }
            }
            Carve::Notch { .. } => ((p.y - 0.4) * (1.0 / 1.7)).abs() < 1.0 && self.far(sea, p) < 0.0,
        }
    }
    pub fn cave(&self) -> bool { matches!(self, Carve::Tube { cave: true, .. }) }
    /// The narrowest it is.
    pub fn size(&self) -> f32 { match self { Carve::Tube { ra, rb, .. } => ra.min(*rb), Carve::Notch { .. } => 0.9 } }
}
