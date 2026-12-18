//! What stands about a village: its lights, its work, its catch. Drawn facing +z.
use super::*;
pub(super) fn draw(p: &mut P, k: &Look, s: VillageStyle, what: VillageProp) {
    use VillageProp::*;
    match what {
        Lamp => lamp_post(p, k, s), Flag => flag(p, k), Board => board(p, k), Hearth => hearth(p, k), Bench => bench(p, k), Crates => crates(p, k), Barrel => barrel(p, k), Washing => washing(p), Rack => rack(p), Nets => nets(p), Pots => pots(p),
        Slip => slip(p), BoatFrame => boat_frame(p), SaltPan => salt_pan(p), SaltHeap => salt_heap(p, k), Windpump => windpump(p), ShellTable => shell_table(p), Pump => pump(p), Crane => p.at(put(vec3(0.0, 0.0, -0.1)), crane), Tower => tower(p, k, s), Bell => bell(p), Mast => mast(p), Canoe => canoe(p, k), Buoy => buoy(p),
        _ => {}
    }
}
fn lamp_post(p: &mut P, k: &Look, s: VillageStyle) {
    let dark = Ink::metal(0x4A5157);
    if matches!(s, VillageStyle::Harbour | VillageStyle::Ice) {
        // Cast iron, its lantern on top.
        let i = Ink::metal(if s == VillageStyle::Ice { 0x8A3A30 } else { 0x46605E });
        p.lathe(&[(0.17, 0.0), (0.17, 0.06), (0.1, 0.16), (0.09, 0.4), (0.05, 0.5)], 10, i);
        p.keep(|p| p.rod(vec3(0.0, 0.48, 0.0), vec3(0.0, 2.1, 0.0), 0.045, 0.036, 8, i));
        p.keep(|p| p.rod(vec3(-0.2, 1.98, 0.0), vec3(0.2, 1.98, 0.0), 0.014, 0.014, 5, i));
        p.at(put(vec3(0.0, 2.08, 0.0)) * Mat4::from_scale(Vec3::splat(1.5)), |p| crate::kit::lantern(p, dark));
        if k.snow { snow(p, vec3(0.0, 2.54, 0.0), vec3(0.12, 0.05, 0.12), 2); }
        return;
    }
    let i = wood(k.post).tone(1.1);
    p.keep(|p| p.rod(Vec3::ZERO, vec3(0.02, 2.55, 0.0), 0.075, 0.055, 8, i));
    p.keep(|p| p.tube(&[vec3(0.0, 2.1, 0.0), vec3(0.0, 2.42, 0.12), vec3(0.0, 2.5, 0.28)], 6, |_| 0.032, i.tone(0.9)));
    p.keep(|p| if p.lod < 2 { p.rod(vec3(0.0, 2.4, 0.26), vec3(0.0, 2.5, 0.26), 0.008, 0.008, 4, dark) });
    p.at(put(vec3(0.0, 2.04, 0.26)) * Mat4::from_scale(Vec3::splat(1.1)), |p| crate::kit::lantern(p, dark));
    p.near(|p| { for j in 0..3 { p.hoop(vec3(0.0, 0.5 + j as f32 * 0.035, 0.0), 0.078, 0.016, 10, wood(c::ROPE)); } p.block(vec3(0.0, 0.05, 0.0), vec3(0.26, 0.1, 0.26), 0.016, wood(k.rim)); });
}
fn flag(p: &mut P, k: &Look) {
    let white = wood(0xF4F0E4);
    p.lathe(&[(0.16, 0.0), (0.16, 0.12), (0.08, 0.2)], 8, wood(k.post));
    p.keep(|p| p.rod(vec3(0.0, 0.1, 0.0), vec3(0.0, 4.85, 0.0), 0.045, 0.026, 7, white));
    p.ball(vec3(0.0, 4.92, 0.0), Vec3::splat(0.065), 5, 8, Ink::metal(c::BRASS));
    let n = if p.lod == 0 { 5 } else if p.lod == 1 { 3 } else { 1 };
    let (a, b) = (cloth(k.cloth[0]), cloth(k.cloth[1]));
    // Three bands, swallow-tailed, rippling away from the staff.
    for band in 0..3 { let row = |t: f32| (0..=n).map(|j| { let u = j as f32 / n as f32; let cut = if t > 0.01 && t < 0.99 { 1.0 - 0.14 } else { 1.0 }; vec3(0.09 * (u * 7.0 + t).sin() * u, 4.72 - 0.72 * t - 0.12 * u * u, 0.03 + 1.12 * u * cut) }).collect::<Vec<_>>(); p.sheet(&[row(band as f32 / 3.0), row((band + 1) as f32 / 3.0)], Vec3::X, 0.014, |j| (if band == 1 { b } else { a }).sway((j as f32 + 0.5) / n as f32)); }
    p.near(|p| { p.rod(vec3(0.0, 0.9, 0.05), vec3(0.0, 4.7, 0.035), 0.006, 0.006, 4, wood(c::ROPE)); p.block(vec3(0.0, 0.9, 0.05), vec3(0.03, 0.16, 0.04), 0.0, Ink::metal(c::BRASS)); });
}
fn board(p: &mut P, k: &Look) {
    let t = wood(k.post).tone(1.12);
    p.both(|p, s| { p.span(vec3(s * 0.62, 0.0, -0.05), vec3(s * 0.72, 1.9, 0.05), 0.018, t); p.beam(vec3(s * 0.67, 0.04, -0.12), vec3(s * 0.67, 0.5, -0.02), 0.06, 0.06, 0.0, t.tone(0.8)); });
    p.span(vec3(-0.64, 0.82, -0.03), vec3(0.64, 1.72, 0.03), 0.014, wood(0xD2B07E));
    for y in [0.8, 1.72] { p.span(vec3(-0.64, y - 0.035, -0.05), vec3(0.64, y + 0.035, 0.06), 0.012, t.tone(0.9)); }
    // A little roof over it.
    for s in [1.0, -1.0] { p.prism(&[vec2(0.0, 2.06), vec2(s * 0.24, 1.86), vec2(s * 0.24, 1.9), vec2(0.0, 2.12)], -0.84, 0.84, wood(k.roof).tone(if s > 0.0 { 1.0 } else { 0.92 })); }
    if k.snow { p.prism(&[vec2(-0.16, 2.0), vec2(0.0, 2.16), vec2(0.16, 2.0)], -0.8, 0.8, wood(0xF7FAFC)); }
    // Papers, pinned askew, and a chart.
    for (j, (x, y, w, h, hue)) in [(-0.42, 1.4, 0.26, 0.34, 0xF6F0DE), (-0.08, 1.44, 0.3, 0.24, 0xF2D77A), (0.36, 1.34, 0.4, 0.5, 0xBFDDE0), (-0.36, 1.02, 0.34, 0.2, 0xF0C4AC), (0.0, 1.08, 0.22, 0.3, 0xF6F0DE)].iter().enumerate() {
        p.keep(|p| if p.lod < 2 { p.at(put(vec3(*x, *y, 0.036)) * Mat4::from_rotation_z(0.16 * (chance(j, 3) - 0.5)), |p| { p.block(Vec3::ZERO, vec3(*w, *h, 0.01), 0.0, wood(*hue)); p.near(|p| { for q in 0..3 { p.block(vec3(-w * 0.08, h * (0.2 - 0.2 * q as f32), 0.006), vec3(w * (0.7 - 0.12 * q as f32), 0.014, 0.004), 0.0, wood(if j == 2 { 0x4E8C94 } else { 0x77705F })); } p.nail(vec3(0.0, h * 0.42, 0.005), Vec3::Z, 0.016, wood(c::RED)); }); }) });
    }
}
fn logs(p: &mut P) { for k in 0..5 { let d = around(k, 5, 1.0); p.keep(|p| p.rod(d * 0.36 + Vec3::Y * 0.08, d * 0.04 + Vec3::Y * 0.28, 0.05, 0.04, 6, wood(if k % 2 == 0 { 0x6B4A32 } else { 0x4A3628 }))); } p.lump(vec3(0.0, 0.09, 0.0), vec3(0.24, 0.07, 0.24), 3, 7, 0.2, 4, glow(0xE8621C).tone(0.8)); }
/// Where the village sits of an evening. The flame itself is `Name::Fire`, put at 0.2 up.
fn hearth(p: &mut P, k: &Look) {
    p.drum(Vec3::ZERO, 0.66, 0.1, 14, wood(0x8F8A80));
    let n = if p.lod == 0 { 10 } else { 7 };
    for j in 0..n { let d = around(j, n, 0.53); p.lump(d + Vec3::Y * 0.15, vec3(0.17, 0.12 + 0.03 * chance(j, 1), 0.16), 3, 6, 0.16, j as u32, wood(if k.snow { 0x9A9FA6 } else { 0xB3AB9C }).tone(0.86 + 0.24 * chance(j, 2))); }
    p.at(put(Vec3::Y * 0.04), logs);
    // A pot over it on three poles.
    let dark = Ink::metal(0x3B4046);
    p.keep(|p| for j in 0..3 { p.rod(spin(30.0).transform_vector3(around(j, 3, 0.56)) + Vec3::Y * 0.05, vec3(0.0, 0.66, 0.0) + spin(30.0).transform_vector3(around(j, 3, 0.1)) , 0.02, 0.016, 5, dark); });
    p.hoop(vec3(0.0, 0.63, 0.0), 0.11, 0.014, 10, dark);
    p.lathe_at(vec3(0.0, 0.42, 0.0), &[(0.07, 0.0), (0.14, 0.05), (0.15, 0.13), (0.12, 0.18), (0.13, 0.2)], 10, dark);
}
fn bench(p: &mut P, k: &Look) {
    let t = wood(k.deck);
    for j in 0..2 { p.plank(vec3(0.0, 0.46, -0.115 + j as f32 * 0.23), vec3(1.6, 0.06, 0.215), 0.016, t.tone(grain(j * 3, 0.9, 1.04))); }
    p.both(|p, s| { p.prism(&[vec2(-0.21, 0.0), vec2(-0.14, 0.43), vec2(0.14, 0.43), vec2(0.21, 0.0)], s * 0.6 - 0.04, s * 0.6 + 0.04, t.tone(0.78)); p.beam(vec3(s * 0.56, 0.14, 0.0), vec3(s * 0.3, 0.42, 0.0), 0.06, 0.05, 0.0, t.tone(0.7)); });
    p.block(vec3(0.0, 0.16, 0.0), vec3(1.2, 0.07, 0.05), 0.01, t.tone(0.74));
    if k.snow { p.block(vec3(0.42, 0.52, 0.0), vec3(0.6, 0.06, 0.4), 0.03, wood(0xE9E2D2)); }
}
fn crate_box(p: &mut P, at: Mat4, s: Vec3, i: Ink) {
    p.at(at, |p| {
        p.span(vec3(-s.x * 0.5 + 0.02, 0.02, -s.z * 0.5 + 0.02), vec3(s.x * 0.5 - 0.02, s.y - 0.02, s.z * 0.5 - 0.02), 0.0, i.tone(if p.lod > 1 { 0.95 } else { 0.5 }));
        if p.lod > 1 { return; }
        // Slats nailed on a frame, as faces; the corner boards stand proud.
        p.keep(|p| p.veneer(|p| {
            let n = if p.lod == 0 { 4 } else { 2 };
            for a in 0..4 { let (l, o) = if a % 2 == 0 { (s.x, s.z) } else { (s.z, s.x) }; p.at(spin(a as f32 * 90.0), |p| { let h = s.y / n as f32; for k in 0..n { p.wide((-l * 0.5, l * 0.5), (h * k as f32 + 0.007, h * (k + 1) as f32 - 0.007), o * 0.5, 1.0, i.tone(0.84 + 0.24 * chance(k + a * 4, 6))); } p.both(|p, q| p.wide((q * (l * 0.5 - 0.09), q * l * 0.5), (0.0, s.y), o * 0.5 + 0.012, 1.0, i.tone(0.76))); }); }
            let w = s.z / n as f32; for k in 0..n { let z = -s.z * 0.5 + w * k as f32; p.flat((-s.x * 0.5, s.x * 0.5), (z + 0.006, z + w - 0.006), s.y, i.tone(0.9 + 0.18 * chance(k, 9))); }
        }));
    });
}
fn crates(p: &mut P, k: &Look) {
    let i = wood(0xD0A56C);
    crate_box(p, put(vec3(-0.26, 0.0, 0.1)) * spin(6.0), vec3(0.64, 0.6, 0.72), i);
    crate_box(p, put(vec3(0.34, 0.0, -0.28)) * spin(-9.0), vec3(0.52, 0.44, 0.6), i.tone(0.9));
    crate_box(p, put(vec3(-0.2, 0.61, 0.04)) * spin(-14.0), vec3(0.56, 0.48, 0.52), i.tone(1.06));
    // A sack, and an open basket of the day's fruit.
    p.lathe_at(vec3(0.34, 0.0, 0.36), &[(0.17, 0.0), (0.22, 0.12), (0.2, 0.3), (0.09, 0.4), (0.12, 0.47)], 9, wood(0xDCCBA2));
    p.near(|p| p.hoop(vec3(0.34, 0.4, 0.36), 0.09, 0.016, 10, wood(c::ROPE)));
    p.at(put(vec3(0.34, 0.44, -0.28)), |p| { p.lathe(&[(0.15, 0.0), (0.2, 0.16), (0.18, 0.16)], 10, wood(0xC79A5E)); for j in 0..if p.lod == 0 { 7 } else { 3 } { let d = if j == 0 { Vec3::ZERO } else { around(j, 6, 0.1) }; p.ball(d + Vec3::Y * if j == 0 { 0.2 } else { 0.16 }, Vec3::splat(0.062), 4, 7, wood([0xE8703F, 0xF2C044, 0xC94A36][j % 3])); } });
    if k.snow { snow(p, vec3(-0.2, 1.1, 0.04), vec3(0.28, 0.06, 0.25), 5); }
    p.near(|p| p.at(put(vec3(-0.26, 0.0, 0.1)) * spin(6.0), |p| { p.span(vec3(-0.14, 0.22, 0.359), vec3(0.14, 0.4, 0.3625), 0.0, wood(0x3F6C93)); p.span(vec3(-0.1, 0.29, 0.362), vec3(0.1, 0.33, 0.3645), 0.0, wood(0xF4F0E4)); }));
}
fn barrel(p: &mut P, k: &Look) {
    let i = wood(0xB98450);
    let (h, l) = (0.95, [(0.27, 0.0), (0.325, 0.22), (0.345, 0.475), (0.325, 0.73), (0.27, 0.95)]);
    let hoop = Ink::metal(0x6A7278);
    if p.lod < 2 {
        // Staves and hoops, as faces about the one round.
        let n = if p.lod == 0 { 14 } else { 8 }; let step = TAU / n as f32; let at = |a: f32, r: f32, y: f32| vec3(a.cos() * r, y, a.sin() * r);
        p.keep(|p| p.veneer(|p| {
            for j in 0..n { let (a, b) = (j as f32 * step, (j + 1) as f32 * step); let m = at((a + b) * 0.5, 1.0, 0.0); let q = i.tone(0.84 + 0.26 * chance(j, 4)); for e in l.windows(2) { p.lay(&[at(a, e[0].0, e[0].1), at(b, e[0].0, e[0].1), at(b, e[1].0, e[1].1), at(a, e[1].0, e[1].1)], m + Vec3::Y * (e[0].0 - e[1].0) / (e[1].1 - e[0].1), q); }
                for (y, r) in if p.lod == 0 { &[(0.04, 0.287), (0.25, 0.336), (0.64, 0.341), (0.85, 0.304)][..] } else { &[(0.25, 0.336), (0.64, 0.341)][..] } { p.lay(&[at(a, *r, *y), at(b, *r, *y), at(b, *r, y + 0.06), at(a, *r, y + 0.06)], m, hoop); } }
            let top: Vec<Vec3> = (0..n).map(|j| at(j as f32 * step, 0.275, h - 0.01)).collect(); p.lay(&top, Vec3::Y, i.tone(0.8));
        }));
    } else { p.lathe(&[(0.28, 0.0), (0.34, 0.475), (0.28, 0.95)], 8, i.tone(0.9)); }
    if k.snow { snow(p, vec3(0.0, h - 0.02, 0.0), vec3(0.27, 0.09, 0.27), 6); } else { p.near(|p| { p.drum(vec3(0.1, h - 0.05, 0.05), 0.04, 0.05, 7, i.tone(1.2)); }); }
}
fn washing(p: &mut P) {
    let t = wood(0xA98058);
    p.both(|p, s| { p.keep(|p| { p.rod(vec3(s * 1.42, 0.0, 0.0), vec3(s * 1.46, 1.88, 0.0), 0.045, 0.036, 7, t); p.rod(vec3(s * 1.46, 1.78, -0.2), vec3(s * 1.46, 1.78, 0.2), 0.022, 0.022, 5, t); }); p.beam(vec3(s * 1.2, 0.02, 0.0), vec3(s * 1.43, 0.62, 0.0), 0.05, 0.05, 0.0, t.tone(0.8)); p.block(vec3(s * 1.42, 0.03, 0.0), vec3(0.2, 0.06, 0.46), 0.0, t.tone(0.8)); });
    let y = |x: f32| 1.78 - 0.12 * (1.0 - (x / 1.46).powi(2));
    for z in [-0.17, 0.17] { p.keep(|p| if p.lod < 2 { p.rope(vec3(-1.46, 1.78, z), vec3(1.46, 1.78, z), 0.12, 0.008, wood(0xF4F0E4)) }); }
    for (j, (x, w, h, z, hue)) in [(-1.0, 0.62, 0.86, 0.17, 0xF6F2E6), (-0.28, 0.5, 0.62, 0.17, 0xE8703F), (0.36, 0.56, 0.74, 0.17, 0x5FA3B4), (1.0, 0.44, 0.56, 0.17, 0xF2C75A), (-0.72, 0.7, 0.8, -0.17, 0x9CC0A0), (0.12, 0.42, 0.5, -0.17, 0xF6F2E6), (0.78, 0.66, 0.84, -0.17, 0xD98A9A)].iter().enumerate() {
        let n = if p.lod == 0 { 5 } else { 2 };
        let row = |t: f32| (0..=n).map(|q| { let u = q as f32 / n as f32; let x = x + w * (u - 0.5); vec3(x, y(x) - h * t + 0.02 * (u * 9.0 + j as f32).sin() * t, z + 0.05 * t * (u * 8.0 + j as f32 * 1.7).sin()) }).collect::<Vec<_>>();
        let i = cloth(*hue);
        p.sheet(&if p.lod == 0 { vec![row(0.0), row(0.5), row(1.0)] } else { vec![row(0.0), row(1.0)] }, Vec3::Z, 0.012, |q| i.tone(0.94 + 0.08 * (q % 2) as f32).sway(0.45));
        p.near(|p| p.both(|p, s| { let x = x + s * w * 0.4; p.block(vec3(x, y(x) + 0.005, *z), vec3(0.018, 0.07, 0.03), 0.0, wood(0xD9B184)); }));
    }
}
/// One fish, hung by its tail, `l` long, its back to +x.
fn hung_fish(p: &mut P, at: Vec3, l: f32, i: Ink) { p.at(put(at), |p| p.keep(|p| { if p.lod == 0 { p.lathe_by(&[vec2(0.0, -l), vec2(0.05 * l * 2.0, -l * 0.78), vec2(0.075 * l * 1.7, -l * 0.5), vec2(0.03 * l, -l * 0.14), vec2(0.0, -l * 0.1)], 5, |_| i); p.prism(&[vec2(-0.05, 0.0), vec2(0.0, -l * 0.16), vec2(0.05, 0.0)], -0.006, 0.006, i.tone(0.8)); } else { p.prism(&[vec2(0.0, 0.0), vec2(-0.12 * l, -l * 0.55), vec2(0.0, -l), vec2(0.12 * l, -l * 0.55)], -0.03, 0.03, i); } })); }
fn rack(p: &mut P) {
    let t = wood(0xB08A62);
    for x in [-1.2, 0.0, 1.2] { p.keep(|p| { for s in [-1.0, 1.0] { p.rod(vec3(x, 0.0, s * 0.5), vec3(x, 1.9, -s * 0.05), 0.04, 0.032, 6, t.tone(0.9 + 0.1 * s)); } if p.lod < 2 { p.rod(vec3(x, 0.62, -0.36), vec3(x, 0.62, 0.36), 0.026, 0.026, 5, t.tone(0.8)); } }); }
    for (y, z) in [(1.82, 0.0), (1.2, 0.23), (1.2, -0.23)] { p.keep(|p| p.rod(vec3(-1.36, y, z), vec3(1.36, y, z), 0.03, 0.03, 6, t)); }
    let hues = [0xC7B9A0, 0xB7C3CA, 0xD59A78, 0xA5B4BC];
    let n = if p.lod == 0 { 9 } else if p.lod == 1 { 7 } else { 4 };
    for j in 0..n { let x = -1.12 + 2.24 * j as f32 / (n - 1) as f32; for (r, (y, z)) in [(1.8, 0.02), (1.18, 0.24), (1.18, -0.24)].iter().enumerate() { if (j + r) % 4 == 3 && p.lod < 2 { continue; } let l = 0.46 + 0.1 * chance(j * 3 + r, 2); hung_fish(p, vec3(x, *y, *z), l, Ink::sheen(hues[(j + r * 2) % 4])); } }
}
fn nets(p: &mut P) {
    let t = wood(0xA98058);
    for x in [-1.42, 0.0, 1.42] { p.keep(|p| { p.rod(vec3(x, 0.0, -0.34), vec3(x, 1.88, 0.0), 0.045, 0.036, 6, t); p.rod(vec3(x, 0.0, 0.38), vec3(x, 1.8, 0.02), 0.036, 0.03, 6, t.tone(0.85)); }); }
    p.keep(|p| p.rod(vec3(-1.5, 1.84, 0.0), vec3(1.5, 1.84, 0.0), 0.034, 0.034, 6, t.tone(1.08)));
    // The net thrown over the pole: cords both ways, in swags.
    let hue = wood(0x5FA096);
    let (nx, ny) = if p.lod == 0 { (14, 6) } else { (6, 2) };
    let at = |u: f32, v: f32, s: f32| { let x = -1.36 + 2.72 * u; let low = 1.3 + 0.16 * (u * PI * 3.0).sin().abs() - 0.35 * (if s > 0.0 { 0.0 } else { 1.0 }); vec3(x + 0.03 * (v * 5.0).sin(), 1.87 - low * v, s * (0.04 + 0.3 * v + 0.05 * (u * 19.0).sin() * v)) };
    let w = if p.lod == 0 { 0.009 } else { 0.016 };
    if p.lod < 2 { p.keep(|p| p.veneer(|p| for s in [1.0, -1.0] {
        for j in 0..=nx { for q in 0..ny / 2 { let (a, b) = (q as f32 * 2.0 / ny as f32, (q + 1) as f32 * 2.0 / ny as f32); let u = j as f32 / nx as f32; p.cord(at(u, a, s), at(u, b, s), Vec3::Z, w * 1.4, hue); } }
        for q in 1..=ny { for j in 0..nx / 2 { let v = q as f32 / ny as f32; p.cord(at(j as f32 * 2.0 / nx as f32, v, s), at((j + 1) as f32 * 2.0 / nx as f32, v, s), Vec3::Z, w * 1.4, hue.tone(0.88)); } }
    })); } else { p.sheet(&[(0..=2).map(|j| at(j as f32 / 2.0, 0.0, 1.0)).collect(), (0..=2).map(|j| at(j as f32 / 2.0, 1.0, 1.0)).collect()], Vec3::Z, 0.02, |_| hue); }
    // Its corks, and a heap of more of it.
    for j in 0..if p.lod == 0 { 9 } else { 5 } { let u = (j as f32 + 0.5) / if p.lod == 0 { 9.0 } else { 5.0 }; p.ball(at(u, 1.0, 1.0), vec3(0.06, 0.045, 0.045), 4, 6, wood(if j % 3 == 1 { 0xF2C75A } else { 0xE8703F })); }
    p.lump(vec3(-0.75, 0.08, 0.2), vec3(0.4, 0.11, 0.22), 4, 8, 0.22, 4, hue.tone(0.85));
    p.near(|p| for j in 0..4 { p.ball(vec3(-0.95 + 0.15 * j as f32, 0.2, 0.24), vec3(0.06, 0.05, 0.05), 4, 6, wood(0xE8703F)); });
}
/// A creel: a domed cage of bent rods on a slatted foot.
fn creel(p: &mut P, at: Mat4, hue: u32) {
    p.at(at, |p| {
        let i = wood(0xC2A06C);
        p.span(vec3(-0.36, 0.0, -0.22), vec3(0.36, 0.05, 0.22), 0.0, i.tone(0.8));
        let arch = |x: f32| (0..=5).map(|k| { let a = k as f32 / 5.0 * PI; vec3(x, 0.04 + 0.32 * a.sin(), -0.21 * a.cos()) }).collect::<Vec<_>>();
        if p.lod > 1 { let l: Vec<Vec2> = (0..=4).map(|k| { let a = k as f32 / 4.0 * PI; vec2(-0.21 * a.cos(), 0.04 + 0.32 * a.sin()) }).collect(); return p.prism(&l, -0.35, 0.35, wood(hue).tone(0.9)); }
        p.keep(|p| { for x in [-0.34, 0.0, 0.34] { p.tube(&arch(x), 5, |_| 0.018, i); } for k in 1..5 { let (a, b) = (arch(-0.35)[k], arch(0.35)[k]); p.rod(a, b, 0.012, 0.012, 4, i.tone(0.85)); } });
        // The netting, as a skin just inside.
        let l: Vec<Vec2> = (0..=5).map(|k| { let a = k as f32 / 5.0 * PI; vec2(-0.195 * a.cos(), 0.045 + 0.3 * a.sin()) }).collect();
        p.prism_by(&l, -0.32, 0.32, |k| wood(hue).tone(if k % 2 == 0 { 1.0 } else { 0.88 }), wood(hue).tone(0.62));
        p.near(|p| p.both(|p, s| p.at(put(vec3(s * 0.318, 0.19, 0.0)) * Mat4::from_rotation_z(PI / 2.0), |p| p.hoop(Vec3::ZERO, 0.08, 0.016, 10, i.tone(1.1)))));
    });
}
fn pots(p: &mut P) {
    creel(p, put(vec3(-0.22, 0.0, 0.34)) * spin(4.0), 0x4F8E88);
    creel(p, put(vec3(-0.24, 0.0, -0.18)) * spin(-6.0), 0xC7693F);
    creel(p, put(vec3(-0.2, 0.36, 0.1)) * spin(12.0), 0x5C80A8);
    for j in 0..4 { p.hoop(vec3(0.42, 0.03 + 0.045 * j as f32, 0.3), 0.18 - 0.012 * j as f32, 0.026, 12, wood(c::ROPE).tone(grain(j, 0.9, 1.06))); }
    for (j, (x, z)) in [(0.42, -0.2), (0.5, -0.42), (0.32, -0.5)].iter().enumerate() { p.ball(vec3(*x, 0.13, *z), vec3(0.13, 0.13, 0.13), 6, 10, Ink::sheen([0xE8703F, 0xF2C044, 0xF4F0E4][j])); }
}
/// Rails down into the sea on sleepers, with the cradle a hull is hauled up on.
fn slip(p: &mut P) {
    let b = footprint(VillageProp::Slip);
    let (l, h, w) = (b.x, b.y, b.z);
    let at = |t: f32| vec3(0.0, h * (1.0 - t) - 0.16, -l * 0.5 + l * t);
    let t = wood(0x9A7D5C);
    let n = if p.lod == 0 { 10 } else { 5 };
    for k in 0..n { let q = at((k as f32 + 0.5) / n as f32); p.keep(|p| p.at(put(q) * Mat4::from_rotation_x((h / l).atan()), |p| p.block(Vec3::ZERO, vec3(w, 0.13, 0.2), 0.016, t.tone(0.8 + 0.24 * chance(k, 4) - if k * 3 > n * 2 { 0.16 } else { 0.0 })))); }
    p.both(|p, s| { let x = Vec3::X * s * 0.86; p.keep(|p| { p.beam(at(0.0) + x - Vec3::Y * 0.14, at(1.0) + x - Vec3::Y * 0.14, 0.16, 0.16, 0.0, t.tone(0.66)); p.beam(at(0.0) + x + Vec3::Y * 0.105, at(1.0) + x + Vec3::Y * 0.105, 0.07, 0.09, 0.0, Ink::metal(0x9A7562)); }); for q in [0.06, 0.36, 0.62] { let o = at(q) + x; p.rod(vec3(o.x, -1.4, o.z), o - Vec3::Y * 0.1, 0.09, 0.09, 7, t.tone(0.7)); } });
    // The cradle, and the winch that draws it.
    p.at(put(at(0.34) + Vec3::Y * 0.16) * Mat4::from_rotation_x((h / l).atan()), |p| {
        let y = wood(0xE0A23A);
        for z in [-0.75, 0.75] { p.block(vec3(0.0, 0.12, z), vec3(2.0, 0.14, 0.14), 0.016, y); p.both(|p, s| { p.beam(vec3(s * 0.2, 0.18, z), vec3(s * 0.9, 0.62, z), 0.12, 0.12, 0.016, y); p.at(put(vec3(s * 0.86, 0.05, z)) * Mat4::from_rotation_z(PI / 2.0), |p| p.drum(vec3(0.0, -0.05, 0.0), 0.1, 0.1, 10, Ink::metal(c::DARK))); p.at(put(vec3(s * 0.62, 0.5, z)) * Mat4::from_rotation_z(s * 0.56), |p| p.block(Vec3::ZERO, vec3(0.5, 0.06, 0.2), 0.012, wood(0x5C6A70))); }); }
        p.both(|p, s| p.block(vec3(s * 0.86, 0.2, 0.0), vec3(0.12, 0.1, 1.6), 0.0, y.tone(0.88)));
    });
    p.at(put(vec3(0.0, h - 0.06, -l * 0.5 + 0.26)), |p| { p.span(vec3(-0.5, -0.1, -0.22), vec3(0.5, 0.0, 0.22), 0.0, t.tone(0.7)); p.both(|p, s| p.prism(&[vec2(-0.2, 0.0), vec2(0.2, 0.0), vec2(0.05, 0.36), vec2(-0.05, 0.36)], s * 0.32 - 0.03, s * 0.32 + 0.03, wood(0x4F8E88))); p.rod(vec3(-0.46, 0.28, 0.0), vec3(0.46, 0.28, 0.0), 0.03, 0.03, 6, Ink::metal(c::GALV)); p.rod(vec3(-0.28, 0.28, 0.0), vec3(0.28, 0.28, 0.0), 0.12, 0.12, 10, wood(c::ROPE)); });
    p.keep(|p| if p.lod < 2 { p.rod(vec3(0.0, h + 0.2, -l * 0.5 + 0.3), at(0.23) + Vec3::Y * 0.28, 0.016, 0.016, 4, wood(c::ROPE)) });
}
/// A boat begun: keel, stem and ribs on blocks, the first planks on her.
fn boat_frame(p: &mut P) {
    let t = wood(0xD6AE78);
    // Along z: bow to +z. Half breadth and sheer at a station, -1..1.
    let half = |u: f32| 0.82 * (1.0 - if u > 0.0 { u.powf(2.2) } else { 0.42 * u.abs().powf(2.0) });
    let sheer = |u: f32| 1.16 + 0.34 * u * u * if u > 0.0 { 1.0 } else { 0.5 };
    let keel = |u: f32| 0.42 + if u > 0.6 { (u - 0.6).powi(2) * 2.4 } else { 0.0 };
    for z in [-1.4, 0.0, 1.35] { crate_box(p, put(vec3(0.0, 0.0, z)), vec3(0.5, 0.26, 0.28), wood(0x9A7D5C)); p.block(vec3(0.0, 0.31, z), vec3(0.3, 0.1, 0.2), 0.0, wood(0x8A6440)); }
    p.keep(|p| p.beam(vec3(0.0, 0.42, -2.05), vec3(0.0, 0.42, 1.45), 0.11, 0.15, 0.02, t.tone(0.86)));
    p.keep(|p| p.tube(&[vec3(0.0, 0.42, 1.35), vec3(0.0, 0.5, 1.75), vec3(0.0, 0.85, 2.1), vec3(0.0, 1.62, 2.3)], 5, |_| 0.07, t.tone(0.9)));
    p.prism(&[vec2(-2.12, 0.4), vec2(-2.04, 0.4), vec2(-2.04, 1.36), vec2(-2.12, 1.36)], -0.46, 0.46, t.tone(0.94));
    let rib = |u: f32, s: f32| (0..=4).map(|k| { let a = k as f32 / 4.0; let w = half(u) * (a * PI * 0.5).sin().powf(0.75); vec3(s * w, keel(u) + (sheer(u) - keel(u)) * (1.0 - (a * PI * 0.5).cos()).powf(0.8), u * 2.05) }).collect::<Vec<_>>();
    let n = if p.lod == 0 { 9 } else { 6 };
    for k in 0..n { let u = -0.86 + 1.66 * k as f32 / (n - 1) as f32; p.keep(|p| p.both(|p, s| p.tube(&rib(u, s), 4, |_| 0.034, t.tone(0.9 + 0.12 * chance(k, 3))))); }
    // Planks: garboards both sides, and more up the one she is being worked from.
    let strake = |p: &mut P, s: f32, a: f32, b: f32, i: Ink| { let m = if p.lod == 0 { 8 } else { 4 }; let pt = |u: f32, a: f32| { let r = rib(u, s); let f = a * 4.0; let j = (f as usize).min(3); r[j].lerp(r[j + 1], f - j as f32) + vec3(s * 0.05, -0.02, 0.0) }; let row = |a: f32| (0..=m).map(|k| pt(-0.98 + 1.9 * k as f32 / m as f32, a)).collect::<Vec<_>>(); p.sheet(&[row(b), row(a)], vec3(s, -0.4, 0.0).normalize(), 0.03, |_| i); };
    p.both(|p, s| { strake(p, s, 0.08, 0.3, t.tone(0.95)); strake(p, s, 0.32, 0.5, t.tone(1.06)); });
    strake(p, -1.0, 0.52, 0.7, t);
    p.both(|p, s| p.keep(|p| p.tube(&(0..=6).map(|k| { let u = -0.98 + 1.94 * k as f32 / 6.0; vec3(s * half(u), sheer(u), u * 2.05) }).collect::<Vec<_>>(), 5, |_| 0.036, t.tone(1.08))));
    // Shores, a saw horse, shavings.
    p.both(|p, s| for z in [-1.1, 0.9] { p.keep(|p| p.rod(vec3(s * 0.95, 0.0, z), vec3(s * 0.74, 1.0, z), 0.035, 0.03, 6, wood(0x9A7D5C))); });
    p.near(|p| for k in 0..8 { let d = vec3(0.9 * (chance(k, 1) - 0.5) * 1.8, 0.015, 3.2 * (chance(k, 2) - 0.5)); p.at(put(d) * spin(chance(k, 3) * 180.0), |p| p.block(Vec3::ZERO, vec3(0.12, 0.02, 0.05), 0.0, wood(0xEAD2A4))); });
}
fn salt_pan(p: &mut P) {
    let t = wood(0xB99468);
    let (w, d) = (1.3, 1.3);
    p.span(vec3(-w + 0.04, 0.0, -d + 0.04), vec3(w - 0.04, 0.12, d - 0.04), 0.0, t.tone(0.6));
    for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| { p.span(vec3(-w, 0.0, d - 0.1), vec3(w - 0.1, 0.33, d), 0.016, t.tone(grain(a, 0.86, 1.0))); p.span(vec3(-w, 0.32, d - 0.13), vec3(w - 0.13, 0.36, d + 0.02), 0.01, t.tone(1.1)); }); }
    // Brine gone rose with the sun, crusting white at its edges.
    p.keep(|p| p.span(vec3(-w + 0.1, 0.1, -d + 0.1), vec3(w - 0.1, 0.2, d - 0.1), 0.0, Ink::sheen(0xE8B9A8)));
    let n = if p.lod == 0 { 9 } else { 5 };
    for k in 0..n { let a = k as f32 / n as f32 * TAU; let at = vec3((a.cos() * 1.3).clamp(-1.0, 1.0) * 0.98, 0.195, (a.sin() * 1.3).clamp(-1.0, 1.0) * 0.98); p.lump(at, vec3(0.17 + 0.05 * chance(k, 1), 0.03, 0.15 + 0.05 * chance(k, 2)), 3, 7, 0.22, k as u32, wood(0xFBF7F2)); }
    p.lump(vec3(0.35, 0.2, 0.2), vec3(0.3, 0.2, 0.26), 4, 8, 0.12, 9, wood(0xFFFDF8));
    // The rake left across it.
    p.keep(|p| p.rod(vec3(-0.9, 0.4, 0.9), vec3(0.1, 0.27, -0.5), 0.02, 0.02, 5, wood(0x9A7650)));
    p.at(put(vec3(0.12, 0.25, -0.53)) * spin(-36.0), |p| p.block(Vec3::ZERO, vec3(0.6, 0.09, 0.04), 0.01, wood(0x9A7650)));
}
fn salt_heap(p: &mut P, k: &Look) {
    p.span(vec3(-0.72, 0.0, -0.72), vec3(0.72, 0.06, 0.72), 0.014, wood(0xB99468));
    let i = wood(if k.snow { 0xEFF4F8 } else { 0xFDF8F0 });
    p.lathe_at(Vec3::Y * 0.05, &[(0.66, 0.0), (0.56, 0.16), (0.36, 0.46), (0.16, 0.76), (0.04, 0.88)], 11, i.tone(0.97));
    for j in 0..if p.lod == 0 { 9 } else { 4 } { let d = around(j, if p.lod == 0 { 9 } else { 4 }, 0.55); p.lump(d + Vec3::Y * 0.1, vec3(0.16, 0.09, 0.15), 3, 6, 0.2, j as u32, i); }
    p.keep(|p| p.rod(vec3(0.52, 0.12, 0.3), vec3(0.2, 1.02, 0.14), 0.02, 0.02, 5, wood(0x9A7650)));
    p.at(put(vec3(0.17, 1.03, 0.12)), |p| p.block(Vec3::ZERO, vec3(0.16, 0.035, 0.04), 0.008, wood(0x9A7650)));
    p.at(put(vec3(0.56, 0.16, 0.32)) * Mat4::from_rotation_z(0.35), |p| p.block(Vec3::ZERO, vec3(0.03, 0.28, 0.24), 0.008, wood(0xC9A877)));
}
/// Canvas sails on a frame, and a rod down to the pump at its foot.
fn windpump(p: &mut P) {
    let t = wood(0xB99468);
    let top = 4.6;
    p.four(0.52, 0.52, |p, q| p.keep(|p| p.beam(q, vec3(q.x * 0.22, top, q.z * 0.22), 0.09, 0.09, 0.014, t)));
    for (j, y) in [0.9f32, 2.1, 3.3].iter().enumerate() { let r = 0.52 * (1.0 - 0.78 * y / top); for a in 0..4 { p.at(spin(a as f32 * 90.0), |p| { p.block(vec3(0.0, *y, r), vec3(r * 2.0, 0.07, 0.05), 0.0, t.tone(0.84)); let r2 = 0.52 * (1.0 - 0.78 * (y + 1.2) / top); if j < 2 { p.beam(vec3(-r, *y, r), vec3(r2, y + 1.2, r2), 0.04, 0.04, 0.0, t.tone(0.78)); } }); } }
    p.block(vec3(0.0, top + 0.08, 0.0), vec3(0.34, 0.2, 0.5), 0.02, wood(0x4F8E88));
    p.keep(|p| p.rod(vec3(0.0, top + 0.1, 0.0), vec3(0.0, top + 0.1, 0.5), 0.05, 0.04, 8, Ink::metal(c::DARK)));
    let hub = vec3(0.0, top + 0.1, 0.46);
    for b in 0..6 {
        p.at(put(hub) * Mat4::from_rotation_z(b as f32 * TAU / 6.0 + 0.2), |p| {
            p.keep(|p| p.rod(Vec3::ZERO, vec3(0.0, 0.98, 0.0), 0.02, 0.014, 5, t));
            let i = cloth(if b % 2 == 0 { 0xF6EFDC } else { 0xE8703F });
            p.sheet(&[vec![vec3(0.02, 0.96, 0.0), vec3(0.1, 0.94, 0.02)], vec![vec3(0.02, 0.22, 0.0), vec3(0.4, 0.34, 0.1)]], Vec3::Z, 0.014, |_| i);
        });
    }
    p.keep(|p| p.rod(vec3(0.0, 0.5, 0.0), vec3(0.0, top, 0.0), 0.018, 0.018, 5, Ink::metal(c::GALV)));
    p.drum(Vec3::ZERO, 0.16, 0.62, 10, wood(0x4F8E88));
    p.keep(|p| p.tube(&[vec3(0.0, 0.48, 0.1), vec3(0.0, 0.5, 0.42), vec3(0.0, 0.42, 0.56)], 7, |_| 0.045, wood(0x4F8E88)));
    p.span(vec3(-0.24, 0.0, 0.36), vec3(0.24, 0.24, 0.64), 0.016, t.tone(0.8));
    p.keep(|p| p.span(vec3(-0.2, 0.2, 0.4), vec3(0.2, 0.245, 0.6), 0.0, Ink::sheen(0x5FA3B4)));
    p.prism(&[vec2(-0.25, top + 0.1), vec2(-0.62, top + 0.34), vec2(-0.62, top - 0.14)], -0.012, 0.012, wood(0xE8703F));
}
/// Oysters being opened: a long table, its tray of pearls, the shells in a heap.
fn shell_table(p: &mut P) {
    let t = wood(0xC9A877);
    for k in 0..3 { p.plank(vec3(0.0, 0.78, -0.29 + k as f32 * 0.29), vec3(1.94, 0.06, 0.275), 0.014, t.tone(grain(k * 2, 0.86, 1.02))); }
    p.both(|p, s| { p.keep(|p| { p.beam(vec3(s * 0.8, 0.0, -0.36), vec3(s * 0.8, 0.74, 0.22), 0.07, 0.08, 0.012, t.tone(0.76)); p.beam(vec3(s * 0.8, 0.0, 0.36), vec3(s * 0.8, 0.74, -0.22), 0.07, 0.08, 0.012, t.tone(0.82)); }); });
    p.block(vec3(0.0, 0.36, 0.0), vec3(1.6, 0.08, 0.06), 0.0, t.tone(0.7));
    let shell = |p: &mut P, at: Vec3, r: f32, j: usize| p.at(put(at) * spin(chance(j, 1) * 360.0) * Mat4::from_rotation_x(0.5 * chance(j, 2)), |p| { p.lathe_by(&[vec2(0.0, 0.0), vec2(r, r * 0.4), vec2(r * 0.9, r * 0.42), vec2(0.0, r * 0.12)], 7, |q| if q < 2 { wood(0x8E8A86).tone(0.8 + 0.4 * chance(j, 3)) } else { Ink::sheen(0xF4E6E4) }); });
    for j in 0..if p.lod == 0 { 12 } else { 5 } { shell(p, vec3(-0.82 + 0.7 * chance(j, 5), 0.81, 0.36 * (chance(j, 6) * 2.0 - 1.0)), 0.075, j); }
    p.span(vec3(0.1, 0.81, -0.2), vec3(0.52, 0.85, 0.12), 0.01, wood(0x3E5E78));
    p.near(|p| for j in 0..7 { p.ball(vec3(0.18 + 0.04 * (j % 4) as f32 + 0.1 * chance(j, 2), 0.865, -0.12 + 0.09 * (j / 3) as f32), Vec3::splat(0.018), 4, 6, Ink::sheen([0xFFF6EE, 0xF6D9DC, 0xCFD6E4][j % 3])); });
    p.lathe_at(vec3(0.74, 0.81, -0.12), &[(0.12, 0.0), (0.17, 0.12), (0.15, 0.12)], 10, wood(0xC79A5E));
    for j in 0..if p.lod == 0 { 6 } else { 2 } { shell(p, vec3(0.74, 0.88, -0.12) + around(j, 6, 0.07), 0.07, j + 20); }
    p.near(|p| { p.rod(vec3(0.16, 0.83, 0.28), vec3(0.3, 0.83, 0.3), 0.016, 0.016, 6, wood(0xC24F36)); p.beam(vec3(0.3, 0.83, 0.3), vec3(0.44, 0.83, 0.32), 0.026, 0.008, 0.0, Ink::metal(0xD4DADE)); });
    p.lump(vec3(-0.35, 0.06, 0.05), vec3(0.36, 0.11, 0.24), 4, 8, 0.2, 7, wood(0xA39C96));
    for j in 0..if p.lod == 0 { 7 } else { 0 } { shell(p, vec3(-0.35, 0.14, 0.05) + around(j, 7, 0.22) * vec3(1.2, 1.0, 0.8), 0.08, j + 40); }
}
fn pump(p: &mut P) {
    let i = Ink::metal(0x4F8E88);
    p.span(vec3(-0.36, 0.0, -0.36), vec3(0.36, 0.1, 0.36), 0.02, wood(0xA7A49C));
    p.lathe_at(Vec3::Y * 0.08, &[(0.16, 0.0), (0.16, 0.05), (0.1, 0.1), (0.095, 0.82), (0.14, 0.86), (0.14, 0.94), (0.11, 1.0), (0.1, 1.16), (0.04, 1.26)], 10, i);
    p.keep(|p| p.tube(&[vec3(0.0, 0.8, 0.05), vec3(0.0, 0.84, 0.26), vec3(0.0, 0.76, 0.36), vec3(0.0, 0.66, 0.37)], 7, |_| 0.042, i));
    p.keep(|p| p.rod(vec3(0.0, 1.28, 0.0), vec3(0.0, 1.46, 0.0), 0.018, 0.018, 5, Ink::metal(c::GALV_LT)));
    p.keep(|p| p.tube(&[vec3(0.0, 1.44, 0.04), vec3(0.0, 1.5, -0.1), vec3(0.0, 1.38, -0.28), vec3(0.0, 1.0, -0.4)], 6, |t| 0.028 - 0.006 * t, i.tone(0.8)));
    p.ball(vec3(0.0, 0.98, -0.4), Vec3::splat(0.04), 5, 8, wood(0xE8703F));
    // A bucket under the spout.
    p.lathe_at(vec3(0.0, 0.1, 0.36) - Vec3::Z * 0.12, &[(0.1, 0.0), (0.14, 0.26), (0.125, 0.26)], 10, wood(0xC9A877));
    p.keep(|p| p.drum(vec3(0.0, 0.3, 0.24), 0.125, 0.035, 10, Ink::sheen(0x5FA3B4)));
    p.near(|p| for y in [0.15, 0.31] { p.hoop_of(vec3(0.0, y, 0.24), 0.1 + (y - 0.1) * 0.16, 0.008, 0.016, 12, 4, Ink::metal(c::GALV_DK)); });
}
fn crane(p: &mut P) {
    let t = wood(0xB08656);
    let iron = Ink::metal(0x565F66);
    let z = -0.35;
    p.block(vec3(0.0, 0.08, z), vec3(1.1, 0.16, 0.6), 0.02, t.tone(0.7)); p.block(vec3(0.0, 0.08, 0.1), vec3(0.22, 0.16, 1.3), 0.02, t.tone(0.76));
    p.span(vec3(-0.12, 0.1, z - 0.12), vec3(0.12, 3.5, z + 0.12), 0.03, t);
    for a in [0.0, 90.0, -90.0] { p.at(put(vec3(0.0, 0.0, z)) * spin(a), |p| p.beam(vec3(0.0, 0.12, 0.48), vec3(0.0, 1.0, 0.08), 0.1, 0.1, 0.014, t.tone(0.86))); }
    // The jib, its brace, the fall and a hook with a bale on it.
    p.keep(|p| { p.beam(vec3(0.0, 2.6, z), vec3(0.0, 3.72, 1.0), 0.13, 0.16, 0.022, t.tone(1.08)); p.beam(vec3(0.0, 1.7, z + 0.05), vec3(0.0, 3.1, 0.42), 0.09, 0.1, 0.014, t.tone(0.9)); });
    p.keep(|p| if p.lod < 2 { p.rod(vec3(0.0, 3.5, z), vec3(0.0, 3.76, 0.98), 0.014, 0.014, 4, wood(c::ROPE)) });
    for y in [2.56, 3.42] { p.block(vec3(0.0, y, z), vec3(0.29, 0.1, 0.29), 0.012, iron); }
    p.at(put(vec3(-0.05, 3.68, 1.0)) * Mat4::from_rotation_z(-PI / 2.0), |p| p.drum(Vec3::ZERO, 0.11, 0.1, 10, iron));
    p.keep(|p| if p.lod < 2 { p.rod(vec3(0.0, 1.55, 1.08), vec3(0.0, 3.68, 1.08), 0.014, 0.014, 4, wood(c::ROPE)) });
    p.lump(vec3(0.0, 1.2, 1.08), vec3(0.3, 0.3, 0.26), 4, 8, 0.1, 3, wood(0xE0CFA4));
    p.near(|p| { for a in [0.0, 90.0] { p.at(put(vec3(0.0, 1.2, 1.08)) * spin(a) * Mat4::from_rotation_x(PI / 2.0), |p| p.hoop(Vec3::ZERO, 0.285, 0.014, 14, wood(c::ROPE))); } });
    // The windlass on its back.
    p.rod(vec3(-0.32, 1.25, z - 0.2), vec3(0.32, 1.25, z - 0.2), 0.025, 0.025, 6, iron); p.rod(vec3(-0.17, 1.25, z - 0.2), vec3(0.17, 1.25, z - 0.2), 0.1, 0.1, 10, wood(c::ROPE));
    p.keep(|p| if p.lod < 2 { p.beam(vec3(0.32, 1.25, z - 0.2), vec3(0.32, 1.52, z - 0.32), 0.03, 0.04, 0.0, iron); p.rod(vec3(0.32, 1.52, z - 0.32), vec3(0.48, 1.52, z - 0.32), 0.022, 0.022, 6, wood(0xE8703F)); });
}
/// A lighthouse: banded stone, with its keeper's door; on the warm waters, boarded on a frame of timber.
fn tower(p: &mut P, k: &Look, s: VillageStyle) {
    let white = wood(0xF6F2E8);
    let red = wood(match s { VillageStyle::Harbour => 0xC8402F, VillageStyle::Ice => 0xD9642E, _ => 0x3F8C94 });
    let dark = Ink::metal(0x4A5157);
    let (y1, r0, r1) = (13.4, 2.1, 1.28);
    let at = |t: f32| r0 + (r1 - r0) * (1.0 - (1.0 - t).powf(1.5));
    p.lathe(&[(2.5, 0.0), (2.5, 0.3), (2.3, 0.42), (2.22, 0.5)], 16, wood(0xA7A49C));
    let (rows, sides) = (10, 18);
    for j in 0..rows { let (a, b) = (j as f32 / rows as f32, (j + 1) as f32 / rows as f32); let i = if j % 4 >= 2 { red } else { white }; let y = |t: f32| 0.45 + (y1 - 0.45) * t; p.lathe(&[(at(a), y(a)), (at(b), y(b))], sides, i.tone(if j % 2 == 0 { 1.0 } else { 0.96 })); }
    p.near(|p| for j in 1..20 { let t = j as f32 / 20.0; p.hoop_of(vec3(0.0, 0.45 + (y1 - 0.45) * t, 0.0), at(t) + 0.002, 0.012, 0.022, sides, 4, (if (t * 10.0) as usize % 4 >= 2 { red } else { white }).tone(0.72)); });
    // The door, up three steps, and windows climbing round.
    p.at(put(vec3(0.0, 0.45, 0.0)), |p| { let z = at(0.05) - 0.06; p.span(vec3(-0.5, 0.0, z - 0.2), vec3(0.5, 2.1, z + 0.12), 0.03, wood(0xCFCABE)); p.span(vec3(-0.38, 0.02, z), vec3(0.38, 1.94, z + 0.17), 0.016, wood(k.door)); p.near(|p| { for x in [-0.19, 0.0, 0.19] { p.span(vec3(x - 0.006, 0.05, z + 0.16), vec3(x + 0.006, 1.9, z + 0.178), 0.0, wood(k.door).tone(0.6)); } p.ball(vec3(0.28, 0.95, z + 0.2), Vec3::splat(0.045), 5, 8, Ink::metal(c::BRASS)); }); });
    for j in 0..3 { p.span(vec3(-0.6, 0.0, 2.0), vec3(0.6, 0.45 - 0.15 * j as f32, 2.1 + 0.13 * (j + 1) as f32), 0.02, wood(0xBDB9AE).tone(1.0 - 0.06 * j as f32)); }
    for (j, (a, t)) in [(70.0, 0.28), (200.0, 0.45), (330.0, 0.6), (95.0, 0.76)].iter().enumerate() { let y = 0.45 + (y1 - 0.45) * t; p.at(spin(*a), |p| { let z = at(*t); p.keep(|p| p.span(vec3(-0.2, y - 0.35, z - 0.15), vec3(0.2, y + 0.35, z + 0.07), 0.0, lamp(c::PANE))); p.both(|p, s| p.span(vec3(s * 0.2, y - 0.4, z - 0.15), vec3(s * 0.29, y + 0.42, z + 0.1), 0.014, wood(0xCFCABE))); for q in [-0.42, 0.36] { p.span(vec3(-0.33, y + q, z - 0.15), vec3(0.33, y + q + 0.09, z + 0.14), 0.014, wood(0xCFCABE).tone(0.95 + 0.02 * j as f32)); } }); }
    // Gallery, rail, lantern room, dome.
    p.lathe(&[(1.28, y1 - 0.3), (1.82, y1), (1.86, y1 + 0.16), (1.2, y1 + 0.18)], 16, dark.tone(1.2));
    let n = if p.lod == 0 { 16 } else { 8 };
    p.keep(|p| if p.lod < 2 { for j in 0..n { let d = around(j, n, 1.74); p.rod(d + Vec3::Y * (y1 + 0.14), d + Vec3::Y * (y1 + 1.12), 0.022, 0.022, 5, white); } for y in [0.6, 1.1] { p.hoop_of(vec3(0.0, y1 + y, 0.0), 1.74, 0.026, 0.026, 20, 4, white); } });
    p.drum(vec3(0.0, y1 + 0.16, 0.0), 1.02, 0.5, 12, red);
    p.keep(|p| p.drum(vec3(0.0, y1 + 0.66, 0.0), 0.94, 1.5, 12, glass(0xD8F0F0)));
    p.keep(|p| for j in 0..12 { let d = around(j, 12, 0.95); p.rod(d + Vec3::Y * (y1 + 0.64), d + Vec3::Y * (y1 + 2.18), 0.03, 0.03, 4, dark); });
    p.hoop_of(vec3(0.0, y1 + 1.4, 0.0), 0.95, 0.025, 0.025, 12, 4, dark);
    p.keep(|p| { p.drum(vec3(0.0, y1 + 0.66, 0.0), 0.3, 0.3, 10, Ink::metal(c::BRASS)); p.ball(vec3(0.0, y1 + 1.36, 0.0), vec3(0.34, 0.46, 0.34), 7, 12, lamp(0xFFE7A8)); });
    p.lathe_at(Vec3::Y * (y1 + 2.14), &[(1.16, 0.0), (1.18, 0.1), (0.9, 0.42), (0.5, 0.72), (0.12, 0.92), (0.12, 1.05)], 14, red);
    p.ball(vec3(0.0, y1 + 3.28, 0.0), Vec3::splat(0.17), 6, 10, Ink::metal(c::BRASS));
    p.keep(|p| p.rod(vec3(0.0, y1 + 3.4, 0.0), vec3(0.0, y1 + 4.1, 0.0), 0.02, 0.01, 4, dark));
    if k.snow { p.lathe_at(Vec3::Y * (y1 + 2.5), &[(0.96, 0.02), (0.92, 0.1), (0.52, 0.44), (0.16, 0.62)], 14, wood(0xF7FAFC)); snow(p, vec3(-1.6, 0.35, 1.5), vec3(0.8, 0.2, 0.6), 3); }
}
fn bell(p: &mut P) {
    let t = wood(0xA97A4C);
    p.both(|p, s| { p.span(vec3(s * 0.34, 0.0, -0.06), vec3(s * 0.46, 1.95, 0.06), 0.02, t); for z in [-1.0, 1.0] { p.beam(vec3(s * 0.4, 0.04, z * 0.34), vec3(s * 0.4, 0.62, z * 0.04), 0.08, 0.08, 0.0, t.tone(0.82)); } p.block(vec3(s * 0.4, 0.04, 0.0), vec3(0.14, 0.08, 0.76), 0.014, t.tone(0.76)); });
    p.span(vec3(-0.5, 1.86, -0.07), vec3(0.5, 2.0, 0.07), 0.02, t.tone(1.05));
    for s in [1.0, -1.0] { p.prism(&[vec2(0.0, 2.2), vec2(s * 0.3, 1.98), vec2(s * 0.3, 2.02), vec2(0.0, 2.27)], -0.56, 0.56, wood(0xC26A48).tone(if s > 0.0 { 1.0 } else { 0.9 })); }
    let b = Ink::metal(0xD8A53E);
    p.drum(vec3(0.0, 1.76, 0.0), 0.05, 0.12, 8, Ink::metal(c::DARK));
    p.lathe_at(vec3(0.0, 1.34, 0.0), &[(0.0, 0.1), (0.2, 0.02), (0.235, 0.0), (0.24, 0.04), (0.18, 0.12), (0.145, 0.3), (0.1, 0.4), (0.04, 0.43)], 14, b);
    p.near(|p| for y in [0.16, 0.34] { p.hoop_of(vec3(0.0, 1.34 + y, 0.0), 0.175 - (y - 0.16) * 0.28, 0.008, 0.01, 14, 4, b.tone(0.8)); });
    p.ball(vec3(0.0, 1.33, 0.0), Vec3::splat(0.05), 5, 8, Ink::metal(c::DARK));
    p.keep(|p| if p.lod < 2 { p.rod(vec3(0.0, 1.3, 0.0), vec3(0.06, 0.86, 0.06), 0.014, 0.014, 5, wood(c::ROPE)) });
    p.ball(vec3(0.06, 0.84, 0.06), vec3(0.035, 0.05, 0.035), 4, 7, wood(c::ROPE));
}
/// A weather station's mast: lattice, a wind vane, cups, a screen of louvres.
fn mast(p: &mut P) {
    let (red, white) = (wood(0xD0503E), wood(0xF4F0E6));
    let steel = Ink::metal(c::GALV_LT);
    let top = 9.2;
    p.block(vec3(0.0, 0.08, 0.0), vec3(0.96, 0.16, 0.96), 0.03, wood(c::CONCRETE));
    let n = 12;
    let at = |k: usize, j: usize| { let t = j as f32 / n as f32; around(k, 3, 0.36 * (1.0 - 0.68 * t)) + Vec3::Y * (0.14 + (top - 0.14) * t) };
    let legs = if p.lod == 0 { 4 } else { 2 };
    for k in 0..3 { for s in 0..legs { p.keep(|p| p.beam(at(k, n * s / legs), at(k, n * (s + 1) / legs), 0.06, 0.06, 0.0, if s % 2 == 0 { red } else { white })); } }
    if p.lod < 2 { for j in 0..n { if p.lod == 1 && j % 2 == 1 { continue; } for k in 0..3 { let i = if j * 4 / n % 2 == 0 { red } else { white }; p.keep(|p| { p.beam(at(k, j), at((k + 1) % 3, j + 1), 0.03, 0.03, 0.0, i.tone(0.9)); if p.lod == 0 { p.beam(at(k, j + 1), at((k + 1) % 3, j + 1), 0.03, 0.03, 0.0, i.tone(0.8)); } }); } } }
    p.keep(|p| { p.rod(vec3(0.0, top, 0.0), vec3(0.0, top + 0.75, 0.0), 0.03, 0.02, 6, steel); p.rod(vec3(-0.46, top + 0.1, 0.0), vec3(0.46, top + 0.1, 0.0), 0.02, 0.02, 5, steel); });
    p.at(put(vec3(-0.44, top + 0.1, 0.0)), |p| { p.keep(|p| p.rod(Vec3::ZERO, vec3(0.0, 0.26, 0.0), 0.014, 0.014, 5, steel)); for k in 0..3 { let d = around(k, 3, 0.14); p.keep(|p| if p.lod < 2 { p.rod(vec3(0.0, 0.26, 0.0), d + Vec3::Y * 0.26, 0.008, 0.008, 4, steel) }); p.ball(d + Vec3::Y * 0.26, Vec3::splat(0.05), 4, 7, red); } });
    p.at(put(vec3(0.44, top + 0.1, 0.0)), |p| { p.keep(|p| { p.rod(Vec3::ZERO, vec3(0.0, 0.26, 0.0), 0.014, 0.014, 5, steel); p.rod(vec3(0.0, 0.26, -0.2), vec3(0.0, 0.26, 0.24), 0.012, 0.012, 4, steel); }); p.prism(&[vec2(-0.12, 0.26), vec2(-0.26, 0.38), vec2(-0.26, 0.14)], -0.008, 0.008, red); });
    p.ball(vec3(0.0, top + 0.78, 0.0), Vec3::splat(0.07), 5, 8, lamp(0xFF6A50));
    // The screen, and the set's box.
    p.at(put(vec3(0.0, 1.3, 0.36)), |p| { for k in 0..if p.lod == 0 { 6 } else { 1 } { if p.lod > 0 { p.block(vec3(0.0, 0.2, 0.0), vec3(0.36, 0.44, 0.26), 0.0, white); } else { p.block(vec3(0.0, 0.02 + k as f32 * 0.07, 0.0), vec3(0.38, 0.035, 0.28), 0.0, white.tone(grain(k, 0.92, 1.0))); } } p.near(|p| p.block(vec3(0.0, 0.2, 0.0), vec3(0.32, 0.4, 0.22), 0.0, white.tone(0.6))); p.block(vec3(0.0, 0.46, 0.0), vec3(0.44, 0.05, 0.34), 0.014, white); });
    p.span(vec3(-0.24, 0.16, 0.22), vec3(0.24, 0.78, 0.46), 0.02, wood(0x5F8890));
}
fn canoe(p: &mut P, k: &Look) {
    // Along z, bow to +z; y = 0 is the water.
    let (l, w) = (2.3, 0.43);
    let t = wood(if k.snow { 0xB9825C } else { 0xC98A4E });
    let n = if p.lod == 0 { 8 } else if p.lod == 1 { 4 } else { 2 };
    let half = |u: f32| w * (1.0 - u.abs().powf(2.4)).max(0.0) + 0.02;
    let sheer = |u: f32| 0.3 + 0.26 * u.powi(4);
    let keel = |u: f32| -0.14 + 0.3 * u.abs().powi(6);
    let rib = |u: f32, g: f32| { let (h, s, b) = ((half(u) - g).max(0.006), sheer(u), keel(u) + g); let at = |x: f32, y: f32| vec3(h * x, b + (s - b) * y, u * (l - g)); [at(-1.0, 1.0), at(-0.94, 0.45), at(-0.55, 0.08), at(0.0, 0.0), at(0.55, 0.08), at(0.94, 0.45), at(1.0, 1.0)] };
    // The hull and its hollow are one closed skin: out, over the gunwale, and in.
    let rows: Vec<Vec<Vec3>> = (0..=n).map(|j| { let u = -1.0 + 2.0 * j as f32 / n as f32; let mut r = rib(u, 0.0).to_vec(); r.extend(rib(u, 0.035).iter().rev()); r }).collect();
    if p.lod > 1 { return p.lump(vec3(0.0, 0.12, 0.0), vec3(w, 0.24, l), 3, 8, 0.0, 1, t); }
    let o = skin(&rows, |r, q| { let u = -1.0 + 2.0 * (r as f32 + 0.5) / n as f32; if q == 6 || q == 13 { t.tone(1.25) } else if q > 6 { t.tone(0.72) } else if u > 0.84 { wood(k.cloth[0]) } else { t.tone(grain(r + q * 2, 0.9, 1.02)) } });
    p.keep(|p| p.join(&o));
    for z in [-0.95, 0.1, 1.0] { p.keep(|p| p.block(vec3(0.0, 0.2, z), vec3((half(z / l) - 0.02) * 2.0, 0.035, 0.2), 0.0, t.tone(1.15))); }
    p.keep(|p| if p.lod < 2 { p.rod(vec3(0.1, 0.3, -1.3), vec3(-0.12, 0.28, 0.5), 0.018, 0.018, 5, wood(0xE0C794)); p.at(put(vec3(-0.16, 0.28, 0.72)) * spin(-7.0), |p| p.block(Vec3::ZERO, vec3(0.15, 0.022, 0.46), 0.008, wood(0xE0C794))); });
    p.near(|p| { for j in 0..3 { p.hoop(vec3(0.0, -0.02 + 0.03 * j as f32, 1.45), 0.13 - 0.012 * j as f32, 0.018, 10, wood(c::ROPE)); } p.lathe_at(vec3(0.02, -0.06, -0.45), &[(0.13, 0.0), (0.17, 0.18), (0.15, 0.18)], 9, wood(0xC79A5E)); });
}
/// Closed skin over rings that are not convex, its ends drawn to a line: wound by the rings' own order.
fn skin(rows: &[Vec<Vec3>], ink: impl Fn(usize, usize) -> Ink) -> fas_draw::MeshData {
    let mut b = crate::shapes::Build::new();
    let n = rows.first().map_or(0, Vec::len);
    for r in 0..rows.len().saturating_sub(1) { for q in 0..n { let e = (q + 1) % n; let i = ink(r, q); b.put_tri(rows[r][q], rows[r][e], rows[r + 1][e], i); b.put_tri(rows[r][q], rows[r + 1][e], rows[r + 1][q], i); } }
    for (r, flip) in [(0, false), (rows.len() - 1, true)] { let row = &rows[r]; let i = ink(r.min(rows.len() - 2), 0); for q in 0..n / 2 - 1 { let f = [row[q], row[q + 1], row[n - 2 - q], row[n - 1 - q]]; for t in [[f[0], f[2], f[1]], [f[0], f[3], f[2]]] { if flip { b.put_tri(t[0], t[2], t[1], i); } else { b.put_tri(t[0], t[1], t[2], i); } } } }
    b.mesh()
}
fn buoy(p: &mut P) {
    let o = Ink::sheen(0xF07A35);
    p.lathe(&[(0.1, -0.4), (0.3, -0.28), (0.44, -0.05), (0.45, 0.1), (0.36, 0.24), (0.2, 0.3)], 14, o);
    p.hoop_of(vec3(0.0, 0.03, 0.0), 0.445, 0.025, 0.06, 16, 6, wood(0xF6F2E8));
    p.keep(|p| for k in 0..3 { let d = around(k, 3, 1.0); p.rod(d * 0.2 + Vec3::Y * 0.26, d * 0.07 + Vec3::Y * 1.12, 0.024, 0.02, 5, Ink::metal(c::GALV_LT)); });
    p.hoop(vec3(0.0, 0.72, 0.0), 0.135, 0.014, 10, Ink::metal(c::GALV_LT));
    p.drum(vec3(0.0, 1.08, 0.0), 0.11, 0.05, 10, Ink::metal(c::GALV_DK));
    p.keep(|p| p.lathe_at(vec3(0.0, 1.13, 0.0), &[(0.07, 0.0), (0.085, 0.1), (0.05, 0.19)], 8, lamp(0xFFD070)));
    p.drum(vec3(0.0, 1.31, 0.0), 0.07, 0.035, 8, Ink::metal(c::GALV_DK));
    p.keep(|p| p.rod(vec3(0.0, 1.34, 0.0), vec3(0.0, 1.6, 0.0), 0.012, 0.008, 4, Ink::metal(c::GALV_DK)));
    p.at(put(vec3(0.0, 0.5, 0.13)) * Mat4::from_rotation_x(-0.15), |p| p.block(Vec3::ZERO, vec3(0.2, 0.2, 0.014), 0.0, wood(0xF6F2E8)));
    p.near(|p| { p.at(put(vec3(0.0, 0.5, 0.139)) * Mat4::from_rotation_x(-0.15), |p| { p.block(vec3(0.0, 0.0, 0.0), vec3(0.04, 0.13, 0.006), 0.0, wood(0x33373D)); }); p.hoop(vec3(0.3, 0.27, 0.0), 0.05, 0.012, 8, Ink::metal(c::GALV_DK)); });
}
