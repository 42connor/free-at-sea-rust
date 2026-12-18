//! Where every moving layer of the sea's skin stands, kept here in f64 and handed to the shader small.
//!
//! The shader never multiplies a place in the world by a frequency: it has the place counted from the eye (exact, however
//! far from the origin), and from here each layer's own co-ordinate AT the eye, wrapped to one tile. So nothing loses
//! bits far out, and nothing that changes (the wind's way, the clock) is ever multiplied by a place or by all the time
//! there has been: both made the water race. Before, the ripples were turned about the WORLD's origin to face the wind,
//! so a wind veering at w rad/s swung them past at w times the distance from the origin: 75 m/s six kilometres out.
use glam::{DVec2, Vec2, Vec3, Vec4};
use std::f64::consts::{PI, TAU};

/// The fastest the small waves' lie comes round after the wind, rad/s: at a kilometre from the eye that is 2 m/s.
pub const SLEW: f64 = 0.002;
/// The layers laid from the ripple patch, and the spindrift's frame: angle off the wind, tile (across, along) in metres,
/// speed down its own x in m/s, and where its corner is put.
pub const LAYERS: [(f64, [f64; 2], f64, f64); 6] = [
    (0.0, [41.0, 41.0], 1.9, 0.0),
    (0.6435, [17.3, 17.3], 1.4, 0.0),
    (-0.6076, [6.1, 6.1], 0.85, 0.0),
    (0.3154, [1.9, 1.9], 0.36, 3.1),
    (-0.8774, [0.67, 0.67], 0.075, 7.7),
    (0.0, [260.0, 17.0], 0.6, 0.0),
];
/// The lace of foam, two ways (metres a tile, and tiles a second downwind), the froth in it (tiles a metre), and the two
/// noises that go with the wind: cat's paws and gusts (tiles a second).
pub const LACE: [(f64, f64); 2] = [(7.7, -0.012), (2.6, 0.02)];
pub const FROTH: f64 = 1.9;
pub const DRIFTS: [f64; 2] = [0.004, 0.028];
/// What `eyew` is wrapped to, metres: every grid of cells the shader hashes goes a whole number of times into it.
pub const WRAP: f64 = 1024.0;
/// fas_core::swell::TRAINS (gfx does not know the core): direction, length, speed.
const TRAINS: [([f32; 2], f32, f32); 4] = [([1.0, 0.35], 88.0, 0.84), ([0.8, -0.6], 47.0, 1.14), ([-0.2, 1.0], 23.0, 1.64), ([1.0, 0.9], 12.5, 2.22)];
/// Waves that only light the water (nothing floats by them): lengths and ways that never fall in step with the trains,
/// so the swell is not a corrugated sheet from the air. Direction, length m, height m.
/// (The shader uses the first three: the ripples do the rest.)
pub const MORE: [([f64; 2], f64, f64); 4] = [([0.55, 0.83], 137.0, 0.40), ([1.0, -0.22], 61.3, 0.24), ([0.42, -0.91], 33.7, 0.13), ([0.93, 0.56], 18.9, 0.055)];

fn wrap(v: DVec2) -> DVec2 { let w = v - v.floor(); if w.is_finite() { w } else { DVec2::ZERO } }
/// A place in a frame turned by `a` from the world's.
fn turned(v: DVec2, a: f64) -> DVec2 { let (s, c) = a.sin_cos(); DVec2::new(v.x * c + v.y * s, -v.x * s + v.y * c) }

#[derive(Clone, Copy, Default)]
pub struct Flow { going: bool, eye: DVec2, /// The way the small waves lie, after the wind.
    pub turn: f64, lay: [DVec2; 6], lace: [DVec2; 2], froth: DVec2, drift: [DVec2; 2] }
/// What the shader is given (atmos_extra.wgsl).
#[derive(Clone, Copy, Default)]
pub struct Flowing { pub phase: Vec4, pub more: [Vec4; 4], pub lay: [Vec4; 6], pub lace: Vec4, pub drift: Vec4, pub eyew: Vec4 }

