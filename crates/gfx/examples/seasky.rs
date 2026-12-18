//! Looks at the sky and the sea alone, without the rest of the renderer: a sandy bed, a beach and some boxes, drawn to
//! shots/seasky. `cargo run --profile fast -p fas_gfx --example seasky [names...]`; `time` measures the GPU, `one` is
//! without MSAA, `at=SECONDS` sets the clock, `plain` and `dx12` say what they do.
use fas_draw::*;
use fas_gfx::{atmos, globals::*};
use glam::{Mat4, Vec2, Vec3, Vec4, vec2, vec3, vec4};
use wgpu::util::DeviceExt;

fn wait<F: std::future::Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop { if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) { return v; } std::thread::yield_now(); }
}
const W: u32 = 1920;
const H: u32 = 1080;
const BED: &str = "
struct O { @builtin(position) c: vec4f, @location(0) @interpolate(perspective, centroid) p: vec3f, @location(1) @interpolate(perspective, centroid) n: vec3f, @location(2) @interpolate(perspective, centroid) a: vec3f };
@vertex fn vs(@location(0) p: vec3f, @location(1) n: vec3f, @location(2) a: vec3f) -> O { var o: O; o.c = g.view_proj * vec4f(p, 1.0); o.p = p; o.n = n; o.a = a; return o; }
@fragment fn fs(i: O) -> @location(0) vec4f {
  let n = normalize(i.n); let deep = air_swell(i.p.xz) - i.p.y; var down = vec3f(1.0); var sun = g.sun.rgb * max(dot(n, g.sun_dir.xyz), 0.0);
  if (deep > 0.0) { down = exp(-deep * vec3f(0.095, 0.030, 0.020) * (0.5 + 0.5 * g.deep.w)); sun *= down * (1.0 + caustics(i.p)); }
  let wet = mix(0.55, 1.0, smoothstep(0.0, 0.6, -deep));
  var c = i.a * wet * (sun + mix(g.horizon.rgb, g.zenith.rgb, n.y * 0.6) * down * 0.8);
  for (var k = 0; k < i32(g.counts.x); k++) { let to = g.lights[k * 2].xyz - i.p; let d = length(to); let r = g.lights[k * 2].w; if (d < r) { c += i.a * g.lights[k * 2 + 1].rgb * max(dot(n, to / d) * 0.8 + 0.2, 0.0) * (1.0 - d / r) * (1.0 - d / r); } }
  return vec4f(haze(c, i.p), 1.0);
}";
const COPY: &str = "
@group(0) @binding(0) var a: texture_multisampled_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0.0, 1.0); }
@fragment fn fs(@builtin(position) p: vec4f) -> @location(0) vec4f { return vec4f(textureLoad(a, vec2i(p.xy), 0).r, 0.0, 0.0, 1.0); }";

fn ground(x: f32, z: f32) -> f32 {
    let d = ((x - 150.0).powi(2) + (z - 10.0).powi(2) * 0.6).sqrt();
    let isle = 16.0 * (1.0 - d / 90.0);
    let floor = -5.5 - 0.0009 * (x - 60.0).powi(2).min(60000.0) + 1.1 * (x * 0.07).sin() * (z * 0.06).cos() + 0.35 * (x * 0.23 + z * 0.17).sin();
    let t = ((isle - floor) / 10.0 + 0.5).clamp(0.0, 1.0);
    floor + (isle - floor) * t + 0.05 * (x * 1.7 + (z * 0.6).sin() * 2.0).sin()
}
fn bed() -> Vec<[f32; 9]> {
    let mut v = Vec::new();
    let (n, s) = (420, 1.6);
    let at = |i: i32, j: i32| { let (x, z) = ((i - n / 2) as f32 * s + 80.0, (j - n / 2) as f32 * s); vec3(x, ground(x, z), z) };
    let sand = |p: Vec3| if p.y > 5.0 { vec3(0.10, 0.20, 0.06) } else { hex(0xDBC79A) * (0.9 + 0.1 * (p.x * 3.1 + p.z * 2.3).sin()) };
    let mut tri = |p: [Vec3; 3], c: Option<Vec3>| {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        for q in p { let c = c.unwrap_or(sand(q)); v.push([q.x, q.y, q.z, n.x, n.y, n.z, c.x, c.y, c.z]); }
    };
    for i in 0..n { for j in 0..n { let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)); tri([a, c, b], None); tri([b, c, d], None); } }
    let boxes = [
        (vec3(14.0, -1.2, -7.0), vec3(26.0, 1.6, -2.5), hex(0xB82A1F)), (vec3(18.0, 1.6, -6.0), vec3(22.0, 4.2, -3.5), hex(0xEDEDE6)),
        (vec3(30.0, -9.0, 8.0), vec3(30.6, 3.0, 8.6), hex(0xA87F4F)), (vec3(36.0, -9.0, 8.0), vec3(36.6, 3.0, 8.6), hex(0xA87F4F)), (vec3(29.0, 2.0, 7.0), vec3(60.0, 2.3, 9.6), hex(0xA87F4F)),
        (vec3(9.0, -6.0, 4.0), vec3(11.0, -3.4, 6.5), hex(0xF2737F)), (vec3(16.0, -6.5, 9.0), vec3(17.0, -2.5, 10.5), hex(0x807A70)), (vec3(22.0, -7.0, 1.0), vec3(25.0, -4.2, 3.0), hex(0xB86BD9)),
        (vec3(700.0, -20.0, -900.0), vec3(1100.0, 110.0, -700.0), hex(0x4D8040)), (vec3(2100.0, -20.0, 500.0), vec3(2500.0, 260.0, 1200.0), hex(0x4D8040)),
    ];
    for (a, b, c) in boxes {
        let p = |i: usize| vec3(if i & 1 == 0 { a.x } else { b.x }, if i & 2 == 0 { a.y } else { b.y }, if i & 4 == 0 { a.z } else { b.z });
        for q in [[0, 4, 2, 6], [1, 3, 5, 7], [0, 1, 4, 5], [2, 6, 3, 7], [0, 2, 1, 3], [4, 5, 6, 7]] { tri([p(q[0]), p(q[1]), p(q[2])], Some(c)); tri([p(q[1]), p(q[3]), p(q[2])], Some(c)); }
    }
    v
}

