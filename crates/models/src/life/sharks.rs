//! The sharks, the rays, and the moray. In body lengths, nose at +0.5 (the rays in wingspans).
use super::clay::*;
use fas_core::ids::Species;
use fas_draw::Model;
use glam::{Mat4, Vec3, vec3};
use std::f32::consts::TAU;

const UPPER: [[f32; 2]; 13] = [[0.03, 0.0], [0.004, 0.035], [-0.036, 0.085], [-0.076, 0.14], [-0.106, 0.183], [-0.124, 0.205], [-0.138, 0.2], [-0.132, 0.178], [-0.12, 0.17], [-0.104, 0.12], [-0.088, 0.065], [-0.078, 0.025], [-0.08, 0.0]];
const LOWER: [[f32; 2]; 10] = [[0.03, 0.0], [0.004, 0.022], [-0.036, 0.055], [-0.078, 0.09], [-0.104, 0.11], [-0.116, 0.112], [-0.112, 0.096], [-0.096, 0.062], [-0.084, 0.028], [-0.08, 0.0]];
pub(super) const SMALL: [[f32; 2]; 6] = [[0.03, 0.0], [0.008, 0.022], [-0.014, 0.036], [-0.026, 0.032], [-0.03, 0.012], [-0.042, 0.0]];
const INK: Vec3 = Vec3::new(0.02, 0.02, 0.022);

pub fn make(s: Species) -> Option<Model> {
    Some(match s { Species::Whitetip => whitetip(), Species::Hammerhead => hammerhead(), Species::WhaleShark => whaleshark(), Species::Manta => manta(), Species::Stingray => stingray(), Species::Moray => moray(), _ => return None })
}
/// The upright tail: a long lobe above and a short one below, `up` and `down` against the whitetip's.
pub(super) fn tail(c: &mut Clay, at: Vec3, up: f32, down: f32, col: &dyn Fn(f32, f32) -> Vec3) {
    let (r, k) = (c.n(8, 3, 1), c.n(4, 2, 1)); let f = Foil { sink: 0.0, ..Foil::new(r, k, 0.018) };
    let o = |o: &[[f32; 2]], s: f32| o.iter().map(|p| [p[0] * (0.6 + 0.4 * s), p[1] * s]).collect::<Vec<_>>();
    c.within(Mat4::from_translation(at), |c| { c.fin(&o(&UPPER, up), f, &|u, _| col(u, 1.0)); c.within(Mat4::from_scale(vec3(1.0, -1.0, 1.0)), |c| c.fin(&o(&LOWER, down), f, &|u, _| col(u, -1.0))); });
}
pub(super) fn under(c: &mut Clay, p: Vec3, o: &[[f32; 2]], f: Foil, col: &dyn Fn(f32, f32) -> Vec3) { c.within(Mat4::from_translation(p) * Mat4::from_scale(vec3(1.0, -1.0, 1.0)), |c| c.fin(o, f, col)); }
pub(super) fn gills(c: &mut Clay, s: &Shape, x: f32, step: f32, h: f32, ink: Vec3) { if c.q == 0 { for n in 0..5 { let x = x - n as f32 * step; let h = h - 0.03 * n as f32; c.line(s, &[[x + 0.003, h], [x - 0.003, 0.0], [x + 0.002, -h - 0.1]], 0.0036, 4, ink); } } }

