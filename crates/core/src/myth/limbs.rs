//! The bodies of the legends: arms that reach by inverse kinematics, and long bodies that follow the track their head has made.
use crate::math::{TAU, smoothstep};
use glam::{Mat3, Quat, Vec3, vec3};

/// The turn that lays a piece's +x along `dir` with its +y as near `up` as may be.
pub(super) fn aim(dir: Vec3, up: Vec3) -> Quat {
    let x = dir.try_normalize().unwrap_or(Vec3::X);
    let z = x.cross(up).try_normalize().or_else(|| x.cross(Vec3::X).try_normalize()).unwrap_or(Vec3::Z);
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)).normalize()
}

pub(super) const LINKS: usize = 11;
/// Metres of a link at scale 1 (LIMB_SIZES says the same).
pub(super) const LINK: f32 = 2.9;
/// The last links, which curl past what the arm reaches for.
const CURL: usize = 4;
/// How big link `k` is against the one at the root.
pub(super) fn taper(k: usize) -> f32 { 1.0 - 0.58 * k as f32 / LINKS as f32 }

/// An arm: the curve it is asked to lie along, and its joints, always a link's length apart.
#[derive(Clone, Copy, Debug)]
pub(super) struct Arm { pub joints: [Vec3; LINKS + 1], /// The curve's handles, from the middle of the kraken: eased toward what is asked.
    pub hold: [Vec3; 3], pub curl: f32 }
impl Arm {
    /// Hanging down from its root, which is given from the middle of the kraken.
    pub fn new(root: Vec3) -> Self { Self { joints: std::array::from_fn(|k| root - Vec3::Y * (k as f32 * LINK)), hold: [root - Vec3::Y * 3.0, root - Vec3::Y * 8.0, root - Vec3::Y * 12.0], curl: 0.5 } }
    /// Settles the joints: `root` in the world, `mid` what the handles are measured from.
    pub fn lay(&mut self, root: Vec3, mid: Vec3) {
        let (a, b, c) = (mid + self.hold[0], mid + self.hold[1], mid + self.hold[2]);
        let curve = |t: f32| { let s = 1.0 - t; root * (s * s * s) + a * (3.0 * s * s * t) + b * (3.0 * s * t * t) + c * (t * t * t) };
        let n = LINKS - CURL;
        self.joints[0] = root;
        for k in 0..n { self.joints[k + 1] = step(self.joints[k], curve((k + 1) as f32 / n as f32), LINK * taper(k)); }
        // Reach: back from the hand, then out from the root, so the last is always true to the links.
        for _ in 0..4 {
            self.joints[n] = c;
            for k in (1..n).rev() { self.joints[k] = step(self.joints[k + 1], self.joints[k], LINK * taper(k)); }
            for k in 0..n { self.joints[k + 1] = step(self.joints[k], self.joints[k + 1], LINK * taper(k)); }
        }
        // The rest rolls up in the plane the arm bends in.
        let side = (root - mid).with_y(0.0).try_normalize().unwrap_or(Vec3::X).cross(Vec3::Y);
        let mut d = (self.joints[n] - self.joints[n - 1]).try_normalize().unwrap_or(Vec3::Y);
        for k in n..LINKS { d = Quat::from_axis_angle(side, self.curl) * d; self.joints[k + 1] = self.joints[k] + d * (LINK * taper(k)); }
    }
}
fn step(from: Vec3, to: Vec3, long: f32) -> Vec3 { from + (to - from).try_normalize().unwrap_or(Vec3::Y) * long }

const TRAIL: usize = 192;
/// The track a head has made, a point each metre, newest first.
#[derive(Clone, Debug)]
pub(super) struct Trail { at: Vec<Vec3>, head: usize, tip: Vec3 }
impl Trail {
    /// As if it had come straight in along `yaw`.
    pub fn new(tip: Vec3, yaw: f32) -> Self { let f = crate::math::ahead(yaw); Self { at: (0..TRAIL).map(|k| tip - f * k as f32).collect(), head: 0, tip } }
    pub fn go(&mut self, to: Vec3) {
        self.tip = to;
        for _ in 0..8 {
            let last = self.at[self.head]; let d = to - last; let l = d.length();
            if l < 1.0 { break; }
            self.head = (self.head + TRAIL - 1) % TRAIL; self.at[self.head] = last + d / l;
        }
    }
    /// The point `back` metres behind the tip along the track.
    pub fn point(&self, back: f32) -> Vec3 {
        let first = (self.tip - self.at[self.head]).length();
        if back <= first { return self.tip.lerp(self.at[self.head], if first > 1e-4 { (back / first).max(0.0) } else { 0.0 }); }
        let s = (back - first).min((TRAIL - 2) as f32); let k = s as usize;
        self.at[(self.head + k) % TRAIL].lerp(self.at[(self.head + k + 1) % TRAIL], s - k as f32)
    }
}

/// How the serpent lies: the height of its back's middle `arc` metres behind the head. `out` 0 under to 1 showing, `neck` how high the head is held, `come` how far it has gone.
pub(super) fn coil(arc: f32, come: f32, out: f32, neck: f32) -> f32 {
    let wave = 3.2 * (TAU / 17.4 * (arc + 0.65 * come)).sin() - 1.6 - (1.0 - out) * 6.0;
    let held = neck * out - (1.0 - out) * 6.0;
    wave + (held - wave) * smoothstep(17.0, 2.5, arc)
}

/// Half the island fish's length and breadth at the water, and how high the top of its back stands, metres.
pub const ISLE_LONG: f32 = 50.0;
pub const ISLE_WIDE: f32 = 22.0;
pub const ISLE_HIGH: f32 = 4.6;
/// The island fish's back over the still water at a point of its own frame (x toward its head, z to its right): what a foot stands
/// on, and what its model's back should follow. None off it.
pub fn isle_back(along: f32, aside: f32) -> Option<f32> {
    let r = (along / ISLE_LONG).powi(2) + (aside / ISLE_WIDE).powi(2);
    (r < 1.0).then(|| ISLE_HIGH * (1.0 - r * r).sqrt() - 0.3)
}
pub(super) fn flat(v: Vec3) -> Vec3 { v.with_y(0.0) }
/// A point in the frame of something lying at `mid` and heading `yaw`: how far ahead, and how far to its right.
pub(super) fn to_frame(p: Vec3, mid: Vec3, yaw: f32) -> (f32, f32) { let d = p - mid; let (s, c) = yaw.sin_cos(); (d.x * c + d.z * s, d.z * c - d.x * s) }
pub(super) fn of_frame(along: f32, up: f32, aside: f32, mid: Vec3, yaw: f32) -> Vec3 { let (s, c) = yaw.sin_cos(); mid + vec3(along * c - aside * s, up, along * s + aside * c) }
