//! The small things: the ring a blow is shown by, the signs of the lairs, and the eight trophies.
use super::*;

/// 0 a ring a metre in radius, lying flat: its instance is scaled to the blow's reach and tinted. 1 the disc that fills it as the blow comes.
pub fn mark(n: u8) -> MeshData {
    let mut b = Build::new(); let seg = 56;
    for k in 0..seg {
        let (a0, a1) = (k as f32 / seg as f32 * TAU, (k + 1) as f32 / seg as f32 * TAU); let p = |a: f32, r: f32, y: f32| vec3(a.cos() * r, y, a.sin() * r);
        if n == 0 { let ink = glow(0xffffff); b.put_quad(p(a0, 0.93, 0.0), p(a0, 1.0, 0.0), p(a1, 1.0, 0.0), p(a1, 0.93, 0.0), ink); b.put_quad(p(a0, 1.0, 0.0), p(a0, 1.0, -0.05), p(a1, 1.0, -0.05), p(a1, 1.0, 0.0), ink); if k % 4 == 0 { b.put_quad(p(a0, 0.8, 0.0), p(a0, 0.93, 0.0), p(a1, 0.93, 0.0), p(a1, 0.8, 0.0), ink); } }
        else { b.put_tri(Vec3::ZERO, p(a1, 1.0, 0.0), p(a0, 1.0, 0.0), Ink::new(0xffffff, Mat::Glass)); }
    }
    let up = b.mesh(); if up.verts.first().is_some_and(|v| v.normal[1] < 0) { let mut m = up; for t in m.indices.chunks_exact_mut(3) { t.swap(1, 2); } for v in &mut m.verts { v.normal = [-v.normal[0], -v.normal[1], -v.normal[2], 0]; } m } else { up }
}

