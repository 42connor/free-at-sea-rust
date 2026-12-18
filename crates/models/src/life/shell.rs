//! What goes in armour: the crabs and lobsters, standing on y = 0; and the turtle, which flies through the water.
use super::clay::*;
use fas_core::ids::Species;
use fas_draw::Model;
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

const INK: Vec3 = Vec3::new(0.012, 0.012, 0.014);

pub fn make(s: Species) -> Option<Model> {
    Some(match s {
        // Sizes are across the shell.
        Species::ReefCrab => crab(&Crab { wide: 0.16, long: 0.74, high: 0.36, leg: 0.6, claw: 1.0, shell: rgb(0.5, 0.06, 0.03), spot: rgb(0.85, 0.62, 0.45), tips: INK, spines: 0, pairs: 4, thick: 0.05 }),
        Species::RockCrab => crab(&Crab { wide: 0.14, long: 0.68, high: 0.3, leg: 0.75, claw: 0.9, shell: rgb(0.24, 0.13, 0.06), spot: rgb(0.5, 0.4, 0.16), tips: rgb(0.03, 0.02, 0.02), spines: 5, pairs: 4, thick: 0.045 }),
        Species::KingCrab => crab(&Crab { wide: 0.26, long: 0.95, high: 0.4, leg: 2.1, claw: 1.15, shell: rgb(0.5, 0.06, 0.025), spot: rgb(0.8, 0.35, 0.2), tips: rgb(0.75, 0.6, 0.45), spines: 26, pairs: 3, thick: 0.062 }),
        Species::SpinyLobster => lobster(0.42, rgb(0.42, 0.14, 0.05), rgb(0.9, 0.72, 0.36), rgb(0.5, 0.18, 0.06), false),
        Species::Lobster => lobster(0.48, rgb(0.018, 0.035, 0.1), rgb(0.16, 0.22, 0.4), rgb(0.6, 0.12, 0.05), true),
        // A ghost crab: the colour of the sand it runs on, high on its legs, its eyes on stalks.
        Species::BeachCrab => crab(&Crab { wide: 0.11, long: 0.82, high: 0.46, leg: 0.8, claw: 0.7, shell: rgb(0.56, 0.45, 0.28), spot: rgb(0.72, 0.62, 0.42), tips: rgb(0.8, 0.74, 0.6), spines: 0, pairs: 4, thick: 0.04 }),
        Species::Turtle => turtle(), _ => return None,
    })
}

