//! What walks the land. Each stands on y = 0 facing +x. What has legs is in pieces: the body is `Name::Species`, one leg is
//! `Name::Beast(species, 0)`, hung by its top at the origin and reaching straight down, and `limbs` says where each hangs
//! and how it swings. `Name::Beast(species, 1)` is another shape of the same animal: the heron on the wing, the snake reared.
use super::clay::*;
use fas_core::ids::Species;
use fas_draw::{Mat, Model};
use glam::{Mat4, Vec3, vec3};
use std::f32::consts::{PI, TAU};

const INK: Vec3 = Vec3::new(0.012, 0.012, 0.014);

/// Where the legs of a kind hang, in metres at scale 1 (x ahead, y up, z to its right), fore pair first; how far they
/// swing at a full stride and how far they stand out to the side (radians); and how low it lies when it lies down.
#[derive(Clone, Copy, Debug)]
pub struct Limbs { pub at: [[f32; 3]; 4], pub n: usize, pub swing: f32, pub splay: f32, pub low: f32 }

/// The measure of a walker: its length, how high its hips stand and how wide it is (both as parts of the length), how
/// thick a leg is (metres), how its legs splay and swing, how many, and where along it they hang.
struct Frame { long: f32, stand: f32, wide: f32, thick: f32, splay: f32, swing: f32, n: usize, fore: f32, hind: f32 }
const fn four(long: f32, stand: f32, wide: f32, thick: f32) -> Frame { Frame { long, stand, wide, thick, splay: 0.0, swing: 0.55, n: 4, fore: 0.2, hind: -0.38 } }
fn frame(s: Species) -> Option<Frame> {
    use Species::*;
    Some(match s {
        Goat => four(1.0, 0.56, 0.14, 0.036), Boar => four(1.3, 0.43, 0.15, 0.055), Deer => four(1.25, 0.66, 0.1, 0.028), Monkey => four(0.55, 0.56, 0.12, 0.03),
        Rabbit => four(0.4, 0.24, 0.16, 0.02), Rat => four(0.24, 0.2, 0.15, 0.011), ArcticFox => four(0.62, 0.43, 0.12, 0.028), PolarBear => four(2.2, 0.47, 0.17, 0.13),
        Lizard => Frame { splay: 1.0, swing: 0.7, ..four(0.3, 0.1, 0.09, 0.011) }, Monitor => Frame { splay: 0.85, swing: 0.6, ..four(1.0, 0.16, 0.11, 0.034) },
        Tortoise => Frame { splay: 0.3, swing: 0.3, fore: 0.26, hind: -0.26, ..four(1.0, 0.22, 0.34, 0.085) },
        Penguin => Frame { n: 2, fore: 0.0, swing: 0.45, ..four(0.7, 0.12, 0.14, 0.024) },
        Heron => Frame { n: 2, fore: -0.02, swing: 0.5, ..four(0.95, 0.47, 0.05, 0.011) },
        Chicken => Frame { n: 2, fore: 0.0, swing: 0.6, ..four(0.45, 0.3, 0.1, 0.011) },
        _ => return None,
    })
}
pub fn limbs(s: Species) -> Option<Limbs> {
    let f = frame(s)?; let (y, z) = (f.stand * f.long, f.wide * f.long * if f.splay > 0.0 { 0.8 } else { 0.55 });
    let (a, b) = (f.fore * f.long, f.hind * f.long);
    Some(Limbs { at: [[a, y, z], [a, y, -z], [b, y, z], [b, y, -z]], n: f.n, swing: f.swing, splay: f.splay, low: if f.splay > 0.0 { 0.5 } else { 0.62 } })
}

