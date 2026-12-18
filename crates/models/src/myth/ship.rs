//! The Flying Dutchman: an East Indiaman three hundred years drowned, her sails in ribbons, her planks sprung, lamps of green horn.
use super::metres;
use crate::life::clay::*;
use fas_draw::{Mat, Model};
use glam::{Mat4, Vec3, vec3};

const TAR: Vec3 = Vec3::new(0.07, 0.065, 0.055);
const GREY: Vec3 = Vec3::new(0.26, 0.27, 0.24);
const WALE: Vec3 = Vec3::new(0.035, 0.032, 0.03);
const WEED: Vec3 = Vec3::new(0.08, 0.14, 0.07);
const SPAR: Vec3 = Vec3::new(0.16, 0.14, 0.11);
const ROPE: Vec3 = Vec3::new(0.1, 0.095, 0.08);
const GHOST: Vec3 = Vec3::new(0.35, 0.85, 0.55);
const SHEER: [[f32; 2]; 9] = [[-18.0, 7.6], [-13.2, 6.5], [-11.0, 5.9], [-7.2, 4.1], [0.0, 3.3], [8.4, 3.7], [12.0, 4.7], [14.4, 5.2], [18.0, 5.9]];
fn keel(x: f32) -> f32 { curve(&[[-18.0, 0.6], [-15.6, 2.6], [-9.6, 3.2], [7.2, 3.2], [14.4, 2.6], [17.0, 1.0], [18.0, 0.1]], x) }
fn beam(x: f32) -> f32 { curve(&[[-18.0, 2.5], [-15.6, 3.4], [-9.6, 4.2], [2.4, 4.45], [10.8, 4.1], [15.0, 2.9], [17.0, 1.2], [18.0, 0.12]], x) }
/// Her side at `x`, by how far up it goes: -1 the keel, 0 the water, 1 the rail. Fullest at the water, drawn in above.
fn side(x: f32, v: f32) -> Vec3 { if v < 0.0 { let a = (-v).clamp(0.0, 1.0); vec3(x, -keel(x) * a, beam(x) * (1.0 - a * a).max(0.0).powf(0.45)) } else { vec3(x, curve(&SHEER, x) * v, beam(x) * (1.0 - 0.3 * v * v)) } }

