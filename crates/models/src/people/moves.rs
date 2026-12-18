//! The player's own figure: the same pieces as anybody's, held by what the body is really doing rather than by one pose.
//! Everything here is a blend, so nothing jumps as one thing turns into another: standing into a walk, a walk into a run or a
//! sidestep, the ground into the air and back, upright onto hands and feet, the top of the water to under it.
use super::*;

/// What is in the hands, and so what the arms do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Grip {
    #[default] Empty, /// Carried in the right fist, and swung with it.
    Strike, /// A spear: both hands, pushed home.
    Thrust, /// A shovel: both hands, down into the ground and up.
    Dig, /// A pick: both hands, over the head and down.
    Hew, /// A net: swept across.
    Sweep, /// A drill or a hose: held in to the hip with both hands, shaking as it works.
    Bore, /// A light held high.
    Torch, /// A lamp held out.
    Lamp, /// A glass, raised to the eye by `raised`.
    Glass, /// A horn, raised to the mouth as it is blown.
    Horn, /// A bow in the left hand, the string drawn by `draw`.
    Bow, /// A crossbow at the shoulder.
    Crossbow,
}
/// What the whole body is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum What { #[default] Foot, Swim, /// Pulled along by a fin.
    Tow, /// In a low seat, hands on the stick.
    Sit, /// Standing at a wheel.
    Helm, Lie }
/// All a figure needs to be told. Speeds in metres a second, angles in radians, the rest 0 to 1 unless said.
#[derive(Clone, Copy, Debug, Default)]
pub struct Doing {
    pub what: What,
    /// Seconds, for breath and what never stops; and the stride (a foot down at 0 and at PI; in the water a stroke a turn).
    pub t: f32, pub stride: f32,
    /// Over the ground: ahead, to the right, and upward (once the feet are down again, as it was coming down).
    pub along: f32, pub across: f32, pub rise: f32,
    /// Seconds off the ground, running quickly out once back on it; 1 as the feet leave it and as they come down, running out.
    pub air: f32, pub spring: f32, pub land: f32,
    pub crouch: f32,
    /// On hands and feet on a face that leans `slope` up from level; and through a haul onto a ledge.
    pub climb: f32, pub slope: f32, pub haul: f32,
    /// Under the water rather than on it; and where the eyes look, up from level.
    pub under: f32, pub pitch: f32,
    pub grip: Grip, pub swing: f32, pub draw: f32, pub raised: f32,
    /// Struck, running out.
    pub hurt: f32,
    /// The wheel or the stick, -1 hard to port to 1.
    pub steer: f32,
}
/// A figure, and where its hands are against its feet (turned as the body is: a tool is drawn there).
pub struct Figure { pub parts: Vec<(u8, Mat4, Vec3)>, pub right: Mat4, pub left: Mat4 }

fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
fn step01(a: f32, b: f32, x: f32) -> f32 { ease((x - a) / (b - a)) }
/// Part way from one hold to another. The root is the first's.
fn mix(a: &Hold, b: &Hold, t: f32) -> Hold {
    let t = t.clamp(0.0, 1.0);
    let v = |x: Vec3, y: Vec3| x.lerp(y, t);
    Hold {
        root: a.root, hips: v(a.hips, b.hips), yaw: mixf(a.yaw, b.yaw, t), lean: mixf(a.lean, b.lean, t), twist: mixf(a.twist, b.twist, t), nod: mixf(a.nod, b.nod, t), look: mixf(a.look, b.look, t), breath: mixf(a.breath, b.breath, t), tilt: mixf(a.tilt, b.tilt, t),
        hands: [v(a.hands[0], b.hands[0]), v(a.hands[1], b.hands[1])], feet: [(v(a.feet[0].0, b.feet[0].0), mixf(a.feet[0].1, b.feet[0].1, t)), (v(a.feet[1].0, b.feet[1].0), mixf(a.feet[1].1, b.feet[1].1, t))],
        elbow: v(a.elbow, b.elbow), knee: v(a.knee, b.knee),
    }
}
/// A foot at `p` of its stride, the ground going `half` either way under it for `down` of the turn, lifted `lift` on the way back: how far ahead, how high, the toe.
fn pace(p: f32, half: f32, down: f32, lift: f32) -> (f32, f32, f32, f32) {
    let p = p.rem_euclid(1.0);
    if p < down {
        let q = p / down;
        let (off, heel) = (ease((q - 0.62) / 0.38), 1.0 - ease(q / 0.16));
        (half - 2.0 * half * q, 0.09 + 0.085 * off + 0.012 * heel, 0.24 * heel - 0.6 * off, 0.0)
    } else {
        let q = (p - down) / (1.0 - down);
        (-half + 2.0 * half * ease(q), 0.175 - 0.073 * q + lift * (q * PI).sin(), -0.6 * (1.0 - ease(q * 1.6)) + 0.24 * ease(q * 2.0 - 1.0), (q * PI).sin())
    }
}
/// Going over the ground at `v`, whichever way: one stride, turned to the way gone, so the foot that is down goes back as fast as the body goes on.
fn going(d: &Doing, wide: f32, v: f32, calm: &Hold) -> Hold {
    let (dx, dz) = (d.along / v, d.across / v);
    let (fore, back, side) = (dx.max(0.0), (-dx).max(0.0), dz.abs());
    let run = step01(4.3, 6.4, v) * fore;
    let quick = step01(0.8, 3.8, v);
    // The body counts 2 * (0.5 + 0.2 v) metres to a turn of the stride.
    let turn = 2.0 * (0.5 + 0.2 * v.min(8.0));
    let down = mixf(mixf(mixf(0.6, 0.42, quick), 0.34, run), 0.3, side * quick);
    let half = (turn * down * 0.5).min(mixf(0.56, 0.4, side));
    let (f, c) = (d.stride, d.stride.cos());
    let mut h = mix(calm, calm, 0.0);
    h.hips = vec3(0.0, 0.893 - 0.035 * run - 0.03 * side * quick - 0.02 * back - (0.02 + 0.022 * run) * (f * 2.0).cos(), 0.018 * (f - 0.6).sin() * (1.0 - side));
    (h.yaw, h.twist) = (0.11 * c * dx - 0.3 * dz, -0.24 * c * dx * (1.0 + 0.4 * run) + 0.24 * dz);
    (h.lean, h.tilt, h.look, h.nod, h.breath) = (0.055 * fore + 0.13 * run - 0.06 * back + 0.02 * side, 0.07 * dz * quick, 0.0, -0.03, 0.0);
    h.knee = vec3(1.0, 0.0, 0.16 + 0.2 * side);
    for k in 0..2 {
        let s = SIDE[k];
        let (a, y, toe, swing) = pace(f / TAU + 0.5 * k as f32, half, down, 0.055 + 0.17 * run + 0.05 * side);
        // Sideways the foot that comes across goes in front of the other, and the next behind it.
        let cross = swing * side * if (dz > 0.0) == (k == 1) { 0.13 } else { -0.09 };
        h.feet[k] = (vec3(a * dx + cross, y, a * dz + (0.075 + 0.03 * side) * s), toe * (fore - 0.5 * back) - 0.15 * swing * side);
        let g = -c * s * dx;
        let at = calm.hips.with_y(h.hips.y) + vec3(0.0, SHOULDER, wide * s);
        h.hands[k] = at + swung(0.04 + (0.44 + 0.3 * run) * g, 0.34 + 1.0 * run + 0.2 * g, (0.045 - 0.03 * g.max(0.0) + 0.09 * side + 0.03 * run) * s);
    }
    h
}
/// Off the ground: thrown straight at the leap, gathered at the top, reaching down again; long in the air, it flails.
fn aloft(d: &Doing, wide: f32, calm: &Hold) -> Hold {
    let mut h = mix(calm, calm, 0.0);
    let up = step01(-1.0, 2.5, d.rise);
    let tuck = 1.0 - step01(1.8, 4.8, d.rise);
    let coming = step01(1.0, 5.5, -d.rise);
    let long = step01(0.8, 1.4, d.air);
    let thrown = step01(0.25, 0.8, d.spring);
    h.hips = vec3(0.0, 0.93, 0.0);
    (h.lean, h.nod, h.look, h.yaw, h.twist, h.breath) = (0.14 * up - 0.05 * (1.0 - up) + 0.1 * tuck, -0.12 * up + 0.2 * (1.0 - up), 0.0, 0.0, 0.0, 0.0);
    h.knee = vec3(1.0, 0.1, 0.3);
    for k in 0..2 {
        let s = SIDE[k]; let w = d.t * 8.5 + PI * k as f32;
        let lead = if k == 0 { 1.0 } else { -1.0 };
        let straight = (vec3(-0.05 + 0.04 * lead, 0.06, 0.1 * s), -0.75);
        let gathered = (vec3(0.1 + 0.1 * lead, 0.36 - 0.05 * lead, 0.13 * s), -0.35);
        let reaching = (vec3(0.07 + 0.07 * lead, 0.14, 0.13 * s), -0.1);
        let fall = (gathered.0.lerp(reaching.0, coming), mixf(gathered.1, reaching.1, coming));
        let mid = (straight.0.lerp(fall.0, tuck), mixf(straight.1, fall.1, tuck));
        h.feet[k] = (straight.0.lerp(mid.0, 1.0 - thrown) + vec3(0.2 * w.sin(), 0.06 * w.cos(), 0.0) * long, mixf(straight.1, mid.1, 1.0 - thrown));
        let at = h.hips + vec3(0.0, SHOULDER, wide * s);
        let high = at + vec3(0.2, 0.4, 0.13 * s);
        let wide_out = at + vec3(0.16, 0.06 + 0.1 * tuck, 0.4 * s);
        h.hands[k] = high.lerp(wide_out, 1.0 - up) + vec3(0.17 * (w * 1.1).cos(), 0.2 * (w * 1.1).sin(), 0.0) * long;
    }
    h.elbow = vec3(-0.4, -0.3, 0.9);
    h
}
/// On hands and feet, as on level ground: `figure` leans the whole of it back onto the face.
fn crawl(d: &Doing) -> Hold {
    let (f, c) = (d.stride, d.stride.cos());
    let limb = |a: f32| (0.15 * a.cos(), 0.1 * (-a.sin()).max(0.0));
    let mut h = hold(Pose::Stand, 0.0, 0.19);
    (h.hips, h.lean, h.yaw, h.twist, h.tilt, h.nod, h.look, h.breath) = (vec3(0.3, 0.36 + 0.012 * (f * 2.0).cos(), 0.0), 1.5, 0.07 * c, -0.13 * c, 0.0, d.slope.clamp(0.0, 1.7) - 0.85, 0.0, 0.0);
    for k in 0..2 {
        let s = SIDE[k];
        // A hand goes with the other side's foot.
        let (a, b) = (limb(f + PI * k as f32), limb(f + PI * (1 - k) as f32));
        h.hands[k] = vec3(0.93 + a.0, 0.05 + a.1, 0.2 * s);
        h.feet[k] = (vec3(-0.33 + b.0, 0.1 + b.1, 0.16 * s), -0.55);
    }
    (h.elbow, h.knee) = (vec3(-0.5, 0.5, 1.0), vec3(1.0, -0.5, 0.45));
    h
}
/// What the hands do with what they hold, over whatever the rest of the body is doing. Gives which are fists.
fn arms(d: &Doing, wide: f32, h: &mut Hold) -> [bool; 2] {
    let s = d.swing.clamp(0.0, 1.0); let beat = (s * PI).sin();
    let at = |k: usize| h.hips + vec3(0.0, SHOULDER, wide * SIDE[k]);
    let carried = at(0) + vec3(0.24, -0.3, 0.07) + vec3(0.0, 0.012 * (d.stride * 2.0).sin(), 0.0);
    let face = h.hips + vec3(0.13, 0.69, 0.0);
    match d.grip {
        Grip::Empty => {
            // A hand put out for something.
            if s > 0.01 { h.hands[0] = h.hands[0].lerp(at(0) + vec3(0.44, -0.08, -0.04), beat.max(s * 0.6)); }
            return [false, false];
        }
        Grip::Strike => {
            h.hands[0] = carried + vec3(0.26 * beat - 0.08 * s, 0.34 * s * s + 0.08 * beat, -0.2 * beat);
            (h.twist, h.lean) = (h.twist - 0.3 * s + 0.45 * beat, h.lean + 0.1 * beat);
        }
        Grip::Thrust => {
            h.hands[0] = at(0) + vec3(0.1 + 0.36 * beat - 0.12 * s, -0.2, 0.02);
            h.hands[1] = at(1) + vec3(0.36 + 0.2 * beat, -0.26, 0.2);
            (h.twist, h.lean) = (h.twist - 0.35 + 0.4 * beat, h.lean + 0.16 * beat); h.elbow = vec3(-0.7, -0.5, 0.6);
            return [true, true];
        }
        Grip::Dig => {
            h.hands[0] = at(0) + vec3(0.14 + 0.12 * s, -0.22 - 0.2 * s, -0.04);
            h.hands[1] = at(1) + vec3(0.4 + 0.06 * s, -0.42 - 0.3 * s, 0.14);
            h.hips += vec3(-0.04 * s, -0.1 * s, 0.0); (h.lean, h.nod) = (h.lean + 0.12 + 0.36 * s, h.nod + 0.2 * s); h.elbow = vec3(-0.7, -0.5, 0.6);
            return [true, true];
        }
        Grip::Hew => {
            let low = [vec3(0.44, -0.42, -0.02), vec3(0.5, -0.36, 0.12)]; let high = [vec3(0.02, 0.44, 0.0), vec3(0.08, 0.42, 0.1)];
            for k in 0..2 { h.hands[k] = at(k) + low[k].lerp(high[k], s); }
            h.hips.y -= 0.06 * (1.0 - s); (h.lean, h.nod) = (h.lean + 0.3 - 0.4 * s, h.nod + 0.15 - 0.3 * s); h.elbow = vec3(-0.5, -0.4, 0.8);
            return [true, true];
        }
        Grip::Sweep => { h.hands[0] = carried + vec3(0.2 * beat, 0.14 * beat, 0.16 - 0.5 * beat * s - 0.16 * (1.0 - s)); h.twist += 0.4 * beat; }
        Grip::Bore => {
            let shake = if s > 0.05 { vec3((d.t * 71.0).sin(), (d.t * 83.0).sin(), 0.0) * 0.006 } else { Vec3::ZERO };
            h.hands[0] = at(0) + vec3(0.2 + 0.06 * s, -0.36, 0.0) + shake;
            h.hands[1] = at(1) + vec3(0.42 + 0.06 * s, -0.34, 0.16) + shake;
            h.lean += 0.08 + 0.1 * s;
            return [true, true];
        }
        Grip::Torch => h.hands[0] = at(0) + vec3(0.25 + 0.2 * beat, 0.1 - 0.2 * beat, 0.1 - 0.12 * beat),
        Grip::Lamp => h.hands[0] = at(0) + vec3(0.32, -0.2 + 0.1 * beat, 0.08),
        Grip::Glass => h.hands[0] = carried.lerp(face + vec3(0.1, 0.07, 0.06), ease(d.raised)),
        Grip::Horn => h.hands[0] = carried.lerp(face + vec3(0.1, -0.03, 0.03), ease(s * 3.0)),
        Grip::Bow => {
            // Side on to the mark, the bow arm out, the string back to the cheek.
            let draw = d.draw.clamp(0.0, 1.0).max(beat * 0.5);
            h.hands[1] = at(1) + vec3(0.5, -0.02, 0.1);
            h.hands[0] = at(0) + vec3(0.42 - 0.4 * draw, 0.0, -0.1 - 0.05 * draw);
            (h.twist, h.elbow) = (h.twist - 0.25 - 0.3 * draw, vec3(-0.6, 0.3, 1.0));
            return [true, true];
        }
        Grip::Crossbow => {
            h.hands[0] = at(0) + vec3(0.22, -0.09, -0.06) - Vec3::X * 0.05 * beat;
            h.hands[1] = at(1) + vec3(0.46, -0.12, 0.17) - Vec3::X * 0.05 * beat;
            h.twist -= 0.15;
            return [true, true];
        }
    }
    [true, false]
}
/// In the water. Gives the hold and the root that lays it down.
fn afloat(d: &Doing, wide: f32, size: f32) -> (Hold, Mat4) {
    let v = (d.along * d.along + d.across * d.across + d.rise * d.rise).sqrt();
    let under = ease(d.under);
    let slow = 1.0 - step01(0.25, 1.0, v);
    let tow = d.what == What::Tow;
    let tread = if tow { 0.0 } else { (1.0 - under) * slow };
    let f = d.stride;
    let crawl = hold(Pose::Swim, f, wide);
    let mut h = mix(&crawl, &crawl, 0.0);
    if tow { for k in 0..2 { h.hands[k] = h.hips + vec3(0.1, SHOULDER + 0.46, 0.09 * SIDE[k]); } }
    if tread > 0.0 {
        // Upright, sculling with the hands and pedalling.
        let mut t = mix(&crawl, &crawl, 0.0); let w = d.t * 3.2;
        (t.lean, t.nod, t.twist, t.yaw) = (0.06, -0.08, 0.0, 0.0);
        for k in 0..2 { let s = SIDE[k]; let a = w + PI * k as f32; t.hands[k] = t.hips + vec3(0.24 + 0.07 * (w * 1.3).sin(), SHOULDER - 0.1, (0.4 + 0.09 * (w * 1.3).cos()) * s); t.feet[k] = (vec3(0.1 + 0.12 * a.sin(), 0.24 + 0.09 * a.cos(), 0.15 * s), -0.6); }
        (t.elbow, t.knee) = (vec3(-0.5, -0.4, 0.8), vec3(1.0, 0.2, 0.5));
        h = mix(&h, &t, tread);
    }
    if under > 0.0 && !tow {
        // Under it: both arms out ahead and swept back together, the legs drawn up and kicked.
        let mut b = mix(&crawl, &crawl, 0.0); let q = (f / TAU).rem_euclid(1.0);
        let (pull, back, out) = (step01(0.0, 0.42, q), step01(0.42, 0.72, q), step01(0.72, 1.0, q));
        let ahead = vec3(0.06, SHOULDER + 0.47, 0.07); let swept = vec3(0.1, SHOULDER - 0.12, 0.46); let tucked = vec3(0.2, SHOULDER + 0.08, 0.1);
        let hand = ahead.lerp(swept, pull).lerp(tucked, back).lerp(ahead, out);
        let drawn = back * (1.0 - out);
        for k in 0..2 { let s = SIDE[k]; b.hands[k] = b.hips + vec3(hand.x, hand.y, hand.z * s); b.feet[k] = (vec3(0.02, 0.1, 0.09 * s).lerp(vec3(0.12, 0.42, 0.3 * s), drawn), -1.0 + 0.5 * drawn); }
        (b.nod, b.lean, b.elbow, b.knee) = (-0.7, -0.03, vec3(-0.3, -0.3, 1.0), vec3(0.6, 0.0, 1.0));
        h = mix(&h, &b, under);
    }
    // Along the top chest down; treading, upright; under, along the look, and idle there half upright.
    let lying = mixf(0.13 - PI * 0.5, -0.1, tread);
    let diving = mixf(d.pitch.clamp(-1.5, 1.5) - PI * 0.5, -0.6, slow * 0.6);
    let a = mixf(lying, if tow { lying } else { diving }, under);
    let head = vec3(0.127, 1.366, 0.0).lerp(vec3(0.0, 1.5, 0.0), tread.max(under));
    let roll = 0.26 * f.sin() * (1.0 - tread) * (1.0 - under);
    h.nod = mixf(h.nod, -0.1, tread);
    (h, Mat4::from_translation(head) * Mat4::from_rotation_z(a) * Mat4::from_rotation_y(roll) * Mat4::from_translation(vec3(0.0, -1.5 * size, 0.0)) * Mat4::from_scale(Vec3::splat(size)))
}
/// On foot, whatever is being done there. Gives the hold, the root, and which hands are shut.
fn afoot(d: &Doing, wide: f32, size: f32) -> (Hold, Mat4, [bool; 2]) {
    let calm = hold(Pose::Stand, d.t * 2.0, wide);
    let v = (d.along * d.along + d.across * d.across).sqrt();
    let mut h = if v > 0.12 { mix(&calm, &going(d, wide, v.max(0.2), &calm), step01(0.12, 0.7, v)) } else { calm };
    // Low, with the knees bent and the back over them.
    let c = ease(d.crouch);
    if c > 0.0 { h.hips += vec3(-0.07, -0.36, 0.0) * c; h.lean += 0.5 * c; h.nod -= 0.1 * c; for k in 0..2 { h.hands[k] += vec3(0.16, -0.2, 0.0) * c; } }
    let up = step01(0.0, 0.24, d.air);
    if up > 0.0 { h = mix(&h, &aloft(d, wide, &h), up); }
    // Coming down, the knees give and the hands go out.
    let x = 1.0 - d.land.clamp(0.0, 1.0);
    let squash = if d.land > 0.0 { step01(0.0, 0.3, x) * (1.0 - step01(0.3, 1.0, x)) } else { 0.0 };
    if squash > 0.0 { h.hips += vec3(-0.05, -0.27, 0.0) * squash; h.lean += 0.34 * squash; h.nod += 0.1 * squash; for k in 0..2 { h.hands[k] = h.hands[k].lerp(h.hips + vec3(0.3, SHOULDER - 0.3, (wide + 0.14) * SIDE[k]), squash * 0.5); } }
    let mut shut = arms(d, wide, &mut h);
    // Where the eyes go the head goes, most of the way.
    h.nod -= d.pitch.clamp(-1.2, 1.2) * 0.5 * (1.0 - d.climb);
    // Struck: back from it, head down, hands in.
    let hit = d.hurt.clamp(0.0, 1.0).powi(2);
    if hit > 0.0 { h.hips.x -= 0.06 * hit; h.lean -= 0.2 * hit; h.nod += 0.3 * hit; h.twist += 0.2 * hit; for k in 0..2 { h.hands[k] = h.hands[k].lerp(h.hips + vec3(0.2, SHOULDER - 0.12, 0.1 * SIDE[k]), 0.6 * hit); } }
    // Hauling up over an edge: the arms first.
    let haul = step01(0.0, 0.2, d.haul) * (1.0 - step01(0.75, 1.0, d.haul));
    if haul > 0.0 { h = mix(&h, &hold(Pose::Climb, d.haul * TAU, wide), haul); shut = [true, true]; }
    let on = ease(d.climb);
    let mut root = Mat4::IDENTITY;
    if on > 0.0 {
        h = mix(&h, &crawl(d), on);
        if on > 0.5 { shut = [false, false]; }
        root = Mat4::from_rotation_z(d.slope.clamp(0.0, 1.7) * on) * Mat4::from_translation(vec3(0.12 * on, 0.0, 0.0));
    }
    (h, Mat4::from_scale(Vec3::splat(size)) * root, shut)
}
/// The player's figure. Facing +x, feet (or in the water the point 1.46 under its face) on the origin.
pub fn figure(look: &Look, d: &Doing) -> Figure {
    let mut d = *d;
    let ok = |x: &mut f32, lo: f32, hi: f32| *x = if x.is_finite() { x.clamp(lo, hi) } else { 0.0 };
    ok(&mut d.t, -1e6, 1e6); ok(&mut d.stride, -1e6, 1e6); ok(&mut d.along, -60.0, 60.0); ok(&mut d.across, -60.0, 60.0); ok(&mut d.rise, -60.0, 60.0); ok(&mut d.air, 0.0, 1e4);
    for x in [&mut d.spring, &mut d.land, &mut d.crouch, &mut d.climb, &mut d.haul, &mut d.under, &mut d.swing, &mut d.draw, &mut d.raised, &mut d.hurt] { ok(x, 0.0, 1.0); }
    ok(&mut d.slope, -3.2, 3.2); ok(&mut d.pitch, -1.6, 1.6); ok(&mut d.steer, -1.0, 1.0);
    let (size, wide) = if look.female { (0.955, 0.164) } else { (1.0, 0.19) };
    let scale = Mat4::from_scale(Vec3::splat(size));
    let (h, root, shut) = match d.what {
        What::Foot => afoot(&d, wide, size),
        What::Swim | What::Tow => { let (h, root) = afloat(&d, wide, size); (h, root, [false, d.what == What::Tow]) }
        What::Sit => {
            // A stick between the knees, or a tiller: both hands go over with it.
            let mut h = hold(Pose::Sit, d.t, wide);
            for k in 0..2 { h.hands[k] += vec3(0.02 * d.steer.abs(), 0.0, 0.11 * d.steer); }
            h.twist -= 0.12 * d.steer; h.look = -0.2 * d.steer;
            (h, scale, [true, true])
        }
        What::Helm => {
            // Hands at three and nine on the wheel, going round with it.
            let mut h = hold(Pose::Helm, 0.0, wide); let a = d.steer * 1.25;
            for k in 0..2 { let s = SIDE[k]; h.hands[k] = vec3(0.35, 1.1 - 0.19 * a.sin() * s, 0.19 * a.cos() * s); }
            (h.twist, h.tilt, h.breath, h.look) = (-0.1 * d.steer, 0.03 * d.steer, (d.t * 1.5).sin(), -0.15 * d.steer);
            (h, scale, [true, true])
        }
        What::Lie => { let h = hold(Pose::Lie, d.t * 0.8, wide); let root = scale * h.root; (h, root, [false, false]) }
    };
    let parts = build(look, &h, root, wide, shut);
    let hand = |open: Part, fist: Part| {
        let m = parts.iter().find(|p| p.0 == open as u8 || p.0 == fist as u8).map_or(root, |p| p.1);
        // The palm, turned as the whole body is and not as the forearm happens to hang.
        Mat4::from_rotation_translation(Quat::from_mat4(&root).normalize(), m.transform_point3(vec3(0.0, -0.07, 0.0)))
    };
    let (right, left) = (hand(Part::HandR, Part::FistR), hand(Part::HandL, Part::FistL));
    Figure { parts, right, left }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flora::sheet::{Shot, paint};
    use fas_draw::MeshData;
    const MAN: Look = Look { female: false, skin: 1, hair: 0, hair_tint: 2, jacket: [242, 184, 26], trousers: 0, beard: false };
    fn lib() -> Library { let mut l = Library::default(); add(&mut l); l }
    fn walk(along: f32, across: f32, stride: f32) -> Doing { Doing { along, across, stride, ..Doing::default() } }
    fn boots(d: &Doing) -> [Vec3; 2] { let f = figure(&MAN, d); let mut b = f.parts.iter().filter(|p| p.0 == Part::Boot as u8).map(|p| p.1.w_axis.truncate()); [b.next().unwrap(), b.next().unwrap()] }
    /// Every way of being asked, and nonsense: always a figure, all of it finite and of its own size.
    #[test]
    fn never_nonsense() {
        let grips = [Grip::Empty, Grip::Strike, Grip::Thrust, Grip::Dig, Grip::Hew, Grip::Sweep, Grip::Bore, Grip::Torch, Grip::Lamp, Grip::Glass, Grip::Horn, Grip::Bow, Grip::Crossbow];
        let mut r = 12345u32; let mut f = |lo: f32, hi: f32| { r = r.wrapping_mul(1664525).wrapping_add(1013904223); lo + (hi - lo) * (r >> 8) as f32 / 16_777_216.0 };
        for n in 0..6000 {
            let what = [What::Foot, What::Swim, What::Tow, What::Sit, What::Helm, What::Lie][n % 6];
            let mut d = Doing { what, t: f(0.0, 4000.0), stride: f(-10.0, 10.0), along: f(-8.0, 8.0), across: f(-8.0, 8.0), rise: f(-40.0, 8.0), air: f(-1.0, 3.0), spring: f(-0.5, 1.5), land: f(-0.5, 1.5), crouch: f(-0.5, 1.5), climb: f(-0.5, 1.5), slope: f(-1.0, 2.0), haul: f(-0.5, 1.5), under: f(-0.5, 1.5), pitch: f(-2.0, 2.0), grip: grips[n % 13], swing: f(-0.5, 1.5), draw: f(-0.5, 1.5), raised: f(-0.5, 1.5), hurt: f(-0.5, 1.5), steer: f(-2.0, 2.0) };
            if n % 97 == 0 { d.along = f32::NAN; d.t = f32::INFINITY; d.slope = f32::NAN; d.rise = f32::NEG_INFINITY; d.swing = f32::NAN; d.steer = f32::NAN; d.stride = f32::NAN; }
            let g = figure(&Look { female: n % 2 == 0, ..MAN }, &d);
            assert!(g.right.is_finite() && g.left.is_finite() && g.parts.len() > 15);
            for (k, m, c) in &g.parts { assert!((*k as usize) < Part::ALL.len() && m.is_finite() && c.is_finite(), "{d:?}"); assert!((m.determinant().abs().cbrt() - if n % 2 == 0 { 0.955 } else { 1.0 }).abs() < 0.05, "{d:?} {}", m.determinant()); }
        }
    }
    /// The foot that is down goes back under the body as fast as the body goes on, whichever way that is: it does not slide.
    #[test]
    fn feet_do_not_slide() {
        for (along, across) in [(1.4, 0.0), (3.8, 0.0), (-3.04, 0.0), (0.0, 2.2), (0.0, -2.2), (2.0, 2.0)] {
            let v = f32::hypot(along, across); let turn = 2.0 * (0.5 + 0.2 * v); let dt = 0.004;
            let (mut n, mut off) = (0, 0.0f32);
            for k in 0..400 {
                let f = k as f32 * TAU / 400.0; let (a, b) = (boots(&walk(along, across, f)), boots(&walk(along, across, f + dt * v / turn * TAU)));
                for j in 0..2 { if a[j].y < 0.1 && b[j].y < 0.1 { let slip = (b[j] - a[j]) / dt + vec3(along, 0.0, across); n += 1; off += vec3(slip.x, 0.0, slip.z).length(); } }
            }
            assert!(n > 60, "{along} {across}: a foot is down for {n}");
            assert!(off / n as f32 / v < 0.22, "{along} {across}: slides {} of its pace", off / n as f32 / v);
        }
    }
    /// Sideways is not the walk ahead: the feet go out to the side and nothing strides forward; backwards the feet go back.
    #[test]
    fn each_way_has_its_own_step() {
        let reach = |along: f32, across: f32| { let (mut x, mut z) = (0.0f32, 0.0f32); for k in 0..40 { let b = boots(&walk(along, across, k as f32 * TAU / 40.0)); x = x.max((b[0].x - b[1].x).abs()); z = z.max((b[0].z - b[1].z).abs()); } (x, z) };
        let (ahead, aside) = (reach(3.8, 0.0), reach(0.0, 3.8));
        assert!(ahead.0 > 0.6 && ahead.1 < 0.3, "{ahead:?}"); assert!(aside.1 > 0.55 && aside.0 < 0.3, "{aside:?}");
        // Going to the right the hips turn that way and the body leans into it; to the left, the other.
        let hips = |across: f32| figure(&MAN, &walk(0.0, across, 1.0)).parts[0].1.x_axis.z; assert!(hips(3.0) > 0.15 && hips(-3.0) < -0.15, "{} {}", hips(3.0), hips(-3.0));
    }
    /// A jump is seen: the feet come up off the ground under the body, the hands go up, and landing the hips drop.
    #[test]
    fn a_jump_shows() {
        let hips = |d: &Doing| figure(&MAN, d).parts[0].1.w_axis.y;
        let stand = Doing::default();
        let top = Doing { air: 0.42, rise: 0.2, ..stand }; let b = boots(&top); assert!(b[0].y > 0.25 && b[1].y > 0.25, "{b:?}");
        let rising = Doing { air: 0.15, rise: 4.0, spring: 0.5, ..stand }; assert!(figure(&MAN, &rising).right.w_axis.y > 1.5);
        let down = Doing { land: 0.7, ..stand }; assert!(hips(&down) < hips(&stand) - 0.18, "{} {}", hips(&down), hips(&stand));
        // And nothing in it jumps: a whole leap, a frame at a time.
        let mut was: Option<Vec<Vec3>> = None; let (mut y, mut v, mut air, mut spring, mut land) = (0.0f32, 5.5f32, 0.0f32, 1.0f32, 0.0f32);
        for k in 0..110 {
            let dt = 1.0 / 60.0; let up = k > 5 && (y > 0.0 || v > 0.0);
            if up { v -= if v > 0.0 { 13.0 } else { 19.0 } * dt; y += v * dt; air += dt; if y <= 0.0 { y = 0.0; v = 0.0; air = air.min(0.24); land = 1.0; } } else if k > 5 { air = (air - dt * 1.5).max(0.0); }
            spring = if k <= 5 { 1.0 } else { (spring - dt / 0.3).max(0.0) }; land = (land - dt / 0.4).max(0.0);
            let now: Vec<Vec3> = figure(&MAN, &Doing { air, rise: if up && y > 0.0 { v } else if k > 5 { -6.0 } else { 0.0 }, spring: if k > 5 { spring } else { 0.0 }, land, t: k as f32 * dt, ..stand }).parts.iter().map(|p| p.1.w_axis.truncate()).collect();
            if let Some(w) = &was { for (a, b) in w.iter().zip(&now) { assert!(a.distance(*b) < 0.15, "at {k}: {}", a.distance(*b)); } }
            was = Some(now);
        }
    }
    /// On a steep face the body lies along it: hands above the feet, the back off the face and not through it.
    #[test]
    fn climbs_on_all_fours() {
        for slope in [1.0f32, 1.25, 1.5] { for k in 0..16 {
            let g = figure(&MAN, &Doing { climb: 1.0, slope, stride: k as f32 * 0.4, ..Doing::default() });
            let n = vec3(-slope.sin(), slope.cos(), 0.0); let up = vec3(slope.cos(), slope.sin(), 0.0);
            let b = g.parts.iter().filter(|p| p.0 == Part::Boot as u8).map(|p| p.1.w_axis.truncate()).fold(Vec3::ZERO, |a, b| a + b * 0.5);
            let (r, l) = (g.right.w_axis.truncate(), g.left.w_axis.truncate());
            assert!((r - b).dot(up) > 0.7 && (l - b).dot(up) > 0.7, "{slope} {k}: hands over feet {} {}", (r - b).dot(up), (l - b).dot(up));
            assert!(r.dot(n).abs() < 0.3 && l.dot(n).abs() < 0.3 && b.dot(n).abs() < 0.3, "{slope} {k}: on the face {} {} {}", r.dot(n), l.dot(n), b.dot(n));
            for (_, m, _) in &g.parts { assert!(m.w_axis.truncate().dot(n) > -0.08, "{slope} {k}: through the face"); }
            let hips = g.parts[0].1.w_axis.truncate(); assert!(hips.dot(n) > 0.2 && hips.dot(n) < 0.7);
        } }
    }
    /// `cargo test -p fas_models people::moves::tests::sheets -- --ignored`
    #[test]
    #[ignore]
    fn sheets() {
        let l = lib();
        let things = |d: &Doing| -> Vec<(MeshData, Mat4, Vec3)> { figure(&MAN, d).parts.into_iter().map(|(n, m, c)| (l.mesh(l.get(Name::Body(n))).unwrap().clone(), m, c)).collect() };
        let shot = |d: &Doing, yaw: f32| Shot { yaw, pitch: 0.1, size: Some((vec3(0.0, 0.95, 0.0), 1.25)), ..Shot::new(things(d)) };
        let s = Doing::default();
        let row = |f: &dyn Fn(f32) -> Doing, yaw: f32| -> Vec<Shot> { (0..8).map(|k| shot(&f(k as f32 / 8.0), yaw)).collect() };
        let mut v = vec![];
        v.extend(row(&|q| Doing { along: 3.8, stride: q * TAU, ..s }, 1.45));
        v.extend(row(&|q| Doing { along: 6.6, stride: q * TAU, ..s }, 1.45));
        v.extend(row(&|q| Doing { along: -3.0, stride: q * TAU, ..s }, 1.45));
        v.extend(row(&|q| Doing { across: 3.8, stride: q * TAU, ..s }, 0.0));
        v.extend(row(&|q| Doing { across: -3.8, stride: q * TAU, ..s }, 0.5));
        v.extend(row(&|q| Doing { along: 2.7, across: 2.7, stride: q * TAU, ..s }, 0.7));
        paint("moves-gaits", &v, 8, 300);
        let mut v = vec![];
        v.extend(row(&|q| { let t = q * 0.9; let rise = 5.5 - 13.0 * t; Doing { air: t, rise: if rise > 0.0 { rise } else { -19.0 * (t - 0.42) }, spring: (1.0 - t / 0.3).max(0.0), ..s } }, 1.2));
        v.extend(row(&|q| Doing { land: 1.0 - q, ..s }, 1.2));
        v.extend(row(&|q| Doing { air: 1.0 + q, rise: -15.0, t: q * 0.8, ..s }, 1.2));
        v.extend(row(&|q| Doing { crouch: (q * 2.0).min(1.0), along: if q > 0.5 { 1.7 } else { 0.0 }, stride: q * TAU * 2.0, ..s }, 1.2));
        v.extend(row(&|q| Doing { climb: (q * 2.5).min(1.0), slope: 1.22, stride: q * TAU, ..s }, 1.45));
        v.extend(row(&|q| Doing { haul: q, ..s }, 1.2));
        paint("moves-air", &v, 8, 300);
        let mut v = vec![];
        for (g, name) in [(Grip::Strike, 0), (Grip::Thrust, 1), (Grip::Dig, 2), (Grip::Hew, 3), (Grip::Sweep, 4), (Grip::Bore, 5), (Grip::Torch, 6), (Grip::Bow, 7)] { let _ = name; v.extend(row(&|q| Doing { grip: g, swing: if matches!(g, Grip::Dig | Grip::Hew) { (q * PI).sin() } else { 1.0 - q }, draw: q, ..s }, 0.9)); }
        paint("moves-tools", &v, 8, 300);
        let mut v = vec![];
        let wet = |d: &Doing, yaw: f32| Shot { yaw, pitch: 0.1, size: Some((vec3(0.0, 1.0, 0.0), 1.5)), ground: false, ..Shot::new(things(d)) };
        for k in 0..8 { v.push(wet(&Doing { what: What::Swim, along: 3.0, stride: k as f32 / 8.0 * TAU, ..s }, 1.45)); }
        for k in 0..8 { v.push(wet(&Doing { what: What::Swim, t: k as f32 * 0.25, ..s }, 1.0)); }
        for k in 0..8 { v.push(wet(&Doing { what: What::Swim, under: 1.0, along: 3.0, rise: -2.0, pitch: -0.6, stride: k as f32 / 8.0 * TAU, ..s }, 1.45)); }
        for k in 0..8 { v.push(shot(&Doing { what: [What::Helm, What::Sit][k / 4], steer: [-1.0, -0.4, 0.4, 1.0][k % 4], ..s }, 2.2)); }
        for k in 0..8 { v.push(shot(&Doing { hurt: 1.0 - k as f32 / 8.0, grip: [Grip::Empty, Grip::Lamp, Grip::Glass, Grip::Horn, Grip::Crossbow, Grip::Empty, Grip::Empty, Grip::Empty][k], raised: 1.0, swing: 0.5, pitch: [0.0, 0.0, 0.0, 0.0, 0.0, 0.9, -0.9, 0.0][k], ..s }, 0.9)); }
        paint("moves-rest", &v, 8, 300);
    }
}