/// The body of each, and what has no legs to speak of whole.
pub fn make(s: Species) -> Option<Model> {
    use Species::*;
    let f = frame(s);
    let st = f.as_ref().map_or(0.0, |f| f.stand);
    Some(match s {
        // A feral goat: patched brown, black and white, horns swept back, a beard, the tail cocked up.
        Goat => { let patch = |x: f32, e: f32| { let n = noise(vec3(x * 5.0 + 3.0, e * 1.6, 2.0)); if n > 0.6 { rgb(0.75, 0.72, 0.66) } else if n < 0.38 { rgb(0.07, 0.055, 0.045) } else { rgb(0.33, 0.2, 0.11) } };
            quad(&Quad { long: 1.0, stand: st, deep: 0.17, wide: 0.14, sag: 0.12, chest: 1.0, skin: &patch, neck: ([0.28, 0.07], [0.45, 0.3], 0.075, 0.055), head: (0.24, 0.13, 0.09, 0.5), face: &|x, e| if x > 0.8 { rgb(0.1, 0.08, 0.07) } else { patch(x * 0.3 + 0.4, e) }, ear: (0.1, 0.9, rgb(0.3, 0.2, 0.12)), tail: (0.1, 0.03, 0.9, 0.0), tail_ink: &|_| rgb(0.2, 0.13, 0.08), eye: rgb(0.75, 0.6, 0.2),
                more: &|c, hl, hd, hw| { let horn = rgb(0.2, 0.17, 0.13); c.both(|c| c.tube(&[vec3(0.1 * hl, 0.4 * hd, 0.2 * hw), vec3(-0.1 * hl, 1.3 * hd, 0.3 * hw), vec3(-0.6 * hl, 1.9 * hd, 0.5 * hw), vec3(-1.1 * hl, 1.9 * hd, 0.8 * hw)], c.n(5, 4, 3), &|t| 0.2 * hd * (1.0 - 0.8 * t), &|_, _| horn)); if c.q < 2 { c.spike(vec3(0.75 * hl, -0.25 * hd, 0.0), vec3(0.62 * hl, -1.2 * hd, 0.0), 0.16 * hd, 4, rgb(0.5, 0.45, 0.4)); } } }) }
        // A wild boar: a wedge, heaviest at the shoulder, bristled along the spine, with a long snout and two pale tusks.
        Boar => { let hide = |x: f32, e: f32| rgb(0.085, 0.07, 0.06) * (0.7 + 0.7 * noise(vec3(x * 26.0, e * 3.0, 8.0))) * (1.0 + 0.5 * sm(-0.3, -0.9, e));
            quad(&Quad { long: 1.3, stand: st, deep: 0.19, wide: 0.15, sag: 0.05, chest: 1.18, skin: &hide, neck: ([0.26, 0.03], [0.4, -0.02], 0.19, 0.14), head: (0.36, 0.22, 0.15, 0.3), face: &|x, e| if x > 0.9 { rgb(0.3, 0.2, 0.2) } else { hide(x, e) * 0.9 }, ear: (0.09, 0.4, rgb(0.06, 0.05, 0.045)), tail: (0.17, 0.012, -0.9, 0.0), tail_ink: &|_| rgb(0.06, 0.05, 0.045), eye: rgb(0.1, 0.06, 0.04),
                more: &|c, hl, hd, hw| { c.both(|c| c.tube(&[vec3(0.72 * hl, -0.26 * hd, 0.2 * hw), vec3(0.8 * hl, -0.2 * hd, 0.34 * hw), vec3(0.8 * hl, 0.05 * hd, 0.36 * hw)], 4, &|t| 0.07 * hd * (1.0 - 0.8 * t), &|_, _| rgb(0.9, 0.87, 0.75))); } }) }
        // An island deer: russet with a pale belly and a white scut, on thin legs; the stag in antler.
        Deer => { let coat = |x: f32, e: f32| mix(rgb(0.72, 0.64, 0.5), rgb(0.36, 0.2, 0.09), sm(-0.85, -0.3, e)) * (0.9 + 0.2 * noise(vec3(x * 30.0, e * 5.0, 3.0)));
            quad(&Quad { long: 1.25, stand: st, deep: 0.13, wide: 0.1, sag: 0.05, chest: 1.05, skin: &coat, neck: ([0.3, 0.08], [0.5, 0.4], 0.075, 0.045), head: (0.24, 0.115, 0.085, 0.4), face: &|x, e| if x > 0.88 { INK * 2.0 } else { coat(0.0, e * 0.5 + 0.3) }, ear: (0.13, 0.75, rgb(0.4, 0.26, 0.15)), tail: (0.1, 0.035, -0.6, 0.0), tail_ink: &|_| rgb(0.85, 0.83, 0.78), eye: rgb(0.12, 0.07, 0.04),
                more: &|c, hl, hd, hw| { let horn = rgb(0.45, 0.36, 0.24); if c.q < 2 { c.both(|c| { let (a, b, e) = (vec3(0.05 * hl, 0.45 * hd, 0.25 * hw), vec3(-0.3 * hl, 1.9 * hd, 0.9 * hw), vec3(-0.5 * hl, 3.4 * hd, 0.7 * hw)); c.tube(&[a, a.lerp(b, 0.5) + vec3(0.0, 0.0, 0.1 * hw), b, b.lerp(e, 0.6), e], 4, &|t| 0.13 * hd * (1.0 - 0.8 * t), &|_, _| horn); c.spike(a.lerp(b, 0.4), a.lerp(b, 0.4) + vec3(0.5 * hl, 0.8 * hd, 0.1 * hw), 0.09 * hd, 3, horn); c.spike(b, b + vec3(0.4 * hl, 1.0 * hd, 0.3 * hw), 0.08 * hd, 3, horn); }); } } }) }
        // A long-tailed macaque: grey-brown, a pale face in a ruff, the tail longer than the rest of it.
        Monkey => { let fur = |x: f32, e: f32| mix(rgb(0.6, 0.55, 0.47), rgb(0.27, 0.22, 0.16), sm(-0.8, -0.1, e)) * (0.9 + 0.2 * noise(vec3(x * 40.0, e * 6.0, 1.0)));
            quad(&Quad { long: 0.55, stand: st, deep: 0.15, wide: 0.12, sag: 0.0, chest: 1.05, skin: &fur, neck: ([0.27, 0.06], [0.36, 0.22], 0.11, 0.1), head: (0.24, 0.24, 0.22, 0.25), face: &|x, e| if x > 0.45 && e < 0.55 { rgb(0.62, 0.45, 0.38) } else { fur(0.0, 0.6) }, ear: (0.07, 1.0, rgb(0.5, 0.36, 0.3)), tail: (1.05, 0.03, 0.5, 0.0), tail_ink: &|_| rgb(0.24, 0.2, 0.15), eye: rgb(0.3, 0.18, 0.06), more: &|_, _, _, _| {} }) }
        // A skink: bronze, striped pale down each side, its tail bright blue.
        Lizard => quad(&Quad { long: 0.3, stand: st, deep: 0.065, wide: 0.09, sag: 0.0, chest: 0.95, skin: &|_, e| if e > 0.2 && e < 0.65 { rgb(0.8, 0.72, 0.4) } else if e < -0.5 { rgb(0.6, 0.6, 0.5) } else { rgb(0.16, 0.11, 0.05) }, neck: ([0.3, 0.0], [0.4, 0.02], 0.065, 0.06), head: (0.22, 0.1, 0.12, 0.0), face: &|_, e| if e > 0.2 && e < 0.6 { rgb(0.8, 0.72, 0.4) } else { rgb(0.18, 0.13, 0.06) }, ear: (0.0, 0.0, INK), tail: (1.1, 0.055, 0.0, 0.0), tail_ink: &|t| mix(rgb(0.16, 0.11, 0.05), rgb(0.05, 0.4, 0.9), sm(0.05, 0.3, t)), eye: INK, more: &|_, _, _, _| {} }),
        // A water monitor: low, long and dark, banded with yellow spots, the tail a blade.
        Monitor => { let scale = |x: f32, e: f32| { let band = (x * 34.0).sin() > 0.6 && noise(vec3(x * 80.0, e * 14.0, 3.0)) > 0.45; if e < -0.6 { rgb(0.5, 0.47, 0.3) } else if band { rgb(0.7, 0.62, 0.25) } else { rgb(0.07, 0.075, 0.065) } };
            quad(&Quad { long: 1.0, stand: st, deep: 0.085, wide: 0.11, sag: 0.1, chest: 0.95, skin: &scale, neck: ([0.3, 0.01], [0.5, 0.07], 0.075, 0.05), head: (0.27, 0.075, 0.085, 0.1), face: &|x, e| scale(x * 0.2, e), ear: (0.0, 0.0, INK), tail: (1.05, 0.075, 0.0, 0.0), tail_ink: &|t| if (t * 16.0).rem_euclid(1.0) < 0.25 { rgb(0.7, 0.62, 0.25) } else { rgb(0.07, 0.075, 0.065) }, eye: rgb(0.6, 0.45, 0.15),
                more: &|c, hl, hd, _| if c.q == 0 { c.both(|c| c.spike(vec3(hl, -0.1 * hd, 0.0), vec3(hl * 1.3, -0.2 * hd, 0.06 * hl), 0.05 * hd, 3, rgb(0.25, 0.1, 0.3))); } }) }
        Rabbit => { let fur = |x: f32, e: f32| mix(rgb(0.8, 0.78, 0.72), rgb(0.42, 0.35, 0.26), sm(-0.8, -0.25, e)) * (0.88 + 0.24 * noise(vec3(x * 50.0, e * 7.0, 5.0)));
            quad(&Quad { long: 0.4, stand: st, deep: 0.2, wide: 0.16, sag: 0.0, chest: 0.85, skin: &fur, neck: ([0.24, 0.08], [0.34, 0.22], 0.12, 0.11), head: (0.26, 0.2, 0.17, 0.25), face: &|x, e| if x > 0.92 { rgb(0.5, 0.3, 0.3) } else { fur(0.0, e * 0.5 + 0.4) }, ear: (0.3, 0.12, rgb(0.42, 0.33, 0.27)), tail: (0.0, 0.0, 0.0, 0.0), tail_ink: &|_| Vec3::ONE, eye: INK,
                more: &|_, _, _, _| {} }) }
        // A ship rat: dark, sharp-faced, round-eared, with a bare tail as long as itself.
        Rat => quad(&Quad { long: 0.24, stand: st, deep: 0.17, wide: 0.15, sag: 0.0, chest: 0.9, skin: &|x, e| mix(rgb(0.4, 0.37, 0.33), rgb(0.1, 0.085, 0.075), sm(-0.9, -0.3, e)) * (0.85 + 0.3 * noise(vec3(x * 60.0, e * 7.0, 5.0))), neck: ([0.28, 0.0], [0.36, 0.02], 0.13, 0.11), head: (0.34, 0.18, 0.15, 0.1), face: &|x, _| if x > 0.92 { rgb(0.7, 0.45, 0.45) } else { rgb(0.11, 0.095, 0.085) }, ear: (0.1, 0.5, rgb(0.5, 0.36, 0.34)), tail: (1.1, 0.022, -0.3, 0.0), tail_ink: &|_| rgb(0.55, 0.4, 0.38), eye: INK, more: &|_, _, _, _| {} }),
        // An arctic fox in its winter coat: white, short in the ear and the muzzle, with a brush as big as its body.
        ArcticFox => { let white = |x: f32, e: f32| rgb(0.9, 0.9, 0.88) * (0.86 + 0.14 * noise(vec3(x * 30.0, e * 5.0, 2.0))) * (0.85 + 0.15 * sm(-0.9, 0.2, e));
            quad(&Quad { long: 0.62, stand: st, deep: 0.15, wide: 0.12, sag: 0.0, chest: 1.0, skin: &white, neck: ([0.27, 0.06], [0.42, 0.2], 0.11, 0.085), head: (0.25, 0.16, 0.15, 0.25), face: &|x, e| if x > 0.93 { INK } else { white(x, e) }, ear: (0.08, 0.3, rgb(0.8, 0.8, 0.78)), tail: (0.62, 0.1, -0.35, 1.0), tail_ink: &|_| rgb(0.88, 0.88, 0.86), eye: rgb(0.5, 0.35, 0.1), more: &|_, _, _, _| {} }) }
        // A polar bear: cream-white, long in the neck and small in the head for a bear, heavy behind.
        PolarBear => { let coat = |x: f32, e: f32| rgb(0.9, 0.87, 0.76) * (0.85 + 0.15 * noise(vec3(x * 22.0, e * 4.0, 2.0))) * (0.82 + 0.18 * sm(-0.9, 0.3, e));
            quad(&Quad { long: 2.2, stand: st, deep: 0.2, wide: 0.17, sag: 0.08, chest: 0.92, skin: &coat, neck: ([0.26, 0.03], [0.5, 0.1], 0.16, 0.11), head: (0.26, 0.15, 0.13, 0.3), face: &|x, e| if x > 0.92 { INK } else { coat(x, e) }, ear: (0.04, 0.6, rgb(0.75, 0.72, 0.62)), tail: (0.06, 0.03, -0.8, 0.0), tail_ink: &|_| rgb(0.85, 0.82, 0.72), eye: INK, more: &|_, _, _, _| {} }) }
        Tortoise => tortoise(),
        Snake => snake(false),
        Penguin => penguin(),
        Walrus => walrus(),
        Heron => heron(),
        Chicken => chicken(),
        _ => return None,
    })
}
/// A piece of a walker: 0 one of its legs, 1 its other shape.
pub fn piece(s: Species, k: u8) -> Option<Model> {
    use Species::*;
    if k == 1 { return match s { Heron => Some(super::air::heron_flying()), Snake => Some(snake(true)), _ => None }; }
    let f = frame(s)?; let len = f.stand * f.long / f.splay.cos();
    let (ink, foot, kind) = match s {
        Goat => (rgb(0.1, 0.08, 0.06), INK, 0), Boar => (rgb(0.05, 0.042, 0.038), INK, 0), Deer => (rgb(0.3, 0.18, 0.09), INK, 0), Monkey => (rgb(0.27, 0.22, 0.16), rgb(0.3, 0.2, 0.17), 1),
        Rabbit => (rgb(0.45, 0.38, 0.29), rgb(0.7, 0.66, 0.58), 1), Rat => (rgb(0.5, 0.36, 0.34), rgb(0.6, 0.45, 0.42), 1), ArcticFox => (rgb(0.85, 0.85, 0.83), rgb(0.8, 0.8, 0.78), 1), PolarBear => (rgb(0.84, 0.81, 0.7), rgb(0.78, 0.75, 0.65), 1),
        Lizard => (rgb(0.18, 0.13, 0.06), rgb(0.3, 0.24, 0.12), 2), Monitor => (rgb(0.07, 0.075, 0.065), rgb(0.2, 0.2, 0.15), 2), Tortoise => (rgb(0.16, 0.15, 0.13), rgb(0.1, 0.1, 0.09), 1),
        Penguin => (rgb(0.75, 0.55, 0.5), rgb(0.8, 0.55, 0.5), 3), Heron => (rgb(0.55, 0.55, 0.25), rgb(0.55, 0.55, 0.25), 2), _ => (rgb(0.7, 0.6, 0.2), rgb(0.7, 0.6, 0.2), 2),
    };
    Some(leg(len, f.thick, ink, foot, kind))
}

