//! The bony fish, small and great: one build, told each kind's outline, fins and paint. In body lengths, nose at +0.5.
use super::clay::*;
use fas_core::ids::Species;
use fas_draw::Model;
use glam::{Mat4, Vec3, vec3};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy)]
enum Tail { Fork, Lunate, Round, Square }
type Ink<'a> = &'a dyn Fn(f32, f32) -> Vec3;
/// Where a fin's colour is asked: which fin; then how far along it (front to back) and how far out.
#[derive(Clone, Copy, PartialEq)]
enum Fin { Back, Belly, Tail, Side }
struct Fish<'a> {
    long: f32,
    /// x, top, bottom, half width: tail root first.
    form: &'a [[f32; 4]],
    /// Rings of the finest level, where the pattern has its edges.
    xs: &'a [f32],
    seams: &'a [Line<'a>],
    divs: &'a [usize],
    /// By x and height (-1 belly to 1 back).
    skin: Ink<'a>,
    tail: Tail,
    /// Half the tail's height.
    th: f32,
    /// Front, back, height, and how much taller it is at the front.
    back: &'a [(f32, f32, f32, f32)],
    belly: &'a [(f32, f32, f32, f32)],
    fins: &'a dyn Fn(Fin, f32, f32) -> Vec3,
    /// x, height on the side, length, how far it droops.
    side: (f32, f32, f32, f32),
    pelvic: (f32, f32),
    eye: (f32, f32, f32, Vec3),
    more: &'a dyn Fn(&mut Clay, &Shape),
}
const NO: &dyn Fn(&mut Clay, &Shape) = &|_, _| {};

impl Fish<'_> {
    fn model(&self) -> Model { levels(self.long, |c| self.shape(c)) }
    fn shape(&self, c: &mut Clay) {
        let s = Shape::new(self.form);
        let (a, z) = (self.form[0][0], self.form[self.form.len() - 1][0]);
        let mid = [a + 0.03, a + 0.2, 0.08, 0.34];
        let few = [a + 0.12, 0.2];
        match c.q {
            0 => c.hull(&s, self.xs, self.seams, self.divs, (a, z), self.skin),
            1 if self.seams.len() == 1 => c.hull(&s, &mid, self.seams, &[1, 2], (a, z), self.skin),
            1 => c.hull(&s, &mid, &[], &[3], (a, z), self.skin),
            _ => c.hull(&s, &few, &[], &[2], (a, z), self.skin),
        }
        // The tail, a lobe above and a lobe below.
        let (h, r, w) = (self.th, a + 0.05, s.wide(a + 0.03).max(0.006));
        let y = s.mid(a + 0.02);
        let b = s.top(a + 0.04) - y;
        let o: Vec<[f32; 2]> = match self.tail {
            Tail::Fork => vec![[r, 0.0], [r - 0.02, b], [-0.43, h * 0.72], [-0.5, h], [-0.455, h * 0.4], [-0.41, 0.0]],
            Tail::Lunate => vec![[r, 0.0], [r - 0.02, b], [-0.4, h * 0.5], [-0.45, h * 0.82], [-0.5, h], [-0.455, h * 0.6], [-0.425, h * 0.28], [-0.415, 0.0]],
            Tail::Round => vec![[r, 0.0], [r - 0.02, b], [-0.385, h * 0.8], [-0.43, h], [-0.48, h * 0.7], [-0.5, 0.0]],
            Tail::Square => vec![[r, 0.0], [r - 0.02, b], [-0.42, h * 0.75], [-0.48, h], [-0.492, h * 0.5], [-0.485, 0.0]],
        };
        let f = Foil { sink: 0.0, ..Foil::new(c.n(4, 2, 1), c.n(2, 1, 1), w * 1.1) };
        c.within(Mat4::from_translation(Vec3::Y * y), |c| for k in [1.0, -1.0] { c.within(Mat4::from_scale(vec3(1.0, k, 1.0)), |c| c.fin(&o, f, &|u, v| (self.fins)(Fin::Tail, v, u * k))); });
        for (set, dir, kind) in [(self.back, 1.0, Fin::Back), (self.belly, -1.0, Fin::Belly)] {
            for (i, (x0, x1, h, spike)) in set.iter().enumerate() {
                if c.q > 1 { continue; }
                let n = c.n((((x0 - x1) * 16.0) as usize).clamp(3, 9), 3, 2);
                let up = |t: f32| h * (sm(0.0, 0.12 + 0.2 * (1.0 - spike), t) * (1.0 - spike * 0.6 * sm(0.1, 0.9, t)) * (1.0 - 0.75 * sm(0.75, 1.0, t)));
                c.crest((*x0, *x1), n, dir, &|x| if dir > 0.0 { s.top(x) } else { s.bot(x) }, &up, 0.35, c.n(0.012, 0.0, 0.0), &|t, v| (self.fins)(kind, t + i as f32, v));
            }
        }
        if c.q < 2 {
            let (x, e, l, droop) = self.side;
            let p = s.at(x, e.asin(), 1.0);
            let o = [[0.02, 0.0], [0.0, l * 0.5], [-l * 0.45, l * 0.95], [-l * 0.62, l], [-l * 0.6, l * 0.6], [-0.035, 0.0]];
            let f = Foil { sink: 0.01, ..Foil::new(c.n(2, 1, 1), 1, 0.0) };
            c.both(|c| c.within(Mat4::from_translation(p) * Mat4::from_rotation_y(-0.75) * Mat4::from_rotation_x(FRAC_PI_2 + droop), |c| c.fin(&o, f, &|u, v| (self.fins)(Fin::Side, v, u))));
            let (x, l) = self.pelvic;
            if l > 0.0 && c.q == 0 {
                let p = s.at(x, -1.1, 1.0);
                let o = [[0.015, 0.0], [-l * 0.5, l], [-l * 0.75, l * 0.7], [-0.03, 0.0]];
                c.both(|c| c.within(Mat4::from_translation(p) * Mat4::from_rotation_x(PI - 0.45), |c| c.fin(&o, Foil::new(1, 1, 0.0), &|u, v| (self.fins)(Fin::Belly, v, u))));
            }
        }
        let (x, e, r, iris) = self.eye;
        c.eyes(&s, x, e, r, 6, iris);
        (self.more)(c, &s);
    }
}
const DARK: Vec3 = Vec3::new(0.02, 0.022, 0.03);
const SILVER: Vec3 = Vec3::new(0.72, 0.76, 0.8);
fn speck(x: f32, e: f32, n: f32) -> f32 { noise(vec3(x * n + 31.0, e * n * 0.16 + 7.0, 3.5)) }
/// Back, flank, belly, by height.
fn counter(b: Vec3, f: Vec3, w: Vec3, e: f32) -> Vec3 { mix(mix(w, f, sm(-0.75, -0.25, e)), b, sm(0.1, 0.75, e)) }
/// One of `n` bands to a body length, the first `full` of each.
fn stripe(v: f32, full: f32) -> bool { v.rem_euclid(1.0) < full }

