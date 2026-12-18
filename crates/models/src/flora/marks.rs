//! Landmarks, at the size such things are. Each stands on y = 0 and goes a little under it; wrecks lie as they settled.
use super::small::{frozen, spike};
use super::tools::*;
use crate::shapes::{Build, Ink};
use fas_draw::{Mat, MeshData, hex};
use glam::{EulerRot, Mat4, Quat, Vec3, vec3};

fn by<T: Copy>(lod: u8, of: [T; 3]) -> T { of[lod.min(2) as usize] }
fn turned_to(yaw: f32, at: Vec3) -> Mat4 { Mat4::from_rotation_translation(Quat::from_rotation_y(-yaw), at) }
fn box_(b: Build, mid: Vec3, size: Vec3, bevel: f32, lod: u8, i: Ink) -> Build { b.cube(mid, size, if lod == 0 && bevel >= 0.08 { bevel } else { 0.0 }, i) }
/// A flat panel let into a wall, seen only from the side `out` looks to: windows, doors, hatches.
fn panel(mut b: Build, mid: Vec3, out: Vec3, wide: f32, high: f32, i: Ink) -> Build { let (s, u) = (Vec3::Y.cross(out) * wide * 0.5, Vec3::Y * high * 0.5); b.put_quad(mid - s - u, mid + s - u, mid + s + u, mid - s + u, i); b }
/// A stay, a post, a stanchion: thin, and its ends not worth closing.
fn stick(b: Build, a: Vec3, e: Vec3, ra: f32, rb: f32, i: Ink) -> Build { tube(b, &[a, e], 3, |t, _| ra + (rb - ra) * t, |_, _| i) }
/// A round rail: `r` across, its posts and two rings.
fn rail(mut b: Build, y: f32, r: f32, high: f32, posts: u32, lod: u8, i: Ink) -> Build {
    if lod >= 2 { return b; }
    for k in 0..posts { let p = round(k as f32 / posts as f32 * TAU) * r + Vec3::Y * y; b = stick(b, p, p + Vec3::Y * high, 0.045, 0.045, i); }
    for h in by(lod, [&[1.0f32, 0.55][..], &[1.0][..], &[][..]]) {
        for k in 0..posts { let p = |k: u32| round(k as f32 / posts as f32 * TAU) * r + Vec3::Y * (y + high * h); b = stick(b, p(k), p(k + 1), 0.04, 0.04, i); }
    }
    b
}
/// 31 m from the rock to the finial. 0 white with red bands, 1 grey stone with a keeper's cottage at its foot.
pub fn lighthouse(v: u8, lod: u8) -> MeshData {
    let (white, red, dark) = if v == 0 { (Ink::matte(0xf0efe9), Ink::matte(0xc2372b), Ink::matte(0x2a2d31)) } else { (Ink::matte(0xb5ada0), Ink::matte(0x9c9488), Ink::matte(0x274a43)) };
    let stone = Tones::new(0x5d5953, 0x938d83, 0xbdb6aa);
    let sides = by(lod, [22, 10, 6]);
    let wall = |y: f32| { let q = y / 23.0; 3.5 - 1.35 * q.powf(0.75) };
    let mut b = Build::new();
    b = b.lathe(&[v2(4.9, -1.5), v2(4.7, 0.5), v2(4.5, 0.7), v2(0.0, 0.7)], sides, Ink::lin(stone.face, Mat::Matte));
    let bands = [0.7f32, 5.2, 9.6, 14.0, 18.4, 22.6];
    for (k, w) in bands.windows(2).enumerate() {
        let line = [v2(wall(w[0]), w[0]), v2(wall(w[1]), w[1])];
        b = b.lathe(&line, sides, if k % 2 == 1 { red } else { white });
        if v == 1 && lod == 0 { b = b.lathe(&[v2(wall(w[1]), w[1] - 0.12), v2(wall(w[1]) + 0.09, w[1] - 0.04), v2(wall(w[1]) - 0.1, w[1] + 0.07)], sides, Ink::lin(stone.tip, Mat::Matte)); }
    }
    // The gallery on its flare, and the lantern over it.
    b = b.lathe(&[v2(2.15, 22.4), v2(2.4, 23.0), v2(3.2, 23.8), v2(3.3, 23.85), v2(3.3, 24.15), v2(0.0, 24.15)], sides, if v == 0 { white } else { Ink::lin(stone.tip, Mat::Matte) });
    b = rail(b, 24.15, 3.1, 1.05, by(lod, [14, 8, 0]), lod, dark);
    b = b.lathe(&[v2(1.75, 24.1), v2(1.75, 25.0), v2(1.85, 25.0), v2(1.85, 25.12), v2(0.0, 25.12)], sides, white);
    b = if lod < 2 { b.ball(Vec3::Y * 26.25, vec3(0.6, 0.85, 0.6), by(lod, [5, 3, 2]), by(lod, [8, 5, 4]), Ink::new(0xffe2a0, Mat::Lamp)) } else { b.lathe(&[v2(1.5, 25.1), v2(1.5, 27.4)], sides, Ink::new(0xffe2a0, Mat::Lamp)) };
    let panes = by(lod, [10u32, 6, 4]);
    if lod < 2 {
        let p = |k: u32, y: f32, r: f32| round(k as f32 / panes as f32 * TAU) * r + Vec3::Y * y;
        for k in 0..panes {
            b.put_quad(p(k + 1, 25.12, 1.68), p(k, 25.12, 1.68), p(k, 27.4, 1.68), p(k + 1, 27.4, 1.68), Ink::new(0xcfe6ea, Mat::Glass));
            b = stick(b, p(k, 25.1, 1.72), p(k, 27.45, 1.72), 0.055, 0.055, dark);
            if lod == 0 { b = stick(b, p(k, 26.25, 1.72), p(k + 1, 26.25, 1.72), 0.035, 0.035, dark); }
        }
    }
    b = b.lathe(&[v2(1.6, 27.35), v2(2.05, 27.4), v2(2.05, 27.6), v2(1.35, 28.5), v2(0.45, 29.2), v2(0.32, 29.3), v2(0.32, 29.7), v2(0.0, 29.85)], sides, if v == 0 { red } else { dark });
    if lod < 2 { b = b.bar(Vec3::Y * 29.8, Vec3::Y * 31.0, 0.06, 0.03, 5, dark); }
    // The door to +x, its steps, and windows climbing round with the stair.
    b = box_(b, vec3(wall(2.0) - 0.05, 1.95, 0.0), vec3(0.5, 2.5, 1.5), 0.08, lod, Ink::lin(stone.tip, Mat::Matte));
    b = box_(b, vec3(wall(2.0) + 0.14, 1.85, 0.0), vec3(0.2, 2.1, 1.05), 0.03, lod, dark);
    if lod == 0 { for k in 0..4 { b = box_(b, vec3(4.1 + 0.42 * k as f32, 0.6 - 0.24 * k as f32, 0.0), vec3(0.8, 0.24, 2.2), 0.04, lod, Ink::lin(stone.at(0.6), Mat::Matte)); } }
    for k in 0..5 {
        let (a, y) = (k as f32 * 1.9 + 1.2, 5.0 + 3.7 * k as f32);
        b = b.within(turned_to(a, round(a) * wall(y) + Vec3::Y * y), |mut b| { if lod < 2 { b = box_(b, Vec3::ZERO, vec3(0.24, 1.25, 0.85), 0.0, lod, Ink::lin(stone.tip, Mat::Matte)); } panel(b, Vec3::X * 0.18, Vec3::X, 0.55, 0.95, Ink::new(0xffd48a, Mat::Lamp)) });
    }
    if v == 1 { b = cottage(b, turned_to(1.2, vec3(2.5, 0.0, 8.4)), lod); }
    open(b.mesh(), |p, n| (0.62 + 0.38 * smooth(-0.5, 3.0, p.y)) * (0.8 + 0.2 * smooth(-0.7, 0.2, n.y)) * if p.y > 22.3 && p.y < 23.7 { 0.7 } else { 1.0 })
}
/// A stone cottage 7 by 4.6 m with a slate roof, its door to +x.
fn cottage(b: Build, at: Mat4, lod: u8) -> Build {
    let (wall, slate, trim) = (Ink::matte(0xe4ddcd), Tones::new(0x3a4048, 0x565e68, 0x7a828c), Ink::matte(0x7a756b));
    b.within(at, |mut b| {
        b = box_(b, vec3(0.0, 0.1, 0.0), vec3(5.0, 1.0, 7.4), 0.08, lod, trim);
        b = box_(b, vec3(0.0, 1.7, 0.0), vec3(4.6, 2.8, 7.0), 0.05, lod, wall);
        for s in [1.0f32, -1.0] { let (e, r) = (vec3(2.3 * s, 3.1, 0.0), vec3(0.0, 5.0, 0.0)); let z = Vec3::Z * 3.5; if s > 0.0 { b.put_tri(e + z, r + z, vec3(-2.3, 3.1, 3.5), wall); b.put_tri(e - z, vec3(-2.3, 3.1, -3.5), r - z, wall); }
            let rows = by(lod, [5, 1, 1]);
            for k in 0..rows { let (q0, q1) = (k as f32 / rows as f32, (k + 1) as f32 / rows as f32); let o = vec3(0.3 * s, 0.22, 0.0); let p = |q: f32, z: f32, up: f32| (e + o * (1.0 - q) - Vec3::Y * 0.28 * (1.0 - q)).lerp(r + Vec3::Y * 0.2, q) + vec3(0.0, up, z); let z = 3.8; let i = Ink::lin(slate.at(0.3 + 0.15 * (k % 3) as f32), Mat::Matte); let (a, c, d, f) = (p(q0, z, 0.0), p(q0, -z, 0.0), p(q1, -z, 0.0), p(q1, z, 0.0)); if s > 0.0 { b.put_quad(a, c, d, f, i) } else { b.put_quad(c, a, f, d, i) } } }
        b = box_(b, vec3(0.0, 5.1, 2.5), vec3(0.8, 1.6, 0.8), 0.04, lod, trim);
        b = box_(b, vec3(2.32, 1.5, 0.0), vec3(0.14, 2.1, 1.0), 0.03, lod, Ink::matte(0x2f5f72));
        for z in [-2.1f32, 2.1] { b = box_(b, vec3(2.32, 1.9, z), vec3(0.12, 1.2, 1.2), 0.03, lod, trim); b = panel(b, vec3(2.41, 1.9, z), Vec3::X, 0.95, 0.95, Ink::new(0xffd48a, Mat::Lamp)); }
        b
    })
}
/// Somebody's camp. 0 a canvas tent by a ring of stones, 1 an upturned boat for a roof and a rag on a pole.
pub fn camp(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(4100 + v as u32);
    let (canvas, shade, wood, old) = (Ink::new(0xe8e1cc, Mat::Cloth), Ink::new(0xb8b09a, Mat::Cloth), Ink::matte(0xa87f4f), Ink::matte(0x7a5a38));
    let mut b = Build::new();
    if v == 0 {
        let (h, w, d) = (1.85, 1.35, 1.5);
        for s in [1.0f32, -1.0] {
            let n = by(lod, [4, 1, 1]);
            for k in 0..n { let p = |k: i32, q: f32| { let z = -d + 2.0 * d * k as f32 / n as f32; vec3(z, h * (1.0 - q) - 0.1 * (1.0 - (z / d).powi(2)) * (1.0 - q), s * (w * q - 0.16 * (q * 3.1).sin().max(0.0))) }; for (q0, q1) in [(0.0, 0.5), (0.5, 1.0)] { let (a, c, e, f) = (p(k, q0), p(k + 1, q0), p(k + 1, q1), p(k, q1)); let i = if (k + (q0 * 2.0) as i32) % 2 == 0 { canvas } else { canvas.tone(0.93) }; if s > 0.0 { b.put_quad(f, e, c, a, i) } else { b.put_quad(a, c, e, f, i) } } }
            // A flap tied back at the open end, and the closed end behind.
            let (top, foot) = (vec3(d, h, 0.0), vec3(d + 0.05, 0.0, s * w)); let tie = vec3(d + 0.15, 0.75, s * w * 0.55); if s > 0.0 { b.put_tri(top, tie, foot, shade); b.put_tri(vec3(-d, h, 0.0), vec3(-d, 0.0, w), vec3(-d, 0.0, -w), shade); } else { b.put_tri(top, foot, tie, shade); }
            if lod == 0 { for x in [-d, d] { let peg = vec3(x * 1.15, 0.0, s * (w + 0.75)); b = stick(b, vec3(x, h * 0.55, s * w * 0.48), peg, 0.014, 0.014, Ink::matte(0xd1b885)); b = stick(b, peg - Vec3::Y * 0.1, peg + vec3(0.0, 0.16, s * 0.06), 0.025, 0.02, old); } }
        }
        b = b.bar(vec3(d, -0.1, 0.0), vec3(d, h + 0.12, 0.0), 0.035, 0.03, 5, wood).bar(vec3(-d, -0.1, 0.0), vec3(-d, h + 0.12, 0.0), 0.035, 0.03, 5, wood);
        if lod == 0 { b = b.cube(vec3(0.0, 0.09, 0.45), vec3(1.9, 0.16, 0.65), 0.05, Ink::matte(0x8c3a2e)).bar(vec3(-0.85, 0.24, 0.16), vec3(-0.85, 0.24, 0.74), 0.11, 0.11, 7, Ink::matte(0xd8cfb8)); }
    } else {
        // The boat on its trestles, keel up.
        let n = by(lod, [8, 5, 3]); let half = |t: f32| 0.82 * (1.0 - t.abs().powf(2.6)).max(0.0).powf(0.7);
        let hull = |b: &mut Build, t0: f32, t1: f32, i: Ink| { for s in [1.0f32, -1.0] { for (q0, q1) in [(0.0f32, 0.45f32), (0.45, 0.8), (0.8, 1.0)] { let p = |t: f32, q: f32| vec3(t * 2.3, 1.1 + 0.62 * (1.0 - q * q) + 0.1 * t * t, s * half(t) * q.sqrt()); let (a, c, e, f) = (p(t0, q0), p(t1, q0), p(t1, q1), p(t0, q1)); let i = i.tone(0.9 + 0.2 * q0); if s > 0.0 { b.put_quad(f, e, c, a, i); b.put_quad(a, c, e, f, old); } else { b.put_quad(a, c, e, f, i); b.put_quad(f, e, c, a, old); } } } };
        for k in 0..n { let t = |k: i32| -0.97 + 1.94 * k as f32 / n as f32; hull(&mut b, t(k), t(k + 1), if k == 0 || k == n - 1 { Ink::matte(0xd9d4c6) } else { Ink::matte(0x5f8794) }); }
        b = b.cube(vec3(0.0, 1.76, 0.0), vec3(3.9, 0.09, 0.07), 0.0, old);
        for x in [-1.3f32, 1.3] { for s in [1.0f32, -1.0] { b = b.bar(vec3(x, -0.1, s * 0.95), vec3(x, 1.35, s * 0.4), 0.045, 0.04, 5, wood); } }
        b = b.bar(vec3(2.6, -0.2, 1.4), vec3(2.75, 2.9, 1.45), 0.045, 0.03, 5, old);
        let i = |s: f32| Ink::new(0xb83a2c, Mat::Cloth).sway(s); ribbon(&mut b, &[vec3(2.74, 2.65, 1.45), vec3(3.15, 2.6, 1.55), vec3(3.55, 2.45, 1.4), vec3(3.8, 2.3, 1.6)], Vec3::Y, |q| 0.2 - 0.06 * q, |_| Vec3::Z, |q| i(q));
        if lod == 0 { b = b.bar(vec3(-0.9, 0.06, 1.5), vec3(1.4, 0.1, 1.75), 0.025, 0.025, 5, wood).cube(vec3(1.6, 0.11, 1.78), vec3(0.55, 0.03, 0.17), 0.0, wood); }
    }
    // The fire: a ring of stones, ash, black ends and a pot; a log to sit on; a crate and a lantern.
    let f = vec3(3.2, 0.0, if v == 0 { 0.3 } else { -1.3 });
    for k in 0..by(lod, [9, 5, 0]) { let r = l.r(0.11, 0.17); let mut s = stone(&mut l, 0, 3, 0.75, 0.05, vec3(r, r * 0.75, r)); for p in &mut s.0 { *p += f + round(k as f32 / by(lod, [9.0, 5.0, 1.0]) * TAU) * 0.52 + Vec3::Y * r * 0.4; } let c = hex(0x77726a) * l.r(0.8, 1.15); b = solid(b, &s, 40.0, |_, n| Ink::lin(c * (0.8 + 0.2 * n.y), Mat::Matte)); }
    b = b.drum(f - Vec3::Y * 0.05, 0.44, 0.08, 9, Ink::matte(0x55524e));
    if lod < 2 { for k in 0..4 { let a = k as f32 * 1.6 + 0.3; b = b.bar(f + round(a) * 0.4 + Vec3::Y * 0.05, f - round(a) * 0.08 + Vec3::Y * 0.3, 0.05, 0.035, 5, Ink::matte(0x211d1b)); } }
    b = pipe(b, &[f + vec3(0.5, 0.17, 1.2), f + vec3(-0.5, 0.18, 1.5), f + vec3(-1.3, 0.16, 1.45)], by(lod, [7, 5, 4]), |t, _| 0.19 - 0.03 * t, |_, k| Ink::matte(if k % 2 == 0 { 0x8a7860 } else { 0x6e5c48 }));
    let c = f + vec3(-1.6, 0.0, -1.5);
    b = box_(b, c + Vec3::Y * 0.27, vec3(0.75, 0.54, 0.55), 0.03, lod, wood);
    if lod == 0 { for x in [-0.28f32, 0.28] { b = b.cube(c + vec3(x, 0.27, 0.0), vec3(0.09, 0.58, 0.59), 0.012, old); } b = b.drum(c + vec3(0.1, 0.56, 0.05), 0.07, 0.04, 8, Ink::metal(0x4a5159)).drum(c + vec3(0.1, 0.6, 0.05), 0.05, 0.13, 8, Ink::new(0xffcf82, Mat::Lamp)).drum(c + vec3(0.1, 0.73, 0.05), 0.07, 0.05, 8, Ink::metal(0x4a5159)); }
    grounded(b.mesh(), 0.55, 0.7)
}
fn marble(seed: f32) -> Tones { if (seed as i32) % 2 == 0 { Tones::new(0x8f9488, 0xcdcabb, 0xf1eee3) } else { Tones::new(0x84928c, 0xbcc6bf, 0xe6ebe4) } }
/// A fluted column on its base, `tall` to the top of its capital, or broken off at `tall`.
fn pillar(mut b: Build, foot: Vec3, tall: f32, r: f32, whole: bool, seed: f32, lod: u8) -> Build {
    let t = marble(seed);
    let i = |c: f32| Ink::lin(t.at(c), Mat::Matte);
    if lod > 2 { return tube(b, &[foot, foot + Vec3::Y * tall], 5, |t, _| r * (1.1 - 0.16 * t), |q, _| i(0.45 + 0.2 * q as f32)); }
    let (sides, n) = (by(lod, [24u32, 10, 6]), by(lod, [3usize, 1, 1]));
    if lod < 2 { b = box_(b, foot + Vec3::Y * r * 0.15, vec3(r * 2.9, r * 0.5, r * 2.9), r * 0.08, lod, i(0.45)); }
    b.within(put(foot), |mut b| {
        if lod < 1 { b = b.lathe(&[v2(r * 1.35, r * 0.4), v2(r * 1.42, r * 0.55), v2(r * 1.35, r * 0.72), v2(r * 1.1, r * 0.8)], sides / 2, i(0.7)); }
        let (y0, y1) = (if lod < 2 { r * 0.75 } else { 0.0 }, if whole { tall - r * 1.1 } else { tall });
        let line: Vec<_> = (0..=n).map(|k| { let q = k as f32 / n as f32; v2(r * (1.0 + 0.03 * (q * 3.14).sin() - 0.16 * q), y0 + (y1 - y0) * q) }).collect();
        // Every other corner set in: twelve flutes.
        let flute = |a: f32| if lod == 0 { 1.0 - 0.04 * (1.0 + (a * 12.0).cos()) } else { 1.0 };
        let jag = |a: f32, y: f32| if !whole && y > y1 - 0.01 { 0.82 + 0.16 * (a * 2.0 + seed).sin() } else { 1.0 };
        b = turned(b, &line, sides, |a, y| flute(a) * jag(a, y), |q, k| { let y = q as f32 / n as f32; i(0.42 + 0.22 * y + if lod == 0 && k % 2 == 0 { -0.16 } else { 0.06 } + 0.12 * wob(vec3(k as f32 * 0.5, q as f32 * 1.4, seed), 1.0)) });
        if whole { let cap = [v2(r * 0.84, y1 - r * 0.1), v2(r * 0.95, y1), v2(r * 1.35, y1 + r * 0.5), v2(r * 1.4, y1 + r * 0.62)]; if lod == 0 { b = b.lathe(&cap, 14, i(0.8)); } else { b = b.lathe(&[cap[0], cap[3]], sides, i(0.8)); } box_(b, Vec3::Y * (tall - r * 0.24), vec3(r * 2.9, r * 0.48, r * 2.9), r * 0.06, lod, i(0.75)) }
        else { let mut l = Luck::new(seed as u32 + 77); let mut s = stone(&mut l, by(lod, [1, 0, 0]), 8, 0.55, 0.15, vec3(r * 0.95, r * 0.6, r * 0.95)); for p in &mut s.0 { p.y += y1 - r * 0.05; } solid(b, &s, 20.0, |_, n| i(0.5 + 0.35 * n.y)) }
    })
}
/// The drowned city's weed and growth on what faces up.
fn grown(m: MeshData, dark: f32) -> MeshData { open(m, |p, n| (dark + (1.0 - dark) * smooth(-0.2, 2.5, p.y)) * (0.78 + 0.22 * smooth(-0.8, 0.2, n.y))) }
/// 0 and 1 whole, 12 and 9 m, 2 two of them still holding their lintel.
pub fn column(v: u8, lod: u8) -> MeshData {
    let mut b = Build::new();
    match v % 3 {
        2 => { for z in [-2.6f32, 2.6] { b = pillar(b, vec3(0.0, 0.0, z), 10.0, 0.72, true, 2.0 + z, lod); } b = box_(b, vec3(0.0, 10.55, 0.0), vec3(1.9, 1.1, 7.6), 0.1, lod, Ink::lin(marble(2.0).at(0.6), Mat::Matte)); b = box_(b, vec3(0.0, 11.3, 0.1), vec3(2.2, 0.4, 7.9), 0.08, lod, Ink::lin(marble(3.0).at(0.75), Mat::Matte)); }
        v => b = pillar(b, Vec3::ZERO, [12.0, 9.0][v as usize], [0.85, 0.66][v as usize], true, v as f32, lod),
    }
    grown(b.mesh(), 0.6)
}
/// Broken short, its drums lying where they fell.
pub fn broken(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(4300 + v as u32);
    let (tall, r) = ([5.2, 2.6, 7.4][v as usize % 3], 0.8);
    let mut b = pillar(Build::new(), Vec3::ZERO, tall, r, false, v as f32 + 1.0, lod);
    for k in 0..by(lod, [3, 2, 1]) {
        let a = k as f32 * 2.1 + v as f32 + 0.6;
        let at = round(a) * l.r(2.3, 3.8) + Vec3::Y * r * 0.72;
        let long = l.r(1.1, 2.4);
        let m = pillar_drum(r * 0.9, long, v as f32 + k as f32, lod);
        b = b.join(&m, Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, l.r(0.0, 6.0), 1.5, l.r(0.0, 3.0)), at));
    }
    grown(b.mesh(), 0.55)
}
fn pillar_drum(r: f32, long: f32, seed: f32, lod: u8) -> MeshData {
    let t = marble(seed);
    let h = long * 0.5;
    turned(Build::new(), by(lod, [&[v2(0.0, -h), v2(r * 0.94, -h), v2(r, -h + 0.08), v2(r * 0.97, h - 0.1), v2(r * 0.85, h), v2(0.0, h + 0.04)][..], &[v2(0.0, -h), v2(r, -h), v2(r * 0.95, h), v2(0.0, h + 0.04)][..], &[v2(0.0, -h), v2(r, -h), v2(r * 0.95, h), v2(0.0, h + 0.04)][..]]), by(lod, [24, 9, 5]), |a, _| if lod == 0 { 1.0 - 0.04 * (1.0 + (a * 12.0).cos()) } else { 1.0 }, |q, k| Ink::lin(t.at(0.5 + 0.1 * q as f32 - if k % 2 == 0 && lod == 0 { 0.16 } else { 0.0 }), Mat::Matte)).mesh()
}
/// A robed figure, 8 of its own units tall, facing +x: an arm up holding a lamp, the other bringing the robe across.
fn figure(mut b: Build, t: Tones, crown: bool, lod: u8) -> Build {
    let i = |c: f32| Ink::lin(t.at(c), Mat::Matte);
    let sides = by(lod, [32usize, 12, 7]);
    let body: &[(f32, f32, f32, f32)] = &[(0.0, 0.0, 1.0, 1.15), (0.35, 0.0, 0.88, 1.04), (1.6, 0.04, 0.74, 0.92), (3.0, 0.06, 0.68, 0.86), (4.1, 0.0, 0.63, 0.87), (4.9, 0.0, 0.5, 0.66), (5.4, 0.04, 0.53, 0.72), (5.95, 0.07, 0.6, 0.86), (6.4, 0.0, 0.45, 0.98), (6.62, -0.02, 0.32, 0.72), (6.8, 0.0, 0.23, 0.3), (7.2, 0.05, 0.21, 0.23)];
    let rings: Vec<Vec<Vec3>> = body.iter().enumerate().filter(|(k, _)| lod < 2 || k % 2 == 0 || *k == 9).map(|(_, r)| r).map(|&(y, x, rx, rz)| (0..sides).map(|k| { let a = -(k as f32) / sides as f32 * TAU; let (s, c) = a.sin_cos(); let fold = if y < 5.0 && lod < 2 { 1.0 + 0.075 * (a * 8.0 + (y * 0.5).sin()).cos() * (1.0 - y / 7.0) } else { 1.0 }; vec3(x + rx * c * fold, y, rz * s * fold) }).collect()).collect();
    b = b.loft(&rings, true, |r, k| i(0.42 + 0.02 * r as f32 + if lod == 0 && r < 5 && k % 4 < 2 { -0.14 } else { 0.06 }));
    // The robe over one shoulder and across.
    if lod < 2 { b = pipe(b, &curve(&[vec3(-0.35, 6.3, -0.75), vec3(0.3, 6.45, -0.62), vec3(0.68, 5.6, 0.1), vec3(0.6, 4.6, 0.72), vec3(0.0, 4.1, 0.95), vec3(-0.5, 4.5, 0.6)], by(lod, [2, 1, 1])), by(lod, [6, 4, 4]), |q, _| 0.13 + 0.05 * (q * 3.1).sin(), |_, k| i(0.6 + 0.1 * (k % 2) as f32)); }
    let head = vec3(0.1, 7.55, 0.0);
    b = b.ball(head, vec3(0.42, 0.52, 0.38), by(lod, [7, 4, 3]), by(lod, [12, 7, 5]), i(0.66));
    b = b.ball(head + vec3(-0.12, 0.08, 0.0), vec3(0.43, 0.5, 0.44), by(lod, [6, 4, 3]), by(lod, [10, 6, 4]), i(0.4));
    if lod == 0 {
        b = b.ball(head + vec3(0.42, -0.04, 0.0), vec3(0.07, 0.13, 0.055), 4, 5, i(0.75)).cube(head + vec3(0.36, 0.12, 0.0), vec3(0.14, 0.05, 0.42), 0.0, i(0.7)).cube(head + vec3(0.37, -0.25, 0.0), vec3(0.1, 0.04, 0.17), 0.0, i(0.35));
        for z in [-0.15f32, 0.15] { b = b.ball(head + vec3(0.36, 0.03, z), vec3(0.05, 0.045, 0.075), 3, 5, i(0.45)); }
        b = b.ball(head + vec3(-0.5, -0.12, 0.0), vec3(0.22, 0.2, 0.2), 4, 7, i(0.4));
    }
    let arm = |b: Build, p: &[Vec3], r: f32| pipe(b, &curve(p, by(lod, [2, 1, 1])), by(lod, [8, 5, 4]), |q, _| r * (1.15 - 0.5 * q), |_, _| i(0.62));
    b = arm(b, &[vec3(0.0, 6.25, 0.75), vec3(0.12, 6.95, 1.32), vec3(0.35, 7.9, 1.5), vec3(0.45, 8.85, 1.5)], 0.26);
    b = arm(b, &[vec3(0.0, 6.3, -0.8), vec3(0.0, 5.3, -1.15), vec3(0.4, 4.75, -0.95), vec3(0.78, 4.95, -0.35)], 0.26);
    // A loose sleeve fallen back from the raised arm.
    if lod < 2 { b = pipe(b, &[vec3(0.0, 6.1, 0.72), vec3(0.1, 6.75, 1.22), vec3(0.2, 7.25, 1.42)], by(lod, [9, 5, 4]), |q, a| 0.33 + 0.1 * q + 0.04 * (a * 4.0).cos(), |_, k| i(0.5 + 0.1 * (k % 2) as f32)); }
    let lamp = vec3(0.47, 9.05, 1.5);
    b = b.ball(lamp - Vec3::Y * 0.1, vec3(0.17, 0.2, 0.17), 4, 7, i(0.65));
    b = b.within(put(lamp), |b| b.lathe(&[v2(0.0, 0.0), v2(0.1, 0.02), v2(0.14, 0.25), v2(0.42, 0.55), v2(0.46, 0.68), v2(0.36, 0.68), v2(0.0, 0.55)], by(lod, [12, 7, 5]), i(0.55)));
    if crown {
        b = b.ball(lamp + Vec3::Y * 0.98, vec3(0.3, 0.52, 0.3), by(lod, [6, 4, 3]), by(lod, [8, 6, 4]), Ink::new(0xffd27a, Mat::Lamp));
        for k in 0..9 { let a = (k as f32 - 4.0) * 0.36; let d = vec3(0.35 * a.cos(), 0.75, a.sin()).normalize(); b = spur(b, &[head + d * vec3(0.3, 0.42, 0.36), head + d * 1.02], 4, |_, _| 0.08, |_, _| i(0.9)); }
        if lod < 2 { b = b.within(put(head + Vec3::Y * 0.27), |b| b.lathe(&[v2(0.46, -0.08), v2(0.5, 0.0), v2(0.46, 0.1), v2(0.4, 0.1)], by(lod, [12, 7, 5]), i(0.85))); }
    }
    b
}
/// A marble figure on its plinth, 6.2 m to the crown of its head. 1: the arm and head are gone.
pub fn statue(v: u8, lod: u8) -> MeshData {
    let t = marble(v as f32);
    let i = |c: f32| Ink::lin(t.at(c), Mat::Matte);
    let mut b = box_(Build::new(), Vec3::Y * 0.1, vec3(2.4, 0.6, 2.4), 0.06, lod, i(0.4));
    b = box_(b, Vec3::Y * 0.9, vec3(1.9, 1.1, 1.9), 0.05, lod, i(0.55));
    b = box_(b, Vec3::Y * 1.55, vec3(2.15, 0.22, 2.15), 0.05, lod, i(0.75));
    let s = 0.565;
    if v == 0 { b = b.within(set(Vec3::Y * 1.64, 0.0, s), |b| figure(b, t, false, lod)); } else {
        // Broken at the neck and the shoulder: the same figure, all above the break left off, and the head by the plinth.
        let m = figure(Build::new(), t, false, lod).mesh();
        let keep = |k: u32| m.verts.get(k as usize).is_some_and(|v| v.pos[1] < 6.65 && !(v.pos[2] > 1.15 && v.pos[1] > 5.5));
        let cut = MeshData { indices: m.indices.chunks_exact(3).filter(|t| t.iter().all(|k| keep(*k))).flatten().copied().collect(), verts: m.verts };
        b = b.join(&cut, set(Vec3::Y * 1.64, 0.0, s));
        let mut l = Luck::new(9);
        let mut neck = stone(&mut l, 1 - lod.min(1) as u32, 6, 0.6, 0.12, vec3(0.19, 0.13, 0.4)); for p in &mut neck.0 { p.y += 1.64 + 6.61 * s; } b = solid(b, &neck, 20.0, |_, n| i(0.6 + 0.3 * n.y));
        let mut stub = stone(&mut l, 1 - lod.min(1) as u32, 6, 0.6, 0.12, Vec3::splat(0.2)); for p in &mut stub.0 { *p += vec3(0.02, 1.64 + 6.2 * s, 0.47); } b = solid(b, &stub, 20.0, |_, n| i(0.6 + 0.3 * n.y));
        b = b.within(Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, 0.7, 1.3, 0.3), vec3(1.9, 0.2, 0.9)), |b| b.ball(Vec3::ZERO, vec3(0.24, 0.3, 0.23), by(lod, [6, 4, 3]), by(lod, [10, 6, 4]), i(0.66)).ball(vec3(0.24, -0.02, 0.0), vec3(0.04, 0.07, 0.03), 3, 4, i(0.7)).ball(vec3(-0.07, 0.04, 0.0), vec3(0.25, 0.29, 0.26), by(lod, [5, 4, 3]), by(lod, [8, 5, 4]), i(0.4)));
    }
    // Plinths left whole tidy up what `figure` never used.
    let mut m = grown(b.mesh(), 0.6); tidy(&mut m); m
}
/// Leaves out corners no face uses.
fn tidy(m: &mut MeshData) {
    let mut to = vec![u32::MAX; m.verts.len()]; let mut verts = Vec::with_capacity(m.verts.len());
    for k in &mut m.indices { let o = &mut to[*k as usize]; if *o == u32::MAX { *o = verts.len() as u32; verts.push(m.verts[*k as usize]); } *k = *o; } m.verts = verts;
}
/// Bronze gone green, 46 m to the crown of its head and 56 to the flame it holds: it stands on the sea's floor with its shoulders out.
pub fn colossus(v: u8, lod: u8) -> MeshData {
    let t = if v == 0 { Tones::new(0x2a5a50, 0x4f9484, 0xa5d1bd) } else { Tones::new(0x3d4d3a, 0x74866a, 0xc2c49a) };
    let base = Tones::new(0x565b58, 0x8a9088, 0xbcc0b4);
    let i = |c: f32| Ink::lin(base.at(c), Mat::Matte);
    let mut b = box_(Build::new(), Vec3::Y * 0.5, vec3(17.0, 4.0, 17.0), 0.4, lod, i(0.3));
    b = box_(b, Vec3::Y * 3.6, vec3(14.5, 2.4, 14.5), 0.35, lod, i(0.5));
    let m = figure(Build::new(), t, true, lod).mesh();
    b = b.join(&m, set(Vec3::Y * 4.75, 0.0, 5.15));
    // Streaks where the rain runs, and weed to the old waterline.
    let m = b.paint(|p, n, c| { if p.y < 4.8 { return c; } let run = smooth(0.25, 0.9, wob(vec3(p.x * 1.1, p.y * 0.07, p.z * 1.1), 3.0)) * (1.0 - n.y.abs()); let c = c.lerp(hex(0x6a4a2c), run * 0.38); c.lerp(c * vec3(0.55, 0.7, 0.5), 1.0 - smooth(14.0, 24.0, p.y)) }).mesh();
    open(m, |p, n| (0.7 + 0.3 * smooth(0.0, 12.0, p.y)) * (0.75 + 0.25 * smooth(-0.8, 0.2, n.y)))
}
/// The temple: 34 by 20 m, 15 m to the ridge, its door to +x and something still lit within. 1: half fallen.
pub fn temple(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(4500 + v as u32);
    let (a, c) = (marble(0.0), marble(1.0));
    let i = |t: Tones, q: f32| Ink::lin(t.at(q), Mat::Matte);
    let mut b = Build::new();
    for s in 0..3 { b = box_(b, vec3(0.0, 0.1 + 0.5 * s as f32, 0.0), vec3(34.0 - 1.8 * s as f32, if s == 0 { 1.2 } else { 0.5 }, 20.0 - 1.8 * s as f32), 0.07, lod, i(if s % 2 == 0 { a } else { c }, 0.5 + 0.1 * s as f32)); }
    let (floor, tall, r) = (1.35, 8.2, 0.62);
    let fallen = |x: f32, z: f32| v == 1 && x < -1.0 && z > -4.0;
    let at: Vec<(f32, f32)> = (0..9).flat_map(|k| [-1.0f32, 1.0].map(|s| (-14.0 + 3.5 * k as f32, 7.2 * s))).chain((1..4).flat_map(|k| [-1.0f32, 1.0].map(|s| (14.0 * s, -7.2 + 3.6 * k as f32)))).collect();
    let coarse = lod + 1;
    for (k, (x, z)) in at.iter().enumerate() { let down = fallen(*x, *z); b = pillar(b, vec3(*x, floor, *z), if down { l.r(1.2, 5.5) } else { tall }, r, !down, k as f32, coarse); }
    if lod == 0 { for k in 0..9 { let x = -14.0 + 3.5 * k as f32; for z in [-7.2f32, 7.2] { if fallen(x, z) && k % 2 == 0 { let m = pillar_drum(r * 0.92, l.r(1.0, 2.4), k as f32, 1); b = b.join(&m, Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, l.r(0.0, 6.0), 1.55, 0.0), vec3(x + 1.2, floor + r * 0.85, z + l.r(0.8, 1.6)))); } } } }
    // What the columns carry, and the roof.
    let y = floor + tall;
    let x0 = if v == 1 { -0.5 } else { -15.2 };
    let mid = (x0 + 15.2) * 0.5; let long = 15.2 - x0;
    for z in [-7.2f32, 7.2] { let (m, w) = if z < 0.0 { (0.0, 30.4) } else { (mid, long) }; b = box_(b, vec3(m, y + 0.45, z), vec3(w, 0.9, 1.5), 0.06, lod, i(a, 0.6)); b = box_(b, vec3(m, y + 1.1, z), vec3(w + 0.5, 0.4, 1.9), 0.05, lod, i(c, 0.75)); }
    for x in [-14.45f32, 14.45] { if v == 1 && x < 0.0 { continue; } b = box_(b, vec3(x, y + 0.45, 0.0), vec3(1.5, 0.9, 13.0), 0.06, lod, i(a, 0.6)); b = box_(b, vec3(x, y + 1.1, 0.0), vec3(1.9, 0.4, 13.0), 0.05, lod, i(c, 0.75)); }
    let (eave, ridge) = (y + 1.3, y + 4.6);
    let p = |x: f32, q: f32, s: f32| vec3(x, ridge + (eave - ridge) * q, 8.4 * q * s);
    for s in [1.0f32, -1.0] {
        let n = by(lod, [8, 4, 1]);
        for k in 0..n { let (u, w) = (x0 - 0.3 + (long + 0.6) * k as f32 / n as f32, x0 - 0.3 + (long + 0.6) * (k + 1) as f32 / n as f32); if v == 1 && k < n / 6 + (s > 0.0) as i32 { continue; } for (q0, q1) in [(0.0f32, 0.5f32), (0.5, 1.0)] { let ink = i(c, 0.45 + 0.1 * ((k * 7 + (q0 * 4.0) as i32) % 4) as f32); let (a0, a1, a2, a3) = (p(u, q1, s), p(w, q1, s), p(w, q0, s), p(u, q0, s)); let d = Vec3::Y * 0.35; if s > 0.0 { b.put_quad(a0, a1, a2, a3, ink); b.put_quad(a3 - d, a2 - d, a1 - d, a0 - d, i(c, 0.1)); } else { b.put_quad(a3, a2, a1, a0, ink); b.put_quad(a0 - d, a1 - d, a2 - d, a3 - d, i(c, 0.1)); } }
            let (e0, e1) = (p(u, 1.0, s), p(w, 1.0, s)); let d = Vec3::Y * 0.35; if s > 0.0 { b.put_quad(e0 - d, e1 - d, e1, e0, i(a, 0.8)) } else { b.put_quad(e1 - d, e0 - d, e0, e1, i(a, 0.8)) } }
    }
    for (x, s) in [(14.9f32, 1.0f32), (-14.9, -1.0)] { if v == 1 && s < 0.0 { continue; } let (q, e, f) = (vec3(x, ridge - 0.35, 0.0), vec3(x, eave, 7.7 * s), vec3(x, eave, -7.7 * s)); b.put_tri(q, e, f, i(a, 0.65)); if lod == 0 { b = b.ball(vec3(x, eave + 1.25, 0.0), vec3(0.35, 0.95, 0.95), 4, 10, i(a, 0.8)); for z in [-3.2f32, 3.2] { b = b.ball(vec3(x, eave + 0.65, z), vec3(0.3, 0.45, 1.3), 4, 8, i(a, 0.75)); } } for z in [1.0f32, -1.0] { b = b.bar(vec3(x + 0.1 * s, eave + 0.05, 8.1 * z), vec3(x + 0.1 * s, ridge, 0.0), 0.24, 0.24, 4, i(c, 0.9)); } }
    // The room inside: four walls, an open door, and a glow.
    let (w, h) = (vec3(18.0, 0.0, 8.4), if v == 1 { 4.8 } else { tall });
    for z in [-1.0f32, 1.0] { b = box_(b, vec3(0.0, floor + h * 0.5, z * w.z * 0.5), vec3(w.x, h, 0.7), 0.0, lod, i(c, 0.35)); }
    b = box_(b, vec3(-w.x * 0.5, floor + h * 0.5, 0.0), vec3(0.7, h, w.z), 0.0, lod, i(c, 0.35));
    for z in [-1.0f32, 1.0] { b = box_(b, vec3(w.x * 0.5, floor + h * 0.5, z * 2.85), vec3(0.7, h, 2.8), 0.0, lod, i(c, 0.4)); }
    if v == 0 { b = box_(b, vec3(w.x * 0.5, floor + h - 1.0, 0.0), vec3(0.7, 2.0, 2.9), 0.0, lod, i(c, 0.4)); }
    b = box_(b, vec3(-5.5, floor + 0.6, 0.0), vec3(1.6, 1.2, 3.0), 0.08, lod, i(a, 0.7));
    b = b.ball(vec3(-5.5, floor + 1.7, 0.0), Vec3::splat(0.5), by(lod, [6, 4, 2]), by(lod, [10, 6, 4]), Ink::new(0x5ff2e0, Mat::Glow));
    open(b.mesh(), |p, n| { let inside = p.x.abs() < 16.0 && p.z.abs() < 7.8 && p.y < y + 0.2; (if inside { 0.45 + 0.4 * smooth(4.2, 7.6, p.z.abs().max(p.x.abs() - 7.0)) } else { 1.0 }) * (0.7 + 0.3 * smooth(-0.8, 0.2, n.y)) * (0.75 + 0.25 * smooth(-0.3, 1.5, p.y)) })
}

