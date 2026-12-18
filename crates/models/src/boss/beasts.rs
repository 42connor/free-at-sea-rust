//! The four that swim and fly: the Kraken's head and eye (its arms are the legend's), Old Scar, the Storm Roc, the Ice Wyrm.
use super::*;

// ── The Kraken: 0 the head, its middle at the waterline and the socket on +x; 1 the eye that opens in it ──
pub fn kraken(n: u8) -> MeshData {
    let red = Ink::sheen(0x6e1f2a); let b = Build::new();
    match n {
        0 => {
            let mut b = b.ball(vec3(0.0, 1.2, 0.0), vec3(4.6, 4.2, 4.4), 14, 26, red);
            // The mantle, leaning back, and its two fins.
            b = b.within(turned(vec3(-1.6, 3.6, 0.0), Quat::from_rotation_z(0.5)), |b| b.lathe(&[(3.6, 0.0), (3.9, 1.8), (3.5, 4.2), (2.5, 6.6), (1.2, 8.4), (0.0, 9.0)].map(|(x, y)| v2(x, y)), 22, red));
            for s in [1.0, -1.0] { b = blade(b, &[vec3(-4.6, 8.4, s * 1.6), vec3(-6.6, 10.6, s * 5.2), vec3(-5.9, 7.4, s * 4.6), vec3(-3.9, 6.6, s * 2.6)], 0.5, red); }
            // The brow over the socket, and a collar where the arms go down.
            b = b.within(turned(vec3(3.9, 4.25, 0.0), Quat::from_rotation_z(-0.5)), |b| b.ball(Vec3::ZERO, vec3(0.9, 0.55, 2.3), 6, 12, red));
            b = b.within(at(vec3(0.0, -2.2, 0.0)), |b| b.lathe(&[(5.2, -2.0), (4.9, 0.0), (4.3, 1.2)].map(|(x, y)| v2(x, y)), 26, red));
            let b = skin(b, 0xc9a08f, 0.28);
            // Barnacles, and the dark it looks out of.
            let mut b = b.ball(vec3(4.3, 2.6, 0.0), vec3(0.45, 1.75, 1.75), 6, 16, Ink::matte(0x12040a));
            for k in 0..14 { let (a, e) = (k as f32 * 2.4, 0.5 + 0.9 * ((k * 7 % 5) as f32 / 5.0)); let d = vec3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()); if d.x > 0.6 { continue; } b = b.drum(vec3(0.0, 1.2, 0.0) + d * vec3(4.5, 4.1, 4.3), 0.28, 0.2, 7, Ink::matte(0xb9b4a0)); }
            b.mesh()
        }
        _ => b.ball(Vec3::ZERO, vec3(0.5, 1.45, 1.45), 8, 20, glow(0xffc030)).ball(vec3(0.3, 0.0, 0.0), vec3(0.3, 1.25, 0.26), 6, 10, Ink::matte(0x070303))
            .within(turned(Vec3::ZERO, Quat::from_rotation_z(-HALF)), |b| b.lathe(&[(1.45, 0.0), (1.72, 0.12), (1.55, 0.3)].map(|(x, y)| v2(x, y)), 20, Ink::sheen(0x4a1018))).mesh(),
    }
}

