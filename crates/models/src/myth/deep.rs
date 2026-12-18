//! What comes up from under: the kraken, the sea serpent, the leviathan.
use super::metres;
use crate::life::clay::*;
use fas_draw::{Mat, Model};
use glam::{Mat4, Vec3, vec3};
use std::f32::consts::TAU;

const WINE: Vec3 = Vec3::new(0.27, 0.032, 0.036);
const DARK: Vec3 = Vec3::new(0.075, 0.01, 0.02);
const PALE: Vec3 = Vec3::new(0.6, 0.4, 0.36);
const RING: Vec3 = Vec3::new(0.7, 0.6, 0.5);
const PIT: Vec3 = Vec3::new(0.2, 0.06, 0.07);
fn mottle(p: Vec3, s: f32) -> f32 { sm(0.42, 0.7, noise(p * s + vec3(3.0, 31.0, 67.0))) * 0.65 + sm(0.5, 0.75, noise(p * s * 3.1 + Vec3::X * 9.0)) * 0.35 }

/// The body: a colossal squid's, 21 m of it, the mantle's point behind and the crown the arms spring from before.
pub fn kraken() -> Model {
    metres([60.0, 180.0, 2200.0], |c| c.within(Mat4::from_scale(Vec3::splat(12.0)) * Mat4::from_translation(vec3(-0.875, 0.0, 0.0)), |c| {
        let r = [[0.0, 0.01], [0.08, 0.05], [0.3, 0.115], [0.65, 0.152], [0.98, 0.156], [1.17, 0.14], [1.215, 0.128], [1.235, 0.098], [1.3, 0.104], [1.42, 0.134], [1.54, 0.12], [1.66, 0.112], [1.72, 0.1], [1.75, 0.06]];
        let s = Shape::new(&r.map(|[x, w]| [x, w, -w, w * 0.96]));
        let xs = match c.q { 0 => { let mut v = even(0.03, 1.17, 17); v.extend([1.2, 1.218, 1.236, 1.27, 1.32, 1.37, 1.42, 1.48, 1.54, 1.6, 1.67, 1.72]); v } 1 => vec![0.05, 0.25, 0.5, 0.8, 1.05, 1.2, 1.24, 1.34, 1.43, 1.6, 1.71], _ => vec![0.1, 0.5, 1.0, 1.2, 1.25, 1.43, 1.65] };
        c.hull(&s, &xs, &[&|_| -0.55], &c.n([2, 7], [1, 4], [1, 2]), (0.0, 1.752), &|x, e| { let top = mix(WINE, DARK, mottle(vec3(x, e * 0.14, 0.0), 14.0)); let skin = mix(mix(PALE, WINE, 0.25), top, sm(-0.75, -0.3, e)); if (1.2..1.222).contains(&x) { mix(skin, PALE, 0.5) } else { skin } });
        c.flipper(vec3(0.0, 0.015, 0.06), 0.0, -0.05, &[[0.52, 0.0], [0.5, 0.06], [0.42, 0.16], [0.3, 0.235], [0.17, 0.25], [0.07, 0.2], [0.015, 0.11], [-0.01, 0.04], [0.0, 0.0]], Foil { sink: 0.05, ..Foil::new(c.n(8, 4, 2), c.n(6, 3, 2), 0.03) }, &|u, v, top| if top { mix(WINE, DARK, 0.6 * mottle(vec3(u, v, 2.0), 5.0) + 0.4 * u) } else { mix(PALE, WINE, 0.45 + 0.4 * u) });
        // An eye a man could stand in, lidded, and the cold lamps under it.
        let (p, o) = (s.at(1.42, 0.1, 1.0), s.out(1.42, 0.1, 1.0)); let n = c.n(20, 12, 6);
        c.both(|c| { c.dome(p, o, n, &[(0.0, 0.026), (0.045, 0.023), (0.078, 0.012), (0.083, 0.02), (0.1, 0.012), (0.112, -0.02)], &[rgb(0.008, 0.008, 0.012), rgb(0.72, 0.55, 0.2), DARK * 0.4, mix(WINE, DARK, 0.4), mix(WINE, DARK, 0.2)]); if c.q < 2 { c.dome(p + o * 0.0255 + vec3(0.012, 0.016, 0.0), o, 6, &[(0.0, 0.002), (0.008, 0.0)], &[rgb(0.7, 0.75, 0.8)]); c.of(Mat::Glow, |c| for k in -2..=2 { let x = 1.42 + k as f32 * 0.036; let a = -0.95 + 0.09 * (k * k) as f32; c.dome(s.at(x, a, 1.0), s.out(x, a, 1.0), 6, &[(0.0, 0.005), (0.009, -0.002)], &[rgb(0.1, 0.55, 0.8)]); }); } });
        // The funnel, and the beak between the arms.
        c.tube(&[vec3(1.12, -0.11, 0.0), vec3(1.22, -0.125, 0.0), vec3(1.34, -0.15, 0.0), vec3(1.4, -0.165, 0.0)], c.n(10, 6, 4), &|t| 0.05 - 0.018 * t, &|t, _| if t > 0.95 { PIT } else { mix(PALE, WINE, 0.35) });
        if c.q < 2 { for y in [1.0f32, -1.0] { c.tube(&[vec3(1.73, 0.018 * y, 0.0), vec3(1.785, 0.034 * y, 0.0), vec3(1.825, 0.004 * y, 0.0)], 6, &|t| 0.032 * (1.0 - 0.85 * t), &|_, _| rgb(0.02, 0.014, 0.012)); } }
    }))
}
/// The inner face's suckers, in two rows: toothed horn round a dark pit.
fn suckers(c: &mut Clay, at: &dyn Fn(f32) -> (Vec3, Vec3, f32), n: usize) {
    if c.q > 1 { return; }
    for k in 0..n { for s in [1.0f32, -1.0] { let t = (k as f32 + if s > 0.0 { 0.28 } else { 0.72 }) / n as f32; let (p, up, r) = at(t); let o = (-up * 0.88 + Vec3::Z * s * 0.475).normalize(); let w = r * 0.36; if c.q == 0 { c.dome(p + o * r * 0.93, o, 9, &[(0.0, w * 0.1), (w * 0.58, w * 0.12), (w * 0.72, w * 0.62), (w, w * 0.4), (w * 1.02, -w * 0.4)], &[PIT * 0.4, PIT, RING, mix(RING, WINE, 0.3)]); } else { c.dome(p + o * r * 0.95, o, 5, &[(0.0, w * 0.35), (w * 0.5, w * 0.35), (w, -w * 0.1)], &[PIT, RING]); } } }
}
fn arm_skin(p: Vec3, a: f32) -> Vec3 { let low = 1.0 - (a - 0.5).abs() * 2.0; mix(mix(WINE, DARK, mottle(p, 1.1)), mix(PALE, WINE, 0.12), sm(0.62, 0.78, low)) }
/// One link, 2.9 m from joint to joint and a little over, its ends rounded to sit in its neighbours.
pub fn arm() -> Model {
    metres([22.0, 70.0, 1200.0], |c| {
        let x = [-1.66f32, -1.58, -1.42, -0.9, -0.3, 0.3, 0.9, 1.42, 1.58, 1.66]; let r = [0.42f32, 0.65, 0.752, 0.748, 0.742, 0.732, 0.72, 0.704, 0.6, 0.38];
        let keep: &[usize] = match c.q { 0 => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 1 => &[0, 2, 4, 7, 9], _ => &[1, 2, 7, 8] }; let path: Vec<Vec3> = keep.iter().map(|k| vec3(x[*k], 0.0, 0.0)).collect(); let l = keep.len() - 1;
        c.tube(&path, c.n(14, 8, 5), &|t| r[keep[((t * l as f32).round() as usize).min(l)]], &|t, a| { let f = t * l as f32; let k = (f as usize).min(l - 1); let x = path[k].x + (path[k + 1].x - path[k].x) * (f - k as f32); arm_skin(vec3(x, (a * TAU).cos() * 0.75, (a * TAU).sin() * 0.75), a) });
        suckers(c, &|t| (vec3(-1.45 + 2.9 * t, 0.0, 0.0), Vec3::Y, 0.75 - 0.045 * t), 4);
    })
}
/// The last of the arm, from where it joins to a fine end that curls inward.
pub fn tip() -> Model {
    let at = |t: f32| { let a = -2.3 * t * t; let mut p = vec3(-0.2, 0.0, 0.0); let n = 24; for k in 0..(t * n as f32) as usize { let u = k as f32 / n as f32; let a = -2.3 * u * u; p += vec3(a.cos(), a.sin(), 0.0) * 4.2 / n as f32; } let f = (t * n as f32).fract(); p += vec3(a.cos(), a.sin(), 0.0) * 4.2 * f / n as f32; (p, vec3(-a.sin(), a.cos(), 0.0), 0.7 * (1.0 - t).powf(0.8) + 0.02) };
    metres([22.0, 70.0, 1200.0], |c| { let n = c.n(16, 8, 4); let path: Vec<Vec3> = (0..=n).map(|k| at(k as f32 / n as f32).0).collect(); c.tube(&path, c.n(12, 7, 4), &|t| at(t).2, &|t, a| arm_skin(vec3(t * 4.0, (a * TAU).cos() * 0.6, (a * TAU).sin() * 0.6 + 5.0), a)); suckers(c, &|t| at(0.04 + 0.86 * t), c.n(11, 7, 1)); })
}

