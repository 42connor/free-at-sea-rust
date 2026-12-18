//! What has no bones, and what sits on the bottom: jellies, squid, octopuses, clam, cucumber, star, urchin; and the two
//! odd fish that stand upright. Jellies hang about the origin, their bells up; bottom dwellers stand on y = 0.
use super::clay::*;
use fas_core::ids::Species;
use fas_draw::{Mat, Model};
use glam::{Mat4, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const INK: Vec3 = Vec3::new(0.012, 0.012, 0.014);

pub fn make(s: Species) -> Option<Model> {
    Some(match s {
        Species::MoonJelly => moonjelly(), Species::Stinger => stinger(), Species::LionsMane => lionsmane(), Species::Squid => squid(0.45, rgb(0.82, 0.68, 0.6), rgb(0.42, 0.14, 0.09), false),
        // The giant of the deep: red, with lights down its mantle and along its arms.
        Species::GiantSquid => squid(9.0, rgb(0.7, 0.2, 0.14), rgb(0.32, 0.04, 0.04), true),
        Species::Octopus => octopus(0.95, rgb(0.4, 0.16, 0.09), rgb(0.2, 0.06, 0.04), rgb(0.78, 0.62, 0.42), 0.0), Species::CurledOctopus => octopus(0.5, rgb(0.85, 0.26, 0.07), rgb(0.5, 0.12, 0.04), rgb(0.95, 0.72, 0.5), 1.0),
        Species::Clam => clam(), Species::Cucumber => cucumber(), Species::Seastar => seastar(), Species::Urchin => urchin(), Species::GardenEel => gardeneel(), Species::Seahorse => seahorse(), _ => return None,
    })
}

/// A bell about the origin, open below: `line` is (radius, y) from the crown to the rim, then in again under it. Seen through.
fn bell(c: &mut Clay, line: &[(f32, f32)], sides: usize, lobes: usize, deep: f32, col: &dyn Fn(f32, f32) -> Vec3) {
    let n = line.len(); let rim = line.iter().enumerate().max_by(|a, b| a.1.0.total_cmp(&b.1.0)).map_or(0, |m| m.0) as f32;
    let p: Vec<Vec<Vec3>> = line.iter().enumerate().map(|(i, (r, y))| (0..sides).map(|k| { let (s, co) = (k as f32 / sides as f32 * TAU).sin_cos(); let scallop = if lobes > 0 { let near = (1.0 - (i as f32 - rim).abs() * 0.5).max(0.0); deep * near * (0.5 + 0.5 * (k as f32 / sides as f32 * TAU * lobes as f32).cos()) } else { 0.0 }; vec3(r * co * (1.0 + scallop), y - scallop * 0.5, r * s * (1.0 + scallop)) }).collect()).collect();
    c.of(Mat::Glass, |c| c.grid(&p, true, false, &|r, k| col(r / (n - 1) as f32, k / sides as f32)));
}
/// A frilled arm or a thin tentacle hanging from `a`, wandering, `long` down. Swayed by the swell the more the lower.
#[allow(clippy::too_many_arguments)]
fn trail(c: &mut Clay, a: Vec3, out: Vec3, long: f32, r: f32, parts: usize, sides: usize, seed: i32, sway: f32, ink: Vec3) {
    let w = hash(seed) * TAU; let path: Vec<Vec3> = (0..=parts).map(|k| { let t = k as f32 / parts as f32; let drift = long * 0.05 * (t * 5.0 + w).sin() * t.min(0.6); a + out * (long * 0.1 * (t * PI * 0.7).sin()) + vec3(drift, -long * t, long * 0.05 * (t * 4.1 + w * 1.7).sin() * t.min(0.6)) }).collect();
    let old = c.sway; c.sway = Some((a.y, a.y - long, sway)); c.of(Mat::Weed, |c| c.tube(&path, sides, &|t| r * (1.0 - 0.8 * t), &|t, _| ink * (1.0 - 0.15 * t))); c.sway = old;
}
fn frill(c: &mut Clay, a: Vec3, long: f32, wide: f32, parts: usize, seed: i32, sway: f32, ink: &dyn Fn(f32) -> Vec3) {
    let w = hash(seed) * TAU; let old = c.sway; c.sway = Some((a.y, a.y - long, sway));
    for side in [false, true] { let p: Vec<Vec<Vec3>> = (0..=parts).map(|k| { let t = k as f32 / parts as f32; let (s, co) = (w + t * 2.6).sin_cos(); let mid = a + vec3(long * 0.06 * (t * 5.0 + w).sin() * t, -long * t, long * 0.06 * (t * 4.0 + w * 2.0).cos() * t); let h = wide * (1.0 - 0.75 * t) * if k % 2 == 0 { 1.1 } else { 0.8 }; let z = vec3(-s, 0.0, co) * wide * if k % 2 == 0 { 0.3 } else { -0.3 }; vec![mid + vec3(co, 0.0, s) * h + z, mid, mid - vec3(co, 0.0, s) * h + z] }).collect(); c.of(Mat::Weed, |c| c.grid(&p, false, side, &|r, k| ink(r / parts as f32) * if (0.6..1.4).contains(&k) { 0.8 } else { 1.0 })); }
    c.sway = old;
}

fn moonjelly() -> Model {
    let (milk, pink) = (rgb(0.66, 0.76, 0.86), rgb(0.85, 0.42, 0.66));
    levels(0.35, |c| {
        let sides = c.n(24, 12, 6);
        let line: &[(f32, f32)] = match c.q { 0 => &[(0.0, 0.17), (0.15, 0.16), (0.29, 0.12), (0.41, 0.055), (0.48, -0.015), (0.5, -0.06), (0.46, -0.05), (0.34, 0.02), (0.18, 0.06), (0.0, 0.07)], 1 => &[(0.0, 0.17), (0.28, 0.125), (0.47, -0.01), (0.5, -0.06), (0.3, 0.03), (0.0, 0.07)], _ => &[(0.0, 0.17), (0.5, -0.05), (0.0, 0.05)] };
        bell(c, line, sides, 0, 0.0, &|t, _| milk * (0.8 + 0.25 * (t * 5.0).sin().abs()));
        // The four rings it is known by.
        if c.q < 2 { for i in 0..4 { let a = i as f32 / 4.0 * TAU + 0.4; let m = vec3(a.cos() * 0.145, 0.095, a.sin() * 0.145); let n = c.n(9, 5, 4); let p: Vec<Vec3> = (0..=n).map(|k| { let b = a + PI + 0.75 + (TAU - 1.5) * k as f32 / n as f32; m + vec3(b.cos() * 0.082, 0.0, b.sin() * 0.082) }).collect(); c.tube(&p, c.n(5, 3, 3), &|_| 0.017, &|_, _| pink); } }
        for i in 0..c.n(4, 4, 2) { let a = i as f32 * TAU / 4.0 + 0.4; frill(c, vec3(a.cos() * 0.05, 0.06, a.sin() * 0.05), c.n(0.62, 0.6, 0.5), 0.05, c.n(8, 4, 2), i * 3, 0.1, &|_| mix(milk, pink, 0.25)); }
        // The short fringe.
        if c.q == 0 { for i in 0..36 { let a = i as f32 / 36.0 * TAU; let (s, co) = a.sin_cos(); c.of(Mat::Weed, |c| c.spike(vec3(co * 0.49, -0.055, s * 0.49), vec3(co * 0.5, -0.15 - 0.04 * hash(i), s * 0.5), 0.004, 3, milk)); } }
    })
}
/// The mauve stinger: small, warted, violet, with eight long threads.
fn stinger() -> Model {
    let (mauve, deep) = (rgb(0.72, 0.28, 0.62), rgb(0.42, 0.09, 0.4));
    levels(0.12, |c| {
        let sides = c.n(16, 10, 6);
        let line: &[(f32, f32)] = match c.q { 0 => &[(0.0, 0.36), (0.2, 0.33), (0.37, 0.22), (0.47, 0.06), (0.5, -0.1), (0.45, -0.1), (0.38, 0.05), (0.2, 0.18), (0.0, 0.21)], 1 => &[(0.0, 0.36), (0.35, 0.24), (0.5, -0.1), (0.36, 0.05), (0.0, 0.2)], _ => &[(0.0, 0.36), (0.5, -0.06), (0.0, 0.15)] };
        bell(c, line, sides, 8, 0.12, &|t, k| if t < 0.5 && ((t * 16.0) as i32 + (k * 16.0) as i32) % 2 == 0 { deep } else { mauve });
        if c.q == 0 { for i in 0..22 { let a = i as f32 * 2.4; let t = 0.15 + 0.75 * (i as f32 / 22.0).sqrt(); let (r, y) = (0.49 * (t * 1.5).sin(), 0.36 - 0.36 * t * t); let p = vec3(a.cos() * r, y, a.sin() * r); c.dome(p, vec3(p.x, 0.3, p.z).normalize(), 4, &[(0.0, 0.02), (0.026, 0.0)], &[rgb(0.95, 0.5, 0.7)]); } }
        for i in 0..c.n(4, 4, 1) { let a = i as f32 * TAU / 4.0; frill(c, vec3(a.cos() * 0.07, 0.15, a.sin() * 0.07), 1.35, 0.08, c.n(8, 4, 2), i * 5 + 1, 0.05, &|t| mix(mauve, rgb(0.95, 0.62, 0.75), t)); }
        for i in 0..c.n(8, 8, 0) { let a = (i as f32 + 0.5) / 8.0 * TAU; let o = vec3(a.cos(), 0.0, a.sin()); trail(c, o * 0.47 - Vec3::Y * 0.05, o, 3.2 + hash(i), 0.014, c.n(10, 5, 2), 3, i + 20, 0.12, deep); }
    })
}
/// The lion's mane: a rust-red plate of eight lobes as wide as a man is tall, over a mass of threads many metres long.
fn lionsmane() -> Model {
    let (rust, gold) = (rgb(0.5, 0.1, 0.03), rgb(0.85, 0.42, 0.12));
    levels(1.7, |c| {
        let sides = c.n(32, 16, 8);
        let line: &[(f32, f32)] = match c.q { 0 => &[(0.0, 0.16), (0.14, 0.155), (0.27, 0.125), (0.38, 0.07), (0.45, 0.0), (0.47, -0.05), (0.42, -0.045), (0.3, 0.02), (0.15, 0.05), (0.0, 0.06)], 1 => &[(0.0, 0.16), (0.26, 0.13), (0.43, 0.02), (0.47, -0.05), (0.28, 0.02), (0.0, 0.06)], _ => &[(0.0, 0.16), (0.47, -0.04), (0.0, 0.05)] };
        bell(c, line, sides, 8, 0.16, &|t, k| { let rib = 0.5 + 0.5 * (k * TAU * 16.0).cos(); mix(mix(rust, gold, sm(0.2, 0.5, t)), rust * 0.6, 0.45 * rib * sm(0.1, 0.3, t)) });
        // The folded mouth under the middle, and the mane: bundles from under each lobe.
        for i in 0..c.n(7, 4, 2) { let a = i as f32 * 0.9; let r = 0.1 * ((i % 3) as f32 / 2.0); frill(c, vec3(a.cos() * r, 0.04, a.sin() * r), 0.85 + 0.4 * hash(i), 0.13, c.n(9, 5, 3), i * 7 + 2, 0.5, &|t| mix(rgb(0.8, 0.45, 0.26), rgb(0.9, 0.7, 0.5), t)); }
        let per = c.n(8, 3, 1);
        for lobe in 0..8 { for i in 0..per { let a = (lobe as f32 + 0.15 + 0.7 * (i as f32 + 0.5) / per as f32) / 8.0 * TAU; let o = vec3(a.cos(), 0.0, a.sin()); let n = lobe * 17 + i; let r = 0.28 + 0.12 * hash(n + 5); trail(c, o * r, o, 2.0 + 2.2 * hash(n), c.n(0.0055, 0.01, 0.022), c.n(8, 5, 2), 3, n + 60, 0.9, mix(rust, gold, 0.2 + 0.6 * hash(n + 9))); } }
    })
}

/// A reef squid under way: it goes fins first, its arms trailing.
fn squid(long: f32, pale: Vec3, brown: Vec3, glow: bool) -> Model {
    let s = Shape::new(&[[-0.14, 0.04, -0.04, 0.042], [-0.07, 0.048, -0.048, 0.055], [-0.035, 0.044, -0.044, 0.046], [-0.02, 0.062, -0.062, 0.064], [0.08, 0.076, -0.076, 0.078], [0.22, 0.07, -0.07, 0.072], [0.36, 0.046, -0.046, 0.047], [0.46, 0.018, -0.018, 0.018], [0.5, 0.003, -0.003, 0.004]]);
    levels(long, |c| {
        let xs = match c.q { 0 => vec![-0.135, -0.1, -0.06, -0.035, -0.018, 0.03, 0.1, 0.18, 0.26, 0.34, 0.42, 0.47], 1 => vec![-0.12, -0.05, -0.02, 0.1, 0.26, 0.42], _ => vec![-0.08, 0.1, 0.35] };
        let skin = |x: f32, e: f32| mix(pale, brown, 0.25 + 0.75 * sm(0.48, 0.62, noise(vec3(x * 55.0, e * 5.0, 2.0))) * sm(-0.6, 0.4, e));
        c.hull(&s, &xs, &[], &[c.n(6, 3, 2)], (-0.142, 0.501), &skin);
        // The fin: a frill along all the mantle's sides.
        let f = Foil { sink: 0.02, ..Foil::new(c.n(3, 2, 1), c.n(8, 4, 2), 0.01) };
        c.flipper(vec3(0.0, 0.0, 0.035), 0.0, -0.08, &[[0.48, 0.0], [0.42, 0.05], [0.28, 0.105], [0.14, 0.11], [0.04, 0.07], [0.0, 0.0]], f, &|u, _, _| mix(pale, rgb(0.9, 0.88, 0.9), u));
        // Eight arms held together, and the two longer clubs.
        for i in 0..c.n(10, 6, 3) { let club = c.q == 0 && i >= 8; let a = if club { if i == 8 { 0.0 } else { PI } } else { (i as f32 + 0.5) / c.n(8.0, 6.0, 3.0) * TAU }; let (sn, co) = a.sin_cos(); let l = if club { 0.36 } else { 0.22 + 0.04 * hash(i) }; let n = c.n(6, 3, 2);
            let p: Vec<Vec3> = (0..=n).map(|k| { let t = k as f32 / n as f32; let r = 0.024 + 0.016 * (t * PI).sin(); vec3(-0.125 - l * t, sn * r - 0.012 * t, co * r) }).collect();
            c.tube(&p, c.n(4, 3, 3), &|t| if club { 0.005 + 0.008 * sm(0.7, 0.85, t) * sm(1.02, 0.9, t) } else { 0.0135 * (1.0 - 0.85 * t) }, &|t, _| mix(pale, brown, 0.35 + 0.25 * (t * 25.0).sin())); }
        if c.q < 2 { let (p, o) = (s.at(-0.075, 0.1, 1.0), Vec3::Z); let n = c.n(10, 5, 3); c.both(|c| c.dome(p, o, n, &[(0.0, 0.016), (0.013, 0.014), (0.025, 0.007), (0.03, -0.008)], &[INK, rgb(0.62, 0.78, 0.74), rgb(0.5, 0.5, 0.45)])); }
        if glow { let n = c.n(9, 5, 3); c.of(Mat::Glow, |c| { for k in 0..n { let x = 0.42 - 0.5 * k as f32 / n as f32; for e in [0.55f32, -0.55] { c.mark(&s, x, e, 0.008, 0.012, 0.0, 4, rgb(0.3, 0.75, 1.0)); } } c.both(|c| c.blob(vec3(-0.46, -0.008, 0.03), Vec3::splat(0.012), 3, 5, &|_| rgb(0.3, 0.75, 1.0))); }); }
    })
}

/// On the bottom, its arms out about it: `curl` how tightly their ends are wound.
fn octopus(long: f32, skin: Vec3, dark: Vec3, pale: Vec3, curl: f32) -> Model {
    levels(long, |c| {
        let hide = |p: Vec3| mix(skin, dark, sm(0.45, 0.62, noise(p * 3.0 + Vec3::splat(4.0))));
        let (r, n) = (c.n(8, 5, 3), c.n(12, 7, 4));
        // The mantle, a soft bag leaning back; the head with its raised eyes; the web between the arms.
        c.within(Mat4::from_translation(vec3(-0.15, 0.215, 0.0)) * Mat4::from_rotation_z(-0.62), |c| c.blob(Vec3::ZERO, vec3(0.2, 0.125, 0.135), r, n, &hide));
        c.blob(vec3(0.02, 0.135, 0.0), vec3(0.1, 0.09, 0.085), r - 1, n, &|d| hide(d * 0.8));
        c.blob(vec3(0.02, 0.05, 0.0), vec3(0.17, 0.06, 0.17), r / 2 + 1, n, &|d| hide(d * 1.6));
        if c.q < 2 { let k = c.n(9, 5, 3); c.both(|c| { c.blob(vec3(0.05, 0.215, 0.052), vec3(0.036, 0.034, 0.03), k / 2, k, &|_| skin * 1.15); c.dome(vec3(0.062, 0.222, 0.078), vec3(0.35, 0.15, 0.9).normalize(), k, &[(0.0, 0.006), (0.013, 0.004), (0.02, -0.004)], &[INK, rgb(0.85, 0.7, 0.35)]); c.ribbon(&[(vec3(0.05, 0.2245, 0.086), Vec3::Z), (vec3(0.085, 0.2215, 0.078), Vec3::Z)], 0.008, INK); }); }
        for k in 0..8 {
            let a = (k as f32 + 0.5) / 8.0 * TAU + 0.12 * (k as f32 * 2.1).sin(); let l = 0.43 + 0.05 * (k as f32 * 1.7).sin(); let bend = if k % 2 == 0 { 1.0 } else { -1.0 } * (0.5 + 0.35 * hash(k)); let n = c.n(13, 7, 3);
            let mut p = vec3(0.07 * a.cos() + 0.02, 0.06, 0.07 * a.sin()); let mut path = vec![p];
            for i in 1..=n { let t = i as f32 / n as f32; let h = a + bend * t * t * 1.4 + bend.signum() * (1.4 + 3.2 * curl) * sm(0.55, 1.0, t) * t; let lift = 0.024 * (1.0 - t) + 0.02 * (t * 9.0 + k as f32).sin().max(0.0) * (1.0 - curl * 0.5); p += vec3(h.cos(), 0.0, h.sin()) * l * 1.25 / n as f32; p.y = 0.014 + lift; path.push(p); }
            c.tube(&path, c.n(6, 4, 3), &|t| 0.036 * (1.0 - t).powf(0.75) + 0.0035, &|t, r| if (0.36..0.64).contains(&r) { pale } else { hide(vec3(t * 5.0, r * 2.0, k as f32)) });
            // Suckers showing along the curled ends.
            if c.q == 0 { for i in (4..n).step_by(1) { let q = path[i]; let d = (path[i + 1 - usize::from(i == n)] - path[i - 1]).normalize_or(Vec3::X); let side = d.cross(Vec3::Y) * bend.signum(); let t = i as f32 / n as f32; let w = 0.036 * (1.0 - t).powf(0.75) + 0.0035; c.dome(q - side * w * 0.9, (-side - Vec3::Y * 0.2).normalize(), 5, &[(0.0, 0.001), (w * 0.42, 0.004), (w * 0.5, -0.002)], &[dark, pale]); } }
        }
    })
}

/// A giant clam, gaping on the reef: fluted valves and a mantle no two of which are the same.
fn clam() -> Model {
    let (shell, moss, blue, gold) = (rgb(0.72, 0.68, 0.58), rgb(0.3, 0.34, 0.22), rgb(0.02, 0.16, 0.6), rgb(0.35, 0.55, 0.25));
    levels(1.0, |c| {
        let (n, m) = (c.n(40, 20, 10), c.n(6, 3, 2));
        // Along the lip by `u` (-1 to 1), up the valve from the hinge by `v`: five deep folds, each opening wider as it climbs.
        let fold = |u: f32| (u * PI * 4.5).cos();
        let at = |u: f32, v: f32, inner: f32| { let a = u * 1.22; let r = 0.5 * v; let wave = fold(u) * v * v; vec3(a.sin() * r * (1.06 + 0.07 * wave), 0.04 + a.cos() * r * 0.82 + 0.05 * wave * a.cos(), (0.2 * (v * 2.2).sin() - 0.02 + 0.05 * wave - inner).max(0.005)) };
        for side in [1.0f32, -1.0] { c.within(Mat4::from_scale(vec3(1.0, 1.0, side)), |c| {
            let sheet = |i: f32| (0..=m).map(|r| { let v = (r as f32 / m as f32).max(0.05); (0..=n).map(|k| at(k as f32 / n as f32 * 2.0 - 1.0, v, i)).collect::<Vec<_>>() }).collect::<Vec<_>>();
            c.grid(&sheet(0.0), false, false, &|r, k| { let v = r / m as f32; let u = k / n as f32 * 2.0 - 1.0; mix(shell, moss, sm(0.35, 0.7, noise(vec3(u * 6.0, v * 5.0, 2.0)))) * (0.7 + 0.3 * sm(-1.0, 0.6, fold(u))) * if (v * 9.0).rem_euclid(1.0) < 0.25 { 0.8 } else { 1.0 } });
            c.grid(&sheet(0.025), false, true, &|_, _| rgb(0.85, 0.83, 0.78));
            // The mantle, spilling over the lip.
            let soft: Vec<Vec<Vec3>> = (0..=4).map(|r| { let t = r as f32 / 4.0; (0..=n).map(|k| { let u = (k as f32 / n as f32 * 2.0 - 1.0) * 0.97; let lip = at(u, 0.97, 0.0); let mid = at(u * 0.96, 0.8, 0.0); let inner = vec3(mid.x, mid.y * 0.98, 0.012 + 0.012 * (1.0 + fold(u))); let p = inner.lerp(lip + vec3(0.0, 0.012, 0.012), t); p + Vec3::Y * 0.035 * (t * PI).sin() }).collect() }).collect();
            c.grid(&soft, false, true, &|r, k| { let t = r / 4.0; let d = noise(vec3(k * 0.9, r * 1.6, 5.0)); if t > 0.78 { rgb(0.02, 0.45, 0.75) } else if d > 0.58 { gold } else if d < 0.3 { rgb(0.01, 0.05, 0.22) } else { blue } });
        }); }
        c.blob(vec3(0.0, 0.05, 0.0), vec3(0.34, 0.06, 0.16), 4, c.n(10, 7, 5), &|_| moss * 0.8);
        if c.q == 0 { c.blob(vec3(-0.1, 0.385, 0.0), vec3(0.03, 0.022, 0.018), 3, 8, &|d| if d.y > 0.6 { INK } else { blue * 1.4 }); }
    })
}

fn cucumber() -> Model {
    let (tan, brown, cream) = (rgb(0.42, 0.28, 0.14), rgb(0.1, 0.05, 0.03), rgb(0.82, 0.72, 0.5));
    let s = Shape::new(&[[-0.5, 0.1, 0.06, 0.012], [-0.46, 0.14, 0.02, 0.07], [-0.36, 0.185, 0.0, 0.11], [-0.1, 0.215, 0.0, 0.13], [0.2, 0.2, 0.0, 0.122], [0.4, 0.165, 0.0, 0.1], [0.48, 0.12, 0.02, 0.06], [0.5, 0.08, 0.05, 0.015]]).square(0.85);
    levels(0.35, |c| {
        let xs = match c.q { 0 => spread(-0.48, 0.49, 13), 1 => spread(-0.46, 0.47, 5), _ => vec![-0.38, 0.0, 0.38] };
        c.hull(&s, &xs, &[], &[c.n(6, 3, 2)], (-0.5, 0.5), &|x, e| mix(mix(cream, tan, sm(-0.9, -0.3, e)), brown, 0.75 * sm(0.5, 0.65, noise(vec3(x * 16.0, e * 3.0, 4.0)))));
        if c.q == 0 { for i in 0..34 { let x = -0.42 + 0.84 * i as f32 / 33.0; let a = 0.35 + 0.85 * ((i as f32 * 0.618) % 1.0); let side = if i % 2 == 0 { 1.0 } else { -1.0 }; let (p, o) = (s.at(x, a, side), s.out(x, a, side)); c.spike(p - o * 0.01, p + o * 0.035, 0.018, 5, if i % 3 == 0 { cream } else { brown }); } }
        if c.q < 2 { for i in 0..c.n(8, 4, 1) { let a = i as f32 / c.n(8.0, 4.0, 1.0) * TAU; let o = vec3(0.35, a.sin() * 0.6, a.cos()); let p = vec3(0.485, 0.066, 0.0); c.tube(&[p, p + o * 0.035, p + o * 0.065 - Vec3::Y * 0.02], 3, &|t| 0.007 + 0.006 * t, &|_, _| cream); } }
    })
}

fn seastar() -> Model {
    let (orange, red, pale) = (rgb(0.92, 0.28, 0.05), rgb(0.6, 0.09, 0.02), rgb(0.95, 0.75, 0.45));
    levels(0.26, |c| {
        // Five arms, each a ridge: points at every tip, root and shoulder between.
        let per = c.n(8, 4, 2); let n = per * 5; let rows = c.n(5, 3, 1);
        let reach = |k: f32| { let t = (k / per as f32).rem_euclid(1.0); let d = (t - 0.5).abs() * 2.0; 0.145 + (0.5 - 0.145) * d.powf(1.9) };
        let high = |k: f32, r: f32| { let d = ((k / per as f32).rem_euclid(1.0) - 0.5).abs() * 2.0; (0.115 * (1.0 - 0.72 * r) * (0.35 + 0.65 * d.powi(3)) * (1.0 - 0.12 * r)).max(0.0) };
        let at = |k: usize, r: f32, y: f32| { let a = k as f32 / n as f32 * TAU; let l = reach(k as f32) * r; vec3(a.cos() * l, y, a.sin() * l) };
        let mut top = vec![vec![vec3(0.0, 0.115, 0.0); n]];
        for i in 1..=rows { let r = i as f32 / rows as f32; top.push((0..n).map(|k| at(k, r, if i == rows { 0.012 } else { high(k as f32, r) })).collect()); }
        c.grid(&top, true, false, &|r, k| { let d = ((k / per as f32).rem_euclid(1.0) - 0.5).abs() * 2.0; mix(mix(red, orange, sm(0.1, 0.9, d)), pale, 0.7 * sm(rows as f32 - 0.7, rows as f32, r)) });
        c.grid(&[(0..n).map(|k| at(k, 1.0, 0.012)).collect(), vec![Vec3::ZERO; n]], true, false, &|_, _| pale);
        if c.q == 0 { for arm in 0..5 { let a = arm as f32 / 5.0 * TAU; let (s, co) = a.sin_cos(); for i in 0..6 { let r = 0.1 + 0.066 * i as f32; c.dome(vec3(co * r, high(0.0, r / 0.5) - 0.002, s * r), Vec3::Y, 5, &[(0.0, 0.016), (0.012, 0.0)], &[pale]); if i < 5 { for w in [-1.0f32, 1.0] { let o = 0.036 * (1.0 - r * 1.3); c.dome(vec3(co * r - s * w * o, high(0.0, r / 0.5) * 0.74, s * r + co * w * o), vec3(-s * w * 0.5, 0.8, co * w * 0.5).normalize(), 4, &[(0.0, 0.011), (0.009, 0.0)], &[pale]); } } } } c.dome(vec3(0.03, 0.113, 0.03), Vec3::Y, 6, &[(0.0, 0.008), (0.014, 0.0)], &[rgb(0.95, 0.9, 0.8)]); }
    })
}

/// The long-spined urchin, black as a hole in the reef.
fn urchin() -> Model {
    let (black, violet) = (rgb(0.018, 0.012, 0.022), rgb(0.12, 0.05, 0.16));
    levels(0.36, |c| {
        let mid = vec3(0.0, 0.2, 0.0); c.blob(mid, vec3(0.16, 0.13, 0.16), c.n(7, 5, 3), c.n(12, 8, 5), &|d| if d.y > 0.85 { violet * 2.0 } else { violet });
        let n = c.n(96, 44, 14);
        for i in 0..n { let y = 1.0 - 1.72 * (i as f32 + 0.5) / n as f32; let r = (1.0 - y * y).sqrt(); let a = i as f32 * 2.399_963; let d = vec3(a.cos() * r, y, a.sin() * r); let l = (0.27 + 0.1 * hash(i as i32)) * (0.75 + 0.35 * sm(-0.5, 0.5, y)); let foot = mid + d * vec3(0.15, 0.12, 0.15); let mut tip = foot + (d + vec3(0.12 * (hash(i as i32 + 300) - 0.5), 0.0, 0.12 * (hash(i as i32 + 700) - 0.5))) * l; tip.y = tip.y.max(0.0); c.spike(foot, tip, c.n(0.0085, 0.012, 0.024), 3, if i % 5 == 0 { violet } else { black }); }
        if c.q == 0 { for i in 0..5 { let a = i as f32 / 5.0 * TAU; let d = vec3(a.cos() * 0.6, 0.8, a.sin() * 0.6); c.dome(mid + d * vec3(0.16, 0.13, 0.16), d, 4, &[(0.0, 0.006), (0.012, 0.0)], &[rgb(0.75, 0.8, 0.95)]); } c.dome(mid + Vec3::Y * 0.13, Vec3::Y, 8, &[(0.0, 0.02), (0.016, 0.014), (0.03, -0.004)], &[INK, rgb(0.95, 0.4, 0.08)]); }
    })
}

/// Standing out of its hole in the sand, bent to the current like a question mark.
fn gardeneel() -> Model {
    let (white, black) = (rgb(0.84, 0.82, 0.72), rgb(0.03, 0.025, 0.02));
    levels(0.4, |c| {
        let key = [vec3(0.0, -0.08, 0.0), vec3(0.0, 0.2, 0.01), vec3(-0.02, 0.45, 0.0), vec3(-0.02, 0.68, -0.01), vec3(0.02, 0.85, 0.0), vec3(0.09, 0.945, 0.0), vec3(0.17, 0.965, 0.0), vec3(0.235, 0.94, 0.0), vec3(0.26, 0.925, 0.0)];
        let n = c.n(22, 10, 4); let p: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32 * 8.0; let k = (t as usize).min(7); let f = t - k as f32; let (a, b) = (key[k], key[k + 1]); let (u, w) = (key[k.saturating_sub(1)], key[(k + 2).min(8)]); let (m0, m1) = ((b - u) * 0.5, (w - a) * 0.5); let (f2, f3) = (f * f, f * f * f); a * (2.0 * f3 - 3.0 * f2 + 1.0) + m0 * (f3 - 2.0 * f2 + f) + b * (3.0 * f2 - 2.0 * f3) + m1 * (f3 - f2) }).collect();
        c.tube(&p, c.n(8, 5, 3), &|t| 0.019 + 0.009 * sm(0.5, 0.85, t) - 0.016 * sm(0.93, 1.0, t), &|t, a| if noise(vec3(t * 30.0, a * 4.0, 1.0)) > 0.6 { black } else { white });
        // The three great spots, and the eye.
        if c.q == 0 { c.both(|c| { for (x, y) in [(-0.018, 0.6), (-0.02, 0.38)] { c.dome(vec3(x, y, 0.0215), Vec3::Z, 7, &[(0.0, 0.001), (0.017, -0.002)], &[black]); } }); }
        if c.q < 2 { c.both(|c| c.dome(vec3(0.21, 0.962, 0.018), vec3(0.2, 0.4, 0.9).normalize(), c.n(7, 4, 3), &[(0.0, 0.007), (0.008, 0.005), (0.014, -0.004)], &[INK, rgb(0.9, 0.85, 0.6)])); c.blob(Vec3::ZERO, vec3(0.06, 0.018, 0.06), 3, c.n(9, 6, 4), &|_| rgb(0.72, 0.62, 0.42)); }
    })
}