/// One leg, hung from the origin: a haunch tapering to the foot, on a hoof (0), a paw (1), spread toes (2) or a web (3).
fn leg(len: f32, thick: f32, ink: Vec3, foot: Vec3, kind: u8) -> Model {
    levels(len, |c| {
        c.mat = Mat::Matte; let r = thick / len; let bend = if kind == 2 { 0.0 } else { 1.0 };
        c.tube(&[vec3(0.0, 0.06, 0.0), vec3(0.012 * bend, -0.25, 0.0), vec3(0.03 * bend, -0.5, 0.0), vec3(-0.025 * bend, -0.78, 0.0), vec3(0.0, -0.96, 0.0)], c.n(6, 4, 3), &|t| r * (1.5 - 0.95 * sm(0.0, 0.6, t) + if kind == 1 { 0.25 * sm(0.75, 1.0, t) } else { 0.0 }), &|t, _| if t > 0.88 { foot } else { ink });
        match kind {
            0 => c.blob(vec3(0.3 * r, -0.965, 0.0), vec3(r * 1.0, 0.035, r * 0.8), 3, 5, &|_| foot),
            1 => c.blob(vec3(0.5 * r, -0.96, 0.0), vec3(r * 1.5, (r * 0.6).clamp(0.02, 0.04), r * 1.1), 3, 6, &|_| foot),
            2 => for a in [-0.7f32, 0.0, 0.7, PI] { let l = (if a > 2.0 { 1.2 } else { 2.4 } * r.max(0.03)).min(0.3); c.spike(vec3(0.0, -0.97, 0.0), vec3(a.cos() * l, -0.995, a.sin() * l), r * 0.8, 3, foot); },
            _ => c.blob(vec3(1.6 * r, -0.97, 0.0), vec3(r * 3.2, 0.028, r * 2.2), 3, 6, &|_| foot),
        }
    })
}