struct Crab { wide: f32, long: f32, high: f32, leg: f32, claw: f32, shell: Vec3, spot: Vec3, tips: Vec3, spines: i32, pairs: i32, thick: f32 }
fn crab(k: &Crab) -> Model {
    levels(k.wide, |c| {
        let base = 0.2 + 0.16 * k.leg.min(1.6); let (hx, h) = (k.long * 0.5, k.high * 0.5);
        // The carapace: broadest ahead of its middle, its front edge toothed, domed above and flat below.
        let n = c.n(26, 14, 7); let rows: &[(f32, f32)] = match c.q { 0 => &[(0.0, 1.0), (0.45, 0.9), (0.78, 0.58), (1.0, 0.05), (0.7, -0.5), (0.0, -0.62)], 1 => &[(0.0, 1.0), (0.65, 0.75), (1.0, 0.0), (0.0, -0.6)], _ => &[(0.0, 1.0), (1.0, 0.0), (0.0, -0.6)] };
        let p: Vec<Vec<Vec3>> = rows.iter().map(|(r, y)| (0..n).map(|i| { let a = i as f32 / n as f32 * TAU; let (s, co) = a.sin_cos(); let tooth = if *r > 0.95 && co > 0.1 && i % 2 == 0 { 1.05 } else { 1.0 }; vec3((co * hx * r + 0.03 * r) * tooth, base + y * h, s * 0.5 * r * (1.0 + 0.1 * co - 0.12 * (co * co)) * tooth) }).collect()).collect();
        c.grid(&p, true, false, &|r, i| { let top = r < rows.len() as f32 * 0.55; let a = i / n as f32 * TAU; let t = r * 1.3; if top { mix(k.shell, k.spot, 0.85 * sm(0.6, 0.72, noise(vec3(a.cos() * t * 2.6, a.sin().abs() * t * 2.6, 3.0 + k.leg)))) } else { mix(k.shell, k.spot, 0.6) } });
        let side = c.n(6, 4, 3);
        // Legs: out and up to the knee, down to a point.
        for i in 0..k.pairs { let x = 0.16 - i as f32 * (0.5 * k.long / k.pairs as f32); let fan = (i as f32 - (k.pairs - 1) as f32 * 0.4) * 0.42; let out = 0.3 + k.leg * (0.55 - 0.05 * i as f32);
            c.both(|c| { let dir = vec3(-fan.sin(), 0.0, fan.cos()); let root = vec3(x, base - 0.03, 0.36); let knee = root + dir * out * 0.5 + Vec3::Y * (0.06 + 0.24 * k.leg.min(1.8)); let shin = root + dir * out * 0.86 + Vec3::Y * (-base * 0.35); let foot = vec3(0.0, -root.y, 0.0) + root + dir * out * 1.02;
                let path: &[Vec3] = match c.q { 2 => &[root, knee, foot], _ => &[root, root.lerp(knee, 0.55), knee, shin, foot] }; let l = path.len() - 1;
                c.tube(path, side, &|t| k.thick * [1.0, 1.12, 0.95, 0.7, 0.14][((t * l as f32).round() as usize * 4 / l).min(4)], &|t, _| if t > 0.85 { k.tips } else if (t * 4.0).rem_euclid(1.0) < 0.2 { k.spot } else { k.shell });
                if k.spines > 10 && c.q == 0 { for j in 0..5 { let t = 0.15 + j as f32 * 0.18; let q = root.lerp(knee, t.min(1.0)); c.spike(q + Vec3::Y * k.thick * 0.7, q + Vec3::Y * (k.thick + 0.06) + dir * 0.02, 0.02, 4, k.tips); let q = knee.lerp(shin, t); c.spike(q + Vec3::Y * k.thick * 0.5, q + Vec3::Y * (k.thick + 0.04) + dir * 0.05, 0.016, 4, k.tips); } } }); }
        // Claws held before it, the right the greater.
        for s in [1.0f32, -1.0] { let g = k.claw * if s > 0.0 { 1.12 } else { 0.92 }; let m = |v: Vec3| vec3(v.x, v.y, v.z * s); let (root, elbow, wrist) = (m(vec3(0.24, base - 0.02, 0.3)), m(vec3(0.42, base + 0.06, 0.5)), m(vec3(0.62, base - 0.02, 0.4)));
            c.tube(&[root, elbow, wrist], side, &|t| 0.062 * g * (1.0 + 0.3 * t), &|_, _| k.shell);
            let palm = wrist + m(vec3(0.1, -0.01, -0.06)) * g; c.blob(palm, vec3(0.15, 0.1, 0.085) * g, c.n(6, 4, 2), c.n(9, 6, 4), &|d| if d.y < -0.3 { mix(k.shell, k.spot, 0.6) } else { k.shell * 1.12 });
            let tip = palm + m(vec3(0.3, 0.015, -0.12)) * g; if c.q < 2 { c.tube(&[palm + m(vec3(0.07, 0.05, 0.0)) * g, palm + m(vec3(0.2, 0.085, -0.05)) * g, tip + Vec3::Y * 0.012 * g], side, &|t| 0.042 * g * (1.0 - 0.8 * t), &|t, _| if t > 0.4 { k.tips } else { k.shell }); c.tube(&[palm + m(vec3(0.07, -0.045, 0.0)) * g, palm + m(vec3(0.2, -0.05, -0.05)) * g, tip - Vec3::Y * 0.012 * g], side, &|t| 0.046 * g * (1.0 - 0.8 * t), &|t, _| if t > 0.45 { k.tips } else { k.shell }); } }
        if c.q < 2 { let f = hx + 0.015; c.both(|c| { c.limb(&[vec3(f - 0.06, base + 0.05, 0.1), vec3(f + 0.03, base + 0.12, 0.12)], 4, 0.022, 0.02, k.shell); c.blob(vec3(f + 0.035, base + 0.14, 0.122), Vec3::splat(0.033), 4, 6, &|_| INK); if c.q == 0 { c.spike(vec3(f - 0.02, base + 0.04, 0.045), vec3(f + 0.17, base + 0.14, 0.1), 0.009, 3, k.spot); } }); }
        if c.q == 0 { for i in 0..k.spines { let a = i as f32 * 2.4; let r = if k.spines < 10 { 0.5 } else { (i as f32 / k.spines as f32).sqrt() }; let d = vec3(a.cos() * r, (1.0 - r * r).max(0.0).sqrt() + 0.15, a.sin() * r); let q = vec3(d.x * hx * 0.92 + 0.02, base + d.y * h * 0.92, d.z * 0.45); if k.spines > 10 { c.spike(q, q + d * 0.11, 0.036, 5, mix(k.spot, k.tips, 0.4)); } } }
    })
}