impl Flow {
    /// On by a frame. `time` is the swell's clock, `wind` the wind (its way is all that is used).
    pub fn step(&mut self, eye: Vec3, time: f64, dt: f64, wind: Vec2) -> Flowing {
        let e = if eye.is_finite() { DVec2::new(eye.x as f64, eye.z as f64) } else { self.eye };
        let (time, dt) = (if time.is_finite() { time } else { 0.0 }, if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 });
        let yaw = if wind.is_finite() && wind.length_squared() > 1e-6 { (wind.y as f64).atan2(wind.x as f64) } else { self.turn };
        if !self.going {
            *self = Self { going: true, eye: e, turn: yaw, ..Self::default() };
            for (l, (a, tile, _, corner)) in self.lay.iter_mut().zip(LAYERS) { *l = wrap((turned(e, yaw + a) + corner) / DVec2::from(tile)); }
            self.lace = [wrap(e / LACE[0].0), wrap(DVec2::new(e.y, -e.x) / LACE[1].0)];
            self.froth = wrap(e * FROTH);
        }
        let d = e - self.eye;
        self.eye = e;
        // The lie of the small waves comes round slowly, and about the eye: what is under the eye stays under it.
        let mut off = (yaw - self.turn).rem_euclid(TAU);
        if off > PI { off -= TAU; }
        self.turn = (self.turn + off.clamp(-SLEW * dt, SLEW * dt)).rem_euclid(TAU);
        let way = DVec2::new(yaw.cos(), yaw.sin());
        for (l, (a, tile, speed, _)) in self.lay.iter_mut().zip(LAYERS) { *l = wrap(*l + turned(d, self.turn + a) / DVec2::from(tile) - DVec2::new(speed * dt / tile[0], 0.0)); }
        self.lace[0] = wrap(self.lace[0] + d / LACE[0].0 + way * LACE[0].1 * dt);
        self.lace[1] = wrap(self.lace[1] + DVec2::new(d.y, -d.x) / LACE[1].0 + way * LACE[1].1 * dt);
        self.froth = wrap(self.froth + d * FROTH);
        for (v, k) in self.drift.iter_mut().zip(DRIFTS) { *v = wrap(*v + way * k * dt); }

        let mut o = Flowing::default();
        for (n, (dir, len, speed)) in TRAINS.into_iter().enumerate() {
            // The core's own numbers, f32 as it has them, summed here without its rounding.
            let (dir, k) = (Vec2::from(dir).normalize(), std::f32::consts::TAU / len);
            o.phase[n] = ((k as f64) * (dir.x as f64 * e.x + dir.y as f64 * e.y) - speed as f64 * time).rem_euclid(TAU) as f32;
        }
        for (m, (dir, len, high)) in o.more.iter_mut().zip(MORE) {
            let k = DVec2::from(dir).normalize() * (TAU / len);
            // Deep water: a wave of this length runs at this speed and no other.
            let speed = (9.81 * TAU / len).sqrt();
            *m = Vec4::new(k.x as f32, k.y as f32, high as f32, (k.dot(e) - speed * time).rem_euclid(TAU) as f32);
        }
        for ((v, l), (a, ..)) in o.lay.iter_mut().zip(self.lay).zip(LAYERS) { let (s, c) = (self.turn + a).sin_cos(); *v = Vec4::new(c as f32, s as f32, l.x as f32, l.y as f32); }
        o.lace = Vec4::new(self.lace[0].x as f32, self.lace[0].y as f32, self.lace[1].x as f32, self.lace[1].y as f32);
        o.drift = Vec4::new(self.drift[0].x as f32, self.drift[0].y as f32, self.drift[1].x as f32, self.drift[1].y as f32);
        o.eyew = Vec4::new(e.x.rem_euclid(WRAP) as f32, e.y.rem_euclid(WRAP) as f32, self.froth.x as f32, self.froth.y as f32);
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;
    /// Where layer `n` has the world's point `p`, in tiles, as the shader sums it: from the eye.
    fn uv(f: &Flowing, n: usize, eye: DVec2, p: DVec2) -> DVec2 {
        let (l, rel) = (f.lay[n], p - eye);
        let q = DVec2::new(rel.x * l.x as f64 + rel.y * l.y as f64, -rel.x * l.y as f64 + rel.y * l.x as f64);
        q / DVec2::from(LAYERS[n].1) + DVec2::new(l.z as f64, l.w as f64)
    }
    /// The least distance between two places on a tile that wraps, in tiles.
    fn apart(a: DVec2, b: DVec2) -> f64 { let d = a - b; (d - d.round()).length() }
    fn eye(e: DVec2) -> Vec3 { Vec3::new(e.x as f32, 3.0, e.y as f32) }

