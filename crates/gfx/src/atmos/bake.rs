//! The two textures the sky and sea are cut from, worked out once when the game starts (some tens of milliseconds).
use std::f32::consts::TAU;

struct Rng(u32);
impl Rng {
    fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as f32 / 16_777_216.0 }
}
fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 15; h = h.wrapping_mul(0x2c1b_3c6d); h ^= h >> 12; h = h.wrapping_mul(0x297a_2d39); h ^ h >> 15
}
/// Gradient noise of some octaves that tiles, `n` by `n`: the first has `first` cells, each next twice as many. The
/// slopes at the corners are looked up from a table made once to an octave, not hashed at every point.
fn fbm(n: usize, first: usize, octaves: u32, seed: u32) -> Vec<f32> {
    let mut out = vec![0.0f32; n * n];
    for o in 0..octaves {
        let (cells, gain) = (first << o, 0.52f32.powi(o as i32));
        let ways: Vec<(f32, f32)> = (0..cells * cells).map(|i| { let (s, c) = ((hash((i % cells) as i32, (i / cells) as i32, seed + o) >> 24) as f32 / 256.0 * TAU).sin_cos(); (c * gain, s * gain) }).collect();
        let axis: Vec<(usize, usize, f32, f32)> = (0..n).map(|i| {
            let x = i as f32 / n as f32 * cells as f32;
            let (c, t) = (x as usize % cells, x.fract());
            (c, (c + 1) % cells, t, t * t * t * (t * (t * 6.0 - 15.0) + 10.0))
        }).collect();
        for (row, &(y0, y1, fy, v)) in out.chunks_exact_mut(n).zip(&axis) {
            let (top, low) = (&ways[y0 * cells..(y0 + 1) * cells], &ways[y1 * cells..(y1 + 1) * cells]);
            for (px, &(x0, x1, fx, u)) in row.iter_mut().zip(&axis) {
                let (a, b) = (top[x0].0 * fx + top[x0].1 * fy, top[x1].0 * (fx - 1.0) + top[x1].1 * fy);
                let (c, d) = (low[x0].0 * fx + low[x0].1 * (fy - 1.0), low[x1].0 * (fx - 1.0) + low[x1].1 * (fy - 1.0));
                let (a, c) = (a + (b - a) * u, c + (d - c) * u);
                *px += a + (c - a) * v;
            }
        }
    }
    out
}
/// Points scattered one to a cell, and the cell's neighbours with them. Gives how much nearer the nearest is than the next, in cells.
fn cells(side: usize, seed: u32) -> impl Fn(f32, f32) -> f32 {
    let near: Vec<[(f32, f32); 9]> = (0..side * side).map(|i| std::array::from_fn(|k| {
        let (cx, cy) = ((k % 3) as i32 - 1, (k / 3) as i32 - 1);
        let wrap = |a: usize, d: i32| (a as i32 + d).rem_euclid(side as i32);
        let h = hash(wrap(i % side, cx), wrap(i / side, cy), seed);
        (cx as f32 + (h & 0xffff) as f32 / 65535.0 * 0.9 + 0.05, cy as f32 + (h >> 16) as f32 / 65535.0 * 0.9 + 0.05)
    })).collect();
    move |u, v| {
        let (x, y) = ((u - u.floor()) * side as f32, (v - v.floor()) * side as f32);
        let (ix, iy) = ((x as usize).min(side - 1), (y as usize).min(side - 1));
        let (fx, fy) = (x - ix as f32, y - iy as f32);
        let (mut a, mut b) = (81.0f32, 81.0f32);
        for &(px, py) in &near[iy * side + ix] {
            let d = (px - fx) * (px - fx) + (py - fy) * (py - fy);
            b = b.min(d.max(a));
            a = a.min(d);
        }
        b.sqrt() - a.sqrt()
    }
}
/// Each value's place among all of them, 0 to 1: so that a threshold of 0.3 cuts off exactly three tenths.
fn even(v: &mut [f32]) {
    const BINS: usize = 1 << 16;
    let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
    let scale = (BINS - 1) as f32 / (hi - lo).max(1e-9);
    let bin = |x: f32| (((x - lo) * scale) as usize).min(BINS - 1);
    let mut below = vec![0u32; BINS];
    for &x in v.iter() { below[bin(x)] += 1; }
    let mut sum = 0;
    for b in &mut below { let own = *b; *b = sum + own / 2; sum += own; }
    let top = (v.len().max(2) - 1) as f32;
    for x in v { *x = below[bin(*x)] as f32 / top; }
}
/// To 0..1 about the middle, `wide` standard deviations either side.
fn spread(v: &mut [f32], wide: f32) {
    let n = v.len() as f32;
    let mean = v.iter().sum::<f32>() / n;
    let dev = (v.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / n).sqrt().max(1e-6);
    for x in v { *x = ((*x - mean) / (dev * wide) * 0.5 + 0.5).clamp(0.0, 1.0); }
}
fn byte(x: f32) -> u8 { (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8 }

/// White noise with its slow parts taken out, over and over: no two near points alike, so it dithers without clumps.
fn blue(n: usize) -> Vec<f32> {
    let mut r = Rng(0x1234_5671);
    let mut v: Vec<f32> = (0..n * n).map(|_| r.f()).collect();
    let k = [0.0545f32, 0.2442, 0.4026, 0.2442, 0.0545];
    for _ in 0..7 {
        let wrap = |a: usize, d: usize| (a + n + d - 2) % n;
        let (mut across, mut both) = (vec![0.0; n * n], vec![0.0; n * n]);
        for y in 0..n { for x in 0..n { across[y * n + x] = (0..5).map(|i| k[i] * v[y * n + wrap(x, i)]).sum(); } }
        for y in 0..n { for x in 0..n { both[y * n + x] = (0..5).map(|i| k[i] * across[wrap(y, i) * n + x]).sum(); } }
        for (a, b) in v.iter_mut().zip(&both) { *a -= b; }
        even(&mut v);
    }
    v
}

/// Waves that fit a tile a whole number of times: across, along, height, phase. Most run with +x, the rest fan out either side.
fn waves(count: usize, from: f32, to: f32, fall: f32, seed: u32) -> Vec<(i32, i32, f32, f32)> {
    let mut r = Rng(seed);
    (0..count).map(|i| {
        let k = from * (to / from).powf((i as f32 + r.f()) / count as f32);
        let side = r.f() * 2.0 - 1.0;
        let a = side * side.abs().sqrt() * 1.9;
        let (x, y) = ((k * a.cos()).round() as i32, (k * a.sin()).round() as i32);
        let (x, y) = if x == 0 && y == 0 { (from as i32, 1) } else { (x, y) };
        (x, y, k.powf(-fall) * (0.6 + 0.8 * r.f()), r.f() * TAU)
    }).collect()
}
/// Sum over the waves of height and the two slopes. Each wave is a product of two small tables, so it is all multiplying.
fn sea(n: usize, waves: &[(i32, i32, f32, f32)]) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let (mut h, mut sx, mut sy) = (vec![0.0f32; n * n], vec![0.0f32; n * n], vec![0.0f32; n * n]);
    for &(kx, ky, a, phase) in waves {
        let table = |k: i32, p: f32| -> Vec<(f32, f32)> { (0..n).map(|i| (TAU * ((k * i as i32).rem_euclid(n as i32)) as f32 / n as f32 + p).sin_cos()).collect() };
        let (tx, ty) = (table(kx, phase), table(ky, 0.0));
        let (gx, gy) = (a * kx as f32, a * ky as f32);
        for (y, &(s1, c1)) in ty.iter().enumerate() {
            let row = y * n..(y + 1) * n;
            for (((h, sx), sy), &(s0, c0)) in h[row.clone()].iter_mut().zip(&mut sx[row.clone()]).zip(&mut sy[row]).zip(&tx) {
                let (s, c) = (s0 * c1 + c0 * s1, c0 * c1 - s0 * s1);
                *h += a * s; *sx += gx * c; *sy += gy * c;
            }
        }
    }
    (h, sx, sy)
}

