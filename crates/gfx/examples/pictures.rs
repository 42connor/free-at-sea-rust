// Draws a test scene without a window, writes BMPs to shots/gfx and prints what it cost.
// `cargo run --profile fast -p fas_gfx --example pictures [-- name]`; FAS_GL=1 tries the GL backend (as WebGL2 would be) where it is built in.
use fas_draw::*;
use fas_gfx::{Quality, Renderer, Settings};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4, vec2, vec3};
use std::f32::consts::{PI, TAU};

fn block<T>(f: impl Future<Output = T>) -> T {
    let mut f = std::pin::pin!(f);
    let mut c = std::task::Context::from_waker(std::task::Waker::noop());
    loop { if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut c) { return v; } std::thread::yield_now(); }
}
#[derive(Default)]
struct Make { m: MeshData }
impl Make {
    fn face(&mut self, p: &[Vec3], c: Vec3, mat: Mat, sway: impl Fn(Vec3) -> f32, ao: f32) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]); let b = self.m.verts.len() as u32;
        self.m.verts.extend(p.iter().map(|q| Vertex::new(*q, n, c, mat).sway(sway(*q)).ao(ao)));
        for i in 2..p.len() as u32 { self.m.indices.extend([b, b + i - 1, b + i]); }
    }
    fn cube(&mut self, at: Vec3, half: Vec3, c: Vec3, mat: Mat) {
        for k in 0..3 { for s in [-1.0f32, 1.0] {
            let mut n = Vec3::ZERO; n[k] = s; let mut u = Vec3::ZERO; u[(k + 1) % 3] = 1.0; let v = n.cross(u);
            self.face(&[-u - v, u - v, u + v, v - u].map(|q| at + (n + q) * half), c, mat, |_| 0.0, 1.0);
        } }
    }
    fn ball(&mut self, at: Vec3, r: Vec3, n: i32, c: Vec3, mat: Mat) {
        let p = |i: i32, j: i32| { let (a, b) = (i as f32 / (n * 2) as f32 * TAU, j as f32 / n as f32 * PI); at + vec3(a.cos() * b.sin(), b.cos(), a.sin() * b.sin()) * r };
        for j in 0..n { for i in 0..n * 2 {
            let q = [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)];
            if j == 0 { self.face(&[q[0], q[2], q[3]], c, mat, |_| 0.0, 1.0) } else if j == n - 1 { self.face(&[q[0], q[1], q[2]], c, mat, |_| 0.0, 1.0) } else { self.face(&q, c, mat, |_| 0.0, 1.0) }
        } }
    }
}
fn made(f: impl Fn(&mut Make)) -> MeshData { let mut m = Make::default(); f(&mut m); m.m }