// ── Old Scar: 0 the body, nose to +x; 1 the under jaw, from its hinge ──
const BACK: [[f32; 4]; 10] = [[-3.7, 0.16, 0.08, 0.14], [-3.1, 0.3, 0.2, 0.1], [-2.2, 0.55, 0.45, 0.05], [-1.0, 0.88, 0.8, 0.0], [0.3, 1.05, 1.02, 0.0], [1.5, 0.92, 1.0, 0.05], [2.3, 0.6, 0.86, 0.2], [2.9, 0.42, 0.66, 0.2], [3.4, 0.26, 0.4, 0.14], [3.7, 0.04, 0.05, 0.08]];
pub fn scar(n: u8) -> MeshData {
    let grey = Ink::sheen(0x4d5661); let white = Ink::matte(0xeeeee4); let b = Build::new();
    match n {
        0 => {
            let mut b = b.join(&hull(&BACK, 30, 18, grey), Mat4::IDENTITY);
            // Fins: the back one notched, the tail a tall crescent.
            b = blade(b, &[vec3(0.5, 0.95, 0.0), vec3(-0.3, 2.5, 0.0), vec3(-0.75, 2.35, 0.0), vec3(-0.6, 1.9, 0.0), vec3(-1.05, 1.75, 0.0), vec3(-1.1, 0.8, 0.0)], 0.16, grey);
            b = blade(b, &[vec3(-3.3, 0.1, 0.0), vec3(-4.2, 1.2, 0.0), vec3(-4.9, 2.0, 0.0), vec3(-4.1, 0.25, 0.0)], 0.12, grey);
            b = blade(b, &[vec3(-3.3, 0.1, 0.0), vec3(-4.0, 0.0, 0.0), vec3(-4.6, -1.15, 0.0), vec3(-3.9, -0.6, 0.0)], 0.12, grey);
            for s in [1.0, -1.0] { b = blade(b, &[vec3(1.5, -0.45, s * 0.85), vec3(0.6, -1.0, s * 2.6), vec3(0.2, -0.95, s * 2.5), vec3(0.5, -0.5, s * 0.9)], 0.12, grey); b = blade(b, &[vec3(-1.9, -0.3, s * 0.4), vec3(-2.4, -0.6, s * 0.95), vec3(-2.5, -0.3, s * 0.4)], 0.08, grey); }
            let b = b.paint(|p, n, c| { let k = 0.85 + 0.3 * noise(p * 2.0); mix(c * k, hex(0xe9ebe6), sm(-0.05, -0.45, n.y) * sm(0.35, -0.1, p.y)) });
            // What it has come through: three raked along one flank, one across the eye it lost.
            let scar = Ink::matte(0xd9a09a); let mut b = b;
            for k in 0..3 { let a = 0.55 - k as f32 * 0.3; for j in 0..5 { let x = 1.2 - j as f32 * 0.45; b = b.bar(on(&BACK, x, a + j as f32 * 0.03, 1.0), on(&BACK, x - 0.45, a + (j + 1) as f32 * 0.03, 1.0), 0.05, 0.05, 5, scar); } }
            for j in 0..3 { let x = 3.0 - j as f32 * 0.3; b = b.bar(on(&BACK, x, PI - 0.9 + j as f32 * 0.35, 1.0), on(&BACK, x - 0.3, PI - 0.55 + j as f32 * 0.35, 1.0), 0.045, 0.045, 5, scar); }
            b = b.ball(on(&BACK, 2.75, 0.35, 0.97), Vec3::splat(0.1), 5, 8, Ink::sheen(0x050505)).ball(on(&BACK, 2.75, PI - 0.35, 0.97), Vec3::splat(0.1), 5, 8, Ink::matte(0xd8d8d0));
            for k in 0..5 { let x = 1.95 - k as f32 * 0.16; for a in [0.0, PI] { b = b.bar(on(&BACK, x, a - 0.25 * a.cos(), 1.0), on(&BACK, x - 0.05, a + 0.3 * a.cos(), 1.0), 0.025, 0.025, 4, Ink::matte(0x1c2026)); } }
            // The roof of its mouth, and the upper teeth.
            b = b.ball(vec3(2.85, -0.2, 0.0), vec3(0.75, 0.1, 0.5), 5, 10, Ink::matte(0x5a0d12));
            for k in 0..9 { for s in [1.0, -1.0] { let u = k as f32 / 8.0; let p = vec3(2.25 + 1.2 * u, -0.2 - 0.03 * u, s * (0.6 - 0.5 * u * u)); b = spike(b, p + Vec3::Y * 0.05, p - Vec3::Y * (0.3 - 0.08 * u), 0.07, white); } }
            b.mesh()
        }
        _ => {
            let st = [[0.0, 0.17, 0.64, -0.12], [0.6, 0.15, 0.56, -0.1], [1.05, 0.1, 0.36, -0.06], [1.3, 0.03, 0.06, -0.03]];
            let b = b.join(&hull(&st, 10, 14, Ink::matte(0xe9ebe6)), Mat4::IDENTITY).paint(|_, n, c| mix(c, hex(0x5a0d12), sm(0.3, 0.7, n.y)));
            let mut b = b; for k in 0..8 { for s in [1.0, -1.0] { let u = k as f32 / 7.0; let p = vec3(0.12 + 1.1 * u, 0.0, s * (0.56 - 0.46 * u * u)); b = spike(b, p - Vec3::Y * 0.05, p + Vec3::Y * (0.27 - 0.08 * u), 0.065, white); } }
            b.mesh()
        }
    }
}

