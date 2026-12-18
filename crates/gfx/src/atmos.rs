//! Sky, clouds, stars, ocean from above and below, underwater light, particles, rain and snow.
//!
//! The sea is a round grid of rings about the eye, its cells about as fine as a pixel wants them, lifted by exactly the
//! trains in the globals. All finer water is one baked patch of ripples (`bake::ripples`) whose mips also keep how rough
//! what they have averaged away was, so the sun's path on the water is right at any distance and never sparkles at random.
//!
//! What it asks of GFX: `sky` is drawn in a pass with a colour target and a depth buffer cleared to 0; `see_through` in
//! one with the same two, the depth WRITABLE (the sea writes it, so that what is drawn after is hidden by it). The views
//! given to `resize` are whole-size copies, single-sampled: the depth may be a depth texture or an r32float of the same.
use fas_draw::{Frame, Puff};
use glam::{Vec2, Vec3, Vec4, vec2};
use wgpu::util::DeviceExt;
mod bake;
mod flow;

/// What GFX makes and SEA-SKY draws with. Colour targets are `hdr` (Rgba16Float, or Rg11b10Ufloat where it can be drawn to), depth Depth32Float reversed-z (clear 0, GreaterEqual), `samples` MSAA samples.
pub struct Ctx<'a> { pub device: &'a wgpu::Device, pub queue: &'a wgpu::Queue, /// Group 0, as common.wgsl declares it.
    pub globals: &'a wgpu::BindGroupLayout, pub hdr: wgpu::TextureFormat, pub samples: u32, /// No depth-texture sampling of multisampled, no compute, no storage: true on WebGL2.
    pub plain: bool }

/// WGSL any solid shader may append after common.wgsl: `fn sky_color(dir) -> vec3f` (cheap, no sun disc), `fn haze(color, world_pos) -> vec3f` (air and, when the point or eye is under the sea, water: absorption, scatter, god-light) and `fn caustics(world_pos) -> f32` (a share to ADD to the sun's: light * (1 + caustics)).
pub const AIR: &str = include_str!("shaders/atmos_air.wgsl");
const EXTRA: &str = include_str!("shaders/atmos_extra.wgsl");
const SKY: &str = include_str!("shaders/sky.wgsl");
const DOME: &str = include_str!("shaders/sky_dome.wgsl");
const OCEAN: &str = include_str!("shaders/ocean.wgsl");
const PARTICLE: &str = include_str!("shaders/particle.wgsl");

/// Must match atmos_extra.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Extra { drift: Vec4, rain: Vec4, snow: Vec4, bolt: Vec4, meteor: Vec4, trail: Vec4, sea: Vec4, phase: Vec4, more: [Vec4; 4], lay: [Vec4; 6], lace: Vec4, flow: Vec4, eyew: Vec4, glow: Vec4 }
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Point { at: Vec4, color: Vec4, way: Vec4 }

const SECTORS: u32 = 16;
const SPOKES: u32 = 256;
const RINGS: u32 = 236;
const PER_SECTOR: u32 = SPOKES / SECTORS * (RINGS - 1) * 6;
/// The most particles drawn at once: the farthest are left out.
const MOST: usize = 8192;
const DROPS: f32 = 9000.0;
const FLAKES: f32 = 7000.0;
const MOTES: u32 = 1400;

pub struct Atmos {
    group: wgpu::BindGroup, behind_layout: wgpu::BindGroupLayout, behind: Option<wgpu::BindGroup>, extra: wgpu::Buffer,
    sky: wgpu::RenderPipeline, sea: wgpu::RenderPipeline, lip: wgpu::RenderPipeline, puffs: wgpu::RenderPipeline, fall: wgpu::RenderPipeline,
    rings: wgpu::Buffer, index: wgpu::Buffer, points: wgpu::Buffer, room: usize,
    // The frame's own.
    list: Vec<Point>, order: Vec<(f32, u32)>, sectors: u32, falling: u32, at_lip: bool, now: Extra, aspect: f32,
    // What goes on from frame to frame.
    was_flash: f32, wet: f32, bow: f32, meteor: Option<Meteor>, due: f32, seed: u32, flow: flow::Flow,
}
struct Meteor { from: Vec3, to: Vec3, at: f32, seconds: f32, bright: f32 }

fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn finite(x: f32, or: f32) -> f32 { if x.is_finite() { x } else { or } }

impl Atmos {
    pub fn new(c: &Ctx) -> Self { Self::new_telling(c, &mut |_| {}) }
    /// The same, naming each step as it is done: "ripples", then a shader or a pipeline at a time. For a loading bar, and to time them.
    pub fn new_telling(c: &Ctx, done: &mut dyn FnMut(&'static str)) -> Self {
        let d = c.device;
        let fl = wgpu::TextureSampleType::Float { filterable: true };
        let tex = |binding, sample_type| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None };
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("atmos"), entries: &[
            wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
            tex(1, fl),
            wgpu::BindGroupLayoutEntry { binding: 2, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
        ] });
        // A depth texture may be read as plain numbers, so one layout does for both kinds of copy.
        let behind_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("atmos behind"), entries: &[tex(0, fl), tex(1, wgpu::TextureSampleType::Float { filterable: false })] });
        let extra = d.create_buffer(&wgpu::BufferDescriptor { label: Some("atmos extra"), size: size_of::<Extra>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });

                // Kept: a change of quality makes all this anew, and should not wait for the same patch again.
        static RIPPLES: std::sync::OnceLock<Vec<Vec<u8>>> = std::sync::OnceLock::new();
        let mips = RIPPLES.get_or_init(|| bake::ripples(256));
        let n = 1usize << (mips.len().max(1) - 1);
        let ripples = d.create_texture_with_data(c.queue, &wgpu::TextureDescriptor {
            label: Some("ripples"), size: wgpu::Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: 1 }, mip_level_count: mips.len() as u32, sample_count: 1,
            dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: None,
        }, wgpu::util::TextureDataOrder::LayerMajor, &mips.concat());
        let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ripples"), address_mode_u: wgpu::AddressMode::Repeat, address_mode_v: wgpu::AddressMode::Repeat, mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear, anisotropy_clamp: if c.plain { 2 } else { 4 }, ..Default::default()
        });
        done("ripples");
        let group = d.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("atmos"), layout: &layout, entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: extra.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&ripples.create_view(&Default::default())) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
        ] });

        let shader = |label, parts: &[&str]| d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(parts.join("\n").into()) });
        let common = crate::globals::COMMON;
        let dome = shader("sky", &[common, AIR, EXTRA, SKY, DOME]);
        done("sky shader");
        let ocean = shader("ocean", &[common, AIR, EXTRA, OCEAN]);
        done("sea shader");
        let part = shader("particle", &[common, AIR, EXTRA, PARTICLE]);
        done("particle shader");
        let one = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("sky"), bind_group_layouts: &[Some(c.globals), Some(&layout)], immediate_size: 0 });
        let two = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("sea"), bind_group_layouts: &[Some(c.globals), Some(&layout), Some(&behind_layout)], immediate_size: 0 });

        let ring_at = [wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 }];
        let ring_layout = [Some(wgpu::VertexBufferLayout { array_stride: 8, step_mode: wgpu::VertexStepMode::Vertex, attributes: &ring_at })];
        let point_at = [0u32, 1, 2].map(|i| wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: i as u64 * 16, shader_location: i });
        let point_layout = [Some(wgpu::VertexBufferLayout { array_stride: size_of::<Point>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &point_at })];
        use wgpu::CompareFunction::{Always, GreaterEqual};
        let pipe = |label, module: &wgpu::ShaderModule, (vs, fs): (&str, &str), layout: &wgpu::PipelineLayout, buffers: &[Option<wgpu::VertexBufferLayout>], strip: bool, blend: bool, write: bool, compare| d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label), layout: Some(layout),
            vertex: wgpu::VertexState { module, entry_point: Some(vs), compilation_options: Default::default(), buffers },
            primitive: wgpu::PrimitiveState { topology: if strip { wgpu::PrimitiveTopology::TriangleStrip } else { wgpu::PrimitiveTopology::TriangleList }, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth32Float, depth_write_enabled: Some(write), depth_compare: Some(compare), stencil: Default::default(), bias: Default::default() }),
            multisample: wgpu::MultisampleState { count: c.samples.max(1), ..Default::default() },
            fragment: Some(wgpu::FragmentState { module, entry_point: Some(fs), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format: c.hdr, blend: blend.then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })] }),
            multiview_mask: None, cache: None,
        });
        let sky = pipe("sky", &dome, ("vs", "fs"), &one, &[], false, false, false, GreaterEqual);
        done("sky pipeline");
        let sea = pipe("sea", &ocean, ("vs", "fs"), &two, &ring_layout, false, false, true, GreaterEqual);
        done("sea pipeline");
        let lip = pipe("waterline", &ocean, ("lip_vs", "lip_fs"), &two, &[], false, true, false, Always);
        done("lip pipeline");
        let puffs = pipe("particles", &part, ("vs", "fs"), &two, &point_layout, true, true, false, GreaterEqual);
        done("puffs pipeline");
        let fall = pipe("rain", &part, ("fall_vs", "fall_fs"), &two, &[], true, true, false, GreaterEqual);
        done("fall pipeline");

        let (verts, index) = grid();
        let rings = d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("sea rings"), contents: bytemuck::cast_slice(&verts), usage: wgpu::BufferUsages::VERTEX });
        let index = d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("sea index"), contents: bytemuck::cast_slice(&index), usage: wgpu::BufferUsages::INDEX });
        done("grid");
        let room = 512;
        Self {
            group, behind_layout, behind: None, extra, sky, sea, lip, puffs, fall, rings, index, points: point_buffer(d, room), room,
            list: Vec::new(), order: Vec::new(), sectors: u32::MAX, falling: 0, at_lip: false, aspect: 16.0 / 9.0,
            now: Extra { drift: Vec4::new(0.137, 0.291, 0.713, 0.183), ..Default::default() },
            was_flash: 0.0, wet: 0.0, bow: 0.0, meteor: None, due: 12.0, seed: 0x5ea5_1de5, flow: flow::Flow::default(),
        }
    }
    /// The tiling noise texture of group 0 binding 3 (256², rgba8unorm, with mips), made once on the CPU.
    /// r: fbm, spread about a half; g: a net, bright along the edges of cells; b: blue noise; a: ripple height.
    pub fn noise() -> Vec<u8> { bake::noise() }
    /// New size, or new copies of the scene: single-sample colour and depth of what is opaque, for refraction and depth of water.
    pub fn resize(&mut self, c: &Ctx, scene: &wgpu::TextureView, depth: &wgpu::TextureView, size: (u32, u32)) {
        self.aspect = size.0.max(1) as f32 / size.1.max(1) as f32;
        self.behind = Some(c.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("atmos behind"), layout: &self.behind_layout, entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(scene) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(depth) },
        ] }));
    }
    fn chance(&mut self) -> f32 {
        self.seed ^= self.seed << 13; self.seed ^= self.seed >> 17; self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16_777_216.0
    }

    /// Fills its own buffers for the frame.
    pub fn prepare(&mut self, c: &Ctx, f: &Frame) {
        let dt = finite(f.dt, 0.0).clamp(0.0, 0.25);
        let wind = if f.sky.wind.is_finite() { f.sky.wind } else { Vec2::X };
        let blow = wind.length();
        let way = if blow > 0.01 { wind / blow } else { Vec2::X };
        let calm = finite(f.sea.calm, 1.0).max(0.0);
        let x = &mut self.now;
        // Blown on frame by frame, so a change of wind never makes the sky jump. Clouds have far to go: hurried some, but
        // their shadows cross the sea at this speed too, and are not to race over it.
        let low = wind * dt * 1.5 / 9000.0;
        x.drift = (x.drift - Vec4::new(low.x, low.y, low.x * 0.35, low.y * 0.35)).rem_euclid(Vec4::splat(1000.0));
        // The boxes the drops live in (14, 40 and 24 m wide, 12, 26 and 18 high; snow's smaller) all go a whole number of times into these.
        let wrap = |v: Vec4| Vec4::new(v.x.rem_euclid(6720.0), v.y.rem_euclid(6552.0), v.z.rem_euclid(6720.0), v.w);
        x.rain = wrap(x.rain + Vec4::new(wind.x * 0.55, -9.0, wind.y * 0.55, 0.0) * dt);
        x.snow = wrap(x.snow + Vec4::new(wind.x * 0.35, -1.25, wind.y * 0.35, 0.0) * dt);
        x.rain.w = finite(f.sky.rain.max(f.sky.snow), 0.0).clamp(0.0, 1.0);
        x.snow.w = if f.sky.snow > 0.0 { (f.sky.snow / f.sky.snow.max(f.sky.rain)).clamp(0.0, 1.0) } else { 0.0 };
        let caps = (smooth(5.0, 19.0, blow) * smooth(0.2, 1.2, calm)).max(smooth(1.5, 4.0, calm) * 0.8);
        x.sea = Vec4::new((0.22 + 0.38 * calm.min(2.5).sqrt() + 0.045 * blow).min(1.9), caps, way.x, way.y);
        // Every moving layer, summed exactly and wrapped.
        let on = self.flow.step(f.camera.eye, f.time as f64, dt as f64, wind);
        (x.phase, x.more, x.lay, x.lace, x.flow, x.eyew) = (on.phase, on.more, on.lay, on.lace, on.drift, on.eyew);
        // The sea's own light: the glowing sea's by night, and a little in any sea when no moon is on it.
        let night = finite(f.sky.night, 0.0).clamp(0.0, 1.0);
        let moon = finite(f.sky.sun.dot(Vec3::new(0.2126, 0.7152, 0.0722)), 0.0) * smooth(0.0, 0.12, finite(f.sky.sun_dir.y, 0.0));
        let dark = smooth(0.55, 0.95, night) * (1.0 - smooth(0.004, 0.05, moon));
        let glow = finite(f.sea.glow, 0.0).clamp(0.0, 3.0);
        x.glow = Vec4::new(glow.max(0.10 * smooth(0.55, 0.95, night) + 0.22 * dark), (glow - 0.3).max(0.0) + 0.35 * dark, 0.0, 0.0);

        // Lightning: each stroke has its own shape and quarter of the sky.
        let flash = finite(f.sky.flash, 0.0);
        if flash > self.was_flash + 0.15 {
            let (a, shape) = (self.chance() * std::f32::consts::TAU, self.chance());
            self.now.bolt = Vec4::new(a.cos(), a.sin(), shape, 0.0);
        }
        self.was_flash = flash;
        self.now.bolt.w = if f.sky.overcast > 0.5 { smooth(0.35, 0.9, flash) } else { 0.0 };

        // A rainbow: opposite a low sun that shines, while drops hang in the air (for a minute or so after rain).
        self.wet = finite(f.sky.rain, 0.0).clamp(0.0, 1.0).max(self.wet * (-dt / 70.0).exp());
        let high = finite(f.sky.sun_dir.y, 1.0).clamp(-1.0, 1.0).asin().to_degrees();
        let level = swell(f.camera.eye, f.time, calm);
        let under = f.camera.eye.y < level;
        let want = if under { 0.0 } else { smooth(1.0, 6.0, high) * (1.0 - smooth(26.0, 40.0, high)) * (1.0 - smooth(0.4, 0.75, f.sky.overcast)) * (1.0 - smooth(0.15, 0.45, f.sky.night)) * smooth(0.03, 0.18, self.wet) };
        self.bow += (finite(want, 0.0) - self.bow) * (dt / 4.0).min(1.0);

        // Shooting stars: one every ten to thirty seconds of a clear night.
        let shown = if under { 0.0 } else { finite(smooth(0.6, 0.95, f.sky.night) * (1.0 - smooth(0.15, 0.55, f.sky.overcast)), 0.0) };
        if shown > 0.2 { self.due -= dt * shown; }
        if self.due <= 0.0 && self.meteor.is_none() {
            self.due = 10.0 + 20.0 * self.chance();
            let (bearing, up) = (self.chance() * std::f32::consts::TAU, 0.35 + self.chance() * 0.7);
            let from = Vec3::new(bearing.cos() * up.cos(), up.sin(), bearing.sin() * up.cos());
            let across = bearing + if self.chance() < 0.5 { 1.0 } else { -1.0 } * (0.6 + self.chance() * 0.6);
            let fall = Vec3::new(across.cos() * 0.8, -0.6, across.sin() * 0.8).normalize();
            let long = (10.0 + self.chance() * 15.0).to_radians();
            self.meteor = Some(Meteor { from, to: (from + fall * long).normalize(), at: 0.0, seconds: 0.45 + self.chance() * 0.55, bright: 0.6 + self.chance() * 0.8 });
        }
        self.now.meteor.w = 0.0;
        if let Some(m) = &mut self.meteor {
            m.at += dt;
            let u = m.at / m.seconds;
            if u >= 1.0 { self.meteor = None; } else {
                let (head, tail) = (m.from.lerp(m.to, u).normalize(), m.from.lerp(m.to, (u - 0.45).max(0.0)).normalize());
                self.now.meteor = head.extend(smooth(0.0, 0.15, u) * (1.0 - smooth(0.7, 1.0, u)) * m.bright * shown);
                self.now.trail = tail.extend(0.0);
            }
        }
        self.now.trail.w = self.bow;
        c.queue.write_buffer(&self.extra, 0, bytemuck::bytes_of(&self.now));

        // Which sixteenths of the sea are in view, and whether the waterline crosses the lens.
        self.sectors = sectors(f, self.aspect);
        self.at_lip = (f.camera.eye.y - level).abs() < f.camera.near * 2.0;
        self.falling = if under { MOTES } else { ((DROPS + (FLAKES - DROPS) * self.now.snow.w) * self.now.rain.w) as u32 };
        if c.plain { self.falling /= 2; }

        // Particles, the farthest first.
        self.order.clear();
        self.list.clear();
        let (eye, ahead) = (f.camera.eye, f.camera.forward());
        for (i, p) in f.particles.iter().enumerate() {
            let v = p.pos - eye;
            if !(v.is_finite() && p.size > 0.0 && p.size.is_finite() && p.color.w > 0.003 && p.vel.is_finite() && p.color.is_finite()) || v.dot(ahead) < -p.size { continue; }
            self.order.push((v.length_squared(), i as u32));
        }
        self.order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        let skip = self.order.len().saturating_sub(MOST);
        for &(_, i) in self.order.iter().skip(skip) {
            let Some(p) = f.particles.get(i as usize) else { continue };
            let kind = match p.kind { Puff::Spray => 0.0, Puff::Smoke => 1.0, Puff::Bubble => 2.0, Puff::Spark => 3.0, Puff::Mote => 4.0, Puff::Splash => 5.0, Puff::Leaf => 6.0 };
            self.list.push(Point { at: p.pos.extend(p.size), color: p.color, way: p.vel.extend(kind) });
        }
        if self.list.len() > self.room { self.room = self.list.len().next_power_of_two(); self.points = point_buffer(c.device, self.room); }
        if !self.list.is_empty() { c.queue.write_buffer(&self.points, 0, bytemuck::cast_slice(&self.list)); }
    }
    /// In the opaque pass, after everything solid, depth-tested at the far plane. Group 0 is set.
    pub fn sky(&self, p: &mut wgpu::RenderPass) {
        p.set_pipeline(&self.sky);
        p.set_bind_group(1, &self.group, &[]);
        p.draw(0..3, 0..1);
    }
    /// In the second pass, over the copied scene: the sea's surface from either side, then particles, rain. Group 0 is set.
    pub fn see_through(&self, p: &mut wgpu::RenderPass) {
        let Some(behind) = &self.behind else { return };
        p.set_bind_group(1, &self.group, &[]);
        p.set_bind_group(2, behind, &[]);
        p.set_pipeline(&self.sea);
        p.set_vertex_buffer(0, self.rings.slice(..));
        p.set_index_buffer(self.index.slice(..), wgpu::IndexFormat::Uint32);
        // Neighbours in view go together in one draw.
        let mut s = 0;
        while s < SECTORS {
            if self.sectors >> s & 1 == 0 { s += 1; continue; }
            let from = s;
            while s < SECTORS && self.sectors >> s & 1 == 1 { s += 1; }
            p.draw_indexed(from * PER_SECTOR..s * PER_SECTOR, 0, 0..1);
        }
        if !self.list.is_empty() {
            p.set_pipeline(&self.puffs);
            p.set_vertex_buffer(0, self.points.slice(..));
            p.draw(0..4, 0..self.list.len() as u32);
        }
        if self.falling > 0 { p.set_pipeline(&self.fall); p.draw(0..4, 0..self.falling); }
        if self.at_lip { p.set_pipeline(&self.lip); p.draw(0..3, 0..1); }
    }
}
fn point_buffer(d: &wgpu::Device, room: usize) -> wgpu::Buffer {
    d.create_buffer(&wgpu::BufferDescriptor { label: Some("particles"), size: (room * size_of::<Point>()) as u64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}
/// How high the water stands at a place: the sums of `fas_core::swell`.
fn swell(at: Vec3, t: f32, calm: f32) -> f32 {
    const TRAINS: [(f32, f32, f32, f32, f32); 4] = [(1.0, 0.35, 88.0, 0.62, 0.84), (0.8, -0.6, 47.0, 0.30, 1.14), (-0.2, 1.0, 23.0, 0.12, 1.64), (1.0, 0.9, 12.5, 0.055, 2.22)];
    TRAINS.iter().map(|&(dx, dz, len, a, speed)| { let d = vec2(dx, dz).normalize(); a * calm * (std::f32::consts::TAU / len * (d.x * at.x + d.y * at.z) - speed * t).sin() }).sum()
}
/// Rings about the eye, each some 3.5 % wider than the last, out to 8 km; then a skirt to past any horizon.
fn grid() -> (Vec<[f32; 2]>, Vec<u32>) {
    let mut verts = Vec::with_capacity((RINGS * SPOKES) as usize);
    for r in 0..RINGS {
        let radius = match RINGS - 1 - r { 0 => 900_000.0, 1 => 60_000.0, _ => 2.5 * ((r as f32 * 0.035).exp() - 1.0) };
        for s in 0..SPOKES { let a = s as f32 / SPOKES as f32 * std::f32::consts::TAU; verts.push([a.cos() * radius, a.sin() * radius]); }
    }
    let mut index = Vec::with_capacity((SECTORS * PER_SECTOR) as usize);
    let wide = SPOKES / SECTORS;
    for sector in 0..SECTORS {
        // Nearest rings first, so that the waves in front hide those behind before they are shaded.
        for r in 0..RINGS - 1 {
            for s in sector * wide..(sector + 1) * wide {
                let (a, b) = (r * SPOKES + s, r * SPOKES + (s + 1) % SPOKES);
                let (c, d) = (a + SPOKES, b + SPOKES);
                // Counter-clockwise seen from above.
                index.extend([a, b, c, b, d, c]);
            }
        }
    }
    (verts, index)
}
/// The sixteenths of the circle (by angle from +x toward +z) that the camera can see any of.
fn sectors(f: &Frame, aspect: f32) -> u32 {
    let k = &f.camera;
    let fwd = k.forward();
    let (right0, up0) = (k.right(), k.right().cross(fwd));
    let (s, c) = k.roll.sin_cos();
    let (right, up) = (right0 * c + up0 * s, up0 * c - right0 * s);
    let ty = (k.fov * 0.5).clamp(0.01, 1.5).tan();
    let tx = ty * aspect;
    // Straight up or down in view (or nearly): all of it.
    for pole in [Vec3::Y, Vec3::NEG_Y] {
        let z = pole.dot(fwd);
        if z > 0.02 && pole.dot(right).abs() < tx * z * 1.15 + 0.08 && pole.dot(up).abs() < ty * z * 1.15 + 0.08 { return u32::MAX; }
    }
    let mid = fwd.z.atan2(fwd.x);
    let (mut lo, mut hi) = (0.0f32, 0.0f32);
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (-1.0, 0.0), (1.0, 0.0)] {
        let d = fwd + right * (tx * x) + up * (ty * y);
        let mut a = d.z.atan2(d.x) - mid;
        if a > std::f32::consts::PI { a -= std::f32::consts::TAU; } else if a < -std::f32::consts::PI { a += std::f32::consts::TAU; }
        lo = lo.min(a);
        hi = hi.max(a);
    }
    if !(lo.is_finite() && hi.is_finite() && mid.is_finite()) || hi - lo > 5.0 { return u32::MAX; }
    let per = std::f32::consts::TAU / SECTORS as f32;
    let (from, to) = (((mid + lo - 0.03) / per).floor() as i32, ((mid + hi + 0.03) / per).floor() as i32);
    (from..=to).fold(0, |m, s| m | 1 << s.rem_euclid(SECTORS as i32))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn looking(yaw: f32, pitch: f32, f: impl FnOnce(&Frame)) {
        let none = fas_draw::DrawList::default();
        f(&Frame { time: 0.0, dt: 0.016, camera: fas_draw::Camera { eye: Vec3::Y, yaw, pitch, roll: 0.0, fov: 1.0, near: 0.1 },
            sky: fas_draw::Sky { zenith: Vec3::ONE, horizon: Vec3::ONE, sun: Vec3::ONE, sun_dir: Vec3::Y, night: 0.0, overcast: 0.0, rain: 0.0, snow: 0.0, mist: 0.0, flash: 0.0, wind: Vec2::X, aurora: 0.0 },
            sea: fas_draw::Sea { deep: Vec3::ONE, calm: 1.0, murk: 1.0, glow: 0.0 }, draws: &none, hand: &none, set_roots: &[], lights: &[], wakes: &[], ripples: &[], particles: &[], dry: &[], holes: &[], uploads: Vec::new(), scope: 0.0, hurt: 0.0, dark: 0.0 });
    }
    #[test]
    fn all_the_sea_in_view_is_drawn() {
        for yaw in 0..40 {
            for pitch in -8..=8 {
                let (yaw, pitch) = (yaw as f32 * 0.31 - 5.0, pitch as f32 * 0.19);
                looking(yaw, pitch, |f| {
                    let seen = sectors(f, 1.78);
                    let (fwd, right) = (f.camera.forward(), f.camera.right());
                    let up = right.cross(fwd);
                    for (i, j) in (-10..=10).flat_map(|i| (-10..=10).map(move |j| (i, j))) {
                        let d = fwd + right * (i as f32 / 10.0 * 0.5f32.tan() * 1.78) + up * (j as f32 / 10.0 * 0.5f32.tan());
                        if d.y > -0.001 { continue; }
                        let s = (d.z.atan2(d.x).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * SECTORS as f32) as u32 % SECTORS;
                        assert!(seen >> s & 1 == 1, "yaw {yaw} pitch {pitch} sector {s}");
                    }
                });
            }
        }
        looking(0.3, 0.0, |f| assert!(sectors(f, 1.78).count_ones() <= 6));
    }
    #[test]
    fn the_grid_faces_up_and_is_whole() {
        let (v, i) = grid();
        assert_eq!(i.len() as u32, SECTORS * PER_SECTOR);
        assert!(v.iter().flatten().all(|p| p.is_finite()));
        for t in i.chunks(3) {
            let p = |n: u32| Vec3::new(v[n as usize][0], 0.0, v[n as usize][1]);
            let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
            assert!((b - a).cross(c - a).y >= 0.0);
        }
    }
    /// Needs a GPU. Says where a shader of the sea's or the sky's is wrong, which wgpu's own panic does not.
    #[test]
    #[ignore]
    fn the_shaders_are_sound() {
        fn block<T>(f: impl Future<Output = T>) -> T { let mut f = std::pin::pin!(f); let mut c = std::task::Context::from_waker(std::task::Waker::noop()); loop { if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut c) { return v; } } }
        let i = wgpu::Instance::default();
        let a = block(i.request_adapter(&Default::default())).expect("an adapter");
        let (d, _q) = block(a.request_device(&Default::default())).expect("a device");
        let mut bad = 0;
        for parts in [[SKY, DOME], [OCEAN, ""], [PARTICLE, ""]] {
            let code = [crate::globals::COMMON, AIR, EXTRA, parts[0], parts[1]].join("\n");
            let scope = d.push_error_scope(wgpu::ErrorFilter::Validation);
            let m = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(code.clone().into()) });
            for e in block(m.get_compilation_info()).messages { let l = e.location.map_or(0, |l| l.line_number as usize); println!("{}\n   > {}", e.message, code.lines().nth(l.max(1) - 1).unwrap_or("")); bad += 1; }
            block(scope.pop());
        }
        assert_eq!(bad, 0);
    }
    #[test]
    fn the_uniform_is_one_size_here_and_in_the_shader() {
        let body = EXTRA.split("struct Extra {").nth(1).and_then(|s| s.split("};").next()).expect("struct Extra");
        // Each line a vec4f, or so many of them.
        let n: usize = body.lines().filter_map(|l| l.split("//").next()).map(|l| match l.split("array<vec4f,").nth(1) { Some(a) => a.split('>').next().and_then(|n| n.trim().parse().ok()).unwrap_or(0), None => l.matches("vec4f").count() }).sum();
        assert_eq!(size_of::<Extra>(), 16 * n);
    }
}