const BACK: Vec3 = Vec3::new(0.03, 0.062, 0.066);
const FLANK: Vec3 = Vec3::new(0.1, 0.2, 0.19);
const UNDER: Vec3 = Vec3::new(0.66, 0.7, 0.6);
const CREST: Vec3 = Vec3::new(0.5, 0.06, 0.05);
const RAY: Vec3 = Vec3::new(0.74, 0.2, 0.12);
/// The serpent's hide: dark on the back, green down the flank in broken bars, pale plates beneath.
fn hide(x: f32, e: f32) -> Vec3 { if e < -0.5 { return UNDER * if (x * 2.31).rem_euclid(1.0) < 0.22 { 0.62 } else { 1.0 }; } let scale = 0.82 + 0.3 * noise(vec3(x * 3.2, e * 7.0, 1.0)); let bar = sm(0.25, 0.75, (x * TAU / 2.6).cos() * 0.5 + 0.5) * sm(-0.4, 0.3, e); mix(mix(FLANK, BACK, sm(0.0, 0.75, e)), BACK * 0.6, 0.8 * bar) * scale }
fn rays(c: &mut Clay, x: (f32, f32), n: usize, foot: &dyn Fn(f32) -> f32, tall: &dyn Fn(f32) -> f32) { c.crest(x, n, 1.0, foot, tall, 0.3, 0.1, &|t, v| if (t * n as f32 * 0.5).rem_euclid(1.0) < 0.5 { mix(RAY, CREST, v * 0.5) } else { CREST * (1.0 - 0.3 * v) }); }
pub fn coil() -> Model {
    metres([30.0, 110.0, 1500.0], |c| {
        let s = Shape::new(&[[-1.52, 0.6, -0.6, 0.48], [-1.44, 0.85, -0.86, 0.7], [-1.33, 0.93, -0.93, 0.76], [1.33, 0.93, -0.93, 0.76], [1.44, 0.85, -0.86, 0.7], [1.52, 0.6, -0.6, 0.48]]);
        let xs = match c.q { 0 => { let mut v = vec![-1.5, -1.42]; v.extend(even(-1.33, 1.33, 8)); v.extend([1.42, 1.5]); v } 1 => vec![-1.48, -1.3, -0.65, 0.0, 0.65, 1.3, 1.48], _ => vec![-1.3, 1.3] };
        c.hull(&s, &xs, &[&|_| -0.5], &c.n([2, 6], [1, 3], [1, 2]), (-1.53, 1.53), &hide);
        rays(c, (1.42, -1.42), c.n(12, 6, 2), &|_| 0.9, &|t| 0.62 + 0.08 * (t * TAU * 2.0).sin().abs());
    })
}
pub fn serpent_tail() -> Model {
    metres([30.0, 110.0, 1500.0], |c| {
        let s = Shape::new(&[[-5.6, 0.06, -0.06, 0.03], [-4.5, 0.22, -0.22, 0.12], [-2.5, 0.52, -0.54, 0.38], [-0.8, 0.82, -0.84, 0.66], [0.0, 0.93, -0.93, 0.76], [0.3, 0.6, -0.6, 0.5]]);
        c.hull(&s, &match c.q { 0 => even(-5.4, 0.15, 14), 1 => even(-5.2, 0.1, 6), _ => vec![-4.0, 0.0] }, &[&|_| -0.5], &c.n([2, 6], [1, 3], [1, 2]), (-5.7, 0.35), &hide);
        rays(c, (0.1, -4.6), c.n(18, 8, 3), &|x| s.top(x) - 0.03, &|t| 0.64 - 0.2 * t);
        c.within(Mat4::from_translation(vec3(-4.9, 0.0, 0.0)), |c| for k in [1.0f32, -1.0] { c.fin(&[[0.5, 0.0], [-0.1, 0.55 * k], [-1.1, 1.15 * k], [-1.3, 1.1 * k], [-0.95, 0.5 * k], [-0.85, 0.0]], Foil::new(c.n(4, 2, 1), c.n(5, 2, 1), 0.09), &|u, v| if (v * 5.0).rem_euclid(1.0) < 0.4 { RAY } else { CREST * (1.0 - 0.4 * u) }); });
    })
}
/// The head: long jawed and half open, the crest standing up into a crown on it.
pub fn serpent_head() -> Model {
    let (tooth, gum) = (rgb(0.86, 0.84, 0.74), rgb(0.2, 0.05, 0.06));
    metres([40.0, 130.0, 1500.0], |c| {
        let s = Shape::new(&[[-0.5, 0.7, -0.7, 0.55], [-0.2, 0.91, -0.91, 0.74], [0.8, 0.94, -0.8, 0.76], [1.6, 1.0, -0.6, 0.84], [2.2, 1.0, -0.3, 0.86], [2.7, 0.83, -0.12, 0.72], [3.4, 0.55, -0.1, 0.5], [4.2, 0.43, -0.12, 0.4], [4.75, 0.38, -0.12, 0.34], [4.97, 0.2, -0.1, 0.18]]);
        let xs = match c.q { 0 => even(-0.45, 4.9, 19), 1 => even(-0.4, 4.8, 8), _ => vec![-0.2, 1.9, 4.5] };
        c.hull(&s, &xs, &[&|_| -0.5], &c.n([2, 7], [1, 4], [1, 2]), (-0.55, 5.0), &|x, e| if e < -0.5 { if x > 2.0 { gum } else { UNDER } } else { mix(hide(x, e), FLANK * 1.5, 0.5 * sm(2.3, 3.4, x) * sm(0.6, -0.2, e)) });
        // The under jaw, hung open.
        c.within(Mat4::from_translation(vec3(1.5, -0.42, 0.0)) * Mat4::from_rotation_z(-0.27), |c| {
            let j = Shape::new(&[[-0.6, 0.05, -0.4, 0.45], [0.3, 0.12, -0.46, 0.7], [1.2, 0.1, -0.36, 0.56], [2.4, 0.08, -0.26, 0.35], [3.0, 0.08, -0.2, 0.29], [3.2, 0.02, -0.08, 0.12]]);
            c.hull(&j, &match c.q { 0 => even(-0.5, 3.15, 10), 1 => vec![-0.4, 0.3, 1.5, 3.0], _ => vec![0.2, 3.0] }, &[&|_| 0.35], &c.n([4, 2], [2, 1], [1, 1]), (-0.7, 3.24), &|x, e| if e > 0.35 { gum } else { mix(UNDER, FLANK, sm(-0.5, 0.3, e) * (0.5 + 0.3 * (x * 9.0).sin())) });
            if c.q < 2 { let n = c.n(13, 7, 0); c.both(|c| for k in 0..n { let x = 0.9 + 2.15 * k as f32 / n as f32; let l = if k + 2 == n { 0.36 } else { 0.17 + 0.08 * hash(k as i32) }; let p = vec3(x, 0.02, j.wide(x) * 0.84); c.spike(p, p + vec3(-0.07, l, 0.02), 0.055, 5, tooth); }); c.tube(&[vec3(0.2, 0.1, 0.0), vec3(1.4, 0.2, 0.0), vec3(2.2, 0.3, 0.0), vec3(2.6, 0.24, 0.0)], 6, &|t| 0.2 * (1.0 - 0.8 * t), &|_, _| rgb(0.5, 0.1, 0.12)); }
        });
        if c.q < 2 { let n = c.n(14, 7, 0); c.both(|c| for k in 0..n { let x = 2.5 + 2.3 * k as f32 / n as f32; let l = if k + 3 == n { 0.42 } else { 0.18 + 0.1 * hash(k as i32 + 40) }; let p = vec3(x, -0.03, s.wide(x) * 0.8); c.spike(p, p + vec3(-0.09, -l, 0.02), 0.06, 5, tooth); });
            // Eyes under a heavy brow, amber and slit.
            let (p, o) = (s.at(2.42, 0.62, 1.0), s.out(2.42, 0.45, 1.0)); c.both(|c| { c.dome(p, o, c.n(12, 8, 4), &[(0.0, 0.1), (0.14, 0.08), (0.185, 0.02), (0.25, -0.06)], &[rgb(0.95, 0.6, 0.06), rgb(0.8, 0.35, 0.02), BACK * 0.4]); c.ribbon(&[(p + o * 0.1 - Vec3::Y * 0.13, o), (p + o * 0.115, o), (p + o * 0.1 + Vec3::Y * 0.13, o)], 0.07, rgb(0.005, 0.005, 0.005)); c.tube(&[p + vec3(-0.45, 0.16, -0.06), p + vec3(-0.1, 0.24, 0.02), p + vec3(0.36, 0.06, 0.0)], 6, &|t| 0.1 * (1.0 - 0.6 * t), &|_, _| BACK * 0.8); c.mark(&s, 4.72, 0.45, 0.07, 0.04, 0.5, 7, rgb(0.01, 0.01, 0.01)); for k in 0..3 { c.tube(&[s.at(0.75 - 0.22 * k as f32, 0.45, 1.0), s.at(0.65 - 0.22 * k as f32, 0.0, 1.0) * vec3(1.0, 1.0, 1.02), s.at(0.8 - 0.22 * k as f32, -0.5, 1.0)], 4, &|_| 0.035, &|_, _| BACK * 0.4); } }); }
        // The crown: rays free of one another, tipped with lappets.
        rays(c, (1.3, -0.5), c.n(10, 5, 2), &|x| s.top(x) - 0.04, &|t| 0.62 + 0.9 * (1.0 - t).powi(2));
        for k in 0..c.n(7, 5, 3) { let t = k as f32 / c.n(6.0, 4.0, 2.0); let a = vec3(2.05 - 0.8 * t, 0.94, 0.0); let h = 1.9 - 0.5 * t; let e = a + vec3(-0.75 - 0.35 * t, h, 0.0); c.tube(&[a, a + vec3(0.05, h * 0.5, 0.0), e], c.n(5, 4, 3), &|t| 0.055 * (1.0 - 0.6 * t), &|_, _| RAY); if c.q < 2 { c.within(Mat4::from_translation(e) * Mat4::from_rotation_z(0.9), |c| c.fin(&[[0.02, -0.1], [0.14, 0.2], [0.0, 0.5], [-0.14, 0.2], [-0.02, -0.1]].map(|[x, y]: [f32; 2]| [x, y + 0.1]), Foil::new(2, 2, 0.05), &|_, _| CREST)); } }
    })
}

