// Do shadows keep still? A field of trees and towers far from the world's origin, the sun low and climbing as fast as
// the game's does, the eye high. Three trials, each told in numbers and in pictures in shots/gfx/jit:
//   sun    the eye at rest: frame after frame differ only by what the sun truly moved, unless the maps swim or hop.
//   paths  the same place and moment come to by flying in from two sides: any difference is the maps' own history.
//   fly    flying at 75 m/s, widening its angle as a plane does: two frames a step apart, to look at.
// `cargo run --profile fast -p fas_gfx --example jitter -- TAG`; also times each pipeline's making (`warm`).
use fas_draw::*;
use fas_gfx::{Quality, Renderer, Settings};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

fn block<T>(f: impl Future<Output = T>) -> T {
    let mut f = std::pin::pin!(f);
    let mut c = std::task::Context::from_waker(std::task::Waker::noop());
    loop { if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut c) { return v; } std::thread::yield_now(); }
}
#[derive(Default)]
struct Make { m: MeshData }
impl Make {
    fn face(&mut self, p: &[Vec3], c: Vec3, mat: Mat) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]); let b = self.m.verts.len() as u32;
        self.m.verts.extend(p.iter().map(|q| Vertex::new(*q, n, c, mat)));
        for i in 2..p.len() as u32 { self.m.indices.extend([b, b + i - 1, b + i]); }
    }
    fn cube(&mut self, at: Vec3, half: Vec3, c: Vec3, mat: Mat) {
        for k in 0..3 { for s in [-1.0f32, 1.0] {
            let mut n = Vec3::ZERO; n[k] = s; let mut u = Vec3::ZERO; u[(k + 1) % 3] = 1.0; let v = n.cross(u);
            self.face(&[-u - v, u - v, u + v, v - u].map(|q| at + (n + q) * half), c, mat);
        } }
    }
    fn ball(&mut self, at: Vec3, r: f32, n: i32, c: Vec3, mat: Mat) {
        let p = |i: i32, j: i32| { let (a, b) = (i as f32 / (n * 2) as f32 * TAU, j as f32 / n as f32 * TAU / 2.0); at + vec3(a.cos() * b.sin(), b.cos(), a.sin() * b.sin()) * r };
        for j in 0..n { for i in 0..n * 2 {
            let q = [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)];
            if j == 0 { self.face(&[q[0], q[2], q[3]], c, mat) } else if j == n - 1 { self.face(&[q[0], q[1], q[2]], c, mat) } else { self.face(&q, c, mat) }
        } }
    }
}
fn made(f: impl Fn(&mut Make)) -> MeshData { let mut m = Make::default(); f(&mut m); m.m }
const TREE: ModelId = ModelId(0); const TOWER: ModelId = ModelId(1);
fn models() -> Vec<Model> {
    let tree = |n: i32| made(|b| { b.cube(vec3(0.0, 1.5, 0.0), vec3(0.14, 1.5, 0.14), hex(0x7A5A38), Mat::Matte); b.ball(vec3(0.0, 4.0, 0.0), 1.5, n, hex(0x2F7A30), Mat::Leaf); b.ball(vec3(0.7, 3.2, 0.4), 1.0, n, hex(0x4F8F33), Mat::Leaf); });
    vec![Model { lods: vec![(tree(6), 40.0), (tree(4), 150.0), (tree(3), 900.0)] }, Model::single(made(|b| b.cube(vec3(0.0, 0.5, 0.0), vec3(0.5, 0.5, 0.5), hex(0xC7BDA8), Mat::Matte)), 2000.0)]
}
/// Far from the origin, as a player is.
const O: Vec3 = vec3(5000.0, 0.0, -3000.0);
fn high(x: f32, z: f32) -> f32 { 3.0 + 1.2 * (x * 0.021).sin() * (z * 0.017).cos() + 0.3 * (x * 0.09).sin() }
fn world() -> Vec<Upload> {
    const S: f32 = 64.0; let n = 16;
    let mut u = vec![];
    for cx in -12..12 { for cz in -6..6 {
        let o = O + vec3(cx as f32 * S, 0.0, cz as f32 * S); let mut b = Make::default();
        let p = |i: i32, j: i32| { let (x, z) = (i as f32 * S / n as f32, j as f32 * S / n as f32); vec3(x, high(x + o.x, z + o.z), z) };
        for i in 0..n { for j in 0..n { for t in [[p(i, j), p(i, j + 1), p(i + 1, j + 1)], [p(i, j), p(i + 1, j + 1), p(i + 1, j)]] { b.face(&t, hex(0xDBC79A) * (0.93 + 0.07 * ((i + j) % 2) as f32), Mat::Matte); } } }
        u.push(Upload::Chunk(ChunkKey { lod: 0, x: cx, z: cz }, ChunkMesh { origin: o, mesh: b.m }));
    } }
    let mut r = 7u32; let mut f = || { r = r.wrapping_mul(1664525).wrapping_add(1013904223); (r >> 8) as f32 / (1 << 24) as f32 };
    let (mut trees, mut towers) = (vec![], vec![]);
    for _ in 0..2600 { let (x, z) = (O.x + f() * 1500.0 - 750.0, O.z + f() * 740.0 - 370.0); trees.push(Instance::at(vec3(x, high(x, z), z), f() * TAU, 1.6 + f() * 1.4)); }
    for _ in 0..60 { let (x, z) = (O.x + f() * 1500.0 - 750.0, O.z + f() * 740.0 - 370.0); towers.push(Instance::new(glam::Mat4::from_scale_rotation_translation(vec3(3.0, 14.0 + f() * 22.0, 3.0), turn(f() * TAU), vec3(x, high(x, z), z)))); }
    u.push(Upload::Set(SetKey(1), vec![(TREE, trees), (TOWER, towers)]));
    u
}
/// The game's sun crosses the sky in 300 s.
const SUN_SPEED: f32 = 0.0105;
fn sky(t: f32) -> Sky {
    let up = 0.09 + SUN_SPEED * t;
    Sky { zenith: vec3(0.10, 0.20, 0.44), horizon: vec3(0.80, 0.62, 0.45), sun: vec3(2.8, 2.0, 1.3), sun_dir: vec3(up.cos() * 0.6, up.sin(), up.cos() * 0.8).normalize(), night: 0.0, overcast: 0.0, rain: 0.0, snow: 0.0, mist: 0.0, flash: 0.0, wind: vec2(3.0, 1.0), aurora: 0.0 }
}
fn bmp(path: &str, w: u32, h: u32, p: &[u8]) {
    let row = (w * 3).next_multiple_of(4); let mut o = vec![];
    o.extend(b"BM"); o.extend((54 + row * h).to_le_bytes()); o.extend([0; 4]); o.extend(54u32.to_le_bytes()); o.extend(40u32.to_le_bytes()); o.extend(w.to_le_bytes()); o.extend(h.to_le_bytes()); o.extend([1, 0, 24, 0]); o.extend([0; 24]);
    for y in (0..h).rev() { let s = o.len(); for x in 0..w { let i = ((y * w + x) * 4) as usize; o.extend([p[i + 2], p[i + 1], p[i]]); } o.resize(s + row as usize, 0); }
    std::fs::create_dir_all("shots/gfx/jit").unwrap(); std::fs::write(path, o).unwrap();
}
/// How unlike two pictures are below the sky (the lower two thirds): the mean difference of a channel (of 255), and the
/// share of pixels that differ by more than 10. And the differences, eight times as bright, to look at.
fn unlike(a: &[u8], b: &[u8]) -> (f32, f32, Vec<u8>) {
    let (mut sum, mut big, mut n) = (0u64, 0u64, 0u64); let mut out = Vec::with_capacity(a.len()); let sky = a.len() / 4 / 3;
    for (i, (p, q)) in a.chunks(4).zip(b.chunks(4)).enumerate() {
        let d = (0..3).map(|k| p[k].abs_diff(q[k])).max().unwrap_or(0);
        if i >= sky { sum += d as u64; big += (d > 10) as u64; n += 1; }
        let v = (d as u32 * 8).min(255) as u8; out.extend([v, v, v, 255]);
    }
    (sum as f32 / n as f32, big as f32 / n as f32 * 100.0, out)
}
struct Stage { r: Renderer, up: Vec<Upload>, list: DrawList, none: DrawList }
impl Stage {
    fn draw(&mut self, t: f32, eye: Vec3, yaw: f32, fov: f32) {
        self.r.render(Frame { time: t, dt: 1.0 / 60.0, camera: Camera { eye, yaw, pitch: -0.36, roll: 0.0, fov, near: 0.1 }, sky: sky(t), sea: Sea { deep: vec3(0.012, 0.062, 0.12), calm: 1.0, murk: 1.0, glow: 0.0 },
            draws: &self.list, hand: &self.none, set_roots: &[], lights: &[], wakes: &[], ripples: &[], particles: &[], dry: &[], holes: &[], uploads: std::mem::take(&mut self.up), scope: 0.0, hurt: 0.0, dark: 0.0 });
    }
}