fn whitetip() -> Model {
    let (back, belly, tip) = (rgb(0.17, 0.145, 0.11), rgb(0.9, 0.9, 0.86), rgb(0.93, 0.93, 0.9));
    let s = Shape::new(&[[-0.425, 0.014, -0.014, 0.007], [-0.37, 0.022, -0.022, 0.012], [-0.3, 0.038, -0.037, 0.023], [-0.2, 0.062, -0.06, 0.05], [-0.06, 0.094, -0.09, 0.079], [0.1, 0.108, -0.107, 0.091], [0.24, 0.1, -0.099, 0.085], [0.33, 0.086, -0.078, 0.077], [0.4, 0.063, -0.055, 0.065], [0.45, 0.045, -0.034, 0.052], [0.478, 0.032, -0.019, 0.039], [0.494, 0.02, -0.004, 0.022], [0.5, 0.012, 0.004, 0.008]]);
    let line = |x: f32| -0.22 + 0.06 * (x * 14.0).sin() - 0.1 * sm(0.35, 0.5, x);
    levels(3.0, |c| {
        let xs = match c.q { 0 => spread(-0.42, 0.494, 24), 1 => spread(-0.41, 0.485, 9), _ => vec![-0.35, -0.1, 0.15, 0.42] };
        let skin = |x: f32, e: f32| if e < line(x) { belly } else { mix(back * 1.35, back * 0.9, sm(line(x), 0.7, e)) };
        match c.q { 0 => c.hull(&s, &xs, &[&line], &[4, 5], (-0.426, 0.501), &skin), 1 => c.hull(&s, &xs, &[&line], &[2, 3], (-0.426, 0.501), &skin), _ => c.hull(&s, &xs, &[&line], &[1, 2], (-0.426, 0.501), &skin) }
        let (r, k) = (c.n(8, 4, 1), c.n(4, 2, 1));
        // The fins it is named for: broad, round-ended, and white at the last of their reach.
        c.upright(vec3(0.025, s.top(0.02) - 0.004, 0.0), &[[0.12, 0.0], [0.092, 0.05], [0.06, 0.098], [0.03, 0.13], [0.0, 0.148], [-0.025, 0.153], [-0.045, 0.144], [-0.056, 0.12], [-0.058, 0.08], [-0.062, 0.04], [-0.078, 0.012], [-0.096, 0.0]], Foil::new(r, k, 0.026), &|u, _| mix(back, tip, sm(0.62, 0.82, u)));
        c.flipper(s.at(0.24, -0.62, 1.0), 0.05, 0.3, &[[0.05, 0.0], [0.045, 0.05], [0.02, 0.11], [-0.02, 0.17], [-0.06, 0.218], [-0.092, 0.244], [-0.115, 0.252], [-0.132, 0.24], [-0.134, 0.21], [-0.118, 0.16], [-0.096, 0.1], [-0.078, 0.04], [-0.068, 0.0]], Foil::new(r, k, 0.022), &|u, _, top| mix(if top { back * 0.85 } else { belly }, tip, sm(0.68, 0.84, u)));
        tail(c, vec3(-0.415, 0.0, 0.0), 1.0, 1.0, &|u, _| mix(back, tip, sm(0.72, 0.9, u)));
        if c.q > 1 { return; }
        let f = Foil::new(c.n(3, 1, 1), c.n(2, 1, 1), 0.012);
        c.upright(vec3(-0.245, s.top(-0.245) - 0.003, 0.0), &SMALL, f, &|_, _| back);
        under(c, vec3(-0.225, s.bot(-0.225) + 0.003, 0.0), &SMALL, f, &|_, _| belly);
        c.flipper(s.at(-0.08, -1.1, 1.0), 0.1, 0.7, &[[0.03, 0.0], [0.012, 0.025], [-0.014, 0.046], [-0.034, 0.05], [-0.04, 0.02], [-0.045, 0.0]], f, &|u, _, top| if u > 0.6 { tip } else if top { back } else { belly });
        gills(c, &s, 0.335, 0.016, 0.36, rgb(0.06, 0.055, 0.05));
        if c.q == 0 { c.line(&s, &[[0.385, -0.66], [0.412, -0.86], [0.428, -0.985]], 0.006, 6, rgb(0.14, 0.05, 0.05)); c.mark(&s, 0.47, -0.75, 0.006, 0.0035, 0.5, 5, INK); }
        c.eyes(&s, 0.425, 0.12, 0.0085, 8, rgb(0.45, 0.42, 0.3));
    })
}