    #[test]
    fn far_from_the_origin_the_water_stays_where_it_is_as_the_eye_flies() {
        for far in [0.0, 5.0e3, 2.0e4, 5.0e4, 9.0e5] {
            let mut flow = Flow::default();
            let (mut e, wind) = (DVec2::new(far, -far * 0.6), vec2(4.0, 3.0));
            let first = flow.step(eye(e), 100.0, 0.0, wind);
            let spot = e + DVec2::new(31.0, -12.0);
            let was: Vec<DVec2> = (0..6).map(|n| uv(&first, n, DVec2::new(e.x as f32 as f64, e.y as f32 as f64), spot)).collect();
            // A minute at the seaplane's best, with no time passing on the water: every layer must still have the spot where it had it.
            let mut last = first;
            for _ in 0..3600 { e += DVec2::new(75.0, 20.0) / 60.0; last = flow.step(eye(e), 100.0, 0.0, wind); }
            let seen = DVec2::new(e.x as f32 as f64, e.y as f32 as f64);
            for n in 0..6 {
                // A thousandth of the finest tile is under a millimetre: f32 could not say where the eye is to that, out there.
                assert!(apart(uv(&last, n, seen, spot), was[n]) < 2e-3, "layer {n} at {far}: {:?} was {:?}", uv(&last, n, seen, spot), was[n]);
            }
            assert!(last.lay.iter().all(|l| l.is_finite() && (0.0..=1.0).contains(&l.z) && (0.0..=1.0).contains(&l.w)));
            assert!(last.eyew.x >= 0.0 && last.eyew.x <= WRAP as f32 && last.phase.to_array().iter().all(|p| (0.0..=6.2832).contains(p)));
        }
    }
    #[test]
    fn a_veering_wind_does_not_send_the_water_racing() {
        // Six kilometres out, the wind coming round as fast as the weather ever turns it, for a minute.
        let (e, mut flow, mut yaw) = (DVec2::new(5200.0, -3100.0), Flow::default(), 0.3f32);
        let mut was = flow.step(eye(e), 0.0, 0.0, Vec2::from_angle(yaw) * 8.0);
        let dt = 1.0 / 60.0;
        for k in 0..3600 {
            yaw += 0.05 * dt as f32;
            let now = flow.step(eye(e), k as f64 * dt, dt, Vec2::from_angle(yaw) * 8.0);
            for n in 0..5 {
                // Under the eye, and a cable off: how far the pattern went this frame, in metres a second.
                for spot in [e, e + DVec2::new(180.0, 0.0)] {
                    let speed = apart(uv(&now, n, e, spot), uv(&was, n, e, spot)) * LAYERS[n].1[0] / dt;
                    assert!(speed < 2.4, "layer {n} goes at {speed} m/s");
                }
            }
            was = now;
        }
        // And it did come round some, the right way.
        assert!(flow.turn > 0.3 && flow.turn < 0.3 + 60.0 * SLEW + 1e-6);
        // The old way, for the record: turned about the origin, the same veer carries the pattern at over 70 m/s here.
        assert!(0.012 * e.length() > 70.0);
    }
    #[test]
    fn the_swell_from_the_eye_is_the_swell() {
        // The shader's sum, phase at the eye plus k times the way from it, against the plain sum in f64.
        for (e, t) in [(DVec2::new(12.0, -7.0), 3.0), (DVec2::new(51234.5, -30321.25), 86_400.0 * 3.0), (DVec2::new(-9.0e5, 4.0e5), 1.0e6)] {
            let f = Flow::default().step(eye(e), t, 0.0, Vec2::X);
            let e = DVec2::new(e.x as f32 as f64, e.y as f32 as f64);
            for rel in [DVec2::ZERO, DVec2::new(40.0, 13.0), DVec2::new(-700.0, 250.0)] {
                for (n, (dir, len, speed)) in TRAINS.into_iter().enumerate() {
                    let (dir, k) = (Vec2::from(dir).normalize(), (std::f32::consts::TAU / len) as f64);
                    let kv = DVec2::new(dir.x as f64, dir.y as f64) * k;
                    let (here, plain) = ((kv.dot(rel) + f.phase[n] as f64).sin(), (kv.dot(e + rel) - speed as f64 * t).sin());
                    assert!((here - plain).abs() < 2e-5, "train {n}: {here} is not {plain}");
                }
            }
        }
    }
    #[test]
    fn nothing_on_the_water_goes_faster_than_water_does() {
        assert!(LAYERS.iter().all(|l| l.2 <= 2.0));
        assert!(LACE.iter().all(|l| (l.0 * l.1).abs() < 0.5));
        // The gusts go with the wind, at a walk.
        assert!(96.0 * DRIFTS[1] < 3.0 && 310.0 * DRIFTS[0] < 2.0);
        for (_, len, _) in MORE { let speed = (9.81 * len / TAU).sqrt(); assert!(speed < 16.0); }
    }
    #[test]
    fn whatever_it_is_given_it_gives_numbers() {
        let mut flow = Flow::default();
        for (p, t, dt, w) in [(Vec3::NAN, f64::NAN, f64::NAN, Vec2::NAN), (Vec3::splat(f32::INFINITY), 1e30, -1.0, Vec2::ZERO), (Vec3::splat(3.0e7), 5.0, 9.0, Vec2::splat(f32::MAX)), (Vec3::ZERO, 0.0, 0.016, Vec2::X)] {
            let f = flow.step(p, t, dt, w);
            let all = [&f.more[..], &f.lay[..], &[f.phase, f.lace, f.drift, f.eyew]].concat();
            assert!(all.iter().all(|v| v.is_finite()));
        }
    }
}
