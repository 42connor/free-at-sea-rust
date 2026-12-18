//! The ground's own noise: integer-hashed value noise, small and quick, the same on every machine.
#[inline(always)] pub fn fl(x: f32) -> i32 { let i = x as i32; i - ((x < i as f32) as i32) }
#[inline(always)] pub fn hash(x: i32, z: i32, s: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (z as u32).wrapping_mul(668_265_263) ^ s.wrapping_mul(1_440_662_683);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}
#[inline(always)] fn lat(x: i32, z: i32, s: u32) -> f32 { (hash(x, z, s) & 0xffff) as f32 * (1.0 / 32767.5) - 1.0 }
/// 0 up to 1 for a lattice point.
#[inline(always)] pub fn unit(x: i32, z: i32, s: u32) -> f32 { (hash(x, z, s) & 0xff_ffff) as f32 / 16_777_216.0 }
/// Value noise, -1 to 1.
#[inline] pub fn vn(x: f32, z: f32, s: u32) -> f32 {
    let (i, j) = (fl(x), fl(z)); let (fx, fz) = (x - i as f32, z - j as f32);
    let (u, w) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let (a, b, c, d) = four(i, j, s); let k = a + (b - a) * u; (k + (c + (d - c) * u - k) * w) * (1.0 / 32767.5) - 1.0
}
/// The four corners of a square of the lattice at once, 0 to 65535: what `hash` gives, with the sums they share done once.
#[inline(always)] fn four(i: i32, j: i32, s: u32) -> (f32, f32, f32, f32) {
    const X: u32 = 374_761_393; const Z: u32 = 668_265_263; let k = s.wrapping_mul(1_440_662_683);
    let x0 = (i as u32).wrapping_mul(X); let z0 = (j as u32).wrapping_mul(Z) ^ k; let x1 = x0.wrapping_add(X); let z1 = (j as u32).wrapping_mul(Z).wrapping_add(Z) ^ k;
    let f = |h: u32| { let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177); ((h ^ (h >> 16)) & 0xffff) as i32 as f32 }; (f(x0 ^ z0), f(x1 ^ z0), f(x0 ^ z1), f(x1 ^ z1))
}
#[inline] fn vnd(x: f32, z: f32, s: u32) -> (f32, f32, f32) {
    let (i, j) = (fl(x), fl(z)); let (fx, fz) = (x - i as f32, z - j as f32);
    let (u, w) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let (du, dw) = (6.0 * fx * (1.0 - fx), 6.0 * fz * (1.0 - fz));
    let (a, b, c, d) = (lat(i, j, s), lat(i + 1, j, s), lat(i, j + 1, s), lat(i + 1, j + 1, s)); let k = a - b - c + d;
    (a + (b - a) * u + (c - a) * w + k * u * w, du * (b - a + k * w), dw * (c - a + k * u))
}
pub fn fbm(mut x: f32, mut z: f32, s: u32, oct: u32) -> f32 {
    let (mut sum, mut a, mut n) = (0.0, 0.5, 0.0);
    for i in 0..oct { sum += a * vn(x, z, s.wrapping_add(i * 7919)); n += a; a *= 0.5; (x, z) = (x * 1.6 - z * 1.2, x * 1.2 + z * 1.6); }
    sum / n
}
/// fbm damped by its own slope (after Quilez): steep flanks stay smooth, detail gathers on the flats.
pub fn eroded(mut x: f32, mut z: f32, s: u32, oct: u32) -> f32 {
    let (mut sum, mut a, mut n, mut gx, mut gz, mut k) = (0.0, 0.5, 0.0, 0.0f32, 0.0f32, 1.0);
    for i in 0..oct {
        let (v, dx, dz) = vnd(x, z, s.wrapping_add(i * 7919));
        gx += dx * a * k; gz += dz * a * k;
        sum += a * v / (1.0 + gx * gx + gz * gz); n += a; a *= 0.5; k *= 2.0;
        (x, z) = (x * 1.6 - z * 1.2, x * 1.2 + z * 1.6);
    }
    sum / n
}
/// Heads of rock or coral on a flat: where there is one, 0 at its foot to 1 on top. Broad, steep-sided and stepped, each of
/// its own size and outline, some alone and some grown together. `many` is the share of places that have one.
pub fn heads(x: f32, z: f32, s: u32, many: f32) -> f32 {
    const G: f32 = 19.0; let (gx, gz) = (fl(x / G), fl(z / G)); let mut best = 0.0f32; let mut lump = f32::NAN;
    for j in gz - 1..=gz + 1 { for i in gx - 1..=gx + 1 {
        let h = hash(i, j, s); let d = |k: u32| (h >> k & 0xff) as f32 / 255.0; if d(0) > many { continue; }
        let (cx, cz) = ((i as f32 + 0.2 + 0.6 * d(8)) * G, (j as f32 + 0.2 + 0.6 * d(16)) * G); let k = d(24); let r = 3.6 + 7.0 * k * k; let (dx, dz) = (x - cx, z - cz); let q = dx * dx + dz * dz; if q > r * r * 1.9 { continue; }
        if lump.is_nan() { lump = vn(x * 0.31, z * 0.31, s + 1) * 0.2 + vn(x * 0.83, z * 0.83, s + 2) * 0.07; }
        let e = 1.0 - q.sqrt() / r + lump; if e <= 0.0 { continue; } let tall = 0.5 + 0.5 * (k * 7.3 + d(8)).fract();
        let side = smooth(0.0, 0.42, e); best = best.max(tall * mix(side, terrace(side, 0.34, 0.5), 0.55) * (0.88 + 0.12 * e.min(1.0)));
    } }
    best
}
/// Near 1 along winding lines, less away from them: two noises turned against each other, so the lattice does not show.
#[inline] pub fn crease(x: f32, z: f32, s: u32) -> f32 { 1.0 - ((vn(x * 0.8 - z * 0.6, x * 0.6 + z * 0.8, s) + vn(x * 0.68 + z * 1.06 + 5.3, z * 0.68 - x * 1.06, s.wrapping_add(97)) * 0.6) * 0.95).abs().min(1.0) }
/// 0 in the valleys to 1 on the crests.
pub fn ridged(x: f32, z: f32, s: u32) -> f32 { let n = crease(x, z, s); let m = 1.0 - vn(x * 2.1 + z * 0.9 + 3.7, z * 2.1 - x * 0.9 - 1.3, s.wrapping_add(31)).abs(); n * n * 0.7 + m * m * 0.3 }
pub fn vn3(x: f32, y: f32, z: f32, s: u32) -> f32 {
    let j = fl(y); let f = y - j as f32; let t = f * f * (3.0 - 2.0 * f);
    let a = vn(x, z, s ^ (j as u32).wrapping_mul(0x9E37_79B1)); let b = vn(x, z, s ^ ((j + 1) as u32).wrapping_mul(0x9E37_79B1));
    a + (b - a) * t
}
/// The share of a full turn of a direction, 0 up to 1 (within a few ten-thousandths, and the same everywhere).
#[inline] pub fn turn(z: f32, x: f32) -> f32 {
    let (ax, az) = (x.abs(), z.abs()); let (lo, hi) = if ax < az { (ax, az) } else { (az, ax) };
    if hi < 1e-9 { return 0.0; }
    let t = lo / hi; let s = t * t;
    let mut a = t * (0.159_154_94 + s * (-0.053_051_647 + s * (0.031_830_99 + s * (-0.018_5 + s * 0.005_6))));
    if az > ax { a = 0.25 - a; } if x < 0.0 { a = 0.5 - a; } if z < 0.0 { a = 1.0 - a; }
    a.clamp(0.0, 0.999_999)
}
#[inline(always)] pub fn c01(v: f32) -> f32 { v.clamp(0.0, 1.0) }
#[inline(always)] pub fn smooth(a: f32, b: f32, v: f32) -> f32 { let t = c01((v - a) / (b - a)); t * t * (3.0 - 2.0 * t) }
#[inline(always)] pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
/// Steps of `step` with soft risers.
pub fn terrace(h: f32, step: f32, sharp: f32) -> f32 { let k = fl(h / step) as f32; let f = h / step - k; (k + smooth(0.5 - sharp * 0.5, 0.5 + sharp * 0.5, f)) * step }
pub fn smax(a: f32, b: f32, k: f32) -> f32 { let h = (k - (a - b).abs()).max(0.0) / k; a.max(b) + h * h * k * 0.25 }
pub fn mixseed(a: u64, b: u64) -> u64 { let mut h = (a ^ b.wrapping_mul(0x9E37_79B9_7F4A_7C15)).wrapping_add(0x9E37_79B9_7F4A_7C15); h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); h ^ (h >> 31) }
/// A quick hasher for small integer keys.
#[derive(Default, Clone, Copy)]
pub struct Quick(u64);
impl std::hash::Hasher for Quick {
    fn finish(&self) -> u64 { self.0 ^ (self.0 >> 29) }
    fn write(&mut self, b: &[u8]) { for &v in b { self.write_u64(v as u64); } }
    fn write_u32(&mut self, v: u32) { self.write_u64(v as u64); }
    fn write_i32(&mut self, v: i32) { self.write_u64(v as u32 as u64); }
    fn write_u64(&mut self, v: u64) { self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95); }
}
pub type Map<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<Quick>>;