/// A ship's shell between two places along her (-1 the stern, 1 the stem), keel at y = 0, plated inside and out.
struct Shell { long: f32, beam: f32, deep: f32, from: f32, to: f32, /// How far the stem rakes forward at the rail, how far the bow's rail rises.
    rake: f32, sheer: f32, stations: usize, strakes: usize, gone: f32, torn: (bool, bool), wood: bool, seed: f32 }
impl Shell {
    fn half(&self, t: f32) -> f32 { self.beam * 0.5 * (1.0 - t.abs().powf(if t > 0.0 { 2.1 } else { 4.2 })).max(0.0).powf(0.72) }
    fn rail(&self, t: f32) -> f32 { self.deep * (1.0 + self.sheer * if t > 0.0 { t * t } else { 0.5 * t * t }) }
    /// A corner of the skin: `t` along, `q` up from keel (0) to rail (1), `s` the side, `inset` metres in.
    fn at(&self, t: f32, q: f32, s: f32, inset: f32) -> Vec3 {
        let y = self.rail(t) * q; let fine = smooth(0.55, 1.0, t); let full = (q * std::f32::consts::FRAC_PI_2).sin().powf(0.42 + 0.9 * fine); let flare = 1.0 + 0.16 * fine * q;
        let z = (self.half(t) * full * flare - inset).max(0.03);
        vec3(t * self.long * 0.5 + self.rake * smooth(0.7, 1.0, t) * q * q, y + inset * 0.5 * (1.0 - q), z * s)
    }
    fn build(&self, mut b: Build, paint: &dyn Fn(f32, f32, f32) -> Ink) -> Build {
        let (n, m) = (self.stations, self.strakes);
        let luck = |i: usize, k: usize, s: f32| { let v = ((i * 127 + k * 311) as f32 + s * 17.0 + self.seed * 74.7).sin() * 43_758.547; v - v.floor() };
        let t_at = |i: usize, k: usize, s: f32| { let t = self.from + (self.to - self.from) * i as f32 / n as f32; let step = (self.to - self.from) / n as f32; if (i == 0 && self.torn.0) || (i == n && self.torn.1) { t + step * 1.1 * (luck(i, k, s) - 0.5) } else { t } };
        let thick = self.beam * 0.018;
        for s in [1.0f32, -1.0] {
            let whole = |i: usize, k: usize| { let torn_near = (i < 2 && self.torn.0) || (i + 2 >= n && self.torn.1); k == 0 || luck(i, k, s + 2.0) >= self.gone * if torn_near { 2.2 } else { 1.0 } };
            // Every corner of the plating once, with its place, the way it looks and the paint just above and just below it: plates that meet share theirs.
            let at = |i: usize, k: usize, inset: f32| self.at(t_at(i, k, s), k as f32 / m as f32, s, inset);
            let grid: Vec<[u32; 4]> = (0..=n).flat_map(|i| (0..=m).map(move |k| (i, k))).map(|(i, k)| {
                let p = at(i, k, 0.0); let along = at((i + 1).min(n), k, 0.0) - at(i.saturating_sub(1), k, 0.0); let up = at(i, (k + 1).min(m), 0.0) - at(i, k.saturating_sub(1), 0.0);
                let nn = (along.cross(up) * s).normalize_or(Vec3::Z * s); let q = k as f32 / m as f32; let t = self.from + (self.to - self.from) * i as f32 / n as f32; let w = luck(i, k, s);
                let (low, high) = (paint(t, (q - 0.004).max(0.0), w), paint(t, (q + 0.004).min(1.0), w)); let dark = |i: Ink| Ink { color: i.color * 0.42, ..i }; let inner = at(i, k, thick);
                [b.vert(p, nn, low), b.vert(p, nn, high), b.vert(inner, -nn, dark(low)), b.vert(inner, -nn, dark(high))]
            }).collect();
            for i in 0..n { for k in 0..m { if !whole(i, k) { continue; }
                // Each plate takes the paint of its own strake at both its edges.
                let g = |i: usize, k: usize, side: usize| grid[i * (m + 1) + k][side];
                for (inside, flip) in [(0, s < 0.0), (2, s > 0.0)] { let (a, e, f, g) = (g(i, k, inside + 1), g(i + 1, k, inside + 1), g(i + 1, k + 1, inside), g(i, k + 1, inside)); if flip { b.index(g, f, e); b.index(g, e, a); } else { b.index(a, e, f); b.index(a, f, g); } }
            } }
            // Frames, where the plates are gone.
            if self.gone > 0.0 && n > 5 { let i_ = Ink { color: paint(0.0, 0.9, 0.2).color * 0.6, mat: Mat::Matte, sway: 0.0 }; for i in 0..=n { for k in 1..m { if (i < n && !whole(i, k)) || (i > 0 && !whole(i - 1, k)) { let r = self.beam * if self.wood { 0.02 } else { 0.013 }; b = stick(b, at(i, k, thick * 1.5), at(i, k + 1, thick * 1.5), r, r, i_); } } } }
        }
        b
    }
    /// The deck, plank or plate, between two places along her, with a hatch's hole left in it.
    fn deck(&self, b: &mut Build, from: f32, to: f32, q: f32, n: usize, ink: &dyn Fn(usize) -> Ink, hatch: Option<(f32, f32)>) {
        for i in 0..n { let t = |i: usize| from + (to - from) * i as f32 / n as f32; let m = (t(i) + t(i + 1)) * 0.5; let (a, c) = (self.at(t(i), q, 1.0, 0.0), self.at(t(i + 1), q, 1.0, 0.0)); let open = hatch.is_some_and(|(u, w)| m > u && m < w);
            let strips: &[(f32, f32)] = if open { &[(-1.0, -0.45), (0.45, 1.0)] } else { &[(-1.0, 1.0)] }; for (u, w) in strips { let p = |v: Vec3, k: f32| vec3(v.x, v.y, v.z * k); b.put_quad(p(a, *w), p(c, *w), p(c, *u), p(a, *u), ink(i)); b.put_quad(p(a, *u), p(c, *u), p(c, *w), p(a, *w), ink(i).tone(0.4)); } }
    }
}
fn rusted(t: f32, q: f32, k: f32, side: u32, foot: u32) -> Ink {
    let c = if q < 0.42 { hex(foot) } else { hex(side) }; let w = wob(vec3(t * 7.0, q * 3.0, side as f32 * 0.001), 2.0) * 0.5 + 0.5; let rust = hex(0x63361f).lerp(hex(0x8f5430), 0.65 * w + 0.35 * k);
    // It spreads in patches, a little different plate to plate.
    Ink::lin(c.lerp(rust, (0.12 + 0.75 * smooth(0.3, 0.75, w) + 0.22 * (k - 0.5)).clamp(0.0, 0.88)), Mat::Matte)
}
fn iron(c: f32) -> Ink { Ink::lin(Tones::new(0x3f2a20, 0x6b4630, 0x9c7a5c).at(c), Mat::Matte) }
fn settled(b: Build, m: Mat4, f: impl FnOnce(Build) -> Build) -> MeshData { open(b.within(m, f).mesh(), |p, n| (0.5 + 0.5 * smooth(-0.5, 5.0, p.y)) * (0.75 + 0.25 * smooth(-0.8, 0.2, n.y))) }
fn lying(heel: f32, trim: f32, down: f32) -> Mat4 { Mat4::from_translation(Vec3::Y * -down) * Mat4::from_rotation_z(trim) * Mat4::from_rotation_x(heel) }
/// The fore part of a steamer broken in two, 26 m long and 13 high: 0 heeled on her side, 1 nearly upright.
pub fn hulk_bow(v: u8, lod: u8) -> MeshData {
    let s = Shell { long: 52.0, beam: 10.5, deep: 8.6, from: 0.02, to: 1.0, rake: 2.6, sheer: 0.3, stations: by(lod, [11, 6, 4]), strakes: by(lod, [7, 4, 2]), gone: by(lod, [0.09, 0.07, 0.0]), torn: (true, false), wood: false, seed: v as f32 + 1.0 };
    settled(Build::new(), lying(if v == 0 { 0.36 } else { -0.1 }, if v == 0 { 0.06 } else { 0.14 }, 1.4) * Mat4::from_translation(vec3(-13.0, 0.0, 0.0)), |b| {
        let mut b = s.build(b, &|t, q, k| rusted(t, q, k, 0x23262b, 0x6e2a22));
        s.deck(&mut b, 0.08, 0.93, 0.93, by(lod, [8, 5, 3]), &|i| iron(0.3 + 0.12 * (i % 4) as f32), Some((0.16, 0.42)));
        if lod < 2 {
            let y = s.rail(0.3) * 0.93;
            // The hatch's coaming, the foremast with its derrick down, winches and bitts, the anchor at her bow.
            for (c, d) in [(vec3(7.6, 0.0, 2.2), vec3(7.2, 1.0, 0.16)), (vec3(7.6, 0.0, -2.2), vec3(7.2, 1.0, 0.16)), (vec3(4.0, 0.0, 0.0), vec3(0.16, 1.0, 4.4)), (vec3(11.1, 0.0, 0.0), vec3(0.16, 1.0, 4.4))] { b = box_(b, c + Vec3::Y * (y + 0.3), d, 0.03, lod, iron(0.55)); }
            b = b.bar(vec3(13.0, y - 0.5, 0.0), vec3(12.3, y + 10.5, 0.0), 0.28, 0.14, by(lod, [8, 5, 4]), iron(0.6)).bar(vec3(12.9, y + 1.5, 0.2), vec3(5.2, y + 4.4, 2.6), 0.14, 0.09, 5, iron(0.7));
            for (x, z) in [(15.0f32, 1.4f32), (15.0, -1.4), (20.5, 1.1), (20.5, -1.1)] { b = b.drum(vec3(x, s.rail(x / 26.0) * 0.93, z), 0.24, 0.75, 7, iron(0.45)); }
            b = b.bar(vec3(17.6, s.rail(0.68) * 0.93 + 0.6, -0.9), vec3(17.6, s.rail(0.68) * 0.93 + 0.6, 0.9), 0.55, 0.55, 9, iron(0.4));
            for z in [1.0f32, -1.0] { let p = s.at(0.86, 0.72, z, -0.12); b = b.bar(p + Vec3::Y * 0.8, p - Vec3::Y * 0.9, 0.11, 0.11, 5, iron(0.2)).bar(p - Vec3::Y * 0.9 + vec3(0.75, 0.45, 0.0), p - Vec3::Y * 0.95, 0.04, 0.13, 5, iron(0.2)).bar(p - Vec3::Y * 0.95, p - Vec3::Y * 0.9 + vec3(-0.75, 0.45, 0.0), 0.13, 0.04, 5, iron(0.2)); }
            if lod == 0 { b = bulwark(b, &s, 0.12, 0.97, 18); }
        }
        b
    })
}
/// Posts and a bent rail along both sides.
fn bulwark(mut b: Build, s: &Shell, from: f32, to: f32, n: usize) -> Build {
    for side in [1.0f32, -1.0] { for k in 0..n { if (k * 7 + s.seed as usize) % 6 == 0 { continue; } let p = |k: usize| s.at(from + (to - from) * k as f32 / n as f32, 1.0, side, 0.12); b = stick(b, p(k), p(k) + Vec3::Y, 0.04, 0.04, iron(0.6)); b = stick(b, p(k) + Vec3::Y, p(k + 1) + Vec3::Y, 0.035, 0.035, iron(0.75)); } }
    b
}
/// The after part: her house, her funnel gone over, 26 m. 1: the stern, her screw and rudder showing.
pub fn hulk_mid(v: u8, lod: u8) -> MeshData {
    let s = Shell { long: 52.0, beam: 10.5, deep: 8.6, from: if v == 0 { -0.5 } else { -1.0 }, to: if v == 0 { 0.42 } else { -0.1 }, rake: 0.0, sheer: 0.3, stations: by(lod, [11, 6, 4]), strakes: by(lod, [7, 4, 2]), gone: by(lod, [0.1, 0.08, 0.0]), torn: (v == 0, true), wood: false, seed: v as f32 + 4.0 };
    let x = if v == 0 { 0.0 } else { 14.0 };
    settled(Build::new(), lying(if v == 0 { -0.22 } else { 0.28 }, if v == 0 { -0.05 } else { 0.1 }, 1.6) * Mat4::from_translation(vec3(x, 0.0, 0.0)), |b| {
        let mut b = s.build(b, &|t, q, k| rusted(t, q, k, 0x23262b, 0x6e2a22));
        s.deck(&mut b, s.from + 0.05, s.to - 0.05, 0.93, by(lod, [8, 5, 3]), &|i| iron(0.3 + 0.12 * (i % 4) as f32), if v == 0 { Some((0.2, 0.36)) } else { Some((-0.3, -0.16)) });
        let (hx, y) = (if v == 0 { -3.5 } else { -17.0 }, s.rail(0.0) * 0.93);
        let white = |c: f32| Ink::lin(Tones::new(0x8a5f42, 0xb9ab96, 0xdcd6c8).at(c), Mat::Matte);
        b = box_(b, vec3(hx, y + 1.3, 0.0), vec3(8.5, 2.7, 7.2), 0.06, lod, white(0.55));
        b = box_(b, vec3(hx + 0.6, y + 3.8, 0.0), vec3(5.4, 2.4, 6.0), 0.06, lod, white(0.75));
        b = box_(b, vec3(hx + 0.6, y + 5.1, 0.0), vec3(6.3, 0.22, 7.0), 0.04, lod, iron(0.65));
        if lod < 2 {
            for k in 0..5 { b = panel(b, vec3(hx + 3.35, y + 4.1, -2.2 + 1.1 * k as f32), Vec3::X, 0.75, 0.9, Ink::matte(0x14181c)); }
            for z in [3.6f32, -3.6] { for k in 0..4 { b = panel(b, vec3(hx - 2.8 + 1.8 * k as f32, y + 1.6, z * 1.01), Vec3::Z * z.signum(), 0.6, 0.6, Ink::matte(0x14181c)); } b = panel(b, vec3(hx + 2.9 - 5.0 * (z > 0.0) as i32 as f32, y + 1.05, z * 1.01), Vec3::Z * z.signum(), 0.85, 1.9, iron(0.2)); }
        }
        // The funnel, over at an angle.
        let (p, d) = (vec3(hx - 2.2, y + 2.8, 0.4), vec3(-0.35, 1.0, 0.45).normalize());
        b = b.bar(p, p + d * 5.2, 1.15, 1.05, by(lod, [12, 7, 5]), Ink::matte(0x8a3526)).bar(p + d * 5.0, p + d * 6.3, 1.1, 1.08, by(lod, [12, 7, 5]), Ink::matte(0x1c1d20));
        if v == 1 {
            b = box_(b, vec3(-26.4, 2.6, 0.0), vec3(1.9, 4.6, 0.3), 0.08, lod, iron(0.45));
            for k in 0..4 { let a = k as f32 * TAU / 4.0 + 0.4; let r = vec3(0.0, a.sin(), a.cos()); let h = vec3(-24.9, 1.9, 0.0); let side = vec3(0.45, 0.0, 0.0) + vec3(0.0, a.cos(), -a.sin()) * 0.6; b.put_quad(h + r * 0.3 - side * 0.5, h + r * 0.3 + side * 0.5, h + r * 1.7 + side * 0.8, h + r * 1.7 - side * 0.8, Ink::metal(0x9a7a3e)); b.put_quad(h + r * 1.7 - side * 0.8, h + r * 1.7 + side * 0.8, h + r * 0.3 + side * 0.5, h + r * 0.3 - side * 0.5, Ink::metal(0x7a5f30)); }
        }
        if lod == 0 { b = bulwark(b, &s, s.from + 0.06, s.to - 0.06, 14); b = b.bar(vec3(hx + 5.6, y, 2.0), vec3(hx + 7.6, y + 2.0, 2.4), 0.5, 0.5, 9, white(0.4)); }
        b
    })
}
/// A great liner's bow rearing from the bottom: 60 m of her, her stem 34 m up, her mast 39. 1 is rustier and over on her side.
pub fn liner_bow(v: u8, lod: u8) -> MeshData {
    let s = Shell { long: 150.0, beam: 25.0, deep: 21.0, from: 0.2, to: 1.0, rake: 8.0, sheer: 0.22, stations: by(lod, [16, 9, 5]), strakes: by(lod, [10, 6, 4]), gone: by(lod, [0.035, 0.02, 0.0]), torn: (true, false), wood: false, seed: v as f32 + 9.0 };
    settled(Build::new(), lying(if v == 0 { 0.1 } else { 0.5 }, if v == 0 { 0.42 } else { 0.2 }, 5.0) * Mat4::from_translation(vec3(-34.0, 0.0, 0.0)), |b| {
        let old = 0.35 + 0.4 * v as f32;
        let mut b = s.build(b, &|t, q, k| if q > 0.87 { let i = rusted(t, q, k * 0.7, 0xe6e2d6, 0xe6e2d6); Ink { color: hex(0xe6e2d6).lerp(i.color, old), ..i } } else { let i = rusted(t, q, k * old * 1.6, 0x191c22, 0x7c2a22); if q > 0.4 && q < 0.5 { Ink { color: i.color.lerp(hex(0xcfc9b8), 0.45), ..i } } else { i } });
        s.deck(&mut b, 0.24, 0.95, 0.965, by(lod, [10, 5, 3]), &|i| Ink::lin(Tones::new(0x5a4630, 0x86694a, 0xa98c68).at(0.25 + 0.16 * (i % 4) as f32), Mat::Matte), None);
        // Her forward house in three tiers, its windows dark; the mast and its nest.
        let y = s.rail(0.35) * 0.965;
        let white = |c: f32| Ink::lin(Tones::new(0x9a7052, 0xc9c0ae, 0xe9e5da).at(c), Mat::Matte);
        for d in 0..3 { let f = d as f32; b = box_(b, vec3(23.0 - 1.4 * f, y + 1.5 + 3.0 * f, 0.0), vec3(11.0 - 1.6 * f, 3.0, 18.0 - 2.4 * f), 0.1, lod, white(0.45 + 0.12 * f)); b = box_(b, vec3(23.2 - 1.4 * f, y + 3.02 + 3.0 * f, 0.0), vec3(12.0 - 1.6 * f, 0.2, 19.4 - 2.4 * f), 0.0, lod, iron(0.7));
            if lod < 2 { for k in 0..(9 - d) { let n = (9 - d) as f32; b = panel(b, vec3(28.57 - 2.2 * f, y + 1.8 + 3.0 * f, (k as f32 - (n - 1.0) * 0.5) * 1.75), Vec3::X, 1.0, 1.1, Ink::matte(0x11161c)); } } }
        let m = vec3(43.0, s.rail(0.57) * 0.96, 0.0);
        b = b.bar(m, m + vec3(-3.0, 24.0, 0.0), 0.55, 0.25, by(lod, [10, 6, 4]), Ink::matte(0xa8835a));
        if lod < 2 { b = b.drum(m + vec3(-1.5, 12.0, 0.0), 1.0, 1.3, 9, white(0.6)); for z in [-9.0f32, 9.0] { b = stick(b, m + vec3(-2.7, 21.5, 0.0), vec3(m.x - 5.0, m.y, z), 0.06, 0.06, iron(0.2)); } b = stick(b, m + vec3(-2.7, 21.5, 0.0), vec3(79.0, s.rail(0.98), 0.0), 0.06, 0.06, iron(0.2)); }
        // Portholes in two rows, hawse and anchor.
        if lod < 2 { for side in [1.0f32, -1.0] { for (q, n) in [(0.83f32, 18), (0.7, 14)] { for k in 0..n / (1 + lod as i32) { let t = 0.26 + 0.6 * k as f32 / (n / (1 + lod as i32)) as f32; let p = s.at(t, q, side, -0.1); let e = s.at(t + 0.01, q, side, -0.1); let u = s.at(t, q + 0.03, side, -0.1); let (ex, uy) = ((e - p).normalize() * 0.42, (u - p).normalize() * 0.42); let hexa: Vec<Vec3> = (0..6).map(|j| { let (sn, cs) = (j as f32 / 6.0 * TAU * side).sin_cos(); p + ex * cs + uy * sn }).collect(); for j in 1..5 { b.put_tri(hexa[0], hexa[j], hexa[j + 1], Ink::new(0x0e1216, Mat::Sheen)); } } }
            let p = s.at(0.87, 0.74, side, -0.35); b = b.bar(p + Vec3::Y * 2.2, p - Vec3::Y * 1.6, 0.26, 0.26, 6, iron(0.25)).bar(p + vec3(1.7, -0.5, 0.0), p - Vec3::Y * 1.8, 0.1, 0.34, 6, iron(0.25)).bar(p - Vec3::Y * 1.8, p + vec3(-1.7, -0.5, 0.0), 0.34, 0.1, 6, iron(0.25)); } }
        if lod == 0 { b = bulwark(b, &s, 0.42, 0.99, 22); for (x, z) in [(58.0f32, 3.0f32), (58.0, -3.0), (64.0, 1.8), (64.0, -1.8)] { b = b.drum(vec3(x, s.rail(x / 75.0) * 0.965, z), 0.55, 1.4, 9, iron(0.5)); } b = b.bar(vec3(52.0, s.rail(0.7) * 0.965 + 1.0, -2.2), vec3(52.0, s.rail(0.7) * 0.965 + 1.0, 2.2), 1.0, 1.0, 12, iron(0.45)); }
        b
    })
}
/// A wooden ship with rags on her yards: 32 m, her mainmast 27 m up. 1: heeled, a mast gone by the board.
pub fn mast_wreck(v: u8, lod: u8) -> MeshData {
    let s = Shell { long: 32.0, beam: 8.2, deep: 5.4, from: -1.0, to: 1.0, rake: 1.8, sheer: 0.34, stations: by(lod, [16, 9, 5]), strakes: by(lod, [8, 4, 2]), gone: by(lod, [0.13, 0.09, 0.0]), torn: (false, false), wood: true, seed: v as f32 + 14.0 };
    let oak = Tones::new(0x33291f, 0x5d4b38, 0x8f7a60);
    let i = |c: f32| Ink::lin(oak.at(c), Mat::Matte);
    settled(Build::new(), lying(if v == 0 { 0.14 } else { 0.42 }, 0.04, 1.3), |b| {
        let mut b = s.build(b, &|t, q, k| if q > 0.74 && q < 0.86 { Ink::lin(hex(0xa98f5c).lerp(oak.face, 0.4 + 0.4 * k), Mat::Matte) } else { i(0.18 + 0.42 * q + 0.35 * (k - 0.5) + 0.05 * (t * 9.0).sin()) });
        s.deck(&mut b, -0.95, 0.9, 0.86, by(lod, [12, 6, 3]), &|k| Ink::lin(Tones::new(0x6b5a45, 0x948069, 0xb9a78d).at(0.2 + 0.2 * (k * 7 % 4) as f32), Mat::Matte), Some((-0.12, 0.16)));
        let y = |t: f32| s.rail(t) * 0.86;
        // The sterncastle, its gallery of windows, and the bowsprit.
        b = box_(b, vec3(-12.6, y(-0.8) + 1.4, 0.0), vec3(5.4, 2.8, 5.6), 0.08, lod, i(0.45));
        b = box_(b, vec3(-12.6, y(-0.8) + 2.9, 0.0), vec3(6.0, 0.22, 6.2), 0.04, lod, i(0.75));
        if lod < 2 { for k in 0..5 { b = panel(b, vec3(-15.34, y(-0.8) + 1.6, -2.0 + k as f32), -Vec3::X, 0.65, 1.2, Ink::new(0x2b3a3c, Mat::Sheen)); } b = panel(b, vec3(-9.86, y(-0.8) + 1.1, 1.0), Vec3::X, 0.95, 1.9, i(0.1)); }
        b = b.bar(vec3(14.5, y(0.9) + 0.4, 0.0), vec3(23.0, y(0.9) + 4.2, 0.0), 0.3, 0.14, by(lod, [8, 5, 4]), i(0.55));
        for (k, (x, tall)) in [(-8.0f32, 16.5f32), (0.5, 21.5), (8.6, 18.0)].into_iter().enumerate() {
            let foot = vec3(x, y(x / 16.0) - 0.5, 0.0); let gone = v == 1 && k == 2; let rake = vec3(-0.05, 1.0, 0.0);
            if gone { b = b.bar(foot, foot + Vec3::Y * 4.0, 0.36, 0.33, 8, i(0.5)); b = b.bar(foot + vec3(0.2, 4.0, 0.4), foot + vec3(3.0, 1.3, 13.5), 0.32, 0.16, 7, i(0.55)); continue; }
            b = b.bar(foot, foot + rake * tall * 0.58, 0.36, 0.28, by(lod, [8, 5, 4]), i(0.55)).bar(foot + rake * tall * 0.54, foot + rake * tall, 0.2, 0.08, by(lod, [7, 4, 3]), i(0.6));
            if lod < 2 { b = b.drum(foot + rake * tall * 0.55, 0.95, 0.16, 9, i(0.6)); }
            for (j, up) in [0.42f32, 0.7, 0.9].into_iter().enumerate() { if lod == 2 && j == 2 { continue; } let c = foot + rake * tall * up + Vec3::X * 0.3; let w = 4.6 * (1.15 - 0.62 * up); let tilt = 0.12 * ((k * 3 + j * 5 + v as usize) as f32).sin(); let d = vec3(0.0, tilt, 1.0).normalize() * w; b = b.bar(c - d, c + d, 0.11, 0.11, by(lod, [5, 3, 3]), i(0.5));
                // What the wind has left of the sail under it.
                if (k + j + v as usize) % 2 == 0 { let drop = tall * 0.2; let n = by(lod, [6, 3, 1]); for q in 0..n { let p = |q: i32| c + d * (-0.92 + 1.84 * q as f32 / n as f32); let hang = |q: i32| drop * (0.3 + 0.7 * ((q * 37 + k as i32 * 11 + j as i32 * 5) as f32).sin().abs()); let belly = 0.5; let (a, e) = (p(q), p(q + 1)); let (f, g) = (p(q + 1) + vec3(belly, -hang(q + 1), 0.0), p(q) + vec3(belly, -hang(q), 0.0)); let cv = |s: f32| Ink::lin(hex(0xd8cfb6) * (0.82 + 0.1 * (q % 3) as f32), Mat::Cloth).sway(s); let nn = (e - a).cross(g - a).normalize_or(Vec3::X); let w = [b.vert(a, nn, cv(0.0)), b.vert(e, nn, cv(0.0)), b.vert(f, nn, cv(0.8)), b.vert(g, nn, cv(0.8))]; b.index(w[0], w[1], w[2]); b.index(w[0], w[2], w[3]); } } }
            if lod == 0 { for z in [1.0f32, -1.0] { for q in 0..3 { let e = s.at((x - 1.2 + 1.2 * q as f32) / 16.0, 1.0, z, 0.0); b = stick(b, e, foot + rake * tall * 0.55, 0.035, 0.035, i(0.1)); } } }
        }
        b
    })
}
/// The supply barge on the bottom, her back broken and her cargo round her: 27 m. 1: whole, half sunk in the sand.
pub fn barge(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(4900 + v as u32);
    let paint = |c: f32| Ink::lin(Tones::new(0x3a3c3a, 0x5f6f70, 0x9aa6a0).at(c), Mat::Matte);
    let half = |b: Build, long: f32, bow: bool, l: &mut Luck| -> Build {
        // A box raked under at its bow, with an open hold, a coaming, tyres and bitts.
        let (w, h) = (8.4f32, 2.7f32); let rake = if bow { 3.4 } else { 0.4 }; let mut b = b;
        for s in [1.0f32, -1.0] { let z = w * 0.5 * s; let n = by(lod, [6, 3, 1]); for k in 0..n { let t = |k: i32| k as f32 / n as f32; let p = |q: f32, y: f32| vec3(q * (long - if y < 0.5 { rake } else { 0.0 }), y * h, z); let (a, c, e, f) = (p(t(k), 0.0), p(t(k + 1), 0.0), p(t(k + 1), 1.0), p(t(k), 1.0)); let i = rusted(t(k) * 2.0, 0.6, l.r(0.1, 0.7), 0x4a5a5c, 0x6e2a22); let (i, dark) = (i, iron(0.15)); let o = Vec3::Z * -0.06 * s; if s > 0.0 { b.put_quad(a, c, e, f, i); b.put_quad(f + o, e + o, c + o, a + o, dark); } else { b.put_quad(f, e, c, a, i); b.put_quad(a + o, c + o, e + o, f + o, dark); } }
            b = box_(b, vec3(long * 0.5, h * 0.82, z + 0.1 * s), vec3(long, 0.26, 0.24), 0.04, lod, Ink::matte(0x2a2422)); }
        let z = w * 0.5; b.put_quad(vec3(long - rake, 0.0, z), vec3(long - rake, 0.0, -z), vec3(long, h, -z), vec3(long, h, z), paint(0.4)); b.put_quad(vec3(0.0, 0.0, -z), vec3(0.0, 0.0, z), vec3(0.0, h, z), vec3(0.0, h, -z), iron(0.12)); b.put_quad(vec3(0.06, h, -z), vec3(0.06, h, z), vec3(0.06, 0.0, z), vec3(0.06, 0.0, -z), iron(0.15)); b.put_quad(vec3(long - 0.06, h, z), vec3(long - 0.06, h, -z), vec3(long - rake - 0.06, 0.0, -z), vec3(long - rake - 0.06, 0.0, z), iron(0.15)); b.put_quad(vec3(0.0, 0.0, z), vec3(0.0, 0.0, -z), vec3(long - rake, 0.0, -z), vec3(long - rake, 0.0, z), iron(0.3));
        for s in [1.0f32, -1.0] { b = box_(b, vec3(long * 0.5, h, s * 3.4), vec3(long, 0.16, 1.6), 0.03, lod, paint(0.6)); b = box_(b, vec3(long * 0.42, h + 0.4, s * 2.65), vec3(long * 0.8, 0.8, 0.14), 0.03, lod, iron(0.55)); }
        b = box_(b, vec3(long * 0.91, h, 0.0), vec3(long * 0.18, 0.16, 5.4), 0.03, lod, paint(0.65)); b = box_(b, vec3(long * 0.82, h + 0.4, 0.0), vec3(0.14, 0.8, 5.3), 0.03, lod, iron(0.55)); b = box_(b, vec3(long * 0.42, 0.35, 0.0), vec3(long * 0.8, 0.14, 5.2), 0.0, lod, iron(0.2));
        if lod == 0 { for (x, s) in [(0.9f32, 1.0f32), (0.9, -1.0), (0.15, 1.0)] { for d in [0.0f32, 0.7] { b = b.drum(vec3(long * x - d, h, 3.5 * s), 0.19, 0.7, 7, iron(0.35)); } } }
        if lod == 0 { for k in 0..3 { for s in [1.0f32, -1.0] { let c = vec3(long * (0.2 + 0.28 * k as f32), h * 0.5, s * (w * 0.5 + 0.22)); let ring: Vec<Vec3> = (0..=7).map(|j| { let (sn, cs) = (j as f32 / 7.0 * TAU).sin_cos(); c + vec3(cs, sn, 0.0) * 0.45 }).collect(); b = tube(b, &ring, 3, |_, _| 0.18, |_, _| Ink::matte(0x1c1c1e)); } } }
        b
    };
    let mut b = Build::new();
    if v == 0 {
        b = b.within(Mat4::from_translation(vec3(0.8, -0.3, 0.0)) * Mat4::from_euler(EulerRot::YZX, 0.16, -0.06, 0.1), |b| half(b, 13.5, true, &mut l));
        b = b.within(Mat4::from_translation(vec3(-1.4, -0.2, 0.8)) * Mat4::from_euler(EulerRot::YZX, std::f32::consts::PI - 0.22, -0.02, 0.17), |b| half(b, 12.5, false, &mut l));
        b = b.bar(vec3(-1.5, 0.3, 2.0), vec3(2.2, 2.4, 2.6), 0.1, 0.08, 5, iron(0.5)).bar(vec3(-1.6, 1.2, -2.4), vec3(1.6, 0.4, -1.2), 0.1, 0.08, 5, iron(0.5));
    } else { b = b.within(Mat4::from_translation(vec3(-13.0, -1.2, 0.0)) * Mat4::from_euler(EulerRot::YZX, 0.0, 0.05, -0.12), |b| half(b, 26.0, true, &mut l)); }
    let boxes = [(0x2f6f7a, vec3(5.2, 0.9, 6.6), 0.4), (0xb8622a, vec3(-5.5, 0.85, -6.4), 1.1), (0xa87f4f, vec3(8.5, 0.6, -6.0), 0.2), (0xa87f4f, vec3(-9.5, 0.55, 6.8), 2.0), (0x8c6a42, vec3(0.8, 0.5, 8.2), 0.8)];
    for (k, (c, at, a)) in boxes.into_iter().enumerate() { let big = k < 2; if lod == 2 && !big { continue; } let size = if big { vec3(3.6, 2.0, 1.9) } else { vec3(1.4, 1.2, 1.2) }; b = b.within(Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YZX, a, 0.14 * a.sin(), 0.22 * a.cos()), at), |mut b| { b = box_(b, Vec3::ZERO, size, 0.05, lod, Ink::matte(c)); if lod == 0 { for x in [-0.38f32, 0.0, 0.38] { b = b.cube(vec3(x * size.x, 0.0, 0.0), vec3(0.1, size.y + 0.07, size.z + 0.07), 0.0, Ink::matte(c).tone(0.72)); } } b }); }
    grounded(b.mesh(), 0.45, 2.5)
}

