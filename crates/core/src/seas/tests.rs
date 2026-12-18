use super::{layout::*, *};
use glam::vec3;
use std::collections::HashSet;

const STARTS: [SeaId; 9] = [SeaId::Isles, SeaId::Blue, SeaId::Volcano, SeaId::Mangrove, SeaId::Lake, SeaId::Kelp, SeaId::HighSeas, SeaId::Karst, SeaId::Ice];

/// Whether two middles' waters meet: no third is nearer the point half way between them.
fn meet(a: &Atlas, i: usize, j: usize) -> bool {
    let (p, q) = (a.seas[i].1, a.seas[j].1);
    let mid = (p + q) * 0.5;
    let r = p.distance(mid) - 150.0;
    a.seas.iter().enumerate().all(|(k, s)| k == i || k == j || s.1.distance(mid) > r)
}
#[test]
fn the_seas_are_laid_out_by_the_rules() {
    let mut kinds = HashSet::new();
    for home in STARTS {
        let (mut near, mut far) = (0.0, 0.0);
        for seed in 0..60u64 {
            let a = Atlas::new(seed.wrapping_mul(0x9E37_79B9_97F4_A7C1), home);
            let told = format!("seed {seed} home {home:?}: {:?}", a.seas);
            assert_eq!(a.seas.iter().map(|s| s.0).collect::<HashSet<_>>().len(), SeaId::COUNT, "{told}");
            assert_eq!((a.seas.len(), a.seas[0]), (SeaId::COUNT, (home, Vec2::ZERO)), "{told}");
            let ice = a.middle(SeaId::Ice).unwrap();
            for (i, &(s, p)) in a.seas.iter().enumerate() {
                assert!(p.length() < 4.0 * SEA_APART + 200.0, "{told}");
                if spec::mythical(s) {
                    assert!(p.length() > SEA_APART * 1.6, "{s:?} by home, {told}");
                    far += p.length() / 6.0;
                } else {
                    near += p.length() / 9.0;
                    assert!(p.y > ice.y - 200.0, "{s:?} north of the ice, {told}");
                }
                let next = a.seas.iter().enumerate().filter(|o| o.0 != i).map(|o| o.1.1.distance(p)).fold(f32::MAX, f32::min);
                assert!(next > 2.0 * LAND_REACH + BORDER && next < SEA_APART * 1.1, "{s:?} {next}, {told}");
                for (j, &(o, _)) in a.seas.iter().enumerate().skip(i + 1) { assert!((warmth(s) - warmth(o)).abs() <= 1 || !meet(&a, i, j), "{s:?} against {o:?}, {told}"); }
            }
            for (m, by) in ANCHOR { assert!(a.middle(m).unwrap().distance(a.middle(by).unwrap()) < SEA_APART * if by == home { 2.1 } else { 1.1 }, "{m:?} {told}"); }
            assert_eq!(a.seas, Atlas::new(a.seed, home).seas);
            kinds.insert(format!("{:?}", a.seas.iter().map(|s| (s.0, (s.1 / 1500.0).round().as_ivec2())).collect::<Vec<_>>()));
        }
        assert!(far > near * 1.2, "{home:?}: mythical {far} against {near}");
    }
    assert!(kinds.len() > 500, "only {} maps of 540", kinds.len());
}
#[test]
fn a_mythical_home_and_strange_seeds_still_make_a_world() {
    for &home in SeaId::ALL {
        for seed in [0, u64::MAX] {
            let a = Atlas::new(seed, home);
            assert_eq!((a.seas.len(), a.at(0.0, 0.0), a.at(f32::NAN, f32::INFINITY)), (15, home, home));
            assert!(a.climate(f32::NAN, 0.0, f32::NAN).calm.is_finite());
        }
    }
}
fn numbers(c: &Climate) -> [f32; 25] {
    let mut n = [0.0; 25];
    for (k, v) in [c.zenith, c.horizon, c.sun, c.deep, c.night_deep].iter().enumerate() { n[k * 3..k * 3 + 3].copy_from_slice(&v.to_array()); }
    n[15..].copy_from_slice(&[c.calm, c.fish, c.mine, c.crops, c.storms, c.light, c.mist, c.murk, c.glow, c.cold]);
    n
}
#[test]
fn climate_changes_over_water_and_never_at_a_line() {
    for seed in 0..6u64 {
        let a = Atlas::new(seed, STARTS[seed as usize]);
        for line in 0..60 {
            let (along, at) = (line % 2 == 0, (line - 30) as f32 * 390.0);
            let mut last: Option<[f32; 25]> = None;
            for n in -2400..2400 {
                let p = n as f32 * 5.0;
                let (x, z) = if along { (p, at) } else { (at, p) };
                let now = numbers(&a.climate(x, z, 1.0));
                if let Some(was) = last {
                    for k in 0..25 {
                        // The glowing sea's night tint is many times any other number.
                        let most = if (12..15).contains(&k) { 0.2 } else { 0.06 };
                        assert!((now[k] - was[k]).abs() < most, "number {k} jumps {} to {} at {x} {z}", was[k], now[k]);
                    }
                }
                last = Some(now);
            }
        }
        for &(id, m) in &a.seas {
            assert_eq!(a.at(m.x, m.y), id);
            let (here, own) = (numbers(&a.climate(m.x, m.y, 1.0)), numbers(spec::climate(id)));
            for k in 0..25 { assert!((here[k] - own[k]).abs() < 1e-3 || (id == SeaId::Maelstrom && k == 15), "{id:?} {k}"); }
        }
    }
}
#[test]
fn what_each_sea_holds() {
    let a = Atlas::new(5, SeaId::Isles);
    let off = |id: SeaId, d: f32| { let m = a.middle(id).unwrap(); (m.x + d, m.y) };
    let (x, z) = off(SeaId::Maelstrom, 0.0);
    assert_eq!(a.held_weather(x, z), Some(Kind::Clear));
    assert!(a.climate(x, z, 0.0).calm < 0.2 && a.current(x, z) == Vec2::ZERO);
    let (x, z) = off(SeaId::Maelstrom, 750.0);
    assert_eq!(a.held_weather(x, z), Some(Kind::Storm));
    let c = a.current(x, z);
    assert!(c.length() > 4.0 && c.length() < 5.0 && c.x < 0.0, "turns and draws in: {c}");
    let (x, z) = off(SeaId::Graveyard, 100.0);
    assert!(a.weed(x, z) < 0.5 && a.held_weather(x, z) == Some(Kind::Clear));
    assert_eq!((a.weed(0.0, 0.0), a.current(0.0, 0.0), a.held_weather(0.0, 0.0)), (1.0, Vec2::ZERO, None));
    for id in [SeaId::Maelstrom, SeaId::Graveyard] { assert!((0..360).all(|k| { let p = a.middle(id).unwrap() + Vec2::from_angle(k as f32 / 57.3) * 2500.0; a.at(p.x, p.y) != id || a.held_weather(p.x, p.y).is_none() })); }
    // The current and the weed come on over water too.
    for id in [SeaId::Maelstrom, SeaId::Graveyard] {
        let m = a.middle(id).unwrap();
        for k in 0..24 {
            let way = ahead(k as f32 * 0.2618);
            let (mut was, mut weed) = (Vec2::ZERO, a.weed(m.x, m.y));
            for n in 0..600 {
                let p = m + vec2(way.x, way.z) * n as f32 * 5.0;
                let (now, w) = (a.current(p.x, p.y), a.weed(p.x, p.y));
                assert!(now.distance(was) < 0.2 && (w - weed).abs() < 0.02, "{was} to {now}, {weed} to {w}");
                (was, weed) = (now, w);
            }
        }
    }
}
#[test]
fn mythical_seas_show_themselves_only_in_their_hour() {
    let a = Atlas::new(9, SeaId::Isles);
    let come = |id: SeaId, d: f32, night: f32, moon: bool| { let m = a.middle(id).unwrap(); a.entered(m.x + d, m.y, &[SeaId::Isles], night, moon) };
    assert_eq!((come(SeaId::Glow, 0.0, 0.0, true), come(SeaId::Glow, 0.0, 1.0, false)), (None, Some(SeaId::Glow)));
    assert_eq!((come(SeaId::Cathedral, 0.0, 1.0, false), come(SeaId::Cathedral, 0.0, 0.0, true), come(SeaId::Cathedral, 0.0, 1.0, true)), (None, None, Some(SeaId::Cathedral)));
    assert_eq!((come(SeaId::Maelstrom, 700.0, 0.0, false), come(SeaId::Maelstrom, 100.0, 0.0, false)), (None, Some(SeaId::Maelstrom)));
    assert_eq!((come(SeaId::Graveyard, 1100.0, 0.0, false), come(SeaId::Graveyard, 500.0, 0.0, false)), (None, Some(SeaId::Graveyard)));
    assert_eq!((come(SeaId::Blue, 0.0, 0.0, false), come(SeaId::Isles, 0.0, 0.0, false)), (Some(SeaId::Blue), None));
    // On the border itself, not yet.
    let half = a.seas[1].1 * 0.5;
    assert_eq!(a.entered(half.x, half.y, &[], 0.0, false), None);
}
#[test]
fn light_turns_without_a_jump() {
    const N: usize = 20_000;
    for &id in SeaId::ALL {
        for cloud in [0.0, 0.5, 1.0] {
            let c = spec::climate(id);
            let mut was = light_at(1.0 - 1.0 / N as f32, c, cloud);
            for n in 0..=N {
                let at = n as f32 / N as f32;
                let now = light_at(at, c, cloud);
                for (a, b, most) in [(was.zenith, now.zenith, 0.002), (was.horizon, now.horizon, 0.006), (was.sun, now.sun, 0.06), (was.deep, now.deep, 0.002)] {
                    assert!((a - b).abs().max_element() < most, "{id:?} {at} {a} to {b}");
                    assert!(b.is_finite() && b.min_element() >= 0.0, "{id:?} {at} {b}");
                }
                assert!((now.sun_dir.length() - 1.0).abs() < 1e-4);
                // Out of sight and unlit it swings round quickly; in sight, slowly.
                let turned = was.sun_dir.distance(now.sun_dir);
                assert!(turned < if was.sun_dir.y > 0.0 && now.sun_dir.y > 0.0 { 0.0012 } else { 0.009 }, "{id:?} {at} turns {turned}");
                if now.sun_dir.y <= 0.0 { assert_eq!(now.sun, Vec3::ZERO); }
                assert!((was.night - now.night).abs() < 0.002);
                was = now;
            }
        }
    }
}
#[test]
fn the_day_looks_as_it_should() {
    let c = Climate::default();
    let (noon, dusk, blue, night) = (light_at(0.33, &c, 0.0), light_at(0.645, &c, 0.0), light_at(0.69, &c, 0.0), light_at(0.82, &c, 0.0));
    assert!(noon.sun_dir.y > 0.7 && noon.sun_dir.z > 0.0 && noon.zenith.z > noon.zenith.x * 4.0);
    assert!(dusk.sun.x > dusk.sun.z * 3.0 && dusk.horizon.x > dusk.horizon.z * 2.0 && dusk.sun_dir.y < 0.15 && dusk.sun_dir.x < -0.9, "gold in the west");
    assert_eq!(blue.sun, Vec3::ZERO);
    assert!(night.sun.z > night.sun.x && night.sun.z > 0.4 && night.sun_dir.y > 0.5 && night.night == 1.0);
    let storm = light_at(0.33, &c, 1.0);
    assert!(storm.sun.max_element() < 0.6 && storm.zenith.max_element() - storm.zenith.min_element() < 0.15 && storm.horizon.x < noon.horizon.x);
    let glow = light_at(0.82, &super::spec(SeaId::Glow).climate, 0.0);
    assert!(glow.deep.y > 8.0 * night.deep.y);
    assert!(light_at(f32::NAN, &c, f32::NAN).sun.is_finite());
}
#[test]
fn every_sea_has_its_words() {
    for &id in SeaId::ALL {
        let s = super::spec(id);
        assert_eq!((s.id, s.start), (id, !s.mythical));
        assert_eq!(s.found.is_empty(), !s.mythical, "{id:?}");
        assert_eq!(s.needs.is_empty(), matches!(id, SeaId::Isles | SeaId::Lake), "{id:?}");
        for w in [s.label, s.land, s.yields, s.hazards, s.landmark] { assert!(!w.is_empty() && !w.contains(['\u{2014}', '!'])); }
    }
}
/// Pictures to look at: `cargo test -p fas_core pictures -- --ignored`, then shots/seas/*.ppm.
#[test]
#[ignore]
fn pictures() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shots/seas");
    std::fs::create_dir_all(dir).unwrap();
    let encode = |v: f32| ((if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0) as u8;
    let shown = |c: Vec3| (c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14)).clamp(Vec3::ZERO, Vec3::ONE).to_array().map(encode);
    let write = |name: &str, w: usize, h: usize, f: &dyn Fn(usize, usize) -> Vec3| {
        let mut b = format!("P6 {w} {h} 255\n").into_bytes();
        for y in 0..h { for x in 0..w { b.extend(shown(f(x, y))); } }
        std::fs::write(format!("{dir}/{name}.ppm"), b).unwrap();
    };
    // A row to a sea, dawn to dawn: the sky, the sun's light on white, the sea.
    for (name, cloud) in [("day-clear", 0.0), ("day-windy", 0.35), ("day-storm", 1.0)] {
        write(name, 1400, 15 * 70, &|x, y| {
            let l = light_at(x as f32 / 1400.0, spec::climate(SeaId::ALL[y / 70]), cloud);
            match y % 70 {
                r @ 0..44 => l.zenith.lerp(l.horizon, (r as f32 / 44.0).powi(2)),
                44..54 => (l.sun * l.sun_dir.y.max(0.0) + l.zenith * 0.5 + l.horizon * 0.3) * 0.5,
                54..68 => l.deep * 2.0 + l.horizon * 0.08,
                _ => Vec3::ZERO,
            }
        });
    }
    // The horizon all round at moments of the day, with the sun in it: east in the middle of the left half, west of the right.
    let times = [0.0, 0.04, 0.3, 0.6, 0.64, 0.66, 0.675, 0.69, 0.71, 0.8, 0.93, 0.95, 0.965, 0.98];
    write("moments", 1200, times.len() * 80, &|x, y| {
        let l = light_at(times[y / 80], spec::climate(SeaId::Isles), 0.0);
        let d = look(x as f32 / 1200.0 * TAU - PI * 0.5, (60.0 - (y % 80) as f32) / 80.0);
        if d.y < 0.0 { return l.deep * 2.0 + l.horizon * 0.15; }
        let mu = d.dot(l.sun_dir).max(0.0);
        l.horizon.lerp(l.zenith, d.y.powf(0.55)) + l.sun * (mu.powi(6) * 0.08 + mu.powi(60) * 0.25 + if mu > 0.9992 { 4.0 } else { 0.0 })
    });
    // Nine homes' maps: the water's colour, middles marked blue, green, yellow, red by warmth (mythical ones dark, home white), north up.
    let maps = STARTS.map(|h| Atlas::new(7, h));
    write("maps", 1200, 1200, &|x, y| {
        let a = &maps[y / 400 * 3 + x / 400];
        let (px, pz) = ((x % 400) as f32 * 60.0 - 12000.0, (y % 400) as f32 * 60.0 - 12000.0);
        let (id, _, far, _) = a.nearest(px, pz);
        if far < 400.0 {
            let t = [vec3(0.1, 0.5, 2.0), vec3(0.1, 1.2, 0.5), vec3(1.5, 1.0, 0.1), vec3(2.0, 0.1, 0.05)][warmth(id) as usize];
            return if id == a.home && far < 200.0 { Vec3::ONE * 3.0 } else if spec::mythical(id) { t * 0.15 } else { t };
        }
        let c = a.climate(px, pz, 0.0);
        c.deep * vec3(0.06, 0.1, 0.16) + Vec3::splat(c.cold * 0.15)
    });
}
