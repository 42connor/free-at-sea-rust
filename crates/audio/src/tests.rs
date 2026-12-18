use super::*;
use std::{alloc::*, cell::Cell};
/// Counts what this thread asks of the heap, so that `render` can be held to its word.
struct Counted;
thread_local! { static ASKED: Cell<u64> = const { Cell::new(0) }; }
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { let _ = ASKED.try_with(|a| a.set(a.get() + 1)); unsafe { System.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { System.dealloc(p, l) } }
}
#[global_allocator]
static HEAP: Counted = Counted;

const RATE: f32 = 48000.0;
fn hear(s: &mut Synth, secs: f32) -> [Vec<f32>; 2] {
    let n = (secs * RATE) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    for (a, b) in l.chunks_mut(128).zip(r.chunks_mut(128)) { s.render(a, b); }
    [l, r]
}
fn peak(w: &[Vec<f32>; 2]) -> f32 { w.iter().flatten().fold(0.0, |m, x| m.max(x.abs())) }
fn rms(x: &[f32]) -> f32 { (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt() }
fn all() -> impl Iterator<Item = Cue> { (0..=cues::CUES.len() as u8).map(from_number) }

#[test]
fn numbers_come_back() {
    for c in all() { assert_eq!(from_number(number(c)), c); }
    let s = Scene { engine: Some((VesselId::Lun, 0.5, 0.25)), depth: 31.0, title: true, sea: 9, chapter: 4, shore_pan: -0.5, ground: SNOW, dusk: 0.5, ..Default::default() };
    assert_eq!(Scene::from_numbers(&s.numbers()), s);
}
#[test]
fn silent_until_told_and_after() {
    let mut s = Synth::new(RATE);
    assert_eq!(peak(&hear(&mut s, 1.0)), 0.0);
    s.cue(Cue::Place, 1.0, 0.0, 0.0);
    assert!(peak(&hear(&mut s, 1.0)) > 0.05);
    hear(&mut s, 8.0);
    assert_eq!(peak(&hear(&mut s, 1.0)), 0.0);
}
#[test]
fn every_cue_is_heard_starts_softly_and_ends() {
    for c in all() {
        let mut s = Synth::new(RATE);
        hear(&mut s, 0.05);
        s.cue(c, 1.0, 0.0, 0.0);
        let w = hear(&mut s, 20.0);
        let p = peak(&w);
        assert!(p > 0.03 && p <= 0.9, "{c:?} {p}");
        // The limiter holds a block back; the first frame of sound may not jump.
        assert!(w[0][..66].iter().all(|x| x.abs() < 0.06), "{c:?} jumps in");
        let dc = w[0].iter().sum::<f32>() / w[0].len() as f32;
        assert!(dc.abs() < 1e-3, "{c:?} leans {dc}");
        assert!(rms(&w[0][(19.0 * RATE) as usize..]) < 1e-5, "{c:?} never ends");
    }
}
#[test]
fn distance_side_and_strength() {
    let one = |c, g, pan, far| { let mut s = Synth::new(RATE); s.cue(c, g, pan, far); hear(&mut s, 1.5) };
    let (near, off, gone) = (one(Cue::Splash, 1.0, 0.0, 0.0), one(Cue::Splash, 1.0, 0.0, 100.0), one(Cue::Splash, 1.0, 0.0, 5000.0));
    assert!(rms(&near[0]) > 2.5 * rms(&off[0]) && peak(&gone) == 0.0);
    let left = one(Cue::Chip, 1.0, -0.9, 0.0);
    assert!(rms(&left[0]) > 4.0 * rms(&left[1]));
    assert!(rms(&one(Cue::Splash, 1.0, 0.0, 0.0)[0]) > 3.0 * rms(&one(Cue::Splash, 0.2, 0.0, 0.0)[0]));
}
#[test]
fn never_over_never_mad_never_allocates() {
    let mut s = Synth::new(44100.0);
    let mut rng = Rng::new(9);
    let (mut l, mut r) = ([0.0f32; 128], [0.0f32; 128]);
    let odd = [f32::NAN, f32::INFINITY, -f32::INFINITY, -3.0, 1e30, 0.0, 0.5, 1.0];
    let before = ASKED.with(|a| a.get());
    for step in 0..40_000u32 {
        if step % 9 == 0 { let g = if rng.chance(0.1) { odd[rng.below(8)] } else { rng.f() }; s.cue(from_number(rng.below(60) as u8), g, rng.white() * 2.0, if rng.chance(0.1) { odd[rng.below(8)] } else { rng.f() * 100.0 }); }
        if step % 70 == 0 {
            let mut n = [0.0; FIELDS];
            for x in &mut n { *x = if rng.chance(0.05) { odd[rng.below(8)] } else { rng.f() }; }
            n[8] = rng.below(17) as f32 - 1.0; n[12] = rng.below(16) as f32; n[16] = (rng.f() > 0.95) as u8 as f32;
            s.scene(Scene::from_numbers(&n));
        }
        if step % 5000 == 0 { s.warn(step % 10000 == 0, 0.3); s.volumes(Volumes { master: 1.0, effects: 1.0, ambience: 1.0, music: 1.0 }); }
        s.render(&mut l, &mut r);
        for x in l.iter().chain(&r) { assert!(x.is_finite() && x.abs() <= 0.9, "{x} at {step}"); }
    }
    assert_eq!(ASKED.with(|a| a.get()), before, "asked the heap for something");
    s.render(&mut [], &mut [0.0; 3]);
    s.render(&mut [0.0; 700], &mut [0.0; 3]);
}
#[test]
fn volumes_shut_each_part() {
    let mut s = Synth::new(RATE);
    s.volumes(Volumes { master: 1.0, effects: 0.0, ambience: 0.0, music: 0.0 });
    s.scene(Scene { rough: 1.0, wind: 1.0, engine: Some((VesselId::Tug, 1.0, 1.0)), ..Default::default() });
    hear(&mut s, 6.0);
    assert!(peak(&hear(&mut s, 2.0)) < 1e-4);
}
#[test]
fn the_music_comes_and_goes_and_is_not_the_same_twice() {
    let mut s = Synth::new(RATE);
    s.scene(Scene::default());
    let (mut on, mut off, mut names) = (0, 0, vec![]);
    for _ in 0..900 { hear(&mut s, 1.0); match s.looking().1 { Some(n) => { on += 1; if names.last() != Some(&n) { names.push(n); } } None => off += 1 } }
    assert!(on > 200 && off > 200, "{on} {off}");
    assert!(names.windows(2).all(|w| w[0] != w[1]) && names.len() > 4, "{names:?}");
}
#[test]
fn the_water_shuts_the_top_off() {
    let high = |under: f32| {
        let mut s = Synth::new(RATE);
        s.volumes(Volumes { music: 0.0, ..Default::default() });
        s.scene(Scene { under, depth: 6.0 * under, rough: 0.8, wind: 0.8, ..Default::default() });
        hear(&mut s, 4.0);
        let w = hear(&mut s, 4.0);
        // Only what is above a few thousand Hz is left by differing three times.
        rms(&w[0].windows(4).map(|p| p[3] - 3.0 * p[2] + 3.0 * p[1] - p[0]).collect::<Vec<_>>())
    };
    assert!(high(1.0) < 0.2 * high(0.0));
}

fn wav(name: &str, w: &[Vec<f32>; 2]) {
    let dir = std::env::var("FAS_WAVS").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../../shots/audio").into());
    std::fs::create_dir_all(&dir).unwrap();
    let n = w[0].len() as u32 * 4;
    let mut b: Vec<u8> = vec![];
    b.extend(b"RIFF"); b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes()); b.extend(1u16.to_le_bytes()); b.extend(2u16.to_le_bytes());
    b.extend((RATE as u32).to_le_bytes()); b.extend((RATE as u32 * 4).to_le_bytes()); b.extend(4u16.to_le_bytes()); b.extend(16u16.to_le_bytes()); b.extend(b"data"); b.extend(n.to_le_bytes());
    for (l, r) in w[0].iter().zip(&w[1]) { for x in [l, r] { b.extend(((x * 32767.0) as i16).to_le_bytes()); } }
    std::fs::write(format!("{dir}/{name}.wav"), b).unwrap();
}
/// `cargo test --profile fast -p fas_audio -- --ignored wavs`: everything into shots/audio, to listen to and to measure.
#[test]
#[ignore]
fn wavs() {
    for c in all() { let mut s = Synth::new(RATE); s.cue(c, 0.9, 0.0, 3.0); wav(&format!("cue_{c:?}"), &hear(&mut s, if c == Cue::Whale { 14.0 } else if matches!(c, Cue::Chapter | Cue::Thunder | Cue::MythNear | Cue::GauntCall) { 8.0 } else { 3.0 })); }
    for (n, c) in [(false, "warn_stalk"), (true, "warn_mark")] { let mut s = Synth::new(RATE); s.warn(n, 0.0); wav(c, &hear(&mut s, 2.0)); }
    let d = Scene::default();
    let beds = [
        ("calm", Scene { rough: 0.05, wind: 0.15, ..d }), ("breeze", Scene { rough: 0.4, wind: 0.5, afloat: 1.0, ..d }), ("storm", Scene { rough: 1.0, wind: 1.0, rain: 1.0, afloat: 1.0, ..d }), ("beach", Scene { rough: 0.1, shore: 0.9, ashore: 1.0, ..d }), ("inland_night", Scene { rough: 0.05, shore: 0.1, ashore: 1.0, night: 1.0, ..d }),
        ("reef", Scene { under: 1.0, shore: 0.8, depth: 5.0, ..d }), ("deep", Scene { under: 1.0, depth: 80.0, ..d }), ("cave", Scene { cave: 1.0, ..d }), ("village", Scene { village: 1.0, shore: 0.4, ..d }), ("fire", Scene { fire: 1.0, night: 1.0, ashore: 1.0, ..d }), ("north", Scene { cold: 1.0, wind: 0.6, rough: 0.4, ..d }),
    ];
    let quiet = Volumes { music: 0.0, ..Default::default() };
    for (n, sc) in beds { let mut s = Synth::new(RATE); s.volumes(quiet); s.scene(sc); hear(&mut s, 2.0); wav(&format!("bed_{n}"), &hear(&mut s, 20.0)); }
    for &v in VesselId::ALL {
        let mut s = Synth::new(RATE);
        s.volumes(Volumes { ambience: 0.0, ..quiet });
        let mut w = [vec![], vec![]];
        for (on, secs) in [(0.0, 2.0), (0.4, 4.0), (1.0, 5.0), (0.0, 3.0)] { s.scene(Scene { engine: Some((v, on, on * 0.9)), rough: 0.0, wind: 0.1, ..d }); let x = hear(&mut s, secs); for c in 0..2 { w[c].extend(&x[c]); } }
        s.scene(Scene { rough: 0.0, wind: 0.1, ..d });
        let x = hear(&mut s, 3.0);
        for c in 0..2 { w[c].extend(&x[c]); }
        wav(&format!("engine_{}", v.id()), &w);
    }
    let scores = [
        ("title", Scene { title: true, ..d }), ("day_isles", d), ("day_seas", Scene { sea: 6, ..d }), ("day_ice", Scene { sea: 8, cold: 1.0, ..d }), ("myth", Scene { sea: 13, ..d }), ("dusk", Scene { dusk: 1.0, ..d }), ("night", Scene { night: 1.0, ..d }),
        ("below", Scene { under: 1.0, depth: 10.0, ..d }), ("storm", Scene { rough: 1.0, ..d }), ("town", Scene { village: 1.0, ..d }), ("danger", Scene { danger: 0.9, night: 1.0, ..d }),
    ];
    for (i, (n, sc)) in scores.into_iter().enumerate() { let mut s = Synth::seeded(RATE, i as u32 * 7919); s.volumes(Volumes { ambience: 0.0, effects: 0.0, ..Default::default() }); s.scene(sc); let w = hear(&mut s, 120.0); println!("{n}: {:?}", s.looking().1); wav(&format!("music_{n}"), &w); }
    let mut s = Synth::new(RATE);
    s.scene(Scene { engine: Some((VesselId::Skiff, 0.8, 0.8)), ..d });
    wav("whole_day", &hear(&mut s, 60.0));
}
/// How much of a core it takes, at its busiest and at its quietest.
#[test]
#[ignore]
fn cost() {
    let d = Scene::default();
    for (n, sc) in [("calm", d), ("storm at the helm", Scene { rough: 1.0, wind: 1.0, rain: 1.0, village: 1.0, shore: 1.0, fire: 1.0, night: 1.0, ashore: 1.0, danger: 1.0, cave: 0.4, engine: Some((VesselId::Srn6, 1.0, 1.0)), ..d })] {
        let mut s = Synth::new(RATE);
        s.scene(sc);
        let (mut l, mut r) = ([0.0; 128], [0.0; 128]);
        let t = std::time::Instant::now();
        let mut took = vec![];
        let mut voices = 0;
        for i in 0..22_500u32 { if sc.danger > 0.0 && i % 40 == 0 { s.cue(from_number((i / 40 % 50) as u8), 1.0, 0.0, 2.0); } let a = std::time::Instant::now(); s.render(&mut l, &mut r); took.push(a.elapsed().as_secs_f64()); voices = voices.max(s.looking().0); }
        // The middle one of them all: what else the machine was at does not count against it.
        took.sort_by(f64::total_cmp);
        println!("{n}: {:.2}% of a core ({:.2}% by the clock on the wall), 99 in 100 under {:.0} us of 2667, most voices {voices}", took[took.len() / 2] * 37500.0, t.elapsed().as_secs_f64() / 60.0 * 100.0, took[took.len() * 99 / 100] * 1e6);
    }
}