pub fn make(s: Species) -> Option<Model> {
    use Species::*;
    let std_xs = [-0.34, -0.27, -0.16, -0.04, 0.09, 0.21, 0.32, 0.41, 0.47];
    let shoal_xs = [-0.34, -0.2, -0.02, 0.16, 0.32, 0.44];
    Some(match s {
        Sardine | Herring | Silverside | Lanternfish => {
            let lantern = s == Lanternfish;
            let (long, d, back, spots) = match s { Sardine => (0.2, 0.094, rgb(0.03, 0.13, 0.2), true), Herring => (0.3, 0.115, rgb(0.04, 0.1, 0.22), false), Lanternfish => (0.13, 0.11, rgb(0.02, 0.025, 0.05), false), _ => (0.1, 0.075, rgb(0.2, 0.3, 0.22), false) };
            let form = [[-0.37, d * 0.22, -d * 0.22, 0.008], [-0.25, d * 0.5, -d * 0.55, 0.022], [-0.05, d * 0.92, -d * 1.02, 0.04], [0.14, d, -d * 1.12, 0.045], [0.32, d * 0.82, -d * 0.85, 0.04], [0.43, d * 0.45, -d * 0.55, 0.024], [0.5, -d * 0.02, -d * 0.1, 0.004]];
            let skin = |x: f32, e: f32| {
                if x > 0.3 && x < 0.345 && e < 0.5 { return mix(SILVER, back, 0.45); }
                if s == Silverside && e > 0.0 && e < 0.36 { return rgb(0.9, 0.95, 0.97); }
                if e > 0.4 { back * (1.0 + 0.35 * e) } else { mix(rgb(0.9, 0.92, 0.92), mix(SILVER, back, 0.16), sm(-0.8, 0.3, e)) }
            };
            Fish { long, form: &form, xs: &shoal_xs, seams: &[&|_| 0.4], divs: &[2, 1], skin: &skin, tail: Tail::Fork, th: 0.115, back: &[(0.06, -0.07, 0.07, 0.8)], belly: &[(-0.16, -0.3, 0.025, 0.4)], fins: &|_, _, _| mix(SILVER, back, 0.4), side: (0.28, -0.6, 0.09, 0.5), pelvic: (0.0, 0.0), eye: (0.4, 0.15, 0.025, SILVER),
                more: &|c, s| { if spots && c.q == 0 { for k in 0..5 { c.mark(s, 0.26 - k as f32 * 0.085, 0.3, 0.013, 0.013, 0.0, 4, DARK); } }
                    // A lanternfish carries its lights along its belly.
                    if lantern { let n = c.n(7, 4, 3); c.of(fas_draw::Mat::Glow, |c| for k in 0..n { c.mark(s, 0.36 - k as f32 * 0.6 / n as f32, -0.7, 0.02, 0.028, 0.0, 4, rgb(0.35, 0.9, 1.0)); }); } } }.model()
        }
        Anthias => {
            let form = [[-0.34, 0.04, -0.04, 0.014], [-0.2, 0.09, -0.085, 0.04], [0.0, 0.14, -0.13, 0.06], [0.2, 0.145, -0.13, 0.065], [0.36, 0.1, -0.09, 0.05], [0.46, 0.04, -0.045, 0.026], [0.5, 0.0, -0.01, 0.005]];
            let pink = rgb(0.95, 0.2, 0.28);
            Fish { long: 0.11, form: &form, xs: &shoal_xs, seams: &[&|_| -0.1], divs: &[1, 2],
                skin: &|x, e| if x > 0.3 && e < 0.1 && e > -0.3 { rgb(0.75, 0.35, 0.85) } else { counter(rgb(0.95, 0.24, 0.07), rgb(1.0, 0.4, 0.14), rgb(1.0, 0.62, 0.4), e) },
                tail: Tail::Lunate, th: 0.2, back: &[(0.24, -0.28, 0.07, 0.75)], belly: &[(-0.06, -0.27, 0.07, 0.4)], fins: &|_, _, v| mix(rgb(1.0, 0.4, 0.14), pink, v), side: (0.22, -0.3, 0.15, 0.2), pelvic: (0.2, 0.12), eye: (0.385, 0.25, 0.03, rgb(0.6, 0.3, 0.8)),
                more: &|c, s| if c.q == 0 { c.spike(vec3(0.2, s.top(0.2) - 0.01, 0.0), vec3(0.1, s.top(0.2) + 0.15, 0.0), 0.01, 3, pink); } }.model()
        }
        Tang => {
            let form = [[-0.33, 0.04, -0.04, 0.014], [-0.22, 0.12, -0.12, 0.034], [-0.05, 0.215, -0.21, 0.056], [0.12, 0.24, -0.225, 0.064], [0.29, 0.2, -0.17, 0.058], [0.4, 0.12, -0.095, 0.042], [0.47, 0.035, -0.055, 0.02], [0.5, -0.015, -0.03, 0.006]];
            let (blue, ink) = (rgb(0.02, 0.1, 0.8), rgb(0.008, 0.01, 0.04));
            let low = |x: f32| -0.12 * sm(0.1, -0.3, x);
            let high = |x: f32| 0.88 - 0.4 * sm(0.28, 0.42, x);
            Fish { long: 0.26, form: &form, xs: &[-0.32, -0.26, -0.19, -0.1, 0.0, 0.1, 0.2, 0.28, 0.36, 0.43, 0.48], seams: &[&low, &|_| 0.28, &|_| 0.66, &|x| high(x).max(0.7)], divs: &[2, 1, 1, 1, 1],
                skin: &|x, e| { let band = e > low(x) && e < high(x) && x < 0.43; if band { ink } else { blue * (1.0 - 0.2 * e) } },
                tail: Tail::Square, th: 0.17, back: &[(0.3, -0.29, 0.06, 0.2)], belly: &[(0.06, -0.28, 0.055, 0.2)],
                fins: &|f, v, u| match f { Fin::Tail => if u.abs() > 0.72 || v < 0.25 { ink } else { rgb(1.0, 0.7, 0.02) }, Fin::Side => if u > 0.6 { rgb(1.0, 0.72, 0.05) } else { blue }, _ => if u > 0.7 { ink } else { blue } },
                side: (0.2, -0.15, 0.17, 0.25), pelvic: (0.12, 0.07), eye: (0.365, 0.45, 0.026, rgb(0.5, 0.36, 0.2)), more: &|c, s| if c.q < 2 { c.mark(s, 0.05, 0.46, 0.15, 0.04, 0.06, c.n(12, 7, 4), blue * 1.1); } }.model()
        }
        Parrotfish => {
            let form = [[-0.35, 0.055, -0.055, 0.03], [-0.22, 0.095, -0.095, 0.055], [-0.04, 0.145, -0.145, 0.078], [0.14, 0.165, -0.16, 0.086], [0.3, 0.155, -0.14, 0.08], [0.41, 0.115, -0.105, 0.066], [0.47, 0.065, -0.07, 0.044], [0.495, 0.025, -0.04, 0.022], [0.5, 0.0, -0.02, 0.01]];
            let (pink, teal) = (rgb(0.95, 0.28, 0.32), rgb(0.02, 0.5, 0.46));
            Fish { long: 0.5, form: &form, xs: &[-0.34, -0.29, -0.23, -0.16, -0.08, 0.0, 0.08, 0.15, 0.23, 0.3, 0.37, 0.435, 0.475, 0.49], seams: &[], divs: &[6],
                skin: &|x, e| {
                    if x > 0.472 && e < 0.7 { return rgb(0.9, 0.95, 0.86); }
                    if x > 0.37 && e < 0.1 && e > -0.5 { return pink; }
                    if x < -0.23 && x > -0.35 && e.abs() < 0.8 { return rgb(0.95, 0.6, 0.12); }
                    let b = counter(rgb(0.02, 0.32, 0.3), rgb(0.06, 0.55, 0.42), rgb(0.35, 0.78, 0.6), e);
                    b * (0.85 + 0.4 * noise(vec3(x * 40.0, e * 5.0, 1.0)))
                },
                tail: Tail::Lunate, th: 0.17, back: &[(0.26, -0.3, 0.05, 0.1)], belly: &[(-0.02, -0.3, 0.045, 0.1)],
                fins: &|f, v, u| match f { Fin::Tail => if v > 0.75 || u.abs() > 0.85 { pink } else { teal }, Fin::Side => mix(teal, rgb(0.1, 0.3, 0.8), u), _ => if u > 0.6 { pink } else { teal } },
                side: (0.22, -0.1, 0.17, 0.3), pelvic: (0.18, 0.1), eye: (0.385, 0.5, 0.02, rgb(0.95, 0.55, 0.1)), more: &|c, s| if c.q < 2 { c.mark(s, 0.2, 0.25, 0.09, 0.032, 0.0, c.n(10, 6, 4), rgb(0.98, 0.82, 0.2)); } }.model()
        }
        Wrasse => {
            let form = [[-0.35, 0.045, -0.045, 0.02], [-0.2, 0.075, -0.075, 0.04], [0.0, 0.098, -0.095, 0.055], [0.18, 0.102, -0.098, 0.06], [0.33, 0.085, -0.08, 0.053], [0.44, 0.045, -0.05, 0.032], [0.5, -0.005, -0.012, 0.006]];
            let blue = rgb(0.02, 0.08, 0.75);
            Fish { long: 0.15, form: &form, xs: &[-0.34, -0.22, -0.08, 0.03, 0.075, 0.13, 0.175, 0.26, 0.35, 0.44], seams: &[&|_| 0.0], divs: &[2, 2],
                skin: &|x, e| if x > 0.175 { blue * (1.1 - 0.2 * e) } else if x > 0.13 { DARK } else if x > 0.075 { rgb(0.75, 0.88, 0.92) } else if x > 0.03 { DARK } else { counter(rgb(0.03, 0.36, 0.22), rgb(0.1, 0.6, 0.3), rgb(0.35, 0.74, 0.5), e) },
                tail: Tail::Lunate, th: 0.14, back: &[(0.24, -0.3, 0.045, 0.15)], belly: &[(0.0, -0.29, 0.04, 0.15)],
                fins: &|f, v, u| match f { Fin::Tail => if u.abs() > 0.5 { DARK } else { rgb(0.2, 0.6, 0.5) }, Fin::Back => if v < 0.25 { DARK } else { rgb(0.12, 0.5, 0.45) }, _ => rgb(0.2, 0.6, 0.5) },
                side: (0.2, -0.1, 0.12, 0.2), pelvic: (0.18, 0.05), eye: (0.385, 0.35, 0.02, rgb(0.8, 0.3, 0.1)), more: NO }.model()
        }
        CuckooWrasse => {
            let form = [[-0.35, 0.05, -0.05, 0.022], [-0.2, 0.085, -0.085, 0.045], [0.0, 0.112, -0.11, 0.06], [0.17, 0.115, -0.112, 0.064], [0.33, 0.09, -0.085, 0.054], [0.45, 0.038, -0.045, 0.028], [0.5, -0.008, -0.016, 0.006]];
            let (blue, or) = (rgb(0.02, 0.14, 0.9), rgb(0.95, 0.3, 0.04));
            let (a, b) = (|x: f32| 0.1 * (x * 11.0).sin(), |x: f32| 0.1 * (x * 13.0 + 1.0).sin());
            Fish { long: 0.3, form: &form, xs: &[-0.34, -0.25, -0.14, -0.02, 0.04, 0.1, 0.17, 0.24, 0.32, 0.4, 0.46], seams: &[&|x| -0.12 + a(x), &|x| 0.12 + a(x), &|x| 0.42 + b(x), &|x| 0.68 + b(x)], divs: &[2, 1, 1, 1, 1],
                skin: &|x, e| { let low = e > -0.12 + a(x) && e < 0.12 + a(x); let high = e > 0.42 + b(x) && e < 0.68 + b(x); if (x > 0.04 && low) || (x > -0.25 && high) { blue } else { counter(rgb(0.6, 0.14, 0.03), or, rgb(0.98, 0.6, 0.24), e) } },
                tail: Tail::Round, th: 0.1, back: &[(0.26, -0.3, 0.05, 0.0)], belly: &[(0.0, -0.29, 0.045, 0.0)],
                fins: &|f, v, u| match f { Fin::Tail => if v > 0.7 { blue } else { or }, Fin::Back => if u > 0.65 || v < 0.3 { blue } else { or }, _ => if u > 0.65 { blue } else { rgb(0.98, 0.6, 0.2) } },
                side: (0.2, -0.2, 0.12, 0.2), pelvic: (0.17, 0.07), eye: (0.385, 0.4, 0.02, rgb(0.9, 0.4, 0.1)), more: NO }.model()
        }
        Ballan => {
            let form = [[-0.35, 0.065, -0.065, 0.03], [-0.22, 0.11, -0.11, 0.055], [0.0, 0.15, -0.145, 0.08], [0.17, 0.15, -0.145, 0.085], [0.32, 0.11, -0.11, 0.072], [0.43, 0.055, -0.065, 0.045], [0.485, 0.01, -0.035, 0.028], [0.5, -0.005, -0.025, 0.012]];
            let g = rgb(0.16, 0.2, 0.06);
            Fish { long: 0.42, form: &form, xs: &std_xs, seams: &[], divs: &[5], skin: &|_, e| counter(g, rgb(0.28, 0.32, 0.12), rgb(0.55, 0.5, 0.3), e),
                tail: Tail::Round, th: 0.12, back: &[(0.24, -0.1, 0.045, 0.0), (-0.11, -0.3, 0.07, 0.0)], belly: &[(-0.08, -0.29, 0.06, 0.0)], fins: &|_, _, u| mix(rgb(0.3, 0.34, 0.12), rgb(0.5, 0.4, 0.16), u.abs()), side: (0.2, -0.2, 0.14, 0.2), pelvic: (0.17, 0.08), eye: (0.375, 0.5, 0.019, rgb(0.8, 0.5, 0.2)),
                more: &|c, s| if c.q == 0 {
                    c.blob(vec3(0.482, s.mid(0.48), 0.0), vec3(0.024, 0.026, 0.034), 3, 6, &|_| rgb(0.6, 0.45, 0.3));
                    for k in 0..15 { c.mark(s, -0.28 + 0.6 * hash(k * 7 + 1), -0.75 + 1.5 * ((k as f32 * 0.618) % 1.0), 0.013, 0.013, 0.0, 4, rgb(0.72, 0.74, 0.5)); }
                } }.model()
        }
        Chromis => {
            let form = [[-0.34, 0.04, -0.04, 0.015], [-0.22, 0.095, -0.095, 0.035], [-0.04, 0.155, -0.155, 0.056], [0.15, 0.17, -0.165, 0.065], [0.32, 0.125, -0.12, 0.055], [0.43, 0.06, -0.065, 0.035], [0.5, 0.0, -0.01, 0.006]];
            Fish { long: 0.1, form: &form, xs: &std_xs, seams: &[], divs: &[4], skin: &|_, e| counter(rgb(0.01, 0.07, 0.4), rgb(0.06, 0.28, 0.9), rgb(0.35, 0.65, 0.98), e),
                tail: Tail::Fork, th: 0.19, back: &[(0.24, -0.28, 0.065, 0.1)], belly: &[(-0.04, -0.27, 0.06, 0.2)], fins: &|f, _, u| if f == Fin::Tail && u.abs() > 0.55 || f == Fin::Back && u > 0.6 { rgb(0.01, 0.02, 0.12) } else { rgb(0.08, 0.3, 0.85) },
                side: (0.2, -0.1, 0.14, 0.2), pelvic: (0.15, 0.09), eye: (0.375, 0.28, 0.034, rgb(0.3, 0.5, 0.8)), more: NO }.model()
        }
        Sergeant => {
            let form = [[-0.34, 0.05, -0.05, 0.018], [-0.23, 0.12, -0.12, 0.04], [-0.05, 0.2, -0.2, 0.062], [0.13, 0.215, -0.205, 0.07], [0.3, 0.155, -0.15, 0.058], [0.42, 0.07, -0.085, 0.035], [0.5, -0.005, -0.02, 0.006]];
            let bar = |x: f32| [(0.22, 0.29), (0.08, 0.15), (-0.06, 0.01), (-0.19, -0.12), (-0.32, -0.26)].iter().any(|b| x > b.0 && x < b.1);
            Fish { long: 0.17, form: &form, xs: &[-0.32, -0.26, -0.19, -0.12, -0.06, 0.01, 0.08, 0.15, 0.22, 0.29, 0.38, 0.45], seams: &[&|_| -0.7, &|_| 0.45], divs: &[1, 2, 1],
                skin: &|x, e| if bar(x) && e > -0.7 { DARK } else if e > 0.45 { rgb(0.95, 0.75, 0.06) } else { mix(rgb(0.85, 0.9, 0.92), rgb(0.6, 0.78, 0.82), sm(-0.2, 0.5, e)) },
                tail: Tail::Fork, th: 0.17, back: &[(0.24, -0.28, 0.06, 0.1)], belly: &[(-0.05, -0.28, 0.06, 0.2)], fins: &|f, _, u| if f == Fin::Back { mix(rgb(0.8, 0.7, 0.2), rgb(0.2, 0.22, 0.25), u) } else { rgb(0.5, 0.56, 0.58) },
                side: (0.2, -0.1, 0.15, 0.2), pelvic: (0.14, 0.09), eye: (0.37, 0.32, 0.03, rgb(0.7, 0.7, 0.6)), more: NO }.model()
        }
        Clownfish => {
            let form = [[-0.35, 0.07, -0.07, 0.026], [-0.22, 0.12, -0.12, 0.05], [-0.04, 0.17, -0.165, 0.075], [0.15, 0.178, -0.17, 0.085], [0.31, 0.145, -0.14, 0.08], [0.42, 0.09, -0.095, 0.058], [0.48, 0.035, -0.045, 0.03], [0.5, 0.0, -0.015, 0.01]];
            let or = rgb(1.0, 0.24, 0.01);
            let bands = [(-0.31, -0.25), (-0.05, 0.05), (0.22, 0.3)];
            Fish { long: 0.11, form: &form, xs: &[-0.335, -0.31, -0.25, -0.225, -0.14, -0.075, -0.05, 0.05, 0.075, 0.195, 0.22, 0.3, 0.325, 0.41, 0.47], seams: &[], divs: &[4],
                skin: &|x, e| { for (a, b) in bands { if x > a && x < b { return rgb(0.95, 0.95, 0.92); } if x > a - 0.026 && x < b + 0.026 { return DARK; } } or * (1.0 - 0.15 * e) },
                tail: Tail::Round, th: 0.13, back: &[(0.23, 0.01, 0.05, 0.1), (0.0, -0.28, 0.08, 0.0)], belly: &[(-0.03, -0.27, 0.075, 0.0)], fins: &|f, v, u| if u.abs() > 0.72 || (f == Fin::Tail && v > 0.75) { DARK } else { or },
                side: (0.2, -0.2, 0.17, 0.1), pelvic: (0.14, 0.1), eye: (0.385, 0.35, 0.034, rgb(0.8, 0.4, 0.1)), more: NO }.model()
        }
        Butterflyfish => {
            let form = [[-0.34, 0.06, -0.06, 0.014], [-0.27, 0.16, -0.15, 0.028], [-0.12, 0.29, -0.27, 0.05], [0.06, 0.31, -0.285, 0.06], [0.2, 0.25, -0.22, 0.056], [0.32, 0.13, -0.12, 0.043], [0.39, 0.055, -0.065, 0.026], [0.46, 0.005, -0.035, 0.013], [0.5, -0.005, -0.022, 0.006]];
            let y = rgb(0.98, 0.72, 0.06);
            Fish { long: 0.16, form: &form, xs: &[-0.33, -0.26, -0.17, -0.06, 0.05, 0.15, 0.23, 0.265, 0.335, 0.39, 0.45], seams: &[], divs: &[5],
                skin: &|x, e| if x > 0.265 && x < 0.335 { DARK } else if x < -0.26 { y } else { mix(rgb(0.93, 0.93, 0.86), rgb(0.95, 0.83, 0.4), sm(0.2, 0.95, e)) },
                tail: Tail::Square, th: 0.14, back: &[(0.14, -0.31, 0.07, 0.0)], belly: &[(-0.04, -0.31, 0.07, 0.0)], fins: &|f, v, u| if f == Fin::Tail && v > 0.55 && v < 0.78 || f != Fin::Tail && f != Fin::Side && u > 0.75 { DARK } else { y },
                side: (0.15, -0.15, 0.15, 0.2), pelvic: (0.12, 0.12), eye: (0.3, 0.3, 0.027, rgb(0.3, 0.3, 0.28)),
                more: &|c, s| if c.q == 0 { c.mark(s, -0.17, 0.5, 0.055, 0.06, 0.0, 8, rgb(1.0, 1.0, 0.98)); c.mark(s, -0.17, 0.5, 0.038, 0.042, 0.0, 8, DARK); for k in 0..4 { let x = 0.17 - 0.085 * k as f32; c.line(s, &[[x, -0.5], [x - 0.06, 0.1], [x - 0.1, 0.6]], 0.008, 3, rgb(0.55, 0.5, 0.35)); } } }.model()
        }
        Grouper | GiantGrouper => {
            let giant = s == GiantGrouper;
            let form = [[-0.35, 0.065, -0.06, 0.035], [-0.22, 0.11, -0.1, 0.06], [-0.04, 0.15, -0.14, 0.085], [0.14, 0.158, -0.155, 0.1], [0.28, 0.13, -0.145, 0.098], [0.39, 0.075, -0.115, 0.08], [0.46, 0.025, -0.08, 0.055], [0.495, -0.015, -0.055, 0.03], [0.5, -0.03, -0.045, 0.015]];
            let (br, tan) = if giant { (rgb(0.05, 0.055, 0.04), rgb(0.3, 0.31, 0.2)) } else { (rgb(0.14, 0.07, 0.035), rgb(0.56, 0.42, 0.27)) };
            let bars = [(0.2, 0.28), (0.04, 0.12), (-0.11, -0.03), (-0.24, -0.17)];
            let low = |x: f32| 0.2 + 0.6 * (x - 0.28);
            Fish { long: if giant { 2.3 } else { 0.75 }, form: &form, xs: &[-0.34, -0.31, -0.24, -0.17, -0.11, -0.03, 0.04, 0.12, 0.2, 0.28, 0.34, 0.4, 0.45, 0.485], seams: &[&|_| -0.5, &low, &|x| low(x) + 0.3], divs: &[2, 2, 1, 2],
                skin: &|x, e| {
                    if x < -0.24 && x > -0.31 && e > low(x) { return DARK; }
                    if x > 0.28 && e > low(x) && e < low(x) + 0.3 { return br; }
                    let m = 0.85 + 0.3 * speck(x, e, 40.0);
                    if e > -0.5 && bars.iter().any(|b| x > b.0 && x < b.1) { br * m * 1.4 } else { counter(tan * 0.8, tan, rgb(0.8, 0.7, 0.55), e) * m }
                },
                tail: Tail::Round, th: 0.12, back: &[(0.22, -0.06, 0.06, 0.35), (-0.07, -0.29, 0.065, 0.0)], belly: &[(-0.13, -0.27, 0.06, 0.0)],
                fins: &|f, v, u| if f == Fin::Tail && v > 0.8 || u > 0.8 { if giant { rgb(0.7, 0.6, 0.15) } else { rgb(0.65, 0.55, 0.35) } } else if stripe(v * 6.0, 0.5) { br * 1.6 } else { tan * 0.7 },
                side: (0.17, -0.35, 0.16, 0.2), pelvic: (0.16, 0.1), eye: (0.37, 0.62, 0.018, rgb(0.75, 0.45, 0.15)),
                more: &|c, s| if c.q == 0 { c.line(s, &[[0.497, 0.0], [0.45, -0.18], [0.39, -0.35], [0.345, -0.42]], 0.012, 7, rgb(0.06, 0.03, 0.02)); } }.model()
        }
        Snapper => {
            let form = [[-0.35, 0.04, -0.04, 0.016], [-0.22, 0.075, -0.07, 0.036], [-0.02, 0.125, -0.105, 0.06], [0.15, 0.142, -0.112, 0.068], [0.29, 0.115, -0.1, 0.06], [0.41, 0.05, -0.07, 0.04], [0.48, -0.005, -0.04, 0.018], [0.5, -0.022, -0.03, 0.006]];
            let y = rgb(1.0, 0.72, 0.04);
            Fish { long: 0.36, form: &form, xs: &std_xs, seams: &[&|_| -0.15, &|_| 0.22], divs: &[2, 1, 2],
                skin: &|x, e| if e > -0.15 && e < 0.22 { y } else { mix(counter(rgb(0.2, 0.3, 0.5), rgb(0.55, 0.62, 0.72), rgb(0.92, 0.82, 0.8), e), y, if e > 0.2 && speck(x, e, 45.0) > 0.62 { 0.5 } else { 0.0 }) },
                tail: Tail::Fork, th: 0.17, back: &[(0.22, -0.26, 0.06, 0.45)], belly: &[(-0.1, -0.24, 0.05, 0.4)], fins: &|_, _, _| y, side: (0.23, -0.3, 0.16, 0.3), pelvic: (0.17, 0.09), eye: (0.36, 0.45, 0.026, rgb(0.85, 0.6, 0.2)), more: NO }.model()
        }
        Cod => {
            let form = [[-0.36, 0.024, -0.024, 0.015], [-0.25, 0.045, -0.045, 0.028], [-0.05, 0.08, -0.085, 0.055], [0.13, 0.098, -0.112, 0.074], [0.28, 0.088, -0.1, 0.076], [0.4, 0.05, -0.068, 0.06], [0.47, 0.012, -0.042, 0.036], [0.5, -0.008, -0.02, 0.01]];
            let ol = rgb(0.22, 0.18, 0.07);
            let lat = |x: f32| 0.2 + 0.35 * sm(-0.05, 0.2, x);
            Fish { long: 0.95, form: &form, xs: &[-0.35, -0.29, -0.22, -0.15, -0.08, 0.0, 0.07, 0.14, 0.21, 0.28, 0.34, 0.4, 0.45, 0.48], seams: &[&|_| -0.45, &|x| lat(x) - 0.05, &|x| lat(x) + 0.05], divs: &[1, 2, 1, 2],
                skin: &|x, e| {
                    if (e - lat(x)).abs() < 0.05 && x < 0.34 { return rgb(0.86, 0.85, 0.7); }
                    if e < -0.45 { return rgb(0.85, 0.82, 0.7); }
                    mix(mix(rgb(0.5, 0.44, 0.22), ol, sm(-0.3, 0.8, e)), rgb(0.1, 0.07, 0.03), sm(0.5, 0.62, speck(x, e, 34.0)) * 0.75)
                },
                tail: Tail::Square, th: 0.085, back: &[(0.2, 0.06, 0.075, 0.5), (0.03, -0.14, 0.055, 0.5), (-0.17, -0.3, 0.045, 0.4)], belly: &[(0.0, -0.15, 0.045, 0.4), (-0.17, -0.3, 0.04, 0.4)], fins: &|_, _, u| mix(ol * 1.4, rgb(0.5, 0.45, 0.28), u.abs() * 0.6),
                side: (0.2, -0.1, 0.12, 0.3), pelvic: (0.22, 0.07), eye: (0.38, 0.55, 0.02, rgb(0.75, 0.65, 0.35)),
                more: &|c, s| if c.q == 0 { c.spike(vec3(0.42, s.bot(0.42) + 0.004, 0.0), vec3(0.405, s.bot(0.42) - 0.05, 0.0), 0.006, 3, rgb(0.75, 0.7, 0.5)); c.line(s, &[[0.496, -0.1], [0.45, -0.3], [0.41, -0.35]], 0.007, 4, rgb(0.1, 0.07, 0.04)); } }.model()
        }
        Pollock => {
            let form = [[-0.36, 0.022, -0.022, 0.012], [-0.25, 0.045, -0.045, 0.026], [-0.05, 0.08, -0.085, 0.048], [0.13, 0.094, -0.1, 0.06], [0.28, 0.08, -0.084, 0.056], [0.41, 0.036, -0.052, 0.038], [0.48, -0.004, -0.026, 0.018], [0.5, -0.014, -0.022, 0.006]];
            let g = rgb(0.04, 0.075, 0.06);
            Fish { long: 0.7, form: &form, xs: &std_xs, seams: &[&|_| 0.17, &|_| 0.29], divs: &[2, 1, 1],
                skin: &|x, e| if e > 0.17 && e < 0.29 && x < 0.36 { rgb(0.85, 0.88, 0.82) } else if e > 0.29 { g * (1.0 + 0.4 * (1.0 - e)) } else { mix(rgb(0.86, 0.88, 0.87), rgb(0.3, 0.38, 0.34), sm(-0.7, 0.16, e)) },
                tail: Tail::Fork, th: 0.12, back: &[(0.18, 0.06, 0.06, 0.5), (0.03, -0.14, 0.05, 0.5), (-0.17, -0.3, 0.035, 0.4)], belly: &[(0.06, -0.15, 0.045, 0.4), (-0.17, -0.3, 0.035, 0.4)], fins: &|_, _, _| g * 1.6, side: (0.22, -0.05, 0.11, 0.2), pelvic: (0.22, 0.04), eye: (0.38, 0.4, 0.022, rgb(0.7, 0.7, 0.6)), more: NO }.model()
        }
        Lumpsucker => {
            let form = [[-0.34, 0.06, -0.06, 0.03], [-0.25, 0.14, -0.14, 0.07], [-0.08, 0.26, -0.23, 0.15], [0.08, 0.3, -0.25, 0.185], [0.25, 0.23, -0.22, 0.17], [0.39, 0.13, -0.15, 0.12], [0.47, 0.05, -0.085, 0.075], [0.5, 0.0, -0.045, 0.03]];
            let (bk, red) = (rgb(0.14, 0.2, 0.24), rgb(0.85, 0.16, 0.05));
            let line = |x: f32| -0.2 - 0.15 * x;
            Fish { long: 0.38, form: &form, xs: &std_xs, seams: &[&line], divs: &[2, 3], skin: &|x, e| { let m = 0.8 + 0.4 * speck(x, e, 30.0); if e < line(x) { red * m } else { mix(rgb(0.36, 0.38, 0.36), bk, sm(0.0, 0.8, e)) * m } },
                tail: Tail::Round, th: 0.15, back: &[(-0.12, -0.3, 0.09, 0.1)], belly: &[(-0.13, -0.3, 0.08, 0.1)], fins: &|f, _, u| if f == Fin::Side { mix(red, rgb(0.5, 0.3, 0.2), u) } else { rgb(0.34, 0.3, 0.28) },
                side: (0.25, -0.45, 0.16, 0.3), pelvic: (0.0, 0.0), eye: (0.38, 0.45, 0.036, rgb(0.7, 0.5, 0.25)),
                more: &|c, s| {
                    if c.q > 1 { return; }
                    c.crest((0.2, -0.1), c.n(5, 3, 2), 1.0, &|x| s.top(x) - 0.01, &|t| 0.07 * (t * PI).sin().max(0.0).sqrt(), 0.2, 0.06, &|_, _| bk * 1.15);
                    if c.q > 0 { return; }
                    for (e, n) in [(0.72f32, 6), (0.15, 7), (-0.42, 5)] {
                        for k in 0..n { let x = -0.22 + 0.52 * k as f32 / (n - 1) as f32; c.both(|c| { let a = e.asin(); let (p, o) = (s.at(x, a, 1.0), s.out(x, a, 1.0)); c.spike(p - o * 0.006, p + o * 0.024 - Vec3::X * 0.008, 0.02, 4, if e < -0.3 { rgb(0.6, 0.25, 0.15) } else { rgb(0.42, 0.48, 0.48) }); }); }
                    }
                } }.model()
        }
        Barracuda => {
            let form = [[-0.36, 0.022, -0.022, 0.014], [-0.24, 0.04, -0.04, 0.026], [-0.02, 0.056, -0.058, 0.038], [0.16, 0.058, -0.06, 0.042], [0.3, 0.048, -0.054, 0.037], [0.4, 0.028, -0.046, 0.026], [0.47, 0.004, -0.033, 0.014], [0.5, -0.016, -0.026, 0.005]];
            let bk = rgb(0.1, 0.14, 0.15);
            Fish { long: 1.4, form: &form, xs: &even(-0.35, 0.47, 20), seams: &[&|_| 0.25], divs: &[2, 2],
                skin: &|x, e| if e > 0.25 { bk * if x < 0.28 && stripe(x * 12.2 + 0.27, 0.5) { 0.5 } else { 1.6 } } else { mix(rgb(0.88, 0.9, 0.9), rgb(0.5, 0.56, 0.58), sm(-0.8, 0.2, e)) },
                tail: Tail::Fork, th: 0.095, back: &[(0.1, 0.01, 0.045, 0.8), (-0.16, -0.25, 0.05, 0.8)], belly: &[(-0.16, -0.25, 0.048, 0.8)], fins: &|f, _, u| if f == Fin::Tail && u.abs() > 0.8 { rgb(0.75, 0.78, 0.76) } else { rgb(0.07, 0.085, 0.09) },
                side: (0.2, -0.2, 0.07, 0.4), pelvic: (0.14, 0.04), eye: (0.375, 0.42, 0.013, rgb(0.8, 0.78, 0.6)),
                more: &|c, s| if c.q == 0 {
                    c.line(s, &[[0.499, 0.1], [0.46, -0.1], [0.42, -0.2], [0.385, -0.3]], 0.005, 6, DARK);
                    for (x, e) in [(0.02, -0.2), (-0.07, -0.45), (-0.13, -0.1), (-0.2, -0.4), (-0.26, -0.2)] { c.mark(s, x, e, 0.011, 0.008, 0.4, 6, DARK); }
                    for k in 0..6 { let x = 0.483 - k as f32 * 0.014; c.both(|c| { let p = s.at(x, -0.1, 1.0); c.spike(p, p - Vec3::Y * 0.01, 0.002, 3, rgb(0.95, 0.95, 0.9)); }); }
                } }.model()
        }
        Tuna => {
            let form = [[-0.415, 0.012, -0.012, 0.016], [-0.36, 0.02, -0.02, 0.02], [-0.24, 0.06, -0.062, 0.04], [-0.05, 0.115, -0.118, 0.08], [0.1, 0.132, -0.134, 0.096], [0.26, 0.112, -0.118, 0.085], [0.39, 0.066, -0.076, 0.056], [0.46, 0.026, -0.036, 0.03], [0.5, -0.006, -0.01, 0.006]];
            let (bk, yl) = (rgb(0.012, 0.035, 0.13), rgb(1.0, 0.75, 0.04));
            Fish { long: 1.8, form: &form, xs: &[-0.4, -0.34, -0.27, -0.2, -0.12, -0.03, 0.06, 0.15, 0.24, 0.32, 0.39, 0.44, 0.475], seams: &[&|_| 0.05, &|_| 0.25], divs: &[4, 1, 3],
                skin: &|x, e| if e > 0.25 { bk * (1.0 + 0.5 * (1.0 - e)) } else if e > 0.05 { mix(rgb(0.1, 0.2, 0.42), rgb(0.75, 0.62, 0.2), if x < 0.32 { 0.6 } else { 0.0 }) } else { mix(rgb(0.9, 0.92, 0.93), rgb(0.55, 0.62, 0.68), sm(-0.7, 0.1, e)) },
                tail: Tail::Lunate, th: 0.17, back: &[(0.17, 0.02, 0.06, 0.8)], belly: &[], fins: &|f, _, _| if f == Fin::Tail { bk * 1.4 } else { rgb(0.1, 0.13, 0.22) }, side: (0.23, 0.0, 0.19, 0.35), pelvic: (0.2, 0.05), eye: (0.405, 0.2, 0.015, SILVER),
                more: &|c, s| {
                    let o = [[0.03, 0.0], [-0.02, 0.07], [-0.075, 0.135], [-0.1, 0.15], [-0.065, 0.07], [-0.045, 0.0]];
                    let f = Foil::new(c.n(5, 2, 1), c.n(2, 1, 1), 0.012);
                    c.within(Mat4::from_translation(vec3(-0.03, s.top(-0.03), 0.0)), |c| c.fin(&o, f, &|_, _| yl));
                    c.within(Mat4::from_translation(vec3(-0.08, s.bot(-0.08), 0.0)) * Mat4::from_scale(vec3(1.0, -1.0, 1.0)), |c| c.fin(&o, f, &|_, _| yl));
                    if c.q > 0 { return; }
                    for k in 0..8 {
                        let x = -0.16 - 0.027 * k as f32;
                        c.spike(vec3(x, s.top(x) - 0.004, 0.0), vec3(x - 0.026, s.top(x) + 0.016, 0.0), 0.008, 3, yl);
                        c.spike(vec3(x - 0.02, s.bot(x - 0.02) + 0.004, 0.0), vec3(x - 0.046, s.bot(x - 0.02) - 0.016, 0.0), 0.008, 3, yl);
                    }
                    c.both(|c| c.spike(vec3(-0.34, 0.0, 0.01), vec3(-0.4, 0.0, 0.035), 0.01, 4, bk));
                } }.model()
        }
        Sailfish => {
            let form = [[-0.4, 0.012, -0.012, 0.01], [-0.33, 0.02, -0.02, 0.014], [-0.2, 0.04, -0.042, 0.026], [0.0, 0.058, -0.062, 0.04], [0.14, 0.064, -0.066, 0.044], [0.24, 0.054, -0.052, 0.036], [0.3, 0.032, -0.034, 0.022], [0.335, 0.012, -0.018, 0.011], [0.4, 0.004, -0.004, 0.005], [0.5, 0.004, 0.001, 0.001]];
            let bk = rgb(0.012, 0.03, 0.16);
            Fish { long: 2.7, form: &form, xs: &[-0.39, -0.33, -0.27, -0.2, -0.13, -0.06, 0.01, 0.08, 0.15, 0.21, 0.26, 0.3, 0.335, 0.4, 0.48], seams: &[&|_| 0.2], divs: &[2, 2],
                skin: &|x, e| if x > 0.335 { rgb(0.1, 0.1, 0.12) } else if e > 0.2 { bk } else { let b = mix(rgb(0.85, 0.87, 0.88), rgb(0.42, 0.45, 0.5), sm(-0.7, 0.2, e)); if x < 0.16 && stripe(x * 7.15, 0.5) { mix(b, rgb(0.25, 0.45, 0.75), 0.5) } else { b } },
                tail: Tail::Lunate, th: 0.17, back: &[], belly: &[(-0.16, -0.23, 0.05, 0.8)], fins: &|_, _, _| bk * 1.2, side: (0.17, -0.45, 0.11, 0.5), pelvic: (0.14, 0.0), eye: (0.275, 0.25, 0.011, SILVER),
                more: &|c, s| {
                    // The sail, in courses, so that its spots can be painted.
                    let (n, rows) = (c.n(16, 8, 4), c.n(4, 2, 1));
                    let sail = [[0.0, 0.0], [0.06, 0.085], [0.2, 0.12], [0.38, 0.155], [0.55, 0.19], [0.7, 0.18], [0.84, 0.12], [0.94, 0.06], [1.0, 0.03]];
                    for face in [1.0f32, -1.0] {
                        let p: Vec<Vec<Vec3>> = (0..=n).map(|k| {
                            let t = k as f32 / n as f32; let x = 0.215 - 0.385 * t; let h = curve(&sail, t) * if k % 2 == 0 { 1.06 } else { 0.95 }; let w = if k == 0 || k == n { 0.0 } else { face * 0.004 };
                            (0..=rows).map(|r| { let v = r as f32 / rows as f32; vec3(x - 0.3 * h * v, s.top(x) - 0.006 + h * v, w * (1.0 - v)) }).collect()
                        }).collect();
                        c.grid(&p, false, face < 0.0, &|r, v| { let spot = rows == 4 && (r.floor() as i32 * 3 + v.floor() as i32 * 5) % 7 < 2; mix(rgb(0.03, 0.08, 0.5), rgb(0.01, 0.015, 0.08), if spot { 1.0 } else { v / rows as f32 * 0.4 }) });
                    }
                    if c.q < 2 { c.both(|c| c.tube(&[vec3(0.15, -0.06, 0.012), vec3(0.06, -0.085, 0.016), vec3(-0.06, -0.1, 0.016)], 3, &|t| 0.004 * (1.0 - t * 0.7), &|_, _| bk)); c.crest((-0.25, -0.29), 2, 1.0, &|x| s.top(x), &|t| 0.04 * (1.0 - t), 0.6, 0.003, &|_, _| bk); }
                } }.model()
        }
        // A swordfish: the bill a third of it and flat as a blade, a stiff sickle of a fin, no sail.
        Swordfish => {
            let form = [[-0.4, 0.012, -0.012, 0.01], [-0.33, 0.02, -0.02, 0.014], [-0.2, 0.044, -0.044, 0.028], [-0.04, 0.066, -0.066, 0.044], [0.08, 0.07, -0.07, 0.046], [0.16, 0.058, -0.056, 0.038], [0.21, 0.036, -0.036, 0.024], [0.24, 0.014, -0.016, 0.014], [0.3, 0.005, -0.004, 0.011], [0.5, 0.003, 0.0, 0.002]];
            let bk = rgb(0.05, 0.04, 0.06);
            Fish { long: 3.2, form: &form, xs: &[-0.39, -0.33, -0.27, -0.2, -0.13, -0.06, 0.01, 0.08, 0.13, 0.17, 0.21, 0.24, 0.3, 0.4, 0.49], seams: &[&|_| 0.1], divs: &[2, 2],
                skin: &|x, e| if x > 0.24 { rgb(0.07, 0.07, 0.09) } else if e > 0.1 { mix(bk, rgb(0.2, 0.12, 0.2), sm(0.6, 0.1, e)) } else { mix(rgb(0.8, 0.8, 0.78), rgb(0.4, 0.38, 0.42), sm(-0.7, 0.1, e)) },
                tail: Tail::Lunate, th: 0.2, back: &[], belly: &[(-0.1, -0.2, 0.06, 0.9)], fins: &|_, _, _| bk * 1.2, side: (0.1, -0.6, 0.13, 0.9), pelvic: (0.0, 0.0), eye: (0.2, 0.2, 0.015, rgb(0.3, 0.45, 0.7)),
                more: &|c, s| {
                    c.upright(vec3(0.1, s.top(0.1) - 0.004, 0.0), &[[0.06, 0.0], [0.035, 0.05], [0.0, 0.105], [-0.04, 0.135], [-0.06, 0.13], [-0.05, 0.08], [-0.045, 0.03], [-0.06, 0.0]], Foil::new(c.n(5, 3, 1), c.n(3, 2, 1), 0.012), &|_, _| bk);
                    if c.q < 2 { c.crest((-0.27, -0.3), 2, 1.0, &|x| s.top(x), &|t| 0.03 * (1.0 - t), 0.6, 0.003, &|_, _| bk); c.both(|c| c.tube(&[vec3(-0.36, 0.0, 0.012), vec3(-0.39, 0.0, 0.03), vec3(-0.42, 0.0, 0.012)], 3, &|t| 0.006 * (t * PI).sin(), &|_, _| bk)); }
                } }.model()
        }
        FlyingFish => {
            let form = [[-0.36, 0.022, -0.022, 0.014], [-0.22, 0.05, -0.05, 0.032], [0.0, 0.072, -0.072, 0.054], [0.2, 0.075, -0.074, 0.06], [0.35, 0.06, -0.058, 0.05], [0.45, 0.032, -0.03, 0.03], [0.5, 0.004, -0.004, 0.008]];
            let bk = rgb(0.015, 0.07, 0.24);
            Fish { long: 0.3, form: &form, xs: &shoal_xs, seams: &[&|_| 0.1], divs: &[2, 2], skin: &|_, e| if e > 0.1 { bk * (1.0 + 0.5 * (1.0 - e)) } else { mix(rgb(0.92, 0.94, 0.94), SILVER, sm(-0.6, 0.1, e)) },
                tail: Tail::Fork, th: 0.11, back: &[(-0.12, -0.27, 0.05, 0.5)], belly: &[(-0.17, -0.27, 0.03, 0.5)], fins: &|_, _, _| rgb(0.16, 0.26, 0.4), side: (0.2, 0.2, 0.03, 0.0), pelvic: (0.0, 0.0), eye: (0.4, 0.25, 0.028, SILVER),
                more: &|c, _| {
                    // The wings it glides on: the pectorals, as long as most of the body, and the pelvics behind; and the long lower lobe it sculls with.
                    let w = [[0.03, 0.0], [0.035, 0.15], [0.0, 0.32], [-0.07, 0.46], [-0.11, 0.48], [-0.13, 0.36], [-0.13, 0.18], [-0.07, 0.0]];
                    let v = [[0.02, 0.0], [0.0, 0.1], [-0.05, 0.19], [-0.08, 0.17], [-0.05, 0.0]];
                    let wing = |u: f32, v: f32, _: f32| mix(if stripe(v * 3.0, 0.4) { rgb(0.1, 0.2, 0.36) } else { rgb(0.35, 0.48, 0.62) }, rgb(0.8, 0.86, 0.9), sm(0.75, 1.0, u.max(v)));
                    c.both(|c| {
                        let flat = Mat4::from_rotation_x(FRAC_PI_2);
                        c.within(Mat4::from_translation(vec3(0.21, 0.035, 0.035)) * Mat4::from_rotation_x(-0.18) * flat, |c| c.fin2(&w, Foil::new(c.n(5, 2, 1), c.n(3, 1, 1), 0.01), &wing));
                        if c.q < 2 { c.within(Mat4::from_translation(vec3(-0.08, -0.035, 0.03)) * Mat4::from_rotation_x(-0.05) * flat, |c| c.fin2(&v, Foil::new(2, 1, 0.0), &wing)); }
                    });
                    c.within(Mat4::from_scale(vec3(1.0, -1.0, 1.0)), |c| c.fin(&[[-0.33, 0.0], [-0.42, 0.1], [-0.52, 0.19], [-0.47, 0.08], [-0.42, 0.0]], Foil::new(2, 1, 0.0), &|_, _| rgb(0.12, 0.2, 0.34)));
                } }.model()
        }
        _ => return None,
    })
}