pub fn hull() -> Model {
    metres([90.0, 300.0, 2600.0], |c| {
        c.mat = Mat::Matte;
        let m = c.n(36, 16, 8); let xs = even(-18.0, 18.0, m); let up: &[f32] = match c.q { 0 => &[-1.0, -0.85, -0.5, -0.2, 0.0, 0.2, 0.36, 0.42, 0.56, 0.68, 0.74, 0.88, 1.0], 1 => &[-1.0, -0.7, -0.2, 0.0, 0.4, 0.7, 1.0], _ => &[-1.0, -0.4, 0.0, 1.0] };
        let deck = |x: f32| curve(&SHEER, x) - 1.05; let plank = |x: f32, v: f32| { let strake = noise(vec3(x * 0.14, v * 13.0, 3.0)); let b = mix(TAR, GREY, sm(0.0, 1.1, v) * (0.4 + 0.75 * strake)); let b = mix(b, WEED, sm(0.22, -0.1, v) * (0.4 + 0.6 * noise(vec3(x * 0.8, v * 4.0, 7.0)))); if (0.36..0.42).contains(&v) || (0.68..0.74).contains(&v) { WALE } else { b * if (v * 24.0).rem_euclid(1.0) < 0.5 { 0.85 } else { 1.0 } } };
        // Each section in one round: up the side, over the rail, down to the deck, across, and down the other side.
        let ring = |x: f32| { let mut r: Vec<Vec3> = up.iter().map(|v| side(x, *v)).collect(); let top = r[r.len() - 1]; let w = (top.z - 0.22).max(0.02); r.push(vec3(x, top.y, w)); r.push(vec3(x, deck(x), w)); let l = r.len(); for i in (0..l).rev() { let p = r[i]; if p.z > 1e-4 { r.push(p * vec3(1.0, 1.0, -1.0)); } else { r.push(p); } } r };
        let k = up.len(); let n = 2 * (k + 2); let mut p: Vec<Vec<Vec3>> = vec![vec![vec3(-18.0, 3.0, 0.0); n]]; p.extend(xs.iter().map(|x| ring(*x))); p.push(vec![vec3(18.02, 3.0, 0.0); n]);
        c.grid(&p, true, true, &|r, j| { let j = if j > n as f32 * 0.5 { n as f32 - 1.0 - j } else { j }; let x = -18.0 + (r - 1.0) / m as f32 * 36.0; if j < 0.0 { return WEED; } if j < (k - 1) as f32 { let i = j as usize; plank(x, up[i] + (up[i + 1] - up[i]) * (j - i as f32)) } else if j < k as f32 { WALE } else if j < (k + 1) as f32 { GREY * 0.6 } else { rgb(0.2, 0.19, 0.15) * (0.7 + 0.5 * noise(vec3(x * 0.2, 1.0, 5.0))) } });
        // Sprung planks: holes to the dark, her ribs across them.
        c.both(|c| for (x, v, w, h) in [(-5.5f32, 0.28f32, 1.5f32, 0.75f32), (7.5, 0.34, 1.9, 0.9), (12.0, 0.2, 1.0, 0.5), (-12.6, 0.22, 0.9, 0.6)] {
            let s = c.n(13, 8, 5); let rag = |k: usize, f: f32| { let (sn, co) = (k as f32 / s as f32 * 6.2832).sin_cos(); let j = f * (0.7 + 0.5 * hash(k as i32 + (x * 10.0) as i32)); let (x, v) = (x + co * w * j, v + sn * h * j / curve(&SHEER, x)); side(x, v) + Vec3::Z * 0.05 }; let g: Vec<Vec<Vec3>> = [0.0, 0.6, 1.0].iter().map(|f| (0..s).map(|k| rag(k, *f)).collect()).collect(); c.grid(&g, true, true, &|_, _| rgb(0.004, 0.006, 0.006)); if c.q == 0 { for d in [-0.55f32, 0.0, 0.55] { let path: Vec<Vec3> = (0..=3).map(|i| side(x + d * w, v + (i as f32 / 3.0 * 2.0 - 1.0) * h * 0.85 / curve(&SHEER, x)) + Vec3::Z * 0.07).collect(); c.tube(&path, 4, &|_| 0.09, &|_, _| GREY * 0.7); } } });
        // Ports, some hanging open on a green dark; chains; the rail's posts where the rail is gone.
        if c.q < 2 { c.both(|c| for k in 0..8 { let x = -12.0 + 3.1 * k as f32; let (a, b) = (side(x, 0.56), side(x + 0.75, 0.56)); let h = Vec3::Y * 0.34; let o = Vec3::Z * 0.035; let open = k % 3 != 1; if open { c.of(Mat::Glow, |c| c.grid(&[vec![a - h + o, b - h + o], vec![a + h + o, b + h + o]], false, true, &|_, _| GHOST * 0.16)); } let lid = if open { (a + h + o, b + h + o, a + h * 1.5 + Vec3::Z * 0.6, b + h * 1.5 + Vec3::Z * 0.6) } else { (a - h + o, b - h + o, a + h + o * 2.0, b + h + o * 2.0) }; for f in [true, false] { c.grid(&[vec![lid.0, lid.1], vec![lid.2, lid.3]], false, f, &|_, _| WALE * 1.6); } }); }
        if c.q == 0 { c.both(|c| for k in 0..34 { let x = -17.5 + 34.0 * k as f32 / 33.0; if hash(k + 70) < 0.25 { continue; } let p = side(x, 1.0) - Vec3::Z * 0.11; c.limb(&[p - Vec3::Y * 0.1, p + Vec3::Y * (0.35 + 0.35 * hash(k + 7))], 4, 0.07, 0.06, SPAR); }); }
        c.both(|c| for (a, b) in [(-18.0f32, -10.6f32), (-7.0, -2.5), (1.0, 6.5), (9.0, 17.6)] { let n = c.n(8, 3, 1); let path: Vec<Vec3> = (0..=n).map(|k| side(a + (b - a) * k as f32 / n as f32, 1.0) + vec3(0.0, 0.62, -0.11)).collect(); c.tube(&path, c.n(5, 4, 3), &|_| 0.085, &|_, _| WALE * 1.8); });
        // The stern: a carved wall over the water, its windows lit from no lamp; the great rudder.
        let z = |y: f32| curve(&[[2.6, 2.25], [5.0, 2.15], [7.6, 1.85], [9.0, 1.1], [9.6, 0.5]], y); let ys: &[f32] = match c.q { 0 => &[2.4, 3.4, 4.4, 5.4, 6.4, 7.4, 8.2, 9.0, 9.6], 1 => &[2.4, 5.0, 7.4, 9.6], _ => &[2.4, 7.4, 9.6] };
        let wall = |x: f32| ys.iter().map(|y| vec![vec3(x - 0.12 * (y - 2.4), *y, -z(*y)), vec3(x - 0.12 * (y - 2.4), *y, z(*y))]).collect::<Vec<_>>(); let carve = |r: f32, _: f32| if (r as i32) % 2 == 0 { GREY * 0.75 } else { TAR * 1.5 }; c.grid(&wall(-18.1), false, true, &carve); c.grid(&wall(-17.6), false, false, &carve);
        for s in [false, true] { let e: Vec<Vec<Vec3>> = ys.iter().map(|y| { let z = z(*y) * if s { 1.0 } else { -1.0 }; let x = -0.12 * (y - 2.4); vec![vec3(-18.1 + x, *y, z), vec3(-17.6 + x, *y, z)] }).collect(); c.grid(&e, false, s, &|_, _| WALE); }
        c.of(Mat::Glow, |c| for (y, n) in [(4.0f32, 5), (6.2, 4)] { for k in 0..n { if (k + n) % 4 == 3 { continue; } let z0 = (k as f32 + 0.5 - n as f32 * 0.5) * 0.76; let x = |y: f32| -18.14 - 0.12 * (y - 2.4); c.grid(&[vec![vec3(x(y), y, z0 - 0.26), vec3(x(y), y, z0 + 0.26)], vec![vec3(x(y + 0.95), y + 0.95, z0 - 0.26), vec3(x(y + 0.95), y + 0.95, z0 + 0.26)]], false, true, &|_, _| GHOST * 0.4); } });
        c.within(Mat4::from_translation(vec3(-18.1, 2.6, 0.0)), |c| c.fin(&[[0.2, 0.0], [0.4, -5.2], [-1.5, -5.3], [-0.7, 0.0]], Foil::new(c.n(4, 2, 1), 2, 0.4), &|u, _| mix(TAR, WEED, sm(0.3, 0.6, u))));
        // The beak, and what is left of the figure under it.
        c.tube(&[vec3(16.4, 2.6, 0.0), vec3(18.4, 3.3, 0.0), vec3(20.2, 4.5, 0.0)], c.n(6, 4, 3), &|t| 0.5 - 0.3 * t, &|_, _| WALE * 1.5); if c.q < 2 { c.blob(vec3(20.3, 5.1, 0.0), vec3(0.26, 0.32, 0.22), 5, 8, &|d| if d.x > 0.5 && d.y.abs() < 0.35 && d.z.abs() > 0.2 { WALE * 0.3 } else { GREY * 1.4 }); c.both(|c| c.limb(&[vec3(20.1, 4.6, 0.1), vec3(19.4, 4.5, 0.6), vec3(18.2, 4.8, 0.9)], 5, 0.14, 0.05, GREY * 1.2)); }
        if c.q < 2 { for k in 0..c.n(26, 12, 0) { let x = -16.0 + 32.0 * hash(k * 3 + 2); let w = if k % 2 == 0 { 1.0 } else { -1.0 }; let p = side(x, 0.12 + 0.6 * hash(k * 3)) * vec3(1.0, 1.0, w) + Vec3::Z * 0.04 * w; let l = 0.6 + 1.3 * hash(k * 7); c.of(Mat::Weed, |c| c.tube(&[p, p + vec3(0.05, -l * 0.5, 0.09 * w), p + vec3(-0.06, -l, 0.14 * w)], 3, &|t| 0.07 * (1.0 - 0.8 * t), &|_, _| WEED)); } }
    })
}