fn glacier(b: Build, l: &mut Luck, at: Vec3, size: Vec3, high: f32, sub: u32) -> Build { let mut s = stone(l, sub, 14, 0.55, 0.06, size); for p in &mut s.0 { *p += at; } solid(b, &s, 15.0, frozen(0.3, high, at.x)) }
/// A cathedral spire of ice with its lesser ones about it: 40 m, and 27.
pub fn ice_spire(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(5100 + v as u32);
    let k0 = [1.0f32, 0.68][v as usize % 2];
    let mut b = Build::new();
    let sides = by(lod, [8, 6, 4]);
    for k in 0..by(lod, [15, 9, 4]) {
        let a = k as f32 * 2.4 + v as f32; let q = k as f32 / 15.0;
        let h = if k == 0 { 40.0 } else { 31.0 * (1.0 - q).powf(1.3) * l.r(0.8, 1.1) + 3.0 } * k0;
        let o = round(a) * k0 * if k == 0 { 0.0 } else { 2.6 + 7.0 * q };
        spike(&mut b, o - Vec3::Y * 2.5, o * 1.12 + round(a) * h * 0.035 + Vec3::Y * h, h * l.r(0.085, 0.11) + 0.5 * k0, sides, a);
    }
    for k in 0..by(lod, [5, 3, 1]) { let a = k as f32 * 2.4 + 0.8; let r = l.r(3.5, 5.0) * k0; b = glacier(b, &mut l, if lod >= 2 { Vec3::ZERO } else { round(a) * 6.5 * k0 }, if lod >= 2 { vec3(9.0, 3.2, 9.0) * k0 } else { vec3(r, r * 0.65, r) }, 5.0 * k0, by(lod, [if k < 2 { 2 } else { 1 }, 1, 0])); }
    open(b.mesh(), |p, n| (0.7 + 0.3 * smooth(-1.0, 12.0 * k0, p.y)) * (0.85 + 0.15 * smooth(-0.8, 0.2, n.y)))
}
/// An arch the sea has cut through a berg: 0 is 46 m across and 25 high, wide enough to sail under; 1 is 30 by 19. It spans along z.
pub fn ice_arch(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(5200 + v as u32);
    let (w, h, thick) = [(17.5f32, 19.5f32, 5.2f32), (11.0, 14.5, 3.8)][v as usize % 2];
    let (n, sides) = (by(lod, [22usize, 11, 6]), by(lod, [14usize, 8, 5]));
    let s0 = v as f32 * 9.0;
    let rings: Vec<Vec<Vec3>> = (0..=n).map(|k| {
        let t = k as f32 / n as f32; let a = t * std::f32::consts::PI; let c = vec3(1.2 * (a * 2.0).sin(), h * a.sin().powf(0.75) - 3.0 * (1.0 - smooth(0.0, 0.12, t.min(1.0 - t))), -w * a.cos());
        let d = vec3(0.0, a.cos(), a.sin() * 0.9).normalize(); let up = Vec3::X.cross(d).normalize(); let r = thick * (0.72 + 0.75 * (1.0 - smooth(0.0, 0.33, t.min(1.0 - t))));
        (0..sides).map(|j| { let b = j as f32 / sides as f32 * TAU; let (sn, cs) = b.sin_cos(); let o = Vec3::X * cs * 1.15 - up * sn; let p = c + o * r; c + o * r * (1.0 + 0.2 * wob(p * 0.28, s0) + 0.1 * wob(p * 0.9, s0 + 3.0)) }).collect()
    }).collect();
    let mut pts: Vec<Vec3> = rings.iter().flatten().copied().collect(); let mut tris = vec![];
    for k in 0..n { for j in 0..sides { let (a, c, e, f) = (k * sides + j, k * sides + (j + 1) % sides, (k + 1) * sides + (j + 1) % sides, (k + 1) * sides + j); if (j + k) % 2 == 0 { tris.extend([[a, c, e], [a, e, f]]); } else { tris.extend([[a, c, f], [c, e, f]]); } } }
    for (r, flip) in [(0, true), (n, false)] { let m = pts.len(); pts.push(rings[r].iter().sum::<Vec3>() / sides as f32); for j in 0..sides { let (a, c) = (r * sides + j, r * sides + (j + 1) % sides); tris.push(if flip { [m, c, a] } else { [m, a, c] }); } }
    let mut b = solid(Build::new(), &(pts, tris), 14.0, frozen(0.35, h, s0));
    for (k, z) in [-1.0f32, 1.0].into_iter().enumerate() { b = glacier(b, &mut l, vec3(3.0 - 6.0 * k as f32, 0.6, z * (w + 2.5)), vec3(thick * 1.7, thick * 0.9, thick * 1.5), h * 0.5, by(lod, [2, 1, 0])); }
    if lod < 2 { for k in 0..5 { let z = (k as f32 - 2.0) * w * 0.28; let y = h * (1.0 - (z / w).powi(2)).max(0.0).powf(0.375) - thick * 0.62; let e = vec3(0.6 * (k as f32).sin(), y, z); spike(&mut b, e, e - Vec3::Y * l.r(1.6, 3.6), 0.4, 5, k as f32); } }
    open(b.mesh(), |p, n| (0.72 + 0.28 * smooth(-1.0, 8.0, p.y)) * (0.72 + 0.28 * smooth(-0.9, 0.1, n.y)))
}