fn main() {
    let tag = std::env::args().nth(1).unwrap_or("now".into());
    let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
    d.backends = if std::env::var("FAS_GL").is_ok() { wgpu::Backends::GL } else if std::env::var("FAS_VK").is_ok() { wgpu::Backends::VULKAN } else { wgpu::Backends::DX12 };
    let instance = wgpu::Instance::new(d);
    let quality = match std::env::var("FAS_Q").as_deref() { Ok("low") => Quality::Low, Ok("medium") => Quality::Medium, Ok("ultra") => Quality::Ultra, _ => Quality::High };
    let size = (1280u32, 720u32);
    let mut r = block(Renderer::new(&instance, None, size, &models(), Settings { quality, dynamic: false, ..Default::default() })).expect("a renderer");
    println!("{} {quality:?}", r.adapter());
    let began = std::time::Instant::now(); let mut n = 0;
    loop { let t = std::time::Instant::now(); let w = r.warm(); n += 1; println!("warm {n}: to {w:.2} in {:.0} ms", t.elapsed().as_secs_f32() * 1e3); if w >= 1.0 { break; } }
    println!("ready to draw after {:.0} ms", began.elapsed().as_secs_f32() * 1e3);
    let mut s = Stage { r, up: world(), list: DrawList::default(), none: DrawList::default() };
    let dt = 1.0 / 60.0;
    let rest = O + vec3(0.0, 70.0, 0.0);
    let save = |s: &mut Stage, name: &str| { let p = s.r.pixels(); bmp(&format!("shots/gfx/jit/{tag}-{name}.bmp"), size.0, size.1, &p); p };

    // ── sun: the eye at rest ──
    for i in 0..40 { s.draw(i as f32 * dt, rest, 0.0, 1.2); }
    let mut last = save(&mut s, "sun0"); let (mut worst, mut all) = ((0.0f32, 0.0f32), vec![]); let mut before = last.clone(); let mut twice = vec![];
    for i in 40..64 {
        s.draw(i as f32 * dt, rest, 0.0, 1.2);
        let p = s.r.pixels(); let (mean, big, pic) = unlike(&last, &p);
        if mean >= worst.0 { worst = (mean, big); bmp(&format!("shots/gfx/jit/{tag}-sun-worst.bmp"), size.0, size.1, &pic); }
        if i > 40 { twice.push(unlike(&before, &p).0); }
        all.push(mean); before = last; last = p;
    }
    println!("sun   eye at rest, the sun climbing: mean change from each frame to the next: {}", all.iter().map(|b| format!("{b:.3}")).collect::<Vec<_>>().join(" "));
    println!("sun   worst pair: mean {:.3}, changed {:.3} %", worst.0, worst.1);
    // Shade that glides changes twice as much in two frames as in one; shade that flickers, no more in two than in one.
    let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
    println!("sun   change over two frames / over one: {:.2} (2 glides, 1 flickers); steadiness of the steps, least / most: {:.2}", mean(&twice) / mean(&all), all.iter().cloned().fold(f32::MAX, f32::min) / all.iter().cloned().fold(0.0, f32::max));

    // ── paths: the same moment and place by two ways ──
    let mut pics = vec![];
    for side in [-1.0f32, 1.0] {
        for i in 0..=90 { let left = (90 - i) as f32; s.draw(2.0 + i as f32 * dt, rest + vec3(side * left * 1.25, 0.0, side * left * 0.4), 0.3 * side * left / 90.0, 1.2 + 0.2 * left / 90.0); }
        pics.push(save(&mut s, if side < 0.0 { "path-a" } else { "path-b" }));
    }
    let (mean, big, pic) = unlike(&pics[0], &pics[1]); bmp(&format!("shots/gfx/jit/{tag}-path-diff.bmp"), size.0, size.1, &pic);
    println!("paths the same view flown to from two sides: mean {mean:.3}, changed {big:.3} %");

    // ── fly: two frames a step apart ──
    let fly = |i: usize| (O + vec3(-350.0 + i as f32 * 1.25, 70.0, 20.0), 1.2 + 0.25 * (i as f32 / 120.0).min(1.0));
    for i in 0..150 { let (e, f) = fly(i); s.draw(4.0 + i as f32 * dt, e, 0.0, f); if i == 148 { save(&mut s, "fly0"); } }
    save(&mut s, "fly1");
    let st = s.r.stats;
    println!("fly   {} draws, {} triangles; shadow maps {:?}; ground {:?}; models {:?}", st.draws, st.triangles, st.shadow, st.ground, st.models);
    let _ = Vec2::ZERO;
}