/// What lies at a lair while its owner sleeps. Those of the sea float about y = 0.
pub fn sign(id: BossId) -> Option<MeshData> {
    let b = Build::new();
    Some(match id {
        // Fish, belly up, in a ring as wide as a house; and what is left of a boat.
        BossId::Kraken => {
            let mut b = b;
            for (a, p) in ring_of(11, 7.0) { let p = p + vec3((a * 5.0).sin(), 0.0, (a * 3.0).cos()) * 1.3; b = b.within(turned(p + Vec3::Y * 0.03, Quat::from_rotation_y(a * 2.3)), |b| b.ball(Vec3::ZERO, vec3(0.42, 0.1, 0.15), 5, 8, Ink::sheen(0xe4e6dc)).tri(vec3(-0.38, 0.03, 0.0), vec3(-0.62, 0.03, 0.14), vec3(-0.62, 0.03, -0.14), Ink::sheen(0x8a94a0))); }
            for (k, (x, z, yaw)) in [(1.5, 0.5, 0.3), (-2.0, 1.8, 1.9), (0.3, -2.4, 2.6), (-0.9, -0.4, 0.9)].into_iter().enumerate() { b = b.within(turned(vec3(x, 0.02, z), Quat::from_rotation_y(yaw) * Quat::from_rotation_z(0.06)), |b| b.cube(Vec3::ZERO, vec3(1.6 + 0.4 * k as f32, 0.07, 0.22), 0.015, Ink::matte(0x7a6248))); }
            b.ball(vec3(0.0, -0.02, 0.0), vec3(9.0, 0.03, 9.0), 3, 28, Ink::new(0x0c0a12, Mat::Glass)).mesh()
        }
        // A marker buoy with a bite out of it, and a tooth left in.
        BossId::OldScar => {
            let (red, white) = (Ink::matte(0xb3261e), Ink::matte(0xe8e6da));
            b.within(turned(vec3(0.0, -0.1, 0.0), Quat::from_rotation_z(0.32)), |b| {
                let b = b.lathe(&[(0.0, -0.5), (0.7, -0.4), (0.8, 0.0), (0.8, 0.5), (0.55, 0.7)].map(|(x, y)| v2(x, y)), 14, red).lathe(&[(0.55, 0.7), (0.3, 1.5), (0.12, 1.6), (0.0, 1.6)].map(|(x, y)| v2(x, y)), 10, white)
                    .bar(vec3(0.0, 1.6, 0.0), vec3(0.0, 2.3, 0.0), 0.04, 0.04, 5, Ink::metal(0x4a4a4a)).ball(vec3(0.0, 2.38, 0.0), Vec3::splat(0.13), 5, 8, Ink::new(0xffd070, Mat::Lamp));
                // The bite: a dark crescent, ragged, on the side that faces the swell.
                let mut b = b.ball(vec3(0.72, 0.3, 0.0), vec3(0.2, 0.5, 0.55), 5, 10, Ink::matte(0x140808));
                for k in 0..7 { let a = k as f32 / 6.0 * PI - HALF; b = spike(b, vec3(0.8, 0.3 + a.sin() * 0.5, a.cos() * 0.55 * if k % 2 == 0 { 1.0 } else { -1.0 }), vec3(0.95, 0.3 + a.sin() * 0.3, 0.0), 0.05, Ink::matte(0x7a1a14)); }
                spike(b, vec3(0.78, 0.62, 0.2), vec3(1.25, 0.85, 0.32), 0.1, white)
            }).mesh()
        }
        // Feathers longer than an oar, lying on the water.
        BossId::Roc => {
            let mut b = b;
            for (k, (x, z, yaw)) in [(0.0f32, 0.0f32, 0.3f32), (2.6, 1.4, 2.0), (-2.2, 2.0, 4.1), (1.0, -2.8, 5.2)].into_iter().enumerate() {
                let d = vec3(yaw.cos(), 0.0, yaw.sin()); let root = vec3(x, 0.06, z); let tip = root + d * (3.2 + 0.4 * k as f32);
                b = feather(b, root + d * 0.5, tip, 0.8, Vec3::Y, Ink::matte(if k % 2 == 0 { SLATE_F } else { 0x56616e })); b = b.bar(root, tip, 0.05, 0.015, 5, Ink::matte(0xe8ecf0)); b = b.bar(tip - d * 1.0 + Vec3::Y * 0.05, tip + Vec3::Y * 0.05, 0.04, 0.015, 4, glow(0x7fc4ff));
            }
            b.mesh()
        }
        // A ring of bones about a stone raked by claws.
        BossId::Mother => {
            let bone = Ink::matte(0xc9c4ae);
            let mut b = stone(b.within(turned(vec3(0.0, -0.3, 0.0), Quat::from_rotation_z(0.08)), |b| b.cube(vec3(0.0, 1.5, 0.0), vec3(0.9, 3.4, 1.3), 0.2, Ink::matte(0x5c5a58))), 0.6);
            for k in 0..4 { let z = (k as f32 - 1.5) * 0.2; b = b.bar(vec3(0.47, 2.5, z - 0.1), vec3(0.47, 1.3, z + 0.12), 0.035, 0.02, 4, Ink::matte(0x16161a)); }
            for (a, p) in ring_of(13, 2.6) { let p = p * (0.8 + 0.3 * (a * 4.0).sin().abs()) + Vec3::Y * 0.06; let d = vec3((a * 2.7).cos(), 0.0, (a * 2.7).sin()) * 0.45; b = b.bar(p - d, p + d, 0.05, 0.05, 6, bone).ball(p - d, Vec3::splat(0.08), 4, 6, bone).ball(p + d, Vec3::splat(0.08), 4, 6, bone); }
            for (x, z) in [(1.2, 0.5), (-0.4, 1.5), (0.7, -1.3)] { b = b.ball(vec3(x, 0.16, z), vec3(0.2, 0.18, 0.17), 6, 9, bone).ball(vec3(x + 0.15, 0.17, z + 0.07), Vec3::splat(0.05), 4, 6, Ink::matte(0x0a0a0a)).ball(vec3(x + 0.15, 0.17, z - 0.07), Vec3::splat(0.05), 4, 6, Ink::matte(0x0a0a0a)); }
            b.mesh()
        }
        // Blades of ice in a ring, with a blue light in them.
        BossId::Wyrm => {
            let mut b = b;
            for (a, p) in ring_of(9, 4.5) { let h = 2.2 + 1.6 * (a * 3.0).sin().abs(); let lean = p.normalize_or_zero() * 0.9; b = b.bar(p - Vec3::Y * 0.6, p + Vec3::Y * h + lean, 0.55, 0.03, 5, Ink::sheen(0xcfeeff)); b = b.bar(p * 1.12 - Vec3::Y * 0.6, p * 1.12 + Vec3::Y * h * 0.5 + lean * 1.4, 0.3, 0.02, 5, Ink::sheen(0xa9d8f0)); b = b.ball(p * 0.96 + Vec3::Y * 0.5, vec3(0.2, 0.5, 0.2), 4, 6, glow(FROST_F)); }
            b.ball(Vec3::ZERO, vec3(5.2, 0.12, 5.2), 3, 24, Ink::sheen(0xe6f6ff)).mesh()
        }
        // One light, down in the dark, where no light should be.
        BossId::Spawn => b.ball(Vec3::ZERO, Vec3::splat(0.45), 7, 12, glow(0x40d9f2)).tube(&[vec3(0.0, -0.4, 0.0), vec3(-0.3, -1.6, 0.0), vec3(-1.2, -2.6, 0.0), vec3(-2.6, -3.0, 0.0)], 6, |u| 0.06 + 0.1 * u, Ink::sheen(0x0c1418)).mesh(),
        BossId::Captain | BossId::Colossus => return None,
    })
}
const SLATE_F: u32 = 0x27303b;
const FROST_F: u32 = 0x58c8ff;