fn hammerhead() -> Model {
    let (back, belly) = (rgb(0.2, 0.2, 0.17), rgb(0.88, 0.88, 0.84));
    let s = Shape::new(&[[-0.425, 0.012, -0.012, 0.007], [-0.37, 0.02, -0.02, 0.011], [-0.28, 0.036, -0.036, 0.022], [-0.16, 0.06, -0.058, 0.044], [0.0, 0.084, -0.08, 0.064], [0.13, 0.088, -0.084, 0.068], [0.25, 0.074, -0.074, 0.064], [0.34, 0.054, -0.053, 0.06], [0.41, 0.036, -0.032, 0.058], [0.46, 0.022, -0.016, 0.05], [0.48, 0.012, -0.008, 0.03]]);
    let line = |_: f32| -0.25;
    levels(3.0, |c| {
        let xs = match c.q { 0 => spread(-0.42, 0.47, 20), 1 => spread(-0.41, 0.46, 8), _ => vec![-0.35, -0.1, 0.15, 0.4] };
        let skin = |x: f32, e: f32| if e < line(x) { belly } else { mix(back * 1.3, back * 0.85, sm(-0.25, 0.7, e)) };
        match c.q { 0 => c.hull(&s, &xs, &[&line], &[4, 5], (-0.426, 0.482), &skin), 1 => c.hull(&s, &xs, &[&line], &[2, 3], (-0.426, 0.482), &skin), _ => c.hull(&s, &xs, &[&line], &[1, 1], (-0.426, 0.482), &skin) }
        let (r, k) = (c.n(8, 4, 1), c.n(4, 2, 1));
        // The hammer: a broad bar with a scalloped front, swept a little back, an eye at each end.
        let n = c.n(7, 3, 1); let m = c.n(10, 6, 4);
        let front = [[0.0, 0.487], [0.3, 0.499], [0.42, 0.49], [0.6, 0.497], [0.85, 0.478], [1.0, 0.458]]; let rear = [[0.0, 0.36], [0.3, 0.4], [0.6, 0.412], [0.85, 0.402], [1.0, 0.405]];
        let rows: Vec<Vec<Vec3>> = (0..=n + 1).map(|i| { let t = (i as f32 / n as f32).min(1.0); let end = i > n; let (f, b) = (curve(&front, t), curve(&rear, t)); let (mx, hx) = ((f + b) * 0.5, (f - b) * 0.5); let h = 0.021 - 0.005 * t + 0.004 * sm(0.8, 1.0, t);
            (0..m).map(|j| { let (sn, cs) = (j as f32 / m as f32 * TAU).sin_cos(); if end { vec3(mx, 0.003, 0.152) } else { vec3(mx + cs * hx, 0.003 + sn.abs().powf(0.8).copysign(sn) * h * (1.0 - 0.35 * cs), 0.148 * t) } }).collect() }).collect();
        c.both(|c| c.grid(&rows, true, false, &|_, k| if (k / m as f32) > 0.52 && (k / m as f32) < 0.98 { belly } else { back }));
        c.both(|c| if c.q < 2 { let p = vec3(0.437, 0.003, 0.149); c.dome(p, Vec3::Z, c.n(7, 4, 3), &[(0.0, 0.009), (0.006, 0.007), (0.011, 0.0)], &[INK, rgb(0.6, 0.55, 0.35)]); });
        // The great sickle of a first dorsal.
        c.upright(vec3(0.1, s.top(0.1) - 0.004, 0.0), &[[0.08, 0.0], [0.055, 0.055], [0.02, 0.11], [-0.025, 0.16], [-0.06, 0.18], [-0.066, 0.168], [-0.055, 0.12], [-0.05, 0.06], [-0.058, 0.02], [-0.075, 0.0]], Foil::new(r, k, 0.022), &|_, _| back);
        c.flipper(s.at(0.24, -0.6, 1.0), 0.1, 0.4, &[[0.04, 0.0], [0.03, 0.05], [0.0, 0.1], [-0.045, 0.145], [-0.06, 0.145], [-0.058, 0.1], [-0.05, 0.04], [-0.045, 0.0]], Foil::new(r, k, 0.018), &|u, _, top| if top || u > 0.9 { back } else { belly });
        tail(c, vec3(-0.415, 0.0, 0.0), 1.1, 0.85, &|_, _| back);
        if c.q > 1 { return; }
        let f = Foil::new(c.n(3, 1, 1), c.n(2, 1, 1), 0.012);
        c.upright(vec3(-0.23, s.top(-0.23) - 0.003, 0.0), &SMALL, f, &|_, _| back); under(c, vec3(-0.22, s.bot(-0.22) + 0.003, 0.0), &SMALL, f, &|_, _| back);
        c.flipper(s.at(-0.08, -1.1, 1.0), 0.1, 0.7, &SMALL, f, &|_, _, top| if top { back } else { belly });
        gills(c, &s, 0.325, 0.014, 0.4, rgb(0.07, 0.07, 0.06));
        if c.q == 0 { c.line(&s, &[[0.385, -0.75], [0.405, -0.9], [0.412, -0.985]], 0.005, 5, rgb(0.14, 0.05, 0.05)); }
    })
}