/// A four-legged body without its legs: trunk, neck, head, ears and tail. Heights are above the hips, lengths in body lengths.
struct Quad<'a> {
    long: f32, stand: f32, deep: f32, wide: f32, sag: f32, chest: f32, skin: Two<'a>,
    /// Where the neck leaves the shoulders and where it meets the skull (x, height above the hips), and its thickness at each.
    neck: ([f32; 2], [f32; 2], f32, f32),
    /// The head's length, depth and width, and how far its nose hangs (radians).
    head: (f32, f32, f32, f32),
    /// By how far along the head (0 to 1) and height.
    face: Two<'a>,
    /// Their length, how far out to the side they point (0 straight up), and colour.
    ear: (f32, f32, Vec3),
    /// Its length, thickness, lift (radians; 0 straight back) and how bushy (0 or 1).
    tail: (f32, f32, f32, f32), tail_ink: &'a dyn Fn(f32) -> Vec3, eye: Vec3,
    /// Horns and the like, in the head's own frame: given its length, depth and width.
    more: &'a dyn Fn(&mut Clay, f32, f32, f32),
}
fn quad(k: &Quad) -> Model {
    levels(k.long, |c| {
        c.mat = Mat::Matte;
        let (d, w, st, ch) = (k.deep, k.wide, k.stand, k.chest);
        let s = Shape::new(&[[-0.5, 0.5 * d, -0.45 * d, 0.4 * w], [-0.43, 0.95 * d, -0.8 * d, 0.85 * w], [-0.27, d, -d, w], [-0.03, 0.94 * d, -(1.0 + k.sag) * d, 1.04 * w], [0.17, d * ch, -1.05 * d * ch, 0.95 * w * ch], [0.28, 0.85 * d * ch, -0.8 * d * ch, 0.66 * w], [0.34, 0.4 * d, -0.4 * d, 0.3 * w]]);
        let xs = match c.q { 0 => even(-0.49, 0.335, 10), 1 => vec![-0.45, -0.27, -0.03, 0.17, 0.3], _ => vec![-0.4, -0.05, 0.25] };
        let n = c.n(8, 4, 2);
        c.within(Mat4::from_translation(vec3(0.0, st, 0.0)), |c| c.hull(&s, &xs, &[], &[n], (-0.505, 0.345), k.skin));
        // The neck, out of the shoulders.
        let (a, b) = (vec3(k.neck.0[0], st + k.neck.0[1], 0.0), vec3(k.neck.1[0], st + k.neck.1[1], 0.0));
        let root = vec3(0.14, st + 0.15 * d, 0.0);
        c.tube(&[root, a, a.lerp(b, 0.5), b, b + (b - a).normalize_or(Vec3::X) * 0.02], c.n(8, 5, 4), &|t| k.neck.2 + (k.neck.3 - k.neck.2) * sm(0.2, 0.9, t), &|t, r| (k.skin)(0.2 + 0.1 * t, (r * TAU).cos() * 0.8));
        let (hl, hd, hw, droop) = k.head;
        let hs = Shape::new(&[[-0.12 * hl, 0.25 * hd, -0.25 * hd, 0.25 * hw], [0.05 * hl, 0.5 * hd, -0.46 * hd, 0.5 * hw], [0.3 * hl, 0.5 * hd, -0.44 * hd, 0.5 * hw], [0.55 * hl, 0.34 * hd, -0.36 * hd, 0.36 * hw], [0.85 * hl, 0.22 * hd, -0.3 * hd, 0.26 * hw], [0.97 * hl, 0.14 * hd, -0.22 * hd, 0.2 * hw], [hl, 0.04 * hd, -0.1 * hd, 0.08 * hw]]);
        c.within(Mat4::from_translation(b) * Mat4::from_rotation_z(-droop), |c| {
            let xs: Vec<f32> = match c.q { 0 => vec![-0.1, 0.05, 0.18, 0.3, 0.42, 0.55, 0.7, 0.85, 0.95], 1 => vec![0.0, 0.3, 0.6, 0.9], _ => vec![0.1, 0.6] }.iter().map(|x| x * hl).collect();
            let n = c.n(8, 4, 2);
            c.hull(&hs, &xs, &[], &[n], (-0.13 * hl, hl * 1.005), &|x, e| (k.face)(x / hl, e));
            c.eyes(&hs, 0.36 * hl, 0.45, 0.075 * hd, 6, k.eye);
            let (el, out, ink) = k.ear;
            if el > 0.0 && c.q < 2 { c.both(|c| c.spike(vec3(0.06 * hl, 0.4 * hd, 0.3 * hw), vec3(0.06 * hl - 0.25 * el, 0.4 * hd + el * (1.0 - 0.7 * out), 0.3 * hw + el * out), el * 0.26, 4, ink)); }
            (k.more)(c, hl, hd, hw);
        });
        // The tail.
        let (tl, tr, lift, bush) = k.tail;
        if tl > 0.0 { let r0 = vec3(-0.47, st + 0.3 * d, 0.0); let dir = vec3(-lift.cos(), lift.sin(), 0.0); let n = c.n(7, 4, 2);
            let low = -(r0.y - tr * 0.6) / tl; let p: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / n as f32; r0 + dir * tl * t + Vec3::Y * tl * (-0.3 * t * t).max(low - dir.y * t) }).collect();
            c.tube(&p, c.n(6, 4, 3), &|t| tr * if bush > 0.5 { 0.45 + 0.75 * (t * PI).sin() } else { 1.0 - 0.75 * t }, &|t, _| (k.tail_ink)(t)); }
        else if k.ear.0 > 0.2 { c.blob(vec3(-0.5, st + 0.3 * d, 0.0), Vec3::splat(0.09), 4, 6, &|_| rgb(0.92, 0.92, 0.9)); }
    })
}

