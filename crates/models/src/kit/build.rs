//! What a place is built of: floors, walls, roofs, stairs, and what holds them up. Drawn facing +z.
use super::*;
pub(super) fn draw(p: &mut P, id: PartId, style: u8) {
    match id {
        PartId::Floor => floor(p, style),
        PartId::Wall => clad(p, style, None),
        PartId::Window => window(p, style),
        PartId::Door => door(p, style),
        PartId::Rail => rail(p, style),
        PartId::Roof => roof(p, style),
        PartId::Stair => stair(p, style),
        PartId::Float => float(p, style),
        PartId::Ballast => ballast(p),
        PartId::Leg => leg(p),
        PartId::Hull => { plate(p, None); if style == 0 { port(p) } else { ribs(p) } }
        PartId::Glass => glasswall(p, style),
        PartId::Lock => lock(p),
        PartId::Post => post(p, style),
        PartId::Pane => pane(p, style),
        PartId::Glassblock => glassblock(p),
        PartId::Glassfloor => glassfloor(p, style),
        PartId::Ladder => ladder(p, style),
        PartId::Gate => gate(p, style),
        _ => {}
    }
}
fn floor(p: &mut P, style: u8) {
    let rim = |p: &mut P, i: Ink| {
        p.both(|p, s| p.span(vec3(-E, -DECK, s * (E - 0.1)), vec3(E, -0.05, s * E), 0.0, i));
        p.both(|p, s| p.span(vec3(s * (E - 0.1), -DECK, -E + 0.1), vec3(s * E, -0.05, E - 0.1), 0.0, i.tone(0.92)));
    };
    if p.lod > 0 { return floor_far(p, style); }
    match style {
        // Steel grating: bearing bars in a frame, the sea seen between them.
        1 => {
            let fr = Ink::metal(c::GALV_DK);
            p.both(|p, s| p.span(vec3(-E, -0.22, s * (E - 0.06)), vec3(E, 0.0, s * E), 0.0, fr));
            p.both(|p, s| p.span(vec3(s * (E - 0.06), -0.22, -E + 0.06), vec3(s * E, 0.0, E - 0.06), 0.0, fr));
            let n = if p.lod == 0 { 13 } else { 7 };
            for k in 0..n { p.keep(|p| p.block(vec3(0.0, -0.05, (U - 0.12) * ((k as f32 + 0.5) / n as f32 - 0.5)), vec3(U - 0.12, 0.08, if n > 7 { 0.042 } else { 0.08 }), 0.0, Ink::metal(c::GALV_LT).tone(grain(k * 3, 0.78, 1.0)))); }
            for k in [-0.25, 0.25] { p.block(vec3(k * U, -0.06, 0.0), vec3(0.045, 0.09, U - 0.12), 0.0, Ink::metal(c::GALV)); }
            for k in [-0.4, 0.05] { p.block(vec3(0.0, -0.17, k * U), vec3(U - 0.12, 0.1, 0.08), 0.0, fr); }
        }
        // A cast slab, its arrises taken off, stained where water has stood and patched where it spalled.
        2 => {
            let i = wood(c::CONCRETE);
            p.span(vec3(-E, -DECK, -E), vec3(E, -0.03, E), 0.0, i.tone(0.72));
            p.both(|p, a| p.both(|p, b| p.block(vec3(a * U * 0.25, -0.04, b * U * 0.25), vec3(U * 0.5, 0.08, U * 0.5), 0.016, i.tone(1.0 - 0.05 * a * b))));
            p.near(|p| { p.lump(vec3(-0.3, -0.002, 0.28), vec3(0.22, 0.006, 0.15), 3, 8, 0.2, 3, i.tone(0.78)); p.block(vec3(0.37, 0.0, -0.4), vec3(0.3, 0.008, 0.22), 0.003, wood(0xCBC6BA)); p.four(0.68, 0.68, |p, q| p.nail(q, Vec3::Y, 0.03, Ink::metal(c::GALV_DK))); });
        }
        // Fired tiles in two colours, one of them a replacement.
        3 => {
            rim(p, wood(c::LARCH_DK));
            p.span(vec3(-E, -0.06, -E), vec3(E, -0.012, E), 0.0, wood(0xA89C8A));
            let n = if p.lod == 0 { 4 } else { 3 };
            let t = U / n as f32;
            for k in 0..n * n { let (a, b) = (k % n, k / n); let i = if k == 6 { wood(0xD8A988) } else if (a + b) % 2 == 0 { wood(0xCD9068) } else { wood(0xB0704E) }; let at = vec3(-E + t * (a as f32 + 0.5), -0.015, -E + t * (b as f32 + 0.5)); p.plank(at, vec3(t - 0.022, 0.03, t - 0.022), 0.01, i.tone(grain(k * 5, 0.9, 1.05))); }
        }
        // Larch boards, each its own shade; one came up short and is made up with an offcut off a wreck, gone silver.
        _ => {
            let deck = wood(c::LARCH_LT);
            rim(p, wood(c::LARCH_DK));
            p.span(vec3(-E, -0.075, -E), vec3(E, -0.052, E), 0.0, wood(0x3E2C1C));
            let n = 6;
            let w = U / n as f32;
            for k in 0..n {
                let i = deck.tone(grain(k * 2 + 1, 0.74, 1.0));
                let mut lay = |x0: f32, x1: f32, i: Ink| p.plank(vec3((x0 + x1) * 0.5, -0.0275, -E + w * (k as f32 + 0.5)), vec3(x1 - x0, 0.055, w - 0.014), 0.012, i);
                match k { 1 => { lay(-E, 0.086, i); lay(0.094, E, wood(0xBFA582)); } 4 => { lay(-E, -0.45, i.tone(0.85)); lay(-0.442, E, i); } _ => lay(-E, E, i) }
            }
            p.near(|p| {
                p.span(vec3(0.04, -0.24, -E + 0.1), vec3(0.14, -0.075, E - 0.1), 0.0, wood(c::LARCH_DK).tone(0.8));
                for k in 0..n { for x in [-0.68, 0.06, 0.68] { for s in [-0.06, 0.06] { p.nail(vec3(x, 0.0, -E + w * (k as f32 + 0.5) + s), Vec3::Y, 0.011, Ink::metal(c::GALV_DK)); } } }
            });
        }
    }
}
/// A floor from ten paces and more: the same boards, slabs and tiles as single faces on one block.
fn floor_far(p: &mut P, style: u8) {
    let far = p.lod > 1;
    let (rim, top) = [(wood(c::LARCH_DK), wood(c::LARCH_LT).tone(0.86)), (Ink::metal(c::GALV_DK), Ink::metal(c::GALV_LT).tone(0.7)), (wood(c::CONCRETE).tone(0.72), wood(c::CONCRETE)), (wood(c::LARCH_DK), wood(0xC28863))][style.min(3) as usize];
    let all = (-E, E);
    if style == 1 && !far {
        p.keep(|p| { p.both(|p, s| p.span(vec3(-E, -0.22, s * (E - 0.06)), vec3(E, 0.0, s * E), 0.0, rim)); p.both(|p, s| p.span(vec3(s * (E - 0.06), -0.22, -E + 0.06), vec3(s * E, 0.0, E - 0.06), 0.0, rim)); });
        return p.keep(|p| p.veneer(|p| for k in 0..9 { let z = (U - 0.12) * ((k as f32 + 0.5) / 9.0 - 0.5); p.flat((-E + 0.06, E - 0.06), (z - 0.033, z + 0.033), -0.01, Ink::metal(c::GALV_LT).tone(grain(k * 3, 0.78, 1.0))); }));
    }
    p.span(vec3(-E, -DECK, -E), vec3(E, -0.01, E), 0.0, rim);
    p.keep(|p| p.veneer(|p| match style {
        _ if far => p.flat(all, all, 0.0, top),
        2 => p.both(|p, a| p.both(|p, b| p.flat((a * 0.008, a * E), (b * 0.008, b * E), 0.0, top.tone(1.0 - 0.05 * a * b)))),
        3 => { let t = U / 4.0; for k in 0..16 { let (a, b) = (k % 4, k / 4); let i = if k == 6 { wood(0xD8A988) } else if (a + b) % 2 == 0 { wood(0xCD9068) } else { wood(0xB0704E) }; let (x, z) = (-E + t * a as f32, -E + t * b as f32); p.flat((x, x + t - 0.015), (z, z + t - 0.015), 0.0, i.tone(grain(k * 5, 0.9, 1.05))); } }
        _ => { let w = U / 6.0; for k in 0..6 { let i = wood(c::LARCH_LT).tone(grain(k * 2 + 1, 0.74, 1.0)); let z = (-E + w * k as f32, -E + w * (k + 1) as f32 - 0.014); match k { 1 => { p.flat((-E, 0.086), z, 0.0, i); p.flat((0.094, E), z, 0.0, wood(0xBFA582)); } 4 => { p.flat((-E, -0.45), z, 0.0, i.tone(0.85)); p.flat((-0.442, E), z, 0.0, i); } _ => p.flat(all, z, 0.0, i) } } }
    }));
}
const ROWS: usize = 9;
const FOOT: f32 = 0.16;
const ROW: f32 = (H - 0.1 - FOOT) / ROWS as f32;
/// A hole in a wall: so far each way from the middle, from one row to another.
#[derive(Clone, Copy)]
struct Hole { w: f32, from: usize, to: usize }
impl Hole {
    fn lo(&self) -> f32 { if self.from == 0 { 0.0 } else { FOOT + ROW * self.from as f32 } }
    fn hi(&self) -> f32 { FOOT + ROW * self.to as f32 }
}
/// Corrugated sheet: ridges along y from `a` to `b`, a wave `w` wide and `h` deep, standing out of z = 0 at x = 0.
fn ridge(p: &mut P, w: f32, h: f32, a: f32, b: f32, i: Ink) {
    let m = Mat4::from_cols(Vec3::Y.extend(0.0), Vec3::Z.extend(0.0), Vec3::X.extend(0.0), glam::Vec4::W);
    p.at(m, |p| p.keep(|p| p.prism(&[vec2(-w * 0.38, 0.0), vec2(-w * 0.17, h), vec2(w * 0.17, h), vec2(w * 0.38, 0.0)], a, b, i)));
}
/// A wall in one of four claddings, between a stone footing and a top plate: lapped boards, cedar shingles, render or corrugated steel.
fn clad(p: &mut P, style: u8, hole: Option<Hole>) {
    let st = style.min(3) as usize;
    let own = [wood(c::CREAM), wood(0xB39C80), wood(0xEFE8D8), Ink::metal(0xB4BEC4)][st];
    let inside = wood([0xE4D6B8, 0xCDB48F, 0xEDE6D8, 0xC4CBCD][st]);
    // What of a band across the wall at height `y` is not in the hole.
    let spans = |y: f32| -> Vec<(f32, f32)> { match hole { Some(h) if y > h.lo() && y < h.hi() => vec![(-E, -h.w), (h.w, E)], _ => vec![(-E, E)] } };
    let shell = |p: &mut P, z0: f32, z1: f32, y0: f32, y1: f32, i: Ink| match hole {
        None => p.span(vec3(-E, y0, z0), vec3(E, y1, z1), 0.0, i),
        Some(h) => {
            p.both(|p, s| p.span(vec3(s * h.w, y0, z0), vec3(s * E, y1, z1), 0.0, i));
            p.span(vec3(-h.w, h.hi(), z0), vec3(h.w, y1, z1), 0.0, i);
            if h.lo() > y0 { p.span(vec3(-h.w, y0, z0), vec3(h.w, h.lo(), z1), 0.0, i); }
        }
    };
    if p.lod > 1 { return shell(p, E - 0.19, E + 0.015, 0.0, H, own.tone(0.9)); }
    if p.lod > 0 {
        shell(p, E - 0.19, E, 0.0, H, own.tone(0.62));
        let cuts: Vec<(f32, f32)> = match hole { Some(h) => vec![(0.0, h.lo()), (h.lo(), h.hi()), (h.hi(), H)], _ => vec![(0.0, H)] };
        let bands = |from: f32, to: f32| -> Vec<((f32, f32), (f32, f32))> { cuts.iter().map(|(a, b)| (a.max(from), b.min(to))).filter(|(a, b)| b - a > 0.01).flat_map(|y| spans((y.0 + y.1) * 0.5).into_iter().map(move |x| (x, y))).collect() };
        return p.keep(|p| p.veneer(|p| {
            for (x, y) in bands(0.0, H) { p.wide(x, y, E - 0.194, -1.0, inside); }
            match style {
                2 => { for (x, y) in bands(0.42, H) { p.wide(x, y, E + 0.018, 1.0, own); } for x in spans(0.3) { p.wide(x, (FOOT, 0.42), E + 0.026, 1.0, own.tone(0.78)); } }
                3 => for k in 0..10 {
                    let (a, b) = (-E + U * k as f32 / 10.0, -E + U * (k + 1) as f32 / 10.0); let (z0, z1) = if k % 2 == 0 { (E + 0.01, E + 0.05) } else { (E + 0.05, E + 0.01) };
                    let i = own.tone(if k % 2 == 0 { 0.86 } else { 1.0 }); let up = match hole { Some(h) if ((a + b) * 0.5).abs() < h.w => vec![(0.0, h.lo()), (h.hi(), H)], _ => vec![(0.0, H)] };
                    for (y0, y1) in up { if y1 - y0 > 0.05 { p.lay(&[vec3(a, y0, z0), vec3(b, y0, z1), vec3(b, y1, z1), vec3(a, y1, z0)], vec3(z0 - z1, 0.0, b - a), i); } }
                },
                _ => for r in 0..ROWS { let y = FOOT + ROW * r as f32; let low = r as f32 / 8.0;
                    let lean = |p: &mut P, a: f32, b: f32, i: Ink| p.lay(&[vec3(a, y - 0.012, E + 0.04), vec3(b, y - 0.012, E + 0.04), vec3(b, y + ROW - 0.014, E + 0.008), vec3(a, y + ROW - 0.014, E + 0.008)], vec3(0.0, 0.1, 1.0), i);
                    for (a, b) in spans(y + ROW * 0.5) {
                        if style == 1 { let w = U / 2.0; for k in 0..3 { let x = -E + w * k as f32 - if r % 2 == 1 { w * 0.5 } else { 0.0 }; let (l, q) = (a.max(x), b.min(x + w)); if q - l > 0.03 { let t = chance(k + r * 3, 5); lean(p, l, q, if t > 0.86 { wood(0xC9BCA6).tone(0.95) } else { own.tone((0.82 + 0.18 * low) * (0.82 + 0.2 * t)) }); } } continue; }
                        let i = if r == 3 { wood(0xE2E2DC) } else { own }.tone(grain(r, 0.88, 1.0) * (0.84 + 0.16 * low));
                        if r == 5 && b - a > 1.0 { lean(p, a, a + 0.42, wood(c::DRIFT).tone(1.12)); lean(p, a + 0.428, b, i); } else { lean(p, a, b, i); }
                    } }
            }
            for x in spans(0.05) { p.wide(x, (0.0, FOOT), E + 0.052, 1.0, if style == 3 { Ink::metal(c::GALV) } else { wood(c::STONE) }); }
            p.wide((-E, E), (H - 0.11, H), E + 0.052, 1.0, wood(c::TRIM));
        }));
    }
    shell(p, E - 0.19, E - 0.1, 0.0, H, inside);
    shell(p, E - 0.1, E, 0.0, H, own.tone(0.55));
    for (a, b) in spans(0.05) {
        p.span(vec3(a, 0.0, E - 0.02), vec3(b, FOOT, E + 0.035), 0.012, if style == 3 { Ink::metal(c::GALV) } else { wood(c::STONE) });
        p.span(vec3(a, 0.0, E - 0.215), vec3(b, 0.16, E - 0.18), 0.008, inside.tone(0.72));
    }
    p.span(vec3(-E, H - 0.11, E - 0.02), vec3(E, H, E + 0.035), 0.012, wood(c::TRIM));
    p.span(vec3(-E, H - DECK - 0.1, E - 0.215), vec3(E, H - DECK, E - 0.18), 0.008, inside.tone(0.8));
    if p.lod == 0 && style != 2 {
        for x in [-0.5, -0.25, 0.0, 0.25, 0.5f32] {
            let y1 = H - DECK - 0.1;
            let segs = match hole { Some(h) if x.abs() < h.w + 0.08 => vec![(0.16, h.lo() - 0.08), (h.hi() + 0.08, y1)], _ => vec![(0.16, y1)] };
            for (a, b) in segs { if b - a > 0.1 { p.span(vec3(x - 0.006, a, E - 0.194), vec3(x + 0.006, b, E - 0.185), 0.0, inside.tone(0.55)); } }
        }
    }
    match style {
        1 => shingles(p, own, spans),
        2 => {
            shell(p, E - 0.01, E + 0.018, FOOT, H - 0.11, own);
            for (a, b) in spans(0.3) { p.span(vec3(a, FOOT, E), vec3(b, 0.42, E + 0.03), 0.008, own.tone(0.78)); }
            p.span(vec3(-E, 2.62, E), vec3(E, 2.7, E + 0.045), 0.014, own.tone(0.9));
            p.near(|p| if hole.is_none() {
                // Patched where it cracked, and the brick showing where it has not been yet.
                p.lump(vec3(-0.35, 1.92, E + 0.017), vec3(0.24, 0.17, 0.008), 4, 9, 0.2, 2, own.tone(0.86));
                for k in 0..5 { let (a, b) = ((k % 3) as f32, (k / 3) as f32); p.block(vec3(0.26 + a * 0.15 + b * 0.07, 0.66 + b * 0.085, E + 0.016), vec3(0.14, 0.075, 0.022), 0.007, wood(0xBB7557).tone(grain(k, 0.85, 1.1))); }
            });
        }
        3 => {
            shell(p, E - 0.01, E + 0.008, FOOT, H - 0.11, own.tone(0.8));
            let n = if p.lod == 0 { 10 } else { 5 };
            let w = U / n as f32;
            for k in 0..n {
                let x = -E + w * (k as f32 + 0.5);
                let i = own.tone(if k * 10 / n > 5 { 0.82 } else { 1.0 } * grain(k, 0.93, 1.0));
                let segs = match hole { Some(h) if x.abs() < h.w + w * 0.3 => vec![(FOOT, h.lo()), (h.hi(), H - 0.11)], _ => vec![(FOOT, H - 0.11)] };
                for (a, b) in segs { if b - a > 0.05 { p.at(put(vec3(x, 0.0, E)), |p| ridge(p, w, 0.04, a, b, i)); } }
            }
            p.near(|p| for (k, x) in [-0.6, 0.075, 0.525].iter().enumerate() { p.span(vec3(x - 0.02, H - 0.42 - 0.2 * k as f32, E + 0.036), vec3(x + 0.02, H - 0.11, E + 0.0425), 0.0, wood(c::RUST)); });
            for y in [0.95, 2.1] { for (a, b) in spans(y) { p.span(vec3(a, y - 0.035, E + 0.035), vec3(b, y + 0.035, E + 0.05), 0.0, own.tone(0.7)); } }
        }
        // Lapped boards, each leaning out over the one below; darker low down where the spray reaches.
        _ => for r in 0..ROWS {
            let y = FOOT + ROW * r as f32;
            let i = if r == 3 { wood(0xE2E2DC) } else { own }.tone(grain(r, 0.88, 1.0) * (0.84 + 0.16 * r as f32 / 8.0));
            let lap = [vec2(E - 0.01, y - 0.015), vec2(E + 0.036, y - 0.02), vec2(E + 0.042, y - 0.008), vec2(E + 0.008, y + ROW + 0.01), vec2(E - 0.01, y + ROW + 0.01)];
            for (a, b) in spans(y + ROW * 0.5) {
                let mut lay = |a: f32, b: f32, i: Ink| if p.lod == 0 { p.prism_by(&lap, a, b, |k| match k { 0 => i.tone(0.6), 1 => i.tone(1.2), _ => i }, i.tone(0.85)) } else { p.prism(&[lap[0], lap[2], lap[3], lap[4]], a, b, i) };
                if r == 5 && b - a > 1.0 { lay(a, a + 0.42, wood(c::DRIFT).tone(1.12)); lay(a + 0.428, b, i); } else { lay(a, b, i); }
                p.near(|p| for x in [a + 0.07, b - 0.07] { p.nail(vec3(x, y + 0.07, E + 0.0332), Vec3::Z, 0.011, Ink::metal(c::GALV_DK)); });
            }
        },
    }
}
/// Split shingles, each a face of its own, leaning out over the row below.
fn shingles(p: &mut P, own: Ink, spans: impl Fn(f32) -> Vec<(f32, f32)>) {
    let w = U / 4.0;
    p.keep(|p| p.veneer(|p| for r in 0..ROWS {
        let (y, out) = (FOOT + ROW * r as f32, E + 0.042);
        let tone = 0.82 + 0.18 * r as f32 / 8.0;
        for (a, b) in spans(y + ROW * 0.5) {
            p.lay(&[vec3(a, y, out), vec3(b, y, out), vec3(b, y, E), vec3(a, y, E)], -Vec3::Y, own.tone(0.5));
            for (x, s) in [(a, -1.0), (b, 1.0)] { if x.abs() > E - 0.01 { p.lay(&[vec3(x, y, E), vec3(x, y, out), vec3(x, y + ROW, E)], Vec3::X * s, own.tone(tone * 0.8)); } }
            for k in 0..5 {
                let x = -E + w * k as f32 - if r % 2 == 1 { w * 0.5 } else { 0.0 };
                let (l, q) = (a.max(x), b.min(x + w)); let t = chance(r * 7 + k + 1, 5);
                if q - l > 0.03 { let (l, q) = (if l > a { l + 0.005 } else { l }, if q < b { q - 0.005 } else { q }); p.lay(&[vec3(l, y, out), vec3(q, y, out), vec3(q, y + ROW, E + 0.006), vec3(l, y + ROW, E + 0.006)], vec3(0.0, 0.036, ROW), if t > 0.86 { wood(0xC9BCA6).tone(tone) } else { own.tone(tone * (0.76 + 0.3 * t)) }); }
            }
        }
    }));
}
fn window(p: &mut P, style: u8) {
    let h = match style { 2 => Hole { w: 0.5, from: 3, to: 7 }, 3 => Hole { w: 0.56, from: 5, to: 7 }, _ => Hole { w: 0.36, from: 3, to: 7 } };
    clad(p, style, Some(h));
    let (y0, y1) = (h.lo(), h.hi());
    if p.lod > 1 { return p.span(vec3(-h.w, y0, E - 0.1), vec3(h.w, y1, E), 0.0, lamp(c::PANE)); }
    let frame = match style { 2 => wood(0x4C5A5E), 3 => Ink::metal(c::GALV_DK), _ => wood(0xF6F2E6) };
    let b = 0.075;
    if p.lod == 1 {
        let (z, pane) = (E + 0.062, lamp(c::PANE)); let shut = wood(if style == 0 { 0x4C8A8A } else { 0x5E7F5A });
        p.keep(|p| p.veneer(|p| {
            p.both(|p, s| p.wide((s * (h.w - 0.02), s * (h.w + b)), (y0, y1), z, 1.0, frame));
            p.wide((-h.w - b - 0.03, h.w + b + 0.03), (y1 - 0.02, y1 + 0.08), z, 1.0, frame); p.wide((-h.w - b - 0.05, h.w + b + 0.05), (y0 - 0.08, y0 + 0.03), z, 1.0, if style == 2 { wood(c::STONE) } else { frame.tone(0.92) });
            for s in [1.0, -1.0] { p.both(|p, e| p.wide((e * h.w * 0.58, e * h.w), (y0, y1), E - 0.12 + 0.005 * s, s, pane)); }
            let m = (y0 + y1) * 0.5; if style == 3 { for x in [-0.28, 0.0, 0.28] { p.wide((x - 0.022, x + 0.022), (y0, y1), E - 0.02, 1.0, frame); } } else { p.wide((-0.022, 0.022), (y0, y1), E - 0.02, 1.0, frame); if style < 2 { p.wide((-h.w, h.w), (m - 0.024, m + 0.024), E - 0.018, 1.0, frame); } }
        }));
        p.keep(|p| p.veneer(|p| for s in [1.0, -1.0] { p.wide((-h.w, h.w), (y0, y1), E - 0.06 + 0.005 * s, s, glass(c::GLASS)); }));
        if style < 2 { p.keep(|p| p.both(|p, s| p.block(vec3(s * (h.w + b + 0.135), (y0 + y1) * 0.5, E + 0.06), vec3(0.23, y1 - y0 + 0.02, 0.045), 0.0, shut.tone(if s > 0.0 { 1.12 } else { 1.0 })))); }
        return;
    }
    p.both(|p, s| p.span(vec3(s * (h.w - 0.02), y0 - 0.04, E - 0.21), vec3(s * (h.w + b), y1 + 0.02, E + 0.065), 0.014, frame));
    p.span(vec3(-h.w - b - 0.03, y1 - 0.02, E - 0.21), vec3(h.w + b + 0.03, y1 + 0.08, E + 0.075), 0.014, frame);
    p.span(vec3(-h.w, y0 - 0.02, E - 0.21), vec3(h.w, y0 + 0.04, E + 0.03), 0.014, frame);
    p.span(vec3(-h.w - b - 0.05, y0 - 0.08, E - 0.02), vec3(h.w + b + 0.05, y0 - 0.02, E + 0.13), 0.016, if style == 2 { wood(c::STONE) } else { frame.tone(0.92) });
    p.span(vec3(-h.w, y0, E - 0.06), vec3(h.w, y1, E - 0.045), 0.0, glass(c::GLASS));
    let mid = (y0 + y1) * 0.5;
    let (across, up): (&[f32], &[f32]) = match style { 2 => (&[0.0], &[]), 3 => (&[-0.28, 0.0, 0.28], &[]), _ => (&[0.0], &[mid]) };
    p.keep(|p| {
        for x in across { p.span(vec3(x - 0.018, y0, E - 0.075), vec3(x + 0.018, y1, E - 0.025), 0.008, frame); }
        for y in up { p.span(vec3(-h.w, y - 0.02, E - 0.08), vec3(h.w, y + 0.02, E - 0.02), 0.008, frame); }
    });
    // Curtains drawn back inside, which take the light of the room at night.
    for (x, w) in [(-h.w, h.w * 0.42), (h.w * 0.58, h.w * 0.42)] {
        let row = |y: f32| (0..4).map(|k| vec3(x + w * k as f32 / 3.0, y, E - 0.135 + if k % 2 == 0 { 0.02 } else { -0.02 })).collect::<Vec<_>>();
        p.sheet(&[row(y1 - 0.02), row(y0 + 0.04)], Vec3::Z, 0.012, |k| lamp(c::PANE).tone(0.9 + 0.12 * (k % 2) as f32));
    }
    p.span(vec3(-h.w, y1 - 0.14, E - 0.12), vec3(h.w, y1 - 0.02, E - 0.1), 0.0, lamp(c::PANE).tone(0.85));
    if style < 2 {
        p.both(|p, s| {
            let i = wood(if style == 0 { 0x4C8A8A } else { 0x5E7F5A }).tone(if s > 0.0 { 1.12 } else { 1.0 });
            let x = s * (h.w + b + 0.135);
            p.block(vec3(x, mid, E + 0.06), vec3(0.23, y1 - y0 + 0.02, 0.045), 0.012, i);
            p.near(|p| for k in 0..7 { p.prism(&[vec2(E + 0.08, y0 + 0.07 + k as f32 * 0.16), vec2(E + 0.105, y0 + 0.08 + k as f32 * 0.16), vec2(E + 0.08, y0 + 0.19 + k as f32 * 0.16)], x - 0.085, x + 0.085, i.tone(0.88)); });
        });
    }
}
fn door(p: &mut P, style: u8) {
    let h = Hole { w: 0.45, from: 0, to: 7 };
    clad(p, style, Some(h));
    let y1 = h.hi();
    let frame = if style == 3 { Ink::metal(c::GALV_DK) } else { wood(0xF6F2E6) };
    let leaf = wood([0x3E7C80, 0x8C5634, 0x3F6C93, 0xA9553C][style.min(3) as usize]);
    p.both(|p, s| p.span(vec3(s * (h.w - 0.02), 0.0, E - 0.21), vec3(s * (h.w + 0.075), y1 + 0.02, E + 0.065), 0.014, frame));
    p.span(vec3(-h.w - 0.1, y1 - 0.02, E - 0.21), vec3(h.w + 0.1, y1 + 0.09, E + 0.08), 0.016, frame);
    p.span(vec3(-h.w - 0.06, 0.0, E - 0.05), vec3(h.w + 0.06, 0.05, E + 0.22), 0.016, wood(c::STONE));
    if p.lod == 1 {
        let (x, z0, w) = (h.w + 0.06, E + 0.08, 0.84);
        p.keep(|p| { p.span(vec3(-h.w - 0.06, 0.0, E - 0.05), vec3(h.w + 0.06, 0.05, E + 0.22), 0.0, wood(c::STONE)); p.span(vec3(x - 0.028, 0.06, z0), vec3(x + 0.028, y1 - 0.07, z0 + w), 0.0, leaf); });
        return p.keep(|p| p.veneer(|p| {
            p.both(|p, s| p.wide((s * (h.w - 0.02), s * (h.w + 0.075)), (0.05, y1), E + 0.062, 1.0, frame)); p.wide((-h.w - 0.1, h.w + 0.1), (y1 - 0.02, y1 + 0.09), E + 0.064, 1.0, frame);
            p.both(|p, s| { let at = x + s * 0.036; let mut on = |a: f32, b: f32, y0: f32, y1: f32, i: Ink| p.lay(&[vec3(at, y0, z0 + a), vec3(at, y0, z0 + b), vec3(at, y1, z0 + b), vec3(at, y1, z0 + a)], Vec3::X * s, i); match style { 2 => { on(0.1, w - 0.1, 0.18, 1.1, leaf.tone(0.85)); on(0.1, w - 0.1, 1.22, y1 - 0.19, lamp(c::PANE)); } _ => for y in [0.38, 1.1, 1.82] { on(0.03, w - 0.03, y - 0.06, y + 0.06, leaf.tone(0.78)); } } });
        }));
    }
    // The leaf stands open, square to the wall, so the way through is seen to be one.
    let (w, x, z0) = (0.84, h.w + 0.06, E + 0.08);
    if p.lod > 1 { return p.span(vec3(x - 0.04, 0.05, z0), vec3(x + 0.04, y1, z0 + w), 0.0, leaf); }
    let high = y1 - 0.07;
    let face = |p: &mut P, a: f32, b: f32, y0: f32, y1: f32, t: f32, i: Ink| p.span(vec3(x - t, y0, z0 + a), vec3(x + t, y1, z0 + b), 0.01, i);
    if style < 2 {
        let q = w / 4.0;
        for k in 0..4 { face(p, q * k as f32 + 0.004, q * (k + 1) as f32 - 0.004, 0.06, high, 0.026, leaf.tone(grain(k * 2, 0.85, 1.1))); }
        for y in [0.38, 1.1, 1.82] { face(p, 0.03, w - 0.03, y - 0.06, y + 0.06, 0.042, leaf.tone(0.78)); }
        p.both(|p, s| p.beam(vec3(x + s * 0.034, 0.46, z0 + 0.1), vec3(x + s * 0.034, 1.04, z0 + w - 0.1), 0.02, 0.09, 0.0, leaf.tone(0.82)));
        p.near(|p| for y in [0.38, 1.82] { p.block(vec3(x, y, z0 + 0.15), vec3(0.094, 0.05, 0.3), 0.008, Ink::metal(c::DARK)); });
    } else if style == 2 {
        face(p, 0.0, w, 0.06, high, 0.03, leaf);
        for (q, r) in [(0.18, 0.8), (0.92, 1.1)] { face(p, 0.1, w - 0.1, q, r, 0.038, leaf.tone(0.85)); }
        face(p, 0.1, w - 0.1, 1.22, high - 0.12, 0.036, lamp(c::PANE));
        face(p, w * 0.5 - 0.015, w * 0.5 + 0.015, 1.22, high - 0.12, 0.044, leaf);
        face(p, 0.1, w - 0.1, 1.62, 1.65, 0.044, leaf);
    } else {
        face(p, 0.0, w, 0.06, high, 0.03, leaf);
        for y in [0.5, 1.15, 1.8] { face(p, 0.06, w - 0.06, y - 0.2, y + 0.2, 0.038, leaf.tone(0.88)); }
    }
    p.both(|p, s| {
        let at = vec3(x, 1.02, z0 + w - 0.09);
        p.rod(at, at + Vec3::X * s * 0.085, 0.014, 0.014, 6, Ink::metal(c::BRASS));
        p.ball(at + Vec3::X * s * 0.095, Vec3::splat(0.034), 5, 8, Ink::metal(c::BRASS));
    });
}
fn rail(p: &mut P, style: u8) {
    let z = E - 0.075;
    let far = p.lod > 1;
    match style {
        1 => {
            let i = Ink::metal(0xD3D9DD);
            if p.lod > 0 {
                p.both(|p, s| p.pipe(vec3(s * (E - 0.06), 0.0, z), vec3(s * (E - 0.06), 0.98, z), 0.034, 6, i)); p.pipe(vec3(-E, 0.98, z), vec3(E, 0.98, z), 0.038, 6, i);
                for y in [0.36, 0.67] { p.pipe(vec3(-E, y, z), vec3(E, y, z), 0.02, 6, i.tone(0.82)); }
                return p.veneer(|p| for s in [1.0, -1.0] { p.wide((-E, E), (0.02, 0.13), z + 0.012 * s, s, i.tone(0.7)); });
            }
            p.keep(|p| { p.both(|p, s| p.rod(vec3(s * (E - 0.06), 0.0, z), vec3(s * (E - 0.06), 0.98, z), 0.032, 0.032, 8, i)); p.rod(vec3(-E, 0.98, z), vec3(E, 0.98, z), 0.036, 0.036, 8, i); });
            if far { return; }
            p.keep(|p| for y in [0.36, 0.67] { p.rod(vec3(-E, y, z), vec3(E, y, z), 0.018, 0.018, 6, i.tone(0.82)); });
            p.both(|p, s| p.drum(vec3(s * (E - 0.08), 0.0, z), 0.07, 0.03, 8, Ink::metal(c::GALV_DK)));
            p.span(vec3(-E, 0.02, z - 0.012), vec3(E, 0.13, z + 0.012), 0.006, i.tone(0.7));
        }
        2 => {
            let r = wood(c::ROPE);
            if p.lod > 0 {
                p.keep(|p| p.both(|p, s| p.block(vec3(s * (E - 0.112), 0.52, z), vec3(0.13, 1.04, 0.13), 0.0, wood(c::LARCH))));
                for (y, sag) in [(0.88, 0.14), (0.52, 0.1)] { let x = E; p.pipe(vec3(-x, y, z), vec3(-0.25, y - sag, z), 0.03, 4, r); p.pipe(vec3(-0.25, y - sag, z), vec3(0.25, y - sag, z), 0.03, 4, r); p.pipe(vec3(0.25, y - sag, z), vec3(x, y, z), 0.03, 4, r); }
                return;
            }
            p.both(|p, s| {
                let x = s * (E - 0.112);
                p.block(vec3(x, 0.5, z), vec3(0.13, 1.0, 0.13), 0.0, wood(c::LARCH));
                p.block(vec3(x, 1.02, z), vec3(0.17, 0.06, 0.17), 0.0, wood(c::LARCH_LT));
                for y in [0.52, 0.88] { p.veneer(|p| p.at(put(vec3(x, y - 0.035, z)), |p| p.lathe_by(&[vec2(0.08, 0.0), vec2(0.108, 0.035), vec2(0.08, 0.07)], 5, |_| r))); p.keep(|p| p.pipe(vec3(x, y, z), vec3(s * E, y, z), 0.024, 4, r.tone(0.85))); }
            });
            p.keep(|p| for (y, sag) in [(0.88, 0.14), (0.52, 0.1)] { { let at = |k: usize| { let t = k as f32 / 5.0; vec3((-E + 0.12) * (1.0 - 2.0 * t), y - sag * 4.0 * t * (1.0 - t), z) }; for k in 0..5 { p.pipe(at(k), at(k + 1), 0.026, 4, r); } } });
        }
        3 => {
            let i = wood(c::CREAM);
            if far { return p.span(vec3(-E, 0.0, z - 0.06), vec3(E, 1.04, z + 0.06), 0.0, i.tone(0.9)); }
            p.span(vec3(-E, 0.0, z - 0.05), vec3(E, 0.98, z + 0.03), 0.0, i.tone(0.8));
            let w = U / 6.0;
            for k in 0..6 { p.span(vec3(-E + w * k as f32 + 0.006, 0.1, z + 0.02), vec3(-E + w * (k + 1) as f32 - 0.006, 0.96, z + 0.05), 0.01, i.tone(grain(k, 0.88, 1.0))); }
            p.span(vec3(-E, 0.0, z - 0.07), vec3(E, 0.12, z + 0.065), 0.014, wood(c::TRIM).tone(0.85));
            p.span(vec3(-E, 0.97, z - 0.09), vec3(E, 1.04, z + 0.075), 0.018, wood(c::TRIM));
        }
        _ => {
            let i = wood(0xEDE6D4);
            p.both(|p, s| p.block(vec3(s * (E - 0.06), 0.48, z), vec3(0.12, 0.96, 0.12), 0.02, i));
            if !far { for k in 0..5 {
                let x = (k as f32 - 2.0) * 0.215;
                if p.lod == 0 { p.keep(|p| p.veneer(|p| p.at(put(vec3(x, 0.14, z)), |p| p.lathe_by(&[vec2(0.022, 0.0), vec2(0.04, 0.17), vec2(0.022, 0.36), vec2(0.03, 0.78)], 5, |_| i.tone(0.94))))); } else { p.keep(|p| p.block(vec3(x, 0.53, z), vec3(0.05, 0.8, 0.05), 0.0, i.tone(0.94))); }
            } }
            p.span(vec3(-E + 0.12, 0.09, z - 0.035), vec3(E - 0.12, 0.155, z + 0.035), 0.01, i.tone(0.9));
            p.plank(vec3(0.0, 0.99, z), vec3(U, 0.07, 0.17), 0.024, wood(c::LARCH_LT).tone(0.92));
            p.span(vec3(-E + 0.12, 0.9, z - 0.04), vec3(E - 0.12, 0.955, z + 0.04), 0.01, i.tone(0.88));
        }
    }
}
/// One slope over a cell: eave at +z, rising to -z. The gable under it is boarded.
fn roof(p: &mut P, style: u8) {
    let gable = wood(0xE6DCC4);
    if style == ROOF_FILL { return p.span(vec3(-E, 0.0, -E), vec3(E, ROOF_RISE, E), 0.0, gable); }
    let own = [wood(0xC26A48), wood(0x66737F), Ink::metal(0xAEB9BE), wood(0xC9A765), wood(0x56626E)][style.min(4) as usize];
    let over = 0.34;
    let pitch = (ROOF_RISE / U).atan();
    let run = (U + over) / pitch.cos();
    p.prism_by(&[vec2(E, 0.0), vec2(E, 0.02), vec2(-E, ROOF_RISE), vec2(-E, 0.0)], -E, E, |_| gable.tone(0.8), gable);
    p.near(|p| p.both(|p, s| for k in 1..4 { let y = k as f32 * 0.3; p.span(vec3(s * (E - 0.001), y - 0.008, -E), vec3(s * (E + 0.004), y + 0.008, E - y * U / ROOF_RISE - 0.05), 0.0, gable.tone(0.62)); }));
    // In here x is across, y stands off the slope, and z runs down it from the ridge (0) to the eave (`run`).
    p.at(put(vec3(0.0, ROOF_RISE, -E)) * Mat4::from_rotation_x(pitch), |p| {
        if p.lod > 1 { return p.span(vec3(-E, -0.02, 0.0), vec3(E, 0.09, run), 0.0, own.tone(0.86)); }
        if style == 0 || p.lod > 0 { p.keep(|p| p.veneer(|p| { let i = own.tone(0.6); p.lay(&[vec3(-E, -0.01, 0.0), vec3(E, -0.01, 0.0), vec3(E, -0.01, run), vec3(-E, -0.01, run)], -Vec3::Y, i); for s in [-1.0, 1.0] { p.lay(&[vec3(s * E, -0.01, 0.0), vec3(s * E, 0.06, 0.0), vec3(s * E, 0.06, run), vec3(s * E, -0.01, run)], Vec3::X * s, i); } })); } else { p.span(vec3(-E, -0.01, 0.0), vec3(E, 0.03, run), 0.0, own.tone(0.45)); }
        if style != 3 && p.lod == 0 { p.span(vec3(-E, -0.1, run - 0.05), vec3(E, 0.03, run + 0.005), 0.0, wood(c::TRIM)); }
        match style {
            1 | 4 => slates(p, own, run, style == 4),
            2 if p.lod > 0 => p.keep(|p| p.veneer(|p| for k in 0..14 { let (a, b) = (-E + U * k as f32 / 14.0, -E + U * (k + 1) as f32 / 14.0); let (h, j) = if k % 2 == 0 { (0.03, 0.08) } else { (0.08, 0.03) }; p.lay(&[vec3(a, h, 0.0), vec3(b, j, 0.0), vec3(b, j, run + 0.03), vec3(a, h, run + 0.03)], vec3(h - j, b - a, 0.0), own.tone(if k > 9 { 0.85 } else { 1.0 })); })),
            2 => {
                let n = 10;
                let w = U / n as f32;
                let up = Mat4::from_rotation_x(-PI / 2.0);
                for k in 0..n { let i = own.tone(if k * 10 / n > 6 { 0.8 } else { 1.0 } * grain(k, 0.92, 1.0)); p.at(put(vec3(-E + w * (k as f32 + 0.5), 0.03, 0.0)) * up, |p| ridge(p, w, 0.05, -run - 0.03, 0.0, i)); }
                p.near(|p| { for z in [0.3, run * 0.55, run - 0.2] { for k in [1, 4, 8] { p.nail(vec3(-E + w * (k as f32 + 0.5), 0.08, z), Vec3::Y, 0.02, Ink::metal(c::GALV_DK)); } } p.span(vec3(0.2, 0.079, run - 0.62), vec3(0.25, 0.084, run + 0.025), 0.0, wood(c::RUST)); });
            }
            3 => thatch(p, own, run),
            _ => p.keep(|p| p.veneer(|p| {
                // Barrel tiles, each thrown over the one below it.
                let (n, w) = (5, U / 5.0); let c0 = run / n as f32;
                for r in 0..n { for k in 0..5 {
                    let t = chance(r * 5 + k, 21); let i = if t > 0.9 { wood(0xCB805A) } else { own.tone(0.76 + 0.38 * t) };
                    let (x, z0, z1) = (-E + w * (k as f32 + 0.5), c0 * r as f32, c0 * (r + 1) as f32 + if r + 1 == n { 0.03 } else { 0.0 });
                    if p.lod > 0 { p.lay(&[vec3(x - w * 0.5, 0.05, z0), vec3(x + w * 0.5, 0.05, z0), vec3(x + w * 0.5, 0.1, z1), vec3(x - w * 0.5, 0.1, z1)], vec3(0.0, c0, -0.05), i.tone(0.93)); continue; }
                    let line = [(-0.5, 0.0), (-0.22, 0.085), (0.22, 0.085), (0.5, 0.0f32)].map(|(a, h)| (x + a * w, h)); let (l0, l1) = (0.012, 0.052);
                    for e in line.windows(2) { let n = vec3(e[0].1 - e[1].1, e[1].0 - e[0].0, 0.0).normalize_or(Vec3::Y); p.lay(&[vec3(e[0].0, e[0].1 + l0, z0), vec3(e[1].0, e[1].1 + l0, z0), vec3(e[1].0, e[1].1 + l1, z1), vec3(e[0].0, e[0].1 + l1, z1)], n - Vec3::Z * 0.1, if n.x < -0.01 { i.tone(0.9) } else { i }); }
                    p.lay(&[vec3(line[0].0, 0.0, z1), vec3(line[3].0, 0.0, z1), vec3(line[2].0, line[2].1 + l1, z1), vec3(line[1].0, line[1].1 + l1, z1)], Vec3::Z, i.tone(0.5));
                } }
            })),
        }
    });
    let cap = match style { 0 => own.tone(0.9), 2 => Ink::metal(c::GALV), _ => own.tone(0.75) };
    let y = ROOF_RISE + if style == 3 { 0.16 } else { 0.1 };
    if p.lod > 0 { return p.prism(&[vec2(-E, y - 0.14), vec2(-E, y + 0.02), vec2(-E + 0.13, y - 0.1)], -E, E, cap); }
    let n = if style == 0 || style == 3 { 1 } else { 2 };
    let w = U / n as f32;
    for k in 0..n {
        let x = -E + w * k as f32;
        let i = cap.tone(grain(k * 3, 0.88, 1.06));
        p.prism_by(&[vec2(-E, y - 0.16), vec2(-E, y + 0.035), vec2(-E + 0.06, y + 0.015), vec2(-E + 0.15, y - 0.09), vec2(-E + 0.13, y - 0.13)], x, x + w - if k + 1 < n { 0.008 } else { 0.0 }, |q| if q == 1 { i.tone(1.15) } else { i }, i.tone(0.7));
    }
}
fn slates(p: &mut P, own: Ink, run: f32, solar: bool) {
    let n = if solar { 4 } else { 7 };
    let (c0, w) = (run / n as f32, U / if p.lod == 0 { 4.0 } else { 2.0 });
    p.keep(|p| p.veneer(|p| for r in 0..n {
        let (z0, z1) = (c0 * r as f32, c0 * (r + 1) as f32 + if r + 1 == n { 0.03 } else { 0.0 }); let (l0, l1) = (0.034, 0.07);
        if p.lod == 0 { p.lay(&[vec3(-E, 0.03, z1), vec3(E, 0.03, z1), vec3(E, l1, z1), vec3(-E, l1, z1)], Vec3::Z, own.tone(0.4)); for s in [-1.0, 1.0] { p.lay(&[vec3(s * E, 0.02, z0), vec3(s * E, l0, z0), vec3(s * E, l1, z1), vec3(s * E, 0.02, z1)], Vec3::X * s, own.tone(0.7)); } }
        let end = z1 - if p.lod > 0 { 0.02 } else { 0.0 };
        for k in 0..if p.lod == 0 { 5 } else { 3 } {
            let x = -E + w * k as f32 - if r % 2 == 1 { w * 0.5 } else { 0.0 };
            let (a, b) = (x.max(-E), (x + w).min(E)); let t = chance(r * 5 + k + 1, 12);
            if b - a < 0.02 { continue; } let (a, b) = (if a > -E { a + 0.005 } else { a }, if b < E { b - 0.005 } else { b });
            p.lay(&[vec3(a, l0, z0), vec3(b, l0, z0), vec3(b, l1, end), vec3(a, l1, end)], vec3(0.0, c0, l0 - l1), if t > 0.9 { wood(0x8B8F86) } else { own.tone(0.78 + 0.34 * t) });
        }
    }));
    if solar { for (a, b) in [(0.14, run * 0.5 - 0.03), (run * 0.5 + 0.03, run - 0.16)] {
        p.keep(|p| p.span(vec3(-E + 0.06, 0.06, a), vec3(E - 0.06, 0.125, b), 0.0, Ink::metal(0xC6CDD2)));
        p.keep(|p| p.veneer(|p| p.both(|p, s| p.flat((s * 0.02, s * (E - 0.095)), (a + 0.035, b - 0.035), 0.132, Ink::sheen(c::CELLS)))));
        p.near(|p| for x in [-0.5, -0.2, 0.2, 0.5] { p.span(vec3(x - 0.004, 0.13, a + 0.035), vec3(x + 0.004, 0.1345, b - 0.035), 0.0, Ink::sheen(0x8FA4C8)); });
    } }
}
fn thatch(p: &mut P, own: Ink, run: f32) {
    let n = if p.lod == 0 { 6 } else { 3 };
    let w = U / n as f32;
    p.keep(|p| p.veneer(|p| for r in 0..3 {
        let (z0, z1) = (run * r as f32 / 3.0 - 0.02, run * (r + 1) as f32 / 3.0 + if r == 2 { 0.05 } else { 0.06 });
        for k in 0..n {
            let z1 = z1 + 0.06 * chance(k + r * 7, 2) - 0.02; let (a, b) = (-E + w * k as f32, -E + w * (k + 1) as f32);
            let i = own.tone((0.76 + 0.12 * r as f32) * grain(k * 3 + r * 5, 0.82, 1.08));
            p.lay(&[vec3(a, 0.07, z0), vec3(b, 0.07, z0), vec3(b, 0.15, z1), vec3(a, 0.15, z1)], vec3(0.0, 1.0, -0.15), i); p.lay(&[vec3(a, 0.02, z1), vec3(b, 0.02, z1), vec3(b, 0.15, z1), vec3(a, 0.15, z1)], Vec3::Z, i.tone(0.66));
        }
        for s in [-1.0, 1.0] { p.lay(&[vec3(s * E, 0.0, z0), vec3(s * E, 0.07, z0), vec3(s * E, 0.15, z1), vec3(s * E, 0.0, z1)], Vec3::X * s, own.tone(0.6)); }
    }));
    if p.lod > 0 { return; }
    p.veneer(|p| for k in 0..9 { let x = -E + U * (k as f32 + 0.5) / 9.0; p.wide((x - 0.05, x + 0.05), (-0.04 - 0.05 * chance(k, 4), 0.06), run + 0.075, 1.0, own.tone(0.66 + 0.2 * chance(k, 9))); });
    p.both(|p, s| p.pipe(vec3(s * E * 0.6, 0.17, 0.1), vec3(s * E * 0.6, 0.18, run - 0.25), 0.028, 5, wood(c::LARCH_DK)));
    p.pipe(vec3(-E, 0.165, run * 0.4), vec3(E, 0.165, run * 0.4), 0.026, 5, wood(c::LARCH_DK));
}
/// A ship's stair, ten treads up a storey toward +z, with a hand rail each side.
fn stair(p: &mut P, style: u8) {
    let steel = style == 1;
    let (tread, side, hand) = if steel { (Ink::metal(c::GALV_LT), Ink::metal(c::GALV_DK), Ink::metal(0xD3D9DD)) } else { (wood(c::LARCH_LT), wood(c::LARCH_DK).tone(1.15), wood(0xEDE6D4)) };
    p.both(|p, s| p.prism(&[vec2(-E, 0.0), vec2(-E, 0.18), vec2(E - 0.05, H), vec2(E, H), vec2(E, H - 0.2), vec2(-E + 0.13, 0.0)], s * 0.6 - 0.035, s * 0.6 + 0.035, side));
    let n = 10;
    if p.lod > 0 {
        p.keep(|p| p.veneer(|p| for k in 0..n { let (y, z) = (H * (k + 1) as f32 / n as f32, -E + U * (k as f32 + 0.5) / n as f32 + 0.02); let i = tread.tone(grain(k * 3, 0.84, 1.0)); p.flat((-0.565, 0.565), (z - 0.12, z + 0.12), y, i); p.wide((-0.565, 0.565), (y - 0.05, y), z - 0.12, -1.0, i.tone(0.9)); p.lay(&[vec3(-0.565, y - 0.05, z - 0.12), vec3(0.565, y - 0.05, z - 0.12), vec3(0.565, y - 0.05, z + 0.12), vec3(-0.565, y - 0.05, z + 0.12)], -Vec3::Y, i.tone(0.7)); }));
        return p.keep(|p| p.both(|p, s| { let x = s * 0.6; let (a, b) = (vec3(x, 0.92, -E + 0.04), vec3(x, H + 0.92, E - 0.06)); p.beam(a, b, 0.08, 0.06, 0.0, if steel { hand } else { tread }); for t in [0.0, 1.0] { let q = a.lerp(b, t); p.block(q - Vec3::Y * 0.46, vec3(0.06, 0.94, 0.06), 0.0, hand); } }));
    }
    for k in 0..n {
        let t = (k + 1) as f32 / n as f32;
        let z = -E + U * (k as f32 + 0.5) / n as f32 + 0.02;
        p.keep(|p| p.plank(vec3(0.0, H * t - 0.025, z), vec3(1.13, 0.05, 0.24), 0.012, tread.tone(grain(k * 3, 0.84, 1.0))));
        p.near(|p| if steel { p.span(vec3(-0.56, H * t - 0.001, z - 0.125), vec3(0.56, H * t + 0.004, z - 0.095), 0.0, wood(c::YELLOW)); } else { for s in [-0.5, 0.5] { p.nail(vec3(s, H * t, z), Vec3::Y, 0.013, Ink::metal(c::GALV_DK)); } });
    }
    p.both(|p, s| {
        let x = s * 0.6;
        let (a, b) = (vec3(x, 0.92, -E + 0.04), vec3(x, H + 0.92, E - 0.06));
        p.keep(|p| {
            for t in [0.0, 0.5, 1.0] { let q = a.lerp(b, t); if steel { p.rod(q - Vec3::Y * 0.9, q, 0.024, 0.024, 6, hand); } else { p.block(q - Vec3::Y * 0.46, vec3(0.07, 0.94, 0.07), 0.014, hand); } }
            if steel { p.rod(a, b, 0.028, 0.028, 8, hand); } else { p.beam(a, b, 0.1, 0.06, 0.018, tread); }
        });
        let low = Vec3::Y * 0.42;
        if steel { p.rod(a - low, b - low, 0.016, 0.016, 6, hand.tone(0.8)); } else { p.beam(a - low, b - low, 0.035, 0.05, 0.01, hand.tone(0.9)); }
    });
}
const TOP: f32 = H - DECK;
/// A strap round a block whose corners are cut: half as wide as `h`, the cut `b`, from y0 to y1.
fn strap(p: &mut P, h: f32, b: f32, y0: f32, y1: f32, i: Ink) {
    if p.lod > 1 { return; }
    let ring = [(h, b - h), (h, h - b), (h - b, h), (b - h, h), (-h, h - b), (-h, b - h), (b - h, -h), (h - b, -h)];
    p.veneer(|p| for k in 0..8 { let (a, e) = (ring[k], ring[(k + 1) % 8]); p.lay(&[vec3(a.0, y0, a.1), vec3(e.0, y0, e.1), vec3(e.0, y1, e.1), vec3(a.0, y1, a.1)], vec3(a.0 + e.0, 0.0, a.1 + e.1), i); });
}
fn float(p: &mut P, style: u8) {
    match style {
        // Steel drums in a timber cradle, as seasteaders have built from the start.
        1 => {
            for (k, (x, y, hue)) in [(-0.365, 0.52, 0x3F719F), (0.365, 0.52, 0x4F8A7A), (-0.365, 1.55, 0xB5573A), (0.365, 1.55, 0x3F719F)].iter().enumerate() {
                let i = wood(*hue).tone(1.0 - 0.06 * (k % 2) as f32);
                p.at(put(vec3(*x, *y, 0.0)) * Mat4::from_rotation_x(PI / 2.0), |p| {
                    p.keep(|p| p.lathe(&[(0.34, -0.68), (0.34, 0.68)], if p.lod == 0 { 10 } else { 9 }, i));
                    if p.lod == 0 { p.keep(|p| p.veneer(|p| for q in [-0.6, 0.6] { p.at(put(vec3(0.0, q - 0.03, 0.0)), |p| p.lathe_by(&[vec2(0.35, 0.0), vec2(0.35, 0.06)], 10, |_| i.tone(0.66))); })); }
                });
            }
            let t = wood(c::LARCH);
            for (y, always) in [(0.09, false), (1.03, false), (2.06, true), (TOP - 0.07, true)] { if always || p.lod == 0 { for z in [-0.5, 0.5] { p.block(vec3(0.0, y, z), vec3(U - 0.03, 0.14, 0.14), 0.0, t.tone(0.85 + 0.1 * z)); } } }
            p.keep(|p| p.four(0.665, 0.58, |p, q| p.span(q - vec3(0.065, 0.0, 0.065), q + vec3(0.065, TOP - 0.14, 0.065), 0.0, t)));
        }
        2 => {
            let i = wood(c::CONCRETE);
            p.span(vec3(-0.72, 0.0, -0.72), vec3(0.72, TOP - 0.14, 0.72), 0.06, i.tone(0.94));
            p.span(vec3(-0.66, TOP - 0.15, -0.66), vec3(0.66, TOP, 0.66), 0.03, i.tone(1.06));
            if p.lod > 1 { return; }
            for y in [0.88, 1.74] { strap(p, 0.725, 0.06, y - 0.015, y + 0.015, i.tone(0.6)); }
            p.near(|p| for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| for (x, y) in [(-0.4, 0.45), (0.4, 0.45), (-0.4, 1.3), (0.4, 1.3), (-0.4, 2.1), (0.4, 2.1)] { p.nail(vec3(x, y, 0.72), Vec3::Z, 0.035, i.tone(0.45)); }); });
        }
        // A moulded float, ribbed and rounded, bolted to the next through its lugs.
        _ => {
            let i = Ink::sheen(0x4379AC);
            if p.lod > 1 { return p.span(vec3(-0.69, 0.0, -0.69), vec3(0.69, TOP, 0.69), 0.0, i.tone(0.9)); }
            p.keep(|p| p.span(vec3(-0.68, 0.02, -0.68), vec3(0.68, TOP - 0.03, 0.68), 0.14, i));
            if p.lod == 1 { p.keep(|p| p.veneer(|p| for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| for x in [-0.36, 0.0, 0.36] { p.wide((x - 0.1, x + 0.1), (0.24, TOP - 0.24), 0.7, 1.0, i.tone(0.86)); }); })); return strap(p, 0.702, 0.15, 1.36, 1.48, i.tone(0.62)); }
            for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| for x in [-0.36, 0.0, 0.36] { p.prism_by(&[vec2(0.6, 0.18), vec2(0.71, 0.3), vec2(0.71, TOP - 0.3), vec2(0.6, TOP - 0.18)], x - 0.1, x + 0.1, |k| if k == 2 { i.tone(1.3) } else { i.tone(0.86) }, i.tone(0.7)); }); }
            strap(p, 0.7, 0.15, 1.36, 1.48, i.tone(0.62));
            p.four(0.58, 0.58, |p, q| p.block(q + Vec3::Y * (TOP - 0.05), vec3(0.15, 0.1, 0.15), 0.0, i.tone(1.1)));
            p.span(vec3(-0.5, TOP - 0.04, -0.5), vec3(0.5, TOP, 0.5), 0.0, wood(c::LARCH_DK));
        }
    }
}
fn ballast(p: &mut P) {
    let i = wood(0xA4A59F);
    p.span(vec3(-0.72, 0.0, -0.72), vec3(0.72, TOP - 0.2, 0.72), 0.1, i);
    p.prism(&[vec2(-0.66, TOP - 0.2), vec2(-0.56, TOP), vec2(0.56, TOP), vec2(0.66, TOP - 0.2)], -0.6, 0.6, i.tone(1.08));
    strap(p, 0.725, 0.1, 1.2, 1.24, i.tone(0.6));
    for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| {
        p.span(vec3(-0.34, 1.5, 0.7), vec3(0.34, 2.0, 0.735), 0.014, if a % 2 == 0 { wood(c::YELLOW) } else { i.tone(0.85) });
        p.near(|p| if a % 2 == 0 { for k in 0..3 { let x = -0.22 + k as f32 * 0.22; p.at(put(vec3(x, 1.75, 0.737)) * Mat4::from_rotation_z(-0.4), |p| p.block(Vec3::ZERO, vec3(0.08, 0.4, 0.006), 0.0, wood(c::DARK))); } });
    }); }
    p.both(|p, s| p.at(put(vec3(s * 0.35, TOP - 0.02, 0.0)) * Mat4::from_rotation_x(PI / 2.0), |p| p.hoop(Vec3::ZERO, 0.09, 0.022, 10, Ink::metal(c::GALV))));
}
fn leg(p: &mut P) {
    let i = Ink::metal(c::GALV);
    p.keep(|p| p.rod(Vec3::ZERO, vec3(0.0, H, 0.0), 0.14, 0.14, 12, i));
    for (y, up) in [(0.0, true), (H - 0.09, false)] {
        p.drum(vec3(0.0, y, 0.0), 0.27, 0.09, 12, i.tone(0.72));
        p.near(|p| for k in 0..6 { p.drum(around(k, 6, 0.215) + Vec3::Y * if up { 0.085 } else { y - 0.025 }, 0.025, 0.03, 6, Ink::metal(c::GALV_LT)); });
    }
    p.drum(vec3(0.0, 1.25, 0.0), 0.152, 0.5, 12, wood(c::YELLOW));
    for k in 0..4 { p.at(spin(k as f32 * 90.0), |p| { p.prism(&[vec2(-0.015, 0.08), vec2(0.015, 0.08), vec2(0.015, 0.42), vec2(-0.015, 0.42)], 0.13, 0.17, i.tone(0.8)); p.near(|p| p.lump(vec3(0.14, 0.5 + 0.14 * k as f32, 0.0), vec3(0.04, 0.06, 0.04), 3, 5, 0.2, k as u32, wood(0xD3CDBA))); }); }
}
/// A wall of steel under the water: plate between frames.
fn plate(p: &mut P, hole: Option<f32>) {
    let (pl, fr) = (Ink::metal(0xC3CBC8), Ink::metal(c::GALV));
    if p.lod > 1 { return p.span(vec3(-E, 0.0, E - 0.19), vec3(E, H, E + 0.02), 0.0, pl.tone(0.85)); }
    let (z0, z1) = (E - 0.15, E - 0.02);
    if p.lod == 1 {
        p.keep(|p| p.span(vec3(-E, 0.0, E - 0.17), vec3(E, H, E + 0.005), 0.0, pl));
        return p.keep(|p| p.veneer(|p| for s in [1.0, -1.0] { let z = if s > 0.0 { E + 0.028 } else { E - 0.188 }; for (a, b) in [(0.0, 0.2), (H - 0.2, H)] { p.wide((-E, E), (a, b), z, s, fr); } p.both(|p, e| p.wide((e * (E - 0.12), e * E), (0.2, H - 0.2), z, s, fr.tone(0.92))); }));
    }
    match hole {
        None => p.span(vec3(-E, 0.0, z0), vec3(E, H, z1), 0.0, pl),
        Some(r) => { let y = 1.12; p.both(|p, s| p.span(vec3(s * r, 0.0, z0), vec3(s * E, H, z1), 0.0, pl)); p.span(vec3(-r, 0.0, z0), vec3(r, y - r, z1), 0.0, pl); p.span(vec3(-r, y + r, z0), vec3(r, H, z1), 0.0, pl); }
    }
    for (a, b) in [(0.0, 0.2), (H - 0.2, H)] { p.span(vec3(-E, a, E - 0.19), vec3(E, b, E + 0.03), 0.02, fr); }
    p.both(|p, s| p.span(vec3(s * (E - 0.12), 0.2, E - 0.185), vec3(s * E, H - 0.2, E + 0.024), 0.0, fr.tone(0.92)));
    p.near(|p| for k in 0..7 {
        let t = k as f32 / 6.0;
        p.both(|p, s| p.nail(vec3(s * (E - 0.06), 0.35 + 2.3 * t, E + 0.024), Vec3::Z, 0.022, Ink::metal(c::GALV_LT)));
        if k < 6 { for y in [0.1, H - 0.1] { p.nail(vec3(-0.55 + 0.22 * k as f32, y, E + 0.03), Vec3::Z, 0.022, Ink::metal(c::GALV_LT)); } }
    });
}
fn ribs(p: &mut P) {
    if p.lod > 1 { return; }
    if p.lod == 1 { return p.keep(|p| p.veneer(|p| { for x in [-0.32, 0.0, 0.32] { p.wide((x - 0.045, x + 0.045), (0.2, H - 0.2), E + 0.02, 1.0, Ink::metal(c::GALV)); } p.wide((-E + 0.12, E - 0.12), (1.43, 1.53), E + 0.016, 1.0, Ink::metal(c::GALV)); })); }
    for x in [-0.32, 0.0, 0.32] { p.span(vec3(x - 0.045, 0.2, E - 0.03), vec3(x + 0.045, H - 0.2, E + 0.025), 0.016, Ink::metal(c::GALV).tone(1.05)); }
    p.span(vec3(-E + 0.12, 1.43, E - 0.03), vec3(E - 0.12, 1.53, E + 0.005), 0.012, Ink::metal(c::GALV));
}
fn port(p: &mut P) {
    if p.lod > 1 { return; }
    if p.lod == 1 { return p.keep(|p| p.veneer(|p| for s in [1.0, -1.0] { p.at(put(vec3(0.0, 1.65, if s > 0.0 { E + 0.012 } else { E - 0.176 })) * Mat4::from_rotation_x(s * PI / 2.0), |p| p.lathe_by(&[vec2(0.46, 0.0), vec2(0.35, 0.02), vec2(0.0, 0.03)], 12, |k| if k == 0 { Ink::metal(c::BRASS) } else { Ink::sheen(0x4F8C9C) })); })); }
    for (z, s) in [(E - 0.02, 1.0f32), (E - 0.15, -1.0)] {
        p.at(put(vec3(0.0, 1.65, z)) * Mat4::from_rotation_x(s * PI / 2.0), |p| {
            p.hoop_of(Vec3::ZERO, 0.4, 0.075, 0.07, 18, 6, Ink::metal(c::BRASS));
            p.keep(|p| p.lathe(&[(0.37, -0.01), (0.37, 0.01), (0.2, 0.04), (0.0, 0.05)], 16, Ink::sheen(0x4F8C9C)));
            p.near(|p| for k in 0..8 { p.drum(around(k, 8, 0.4) + Vec3::Y * 0.055, 0.026, 0.03, 6, Ink::metal(c::BRASS).tone(0.75)); });
        });
    }
}
fn glasswall(p: &mut P, style: u8) {
    let fr = Ink::metal(c::GALV);
    let w = if style == 1 { 0.05 } else { 0.12 };
    for (a, b) in [(0.0, 0.2), (H - 0.2, H)] { p.span(vec3(-E, a, E - 0.19), vec3(E, b, E + 0.03), 0.02, fr); }
    p.keep(|p| p.both(|p, s| p.span(vec3(s * (E - w), 0.2, E - 0.17), vec3(s * E, H - 0.2, E + 0.015), 0.0, fr.tone(0.9))));
    p.span(vec3(-E + w, 0.2, E - 0.12), vec3(E - w, H - 0.2, E - 0.04), 0.0, glass(0xA6DCE4));
    if style == 0 { p.span(vec3(-E + w, 1.45, E - 0.17), vec3(E - w, 1.54, E + 0.015), 0.014, fr.tone(0.95)); }
    p.span(vec3(-E + w, 0.2, E - 0.15), vec3(E - w, 0.235, E - 0.01), 0.0, wood(c::RUBBER));
    p.near(|p| for k in 0..6 { for y in [0.1, H - 0.1] { p.nail(vec3(-0.6 + 0.24 * k as f32, y, E + 0.03), Vec3::Z, 0.022, Ink::metal(c::GALV_LT)); } });
}
fn lock(p: &mut P) {
    let (r, y, z) = (0.62, 1.12, E - 0.02);
    if p.lod == 1 {
        plate(p, None);
        for s in [1.0, -1.0] { p.keep(|p| p.veneer(|p| p.at(put(vec3(0.0, y, if s > 0.0 { z + 0.006 } else { E - 0.156 })) * Mat4::from_rotation_x(s * PI / 2.0), |p| p.lathe_by(&[vec2(0.7, 0.0), vec2(0.56, 0.02), vec2(0.0, 0.025)], 15, |k| if k == 0 { Ink::metal(c::GALV).tone(0.85) } else { wood(c::DARK) })))); }
        return p.keep(|p| p.at(put(vec3(0.58, y, z + 0.67)) * Mat4::from_rotation_z(-PI / 2.0), |p| p.lathe(&[(0.6, -0.04), (0.6, 0.04), (0.0, 0.12)], 15, Ink::metal(0xC9573C))));
    }
    plate(p, Some(r));
    if p.lod > 1 { return p.span(vec3(-0.5, y - 0.5, E), vec3(0.5, y + 0.5, E + 0.03), 0.0, wood(c::DARK)); }
    // The corners between the square hole and the round ring.
    p.keep(|p| p.veneer(|p| p.four(1.0, 1.0, |p, q| for k in 0..3 {
        let at = |k: usize| { let a = k as f32 / 3.0 * PI / 2.0; vec2(a.cos() * q.x, a.sin() * q.z) * r * 0.98 }; let (a, b) = (at(k), at(k + 1));
        for (z, s) in [(z, 1.0), (E - 0.15, -1.0)] { p.lay(&[vec3(a.x, y + a.y, z), vec3(b.x, y + b.y, z), vec3(r * q.x, y + r * q.z, z)], Vec3::Z * s, Ink::metal(0xC3CBC8)); }
    })));
    p.at(put(vec3(0.0, y, z - 0.06)) * Mat4::from_rotation_x(PI / 2.0), |p| { p.hoop_of(Vec3::ZERO, r, 0.085, 0.13, 16, 4, Ink::metal(c::GALV).tone(0.85)); p.near(|p| for k in 0..10 { p.drum(around(k, 10, r) + Vec3::Y * 0.12, 0.026, 0.03, 6, Ink::metal(c::GALV_LT)); }); });
    // The door, swung open on its hinge.
    let b = Ink::metal(c::BRASS);
    p.at(put(vec3(0.58, y, z + 0.67)) * Mat4::from_rotation_z(-PI / 2.0), |p| {
        p.lathe(&[(0.56, -0.05), (0.6, -0.02), (0.6, 0.03), (0.5, 0.07), (0.0, 0.12)], 14, Ink::metal(0xC9573C));
        p.hoop_of(vec3(0.0, 0.14, 0.0), 0.2, 0.022, 0.022, 8, 4, b);
        p.rod(vec3(0.0, 0.1, 0.0), vec3(0.0, 0.155, 0.0), 0.04, 0.04, 8, b);
        for k in 0..4 { p.rod(vec3(0.0, 0.14, 0.0), around(k, 4, 0.2) + Vec3::Y * 0.14, 0.016, 0.016, 5, b); }
    });
    p.block(vec3(0.64, y, z + 0.07), vec3(0.12, 0.4, 0.14), 0.02, Ink::metal(c::GALV_DK));
}
fn post(p: &mut P, style: u8) {
    let top = H - DECK;
    if style == 1 {
        p.keep(|p| p.rod(vec3(0.0, 0.05, 0.0), vec3(0.0, top - 0.04, 0.0), 0.095, 0.095, 12, Ink::metal(0xA9B2B8)));
        for (y, b) in [(0.03, 0.06), (top - 0.03, top - 0.085)] { p.block(vec3(0.0, y, 0.0), vec3(0.4, 0.06, 0.4), 0.012, Ink::metal(c::GALV_DK)); p.near(|p| p.four(0.15, 0.15, |p, q| p.drum(q + Vec3::Y * b, 0.022, 0.025, 6, Ink::metal(c::GALV_LT)))); }
        return;
    }
    let i = wood(c::LARCH_LT);
    p.span(vec3(-0.1, 0.1, -0.1), vec3(0.1, top - 0.1, 0.1), 0.026, i);
    p.block(vec3(0.0, 0.09, 0.0), vec3(0.25, 0.18, 0.25), 0.014, Ink::metal(c::GALV_DK));
    p.block(vec3(0.0, top - 0.06, 0.0), vec3(0.34, 0.12, 0.28), 0.02, i.tone(0.78));
    p.both(|p, s| p.beam(vec3(s * 0.08, top - 0.52, 0.0), vec3(s * 0.42, top - 0.06, 0.0), 0.1, 0.1, 0.018, i.tone(0.88)));
    p.near(|p| for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| p.nail(vec3(0.0, 0.1, 0.125), Vec3::Z, 0.022, Ink::metal(c::GALV_LT))); });
}
fn pane(p: &mut P, style: u8) {
    let z = E - 0.07;
    let g = glass(0xD6ECE8);
    if style == 1 {
        p.span(vec3(-E, 0.0, z - 0.07), vec3(E, 0.11, z + 0.07), 0.014, wood(c::STONE));
        p.span(vec3(-E, H - 0.11, z - 0.06), vec3(E, H, z + 0.06), 0.012, Ink::metal(c::GALV));
        return p.span(vec3(-E + 0.006, 0.11, z - 0.014), vec3(E - 0.006, H - 0.11, z + 0.014), 0.0, g);
    }
    let fr = wood(0xE9E7DF);
    p.span(vec3(-E, 0.0, z - 0.06), vec3(E, 0.12, z + 0.06), 0.014, fr.tone(0.85));
    p.span(vec3(-E, H - 0.12, z - 0.06), vec3(E, H, z + 0.06), 0.014, fr);
    p.keep(|p| { p.both(|p, s| p.span(vec3(s * (E - 0.055), 0.12, z - 0.05), vec3(s * E, H - 0.12, z + 0.05), 0.0, fr)); p.span(vec3(-E + 0.055, 2.1, z - 0.04), vec3(E - 0.055, 2.16, z + 0.04), 0.012, fr); });
    for (a, b) in [(0.12, 2.1), (2.16, H - 0.12)] { p.span(vec3(-E + 0.055, a, z - 0.014), vec3(E - 0.055, b, z + 0.014), 0.0, g); }
}
fn glassblock(p: &mut P) {
    let (g, m, w) = (glass(0xCFEBEA), wood(c::TRIM), 0.72);
    p.span(vec3(-w, 0.0, -w), vec3(w, 0.12, w), 0.016, m);
    p.span(vec3(-w, TOP - 0.08, -w), vec3(w, TOP, w), 0.016, m);
    if p.lod > 1 { return p.span(vec3(-w, 0.12, -w), vec3(w, TOP - 0.08, w), 0.0, g); }
    let n = if p.lod == 0 { 6 } else { 4 };
    let h = (TOP - 0.2) / n as f32;
    for r in 0..n {
        for k in 0..3 { p.block(vec3((k as f32 - 1.0) * 0.48, 0.12 + h * (r as f32 + 0.5), 0.0), vec3(0.455, h - 0.025, 1.41), 0.03, g.tone(grain(r * 3 + k, 0.86, 1.0))); }
        if r > 0 { let y = 0.12 + h * r as f32; p.span(vec3(-w + 0.01, y - 0.0125, -w + 0.01), vec3(w - 0.01, y + 0.0125, w - 0.01), 0.0, m.tone(0.9)); }
    }
}
fn glassfloor(p: &mut P, style: u8) {
    let fr = Ink::metal(c::GALV_LT);
    let g = glass(0xC6E6E6);
    if p.lod > 1 {
        return p.keep(|p| p.veneer(|p| { let e = E - 0.07;
            p.both(|p, s| { p.flat((-E, E), (s * e, s * E), 0.0, fr); p.flat((s * e, s * E), (-e, e), 0.0, fr); p.wide((-E, E), (-0.2, 0.0), s * E, s, fr); p.lay(&[vec3(s * E, -0.2, -E), vec3(s * E, 0.0, -E), vec3(s * E, 0.0, E), vec3(s * E, -0.2, E)], Vec3::X * s, fr); });
            for s in [1.0, -1.0] { p.lay(&[vec3(-e, -0.03, -e), vec3(e, -0.03, -e), vec3(e, -0.03, e), vec3(-e, -0.03, e)], Vec3::Y * s, g); } }));
    }
    if p.lod > 0 {
        p.keep(|p| { p.both(|p, s| p.span(vec3(-E, -0.2, s * (E - 0.07)), vec3(E, 0.0, s * E), 0.0, fr)); p.both(|p, s| p.span(vec3(s * (E - 0.07), -0.2, -E + 0.07), vec3(s * E, 0.0, E - 0.07), 0.0, fr)); });
        if style == 0 { p.keep(|p| p.veneer(|p| { p.flat((-E + 0.07, E - 0.07), (-0.035, 0.035), 0.0, fr.tone(0.92)); p.flat((-0.035, 0.035), (-E + 0.07, E - 0.07), -0.002, fr.tone(0.92)); })); }
        return p.keep(|p| p.veneer(|p| { let e = E - 0.07; for s in [1.0, -1.0] { p.lay(&[vec3(-e, -0.03, -e), vec3(e, -0.03, -e), vec3(e, -0.03, e), vec3(-e, -0.03, e)], Vec3::Y * s, g); } }));
    }
    p.keep(|p| {
        p.both(|p, s| p.span(vec3(-E, -0.2, s * (E - 0.07)), vec3(E, 0.0, s * E), 0.0, fr));
        p.both(|p, s| p.span(vec3(s * (E - 0.07), -0.2, -E + 0.07), vec3(s * E, 0.0, E - 0.07), 0.0, fr));
        if style == 0 { p.span(vec3(-E + 0.07, -0.16, -0.035), vec3(E - 0.07, 0.0, 0.035), 0.0, fr.tone(0.92)); p.both(|p, s| p.span(vec3(-0.035, -0.16, s * 0.035), vec3(0.035, 0.0, s * (E - 0.07)), 0.0, fr.tone(0.92))); }
    });
    if style == 0 { p.four(0.3575, 0.3575, |p, q| p.block(q - Vec3::Y * 0.04, vec3(0.64, 0.06, 0.64), 0.0, g)); } else { p.span(vec3(-E + 0.07, -0.07, -E + 0.07), vec3(E - 0.07, -0.01, E - 0.07), 0.0, g); }
    p.near(|p| p.four(E - 0.035, E - 0.035, |p, q| p.nail(q, Vec3::Y, 0.018, Ink::metal(c::GALV_DK))));
}
fn ladder(p: &mut P, style: u8) {
    let steel = style == 1;
    let i = if steel { Ink::metal(0xC4CCD0) } else { wood(c::LARCH_LT) };
    let (a, b) = (vec3(0.0, 0.0, -0.3), vec3(0.0, H + 0.75, 0.62));
    let n = 11;
    if p.lod > 0 {
        p.both(|p, s| { let o = vec3(s * 0.28, 0.0, 0.0); if steel { p.pipe(a + o, b + o, 0.036, 4, i); } else { p.keep(|p| p.beam(a + o, b + o, 0.06, 0.13, 0.0, i)); } });
        if p.lod > 1 { return; }
        return p.keep(|p| p.veneer(|p| for k in 0..n { let q = a.lerp(b, (k as f32 + 0.8) / (n as f32 + 2.2)); p.cord(q - Vec3::X * 0.27, q + Vec3::X * 0.27, (b - a).cross(Vec3::X).normalize() * if steel { 1.0 } else { -1.0 }, if steel { 0.045 } else { 0.1 }, i.tone(grain(k * 3, 0.78, 0.94))); }));
    }
    p.keep(|p| {
        p.both(|p, s| { let o = vec3(s * 0.28, 0.0, 0.0); if steel { p.rod(a + o, b + o, 0.034, 0.034, 8, i); } else { p.beam(a + o, b + o, 0.06, 0.13, 0.018, i); } });
        for k in 0..n { let q = a.lerp(b, (k as f32 + 0.8) / (n as f32 + 2.2)); if steel { p.rod(q - Vec3::X * 0.27, q + Vec3::X * 0.27, 0.02, 0.02, 6, i.tone(0.82)); } else { p.plank(q, vec3(0.51, 0.045, 0.11), 0.01, i.tone(grain(k * 3, 0.78, 0.94))); } }
    });
    p.both(|p, s| p.block(vec3(s * 0.28, 0.03, -0.29), vec3(0.14, 0.06, 0.18), 0.014, wood(c::RUBBER).tone(1.5)));
    if steel { p.both(|p, s| p.beam(a.lerp(b, 0.78) + vec3(s * 0.28, 0.0, 0.0), vec3(s * 0.28, H - 0.06, E - 0.01), 0.04, 0.04, 0.0, i.tone(0.8))); p.near(|p| for t in [0.62, 0.82] { p.hoop(a.lerp(b, t) - Vec3::Z * 0.3, 0.33, 0.016, 14, wood(c::YELLOW)); }); }
}
fn gate(p: &mut P, style: u8) {
    let steel = style == 1;
    let (z, w) = (E - 0.075, 0.42);
    let i = if steel { Ink::metal(0xD3D9DD) } else { wood(0xEDE6D4) };
    p.keep(|p| p.both(|p, s| {
        for x in [E - 0.06, w + 0.06] { if steel { p.rod(vec3(s * x, 0.0, z), vec3(s * x, 1.0, z), 0.036, 0.036, 8, i); } else { p.block(vec3(s * x, 0.48, z), vec3(0.12, 0.96, 0.12), 0.02, i); } }
        if steel { for y in [0.5, 0.98] { p.rod(vec3(s * (w + 0.06), y, z), vec3(s * E, y, z), 0.028, 0.028, 6, i); } } else { p.span(vec3(s * w, 0.955, z - 0.085), vec3(s * E, 1.025, z + 0.085), 0.02, wood(c::LARCH_LT).tone(0.92)); p.span(vec3(s * (w + 0.12), 0.45, z - 0.03), vec3(s * (E - 0.12), 0.52, z + 0.03), 0.0, i.tone(0.9)); }
    }));
    // The leaf, swung out and back.
    p.at(put(vec3(w + 0.03, 0.0, z + 0.09)) * spin(-80.0), |p| {
        if steel {
            p.keep(|p| { for y in [0.14, 0.52, 0.92] { p.rod(vec3(0.0, y, 0.0), vec3(0.78, y, 0.0), 0.022, 0.022, 6, i); } for x in [0.02, 0.76] { p.rod(vec3(x, 0.12, 0.0), vec3(x, 0.94, 0.0), 0.024, 0.024, 6, i); } });
        } else {
            for k in 0..5 { let up = 0.03 * (2.0 - (k as f32 - 2.0).abs()); p.keep(|p| p.block(vec3(0.08 + k as f32 * 0.155, 0.5 + up, 0.0), vec3(0.125, 0.8 + up * 2.0, 0.035), 0.01, i.tone(grain(k, 0.88, 1.0)))); }
            for y in [0.26, 0.74] { p.span(vec3(0.0, y - 0.045, 0.015), vec3(0.78, y + 0.045, 0.055), 0.01, i.tone(0.82)); }
            p.beam(vec3(0.06, 0.29, 0.035), vec3(0.72, 0.71, 0.035), 0.035, 0.07, 0.0, i.tone(0.82));
        }
        p.ball(vec3(0.74, 0.62, -0.045), Vec3::splat(0.035), 5, 7, Ink::metal(c::BRASS));
    });
}