/// Facing +x: head, then the jointed tail and its fan. The clawed kind is blue-black; the spiny kind has feelers like whips instead.
fn lobster(long: f32, shell: Vec3, spot: Vec3, feel: Vec3, clawed: bool) -> Model {
    levels(long, |c| {
        let hide = move |x: f32, e: f32| { let b = mix(shell * 0.75 + spot * 0.1, shell * 1.15, sm(-0.6, 0.3, e)); if noise(vec3(x * 42.0, e * 4.0, 6.0)) > 0.68 { mix(b, spot, 0.75) } else { b } };
        let s = Shape::new(&[[0.02, 0.185, 0.07, 0.075], [0.12, 0.2, 0.06, 0.085], [0.26, 0.195, 0.065, 0.08], [0.36, 0.172, 0.08, 0.06], [0.42, 0.15, 0.1, 0.036], [0.45, 0.14, 0.115, 0.015]]);
        let xs = match c.q { 0 => even(0.025, 0.435, 8), 1 => even(0.03, 0.42, 3), _ => vec![0.04, 0.36] };
        c.hull(&s, &xs, &[], &[c.n(5, 3, 2)], (0.01, 0.452), &hide);
        // The tail in six lapping plates.
        let n = c.n(6, 3, 1); for i in 0..n { let (a, b) = (0.035 - 0.4 * i as f32 / n as f32, 0.035 - 0.4 * (i + 1) as f32 / n as f32 - 0.012); let y = |x: f32| -0.16 * (x - 0.035).abs().powf(1.6); let g = |x: f32| 1.0 - 0.75 * (0.035 - x).max(0.0);
            let sh = Shape::new(&[[b, 0.178 * g(b) + y(b), 0.075 * g(b) + y(b) * 0.4, 0.076 * g(b)], [a - 0.012, 0.186 * g(a) + y(a), 0.075 * g(a) + y(a) * 0.4, 0.074 * g(a)], [a, 0.172 * g(a) + y(a), 0.08 + y(a) * 0.4, 0.066 * g(a)]]);
            c.hull(&sh, &c.n([b, (a + b) * 0.5, a - 0.01], [b, b + (a - b) * 0.5, a - 0.01], [b, b + (a - b) * 0.5, a - 0.01])[..], &[], &[c.n(4, 3, 2)], (b, a), &|x, e| if e < 0.0 && x < b + 0.03 { spot } else if !clawed && x < b + 0.018 { spot } else { hide(x, e) }); }
        let end = vec3(-0.37, 0.105 - 0.04, 0.0);
        for (a, l) in [(0.0f32, 0.15), (0.5, 0.145), (-0.5, 0.145), (0.95, 0.12), (-0.95, 0.12)] { if c.q == 2 && a.abs() > 0.6 { continue; } c.within(glam::Mat4::from_translation(end) * glam::Mat4::from_rotation_y(a) * glam::Mat4::from_rotation_z(PI * 0.5 + 0.12) * glam::Mat4::from_rotation_y(PI * 0.5), |c| c.fin(&[[0.018, 0.0], [0.04, l * 0.6], [0.026, l * 0.95], [0.0, l], [-0.026, l * 0.95], [-0.04, l * 0.6], [-0.018, 0.0]], Foil::new(c.n(4, 2, 1), c.n(2, 2, 1), 0.016), &|u, _| if u > 0.85 { spot } else { shell })); }
        let k = c.n(5, 4, 3);
        for i in 0..c.n(4, 4, 2) { let x = 0.34 - 0.085 * i as f32; let back = 0.05 * (i as f32 - 1.0); c.both(|c| c.tube(&[vec3(x, 0.09, 0.05), vec3(x + 0.02 - back, 0.135, 0.16), vec3(x - back * 1.6, 0.06, 0.235), vec3(x - 0.01 - back * 2.0, 0.0, 0.27)], k, &|t| 0.0155 * (1.0 - 0.75 * t), &|t, _| if t > 0.9 || (!clawed && (t * 3.0).rem_euclid(1.0) < 0.25) { spot } else { shell })); }
        // Feelers.
        let m = c.n(12, 6, 2); let reach = if clawed { 0.85 } else { 1.05 }; let whip: Vec<Vec3> = (0..=m).map(|i| { let t = i as f32 / m as f32; vec3(0.42 + reach * t * (1.0 - 0.2 * t), 0.145 + 0.28 * t - 0.2 * t * t, 0.035 + 0.42 * t * t + 0.06 * t) }).collect();
        c.both(|c| c.tube(&whip, k, &|t| if clawed { 0.0075 * (1.0 - 0.8 * t) } else { 0.02 * (1.0 - 0.85 * t) }, &|t, _| if !clawed && (t * 12.0).rem_euclid(1.0) < 0.3 { spot } else { feel }));
        if c.q < 2 { c.both(|c| { c.limb(&[vec3(0.41, 0.15, 0.02), vec3(0.435, 0.17, 0.034)], 4, 0.009, 0.01, shell); c.blob(vec3(0.44, 0.175, 0.036), Vec3::splat(0.0155), 4, 6, &|_| INK); c.tube(&[vec3(0.44, 0.14, 0.012), vec3(0.53, 0.18, 0.03), vec3(0.6, 0.175, 0.055)], 3, &|t| 0.005 * (1.0 - 0.6 * t), &|_, _| feel); }); if clawed { c.spike(vec3(0.43, 0.145, 0.0), vec3(0.52, 0.165, 0.0), 0.014, 4, shell); } }
        if !clawed { if c.q == 0 { for i in 0..20 { let x = 0.06 + 0.34 * hash(i * 3); let a = 0.3 + 1.2 * hash(i * 7 + 1); let side = if i % 2 == 0 { 1.0 } else { -1.0 }; let (p, o) = (s.at(x, a, side), s.out(x, a, side)); c.spike(p, p + (o + Vec3::X * 0.7).normalize() * 0.024, 0.007, 4, spot); } c.both(|c| c.spike(vec3(0.4, 0.17, 0.028), vec3(0.465, 0.225, 0.034), 0.011, 5, spot)); } return; }
        // A crusher and a cutter.
        for s in [1.0f32, -1.0] { let g = if s > 0.0 { 1.15 } else { 0.92 }; let m = |x: f32, y: f32, z: f32| vec3(x, y, z * s); c.tube(&[m(0.37, 0.1, 0.05), m(0.46, 0.12, 0.15), m(0.57, 0.12, 0.175), m(0.61, 0.115, 0.17)], k, &|t| 0.017 + 0.014 * t, &|t, _| hide(t, 0.2));
            let p = m(0.685, 0.115, 0.17); c.blob(p, vec3(0.105, 0.042, 0.062) * g, c.n(6, 4, 2), c.n(10, 6, 4), &|d| if d.y < -0.4 { feel } else { hide(d.x, d.z * 0.5 + 0.5) });
            if c.q < 2 { c.tube(&[p + m(0.05 * g, 0.0, 0.032 * g), p + m(0.14 * g, 0.0, 0.034 * g), p + m(0.215 * g, 0.0, 0.0)], k, &|t| 0.031 * g * (1.0 - 0.75 * t), &|t, _| mix(shell, feel, t)); c.tube(&[p + m(0.05 * g, 0.004, -0.03 * g), p + m(0.13 * g, 0.004, -0.04 * g), p + m(0.2 * g, 0.004, -0.012 * g)], k, &|t| 0.026 * g * (1.0 - 0.75 * t), &|t, _| mix(shell, feel, t)); } }
    })
}

