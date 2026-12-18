//! The three that stand: the Colossus of piled stone, the Gaunt Mother, the Drowned Captain. Each to its `Rig`.
//! 0 trunk (hips at the origin), 1 head, 2 upper arm, 3 forearm, 4 thigh, 5 shin (all hang down -y), 6 and 7 their own.
use super::*;
use fas_core::boss::Rig;

pub fn piece(id: BossId, n: u8, r: Rig) -> MeshData {
    match id { BossId::Colossus => colossus(n, r), BossId::Mother => mother(n, r), _ => captain(n, r) }
}

// ── The Colossus: blocks of weathered stone, moss on its shoulders, an amber light in its one eye and in its knees ──
const ROCK: u32 = 0x77726a;
const EMBER: u32 = 0xffa028;
fn block(b: Build, mid: Vec3, size: Vec3, yaw: f32) -> Build { b.within(turned(mid, Quat::from_rotation_y(yaw)), |b| b.cube(Vec3::ZERO, size, size.min_element() * 0.16, Ink::matte(ROCK))) }
fn colossus(n: u8, r: Rig) -> MeshData {
    let rock = Ink::matte(ROCK); let t = r.thick; let b = Build::new();
    match n {
        0 => {
            let mut b = block(b, vec3(0.0, 0.3, 0.0), vec3(1.9, 1.5, r.hipw * 2.0 + 1.0), 0.0);
            b = block(b, vec3(0.0, 1.6, 0.0), vec3(1.5, 1.4, 2.5), 0.14);
            b = block(b, vec3(0.1, r.torso - 1.1, 0.0), vec3(2.5, 2.4, r.sh * 2.0 - 0.2), 0.0);
            for s in [1.0, -1.0] { b = b.ball(vec3(0.0, r.torso - 0.35, s * r.sh), vec3(1.2, 1.15, 1.25), 7, 12, rock); b = block(b, vec3(-0.2, r.torso + 0.6, s * (r.sh - 0.3)), vec3(0.9, 0.7, 1.1), 0.5 * s); }
            b = b.drum(vec3(0.0, r.torso, 0.0), 0.62, 0.55, 10, rock);
            // A spine of standing stones, and a belt of them.
            for k in 0..4 { b = block(b, vec3(-1.3 + 0.1 * (k % 2) as f32, 1.5 + k as f32 * 0.85, 0.0), vec3(0.7, 0.75, 0.9), 0.3 + k as f32); }
            for (a, p) in ring_of(7, 1.0) { b = block(b, vec3(p.x * 0.95, 1.0, p.z * 1.5), vec3(0.5, 0.45, 0.6), a); }
            let b = stone(b, 1.0);
            // Something grows on it.
            let mut g = Build::new(); for (k, s) in [(0.0, 1.0f32), (1.0, -1.0), (2.0, 1.0)] { g = g.ball(vec3(-0.3 + 0.35 * k, r.torso + 0.75 + 0.1 * k, s * (r.sh - 0.2 * k)), vec3(0.75, 0.3, 0.8), 4, 9, Ink::new(0x44642f, Mat::Leaf).sway(0.1)); }
            b.join(&g.mesh(), Mat4::IDENTITY).mesh()
        }
        1 => {
            let h = r.head; let mut b = block(b, Vec3::ZERO, vec3(h * 1.75, h * 1.9, h * 1.7), 0.0);
            b = block(b, vec3(h * 0.6, h * 0.62, 0.0), vec3(h * 0.8, h * 0.36, h * 1.85), 0.0);
            b = block(b, vec3(h * 0.25, -h * 0.85, 0.0), vec3(h * 1.4, h * 0.5, h * 1.35), 0.0);
            for s in [1.0, -1.0] { b = block(b, vec3(-0.1, h * 0.2, s * h * 0.95), vec3(h * 0.7, h * 0.9, h * 0.3), 0.0); }
            let b = stone(b, 0.8);
            // The socket its eye sits in.
            b.ball(vec3(h * 0.86, 0.1, 0.0), vec3(0.1, h * 0.44, h * 0.44), 5, 12, Ink::matte(0x0b0907)).mesh()
        }
        2 => { let mut b = b.ball(Vec3::ZERO, Vec3::splat(t * 1.1), 6, 10, rock); b = block(b, vec3(0.0, -r.upper * 0.35, 0.0), vec3(t * 1.55, r.upper * 0.52, t * 1.55), 0.2); b = block(b, vec3(0.0, -r.upper * 0.78, 0.0), vec3(t * 1.3, r.upper * 0.42, t * 1.3), -0.3); stone(b, 0.5).mesh() }
        3 => {
            let mut b = b.ball(Vec3::ZERO, Vec3::splat(t * 0.95), 6, 10, rock); b = block(b, vec3(0.0, -r.fore * 0.36, 0.0), vec3(t * 1.5, r.fore * 0.56, t * 1.5), 0.15);
            b = block(b, vec3(0.0, -r.fore * 0.83, 0.0), vec3(t * 2.0, r.fore * 0.44, t * 2.0), 0.0);
            for k in 0..3 { b = block(b, vec3(t * 0.9, -r.fore * 0.95, (k as f32 - 1.0) * t * 0.62), vec3(t * 0.6, t * 0.6, t * 0.52), 0.0); }
            stone(b, 0.3).mesh()
        }
        4 => { let mut b = b.ball(Vec3::ZERO, Vec3::splat(t * 1.1), 6, 10, rock); b = block(b, vec3(0.0, -r.thigh * 0.5, 0.0), vec3(t * 1.75, r.thigh * 0.8, t * 1.75), 0.1); stone(b, 0.4).mesh() }
        5 => {
            let mut b = block(b, vec3(0.0, -r.shin * 0.5, 0.0), vec3(t * 1.6, r.shin * 0.68, t * 1.6), -0.1);
            b = block(b, vec3(t * 0.55, -r.shin + 0.375, 0.0), vec3(t * 2.9, 0.75, t * 2.0), 0.0);
            // The knee: a cracked boss of stone with the light showing through. Here it is weak.
            for (a, p) in ring_of(6, t * 0.95) { b = block(b, vec3(p.x * 0.75, p.z * 0.9, 0.0) + vec3(0.0, 0.0, if a < PI { t * 0.5 } else { -t * 0.5 }), vec3(t * 0.7, t * 0.6, t * 0.8), a); }
            let b = stone(b, 0.2);
            b.ball(Vec3::ZERO, vec3(t * 1.02, t * 0.8, t * 0.8), 6, 12, glow(EMBER)).mesh()
        }
        // Its wounds: seams of light that open across the chest and back as it is broken.
        6 => {
            let (x, top) = (1.38, r.torso);
            let crack = |b: Build, pts: &[(f32, f32)], x: f32| pts.windows(2).fold(b, |b, w| b.bar(vec3(x, w[0].0, w[0].1), vec3(x, w[1].0, w[1].1), 0.09, 0.07, 5, glow(EMBER)));
            let b = crack(b, &[(top - 0.2, -1.6), (top - 0.9, -0.9), (top - 1.1, -0.2), (top - 1.9, 0.3), (top - 2.1, 1.1)], x);
            let b = crack(b, &[(top - 1.1, -0.2), (top - 0.6, 0.5), (top - 0.1, 0.9)], x);
            let b = crack(b, &[(top - 1.9, 0.3), (top - 2.25, -0.4)], x);
            let b = crack(b, &[(top - 0.3, 1.5), (top - 1.0, 0.8), (top - 1.7, 1.4), (top - 2.2, 0.6)], -1.18);
            let b = crack(b, &[(1.0, -0.9), (0.5, -0.2), (0.2, 0.6), (-0.3, 1.0)], 0.97);
            b.mesh()
        }
        _ => { let h = r.head; b.ball(vec3(h * 0.9, 0.1, 0.0), vec3(0.13, h * 0.34, h * 0.34), 6, 14, glow(EMBER)).ball(vec3(h * 0.99, 0.1, 0.0), vec3(0.06, h * 0.26, h * 0.07), 4, 8, Ink::matte(0x1a0c02)).mesh() }
    }
}

