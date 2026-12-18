//! What a home is fitted with: light, beds, tables, gardens, and the places one works and trades at. Drawn facing +z.
use super::*;
pub(super) fn draw(p: &mut P, id: PartId, style: u8) {
    match id {
        PartId::Lamp => lamp_post(p, style),
        PartId::Awning => awning(p, style),
        PartId::Bunk => bunk(p),
        PartId::Table => table(p),
        PartId::Planter => planter(p),
        PartId::Workbench => workbench(p),
        PartId::Cleat => cleat(p),
        PartId::Stall => stall(p),
        PartId::Cot => cot(p),
        PartId::Desk => desk(p),
        PartId::Bench => bench(p),
        PartId::Palm => palm(p),
        PartId::Flowers => flowers(p, style),
        PartId::Herbs => herbs(p),
        PartId::Vines => vines(p, style),
        PartId::Chest => chest(p),
        PartId::Plinth => plinth(p),
        _ => {}
    }
}
/// A ship's lantern standing on its foot, 0.36 high: what hangs from brackets here and in the villages.
pub(crate) fn lantern(p: &mut P, metal: Ink) {
    p.drum(Vec3::ZERO, 0.1, 0.035, 8, metal);
    p.keep(|p| p.lathe(&[(0.066, 0.035), (0.085, 0.12), (0.066, 0.215)], 8, lamp(c::LAMP)));
    p.near(|p| for k in 0..4 { let d = around(k, 4, 1.0); p.beam(d * 0.088 + Vec3::Y * 0.03, d * 0.088 + Vec3::Y * 0.22, 0.012, 0.012, 0.0, metal); });
    p.keep(|p| p.lathe(&[(0.115, 0.21), (0.115, 0.225), (0.05, 0.29), (0.035, 0.31)], 8, metal));
    p.near(|p| p.at(put(vec3(0.0, 0.335, 0.0)) * Mat4::from_rotation_x(PI / 2.0), |p| p.hoop(Vec3::ZERO, 0.03, 0.007, 10, metal)));
}
fn lamp_post(p: &mut P, style: u8) {
    if style == 1 {
        let i = Ink::metal(0x55706E);
        p.lathe(&[(0.17, 0.0), (0.17, 0.05), (0.1, 0.14), (0.1, 0.34), (0.06, 0.42)], 10, i.tone(0.85));
        p.keep(|p| p.rod(vec3(0.0, 0.4, 0.0), vec3(0.0, 2.45, 0.0), 0.05, 0.036, 8, i));
        p.hoop_of(vec3(0.0, 1.9, 0.0), 0.046, 0.016, 0.03, 10, 4, i);
        p.keep(|p| p.tube(&[vec3(0.0, 2.42, 0.0), vec3(0.0, 2.6, 0.03), vec3(0.0, 2.7, 0.16), vec3(0.0, 2.7, 0.34), vec3(0.0, 2.62, 0.44)], 7, |_| 0.028, i));
        p.keep(|p| p.at(put(vec3(0.0, 2.4, 0.45)), |p| { p.lathe(&[(0.2, 0.0), (0.2, 0.02), (0.1, 0.14), (0.05, 0.17), (0.04, 0.24)], 12, i); p.lathe(&[(0.0, -0.08), (0.09, -0.05), (0.14, 0.005)], 10, lamp(c::LAMP)); }));
        return;
    }
    let i = wood(c::LARCH);
    p.block(vec3(0.0, 0.05, 0.0), vec3(0.3, 0.1, 0.3), 0.016, Ink::metal(c::GALV_DK));
    p.span(vec3(-0.06, 0.08, -0.06), vec3(0.06, 2.2, 0.06), 0.018, i);
    p.block(vec3(0.0, 2.22, 0.0), vec3(0.17, 0.05, 0.17), 0.014, i.tone(1.1));
    p.keep(|p| p.block(vec3(0.0, 2.05, 0.2), vec3(0.07, 0.08, 0.46), 0.014, i.tone(0.92)));
    p.beam(vec3(0.0, 1.72, 0.05), vec3(0.0, 2.02, 0.3), 0.05, 0.05, 0.01, i.tone(0.85));
    p.near(|p| p.rod(vec3(0.0, 1.95, 0.36), vec3(0.0, 2.02, 0.36), 0.008, 0.008, 4, wood(c::DARK)));
    p.at(put(vec3(0.0, 1.6, 0.36)), |p| lantern(p, Ink::metal(0x4A5157)));
    p.near(|p| for y in [0.16, 2.0] { p.nail(vec3(0.0, y, 0.06), Vec3::Z, 0.016, Ink::metal(c::GALV_LT)); });
}
/// Cloth from `back` (height, z) down to `front`, striped, its front edge hung in scallops.
pub(crate) fn canopy(p: &mut P, wide: f32, back: (f32, f32), front: (f32, f32), stripes: usize, a: Ink, b: Ink) {
    let n = stripes.max(1) * if stripes > 1 { 1 } else { 6 };
    let row = |t: f32, sag: f32| (0..=n).map(|k| vec3(wide * (k as f32 / n as f32 - 0.5), back.0 + (front.0 - back.0) * t - sag, back.1 + (front.1 - back.1) * t)).collect::<Vec<_>>();
    let up = vec3(0.0, (front.1 - back.1).abs(), (back.0 - front.0) * (front.1 - back.1).signum()).normalize();
    let ink = |k: usize| if stripes > 1 && k % 2 == 1 { b } else { a };
    let rows = if p.lod == 0 { vec![row(0.0, 0.0), row(0.35, 0.035), row(0.7, 0.035), row(1.0, 0.0)] } else { vec![row(0.0, 0.0), row(1.0, 0.0)] };
    p.sheet(&rows, up, 0.022, ink);
    if p.lod > 1 { return; }
    let w = wide / n as f32;
    for k in 0..n {
        let x = -wide * 0.5 + w * k as f32;
        let drop = |s: f32| vec3(x + w * s, front.0 - 0.1 - 0.07 * (s * PI).sin(), front.1);
        let top = |s: f32| vec3(x + w * s, front.0, front.1);
        let m = if p.lod == 0 { 4 } else { 2 };
        p.sheet(&[(0..=m).map(|j| top(j as f32 / m as f32)).collect(), (0..=m).map(|j| drop(j as f32 / m as f32)).collect()], Vec3::Z * (front.1 - back.1).signum(), 0.016, |_| ink(k).tone(0.94));
    }
}
fn awning(p: &mut P, style: u8) {
    let (a, b) = (cloth(0xF4EFE0), cloth(0x4E9A9C));
    canopy(p, U, (2.62, E - 0.02), (2.12, -0.62), if style == 0 { 6 } else { 1 }, a, b);
    let s = Ink::metal(c::GALV_LT);
    p.span(vec3(-E, 2.56, E - 0.07), vec3(E, 2.66, E), 0.014, wood(c::LARCH));
    p.both(|p, d| { let x = d * (E - 0.05); p.keep(|p| { p.rod(vec3(x, 2.05, E - 0.02), vec3(x, 2.1, -0.6), 0.018, 0.018, 6, s); p.rod(vec3(x, 2.55, E - 0.04), vec3(x, 2.08, -0.6), 0.016, 0.016, 5, s); }); });
    p.keep(|p| p.rod(vec3(-E + 0.03, 2.09, -0.6), vec3(E - 0.03, 2.09, -0.6), 0.02, 0.02, 6, s));
}
/// A mattress, pillow and blanket along x, head at -x, `long` by `wide`, its underside at the origin's height.
fn bedding(p: &mut P, long: f32, wide: f32, blanket: Ink) {
    p.block(vec3(0.0, 0.07, 0.0), vec3(long, 0.14, wide), 0.035, wood(0xF1ECDF));
    p.block(vec3(long * 0.14, 0.095, 0.0), vec3(long * 0.7, 0.125, wide + 0.03), 0.035, blanket);
    p.block(vec3(-long * 0.17, 0.162, 0.0), vec3(0.16, 0.03, wide + 0.035), 0.014, wood(0xF6F2E6));
    p.near(|p| for k in 0..2 { p.block(vec3(long * (0.26 + 0.12 * k as f32), 0.1555, 0.0), vec3(0.05, 0.008, wide + 0.032), 0.0, blanket.tone(1.4)); });
    p.keep(|p| if p.lod < 2 { p.block(vec3(-long * 0.39, 0.175, 0.0), vec3(0.24, 0.1, wide * 0.72), 0.045, wood(0xFBF8EF)) });
}
fn bunk(p: &mut P) {
    let t = wood(c::LARCH_LT);
    let (z0, z1) = (-0.72, 0.12);
    for z in [z0 + 0.045, z1 - 0.045] { p.both(|p, s| p.span(vec3(s * 0.64, 0.0, z - 0.045), vec3(s * 0.73, 2.1, z + 0.045), 0.016, t)); }
    for (k, y) in [0.34, 1.34].iter().enumerate() {
        for z in [z0 + 0.04, z1 - 0.04] { p.span(vec3(-0.65, y - 0.1, z - 0.025), vec3(0.65, y + 0.08, z + 0.025), 0.012, t.tone(0.88)); }
        p.span(vec3(-0.66, y - 0.06, z0 + 0.05), vec3(0.66, y - 0.01, z1 - 0.05), 0.0, t.tone(0.7));
        p.at(put(vec3(0.0, *y, (z0 + z1) * 0.5)), |p| bedding(p, 1.26, 0.72, wood(if k == 0 { 0x5C7FA8 } else { 0xB4604C })));
        p.both(|p, s| p.span(vec3(s * 0.66, y + 0.06, z0 + 0.08), vec3(s * 0.71, y + 0.36, z1 - 0.08), 0.012, t.tone(0.94)));
    }
    p.span(vec3(-0.65, 1.62, z1 - 0.07), vec3(0.25, 1.7, z1 - 0.02), 0.014, t);
    // The ladder, a shelf with a book, and a lamp to read by.
    for x in [0.3, 0.6] { p.keep(|p| p.beam(vec3(x, 0.0, z1 + 0.2), vec3(x, 1.72, z1 + 0.01), 0.045, 0.06, 0.01, t.tone(0.82))); }
    for k in 0..4 { let f = (k as f32 + 1.0) / 5.2; p.block(vec3(0.45, 1.72 * f, z1 + 0.2 - 0.19 * f), vec3(0.3, 0.035, 0.08), 0.01, t); }
    p.span(vec3(-0.64, 1.0, z0), vec3(-0.2, 1.03, z0 + 0.17), 0.006, t.tone(0.8));
    p.near(|p| { for (k, h) in [0x8C3B34u32, 0x3E6E78, 0xC9A765].iter().enumerate() { p.span(vec3(-0.6 + k as f32 * 0.045, 1.03, z0 + 0.02), vec3(-0.56 + k as f32 * 0.045, 1.2 - 0.02 * k as f32, z0 + 0.14), 0.005, wood(*h)); } p.ball(vec3(-0.3, 1.09, z0 + 0.08), vec3(0.04, 0.055, 0.04), 5, 8, lamp(c::LAMP)); });
}
fn chair(p: &mut P, i: Ink) {
    // Faces -z: its back is at +z.
    for x in [-0.18, 0.18] { p.keep(|p| { p.beam(vec3(x, 0.0, -0.17), vec3(x, 0.45, -0.16), 0.042, 0.042, 0.008, i.tone(0.85)); p.beam(vec3(x, 0.0, 0.2), vec3(x, 0.92, 0.22), 0.042, 0.042, 0.008, i.tone(0.85)); }); }
    p.block(vec3(0.0, 0.46, 0.01), vec3(0.44, 0.04, 0.42), 0.012, i);
    for y in [0.64, 0.82] { p.block(vec3(0.0, y, 0.215), vec3(0.38, 0.1, 0.028), 0.008, i); }
}
fn table(p: &mut P) {
    let t = wood(c::LARCH_LT);
    for k in 0..4 { p.plank(vec3(0.0, 0.745, -0.255 + k as f32 * 0.17), vec3(1.16, 0.05, 0.164), 0.01, t.tone(grain(k * 2, 0.86, 1.0))); }
    p.block(vec3(0.0, 0.68, 0.0), vec3(1.0, 0.08, 0.54), 0.01, t.tone(0.75));
    p.four(0.46, 0.23, |p, q| p.span(q - vec3(0.04, 0.0, 0.04), q + vec3(0.04, 0.68, 0.04), 0.012, t.tone(0.82)));
    p.at(put(vec3(-0.12, 0.0, 0.48)) * spin(8.0), |p| chair(p, wood(0x5F9496)));
    p.at(put(vec3(0.14, 0.0, -0.48)) * spin(186.0), |p| chair(p, wood(0x5F9496)));
    // Laid for two, with a jug of flowers.
    p.at(put(vec3(0.36, 0.77, 0.02)), |p| { p.lathe(&[(0.05, 0.0), (0.07, 0.06), (0.045, 0.14), (0.055, 0.17)], 8, Ink::sheen(0xE9E4D6)); for k in 0..4 { let d = around(k, 4, 0.045); p.near(|p| p.ball(d + Vec3::Y * (0.25 + 0.03 * (k % 2) as f32), Vec3::splat(0.03), 4, 6, leaf(if k % 2 == 0 { 0xF0B030 } else { 0xE86A50 }))); } tuft(p, Vec3::Y * 0.15, 0.09, 0.1, 5, leaf(c::LEAF_DK), leaf(c::LEAF)); });
    p.near(|p| { for (x, z) in [(-0.16, 0.17), (0.02, -0.17)] { p.at(put(vec3(x, 0.77, z)), |p| { p.lathe(&[(0.06, 0.0), (0.11, 0.015), (0.105, 0.02), (0.05, 0.01)], 12, Ink::sheen(0xF4F1E8)); }); p.at(put(vec3(x + 0.18, 0.77, z * 0.8)), |p| p.drum(Vec3::ZERO, 0.032, 0.085, 8, Ink::sheen(0x5C8FA8))); } });
}
fn planter(p: &mut P) {
    let t = wood(0xB99064);
    let w = 0.66;
    for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| for k in 0..2 { p.span(vec3(-w, 0.04 + k as f32 * 0.22, w - 0.05), vec3(w, 0.252 + k as f32 * 0.22, w), 0.014, t.tone(grain(a + k * 3, 0.82, 1.0))); }); }
    p.four(w - 0.02, w - 0.02, |p, q| p.span(q - vec3(0.06, 0.0, 0.06), q + vec3(0.06, 0.54, 0.06), 0.016, t.tone(0.8)));
    for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| p.span(vec3(-w - 0.02, 0.47, w - 0.08), vec3(w - 0.1, 0.505, w + 0.03), 0.01, t.tone(1.12))); }
    p.span(vec3(-w + 0.04, 0.1, -w + 0.04), vec3(w - 0.04, 0.42, w - 0.04), 0.0, wood(c::SOIL));
    p.near(|p| for k in 0..5 { p.lump(vec3(0.0, 0.42, -0.46 + k as f32 * 0.23), vec3(0.58, 0.035, 0.07), 3, 7, 0.12, k as u32, wood(0x5E4430)); });
    // Rows: cabbages, beans up canes, carrots' tops, and tomatoes.
    let many = p.lod < 2;
    for k in 0..3 { let x = -0.4 + k as f32 * 0.4; tuft(p, vec3(x, 0.43, 0.42), 0.21, 0.17, 7, leaf(0x5E8F58), leaf(0xA9C98A)); if many { p.ball(vec3(x, 0.51, 0.42), vec3(0.08, 0.075, 0.08), 4, 7, leaf(0xC3DDA0)); } }
    for k in 0..if many { 5 } else { 3 } { let x = if many { -0.46 + k as f32 * 0.23 } else { -0.4 + k as f32 * 0.4 }; tuft(p, vec3(x, 0.43, 0.08), 0.12, 0.26, 5, leaf(c::LEAF), leaf(0xB5D46A)); }
    p.keep(|p| for x in [-0.45, 0.0, 0.45] { p.rod(vec3(x - 0.1, 0.4, -0.36), vec3(x, 1.5, -0.36), 0.013, 0.013, 4, wood(c::DRIFT)); p.rod(vec3(x + 0.1, 0.4, -0.36), vec3(x, 1.5, -0.36), 0.013, 0.013, 4, wood(c::DRIFT)); });
    for x in [-0.45, 0.0, 0.45] { for k in 0..if p.lod == 0 { 4 } else { 2 } { let y = 0.6 + k as f32 * if p.lod == 0 { 0.22 } else { 0.42 }; tuft(p, vec3(x, y, -0.36), 0.19 - y * 0.05, 0.12, 5, leaf(c::LEAF_DK), leaf(c::LEAF)); p.near(|p| p.ball(vec3(x + 0.1 * if k % 2 == 0 { 1.0 } else { -1.0 }, y + 0.02, -0.28), Vec3::splat(0.04), 4, 6, Ink::sheen(if k == 3 { 0xE7A23A } else { 0xD8432F }))); } }
}
fn workbench(p: &mut P) {
    let t = wood(c::LARCH_LT);
    let (z0, z1) = (-0.66, 0.1);
    for k in 0..4 { p.plank(vec3(0.0, 0.89, z0 + 0.095 + k as f32 * 0.19), vec3(1.36, 0.08, 0.184), 0.014, t.tone(grain(k * 3, 0.82, 1.0))); }
    p.both(|p, s| { for z in [z0 + 0.1, z1 - 0.1] { p.span(vec3(s * 0.5, 0.0, z - 0.05), vec3(s * 0.61, 0.85, z + 0.05), 0.014, t.tone(0.78)); } p.span(vec3(s * 0.52, 0.2, z0 + 0.1), vec3(s * 0.59, 0.3, z1 - 0.1), 0.01, t.tone(0.7)); });
    p.span(vec3(-0.62, 0.28, z0 + 0.06), vec3(0.62, 0.32, z1 - 0.06), 0.008, t.tone(0.74));
    // Under it: a toolbox and a paint pot.
    p.span(vec3(-0.45, 0.32, -0.5), vec3(0.0, 0.54, -0.2), 0.02, wood(c::RED)); p.near(|p| p.rod(vec3(-0.36, 0.6, -0.35), vec3(-0.09, 0.6, -0.35), 0.014, 0.014, 6, Ink::metal(c::GALV)));
    p.drum(vec3(0.22, 0.32, -0.3), 0.09, 0.19, 10, wood(0x3F8FA0));
    // The vice.
    let iron = Ink::metal(0x4C6A78);
    p.block(vec3(0.5, 0.96, 0.02), vec3(0.2, 0.07, 0.2), 0.014, iron); p.block(vec3(0.5, 1.05, -0.02), vec3(0.22, 0.13, 0.06), 0.014, iron); p.block(vec3(0.5, 1.05, 0.13), vec3(0.22, 0.13, 0.05), 0.014, iron);
    p.rod(vec3(0.5, 0.99, 0.1), vec3(0.5, 0.99, 0.3), 0.02, 0.02, 6, Ink::metal(c::GALV_LT)); p.keep(|p| if p.lod < 2 { p.rod(vec3(0.39, 0.99, 0.28), vec3(0.61, 0.99, 0.28), 0.011, 0.011, 5, Ink::metal(c::GALV_LT)) });
    // The tool board, each tool with its place.
    p.span(vec3(-0.64, 0.95, z0 - 0.04), vec3(0.64, 1.8, z0 + 0.01), 0.012, wood(0x7FA3A0));
    for x in [-0.62, 0.62] { p.span(vec3(x - 0.035, 0.86, z0 - 0.06), vec3(x + 0.035, 1.86, z0 + 0.03), 0.01, t.tone(0.8)); }
    p.span(vec3(-0.66, 1.8, z0 - 0.06), vec3(0.66, 1.86, z0 + 0.12), 0.012, t);
    let f = z0 + 0.03;
    p.at(put(vec3(-0.36, 1.5, f)) * Mat4::from_rotation_z(-0.12), |p| { p.keep(|p| if p.lod < 2 { p.prism(&[vec2(-0.006, -0.02), vec2(0.006, -0.02), vec2(0.006, 0.0), vec2(-0.006, 0.0)], -0.16, 0.2, Ink::metal(c::GALV_LT)); p.block(vec3(0.02, 0.03, 0.0), vec3(0.36, 0.08, 0.01), 0.0, Ink::metal(0xD4DADE)); }); p.block(vec3(-0.21, 0.03, 0.0), vec3(0.1, 0.13, 0.035), 0.016, wood(c::ORANGE)); });
    p.at(put(vec3(-0.02, 1.42, f)), |p| { p.rod(vec3(0.0, -0.16, 0.0), vec3(0.0, 0.16, 0.0), 0.016, 0.014, 6, wood(c::LARCH_LT)); p.block(vec3(0.0, 0.17, 0.0), vec3(0.17, 0.06, 0.05), 0.012, iron.tone(0.8)); });
    for (k, h) in [0xC24435u32, 0xEDB42C, 0x3F719F].iter().enumerate() { p.at(put(vec3(0.17 + k as f32 * 0.1, 1.5, f)), |p| { p.rod(vec3(0.0, 0.0, 0.0), vec3(0.0, 0.13, 0.0), 0.02, 0.016, 6, wood(*h)); p.near(|p| p.rod(vec3(0.0, -0.13, 0.0), vec3(0.0, 0.0, 0.0), 0.007, 0.007, 4, Ink::metal(c::GALV_LT))); }); }
    p.at(put(vec3(0.51, 1.42, f)) * Mat4::from_rotation_x(PI / 2.0), |p| for k in 0..3 { p.hoop(vec3(0.0, -0.012 + k as f32 * 0.014, 0.0), 0.085 - k as f32 * 0.008, 0.012, 12, wood(c::ROPE)); });
    // Work on the go: a half-cut board, shavings, a pencil.
    p.at(put(vec3(-0.2, 0.95, -0.2)) * spin(14.0), |p| p.block(Vec3::ZERO, vec3(0.62, 0.04, 0.16), 0.008, wood(0xDDBE8E)));
    p.near(|p| for k in 0..6 { let d = vec3(0.2 + 0.12 * chance(k, 1), 0.94, -0.36 + 0.3 * chance(k, 2)); p.at(put(d) * spin(chance(k, 3) * 180.0) * Mat4::from_rotation_x(PI / 2.0), |p| p.hoop_of(Vec3::ZERO, 0.018, 0.003, 0.012, 7, 4, wood(0xEAD2A4))); });
}
fn cleat(p: &mut P) {
    let z = E + 0.05;
    for k in 0..2 { p.span(vec3(-0.68, -0.16 - k as f32 * 0.19, E), vec3(0.68, 0.02 - k as f32 * 0.19, E + 0.07), 0.016, wood(0x6E8FA8).tone(1.0 - 0.1 * k as f32)); }
    // Two fenders hung over the edge.
    for x in [-0.46, 0.46] { p.at(put(vec3(x, -0.52, z + 0.11)), |p| { p.lathe(&[(0.03, -0.28), (0.1, -0.2), (0.115, -0.1), (0.115, 0.1), (0.1, 0.2), (0.03, 0.28)], 10, wood(0xF1EEE6)); p.near(|p| { p.hoop_of(Vec3::Y * 0.13, 0.112, 0.01, 0.02, 10, 4, wood(0x3F719F)); p.hoop_of(Vec3::Y * -0.13, 0.112, 0.01, 0.02, 10, 4, wood(0x3F719F)); }); p.keep(|p| if p.lod < 2 { p.rod(vec3(0.0, 0.26, 0.0), vec3(0.0, 0.56, -0.12), 0.014, 0.014, 4, wood(c::ROPE)) }); }); }
    let iron = Ink::metal(0x6C757D);
    let zc = E - 0.14;
    p.block(vec3(0.0, 0.015, zc), vec3(0.4, 0.03, 0.16), 0.008, iron.tone(0.8));
    p.both(|p, s| p.keep(|p| p.beam(vec3(s * 0.07, 0.02, zc), vec3(s * 0.06, 0.13, zc), 0.06, 0.05, 0.01, iron)));
    p.keep(|p| p.tube(&[vec3(-0.26, 0.17, zc), vec3(-0.12, 0.145, zc), vec3(0.12, 0.145, zc), vec3(0.26, 0.17, zc)], 8, |t| 0.034 - 0.02 * (t * 2.0 - 1.0).abs().powi(2), iron));
    // A line made fast and the rest of it coiled down.
    let r = wood(c::ROPE);
    for k in 0..3 { p.hoop(vec3(-0.46, 0.022 + k as f32 * 0.036, zc - 0.1), 0.15 - k as f32 * 0.012, 0.02, 14, r.tone(grain(k, 0.88, 1.06))); }
    p.near(|p| { p.tube(&[vec3(-0.32, 0.03, zc - 0.06), vec3(-0.18, 0.06, zc - 0.05), vec3(-0.08, 0.13, zc - 0.04), vec3(0.0, 0.185, zc), vec3(0.09, 0.13, zc + 0.04)], 6, |_| 0.018, r); });
}
fn stall(p: &mut P) {
    let t = wood(c::LARCH_LT);
    for (x, z, h) in [(-0.66, 0.6, 2.05), (0.66, 0.6, 2.05), (-0.66, -0.6, 2.4), (0.66, -0.6, 2.4)] { p.span(vec3(x - 0.04, 0.0, z - 0.04), vec3(x + 0.04, h, z + 0.04), 0.012, t.tone(0.82)); }
    canopy(p, 1.48, (2.5, -0.72), (2.0, 0.78), 6, cloth(0xF4EFE0), cloth(0xCC5642));
    p.both(|p, s| p.beam(vec3(s * 0.66, 2.42, -0.64), vec3(s * 0.66, 2.02, 0.64), 0.05, 0.05, 0.0, t.tone(0.75)));
    // The counter, boarded in front.
    for k in 0..6 { let w = 1.36 / 6.0; p.span(vec3(-0.68 + w * k as f32 + 0.004, 0.06, 0.46), vec3(-0.68 + w * (k + 1) as f32 - 0.004, 0.84, 0.5), 0.01, wood(0x6FA3A2).tone(grain(k * 2, 0.86, 1.06))); }
    p.both(|p, s| p.span(vec3(s * 0.66, 0.06, -0.12), vec3(s * 0.62, 0.84, 0.46), 0.0, wood(0x6FA3A2).tone(0.8)));
    p.plank(vec3(0.0, 0.87, 0.18), vec3(1.46, 0.06, 0.78), 0.014, t);
    // Crates tipped toward who is buying: fish on ice, oranges, greens.
    let crate_of = |p: &mut P, x: f32, f: &dyn Fn(&mut P)| p.at(put(vec3(x, 0.95, 0.26)) * Mat4::from_rotation_x(0.2), |p| { let i = wood(c::DRIFT); for a in 0..2 { let z = if a == 0 { 0.2 } else { -0.2 }; p.block(vec3(0.0, 0.05, z), vec3(0.42, 0.13, 0.022), 0.0, i); } p.both(|p, s| p.block(vec3(s * 0.2, 0.05, 0.0), vec3(0.022, 0.13, 0.4), 0.0, i.tone(0.88))); p.block(vec3(0.0, 0.02, 0.0), vec3(0.4, 0.07, 0.4), 0.0, i.tone(0.7)); f(p); });
    crate_of(p, -0.46, &|p| { p.block(vec3(0.0, 0.07, 0.0), vec3(0.38, 0.05, 0.38), 0.0, wood(0xE6F2F6)); for k in 0..3 { p.at(put(vec3(0.0, 0.12, -0.11 + k as f32 * 0.11)) * spin(-8.0 + 8.0 * k as f32), |p| { let i = Ink::sheen(if k == 1 { 0xE08A6A } else { 0x9DB2C0 }); p.ball(vec3(0.02, 0.0, 0.0), vec3(0.15, 0.035, 0.05), 4, 7, i); p.near(|p| p.prism(&[vec2(-0.05, 0.0), vec2(0.05, 0.0), vec2(0.05, 0.012), vec2(-0.05, 0.012)], -0.18, -0.12, i.tone(0.8))); }); } });
    crate_of(p, 0.0, &|p| { if p.lod > 0 { return p.block(vec3(0.0, 0.1, 0.0), vec3(0.36, 0.1, 0.36), 0.0, wood(0xF09A35)); } for k in 0..9 { p.ball(vec3(-0.12 + (k % 3) as f32 * 0.12, 0.11, -0.12 + (k / 3) as f32 * 0.12), Vec3::splat(0.06), 4, 7, wood(if k % 4 == 1 { 0xF2C044 } else { 0xF08C30 })); } });
    crate_of(p, 0.46, &|p| { for k in 0..4 { tuft(p, vec3(-0.09 + (k % 2) as f32 * 0.18, 0.07, -0.09 + (k / 2) as f32 * 0.18), 0.12, 0.1, 5, leaf(c::LEAF), leaf(0xBDD878)); } });
    p.at(put(vec3(0.25, 0.9, -0.08)), |p| { let b = Ink::metal(c::BRASS); p.drum(Vec3::ZERO, 0.06, 0.02, 10, b); p.rod(Vec3::ZERO, vec3(0.0, 0.26, 0.0), 0.012, 0.01, 6, b); p.near(|p| { p.beam(vec3(-0.14, 0.25, 0.0), vec3(0.14, 0.25, 0.0), 0.014, 0.014, 0.0, b); p.both(|p, s| p.at(put(vec3(s * 0.13, 0.12, 0.0)), |p| { p.lathe(&[(0.03, 0.0), (0.07, 0.02), (0.065, 0.024), (0.02, 0.006)], 10, b); p.rod(vec3(0.0, 0.01, 0.0), vec3(0.0, 0.13, 0.0), 0.003, 0.003, 4, b); })); }); });
    p.near(|p| { p.at(put(vec3(0.0, 1.78, 0.62)), |p| lantern_hung(p)); });
}
fn lantern_hung(p: &mut P) { p.at(put(vec3(0.0, -0.1, 0.0)), |p| lantern(p, Ink::metal(0x4A5157))); }
fn cot(p: &mut P) {
    let s = Ink::metal(0xE3E7E8);
    let (z, l) = (-0.24, 1.36);
    p.both(|p, e| { let x = e * l * 0.5; p.keep(|p| { for dz in [-0.34, 0.34] { p.rod(vec3(x, 0.0, z + dz), vec3(x, if e < 0.0 { 1.0 } else { 0.78 }, z + dz), 0.024, 0.024, 6, s); } let h = if e < 0.0 { 0.98 } else { 0.76 }; p.rod(vec3(x, h, z - 0.34), vec3(x, h, z + 0.34), 0.022, 0.022, 6, s); }); for k in 0..3 { p.rod(vec3(x, 0.46, z - 0.17 + k as f32 * 0.17), vec3(x, if e < 0.0 { 0.97 } else { 0.75 }, z - 0.17 + k as f32 * 0.17), 0.012, 0.012, 5, s); } });
    p.span(vec3(-l * 0.5, 0.4, z - 0.36), vec3(l * 0.5, 0.45, z + 0.36), 0.0, s.tone(0.8));
    p.at(put(vec3(0.0, 0.45, z)), |p| bedding(p, l - 0.08, 0.68, wood(0x86B4C9)));
    // The cabinet with its cross, and what is on it.
    p.span(vec3(0.2, 0.0, 0.26), vec3(0.62, 0.7, 0.62), 0.022, wood(0xF4F2EA));
    p.span(vec3(0.17, 0.69, 0.23), vec3(0.65, 0.73, 0.65), 0.01, wood(0x86B4C9));
    p.keep(|p| if p.lod < 2 { for (a, b) in [(0.16, 0.05), (0.05, 0.16)] { p.block(vec3(0.41, 0.45, 0.622), vec3(a, b, if a > b { 0.012 } else { 0.0125 }), 0.0, wood(0xD23B32)); } });
    p.near(|p| { p.span(vec3(0.36, 0.2, 0.615), vec3(0.46, 0.22, 0.64), 0.004, Ink::metal(c::GALV)); p.at(put(vec3(0.32, 0.73, 0.4)), |p| p.lathe(&[(0.035, 0.0), (0.035, 0.11), (0.014, 0.14), (0.014, 0.17)], 8, Ink::sheen(0x9C5A2E))); p.at(put(vec3(0.5, 0.73, 0.44)), |p| p.lathe(&[(0.04, 0.0), (0.045, 0.05), (0.04, 0.05)], 10, Ink::sheen(0xF4F2EA))); });
    p.keep(|p| if p.lod < 2 { p.rod(vec3(-0.5, 0.0, 0.36), vec3(-0.5, 1.75, 0.36), 0.014, 0.014, 5, s); p.rod(vec3(-0.62, 1.72, 0.36), vec3(-0.38, 1.72, 0.36), 0.01, 0.01, 4, s); });
    p.drum(vec3(-0.5, 0.0, 0.36), 0.15, 0.03, 8, s.tone(0.7));
    p.block(vec3(-0.6, 1.54, 0.36), vec3(0.12, 0.24, 0.05), 0.02, Ink::sheen(0xCFE6EC));
}
fn desk(p: &mut P) {
    let t = wood(c::LARCH_LT);
    let iron = Ink::metal(0x4A5157);
    p.both(|p, s| { let x = s * 0.48; p.keep(|p| { p.beam(vec3(x, 0.02, -0.4), vec3(x, 0.02, 0.6), 0.04, 0.04, 0.0, iron); p.beam(vec3(x, 0.02, -0.28), vec3(x, 0.66, -0.2), 0.04, 0.05, 0.0, iron); p.beam(vec3(x, 0.02, 0.5), vec3(x, 0.44, 0.46), 0.04, 0.05, 0.0, iron); p.beam(vec3(x, 0.02, 0.2), vec3(x, 0.62, -0.1), 0.03, 0.04, 0.0, iron); }); });
    // Drawn up to the front: the desk looks to -z, its bench behind it.
    p.at(put(vec3(0.0, 0.72, -0.18)) * Mat4::from_rotation_x(0.13), |p| { for k in 0..3 { p.plank(vec3(0.0, 0.0, -0.17 + k as f32 * 0.17), vec3(1.12, 0.045, 0.165), 0.012, t.tone(grain(k * 2 + 1, 0.86, 1.0))); } p.block(vec3(0.0, -0.08, -0.02), vec3(0.98, 0.1, 0.36), 0.0, t.tone(0.75));
        p.at(put(vec3(-0.26, 0.032, 0.02)) * spin(6.0), |p| { p.block(Vec3::ZERO, vec3(0.32, 0.018, 0.24), 0.004, t.tone(0.7)); p.block(vec3(0.0, 0.004, 0.0), vec3(0.27, 0.018, 0.19), 0.0, wood(0x39444A)); });
        p.near(|p| { for k in 0..3 { p.block(vec3(-0.28 + 0.02 * k as f32, 0.0425, -0.02 + k as f32 * 0.04), vec3(0.16 - 0.03 * k as f32, 0.003, 0.008), 0.0, wood(0xE6EBE6)); } });
        p.at(put(vec3(0.24, 0.028, 0.0)) * spin(-5.0), |p| p.both(|p, s| { p.block(vec3(s * 0.08, 0.01, 0.0), vec3(0.15, 0.02, 0.21), 0.004, wood(0xF6F0DE)); p.near(|p| for k in 0..4 { p.block(vec3(s * 0.08, 0.0205, -0.07 + k as f32 * 0.04), vec3(0.1, 0.002, 0.006), 0.0, wood(0x8A8678)); }); })); });
    p.drum(vec3(0.49, 0.72, -0.36), 0.03, 0.06, 8, Ink::sheen(0x2E3B66));
    p.plank(vec3(0.0, 0.46, 0.44), vec3(1.12, 0.045, 0.28), 0.012, t);
    p.both(|p, s| p.keep(|p| p.beam(vec3(s * 0.48, 0.44, 0.56), vec3(s * 0.48, 0.86, 0.62), 0.04, 0.04, 0.0, iron)));
    p.block(vec3(0.0, 0.78, 0.63), vec3(1.12, 0.14, 0.035), 0.012, t.tone(0.92));
}
/// A garden bench, its back at -z, sat on looking toward +z.
fn bench(p: &mut P) {
    let t = wood(0xC99A62);
    p.both(|p, s| { let x = s * 0.6; p.keep(|p| { p.beam(vec3(x, 0.0, 0.2), vec3(x, 0.64, 0.2), 0.06, 0.07, 0.012, t.tone(0.8)); p.beam(vec3(x, 0.0, -0.26), vec3(x, 0.96, -0.36), 0.06, 0.07, 0.012, t.tone(0.8)); }); p.block(vec3(x, 0.38, -0.04), vec3(0.055, 0.07, 0.46), 0.01, t.tone(0.75)); p.block(vec3(x, 0.655, -0.04), vec3(0.085, 0.04, 0.6), 0.014, t); });
    for k in 0..4 { p.plank(vec3(0.0, 0.435, 0.19 - k as f32 * 0.13), vec3(1.3, 0.035, 0.115), 0.01, t.tone(grain(k * 2, 0.86, 1.04))); }
    for k in 0..3 { let y = 0.58 + k as f32 * 0.15; p.at(put(vec3(0.0, y, -0.285 - (y - 0.5) * 0.13)) * Mat4::from_rotation_x(-0.11), |p| p.block(Vec3::ZERO, vec3(1.3, 0.12, 0.03), 0.01, t.tone(grain(k * 3 + 1, 0.88, 1.06)))); }
    p.at(put(vec3(0.38, 0.57, -0.2)) * Mat4::from_rotation_x(-0.35), |p| p.block(Vec3::ZERO, vec3(0.34, 0.3, 0.1), 0.045, cloth(0x5FA3A6)));
}
fn palm(p: &mut P) {
    let pot = wood(0xD07A52);
    p.lathe(&[(0.22, 0.0), (0.3, 0.42), (0.34, 0.43), (0.34, 0.52), (0.28, 0.52), (0.27, 0.46)], 12, pot);
    p.near(|p| p.at(put(vec3(0.0, 0.24, 0.0)), |p| p.lathe(&[(0.262, 0.0), (0.272, 0.01), (0.276, 0.05), (0.268, 0.06)], 12, wood(0xF0E2C4))));
    p.drum(vec3(0.0, 0.4, 0.0), 0.28, 0.07, 10, wood(c::SOIL));
    let at = |t: f32| vec3(0.16 * t * t, 0.45 + 1.6 * t, 0.06 * t);
    let n = if p.lod == 0 { 9 } else if p.lod == 1 { 4 } else { 2 };
    for k in 0..n { let (a, b) = (k as f32 / n as f32, (k + 1) as f32 / n as f32); let r = 0.085 - 0.035 * a; p.keep(|p| p.rod(at(a), at(b) + Vec3::Y * 0.01, r * 0.86, r * 1.12, 7, wood(0xA98A62).tone(grain(k * 2, 0.82, 1.04)))); }
    let top = at(1.0);
    let m = if p.lod == 0 { 9 } else if p.lod == 1 { 8 } else { 6 };
    for k in 0..m {
        let d = spin(chance(k, 8) * 18.0).transform_vector3(around(k, m, 1.0));
        let long = 0.95 + 0.2 * chance(k, 2);
        let rise = if k % 2 == 0 { 0.42 } else { 0.2 };
        let q = |t: f32| top + d * long * t + Vec3::Y * (rise * (t * PI * 0.75).sin() * 1.1 - 0.62 * t * t * if k % 2 == 0 { 0.75 } else { 1.0 });
        let (a, b) = (leaf(c::LEAF_DK), leaf(if k % 2 == 0 { 0x8FBF55 } else { 0x74A848 }));
        let side = d.cross(Vec3::Y);
        if p.lod > 0 { p.keep(|p| p.blade(&[(q(0.0), 0.02), (q(0.45), 0.14), (q(1.0), 0.02)], side, -0.35, a, b)); continue; }
        // A stalk, and leaflets down both sides of it.
        p.blade(&[(q(0.0), 0.022), (q(0.3), 0.02), (q(0.6), 0.016), (q(1.0), 0.004)], side, 0.4, a.tone(1.1), b.tone(1.1));
        for j in 0..8 { let t = 0.16 + 0.8 * j as f32 / 7.5; let w = 0.3 * (t * PI * 0.9).sin() + 0.06; let o = q(t); let on = (q(t + 0.05) - o).normalize_or(d); for s in [1.0, -1.0] { let tip = o + (side * s * 0.85 + on * 0.6).normalize() * w - Vec3::Y * w * 0.35; p.blade(&[(o, 0.016), (o.lerp(tip, 0.45) + Vec3::Y * 0.015, 0.027), (tip, 0.001)], on, 0.3, a, b); } }
    }
    for k in 0..3 { p.ball(top + around(k, 3, 0.08) - Vec3::Y * 0.06, Vec3::splat(0.06), 4, 7, wood(0x8A6238)); }
}
fn flowers(p: &mut P, style: u8) {
    let t = wood(0xB99064);
    let z = E - 0.12;
    p.span(vec3(-0.71, 0.04, z - 0.15), vec3(0.71, 0.34, z + 0.15), 0.016, t);
    p.near(|p| for y in [0.19] { p.span(vec3(-0.712, y - 0.006, z - 0.152), vec3(0.712, y + 0.006, z + 0.152), 0.0, t.tone(0.6)); });
    p.span(vec3(-0.73, 0.33, z - 0.17), vec3(0.73, 0.37, z + 0.17), 0.01, t.tone(1.12));
    p.both(|p, s| p.block(vec3(s * 0.55, 0.02, z), vec3(0.1, 0.05, 0.28), 0.0, t.tone(0.7)));
    p.span(vec3(-0.68, 0.34, z - 0.12), vec3(0.68, 0.385, z + 0.12), 0.0, wood(c::SOIL));
    let n = if p.lod == 0 { 7 } else { 4 };
    for k in 0..n {
        let x = ((k as f32 + 0.5) / n as f32 - 0.5) * 1.36;
        let at = vec3(x, 0.38, z + 0.04 * if k % 2 == 0 { 1.0 } else { -1.0 });
        match style {
            2 => { let m = if p.lod == 0 { 5 } else { 3 }; tuft(p, at, 0.13, 0.14, 5, leaf(0x6F8A62), leaf(0xA3B894)); for j in 0..m { let d = around(j, m, 0.07) + vec3(0.02 * chance(j, k as u32), 0.0, 0.0); let h = 0.3 + 0.08 * chance(j + k, 4); let top = at + d * 1.5 + Vec3::Y * h; p.keep(|p| if p.lod == 0 { p.rod(at + d * 0.4, top - Vec3::Y * 0.1, 0.005, 0.005, 3, leaf(0x7F9A6C)) }); p.keep(|p| p.lathe_at(top - Vec3::Y * 0.12, &[(0.016, 0.0), (0.024, 0.05), (0.004, 0.15)], 5, leaf(if j % 2 == 0 { 0x9C82D6 } else { 0x7F66BE }))); } }
            _ => {
                let (a, b) = if style == 0 { (0xE0433F, 0xF27A6C) } else { (0xF2A125, 0xF8CB45) };
                tuft(p, at, 0.15, 0.15, 7, leaf(c::LEAF_DK), leaf(0x8DB859));
                let m = if p.lod == 0 { 4 } else { 2 };
                for j in 0..m { let d = spin(k as f32 * 50.0).transform_vector3(around(j, m, 0.075)); let h = 0.17 + 0.07 * chance(j + k * 3, 4); let top = at + d + Vec3::Y * h; let i = leaf(if (j + k) % 3 == 0 { b } else { a }); p.keep(|p| { if style == 0 { p.lump(top, vec3(0.05, 0.036, 0.05), 3, 6, 0.2, (j + k) as u32, i); } else { p.lathe_at(top, &[(0.012, -0.02), (0.052, 0.01), (0.034, 0.022)], 8, i); if p.lod == 0 { p.lathe_at(top, &[(0.03, 0.02), (0.02, 0.034)], 6, leaf(0xD9741C)); } } }); }
            }
        }
    }
}
fn herbs(p: &mut P) {
    let t = wood(c::LARCH_LT);
    p.plank(vec3(0.0, 0.42, 0.0), vec3(1.1, 0.05, 0.4), 0.012, t);
    p.plank(vec3(0.0, 0.16, 0.0), vec3(0.94, 0.035, 0.32), 0.008, t.tone(0.82));
    p.both(|p, s| { for z in [-0.15, 0.15] { p.keep(|p| p.beam(vec3(s * 0.52, 0.0, z * 1.15), vec3(s * 0.48, 0.4, z), 0.05, 0.05, 0.01, t.tone(0.75))); } });
    let pot = |p: &mut P, x: f32, y: f32, r: f32, h: u32| { p.lathe_at(vec3(x, y, 0.0), &[(r * 0.7, 0.0), (r * 0.95, r * 1.35), (r * 1.1, r * 1.38), (r * 1.1, r * 1.75), (r * 0.9, r * 1.75), (r * 0.88, r * 1.6)], 10, wood(h)); p.keep(|p| p.drum(vec3(x, y + r * 1.45, 0.0), r * 0.9, r * 0.18, 8, wood(c::SOIL))); };
    for (k, x) in [-0.36f32, 0.0, 0.36].iter().enumerate() {
        pot(p, *x, 0.445, 0.11, [0xD07A52, 0xC06A44, 0xD88C62][k]);
        let at = vec3(*x, 0.63, 0.0);
        match k { 0 => { for j in 0..3 { p.at(put(at) * spin(j as f32 * 47.0), |p| tuft(p, Vec3::Y * 0.07 * j as f32, 0.15 - 0.03 * j as f32, 0.1, 5, leaf(c::LEAF), leaf(0xA6CF62))); } } 1 => tuft(p, at, 0.1, 0.36, 9, leaf(c::LEAF_DK), leaf(0x86B060)), _ => { p.lump(at + Vec3::Y * 0.06, vec3(0.14, 0.11, 0.14), 4, 8, 0.25, 5, leaf(0x8FA877)); p.near(|p| for j in 0..7 { p.ball(at + around(j, 7, 0.1) + Vec3::Y * (0.12 + 0.03 * (j % 2) as f32), Vec3::splat(0.017), 3, 5, leaf(0xC9A2DC)); }); } }
    }
    // A watering can under.
    p.lathe_at(vec3(-0.2, 0.178, 0.0), &[(0.09, 0.0), (0.08, 0.16), (0.06, 0.18)], 10, Ink::metal(0x8FB0B8));
    p.near(|p| { p.rod(vec3(-0.13, 0.22, 0.0), vec3(0.06, 0.34, 0.0), 0.014, 0.01, 6, Ink::metal(0x8FB0B8)); p.lathe_at(vec3(0.06, 0.33, 0.0), &[(0.012, 0.0), (0.03, 0.025)], 8, Ink::metal(0x8FB0B8)); });
    for (k, x) in [0.14, 0.32].iter().enumerate() { p.near(|p| pot(p, *x, 0.178, 0.065, [0xC06A44, 0xD07A52][k])); }
}
fn vines(p: &mut P, style: u8) {
    let z = E - 0.04;
    p.span(vec3(-E, H - DECK - 0.14, z - 0.09), vec3(E, H - DECK, z + 0.07), 0.018, wood(c::LARCH));
    let n = if p.lod == 0 { 8 } else { 5 };
    let top = H - DECK - 0.1;
    for k in 0..n {
        let x = ((k as f32 + 0.5) / n as f32 - 0.5) * 1.44;
        let long = 0.7 + 1.35 * chance(k, 13);
        let z = z + 0.06 * if k % 2 == 0 { 1.0 } else { -1.4 };
        p.keep(|p| if p.lod < 2 { p.rod(vec3(x, top, z), vec3(x + 0.04, top - long, z), 0.01, 0.006, 4, wood(0x6E5A3C)) });
        let m = ((long / if p.lod == 0 { 0.105 } else { 0.21 }) as usize).max(3);
        for j in 0..m {
            let t = (j as f32 + 0.3) / m as f32;
            let o = vec3(x + 0.04 * t, top - long * t, z);
            let a = j as f32 * 2.4 + k as f32;
            let d = vec3(a.cos(), -0.55, a.sin() * 0.8).normalize();
            let w = (0.075 - 0.025 * t) * if p.lod == 0 { 1.0 } else { 1.75 };
            let bloom = style == 1 && (j + k) % 3 != 1 && t > 0.12;
            let (r, q) = if bloom { (leaf(0xC2307E), leaf(if j % 2 == 0 { 0xE85AA6 } else { 0xD8478F })) } else if style == 1 { (leaf(c::LEAF_DK), leaf(0x86B457)) } else { (leaf(0x35602F), leaf(if (j + k) % 4 == 0 { 0xA9C46A } else { 0x5F9645 })) };
            p.keep(|p| { p.blade(&[(o, w * 0.25), (o + d * w * 1.1, w), (o + d * w * 2.5, 0.001)], d.cross(Vec3::Y), 0.3, r, q); if bloom && p.lod == 0 && j % 2 == 0 { let e = vec3(-d.z, -0.3, d.x).normalize(); p.blade(&[(o, w * 0.25), (o + e * w, w * 0.9), (o + e * w * 2.1, 0.001)], e.cross(Vec3::Y), 0.3, r, q.tone(1.1)); } });
        }
    }
    // The growth along the beam itself.
    for k in 0..if p.lod == 0 { 9 } else { 5 } { let x = ((k as f32 + 0.5) / if p.lod == 0 { 9.0 } else { 5.0 } - 0.5) * 1.4; tuft(p, vec3(x, H - DECK - 0.04, z), 0.17, 0.07, 5, leaf(0x3F6D35), leaf(if style == 1 && k % 2 == 0 { 0xE05A9E } else { 0x74A64E })); }
}
fn chest(p: &mut P) {
    let t = wood(0xB9834E);
    let iron = Ink::metal(0x5D666E);
    let (w, d) = (0.54, 0.34);
    for k in 0..3 { p.span(vec3(-w, 0.06 + k as f32 * 0.155, -d), vec3(w, 0.21 + k as f32 * 0.155, d), 0.012, t.tone(grain(k * 2 + 1, 0.84, 1.0))); }
    p.span(vec3(-w - 0.025, 0.0, -d - 0.025), vec3(w + 0.025, 0.08, d + 0.025), 0.016, t.tone(0.72));
    // A barrel lid of staves.
    let n = 6; let lid = |a: f32, r: f32| vec2(-(a * PI).cos() * d * r, 0.53 + (a * PI).sin() * 0.24 * r);
    let l: Vec<glam::Vec2> = (0..=n).map(|k| lid(k as f32 / n as f32, 1.04)).collect();
    p.prism_by(&l, -w - 0.015, w + 0.015, |k| t.tone(if k >= n { 0.5 } else { grain(k * 3, 0.88, 1.12) }), t.tone(0.86));
    let band: Vec<glam::Vec2> = (0..=n).map(|k| lid(k as f32 / n as f32, 1.1)).collect();
    for x in [-0.36, 0.36] { p.keep(|p| { p.prism(&band, x - 0.035, x + 0.035, iron); p.span(vec3(x - 0.035, 0.07, -d - 0.014), vec3(x + 0.035, 0.53, d + 0.014), 0.0, iron); }); p.near(|p| for y in [0.16, 0.32, 0.47] { p.nail(vec3(x, y, d + 0.014), Vec3::Z, 0.014, Ink::metal(c::GALV_LT)); }); }
    p.four(w, d, |p, q| p.near(|p| p.block(q + Vec3::Y * 0.49, vec3(0.1, 0.08, 0.1), 0.01, iron)));
    let b = Ink::metal(c::BRASS);
    p.block(vec3(0.0, 0.48, d + 0.02), vec3(0.16, 0.18, 0.05), 0.014, b);
    p.near(|p| { p.block(vec3(0.0, 0.46, d + 0.046), vec3(0.024, 0.05, 0.006), 0.0, wood(c::DARK)); p.both(|p, s| p.tube(&[vec3(s * (w + 0.02), 0.4, -0.11), vec3(s * (w + 0.07), 0.33, -0.08), vec3(s * (w + 0.07), 0.33, 0.08), vec3(s * (w + 0.02), 0.4, 0.11)], 6, |_| 0.016, wood(c::ROPE))); });
}
/// For a legend's leaving: cut stone, brass edged, its top `PLINTH` up and 0.6 across.
fn plinth(p: &mut P) {
    let s = wood(0xD5D0C4);
    p.span(vec3(-0.42, 0.0, -0.42), vec3(0.42, 0.12, 0.42), 0.02, s.tone(0.86));
    p.span(vec3(-0.36, 0.12, -0.36), vec3(0.36, 0.2, 0.36), 0.02, s);
    p.span(vec3(-0.29, 0.2, -0.29), vec3(0.29, 0.84, 0.29), 0.02, s.tone(0.95));
    for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| p.near(|p| { p.span(vec3(-0.21, 0.28, 0.285), vec3(0.21, 0.76, 0.297), 0.006, s.tone(1.08)); })); }
    p.span(vec3(-0.35, 0.84, -0.35), vec3(0.35, 0.9, 0.35), 0.016, Ink::metal(c::BRASS));
    p.span(vec3(-0.38, 0.9, -0.38), vec3(0.38, PLINTH, 0.38), 0.024, s.tone(1.06));
    p.span(vec3(-0.13, 0.46, 0.29), vec3(0.13, 0.6, 0.312), 0.006, Ink::metal(c::BRASS));
    p.near(|p| for k in 0..3 { p.span(vec3(-0.09 + 0.02 * k as f32, 0.565 - k as f32 * 0.035, 0.31), vec3(0.09 - 0.02 * k as f32, 0.573 - k as f32 * 0.035, 0.3135), 0.0, wood(0x6E5420)); });
}
