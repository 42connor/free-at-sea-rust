//! What a hand takes from the world, what a hand holds, and the hand itself.
//! Finds lie about the origin: what floats has its waterline at y = 0, the rest stands on it. Tools have the grip at the origin and point along +x.
use crate::{Library, Name, kit::{bits::*, tuft}, shapes::Ink};
use fas_core::ids::*;
use glam::{Mat4, Vec2, Vec3, vec2, vec3};
mod tools;
pub fn add(l: &mut Library) { make(l, jobs(), crate::kit::steps::FINDS); }
fn jobs() -> Vec<Job> {
    let mut jobs: Vec<Job> = vec![];
    for &f in FindKind::ALL { jobs.push(Job { names: vec![Name::Find(f)], far: [10.0, 160.0, 160.0], most: [300, 90, 0], unit: 0.6, ground: false, draw: Box::new(move |p| find(p, f)) }); }
    let held = |names: Vec<Name>, draw: Box<dyn Fn(&mut P) + Send + Sync>| Job { names, far: [6.0, 60.0, 60.0], most: [1200, 300, 0], unit: 0.2, ground: false, draw };
    for &t in Tool::ALL { if t != Tool::Hand { jobs.push(held(vec![Name::Tool(t)], Box::new(move |p| tools::draw(p, t)))); } }
    jobs.push(held(vec![Name::Hand, Name::Tool(Tool::Hand)], Box::new(tools::hand)));
    jobs
}
fn find(p: &mut P, f: FindKind) {
    match f {
        FindKind::Driftwood => driftwood(p), FindKind::Crate => krate(p), FindKind::ScrapPlate => plate(p), FindKind::Drum => drum(p), FindKind::Stone => stone(p), FindKind::Shells => shells(p), FindKind::Oyster => oyster(p),
        FindKind::Kelp => kelp(p), FindKind::OreNodule => ore(p), FindKind::Fruit => fruit(p), FindKind::Page => page(p), FindKind::Bottle => bottle(p), FindKind::Trash => trash(p), FindKind::Cache => cache(p),
    }
}
/// A bleached bough, forked, its broken ends pale; a board and a tag of weed caught on it.
fn driftwood(p: &mut P) {
    let i = wood(0xC9B294);
    let s = if p.lod == 0 { 8 } else { 5 };
    p.keep(|p| {
        p.tube(&[vec3(-0.86, 0.0, 0.1), vec3(-0.45, 0.05, -0.03), vec3(0.0, 0.03, 0.0), vec3(0.42, 0.06, 0.12), vec3(0.88, 0.02, 0.06)], s, |t| 0.085 + 0.05 * (t * PI).sin() - 0.03 * t, i);
        p.tube(&[vec3(-0.1, 0.06, 0.02), vec3(0.14, 0.2, -0.17), vec3(0.4, 0.28, -0.36)], s, |t| 0.065 - 0.035 * t, i.tone(1.05));
    });
    p.keep(|p| p.tube(&[vec3(-0.5, 0.06, 0.0), vec3(-0.62, 0.22, 0.12), vec3(-0.6, 0.36, 0.2)], 5, |t| 0.042 - 0.024 * t, i.tone(0.92)));
    p.near(|p| { p.ball(vec3(0.16, 0.1, 0.1), vec3(0.05, 0.04, 0.03), 4, 7, i.tone(0.6)); p.lump(vec3(-0.3, 0.11, -0.04), vec3(0.15, 0.035, 0.1), 3, 7, 0.24, 2, leaf(0x7E9A4C)); });
    p.at(put(vec3(-0.12, 0.0, 0.3)) * spin(14.0) * Mat4::from_rotation_x(0.07), |p| { p.plank(Vec3::ZERO, vec3(1.05, 0.055, 0.19), 0.016, wood(0xA98058)); p.near(|p| for x in [-0.44, 0.44] { p.nail(vec3(x, 0.028, 0.04), Vec3::Y, 0.018, Ink::metal(c::DARK)); }); });
}
fn krate(p: &mut P) {
    let i = wood(0xD0A56C);
    p.at(put(vec3(0.0, -0.2, 0.0)) * Mat4::from_rotation_z(0.09) * Mat4::from_rotation_x(-0.06), |p| {
        let s = 0.62;
        p.span(Vec3::new(-0.29, 0.02, -0.29), vec3(0.29, s - 0.02, 0.29), 0.0, i.tone(if p.lod > 1 { 0.95 } else { 0.48 }));
        if p.lod > 1 { return; }
        let n = if p.lod == 0 { 4 } else { 2 };
        for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| { for k in 0..n { let h = s / n as f32; p.keep(|p| p.span(vec3(-0.29, h * k as f32 + 0.007, 0.28), vec3(0.29, h * (k + 1) as f32 - 0.007, 0.305), 0.0, i.tone(0.84 + 0.24 * chance(k + a * 4, 6)))); } p.both(|p, q| p.span(vec3(q * 0.23, 0.0, 0.3), vec3(q * 0.32, s, 0.328), 0.01, i.tone(0.8))); }); }
        for k in 0..n { let w = 0.62 / n as f32; p.plank(vec3(0.0, s, -0.31 + w * (k as f32 + 0.5)), vec3(0.62, 0.03, w - 0.012), 0.008, i.tone(0.92 + 0.16 * chance(k, 9))); }
        // Roped, and marked with a red band.
        p.span(vec3(-0.325, 0.26, -0.332), vec3(0.325, 0.36, 0.332), 0.0, wood(0xD9583F));
        p.near(|p| { for x in [-0.13, 0.13] { p.span(vec3(x - 0.014, -0.012, -0.345), vec3(x + 0.014, s + 0.034, 0.345), 0.006, wood(c::ROPE)); } p.ball(vec3(0.13, s + 0.04, 0.05), vec3(0.045, 0.03, 0.04), 4, 7, wood(c::ROPE)); });
    });
}
/// A torn sheet off some hull, painted once, rust at its edges.
fn plate(p: &mut P) {
    let rim = [vec2(-0.46, -0.3), vec2(-0.1, -0.36), vec2(0.2, -0.27), vec2(0.5, -0.34), vec2(0.42, 0.02), vec2(0.52, 0.28), vec2(0.12, 0.34), vec2(-0.14, 0.25), vec2(-0.5, 0.33), vec2(-0.4, 0.04)];
    let up = |q: Vec2| 0.09 + 0.11 * q.x * q.x * q.x.signum() * 2.0 + 0.09 * (q.y * 5.0).sin() * 0.5;
    let ring = |k: f32, d: f32| rim.iter().map(|q| { let q = *q * k; vec3(q.x, up(q) + d, q.y) }).collect::<Vec<_>>();
    let rust = Ink::metal(0xB0643A);
    p.at(Mat4::from_rotation_z(0.12), |p| {
        // A disc in rings: rusty rim, painted field.
        let o = disc(&ring(1.0, 0.0), &ring(0.82, 0.004), 0.03, rust, Ink::metal(0x7FA5AA));
        p.join(&o);
        p.near(|p| for k in 0..5 { let x = -0.32 + 0.16 * k as f32; let q = vec2(x, -0.2); p.ball(vec3(x, up(q) + 0.005, q.y), vec3(0.02, 0.016, 0.02), 4, 6, Ink::metal(0xC9D2D2)); });
        p.at(put(vec3(0.06, up(vec2(0.06, 0.12)) + 0.03, 0.12)) * spin(16.0), |p| p.block(Vec3::ZERO, vec3(0.62, 0.05, 0.055), 0.0, Ink::metal(0x8F9A9C)));
    });
    p.at(put(vec3(-0.22, 0.07, 0.3)) * spin(-28.0) * Mat4::from_rotation_z(0.2), |p| p.keep(|p| p.rod(vec3(-0.28, 0.0, 0.0), vec3(0.3, 0.03, 0.0), 0.034, 0.034, 8, rust.tone(0.86))));
}
/// A thin sheet from two rings of points: a rim of one ink, a field of another, its underside the rim's.
fn disc(rim: &[Vec3], field: &[Vec3], thick: f32, a: Ink, b: Ink) -> fas_draw::MeshData {
    let mut m = crate::shapes::Build::new();
    let n = rim.len().min(field.len());
    let mid = field.iter().copied().sum::<Vec3>() / n.max(1) as f32;
    let d = Vec3::Y * thick;
    let mut tri = |p: Vec3, q: Vec3, r: Vec3, out: Vec3, i: Ink| if (q - p).cross(r - p).dot(out) < 0.0 { m.put_tri(p, r, q, i) } else { m.put_tri(p, q, r, i) };
    for k in 0..n {
        let e = (k + 1) % n;
        tri(mid + d * 1.3, field[k] + d, field[e] + d, Vec3::Y, b); tri(mid, field[k], field[e], -Vec3::Y, a.tone(0.7));
        for (p, q, r) in [(rim[k], rim[e], field[e]), (rim[k], field[e], field[k])] { tri(p + d, q + d, r + d, Vec3::Y, a); tri(p, q, r, -Vec3::Y, a.tone(0.7)); }
        let out = (rim[k] + rim[e]) * 0.5 - mid; let side = (rim[e] - rim[k]).cross(Vec3::Y); let side = if side.dot(out) < 0.0 { -side } else { side };
        tri(rim[k], rim[e], rim[e] + d, side, a.tone(0.8)); tri(rim[k], rim[e] + d, rim[k] + d, side, a.tone(0.8));
    }
    m.mesh()
}
fn drum(p: &mut P) {
    p.at(put(vec3(-0.43, 0.05, 0.0)) * Mat4::from_rotation_z(-PI / 2.0 + 0.1), |p| {
        let i = Ink::sheen(0x3F86B8);
        let s = if p.lod == 0 { 12 } else { 10 };
        if p.lod > 0 { p.keep(|p| p.lathe(&[(0.285, 0.0), (0.285, 0.87)], s, i)); } else { p.keep(|p| p.lathe(&[(0.27, 0.0), (0.285, 0.03), (0.28, 0.26), (0.3, 0.295), (0.28, 0.33), (0.28, 0.54), (0.3, 0.575), (0.28, 0.61), (0.285, 0.84), (0.27, 0.87)], 12, i)); }
        p.keep(|p| p.veneer(|p| p.at(put(vec3(0.0, 0.365, 0.0)), |p| p.lathe_by(&[vec2(0.286, 0.0), vec2(0.286, 0.14)], s, |_| wood(0xF2EDDF)))));
        p.near(|p| { p.drum(vec3(0.13, 0.86, 0.06), 0.045, 0.03, 8, Ink::metal(c::GALV_LT)); p.drum(vec3(-0.16, 0.86, -0.04), 0.028, 0.025, 7, Ink::metal(c::GALV_LT)); p.lump(vec3(0.22, 0.7, 0.14), vec3(0.06, 0.11, 0.1), 3, 7, 0.3, 4, Ink::metal(0xB0643A)); p.lump(vec3(-0.17, 0.15, 0.2), vec3(0.12, 0.08, 0.07), 3, 7, 0.3, 7, Ink::metal(0xB0643A)); });
    });
}
fn stone(p: &mut P) {
    let i = wood(0xA3A199);
    for (k, (at, r)) in [(vec3(0.0, 0.14, 0.0), vec3(0.27, 0.2, 0.23)), (vec3(0.28, 0.09, 0.13), vec3(0.16, 0.13, 0.15)), (vec3(-0.2, 0.07, 0.22), vec3(0.14, 0.1, 0.12)), (vec3(0.1, 0.05, 0.31), vec3(0.08, 0.07, 0.08))].iter().enumerate() { p.lump(*at, *r, if k == 0 { 5 } else { 4 }, if k == 0 { 9 } else { 7 }, 0.17, k as u32 + 3, i.tone([1.0, 0.86, 1.1, 0.94][k])); }
    p.near(|p| p.lump(vec3(-0.07, 0.31, 0.02), vec3(0.12, 0.03, 0.09), 3, 7, 0.25, 8, leaf(0x8FA65A)));
}
/// A fan: ribs spread from a hinge, its edge scalloped. Lies on its back, hinge to -x.
fn scallop(p: &mut P, at: Mat4, r: f32, hue: u32) {
    p.at(at, |p| {
        let n = if p.lod == 0 { 7 } else { 4 };
        let spread = 2.3;
        for k in 0..n {
            let a = (k as f32 / (n - 1) as f32 - 0.5) * spread;
            let w = spread / (n - 1) as f32 * 0.54;
            let l = r * (0.84 + 0.16 * (a * 0.9).cos());
            let pt = |a: f32, d: f32, y: f32| vec3(a.cos() * d - r * 0.4, y, a.sin() * d);
            let row = |d: f32, y: f32, h: f32| vec![pt(a - w, d, y), pt(a, d * 1.03, y + h), pt(a + w, d, y), pt(a, d, y - 0.012)];
            let i = Ink::sheen(hue).tone(if k % 2 == 0 { 1.0 } else { 0.86 });
            p.skinned(&[row(r * 0.1, r * 0.16, r * 0.05), row(l * 0.6, r * 0.3, r * 0.08), row(l, r * 0.06, r * 0.07)], |j, _| if j == 0 { i.tone(1.12) } else { i });
        }
        p.block(vec3(-r * 0.36, r * 0.13, 0.0), vec3(r * 0.22, r * 0.12, r * 0.6), 0.0, Ink::sheen(hue).tone(0.84));
    });
}
fn shells(p: &mut P) {
    scallop(p, put(vec3(0.02, 0.0, 0.06)) * spin(20.0), 0.2, 0xF2B79A);
    scallop(p, put(vec3(-0.2, 0.0, -0.12)) * spin(150.0) * Mat4::from_rotation_z(0.12), 0.14, 0xE98C86);
    // A whelk on its side, whorl on whorl, and a small pale spiral.
    for (at, yaw, r, hue) in [(vec3(0.2, 0.075, -0.17), 35.0, 0.085, 0xF3E3C6), (vec3(-0.16, 0.045, 0.2), -70.0, 0.05, 0xC9A0B8)] {
        p.at(put(at) * spin(yaw) * Mat4::from_rotation_z(-PI / 2.0 + 0.12), |p| { let i = Ink::sheen(hue); p.lathe_by(&[vec2(0.0, -r * 1.7), vec2(r * 0.34, -r * 1.5), vec2(r * 0.95, -r * 0.4), vec2(r, r * 0.1), vec2(r * 0.66, r * 0.42), vec2(r * 0.72, r * 0.6), vec2(r * 0.44, r * 0.96), vec2(r * 0.48, r * 1.12), vec2(r * 0.24, r * 1.45), vec2(0.0, r * 2.0)], 9, |k| if k % 2 == 1 { i } else { i.tone(0.82) }); });
        p.at(put(at) * spin(yaw), |p| p.near(|p| p.ball(vec3(-r * 0.6, r * 0.1, r * 0.72), vec3(r * 0.8, r * 0.4, r * 0.34), 4, 8, Ink::sheen(0xF08F7C))));
    }
}
fn oyster(p: &mut P) {
    let i = wood(0x9A948C);
    p.lump(vec3(0.0, 0.05, 0.0), vec3(0.24, 0.07, 0.19), 4, 10, 0.2, 5, i);
    p.keep(|p| p.drum(vec3(0.0, 0.085, 0.0), 0.165, 0.035, 12, Ink::sheen(0xF3E6E6)));
    p.ball(vec3(-0.02, 0.12, 0.02), vec3(0.11, 0.025, 0.085), 5, 9, Ink::sheen(0xE3CFC2));
    p.ball(vec3(0.05, 0.15, 0.04), Vec3::splat(0.036), 7, 10, Ink::sheen(0xFFF6F2));
    // The upper shell, standing open on its hinge.
    p.at(put(vec3(-0.17, 0.09, 0.0)) * Mat4::from_rotation_z(1.05), |p| { p.lump(vec3(0.19, 0.025, 0.0), vec3(0.22, 0.05, 0.18), 4, 10, 0.2, 9, i.tone(1.06)); p.at(put(vec3(0.19, -0.034, 0.0)), |p| p.keep(|p| p.drum(Vec3::ZERO, 0.15, 0.03, 12, Ink::sheen(0xE6DDEA)))); });
    p.near(|p| for k in 0..3 { p.lump(vec3(0.2 + 0.05 * k as f32, 0.03, -0.14 + 0.1 * k as f32), vec3(0.07, 0.035, 0.05), 3, 6, 0.22, k, i.tone(0.82 + 0.1 * k as f32)); });
}
fn kelp(p: &mut P) {
    let (a, b) = (Ink::new(0x5E7A34, fas_draw::Mat::Weed).sway(0.3), Ink::new(0xA9B04C, fas_draw::Mat::Weed).sway(0.3));
    p.lump(vec3(0.0, 0.05, 0.0), vec3(0.16, 0.08, 0.15), 3, 8, 0.25, 3, wood(0x7C6A42));
    let n = if p.lod == 0 { 8 } else { 5 };
    for k in 0..n {
        let d = around(k, n, 1.0);
        let h = 0.75 + 0.5 * chance(k, 2);
        let line: Vec<(Vec3, f32)> = (0..=4).map(|j| { let t = j as f32 / 4.0; (d * (0.06 + 0.34 * t * t + 0.05 * (t * 8.0 + k as f32).sin()) + Vec3::Y * (0.05 + h * t), 0.075 * (0.5 + 1.2 * t * (1.0 - t) * 2.0) * (1.0 - t * t * 0.8)) }).collect();
        p.blade(&line, d.cross(Vec3::Y).normalize_or(Vec3::X), 0.25, a.tone(grain(k, 0.88, 1.06)), b.tone(grain(k, 0.9, 1.05)));
        p.near(|p| p.ball(line[1].0 + d * 0.035, vec3(0.028, 0.038, 0.028), 4, 6, Ink::new(0xD0C060, fas_draw::Mat::Weed).sway(0.3)));
    }
}
fn ore(p: &mut P) {
    let i = wood(0x6E6670);
    p.lump(vec3(0.0, 0.13, 0.0), vec3(0.25, 0.18, 0.22), 5, 9, 0.17, 4, i);
    p.lump(vec3(0.25, 0.07, -0.1), vec3(0.14, 0.1, 0.13), 4, 7, 0.18, 8, i.tone(0.86));
    p.lump(vec3(-0.17, 0.06, 0.2), vec3(0.12, 0.09, 0.11), 4, 7, 0.18, 9, i.tone(1.12));
    // Metal showing: copper, and one seam of green.
    for k in 0..if p.lod == 0 { 9 } else { 4 } { let d = (around(k, if p.lod == 0 { 9 } else { 4 }, 1.0) + Vec3::Y * (0.2 + 0.9 * chance(k, 1))).normalize(); let at = vec3(0.0, 0.13, 0.0) + d * vec3(0.225, 0.165, 0.2); p.lump(at, Vec3::splat(0.035 + 0.025 * chance(k, 2)), 3, 5, 0.22, k as u32, if k % 3 == 2 { Ink::sheen(0x4FB09A) } else { Ink::metal(0xE89A4C) }); }
}
fn fruit(p: &mut P) {
    // Mangoes and a coconut under a leaf.
    for (k, (at, hue)) in [(vec3(0.07, 0.075, 0.09), 0xF09A3E), (vec3(-0.1, 0.07, 0.07), 0xE5663A), (vec3(0.0, 0.17, 0.02), 0xF4B942)].iter().enumerate() { p.at(put(*at) * spin(70.0 * k as f32) * Mat4::from_rotation_z(0.3), |p| { p.ball(Vec3::ZERO, vec3(0.1, 0.078, 0.076), 7, 10, Ink::sheen(*hue)); p.near(|p| p.rod(vec3(0.09, 0.02, 0.0), vec3(0.13, 0.035, 0.0), 0.009, 0.007, 4, wood(0x6B4A32))); }); }
    p.ball(vec3(0.02, 0.11, -0.16), vec3(0.12, 0.11, 0.115), 7, 11, wood(0x8A5E3C));
    p.near(|p| for k in 0..3 { p.ball(vec3(0.02, 0.15, -0.16) + (around(k, 3, 0.03) + Vec3::Y * 0.072), Vec3::splat(0.013), 3, 6, wood(0x4A3222)); });
    for (a, l) in [(200.0, 0.34), (330.0, 0.28)] { p.at(spin(a), |p| p.blade(&[(vec3(0.02, 0.2, 0.0), 0.02), (vec3(l * 0.45, 0.25, 0.0), 0.07), (vec3(l, 0.08, 0.0), 0.012)], Vec3::Z, 0.3, leaf(c::LEAF_DK), leaf(0x8DB859))); }
}
/// A leaf of somebody's log, weighted with a pebble, its corner lifting.
fn page(p: &mut P) {
    let paper = wood(0xF6EBCB);
    p.at(spin(18.0), |p| {
        let n = 5;
        let row = |z: f32| (0..=n).map(|k| { let x = -0.15 + 0.3 * k as f32 / n as f32; vec3(x, 0.02 + 0.9 * (x * 0.5 + z * 0.4).max(0.0).powi(2) + 0.006 * (x * 40.0).sin(), z) }).collect::<Vec<_>>();
        let rows = if p.lod == 0 { vec![row(0.21), row(0.07), row(-0.07), row(-0.21)] } else { vec![row(0.21), row(-0.21)] };
        p.keep(|p| p.sheet(&rows, Vec3::Y, 0.008, |k| paper.tone(if k % 2 == 0 { 1.0 } else { 0.96 })));
        p.near(|p| for k in 0..6 { let z = -0.15 + 0.05 * k as f32; let w = 0.2 - 0.05 * chance(k, 3); p.block(vec3(-0.12 + w * 0.5, 0.028, z), vec3(w, 0.008, 0.011), 0.0, wood(0x5A6E8C)); });
        p.near(|p| p.hoop_of(vec3(0.05, 0.034, 0.14), 0.035, 0.006, 0.005, 12, 4, wood(0xC24F36)));
        p.lump(vec3(-0.1, 0.045, -0.15), vec3(0.055, 0.035, 0.045), 4, 7, 0.14, 2, wood(0x8F9AA0));
    });
}
fn bottle(p: &mut P) {
    p.at(put(vec3(0.0, 0.015, 0.0)) * Mat4::from_rotation_z(-PI / 2.0 + 0.22), |p| {
        p.lathe_at(vec3(0.0, -0.2, 0.0), &[(0.06, 0.0), (0.072, 0.015), (0.072, 0.21), (0.03, 0.29), (0.028, 0.36), (0.036, 0.365), (0.036, 0.385)], 12, glass(0x8FD0B4));
        p.keep(|p| { p.lathe_at(vec3(0.0, -0.17, 0.0), &[(0.034, 0.0), (0.034, 0.21)], 8, wood(0xF8EED2)); p.hoop_of(vec3(0.0, -0.07, 0.0), 0.036, 0.006, 0.012, 10, 4, wood(0xC24F36)); p.lathe_at(vec3(0.0, 0.17, 0.0), &[(0.022, 0.0), (0.026, 0.06)], 8, wood(0xC79A5E)); });
    });
}
/// A raft of the world's leavings: a net with floats, a jug, a lid, a can.
fn trash(p: &mut P) {
    p.lump(vec3(0.0, 0.0, 0.0), vec3(0.4, 0.09, 0.32), 4, 10, 0.2, 6, wood(0x5FA096).tone(0.85));
    let n = if p.lod == 0 { 7 } else { 3 };
    for k in 0..n { let a = around(k, n, 0.4); let b = -around(k, n, 0.34) + a.cross(Vec3::Y) * 0.7; p.tube(&[a + Vec3::Y * 0.02, (a + b) * 0.5 + Vec3::Y * 0.11, b + Vec3::Y * 0.02], 4, |_| 0.011, wood(0x78B8AC)); }
    p.at(put(vec3(0.16, 0.12, 0.04)) * spin(30.0) * Mat4::from_rotation_z(1.2), |p| { p.lathe_at(vec3(0.0, -0.13, 0.0), &[(0.085, 0.0), (0.095, 0.03), (0.095, 0.17), (0.035, 0.24), (0.03, 0.28)], 9, Ink::sheen(0xF2F0E8)); p.drum(vec3(0.0, 0.14, 0.0), 0.04, 0.03, 8, wood(0xD9583F)); });
    p.at(put(vec3(-0.2, 0.1, 0.1)) * Mat4::from_rotation_z(-1.3) * Mat4::from_rotation_x(0.3), |p| { p.drum(Vec3::ZERO, 0.055, 0.17, 10, Ink::metal(0xD4DADE)); p.hoop_of(vec3(0.0, 0.085, 0.0), 0.054, 0.006, 0.05, 10, 4, wood(0xE8A33A)); });
    p.at(put(vec3(-0.02, 0.1, -0.2)) * Mat4::from_rotation_x(0.35), |p| p.drum(Vec3::ZERO, 0.11, 0.02, 12, Ink::sheen(0x4F86C0)));
    for (x, z) in [(0.34, -0.14), (-0.36, -0.1), (0.04, 0.32)] { p.ball(vec3(x, 0.05, z), vec3(0.065, 0.05, 0.05), 4, 7, wood(0xF07A35)); }
}
/// A sealed case somebody meant to come back for.
fn cache(p: &mut P) {
    let i = wood(0xE39A34);
    let dark = Ink::metal(0x4A5157);
    p.span(vec3(-0.4, 0.0, -0.26), vec3(0.4, 0.28, 0.26), 0.04, i);
    p.span(vec3(-0.41, 0.29, -0.27), vec3(0.41, 0.43, 0.27), 0.045, i.tone(1.08));
    p.keep(|p| p.span(vec3(-0.385, 0.27, -0.245), vec3(0.385, 0.3, 0.245), 0.0, dark));
    for x in [-0.22, 0.22] { p.span(vec3(x - 0.035, -0.005, -0.28), vec3(x + 0.035, 0.445, 0.28), 0.012, i.tone(0.8)); p.block(vec3(x, 0.285, 0.285), vec3(0.09, 0.12, 0.03), 0.01, dark); }
    p.near(|p| { p.tube(&[vec3(-0.09, 0.2, 0.26), vec3(-0.08, 0.2, 0.31), vec3(0.08, 0.2, 0.31), vec3(0.09, 0.2, 0.26)], 6, |_| 0.014, dark); p.block(vec3(0.0, 0.436, 0.0), vec3(0.24, 0.006, 0.24), 0.0, wood(0xF6F0DE)); for k in 0..3 { p.block(vec3(-0.01 * k as f32, 0.441, -0.06 + 0.06 * k as f32), vec3(0.17 - 0.03 * k as f32, 0.006, 0.022), 0.0, wood(0x2F7F88)); } });
    p.near(|p| tuft(p, vec3(0.36, 0.0, 0.26), 0.14, 0.16, 5, leaf(c::LEAF_DK), leaf(0x8DB859)));
    p.lump(vec3(-0.38, 0.02, 0.2), vec3(0.13, 0.05, 0.12), 3, 7, 0.2, 3, wood(0xE6D2A4));
}