const CUBE: ModelId = ModelId(0); const TREE: ModelId = ModelId(10); const FISH: ModelId = ModelId(11); const BIRD: ModelId = ModelId(12); const JELLY: ModelId = ModelId(13);
const SCREW: ModelId = ModelId(14); const GRASS: ModelId = ModelId(15); const LAMP: ModelId = ModelId(16); const HUT: ModelId = ModelId(17); const FLAG: ModelId = ModelId(18); const WEED: ModelId = ModelId(19); const PLANK: ModelId = ModelId(20); const HAND: ModelId = ModelId(21);
fn models() -> Vec<Model> {
    let mats = [Mat::Matte, Mat::Sheen, Mat::Metal, Mat::Glass, Mat::Lamp, Mat::Glow, Mat::Leaf, Mat::Cloth, Mat::Weed];
    let paint = [0xB82A1F, 0x526B85, 0xD6A842, 0xBBDDE6, 0xFFE0A0, 0xFF8030, 0x4F8F33, 0xE8E1CC, 0x3D8033];
    let mut v = vec![Model { lods: vec![(made(|m| m.cube(Vec3::ZERO, Vec3::splat(0.5), hex(0xA87F4F), Mat::Matte)), 60.0), (made(|m| m.cube(Vec3::ZERO, Vec3::splat(0.5), hex(0x998C78), Mat::Matte)), 600.0)] }];
    for (m, c) in mats.into_iter().zip(paint) { v.push(Model::single(made(|b| b.ball(Vec3::ZERO, Vec3::ONE, 10, hex(c), m)), 400.0)); }
    let tree = |n: i32| made(|b| {
        b.cube(vec3(0.0, 1.5, 0.0), vec3(0.14, 1.5, 0.14), hex(0x7A5A38), Mat::Matte);
        for (p, r, c) in [(vec3(0.0, 4.0, 0.0), 1.5, 0x21612A), (vec3(0.9, 3.3, 0.4), 1.0, 0x3D8033), (vec3(-0.8, 3.4, -0.5), 1.1, 0x4F8F33), (vec3(0.1, 5.0, -0.2), 0.9, 0x6FA33C)] { b.ball(p, Vec3::splat(r), n, hex(c), Mat::Leaf); }
        for v in &mut b.m.verts { if v.kind[0] == Mat::Leaf as u8 { v.kind[1] = (v.pos[1] * 22.0) as u8; v.color[3] = (110.0 + v.pos[1] * 26.0) as u8; } }
    });
    v.push(Model { lods: vec![(tree(6), 40.0), (tree(4), 120.0), (tree(3), 700.0)] });
    v.push(Model::single(made(|b| { b.ball(Vec3::ZERO, vec3(1.0, 0.35, 0.16), 8, hex(0xF28529), Mat::Sheen); b.cube(vec3(-1.15, 0.0, 0.0), vec3(0.2, 0.32, 0.02), hex(0xC2525E), Mat::Sheen); b.cube(vec3(0.75, 0.1, 0.12), Vec3::splat(0.04), hex(0x101010), Mat::Sheen); }), 120.0));
    v.push(Model::single(made(|b| {
        b.ball(Vec3::ZERO, vec3(0.4, 0.1, 0.1), 5, hex(0xEDEDE6), Mat::Matte);
        for s in [-1.0f32, 1.0] { for k in 0..6 { let (a, c) = (k as f32 * 0.2, (k + 1) as f32 * 0.2); for f in [false, true] { let mut q = [vec3(0.18 - a * 0.1, 0.03, a * s), vec3(0.18 - c * 0.1, 0.03, c * s), vec3(-0.18 - c * 0.1, 0.03, c * s), vec3(-0.18 - a * 0.1, 0.03, a * s)]; if f { q.reverse(); } b.face(&q, hex(if k > 4 { 0x1A1C21 } else { 0xEDEDE6 }), Mat::Matte, |_| 0.0, 1.0); } } }
    }), 300.0));
    v.push(Model::single(made(|b| { b.ball(Vec3::ZERO, vec3(0.6, 0.45, 0.6), 8, hex(0xB86BD9), Mat::Glow); for k in 0..6 { let a = k as f32; b.cube(vec3(a.cos() * 0.35, -0.8, a.sin() * 0.35), vec3(0.02, 0.5, 0.02), hex(0xF2737F), Mat::Glow); } }), 200.0));
    v.push(Model::single(made(|b| { b.ball(Vec3::ZERO, vec3(0.25, 0.12, 0.12), 5, hex(0xD6A842), Mat::Metal); for k in 0..3 { let a = k as f32 * TAU / 3.0; b.cube(vec3(0.0, a.cos() * 0.4, a.sin() * 0.4), vec3(0.03, 0.08 + 0.2 * a.cos().abs(), 0.08 + 0.2 * a.sin().abs()), hex(0xD6A842), Mat::Metal); } }), 200.0));
    v.push(Model { lods: vec![(made(|b| for k in 0..5 { let a = k as f32 * 1.3; let d = vec3(a.cos(), 0.0, a.sin()); let o = d * 0.12; let w = vec3(-d.z, 0.0, d.x) * 0.035; b.face(&[o - w, o + w, o + d * 0.12 + Vec3::Y * 0.55], hex(0x5E8F3A), Mat::Leaf, |p| p.y, 0.9); }), 45.0), (made(|b| for k in 0..2 { let a = k as f32 * 1.6; let d = vec3(a.cos(), 0.0, a.sin()); b.face(&[-d * 0.12, d * 0.12, Vec3::Y * 0.5], hex(0x5E8F3A), Mat::Leaf, |p| p.y, 0.9); }), 110.0)] });
    v.push(Model::single(made(|b| { b.cube(vec3(0.0, 1.3, 0.0), vec3(0.05, 1.3, 0.05), hex(0x3A4B5D), Mat::Metal); b.ball(vec3(0.0, 2.75, 0.0), Vec3::splat(0.17), 5, hex(0xFFD9A0), Mat::Lamp); }), 300.0));
    v.push(Model::single(made(|b| {
        for (p, h, c) in [(vec3(0.0, 0.1, 0.0), vec3(2.6, 0.1, 2.2), 0xA87F4F), (vec3(-2.3, 1.5, 0.0), vec3(0.08, 1.3, 2.0), 0xC7BDA8), (vec3(0.0, 1.5, -1.95), vec3(2.3, 1.3, 0.08), 0xC7BDA8), (vec3(0.0, 0.65, 1.95), vec3(2.3, 0.45, 0.08), 0xC7BDA8), (vec3(0.0, 2.6, 1.95), vec3(2.3, 0.2, 0.08), 0xC7BDA8), (vec3(0.0, 2.9, 0.0), vec3(2.8, 0.1, 2.5), 0xB8543A)] { b.cube(p, h, hex(c), Mat::Matte); }
        b.cube(vec3(0.0, 1.75, 1.95), vec3(2.2, 0.65, 0.02), hex(0xBBDDE6), Mat::Glass);
        b.cube(vec3(0.0, 2.6, 0.0), vec3(0.12, 0.12, 0.12), hex(0xFFD9A0), Mat::Lamp);
    }), 400.0));
    v.push(Model::single(made(|b| { b.cube(vec3(0.0, 2.0, 0.0), vec3(0.05, 2.0, 0.05), hex(0x998C78), Mat::Matte); for k in 0..10 { let (a, c) = (k as f32 * 0.2, (k + 1) as f32 * 0.2); b.face(&[vec3(a, 3.0, 0.0), vec3(c, 3.0, 0.0), vec3(c, 4.0, 0.0), vec3(a, 4.0, 0.0)], hex(if k % 4 < 2 { 0xE8E1CC } else { 0xB82A1F }), Mat::Cloth, |p| p.x * 0.5, 1.0); } }), 300.0));
    v.push(Model::single(made(|b| for k in 0..7 { let (a, c) = (k as f32 * 0.4, (k + 1) as f32 * 0.4); b.face(&[vec3(-0.12, a, 0.0), vec3(0.12, a, 0.0), vec3(0.12, c, 0.0), vec3(-0.12, c, 0.0)], hex(0x3D8033), Mat::Weed, |p| p.y / 2.8, 1.0); }), 120.0));
    v.push(Model::single(made(|b| b.cube(Vec3::ZERO, vec3(1.0, 0.06, 0.14), hex(0xC49A68), Mat::Matte)), 200.0));
    v.push(Model::single(made(|b| { b.cube(vec3(-0.1, 0.0, 0.0), vec3(0.22, 0.04, 0.045), hex(0xC98B65), Mat::Matte); b.cube(vec3(0.15, 0.08, 0.0), vec3(0.03, 0.22, 0.03), hex(0x6B7580), Mat::Metal); b.cube(vec3(0.2, 0.3, 0.0), vec3(0.12, 0.05, 0.03), hex(0x9AA4AD), Mat::Metal); }), 10.0));
    v
}
fn high(x: f32, z: f32) -> f32 { 5.0 * (-(x * x + z * z) / 2600.0).exp() * (1.0 + 0.25 * (x * 0.13).sin() * (z * 0.11).cos()) - 2.6 + 0.25 * (x * 0.31).sin() * (z * 0.27).sin() }
fn chunk(cx: i32, cz: i32) -> Upload {
    const S: f32 = 32.0; let n = 32; let o = vec3(cx as f32 * S, 0.0, cz as f32 * S); let mut b = Make::default();
    let p = |i: i32, j: i32| { let (x, z) = (i as f32 * S / n as f32, j as f32 * S / n as f32); vec3(x, high(x + o.x, z + o.z) - if x + o.x > 40.0 { 2.0 } else { 0.0 }, z) };
    for i in 0..n { for j in 0..n { for t in [[p(i, j), p(i, j + 1), p(i + 1, j + 1)], [p(i, j), p(i + 1, j + 1), p(i + 1, j)]] {
        let y = (t[0].y + t[1].y + t[2].y) / 3.0; let c = if y > 1.1 { hex(0x6B8F45) } else if y > -0.3 { hex(0xDBC79A) } else { hex(0xB8A47A) };
        b.face(&t, c * (0.93 + 0.14 * ((i * 7 + j * 13) % 5) as f32 / 5.0), Mat::Matte, |_| 0.0, 1.0);
    } } }
    Upload::Chunk(ChunkKey { lod: 0, x: cx, z: cz }, ChunkMesh { origin: o, mesh: b.m })
}
struct Roll(u32);
impl Roll { fn f(&mut self) -> f32 { self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223); (self.0 >> 8) as f32 / (1 << 24) as f32 } }
fn world() -> Vec<Upload> {
    let mut u: Vec<_> = (-3..3).flat_map(|x| (-3..3).map(move |z| chunk(x, z))).collect();
    let mut r = Roll(7); let mut grass = vec![]; let mut trees = vec![]; let mut weed = vec![];
    for _ in 0..9000 { let (x, z) = (r.f() * 120.0 - 60.0, r.f() * 120.0 - 60.0); let y = high(x, z); let i = Instance::at(vec3(x, y, z), r.f() * TAU, 0.7 + r.f() * 0.6); if y > 1.2 { grass.push(i.tinted(Vec3::ONE * (0.75 + 0.25 * r.f()))); } else if y < -1.5 && r.f() > 0.6 { weed.push(i); } }
    for _ in 0..240 { let (x, z) = (r.f() * 110.0 - 55.0, r.f() * 110.0 - 55.0); let y = high(x, z); if y > 1.0 && vec2(x + 2.0, z - 8.0).length() > 13.0 { trees.push(Instance::at(vec3(x, y, z), r.f() * TAU, 0.8 + r.f() * 0.5)); } }
    u.push(Upload::Set(SetKey(1), vec![(GRASS, grass), (TREE, trees), (WEED, weed)]));
    // A raft that rides the swell: many planks, a hut.
    let planks = (0..60).map(|i| Instance::at(vec3((i % 4) as f32 * 2.05 - 3.1, 0.0, (i / 4) as f32 * 0.3 - 2.1), 0.0, 1.0)).collect();
    u.push(Upload::Set(SetKey(2), vec![(PLANK, planks), (HUT, vec![Instance::new(Mat4::from_scale_rotation_translation(Vec3::splat(0.7), Quat::IDENTITY, vec3(-0.5, 0.1, 0.0)))]), (LAMP, vec![Instance::at(vec3(3.2, 0.0, 1.5), 0.0, 1.0)])]));
    u
}
#[derive(Clone, Copy, PartialEq)]
enum Time { Day, Low, Night, Storm }
fn sky(t: Time) -> Sky {
    let day = Sky { zenith: vec3(0.07, 0.22, 0.52), horizon: vec3(0.56, 0.72, 0.88), sun: vec3(2.5, 2.4, 2.2), sun_dir: vec3(0.45, 0.72, 0.5).normalize(), night: 0.0, overcast: 0.1, rain: 0.0, snow: 0.0, mist: 0.0, flash: 0.0, wind: vec2(5.0, 2.0), aurora: 0.0 };
    match t {
        Time::Day => day,
        Time::Low => Sky { zenith: vec3(0.12, 0.16, 0.36), horizon: vec3(0.95, 0.50, 0.28), sun: vec3(2.6, 1.35, 0.6), sun_dir: vec3(0.85, 0.17, 0.45).normalize(), night: 0.15, ..day },
        Time::Night => Sky { zenith: vec3(0.004, 0.008, 0.026), horizon: vec3(0.016, 0.028, 0.058), sun: vec3(0.10, 0.14, 0.24), sun_dir: vec3(-0.4, 0.7, 0.4).normalize(), night: 1.0, ..day },
        Time::Storm => Sky { zenith: vec3(0.10, 0.13, 0.17), horizon: vec3(0.28, 0.33, 0.38), sun: vec3(0.5, 0.5, 0.5), overcast: 1.0, rain: 1.0, wind: vec2(18.0, 6.0), ..day },
    }
}
struct Shot { name: &'static str, eye: Vec3, look: Vec3, time: Time, fov: f32, over: Vec3, hand: bool }
fn things(t: f32) -> (DrawList, DrawList) {
    let (mut l, mut h) = (DrawList::default(), DrawList::default());
    let at = |x: f32, z: f32, up: f32| vec3(x, high(x, z) + up, z);
    for k in 0..9u16 { l.push(ModelId(1 + k), Instance::at(at(-11.0 + k as f32 * 2.4, 6.0, 1.0), 0.0, 0.9)); }
    for (k, a) in [Anim::None, Anim::Swim, Anim::Fluke].into_iter().enumerate() { l.push(FISH, Instance::at(at(-9.0 + k as f32 * 3.0, 10.0, 1.6), 0.4, 1.0).anim(a, 0.9, t * 6.0)); }
    for k in 0..3 { l.push(BIRD, Instance::at(at(1.0 + k as f32 * 2.4, 10.0, 2.0 + k as f32 * 0.3), 0.6, 1.0).anim(Anim::Flap, 0.9, t * 7.0 + k as f32 * 1.6)); }
    l.push(JELLY, Instance::at(at(8.0, 10.0, 1.8), 0.0, 1.0).anim(Anim::Pulse, 1.0, t * 3.0));
    l.push(SCREW, Instance::at(at(10.0, 10.0, 1.4), 0.8, 1.2).anim(Anim::SpinX, 0.1, 0.0)); l.push(SCREW, Instance::at(at(12.0, 10.0, 1.4), 0.8, 1.2).anim(Anim::SpinY, 0.1, 0.0));
    l.push(HUT, Instance::at(at(-4.0, -3.0, 0.0), 0.15, 1.0)); l.push(FLAG, Instance::at(at(4.0, 1.0, 0.0), 0.5, 1.0));
    l.push(LAMP, Instance::at(at(1.0, 3.0, 0.0), 0.0, 1.0));
    for (k, f) in [GHOST, REFUSED, LIT, 0].into_iter().enumerate() { l.push(CUBE, Instance::at(at(5.0 + k as f32 * 2.0, 2.5, 0.8), 0.3, 1.2).flag(f).alpha(if f == 0 { 0.5 } else { 1.0 })); }
    l.push(HUT, Instance::at(at(12.0, -2.0, 0.0), 0.4, 0.8).flag(GHOST));
    // Two that shine of themselves, the one faintly.
    l.push(CUBE, Instance::at(at(-7.0, 7.0, 0.8), 0.3, 1.0).tinted(vec3(0.3, 1.0, 0.8)).glow(0.6)); l.push(FISH, Instance::at(at(-5.0, 7.0, 1.2), 0.4, 1.0).glow(0.15));
    // A mirrored copy: its faces must not turn inside out.
    l.push(HUT, Instance::new(Mat4::from_scale_rotation_translation(vec3(-0.6, 0.6, 0.6), Quat::IDENTITY, at(-12.0, -1.0, 0.0))));
    for k in 0..40 { l.push(CUBE, Instance::at(vec3(40.0 + k as f32 * 8.0, 0.5, 30.0 - k as f32 * 2.0), k as f32, 3.0)); }
    h.push(HAND, Instance::new(Mat4::from_translation(vec3(0.5, -0.22, 0.22))));
    (l, h)
}
fn bmp(path: &str, w: u32, h: u32, p: &[u8]) {
    let row = (w * 3).next_multiple_of(4); let mut o = vec![];
    o.extend(b"BM"); o.extend((54 + row * h).to_le_bytes()); o.extend([0; 4]); o.extend(54u32.to_le_bytes()); o.extend(40u32.to_le_bytes()); o.extend(w.to_le_bytes()); o.extend(h.to_le_bytes()); o.extend([1, 0, 24, 0]); o.extend([0; 24]);
    for y in (0..h).rev() { let s = o.len(); for x in 0..w { let i = ((y * w + x) * 4) as usize; o.extend([p[i + 2], p[i + 1], p[i]]); } o.resize(s + row as usize, 0); }
    std::fs::create_dir_all("shots/gfx").unwrap(); std::fs::write(path, o).unwrap();
}
fn raft(t: f32) -> Mat4 { let y = fas_gfx::globals::swell(62.0, 44.0, t, 1.0); Mat4::from_rotation_translation(Quat::from_rotation_y(-0.5) * Quat::from_rotation_z(0.03 * (t * 0.7).sin()), vec3(62.0, y + 0.35, 44.0)) }

fn main() {
    let only = std::env::args().nth(1);
    let gl = std::env::var("FAS_GL").is_ok();
    let vulkan = std::env::var("FAS_VK").is_ok();
    let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
    d.backends = if gl { wgpu::Backends::GL } else if vulkan { wgpu::Backends::VULKAN } else { wgpu::Backends::DX12 };
    d.flags = if only.as_deref() == Some("speed") { wgpu::InstanceFlags::empty() } else { wgpu::InstanceFlags::debugging() };
    let instance = wgpu::Instance::new(d);
    let quality = match std::env::var("FAS_Q").as_deref() { Ok("low") => Quality::Low, Ok("medium") => Quality::Medium, Ok("ultra") => Quality::Ultra, _ => Quality::High };
    let size = (1600u32, 900u32);
    let mut r = block(Renderer::new(&instance, None, size, &models(), Settings { quality, dynamic: false, ..Default::default() })).expect("a renderer");
    println!("{} {quality:?}", r.adapter());
    loop { let t = std::time::Instant::now(); let w = r.warm(); println!("warm {w} in {:.0} ms", t.elapsed().as_secs_f32() * 1e3); if w >= 1.0 { break; } }
    let mut uploads = world();
    let tag = format!("{}{}", if gl { "gl-" } else if vulkan { "vk-" } else { "" }, if quality == Quality::High { String::new() } else { format!("{quality:?}-").to_lowercase() });
    let front = (vec3(-1.0, 7.0, 21.0), vec3(0.0, 2.6, 4.0));
    let shots = [
        Shot { name: "day", eye: front.0, look: front.1, time: Time::Day, fov: 1.0, over: Vec3::ZERO, hand: true },
        Shot { name: "low", eye: front.0, look: front.1, time: Time::Low, fov: 1.0, over: Vec3::ZERO, hand: false },
        Shot { name: "night", eye: front.0, look: front.1, time: Time::Night, fov: 1.0, over: Vec3::ZERO, hand: true },
        Shot { name: "storm", eye: front.0, look: front.1, time: Time::Storm, fov: 1.0, over: Vec3::ZERO, hand: false },
        Shot { name: "wide", eye: vec3(-48.0, 16.0, 52.0), look: vec3(0.0, 0.0, 0.0), time: Time::Day, fov: 1.1, over: Vec3::ZERO, hand: false },
        Shot { name: "raft", eye: vec3(70.0, 3.4, 51.0), look: vec3(61.0, 1.0, 43.0), time: Time::Day, fov: 1.1, over: Vec3::ZERO, hand: false },
        Shot { name: "under", eye: vec3(70.0, -1.3, 50.0), look: vec3(61.0, -0.9, 42.0), time: Time::Day, fov: 1.1, over: Vec3::ZERO, hand: false },
        Shot { name: "grass", eye: vec3(16.0, 4.6, -10.0), look: vec3(0.0, 3.0, -18.0), time: Time::Day, fov: 1.1, over: Vec3::ZERO, hand: true },
        Shot { name: "scope", eye: front.0, look: vec3(-4.0, 3.5, -3.0), time: Time::Day, fov: 0.25, over: vec3(1.0, 0.0, 0.0), hand: false },
        Shot { name: "hurt", eye: front.0, look: front.1, time: Time::Day, fov: 1.0, over: vec3(0.0, 0.8, 0.35), hand: false },
    ];
    let lights_at = |x: f32, z: f32, up: f32| vec3(x, high(x, z) + up, z);
    let (mut t, mut frames) = (20.0, 0usize);
    for s in &shots {
        if only.as_deref().is_some_and(|o| o != s.name && o != "all") { continue; }
        for _ in 0..8 {
            t += 1.0 / 60.0;
            let (list, hand) = things(t); let none = DrawList::default();
            let roots = [(SetKey(2), raft(t))];
            let lamp = raft(t).transform_point3(vec3(3.2, 2.75, 1.5));
            let k = sky(s.time).night;
            let lights = [Light { pos: lights_at(1.0, 3.0, 2.75), reach: 14.0, color: vec3(3.0, 1.9, 0.9) * k }, Light { pos: lights_at(-4.0, -3.0, 2.4), reach: 9.0, color: vec3(2.4, 1.5, 0.7) * k }, Light { pos: lamp, reach: 12.0, color: vec3(3.0, 1.9, 0.9) * k }];
            let d = s.look - s.eye;
            if only.as_deref() == Some("all") {   // Change the size and the settings under way, then change them back.
                let q = [Quality::Low, Quality::Ultra, Quality::Medium][frames % 3]; frames += 1;
                r.resize([(640, 360), (1, 1), (0, 0), (1921, 1081)][frames % 4]); r.set(Settings { quality: q, dynamic: false, ..Default::default() });
                r.render(Frame { time: t, dt: 1.0 / 60.0, camera: Camera { eye: s.eye, yaw: 0.0, pitch: 0.0, roll: 0.2, fov: 1.0, near: 0.1 }, sky: sky(s.time), sea: Sea { deep: vec3(0.012, 0.062, 0.12), calm: 1.0, murk: 1.0, glow: 0.2 }, draws: &list, hand: &hand, set_roots: &roots, lights: &lights, wakes: &[], ripples: &[], particles: &[], dry: &[], holes: &[], uploads: vec![], scope: 0.0, hurt: 0.0, dark: 0.0 });
                r.resize(size); r.set(Settings { quality, dynamic: false, ..Default::default() });
            }
            r.render(Frame {
                time: t, dt: 1.0 / 60.0, camera: Camera { eye: s.eye, yaw: d.z.atan2(d.x), pitch: (d.y / d.length()).asin(), roll: 0.0, fov: s.fov, near: 0.1 }, sky: sky(s.time),
                sea: Sea { deep: vec3(0.012, 0.062, 0.12) * if k > 0.5 { 0.12 } else { 1.0 }, calm: if s.time == Time::Storm { 2.5 } else { 1.0 }, murk: 1.0, glow: 0.2 },
                draws: &list, hand: if s.hand { &hand } else { &none }, set_roots: &roots, lights: if k > 0.05 { &lights } else { &[] }, wakes: &[], ripples: &[],
                particles: &[Particle { pos: vec3(1.0, 4.0, 4.0), size: 0.2, color: Vec4::new(1.0, 0.6, 0.2, 1.0), kind: Puff::Spark, vel: Vec3::ZERO }], dry: &[], holes: &[], uploads: std::mem::take(&mut uploads), scope: s.over.x, hurt: s.over.y, dark: s.over.z,
            });
        }
        let p = r.pixels(); bmp(&format!("shots/gfx/{tag}{}.bmp", s.name), size.0, size.1, &p);
        println!("{:8} {:?}", s.name, r.stats);
    }
    if only.is_some_and(|o| o != "speed") { return; }
    // Twenty thousand loose copies, all moving, on top of the rest.
    let mut q = Roll(3); let mut list = DrawList::default(); let hand = DrawList::default();
    for i in 0..20000 { let (a, d) = (q.f() * TAU, 8.0 + q.f() * 160.0); let m = [CUBE, FISH, TREE, SCREW][i % 4]; list.push(m, Instance::at(vec3(a.cos() * d, 2.0 + q.f() * 20.0, a.sin() * d), q.f() * TAU, 0.5 + q.f() * 0.4).anim(if m == FISH { Anim::Swim } else { Anim::None }, 0.8, q.f() * 6.0)); }
    let (mut cpu, mut gpu, n) = (vec![], vec![], 240);
    r.render_still(&list, &hand, &mut uploads, n, &mut cpu, &mut gpu);
    cpu.sort_by(f32::total_cmp); gpu.sort_by(f32::total_cmp);
    println!("20k moving copies at {size:?}: CPU {:.2} ms (best), {:.2} (median), {:.2} (95th); GPU {:.2} (best), {:.2} ms; {:?}", cpu[0], cpu[n / 2], cpu[n * 95 / 100], gpu[0], gpu[n / 2], r.stats);
    let p = r.pixels(); bmp(&format!("shots/gfx/{tag}speed.bmp"), size.0, size.1, &p);
}
trait Still { fn render_still(&mut self, l: &DrawList, h: &DrawList, u: &mut Vec<Upload>, n: usize, cpu: &mut Vec<f32>, gpu: &mut Vec<f32>); }
impl Still for Renderer {
    fn render_still(&mut self, l: &DrawList, h: &DrawList, u: &mut Vec<Upload>, n: usize, cpu: &mut Vec<f32>, gpu: &mut Vec<f32>) {
        for i in 0..n + 30 {
            let t = i as f32 / 60.0; let roots = [(SetKey(2), raft(t))]; let w = Vec2::new(5.0, 2.0);
            let began = std::time::Instant::now();
            self.render(Frame { time: t, dt: 1.0 / 60.0, camera: Camera { eye: vec3(0.0, 9.0, 0.0), yaw: t * 0.5, pitch: -0.05, roll: 0.0, fov: 1.1, near: 0.1 }, sky: Sky { wind: w, ..sky(Time::Day) }, sea: Sea { deep: vec3(0.012, 0.062, 0.12), calm: 1.0, murk: 1.0, glow: 0.0 }, draws: l, hand: h, set_roots: &roots, lights: &[], wakes: &[], ripples: &[], particles: &[], dry: &[], holes: &[], uploads: std::mem::take(u), scope: 0.0, hurt: 0.0, dark: 0.0 });
            let ms = began.elapsed().as_secs_f32() * 1e3;
            std::thread::sleep(std::time::Duration::from_millis(6));
            if i >= 30 { cpu.push(ms); gpu.push(self.stats.gpu_ms); }
        }
    }
}