fn seahorse() -> Model {
    let (gold, brown) = (rgb(0.92, 0.5, 0.07), rgb(0.42, 0.16, 0.03));
    levels(0.16, |c| {
        // Down from the crown: the neck's arch, the full belly, and the tail wound forward on itself.
        let mut key = vec![vec3(-0.03, 0.86, 0.0), vec3(-0.085, 0.78, 0.0), vec3(-0.085, 0.69, 0.0), vec3(-0.03, 0.59, 0.0), vec3(0.01, 0.49, 0.0), vec3(-0.015, 0.39, 0.0), vec3(-0.07, 0.3, 0.0), vec3(-0.1, 0.21, 0.0)];
        for i in 0..9 { let a = PI + i as f32 * 0.72; let r = 0.088 * (1.0 - i as f32 * 0.085); key.push(vec3(-0.01 + a.cos() * r, 0.105 - 0.0 * r + a.sin() * r, 0.0)); }
        let m = key.len() - 1; let n = c.n(34, 14, 7);
        let p: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32 * m as f32; let k = (t as usize).min(m - 1); let f = t - k as f32; let (a, b) = (key[k], key[k + 1]); let (u, w) = (key[k.saturating_sub(1)], key[(k + 2).min(m)]); let (f2, f3) = (f * f, f * f * f); a * (2.0 * f3 - 3.0 * f2 + 1.0) + (b - u) * 0.5 * (f3 - 2.0 * f2 + f) + b * (3.0 * f2 - 2.0 * f3) + (w - a) * 0.5 * (f3 - f2) }).collect();
        let girth = [[0.0, 0.042], [0.08, 0.036], [0.15, 0.045], [0.25, 0.078], [0.31, 0.08], [0.39, 0.05], [0.5, 0.03], [0.75, 0.02], [1.0, 0.009]];
        // Its armour: rings standing out all the way down.
        let ring = |t: f32| if c_ring(t, n) { 1.12 } else { 0.94 };
        c.tube(&p, c.n(7, 5, 4), &|t| curve(&girth, t) * if n > 20 { ring(t) } else { 1.0 }, &|t, a| { let b = if (t * n as f32 * 0.5).rem_euclid(1.0) < 0.5 { gold } else { mix(gold, brown, 0.45) }; mix(b, rgb(1.0, 0.8, 0.4), if t > 0.15 && t < 0.4 { sm(0.35, 0.5, a) * sm(0.65, 0.5, a) * 0.6 } else { 0.0 }) });
        let (r, k) = (c.n(6, 4, 3), c.n(8, 6, 4));
        c.within(Mat4::from_translation(vec3(0.02, 0.845, 0.0)) * Mat4::from_rotation_z(-0.3), |c| { c.blob(Vec3::ZERO, vec3(0.078, 0.056, 0.045), r, k, &|_| gold); c.tube(&[vec3(0.04, -0.01, 0.0), vec3(0.11, -0.014, 0.0), vec3(0.165, -0.016, 0.0), vec3(0.185, -0.016, 0.0)], c.n(6, 4, 3), &|t| 0.025 - 0.013 * sm(0.0, 0.5, t) + 0.005 * sm(0.8, 1.0, t), &|t, _| if t > 0.75 { brown } else { gold }); if c.q < 2 { c.both(|c| c.dome(vec3(0.025, 0.012, 0.042), Vec3::Z, 7, &[(0.0, 0.008), (0.011, 0.006), (0.018, -0.003)], &[INK, rgb(0.95, 0.85, 0.5)])); } });
        if c.q < 2 {
            for (x, y) in [(-0.03, 0.045), (-0.005, 0.055), (0.012, 0.04)] { c.spike(vec3(-0.005 + x * 0.4, 0.885, 0.0), vec3(x - 0.01, 0.9 + y, 0.0), 0.015, 4, brown); }
            // The fan on its back that drives it, and the little ones behind its cheeks.
            c.within(Mat4::from_translation(vec3(-0.075, 0.5, 0.0)) * Mat4::from_rotation_z(1.5), |c| c.fin(&[[0.065, 0.0], [0.075, 0.07], [0.03, 0.1], [-0.04, 0.095], [-0.055, 0.05], [-0.04, 0.0]], Foil { sink: 0.05, ..Foil::new(c.n(3, 1, 1), c.n(2, 1, 1), 0.008) }, &|u, v| if (v * 5.0).rem_euclid(1.0) < 0.5 { rgb(1.0, 0.82, 0.4) } else { mix(gold, rgb(1.0, 0.8, 0.4), u) }));
            if c.q == 0 { for i in 0..7 { let t = 0.1 + i as f32 * 0.055; let q = p[((t * n as f32) as usize).min(n)]; let back = vec3(-1.0, 0.3, 0.0).normalize(); c.spike(q + back * curve(&girth, t) * 0.8, q + back * (curve(&girth, t) + 0.028), 0.011, 4, brown); } c.both(|c| c.spike(vec3(-0.045, 0.82, 0.03), vec3(-0.085, 0.825, 0.065), 0.014, 3, rgb(1.0, 0.82, 0.4))); }
        }
    })
}
fn c_ring(t: f32, n: usize) -> bool { (t * n as f32).round() as i32 % 2 == 0 }