// ── The Storm Roc: 0 body, head and tail; 1 the inner wing from the shoulder along +z; 2 the outer wing from the wrist ──
const SLATE: u32 = 0x27303b;
const SPARK: u32 = 0x7fc4ff;
pub fn roc(n: u8) -> MeshData {
    let slate = Ink::matte(SLATE); let pale = Ink::matte(0x56616e); let b = Build::new();
    match n {
        0 => {
            let st = [[-3.7, 0.1, 0.3, 0.3], [-3.2, 0.35, 0.6, 0.25], [-2.0, 0.9, 1.0, 0.1], [-0.5, 1.35, 1.4, 0.0], [1.0, 1.25, 1.2, 0.0], [2.0, 0.75, 0.65, 0.4], [2.7, 0.4, 0.4, 0.7]];
            let mut b = b.join(&hull(&st, 22, 18, slate), Mat4::IDENTITY);
            b = b.tube(&[vec3(1.9, 0.45, 0.0), vec3(2.9, 0.85, 0.0), vec3(3.7, 0.98, 0.0), vec3(4.1, 0.95, 0.0)], 12, |u| 0.62 - 0.14 * u, slate);
            b = b.ball(vec3(4.2, 0.95, 0.0), vec3(0.8, 0.62, 0.58), 8, 14, slate);
            let b = b.paint(|p, n, c| mix(c * (0.8 + 0.4 * noise(p * 1.4)), hex(0x8792a0), sm(-0.1, -0.6, n.y) * sm(-3.0, 0.0, p.x)));
            // The beak, hooked; a white crest; eyes with the storm in them.
            let horn = Ink::sheen(0xe0b030);
            let mut b = b.tube(&[vec3(4.75, 0.98, 0.0), vec3(5.4, 0.92, 0.0), vec3(5.85, 0.7, 0.0), vec3(5.95, 0.35, 0.0)], 9, |u| 0.36 * (1.0 - u).powf(0.7) + 0.02, horn).tube(&[vec3(4.7, 0.7, 0.0), vec3(5.2, 0.6, 0.0), vec3(5.6, 0.5, 0.0)], 7, |u| 0.22 * (1.0 - u) + 0.02, horn);
            for k in 0..6 { let z = (k as f32 - 2.5) * 0.16; b = feather(b, vec3(4.2 - z.abs() * 0.5, 1.45, z), vec3(2.6 - z.abs(), 2.5 - z.abs() * 0.8, z * 2.4), 0.3, Vec3::Z, Ink::matte(0xe8ecf0)); }
            for s in [1.0, -1.0] {
                b = b.ball(vec3(4.55, 1.12, s * 0.46), Vec3::splat(0.13), 5, 9, glow(0xa8d8ff)).ball(vec3(4.5, 1.3, s * 0.42), vec3(0.3, 0.07, 0.16), 4, 8, slate);
                // Talons, held up under it.
                let (hip, foot) = (vec3(-0.6, -1.0, s * 0.7), vec3(0.2, -1.95, s * 0.75)); b = b.bar(hip, foot, 0.3, 0.14, 8, pale);
                for k in 0..3 { let z = (k as f32 - 1.0) * 0.26; let m = foot + vec3(0.45, -0.1, z); b = b.bar(foot, m, 0.1, 0.08, 6, horn); b = spike(b, m, m + vec3(0.25, -0.5, 0.0), 0.085, Ink::sheen(0x15171a)); }
            }
            // The tail, fanned.
            for k in 0..9 { let a = (k as f32 - 4.0) * 0.16; let d = vec3(-a.cos(), 0.0, a.sin()); b = feather(b, vec3(-3.1, 0.3 + 0.02 * (k % 2) as f32, a * 2.0), vec3(-3.1, 0.25, a * 2.0) + d * (3.9 - a.abs() * 1.2), 0.75, Vec3::Y, if k % 2 == 0 { slate } else { pale }); }
            for k in [0usize, 4, 8] { let a = (k as f32 - 4.0) * 0.16; let d = vec3(-a.cos(), 0.0, a.sin()); let tip = vec3(-3.1, 0.3, a * 2.0) + d * (3.9 - a.abs() * 1.2); b = b.bar(tip - d * 1.3 + Vec3::Y * 0.06, tip + Vec3::Y * 0.06, 0.05, 0.02, 4, glow(SPARK)); }
            b.mesh()
        }
        1 => {
            // Alike above and below, so that turned over it is the other wing.
            let mut b = b.bar(vec3(0.5, 0.0, -0.3), vec3(0.95, 0.0, 5.7), 0.42, 0.3, 9, slate);
            b = b.join(&hull(&[[-2.3, 0.05, 2.8, 0.0], [-0.8, 0.16, 2.8, 0.0], [0.6, 0.22, 2.8, 0.0], [1.05, 0.06, 2.8, 0.0]], 6, 10, slate), at(vec3(0.0, 0.0, 2.8)));
            for k in 0..8 { let z = 0.3 + k as f32 * 0.72; b = feather(b, vec3(-1.9, 0.03 * (k % 2) as f32, z), vec3(-4.2 - 0.12 * k as f32, 0.0, z + 0.5), 0.8, Vec3::Y, if k % 2 == 0 { pale } else { slate }); }
            let b = b.paint(|p, _, c| c * (0.85 + 0.3 * noise(p * 1.3)));
            b.bar(vec3(0.9, 0.0, 0.3), vec3(1.3, 0.0, 5.6), 0.07, 0.07, 5, glow(SPARK)).mesh()
        }
        _ => {
            let mut b = b.bar(vec3(0.95, 0.0, -0.2), vec3(0.2, 0.0, 5.0), 0.32, 0.1, 8, slate);
            for k in 0..10 { let u = k as f32 / 9.0; let a = u * 1.35; let root = vec3(0.7 - 0.6 * u, 0.02 * (k % 2) as f32, 0.2 + 4.6 * u); let d = vec3(-a.cos(), 0.0, a.sin()); let tip = root + d * (4.4 - 0.9 * (u - 0.6).abs());
                b = feather(b, root, tip, 0.85, Vec3::Y, if k % 2 == 0 { slate } else { pale }); }
            let b = b.paint(|p, _, c| c * (0.85 + 0.3 * noise(p * 1.3)));
            // Its long feathers carry a charge at their tips.
            let mut b = b; for k in (1..10).step_by(2) { let u = k as f32 / 9.0; let a = u * 1.35; let root = vec3(0.7 - 0.6 * u, 0.0, 0.2 + 4.6 * u); let d = vec3(-a.cos(), 0.0, a.sin()); let tip = root + d * (4.4 - 0.9 * (u - 0.6).abs()); b = b.bar(tip - d * 1.4, tip, 0.07, 0.02, 5, glow(SPARK)); }
            b.bar(vec3(1.3, 0.0, 0.0), vec3(0.45, 0.0, 4.9), 0.07, 0.04, 5, glow(SPARK)).mesh()
        }
    }
}