const ABOVE: Vec3 = Vec3::new(0.05, 0.07, 0.11);
const BENEATH: Vec3 = Vec3::new(0.3, 0.36, 0.42);
const LIGHT: Vec3 = Vec3::new(0.25, 0.85, 0.95);
fn vast(x: f32, e: f32) -> Vec3 { let c = mix(BENEATH, ABOVE, sm(-0.7, 0.15, e)); let scar = sm(0.6, 0.72, noise(vec3(x * 0.55, e * 4.0, 8.0))); mix(c * (0.85 + 0.35 * noise(vec3(x * 0.3, e * 2.5, 2.0))), BENEATH * 0.8, 0.35 * scar * sm(-0.2, 0.3, e)) }
/// Seven metres of it, as thick as a house is high: a ridge plate on the back, cold lights down the flank, the grooves of its throat running on beneath.
pub fn vertebra() -> Model {
    metres([90.0, 260.0, 1600.0], |c| {
        let s = Shape::new(&[[-4.15, 5.0, -5.0, 5.0], [-3.95, 6.45, -6.45, 6.45], [-3.6, 7.0, -7.0, 7.0], [3.6, 6.85, -6.85, 6.85], [3.95, 6.3, -6.3, 6.3], [4.15, 5.0, -5.0, 5.0]]);
        c.hull(&s, &match c.q { 0 => { let mut v = vec![-4.1, -3.9]; v.extend(even(-3.6, 3.6, 5)); v.extend([3.9, 4.1]); v } 1 => vec![-3.95, -3.55, 0.0, 3.55, 3.95], _ => vec![-3.5, 3.5] }, &[], &[c.n(16, 9, 5)], (-4.2, 4.2), &vast);
        c.within(Mat4::from_translation(vec3(0.0, 6.8, 0.0)), |c| c.fin(&[[2.4, 0.0], [1.3, 1.1], [-1.2, 2.5], [-2.3, 2.9], [-2.2, 1.5], [-1.9, 0.0]], Foil { sink: 0.7, ..Foil::new(c.n(4, 2, 1), c.n(4, 2, 1), 0.9) }, &|u, _| mix(ABOVE, BENEATH, 0.5 * u)));
        if c.q < 2 { c.line(&s, &[[-3.5, -0.12], [3.5, -0.12]], 0.18, 4, ABOVE * 0.5); for e in [-0.72f32, -0.82, -0.91] { c.line(&s, &[[-3.5, e], [3.5, e]], 0.22, 3, BENEATH * 0.45); } }
        c.of(Mat::Glow, |c| for (x, r) in [(-1.75f32, 0.34f32), (1.75, 0.2)] { if c.q < 2 || r > 0.3 { c.mark(&s, x, -0.02, r * 1.3, r, 0.0, c.n(10, 6, 4), LIGHT); } });
        if c.q == 0 { for k in 0..9 { let x = -3.0 + 6.0 * hash(k * 3 + 5); let a = 0.4 + hash(k * 5) * 1.0; let w = if k % 2 == 0 { 1.0 } else { -1.0 }; c.dome(s.at(x, a, w), s.out(x, a, w), 7, &[(0.06, 0.1), (0.12, 0.24), (0.3, -0.05)], &[ABOVE * 0.3, rgb(0.5, 0.52, 0.5)]); } }
    })
}
/// The head: a blunt wall of a face, a mouth that goes back past the eye, an ember of an eye, and the lure. Its great fins spring from the neck.
pub fn leviathan_head() -> Model {
    metres([110.0, 320.0, 1800.0], |c| {
        let s = Shape::new(&[[-1.2, 5.0, -5.0, 5.0], [-0.6, 6.6, -6.6, 6.6], [0.0, 6.95, -6.95, 6.95], [4.0, 6.6, -6.9, 7.0], [8.0, 5.7, -6.5, 6.7], [11.5, 4.4, -5.9, 5.7], [14.0, 2.9, -5.0, 4.4], [15.4, 1.1, -3.8, 2.8], [16.0, -0.6, -2.4, 1.2]]);
        let jaw = |x: f32| -0.18 + 0.028 * (x - 9.0).max(0.0) - 0.05 * sm(8.0, 4.5, x);
        let xs = match c.q { 0 => { let mut v = vec![-1.15, -0.6]; v.extend(even(0.0, 13.2, 14)); v.extend([14.2, 14.9, 15.5, 15.85]); v } 1 => vec![-1.0, 0.0, 3.0, 6.0, 9.0, 12.0, 14.3, 15.6], _ => vec![-0.8, 0.0, 8.0, 14.0] };
        c.hull(&s, &xs, &[&jaw], &c.n([7, 9], [4, 5], [2, 3]), (-1.25, 16.05), &|x, e| if e < jaw(x) { mix(BENEATH, ABOVE, sm(-0.5, 0.0, e) * 0.7) * (0.85 + 0.3 * noise(vec3(x * 0.4, e * 3.0, 5.0))) } else { vast(x, e) });
        // The mouth, its teeth standing outside the lip.
        let path: Vec<[f32; 2]> = (0..=8).map(|k| { let x = 5.2 + 10.7 * k as f32 / 8.0; [x, jaw(x)] }).collect(); c.line(&s, &path, c.n(0.42, 0.5, 0.6), c.n(28, 12, 6), rgb(0.008, 0.01, 0.014));
        if c.q < 2 { let n = c.n(19, 9, 0); c.both(|c| for k in 0..n { let x = 7.2 + 8.2 * k as f32 / n as f32; let a = jaw(x).asin(); let (p, o) = (s.at(x, a, 1.0), s.out(x, a, 1.0)); let up = if k % 2 == 0 { -1.0 } else { 1.0 }; let l = 0.75 + 0.6 * hash(k as i32 + 9); c.spike(p + o * 0.02 - Vec3::Y * up * 0.12, p + o * 0.3 + Vec3::Y * up * l, 0.19, c.n(6, 4, 3), rgb(0.62, 0.62, 0.54)); });
            for e in [-0.66f32, -0.76, -0.85, -0.93] { c.line(&s, &[[0.0, e], [13.0, e]], 0.22, 10, BENEATH * 0.45); } c.line(&s, &[[0.0, -0.12], [4.6, -0.1]], 0.18, 5, ABOVE * 0.5); }
        let (p, o) = (s.at(10.3, 0.28, 1.0), s.out(10.3, 0.28, 1.0)); let n = c.n(16, 10, 5);
        c.both(|c| { if c.q < 2 { c.dome(p, o, n, &[(0.5, 0.2), (0.85, 0.36), (1.25, -0.25)], &[ABOVE * 0.25, ABOVE * 0.6]); } c.of(Mat::Glow, |c| c.dome(p, o, n, &[(0.0, 0.42), (0.3, 0.38), (0.62, 0.15)], &[rgb(1.0, 0.75, 0.3), rgb(0.95, 0.22, 0.04)])); if c.q == 0 { c.ribbon(&[(p + o * 0.36 - Vec3::Y * 0.5, o), (p + o * 0.42, o), (p + o * 0.36 + Vec3::Y * 0.5, o)], 0.16, rgb(0.01, 0.0, 0.0)); } });
        c.of(Mat::Glow, |c| c.both(|c| for (x, r) in [(1.2f32, 0.24f32), (3.6, 0.34), (6.0, 0.22)] { let (p, o) = (s.at(x, -0.02, 1.0), s.out(x, -0.02, 1.0)); c.dome(p, o, c.n(9, 6, 4), &[(0.0, r * 0.4), (r, -0.04)], &[LIGHT]); }));
        // The lure on its stalk, held out over the snout.
        let stalk = [vec3(10.5, 4.6, 0.0), vec3(11.6, 7.0, 0.0), vec3(13.8, 8.4, 0.0), vec3(16.2, 8.2, 0.0), vec3(17.4, 7.0, 0.0)]; c.tube(&stalk, c.n(7, 5, 3), &|t| 0.34 * (1.0 - 0.75 * t), &|_, _| ABOVE); c.of(Mat::Glow, |c| c.blob(stalk[4] - Vec3::Y * 0.5, vec3(0.55, 0.75, 0.55), c.n(7, 5, 3), c.n(10, 7, 4), &|d| mix(LIGHT, rgb(0.8, 1.0, 1.0), d.y * 0.5 + 0.3)));
        // Its fins.
        c.flipper(vec3(2.0, -3.6, 5.6), 0.55, 0.25, &[[2.6, 0.0], [2.2, 5.0], [0.4, 12.0], [-2.4, 18.0], [-4.2, 20.0], [-4.6, 18.5], [-3.6, 12.0], [-2.8, 6.0], [-2.4, 0.0]], Foil { sink: 1.0, ..Foil::new(c.n(9, 5, 2), c.n(5, 3, 1), 1.5) }, &|u, v, top| if top { mix(ABOVE, BENEATH, 0.3 * u * v) } else { mix(BENEATH, ABOVE, 0.5 * u) });
        if c.q == 0 { for k in 0..16 { let x = 1.0 + 12.0 * hash(k * 3 + 1); let a = 0.5 + hash(k * 5 + 2); let w = if k % 2 == 0 { 1.0 } else { -1.0 }; c.dome(s.at(x, a, w), s.out(x, a, w), 7, &[(0.06, 0.1), (0.12, 0.26), (0.32, -0.05)], &[ABOVE * 0.3, rgb(0.5, 0.52, 0.5)]); } }
    })
}
pub fn fluke() -> Model {
    metres([90.0, 260.0, 1600.0], |c| {
        let s = Shape::new(&[[-10.0, 0.25, -0.25, 0.3], [-6.0, 0.9, -0.9, 0.9], [0.0, 2.1, -2.1, 2.1], [0.9, 1.8, -1.8, 1.8]]);
        c.hull(&s, &c.n([-9.5, -7.5, -5.0, -2.5, 0.0, 0.8], [-9.0, -6.0, -3.0, -1.0, 0.0, 0.7], [-9.0, -6.0, -3.0, -1.0, 0.0, 0.7])[..], &[], &[c.n(7, 4, 2)], (-10.4, 1.0), &vast);
        c.flipper(vec3(-6.6, 0.0, 0.2), 0.0, 0.0, &[[2.8, 0.0], [2.0, 2.5], [0.2, 6.5], [-2.9, 11.0], [-5.2, 13.0], [-4.9, 10.5], [-4.0, 7.0], [-3.7, 4.0], [-4.0, 1.6], [-3.0, 0.0]], Foil { sink: 0.6, ..Foil::new(c.n(10, 5, 2), c.n(5, 3, 1), 1.1) }, &|u, v, top| { let t = 0.35 * u + 0.3 * noise(vec3(u * 6.0, v * 3.0, 1.0)); if top { mix(ABOVE, BENEATH, t * 0.5) } else { mix(BENEATH, ABOVE, t) } });
        c.of(Mat::Glow, |c| if c.q < 2 { c.mark(&s, -1.4, 0.0, 0.3, 0.2, 0.0, 6, LIGHT); c.mark(&s, -4.2, 0.0, 0.22, 0.15, 0.0, 6, LIGHT); });
    })
}