fn whaleshark() -> Model {
    let (back, belly, spot) = (rgb(0.05, 0.085, 0.12), rgb(0.86, 0.87, 0.85), rgb(0.72, 0.78, 0.78));
    // A broad flat head with the mouth right across the front of it.
    let s = Shape::new(&[[-0.43, 0.014, -0.014, 0.008], [-0.37, 0.026, -0.024, 0.02], [-0.28, 0.046, -0.04, 0.034], [-0.15, 0.074, -0.066, 0.06], [0.0, 0.094, -0.086, 0.082], [0.14, 0.096, -0.09, 0.094], [0.27, 0.082, -0.08, 0.1], [0.37, 0.064, -0.064, 0.101], [0.44, 0.05, -0.05, 0.098], [0.48, 0.038, -0.036, 0.09], [0.496, 0.026, -0.024, 0.08], [0.5, 0.014, -0.014, 0.07]]).square(0.88);
    let line = |x: f32| -0.42 + 0.05 * (x * 9.0).sin();
    levels(9.0, |c| {
        let xs = match c.q { 0 => spread(-0.425, 0.499, 28), 1 => spread(-0.415, 0.498, 11), _ => vec![-0.36, -0.12, 0.15, 0.38, 0.49] };
        // Pale bars down the flanks between the rows of spots.
        let skin = |x: f32, e: f32| if e < line(x) { belly } else { back * (0.9 + 0.6 * sm(0.6, -0.3, e)) };
        match c.q { 0 => c.hull(&s, &xs, &[&line], &[4, 7], (-0.431, 0.5), &skin), 1 => c.hull(&s, &xs, &[&line], &[2, 4], (-0.431, 0.5), &skin), _ => c.hull(&s, &xs, &[&line], &[1, 2], (-0.431, 0.5), &skin) }
        let (r, k) = (c.n(8, 4, 1), c.n(4, 2, 1));
        if c.q < 2 {
            let step = c.n(0.052, 0.104, 0.2);
            let mut x = -0.36; let mut i = 0;
            while x < 0.35 {
                // A bar, then a row of spots, all the way back.
                if c.q == 0 { c.line(&s, &[[x, 0.96], [x + 0.004, 0.4], [x, -0.1]], 0.0055, 7, spot * 0.8); }
                for j in 0..c.n(5, 3, 1) { let e = 0.9 - j as f32 * c.n(0.27, 0.4, 0.5); let r = 0.0062 + 0.002 * hash(i * 9 + j); c.mark(&s, x + step * 0.5 + 0.008 * (hash(i * 5 + j) - 0.5), e, r, r, 0.0, c.n(6, 4, 4), spot); }
                x += step; i += 1;
            }
            // On the head they are small and many.
            if c.q == 0 { for i in 0..30 { let x = 0.35 + 0.13 * hash(i * 3 + 400); let e = 0.95 - 1.1 * ((i as f32 * 0.618) % 1.0); c.mark(&s, x, e, 0.0035, 0.0035, 0.0, 4, spot); } }
            // Three ridges along each flank.
            if c.q == 0 { for e in [0.82f32, 0.5, 0.15] { let p: Vec<(Vec3, Vec3)> = (0..=12).map(|i| { let x = 0.24 - 0.56 * i as f32 / 12.0; let a = e.asin() * (1.0 - 0.3 * i as f32 / 12.0); (s.at(x, a, 1.0), s.out(x, a, 1.0)) }).collect(); c.both(|c| c.ribbon(&p, 0.006, back * 1.9)); } }
            c.both(|c| { let p: Vec<(Vec3, Vec3)> = (0..=6).map(|i| { let z = 0.074 * i as f32 / 6.0; (vec3(0.5005 - 0.012 * (z / 0.074f32).powi(3), 0.002, z), Vec3::X) }).collect(); c.ribbon(&p, 0.012, INK); });
        }
        c.upright(vec3(-0.06, s.top(-0.06) - 0.004, 0.0), &[[0.07, 0.0], [0.04, 0.045], [0.005, 0.08], [-0.03, 0.098], [-0.045, 0.09], [-0.045, 0.05], [-0.06, 0.0]], Foil::new(r, k, 0.024), &|u, v| if c_spot(u, v) { spot } else { back });
        c.flipper(s.at(0.25, -0.6, 1.0), 0.25, 0.35, &[[0.055, 0.0], [0.045, 0.06], [0.01, 0.12], [-0.04, 0.17], [-0.075, 0.185], [-0.085, 0.165], [-0.075, 0.09], [-0.06, 0.0]], Foil::new(r, k, 0.024), &|u, v, top| if !top { belly } else if c_spot(u, v) { spot } else { back });
        tail(c, vec3(-0.42, 0.0, 0.0), 1.05, 1.1, &|_, _| back);
        if c.q > 1 { return; }
        let f = Foil::new(c.n(3, 1, 1), c.n(2, 1, 1), 0.012);
        c.upright(vec3(-0.25, s.top(-0.25) - 0.003, 0.0), &SMALL, f, &|_, _| back); under(c, vec3(-0.25, s.bot(-0.25) + 0.003, 0.0), &SMALL, f, &|_, _| belly);
        c.flipper(s.at(-0.14, -1.0, 1.0), 0.1, 0.7, &SMALL, f, &|_, _, top| if top { back } else { belly });
        gills(c, &s, 0.335, 0.021, 0.5, rgb(0.02, 0.035, 0.05));
        c.eyes(&s, 0.46, -0.05, 0.0055, 7, rgb(0.3, 0.3, 0.3));
    })
}
fn c_spot(u: f32, v: f32) -> bool { ((u * 8.0) as i32 + (v * 4.0) as i32) % 2 == 0 && v > 0.15 && u < 0.92 }

