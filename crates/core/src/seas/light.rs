//! The day's light: day.ts' keyframes as world.ts turns them into a loop, on this game's clock, and warmer at both ends.
//! 0 is a little after sunrise; the sun sets at 0.668; the blue hour; the moon is up from 0.70 to 0.935; the sun
//! comes up again at 0.955.
use super::Climate;
use crate::{clock::Clock, math::*};
use glam::{Vec3, vec3};

/// The day's light at a moment in a climate and weather: everything gfx's Sky/Sea needs. Colours are linear, and over
/// 1 where it is bright.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub zenith: Vec3, pub horizon: Vec3,
    /// The light of the sun, by night the moon: nothing at all while neither is up.
    pub sun: Vec3,
    pub deep: Vec3,
    /// Toward the sun or moon. It never jumps: between the one's setting and the other's rising (when `sun` is zero) it
    /// swings round under the horizon, so `y` is below 0 then.
    pub sun_dir: Vec3,
    pub night: f32,
}

/// When the sun sets, the moon rises, the moon sets and the sun rises.
const SET: f32 = 0.668;
const MOONRISE: f32 = 0.70;
const MOONSET: f32 = 0.935;
const RISE: f32 = 0.955;

struct Key { at: f32, zenith: Vec3, horizon: Vec3, sun: Vec3, deep: Vec3 }
const fn key(at: f32, z: [f32; 3], h: [f32; 3], s: [f32; 3], d: [f32; 3]) -> Key { Key { at, zenith: Vec3::from_array(z), horizon: Vec3::from_array(h), sun: Vec3::from_array(s), deep: Vec3::from_array(d) } }
const KEYS: [Key; 14] = [
    key(0.0, [0.035, 0.12, 0.36], [0.56, 0.56, 0.68], [2.9, 2.05, 1.25], [0.010, 0.043, 0.087]),
    key(0.06, [0.03, 0.11, 0.36], [0.38, 0.54, 0.79], [2.9, 2.3, 1.6], [0.010, 0.045, 0.09]),
    key(0.33, [0.07, 0.22, 0.52], [0.56, 0.72, 0.88], [2.5, 2.4, 2.2], [0.012, 0.062, 0.12]),
    key(0.5, [0.07, 0.20, 0.48], [0.60, 0.70, 0.82], [2.6, 2.35, 2.0], [0.012, 0.058, 0.11]),
    key(0.6, [0.08, 0.17, 0.40], [0.80, 0.61, 0.45], [2.7, 2.0, 1.3], [0.011, 0.046, 0.09]),
    // Gold, then the deep orange of the sun on the horizon, then rose.
    key(0.64, [0.075, 0.135, 0.33], [0.92, 0.46, 0.20], [2.7, 1.30, 0.46], [0.010, 0.037, 0.076]),
    key(0.668, [0.055, 0.09, 0.25], [0.74, 0.28, 0.15], [2.2, 0.74, 0.20], [0.008, 0.027, 0.062]),
    // The blue hour.
    key(0.69, [0.028, 0.06, 0.205], [0.27, 0.205, 0.33], [0.5, 0.4, 0.4], [0.0055, 0.020, 0.053]),
    key(0.715, [0.021, 0.043, 0.14], [0.10, 0.135, 0.27], [0.30, 0.37, 0.55], [0.0043, 0.015, 0.040]),
    // The moon's.
    key(0.75, [0.020, 0.037, 0.105], [0.08, 0.11, 0.20], [0.30, 0.37, 0.55], [0.004, 0.013, 0.034]),
    key(0.905, [0.020, 0.037, 0.105], [0.08, 0.11, 0.20], [0.30, 0.37, 0.55], [0.004, 0.013, 0.034]),
    // First light, sunrise, and gold again.
    key(0.937, [0.028, 0.062, 0.20], [0.25, 0.215, 0.34], [0.30, 0.37, 0.55], [0.0055, 0.020, 0.050]),
    key(0.957, [0.045, 0.095, 0.27], [0.70, 0.35, 0.27], [2.1, 0.85, 0.36], [0.0075, 0.028, 0.063]),
    key(0.978, [0.045, 0.12, 0.33], [0.84, 0.54, 0.41], [2.7, 1.5, 0.75], [0.009, 0.037, 0.078]),
];