// ── The Gaunt Mother: starved and far too long, dark as the things she calls, a pale skull under a crown of branches ──
const DARK: u32 = 0x1a1b22;
const BONE: u32 = 0xc9c4ae;
fn rag(mut b: Build, top: Vec3, drop: f32, wide: f32, out: Vec3) -> Build {
    let ink = Ink::new(0x0e0e13, Mat::Cloth).sway(0.5); let s = out.cross(Vec3::Y).normalize_or(Vec3::Z) * (wide * 0.5); let (a, c, tip) = (top - s, top + s, top - Vec3::Y * drop + out * 0.12);
    b.put_tri(a, c, tip, ink); b.put_tri(c, a, tip, ink); b
}
fn mother(n: u8, r: Rig) -> MeshData {
    let (dark, bone) = (Ink::sheen(DARK), Ink::matte(BONE)); let t = r.thick; let b = Build::new();
    match n {
        0 => {
            let mut b = b.ball(Vec3::ZERO, vec3(0.2, 0.19, r.hipw + 0.08), 6, 12, dark);
            b = b.tube(&[vec3(0.0, 0.0, 0.0), vec3(-0.1, 0.45, 0.0), vec3(-0.13, 0.95, 0.0), vec3(-0.02, r.torso + 0.1, 0.0)], 8, |_| 0.095, dark);
            b = b.ball(vec3(0.06, 1.05, 0.0), vec3(0.3, 0.46, 0.4), 9, 14, dark);
            // Ribs that show.
            let b = b.paint(|p, n, c| if p.y > 0.66 && p.y < 1.45 && n.y.abs() < 0.8 && (p.y * 34.0).sin() > 0.35 { mix(c, hex(BONE), 0.55) } else { c });
            let mut b = b.bar(vec3(0.0, r.torso - 0.08, -r.sh), vec3(0.0, r.torso - 0.08, r.sh), 0.085, 0.085, 7, dark);
            for s in [1.0, -1.0] { b = b.ball(vec3(0.0, r.torso - 0.08, s * r.sh), Vec3::splat(0.17), 5, 9, dark); }
            for k in 0..7 { let y = 0.3 + k as f32 * 0.19; b = spike(b, vec3(-0.16, y, 0.0), vec3(-0.5 - 0.04 * (k % 3) as f32, y + 0.16, 0.0), 0.05, bone); }
            // What is left of a shroud.
            for (a, p) in ring_of(9, 0.2) { b = rag(b, vec3(p.x, 0.05, p.z * 1.7), 0.75 + 0.35 * (a * 3.0).sin().abs(), 0.24, p.normalize_or(Vec3::X)); }
            for k in 0..5 { let z = (k as f32 - 2.0) * 0.2; b = rag(b, vec3(-0.12, r.torso - 0.05, z), 0.8 + 0.1 * k as f32, 0.2, -Vec3::X); }
            b.mesh()
        }
        1 => {
            let h = r.head; let mut b = b.ball(vec3(0.04, 0.05, 0.0), vec3(h * 0.82, h * 1.05, h * 0.74), 9, 14, bone);
            b = b.ball(vec3(h * 0.5, -h * 0.25, 0.0), vec3(h * 0.5, h * 0.45, h * 0.5), 6, 10, bone);
            for s in [1.0, -1.0] {
                b = b.ball(vec3(h * 0.7, h * 0.22, s * h * 0.33), vec3(h * 0.16, h * 0.26, h * 0.22), 5, 9, Ink::matte(0x070709));
                b = b.ball(vec3(h * 0.8, h * 0.2, s * h * 0.33), Vec3::splat(h * 0.085), 4, 8, glow(0xe8fff0));
                // A crown of dead branches.
                let root = vec3(-0.02, h * 0.8, s * h * 0.4); let (mid, tip) = (root + vec3(-0.1, 0.42, s * 0.22), root + vec3(-0.28, 0.9, s * 0.5));
                b = b.bar(root, mid, 0.05, 0.04, 6, Ink::matte(0x2a2420)); b = spike(b, mid, tip, 0.04, Ink::matte(0x2a2420));
                b = spike(b, mid, mid + vec3(0.22, 0.34, s * 0.1), 0.03, Ink::matte(0x2a2420)); b = spike(b, root + (mid - root) * 0.5, root + vec3(0.2, 0.42, s * 0.3), 0.028, Ink::matte(0x2a2420));
            }
            for k in 0..6 { let z = (k as f32 - 2.5) * h * 0.15; b = spike(b, vec3(h * 0.86 - z.abs() * 0.5, -h * 0.5, z), vec3(h * 0.9 - z.abs() * 0.5, -h * 0.95, z), 0.022, bone); }
            // Lank hair down her back.
            for k in 0..7 { let z = (k as f32 - 3.0) * h * 0.22; b = rag(b, vec3(-h * 0.6, h * 0.5, z), 0.9 + 0.12 * (k % 3) as f32, h * 0.3, -Vec3::X); }
            b.mesh()
        }
        2 => b.ball(Vec3::ZERO, Vec3::splat(t * 0.95), 5, 9, dark).bar(Vec3::ZERO, vec3(0.0, -r.upper, 0.0), t * 0.62, t * 0.5, 8, dark).ball(vec3(0.0, -r.upper, 0.0), Vec3::splat(t * 0.62), 5, 8, dark).mesh(),
        3 => {
            let mut b = b.bar(Vec3::ZERO, vec3(0.0, -r.fore * 0.92, 0.0), t * 0.5, t * 0.36, 8, dark).ball(vec3(0.02, -r.fore * 0.95, 0.0), vec3(t * 0.5, t * 0.75, t * 0.7), 5, 9, dark);
            // Claws as long as a forearm.
            for k in 0..4 { let z = (k as f32 - 1.5) * 0.065; let a = vec3(0.03, -r.fore, z); let m = a + vec3(0.1, -0.24, z * 0.8); b = b.bar(a, m, 0.03, 0.026, 6, bone); b = spike(b, m, m + vec3(0.16, -0.3, z * 0.5), 0.026, bone); }
            b.mesh()
        }
        4 => b.ball(Vec3::ZERO, Vec3::splat(t * 1.0), 5, 9, dark).bar(Vec3::ZERO, vec3(0.0, -r.thigh, 0.0), t * 0.8, t * 0.55, 8, dark).mesh(),
        5 => {
            let mut b = b.ball(Vec3::ZERO, Vec3::splat(t * 0.7), 5, 8, bone).bar(Vec3::ZERO, vec3(0.0, -r.shin + 0.06, 0.0), t * 0.52, t * 0.36, 8, dark);
            b = b.ball(vec3(0.12, -r.shin + 0.055, 0.0), vec3(0.24, 0.055, 0.1), 5, 9, dark);
            for k in 0..3 { let z = (k as f32 - 1.0) * 0.07; b = spike(b, vec3(0.3, -r.shin + 0.06, z), vec3(0.56, -r.shin + 0.01, z * 1.6), 0.03, bone); }
            b.mesh()
        }
        // Her under jaw, hung from the middle of the head.
        _ => {
            let h = r.head; let mut b = b.bar(vec3(h * 0.1, -h * 0.55, 0.0), vec3(h * 0.92, -h * 0.82, 0.0), h * 0.3, h * 0.2, 8, bone);
            for k in 0..5 { let z = (k as f32 - 2.0) * h * 0.14; b = spike(b, vec3(h * 0.84 - z.abs() * 0.4, -h * 0.7, z), vec3(h * 0.88 - z.abs() * 0.4, -h * 0.3, z), 0.02, bone); }
            b.ball(vec3(h * 0.5, -h * 0.58, 0.0), vec3(h * 0.36, h * 0.06, h * 0.2), 4, 8, Ink::matte(0x2a0508)).mesh()
        }
    }
}

