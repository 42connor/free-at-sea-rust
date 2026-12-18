//! Trees and bushes: each in three or four coarsenesses, its trunk at the origin, in metres.
use super::tools::*;
use crate::shapes::{Build, Ink};
use fas_draw::{Mat, MeshData, hex};
use glam::{Vec3, vec3};

fn bark(c: Tones, seed: f32) -> impl Fn(usize, usize) -> Ink { move |r, k| Ink::lin(c.at(0.45 + 0.3 * wob(vec3(r as f32 * 1.3, k as f32 * 2.1, 0.0), seed) + if k % 2 == 0 { 0.12 } else { -0.12 }), Mat::Matte) }
/// Shut in toward the middle of a crown and under it.
fn crowned(m: MeshData, mid: Vec3, r: Vec3) -> MeshData { open(m, |p, n| { let d = ((p - mid) / r).length(); (0.42 + 0.58 * smooth(0.45, 1.0, d)) * (0.72 + 0.28 * smooth(-0.6, 0.5, n.y)) * if p.y < mid.y - r.y { 0.85 } else { 1.0 } }) }

const PALM_BARK: (u32, u32, u32) = (0x6f5c44, 0x97815f, 0xb9a583);
/// A coconut palm: a ringed trunk that leans and curves back up, a full crown with the young fronds standing and the old hanging, and nuts.
pub fn palm(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(70 + v as u32); let tall = [9.0, 11.5, 7.0, 13.0, 8.2][v as usize % 5]; let lean = [1.6, 2.6, 2.4, 1.2, 4.2][v as usize % 5];
    let top = vec3(lean, tall, l.r(-0.3, 0.3)); let path = curve(&[vec3(0.0, -0.35, 0.0), vec3(lean * 0.14, tall * 0.22, 0.0), vec3(lean * 0.52, tall * 0.6, top.z * 0.5), top], [3, 1, 1][lod as usize]);
    let t = Tones::new(PALM_BARK.0, PALM_BARK.1, PALM_BARK.2); let rings = path.len();
    let mut b = tube(Build::new(), &path, [7, 5, 3][lod as usize], |t, _| (0.2 - 0.075 * t) * (1.0 + 0.85 * (1.0 - smooth(0.0, 0.1, t)) + if lod == 0 && (t * (rings - 1) as f32) as u32 % 2 == 1 { 0.1 } else { 0.0 }), |r, k| Ink::lin(t.at(if r % 2 == 1 { 0.75 } else { 0.35 } + 0.12 * (k % 3) as f32), Mat::Matte));
    let green = [Tones::new(0x24551f, 0x3d8033, 0xa5ad48), Tones::new(0x2a5c22, 0x4a8c35, 0xb5b34c), Tones::new(0x1f5326, 0x358038, 0x93a945), Tones::new(0x2c5e25, 0x44843a, 0xb0ae4e), Tones::new(0x295a20, 0x528f33, 0xbdb655)][v as usize % 5];
    let dry = Tones::new(0x6d5a2c, 0x97823f, 0xc2a95c); let (count, pairs, rib) = [(17, 16, 3), (12, 8, 0), (7, 3, 0)][lod as usize];
    if lod < 2 { b = b.ball(top - Vec3::Y * 0.12, vec3(0.24, 0.42, 0.24), 3, [6, 5, 4][lod as usize], Ink::matte(0x6e6a35)); }
    for k in 0..count { let q = k as f32 / count as f32; let a = k as f32 * 2.399_96 + l.r(-0.25, 0.25); let old = lod < 2 && q < 0.1; let long = tall.sqrt() * l.r(1.12, 1.34) * (1.0 - 0.28 * (q - 0.45).abs());
        let f = Frond { from: top + round(a) * 0.12 + Vec3::Y * (q * 0.35 - 0.05), a, up: -0.35 + 1.55 * q + l.r(-0.1, 0.1), bow: 1.15 + 0.55 * (1.0 - q) + l.r(0.0, 0.35), long, wide: long * if lod == 2 { 0.28 } else { 0.225 }, pairs, fold: if old { 0.95 } else { 0.5 }, rake: 0.45, tones: if old { dry } else { green }, mat: Mat::Leaf, sway: (0.0, 1.0), rib }; frond(&mut b, &mut l, &f); }
    if lod == 0 { for k in 0..3 { let a = k as f32 * 2.2 + 0.4; b = b.ball(top + round(a) * 0.27 - Vec3::Y * (0.32 + 0.08 * (k % 2) as f32), vec3(0.145, 0.17, 0.145), 3, 5, Ink::matte(if k % 3 == 0 { 0x7d7a35 } else { 0x5f4226 })); } }
    open(b.mesh(), |p, _| if p.y < tall - 1.0 && (p - top).length() > 4.5 { 0.9 } else { 0.5 + 0.5 * smooth(0.1, 1.5, (p - top).length()) })
}
struct Broad { trunk: f32, fork: f32, masses: &'static [(f32, f32, f32, f32, f32)], tones: (u32, u32, u32), bark: (u32, u32, u32), bloom: Option<(u32, u32, u32)>, leaf: f32 }
const BROAD: [Broad; 5] = [
    // Round and full: five masses with sky between.
    Broad { trunk: 0.33, fork: 3.4, masses: &[(0.2, 7.6, 0.0, 2.5, 1.9), (2.3, 5.7, 0.6, 1.9, 1.4), (-1.2, 5.9, 2.1, 1.8, 1.4), (-1.5, 5.6, -1.7, 2.0, 1.5), (1.2, 6.2, -2.1, 1.6, 1.25)], tones: (0x174a20, 0x2c6f2c, 0x7ba63c), bark: (0x4b3a2b, 0x6d5642, 0x8d7660), bloom: None, leaf: 0.95 },
    // Tall, a tower of clumps.
    Broad { trunk: 0.42, fork: 6.0, masses: &[(0.1, 12.2, 0.1, 2.0, 1.75), (1.7, 10.0, 0.7, 1.9, 1.5), (-1.6, 9.5, 1.0, 1.8, 1.4), (-0.4, 9.0, -1.9, 1.8, 1.4), (1.5, 7.6, -1.0, 1.4, 1.05), (-1.6, 7.2, -0.3, 1.3, 1.0)], tones: (0x123f1c, 0x21612a, 0x5d9436), bark: (0x57493a, 0x7d6c58, 0x9c8a74), bloom: None, leaf: 0.9 },
    // Wide and flat, an umbrella of shade.
    Broad { trunk: 0.46, fork: 2.8, masses: &[(0.0, 7.2, 0.0, 2.9, 1.15), (3.4, 6.5, 0.8, 2.2, 0.95), (-2.9, 6.6, 1.9, 2.3, 0.95), (-2.3, 6.4, -2.7, 2.1, 0.9), (1.5, 6.6, -3.2, 2.2, 0.95), (0.9, 6.3, 3.3, 1.9, 0.85)], tones: (0x1d4c22, 0x3a7a2e, 0x95b048), bark: (0x473729, 0x66503c, 0x86705a), bloom: None, leaf: 0.85 },
    // A flame tree: the same umbrella, all in flower.
    Broad { trunk: 0.34, fork: 2.4, masses: &[(0.1, 6.3, 0.0, 2.4, 1.2), (2.4, 5.4, 0.9, 1.8, 1.0), (-2.0, 5.5, 1.5, 1.8, 1.0), (-1.5, 5.4, -2.0, 1.8, 0.95), (1.6, 5.6, -1.9, 1.7, 0.95)], tones: (0x235524, 0x417f31, 0x88a944), bark: (0x5b4d40, 0x7f6f5f, 0xa1917f), bloom: Some((0x9c2414, 0xdb4a20, 0xf79a3c)), leaf: 0.8 },
    // An oak of the cooler shores: heavy, dark limbs, olive leaves.
    Broad { trunk: 0.5, fork: 2.9, masses: &[(-0.2, 8.3, 0.2, 2.4, 1.8), (2.6, 6.8, -0.3, 2.1, 1.5), (-2.5, 6.6, 1.0, 2.0, 1.45), (0.3, 6.5, 2.6, 2.0, 1.4), (-0.6, 6.3, -2.6, 2.1, 1.5), (3.4, 5.1, 1.8, 1.3, 0.9)], tones: (0x2b4a20, 0x4b7030, 0x9aa24a), bark: (0x3f342a, 0x5b4d3f, 0x7a6b5a), bloom: None, leaf: 0.9 },
];
pub fn broadleaf(v: u8, lod: u8) -> MeshData {
    let s = &BROAD[v as usize % 5]; let mut l = Luck::new(140 + v as u32 * 7); let t = Tones::new(s.tones.0, s.tones.1, s.tones.2); let bt = Tones::new(s.bark.0, s.bark.1, s.bark.2);
    let crown = s.masses.iter().map(|m| vec3(m.0, m.1, m.2)).sum::<Vec3>() / s.masses.len() as f32 - Vec3::Y * 0.8; let reach = s.masses.iter().map(|m| (vec3(m.0, m.1, m.2) - crown).length() + m.3).fold(0.0, f32::max);
    let sway = |p: Vec3| 0.1 + 0.55 * smooth(0.0, reach, (p - crown).length()); let fork = vec3(0.12, s.fork, 0.05);
    let trunk = curve(&[vec3(0.0, -0.4, 0.0), vec3(-0.08, s.fork * 0.45, 0.06), if lod == 2 { crown } else { fork }], [3, 1, 1][lod as usize]);
    let mut b = tube(Build::new(), &trunk, [7, 5, 3][lod as usize], |t, a| s.trunk * (1.0 - 0.28 * t + 0.75 * (1.0 - smooth(0.0, 0.22, t)) * (0.7 + 0.5 * (a * 2.5 + v as f32).sin().abs())), bark(bt, v as f32));
    for m in s.masses { let end = vec3(m.0, m.1 - m.4 * 0.15, m.2); let bow = fork.lerp(end, 0.5) + vec3(m.0, 0.0, m.2) * 0.16 - Vec3::Y * 0.25; if lod < 2 { let way = [fork - Vec3::Y * 0.2, bow, end]; let ends = [way[0], end]; b = tube(b, if lod == 0 { &way[..] } else { &ends[..] }, [4, 3][lod as usize], |t, _| s.trunk * (0.58 - 0.42 * t), bark(bt, m.0)); } }
    let area: f32 = s.masses.iter().map(|m| m.3 * m.3).sum();
    if lod == 2 {
        // From far off three domes: the top, and the rest in two halves.
        let m = s.masses; let tones = match s.bloom { Some(f) => Tones { deep: t.deep, face: t.face.lerp(hex(f.1), 0.5), tip: hex(f.1) }, None => t };
        for part in [&m[..1], &[m[1], m[m.len() - 1]], &m[2..m.len() - 1]] {
            let mid = part.iter().map(|m| vec3(m.0, m.1, m.2)).sum::<Vec3>() / part.len() as f32; let far = part.iter().map(|m| vec3(m.0 - mid.x, 0.0, m.2 - mid.z).length() * 0.6 + m.3).fold(0.0, f32::max); let high = part.iter().map(|m| (m.1 - mid.y).abs() + m.4).fold(0.0, f32::max);
            b = puff(b, &mut l, &Puff { mid, r: vec3(far, high, far) * 1.1, sub: DOME, tones, crown, sway: &sway, mat: Mat::Leaf, rough: 0.14 });
        }
        return crowned(b.mesh(), crown + Vec3::Y * 0.4, vec3(reach, reach * 0.75, reach));
    }
    for (k, m) in s.masses.iter().enumerate() { let (mid, r) = (vec3(m.0, m.1, m.2), vec3(m.3, m.4, m.3)); let full = (m.3 * m.3 / area * [if s.bloom.is_some() { 305.0 } else { 590.0 }, if s.bloom.is_some() { 72.0 } else { 145.0 }, 0.0][lod as usize]) as u32;
        { let lift = Tones { deep: t.deep, face: t.face * (1.0 + 0.1 * (k % 3) as f32 - 0.1), tip: t.tip }; b = clump(b, &mut l, &Clump { mid, r, leaves: full, size: s.leaf * [1.16, 2.2][lod as usize], tones: lift, crown, reach, sway: &sway, mat: Mat::Leaf, heart: if lod == 0 { 1 } else { EIGHT + 1 } });
            if let Some(f) = s.bloom { let up = |p: Vec3| sway(p); b = clump(b, &mut l, &Clump { mid: mid + Vec3::Y * m.4 * 0.3, r: r * vec3(0.97, 0.9, 0.97), leaves: full, size: 0.78 * [1.0, 2.0][lod as usize], tones: Tones::new(f.0, f.1, f.2), crown, reach, sway: &up, mat: Mat::Leaf, heart: 0 }); } } }
    crowned(b.mesh(), crown + Vec3::Y * 0.4, vec3(reach, reach * 0.75, reach))
}
/// Conifers of the colder shores: 0 a fir, 1 one the wind has bent, 2 a spruce under snow, 3 an old pine of spread pads.
pub fn pine(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(300 + v as u32); let v = v % 4; let tall = [12.5, 9.0, 10.0, 11.0][v as usize]; let lean = [0.2, 2.1, 0.1, 1.0][v as usize]; let bt = Tones::new(0x3f2f25, 0x5d4636, 0x80654f);
    let at = |t: f32| vec3(lean * t * t, tall * t, 0.0); let t = [Tones::new(0x17382a, 0x2a5a3a, 0x5f8a4c), Tones::new(0x1c3a26, 0x33603a, 0x6f9148), Tones::new(0x1a3a38, 0x2f5c50, 0x648b70), Tones::new(0x21452a, 0x3c6c38, 0x86a04c)][v as usize];
    let path: Vec<Vec3> = (0..=[5, 2, 1][lod as usize]).map(|k| { let q = k as f32 / [5.0, 2.0, 1.0][lod as usize]; if k == 0 { vec3(0.0, -0.35, 0.0) } else { at(q) } }).collect();
    let mut b = tube(Build::new(), &path, [6, 4, 3][lod as usize], |t, _| 0.27 * (1.0 - 0.93 * t) + 0.12 * (1.0 - smooth(0.0, 0.12, t)), bark(bt, 3.0));
    if v == 3 { let pads = [(0.98f32, 0.0f32, 0.0f32, 1.7f32), (0.86, 0.6, 1.7, 1.6), (0.8, 2.9, 1.6, 1.7), (0.74, 4.7, 1.9, 1.5), (0.62, 1.7, 2.1, 1.4), (0.58, 3.9, 2.3, 1.3)]; let crown = at(0.72);
        let sway = |p: Vec3| 0.08 + 0.4 * smooth(0.0, 4.0, (p - crown).length());
        for (h, a, o, r) in pads { let from = at(h - 0.1); let mid = at(h) + round(a) * o + Vec3::Y * 0.2; if lod < 2 { let way = [from, from.lerp(mid, 0.6) - Vec3::Y * 0.15, mid]; let ends = [from, mid]; b = tube(b, if lod == 0 { &way[..] } else { &ends[..] }, 3, |t, _| 0.11 * (1.0 - 0.6 * t), bark(bt, a)); }
            b = if lod == 2 { puff(b, &mut l, &Puff { mid, r: vec3(r * 1.12, 0.6, r * 1.12), sub: EIGHT, tones: t, crown, sway: &sway, mat: Mat::Leaf, rough: 0.2 }) } else { clump(b, &mut l, &Clump { mid, r: vec3(r, 0.5, r), leaves: (r * [66.0, 15.0][lod as usize]) as u32, size: [0.7, 1.25][lod as usize], tones: t, crown, reach: 4.0, sway: &sway, mat: Mat::Leaf, heart: if lod == 0 { 1 } else { EIGHT + 1 } }) }; }
        return crowned(b.mesh(), crown + Vec3::Y * 0.5, vec3(3.6, 3.2, 3.6)); }
    if lod >= 2 {
        // From far off: skirts, one over another, ragged at the hem.
        let (n, sides) = (6usize, 9usize); let wide = [2.9f32, 2.7, 2.1][v as usize];
        for k in 0..n { let q = k as f32 / n as f32; let r = wide * (1.0 - q).powf(0.82) * 0.92 + 0.2; let (y0, y1) = (tall * (0.07 + 0.86 * q), tall * (0.07 + 0.86 * (q + 1.55 / n as f32)).min(1.08)); let c = at((y0 + y1) * 0.5 / tall); let top = at(y1 / tall) - c; let low = if v == 2 { t.face.lerp(hex(0xdfe8f0), 0.45) } else { t.face.lerp(t.deep, 0.25) };
            let ink = |c: Vec3| Ink::lin(c, Mat::Leaf).sway(0.03 + 0.2 * q); let tip = b.vert(c + vec3(top.x, y1 - c.y, 0.0), Vec3::Y, ink(t.deep.lerp(t.face, 0.3)));
            let hem: Vec<u32> = (0..sides).map(|j| { let a = j as f32 / sides as f32 * TAU; let o = round(a); b.vert(vec3(c.x - top.x * 0.5, y0, 0.0) + o * r * (0.94 + 0.13 * (j as f32 * 2.2 + k as f32).sin()), (o + Vec3::Y * 0.55).normalize(), ink(low)) }).collect();
            for j in 0..sides { b.index(tip, hem[(j + 1) % sides], hem[j]); } }
        return open(b.mesh(), |_, n| 0.8 + 0.2 * smooth(-0.5, 0.4, n.y));
    }
    let (tiers, round_, pairs) = [(if v == 2 { 10 } else { 12 }, 8, 4), (if v == 2 { 6 } else { 7 }, 6, 2)][lod as usize]; let wide = [2.9, 2.7, 2.1][v as usize]; let snow = Tones::new(0x9fb4c8, 0xdfe8f0, 0xf6fafd);
    for k in 0..tiers { let q = k as f32 / tiers as f32; let h = 0.13 + 0.85 * q; let r = wide * (1.0 - q).powf(0.82) + 0.25; let from = at(h); let n = if q > 0.75 { round_ * 2 / 3 } else { round_ };
        // The dark inside, so no sky shows along the trunk.
        { let rise = (r * 0.42).max(tall * 0.85 / tiers as f32 * 1.2); b = b.within(put(from - Vec3::Y * 0.15), |b| turned(b, &[v2(r * 0.5, -0.35), v2(0.0, rise)], if lod == 0 { 6 } else { 5 }, |_, _| 1.0, |_, _| Ink::lin(t.deep * 0.7, Mat::Leaf).sway(0.05))); }
        for j in 0..n { let a = (j as f32 + 0.5 * (k % 2) as f32) / n as f32 * TAU + l.r(-0.14, 0.14); let wind = if v == 1 { 1.0 + 0.5 * a.cos() } else { 1.0 }; let long = r * l.r(0.88, 1.12) * wind;
            let f = Frond { from, a: if v == 1 { a - 0.35 * a.sin() } else { a }, up: -0.12 + 0.75 * q * q, bow: 0.32 - 0.65 * (1.0 - q) * 0.6 + 0.25, long, wide: long.min(1.9) * [0.5, 0.74][lod as usize], pairs, fold: 0.42, rake: 0.75, tones: Tones { deep: t.deep, face: t.face * l.r(0.88, 1.12), tip: t.tip }, mat: Mat::Leaf, sway: (0.02, 0.5), rib: 0 };
            frond(&mut b, &mut l, &f); if v == 2 && (j + k) % [2, 3][lod as usize] == 0 { frond(&mut b, &mut l, &Frond { from: from + Vec3::Y * 0.09, long: long * 0.86, wide: f.wide * 0.66, pairs: 2, tones: snow, ..f }); } } }
    frond(&mut b, &mut l, &Frond { from: at(0.95), a: 0.0, up: 1.5, bow: 0.1, long: tall * 0.09, wide: 0.25, pairs: 2, fold: 0.3, rake: 0.9, tones: t, mat: Mat::Leaf, sway: (0.1, 0.5), rib: 0 });
    open(b.mesh(), |p, n| { let q = (p.y / tall).clamp(0.0, 1.0); let c = at(q); let d = vec3(p.x - c.x, 0.0, p.z - c.z).length() / (wide * (1.0 - q).powf(0.82) + 0.25); (0.38 + 0.62 * smooth(0.1, 0.95, d)) * (0.8 + 0.2 * smooth(-0.5, 0.4, n.y)) })
}
/// A mangrove: its trunk held clear of the mud on arching prop roots, and a low wide glossy crown. The roots go 1.2 m under the origin.
pub fn mangrove(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(400 + v as u32 * 3); let v = v as usize % 4; let lift = [1.6, 2.2, 1.3, 1.9][v]; let tall = [5.4, 6.8, 4.2, 5.8][v]; let wide = [2.5, 2.9, 2.4, 3.1][v];
    let t = [Tones::new(0x1c4a20, 0x387832, 0x8fae44), Tones::new(0x184322, 0x2d6b34, 0x77a040), Tones::new(0x24501f, 0x4a8534, 0x9fb54c), Tones::new(0x1a4724, 0x337434, 0x86a842)][v]; let bt = Tones::new(0x4a372a, 0x6f5645, 0x947b66);
    let hub = vec3(0.0, lift, 0.0); let top = vec3(0.35, tall * if lod == 2 { 0.78 } else { 0.66 }, 0.1); let crown = vec3(0.1, tall * 0.66, 0.0); let reach = wide * 1.25; let sway = |p: Vec3| 0.08 + 0.45 * smooth(0.0, reach, (p - crown).length());
    let mut b = tube(Build::new(), &curve(&[hub - Vec3::Y * 0.25, vec3(0.15, lift + (top.y - lift) * 0.5, -0.06), top], 1), [6, 4, 3][lod as usize], |t, _| 0.2 - 0.09 * t, bark(bt, 2.0));
    let n = [9, 5, 3][lod as usize]; let wet = Tones::new(0x2f261f, 0x4d3e33, 0x6b5848);
    for k in 0..n { let a = k as f32 / n as f32 * TAU + l.r(-0.25, 0.25); let r = l.r(0.75, 1.35) * lift * 0.95; let h = lift * l.r(0.75, 1.12); let foot = round(a) * r - Vec3::Y * 1.2;
        let line = curve(&[vec3(0.0, h + 0.1, 0.0), round(a) * r * 0.52 + Vec3::Y * h * 0.86, round(a + 0.06) * r * 0.9 + Vec3::Y * h * 0.16, foot], 1); let line = if lod == 2 { vec![line[0], line[2]] } else { line }; let len = line.len() as f32; b = tube(b, &line, 3, |t, _| [0.092, 0.1, 0.13][lod as usize] - 0.035 * t, |r, k| Ink::lin(if r as f32 / len > 0.62 { wet } else { bt }.at(0.35 + 0.2 * (k % 3) as f32), Mat::Matte));
        // A lesser root springs off the greater.
        if lod == 0 && k % 2 == 0 { let from = line[1]; let o = round(a + 0.8) * r * 1.15; b = tube(b, &curve(&[from, from.lerp(o, 0.55) + Vec3::Y * 0.1, o - Vec3::Y * 1.2], 1), 3, |t, _| 0.05 - 0.02 * t, |_, k| Ink::lin(wet.at(0.5 + 0.15 * (k % 3) as f32), Mat::Matte)); } }
    let h = tall - lift; let masses = [(0.0f32, 0.0f32, 0.82f32, 0.62f32), (0.5, 0.62, 0.58, 0.46), (2.5, 0.66, 0.55, 0.5), (4.3, 0.62, 0.6, 0.47), (5.5, 0.5, 0.63, 0.34)];
    for (a, o, up, r) in masses { let mid = vec3(0.15, lift, 0.0) + round(a + v as f32) * o * wide + Vec3::Y * up * h; let r = vec3(r * wide, r * wide * 0.5, r * wide); if lod == 0 { b = tube(b, &[top - Vec3::Y * 0.5, mid], 3, |t, _| 0.09 - 0.05 * t, bark(bt, a)); }
        if lod == 2 && o > 0.55 { continue; }
        b = if lod == 2 { puff(b, &mut l, &Puff { mid, r: r * vec3(1.5, 1.35, 1.5), sub: DOME, tones: t, crown, sway: &sway, mat: Mat::Leaf, rough: 0.2 }) } else { clump(b, &mut l, &Clump { mid, r, leaves: (r.x * r.x * [52.0, 10.5][lod as usize]) as u32, size: [0.7, 1.45][lod as usize], tones: t, crown: crown - Vec3::Y * 0.8, reach, sway: &sway, mat: Mat::Leaf, heart: if lod == 0 { 1 } else { EIGHT + 1 } }) }; }
    crowned(b.mesh(), crown, vec3(reach, reach * 0.6, reach))
}
/// A dead tree: bare and silvered, its boughs broken short.
pub fn dead(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(500 + v as u32 * 11); let tall = [8.0, 6.2, 4.4][v as usize % 3]; let bt = Tones::new(0x6f675b, 0x998c78, 0xd0c6b4); let top = vec3(l.r(-0.9, 0.9), tall, l.r(-0.6, 0.6)); let mid = vec3(l.r(0.1, 0.5), tall * 0.5, l.r(-0.4, 0.4));
    let line = curve(&[vec3(0.0, -0.35, 0.0), mid, top], [3, 2, 1][lod as usize]); let mut b = pipe(Build::new(), &line, [7, 5, 3][lod as usize], |t, a| 0.3 * (1.0 - 0.86 * t) + 0.22 * (1.0 - smooth(0.0, 0.16, t)) * (0.6 + 0.5 * (a * 2.0).sin().abs()), bark(bt, v as f32));
    for k in 0..[8, 6, 3][lod as usize] { let q = 0.34 + 0.07 * k as f32; let from = line[((line.len() - 1) as f32 * q).round() as usize]; let a = k as f32 * 2.4 + v as f32; let long = tall * l.r(0.2, 0.36) * (1.1 - q * 0.6); let el = from + round(a) * long * 0.55 + Vec3::Y * long * 0.3; let end = el + round(a + l.r(-0.5, 0.5)) * long * 0.4 + Vec3::Y * long * l.r(0.25, 0.6); let r = 0.12 * (1.2 - q);
        b = spur(b, &if lod < 2 { vec![from, el, end] } else { vec![from, end] }, if lod == 0 { 5 } else { 3 }, |t, _| r * (1.0 - 0.75 * t), bark(bt, a)); if lod == 0 { let tw = el + round(a - 0.9) * long * 0.42 + Vec3::Y * long * 0.22; b = spur(b, &[el, tw], 4, |t, _| r * 0.5 * (1.0 - 0.7 * t), bark(bt, a + 1.0)); } }
    grounded(b.mesh(), 0.6, 1.2)
}
/// A clump of bamboo: jointed canes arching out, sprays of narrow leaves at their joints.
pub fn bamboo(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(600 + v as u32); let n = [[9, 6, 4], [10, 7, 4], [8, 5, 4]][v as usize % 3][lod.min(2) as usize]; let tall = [7.5, 6.0, 9.5][v as usize % 3]; let mut b = Build::new(); let ct = [Tones::new(0x5c7a34, 0x86a046, 0xc2bd6a), Tones::new(0x8a7a34, 0xb9a24a, 0xe0cd7c), Tones::new(0x4c7038, 0x729846, 0xaeb862)][v as usize % 3]; let lt = Tones::new(0x2f6428, 0x5c9438, 0xb4bf58);
    for k in 0..n { let a = k as f32 * 2.4; let foot = round(a) * 0.16 * (k as f32).sqrt(); let h = tall * l.r(0.75, 1.1); let out = round(a + l.r(-0.4, 0.4)); let at = |t: f32| foot + out * h * 0.28 * t.powf(2.2) + Vec3::Y * (h * t * (1.0 - 0.08 * t * t) - 0.2 * (1.0 - t)); let seg = [6, 2, 1][lod.min(2) as usize];
        let line: Vec<Vec3> = (0..=seg).map(|s| at(s as f32 / seg as f32)).collect(); b = tube(b, &line, if lod == 0 { 4 } else { 3 }, |t, _| 0.055 * (1.0 - 0.6 * t), |r, _| Ink::lin(ct.at(if r % 2 == 0 { 0.3 } else { 0.75 }), Mat::Matte));
        for s in 0..[8, 4, 2][lod.min(2) as usize] { let t = 0.42 + 0.58 * (s as f32 + 0.6) / [8.0, 4.0, 2.0][lod.min(2) as usize]; let p = at(t.min(1.0)); for j in 0..[5, 6, 4][lod.min(2) as usize] { let d = (round(l.r(0.0, TAU)) + Vec3::Y * l.r(-0.55, 0.25)).normalize(); let size = l.r(0.65, 1.05) * [1.05, 1.5, 2.3][lod.min(2) as usize]; let n = (Vec3::Y * 0.8 + out * 0.4 + d * 0.2).normalize(); let c = lt.at(0.3 + 0.4 * t + 0.07 * j as f32); dart(&mut b, p, d * size, d.cross(Vec3::Y).normalize_or(Vec3::X) * size * 0.11, n, Ink::lin(c * 0.8, Mat::Leaf).sway(0.02), Ink::lin(c, Mat::Leaf).sway(0.6)); } } }
    grounded(b.mesh(), 0.55, 3.0)
}
/// Cactuses: 0 a saguaro with arms, 1 a cluster of barrels in flower, 2 a prickly pear.
pub fn cactus(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(700 + v as u32); let ribs = [[8u32, 6, 8][v as usize % 3], 5, 4][lod.min(2) as usize]; let sides = if lod == 0 { ribs * 2 } else { ribs }; let t = Tones::new(0x2d5232, 0x4f7d45, 0x9db56c); let mut b = Build::new(); let rib = move |a: f32| if lod == 0 { 1.0 + 0.1 * (a * ribs as f32).cos() } else { 1.0 };
    let ink = |k: usize| Ink::lin(if k % 2 == 0 || lod > 0 { t.at(0.72) } else { t.at(0.1) }, Mat::Matte);
    match v % 3 {
        0 => { let dome = |r: f32| move |t: f32| r * if t < 0.6 { 1.0 } else if t < 0.9 { 0.8 } else { 0.34 }; let d = dome(0.23); b = pipe(b, &if lod == 0 { &[-0.15f32, 1.9, 3.58, 3.84, 3.95][..] } else { &[-0.15, 3.65, 3.95][..] }.iter().map(|y| Vec3::Y * *y).collect::<Vec<_>>(), sides, |t, a| d(t) * rib(a), |_, k| ink(k));
            for (a, h, o, up) in [(0.3f32, 1.5f32, 0.62f32, 1.5f32), (3.3, 1.95, 0.55, 1.05), (1.9, 2.3, 0.42, 0.6)] { let w = round(a); let d = dome(0.15); b = pipe(b, &curve(&[w * 0.1 + Vec3::Y * h, w * o * 0.8 + Vec3::Y * (h + 0.04), w * o + Vec3::Y * (h + up * 0.4), w * o + Vec3::Y * (h + up * 0.9), w * o + Vec3::Y * (h + up)], 1), if lod == 0 { 8 } else { 3 }, |t, a| d(t) * if lod == 0 { 1.0 + 0.1 * (a * 4.0).cos() } else { 1.0 }, |_, k| ink(k)); } }
        1 => for (x, z, r) in [(0.0f32, 0.0f32, 0.42f32), (0.62, 0.2, 0.3), (-0.3, 0.58, 0.26), (0.2, -0.56, 0.22)] { let line: Vec<_> = (0..=[5, 3, 2][lod.min(2) as usize]).map(|k| { let a = -0.9 + 2.4708 * k as f32 / [5.0, 3.0, 2.0][lod.min(2) as usize]; v2(if a > 1.55 { 0.0 } else { r * a.cos() }, r * (0.75 + a.sin()) * 1.05) }).collect(); b = b.within(put(vec3(x, 0.0, z)), |b| turned(b, &line, sides, |a, _| rib(a), |_, k| ink(k)));
            if lod < 2 { for k in 0..5 { let d = round(k as f32 * 1.25) * r * 0.2; dart(&mut b, vec3(x, r * 1.8, z) + d * 0.6, d * 1.4 + Vec3::Y * 0.1, round(k as f32 * 1.25 + 1.57) * 0.05, (Vec3::Y + d).normalize(), Ink::new(0xe0568a, Mat::Leaf), Ink::new(0xf7b3c8, Mat::Leaf)); } } },
        _ => { let mut pad = |b: Build, at: Vec3, yaw: f32, tilt: f32, r: f32| { let m = glam::Mat4::from_translation(at) * glam::Mat4::from_rotation_y(yaw) * glam::Mat4::from_rotation_z(tilt) * glam::Mat4::from_translation(Vec3::Y * r * 0.92); let end = m.transform_point3(Vec3::Y * r * 0.9); let c = t.at(l.r(0.45, 0.8)); (b.within(m, |b| b.ball(Vec3::ZERO, vec3(r * 0.78, r, r * 0.17), [5, 3, 2][lod.min(2) as usize], [6, 4, 4][lod.min(2) as usize], Ink::lin(c, Mat::Matte))), end) };
            for (a, s) in [(0.2f32, 1.0f32), (2.2, 0.85), (4.2, 0.95)] { let (q, e) = pad(b, round(a) * 0.12 - Vec3::Y * 0.05, a, 0.25, 0.3 * s); let (q, e1) = pad(q, e, a + 0.7, 0.5, 0.24 * s); let (q, _) = pad(q, e, a - 1.0, -0.55, 0.22 * s); let (q, e3) = pad(q, e1, a + 1.4, -0.3, 0.17 * s); b = q; if lod == 0 { for e in [e1, e3] { b = b.ball(e + Vec3::Y * 0.02, Vec3::splat(0.05), 2, 4, Ink::matte(0xc23a56)); } } } }
    }
    grounded(b.mesh(), 0.6, 0.6)
}
/// Bushes: 0 round and flecked, 1 low and silver-green, 2 hibiscus in flower, 3 sea grape, broad coppery leaves.
pub fn shrub(v: u8, lod: u8) -> MeshData {
    let mut l = Luck::new(800 + v as u32 * 5); let v = v as usize % 4; let t = [Tones::new(0x2e4f36, 0x4d8040, 0xa8b56b), Tones::new(0x56694a, 0x83956a, 0xc3c99c), Tones::new(0x224d28, 0x3c7a34, 0x86ab4a), Tones::new(0x3b5b2c, 0x698c3e, 0xc09a52)][v]; let (r, h) = [(0.95, 0.75), (1.15, 0.45), (0.9, 1.0), (1.2, 0.85)][v]; let crown = Vec3::Y * h * 0.2; let sway = |p: Vec3| 0.5 * smooth(0.0, h * 1.8, p.y); let size = [0.3, 0.26, 0.3, 0.42][v];
    let mut b = Build::new(); let masses = [(0.0f32, 0.0f32, 0.72f32, 0.72f32), (0.4, 0.62, 0.45, 0.55), (2.4, 0.6, 0.5, 0.58), (4.4, 0.64, 0.4, 0.5)];
    for (a, o, up, s) in masses { let mid = round(a + v as f32 * 1.1) * o * r + Vec3::Y * up * h; let q = vec3(s * r, s * h, s * r);
        b = if lod == 2 { if o > 0.0 { continue; } puff(b, &mut l, &Puff { mid: Vec3::Y * h * 0.55, r: vec3(r * 1.1, h * 0.95, r * 1.1), sub: DOME, tones: t, crown, sway: &sway, mat: Mat::Leaf, rough: 0.2 }) } else { clump(b, &mut l, &Clump { mid, r: q, leaves: [if v == 2 { 65 } else { 80 }, 22][lod as usize], size: size * [1.36, 2.2][lod as usize], tones: t, crown, reach: r, sway: &sway, mat: Mat::Leaf, heart: if lod == 0 { 1 } else { EIGHT + 1 } }) };
        if v == 2 && lod == 0 { for k in 0..3 { let d = (round(a + k as f32 * 2.1) + Vec3::Y * l.r(0.4, 1.3)).normalize(); let p = mid + q * d * 1.06; let n = d; let side = n.any_orthonormal_vector(); let up = n.cross(side); let s = sway(p); for j in 0..5 { let (sn, cs) = (j as f32 / 5.0 * TAU).sin_cos(); let w = side * cs + up * sn; let e = up * cs - side * sn; dart(&mut b, p, w * 0.13 + n * 0.03, e * 0.05, n, Ink::new(0xa81e4a, Mat::Leaf).sway(s), Ink::new(if a < 1.0 { 0xf0527a } else { 0xf7a03c }, Mat::Leaf).sway(s)); } } } }
    open(b.mesh(), |p, n| (0.45 + 0.55 * smooth(0.0, h * 1.1, p.y)) * (0.75 + 0.25 * smooth(-0.5, 0.4, n.y)))
}
/// What a player plants: a young broadleaf in its first year, 1.1 m.
pub fn sapling() -> MeshData {
    let mut l = Luck::new(910); let t = Tones::new(0x2c6a2c, 0x56983c, 0xb2c45a); let top = vec3(0.06, 0.95, 0.02); let mut b = pipe(Build::new(), &curve(&[Vec3::Y * -0.1, vec3(-0.02, 0.45, 0.0), top], 3), 5, |t, _| 0.022 - 0.014 * t, |_, _| Ink::matte(0x7d6448));
    b = b.ball(Vec3::ZERO, vec3(0.2, 0.06, 0.2), 4, 8, Ink::matte(0x5d4731));
    for k in 0..16 { let q = 0.3 + 0.7 * k as f32 / 15.0; let p = vec3(-0.02, 0.0, 0.0).lerp(top, q); let a = k as f32 * 2.4; let d = (round(a) + Vec3::Y * (0.9 * q - 0.15)).normalize(); let size = 0.34 * l.r(0.8, 1.1) * (1.15 - 0.4 * q); leaf(&mut b, p, d * size, round(a + 1.57) * size * 0.22, (Vec3::Y + d * 0.3).normalize(), Ink::lin(t.at(0.3), Mat::Leaf).sway(0.1 * q), Ink::lin(t.at(0.5 + 0.4 * q), Mat::Leaf).sway(0.6 * q)); }
    grounded(b.mesh(), 0.7, 0.5)
}