/// A giant tortoise: a high dome of plates over a pale under-shell, a long wrinkled neck, and no hurry in it.
fn tortoise() -> Model {
    let (shell, skin) = (rgb(0.17, 0.15, 0.12), rgb(0.2, 0.19, 0.16));
    levels(1.0, |c| {
        c.mat = Mat::Matte;
        c.blob(vec3(0.0, 0.38, 0.0), vec3(0.5, 0.28, 0.4), c.n(8, 5, 3), c.n(14, 8, 6), &|d| if d.y < -0.25 { rgb(0.42, 0.38, 0.28) } else { let cell = ((d.x * 2.6).round() + (d.z * 2.6).round() * 3.0 + (d.y * 2.2).round() * 7.0) as i32; shell * (0.75 + 0.6 * hash(cell)) });
        c.tube(&[vec3(0.36, 0.3, 0.0), vec3(0.5, 0.33, 0.0), vec3(0.6, 0.42, 0.0), vec3(0.66, 0.47, 0.0)], c.n(7, 5, 4), &|t| 0.075 - 0.02 * t, &|_, _| skin);
        c.blob(vec3(0.7, 0.48, 0.0), vec3(0.085, 0.058, 0.06), c.n(5, 3, 2), c.n(8, 5, 4), &|d| if d.x > 0.85 { skin * 0.5 } else { skin * 1.15 });
        if c.q < 2 { c.both(|c| c.blob(vec3(0.73, 0.5, 0.048), Vec3::splat(0.012), 3, 5, &|_| INK)); c.spike(vec3(-0.46, 0.3, 0.0), vec3(-0.6, 0.2, 0.0), 0.035, 4, skin); }
    })
}