/// What each leaves, to stand on a plinth: on y = 0, about half a metre.
pub fn trophy(r: Relic) -> MeshData {
    let b = Build::new(); let brass = Ink::metal(0xb08a3a); let wood = Ink::matte(0x4a3524);
    let base = |b: Build| b.cube(vec3(0.0, 0.025, 0.0), vec3(0.3, 0.05, 0.2), 0.012, wood);
    match r {
        // Two halves of a beak, black as a parrot's and as big as a bucket.
        Relic::KrakenBeak => {
            let horn = Ink::sheen(0x16100e);
            let b = base(b).tube(&[vec3(-0.1, 0.06, 0.0), vec3(-0.1, 0.3, 0.0), vec3(0.0, 0.47, 0.0), vec3(0.14, 0.42, 0.0), vec3(0.17, 0.3, 0.0)], 9, |u| 0.11 * (1.0 - u).powf(0.6) + 0.006, horn)
                .tube(&[vec3(-0.02, 0.06, 0.0), vec3(0.06, 0.16, 0.0), vec3(0.12, 0.24, 0.0), vec3(0.1, 0.3, 0.0)], 8, |u| 0.08 * (1.0 - u).powf(0.6) + 0.005, horn);
            b.paint(|p, _, c| mix(c, hex(0x7a4a2a), sm(0.2, 0.05, p.y) * 0.7)).mesh()
        }
        // A jaw you could step through, every tooth still in it.
        Relic::ScarJaw => {
            let (bone, tooth) = (Ink::matte(0xd8d2bc), Ink::sheen(0xf6f6ee)); let mut b = base(b);
            let arch = |u: f32, r: f32| { let a = u * PI; vec3(0.0, 0.07 + a.sin() * r * 1.15, a.cos() * r) };
            let pts: Vec<Vec3> = (0..=14).map(|k| arch(k as f32 / 14.0, 0.2)).collect(); b = b.tube(&pts, 7, |_| 0.03, bone);
            for k in 1..14 { let u = k as f32 / 14.0; let p = arch(u, 0.2); let inw = (vec3(0.0, 0.2, 0.0) - p).normalize_or_zero(); b = spike(b, p, p + inw * 0.075 + Vec3::X * 0.02, 0.022, tooth); }
            let low: Vec<Vec3> = (0..=10).map(|k| { let a = k as f32 / 10.0 * PI; vec3(0.02, 0.09 + a.sin() * 0.07, a.cos() * 0.19) }).collect(); b = b.tube(&low, 6, |_| 0.025, bone);
            for k in 1..10 { let a = k as f32 / 10.0 * PI; let p = vec3(0.02, 0.09 + a.sin() * 0.07, a.cos() * 0.19); b = spike(b, p, p + Vec3::Y * 0.06, 0.018, tooth); }
            b.mesh()
        }
        // His sabre, point down in a block of ship's oak. It still has a light on it.
        Relic::CaptainSabre => {
            let path: Vec<Vec3> = (0..9).map(|k| { let u = k as f32 / 8.0; vec3(0.1 * (1.0 - u) * (1.0 - u), 0.07 + 0.5 * u, 0.0) }).collect();
            let blade = Build::new().tube(&path, 6, |u| 0.012 + 0.02 * u, glow(0x9fffd0)).bend(|p| vec3(p.x, p.y, p.z * 0.25)).mesh();
            b.cube(vec3(0.0, 0.05, 0.0), vec3(0.26, 0.1, 0.18), 0.02, wood).join(&blade, Mat4::IDENTITY).cube(vec3(0.0, 0.58, 0.0), vec3(0.14, 0.02, 0.05), 0.008, brass).bar(vec3(0.0, 0.58, 0.0), vec3(0.0, 0.7, 0.0), 0.016, 0.018, 6, Ink::matte(0x1a1410)).ball(vec3(0.0, 0.715, 0.0), Vec3::splat(0.025), 4, 7, brass).mesh()
        }
        // The eye of the Colossus: a ball of amber, warm to the hand, in a ring of its stone.
        Relic::ColossusEye => {
            let mut b = base(b).ball(vec3(0.0, 0.25, 0.0), Vec3::splat(0.14), 9, 16, glow(0xffa028)).ball(vec3(0.11, 0.25, 0.0), vec3(0.04, 0.1, 0.03), 4, 7, Ink::matte(0x1a0c02));
            for (a, p) in ring_of(7, 0.17) { b = b.within(turned(vec3(0.0, 0.25 + p.x, p.z), Quat::from_rotation_x(a)), |b| b.cube(Vec3::ZERO, vec3(0.11, 0.09, 0.1), 0.015, Ink::matte(0x77726a))); }
            stone(b, 0.0).ball(vec3(0.0, 0.25, 0.0), Vec3::splat(0.141), 9, 16, glow(0xffa028)).mesh()
        }
        // Three of her claws, on a cord.
        Relic::MotherClaw => {
            let mut b = base(b).bar(vec3(0.0, 0.05, -0.1), vec3(0.0, 0.05, 0.1), 0.012, 0.012, 5, Ink::matte(0x2a2420));
            for k in 0..3 { let z = (k as f32 - 1.0) * 0.08; let path: Vec<Vec3> = (0..7).map(|j| { let u = j as f32 / 6.0; vec3(0.12 * u * u - 0.03, 0.05 + 0.5 * u - 0.05 * (k as f32 - 1.0).abs() * u, z * (1.0 + u)) }).collect(); b = b.tube(&path, 7, |u| 0.03 * (1.0 - u).powf(0.7) + 0.003, Ink::sheen(0x15151a)); }
            b.mesh()
        }
        // One feather: slate, with a blue spark that runs along it when it thunders.
        Relic::RocFeather => {
            let b = base(b).bar(vec3(0.0, 0.05, 0.0), vec3(0.05, 0.72, 0.0), 0.014, 0.004, 5, Ink::matte(0xe8ecf0));
            let b = feather(b, vec3(0.008, 0.16, 0.0), vec3(0.05, 0.74, 0.0), 0.2, Vec3::X, Ink::matte(0x27303b));
            b.bar(vec3(0.03, 0.5, 0.004), vec3(0.05, 0.73, 0.004), 0.012, 0.004, 4, glow(0x7fc4ff)).bar(vec3(0.03, 0.5, -0.004), vec3(0.05, 0.73, -0.004), 0.012, 0.004, 4, glow(0x7fc4ff)).mesh()
        }
        // A fang of ice that does not melt.
        Relic::WyrmFang => {
            let path: Vec<Vec3> = (0..8).map(|k| { let u = k as f32 / 7.0; vec3(0.14 * u * u - 0.04, 0.05 + 0.56 * u, 0.0) }).collect();
            let mut b = base(b).tube(&path, 6, |u| 0.085 * (1.0 - u).powf(0.8) + 0.004, Ink::sheen(0xd8f4ff));
            for (x, z, h) in [(-0.1, 0.06, 0.16), (0.07, -0.06, 0.2), (0.1, 0.05, 0.12)] { b = b.bar(vec3(x, 0.05, z), vec3(x * 1.2, 0.05 + h, z * 1.2), 0.035, 0.003, 5, Ink::sheen(0xa9d8f0)); }
            b.ball(vec3(-0.04, 0.1, 0.0), vec3(0.06, 0.05, 0.06), 4, 7, glow(0x58c8ff)).mesh()
        }
        // The light it fished with, still lit, on its stalk.
        Relic::SpawnLure => base(b).tube(&[vec3(-0.08, 0.05, 0.0), vec3(-0.1, 0.25, 0.0), vec3(-0.04, 0.42, 0.0), vec3(0.06, 0.48, 0.0), vec3(0.1, 0.42, 0.0)], 6, |u| 0.03 - 0.018 * u, Ink::sheen(0x0c1418))
            .ball(vec3(0.1, 0.36, 0.0), Vec3::splat(0.075), 7, 12, glow(0x40d9f2)).mesh(),
        _ => base(b).mesh(),
    }
}