// ── The Ice Wyrm: 0 the head from where the neck joins; 1 the under jaw; 2 a coil about its middle; 3 the tail ──
const ICE: u32 = 0x9fcfe6;
const FROST: u32 = 0x58c8ff;
fn rime(b: Build) -> Build { b.paint(|p, n, c| { let k = 0.8 + 0.45 * noise(p * 1.6) * (0.7 + 0.6 * noise(p * 6.0)); mix(mix(c * k, hex(0x2f6f9a), sm(-0.1, -0.7, n.y)), hex(0xf4fbff), sm(0.55, 0.9, n.y) * 0.8) }) }
fn shard(b: Build, a: Vec3, to: Vec3, r: f32) -> Build { b.bar(a, to, r, r * 0.05, 5, Ink::sheen(0xd8f4ff)) }
pub fn wyrm(n: u8) -> MeshData {
    let ice = Ink::sheen(ICE); let fang = Ink::sheen(0xf2fbff); let b = Build::new();
    match n {
        0 => {
            let st = [[-0.4, 0.8, 0.8, 0.0], [0.0, 1.0, 1.0, 0.0], [0.9, 1.0, 1.15, 0.1], [1.8, 0.68, 1.0, 0.28], [2.8, 0.45, 0.7, 0.1], [3.6, 0.28, 0.45, 0.0], [3.85, 0.05, 0.1, 0.0]];
            let mut b = rime(b.join(&hull(&st, 22, 18, ice), Mat4::IDENTITY));
            for s in [1.0, -1.0] {
                // Horns of old ice, swept back, and a frill of lesser ones.
                b = b.tube(&[vec3(0.7, 0.85, s * 0.6), vec3(-0.3, 1.7, s * 0.95), vec3(-1.5, 2.2, s * 1.2), vec3(-2.6, 2.1, s * 1.25)], 7, |u| 0.3 * (1.0 - u) + 0.02, Ink::sheen(0xd8f4ff));
                for k in 0..4 { let a = 0.3 + k as f32 * 0.42; b = shard(b, vec3(0.2, a.sin() * 0.9, s * a.cos() * 0.95), vec3(-1.3 - 0.2 * k as f32, a.sin() * 1.6, s * a.cos() * 2.0), 0.17); }
                b = b.ball(on(&st, 2.0, if s > 0.0 { 0.75 } else { PI - 0.75 }, 0.97), Vec3::splat(0.17), 5, 10, glow(FROST));
                b = b.ball(on(&st, 2.05, if s > 0.0 { 1.0 } else { PI - 1.0 }, 1.0) + Vec3::Y * 0.08, vec3(0.42, 0.1, 0.2), 4, 8, ice);
                b = b.ball(on(&st, 3.55, if s > 0.0 { 0.9 } else { PI - 0.9 }, 0.95), Vec3::splat(0.06), 4, 6, Ink::matte(0x10222c));
                b = shard(b, vec3(3.2, -0.2, s * 0.34), vec3(3.3, -1.05, s * 0.36), 0.13);
                for k in 0..6 { let u = k as f32 / 5.0; let p = vec3(1.3 + 1.7 * u, -0.34 + 0.08 * u, s * (0.8 - 0.4 * u)); b = spike(b, p + Vec3::Y * 0.08, p - Vec3::Y * 0.3, 0.07, fang); }
            }
            b = b.ball(vec3(2.2, -0.3, 0.0), vec3(1.2, 0.1, 0.6), 5, 10, Ink::matte(0x16384c));
            b.mesh()
        }
        1 => {
            let st = [[0.0, 0.3, 0.85, -0.12], [1.2, 0.26, 0.75, -0.1], [2.2, 0.18, 0.5, -0.04], [2.62, 0.05, 0.15, 0.0]];
            let mut b = rime(b.join(&hull(&st, 12, 14, ice), Mat4::IDENTITY));
            for s in [1.0, -1.0] { for k in 0..7 { let u = k as f32 / 6.0; let p = vec3(0.3 + 2.1 * u, 0.02, s * (0.72 - 0.5 * u * u)); b = spike(b, p - Vec3::Y * 0.06, p + Vec3::Y * (0.36 - 0.1 * u), 0.065, fang); } }
            // The cold it breathes shows in its throat.
            b.ball(vec3(1.0, 0.16, 0.0), vec3(0.85, 0.06, 0.45), 4, 10, glow(0x9fe8ff)).mesh()
        }
        2 => {
            let st = [[-1.6, 0.55, 0.55, 0.0], [-1.3, 0.96, 0.96, 0.0], [0.0, 1.06, 1.06, 0.0], [1.3, 0.96, 0.96, 0.0], [1.6, 0.55, 0.55, 0.0]];
            let mut b = rime(b.join(&hull(&st, 14, 18, ice), Mat4::IDENTITY));
            for k in 0..3 { let x = (k as f32 - 1.0) * 0.85; b = shard(b, vec3(x + 0.3, 0.85, 0.0), vec3(x - 0.5, 2.1 - 0.2 * (k as f32 - 1.0).abs(), 0.0), 0.26); }
            for s in [1.0, -1.0] { b = shard(b, vec3(0.3, 0.2, s * 0.9), vec3(-0.7, 0.5, s * 1.9), 0.2); b = b.ball(vec3(0.0, -0.1, s * 1.0), vec3(0.5, 0.12, 0.1), 4, 8, glow(FROST)); }
            b.mesh()
        }
        _ => {
            let st = [[-5.0, 0.04, 0.04, 0.0], [-4.4, 0.16, 0.16, 0.0], [-3.0, 0.42, 0.42, 0.0], [-1.5, 0.72, 0.72, 0.0], [0.0, 0.96, 0.96, 0.0], [0.3, 0.6, 0.6, 0.0]];
            let mut b = rime(b.join(&hull(&st, 18, 16, ice), Mat4::IDENTITY));
            for k in 0..4 { let x = -0.5 - k as f32 * 1.0; let h = 0.85 - 0.17 * k as f32; b = shard(b, vec3(x + 0.25, h * 0.85, 0.0), vec3(x - 0.5, h + 0.9 - 0.15 * k as f32, 0.0), 0.22 - 0.03 * k as f32); }
            // The end of it: a mace of ice.
            for d in [vec3(-1.0, 0.0, 0.0), vec3(-0.5, 0.9, 0.0), vec3(-0.5, -0.9, 0.0), vec3(-0.5, 0.0, 0.9), vec3(-0.5, 0.0, -0.9)] { b = shard(b, vec3(-4.5, 0.0, 0.0), vec3(-4.6, 0.0, 0.0) + d * 1.5, 0.24); }
            b.mesh()
        }
    }
}