/// Budgets, sizes, and the sheets to look at.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::look;
    fn lib() -> Library { let mut l = Library::default(); add(&mut l); l }
    #[test]
    fn sound() { let l = lib(); look::sound(&jobs(), crate::kit::steps::FINDS, &l, |_| false); }
    #[test] #[ignore]
    fn clock() { look::clock("finds", &jobs(), crate::kit::steps::FINDS); }
    #[test] #[ignore]
    fn steps() { look::steps("FINDS", &jobs()); }
    #[test]
    fn all_there_and_handy() {
        let l = lib();
        for &f in FindKind::ALL { assert!(l.has(Name::Find(f)), "{f:?}"); let (a, b) = l.mesh(l.get(Name::Find(f))).unwrap().bounds(); let s = (b - a).max_element(); assert!((0.3..2.1).contains(&s) && a.y > -0.35, "{f:?} {a} {b}"); }
        for &t in Tool::ALL { assert!(l.has(Name::Tool(t)), "{t:?}"); let (a, b) = l.mesh(l.get(Name::Tool(t))).unwrap().bounds(); assert!(a.x < 0.06 && b.x > 0.0 && (b - a).max_element() < 2.1, "{t:?} {a} {b}"); }
        assert!(l.has(Name::Hand));
    }
    #[test]
    fn painted() {
        let l = lib();
        let f: Vec<Name> = FindKind::ALL.iter().map(|&f| Name::Find(f)).collect();
        look::sheet("finds.png", &look::row(&l, &f, 380, 32.0, 24.0, 0), 380, 5);
        look::sheet("finds-lod1.png", &look::row(&l, &f, 200, 32.0, 24.0, 1), 200, 5);
        let t: Vec<Name> = Tool::ALL.iter().map(|&t| Name::Tool(t)).collect();
        let hand = l.mesh(l.get(Name::Hand)).unwrap();
        let cells: Vec<_> = t.iter().map(|&n| { let mut v = vec![(l.mesh(l.get(n)).unwrap(), Mat4::from_translation(Vec3::Y * 0.8), Vec3::ONE)]; if n != Name::Tool(Tool::Hand) { v.push((hand, Mat4::from_translation(Vec3::Y * 0.8), vec3(0.8, 0.58, 0.44))); } look::picture(&v, 470, 35.0, 22.0, None) }).collect();
        look::sheet("tools.png", &cells, 470, 4);
    }
    #[test]
    fn quick() { look::table(&lib()); for _ in 0..3 { let t = std::time::Instant::now(); let l = lib(); let a = t.elapsed(); let v: usize = l.models.iter().flat_map(|m| &m.lods).map(|m| m.0.verts.len()).sum(); println!("finds: {} models, {v} corners, {a:?}", l.models.len()); } }
}