/// A square sail hung from a yard, long since gone to strips: `w` half its breadth at the head and foot, `h` deep.
fn sail(c: &mut Clay, yard: Vec3, w: (f32, f32), h: f32, belly: f32, seed: i32) {
    let (n, m) = (c.n(9, 6, 4), c.n(7, 4, 2)); let ink = |t: f32, u: f32| mix(rgb(0.56, 0.6, 0.52), rgb(0.27, 0.31, 0.25), sm(0.35, 0.75, noise(vec3(t * 5.0, u * 4.0, seed as f32)) + 0.3 * t * t));
    for k in 0..n { let r = hash(seed * 31 + k); if r < 0.09 { continue; } let long = h * (0.42 + 0.6 * hash(seed * 17 + k)).min(1.0); let hole = if r > 0.72 { 0.3 + 0.4 * hash(seed + k * 5) } else { 9.0 };
        let at = |t: f32, e: f32| { let y = long * t; let f = y / h; let half = w.0 + (w.1 - w.0) * f; let thin = 1.0 - 0.75 * sm(0.35, 1.0, t); let u = ((k as f32 + 0.5) + (e - 0.5) * thin + 0.2 * (t * 6.0 + k as f32).sin() * t * t) / n as f32 * 2.0 - 1.0; yard + vec3(belly * (f * 2.4).sin() * (1.0 - 0.6 * u * u) + 0.3 * (t * 5.0 + k as f32 * 1.7).sin() * t * t, -y, u * half) };
        for (a, b) in [(0.0f32, hole.min(1.0)), (hole + 0.12, 1.0)] { if b - a < 0.05 { continue; } for f in [true, false] { let p: Vec<Vec<Vec3>> = (0..=m).map(|i| { let t = a + (b - a) * i as f32 / m as f32; [0.0, 0.5, 1.0].iter().map(|e| at(t, *e)).collect() }).collect(); c.of(Mat::Cloth, |c| c.grid(&p, false, f, &|r, e| ink(a + (b - a) * r / m as f32, k as f32 + e * 0.5) * if f { 1.0 } else { 0.9 })); } } }
}
pub fn sails() -> Model {
    metres([90.0, 300.0, 2600.0], |c| {
        c.mat = Mat::Matte; let sides = c.n(8, 5, 3);
        // Each mast: where, its height, its top; then its yards (height, half length, sail's depth).
        let masts: [(f32, f32, f32, &[(f32, f32, f32)]); 3] = [(-0.6, 29.5, 18.0, &[(16.8, 7.0, 11.0), (24.6, 5.0, 6.6), (28.4, 3.0, 3.2)]), (9.8, 26.0, 15.2, &[(14.2, 6.2, 8.6), (21.6, 4.4, 6.2)]), (-11.4, 22.5, 14.0, &[(18.6, 3.6, 4.4)])];
        for (i, (x, high, top, yards)) in masts.into_iter().enumerate() {
            let foot = curve(&SHEER, x) - 1.5; let rake = -0.02 * (i as f32 - 0.5); let at = |y: f32| vec3(x + rake * (y - foot), y, 0.0);
            c.tube(&[at(foot), at(top), at(top + 0.1), at(high - 1.0), at(high) + vec3(0.25, 0.0, 0.1)], sides, &|t| if t < 0.4 { 0.36 - 0.1 * t } else { 0.22 - 0.13 * (t - 0.5).max(0.0) * 2.0 }, &|t, _| SPAR * (0.8 + 0.4 * noise(Vec3::splat(t * 20.0))));
            c.within(Mat4::from_translation(at(top)), |c| { let n = c.n(12, 8, 5); let r = |y: f32, r: f32| (0..n).map(|k| { let (s, co) = (k as f32 / n as f32 * 6.2832).sin_cos(); vec3(co * r, y, -s * r) }).collect::<Vec<_>>(); c.grid(&[r(-0.5, 0.0), r(-0.5, 0.5), r(0.0, 1.2), r(0.1, 1.2), r(0.1, 0.0)], true, false, &|_, _| SPAR * 0.8); });
            for (j, (y, half, deep)) in yards.iter().enumerate() { let cant = (hash(i as i32 * 7 + j as i32) - 0.5) * 0.22; c.within(Mat4::from_translation(at(*y) + Vec3::X * 0.42) * Mat4::from_rotation_x(cant) * Mat4::from_rotation_y(-0.12), |c| { c.tube(&[vec3(0.0, 0.0, -half), vec3(0.0, 0.0, -half * 0.4), vec3(0.0, 0.0, half * 0.4), vec3(0.0, 0.0, *half)], sides, &|t| 0.08 + 0.12 * (1.0 - (t * 2.0 - 1.0).powi(2)), &|_, _| SPAR); sail(c, vec3(0.1, -0.12, 0.0), (half * 0.9, half * 1.02), *deep, deep * 0.16, i as i32 * 5 + j as i32); if c.q == 0 { for k in 0..5 { let z = (hash(k + j as i32 * 9) - 0.5) * 2.0 * half; let l = 1.0 + 3.0 * hash(k * 3 + i as i32); c.limb(&[vec3(-0.1, 0.0, z), vec3(-0.15, -l, z + 0.2)], 3, 0.03, 0.02, ROPE); } } }); }
            // Shrouds, some parted, and stays.
            if c.q < 2 { let n = c.n(5, 3, 0); for s in [1.0f32, -1.0] { let foot = |k: f32| side(x - 0.6 - 0.62 * k, 1.0) * vec3(1.0, 1.0, s); for k in 0..n { let k2 = k as f32 * 4.0 / (n - 1).max(1) as f32; let (a, b) = (foot(k2), at(top - 0.3) + vec3(0.0, 0.0, 0.35 * s)); if hash(k + i as i32 * 13 + (s * 3.0) as i32) < 0.2 { c.limb(&[b, b.lerp(a, 0.4), b.lerp(a, 0.45) * vec3(1.0, 0.8, 0.7)], 3, 0.035, 0.03, ROPE); } else { c.limb(&[a, b], 3, 0.04, 0.035, ROPE); } } if c.q == 0 { for r in 1..11 { if hash(r * 3 + i as i32) < 0.3 { continue; } let t = r as f32 / 12.0; let e = at(top - 0.3) + vec3(0.0, 0.0, 0.35 * s); c.limb(&[foot(0.0).lerp(e, t), foot(4.0).lerp(e, t)], 3, 0.022, 0.022, ROPE); } } } }
        }
        // Bowsprit and stays, and her pennant.
        c.tube(&[vec3(14.0, 5.0, 0.0), vec3(19.0, 7.6, 0.0), vec3(24.0, 10.2, 0.0)], sides, &|t| 0.32 - 0.2 * t, &|_, _| SPAR); if c.q < 2 { for (a, b) in [(vec3(9.7, 15.2, 0.0), vec3(19.0, 7.7, 0.0)), (vec3(9.6, 25.0, 0.0), vec3(23.6, 10.0, 0.0)), (vec3(-0.6, 18.0, 0.0), vec3(9.6, 4.0, 0.0)), (vec3(-0.8, 28.0, 0.0), vec3(9.7, 15.4, 0.0)), (vec3(-11.3, 14.0, 0.0), vec3(-1.0, 4.0, 0.0))] { c.limb(&[a, a.lerp(b, 0.5) - Vec3::Y * 0.35, b], 3, 0.04, 0.04, ROPE); } }
        c.within(Mat4::from_translation(vec3(19.8, 8.0, 0.0)) * Mat4::from_rotation_y(-0.1), |c| sail(c, Vec3::ZERO, (1.6, 1.8), 2.6, 0.4, 77));
        // The lateen on the mizzen: a long yard aslant, and rags.
        let (a, b) = (vec3(-5.6, 7.6, 0.45), vec3(-16.6, 17.6, 0.45)); c.limb(&[a, a.lerp(b, 0.5), b], sides, 0.16, 0.08, SPAR); let n = c.n(9, 6, 3); c.of(Mat::Cloth, |c| for k in 0..n { if hash(k + 300) < 0.14 { continue; } let (t0, t1) = (k as f32 / n as f32, (k as f32 + 0.97) / n as f32); let l = (b.y - a.y) * t1 * (0.35 + 0.55 * hash(k + 320)); let (p, q) = (a.lerp(b, t0), a.lerp(b, t1)); let g = [vec![p, q], vec![p.lerp(q, 0.1) + vec3(0.0, -l * 0.55, 0.5), p.lerp(q, 0.85) + vec3(0.0, -l * 0.6, 0.5)], vec![p.lerp(q, 0.45) + vec3(0.1, -l, 0.35), p.lerp(q, 0.6) + vec3(0.1, -l, 0.35)]]; for f in [true, false] { c.grid(&g, false, f, &|r, _| mix(rgb(0.52, 0.56, 0.48), rgb(0.28, 0.32, 0.26), r * 0.4 + 0.2 * hash(k))); } });
        let m = c.n(10, 5, 2); for f in [true, false] { let p: Vec<Vec<Vec3>> = (0..=m).map(|k| { let t = k as f32 / m as f32; let q = vec3(-0.9 - 5.5 * t, 29.3 - 0.9 * t * t, 0.5 * (t * 7.0).sin() * t); vec![q + Vec3::Y * 0.32 * (1.0 - 0.8 * t), q - Vec3::Y * 0.32 * (1.0 - 0.8 * t)] }).collect(); c.of(Mat::Cloth, |c| c.grid(&p, false, f, &|_, _| rgb(0.22, 0.05, 0.05))); }
    })
}
/// Horn panes in brass, lit green.
pub fn lantern() -> Model {
    let brass = rgb(0.32, 0.24, 0.1);
    metres([60.0, 200.0, 2600.0], |c| {
        let n = 6; let ring = |y: f32, r: f32| (0..n).map(|k| { let (s, co) = (k as f32 / n as f32 * 6.2832).sin_cos(); vec3(co * r, y, -s * r) }).collect::<Vec<_>>();
        c.of(Mat::Lamp, |c| c.grid(&[ring(-0.24, 0.0), ring(-0.24, 0.15), ring(0.14, 0.2), ring(0.14, 0.0)], true, false, &|_, _| GHOST));
        c.of(Mat::Metal, |c| { c.grid(&[ring(-0.36, 0.0), ring(-0.36, 0.1), ring(-0.3, 0.18), ring(-0.23, 0.18), ring(-0.23, 0.0)], true, false, &|_, _| brass); c.grid(&[ring(0.13, 0.0), ring(0.13, 0.245), ring(0.18, 0.245), ring(0.3, 0.1), ring(0.34, 0.06), ring(0.36, 0.0)], true, false, &|_, _| brass); if c.q < 2 { for (a, b) in ring(-0.25, 0.16).into_iter().zip(ring(0.15, 0.21)) { c.limb(&[a, b], 4, 0.014, 0.014, brass); } let hoop: Vec<Vec3> = (0..=8).map(|k| { let a = k as f32 / 8.0 * 3.1416; vec3(a.cos() * 0.07, 0.34 + a.sin() * 0.07, 0.0) }).collect(); c.tube(&hoop, 4, &|_| 0.012, &|_, _| brass); } });
    })
}
