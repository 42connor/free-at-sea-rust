//! Value and gradient noise, repeatable from a seed.
pub fn hash2(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x27d4_eb2d) ^ (y as u32).wrapping_mul(0x1656_67b1);
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}
pub fn rand2(x: i32, y: i32, seed: u32) -> f32 { (hash2(x, y, seed) >> 8) as f32 / 16_777_216.0 }
/// Smooth value noise, 0 to 1.
pub fn value2(x: f32, y: f32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (u, v) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (i, j) = (xi as i32, yi as i32);
    let a = rand2(i, j, seed) + (rand2(i + 1, j, seed) - rand2(i, j, seed)) * u;
    let b = rand2(i, j + 1, seed) + (rand2(i + 1, j + 1, seed) - rand2(i, j + 1, seed)) * u;
    a + (b - a) * v
}
/// Gradient noise, about -1 to 1.
pub fn grad2(x: f32, y: f32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v) = (fade(fx), fade(fy));
    let (i, j) = (xi as i32, yi as i32);
    let g = |ix: i32, iy: i32, dx: f32, dy: f32| {
        const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
        match hash2(ix, iy, seed) & 7 { 0 => dx, 1 => -dx, 2 => dy, 3 => -dy, 4 => (dx + dy) * D, 5 => (dx - dy) * D, 6 => (-dx + dy) * D, _ => (-dx - dy) * D }
    };
    let a = g(i, j, fx, fy); let b = g(i + 1, j, fx - 1.0, fy);
    let c = g(i, j + 1, fx, fy - 1.0); let d = g(i + 1, j + 1, fx - 1.0, fy - 1.0);
    let t = a + (b - a) * u; let s = c + (d - c) * u;
    (t + (s - t) * v) * 1.5
}
/// Gradient noise summed over octaves, about -1 to 1.
pub fn fbm2(x: f32, y: f32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut a, mut total, mut f) = (0.0, 0.5, 0.0, 1.0);
    for o in 0..octaves { sum += a * grad2(x * f, y * f, seed.wrapping_add(o * 1013)); total += a; a *= 0.5; f *= 2.03; }
    sum / total.max(1e-6)
}
pub fn value3(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let zi = z.floor(); let f = z - zi; let t = f * f * (3.0 - 2.0 * f); let k = zi as i32 as u32;
    let a = value2(x, y, seed ^ k.wrapping_mul(0x9E37_79B1)); let b = value2(x, y, seed ^ k.wrapping_add(1).wrapping_mul(0x9E37_79B1));
    a + (b - a) * t
}