fn manta() -> Model {
    let (black, white, patch, edge) = (rgb(0.018, 0.021, 0.028), rgb(0.9, 0.9, 0.89), rgb(0.72, 0.75, 0.78), rgb(0.2, 0.21, 0.24));
    let lead = |u: f32| 0.22 - 0.05 * u - 0.28 * u.powf(2.4);
    let deep = |u: f32| 0.42 * (1.0 - u).max(0.0).powf(0.9) + 0.015 * (1.0 - u).max(0.0).sqrt();
    let s = Shape::new(&[[-0.26, 0.011, -0.018, 0.018], [-0.2, 0.035, -0.045, 0.05], [-0.12, 0.06, -0.066, 0.1], [-0.02, 0.07, -0.072, 0.132], [0.08, 0.066, -0.064, 0.134], [0.17, 0.052, -0.048, 0.12], [0.23, 0.038, -0.037, 0.106], [0.262, 0.028, -0.03, 0.09], [0.274, 0.012, -0.016, 0.07]]);
    // Black above with a pale shoulder each side, the two making a black T between them.
    let shoulder = |u: f32, v: f32| if u > 0.12 && u < 0.5 - 0.6 * v + 0.1 && v > 0.14 && v < 0.42 { patch } else { black };
    levels(6.5, |c| {
        let (n, m) = (c.n(14, 7, 3), c.n(8, 4, 2));
        for top in [true, false] {
            let p: Vec<Vec<Vec3>> = (0..=n).map(|i| { let u = i as f32 / n as f32; (0..=m).map(|j| { let v = j as f32 / m as f32; let t = (0.062 * (1.0 - u).powf(1.5) + 0.004 * (1.0 - u).sqrt()) * (v * 3.14159).sin().max(0.0).powf(0.7); vec3(lead(u) - deep(u) * v, if top { t } else { -0.55 * t } - 0.045 * u * u, 0.5 * u) }).collect() }).collect();
            c.both(|c| c.grid(&p, false, !top, &|i, j| { let (u, v) = (i / n as f32, j / m as f32); if top { shoulder(u, v) } else { mix(white, edge, sm(0.8, 0.95, v).max(sm(0.72, 0.95, u))) } }));
        }
        let xs = match c.q { 0 => spread(-0.25, 0.27, 12), 1 => spread(-0.24, 0.265, 6), _ => vec![-0.18, 0.0, 0.25] };
        c.hull(&s, &xs, &[&|_| 0.0], &c.n([3, 4], [1, 2], [1, 1]), (-0.262, 0.275), &|x, e| if e < 0.0 { white } else { let z = s.wide(x) * (1.0 - e * e).max(0.0).sqrt(); let u = z / 0.5; shoulder(u, (lead(u) - x) / deep(u)) });
        // The head fins, rolled into horns, and the wide mouth between them.
        c.both(|c| c.tube(&[vec3(0.215, -0.006, 0.094), vec3(0.265, -0.011, 0.1), vec3(0.315, -0.02, 0.094), vec3(0.355, -0.032, 0.08)], c.n(7, 5, 3), &|t| 0.019 * (1.0 - 0.72 * t), &|_, a| if a > 0.5 { white } else { black }));
        let t = c.n(8, 4, 2); let whip: Vec<Vec3> = (0..=t).map(|i| { let k = i as f32 / t as f32; vec3(-0.24 - 0.32 * k, -0.004 - 0.02 * k * k, 0.0) }).collect(); c.tube(&whip, c.n(5, 4, 3), &|t| 0.009 * (1.0 - 0.85 * t), &|_, _| black);
        c.upright(vec3(-0.215, s.top(-0.215) - 0.004, 0.0), &[[0.03, 0.0], [0.0, 0.026], [-0.018, 0.036], [-0.026, 0.02], [-0.034, 0.0]], Foil::new(c.n(3, 1, 1), c.n(2, 1, 1), 0.012), &|_, _| black);
        if c.q == 0 {
            c.both(|c| { let p: Vec<(Vec3, Vec3)> = (0..=5).map(|i| (vec3(0.2745 - 0.004 * (i as f32 / 5.0).powi(2), -0.002, 0.068 * i as f32 / 5.0), Vec3::X)).collect(); c.ribbon(&p, 0.022, INK); });
            for i in 0..5 { c.line(&s, &[[0.14 - 0.032 * i as f32, -0.82], [0.125 - 0.032 * i as f32, -0.93]], 0.006, 3, edge); }
            for (x, a, d, r) in [(-0.02, -1.25, 1.0, 1.0), (-0.06, -1.4, 1.0, 0.7), (-0.1, -1.2, -1.0, 0.9), (0.0, -1.45, -1.0, 0.6), (-0.12, -1.45, 1.0, 0.8)] { c.mark1(&s, x, a, d, 0.013 * r, 0.009 * r, 0.0, 6, edge); }
        }
        c.eyes(&s, 0.205, 0.0, 0.011, 8, edge);
    })
}