/// The slope through a key with slopes `a` before it and `b` after: level at a peak, and never so steep as to pass one.
fn slope(a: Vec3, b: Vec3) -> Vec3 {
    let f = |a: f32, b: f32| if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) };
    vec3(f(a.x, b.x), f(a.y, b.y), f(a.z, b.z))
}
/// The colours at a moment, 0 up to 1: a smooth curve through the keys that never goes past them.
fn keyed(at: f32) -> [Vec3; 4] {
    const N: usize = KEYS.len();
    let i = KEYS.iter().rposition(|k| k.at <= at).unwrap_or(0);
    let k = [&KEYS[(i + N - 1) % N], &KEYS[i], &KEYS[(i + 1) % N], &KEYS[(i + 2) % N]];
    let gap = |a: &Key, b: &Key| (b.at - a.at).rem_euclid(1.0).max(1e-4);
    let (before, here, after) = (gap(k[0], k[1]), gap(k[1], k[2]), gap(k[2], k[3]));
    let t = ((at - k[1].at) / here).clamp(0.0, 1.0);
    let (t2, t3) = (t * t, t * t * t);
    let curve = |of: fn(&Key) -> Vec3| {
        let [a, b, c, d] = k.map(of);
        let mid = (c - b) / here;
        let (m0, m1) = (slope((b - a) / before, mid) * here, slope(mid, (d - c) / after) * here);
        b * (2.0 * t3 - 3.0 * t2 + 1.0) + m0 * (t3 - 2.0 * t2 + t) + c * (3.0 * t2 - 2.0 * t3) + m1 * (t3 - t2)
    };
    [curve(|k| k.zenith), curve(|k| k.horizon), curve(|k| k.sun), curve(|k| k.deep)]
}

/// Toward the sun or the moon. Both rise in the east (+x), stand highest to the south (+z) and set in the west; the
/// sun keeps lower in the cold north.
fn toward(at: f32, cold: f32) -> Vec3 {
    let part = |from: f32, to: f32| ((at - from) / (to - from)).clamp(0.0, 1.0);
    // Half turns since sunrise, and how far the one's path has become the other's.
    let (turn, moon) = if at < SET { (part(RISE - 1.0, SET), 0.0) }
        else if at < MOONRISE { let t = part(SET, MOONRISE); (1.0 + t, t) }
        else if at < MOONSET { (2.0 + part(MOONRISE, MOONSET), 1.0) }
        else if at < RISE { let t = part(MOONSET, RISE); (3.0 + t, 1.0 - t) }
        else { ((at - RISE) / (1.0 + SET - RISE), 0.0) };
    let lean = lerp(lerp(0.62, 0.95, cold), 0.85, moon);
    let (s, c) = (turn * PI).sin_cos();
    vec3(c, s * lean.cos(), s * lean.sin()).normalize_or(Vec3::Y)
}

fn grey(c: Vec3) -> f32 { c.dot(vec3(0.2126, 0.7152, 0.0722)) }

/// The light at a moment of the day (`Clock::at`), under `overcast` of cloud (0 to 1). The cloud's dulling of every
/// colour is in what is returned: whoever draws it need not dull it again.
pub fn light_at(at: f32, c: &Climate, overcast: f32) -> Light {
    let at = if at.is_finite() { at.rem_euclid(1.0) } else { 0.0 };
    let at = if at >= 1.0 { 0.0 } else { at };
    let cloud = if overcast.is_finite() { overcast.clamp(0.0, 1.0) } else { 0.0 };
    let night = Clock { day: 1, at }.night();
    let [zenith, horizon, sun, deep] = keyed(at);
    let (zenith, horizon, sun) = (zenith * c.zenith, horizon * c.horizon, sun * c.sun);
    let deep = deep * c.deep.lerp(c.night_deep, night);
    let sun_dir = toward(at, c.cold);
    // Out as it touches the horizon: nothing is left to light the world by while the sun and the moon change places.
    let up = smoothstep(0.0, 0.07, sun_dir.y);
    // A lid of cloud: the sky goes to one grey, a little blue, darker overhead; the sun to a pale nothing.
    let lid = grey(horizon);
    Light {
        zenith: zenith.lerp(vec3(0.27, 0.30, 0.345) * lid, 0.88 * cloud),
        horizon: horizon.lerp(vec3(0.46, 0.50, 0.54) * lid, 0.85 * cloud),
        sun: sun.lerp(Vec3::splat(grey(sun)), 0.6 * cloud) * (1.0 - 0.82 * cloud) * up,
        deep: deep.lerp(vec3(0.75, 1.0, 1.1) * grey(deep), 0.45 * cloud) * (1.0 - 0.3 * cloud),
        sun_dir, night,
    }
}