/// A green turtle: its shell's plates rayed in amber, its flippers long wings.
fn turtle() -> Model {
    let (seam, olive, amber, rim, under, scale) = (rgb(0.025, 0.02, 0.01), rgb(0.1, 0.075, 0.03), rgb(0.36, 0.2, 0.05), rgb(0.6, 0.5, 0.28), rgb(0.82, 0.74, 0.5), rgb(0.07, 0.055, 0.028));
    levels(1.15, |c| {
        let (hl, w, h) = (0.37, 0.29, 0.15);
        let wide = move |u: f32| w * (1.0 - 0.32 * sm(0.1, -1.0, u) - 0.08 * sm(0.6, 1.0, u));
        // On the dome, by where it is from above: u along (1 the neck), v aside.
        let on = move |u: f32, v: f32| { let r2 = (u * u + v * v).min(1.0); vec3(u * hl - 0.02, h * (1.0 - 0.25 * sm(0.2, -1.0, u)) * (1.0 - r2).powf(0.55), v * wide(u)) };
        let n = c.n(32, 16, 8); let rows: &[f32] = match c.q { 0 => &[0.0, 0.2, 0.42, 0.62, 0.8, 0.92, 1.0], 1 => &[0.0, 0.4, 0.75, 1.0], _ => &[0.0, 0.6, 1.0] };
        let dir = |k: f32| { let a = k / n as f32 * TAU; (a.cos(), a.sin()) };
        let cuts = [-0.84f32, -0.36, 0.0, 0.34, 0.84]; let mids = [-0.84f32, -0.5, -0.17, 0.17, 0.5, 0.84];
        let plate = |u: f32, v: f32| { let r = (u * u + v * v).sqrt(); let (cu, cv) = if r > 0.84 { return mix(olive, amber, 0.5 * noise(vec3(u * 9.0, v * 9.0, 1.0))); } else if v.abs() < 0.3 { let i = mids.iter().position(|c| *c > u).unwrap_or(5).max(1); ((mids[i - 1] + mids[i]) * 0.5, 0.0) } else { let i = cuts.iter().position(|c| *c > u).unwrap_or(4).max(1); ((cuts[i - 1] + cuts[i]) * 0.5, v.signum() * 0.58) }; let (a, b) = (u - cu, v - cv); let d = (a * a + b * b).sqrt(); mix(olive, amber, (0.35 + 0.65 * ((b.atan2(a)) * 5.0).sin().max(0.0)) * sm(0.02, 0.25, d)) };
        let top: Vec<Vec<Vec3>> = rows.iter().map(|r| (0..n).map(|k| { let (a, b) = dir(k as f32); on(a * r, b * r) }).collect()).collect();
        c.grid(&top, true, false, &|i, k| { let j = (i as usize).min(rows.len() - 2); let r = rows[j] + (rows[j + 1] - rows[j]) * (i - j as f32); let (a, b) = dir(k); plate(a * r, b * r) });
        // The plastron, nearly flat.
        let low: Vec<Vec<Vec3>> = [(1.0, 0.0), (0.85, -0.045), (0.5, -0.058), (0.0, -0.06)].iter().map(|(r, y)| (0..n).map(|k| { let (a, b) = dir(k as f32); vec3(a * r * hl - 0.02, *y, b * r * wide(a * r)) }).collect()).collect();
        c.grid(&low, true, false, &|i, _| if i < 1.0 { rim } else { under });
        if c.q == 0 {
            // The seams between its plates.
            let mut lay = |pts: &[(f32, f32)]| { let mut p = Vec::new(); for q in pts.windows(2) { for i in 0..3 { let t = i as f32 / 3.0; let (u, v) = (q[0].0 + (q[1].0 - q[0].0) * t, q[0].1 + (q[1].1 - q[0].1) * t); p.push((u, v)); } } if let Some(l) = pts.last() { p.push(*l); } let p: Vec<(Vec3, Vec3)> = p.into_iter().map(|(u, v)| { let e = 0.01; let a = on(u, v); let nn = (on(u * 0.98, v * 0.98 + e) - on(u * 0.98, v * 0.98)).cross(on(u * 0.98 + e, v * 0.98) - on(u * 0.98, v * 0.98)).normalize_or(Vec3::Y); (a + nn * 0.002, nn) }).collect(); c.ribbon(&p, 0.009, seam); };
            for s in [1.0f32, -1.0] {
                // The middle row's zigzag edge, and the ribs out from its points.
                let zig: Vec<(f32, f32)> = [(-0.84, 0.12), (-0.67, 0.24), (-0.5, 0.2), (-0.36, 0.34), (-0.17, 0.22), (0.0, 0.36), (0.17, 0.22), (0.34, 0.34), (0.5, 0.2), (0.66, 0.26), (0.84, 0.12)].map(|(u, v): (f32, f32)| (u, v * s)).to_vec(); lay(&zig);
                for (u, v, u2, v2) in [(-0.36, 0.34, -0.47, 0.7), (0.0, 0.36, -0.02, 0.84), (0.34, 0.34, 0.44, 0.72)] { lay(&[(u, v * s), (u2, v2 * s)]); }
                for u in [-0.5f32, -0.17, 0.17, 0.5] { lay(&[(u, 0.2 * s), (u, 0.0)]); }
                for i in 0..11 { let a = (i as f32 + 0.5) / 11.0 * PI; lay(&[(a.cos() * 0.84, a.sin() * 0.84 * s), (a.cos() * 0.985, a.sin() * 0.985 * s)]); }
            }
            let ring: Vec<(f32, f32)> = (0..=22).map(|i| { let a = i as f32 / 22.0 * TAU; (a.cos() * 0.84, a.sin() * 0.84) }).collect(); lay(&ring);
        }
        // The head, blunt, on a thick neck.
        let s = Shape::new(&[[0.28, 0.035, -0.05, 0.045], [0.36, 0.046, -0.044, 0.046], [0.41, 0.06, -0.042, 0.052], [0.45, 0.064, -0.04, 0.053], [0.48, 0.054, -0.036, 0.044], [0.502, 0.034, -0.026, 0.03], [0.512, 0.012, -0.012, 0.012]]);
        c.hull(&s, &match c.q { 0 => even(0.29, 0.505, 9), 1 => vec![0.3, 0.42, 0.49], _ => vec![0.32, 0.47] }, &[&|_| -0.25], &c.n([2, 5], [1, 2], [1, 1]), (0.27, 0.514), &|x, e| if e < -0.25 { under } else if noise(vec3(x * 60.0, e * 5.0, 9.0)) < 0.36 && x > 0.36 { rim } else { scale * 1.4 });
        c.eyes(&s, 0.466, 0.28, 0.0115, 8, rgb(0.25, 0.18, 0.08));
        if c.q == 0 { c.line(&s, &[[0.512, -0.1], [0.49, -0.35], [0.462, -0.35]], 0.005, 5, INK); c.spike(vec3(-0.37, -0.02, 0.0), vec3(-0.45, -0.028, 0.0), 0.02, 5, scale); }
        let skin = |u: f32, v: f32, t: bool| if !t { mix(under, rim, 0.3) } else if v > 0.88 || noise(vec3(u * 13.0, v * 5.0, 2.0)) < 0.34 { rim } else { scale };
        c.flipper(vec3(0.19, -0.015, 0.2), 0.12, 0.12, &[[0.045, 0.0], [0.06, 0.06], [0.05, 0.13], [0.01, 0.22], [-0.055, 0.31], [-0.1, 0.35], [-0.118, 0.34], [-0.1, 0.26], [-0.075, 0.17], [-0.06, 0.08], [-0.05, 0.0]], Foil { sink: 0.04, ..Foil::new(c.n(10, 4, 2), c.n(5, 2, 1), 0.032) }, &skin);
        c.flipper(vec3(-0.29, -0.015, 0.11), 0.55, 0.12, &[[0.035, 0.0], [0.025, 0.07], [-0.02, 0.12], [-0.065, 0.12], [-0.08, 0.06], [-0.05, 0.0]], Foil { sink: 0.04, ..Foil::new(c.n(5, 2, 1), c.n(3, 2, 1), 0.026) }, &skin);
    })
}