/// A pit viper: thick for its length, a broad arrow of a head, zigzagged down the back. Slithering, or reared out of its coils.
fn snake(reared: bool) -> Model {
    let (green, dark, pale) = (rgb(0.2, 0.3, 0.08), rgb(0.05, 0.06, 0.02), rgb(0.7, 0.68, 0.4));
    let coat = |x: f32, e: f32| if e < -0.3 { pale } else if ((x * 40.0).sin() * 0.5 + e * 0.5) > 0.3 { dark } else { green };
    levels(1.2, |c| {
        c.mat = Mat::Sheen;
        let head = |c: &mut Clay, at: Vec3, dir: Vec3| { let side = Vec3::Z; let up = dir.cross(side).normalize_or(Vec3::Y) * -1.0;
            c.within(Mat4::from_cols(dir.extend(0.0), up.extend(0.0), side.extend(0.0), at.extend(1.0)), |c| {
                c.blob(vec3(0.03, 0.0, 0.0), vec3(0.045, 0.016, 0.03), c.n(4, 3, 2), c.n(8, 5, 4), &|d| if d.y < -0.3 { pale } else { green * 0.8 });
                if c.q < 2 { c.both(|c| c.blob(vec3(0.045, 0.008, 0.017), Vec3::splat(0.0055), 3, 5, &|_| rgb(0.9, 0.6, 0.1))); c.both(|c| c.spike(vec3(0.07, -0.004, 0.0), vec3(0.11, -0.008, 0.012), 0.002, 3, rgb(0.6, 0.05, 0.1))); }
            }); };
        if reared {
            // Two coils on the ground, and the neck risen from the middle of them in an S.
            let n = c.n(40, 18, 8); let p: Vec<Vec3> = (0..=n).map(|k| { let t = k as f32 / n as f32; if t < 0.72 { let a = t / 0.72 * TAU * 2.2; let r = 0.13 - 0.07 * t / 0.72; vec3(a.cos() * r, 0.018 + 0.03 * t, a.sin() * r) } else { let u = (t - 0.72) / 0.28; let a = 2.2 * TAU; vec3(a.cos() * 0.06 + 0.08 * (u * PI).sin() * (1.0 - u) + 0.1 * u * u, 0.04 + 0.26 * u, a.sin() * 0.06 * (1.0 - u)) } }).collect();
            c.tube(&p, c.n(7, 5, 3), &|t| 0.006 + 0.014 * sm(0.0, 0.25, t) - 0.005 * sm(0.8, 1.0, t), &|t, r| coat(t * 0.9, (r * TAU).cos()));
            let e = p[p.len() - 1]; head(c, e, vec3(0.92, -0.38, 0.0).normalize());
        } else {
            let s = Shape::new(&[[-0.5, 0.005, 0.001, 0.002], [-0.3, 0.022, 0.002, 0.011], [0.0, 0.036, 0.002, 0.019], [0.3, 0.036, 0.002, 0.019], [0.42, 0.028, 0.002, 0.013], [0.455, 0.026, 0.004, 0.012]]);
            let from = c.m.verts.len(); let n = c.n(40, 14, 6);
            c.hull(&s, &even(-0.49, 0.45, n), &[], &[c.n(4, 2, 2)], (-0.5, 0.46), &coat);
            head(c, vec3(0.45, 0.014, 0.0), Vec3::X);
            c.snake(from, &|x| 0.06 * ((x - 0.5) * 10.0).sin() * sm(0.52, 0.2, x));
        }
    })
}

