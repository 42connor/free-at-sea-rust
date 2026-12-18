//! More of the sea: the great sharks, the snake of the reef, the sunfish, what glows in the deep, the otter and two more whales.
use super::clay::*;
use super::sharks::{SMALL, gills, tail, under};
use super::whales::{FLUKE, WIDE_FLUKE, sized};
use fas_core::ids::Species;
use fas_draw::{Mat, Model};
use glam::{Mat4, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const INK: Vec3 = Vec3::new(0.015, 0.016, 0.02);

pub fn make(s: Species) -> Option<Model> {
    Some(match s {
        // Grey above and white below with a hard edge between, a cone of a snout, a tail near even above and below.
        Species::GreatWhite => shark(&Shark { long: 5.2, girth: 1.2, back: rgb(0.17, 0.19, 0.22), belly: rgb(0.93, 0.93, 0.9), bars: false, blunt: 0.0, lower: 1.55, eye: INK }),
        // Blunt as a shovel in front, barred down the flanks, the upper tail long.
        Species::TigerShark => shark(&Shark { long: 4.2, girth: 1.02, back: rgb(0.22, 0.24, 0.2), belly: rgb(0.86, 0.85, 0.76), bars: true, blunt: 1.0, lower: 0.85, eye: rgb(0.3, 0.3, 0.2) }),
        Species::SeaSnake => seasnake(),
        Species::Sunfish => sunfish(),
        Species::Anglerfish => angler(),
        Species::CombJelly => combjelly(),
        Species::Otter => otter(),
        Species::PilotWhale => pilot(),
        Species::BlueWhale => blue(),
        _ => return None,
    })
}

struct Shark { long: f32, girth: f32, back: Vec3, belly: Vec3, bars: bool, blunt: f32, lower: f32, eye: Vec3 }
fn shark(k: &Shark) -> Model {
    let (g, b) = (k.girth, k.blunt);
    let rows = [[-0.425, 0.014, -0.014, 0.007], [-0.37, 0.022, -0.022, 0.012], [-0.3, 0.038, -0.037, 0.023], [-0.2, 0.062, -0.06, 0.05], [-0.06, 0.094, -0.09, 0.079], [0.1, 0.108, -0.107, 0.091], [0.24, 0.1, -0.099, 0.085], [0.33, 0.086, -0.078, 0.077], [0.4, 0.063 + 0.008 * b, -0.055, 0.065 + 0.006 * b], [0.45, 0.045 + 0.012 * b, -0.034, 0.052 + 0.016 * b], [0.478, 0.032 + 0.014 * b, -0.019, 0.039 + 0.022 * b], [0.494, 0.02 + 0.012 * b, -0.004, 0.022 + 0.024 * b], [0.5, 0.012, 0.004, 0.008 + 0.012 * b]].map(|r| [r[0], r[1] * g, r[2] * g, r[3] * g]);
    let s = Shape::new(&rows);
    let line = |x: f32| -0.12 + 0.05 * (x * 11.0).sin() - 0.25 * sm(0.36, 0.5, x);
    levels(k.long, |c| {
        let xs = match c.q { 0 => spread(-0.42, 0.494, 26), 1 => spread(-0.41, 0.485, 9), _ => vec![-0.35, -0.1, 0.15, 0.42] };
        let skin = |x: f32, e: f32| if e < line(x) { k.belly } else { let d = mix(k.back * 1.3, k.back * 0.85, sm(line(x), 0.7, e)); if k.bars && x < 0.3 && (x * 34.0).sin() > 0.35 && e < 0.75 { d * 0.45 } else { d } };
        match c.q { 0 => c.hull(&s, &xs, &[&line], &[4, 5], (-0.426, 0.501), &skin), 1 => c.hull(&s, &xs, &[&line], &[2, 3], (-0.426, 0.501), &skin), _ => c.hull(&s, &xs, &[&line], &[1, 2], (-0.426, 0.501), &skin) }
        let (r, n) = (c.n(8, 4, 1), c.n(4, 2, 1));
        // The fin that cuts the water: tall, three-cornered, its hind edge straight.
        c.upright(vec3(0.03, s.top(0.03) - 0.004, 0.0), &[[0.115, 0.0], [0.075, 0.06], [0.035, 0.12], [0.005, 0.158], [-0.018, 0.172], [-0.034, 0.165], [-0.04, 0.125], [-0.044, 0.065], [-0.058, 0.02], [-0.085, 0.0]], Foil::new(r, n, 0.026), &|_, _| k.back);
        c.flipper(s.at(0.24, -0.62, 1.0), 0.1, 0.32, &[[0.05, 0.0], [0.042, 0.06], [0.004, 0.14], [-0.048, 0.212], [-0.09, 0.252], [-0.106, 0.248], [-0.1, 0.2], [-0.086, 0.12], [-0.076, 0.05], [-0.068, 0.0]], Foil::new(r, n, 0.022), &|u, _, top| if top { k.back * 0.9 } else { mix(k.belly, k.back * 0.4, sm(0.75, 0.95, u)) });
        tail(c, vec3(-0.415, 0.0, 0.0), 1.0, k.lower, &|_, _| k.back);
        if c.q > 1 { return; }
        let f = Foil::new(c.n(3, 1, 1), c.n(2, 1, 1), 0.012);
        c.upright(vec3(-0.245, s.top(-0.245) - 0.003, 0.0), &SMALL, f, &|_, _| k.back);
        under(c, vec3(-0.225, s.bot(-0.225) + 0.003, 0.0), &SMALL, f, &|_, _| k.belly);
        c.flipper(s.at(-0.08, -1.1, 1.0), 0.1, 0.7, &[[0.03, 0.0], [0.012, 0.025], [-0.014, 0.046], [-0.034, 0.05], [-0.04, 0.02], [-0.045, 0.0]], f, &|_, _, top| if top { k.back } else { k.belly });
        gills(c, &s, 0.33, 0.017, 0.42, k.back * 0.35);
        if c.q == 0 {
            // The mouth, and teeth showing in it.
            c.line(&s, &[[0.375, -0.6], [0.41, -0.8], [0.44, -0.93], [0.465, -0.99]], 0.007, 7, rgb(0.2, 0.05, 0.05));
            for i in 0..7 { let x = 0.385 + 0.011 * i as f32; c.both(|c| { let p = s.at(x, -0.95 - 0.07 * i as f32, 1.0); c.spike(p, p - Vec3::Y * 0.008, 0.003, 3, rgb(0.96, 0.96, 0.92)); }); }
        }
        c.eyes(&s, 0.425, 0.1, 0.0085, 8, k.eye);
    })
}

/// A banded sea krait: black and pale blue in rings, a yellow lip, the tail flattened to a paddle.
fn seasnake() -> Model {
    let (blue, black, yellow) = (rgb(0.55, 0.68, 0.8), rgb(0.02, 0.022, 0.03), rgb(0.85, 0.75, 0.3));
    let s = Shape::new(&[[-0.5, 0.006, -0.006, 0.001], [-0.47, 0.019, -0.019, 0.003], [-0.4, 0.017, -0.017, 0.005], [-0.3, 0.012, -0.012, 0.009], [0.0, 0.0135, -0.0135, 0.0125], [0.4, 0.012, -0.012, 0.0115], [0.465, 0.0105, -0.01, 0.0105], [0.49, 0.008, -0.007, 0.008], [0.5, 0.003, -0.002, 0.003]]);
    levels(1.3, |c| {
        let from = c.m.verts.len(); let n = c.n(44, 14, 6);
        let xs = even(-0.495, 0.495, n);
        c.hull(&s, &xs, &[], &[c.n(4, 2, 2)], (-0.5, 0.501), &|x, e| if x > 0.47 { mix(yellow, black, sm(0.2, 0.8, e)) } else if (((x + 0.495) / 0.99 * 22.0).floor() as i32) % 2 == 0 { black } else { mix(blue, rgb(0.85, 0.85, 0.7), sm(0.0, -0.9, e)) });
        c.eyes(&s, 0.482, 0.35, 0.0032, 5, INK);
        c.snake(from, &|x| 0.035 * ((x - 0.5) * 9.0).sin() * sm(0.5, 0.25, x));
    })
}

/// A head with fins: a disc of a body cut off short behind, one tall fin above and one below, a small round mouth.
fn sunfish() -> Model {
    let (grey, pale) = (rgb(0.34, 0.37, 0.4), rgb(0.72, 0.74, 0.74));
    let s = Shape::new(&[[-0.34, 0.2, -0.2, 0.012], [-0.31, 0.262, -0.262, 0.034], [-0.16, 0.31, -0.31, 0.066], [0.03, 0.305, -0.31, 0.08], [0.2, 0.235, -0.25, 0.074], [0.31, 0.14, -0.165, 0.054], [0.37, 0.065, -0.095, 0.034], [0.395, 0.01, -0.045, 0.014]]);
    levels(1.8, |c| {
        let xs = match c.q { 0 => even(-0.335, 0.39, 12), 1 => vec![-0.32, -0.16, 0.03, 0.2, 0.34], _ => vec![-0.3, 0.0, 0.3] };
        c.hull(&s, &xs, &[], &[c.n(7, 4, 2)], (-0.345, 0.398), &|x, e| mix(pale, grey, sm(-0.7, 0.3, e)) * (0.82 + 0.3 * noise(vec3(x * 16.0, e * 3.0, 4.0))));
        let f = Foil::new(c.n(6, 3, 1), c.n(3, 2, 1), 0.03);
        let o = [[0.1, 0.0], [0.075, 0.12], [0.03, 0.27], [-0.012, 0.4], [-0.04, 0.44], [-0.066, 0.42], [-0.08, 0.28], [-0.09, 0.12], [-0.105, 0.0]];
        c.upright(vec3(-0.2, s.top(-0.2) - 0.02, 0.0), &o, f, &|_, _| grey * 0.8);
        under(c, vec3(-0.2, s.bot(-0.2) + 0.02, 0.0), &o, f, &|_, _| grey * 0.8);
        // The rudder that does for a tail: a scalloped frill down the whole cut-off end.
        let n = c.n(9, 5, 3);
        for face in [1.0f32, -1.0] { let p: Vec<Vec<Vec3>> = (0..=n).map(|k| { let t = k as f32 / n as f32; let y = -0.25 + 0.5 * t; let out = 0.05 + 0.014 * (t * PI * 5.0).cos().abs(); vec![vec3(-0.33, y, face * 0.012 * (1.0 - (2.0 * t - 1.0).abs())), vec3(-0.33 - out * (1.0 - (2.0 * t - 1.0).powi(4)), y * 1.04, 0.0)] }).collect(); c.grid(&p, false, face > 0.0, &|_, v| mix(grey, pale, v * 0.6)); }
        if c.q < 2 {
            c.flipper(s.at(0.15, 0.1, 1.0), 0.5, 0.2, &[[0.03, 0.0], [0.02, 0.05], [-0.02, 0.085], [-0.05, 0.075], [-0.05, 0.03], [-0.04, 0.0]], Foil::new(2, 1, 0.01), &|_, _, _| grey * 0.85);
            c.blob(vec3(0.396, -0.018, 0.0), vec3(0.008, 0.02, 0.012), 3, 6, &|_| rgb(0.08, 0.06, 0.06));
        }
        c.eyes(&s, 0.3, 0.32, 0.017, 8, rgb(0.5, 0.5, 0.45));
    })
}

/// A black fist of a fish, all mouth and needle teeth, holding a light out over it on a rod.
fn angler() -> Model {
    let (hide, tooth, light) = (rgb(0.035, 0.028, 0.03), rgb(0.8, 0.8, 0.7), rgb(0.45, 1.0, 0.9));
    let s = Shape::new(&[[-0.3, 0.02, -0.02, 0.012], [-0.22, 0.06, -0.07, 0.045], [-0.06, 0.2, -0.21, 0.15], [0.12, 0.26, -0.26, 0.2], [0.26, 0.25, -0.2, 0.19], [0.34, 0.22, -0.06, 0.16], [0.38, 0.17, 0.02, 0.11], [0.395, 0.11, 0.06, 0.05]]);
    levels(0.42, |c| {
        c.mat = Mat::Matte;
        let xs = match c.q { 0 => even(-0.29, 0.39, 10), 1 => vec![-0.25, -0.06, 0.12, 0.3, 0.38], _ => vec![-0.2, 0.1, 0.35] };
        c.hull(&s, &xs, &[], &[c.n(7, 4, 2)], (-0.305, 0.398), &|x, e| hide * (0.7 + 0.9 * noise(vec3(x * 30.0, e * 6.0, 1.0))));
        // The jaw, slung under and out past the snout.
        c.blob(vec3(0.24, -0.14, 0.0), vec3(0.2, 0.075, 0.17), c.n(5, 3, 2), c.n(10, 6, 4), &|d| if d.y > 0.55 { rgb(0.1, 0.02, 0.03) } else { hide * 1.3 });
        if c.q < 2 {
            let n = c.n(9, 5, 0);
            for i in 0..n { let a = (i as f32 / (n - 1) as f32 - 0.5) * 2.4; let (sn, co) = a.sin_cos(); let l = 0.07 + 0.05 * hash(i * 3);
                c.spike(vec3(0.25 + co * 0.17, -0.09, sn * 0.15), vec3(0.25 + co * 0.16, -0.09 + l, sn * 0.14), 0.009, 3, tooth);
                c.spike(vec3(0.22 + co * 0.16, 0.04 + 0.04 * (1.0 - co), sn * 0.15), vec3(0.22 + co * 0.17, 0.04 - l * 0.7, sn * 0.15), 0.008, 3, tooth); }
        }
        let f = Foil { sink: 0.0, ..Foil::new(c.n(3, 2, 1), c.n(2, 1, 1), 0.012) }; let o = [[0.03, 0.0], [-0.02, 0.07], [-0.12, 0.115], [-0.2, 0.09], [-0.19, 0.0]];
        c.within(Mat4::from_translation(vec3(-0.27, 0.0, 0.0)), |c| { c.fin(&o, f, &|_, _| hide * 1.6); c.within(Mat4::from_scale(vec3(1.0, -1.0, 1.0)), |c| c.fin(&o, f, &|_, _| hide * 1.6)); });
        if c.q < 2 { c.crest((-0.04, -0.2), 3, 1.0, &|x| s.top(x) - 0.01, &|t| 0.07 * (t * PI).sin(), 0.5, 0.004, &|_, _| hide * 1.6); c.flipper(s.at(0.05, -0.2, 1.0), 0.6, 0.3, &[[0.03, 0.0], [-0.02, 0.08], [-0.07, 0.07], [-0.05, 0.0]], Foil::new(1, 1, 0.006), &|_, _, _| hide * 1.6); }
        // The rod and its light.
        let rod = [vec3(0.27, 0.24, 0.0), vec3(0.3, 0.4, 0.0), vec3(0.4, 0.5, 0.0), vec3(0.5, 0.47, 0.0), vec3(0.53, 0.4, 0.0)];
        c.tube(&rod, 4, &|_| 0.009, &|_, _| hide * 2.0);
        c.of(Mat::Glow, |c| c.blob(vec3(0.535, 0.37, 0.0), Vec3::splat(0.04), c.n(5, 3, 2), c.n(8, 5, 4), &|_| light));
        c.eyes(&s, 0.3, 0.72, 0.014, 6, rgb(0.5, 0.7, 0.7));
    })
}

/// A comb jelly: a clear egg with eight rows of combs down it, each row a running light.
fn combjelly() -> Model {
    levels(0.16, |c| {
        c.of(Mat::Glass, |c| c.blob(Vec3::ZERO, vec3(0.34, 0.5, 0.34), c.n(8, 5, 3), c.n(16, 8, 6), &|d| rgb(0.6, 0.78, 0.9) * (0.75 + 0.25 * d.y)));
        let n = c.n(10, 5, 3); let inks = [rgb(0.3, 1.0, 0.9), rgb(0.4, 0.6, 1.0), rgb(0.9, 0.4, 1.0), rgb(0.5, 1.0, 0.5)];
        for i in 0..8 { let a = (i as f32 + 0.5) / 8.0 * TAU; let (sn, co) = a.sin_cos();
            let p: Vec<Vec3> = (0..=n).map(|k| { let u = -1.25 + 2.5 * k as f32 / n as f32; vec3(co * 0.345 * u.cos(), 0.5 * u.sin(), sn * 0.345 * u.cos()) }).collect();
            c.of(Mat::Glow, |c| c.tube(&p, 3, &|t| 0.016 * (0.4 + (t * PI).sin()), &|t, _| inks[(i + (t * 6.0) as usize) % 4])); }
        // The two lobes about its mouth, below.
        if c.q < 2 { c.of(Mat::Glass, |c| c.both(|c| c.blob(vec3(0.0, -0.46, 0.16), vec3(0.2, 0.2, 0.12), 4, 8, &|_| rgb(0.7, 0.85, 0.95)))); }
    })
}

/// A sea otter: a long brown body, a pale blunt face full of whiskers, webbed hind feet and a tail like a paddle.
fn otter() -> Model {
    let (brown, buff) = (rgb(0.1, 0.06, 0.035), rgb(0.62, 0.52, 0.4));
    let s = Shape::new(&[[-0.5, 0.008, -0.008, 0.01], [-0.4, 0.02, -0.02, 0.03], [-0.25, 0.034, -0.034, 0.048], [-0.16, 0.07, -0.07, 0.075], [0.0, 0.084, -0.086, 0.088], [0.18, 0.08, -0.08, 0.08], [0.3, 0.066, -0.062, 0.064], [0.37, 0.064, -0.052, 0.06], [0.43, 0.064, -0.046, 0.06], [0.475, 0.046, -0.036, 0.048], [0.5, 0.016, -0.016, 0.022]]);
    levels(1.25, |c| {
        c.mat = Mat::Matte;
        let xs = match c.q { 0 => { let mut v = even(-0.49, 0.3, 14); v.extend([0.37, 0.41, 0.445, 0.475, 0.492]); v } 1 => vec![-0.45, -0.25, -0.05, 0.18, 0.35, 0.45], _ => vec![-0.35, 0.0, 0.38] };
        c.hull(&s, &xs, &[], &[c.n(8, 4, 2)], (-0.502, 0.503), &|x, e| mix(brown, buff, sm(0.3, 0.42, x) * (0.65 + 0.35 * sm(0.6, -0.4, e))) * (0.85 + 0.3 * noise(vec3(x * 40.0, e * 8.0, 6.0))));
        let (r, k) = (c.n(3, 2, 1), c.n(2, 1, 1));
        c.flipper(s.at(0.22, -0.7, 1.0), 0.3, 0.9, &[[0.02, 0.0], [0.02, 0.05], [0.0, 0.085], [-0.025, 0.08], [-0.03, 0.04], [-0.028, 0.0]], Foil::new(r, k, 0.028), &|_, _, _| brown * 0.7);
        c.flipper(s.at(-0.2, -0.6, 1.0), 0.9, 0.7, &[[0.035, 0.0], [0.03, 0.07], [0.0, 0.15], [-0.05, 0.16], [-0.07, 0.11], [-0.05, 0.04], [-0.045, 0.0]], Foil::new(r, k, 0.022), &|_, _, _| brown * 0.6);
        if c.q < 2 {
            c.blob(vec3(0.5, 0.002, 0.0), vec3(0.012, 0.012, 0.016), 3, 6, &|_| INK);
            c.both(|c| c.blob(vec3(0.4, 0.062, 0.048), vec3(0.012, 0.012, 0.008), 3, 5, &|_| brown));
            if c.q == 0 { for i in 0..5 { c.both(|c| { let p = vec3(0.485, -0.012 + 0.004 * i as f32, 0.02); c.spike(p, p + vec3(-0.01, -0.03 + 0.014 * i as f32, 0.06), 0.0012, 3, rgb(0.85, 0.85, 0.8)); }); } }
        }
        c.eyes(&s, 0.455, 0.4, 0.0085, 6, rgb(0.05, 0.03, 0.02));
    })
}

/// A pilot whale: black all over, the forehead a round bulge with no beak under it, the fin low, broad and hooked.
fn pilot() -> Model {
    let (black, grey) = (rgb(0.025, 0.027, 0.032), rgb(0.2, 0.21, 0.23));
    let s = Shape::new(&[[-0.495, 0.012, -0.012, 0.005], [-0.47, 0.022, -0.021, 0.008], [-0.43, 0.031, -0.03, 0.013], [-0.36, 0.047, -0.045, 0.024], [-0.26, 0.068, -0.064, 0.046], [-0.15, 0.088, -0.084, 0.072], [-0.05, 0.102, -0.098, 0.088], [0.05, 0.108, -0.104, 0.094], [0.15, 0.106, -0.102, 0.093], [0.25, 0.1, -0.094, 0.088], [0.34, 0.097, -0.082, 0.081], [0.41, 0.094, -0.066, 0.074], [0.46, 0.084, -0.05, 0.063], [0.49, 0.058, -0.032, 0.043], [0.5, 0.02, -0.014, 0.016]]);
    levels(5.0, |c| {
        let xs = match c.q { 0 => { let mut v = even(-0.48, 0.34, 17); v.extend([0.38, 0.415, 0.445, 0.47, 0.488, 0.497]); v } 1 => vec![-0.46, -0.32, -0.15, 0.02, 0.2, 0.34, 0.43, 0.485], _ => vec![-0.4, -0.1, 0.2, 0.44] };
        // A grey saddle behind the fin, and a pale anchor on the chest.
        let skin = |x: f32, e: f32| { let saddle = sm(0.05, -0.02, x) * sm(-0.2, -0.1, x) * sm(0.35, 0.75, e); let anchor = sm(-0.8, -0.95, e) * sm(0.1, 0.25, x) * sm(0.42, 0.3, x); mix(black, grey, (saddle + anchor).min(1.0)) };
        c.hull(&s, &xs, &[], &[c.n(9, 4, 2)], (-0.498, 0.502), &skin);
        let (r, k) = (c.n(7, 3, 1), c.n(4, 2, 1));
        c.upright(vec3(0.12, s.top(0.12) - 0.004, 0.0), &[[0.11, 0.0], [0.082, 0.034], [0.035, 0.068], [-0.025, 0.088], [-0.078, 0.092], [-0.1, 0.082], [-0.09, 0.056], [-0.082, 0.024], [-0.1, 0.0]], Foil::new(r, k, 0.03), &|_, _| black);
        c.flipper(s.at(0.27, -0.75, 1.0), 0.3, 0.6, &[[0.03, 0.0], [0.03, 0.05], [0.002, 0.12], [-0.05, 0.18], [-0.1, 0.202], [-0.106, 0.184], [-0.072, 0.12], [-0.046, 0.05], [-0.036, 0.0]], Foil::new(r, k, 0.02), &|_, _, _| black);
        c.flipper(vec3(-0.475, 0.0, 0.0), 0.0, 0.0, &sized(&FLUKE, 0.85, 0.85), Foil::new(r, k, 0.022), &|_, _, _| black);
        if c.q == 0 { c.line(&s, &[[0.497, -0.45], [0.46, -0.5], [0.41, -0.42]], 0.004, 6, grey * 0.5); c.dome(s.at(0.33, 1.5707, 1.0), Vec3::Y, 8, &[(0.0, 0.001), (0.008, 0.001), (0.012, -0.002)], &[INK, black]); }
        c.eyes(&s, 0.415, -0.12, 0.007, 8, grey);
    })
}

/// A blue whale: longer than anything, slender, mottled blue-grey, with a fin far too small for it set most of the way back.
fn blue() -> Model {
    let (slate, pale) = (rgb(0.13, 0.2, 0.27), rgb(0.36, 0.45, 0.52));
    let s = Shape::new(&[[-0.49, 0.008, -0.008, 0.004], [-0.46, 0.014, -0.014, 0.007], [-0.4, 0.022, -0.022, 0.012], [-0.3, 0.036, -0.036, 0.026], [-0.18, 0.05, -0.052, 0.044], [-0.05, 0.058, -0.066, 0.056], [0.1, 0.06, -0.078, 0.062], [0.22, 0.056, -0.084, 0.064], [0.32, 0.046, -0.08, 0.06], [0.4, 0.034, -0.064, 0.05], [0.46, 0.022, -0.042, 0.036], [0.49, 0.012, -0.022, 0.02], [0.5, 0.004, -0.008, 0.007]]);
    levels(25.0, |c| {
        let xs = match c.q { 0 => spread(-0.485, 0.494, 34), 1 => spread(-0.47, 0.485, 13), _ => vec![-0.42, -0.2, 0.05, 0.3, 0.46] };
        c.hull(&s, &xs, &[], &[c.n(10, 5, 2)], (-0.492, 0.502), &|x, e| mix(slate, pale, 0.45 * sm(0.4, 0.75, noise(vec3(x * 60.0, e * 7.0, 9.0))) + 0.25 * sm(-0.3, -0.9, e)));
        let (r, k) = (c.n(8, 4, 2), c.n(4, 2, 1));
        c.flipper(s.at(0.22, -0.7, 1.0), 0.6, 0.5, &[[0.03, 0.0], [0.028, 0.03], [0.008, 0.07], [-0.025, 0.1], [-0.05, 0.108], [-0.058, 0.094], [-0.046, 0.05], [-0.04, 0.0]], Foil::new(r, k, 0.014), &|_, _, top| if top { slate } else { pale });
        c.flipper(vec3(-0.47, 0.0, 0.0), 0.0, 0.0, &sized(&WIDE_FLUKE, 0.55, 0.5), Foil::new(r, k, 0.014), &|_, _, _| slate);
        c.upright(vec3(-0.27, s.top(-0.27) - 0.002, 0.0), &[[0.022, 0.0], [0.008, 0.008], [-0.008, 0.014], [-0.02, 0.014], [-0.02, 0.006], [-0.026, 0.0]], Foil::new(c.n(3, 2, 1), k, 0.008), &|_, _| slate);
        c.eyes(&s, 0.36, -0.35, 0.004, 6, INK);
        if c.q > 1 { return; }
        // The pleats of the throat, chin to navel.
        let n = c.n(9, 4, 1);
        for i in 0..n { let a: f32 = -1.5 + 0.8 * i as f32 / n as f32; let e = a.sin(); c.line(&s, &[[0.48, e * 0.98], [0.3, e], [0.1, e], [-0.04 - 0.02 * (i % 2) as f32, e]], 0.0028, c.n(10, 5, 1), slate * 0.6); }
        c.line(&s, &[[0.5, -0.05], [0.45, -0.1], [0.4, -0.22], [0.365, -0.4]], 0.003, c.n(8, 4, 1), INK);
        // The splashguard before the blowholes.
        c.blob(vec3(0.3, s.top(0.3), 0.0), vec3(0.016, 0.005, 0.01), 4, 8, &|_| slate);
    })
}
