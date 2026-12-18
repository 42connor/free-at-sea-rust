//! Puts a `fas_draw::Frame` on the screen with wgpu: WebGPU, WebGL2, or a native GPU without a window (for pictures in tests).
//! Owners: GFX (this file, opaque, shadows, culling, post, quality) and SEA-SKY (atmos.rs: sky, clouds, ocean, underwater, particles, precipitation and their shaders).
//!
//! A frame: shadow maps, everything solid and the sky, a copy of that picture and its depth, shade in corners, then over
//! it the sea and what is in the air, glass, ghosts, the hand; then bloom, and to the screen.
use bytemuck::Zeroable;
use fas_draw::{Frame, Instance, Model, Upload};
use glam::{Mat4, Vec3, Vec4};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
pub mod globals;
pub mod atmos;
mod cull;
mod ground;
mod pace;
mod scene;
mod shadows;
mod targets;
use cull::{Draw, Draws, View};
use globals::{Eye, Globals};
use scene::{Root, Scene};
use targets::{Layouts, Needs, Pipes, Targets, Tier, tier};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Quality { Low, Medium, High, Ultra }
#[derive(Clone, Copy, Debug)]
pub struct Settings { pub quality: Quality, /// Scale of the scene's pixels, 0.4 to 1; the dynamic resolution moves below it.
    pub scale: f32, pub dynamic: bool, pub shadows: bool, pub bloom: bool, pub ao: bool }
impl Default for Settings { fn default() -> Self { Self { quality: Quality::High, scale: 1.0, dynamic: true, shadows: true, bloom: true, ao: true } } }
/// `cpu_ms` is 0 in a browser (no clock here); `gpu_ms` is 0 where the GPU cannot be timed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats { pub draws: u32, pub triangles: u32, pub instances: u32, pub gpu_ms: f32, pub cpu_ms: f32, pub scale: f32, pub vram_mb: f32,
    /// Where the draws and triangles above went. The three shadow maps, near to far: noughts on a frame that keeps the last one.
    pub shadow: [Pass; 3], /// The ground, and everything else solid.
    pub ground: Pass, pub models: Pass, pub glass: Pass, pub ghosts: Pass, pub hand: Pass }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pass { pub draws: u32, pub triangles: u32 }

struct Gpu { device: wgpu::Device, queue: wgpu::Queue, layouts: Layouts, hdr: wgpu::TextureFormat, /// WebGL2.
    plain: bool, max_tex: u32 }
impl Gpu {
    fn ctx(&self, samples: u32) -> atmos::Ctx<'_> { atmos::Ctx { device: &self.device, queue: &self.queue, globals: &self.layouts.globals, hdr: self.hdr, samples, plain: self.plain } }
    fn buffer(&self, label: &str, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer { self.device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }) }
}
enum Screen { Surface(wgpu::Surface<'static>, wgpu::SurfaceConfiguration), Texture(wgpu::Texture) }
/// Where the shadows are drawn, and the group 0 that reads them.
struct Shade { layers: Vec<wgpu::TextureView>, group: wgpu::BindGroup, texels: u32 }
struct Clock { set: wgpu::QuerySet, resolve: wgpu::Buffer, /// 0 free, 1 being read, 2 to be looked at.
    slots: Vec<(wgpu::Buffer, Arc<AtomicU8>)>, period: f32 }

/// What post.wgsl's `Post` is.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Post { lens: Vec4, over: Vec4, out: Vec4, look: Vec4 }

pub struct Renderer {
    size: (u32, u32), pub stats: Stats,
    gpu: Gpu, info: String, lost: Arc<AtomicBool>, screen: Screen, out: wgpu::TextureFormat, settings: Settings, tier: Tier,
    /// These three are made by `warm`, a part at a call; of the pipelines only what a first picture needs, the others
    /// by `render`, a frame at a time, unless `held` says they are being compiled elsewhere just now.
    pipes: Option<Pipes>, atmos: Option<atmos::Atmos>, noisy: bool, held: Arc<AtomicBool>, waited: u32,
    targets: Targets, shade: Shade,
    scene: Scene, draws: Draws, shadows: shadows::Shadows, pending: VecDeque<Upload>,
    globals: Box<Globals>, globals_buf: wgpu::Buffer, post_buf: wgpu::Buffer, black: wgpu::TextureView, noise: wgpu::TextureView, noise_tex: wgpu::Texture, samplers: [wgpu::Sampler; 3],
    model_verts: wgpu::Buffer, model_indices: wgpu::Buffer, stream: wgpu::Buffer, roots: Vec<Root>, root_buf: wgpu::Buffer, root_group: wgpu::BindGroup, folds: [wgpu::TextureView; 3], fold_bytes: u64, cast_buf: wgpu::Buffer, cast_group: wgpu::BindGroup,
    clock: Option<Clock>, pace: pace::Pace, count: u32,
}

const CAST_STEP: u64 = 256;
fn noise_texture(g: &Gpu) -> wgpu::Texture {
    g.device.create_texture(&wgpu::TextureDescriptor { label: Some("noise"), size: wgpu::Extent3d { width: 256, height: 256, depth_or_array_layers: 1 }, mip_level_count: 9, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: None })
}
fn fill_noise(g: &Gpu, t: &wgpu::Texture) {
    let mut level = atmos::Atmos::noise(); level.resize(256 * 256 * 4, 128);
    let mut n = 256usize;
    for mip in 0..9 {
        g.queue.write_texture(wgpu::TexelCopyTextureInfo { texture: t, mip_level: mip, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All }, &level, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(n as u32 * 4), rows_per_image: None }, wgpu::Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: 1 });
        if n == 1 { break; }
        let h = n / 2;
        level = (0..h * h * 4).map(|i| { let (x, y, c) = (i / 4 % h, i / 4 / h, i % 4); let at = |dx: usize, dy: usize| level[((y * 2 + dy) * n + x * 2 + dx) * 4 + c] as u32; ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8 }).collect();
        n = h;
    }
}
fn shade(g: &Gpu, texels: u32, globals: &wgpu::Buffer, noise: &wgpu::TextureView, s: &[wgpu::Sampler; 3]) -> Shade {
    let n = texels.max(1);
    let t = g.device.create_texture(&wgpu::TextureDescriptor { label: Some("shadows"), size: wgpu::Extent3d { width: n, height: n, depth_or_array_layers: 3 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: targets::SHADE, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[], texture_binding_view_dimension: None });
    let view = |dimension, base_array_layer, array_layer_count| t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(dimension), base_array_layer, array_layer_count: Some(array_layer_count), ..Default::default() });
    let all = view(wgpu::TextureViewDimension::D2Array, 0, 3);
    let group = g.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("globals"), layout: &g.layouts.globals, entries: &[
        wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&all) }, wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&s[0]) },
        wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(noise) }, wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&s[1]) }, wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(&s[2]) }] });
    Shade { layers: (0..3).map(|i| view(wgpu::TextureViewDimension::D2, i, 1)).collect(), group, texels }
}
/// Numbers in rows of 2048, as solid.wgsl's `fold_at` finds them.
fn table<T: bytemuck::Pod>(g: &Gpu, label: &str, list: &[T], format: wgpu::TextureFormat) -> wgpu::Texture {
    const W: usize = 2048;
    let mut all = list.to_vec(); all.resize(list.len().max(1).next_multiple_of(W).min(W * g.max_tex as usize), T::zeroed());
    let size = wgpu::Extent3d { width: W as u32, height: (all.len() / W) as u32, depth_or_array_layers: 1 };
    let t = g.device.create_texture(&wgpu::TextureDescriptor { label: Some(label), size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: None });
    g.queue.write_texture(t.as_image_copy(), bytemuck::cast_slice(&all), wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some((W * size_of::<T>()) as u32), rows_per_image: None }, size);
    t
}
fn root_group(g: &Gpu, b: &wgpu::Buffer, folds: &[wgpu::TextureView; 3]) -> wgpu::BindGroup {
    g.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("roots"), layout: &g.layouts.root, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: b, offset: 0, size: wgpu::BufferSize::new(64) }) },
        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&folds[0]) }, wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&folds[1]) }, wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&folds[2]) }] })
}

