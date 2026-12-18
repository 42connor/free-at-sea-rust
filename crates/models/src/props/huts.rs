//! The villages' houses, each door facing +z as drawn. They are shut: walked round, not into.
use super::*;
/// Lapped boards round a box `w` by `d`, from `y0` to `y1`, with posts at its corners.
fn clad(p: &mut P, w: f32, d: f32, y0: f32, y1: f32, rows: usize, wall: Ink, post: Ink) {
    p.span(vec3(-w * 0.5, y0, -d * 0.5), vec3(w * 0.5, y1, d * 0.5), 0.0, wall.tone(if p.lod > 1 { 0.92 } else { 0.6 }));
    if p.lod > 1 { return; }
    let h = (y1 - y0) / rows as f32;
    p.keep(|p| p.veneer(|p| for a in 0..4 {
        let (long, off) = if a % 2 == 0 { (w, d) } else { (d, w) };
        p.at(spin(a as f32 * 90.0), |p| for r in 0..rows {
            let (y, z) = (y0 + h * r as f32, off * 0.5);
            let t = chance(r * 4 + a, 31);
            let i = wall.tone((0.9 + 0.12 * t) * (0.86 + 0.14 * r as f32 / rows as f32));
            let mut lean = |x0: f32, x1: f32, i: Ink| p.lay(&[vec3(x0, y, z + 0.045), vec3(x1, y, z + 0.045), vec3(x1, y + h - 0.004, z + 0.01), vec3(x0, y + h - 0.004, z + 0.01)], vec3(0.0, 0.035, h), i);
            if t > 0.8 { let x = long * (chance(r, 7) - 0.5) * 0.5; lean(-long * 0.5, x, i); lean(x + 0.01, long * 0.5, i.tone(1.14)); } else { lean(-long * 0.5, long * 0.5, i); }
            if p.lod == 0 { p.lay(&[vec3(-long * 0.5, y, z), vec3(long * 0.5, y, z), vec3(long * 0.5, y, z + 0.045), vec3(-long * 0.5, y, z + 0.045)], -Vec3::Y, wall.tone(0.5)); }
        });
    }));
    p.four(w * 0.5, d * 0.5, |p, q| p.span(q + vec3(-0.085, y0 - 0.02, -0.085), q + vec3(0.085, y1, 0.085), 0.02, post));
}
/// A shut door in the face at `z`, `w` wide, `h` high, with a step and a lamp over it.
fn door(p: &mut P, x: f32, z: f32, w: f32, h: f32, leaf: Ink, frame: Ink) {
    p.both(|p, s| p.span(vec3(x + s * w * 0.5, 0.0, z - 0.02), vec3(x + s * (w * 0.5 + 0.1), h + 0.02, z + 0.1), 0.016, frame));
    p.span(vec3(x - w * 0.5 - 0.15, h, z - 0.02), vec3(x + w * 0.5 + 0.15, h + 0.13, z + 0.13), 0.02, frame);
    p.span(vec3(x - w * 0.5 - 0.1, 0.0, z), vec3(x + w * 0.5 + 0.1, 0.09, z + 0.26), 0.018, frame.tone(0.85));
    if p.lod > 1 { return p.span(vec3(x - w * 0.5, 0.0, z), vec3(x + w * 0.5, h, z + 0.07), 0.0, leaf); }
    let n = if p.lod == 0 { 4 } else { 1 };
    for k in 0..n { let q = w / n as f32; p.span(vec3(x - w * 0.5 + q * k as f32 + 0.004, 0.09, z), vec3(x - w * 0.5 + q * (k + 1) as f32 - 0.004, h, z + 0.06), 0.012, leaf.tone(grain(k * 3, 0.88, 1.08))); }
    for y in [0.42, h - 0.34] { p.span(vec3(x - w * 0.5 + 0.03, y - 0.06, z + 0.05), vec3(x + w * 0.5 - 0.03, y + 0.06, z + 0.085), 0.0, leaf.tone(0.8)); }
    p.near(|p| { p.ball(vec3(x + w * 0.36, 1.0, z + 0.1), Vec3::splat(0.04), 5, 8, Ink::metal(c::BRASS)); for y in [0.42, h - 0.34] { p.span(vec3(x - w * 0.5, y - 0.022, z + 0.085), vec3(x - w * 0.12, y + 0.022, z + 0.095), 0.0, Ink::metal(c::DARK)); } });
}
/// A window in the face at `z`, lit from inside, with shutters and perhaps a box of flowers.
fn window(p: &mut P, x: f32, y: f32, z: f32, w: f32, h: f32, frame: Ink, shutter: Option<Ink>, bloom: bool) {
    p.keep(|p| p.span(vec3(x - w * 0.5, y, z), vec3(x + w * 0.5, y + h, z + 0.055), 0.0, lamp(c::PANE)));
    if p.lod > 1 { return; }
    p.both(|p, s| p.span(vec3(x + s * w * 0.5, y - 0.05, z), vec3(x + s * (w * 0.5 + 0.08), y + h + 0.04, z + 0.1), 0.0, frame));
    p.span(vec3(x - w * 0.5 - 0.12, y + h, z), vec3(x + w * 0.5 + 0.12, y + h + 0.1, z + 0.12), 0.016, frame);
    p.span(vec3(x - w * 0.5 - 0.12, y - 0.08, z), vec3(x + w * 0.5 + 0.12, y, z + 0.17), 0.016, frame);
    p.keep(|p| { p.span(vec3(x - 0.02, y, z + 0.04), vec3(x + 0.02, y + h, z + 0.085), 0.0, frame); p.span(vec3(x - w * 0.5, y + h * 0.5 - 0.02, z + 0.04), vec3(x + w * 0.5, y + h * 0.5 + 0.02, z + 0.084), 0.0, frame); });
    if let Some(i) = shutter { p.both(|p, s| { let q = x + s * (w * 0.5 + 0.08 + w * 0.26); p.block(vec3(q, y + h * 0.5, z + 0.075), vec3(w * 0.48, h + 0.02, 0.05), 0.0, i); p.near(|p| for k in 0..2 { p.block(vec3(q, y + h * (0.27 + 0.46 * k as f32), z + 0.102), vec3(w * 0.33, h * 0.36, 0.016), 0.0, i.tone(0.84)); }); }); }
    if bloom { p.span(vec3(x - w * 0.5 - 0.04, y - 0.3, z + 0.05), vec3(x + w * 0.5 + 0.04, y - 0.1, z + 0.27), 0.016, wood(0xB98A55)); for k in 0..3 { let q = vec3(x + w * (k as f32 / 2.0 - 0.5) * 0.8, y - 0.12, z + 0.16); tuft(p, q, 0.14, 0.13, 4, leaf(c::LEAF_DK), leaf(0x8DB859)); p.near(|p| p.lump(q + Vec3::Y * 0.15, Vec3::splat(0.05), 3, 6, 0.2, k as u32, leaf(if k % 2 == 0 { 0xE0433F } else { 0xF2A125 }))); } }
}
#[derive(Clone, Copy, PartialEq)]
enum Cover { Tile, Slate, Sheet, Plank }
/// A pitched roof with its ridge along x: `half` from ridge to eave (level), climbing `rise` from `y`, `long` along the ridge.
fn pitched(p: &mut P, half: f32, rise: f32, y: f32, long: f32, cover: Cover, i: Ink, trim: Ink, snowy: bool) {
    let run = half.hypot(rise);
    let lean = (rise / half).atan();
    for side in [0.0, 180.0] {
        // x along the ridge, y off the slope, z down it from the ridge.
        p.at(spin(side) * put(vec3(0.0, y + rise, 0.0)) * Mat4::from_rotation_x(lean), |p| {
            if p.lod > 1 { p.span(vec3(-long * 0.5, -0.02, 0.0), vec3(long * 0.5, 0.1, run), 0.0, i.tone(0.9)); if snowy { p.span(vec3(-long * 0.5 + 0.1, 0.06, 0.0), vec3(long * 0.5 - 0.1, 0.18, run * 0.8), 0.0, wood(0xF7FAFC)); } return; }
            p.span(vec3(-long * 0.5, -0.03, 0.0), vec3(long * 0.5, 0.03, run), 0.0, i.tone(0.5));
            let rows = if cover == Cover::Sheet { 1 } else { 7 };
            let c0 = run / rows as f32;
            let n = match (cover, p.lod) { (Cover::Tile | Cover::Slate, 0) => 8, (Cover::Sheet, _) => 5, (Cover::Plank, _) => 2, _ => 3 };
            let w = long / n as f32;
            p.keep(|p| p.veneer(|p| for r in 0..rows {
                let (z0, z1) = (c0 * r as f32, c0 * (r + 1) as f32 + if r + 1 == rows { 0.04 } else { 0.0 }); let off = if n > 2 && r % 2 == 1 { w * 0.5 } else { 0.0 };
                p.lay(&[vec3(-long * 0.5, 0.03, z1), vec3(long * 0.5, 0.03, z1), vec3(long * 0.5, 0.11, z1), vec3(-long * 0.5, 0.11, z1)], Vec3::Z, i.tone(0.42));
                for k in 0..n + (off > 0.0) as usize {
                    let t = chance(r * 11 + k, 23); let q = i.tone((0.82 + 0.28 * t) * if cover == Cover::Sheet && t > 0.7 { 0.85 } else { 1.0 });
                    let x = -long * 0.5 + w * k as f32 - off; let (a, b) = (x.max(-long * 0.5), (x + w - 0.014).min(long * 0.5));
                    if b - a > 0.02 { p.lay(&[vec3(a, 0.045, z0), vec3(b, 0.045, z0), vec3(b, 0.11, z1), vec3(a, 0.11, z1)], vec3(0.0, c0, -0.065), q); }
                }
            }));
            if cover == Cover::Sheet { let n = if p.lod == 0 { 18 } else { 9 }; for k in 0..n { let x = -long * 0.5 + long * (k as f32 + 0.5) / n as f32; p.keep(|p| p.prism(&[vec2(0.0, 0.05), vec2(run + 0.03, 0.11), vec2(run + 0.03, 0.15), vec2(0.0, 0.085)], x - 0.03, x + 0.03, i.tone(0.94))); } }
            if snowy { p.prism_by(&[vec2(0.0, 0.05), vec2(0.0, 0.2), vec2(run * 0.72, 0.24), vec2(run * 0.82, 0.18), vec2(run * 0.84, 0.08)], -long * 0.5 + 0.06, long * 0.5 - 0.06, |_| wood(0xF7FAFC), wood(0xE3ECF2)); p.near(|p| for k in 0..5 { p.lump(vec3(long * (k as f32 - 2.0) * 0.19, 0.13, run * 0.82), vec3(long * 0.11, 0.07, 0.13 + 0.1 * chance(k, 3)), 3, 7, 0.14, k as u32, wood(0xF7FAFC)); }); }
            // Barge boards.
            p.both(|p, s| p.span(vec3(s * (long * 0.5 - 0.005), -0.13, -0.02), vec3(s * (long * 0.5 + 0.05), 0.09, run + 0.02), 0.014, trim));
            p.span(vec3(-long * 0.5, -0.1, run - 0.05), vec3(long * 0.5, 0.04, run + 0.02), 0.0, trim);
        });
    }
    let top = y + rise + if snowy { 0.2 } else { 0.1 };
    p.prism(&[vec2(-0.16, top - 0.2), vec2(-0.02, top + 0.03), vec2(0.02, top + 0.03), vec2(0.16, top - 0.2)], -long * 0.5 - 0.06, long * 0.5 + 0.06, if snowy { wood(0xF7FAFC) } else { i.tone(0.8) });
}
/// The boarded triangle under a pitched roof whose ridge runs along x.
fn gables(p: &mut P, half: f32, rise: f32, y: f32, long: f32, i: Ink) {
    p.prism(&[vec2(-half, y), vec2(0.0, y + rise), vec2(half, y)], -long * 0.5, long * 0.5, i);
    p.near(|p| for k in 1..6 { let t = k as f32 / 6.0; let w = half * (1.0 - t) - 0.04; p.both(|p, s| p.span(vec3(s * (long * 0.5 - 0.01), y + rise * t - 0.012, -w), vec3(s * (long * 0.5 + 0.012), y + rise * t + 0.012, w), 0.0, i.tone(0.7))); });
}
fn chimney(p: &mut P, at: Vec3, h: f32, stone: Option<Ink>) {
    p.at(put(at), |p| match stone {
        Some(i) => { p.span(vec3(-0.22, 0.0, -0.2), vec3(0.22, h, 0.2), 0.03, i); p.near(|p| for k in 0..9 { let s = if k % 2 == 0 { 0.2 } else { -0.2 }; p.block(vec3(0.12 * (chance(k, 1) * 2.0 - 1.0), h * (k as f32 + 0.5) / 9.0, s), vec3(0.16, 0.1, 0.035), 0.012, i.tone(0.8 + 0.4 * chance(k, 2))); }); p.span(vec3(-0.27, h, -0.25), vec3(0.27, h + 0.09, 0.25), 0.02, i.tone(0.85)); p.drum(vec3(0.0, h + 0.08, 0.0), 0.1, 0.2, 8, wood(c::CLAY)); }
        None => { p.keep(|p| p.rod(Vec3::ZERO, vec3(0.0, h, 0.0), 0.075, 0.075, 8, Ink::metal(0x5E666C))); p.lathe_at(vec3(0.0, h - 0.02, 0.0), &[(0.14, 0.05), (0.15, 0.07), (0.0, 0.15)], 8, Ink::metal(0x4A5157)); p.hoop_of(vec3(0.0, h * 0.4, 0.0), 0.08, 0.012, 0.03, 8, 4, Ink::metal(c::GALV)); }
    });
}
/// A fringe of straw along x at the foot of a layer of thatch.
fn fringe(p: &mut P, wide: f32, y: f32, z: f32, i: Ink, salt: usize) { p.near(|p| { let n = (wide / 0.17) as usize; for k in 0..n { let x = -wide * 0.5 + wide * (k as f32 + 0.5) / n as f32; let d = 0.1 + 0.12 * chance(k + salt, 6); p.prism(&[vec2(z - 0.1, y + 0.1), vec2(z + 0.02, y + 0.06), vec2(z + 0.05, y - d), vec2(z - 0.04, y - d * 0.8)], x - 0.085, x + 0.075, i.tone(0.72 + 0.34 * chance(k, 9 + salt as u32))); } }); }
pub(super) fn thatch(p: &mut P, k: &Look) {
    let (w, d, y0, y1) = (3.3, 3.1, 0.12, 2.1);
    let post = wood(0x9A7650);
    let reed = wood(0xE0C794);
    for s in [-1.0, 0.0, 1.0] { p.span(vec3(-w * 0.5 - 0.1, 0.0, s * d * 0.42 - 0.07), vec3(w * 0.5 + 0.1, 0.14, s * d * 0.42 + 0.07), 0.0, post.tone(0.8)); }
    p.span(vec3(-w * 0.5, y0, -d * 0.5), vec3(w * 0.5, y1 + 0.3, d * 0.5), 0.0, reed.tone(if p.lod > 1 { 0.9 } else { 0.62 }));
    if p.lod < 2 {
        // Woven panels between posts, over a skirting of boards.
        for a in 0..4 { let (long, off) = if a % 2 == 0 { (w, d) } else { (d, w) }; p.at(spin(a as f32 * 90.0), |p| {
            for r in 0..2 { p.span(vec3(-long * 0.5, y0 + r as f32 * 0.2, off * 0.5), vec3(long * 0.5, y0 + r as f32 * 0.2 + 0.19, off * 0.5 + 0.05), 0.012, wood(0xB98A55).tone(grain(r + a, 0.85, 1.0))); }
            let n = if p.lod == 0 { 12 } else { 6 };
            for q in 0..n { let u = long / n as f32; for r in 0..2 { let y = 0.54 + r as f32 * 0.78; p.span(vec3(-long * 0.5 + u * q as f32 + 0.005, y, off * 0.5 - 0.01), vec3(-long * 0.5 + u * (q + 1) as f32 - 0.005, y + 0.76, off * 0.5 + if (q + r) % 2 == 0 { 0.035 } else { 0.012 }), 0.0, reed.tone(if (q + r) % 2 == 0 { 1.0 } else { 0.84 } * grain(q * 3 + r, 0.92, 1.04))); } }
            p.span(vec3(-long * 0.5, 1.29, off * 0.5), vec3(long * 0.5, 1.35, off * 0.5 + 0.06), 0.0, post);
            p.keep(|p| for q in [-0.5, 0.5] { p.rod(vec3(long * q, 0.0, off * 0.5 + 0.01), vec3(long * q, y1 + 0.2, off * 0.5 + 0.01), 0.075, 0.065, 8, post); });
        }); }
    }
    p.at(put(vec3(0.0, 0.12, 0.0)), |p| door(p, 0.0, d * 0.5 + 0.03, 0.9, 1.78, wood(k.door), post.tone(1.15)));
    p.both(|p, s| { p.at(spin(90.0 * s), |p| window(p, 0.0, 1.0, w * 0.5 + 0.03, 0.7, 0.66, post.tone(1.2), None, false)); });
    // The thatch: four coats, each ragged at its foot, hipped to a short ridge.
    let straw = wood(k.roof);
    let coats = if p.lod == 0 { 4 } else if p.lod == 1 { 3 } else { 1 };
    let at = |t: f32| (vec2(2.2, 2.1).lerp(vec2(0.62, 0.1), t), 1.82 + 2.1 * t.powf(0.94));
    for n in 0..coats {
        let (t0, t1) = (n as f32 / coats as f32, (n + 1) as f32 / coats as f32);
        let ((a, ya), (b, yb)) = (at(t0), at((t1 + 0.04).min(1.0)));
        let g = if coats > 1 { 0.07 } else { 0.0 };
        let ring = |h: Vec2, y: f32| vec![vec3(-h.x, y, -h.y), vec3(h.x, y, -h.y), vec3(h.x, y, h.y), vec3(-h.x, y, h.y)];
        let i = straw.tone(if coats == 1 { 0.93 } else { 0.8 + 0.3 * t1 });
        p.skinned(&[ring(a + g, ya - 0.04), ring(a + g * 0.9, ya + 0.12), ring(b, yb)], |r, e| if r == 0 { i.tone(0.7) } else { i.tone(grain(e + n, 0.92, 1.04)) });
        for e in 0..4 { let (long, off) = if e % 2 == 0 { (a.x, a.y) } else { (a.y, a.x) }; p.at(spin(e as f32 * 90.0), |p| fringe(p, (long + g) * 2.0, ya, off + g, i, n * 7 + e)); }
    }
    p.keep(|p| p.rod(vec3(-0.75, 3.98, 0.0), vec3(0.75, 3.98, 0.0), 0.11, 0.11, 7, straw.tone(0.8)));
    p.near(|p| for x in [-0.5, 0.0, 0.5] { p.keep(|p| { p.rod(vec3(x - 0.2, 4.2, 0.22), vec3(x + 0.12, 3.8, -0.26), 0.028, 0.028, 5, post); p.rod(vec3(x - 0.2, 4.2, -0.22), vec3(x + 0.12, 3.8, 0.26), 0.028, 0.028, 5, post); }); });
    p.near(|p| for (n, q) in [0xE8703F, 0xF2C044, 0x3F9FA6].iter().enumerate() { p.ball(vec3(-1.15 + 0.2 * n as f32, 1.5 - 0.16 * n as f32, d * 0.5 + 0.16), vec3(0.1, 0.11, 0.1), 5, 8, wood(*q)); p.rod(vec3(-1.15 + 0.2 * n as f32, 1.6 - 0.16 * n as f32, d * 0.5 + 0.16), vec3(-1.15 + 0.2 * n as f32, 1.95, d * 0.5 + 0.16), 0.008, 0.008, 4, wood(c::ROPE)); });
}
pub(super) fn round(p: &mut P, k: &Look) {
    let r = 1.55;
    let post = wood(0x9A7650);
    p.drum(Vec3::ZERO, r + 0.16, 0.14, 14, wood(0xB98A55));
    let n = if p.lod == 0 { 28 } else { 14 };
    p.lathe(&[(r - 0.04, 0.1), (r - 0.04, 2.4)], 14, wood(k.wall).tone(0.6));
    // Upright staves, every one its own shade, bound with two ropes.
    if p.lod < 2 { for q in 0..n { let a = q as f32 / n as f32 * 360.0; p.at(spin(a), |p| p.keep(|p| p.span(vec3(-r * 0.108 * 28.0 / n as f32, 0.12, r - 0.08), vec3(r * 0.108 * 28.0 / n as f32, 2.3, r + 0.03), 0.0, wood(k.wall).tone(0.8 + 0.26 * chance(q, 3))))); } for y in [0.6, 1.85] { p.hoop_of(vec3(0.0, y, 0.0), r + 0.05, 0.022, 0.04, 20, 4, wood(c::ROPE)); } } else { p.lathe(&[(r, 0.1), (r, 2.3)], 14, wood(k.wall).tone(0.92)); }
    p.at(put(vec3(0.0, 0.12, 0.0)), |p| door(p, 0.0, r - 0.02, 0.88, 1.76, wood(0xE08A3C), post.tone(1.2)));
    for a in [100.0, 235.0] { p.at(spin(a), |p| window(p, 0.0, 1.0, r + 0.02, 0.56, 0.6, post.tone(1.2), None, false)); }
    let straw = wood(k.roof).tone(0.96);
    let coats = if p.lod == 0 { 4 } else if p.lod == 1 { 3 } else { 1 };
    for q in 0..coats {
        let (a, b) = (q as f32 / coats as f32, ((q + 1) as f32 / coats as f32 + 0.04).min(1.0));
        let (ra, rb) = (2.12 * (1.0 - a) + 0.12, 2.12 * (1.0 - b) + 0.1);
        let (ya, yb) = (1.9 + 2.05 * a, 1.9 + 2.05 * b);
        let i = straw.tone(if coats == 1 { 0.93 } else { 0.8 + 0.3 * b });
        p.lathe_by(&[vec2(0.0, ya + 0.12), vec2(ra, ya - 0.06), vec2(ra, ya + 0.08), vec2(rb, yb), vec2(0.0, yb)], 14, |j| if j == 2 { i } else { i.tone(0.62) });
        p.near(|p| { let m = 14 - q * 3; for e in 0..m { p.at(spin(e as f32 / m as f32 * 360.0), |p| for j in 0..2 { let w = ra * 2.0 * (PI / m as f32).tan() * 0.5; let x = (j as f32 - 0.5) * w; let d = 0.1 + 0.1 * chance(e * 2 + j, q as u32); let z = ra * 0.985; p.prism(&[vec2(z - 0.12, ya + 0.08), vec2(z, ya + 0.06), vec2(z + 0.02, ya - d), vec2(z - 0.05, ya - d)], x - w * 0.48, x + w * 0.48, i.tone(0.72 + 0.32 * chance(e + j * 9, 5))); }); } });
    }
    p.lathe_at(vec3(0.0, 3.86, 0.0), &[(0.2, 0.0), (0.22, 0.1), (0.08, 0.2), (0.12, 0.32), (0.03, 0.46)], 8, post);
}
fn stone_foot(p: &mut P, w: f32, d: f32, h: f32, s: VillageStyle) { let i = wood(if s == VillageStyle::Harbour { 0xA7A49C } else { 0x8F8A80 }); p.span(vec3(-w * 0.5 - 0.07, 0.0, -d * 0.5 - 0.07), vec3(w * 0.5 + 0.07, h, d * 0.5 + 0.07), 0.03, i); p.near(|p| for a in 0..4 { let (l, o) = if a % 2 == 0 { (w, d) } else { (d, w) }; p.at(spin(a as f32 * 90.0), |p| for k in 0..5 { let x = l * ((k as f32 + 0.5) / 5.0 - 0.5); p.block(vec3(x, h * 0.48, o * 0.5 + 0.07), vec3(l / 5.0 - 0.05, h * 0.75, 0.04), 0.016, i.tone(0.86 + 0.3 * chance(k + a * 5, 2))); }); }); }
/// The common house: boarded, its gable and door to the front.
pub(super) fn gable(p: &mut P, k: &Look, s: VillageStyle) {
    let (w, d, y0, y1) = (3.1, 3.5, 0.22, 2.35);
    let (wall, trim) = (wood(k.wall), wood(k.trim));
    if matches!(s, VillageStyle::Harbour | VillageStyle::Ice) { stone_foot(p, w, d, y0, s); } else { for z in [-0.42, 0.0, 0.42] { p.span(vec3(-w * 0.5 - 0.06, 0.0, z * d - 0.09), vec3(w * 0.5 + 0.06, y0, z * d + 0.09), 0.0, wood(k.post)); } }
    clad(p, w, d, y0, y1, 10, wall, trim);
    let half = w * 0.5 + 0.34;
    let rise = 1.75;
    let y = y1 - 0.34 * rise / half;
    let (cover, i) = match s { VillageStyle::Stilt => (Cover::Plank, wood(0xA97A4C)), VillageStyle::Boardwalk => (Cover::Tile, wood(k.roof)), VillageStyle::Harbour => (Cover::Slate, wood(k.roof)), VillageStyle::Ice => (Cover::Plank, wood(0x7A6450)) };
    p.at(spin(90.0), |p| { gables(p, w * 0.5, rise * (w * 0.5) / half - 0.02, y1, d, wall); pitched(p, half, rise, y, d + 0.62, cover, i, trim, k.snow); });
    p.at(put(vec3(0.0, y0 - 0.06, 0.0)), |p| door(p, 0.0, d * 0.5 + 0.04, 0.9, 1.82, wood(k.door), trim));
    let sh = Some(wood(k.door).tone(1.08));
    p.both(|p, e| p.at(spin(90.0 * e), |p| for x in [-0.82, 0.82] { window(p, x, 1.08, w * 0.5 + 0.035, 0.58, 0.78, trim, sh, x * e > 0.0 && !k.snow); }));
    p.at(spin(180.0), |p| window(p, 0.0, 1.08, d * 0.5 + 0.035, 0.7, 0.78, trim, sh, false));
    // A round light in the gable, a lamp by the door.
    p.at(put(vec3(0.0, 3.02, d * 0.5)) * Mat4::from_rotation_x(PI / 2.0), |p| { p.keep(|p| p.drum(Vec3::ZERO, 0.2, 0.04, 12, lamp(c::PANE))); p.hoop_of(Vec3::Y * 0.03, 0.22, 0.04, 0.035, 12, 6, trim); });
    p.keep(|p| if p.lod < 2 { p.beam(vec3(0.72, 1.98, d * 0.5 + 0.03), vec3(0.72, 1.98, d * 0.5 + 0.28), 0.03, 0.03, 0.0, Ink::metal(c::DARK)) });
    p.at(put(vec3(0.72, 1.6, d * 0.5 + 0.24)), |p| crate::kit::lantern(p, Ink::metal(0x4A5157)));
    if matches!(s, VillageStyle::Harbour | VillageStyle::Ice) { chimney(p, vec3(-0.75, 2.9, -0.9), 1.3, Some(wood(if s == VillageStyle::Harbour { 0xB9775A } else { 0x9A978F }))); } else { chimney(p, vec3(-0.85, 2.9, -0.8), 1.1, None); }
}
/// Where the work is done: a lean-to of sheet, its wide doors open a little on what is in there.
pub(super) fn shed(p: &mut P, k: &Look, s: VillageStyle) {
    let (w, d, y0, back, front) = (4.1, 3.4, 0.14, 2.25, 3.0);
    let (wall, trim) = (wood(k.wall).tone(0.94), wood(k.trim));
    for z in [-0.42, 0.0, 0.42] { p.span(vec3(-w * 0.5 - 0.06, 0.0, z * d - 0.09), vec3(w * 0.5 + 0.06, y0, z * d + 0.09), 0.0, wood(k.post)); }
    clad(p, w, d, y0, back, 8, wall, trim);
    p.prism(&[vec2(-d * 0.5 - 0.02, back), vec2(d * 0.5 + 0.02, back), vec2(d * 0.5 + 0.02, front)], -w * 0.5 - 0.02, w * 0.5 + 0.02, wall.tone(0.9));
    p.near(|p| for r in 1..4 { let y = back + r as f32 * 0.19; p.span(vec3(-w * 0.5, y - 0.01, d * 0.5 + 0.01), vec3(w * 0.5, y + 0.01, d * 0.5 + 0.03), 0.0, wall.tone(0.62)); });
    // The roof: sheet on purlins, falling to the back.
    let (half, rise) = (d * 0.5 + 0.35, (front - back) * (d + 0.7) / d);
    let y = front + 0.02 + (front - back) * 0.35 / d;
    let run = (half * 2.0).hypot(rise);
    p.at(put(vec3(0.0, y, half)) * spin(180.0) * Mat4::from_rotation_x((rise / (half * 2.0)).atan()), |p| {
        let i = Ink::metal(if s == VillageStyle::Stilt { 0xB5BDBB } else { 0xA4B2B8 });
        let l = w + 0.5;
        p.span(vec3(-l * 0.5, 0.0, 0.0), vec3(l * 0.5, 0.05, run), 0.0, i.tone(0.8));
        if p.lod < 2 { let n = if p.lod == 0 { 22 } else { 11 }; for q in 0..n { let x = l * ((q as f32 + 0.5) / n as f32 - 0.5); let t = chance(q / 4, 12); p.keep(|p| p.prism(&[vec2(-0.02, 0.04), vec2(-0.02, 0.095), vec2(run + 0.02, 0.095), vec2(run + 0.02, 0.04)], x - l * 0.28 / n as f32, x + l * 0.28 / n as f32, if t > 0.8 { wood(0xB0714C) } else { i.tone(0.88 + 0.2 * t) })); } }
        p.span(vec3(-l * 0.5 - 0.02, -0.14, -0.04), vec3(l * 0.5 + 0.02, 0.06, 0.02), 0.014, trim);
        if k.snow { p.prism_by(&[vec2(0.1, 0.05), vec2(0.2, 0.2), vec2(run - 0.15, 0.22), vec2(run - 0.04, 0.06)], -l * 0.5 + 0.08, l * 0.5 - 0.08, |_| wood(0xF7FAFC), wood(0xE3ECF2)); }
    });
    // Two leaves on a rail, one slid back; dark inside, with a lamp lit in it.
    let z = d * 0.5 + 0.045;
    p.span(vec3(-0.95, y0, z - 0.03), vec3(0.95, 2.2, z + 0.012), 0.0, wood(0x2F2A28));
    p.keep(|p| p.block(vec3(0.0, 1.72, z + 0.02), vec3(0.16, 0.2, 0.03), 0.0, lamp(c::LAMP)));
    p.span(vec3(-1.9, 2.2, z), vec3(1.9, 2.29, z + 0.11), 0.014, Ink::metal(c::GALV_DK));
    for x in [-0.75, 1.1] { let i = wood(k.door); let n = if p.lod == 0 { 5 } else { 1 }; for q in 0..n { let u = 1.06 / n as f32; p.span(vec3(x - 0.53 + u * q as f32 + 0.004, y0 + 0.03, z + 0.03), vec3(x - 0.53 + u * (q + 1) as f32 - 0.004, 2.18, z + 0.08), 0.0, i.tone(grain(q * 3, 0.86, 1.06))); } for y in [0.4, 1.95] { p.span(vec3(x - 0.5, y - 0.06, z + 0.08), vec3(x + 0.5, y + 0.06, z + 0.11), 0.0, i.tone(0.78)); } p.beam(vec3(x - 0.44, 0.48, z + 0.095), vec3(x + 0.44, 1.86, z + 0.095), 0.03, 0.1, 0.0, i.tone(0.78)); }
    p.both(|p, e| p.at(spin(90.0 * e), |p| window(p, 0.0, 1.1, w * 0.5 + 0.035, 0.9, 0.62, trim, None, false)));
    // What is hung on it: floats, an oar, a coil.
    p.near(|p| { for (q, h) in [0xE8703F, 0xF2C044, 0xF4F0E4].iter().enumerate() { p.ball(vec3(-1.83, 1.75 - 0.24 * q as f32, z + 0.1), vec3(0.085, 0.11, 0.085), 5, 8, wood(*h)); } p.at(put(vec3(1.83, 1.5, z + 0.03)) * Mat4::from_rotation_x(PI / 2.0), |p| for q in 0..3 { p.hoop(vec3(0.0, 0.02 + 0.02 * q as f32, 0.0), 0.16 - 0.014 * q as f32, 0.02, 12, wood(c::ROPE)); }); });
    if k.snow { snow(p, vec3(-1.7, 0.05, d * 0.5 + 0.25), vec3(0.45, 0.16, 0.25), 4); }
    if s == VillageStyle::Harbour { chimney(p, vec3(1.3, 2.2, -0.9), 1.1, None); }
}
/// The north's house: round logs notched at the corners, a low roof under snow, a stone stack.
pub(super) fn cabin(p: &mut P) {
    let (w, d, y0, rows) = (3.1, 3.9, 0.16, 8);
    let log = wood(0xB9825C);
    let trim = wood(0xF2EDE0);
    let r = 0.135;
    stone_foot(p, w, d, y0 + 0.04, VillageStyle::Ice);
    let y1 = y0 + rows as f32 * r * 2.0 * 0.96;
    p.span(vec3(-w * 0.5 + 0.06, y0, -d * 0.5 + 0.06), vec3(w * 0.5 - 0.06, y1, d * 0.5 - 0.06), 0.0, log.tone(0.5));
    if p.lod > 1 { p.span(vec3(-w * 0.5 - 0.06, y0, -d * 0.5 - 0.06), vec3(w * 0.5 + 0.06, y1, d * 0.5 + 0.06), 0.0, log.tone(0.9)); } else {
        for q in 0..rows { let y = y0 + r + q as f32 * r * 1.92; for a in 0..4 { let (l, o) = if a % 2 == 0 { (w, d) } else { (d, w) }; let y = y + if a % 2 == 0 { 0.0 } else { r * 0.5 }; let t = log.tone(0.84 + 0.26 * chance(q * 4 + a, 8)); p.at(spin(a as f32 * 90.0), |p| p.keep(|p| p.rod(vec3(-l * 0.5 - 0.2, y, o * 0.5), vec3(l * 0.5 + 0.2, y, o * 0.5), r, r, 8, t))); } }
    }
    let (half, rise) = (d * 0.5 + 0.42, 1.12);
    let y1 = y1 + 0.06;
    let (g, yr) = (rise * (d * 0.5) / half, y1 - 0.42 * rise / half);
    // Its ridge runs across the front.
    gables(p, d * 0.5, g - 0.02, y1 - 0.02, w, log.tone(0.95));
    pitched(p, half, rise, yr, w + 0.7, Cover::Plank, wood(0x7A6450), trim, true);
    let z = d * 0.5 + r * 0.8;
    p.at(put(vec3(0.0, y0 - 0.05, 0.0)), |p| door(p, 0.0, z, 0.92, 1.76, wood(0xE0A832), trim));
    p.both(|p, e| window(p, e * 1.08, 1.02, z, 0.5, 0.62, trim, None, false));
    p.both(|p, e| p.at(spin(90.0 * e), |p| window(p, 0.0, 1.02, w * 0.5 + r * 0.8, 0.8, 0.7, trim, Some(wood(0xC24F36)), false)));
    chimney(p, vec3(-0.9, 2.3, -1.2), 1.15, Some(wood(0x9A978F)));
    p.lump(vec3(1.15, 0.06, d * 0.5 + 0.4), vec3(0.5, 0.16, 0.28), 4, 8, 0.15, 3, wood(0xF7FAFC));
    // Firewood stacked under the eave.
    p.near(|p| for q in 0..12 { let (a, b) = ((q % 4) as f32, (q / 4) as f32); p.at(put(vec3(-1.45 + a * 0.17 + 0.08 * (b % 2.0), 0.26 + b * 0.15, z - 0.05)), |p| p.rod(Vec3::ZERO, vec3(0.0, 0.0, 0.32), 0.08, 0.08, 7, wood(0xD9B184).tone(0.8 + 0.3 * chance(q, 5)))); });
}
/// A ridge tent of heavy canvas on poles, pegged out, its flap tied back.
pub(super) fn tent(p: &mut P) {
    let (half, d, y1, h) = (1.5, 3.4, 0.5, 2.35);
    let a = cloth(0xF2E3C0);
    let b = cloth(0xE0714A);
    p.span(vec3(-half - 0.05, 0.0, -d * 0.5 - 0.05), vec3(half + 0.05, 0.08, d * 0.5 + 0.05), 0.014, wood(0x9A8468));
    // Roof and low walls in one sheet each side, sagging between its poles.
    let n = if p.lod == 0 { 6 } else { 2 };
    p.both(|p, s| {
        let row = |x: f32, y: f32, sag: f32| (0..=n).map(|k| { let t = k as f32 / n as f32; vec3(s * (x - sag * 0.6 * (t * PI).sin()), y - sag * (t * PI).sin(), d * (t - 0.5)) }).collect::<Vec<_>>();
        let stripe = |k: usize| if n > 2 && (k == 0 || k == n - 1) { b } else if k % 2 == 0 { a } else { a.tone(0.95) };
        let mid = |t: f32, sag: f32| row(half * t, h + (y1 + 0.28 - h) * t, sag);
        let rows = if p.lod == 0 { vec![mid(0.0, 0.05), mid(0.35, 0.09), mid(0.7, 0.09), mid(1.0, 0.05)] } else { vec![mid(0.0, 0.04), mid(1.0, 0.04)] };
        p.sheet(&rows, vec3(s * 0.75, 0.66, 0.0), 0.03, stripe);
        p.sheet(&[row(half, y1 + 0.28, 0.05), row(half + 0.04, 0.06, 0.0)], Vec3::X * s, 0.026, |k| stripe(k).tone(0.92));
        for k in 0..3 { let z = d * (k as f32 * 0.42 - 0.42); p.keep(|p| if p.lod < 2 { p.rod(vec3(s * half, y1 + 0.24, z), vec3(s * (half + 0.42), 0.04, z * 1.06), 0.011, 0.011, 4, wood(c::ROPE)) }); p.near(|p| p.rod(vec3(s * (half + 0.4), 0.14, z * 1.06), vec3(s * (half + 0.46), 0.0, z * 1.06), 0.02, 0.012, 5, wood(0x9A7650))); }
    });
    // Its ends: shut behind; before, a dark way in between two flaps.
    let face = |z: f32, s: f32| vec![vec3(-half, 0.07, z), vec3(half, 0.07, z), vec3(half, y1 + 0.24, z), vec3(0.0, h - 0.06, z), vec3(-half, y1 + 0.24, z)].into_iter().map(|q| q + Vec3::Z * s).collect::<Vec<_>>();
    p.skinned(&[face(-d * 0.5 + 0.03, 0.0), face(-d * 0.5 + 0.03, 0.03)], |_, _| a.tone(0.9));
    p.skinned(&[face(d * 0.5 - 0.1, 0.0), face(d * 0.5 - 0.1, 0.03)], |_, _| wood(0x4A3C34));
    p.keep(|p| p.block(vec3(0.0, 1.35, d * 0.5 - 0.06), vec3(0.14, 0.18, 0.04), 0.0, lamp(c::LAMP)));
    p.both(|p, s| { let z = d * 0.5 - 0.02; p.sheet(&[vec![vec3(s * half, y1 + 0.24, z), vec3(s * 0.03, h - 0.06, z)], vec![vec3(s * half, 0.07, z), vec3(s * 0.66, 0.07, z + 0.12)]], Vec3::Z, 0.026, |_| b.tone(0.96)); });
    for z in [-d * 0.5 - 0.04, d * 0.5 + 0.05] { p.keep(|p| p.rod(vec3(0.0, 0.0, z), vec3(0.0, h + 0.2, z), 0.04, 0.035, 7, wood(0x9A7650))); p.ball(vec3(0.0, h + 0.22, z), Vec3::splat(0.06), 5, 8, b); }
    p.keep(|p| p.rod(vec3(0.0, h + 0.01, -d * 0.5 - 0.1), vec3(0.0, h + 0.01, d * 0.5 + 0.1), 0.035, 0.035, 6, wood(0x9A7650)));
    p.lump(vec3(-1.25, 0.06, -1.45), vec3(0.36, 0.12, 0.34), 4, 8, 0.15, 3, wood(0xF7FAFC));
}