/// Lying on the sand: y = 0 is its belly.
fn stingray() -> Model {
    let (sand, pale) = (rgb(0.34, 0.27, 0.18), rgb(0.86, 0.84, 0.78));
    levels(1.2, |c| {
        let n = c.n(28, 14, 8); let rings: &[(f32, f32)] = c.n::<&[(f32, f32)]>(&[(0.0, 0.085), (0.16, 0.082), (0.34, 0.062), (0.56, 0.037), (0.8, 0.017), (1.0, 0.005)], &[(0.0, 0.085), (0.34, 0.062), (0.7, 0.026), (1.0, 0.005)], &[(0.0, 0.08), (1.0, 0.005)]);
        // Broader than long, its front a blunt point, its wings rounded.
        let edge = |k: f32| { let a = k / n as f32 * TAU; let (s, co) = a.sin_cos(); let (rx, rz) = (if co > 0.0 { 0.4 } else { 0.42 }, 0.5); let diamond = 1.0 / (co.abs() / rx + s.abs() / rz); let oval = 1.0 / ((co / rx).powi(2) + (s / rz).powi(2)).sqrt(); let r = diamond * 0.6 + oval * 0.4; (r * co + 0.06, r * s) };
        let ring = |r: f32, y: f32| (0..n).map(|k| { let (x, z) = edge(k as f32); vec3(0.06 + (x - 0.06) * r, y, z * r) }).collect::<Vec<_>>();
        let top: Vec<Vec<Vec3>> = rings.iter().map(|(r, y)| ring(*r, *y)).collect();
        c.grid(&top, true, false, &|r, k| { let t = r / (rings.len() - 1) as f32; let (x, z) = edge(k); let p = vec3(x * t * 16.0, 3.0, z * t * 16.0); mix(sand, sand * 0.5, sm(0.5, 0.72, noise(p))) * (1.0 - 0.35 * sm(0.9, 1.0, t)) });
        let low = vec![ring(1.0, 0.005), ring(0.6, 0.0), vec![vec3(0.06, 0.0, 0.0); n]]; c.grid(&low, true, false, &|_, _| pale);
        // The whip, with its barb, longer than the rest of it.
        let t = c.n(10, 5, 2); let whip: Vec<Vec3> = (0..=t).map(|i| { let k = i as f32 / t as f32; vec3(-0.3 - 0.95 * k, 0.03 - 0.02 * k, 0.05 * (k * 4.0).sin() * k) }).collect(); c.tube(&whip, c.n(6, 4, 3), &|t| 0.026 * (1.0 - t).powf(1.3) + 0.003, &|_, _| sand * 0.6);
        if c.q > 1 { return; }
        c.spike(vec3(-0.55, 0.035, 0.0), vec3(-0.7, 0.06, 0.0), 0.007, 3, rgb(0.7, 0.66, 0.5));
        c.both(|c| { let k = c.n(6, 4, 3); c.blob(vec3(0.2, 0.072, 0.062), vec3(0.036, 0.026, 0.024), k - 2, k, &|_| sand * 0.7); c.dome(vec3(0.21, 0.085, 0.08), vec3(0.2, 0.6, 0.75).normalize(), k, &[(0.0, 0.004), (0.007, 0.003), (0.013, -0.003)], &[INK, rgb(0.7, 0.55, 0.25)]); c.dome(vec3(0.155, 0.082, 0.066), Vec3::Y, k, &[(0.0, 0.002), (0.013, 0.0)], &[INK]); });
    })
}