// ── The Drowned Captain: a long coat gone to weed, a skull under a three-cornered hat, a sabre that still has its edge ──
const COAT: u32 = 0x1d3140;
const BRASS: u32 = 0xb08a3a;
const SKULL: u32 = 0xd6dccb;
fn captain(n: u8, r: Rig) -> MeshData {
    let (coat, brass, skull) = (Ink::matte(COAT), Ink::metal(BRASS), Ink::matte(SKULL)); let weed = Ink::new(0x2f5a3a, Mat::Weed).sway(0.3); let t = r.thick; let b = Build::new();
    match n {
        0 => {
            let line = [(0.0, -0.5), (0.4, -0.5), (0.34, -0.12), (0.25, 0.08), (0.23, 0.3), (0.3, 0.58), (0.34, r.torso - 0.04), (0.13, r.torso + 0.04), (0.0, r.torso + 0.04)].map(|(x, y)| v2(x, y));
            let mut b = b.within(Mat4::from_scale(vec3(0.68, 1.0, 1.12)), |b| b.lathe(&line, 14, coat));
            b = b.within(Mat4::from_scale(vec3(0.7, 1.0, 1.14)), |b| b.drum(vec3(0.0, 0.05, 0.0), 0.27, 0.07, 14, Ink::matte(0x3a2616)));
            b = b.cube(vec3(0.19, 0.085, 0.0), vec3(0.03, 0.09, 0.09), 0.01, brass);
            for k in 0..4 { b = b.ball(vec3(0.185 + 0.012 * k as f32, 0.25 + k as f32 * 0.13, 0.05), Vec3::splat(0.022), 4, 7, brass); }
            for s in [1.0, -1.0] { b = b.cube(vec3(0.0, r.torso, s * r.sh), vec3(0.16, 0.05, 0.2), 0.02, brass); for k in 0..4 { b = b.bar(vec3((k as f32 - 1.5) * 0.035, r.torso - 0.02, s * (r.sh + 0.09)), vec3((k as f32 - 1.5) * 0.035, r.torso - 0.13, s * (r.sh + 0.11)), 0.012, 0.01, 4, brass); } }
            b = b.drum(vec3(0.0, r.torso + 0.03, 0.0), 0.07, r.neck - r.head * 0.6, 8, skull);
            // The sea has had him a long time.
            for (k, (y, z)) in [(0.6, 0.3), (0.3, -0.33), (-0.1, 0.37), (0.7, -0.2), (-0.3, -0.3)].into_iter().enumerate() { let x = if k % 2 == 0 { 0.2 } else { -0.2 }; b = blade(b, &[vec3(x, y, z - 0.05), vec3(x * 1.2, y - 0.42, z), vec3(x, y, z + 0.05)], 0.02, weed); }
            b.mesh()
        }
        1 => {
            let h = r.head; let mut b = b.ball(vec3(0.0, 0.02, 0.0), vec3(h * 0.95, h * 1.08, h * 0.88), 8, 14, skull).cube(vec3(h * 0.42, -h * 0.82, 0.0), vec3(h * 0.9, h * 0.5, h * 1.0), h * 0.16, skull);
            for s in [1.0, -1.0] { b = b.ball(vec3(h * 0.78, h * 0.18, s * h * 0.36), vec3(h * 0.16, h * 0.24, h * 0.24), 5, 9, Ink::matte(0x05080a)); b = b.ball(vec3(h * 0.86, h * 0.16, s * h * 0.36), Vec3::splat(h * 0.1), 4, 8, glow(0x66ffaa)); }
            b = b.ball(vec3(h * 0.93, -h * 0.18, 0.0), vec3(h * 0.06, h * 0.14, h * 0.1), 4, 6, Ink::matte(0x05080a));
            for k in 0..6 { let z = (k as f32 - 2.5) * h * 0.14; b = b.cube(vec3(h * 0.88, -h * 0.62, z), vec3(h * 0.05, h * 0.2, h * 0.1), 0.004, Ink::matte(0xeef0e0)); }
            // The hat: three corners, one before.
            let hat = Ink::matte(0x14171b);
            b = b.within(turned(vec3(-h * 0.1, h * 0.72, 0.0), Quat::from_rotation_z(-0.08)), |b| b.lathe(&[(0.0, 0.0), (h * 2.3, 0.0), (h * 2.45, h * 0.55), (h * 1.3, h * 0.25), (h * 1.05, h * 1.1), (0.0, h * 1.2)].map(|(x, y)| v2(x, y)), 3, hat).lathe(&[(h * 2.36, h * 0.0), (h * 2.56, h * 0.57), (h * 2.4, h * 0.6)].map(|(x, y)| v2(x, y)), 3, brass));
            // A beard of weed.
            for k in 0..5 { let z = (k as f32 - 2.0) * h * 0.2; b = blade(b, &[vec3(h * 0.7, -h * 0.95, z - 0.03), vec3(h * 0.6, -h * 2.6 + z.abs(), z), vec3(h * 0.7, -h * 0.95, z + 0.03)], 0.015, weed); }
            b.mesh()
        }
        2 => b.ball(Vec3::ZERO, Vec3::splat(t * 1.2), 5, 9, coat).bar(Vec3::ZERO, vec3(0.0, -r.upper, 0.0), t * 1.05, t * 0.9, 9, coat).mesh(),
        3 => b.bar(Vec3::ZERO, vec3(0.0, -r.fore * 0.82, 0.0), t * 0.9, t * 1.05, 9, coat).drum(vec3(0.0, -r.fore * 0.86, 0.0), t * 1.2, 0.07, 9, brass).ball(vec3(0.0, -r.fore - 0.02, 0.0), vec3(t * 0.6, t * 0.8, t * 0.7), 5, 8, skull).mesh(),
        4 => b.bar(Vec3::ZERO, vec3(0.0, -r.thigh, 0.0), t * 1.2, t * 0.95, 9, Ink::matte(0x2a2a2e)).mesh(),
        5 => b.bar(vec3(0.0, 0.03, 0.0), vec3(0.0, -r.shin + 0.05, 0.0), t * 1.2, t * 0.9, 9, Ink::matte(0x17120e)).drum(vec3(0.0, -0.02, 0.0), t * 1.4, 0.07, 9, Ink::matte(0x241a12))
            .cube(vec3(0.09, -r.shin + 0.05, 0.0), vec3(0.32, 0.1, 0.13), 0.03, Ink::matte(0x17120e)).cube(vec3(0.02, -r.shin + 0.12, 0.0), vec3(0.06, 0.05, 0.15), 0.01, brass).mesh(),
        // His sabre: the grip at the origin, the blade away down -y and curving to +x.
        _ => {
            let path: Vec<Vec3> = (0..9).map(|k| { let u = k as f32 / 8.0; vec3(0.2 * u * u, -0.1 - 0.98 * u, 0.0) }).collect();
            let blade = Build::new().tube(&path, 6, |u| 0.045 * (1.0 - u * u * 0.9) + 0.004, glow(0x9fffd0)).bend(|p| vec3(p.x, p.y, p.z * 0.22)).mesh();
            b.join(&blade, Mat4::IDENTITY).bar(vec3(0.0, 0.1, 0.0), vec3(0.0, -0.08, 0.0), 0.022, 0.024, 6, Ink::matte(0x1a1410)).cube(vec3(0.03, -0.09, 0.0), vec3(0.16, 0.025, 0.06), 0.01, brass)
                .tube(&[vec3(0.1, -0.09, 0.0), vec3(0.13, 0.0, 0.0), vec3(0.06, 0.1, 0.0), vec3(0.0, 0.11, 0.0)], 5, |_| 0.012, brass).mesh()
        }
    }
}