/// 256² rgba8. r: fbm, spread evenly about a half; g: the edges of cells, bent; b: blue noise; a: ripple height.
pub fn noise() -> Vec<u8> {
    const N: usize = 256;
    let at = |i: usize| ((i % N) as f32 / N as f32, (i / N) as f32 / N as f32);
    let mut r = fbm(N, 4, 6, 11);
    spread(&mut r, 2.6);
    let (bu, bv, gap) = (fbm(N, 6, 2, 71), fbm(N, 6, 2, 91), cells(11, 5));
    let g: Vec<f32> = (0..N * N).map(|i| { let (u, v) = at(i); (1.0 - gap(u + bu[i] * 0.055, v + bv[i] * 0.055) * 1.15).clamp(0.0, 1.0) }).collect();
    let b = blue(N);
    let (mut a, _, _) = sea(N, &waves(40, 3.0, 40.0, 1.6, 0x77_1234));
    spread(&mut a, 3.0);
    (0..N * N).flat_map(|i| [byte(r[i]), byte(g[i]), byte(b[i]), byte(a[i])]).collect()
}

/// A patch of wind-ruffled water, with its mips: slopes in standard deviations (rg: ±4), foam's lace (b: even), and the
/// slope squared (a: of 32). Averaged down, a less rg² is how rough the water is that a mip no longer shows.
pub fn ripples(n: usize) -> Vec<Vec<u8>> {
    let (_, mut sx, mut sy) = sea(n, &waves(72, 4.0, n as f32 / 7.0, 1.75, 0x5ea_5eed));
    let dev = ((sx.iter().zip(&sy).map(|(a, b)| a * a + b * b).sum::<f32>()) / (2 * n * n) as f32).sqrt().max(1e-6);
    for s in sx.iter_mut().chain(&mut sy) { *s = (*s / dev).clamp(-3.9, 3.9); }
    // Lace: the walls of bubbles of three sizes, thick in some places and torn in others.
    let (bu, bv, patches) = (fbm(n, 5, 3, 301), fbm(n, 5, 3, 331), fbm(n, 4, 5, 351));
    let (big, mid, small) = (cells(9, 41), cells(21, 43), cells(47, 47));
    let mut lace: Vec<f32> = (0..n * n).map(|i| {
        let (u, v) = ((i % n) as f32 / n as f32 + bu[i] * 0.10, (i / n) as f32 / n as f32 + bv[i] * 0.10);
        let (a, b, c) = (1.0 - big(u, v), 1.0 - mid(u, v), 1.0 - small(u, v));
        a * a * a + b * b * b * 0.75 + c * c * 0.35 + patches[i] * 1.3
    }).collect();
    even(&mut lace);
    let mut level: Vec<[f32; 4]> = (0..n * n).map(|i| [sx[i], sy[i], lace[i], sx[i] * sx[i] + sy[i] * sy[i]]).collect();
    let (mut side, mut out) = (n, Vec::new());
    loop {
        out.push(level.iter().flat_map(|p| [byte(p[0] / 8.0 + 0.5), byte(p[1] / 8.0 + 0.5), byte(p[2]), byte(p[3] / 32.0)]).collect());
        if side == 1 { break; }
        let half = side / 2;
        level = (0..half * half).map(|i| {
            let (x, y) = (i % half * 2, i / half * 2);
            let p = [y * side + x, y * side + x + 1, (y + 1) * side + x, (y + 1) * side + x + 1];
            std::array::from_fn(|k| p.iter().map(|&j| level[j][k]).sum::<f32>() * 0.25)
        }).collect();
        side = half;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A step across the tile's edge is no bigger than steps inside it.
    fn joins(px: &[u8], n: usize, ch: usize) {
        let at = |x: usize, y: usize| px[(y * n + x) * 4 + ch] as i32;
        let (mut edge, mut inside) = (0, 0);
        for i in 0..n {
            edge += (at(0, i) - at(n - 1, i)).abs() + (at(i, 0) - at(i, n - 1)).abs();
            inside += (at(n / 2, i) - at(n / 2 - 1, i)).abs() + (at(i, n / 2) - at(i, n / 2 - 1)).abs();
        }
        assert!(edge < inside * 2 + n as i32, "channel {ch}: {edge} against {inside}");
    }
    #[test]
    fn noise_tiles_and_is_spread() {
        let n = noise();
        assert_eq!(n.len(), 256 * 256 * 4);
        for ch in [0, 1, 3] { joins(&n, 256, ch); }
        for ch in 0..4 {
            let v: Vec<f32> = n.iter().skip(ch).step_by(4).map(|&b| b as f32 / 255.0).collect();
            let mean = v.iter().sum::<f32>() / v.len() as f32;
            let dev = (v.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / v.len() as f32).sqrt();
            assert!((0.3..0.8).contains(&mean) && dev > 0.1, "channel {ch}: {mean} {dev}");
        }
    }
    #[test]
    #[ignore = "only says how long it takes"]
    fn time_of_baking() {
        let t = std::time::Instant::now();
        let a = noise().len();
        let t1 = t.elapsed();
        println!("noise {t1:?}, ripples {:?} ({a} {})", { let _ = std::hint::black_box(ripples(256)); t.elapsed() - t1 }, ripples(8).len());
    }
    #[test]
    fn ripples_keep_their_roughness_down_the_mips() {
        let m = ripples(256);
        assert_eq!(m.len(), 9);
        for ch in 0..3 { joins(&m[0], 256, ch); }
        let last = m.last().expect("the last mip");
        // All averaged away: flat, and as rough as it was (two axes of one standard deviation: 2 of 32).
        assert!((last[0] as i32 - 128).abs() <= 1 && (last[1] as i32 - 128).abs() <= 1);
        assert!((14..=18).contains(&last[3]), "{}", last[3]);
    }
}
