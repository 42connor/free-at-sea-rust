//! What a place lives by: power, water, food, and the gear that fetches and watches. Drawn facing +z.
//! What hangs in the sea (mussels, kelp, pens) hangs from the top of its cell; a wave float rides at `WATER` in the cell under
//! the deck; a drone dock stands on the deck's edge with its cradle let down to 5.5 m under it.
use super::*;
/// How high the still water stands in the cell under a raft's deck.
const WATER: f32 = H - fas_core::kit::DECK_Y;
pub(super) fn draw(p: &mut P, id: PartId, mark: u8) {
    match id {
        PartId::Solar => solar(p, mark),
        PartId::Wind => wind(p, mark),
        PartId::Wave => wave(p, mark),
        PartId::Battery => battery(p, mark),
        PartId::Desal => desal(p, mark),
        PartId::Tank => tank(p),
        PartId::Bed => bed(p, mark),
        PartId::Mussel => lines(p, mark, false),
        PartId::Kelp => lines(p, mark, true),
        PartId::Dock => dock(p, mark),
        PartId::Pen => pen(p, mark),
        PartId::Fueltank => fueltank(p),
        PartId::Mast => mast(p, mark),
        PartId::Beacon => beacon(p, mark),
        PartId::Labbench => labbench(p),
        PartId::Dredge => dredge(p),
        PartId::Crane => crane(p),
        PartId::Pump => pump(p),
        _ => {}
    }
}
/// A level round bar along x.
fn bar(p: &mut P, mid: Vec3, long: f32, r: f32, sides: u32, i: Ink) { p.rod(mid - Vec3::X * long * 0.5, mid + Vec3::X * long * 0.5, r, r, sides, i); }
/// A round thing with its axle along z, hub at `mid`.
fn facing(p: &mut P, mid: Vec3, f: impl FnOnce(&mut P)) { p.at(put(mid) * Mat4::from_rotation_x(PI / 2.0), f); }
fn solar(p: &mut P, mark: u8) {
    let lift = if mark >= 3 { 0.42 } else if mark == 2 { 0.12 } else { 0.0 };
    let (cells, frame) = match mark { 1 => (Ink::sheen(0x2C5596), wood(0xF1EEE4)), 2 => (Ink::sheen(0x1C2230), Ink::metal(0xC6CDD2)), _ => (Ink::sheen(0x232C4A), Ink::metal(0xE2E7EA)) };
    let steel = Ink::metal(c::GALV);
    if mark >= 3 { p.span(vec3(-0.68, 0.0, -0.68), vec3(0.68, 0.035, 0.68), 0.01, wood(0xF4F4F0)); } else { for s in [-0.52, 0.52] { p.block(vec3(0.0, 0.05, s), vec3(1.3, 0.1, 0.11), 0.016, wood(c::LARCH)); } }
    let m = put(vec3(0.0, 0.92 + lift, 0.0)) * Mat4::from_rotation_x(0.5);
    let at = |x: f32, z: f32| m.transform_point3(vec3(x, -0.04, z));
    if mark >= 3 {
        // It turns with the sun on a tube between two posts.
        p.both(|p, s| { p.beam(vec3(s * 0.5, 0.03, 0.0), vec3(s * 0.5, 0.86 + lift, 0.0), 0.1, 0.1, 0.015, steel); p.block(vec3(s * 0.5, 0.05, 0.0), vec3(0.24, 0.05, 0.24), 0.01, Ink::metal(c::GALV_DK)); });
        bar(p, vec3(0.0, 0.85 + lift, 0.0), 1.3, 0.045, 8, steel);
        p.drum(vec3(0.0, 0.66 + lift, 0.0), 0.075, 0.16, 8, wood(c::ORANGE));
        p.keep(|p| p.rod(vec3(0.0, 0.05, 0.3), at(0.0, 0.32), 0.022, 0.022, 6, steel));
    } else {
        p.both(|p, s| { for z in [0.52, -0.52] { let top = at(s * 0.52, z); p.keep(|p| p.beam(vec3(s * 0.52, 0.08, z), top, 0.055, 0.055, 0.01, steel)); } p.keep(|p| p.beam(vec3(s * 0.52, 0.12, 0.5), at(s * 0.52, -0.42), 0.03, 0.03, 0.0, steel.tone(0.85))); });
    }
    p.at(m, |p| {
        let (w, d) = (1.4, 1.42);
        p.block(Vec3::ZERO, vec3(w, 0.05, d), 0.012, frame);
        let (nx, nz) = match mark { 1 => (2, 2), 2 => (3, 2), _ => (2, 3) };
        let (sx, sz) = ((w - 0.05) / nx as f32, (d - 0.05) / nz as f32);
        for k in 0..nx * nz {
            let mid = vec3(-w * 0.5 + 0.025 + sx * ((k % nx) as f32 + 0.5), 0.02, -d * 0.5 + 0.025 + sz * ((k / nx) as f32 + 0.5));
            p.keep(|p| p.block(mid, vec3(sx - 0.035, 0.018, sz - 0.035), 0.0, cells.tone(0.9 + 0.2 * chance(k, 5))));
            p.near(|p| {
                let (cx, cz) = if mark == 1 { (3, 3) } else { (4, 4) };
                let line = Ink::sheen(if mark == 2 { 0x3E4656 } else { 0x8FA8D0 });
                for q in 1..cx { p.block(mid + vec3((q as f32 / cx as f32 - 0.5) * (sx - 0.035), 0.0096, 0.0), vec3(0.007, 0.002, sz - 0.04), 0.0, line); }
                for q in 1..cz { p.block(mid + vec3(0.0, 0.0096, (q as f32 / cz as f32 - 0.5) * (sz - 0.035)), vec3(sx - 0.04, 0.0019, 0.007), 0.0, line); }
            });
        }
        if mark >= 3 { p.block(vec3(0.0, -0.03, 0.0), vec3(w - 0.06, 0.012, d - 0.06), 0.0, Ink::sheen(0x5E7896)); }
    });
    // The box its wires go to.
    p.block(vec3(0.5, 0.28, -0.6), vec3(0.2, 0.28, 0.1), 0.014, if mark == 1 { wood(0xD9D5C8) } else { wood(0x3E4A55) });
    p.near(|p| { p.block(vec3(0.5, 0.32, -0.66), vec3(0.05, 0.05, 0.014), 0.0, glow(0x6BE08A)); p.tube(&[vec3(0.44, 0.15, -0.6), vec3(0.42, 0.07, -0.52), vec3(0.28, 0.12, -0.42), at(0.1, -0.2)], 5, |_| 0.012, wood(c::RUBBER)); });
}
/// A wind vane's blade of `long`, root at the origin, standing up in y, chord in x, pitched.
fn vane(p: &mut P, long: f32, i: Ink, tip: Ink) {
    let sec = |y: f32, w: f32, a: f32| { let (s, co) = a.sin_cos(); let q = |x: f32, z: f32| vec3(x * co - z * s, y, x * s + z * co); vec![q(-w * 0.3, 0.0), q(-w * 0.1, w * 0.07), q(w * 0.7, 0.0), q(-w * 0.1, -w * 0.11)] };
    let rows = [(0.03, 0.08, 0.6), (0.16, 0.17, 0.42), (0.6, 0.12, 0.2), (0.86, 0.085, 0.1), (1.0, 0.05, 0.05)].map(|(t, w, a)| sec(t * long, w * (long / 1.2).sqrt(), a));
    p.skinned(&rows, |r, _| if r >= 3 { tip } else { i });
}
fn wind(p: &mut P, mark: u8) {
    let white = wood(0xF1EEE6);
    let red = wood(c::RED);
    let dark = Ink::metal(c::GALV_DK);
    let top = [3.0, 4.3, 3.2][(mark - 1) as usize];
    p.drum(Vec3::ZERO, if mark == 1 { 0.3 } else { 0.38 }, 0.1, 10, wood(c::CONCRETE));
    p.drum(vec3(0.0, 0.1, 0.0), 0.2, 0.05, 10, dark);
    p.near(|p| for k in 0..6 { p.drum(around(k, 6, 0.155) + Vec3::Y * 0.14, 0.02, 0.035, 6, Ink::metal(c::GALV_LT)); });
    let mast = if mark == 1 { Ink::metal(c::GALV_LT) } else { white };
    let r = if mark == 1 { 0.05 } else { 0.085 };
    p.keep(|p| p.rod(vec3(0.0, 0.12, 0.0), vec3(0.0, top, 0.0), r, r * 0.65, 10, mast));
    if mark < 3 { p.four(0.62, 0.62, |p, q| { p.keep(|p| if p.lod < 2 { p.rod(vec3(0.0, top * 0.66, 0.0), q + Vec3::Y * 0.02, 0.008, 0.008, 4, dark) }); p.block(q + Vec3::Y * 0.03, vec3(0.09, 0.06, 0.09), 0.01, dark); }); }
    p.block(vec3(0.0, 0.62, 0.13), vec3(0.24, 0.34, 0.14), 0.016, wood(0x55626C));
    p.near(|p| p.block(vec3(0.05, 0.7, 0.203), vec3(0.04, 0.04, 0.01), 0.0, glow(0x6BE08A)));
    if mark < 3 {
        let k = if mark == 1 { 1.0 } else { 1.35 };
        p.at(put(vec3(0.0, top + 0.08 * k, 0.0)), |p| {
            facing(p, vec3(0.0, 0.0, -0.22 * k), |p| p.lathe(&[(0.04 * k, 0.0), (0.085 * k, 0.08 * k), (0.1 * k, 0.28 * k), (0.09 * k, 0.4 * k)], 10, if mark == 1 { wood(c::ORANGE) } else { white }));
            facing(p, vec3(0.0, 0.0, 0.19 * k), |p| p.lathe(&[(0.1 * k, 0.0), (0.085 * k, 0.07 * k), (0.03 * k, 0.15 * k)], 10, if mark == 1 { dark } else { red }));
            p.rod(vec3(0.0, 0.0, -0.18 * k), vec3(0.0, 0.0, -0.66 * k), 0.02, 0.016, 6, mast);
            p.prism(&[vec2(-0.5 * k, -0.03), vec2(-0.6 * k, 0.16 * k), vec2(-0.86 * k, 0.24 * k), vec2(-0.82 * k, -0.14 * k), vec2(-0.6 * k, -0.1 * k)], -0.012, 0.012, red);
            let n = if mark == 1 { 2 } else { 3 };
            for b in 0..n { p.at(put(vec3(0.0, 0.0, 0.23 * k)) * Mat4::from_rotation_z(b as f32 * TAU / n as f32 + 0.35), |p| vane(p, if mark == 1 { 1.0 } else { 1.45 }, white, if mark == 1 { wood(c::ORANGE) } else { red })); }
        });
    } else {
        // Three long blades wound about the mast: it takes the wind from anywhere.
        let (y0, y1, rr) = (1.5, 4.5, 0.62);
        p.drum(vec3(0.0, top - 0.02, 0.0), 0.12, 0.2, 10, dark);
        p.keep(|p| p.rod(vec3(0.0, top, 0.0), vec3(0.0, y1 + 0.18, 0.0), 0.05, 0.04, 8, Ink::metal(c::GALV_LT)));
        p.drum(vec3(0.0, y0 - 0.06, 0.0), 0.11, 0.12, 10, red);
        p.lathe(&[(0.09, y1 - 0.02), (0.09, y1 + 0.1), (0.03, y1 + 0.24)], 10, red);
        for b in 0..3 {
            let a0 = b as f32 * TAU / 3.0;
            let n = if p.lod == 0 { 9 } else if p.lod == 1 { 5 } else { 3 };
            let ring = |k: usize| { let t = k as f32 / n as f32; let a = a0 + t * 1.9; let (s, co) = a.sin_cos(); let out = vec3(co, 0.0, s); let on = vec3(-s, 0.0, co); let w = 0.13 + 0.07 * (t * PI).sin(); let o = out * rr * (0.72 + 0.28 * (t * PI).sin()) + Vec3::Y * (y0 + (y1 - y0) * t); vec![o - on * w, o - out * 0.02, o + on * w, o + out * 0.026] };
            p.skinned(&(0..=n).map(ring).collect::<Vec<_>>(), |r, _| if n > 3 && (r == 0 || r + 1 == n) { red } else { white });
            for t in [0.12f32, 0.88] { let a = a0 + t * 1.9; let y = y0 + (y1 - y0) * t; p.keep(|p| p.beam(Vec3::Y * y, vec3(a.cos(), 0.0, a.sin()) * rr * (0.72 + 0.28 * (t * PI).sin()) + Vec3::Y * y, 0.07, 0.03, 0.0, Ink::metal(c::GALV_LT))); }
        }
    }
}
/// Floats on hinged arms from a frame at the cell's back: the sea lifts them and a ram is pushed.
fn wave(p: &mut P, mark: u8) {
    let steel = Ink::metal(c::GALV);
    let dark = Ink::metal(c::GALV_DK);
    let yellow = Ink::sheen(c::YELLOW);
    p.both(|p, s| { p.keep(|p| p.beam(vec3(s * 0.6, 0.0, -0.66), vec3(s * 0.6, H - 0.42, -0.66), 0.12, 0.12, 0.014, steel)); p.beam(vec3(s * 0.6, 0.5, -0.62), vec3(s * 0.6, 2.4, -0.2), 0.08, 0.08, 0.0, steel.tone(0.85)); });
    for y in [0.5, H - 0.48] { p.block(vec3(0.0, y, -0.66), vec3(1.3, 0.12, 0.12), 0.014, steel); }
    bar(p, vec3(0.0, H - 0.5, -0.5), 1.34, 0.06, 10, dark);
    let float = |p: &mut P, x: f32, z: f32, w: f32, r: f32| {
        let pivot = vec3(x, H - 0.5, -0.5);
        let on = vec3(x, WATER + r * 0.75, z);
        p.keep(|p| p.beam(pivot, on, 0.1, 0.13, 0.016, steel.tone(1.1)));
        p.at(put(vec3(x, WATER, z)), |p| {
            let l: Vec<glam::Vec2> = (0..8).map(|k| { let a = PI + k as f32 / 7.0 * PI; vec2(a.cos() * r, a.sin() * r * 1.05) }).chain([vec2(r, r * 0.35), vec2(r * 0.8, r * 0.6), vec2(-r * 0.8, r * 0.6), vec2(-r, r * 0.35)]).collect();
            p.prism_by(&l, -w * 0.5, w * 0.5, |k| if (7..11).contains(&k) { yellow.tone(1.12) } else if (1..6).contains(&k) { Ink::sheen(0x9A4A30) } else { yellow }, yellow.tone(0.9));
            p.both(|p, s| p.block(vec3(s * w * 0.32, r * 0.62, 0.0), vec3(0.06, 0.05, r * 1.5), 0.0, dark));
            p.near(|p| p.both(|p, s| p.hoop(vec3(s * (w * 0.5 - 0.06), r * 0.66, r * 0.55), 0.05, 0.012, 10, dark)));
        });
        // The ram, its bright rod run out.
        let (a, b) = (vec3(x, 1.35, -0.6), pivot.lerp(on, 0.55));
        p.rod(a, a.lerp(b, 0.6), 0.055, 0.055, 8, wood(c::RED));
        p.keep(|p| p.rod(a.lerp(b, 0.55), b, 0.026, 0.026, 6, Ink::metal(0xDDE3E6)));
    };
    match mark {
        1 => float(p, 0.0, 0.3, 1.2, 0.38),
        2 => { float(p, -0.36, 0.12, 0.62, 0.34); float(p, 0.36, 0.34, 0.62, 0.38); }
        _ => {
            // An attenuator: a string of floats end to end, hinged, with a ram at every joint.
            float(p, -0.42, 0.22, 0.52, 0.36);
            float(p, 0.42, 0.22, 0.52, 0.36);
            for k in 0..4 {
                let z = 0.86 + k as f32 * 0.82;
                p.at(put(vec3(0.0, WATER + if k % 2 == 0 { 0.05 } else { -0.03 }, z)) * Mat4::from_rotation_x(if k % 2 == 0 { 0.07 } else { -0.07 }), |p| {
                    facing(p, vec3(0.0, 0.0, -0.34), |p| p.lathe(&[(0.16, 0.0), (0.27, 0.07), (0.27, 0.61), (0.16, 0.68)], 12, yellow.tone(1.0 - 0.06 * (k % 2) as f32)));
                    p.block(vec3(0.0, 0.26, 0.0), vec3(0.16, 0.06, 0.4), 0.012, dark);
                    p.both(|p, s| p.rod(vec3(s * 0.15, 0.08, 0.28), vec3(s * 0.15, 0.08, 0.54), 0.03, 0.03, 6, wood(c::RED)));
                    if k == 3 { p.rod(vec3(0.0, 0.25, 0.1), vec3(0.0, 0.8, 0.1), 0.02, 0.016, 6, dark); p.ball(vec3(0.0, 0.84, 0.1), Vec3::splat(0.05), 5, 8, lamp(0xFF7A50)); }
                });
            }
            p.keep(|p| p.beam(vec3(-0.42, WATER + 0.1, 0.5), vec3(0.42, WATER + 0.1, 0.5), 0.08, 0.08, 0.0, steel));
        }
    }
    p.block(vec3(0.0, H - 0.78, -0.72), vec3(0.44, 0.34, 0.06), 0.014, wood(0x55626C));
}
fn battery(p: &mut P, mark: u8) {
    let dark = wood(c::DARK);
    let light = |p: &mut P, at: Vec3, n: usize| p.near(|p| for k in 0..n { p.block(at + Vec3::X * k as f32 * 0.07, vec3(0.04, 0.025, 0.012), 0.0, glow(if k == 3 { 0xF2B23A } else { 0x6BE08A })); });
    match mark {
        1 => {
            // Lead cells in a timber rack, jumpered with heavy cable.
            let t = wood(c::LARCH);
            p.four(0.62, 0.36, |p, q| p.span(q - vec3(0.045, 0.0, 0.045), q + vec3(0.045, 1.18, 0.045), 0.012, t));
            for y in [0.16, 0.72] {
                p.span(vec3(-0.66, y - 0.06, -0.4), vec3(0.66, y, 0.4), 0.012, t.tone(0.88));
                for k in 0..4 {
                    let x = -0.45 + k as f32 * 0.3;
                    p.span(vec3(x - 0.125, y, -0.27), vec3(x + 0.125, y + 0.29, 0.27), 0.014, wood(if k % 2 == 0 { 0x4B545E } else { 0x414951 }));
                    p.span(vec3(x - 0.128, y + 0.23, -0.273), vec3(x + 0.128, y + 0.25, 0.273), 0.0, wood(c::YELLOW).tone(0.95));
                    p.both(|p, s| p.drum(vec3(x + s * 0.06, y + 0.285, 0.12), 0.022, 0.045, 6, wood(if s > 0.0 { c::RED } else { c::RUBBER })));
                    p.near(|p| if k < 3 { p.tube(&[vec3(x + 0.06, y + 0.31, 0.12), vec3(x + 0.12, y + 0.37, 0.12), vec3(x + 0.18, y + 0.37, 0.12), vec3(x + 0.24, y + 0.31, 0.12)], 5, |_| 0.014, wood(c::RED)); });
                }
            }
            p.span(vec3(-0.69, 1.18, -0.43), vec3(0.69, 1.24, 0.43), 0.014, Ink::metal(c::GALV));
            p.block(vec3(0.42, 1.05, 0.42), vec3(0.26, 0.2, 0.09), 0.012, wood(0xD9D5C8));
            light(p, vec3(0.34, 1.08, 0.47), 3);
        }
        _ => {
            let stack = |p: &mut P, x: f32, w: f32, rows: usize, i: Ink| {
                let h = 0.12 + rows as f32 * 0.3;
                p.span(vec3(x - w * 0.5, 0.06, -0.42), vec3(x + w * 0.5, h + 0.14, 0.4), 0.03, i);
                p.span(vec3(x - w * 0.5 + 0.04, 0.0, -0.38), vec3(x + w * 0.5 - 0.04, 0.07, 0.36), 0.0, dark);
                for r in 0..rows {
                    let y = 0.14 + r as f32 * 0.3;
                    p.span(vec3(x - w * 0.5 + 0.05, y, 0.38), vec3(x + w * 0.5 - 0.05, y + 0.265, 0.425), 0.012, i.tone(0.78));
                    p.near(|p| { p.both(|p, s| p.span(vec3(x + s * (w * 0.5 - 0.1) - 0.012, y + 0.06, 0.42), vec3(x + s * (w * 0.5 - 0.1) + 0.012, y + 0.2, 0.455), 0.006, Ink::metal(c::GALV_LT))); for q in 0..3 { p.span(vec3(x - w * 0.2, y + 0.06 + q as f32 * 0.035, 0.42), vec3(x + w * 0.06, y + 0.072 + q as f32 * 0.035, 0.432), 0.0, dark); } });
                    light(p, vec3(x + w * 0.5 - 0.3, y + 0.19, 0.43), 2);
                }
                p.span(vec3(x - w * 0.5 - 0.004, h + 0.03, -0.424), vec3(x + w * 0.5 + 0.004, h + 0.09, 0.404), 0.0, wood(0x4FA968));
            };
            if mark == 2 { stack(p, 0.0, 1.0, 5, wood(0xDDE0DC)); p.drum(vec3(0.0, 1.75, -0.02), 0.17, 0.05, 12, dark); p.near(|p| p.hoop(vec3(0.0, 1.8, -0.02), 0.13, 0.012, 14, Ink::metal(c::GALV))); }
            else {
                stack(p, -0.355, 0.68, 6, wood(0xE4E6E2)); stack(p, 0.355, 0.68, 6, wood(0xE4E6E2));
                p.both(|p, s| { p.drum(vec3(s * 0.355, 2.06, -0.02), 0.2, 0.07, 12, dark); p.near(|p| p.hoop(vec3(s * 0.355, 2.135, -0.02), 0.15, 0.012, 14, Ink::metal(c::GALV))); });
                p.keep(|p| p.tube(&[vec3(-0.5, 2.05, -0.3), vec3(-0.5, 2.24, -0.3), vec3(0.5, 2.24, -0.3), vec3(0.5, 2.05, -0.3)], 8, |_| 0.035, wood(c::ORANGE)));
            }
        }
    }
}
fn desal(p: &mut P, mark: u8) {
    pallet(p, 1.36, 1.2);
    let blue = wood(0x3B73A8);
    let steel = Ink::metal(c::GALV);
    let n = [2, 3, 5][(mark - 1) as usize];
    p.both(|p, s| p.beam(vec3(s * 0.42, 0.15, -0.3), vec3(s * 0.42, 0.5 + n as f32 * 0.31, -0.3), 0.08, 0.08, 0.012, steel));
    for k in 0..n {
        let y = 0.48 + k as f32 * 0.31;
        bar(p, vec3(0.0, y, -0.3 + 0.13), 1.16, 0.115, 12, wood(0xF0EEE6));
        p.both(|p, s| { bar(p, vec3(s * 0.585, y, -0.17), 0.09, 0.135, 12, blue); p.near(|p| bar(p, vec3(s * 0.64, y, -0.17), 0.06, 0.04, 8, Ink::metal(c::BRASS))); });
        p.near(|p| p.both(|p, s| p.at(put(vec3(s * 0.42, y, -0.17)) * Mat4::from_rotation_z(PI / 2.0), |p| p.hoop_of(Vec3::ZERO, 0.117, 0.01, 0.025, 12, 4, Ink::metal(c::GALV_DK)))));
        if k + 1 < n { let s = if k % 2 == 0 { 1.0 } else { -1.0 }; p.tube(&[vec3(s * 0.64, y, -0.17), vec3(s * 0.7, y + 0.06, -0.17), vec3(s * 0.7, y + 0.25, -0.17), vec3(s * 0.64, y + 0.31, -0.17)], 6, |_| 0.026, blue); }
    }
    // The pump and its motor, and a gauge that says how hard it pushes.
    bar(p, vec3(-0.3, 0.36, 0.34), 0.42, 0.13, 12, blue);
    p.near(|p| for k in 0..5 { p.at(put(vec3(-0.42 + k as f32 * 0.06, 0.36, 0.34)) * Mat4::from_rotation_z(PI / 2.0), |p| p.hoop_of(Vec3::ZERO, 0.132, 0.008, 0.01, 12, 4, blue.tone(0.75))); });
    bar(p, vec3(0.0, 0.36, 0.34), 0.2, 0.16, 12, Ink::metal(c::GALV_LT));
    p.block(vec3(-0.2, 0.19, 0.34), vec3(0.6, 0.08, 0.22), 0.01, Ink::metal(c::GALV_DK));
    p.keep(|p| p.tube(&[vec3(0.02, 0.48, 0.34), vec3(0.02, 0.62, 0.34), vec3(0.2, 0.66, 0.2), vec3(0.55, 0.52, 0.0), vec3(0.64, 0.48, -0.17)], 8, |_| 0.034, blue));
    facing(p, vec3(0.02, 0.62, 0.36), |p| { p.drum(Vec3::ZERO, 0.07, 0.04, 12, Ink::metal(c::BRASS)); p.near(|p| p.drum(Vec3::Y * 0.036, 0.056, 0.008, 12, wood(0xF6F2E6))); });
    if mark >= 2 { p.span(vec3(0.3, 0.15, 0.2), vec3(0.62, 1.05, 0.46), 0.02, wood(0xDDE0DC)); p.span(vec3(0.35, 0.72, 0.45), vec3(0.57, 0.95, 0.472), 0.006, wood(c::DARK)); p.near(|p| { p.span(vec3(0.37, 0.8, 0.47), vec3(0.5, 0.93, 0.478), 0.0, glow(0x58C4D8)); p.block(vec3(0.54, 0.76, 0.475), vec3(0.03, 0.03, 0.014), 0.0, glow(0x6BE08A)); }); }
    if mark >= 3 { p.at(put(vec3(-0.52, 0.15, 0.05)), |p| { p.lathe(&[(0.1, 0.0), (0.13, 0.05), (0.13, 1.5), (0.08, 1.64)], 12, blue.tone(1.2)); p.hoop_of(Vec3::Y * 0.4, 0.133, 0.012, 0.03, 12, 4, steel); p.hoop_of(Vec3::Y * 1.2, 0.133, 0.012, 0.03, 12, 4, steel); }); p.tube(&[vec3(-0.52, 1.76, 0.05), vec3(-0.52, 1.9, 0.0), vec3(-0.6, 1.86, -0.17), vec3(-0.64, 1.72, -0.17)], 6, |_| 0.03, blue); }
}
fn tank(p: &mut P) {
    for s in [-0.4, 0.0, 0.4] { p.block(vec3(0.0, 0.07, s), vec3(1.3, 0.14, 0.14), 0.016, wood(c::LARCH)); }
    let i = Ink::sheen(0x5E9BC4);
    let (r, y0, h) = (0.62, 0.14, 2.1);
    let mut l = vec![vec2(0.0, y0), vec2(r - 0.05, y0), vec2(r, y0 + 0.05)];
    for k in 0..4 { let y = y0 + 0.1 + k as f32 * 0.5; l.extend([vec2(r, y), vec2(r + 0.022, y + 0.05), vec2(r + 0.022, y + 0.12), vec2(r, y + 0.17)]); }
    l.extend([vec2(r, y0 + h - 0.1), vec2(r - 0.06, y0 + h), vec2(0.2, y0 + h + 0.13), vec2(0.0, y0 + h + 0.13)]);
    if p.lod > 0 { l = vec![vec2(0.0, y0), vec2(r, y0), vec2(r, y0 + h - 0.1), vec2(r - 0.06, y0 + h), vec2(0.2, y0 + h + 0.13), vec2(0.0, y0 + h + 0.13)]; }
    let fine = p.lod == 0;
    p.lathe_by(&l, 16, |k| if fine && k >= 3 && k < 19 && (k - 3) % 4 != 3 { i.tone(1.16) } else { i });
    p.drum(vec3(0.0, y0 + h + 0.1, 0.0), 0.2, 0.09, 12, wood(c::DARK));
    let b = Ink::metal(c::BRASS);
    p.rod(vec3(0.0, 0.5, r - 0.03), vec3(0.0, 0.5, r + 0.13), 0.03, 0.03, 8, b);
    p.keep(|p| p.rod(vec3(0.0, 0.5, r + 0.1), vec3(0.0, 0.42, r + 0.12), 0.024, 0.02, 6, b));
    p.near(|p| { p.rod(vec3(-0.05, 0.55, r + 0.08), vec3(0.05, 0.55, r + 0.08), 0.012, 0.012, 6, wood(c::RED)); p.rod(vec3(0.0, 0.5, r + 0.08), vec3(0.0, 0.55, r + 0.08), 0.01, 0.01, 6, b); });
    // A sight glass up the side.
    p.span(vec3(0.2, 0.5, r - 0.05), vec3(0.26, 1.95, r + 0.02), 0.0, wood(0xF1EEE4));
    p.near(|p| p.span(vec3(0.215, 0.55, r), vec3(0.245, 1.5, r + 0.027), 0.0, Ink::sheen(0x2F79B5)));
    p.keep(|p| if p.lod < 2 { p.tube(&[vec3(-0.45, y0 + h - 0.12, -0.45), vec3(-0.53, y0 + h - 0.2, -0.53), vec3(-0.53, 0.3, -0.53), vec3(-0.53, 0.0, -0.53)], 6, |_| 0.03, wood(0xF1EEE4)) });
}
/// A head of lettuce or chard.
fn greens(p: &mut P, at: Vec3, r: f32, n: usize) { let (a, b) = [(c::LEAF_DK, c::LEAF_LT), (c::LEAF, 0xC3DB7A), (0x6B3A44, 0xA9535E)][if n % 5 == 2 { 2 } else { n % 2 }]; if p.lod > 1 { p.lump(at + Vec3::Y * r * 0.35, vec3(r, r * 0.6, r), 3, 5, 0.1, 1, leaf(b).tone(0.9)); return; } tuft(p, at, r, r * 0.95, if p.lod == 0 { 5 } else { 8 }, leaf(a), leaf(b)); if p.lod == 0 { tuft(p, at + Vec3::Y * r * 0.15, r * 0.55, r * 1.1, 3, leaf(a), leaf(b).tone(1.12)); } }
fn bed(p: &mut P, mark: u8) {
    let white = wood(0xF1EEE4);
    let steel = Ink::metal(c::GALV);
    match mark {
        1 => {
            p.four(0.6, 0.42, |p, q| p.beam(q, q + Vec3::Y * if q.z < 0.0 { 1.75 } else { 1.15 }, 0.05, 0.05, 0.01, wood(c::LARCH)));
            for (y, z) in [(0.5, 0.14), (1.1, -0.14)] {
                p.span(vec3(-0.68, y - 0.1, z - 0.28), vec3(0.68, y + 0.1, z + 0.28), 0.02, white);
                p.span(vec3(-0.64, y + 0.06, z - 0.24), vec3(0.64, y + 0.112, z + 0.24), 0.0, wood(c::SOIL));
                for k in 0..if p.lod == 2 { 3 } else { 4 } { let m = if p.lod == 2 { 0.44 } else { 0.32 }; greens(p, vec3((k as f32 - if p.lod == 2 { 1.0 } else { 1.5 }) * m, y + 0.1, z + if k % 2 == 0 { 0.08 } else { -0.08 }), 0.17, k + (y * 4.0) as usize); }
            }
            p.span(vec3(-0.64, 1.72, -0.5), vec3(0.64, 1.8, -0.34), 0.012, steel);
            p.span(vec3(-0.6, 1.695, -0.48), vec3(0.6, 1.722, -0.36), 0.0, lamp(0xFFE2C8));
        }
        2 => {
            // Film of water down sloped gutters, three high.
            p.both(|p, s| { p.keep(|p| { p.beam(vec3(s * 0.6, 0.0, 0.55), vec3(s * 0.6, 2.1, -0.4), 0.06, 0.06, 0.01, steel); p.beam(vec3(s * 0.6, 0.0, -0.55), vec3(s * 0.6, 2.1, -0.4), 0.06, 0.06, 0.01, steel); }); });
            for r in 0..4 { let t = r as f32 / 3.0; let (y, z) = (0.5 + 1.35 * t, 0.42 - 0.62 * t);
                p.beam(vec3(-0.7, y + 0.03, z), vec3(0.7, y - 0.03, z), 0.17, 0.11, 0.02, white);
                for k in 0..if p.lod == 2 { 3 } else { 5 } { let x = if p.lod == 2 { (k as f32 - 1.0) * 0.45 } else { (k as f32 - 2.0) * 0.27 }; greens(p, vec3(x, y + 0.055 - x * 0.04, z), 0.145, k + r); }
                p.near(|p| if r > 0 { let s = if r % 2 == 0 { 1.0 } else { -1.0 }; p.tube(&[vec3(s * 0.7, y, z), vec3(s * 0.74, y - 0.1, z + 0.05), vec3(s * 0.74, y - 0.36, z + 0.17), vec3(s * 0.7, y - 0.45, z + 0.2)], 5, |_| 0.018, wood(0x3B73A8)); });
            }
            p.span(vec3(-0.42, 0.0, -0.36), vec3(0.42, 0.34, 0.1), 0.03, wood(0x3B73A8));
        }
        _ => {
            // Towers of greens about a tank, under a ring of light.
            p.drum(Vec3::ZERO, 0.64, 0.3, 14, wood(0x3B73A8));
            p.drum(vec3(0.0, 0.3, 0.0), 0.6, 0.05, 14, white);
            p.four(0.31, 0.31, |p, q| {
                p.drum(q + Vec3::Y * 0.34, 0.1, 1.9, if p.lod > 1 { 4 } else { 6 }, white);
                let salt = (q.x > 0.0) as usize * 2 + (q.z > 0.0) as usize;
                p.keep(|p| for r in 0..if p.lod == 0 { 4 } else if p.lod == 1 { 2 } else { 1 } {
                    if p.lod > 0 { p.lump(q + Vec3::Y * if p.lod > 1 { 1.2 } else { 0.8 + 0.8 * r as f32 }, vec3(0.22, if p.lod > 1 { 0.7 } else { 0.22 }, 0.22), 3, 5, 0.12, r as u32, leaf(if r == 1 { 0xA9535E } else { c::LEAF_LT })); continue; }
                    for k in 0..2 { let d = spin(r as f32 * 70.0 + salt as f32 * 25.0).transform_vector3(around(k, 2, 0.12)); let (a, b) = if (r + k + salt) % 5 == 0 { (0x6B3A44, 0xA9535E) } else { (c::LEAF, 0xC3DB7A) }; tuft(p, q + d + Vec3::Y * (0.55 + 0.45 * r as f32), 0.17, 0.15, 3, leaf(a), leaf(b)); }
                });
            });
            p.keep(|p| p.rod(vec3(0.0, 0.3, 0.0), vec3(0.0, 2.5, 0.0), 0.04, 0.04, 8, steel));
            p.hoop_of(vec3(0.0, 2.45, 0.0), 0.52, 0.05, 0.035, 18, 6, lamp(0xFFE2C8));
            p.keep(|p| for k in 0..4 { p.rod(vec3(0.0, 2.5, 0.0), around(k, 4, 0.5) + Vec3::Y * 2.47, 0.014, 0.014, 4, steel); });
        }
    }
}
fn float_ball(p: &mut P, at: Vec3, r: f32, i: Ink) { p.ball(at, vec3(r, r * 0.92, r), 6, 10, i); p.near(|p| p.hoop_of(at, r * 0.98, 0.012, 0.035, 12, 4, i.tone(0.7))); }
/// Lines hung with mussels or with sugar kelp: one, then two, then a raft of three.
fn lines(p: &mut P, mark: u8, kelp: bool) {
    let rope = wood(c::ROPE);
    let orange = Ink::sheen(c::ORANGE);
    let top = H - 0.34;
    let zs: &[f32] = match mark { 1 => &[0.0], 2 => &[-0.3, 0.3], _ => &[-0.5, 0.0, 0.5] };
    for (l, z) in zs.iter().enumerate() {
        p.keep(|p| p.rope(vec3(-0.75, top, *z), vec3(0.75, top, *z), 0.05, 0.022, rope));
        if mark < 3 { for x in if l == 0 { [-0.45, 0.45] } else { [-0.2, 0.6] } { float_ball(p, vec3(x, H - 0.2, *z), 0.17, orange); } }
        let n = if kelp { 5 } else { 4 };
        for k in 0..n {
            let x = (k as f32 - (n - 1) as f32 * 0.5) * 1.3 / n as f32;
            let salt = (l * 7 + k) as u32;
            if kelp { for m in 0..if p.lod == 0 { 3 } else { 2 } {
                let long = 1.5 + 0.95 * chance(k + m * 5, salt);
                let a = chance(k * 3 + m, salt + 1) * 6.0;
                let across = vec3(a.cos(), 0.0, a.sin());
                let side = across.cross(Vec3::Y) * 0.22;
                let at = vec3(x, top - 0.05, *z);
                let line: Vec<(Vec3, f32)> = [(0.0, 0.015), (0.08, 0.075), (0.3, 0.115), (0.55, 0.12), (0.8, 0.085), (1.0, 0.01)].iter().enumerate().map(|(j, (t, w))| (at - Vec3::Y * long * *t + side * ((*t * 5.0 + a).sin() * *t) + across * 0.05 * if j % 2 == 0 { *t } else { -*t }, *w * if p.lod > 0 { 1.4 } else { 1.0 })).collect();
                p.keep(|p| p.blade(&line, across, 0.25, Ink::new(0x6B5A1E, fas_draw::Mat::Weed).sway(0.3), Ink::new(if (k + m) % 2 == 0 { 0xA8962F } else { 0x8B8A2C }, fas_draw::Mat::Weed).sway(0.9)));
            } } else {
                let long = 2.0 + 0.3 * chance(k, salt);
                p.keep(|p| p.rod(vec3(x, top, *z), vec3(x, top - long, *z), 0.014, 0.014, 4, rope.tone(0.8)));
                let b = if p.lod == 0 { if mark == 1 { 7 } else { 5 } } else { 3 };
                for j in 0..b { let t = (j as f32 + 0.5) / b as f32; let r = 0.1 + 0.035 * chance(j, salt); p.lump(vec3(x + 0.02 * (j as f32 * 2.1).sin(), top - 0.1 - (long - 0.15) * t, *z + 0.02 * (j as f32 * 1.3).cos()), vec3(r, long / b as f32 * 0.58, r), 3, 6, 0.3, salt * 9 + j as u32, Ink::sheen(if j % 3 == 1 { 0x3C4A78 } else { 0x2A3358 })); }
                p.near(|p| p.ball(vec3(x, top - long - 0.04, *z), Vec3::splat(0.05), 4, 6, wood(c::STONE)));
            }
        }
    }
    if mark >= 3 {
        // A raft over them: timber across two long floats.
        p.both(|p, s| { p.keep(|p| p.rod(vec3(-0.74, H - 0.17, s * 0.6), vec3(0.74, H - 0.17, s * 0.6), 0.13, 0.13, 10, Ink::sheen(0x4379AC))); for x in [-0.5, 0.5] { p.near(|p| p.at(put(vec3(x, H - 0.17, s * 0.6)) * Mat4::from_rotation_z(PI / 2.0), |p| p.hoop_of(Vec3::ZERO, 0.132, 0.01, 0.03, 10, 4, wood(c::DARK)))); } });
        for x in [-0.56, 0.0, 0.56] { p.block(vec3(x, H - 0.03, 0.0), vec3(0.14, 0.06, 1.46), 0.012, wood(c::DRIFT)); }
    }
}
fn pen(p: &mut P, mark: u8) {
    let (r, top, foot) = (0.64, H - 0.16, 0.35);
    let net = wood(if mark >= 2 { 0x3A5C58 } else { 0x57706A });
    let n = if p.lod == 0 { if mark == 2 { 4 } else { 5 } } else { 2 };
    let cord = if p.lod == 0 { 0.011 } else { 0.02 };
    let walls = |p: &mut P, r: f32, foot: f32, i: Ink| p.keep(|p| p.veneer(|p| {
        for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| {
            for k in 0..n { let x = (k as f32 / n as f32 * 2.0 - 1.0) * r; p.cord(vec3(x, foot, r), vec3(x, top, r), Vec3::Z, cord * 1.3, i); }
            for k in 0..n + 2 { let y = foot + (top - foot) * k as f32 / (n + 2) as f32; p.cord(vec3(-r, y, r), vec3(r, y, r), Vec3::Z, cord * 1.3, i.tone(0.9)); }
        }); }
        for k in 1..n { let x = (k as f32 / n as f32 * 2.0 - 1.0) * r; p.cord(vec3(x, foot, -r), vec3(x, foot, r), Vec3::Y, cord * 1.3, i); p.cord(vec3(-r, foot, x), vec3(r, foot, x), Vec3::Y, cord * 1.3, i); }
    }));
    if p.lod < 2 { walls(p, r, foot, net); if mark == 2 && p.lod == 0 { walls(p, r * 0.84, foot + 0.18, net.tone(1.35)); } }
    // The collar: pipes that float, tied at the corners.
    let pipe = Ink::sheen(if mark == 3 { 0x3C4248 } else { c::ORANGE });
    let ring = |p: &mut P, r: f32, t: f32, y: f32, i: Ink| p.keep(|p| { for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| bar(p, vec3(0.0, y, r), 2.0 * r, t, 10, i)); } p.four(r, r, |p, q| p.ball(q + Vec3::Y * y, Vec3::splat(t * 1.02), 6, 8, i)); });
    ring(p, r, 0.095, top, pipe);
    if mark >= 2 { ring(p, r * 0.76, 0.07, top, pipe.tone(0.85)); p.four(r * 0.88, r * 0.88, |p, q| p.at(put(q + Vec3::Y * (top + 0.02)) * spin(45.0), |p| p.block(Vec3::ZERO, vec3(0.1, 0.22, 0.3), 0.012, wood(c::DARK)))); }
    if mark >= 3 {
        let s = Ink::metal(c::GALV_LT);
        p.four(r, r, |p, q| p.keep(|p| p.rod(q + Vec3::Y * 0.12, q + Vec3::Y * (H + 0.7), 0.04, 0.04, 8, s)));
        for y in [0.14, 1.4] { ring(p, r, 0.032, y, s); }
        ring(p, r, 0.026, H + 0.68, s);
        for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| { p.rod(vec3(-r, 0.14, r), vec3(r, 1.4, r), 0.02, 0.02, 5, s.tone(0.85)); p.rod(vec3(r, 1.4, r), vec3(-r, top, r), 0.02, 0.02, 5, s.tone(0.85)); }); }
        p.drum(vec3(0.0, H - 0.1, 0.0), 0.2, 0.42, 10, wood(c::YELLOW));
        p.keep(|p| p.rod(vec3(-r, H - 0.02, 0.0), vec3(r, H - 0.02, 0.0), 0.028, 0.028, 6, s));
    } else { p.four(r, r, |p, q| p.lump(q + Vec3::Y * (foot - 0.06), Vec3::splat(0.08), 3, 6, 0.15, 2, wood(c::STONE))); }
    // The fish, going round.
    for k in 0..if p.lod == 0 { 4 + mark as usize * 2 } else { 4 } {
        let a = k as f32 * 2.4;
        let at = vec3(a.cos() * 0.36, 0.8 + 1.5 * chance(k, 4), a.sin() * 0.36);
        p.at(put(at) * Mat4::from_rotation_y(-a - PI / 2.0), |p| p.keep(|p| { let i = Ink::sheen(if k % 2 == 0 { 0xA7B6C2 } else { 0x7B8FA2 }); p.ball(Vec3::ZERO, vec3(0.17, 0.06, 0.035), 4, 6, i); if p.lod < 2 { p.prism(&[vec2(-0.006, 0.0), vec2(0.006, 0.0), vec2(0.004, 0.055), vec2(-0.004, 0.055)], -0.22, -0.15, i.tone(0.8)); p.prism(&[vec2(-0.006, 0.0), vec2(0.006, 0.0), vec2(0.004, -0.055), vec2(-0.004, -0.055)], -0.22, -0.15, i.tone(0.8)); } }));
    }
}
/// A gantry over the water's edge and a cradle let down under it, where builder drones hang to charge.
fn dock(p: &mut P, mark: u8) {
    let (r, top, foot) = (0.6, 2.4, -5.5);
    let steel = Ink::metal(c::GALV);
    let dark = Ink::metal(c::GALV_DK);
    let yellow = wood(c::YELLOW);
    p.four(r, r, |p, q| p.keep(|p| p.beam(q + Vec3::Y * foot, q + Vec3::Y * top, 0.1, 0.1, 0.014, steel)));
    for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| {
        p.keep(|p| p.block(vec3(0.0, top, r), vec3(2.0 * r + 0.14, 0.16, 0.14), 0.02, yellow));
        p.keep(|p| p.block(vec3(0.0, foot, r), vec3(2.0 * r + 0.14, 0.14, 0.14), 0.0, dark));
        p.block(vec3(0.0, -0.42, r), vec3(2.0 * r, 0.08, 0.08), 0.0, steel);
        if a % 2 == 1 { for k in 0..3 { let y = foot + k as f32 * 1.7; let s = if k % 2 == 0 { 1.0 } else { -1.0 }; p.beam(vec3(-s * r, y, r), vec3(s * r, y + 1.7, r), 0.05, 0.05, 0.0, steel.tone(0.85)); } p.beam(vec3(r, 1.6, r), vec3(0.1, top, r), 0.06, 0.06, 0.0, steel); p.beam(vec3(-r, 1.6, r), vec3(-0.1, top, r), 0.06, 0.06, 0.0, steel); }
        p.near(|p| if a % 2 == 0 { for k in 0..4 { p.at(put(vec3(-0.42 + k as f32 * 0.28, top, r + 0.0705)) * Mat4::from_rotation_z(-0.5), |p| p.block(Vec3::ZERO, vec3(0.06, 0.15, 0.005), 0.0, wood(c::DARK))); } });
    }); }
    // The winches, and the wires down.
    let wires: &[f32] = if mark == 1 { &[0.0] } else { &[-0.3, 0.3] };
    p.keep(|p| p.block(vec3(0.0, top, 0.0), vec3(2.0 * r, 0.13, 0.13), 0.02, yellow));
    for x in wires { p.at(put(vec3(*x, top + 0.2, 0.0)), |p| { bar(p, Vec3::ZERO, 0.28, 0.1, 10, wood(c::ROPE)); p.both(|p, s| bar(p, vec3(s * 0.15, 0.0, 0.0), 0.03, 0.15, 10, dark)); p.block(vec3(0.0, 0.0, -0.2), vec3(0.22, 0.18, 0.2), 0.02, wood(0x55626C)); }); p.keep(|p| if p.lod < 2 { p.rod(vec3(*x, foot + 0.6, 0.0), vec3(*x, top + 0.15, 0.0), 0.014, 0.014, 5, dark) }); }
    // The cradle's charging bars, and drones asleep on them.
    for y in [0.0, if mark >= 2 { 1.5 } else { 0.0 }] {
        p.keep(|p| { p.block(vec3(0.0, foot + 0.6 + y, 0.0), vec3(2.0 * r, 0.07, 0.07), 0.0, Ink::metal(c::BRASS)); p.block(vec3(0.0, foot + 0.56 + y, 0.0), vec3(0.07, 0.07, 2.0 * r), 0.0, Ink::metal(c::BRASS)); });
        p.four(0.3, 0.3, |p, q| p.at(put(q + Vec3::Y * (foot + 0.3 + y)), |p| { p.block(Vec3::ZERO, vec3(0.34, 0.2, 0.24), 0.04, Ink::sheen(c::YELLOW)); p.block(vec3(0.0, -0.11, 0.0), vec3(0.36, 0.04, 0.26), 0.0, wood(c::DARK)); p.near(|p| p.block(vec3(0.0, 0.02, 0.121), vec3(0.09, 0.06, 0.01), 0.0, glow(0x8FE0F0))); }));
        if mark == 1 { break; }
    }
    // The cabinet on the deck.
    p.span(vec3(-0.52, 0.0, -0.52), vec3(-0.06, 0.95, -0.2), 0.02, wood(0xDDE0DC));
    p.span(vec3(-0.48, 0.08, -0.205), vec3(-0.1, 0.86, -0.185), 0.006, wood(0xB9C0C0));
    p.near(|p| { for k in 0..4 { p.span(vec3(-0.43, 0.2 + k as f32 * 0.05, -0.19), vec3(-0.15, 0.22 + k as f32 * 0.05, -0.178), 0.0, wood(c::DARK)); } p.block(vec3(-0.18, 0.72, -0.18), vec3(0.05, 0.05, 0.02), 0.0, glow(0x6BE08A)); });
    p.ball(vec3(-0.29, 1.01, -0.36), vec3(0.06, 0.08, 0.06), 5, 8, lamp(0xFFB45A));
    if mark >= 3 {
        // A hangar's roof, and its sides boarded with sheet.
        let sheet = wood(0xE4E6E2);
        let (a, b) = (vec2(0.82, top + 0.42), vec2(0.0, top + 0.86));
        for s in [1.0, -1.0] { p.prism(&[vec2(0.0, b.y), vec2(s * a.x, a.y), vec2(s * a.x, a.y + 0.07), vec2(0.0, b.y + 0.08)], -0.8, 0.8, yellow.tone(if s > 0.0 { 1.0 } else { 0.94 })); }
        p.near(|p| for k in 0..7 { let x = -0.72 + k as f32 * 0.24; for s in [1.0, -1.0] { p.prism(&[vec2(0.0, b.y + 0.075), vec2(s * a.x, a.y + 0.065), vec2(s * a.x, a.y + 0.095), vec2(0.0, b.y + 0.105)], x - 0.03, x + 0.03, yellow.tone(0.85)); } });
        p.four(r, r, |p, q| p.keep(|p| p.beam(q + Vec3::Y * top, q + Vec3::Y * (top + 0.5), 0.08, 0.08, 0.0, steel)));
        p.both(|p, s| { p.prism(&[vec2(-0.7, 1.15), vec2(0.7, 1.15), vec2(0.7, a.y + 0.05), vec2(0.0, b.y), vec2(-0.7, a.y + 0.05)], s * (r + 0.05) - 0.02, s * (r + 0.05) + 0.02, sheet); p.near(|p| for k in 0..5 { let z = -0.56 + k as f32 * 0.28; p.span(vec3(s * (r + 0.07) - 0.012, 1.2, z - 0.02), vec3(s * (r + 0.07) + 0.012, a.y, z + 0.02), 0.0, sheet.tone(0.8)); }); });
        p.span(vec3(-0.5, top - 0.14, 0.2), vec3(0.5, top - 0.08, 0.34), 0.0, lamp(0xFFE2B0));
    }
}
fn fueltank(p: &mut P) {
    p.span(vec3(-0.68, 0.0, -0.64), vec3(0.68, 0.1, 0.5), 0.02, wood(c::CONCRETE));
    p.span(vec3(-0.62, 0.095, -0.58), vec3(0.62, 0.105, 0.44), 0.0, wood(c::CONCRETE).tone(0.7));
    let red = Ink::sheen(0xC8503C);
    let (y, z, r) = (0.78, -0.14, 0.43);
    for x in [-0.36, 0.36] { p.prism(&[vec2(z - 0.36, 0.1), vec2(z - 0.4, 0.62), vec2(z + 0.4, 0.62), vec2(z + 0.36, 0.1)], x - 0.05, x + 0.05, Ink::metal(c::GALV_DK)); }
    p.at(put(vec3(-0.66, y, z)) * Mat4::from_rotation_z(-PI / 2.0), |p| {
        p.lathe(&[(0.2, 0.0), (0.36, 0.05), (r, 0.14), (r, 1.18), (0.36, 1.27), (0.2, 1.32)], 16, red);
        for k in [0.2, 0.66, 1.12] { p.hoop_of(vec3(0.0, k, 0.0), r, 0.014, 0.035, 16, 4, wood(0xF1EEE4)); }
    });
    p.drum(vec3(-0.3, y + r - 0.03, z), 0.1, 0.1, 10, Ink::metal(c::GALV_DK));
    p.keep(|p| p.rod(vec3(0.1, y + r - 0.03, z), vec3(0.1, y + r + 0.26, z), 0.025, 0.025, 6, Ink::metal(c::GALV)));
    p.ball(vec3(0.1, y + r + 0.27, z), vec3(0.05, 0.035, 0.05), 4, 8, Ink::metal(c::GALV_DK));
    // The pump, its hose and nozzle.
    p.span(vec3(0.3, 0.1, 0.34), vec3(0.66, 1.12, 0.62), 0.03, wood(0xF1EEE4));
    p.span(vec3(0.3, 1.1, 0.33), vec3(0.66, 1.24, 0.63), 0.03, red);
    p.span(vec3(0.35, 0.78, 0.61), vec3(0.61, 1.02, 0.635), 0.006, wood(c::DARK));
    p.near(|p| { for k in 0..3 { p.span(vec3(0.38 + k as f32 * 0.075, 0.86, 0.63), vec3(0.44 + k as f32 * 0.075, 0.97, 0.642), 0.0, wood(0xF6F2E6)); } p.prism(&[vec2(0.62, 0.45), vec2(0.634, 0.45), vec2(0.634, 0.65), vec2(0.62, 0.65)], 0.42, 0.54, wood(c::YELLOW)); });
    // The hose, coiled on its hook.
    p.at(put(vec3(0.275, 0.5, 0.48)) * Mat4::from_rotation_z(PI / 2.0), |p| for k in 0..3 { p.hoop(vec3(0.0, 0.012 * k as f32, 0.0), 0.17 - 0.03 * k as f32, 0.02, 14, wood(c::RUBBER).tone(1.5 + 0.2 * k as f32)); });
    p.block(vec3(0.275, 0.76, 0.54), vec3(0.05, 0.14, 0.06), 0.01, wood(c::DARK));
}
/// A whip on a box; a lattice, guyed; the lattice with a dish.
fn mast(p: &mut P, mark: u8) {
    let red = wood(0xD0503E);
    let white = wood(0xF1EEE6);
    let dark = Ink::metal(c::GALV_DK);
    let top = [4.4, 6.2, 7.6][(mark - 1) as usize];
    p.block(vec3(0.0, 0.05, 0.0), vec3(0.5, 0.1, 0.5), 0.02, wood(c::CONCRETE));
    p.four(0.64, 0.64, |p, q| { p.block(q + Vec3::Y * 0.04, vec3(0.1, 0.08, 0.1), 0.01, dark); p.keep(|p| if p.lod < 2 { p.rod(q + Vec3::Y * 0.06, vec3(0.0, top * 0.7, 0.0), 0.008, 0.008, 4, dark) }); });
    if mark == 1 {
        for k in 0..4 { let (a, b) = (0.1 + (top - 1.4) * k as f32 / 4.0, 0.1 + (top - 1.4) * (k + 1) as f32 / 4.0); p.keep(|p| p.rod(vec3(0.0, a, 0.0), vec3(0.0, b, 0.0), 0.05 - k as f32 * 0.005, 0.05 - k as f32 * 0.005, 8, if k % 2 == 0 { red } else { white })); }
        p.keep(|p| p.rod(vec3(0.0, top - 1.3, 0.0), vec3(0.0, top, 0.0), 0.02, 0.01, 5, Ink::metal(c::GALV_LT)));
        p.block(vec3(0.0, top - 1.3, 0.0), vec3(0.14, 0.14, 0.14), 0.015, dark);
    } else {
        let n = if mark == 2 { 9 } else { 11 };
        let foot = if mark == 2 { 0.17 } else { 0.24 };
        let wide = |t: f32| foot * (1.0 - 0.55 * t);
        let at = |k: usize, j: usize| { let t = j as f32 / n as f32; around(k, 3, wide(t)) + Vec3::Y * (0.1 + (top - 0.1) * t) };
        let legs = if p.lod == 0 { 4 } else { 2 };
        for k in 0..3 { for s in 0..legs { let (a, b) = (at(k, n * s / legs), at(k, n * (s + 1) / legs)); p.keep(|p| p.beam(a, b, 0.035, 0.035, 0.0, if s % 2 == 0 { red } else { white })); } }
        if p.lod < 2 { for j in 0..n { if p.lod == 1 && j % 2 == 1 { continue; } for k in 0..3 { let i = if j * 4 / n % 2 == 0 { red } else { white }; p.keep(|p| p.beam(at(k, j), at((k + 1) % 3, j + 1), 0.02, 0.02, 0.0, i.tone(0.9))); } } }
        for (y, w) in [(top * 0.82, 1.1), (top * 0.92, 0.7)] { p.keep(|p| { p.block(vec3(0.0, y, 0.0), vec3(w, 0.035, 0.035), 0.0, Ink::metal(c::GALV_LT)); p.both(|p, s| p.rod(vec3(s * w * 0.48, y - 0.25, 0.0), vec3(s * w * 0.48, y + 0.35, 0.0), 0.014, 0.014, 5, Ink::metal(c::GALV_LT))); }); }
        p.keep(|p| p.rod(vec3(0.0, top, 0.0), vec3(0.0, top + 0.9, 0.0), 0.02, 0.01, 5, Ink::metal(c::GALV_LT)));
    }
    if mark >= 3 {
        p.at(put(vec3(0.0, top * 0.56, 0.2)) * Mat4::from_rotation_x(1.25), |p| {
            p.lathe(&[(0.06, 0.0), (0.3, 0.07), (0.52, 0.22), (0.56, 0.3), (0.5, 0.25), (0.28, 0.11), (0.05, 0.05)], 18, white);
            p.keep(|p| for k in 0..3 { p.rod(around(k, 3, 0.48) + Vec3::Y * 0.24, vec3(0.0, 0.56, 0.0), 0.01, 0.01, 4, dark); });
            p.drum(vec3(0.0, 0.5, 0.0), 0.05, 0.1, 8, red);
        });
        p.drum(vec3(0.0, top * 0.36, 0.2), 0.16, 0.22, 10, wood(0xDDE0DC));
    }
    p.ball(vec3(0.0, top + if mark == 1 { 0.02 } else { 0.92 }, 0.0), Vec3::splat(0.055), 5, 8, lamp(0xFF6A50));
    // The set, in its box.
    p.span(vec3(-0.3, 0.1, 0.3), vec3(0.3, 0.78, 0.62), 0.024, wood(0xCFD6CB));
    p.span(vec3(-0.34, 0.77, 0.27), vec3(0.34, 0.83, 0.66), 0.014, Ink::metal(c::GALV_DK));
    p.span(vec3(-0.24, 0.46, 0.61), vec3(0.06, 0.7, 0.632), 0.004, wood(c::DARK));
    p.near(|p| { p.span(vec3(-0.22, 0.56, 0.63), vec3(0.04, 0.66, 0.638), 0.0, glow(0xE9B65A)); for k in 0..3 { facing(p, vec3(-0.19 + k as f32 * 0.1, 0.51, 0.63), |p| p.drum(Vec3::ZERO, 0.022, 0.025, 8, Ink::metal(c::BRASS))); } for k in 0..4 { p.span(vec3(0.11, 0.48 + k as f32 * 0.055, 0.618), vec3(0.25, 0.5 + k as f32 * 0.055, 0.63), 0.0, wood(c::DARK)); } });
}
/// A light to steer by: a ship's lantern on a stone foot; a Fresnel lens in a lantern room; a tower with a turning beam.
fn beacon(p: &mut P, mark: u8) {
    let white = wood(0xF3F0E8);
    let red = wood(0xC8402F);
    let dark = Ink::metal(c::DARK).tone(1.4);
    let (base, r) = [(1.3, 0.48), (1.7, 0.56), (2.6, 0.62)][(mark - 1) as usize];
    let sides = 12;
    let at = |t: f32| r * (1.0 - 0.24 * t);
    p.drum(Vec3::ZERO, r + 0.1, 0.18, sides, wood(c::STONE));
    let bands = if mark == 1 { 3 } else { 5 };
    for k in 0..bands { let (a, b) = (k as f32 / bands as f32, (k + 1) as f32 / bands as f32); p.lathe(&[(at(a), 0.18 + (base - 0.18) * a), (at(b), 0.18 + (base - 0.18) * b)], sides, if k % 2 == 1 { red } else { white }); }
    p.span(vec3(-0.15, 0.18, r * 0.8), vec3(0.15, 0.88, r + 0.02), 0.02, wood(0x3E6E78));
    if mark >= 3 { for a in [60.0, 180.0, 300.0] { p.at(spin(a), |p| p.block(vec3(0.0, 1.6, at(0.6)), vec3(0.18, 0.26, 0.06), 0.012, lamp(c::PANE))); } }
    // The gallery and the lantern room.
    let (rr, lh) = [(0.28, 0.5), (0.32, 0.72), (0.36, 0.86)][(mark - 1) as usize];
    p.lathe(&[(at(1.0), base), (at(1.0) + 0.16, base + 0.08), (at(1.0) + 0.16, base + 0.14)], sides, dark);
    let y0 = base + 0.14;
    if mark >= 2 { p.keep(|p| if p.lod < 2 { for y in [0.18, 0.36] { p.hoop_of(vec3(0.0, y0 + y, 0.0), at(1.0) + 0.13, 0.012, 0.012, 16, 4, dark); } for k in 0..8 { let d = around(k, 8, at(1.0) + 0.13); p.rod(d + Vec3::Y * y0, d + Vec3::Y * (y0 + 0.37), 0.012, 0.012, 4, dark); } }); }
    p.drum(vec3(0.0, y0, 0.0), rr + 0.04, 0.1, 8, red);
    p.at(put(vec3(0.0, y0 + 0.1, 0.0)), |p| {
        p.keep(|p| p.drum(Vec3::ZERO, rr, lh, 8, glass(0xD8F0F0)));
        for k in 0..8 { let d = around(k, 8, rr + 0.005); p.keep(|p| p.rod(d, d + Vec3::Y * lh, 0.015, 0.015, 4, dark)); }
        let mid = Vec3::Y * lh * 0.5;
        if mark == 1 { p.keep(|p| p.ball(mid, vec3(0.1, 0.14, 0.1), 6, 10, lamp(c::LAMP))); } else {
            p.keep(|p| p.ball(mid, vec3(0.12, 0.17, 0.12), 6, 10, lamp(c::LAMP)));
            for k in 0..5 { let t = k as f32 - 2.0; p.hoop_of(mid + Vec3::Y * t * lh * 0.16, 0.2 - 0.028 * t.abs(), 0.025, lh * 0.055, 14, 4, glass(0xE6FAF4)); }
        }
    });
    let y1 = y0 + 0.1 + lh;
    p.lathe(&[(rr + 0.09, y1), (rr + 0.1, y1 + 0.05), (rr * 0.62, y1 + 0.22), (0.07, y1 + 0.34), (0.05, y1 + 0.4)], 12, red);
    p.ball(vec3(0.0, y1 + 0.44, 0.0), Vec3::splat(0.07), 6, 8, dark);
    p.keep(|p| p.rod(vec3(0.0, y1 + 0.46, 0.0), vec3(0.0, y1 + 0.85, 0.0), 0.014, 0.006, 4, dark));
    if mark >= 3 { p.at(put(vec3(0.0, y0 + 0.1 + lh * 0.5, 0.0)) * spin(32.0), |p| p.both(|p, s| { p.at(put(vec3(s * (rr + 0.04), 0.0, 0.0)) * Mat4::from_rotation_z(-s * PI / 2.0), |p| p.lathe(&[(0.12, 0.0), (0.2, 0.1), (0.2, 0.15), (0.17, 0.15)], 12, dark)); p.at(put(vec3(s * (rr + 0.18), 0.0, 0.0)) * Mat4::from_rotation_z(-s * PI / 2.0), |p| p.lathe(&[(0.17, 0.0), (0.12, 0.05), (0.0, 0.07)], 12, lamp(0xFFEBB8))); })); }
}
fn labbench(p: &mut P) {
    let white = wood(0xEDEEEA);
    let (z0, z1) = (-0.7, -0.02);
    p.span(vec3(-0.66, 0.08, z0 + 0.02), vec3(0.66, 0.84, z1 - 0.03), 0.014, white.tone(0.9));
    p.span(vec3(-0.62, 0.0, z0 + 0.05), vec3(0.62, 0.09, z1 - 0.09), 0.0, wood(c::DARK));
    p.span(vec3(-0.71, 0.84, z0), vec3(0.71, 0.9, z1 + 0.02), 0.014, wood(0x4A545C));
    for k in 0..3 { let x = -0.43 + k as f32 * 0.43; p.span(vec3(x - 0.195, 0.13, z1 - 0.04), vec3(x + 0.195, 0.6, z1 - 0.012), 0.01, white); p.span(vec3(x - 0.195, 0.63, z1 - 0.04), vec3(x + 0.195, 0.8, z1 - 0.012), 0.01, wood(0x8FB5B5)); p.near(|p| for y in [0.54, 0.715] { p.span(vec3(x - 0.06, y - 0.01, z1 - 0.014), vec3(x + 0.06, y + 0.01, z1 + 0.012), 0.005, Ink::metal(c::GALV_DK)); }); }
    // The hood: a lit box with its sash half up.
    let (x0, x1) = (-0.68, -0.08);
    p.span(vec3(x0, 0.9, z0 + 0.02), vec3(x1, 1.75, z0 + 0.07), 0.0, white);
    for x in [x0 + 0.025, x1 - 0.025] { p.span(vec3(x - 0.025, 0.9, z0 + 0.07), vec3(x + 0.025, 1.75, z1 - 0.1), 0.01, white); }
    p.span(vec3(x0 - 0.01, 1.7, z0), vec3(x1 + 0.01, 1.85, z1 - 0.08), 0.018, wood(0x8FB5B5));
    p.keep(|p| p.drum(vec3(-0.38, 1.84, -0.42), 0.09, 0.4, 10, Ink::metal(c::GALV_LT)));
    p.span(vec3(x0 + 0.05, 1.66, z0 + 0.1), vec3(x1 - 0.05, 1.7, z1 - 0.2), 0.0, lamp(0xFFF0D4));
    p.span(vec3(x0 + 0.05, 1.25, z1 - 0.13), vec3(x1 - 0.05, 1.7, z1 - 0.12), 0.0, glass(c::GLASS));
    // Glassware, a rack of tubes, a microscope.
    p.at(put(vec3(-0.45, 0.9, -0.35)), |p| { p.lathe(&[(0.07, 0.0), (0.075, 0.015), (0.02, 0.13), (0.02, 0.18)], 10, glass(0xDDF2F2)); p.lathe(&[(0.06, 0.006), (0.04, 0.06)], 10, Ink::sheen(0x58A878)); });
    p.at(put(vec3(-0.25, 0.9, -0.4)), |p| p.drum(Vec3::ZERO, 0.045, 0.14, 8, Ink::sheen(0xD98A3C)));
    p.at(put(vec3(0.52, 0.9, -0.5)), |p| { for y in [0.02, 0.11] { p.block(vec3(0.0, y, 0.0), vec3(0.28, 0.016, 0.08), 0.0, wood(c::LARCH_LT)); } for (k, h) in [0xC24435u32, 0x3F8FB5, 0xEDB42C, 0x6DA345, 0x8A5AA0].iter().enumerate() { p.rod(vec3(-0.11 + k as f32 * 0.055, 0.01, 0.0), vec3(-0.11 + k as f32 * 0.055, 0.17, 0.0), 0.013, 0.013, 6, Ink::sheen(*h)); } });
    p.at(put(vec3(0.16, 0.9, -0.36)), |p| { let d = wood(0xF1EEE4); p.block(vec3(0.0, 0.02, 0.02), vec3(0.16, 0.04, 0.22), 0.012, wood(c::DARK)); p.tube(&[vec3(0.0, 0.03, -0.07), vec3(0.0, 0.16, -0.1), vec3(0.0, 0.28, -0.06), vec3(0.0, 0.32, 0.0)], 6, |_| 0.026, d); p.block(vec3(0.0, 0.13, 0.03), vec3(0.12, 0.016, 0.12), 0.0, wood(c::DARK)); p.rod(vec3(0.0, 0.17, 0.03), vec3(0.0, 0.3, 0.02), 0.018, 0.03, 8, wood(c::DARK)); p.rod(vec3(0.0, 0.29, 0.0), vec3(0.0, 0.42, 0.08), 0.03, 0.026, 8, d); p.near(|p| p.rod(vec3(0.0, 0.42, 0.08), vec3(0.0, 0.45, 0.099), 0.018, 0.02, 8, Ink::metal(c::BRASS))); });
    p.span(vec3(0.3, 0.9, -0.26), vec3(0.5, 0.925, -0.1), 0.004, wood(0x7C3B36)); p.near(|p| p.span(vec3(0.305, 0.905, -0.255), vec3(0.503, 0.92, -0.105), 0.0, wood(0xF4EFDD)));
}
fn dredge(p: &mut P) {
    let steel = Ink::metal(c::GALV);
    let yellow = wood(c::YELLOW);
    let top = 2.5;
    p.four(0.62, 0.62, |p, q| { p.keep(|p| p.beam(q + Vec3::Y * 0.06, vec3(q.x * 0.72, 1.75, q.z * 0.72), 0.1, 0.1, 0.014, steel)); p.block(q + Vec3::Y * 0.04, vec3(0.24, 0.08, 0.24), 0.014, Ink::metal(c::GALV_DK)); });
    for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| { p.block(vec3(0.0, 0.5, 0.58), vec3(1.14, 0.07, 0.07), 0.0, steel.tone(0.85));
        // The hopper's four leaning sides.
        p.skinned(&[vec![vec3(-0.28, 1.6, 0.28), vec3(0.28, 1.6, 0.28), vec3(0.22, 1.6, 0.22), vec3(-0.22, 1.6, 0.22)], vec![vec3(-0.62, top, 0.62), vec3(0.62, top, 0.62), vec3(0.56, top, 0.56), vec3(-0.56, top, 0.56)]], |_, _| yellow.tone(if a % 2 == 0 { 1.0 } else { 0.94 }));
        p.block(vec3(0.0, top, 0.62), vec3(1.34, 0.1, 0.1), 0.016, yellow.tone(1.1)); p.near(|p| p.both(|p, s| p.beam(vec3(s * 0.12, 1.64, 0.31), vec3(s * 0.26, top - 0.04, 0.64), 0.05, 0.05, 0.0, yellow.tone(0.85)))); }); }
    p.lump(vec3(0.0, top - 0.06, 0.0), vec3(0.52, 0.2, 0.52), 4, 9, 0.18, 6, wood(0x6E5F55));
    p.near(|p| for k in 0..6 { let d = around(k, 6, 0.3); p.lump(d + Vec3::Y * (top + 0.06), vec3(0.08, 0.07, 0.07), 3, 5, 0.25, k as u32, wood(if k % 3 == 0 { 0xB0763E } else { 0x4B4650 })); });
    // The pump under it, and the boom with its cutting head.
    p.drum(vec3(0.0, 1.05, 0.0), 0.24, 0.5, 12, wood(0x3B73A8));
    p.keep(|p| p.tube(&[vec3(0.0, 1.1, 0.1), vec3(0.06, 1.0, 0.45), vec3(0.14, 0.7, 0.78), vec3(0.2, 0.3, 1.1)], 9, |_| 0.09, wood(c::RUBBER).tone(1.5)));
    p.at(put(vec3(0.21, 0.3, 1.12)) * Mat4::from_rotation_x(PI - 0.5), |p| { p.lathe(&[(0.11, -0.05), (0.26, 0.16), (0.27, 0.24), (0.2, 0.26)], 12, steel); for k in 0..8 { let d = around(k, 8, 0.23); p.keep(|p| if p.lod < 2 { p.rod(d + Vec3::Y * 0.2, d * 1.1 + Vec3::Y * 0.38, 0.035, 0.004, 4, Ink::metal(c::GALV_DK)) }); } });
}
/// A slewing jib on a post: out past the deck's edge over a boat alongside.
fn crane(p: &mut P) {
    let y = wood(0xF0B93A);
    let dark = Ink::metal(c::GALV_DK);
    let (z, h, out) = (-0.25, 3.5, 3.0);
    p.block(vec3(0.0, 0.06, z), vec3(0.72, 0.12, 0.72), 0.024, dark);
    p.near(|p| p.four(0.28, 0.28, |p, q| p.drum(q + vec3(0.0, 0.115, z), 0.03, 0.04, 6, Ink::metal(c::GALV_LT))));
    p.keep(|p| p.rod(vec3(0.0, 0.1, z), vec3(0.0, h - 0.4, z), 0.17, 0.14, 12, y));
    p.drum(vec3(0.0, h - 0.48, z), 0.21, 0.14, 12, dark);
    p.block(vec3(0.0, h - 0.15, z), vec3(0.34, 0.5, 0.42), 0.03, y);
    // The jib: two chords and a lacing between.
    let (a0, a1, b0) = (vec3(0.0, h, z + 0.15), vec3(0.0, h + 0.14, out), vec3(0.0, h - 0.34, z + 0.15));
    p.keep(|p| p.both(|p, s| p.beam(a0 + Vec3::X * s * 0.11, a1 + Vec3::X * s * 0.06, 0.06, 0.09, 0.012, y)));
    p.keep(|p| p.beam(b0, a1 - Vec3::Y * 0.1, 0.07, 0.08, 0.012, y.tone(0.92)));
    for k in 0..6 { let (t, u) = (k as f32 / 6.0, (k as f32 + 0.5) / 6.0); let lo = b0.lerp(a1 - Vec3::Y * 0.1, u); p.both(|p, s| { p.beam(a0.lerp(a1, t) + Vec3::X * s * 0.1, lo, 0.03, 0.03, 0.0, y.tone(0.85)); p.beam(lo, a0.lerp(a1, t + 1.0 / 6.0) + Vec3::X * s * 0.09, 0.03, 0.03, 0.0, y.tone(0.85)); }); }
    p.keep(|p| p.rod(vec3(0.0, h + 0.05, z), vec3(0.0, h + 0.75, z), 0.045, 0.035, 8, dark));
    p.keep(|p| if p.lod < 2 { p.rod(vec3(0.0, h + 0.72, z), a1 + Vec3::Y * 0.04, 0.012, 0.012, 4, dark); p.rod(vec3(0.0, h + 0.72, z), vec3(0.0, h - 0.02, z - 0.75), 0.012, 0.012, 4, dark); });
    // Winch and counterweight behind.
    p.block(vec3(0.0, h - 0.1, z - 0.5), vec3(0.26, 0.12, 0.7), 0.02, y.tone(0.92));
    p.block(vec3(0.0, h - 0.32, z - 0.66), vec3(0.46, 0.4, 0.32), 0.03, wood(c::CONCRETE));
    bar(p, vec3(0.0, h + 0.08, z - 0.36), 0.26, 0.11, 10, wood(c::ROPE));
    p.both(|p, s| bar(p, vec3(s * 0.14, h + 0.08, z - 0.36), 0.03, 0.15, 10, dark));
    // The hook, on its fall.
    let tip = a1 - vec3(0.0, 0.05, 0.08);
    bar(p, tip, 0.1, 0.09, 10, dark);
    p.keep(|p| if p.lod < 2 { p.both(|p, s| p.rod(tip + Vec3::X * s * 0.03, tip + vec3(s * 0.03, -1.1, 0.0), 0.009, 0.009, 4, dark)) });
    p.block(tip - Vec3::Y * 1.18, vec3(0.12, 0.2, 0.1), 0.02, wood(c::RED));
    p.keep(|p| if p.lod < 2 { p.tube(&[tip - Vec3::Y * 1.27, tip - Vec3::Y * 1.4, tip - vec3(0.0, 1.5, -0.06), tip - vec3(0.0, 1.46, -0.14), tip - vec3(0.0, 1.38, -0.14)], 6, |t| 0.024 - 0.012 * t, Ink::metal(c::GALV)) });
}
fn pump(p: &mut P) {
    pallet(p, 1.0, 0.8);
    let blue = wood(0x3B73A8);
    bar(p, vec3(-0.2, 0.44, 0.0), 0.46, 0.2, 12, blue);
    p.near(|p| for k in 0..6 { p.at(put(vec3(-0.36 + k as f32 * 0.065, 0.44, 0.0)) * Mat4::from_rotation_z(PI / 2.0), |p| p.hoop_of(Vec3::ZERO, 0.202, 0.01, 0.012, 12, 4, blue.tone(0.78))); });
    bar(p, vec3(-0.46, 0.44, 0.0), 0.08, 0.16, 12, wood(c::DARK));
    p.block(vec3(-0.2, 0.69, 0.0), vec3(0.2, 0.12, 0.16), 0.014, wood(c::DARK));
    bar(p, vec3(0.16, 0.44, 0.0), 0.2, 0.25, 14, Ink::metal(c::GALV));
    p.both(|p, s| p.block(vec3(-0.16, 0.2, s * 0.14), vec3(0.7, 0.08, 0.07), 0.01, Ink::metal(c::GALV_DK)));
    p.keep(|p| { p.rod(vec3(0.26, 0.44, 0.0), vec3(0.4, 0.44, 0.0), 0.08, 0.08, 10, Ink::metal(c::GALV)); p.tube(&[vec3(0.38, 0.44, 0.0), vec3(0.54, 0.4, 0.0), vec3(0.64, 0.2, 0.05), vec3(0.68, 0.06, 0.2), vec3(0.6, 0.06, 0.5), vec3(0.3, 0.06, 0.62), vec3(-0.3, 0.06, 0.6), vec3(-0.75, 0.06, 0.5)], 8, |_| 0.06, wood(c::RUBBER).tone(1.5)); p.tube(&[vec3(0.16, 0.66, 0.0), vec3(0.16, 0.85, 0.0), vec3(0.2, 0.96, -0.1), vec3(0.2, 0.98, -0.4), vec3(0.2, 0.98, -0.75)], 8, |_| 0.05, blue); });
    p.near(|p| { p.at(put(vec3(0.16, 0.84, 0.0)), |p| p.hoop_of(Vec3::ZERO, 0.07, 0.016, 0.02, 10, 4, Ink::metal(c::GALV_LT))); p.block(vec3(-0.2, 0.7, 0.084), vec3(0.04, 0.04, 0.01), 0.0, glow(0x6BE08A)); });
}