impl Renderer {
    /// For a canvas (or a window): the surface is made by the caller from `instance`. `None`: no screen, drawn into a texture that `pixels` reads.
    pub async fn new(instance: &wgpu::Instance, surface: Option<wgpu::Surface<'static>>, size: (u32, u32), models: &[Model], settings: Settings) -> Result<Self, String> {
        use wgpu::{BufferUsages as U, Features as Fe, TextureFormat as F};
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: surface.as_ref(), ..Default::default() }).await.map_err(|e| format!("no graphics adapter: {e}"))?;
        let about = adapter.get_info();
        let plain = about.backend == wgpu::Backend::Gl;
        let can = adapter.limits();
        let limits = if plain { wgpu::Limits::downlevel_webgl2_defaults().using_resolution(can.clone()) } else if wgpu::Limits::default().check_limits(&can) { wgpu::Limits::default().using_resolution(can.clone()) } else { can.clone() };
        let features = adapter.features() & (Fe::TIMESTAMP_QUERY | Fe::RG11B10UFLOAT_RENDERABLE);
        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor { label: Some("free at sea"), required_features: features, required_limits: limits.clone(), ..Default::default() }).await.map_err(|e| format!("no graphics device: {e}"))?;
        let lost = Arc::new(AtomicBool::new(false));
        { let lost = lost.clone(); device.set_device_lost_callback(move |_, _| lost.store(true, Ordering::Relaxed)); }
        let max_tex = limits.max_texture_dimension_2d;
        // Eleven bits a colour are enough for light, and half the memory.
        let small = features.contains(Fe::RG11B10UFLOAT_RENDERABLE);
        let as_color = plain.then(|| if adapter.get_texture_format_features(F::R32Float).allowed_usages.contains(wgpu::TextureUsages::RENDER_ATTACHMENT) { F::R32Float } else { F::Rgba16Float });
        let gpu = Gpu { layouts: Layouts::new(&device, as_color), device, queue, hdr: if small { F::Rg11b10Ufloat } else { F::Rgba16Float }, plain, max_tex };
        let size = (size.0.clamp(1, max_tex), size.1.clamp(1, max_tex));
        let (screen, out) = match surface {
            Some(s) => {
                let caps = s.get_capabilities(&adapter);
                let format = caps.formats.iter().copied().find(|f| matches!(f, F::Bgra8Unorm | F::Rgba8Unorm)).or(caps.formats.iter().copied().find(|f| matches!(f, F::Bgra8UnormSrgb | F::Rgba8UnormSrgb))).or(caps.formats.first().copied()).ok_or("this screen takes no picture")?;
                let mut c = s.get_default_config(&adapter, size.0, size.1).ok_or("this screen cannot be drawn on")?;
                c.format = format; c.usage = wgpu::TextureUsages::RENDER_ATTACHMENT; c.present_mode = wgpu::PresentMode::AutoVsync;
                if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) { c.alpha_mode = wgpu::CompositeAlphaMode::Opaque; }
                s.configure(&gpu.device, &c);
                (Screen::Surface(s, c), format)
            }
            None => (Screen::Texture(Self::page(&gpu, size)), F::Rgba8Unorm),
        };
        let tier = tier(&settings, plain, max_tex);
        let globals_buf = gpu.buffer("globals", size_of::<Globals>() as u64, U::UNIFORM);
        let post_buf = gpu.buffer("post", size_of::<Post>() as u64, U::UNIFORM);
        let black = gpu.device.create_texture(&wgpu::TextureDescriptor { label: Some("black"), size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: F::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: None }).create_view(&Default::default());
        let noise_tex = noise_texture(&gpu); let noise = noise_tex.create_view(&Default::default());
        let linear = wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() };
        let samplers = [
            gpu.device.create_sampler(&wgpu::SamplerDescriptor { compare: Some(wgpu::CompareFunction::LessEqual), ..linear.clone() }),
            gpu.device.create_sampler(&wgpu::SamplerDescriptor { address_mode_u: wgpu::AddressMode::Repeat, address_mode_v: wgpu::AddressMode::Repeat, mipmap_filter: wgpu::MipmapFilterMode::Linear, ..linear.clone() }),
            gpu.device.create_sampler(&linear),
        ];
        let shade = shade(&gpu, tier.shadow, &globals_buf, &noise, &samplers);
        let at = Self::scaled(size, &settings, 1.0);
        let targets = Targets::new(&Needs { d: &gpu.device, l: &gpu.layouts, tier: &tier, hdr: gpu.hdr, post: &post_buf, black: &black }, at);

        let (infos, mut verts, mut indices, f) = scene::pack(models);
        let folds = [table(&gpu, "pieces' corners", &f.points, F::Rgba32Uint), table(&gpu, "pieces' looks", &f.looks, F::Rg32Uint), table(&gpu, "pieces", &f.ends, F::R32Uint)].map(|t| t.create_view(&Default::default()));
        let fold_bytes = (f.points.len() * 24 + f.ends.len() * 4) as u64;
        if verts.is_empty() { verts.push(fas_draw::Vertex::zeroed()); } if indices.is_empty() { indices.push(0); }
        let model_verts = gpu.buffer("models' corners", (verts.len() * size_of::<fas_draw::Vertex>()) as u64, U::VERTEX);
        let model_indices = gpu.buffer("models' triangles", (indices.len() * 4) as u64, U::INDEX);
        gpu.queue.write_buffer(&model_verts, 0, bytemuck::cast_slice(&verts)); gpu.queue.write_buffer(&model_indices, 0, bytemuck::cast_slice(&indices));
        let stream = gpu.buffer("copies", 4096 * size_of::<Instance>() as u64, U::VERTEX);
        let root_buf = gpu.buffer("roots", 64 * size_of::<Root>() as u64, U::UNIFORM);
        let cast_buf = gpu.buffer("sun's views", 3 * CAST_STEP, U::UNIFORM);
        let cast_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("cast"), layout: &gpu.layouts.cast, entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: globals_buf.as_entire_binding() }, wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &cast_buf, offset: 0, size: wgpu::BufferSize::new(80) }) }] });
        let clock = features.contains(Fe::TIMESTAMP_QUERY).then(|| Clock {
            set: gpu.device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("clock"), ty: wgpu::QueryType::Timestamp, count: 2 }),
            resolve: gpu.device.create_buffer(&wgpu::BufferDescriptor { label: Some("clock"), size: 16, usage: U::QUERY_RESOLVE | U::COPY_SRC, mapped_at_creation: false }),
            slots: (0..4).map(|_| (gpu.buffer("clock read", 16, U::MAP_READ), Arc::new(AtomicU8::new(0)))).collect(), period: gpu.queue.get_timestamp_period(),
        });
        Ok(Self {
            size, stats: Stats { scale: settings.scale, ..Default::default() }, info: format!("{} ({:?}{})", about.name, about.backend, if about.driver_info.is_empty() { String::new() } else { format!(", {}", about.driver_info) }), lost, screen, out, settings, tier, pipes: None, atmos: None, noisy: false, held: Arc::new(AtomicBool::new(false)), waited: 0, targets, shade,
            scene: Scene::new(infos), draws: Draws::default(), shadows: Default::default(), pending: VecDeque::new(), globals: Box::new(Globals::zeroed()), globals_buf, post_buf, black, noise, noise_tex, samplers,
            model_verts, model_indices, stream, roots: vec![], root_group: root_group(&gpu, &root_buf, &folds), root_buf, folds, fold_bytes, cast_buf, cast_group, clock, pace: pace::Pace::default(), count: 0, gpu,
        })
    }
    /// Makes the next of the slow things (patterns, shaders, the few pipelines a first picture needs, sky and sea) and says
    /// how much is ready, 0 to 1. Call it once a frame until it says 1 to keep a loading screen alive; `render` makes at once
    /// whatever of this is still missing. The other pipelines `render` makes one by one once pictures are being drawn, and
    /// until each is there draws with one that does the same work (or, glass and ghosts, leaves those out for some frames).
    pub fn warm(&mut self) -> f32 {
        if !self.noisy { fill_noise(&self.gpu, &self.noise_tex); self.noisy = true; return 0.1; }
        let shadows = self.tier.shadow > 0;
        let Some(p) = &mut self.pipes else { self.pipes = Some(Pipes::new(&self.gpu.device, &self.gpu.layouts, &self.tier, self.gpu.hdr, self.out)); return 0.2; };
        let left = p.missing(false, shadows);
        if let Some(&first) = left.first() {
            // The passes over the whole picture are small: all at one call. The big ones each at its own.
            for &w in left.iter().take_while(|w| matches!((first, w), (targets::Which::Post(_), targets::Which::Post(_))) || **w == first) { p.make(&self.gpu.device, w); }
            return 0.3 + 0.1 * (3 - left.len().min(3)) as f32;
        }
        if self.atmos.is_none() {
            let c = self.gpu.ctx(self.tier.samples); let mut a = atmos::Atmos::new(&c);
            a.resize(&c, &self.targets.scene, &self.targets.scene_depth, self.targets.size);
            self.atmos = Some(a);
        }
        1.0
    }
    /// Makes every pipeline not yet made and lets it go again at once (`all`: not only what a first picture needs). For a
    /// page that, while this runs, has such makings compiled in the background instead (web/host.js, `dry`): made in
    /// earnest afterwards, they are found ready and hold nothing up. Does no harm where there is no such page.
    pub fn rehearse(&mut self, all: bool) {
        if self.pipes.is_none() { self.pipes = Some(Pipes::new(&self.gpu.device, &self.gpu.layouts, &self.tier, self.gpu.hdr, self.out)); }
        if let Some(p) = &mut self.pipes { for w in p.missing(all, self.tier.shadow > 0) { drop(p.build(&self.gpu.device, w)); } }
        if self.atmos.is_none() { drop(atmos::Atmos::new(&self.gpu.ctx(self.tier.samples))); }
    }
    /// Keeps `render` from making the pipelines it still lacks until the flag given back is set to false (or half a minute
    /// has gone by): for while they are being compiled in the background after `rehearse(true)`.
    pub fn hold(&mut self) -> Arc<AtomicBool> { self.held = Arc::new(AtomicBool::new(true)); self.waited = 0; self.held.clone() }
    /// One more of the pipelines a first picture did without; all of them where there is no screen to keep moving.
    fn brew(&mut self) {
        let Some(p) = &mut self.pipes else { return };
        let left = p.missing(true, self.tier.shadow > 0);
        if left.is_empty() { return; }
        if matches!(self.screen, Screen::Texture(_)) { for w in left { p.make(&self.gpu.device, w); } return; }
        self.waited += 1;
        if self.held.load(Ordering::Relaxed) && self.waited < 1800 { return; }
        // Each may hold the page for a moment where nothing compiled it beforehand: not all in one frame, nor in one breath.
        if self.waited % 4 == 0 { p.make(&self.gpu.device, left[0]); }
    }
    fn page(g: &Gpu, size: (u32, u32)) -> wgpu::Texture {
        g.device.create_texture(&wgpu::TextureDescriptor { label: Some("page"), size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[], texture_binding_view_dimension: None })
    }
    fn scaled(size: (u32, u32), s: &Settings, pace: f32) -> (u32, u32) {
        let k = if s.scale.is_finite() { (s.scale.clamp(0.4, 1.0) * pace).max(0.4) } else { 1.0 };
        (((size.0 as f32 * k).round() as u32).max(8), ((size.1 as f32 * k).round() as u32).max(8))
    }
    fn fit(&mut self) {
        let at = Self::scaled(self.size, &self.settings, self.pace.scale);
        if at == self.targets.size { return; }
        self.remake(at);
    }
    fn remake(&mut self, at: (u32, u32)) {
        self.targets = Targets::new(&Needs { d: &self.gpu.device, l: &self.gpu.layouts, tier: &self.tier, hdr: self.gpu.hdr, post: &self.post_buf, black: &self.black }, at);
        if let Some(a) = &mut self.atmos { a.resize(&self.gpu.ctx(self.tier.samples), &self.targets.scene, &self.targets.scene_depth, at); }
    }
    pub fn resize(&mut self, size: (u32, u32)) {
        let size = (size.0.clamp(1, self.gpu.max_tex), size.1.clamp(1, self.gpu.max_tex));
        if size == self.size { return; }
        self.size = size;
        match &mut self.screen { Screen::Surface(s, c) => { c.width = size.0; c.height = size.1; s.configure(&self.gpu.device, c); } Screen::Texture(t) => *t = Self::page(&self.gpu, size) }
        self.fit();
    }
    pub fn set(&mut self, s: Settings) {
        let new = tier(&s, self.gpu.plain, self.gpu.max_tex); let old = self.tier;
        self.settings = s; self.tier = new;
        if !s.dynamic { self.pace = Default::default(); }
        if new != old {
            if self.pipes.is_some() && (new.samples, new.pcf, new.lights) != (old.samples, old.pcf, old.lights) { self.pipes = Some(Pipes::new(&self.gpu.device, &self.gpu.layouts, &new, self.gpu.hdr, self.out)); }
            // Slow (the sky's and the sea's pipelines again): only where the player changes the quality.
            if self.atmos.is_some() && new.samples != old.samples { self.atmos = Some(atmos::Atmos::new(&self.gpu.ctx(new.samples))); }
            if new.shadow != old.shadow { self.shade = shade(&self.gpu, new.shadow, &self.globals_buf, &self.noise, &self.samplers); self.shadows.forget(); }
            let at = Self::scaled(self.size, &self.settings, self.pace.scale);
            self.remake(at);
        } else { self.fit(); }
    }

    /// Takes in what has changed: what is new before what is gone, so that the ground has no holes while it comes, and
    /// no more in one frame than the frame can bear.
    fn take(&mut self, new: Vec<Upload>) {
        if !new.is_empty() {
            #[derive(PartialEq, Eq, Hash)]
            enum Key { Chunk(fas_draw::ChunkKey), Set(fas_draw::SetKey) }
            let name = |u: &Upload| match u { Upload::Chunk(k, _) | Upload::DropChunk(k) => Key::Chunk(*k), Upload::Set(k, _) | Upload::DropSet(k) => Key::Set(*k) };
            let last: HashMap<Key, usize> = new.iter().enumerate().map(|(i, u)| (name(u), i)).collect();
            let mut gone = vec![];
            for (i, u) in new.into_iter().enumerate() {
                if last.get(&name(&u)) != Some(&i) { continue; }
                if matches!(u, Upload::DropChunk(_) | Upload::DropSet(_)) { gone.push(u); } else { self.pending.push_back(u); }
            }
            self.pending.extend(gone);
        }
        let mut left: i64 = if matches!(self.screen, Screen::Texture(_)) { i64::MAX } else { (if self.gpu.plain { 1i64 << 20 } else { 3 << 20 }) * (1 + self.pending.len() as i64 / 200) };
        while left > 0 && let Some(u) = self.pending.pop_front() {
            let (d, q) = (&self.gpu.device, &self.gpu.queue);
            match u {
                Upload::Chunk(k, c) => { left -= (c.mesh.verts.len() * 24 + c.mesh.indices.len() * 4) as i64; self.scene.put_chunk(d, q, k, c); }
                Upload::Set(k, g) => { left -= g.iter().map(|g| g.1.len() * 64).sum::<usize>() as i64; self.scene.put_set(d, q, k, g); }
                Upload::DropChunk(k) => self.scene.drop_chunk(k), Upload::DropSet(k) => self.scene.drop_set(k),
            }
        }
    }
    /// Looks whether the GPU has told the time of an earlier frame.
    fn read_clock(&mut self) -> Option<f32> {
        let c = self.clock.as_ref()?; let mut out = None;
        for (b, state) in &c.slots {
            if state.load(Ordering::Acquire) != 2 { continue; }
            if let Ok(v) = b.slice(..).get_mapped_range() { let t: [u64; 2] = bytemuck::pod_read_unaligned(&v[..16]); out = Some(t[1].saturating_sub(t[0]) as f32 * c.period * 1e-6); }
            b.unmap(); state.store(0, Ordering::Release);
        }
        out.filter(|v| v.is_finite() && *v < 1000.0)
    }

    pub fn render(&mut self, mut frame: Frame) {
        if self.lost() { return; }
        while self.warm() < 1.0 {}
        #[cfg(not(target_arch = "wasm32"))]
        let began = std::time::Instant::now();
        self.count = self.count.wrapping_add(1).max(1);
        let _ = self.gpu.device.poll(wgpu::PollType::Poll);
        if let Some(ms) = self.read_clock() { self.stats.gpu_ms = if self.stats.gpu_ms == 0.0 { ms } else { self.stats.gpu_ms + (ms - self.stats.gpu_ms) * 0.15 }; self.pace.gpu(ms); }
        self.take(std::mem::take(&mut frame.uploads));
        if self.settings.dynamic && matches!(self.screen, Screen::Surface(..)) { if self.pace.step(frame.dt, self.clock.is_some()) { self.fit(); } }

        // Where the eye is, what it sees, and where the sun's maps look.
        let size = self.targets.size;
        let eye = Eye::new(&frame.camera, self.size.0 as f32 / self.size.1 as f32);
        let lod = (eye.tan.y / 0.613).clamp(0.02, 1.0) / self.tier.lod;
        self.globals.fill(&frame, &eye, size, lod, self.count);
        let maps = if self.tier.shadow > 0 { self.shadows.aim(&eye, frame.sky.sun_dir, self.shade.texels, self.count) } else { [None; 3] };
        for i in 0..3 { if self.tier.shadow > 0 { self.globals.shadow[i] = self.shadows.uv(i); } }
        self.globals.shadow_far = if self.tier.shadow > 0 { Vec3::from(shadows::REACH).extend(1.0 / self.shade.texels as f32) } else { Vec4::ZERO };
        // For what throws shade: a quarter of a radian wider each way, for the head may turn before a far map is drawn again.
        let wider = |t: f32| { let a = t.atan() + 0.25; if a < 1.45 { a.tan() } else { 1e3 } };
        // Looking down through the water, its blue (the last to go) comes back from a bed so deep as one part in eighty; the
        // numbers are atmos_air.wgsl's. Not for an eye that a wave may cover.
        let murk = self.globals.deep.w.max(0.05);
        let deep = 4.4 / (0.021 * (0.75 + 0.25 * murk) + 0.030 * murk + 0.027 * (0.7 + 0.3 * murk));
        let above = eye.pos.y > 0.6 + self.globals.trains.iter().map(|t| t.z.abs()).sum::<f32>();
        let (hidden, dim) = if above { (-deep, -deep * 0.3) } else { (f32::MIN, f32::MIN) };
        let view = View { eye: eye.pos, fwd: eye.fwd, planes: cull::planes(eye.fwd, eye.right, eye.up, eye.tan.x, eye.tan.y), cast: cull::planes(eye.fwd, eye.right, eye.up, wider(eye.tan.x), wider(eye.tan.y)), lod, speck: eye.tan.y / size.1 as f32 * 0.7, shadows: maps, sun_y: shadows::toward(frame.sky.sun_dir).y, hidden, dim, floor: self.scene.chunks.values().fold(f32::MAX, |a, c| a.min(c.centre.y - c.ext.y)).min(eye.pos.y - 2.0), fold: self.pipes.as_ref().is_some_and(|p| p.folds(self.tier.shadow > 0)) };
        self.roots.clear();
        self.roots.push(Root::new(Mat4::IDENTITY));
        // The hand: its own space is the eye's (ahead, up, right), its near plane a hand's breadth, its angle always the same.
        let mut hand = Root::new(Mat4::from_cols(eye.fwd.extend(0.0), eye.up.extend(0.0), eye.right.extend(0.0), Vec4::W));
        hand.extra = [0.02 / eye.near, (eye.tan.y / 0.60).min(1.0), 1.0, 0.0];
        self.roots.push(hand);
        self.scene.place(frame.set_roots, self.count, &mut self.roots);
        self.draws.gather(&self.scene, &view, frame.draws, frame.hand);
        self.brew();

        // To the GPU.
        let q = &self.gpu.queue; let usage = wgpu::BufferUsages::UNIFORM;
        q.write_buffer(&self.globals_buf, 0, bytemuck::bytes_of(&*self.globals));
        let post = Post {
            lens: Vec4::new(eye.tan.x, eye.tan.y, eye.near, self.tier.ao as f32),
            over: Vec4::new(globals::sane(frame.scope), globals::sane(frame.hurt), globals::sane(frame.dark), if size == self.size { 0.35 } else { 0.75 }),
            out: Vec4::new(self.size.0 as f32, self.size.1 as f32, 1.0 / self.size.0 as f32, 1.0 / self.size.1 as f32),
            look: Vec4::new(1.06 + 0.75 * globals::sane(frame.sky.night).clamp(0.0, 1.0), if self.out.remove_srgb_suffix() != self.out { 0.0 } else { 1.0 }, if self.targets.bloom.is_empty() { 0.0 } else { 0.11 }, if self.tier.samples == 1 { 1.0 } else { 0.0 }),
        };
        q.write_buffer(&self.post_buf, 0, bytemuck::bytes_of(&post));
        let roots: &[u8] = bytemuck::cast_slice(&self.roots);
        if roots.len() as u64 > self.root_buf.size() { self.root_buf = self.gpu.buffer("roots", roots.len() as u64 * 2, usage); self.root_group = root_group(&self.gpu, &self.root_buf, &self.folds); }
        q.write_buffer(&self.root_buf, 0, roots);
        let stream: &[u8] = bytemuck::cast_slice(&self.draws.stream);
        if stream.len() as u64 > self.stream.size() { self.stream = self.gpu.buffer("copies", stream.len() as u64 * 3 / 2, wgpu::BufferUsages::VERTEX); }
        if !stream.is_empty() { q.write_buffer(&self.stream, 0, stream); }
        for (i, m) in maps.iter().enumerate() { if m.is_some() { q.write_buffer(&self.cast_buf, i as u64 * CAST_STEP, bytemuck::bytes_of(&self.shadows.clip(i))); } }
        if let Some(a) = &mut self.atmos { a.prepare(&self.gpu.ctx(self.tier.samples), &frame); }

        // The screen's own picture; without one this frame is let go.
        let mut again = false;
        let (shown, page) = match &self.screen {
            Screen::Texture(t) => (None, t.create_view(&Default::default())),
            Screen::Surface(s, c) => {
                use wgpu::CurrentSurfaceTexture as T;
                let t = match s.get_current_texture() {
                    T::Success(t) => t,
                    T::Suboptimal(t) => { again = true; t }
                    T::Outdated => { s.configure(&self.gpu.device, c); self.shadows.forget(); return; }
                    T::Lost => { self.lost.store(true, Ordering::Relaxed); return; }
                    _ => { self.shadows.forget(); return; }
                };
                let v = t.texture.create_view(&Default::default()); (Some(t), v)
            }
        };
        self.encode(&maps, &page);
        if let Some(t) = shown { self.gpu.queue.present(t); }
        if again && let Screen::Surface(s, c) = &self.screen { s.configure(&self.gpu.device, c); }

        self.stats.scale = size.1 as f32 / self.size.1 as f32;
        let t = &self.tier;
        self.stats.vram_mb = (self.targets.bytes + t.shadow as u64 * t.shadow as u64 * 6 + self.model_verts.size() + self.model_indices.size() + self.fold_bytes + self.scene.verts.bytes() + self.scene.indices.bytes() + self.scene.copies.bytes() + self.stream.size() + self.root_buf.size()) as f32 / (1 << 20) as f32;
        #[cfg(not(target_arch = "wasm32"))]
        { let ms = began.elapsed().as_secs_f32() * 1e3; self.stats.cpu_ms = if self.stats.cpu_ms == 0.0 { ms } else { self.stats.cpu_ms + (ms - self.stats.cpu_ms) * 0.1 }; }
    }

    fn encode(&mut self, maps: &[Option<cull::Box3>; 3], page: &wgpu::TextureView) {
        use wgpu::{LoadOp, StoreOp};
        let (Some(p), Some(atmos), t) = (&self.pipes, &self.atmos, &self.targets) else { return };
        let Some(post) = p.post() else { return };
        use targets::{BLOOM_DOWN, BLOOM_FIRST, BLOOM_UP, DEPTH_ONE, OCCLUDE, OCCLUDE_PUT, PRESENT};
        let mut e = self.gpu.device.create_command_encoder(&Default::default());
        // The clock starts with the first pass and stops with the last.
        let clock = self.clock.as_ref().and_then(|c| Some((c, c.slots.iter().find(|s| s.1.load(Ordering::Acquire) == 0)?)));
        let mut start = clock.map(|(c, _)| wgpu::RenderPassTimestampWrites { query_set: &c.set, beginning_of_pass_write_index: Some(0), end_of_pass_write_index: None });
        let color = |view, resolve_target, load, store| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target, ops: wgpu::Operations { load, store } });
        fn depth(view: &wgpu::TextureView, load: LoadOp<f32>, store: StoreOp) -> Option<wgpu::RenderPassDepthStencilAttachment<'_>> { Some(wgpu::RenderPassDepthStencilAttachment { view, depth_ops: Some(wgpu::Operations { load, store }), stencil_ops: None }) }
        let nothing = LoadOp::Clear(wgpu::Color::BLACK);
        let mut tally = Tally::default(); let mut parts = [Pass::default(); 7]; let ground_part;

        for i in 0..3 {
            if maps[i].is_none() { continue; }
            let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("shadow"), depth_stencil_attachment: depth(&self.shade.layers[i], LoadOp::Clear(1.0), StoreOp::Store), timestamp_writes: start.take(), ..Default::default() });
            r.set_bind_group(0, &self.cast_group, &[i as u32 * CAST_STEP as u32]);
            self.run(&mut r, &self.draws.shadow[i], |d| p.shadow(d.pipe), &mut tally); parts[i] = tally.part();
        }
        {   // Everything solid, then the sky behind it.
            let (view, into) = match &t.many { Some(m) => (m, Some(&t.scene)), None => (&t.hdr, None) };
            let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("solid"), color_attachments: &[color(view, into, nothing, StoreOp::Store)], depth_stencil_attachment: depth(&t.depth, LoadOp::Clear(0.0), StoreOp::Store), timestamp_writes: start.take(), ..Default::default() });
            r.set_bind_group(0, &self.shade.group, &[]);
            let (models, ground) = self.draws.solid.split_at(self.draws.solid.partition_point(|d| d.verts == 0));
            self.run(&mut r, models, |d| p.solid(d.pipe), &mut tally); parts[3] = tally.part();
            self.run(&mut r, ground, |d| p.solid(d.pipe), &mut tally); ground_part = tally.part();
            r.set_bind_group(0, &self.shade.group, &[]);
            atmos.sky(&mut r);
        }
        if t.many.is_none() { e.copy_texture_to_texture(t.hdr_tex.as_image_copy(), t.scene_tex.as_image_copy(), t.scene_tex.size()); }
        let full = |r: &mut wgpu::RenderPass, pipe: &wgpu::RenderPipeline, g: &wgpu::BindGroup| { r.set_pipeline(pipe); r.set_bind_group(0, &self.shade.group, &[]); r.set_bind_group(1, g, &[]); r.draw(0..3, 0..1); };
        {   // The depth, one sample to a pixel, for the sea to look through.
            let named = self.gpu.layouts.as_color.is_some();
            let colors = [color(&t.scene_depth, None, LoadOp::Clear(wgpu::Color::BLACK), StoreOp::Store)];
            let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("depth copy"), color_attachments: if named { &colors } else { &[] }, depth_stencil_attachment: if named { None } else { depth(&t.scene_depth, LoadOp::Clear(0.0), StoreOp::Store) }, ..Default::default() });
            if named || t.many.is_some() { r.set_pipeline(post[DEPTH_ONE]); r.set_bind_group(0, &t.depth_from, &[]); r.draw(0..3, 0..1); } else { full(&mut r, post[DEPTH_ONE], &t.depth_from); }
        }
        if let Some((view, from, _)) = &t.ao {
            let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("occlusion"), color_attachments: &[color(view, None, LoadOp::Clear(wgpu::Color::WHITE), StoreOp::Store)], ..Default::default() });
            full(&mut r, post[OCCLUDE], from);
        }
        {   // What is seen through, over the copy of the rest.
            let (view, into, keep) = match &t.many { Some(m) => (m, Some(&t.hdr), StoreOp::Discard), None => (&t.hdr, None, StoreOp::Store) };
            let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("see-through"), color_attachments: &[color(view, into, LoadOp::Load, keep)], depth_stencil_attachment: depth(&t.depth, LoadOp::Load, StoreOp::Discard), ..Default::default() });
            if let Some((_, _, put)) = &t.ao { full(&mut r, post[OCCLUDE_PUT], put); }
            r.set_bind_group(0, &self.shade.group, &[]);
            atmos.see_through(&mut r);
            r.set_bind_group(0, &self.shade.group, &[]);
            self.run(&mut r, &self.draws.glass, |_| p.glass(), &mut tally); parts[4] = tally.part();
            self.run(&mut r, &self.draws.ghost, |_| p.ghost(), &mut tally); parts[5] = tally.part();
            if !self.draws.hand.is_empty() || !self.draws.hand_glass.is_empty() {
                // The nearest tenth of the depth is the hand's alone.
                r.set_viewport(0.0, 0.0, t.size.0 as f32, t.size.1 as f32, 0.9, 1.0);
                self.run(&mut r, &self.draws.hand, |d| p.solid(d.pipe), &mut tally);
                self.run(&mut r, &self.draws.hand_glass, |_| p.glass(), &mut tally); parts[6] = tally.part();
            }
        }
        for (i, l) in t.bloom.iter().enumerate() {
            let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("bloom down"), color_attachments: &[color(&l.view, None, nothing, StoreOp::Store)], ..Default::default() });
            full(&mut r, post[if i == 0 { BLOOM_FIRST } else { BLOOM_DOWN }], &l.down);
        }
        for l in t.bloom.iter().rev() {
            let Some(up) = &l.up else { continue };
            let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("bloom up"), color_attachments: &[color(&l.view, None, LoadOp::Load, StoreOp::Store)], ..Default::default() });
            full(&mut r, post[BLOOM_UP], up);
        }
        {
            let stop = clock.map(|(c, _)| wgpu::RenderPassTimestampWrites { query_set: &c.set, beginning_of_pass_write_index: None, end_of_pass_write_index: Some(1) });
            let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("present"), color_attachments: &[color(page, None, nothing, StoreOp::Store)], timestamp_writes: stop, ..Default::default() });
            full(&mut r, post[PRESENT], &t.present);
        }
        if let Some((c, slot)) = clock { e.resolve_query_set(&c.set, 0..2, &c.resolve, 0); e.copy_buffer_to_buffer(&c.resolve, 0, &slot.0, 0, 16); }
        self.gpu.queue.submit([e.finish()]);
        if let Some((_, (b, state))) = clock {
            state.store(1, Ordering::Release); let state = state.clone();
            b.slice(..).map_async(wgpu::MapMode::Read, move |r| state.store(if r.is_ok() { 2 } else { 3 }, Ordering::Release));
        }
        let [a, b, c, models, glass, ghosts, hand] = parts;
        self.stats.ground = ground_part; self.stats.shadow = [a, b, c]; (self.stats.models, self.stats.glass, self.stats.ghosts, self.stats.hand) = (models, glass, ghosts, hand);
        self.stats.draws = tally.draws; self.stats.triangles = tally.triangles; self.stats.instances = tally.instances;
    }

    /// Sends a list of draws, changing only what differs from the one before.
    /// A draw whose pipeline is not made yet is left out.
    fn run<'a>(&self, r: &mut wgpu::RenderPass, list: &[Draw], pipe: impl Fn(&Draw) -> Option<&'a wgpu::RenderPipeline>, tally: &mut Tally) {
        let step = size_of::<Instance>() as u64;
        let mut last: Option<Draw> = None;
        for d in list {
            if last.is_none_or(|l| l.pipe != d.pipe) { let Some(p) = pipe(d) else { continue }; r.set_pipeline(p); }
            if last.is_none_or(|l| l.verts != d.verts) { r.set_vertex_buffer(0, if d.verts == 0 { self.model_verts.slice(..) } else { self.scene.verts.pages[d.verts as usize - 1].0.slice(..) }); }
            if last.is_none_or(|l| l.indices != d.indices) { r.set_index_buffer(if d.indices == 0 { self.model_indices.slice(..) } else { self.scene.indices.pages[d.indices as usize - 1].0.slice(..) }, wgpu::IndexFormat::Uint32); }
            if last.is_none_or(|l| l.root != d.root) { r.set_bind_group(1, &self.root_group, &[d.root as u32 * size_of::<Root>() as u32]); }
            let copies = if d.from == 0 { &self.stream } else { &self.scene.copies.pages[d.from as usize - 1].0 };
            let tri = d.tri.first..d.tri.first + d.tri.count;
            if self.gpu.plain {   // No first instance in WebGL2: the buffer is bound from where the copies start.
                r.set_vertex_buffer(1, copies.slice(d.first as u64 * step..(d.first + d.count) as u64 * step));
                if d.pipe > 2 { r.draw(tri, 0..d.count); } else { r.draw_indexed(tri, 0, 0..d.count); }
            } else {
                if last.is_none_or(|l| l.from != d.from) { r.set_vertex_buffer(1, copies.slice(..)); }
                let these = d.first..d.first + d.count;
                if d.pipe > 2 { r.draw(tri, these); } else { r.draw_indexed(tri, 0, these); }
            }
            tally.draws += 1; tally.instances += d.count; tally.triangles += d.tri.count / 3 * d.count;
            last = Some(*d);
        }
    }

    /// The last picture as rgba8 sRGB rows, when there is no screen (native only).
    pub fn pixels(&mut self) -> Vec<u8> {
        let (w, h) = self.size; let row = (w * 4).next_multiple_of(256);
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        if let Screen::Texture(t) = &self.screen {
            let b = self.gpu.buffer("read back", (row * h) as u64, wgpu::BufferUsages::MAP_READ);
            let mut e = self.gpu.device.create_command_encoder(&Default::default());
            e.copy_texture_to_buffer(t.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &b, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, t.size());
            self.gpu.queue.submit([e.finish()]);
            b.slice(..).map_async(wgpu::MapMode::Read, |_| {});
            let _ = self.gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
            if let Ok(v) = b.slice(..).get_mapped_range() { for y in 0..h as usize { out.extend_from_slice(&v[y * row as usize..][..w as usize * 4]); } }
        }
        out.resize((w * h * 4) as usize, 0);
        out
    }
    pub fn lost(&self) -> bool { self.lost.load(Ordering::Relaxed) }
    pub fn adapter(&self) -> String { self.info.clone() }
    /// How many uploads wait their turn: 0 when the world asked for is all there.
    pub fn waiting(&self) -> usize { self.pending.len() }
}
#[derive(Default)]
struct Tally { draws: u32, triangles: u32, instances: u32, told: Pass }
impl Tally {
    /// What has been added since it was last asked.
    fn part(&mut self) -> Pass { let was = std::mem::replace(&mut self.told, Pass { draws: self.draws, triangles: self.triangles }); Pass { draws: self.draws - was.draws, triangles: self.triangles - was.triangles } }
}