/// An Adelie penguin, upright: black back and head, white front, a white ring round the eye, flippers held a little out.
fn penguin() -> Model {
    let (black, white) = (rgb(0.02, 0.022, 0.03), rgb(0.92, 0.92, 0.9));
    // Along its height: the shape's top is its back.
    let s = Shape::new(&[[0.06, 0.08, -0.08, 0.1], [0.14, 0.16, -0.15, 0.18], [0.34, 0.19, -0.18, 0.21], [0.56, 0.15, -0.16, 0.18], [0.72, 0.1, -0.11, 0.115], [0.82, 0.105, -0.1, 0.1], [0.93, 0.085, -0.09, 0.085], [1.0, 0.02, -0.03, 0.03]]);
    levels(0.7, |c| {
        let xs = match c.q { 0 => vec![0.08, 0.14, 0.24, 0.34, 0.45, 0.56, 0.65, 0.72, 0.78, 0.84, 0.9, 0.95, 0.985], 1 => vec![0.1, 0.3, 0.55, 0.72, 0.85, 0.96], _ => vec![0.15, 0.5, 0.85] };
        let n = c.n(8, 4, 2);
        c.within(Mat4::from_rotation_z(PI * 0.5), |c| { c.hull(&s, &xs, &[], &[n], (0.055, 1.003), &|x, e| if x > 0.76 || e > 0.15 { black } else { white }); c.eyes(&s, 0.9, -0.25, 0.012, 6, white); });
        c.spike(vec3(0.07, 0.885, 0.0), vec3(0.19, 0.86, 0.0), 0.032, c.n(6, 4, 3), rgb(0.12, 0.06, 0.05));
        c.flipper(vec3(0.0, 0.66, 0.15), 0.1, 1.2, &[[0.05, 0.0], [0.045, 0.18], [0.01, 0.36], [-0.03, 0.37], [-0.05, 0.2], [-0.05, 0.0]], Foil::new(c.n(3, 2, 1), c.n(2, 1, 1), 0.02), &|_, v, top| if top || v < 0.2 { black } else { white });
        if c.q < 2 { c.spike(vec3(-0.12, 0.14, 0.0), vec3(-0.26, 0.04, 0.0), 0.06, 4, black); }
    })
}

/// A walrus, hauled out: a ton of creased cinnamon hide lying on its front, the small head up, two tusks and a moustache.
fn walrus() -> Model {
    let (hide, tusk) = (rgb(0.4, 0.24, 0.15), rgb(0.92, 0.88, 0.75));
    let s = Shape::new(&[[-0.5, 0.03, 0.0, 0.05], [-0.43, 0.08, 0.0, 0.095], [-0.26, 0.2, 0.0, 0.175], [-0.02, 0.27, 0.0, 0.205], [0.18, 0.3, 0.015, 0.195], [0.31, 0.33, 0.09, 0.155], [0.4, 0.345, 0.16, 0.12], [0.455, 0.335, 0.175, 0.105], [0.49, 0.3, 0.19, 0.085], [0.5, 0.27, 0.215, 0.05]]);
    levels(3.0, |c| {
        c.mat = Mat::Matte;
        let xs = match c.q { 0 => { let mut v = even(-0.48, 0.31, 12); v.extend([0.36, 0.4, 0.43, 0.46, 0.485]); v } 1 => vec![-0.45, -0.26, -0.02, 0.18, 0.33, 0.45], _ => vec![-0.4, -0.05, 0.3, 0.45] };
        c.hull(&s, &xs, &[], &[c.n(8, 4, 2)], (-0.505, 0.503), &|x, e| hide * (0.72 + 0.5 * noise(vec3(x * 34.0, e * 3.0, 4.0))) * (1.0 + 0.25 * sm(0.3, 0.45, x)));
        // The tusks, and the pad of bristles they come out of.
        c.both(|c| c.tube(&[vec3(0.475, 0.215, 0.038), vec3(0.485, 0.12, 0.045), vec3(0.47, 0.03, 0.05)], c.n(5, 4, 3), &|t| 0.014 * (1.0 - 0.7 * t), &|_, _| tusk));
        if c.q < 2 {
            c.both(|c| c.blob(vec3(0.492, 0.235, 0.036), vec3(0.03, 0.03, 0.04), 4, 6, &|_| rgb(0.55, 0.4, 0.3)));
            if c.q == 0 { for i in 0..10 { c.both(|c| { let p = vec3(0.505, 0.22 + 0.006 * (i % 5) as f32, 0.02 + 0.012 * (i / 5) as f32); c.spike(p, p + vec3(0.02, -0.03, 0.012), 0.002, 3, tusk); }); } }
        }
        let f = Foil::new(c.n(3, 2, 1), c.n(2, 1, 1), 0.03);
        c.flipper(vec3(0.2, 0.05, 0.16), 0.4, 0.12, &[[0.05, 0.0], [0.06, 0.08], [0.03, 0.17], [-0.03, 0.18], [-0.06, 0.1], [-0.05, 0.0]], f, &|_, _, _| hide * 0.6);
        c.flipper(vec3(-0.45, 0.03, 0.03), 1.2, 0.05, &[[0.04, 0.0], [0.04, 0.08], [0.0, 0.16], [-0.05, 0.15], [-0.05, 0.05], [-0.04, 0.0]], f, &|_, _, _| hide * 0.6);
        c.eyes(&s, 0.46, 0.55, 0.006, 6, INK);
    })
}