/// Lying along y = 0, its body in slow bends, its mouth open as it breathes.
fn moray() -> Model {
    let (cream, brown) = (rgb(0.78, 0.66, 0.32), rgb(0.09, 0.055, 0.03));
    let s = Shape::new(&[[-0.5, 0.034, 0.024, 0.003], [-0.44, 0.048, 0.012, 0.011], [-0.25, 0.066, 0.002, 0.021], [0.0, 0.078, 0.0, 0.027], [0.2, 0.084, 0.0, 0.029], [0.32, 0.092, 0.004, 0.031], [0.39, 0.094, 0.018, 0.028], [0.44, 0.076, 0.03, 0.02], [0.485, 0.058, 0.04, 0.012], [0.5, 0.05, 0.044, 0.006]]);
    levels(1.5, |c| {
        let from = c.m.verts.len(); let xs = match c.q { 0 => even(-0.485, 0.49, 34), 1 => even(-0.47, 0.48, 12), _ => vec![-0.4, -0.2, 0.0, 0.2, 0.42] };
        let blotch = |x: f32, e: f32| mix(cream, brown, sm(0.4, 0.5, noise(vec3(x * 34.0, e * 2.6, 7.0))) * 0.95);
        c.hull(&s, &xs, &[], &[c.n(6, 3, 2)], (-0.5, 0.501), &blotch);
        c.crest((0.3, -0.5), c.n(26, 10, 4), 1.0, &|x| s.top(x) - 0.002, &|t| 0.024 * sm(0.0, 0.12, t) * (1.0 - 0.4 * t), 0.2, 0.006, &|t, v| mix(blotch(0.3 - 0.8 * t, 0.9), cream, if v > 0.8 { 0.6 } else { 0.0 }));
        if c.q < 2 {
            c.tube(&[vec3(0.36, 0.022, 0.0), vec3(0.42, 0.016, 0.0), vec3(0.48, 0.014, 0.0)], c.n(6, 4, 3), &|t| 0.017 * (1.0 - 0.6 * t), &|t, a| if !(0.2..0.8).contains(&a) { rgb(0.5, 0.12, 0.1) } else { blotch(0.3 + t * 0.2, -0.5) });
            if c.q == 0 { for i in 0..6 { let x = 0.485 - 0.013 * i as f32; c.both(|c| { c.spike(vec3(x, s.bot(x) + 0.004, 0.007), vec3(x, s.bot(x) - 0.008, 0.007), 0.0018, 3, rgb(0.95, 0.95, 0.88)); }); } }
            c.mark(&s, 0.325, -0.1, 0.01, 0.014, 0.0, 6, INK); c.eyes(&s, 0.44, 0.55, 0.0075, 7, rgb(0.9, 0.85, 0.6));
            c.both(|c| c.spike(vec3(0.49, 0.056, 0.005), vec3(0.508, 0.063, 0.008), 0.0025, 4, cream));
        }
        // The bends it lies in.
        c.snake(from, &|x| 0.055 * ((x - 0.3) * 8.5).sin() * sm(0.36, 0.05, x));
    })
}
