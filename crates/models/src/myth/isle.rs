//! The island fish: from a boat an islet with a few trees; from under the water, a fish.
use super::metres;
use crate::life::clay::*;
use fas_core::myth::{ISLE_LONG, ISLE_WIDE, isle_back};
use fas_draw::{Mat, Model};
use glam::{Mat4, Vec3, vec3};
use std::f32::consts::TAU;

pub fn isle() -> Model {
    let (rock, rock2, weed, turf, turf2, sand, hide, belly, shell) = (rgb(0.33, 0.31, 0.28), rgb(0.17, 0.17, 0.17), rgb(0.07, 0.11, 0.06), rgb(0.13, 0.24, 0.06), rgb(0.3, 0.36, 0.13), rgb(0.7, 0.62, 0.42), rgb(0.1, 0.12, 0.14), rgb(0.56, 0.58, 0.56), rgb(0.7, 0.68, 0.6));
    let top = |x: f32, z: f32| isle_back(x, z).unwrap_or(-0.3);
    metres([160.0, 500.0, 2600.0], |c| {
        let n = c.n(56, 28, 14); let up: &[f32] = match c.q { 0 => &[0.0, 0.14, 0.28, 0.42, 0.55, 0.67, 0.78, 0.87, 0.93, 0.97, 0.99, 0.9995], 1 => &[0.0, 0.3, 0.55, 0.77, 0.91, 0.98, 0.9995], _ => &[0.0, 0.55, 0.9, 0.9995] };
        let low: &[(f32, f32)] = match c.q { 0 => &[(1.015, -1.4), (1.01, -3.0), (0.95, -5.4), (0.82, -7.8), (0.6, -9.8), (0.3, -11.0), (0.0, -11.4)], 1 => &[(1.01, -2.2), (0.88, -6.8), (0.5, -10.3), (0.0, -11.4)], _ => &[(0.95, -5.0), (0.0, -11.4)] };
        let at = |r: f32, k: usize| { let (s, co) = (k as f32 / n as f32 * TAU).sin_cos(); (co * r * ISLE_LONG, s * r * ISLE_WIDE) };
        let mut p: Vec<Vec<Vec3>> = up.iter().map(|r| (0..n).map(|k| { let (x, z) = at(*r, k); vec3(x, top(x, z), z) }).collect()).collect(); p.extend(low.iter().map(|(r, y)| (0..n).map(|k| { let (x, z) = at(*r, k); vec3(x, *y, z) }).collect()));
        let rows = up.len();
        c.mat = Mat::Matte;
        c.grid(&p, true, false, &|r, k| { let i = (r as usize).min(p.len() - 2); let j = k as usize % n; let a = p[i][j].lerp(p[i + 1][j], r - i as f32); let b = p[i][(j + 1) % n].lerp(p[i + 1][(j + 1) % n], r - i as f32); let q = a.lerp(b, k.fract()); let m = noise(q * 0.22); let m2 = noise(q * 0.6 + Vec3::splat(8.0));
            if i + 1 >= rows { let d = -q.y; if d > 7.4 { mix(belly, hide, 0.3 * m2) } else { mix(mix(hide, weed, 0.7 * sm(4.0, 0.0, d)), shell, 0.55 * sm(0.6, 0.72, m2)) } } else if q.y < 0.35 { mix(weed, rock2, m2) } else if q.y < 1.3 + 1.0 * m { if m2 > 0.55 { mix(rock, rock2, m) } else { sand } } else if m2 > 0.72 { rock } else { mix(turf, turf2, sm(0.3, 0.7, m)) } });
        // The fish: a head under the water before it, with a lid half down over a patient eye.
        c.mat = Mat::Sheen;
        let h = Shape::new(&[[36.0, -2.2, -9.0, 9.0], [42.0, -0.9, -9.4, 12.5], [49.0, -0.8, -9.0, 11.5], [56.0, -1.5, -8.2, 9.0], [61.0, -2.9, -7.2, 6.4], [64.0, -4.4, -6.2, 3.0]]);
        let lip = |_: f32| -0.28;
        c.hull(&h, &match c.q { 0 => even(37.0, 63.2, 13), 1 => even(38.0, 62.5, 6), _ => vec![40.0, 50.0, 60.0] }, &[&lip], &c.n([4, 6], [2, 3], [1, 2]), (35.0, 64.6), &|x, e| if e < -0.28 { mix(belly, hide, 0.35 * noise(vec3(x * 0.5, e * 4.0, 1.0))) } else { mix(mix(hide, weed, 0.5 * sm(0.3, 0.9, e)), shell, 0.4 * sm(0.6, 0.7, noise(vec3(x * 0.6, e * 4.0, 3.0)))) });
        c.line(&h, &[[64.2, -0.2], [60.0, -0.28], [52.0, -0.28], [48.5, -0.42]], 0.5, c.n(14, 7, 4), rgb(0.02, 0.025, 0.03));
        let (e, o) = (h.at(54.5, 0.32, 1.0), h.out(54.5, 0.32, 1.0)); let m = c.n(16, 9, 5);
        c.both(|c| { c.dome(e, o, m, &[(0.0, 0.62), (0.6, 0.55), (1.15, 0.2), (1.8, -0.4)], &[rgb(0.006, 0.006, 0.008), rgb(0.62, 0.5, 0.16), hide * 0.4]); if c.q < 2 { c.tube(&[e + vec3(-1.5, 0.55, -0.1), e + vec3(-0.6, 1.15, 0.25), e + vec3(0.6, 1.1, 0.2), e + vec3(1.5, 0.45, -0.2)], 7, &|t| 0.25 + 0.45 * (t * 3.14).sin().max(0.0), &|_, _| hide); } });
        // Its fins and its tail.
        let ray = |u: f32, v: f32, _: bool| mix(if (v * 7.0).rem_euclid(1.0) < 0.35 { hide * 0.6 } else { hide * 1.3 }, weed, 0.5 * u);
        c.flipper(vec3(26.0, -5.6, 17.0), 0.35, 0.3, &[[5.0, 0.0], [5.4, 6.0], [2.0, 13.0], [-4.0, 17.0], [-8.0, 15.0], [-8.0, 8.0], [-5.0, 0.0]], Foil { sink: 2.0, ..Foil::new(c.n(7, 4, 2), c.n(7, 3, 1), 1.4) }, &ray);
        let t = Shape::new(&[[-64.0, -4.0, -6.2, 0.9], [-56.0, -2.8, -7.2, 3.2], [-48.0, -1.4, -8.4, 7.0], [-38.0, -1.6, -9.2, 11.0]]); c.hull(&t, &match c.q { 0 => even(-63.0, -39.0, 8), 1 => even(-62.0, -40.0, 4), _ => vec![-60.0, -40.0] }, &[], &[c.n(8, 5, 3)], (-65.0, -37.0), &|_, e| mix(belly, hide, sm(-0.7, -0.2, e)));
        for s in [1.0f32, -1.0] { c.within(Mat4::from_translation(vec3(-61.0, -5.1, 0.0)), |c| c.fin(&[[2.5, 0.0], [-2.0, 2.4 * s], [-9.0, 4.2 * s], [-15.0, 4.5 * s], [-13.5, 2.5 * s], [-12.0, 0.0]], Foil { sink: 0.3, ..Foil::new(c.n(5, 3, 1), c.n(6, 3, 1), 0.9) }, &|u, v| ray(u, v, true))); }
        // What has grown on it: rocks, barnacles along the water, salt grass, and trees that lean one way.
        c.mat = Mat::Matte;
        for k in 0..c.n(26, 12, 5) { let a = hash(k * 7 + 1) * TAU; let r = 0.6 + 0.36 * hash(k * 7 + 2); let (x, z) = (a.cos() * r * ISLE_LONG, a.sin() * r * ISLE_WIDE); let s = 0.35 + 0.9 * hash(k * 7 + 3).powi(2); c.within(Mat4::from_translation(vec3(x, top(x, z) + s * 0.1, z)) * Mat4::from_rotation_y(a * 5.0), |c| c.blob(Vec3::ZERO, vec3(s * 1.3, s * 0.75, s), c.n(4, 3, 2), c.n(7, 5, 4), &|d| mix(rock, rock2, noise(d * 2.0 + Vec3::splat(k as f32))) * (0.8 + 0.3 * d.y))); }
        if c.q == 0 { for k in 0..70 { let a = k as f32 / 70.0 * TAU + 0.1 * hash(k); let y = -0.5 + 0.7 * hash(k + 900); let r = if y > -0.3 { 0.998 - 0.004 * (y + 0.3) * 4.0 } else { 1.006 }; let p = vec3(a.cos() * r * ISLE_LONG, y, a.sin() * r * ISLE_WIDE); c.dome(p, vec3(a.cos() * 0.4, 0.45, a.sin() * 0.8).normalize(), 6, &[(0.05, 0.08), (0.11, 0.26), (0.3, -0.1)], &[rock2 * 0.3, shell]); } }
        if c.q < 2 { for k in 0..c.n(190, 60, 0) { let a = hash(k * 5 + 11) * TAU; let r = 0.82 * hash(k * 5 + 12).sqrt(); let (x, z) = (a.cos() * r * ISLE_LONG, a.sin() * r * ISLE_WIDE); if noise(vec3(x, 0.0, z) * 0.13) < 0.42 { continue; } let y = top(x, z); for j in 0..c.n(4, 2, 0) { let b = hash(k * 31 + j) * TAU; let t = vec3(b.cos() * 0.3 + 0.12, 0.45 + 0.35 * hash(k + j * 77), b.sin() * 0.3); c.sway = Some((y, y + 0.9, 0.35)); c.of(Mat::Leaf, |c| c.spike(vec3(x + b.cos() * 0.1, y - 0.05, z + b.sin() * 0.1), vec3(x, y, z) + t, 0.06, 3, mix(turf, turf2, hash(k * 3 + j)) * 1.2)); } c.sway = None; } }
        for (k, (x, z, l)) in [(-9.0f32, 4.5f32, 7.5f32), (-13.0, 1.5, 9.0), (-11.0, -3.5, 6.2), (12.0, -6.5, 8.0), (15.5, -5.0, 5.8), (-27.0, 4.0, 6.0)].into_iter().enumerate() { palm(c, vec3(x, top(x, z) - 0.2, z), l, k as i32); }
        c.mat = Mat::Matte; let y = top(24.0, 6.0); c.tube(&[vec3(22.0, y + 0.15, 6.5), vec3(24.0, y + 0.3, 6.0), vec3(26.5, y + 0.1, 5.0), vec3(27.5, y + 0.7, 4.4)], c.n(7, 4, 3), &|t| 0.28 * (1.0 - 0.7 * t), &|_, _| rgb(0.42, 0.38, 0.32));
    })
}
fn palm(c: &mut Clay, foot: Vec3, l: f32, seed: i32) {
    let lean = vec3(0.32 + 0.1 * hash(seed), 0.0, 0.18 * (hash(seed + 3) - 0.5)); let at = |t: f32| foot + Vec3::Y * l * t + lean * l * t * t; let n = c.n(8, 4, 2); let path: Vec<Vec3> = (0..=n).map(|k| at(k as f32 / n as f32)).collect();
    c.of(Mat::Matte, |c| c.tube(&path, c.n(8, 5, 3), &|t| 0.2 - 0.08 * t + 0.12 * sm(0.12, 0.0, t), &|t, _| rgb(0.3, 0.23, 0.15) * if (t * 8.0).rem_euclid(1.0) < 0.5 { 1.0 } else { 0.75 }));
    let head = at(1.0); let fronds = c.n(11, 8, 5);
    for k in 0..fronds { let a = k as f32 / fronds as f32 * TAU + hash(seed * 9 + k); let up = 0.25 + 0.6 * hash(seed * 7 + k); let long = 2.5 + 0.7 * hash(seed * 5 + k); let o = vec3(a.cos(), 0.0, a.sin()); let w = Vec3::Y.cross(o); let m = c.n(6, 4, 2); let col = mix(rgb(0.06, 0.17, 0.03), rgb(0.2, 0.32, 0.06), hash(k + seed * 11));
        c.of(Mat::Leaf, |c| for under in [false, true] { let p: Vec<Vec<Vec3>> = (0..=m).map(|i| { let t = i as f32 / m as f32; let p = head + o * long * t * (1.0 - 0.2 * t) + Vec3::Y * long * (up * t - 1.15 * t * t) - Vec3::Y * if under { 0.03 } else { 0.0 }; let h = 0.42 * (t * 2.9 + 0.2).sin().max(0.0) * if i % 2 == 1 { 1.15 } else { 0.8 }; vec![p - w * h - Vec3::Y * h * 0.6, p, p + w * h - Vec3::Y * h * 0.6] }).collect(); c.grid(&p, false, !under, &|r, _| if under { col * 0.6 } else { col * (1.0 - 0.25 * r / m as f32) }); }); }
    if c.q == 0 { for k in 0..3 { let a = k as f32 * 2.1; c.blob(head + vec3(a.cos() * 0.2, -0.2, a.sin() * 0.2), Vec3::splat(0.15), 4, 6, &|_| rgb(0.25, 0.15, 0.05)); } }
}