#[derive(Clone)]
struct Scene { name: &'static str, eye: Vec3, yaw: f32, pitch: f32, sky: Sky, sea: Sea, lights: Vec<Light>, wakes: Vec<Wake>, ripples: Vec<Ripple>, particles: Vec<Particle>, dry: Vec<(Vec3, Vec3)>, holes: Vec<[f32; 4]>, lead: f32 }
type Rgb = [f32; 3];
/// The original's keyframes of the day.
fn light(zenith: Rgb, horizon: Rgb, sun: Rgb, deep: Rgb, up: f32, az: f32, night: f32) -> (Sky, Sea) {
    let (up, az) = (up.to_radians(), az.to_radians());
    (Sky { zenith: zenith.into(), horizon: horizon.into(), sun: sun.into(), sun_dir: vec3(az.cos() * up.cos(), up.sin(), az.sin() * up.cos()), night, overcast: 0.0, rain: 0.0, snow: 0.0, mist: 0.0, flash: 0.0, wind: vec2(4.0, 1.4), aurora: 0.0 },
     Sea { deep: deep.into(), calm: 1.0, murk: 1.0, glow: 0.3 })
}
fn puff(pos: Vec3, size: f32, c: [f32; 4], kind: Puff, vel: Vec3) -> Particle { Particle { pos, size, color: Vec4::from(c), kind, vel } }
fn chance(i: u32, k: u32) -> f32 { let h = (i.wrapping_mul(2_654_435_761) ^ k.wrapping_mul(0x9E37_79B9)).wrapping_mul(0x85eb_ca6b); ((h ^ h >> 13) & 0xffff) as f32 / 65535.0 }
fn scenes() -> Vec<Scene> {
    let noon = light([0.07, 0.22, 0.52], [0.56, 0.72, 0.88], [2.5, 2.4, 2.2], [0.012, 0.062, 0.12], 44.0, 40.0, 0.0);
    let morning = light([0.03, 0.11, 0.36], [0.36, 0.54, 0.8], [2.9, 2.3, 1.6], [0.01, 0.045, 0.09], 15.0, 10.0, 0.0);
    let golden = light([0.075, 0.15, 0.36], [0.77, 0.54, 0.40], [2.5, 1.6, 0.95], [0.010, 0.040, 0.081], 11.0, -12.0, 0.15);
    let dusk = light([0.065, 0.12, 0.3], [0.74, 0.45, 0.31], [2.3, 1.05, 0.4], [0.009, 0.034, 0.072], 3.0, -12.0, 0.3);
    let after = light([0.035, 0.06, 0.16], [0.42, 0.24, 0.2], [0.0, 0.0, 0.0], [0.005, 0.02, 0.05], -4.0, -12.0, 0.8);
    let night = light([0.03, 0.05, 0.12], [0.08, 0.11, 0.2], [0.3, 0.37, 0.55], [0.004, 0.013, 0.034], 24.0, -10.0, 1.0);
    let mk = |name, (sky, sea): (Sky, Sea), eye, yaw: f32, pitch: f32| Scene { name, eye, yaw: yaw.to_radians(), pitch: pitch.to_radians(), sky, sea, lights: vec![], wakes: vec![], ripples: vec![], particles: vec![], dry: vec![], holes: vec![], lead: 0.0 };
    let lee = vec3(-6.0, 3.2, 2.0);
    let out = vec3(-700.0, 6.0, 300.0);
    let mut v = vec![
        mk("noon", noon, lee, -8.0, -7.0), mk("noon_open", noon, out, 200.0, -3.0), mk("noon_sun", noon, out, 40.0, 8.0),
        mk("shallow", noon, vec3(40.0, 9.0, 30.0), -35.0, -28.0), mk("calm", noon, vec3(0.0, 0.9, 2.0), 40.0, -32.0), mk("breeze", noon, vec3(0.0, 0.9, 2.0), 40.0, -32.0), mk("blow", noon, vec3(0.0, 2.0, 2.0), 40.0, -32.0), mk("lagoon", noon, vec3(46.0, 3.4, 24.0), -35.0, -14.0), mk("high", noon, vec3(-300.0, 260.0, 0.0), 10.0, -18.0),
        mk("morning", morning, lee, 8.0, -2.0), mk("golden", golden, lee, -12.0, 1.0), mk("dusk", dusk, lee, -12.0, 2.0),
        mk("dusk_away", dusk, lee, 170.0, 4.0), mk("afterglow", after, lee, -12.0, 4.0),
        mk("moon", night, lee, -10.0, 7.0), mk("stars", night, lee, 150.0, 32.0), mk("aurora", night, lee, 250.0, 18.0),
        mk("under_shallow", noon, vec3(0.0, -2.2, 2.0), 3.0, -6.0), mk("under_up", noon, vec3(0.0, -3.5, 2.0), 30.0, 42.0),
        mk("under_deep", noon, vec3(-250.0, -32.0, 0.0), 20.0, 12.0), mk("under_out", noon, vec3(6.0, -3.0, 12.0), 200.0, 2.0),
        mk("waterline", noon, vec3(-2.0, 0.0, 2.0), 3.0, 0.0), mk("storm", noon, vec3(-400.0, 7.0, 200.0), 20.0, -1.0), mk("rain", noon, lee, -5.0, -10.0),
        mk("wake", noon, vec3(-40.0, 9.0, 46.0), -50.0, -18.0), mk("lamps", night, lee, -8.0, -3.0), mk("glow", night, vec3(-20.0, 4.0, 10.0), -20.0, -14.0),
        mk("snow", morning, lee, 0.0, -3.0), mk("mist", morning, lee, 0.0, -3.0), mk("puffs", golden, vec3(0.0, 2.2, 2.0), -5.0, -2.0),
        mk("bow", golden, lee, 168.0, 14.0), mk("windy", noon, vec3(-400.0, 4.0, 200.0), 250.0, -4.0), mk("dry", noon, vec3(0.0, -2.5, 2.0), 3.0, 8.0),
        // A hole dug dry below the sea's level: seen from outside, and from in it looking up and out.
        mk("hole", noon, vec3(-6.0, 6.0, 2.0), 0.0, -30.0), mk("in_hole", noon, vec3(6.0, -2.5, 2.0), 3.0, 25.0),
    ];
    for s in &mut v {
        match s.name {
            "aurora" => s.sky.aurora = 1.0,
            "storm" | "rain" => {
                // Darkened as the original darkens the light in a storm.
                s.sky.overcast = 1.0; s.sky.rain = 1.0; s.sky.wind = vec2(18.8, 6.6);
                s.sky.sun *= 0.25; s.sky.horizon *= 0.62; s.sky.zenith *= 0.6; s.sea.deep *= 0.8;
                s.sea.calm = if s.name == "storm" { 3.6 } else { 1.5 };
                if s.name == "storm" { s.sky.flash = 0.8; s.lead = 1.0; }
            }
            "windy" => { s.sky.overcast = 0.35; s.sky.wind = vec2(9.2, 3.3); s.sea.calm = 1.9; }
            "lamps" => s.lights = vec![Light { pos: vec3(20.0, 5.0, -4.7), reach: 18.0, color: vec3(3.2, 1.9, 0.8) }, Light { pos: vec3(34.0, 4.0, 8.0), reach: 14.0, color: vec3(3.0, 1.6, 0.6) }, Light { pos: vec3(52.0, 4.0, 8.0), reach: 14.0, color: vec3(0.6, 1.6, 3.0) }],
            "wake" | "glow" => {
                s.sea.glow = 1.0;
                if s.name == "wake" { s.sea.calm = 0.5; }
                s.wakes = vec![Wake { pos: vec2(5.0, 18.0), yaw: 0.3, speed: 8.0, width: 3.5 }, Wake { pos: vec2(-14.0, 6.0), yaw: -0.4, speed: 1.6, width: 0.6 }];
                s.ripples = vec![Ripple { pos: vec2(-12.0, 16.0), age: 1.6, strength: 1.0 }, Ripple { pos: vec2(-6.0, 4.0), age: 3.2, strength: 1.4 }];
            }
            "snow" => { s.sky.snow = 1.0; s.sky.overcast = 0.8; s.sky.sun *= 0.4; }
            // Close over the water with the sun mirrored in it, at three strengths of wind.
            "calm" => { s.sea.calm = 0.05; s.sky.wind = vec2(0.6, 0.2); }
            "breeze" => { s.sea.calm = 0.4; s.sky.wind = vec2(3.0, 1.0); }
            "blow" => { s.sea.calm = 1.8; s.sky.wind = vec2(9.0, 3.0); }
            "mist" => s.sky.mist = 0.8,
            "bow" => { s.sky.rain = 0.25; s.sky.overcast = 0.2; s.lead = 12.0; }
            "hole" | "in_hole" => s.holes = vec![[6.0, -1.0, 2.0, 4.0], [6.0, -4.0, 2.0, 3.0]],
            "dry" => s.dry = vec![(vec3(-3.0, -4.5, -1.5), vec3(3.5, -0.6, 5.5))],
            "puffs" => {
                let r = chance;
                for i in 0..160 {
                    let v = vec3((r(i, 1) - 0.5) * 4.0, 1.0 + 4.0 * r(i, 2), (r(i, 3) - 0.5) * 4.0);
                    s.particles.push(puff(vec3(11.0, 0.1, 5.0) + v * (0.15 + 0.5 * r(i, 4)), 0.10 + 0.25 * r(i, 5), [0.93, 0.96, 1.0, 0.7], if i % 2 == 0 { Puff::Spray } else { Puff::Splash }, v));
                }
                for i in 0..40 { let t = i as f32 / 40.0; s.particles.push(puff(vec3(20.0 + 6.0 * t * t + r(i, 1) * 0.5, 4.5 + 7.0 * t, -4.7 + 3.0 * t + r(i, 2)), 0.35 + 2.0 * t, [0.25, 0.24, 0.23, 0.6 * (1.0 - t)], Puff::Smoke, vec3(1.0, 1.0, 0.5))); }
                for i in 0..60 { let v = vec3(r(i, 1) - 0.5, r(i, 2) * 1.2, r(i, 3) - 0.5) * 5.0; s.particles.push(puff(vec3(14.0, 1.7, 2.0) + v * 0.35, 0.035, [1.0, 0.5, 0.15, 1.0], Puff::Spark, v)); }
                for i in 0..30 { s.particles.push(puff(vec3(5.0 + 8.0 * r(i, 1), 1.0 + 3.0 * r(i, 2), -3.0 + 8.0 * r(i, 3)), 0.07, [0.3, 0.45, 0.08, 1.0], Puff::Leaf, Vec3::ZERO)); }
            }
            "under_shallow" => for i in 0..60u32 {
                let f = i as f32;
                s.particles.push(puff(vec3(6.0 + (f * 1.7).sin() * 0.3, -5.0 + f * 0.07, 3.0 + (f * 2.3).cos() * 0.3), 0.03 + 0.05 * (f * 0.77).sin().abs(), [0.9, 1.0, 1.0, 0.9], Puff::Bubble, Vec3::Y));
            },
            _ => {}
        }
    }
    v
}
fn frame<'a>(s: &'a Scene, time: f32, nothing: &'a DrawList) -> Frame<'a> {
    Frame { time, dt: 1.0 / 60.0, camera: Camera { eye: s.eye, yaw: s.yaw, pitch: s.pitch, roll: 0.0, fov: 65f32.to_radians(), near: 0.08 }, sky: s.sky, sea: s.sea, draws: nothing, hand: nothing, set_roots: &[],
        lights: &s.lights, wakes: &s.wakes, ripples: &s.ripples, particles: &s.particles, dry: &s.dry, holes: &s.holes, uploads: Vec::new(), scope: 0.0, hurt: 0.0, dark: 0.0 }
}

fn swell(x: f32, z: f32, t: f32, trains: &[Vec4; 4]) -> f32 { trains.iter().map(|w| w.z * (w.x * x + w.y * z - w.w * t).sin()).sum() }
fn globals(f: &Frame) -> Globals {
    let c = &f.camera;
    let vp = Mat4::perspective_infinite_reverse_rh(c.fov, W as f32 / H as f32, c.near) * Mat4::look_to_rh(c.eye, c.forward(), Vec3::Y);
    let mut g: Globals = bytemuck::Zeroable::zeroed();
    for (w, (d, len, a, s)) in g.trains.iter_mut().zip([(vec2(1.0, 0.35), 88.0, 0.62, 0.84), (vec2(0.8, -0.6), 47.0, 0.30, 1.14), (vec2(-0.2, 1.0), 23.0, 0.12, 1.64), (vec2(1.0, 0.9), 12.5, 0.055, 2.22f32)]) {
        let k: Vec2 = d.normalize() * (std::f32::consts::TAU / len);
        *w = vec4(k.x, k.y, a * f.sea.calm, s);
    }
    let in_hole = f.holes.iter().any(|h| vec3(h[0], h[1], h[2]).distance(c.eye) < h[3]);
    for (i, h) in f.holes.iter().take(16).enumerate() { g.holes[i] = Vec4::from_array(*h); }
    g.hole_n = vec4(f.holes.len().min(16) as f32, in_hole as u32 as f32, 0.0, 0.0);
    let under = !in_hole && c.eye.y < swell(c.eye.x, c.eye.z, f.time, &g.trains);
    g.view_proj = vp; g.inv_view_proj = vp.inverse(); g.eye = c.eye.extend(under as u32 as f32);
    g.sun_dir = f.sky.sun_dir.extend(f.sky.night); g.sun = f.sky.sun.extend(f.sky.overcast); g.zenith = f.sky.zenith.extend(f.sky.mist); g.horizon = f.sky.horizon.extend(f.sky.flash);
    g.deep = f.sea.deep.extend(f.sea.murk); g.sea = vec4(f.sea.calm, f.sea.glow, f.sky.rain, f.sky.snow); g.wind = vec4(f.sky.wind.x, f.sky.wind.y, f.sky.aurora, 0.0);
    g.time = vec4(f.time, f.dt, 0.0, 0.0); g.screen = vec4(W as f32, H as f32, 1.0 / W as f32, 1.0 / H as f32);
    g.counts = vec4(f.lights.len() as f32, f.wakes.len() as f32, f.ripples.len() as f32, f.dry.len() as f32);
    for (i, l) in f.lights.iter().take(LIGHTS).enumerate() { g.lights[i * 2] = l.pos.extend(l.reach); g.lights[i * 2 + 1] = l.color.extend(0.0); }
    for (i, w) in f.wakes.iter().take(WAKES).enumerate() { g.wakes[i * 2] = vec4(w.pos.x, w.pos.y, w.yaw, w.speed); g.wakes[i * 2 + 1].x = w.width; }
    for (i, r) in f.ripples.iter().take(RIPPLES).enumerate() { g.ripples[i] = vec4(r.pos.x, r.pos.y, r.age, r.strength); }
    for (i, d) in f.dry.iter().take(DRY).enumerate() { g.dry[i * 2] = d.0.extend(0.0); g.dry[i * 2 + 1] = d.1.extend(0.0); }
    g
}

fn half(h: [u8; 2]) -> f32 {
    let h = u16::from_le_bytes(h);
    let (e, m) = ((h >> 10 & 31) as i32, (h & 1023) as f32);
    let v = match e { 0 => m * 2f32.powi(-24), 31 => if m == 0.0 { 65504.0 } else { f32::NAN }, _ => (1.0 + m / 1024.0) * 2f32.powi(e - 15) };
    if h >> 15 == 1 { -v } else { v }
}
fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// Bloom, the film curve and the grade, near enough as post.wgsl does them.
fn finish(hdr: &mut [Vec3], exposure: f32) -> Vec<u8> {
    let bad = hdr.iter().filter(|c| !c.is_finite() || c.min_element() < 0.0).count();
    if bad > 0 { println!("  !! {bad} pixels are not numbers, or below zero: {:?}", hdr.iter().enumerate().filter(|(_, c)| !c.is_finite() || c.min_element() < 0.0).step_by(bad / 4 + 1).map(|(i, c)| (i % W as usize, i / W as usize, *c)).collect::<Vec<_>>()); }
    for c in hdr.iter_mut() { if !c.is_finite() { *c = vec3(9.0, 0.0, 9.0); } }
    let lum = |c: Vec3| c.dot(vec3(0.2126, 0.7152, 0.0722));
    let (mut w, mut h) = (W as usize / 4, H as usize / 4);
    let mut small: Vec<Vec3> = (0..w * h).map(|i| {
        let (x, y) = (i % w * 4, i / w * 4);
        (0..16).map(|k| { let c = hdr[(y + k / 4) * W as usize + x + k % 4].min(Vec3::splat(24.0)); c * (smooth(0.85, 2.4, lum(c)) * 0.96 + 0.04) }).sum::<Vec3>() / 16.0
    }).collect();
    let mut glow = vec![Vec3::ZERO; hdr.len()];
    for level in 0..5 {
        let blur = |v: &[Vec3], dx: i32, dy: i32| -> Vec<Vec3> { (0..w * h).map(|i| (-4i32..=4).map(|k| {
            let (x, y) = ((i % w) as i32 + k * dx, (i / w) as i32 + k * dy);
            v[y.clamp(0, h as i32 - 1) as usize * w + x.clamp(0, w as i32 - 1) as usize] * [0.2, 0.17, 0.12, 0.07, 0.04][k.unsigned_abs() as usize]
        }).sum()).collect() };
        small = blur(&blur(&small, 1, 0), 0, 1);
        let scale = 4.0 * (1 << level) as f32;
        for (i, g) in glow.iter_mut().enumerate() {
            let (x, y) = (((i % W as usize) as f32 / scale - 0.5).max(0.0), ((i / W as usize) as f32 / scale - 0.5).max(0.0));
            let (x0, y0) = ((x as usize).min(w - 1), (y as usize).min(h - 1));
            let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
            *g += small[y0 * w + x0].lerp(small[y0 * w + x1], x.fract()).lerp(small[y1 * w + x0].lerp(small[y1 * w + x1], x.fract()), y.fract()) * 0.2;
        }
        let (w2, h2) = (w / 2, h / 2);
        small = (0..w2 * h2).map(|i| { let (x, y) = (i % w2 * 2, i / w2 * 2); (small[y * w + x] + small[y * w + x + 1] + small[(y + 1) * w + x] + small[(y + 1) * w + x + 1]) * 0.25 }).collect();
        (w, h) = (w2, h2);
    }
    hdr.iter().zip(&glow).flat_map(|(&c, &b)| {
        let x = (c + b * 0.5) * exposure;
        let a = vec3(x.dot(vec3(0.59719, 0.35458, 0.04823)), x.dot(vec3(0.07600, 0.90834, 0.01566)), x.dot(vec3(0.02840, 0.13383, 0.83777)));
        let b = (a * (a + 0.0245786) - 0.000090537) / (a * (0.983729 * a + 0.4329510) + 0.238081);
        let c = vec3(b.dot(vec3(1.60475, -0.53108, -0.07367)), b.dot(vec3(-0.10208, 1.10813, -0.00605)), b.dot(vec3(-0.00327, -0.07276, 1.07602))).clamp(Vec3::ZERO, Vec3::ONE);
        let l = lum(c);
        let c = Vec3::splat(l).lerp(c, 1.10) * vec3(0.97, 0.995, 1.04).lerp(vec3(1.025, 1.005, 0.965), smooth(0.05, 0.75, l));
        [srgb8(c.x), srgb8(c.y), srgb8(c.z)]
    }).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |w: &str| args.iter().any(|a| a == w);
    let (timing, plain, flicker) = (has("time"), has("plain"), has("flicker"));
    let samples: u32 = if has("one") { 1 } else { 4 };
    let time = args.iter().find_map(|a| a.strip_prefix("at=")).and_then(|s| s.parse().ok()).unwrap_or(37.0f32);
    // `flicker move=METRES_A_SECOND`: the camera goes ahead, and each place of the sea is followed from frame to frame.
    let pace = args.iter().find_map(|a| a.strip_prefix("move=")).and_then(|s| s.parse().ok()).unwrap_or(0.0f32);
    let names: Vec<&String> = args.iter().filter(|a| !["time", "plain", "one", "dx12", "flicker"].contains(&a.as_str()) && !a.contains('=')).collect();
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = if has("dx12") { wgpu::Backends::DX12 } else { wgpu::Backends::VULKAN };
    desc.flags = wgpu::InstanceFlags::debugging();
    let inst = wgpu::Instance::new(desc);
    let ad = wait(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).expect("adapter");
    println!("{}", ad.get_info().name);
    let limits = if plain { wgpu::Limits::downlevel_webgl2_defaults().using_resolution(ad.limits()) } else { wgpu::Limits::default() };
    let (d, q) = wait(ad.request_device(&wgpu::DeviceDescriptor { required_features: wgpu::Features::TIMESTAMP_QUERY, required_limits: limits, ..Default::default() })).expect("device");
    d.on_uncaptured_error(std::sync::Arc::new(|e: wgpu::Error| { eprintln!("GPU ERROR: {e}"); std::process::exit(3); }));
    let hdr = wgpu::TextureFormat::Rgba16Float;
    let z32 = wgpu::TextureFormat::Depth32Float;
    use wgpu::BindingResource::{Sampler, TextureView};
    use wgpu::TextureUsages as U;

    // Group 0, as GFX makes it.
    let gbuf = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: size_of::<Globals>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let t0 = std::time::Instant::now();
    let mut level = atmos::Atmos::noise();
    println!("noise baked in {:?}", t0.elapsed());
    if let Ok(p) = std::env::var("SEASKY_NOISE") { std::fs::write(p, &level).expect("noise"); }
    let (mut side, mut data) = (256usize, Vec::new());
    loop {
        data.extend_from_slice(&level);
        if side == 1 { break; }
        let h = side / 2;
        level = (0..h * h * 4).map(|i| { let (x, y, c) = (i / 4 % h * 2, i / 4 / h * 2, i % 4); let at = |x: usize, y: usize| level[(y * side + x) * 4 + c] as u32; ((at(x, y) + at(x + 1, y) + at(x, y + 1) + at(x + 1, y + 1) + 2) / 4) as u8 }).collect();
        side = h;
    }
    let noise = d.create_texture_with_data(&q, &wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: 256, height: 256, depth_or_array_layers: 1 }, mip_level_count: 9, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage: U::TEXTURE_BINDING | U::COPY_DST, view_formats: &[], texture_binding_view_dimension: None }, Default::default(), &data);
    let tex = |format, sample_count, usage, (width, height, layers)| d.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width, height, depth_or_array_layers: layers }, mip_level_count: 1, sample_count, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[], texture_binding_view_dimension: None });
    let shadow = tex(z32, 1, U::TEXTURE_BINDING | U::RENDER_ATTACHMENT, (4, 4, 3));
    let e = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty, count: None };
    let gl = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[
        e(0, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
        e(1, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false }),
        e(2, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison)),
        e(3, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
        e(4, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)), e(5, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
    ] });
    let smp = |mode, compare| d.create_sampler(&wgpu::SamplerDescriptor { address_mode_u: mode, address_mode_v: mode, mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, mipmap_filter: wgpu::MipmapFilterMode::Linear, compare, ..Default::default() });
    let g0 = {
        let b = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &gl, entries: &[
            b(0, gbuf.as_entire_binding()), b(1, TextureView(&shadow.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() }))),
            b(2, Sampler(&smp(wgpu::AddressMode::ClampToEdge, Some(wgpu::CompareFunction::LessEqual)))), b(3, TextureView(&noise.create_view(&Default::default()))),
            b(4, Sampler(&smp(wgpu::AddressMode::Repeat, None))), b(5, Sampler(&smp(wgpu::AddressMode::ClampToEdge, None))),
        ] })
    };
    let full = (W, H, 1);
    let color = tex(hdr, samples, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING, full).create_view(&Default::default());
    let depth = tex(z32, samples, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING, full).create_view(&Default::default());
    let scene_t = tex(hdr, 1, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC, full);
    let scene = scene_t.create_view(&Default::default());
    let out_t = tex(hdr, 1, U::RENDER_ATTACHMENT | U::COPY_SRC | U::COPY_DST, full);
    let out = out_t.create_view(&Default::default());
    let depth1 = tex(wgpu::TextureFormat::R32Float, 1, U::RENDER_ATTACHMENT | U::TEXTURE_BINDING, full).create_view(&Default::default());

    let pipe = |src: String, layout: Option<&wgpu::PipelineLayout>, buffers: &[Option<wgpu::VertexBufferLayout>], format, deep: bool, count| {
        let m = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(src.into()) });
        d.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: None, layout, vertex: wgpu::VertexState { module: &m, entry_point: None, compilation_options: Default::default(), buffers }, primitive: Default::default(),
            depth_stencil: deep.then(|| wgpu::DepthStencilState { format: z32, depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::GreaterEqual), stencil: Default::default(), bias: Default::default() }),
            multisample: wgpu::MultisampleState { count, ..Default::default() }, multiview_mask: None, cache: None,
            fragment: Some(wgpu::FragmentState { module: &m, entry_point: None, compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })] }) })
    };
    let pl = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&gl)], immediate_size: 0 });
    let at = [0u32, 1, 2].map(|i| wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: i as u64 * 12, shader_location: i });
    let bed_pipe = pipe(format!("{COMMON}\n{}\n{BED}", atmos::AIR), Some(&pl), &[Some(wgpu::VertexBufferLayout { array_stride: 36, step_mode: wgpu::VertexStepMode::Vertex, attributes: &at })], hdr, true, samples);
    let copy_pipe = pipe(if samples == 1 { COPY.replace("texture_multisampled_2d<f32>", "texture_2d<f32>") } else { COPY.into() }, None, &[], wgpu::TextureFormat::R32Float, false, 1);
    let copy_group = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &copy_pipe.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: TextureView(&depth) }] });
    let verts = bed();
    let vbuf = d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&verts), usage: wgpu::BufferUsages::VERTEX });
    let query = d.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: 4 });
    let buffer = |size, usage| d.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
    let resolve = buffer(32, wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC);
    let stamps = buffer(32, wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    let read = buffer((W * H * 8) as u64, wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);

    let ctx = atmos::Ctx { device: &d, queue: &q, globals: &gl, hdr, samples, plain };
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shots/seasky");
    std::fs::create_dir_all(dir).expect("shots/seasky");
    let nothing = DrawList::default();
    let mut told = false;
    for mut s in scenes() {
        if !names.is_empty() && !names.iter().any(|n| s.name == n.as_str()) { continue; }
        let t0 = std::time::Instant::now();
        let mut at_step = t0;
        let mut air = atmos::Atmos::new_telling(&ctx, &mut |step| { if !told { println!("  {step:18} {:.1?}", at_step.elapsed()); } at_step = std::time::Instant::now(); });
        if !told { told = true; println!("atmos made in {:?}", t0.elapsed()); }
        air.resize(&ctx, &scene, &depth1, (W, H));
        if matches!(s.name, "calm" | "breeze" | "blow") { s.eye.y += swell(s.eye.x, s.eye.z, time, &globals(&frame(&s, time, &nothing)).trains); }
        if s.name == "waterline" { s.eye.y = swell(s.eye.x, s.eye.z, time, &globals(&frame(&s, time, &nothing)).trains) + 0.005; }
        // Let what goes on from frame to frame get going.
        let mut k = 0.0;
        while k < s.lead { let mut f = frame(&s, time, &nothing); f.dt = 0.2; f.sky.flash = 0.0; air.prepare(&ctx, &f); k += 0.2; }
        let runs = if timing { 500 } else if flicker { 30 } else { 1 };
        let mut took: [Vec<f64>; 2] = Default::default();
        let (mut seen, mut shake): (Vec<Vec<f32>>, Vec<f32>) = (Vec::new(), vec![0.0; if flicker { (W * H) as usize } else { 0 }]);
        let start = s.eye;
        let mut eyes: Vec<(Mat4, Vec3)> = Vec::new();
        let mut count = vec![0u32; shake.len()];
        for run in 0..runs {
            s.eye = start + vec3(s.yaw.cos(), 0.0, s.yaw.sin()) * (pace * run as f32 / 60.0);
            let f = frame(&s, time + run as f32 / 60.0, &nothing);
            q.write_buffer(&gbuf, 0, bytemuck::bytes_of(&globals(&f)));
            air.prepare(&ctx, &f);
            let mut en = d.create_command_encoder(&Default::default());
            let clear = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store };
            let keep = wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store };
            let target = |view, resolve_target, ops| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target, ops });
            let deep = |load| Some(wgpu::RenderPassDepthStencilAttachment { view: &depth, depth_ops: Some(wgpu::Operations { load, store: wgpu::StoreOp::Store }), stencil_ops: None });
            let stamp = |a| Some(wgpu::RenderPassTimestampWrites { query_set: &query, beginning_of_pass_write_index: Some(a), end_of_pass_write_index: Some(a + 1) });
            let (first, second) = if samples > 1 { (&color, &color) } else { (&scene, &out) };
            {
                let mut p = en.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("solid"), color_attachments: &[target(first, None, clear)], depth_stencil_attachment: deep(wgpu::LoadOp::Clear(0.0)), ..Default::default() });
                p.set_bind_group(0, &g0, &[]); p.set_pipeline(&bed_pipe); p.set_vertex_buffer(0, vbuf.slice(..)); p.draw(0..verts.len() as u32, 0..1);
            }
            {
                let mut p = en.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("sky"), color_attachments: &[target(first, (samples > 1).then_some(&scene), keep)], depth_stencil_attachment: deep(wgpu::LoadOp::Load), timestamp_writes: stamp(0), ..Default::default() });
                p.set_bind_group(0, &g0, &[]); air.sky(&mut p);
            }
            {
                let mut p = en.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("depth"), color_attachments: &[target(&depth1, None, clear)], ..Default::default() });
                p.set_pipeline(&copy_pipe); p.set_bind_group(0, &copy_group, &[]); p.draw(0..3, 0..1);
            }
            if samples == 1 { en.copy_texture_to_texture(scene_t.as_image_copy(), out_t.as_image_copy(), scene_t.size()); }
            {
                let mut p = en.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("sea"), color_attachments: &[target(second, (samples > 1).then_some(&out), keep)], depth_stencil_attachment: deep(wgpu::LoadOp::Load), timestamp_writes: stamp(2), ..Default::default() });
                p.set_bind_group(0, &g0, &[]); air.see_through(&mut p);
            }
            en.resolve_query_set(&query, 0..4, &resolve, 0);
            en.copy_buffer_to_buffer(&resolve, 0, &stamps, 0, 32);
            if flicker || run + 1 == runs { en.copy_texture_to_buffer(out_t.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &read, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(W * 8), rows_per_image: None } }, out_t.size()); }
            q.submit([en.finish()]);
            stamps.map_async(wgpu::MapMode::Read, .., |_| {});
            d.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
            let t: Vec<u64> = stamps.get_mapped_range(..).expect("stamps").chunks_exact(8).map(|b| u64::from_le_bytes(b.try_into().expect("8"))).collect();
            stamps.unmap();
            if flicker {
                read.map_async(wgpu::MapMode::Read, .., |_| {});
                d.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
                // As bright as the eye takes it, 0 to 1, nearly as the film curve has it.
                let now = read.get_mapped_range(..).expect("pixels").chunks_exact(8).map(|b| { let l = half([b[0], b[1]]) * 0.2126 + half([b[2], b[3]]) * 0.7152 + half([b[4], b[5]]) * 0.0722; (l / (l + 0.6)).max(0.0).sqrt() }).collect();
                read.unmap();
                seen.push(now);
                eyes.push((globals(&f).view_proj, f.camera.eye));
                if seen.len() > 3 { seen.remove(0); eyes.remove(0); }
                // What jumps there and back: the bend in each pixel's course over three frames, which smooth motion has little of.
                if let ([a, b, c], [ea, eb, ec]) = (&seen[..], &eyes[..]) {
                    let back = eb.0.inverse();
                    for i in 0..shake.len() {
                        let (px, py) = ((i % W as usize) as f32 + 0.5, (i / W as usize) as f32 + 0.5);
                        let (mut was, mut will) = (Some(a[i]), Some(c[i]));
                        if pace > 0.0 {
                            // Where this look meets the level sea, and where that place stood a frame ago and stands a frame on.
                            let at = back * vec4(px / W as f32 * 2.0 - 1.0, 1.0 - py / H as f32 * 2.0, 0.5, 1.0);
                            let way = (at.truncate() / at.w - eb.1).normalize();
                            if way.y > -0.002 { continue; }
                            let p = eb.1 + way * (eb.1.y / -way.y);
                            let find = |img: &[f32], m: &Mat4| {
                                let q = *m * p.extend(1.0);
                                let (x, y) = ((q.x / q.w * 0.5 + 0.5) * W as f32 - 0.5, (0.5 - q.y / q.w * 0.5) * H as f32 - 0.5);
                                if q.w <= 0.0 || x < 0.0 || y < 0.0 || x >= (W - 1) as f32 || y >= (H - 1) as f32 { return None; }
                                let k = y as usize * W as usize + x as usize;
                                let row = |k: usize| img[k] + (img[k + 1] - img[k]) * x.fract();
                                Some(row(k) + (row(k + W as usize) - row(k)) * y.fract())
                            };
                            (was, will) = (find(a, &ea.0), find(c, &ec.0));
                        }
                        if let (Some(a), Some(c)) = (was, will) { shake[i] += (a - 2.0 * b[i] + c).abs(); count[i] += 1; }
                    }
                }
            }
            let ms = q.get_timestamp_period() as f64 / 1e6;
            if run >= runs / 3 { took[0].push(t[1].wrapping_sub(t[0]) as f64 * ms); took[1].push(t[3].wrapping_sub(t[2]) as f64 * ms); }
        }
        // Others may be at the same GPU: the middle and the quickest tenth.
        let [sky, sea] = took.map(|mut v| { v.sort_by(f64::total_cmp); (v[v.len() / 2], v[v.len() / 10]) });
        println!("{:14} sky {:.2} ({:.2}) ms, sea {:.2} ({:.2}) ms", s.name, sky.0, sky.1, sea.0, sea.1);
        if flicker {
            for (s, n) in shake.iter_mut().zip(&count) { *s /= (*n).max(1) as f32; }
            let mut low: Vec<f32> = shake[(W * H / 2) as usize..].to_vec();
            low.sort_by(f32::total_cmp);
            let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32 * 1000.0;
            println!("    flicker, thousandths: whole {:.2}, lower half {:.2}, its worst hundredth {:.1}, pixels over 50: {:.2} %", mean(&shake), mean(&low), mean(&low[low.len() / 100 * 99..]), low.iter().filter(|x| **x > 0.05).count() as f32 / low.len() as f32 * 100.0);
            continue;
        }
        if timing { continue; }
        read.map_async(wgpu::MapMode::Read, .., |_| {});
        d.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
        let mut px: Vec<Vec3> = read.get_mapped_range(..).expect("pixels").chunks_exact(8).map(|b| vec3(half([b[0], b[1]]), half([b[2], b[3]]), half([b[4], b[5]]))).collect();
        read.unmap();
        let exposure = (1.05 + 0.25 * smooth(0.3, 1.0, s.sky.night)) * (1.0 + 0.12 * s.sky.overcast) * if s.eye.y < -0.5 { 1.1 } else { 1.0 };
        let mut file = format!("P6 {W} {H} 255\n").into_bytes();
        file.extend(finish(&mut px, exposure));
        std::fs::write(format!("{dir}/{}.ppm", s.name), file).expect("write picture");
    }
}