/// A reef heron, standing: slate all over, neck in an S, a dagger of a bill, a plume off the back of the head.
fn heron() -> Model {
    let slate = rgb(0.2, 0.24, 0.3);
    let s = Shape::new(&[[-0.27, 0.01, -0.012, 0.01], [-0.17, 0.05, -0.04, 0.04], [-0.02, 0.085, -0.08, 0.07], [0.1, 0.075, -0.07, 0.06], [0.18, 0.035, -0.04, 0.03]]);
    levels(0.95, |c| {
        c.mat = Mat::Matte;
        let xs = match c.q { 0 => vec![-0.25, -0.17, -0.1, -0.02, 0.05, 0.1, 0.15], 1 => vec![-0.2, -0.02, 0.12], _ => vec![-0.1, 0.08] };
        let n = c.n(7, 4, 2);
        c.within(Mat4::from_translation(vec3(-0.02, 0.53, 0.0)) * Mat4::from_rotation_z(0.45), |c| c.hull(&s, &xs, &[], &[n], (-0.28, 0.185), &|x, e| slate * (0.85 + 0.3 * sm(0.3, -0.6, e)) * if x < -0.1 { 0.7 } else { 1.0 }));
        c.tube(&[vec3(0.1, 0.6, 0.0), vec3(0.2, 0.68, 0.0), vec3(0.2, 0.78, 0.0), vec3(0.13, 0.86, 0.0), vec3(0.15, 0.95, 0.0)], c.n(6, 4, 3), &|t| 0.03 - 0.012 * t, &|_, _| slate * 1.1);
        c.blob(vec3(0.19, 0.965, 0.0), vec3(0.055, 0.03, 0.028), c.n(4, 3, 2), c.n(7, 5, 4), &|_| slate * 1.15);
        c.spike(vec3(0.225, 0.965, 0.0), vec3(0.4, 0.945, 0.0), 0.016, c.n(5, 4, 3), rgb(0.8, 0.7, 0.2));
        if c.q < 2 { c.spike(vec3(0.15, 0.975, 0.0), vec3(0.03, 0.93, 0.0), 0.008, 3, slate * 0.6); c.both(|c| c.blob(vec3(0.215, 0.972, 0.024), Vec3::splat(0.007), 3, 5, &|_| rgb(0.9, 0.8, 0.2))); }
    })
}

/// A junglefowl cock: a red comb and wattles, a gold cape over a dark body, and a tail of long green-black sickles.
fn chicken() -> Model {
    let (dark, gold, red) = (rgb(0.03, 0.05, 0.04), rgb(0.8, 0.42, 0.06), rgb(0.75, 0.04, 0.03));
    let s = Shape::new(&[[-0.3, 0.04, -0.02, 0.03], [-0.2, 0.12, -0.09, 0.1], [0.0, 0.16, -0.15, 0.14], [0.17, 0.13, -0.13, 0.11], [0.27, 0.05, -0.06, 0.05]]);
    levels(0.45, |c| {
        c.mat = Mat::Matte;
        let xs = match c.q { 0 => vec![-0.28, -0.2, -0.1, 0.0, 0.09, 0.17, 0.23], 1 => vec![-0.22, 0.0, 0.2], _ => vec![-0.1, 0.12] };
        let n = c.n(8, 4, 2);
        c.within(Mat4::from_translation(vec3(0.0, 0.42, 0.0)) * Mat4::from_rotation_z(0.25), |c| c.hull(&s, &xs, &[], &[n], (-0.31, 0.275), &|x, e| if e > 0.1 && x > -0.2 { mix(gold, rgb(0.5, 0.1, 0.03), sm(0.1, -0.2, x)) } else { dark }));
        c.tube(&[vec3(0.16, 0.5, 0.0), vec3(0.25, 0.62, 0.0), vec3(0.3, 0.74, 0.0), vec3(0.31, 0.8, 0.0)], c.n(7, 4, 3), &|t| 0.085 - 0.04 * t, &|_, _| gold);
        c.blob(vec3(0.33, 0.83, 0.0), vec3(0.06, 0.055, 0.05), c.n(4, 3, 2), c.n(7, 5, 4), &|d| if d.x > 0.2 && d.y < 0.3 { red } else { gold });
        c.spike(vec3(0.37, 0.83, 0.0), vec3(0.45, 0.81, 0.0), 0.022, 4, rgb(0.8, 0.7, 0.3));
        // The comb, toothed, and the wattles under the bill.
        c.upright(vec3(0.33, 0.87, 0.0), &[[0.06, 0.0], [0.05, 0.05], [0.03, 0.035], [0.015, 0.07], [-0.005, 0.04], [-0.025, 0.065], [-0.04, 0.03], [-0.06, 0.04], [-0.06, 0.0]], Foil::new(c.n(4, 2, 1), 1, 0.012), &|_, _| red);
        if c.q < 2 { c.both(|c| c.blob(vec3(0.37, 0.765, 0.014), vec3(0.018, 0.035, 0.008), 3, 5, &|_| red)); c.both(|c| c.blob(vec3(0.36, 0.845, 0.045), Vec3::splat(0.009), 3, 5, &|_| INK)); }
        // The tail: sickles arching up and over.
        let f = Foil::new(c.n(6, 3, 1), c.n(2, 1, 1), 0.02);
        for (lean, tall) in [(0.0f32, 1.0f32), (0.25, 0.8), (-0.25, 0.8)] { if lean != 0.0 && c.q == 2 { continue; } c.within(Mat4::from_translation(vec3(-0.22, 0.44, 0.0)) * Mat4::from_rotation_x(lean), |c| c.fin(&[[0.08, 0.0], [0.03, 0.22 * tall], [-0.1, 0.4 * tall], [-0.28, 0.42 * tall], [-0.42, 0.26 * tall], [-0.46, 0.12 * tall], [-0.36, 0.22 * tall], [-0.24, 0.27 * tall], [-0.12, 0.2 * tall], [-0.06, 0.0]], f, &|u, _| mix(dark, rgb(0.03, 0.2, 0.12), u))); }
    })
}
