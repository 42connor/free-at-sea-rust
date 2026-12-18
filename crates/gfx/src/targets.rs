//! The textures a frame is drawn through, and the pipelines that draw it. Nothing here needs more than WebGL2 has.
use crate::atmos;
use crate::globals::COMMON;
use crate::{Quality, Settings};
use fas_draw::{Instance, Vertex};
use wgpu::TextureFormat as F;

pub const DEPTH: F = F::Depth32Float;
pub const SHADE: F = F::Depth16Unorm;

/// What each quality buys.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tier { pub samples: u32, pub shadow: u32, pub pcf: u32, pub lights: u32, pub ao: u32, pub bloom: usize, pub lod: f32 }
pub fn tier(s: &Settings, plain: bool, max_tex: u32) -> Tier {
    let t = match s.quality {
        Quality::Low => Tier { samples: 1, shadow: 1024, pcf: 1, lights: 4, ao: 0, bloom: 4, lod: 0.7 },
        Quality::Medium => Tier { samples: 1, shadow: 1536, pcf: 4, lights: 8, ao: 6, bloom: 5, lod: 0.85 },
        Quality::High => Tier { samples: 4, shadow: 2048, pcf: 9, lights: 16, ao: 8, bloom: 6, lod: 1.0 },
        Quality::Ultra => Tier { samples: 4, shadow: 4096, pcf: 9, lights: 16, ao: 14, bloom: 6, lod: 1.4 },
    };
    Tier {
        samples: if plain { 1 } else { t.samples }, shadow: if s.shadows { t.shadow.min(max_tex) } else { 0 }, pcf: if plain { t.pcf.min(4) } else { t.pcf },
        ao: if s.ao && !plain { t.ao } else { 0 }, bloom: if s.bloom { t.bloom } else { 0 }, ..t
    }
}

pub struct Layouts { pub globals: wgpu::BindGroupLayout, pub cast: wgpu::BindGroupLayout, pub root: wgpu::BindGroupLayout, pub post: wgpu::BindGroupLayout, pub post_depth: wgpu::BindGroupLayout, pub post_ms: wgpu::BindGroupLayout, pub post_gl: wgpu::BindGroupLayout, /// WebGL2 reads nothing but noughts from a depth texture that has no sampler, and the sea gives none, so there the
    /// depth is handed on in this colour format.
    pub as_color: Option<F> }
fn uniform(binding: u32, visibility: wgpu::ShaderStages, dynamic: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: dynamic, min_binding_size: None }, count: None }
}
fn texture(binding: u32, ty: wgpu::TextureSampleType, dim: wgpu::TextureViewDimension, multisampled: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: ty, view_dimension: dim, multisampled }, count: None }
}
fn numbers(binding: u32) -> wgpu::BindGroupLayoutEntry { wgpu::BindGroupLayoutEntry { visibility: wgpu::ShaderStages::VERTEX, ..texture(binding, wgpu::TextureSampleType::Uint, wgpu::TextureViewDimension::D2, false) } }
fn sampler(binding: u32, ty: wgpu::SamplerBindingType) -> wgpu::BindGroupLayoutEntry { wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty: wgpu::BindingType::Sampler(ty), count: None } }
impl Layouts {
    pub fn new(d: &wgpu::Device, as_color: Option<F>) -> Self {
        use wgpu::{SamplerBindingType as S, ShaderStages as St, TextureSampleType as T, TextureViewDimension as D};
        let make = |label, entries: &[wgpu::BindGroupLayoutEntry]| d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries });
        let (soft, hard) = (T::Float { filterable: true }, T::Float { filterable: false });
        Self {
            globals: make("globals", &[uniform(0, St::VERTEX_FRAGMENT, false), texture(1, T::Depth, D::D2Array, false), sampler(2, S::Comparison), texture(3, soft, D::D2, false), sampler(4, S::Filtering), sampler(5, S::Filtering)]),
            cast: make("cast", &[uniform(0, St::VERTEX_FRAGMENT, false), uniform(6, St::VERTEX, true)]),
            root: make("root", &[uniform(0, St::VERTEX_FRAGMENT, true), numbers(1), numbers(2), numbers(3)]),
            post: make("post", &[uniform(0, St::FRAGMENT, false), texture(1, soft, D::D2, false), texture(2, soft, D::D2, false)]),
            post_depth: make("post of depth", &[uniform(0, St::FRAGMENT, false), texture(1, hard, D::D2, false), texture(2, soft, D::D2, false)]),
            post_ms: make("post of many samples", &[texture(0, T::Depth, D::D2, true)]),
            post_gl: make("post of depth in WebGL2", &[texture(0, hard, D::D2, false), sampler(1, S::NonFiltering)]), as_color,
        }
    }
}

type Pipe = wgpu::RenderPipeline;
/// A pipeline by name. Solid and Shadow: 0 closed shapes, 1 seen from both sides, 2 where some have holes (fading,
/// thinned or mirrored); plus 3 for pieces, which the vertex shader looks up for itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Which { Post(u8), Solid(u8), Shadow(u8), Glass, Ghost }
/// In the order they are made. A first picture waits for the first few only: `Solid(2)` and `Shadow(2)` draw anything
/// alone (holes and both sides do for whole and closed shapes too, only slower), and stand in for the others until
/// those are made, one a frame, once the game is on the screen. Pieces are not used before theirs are there.
const ORDER: [Which; 21] = {
    use Which::*;
    [Post(0), Post(1), Post(2), Post(3), Post(4), Post(5), Post(6), Solid(2), Shadow(2),
     Solid(5), Shadow(5), Glass, Ghost, Solid(0), Solid(1), Solid(3), Solid(4), Shadow(0), Shadow(1), Shadow(3), Shadow(4)]
};
const FIRST: usize = 9;
pub const DEPTH_ONE: usize = 0; pub const OCCLUDE: usize = 1; pub const OCCLUDE_PUT: usize = 2; pub const BLOOM_FIRST: usize = 3; pub const BLOOM_DOWN: usize = 4; pub const BLOOM_UP: usize = 5; pub const PRESENT: usize = 6;
/// The shaders, and each pipeline once it has been asked for. One fragment entry (`solid`) does for all that is solid and
/// for glass, so that a browser which keeps what it compiled by shader and entry compiles it once, and WebGL2 links two
/// big programs (meshes, pieces) where it linked six.
pub struct Pipes {
    post: [Option<Pipe>; 7], solid: [Option<Pipe>; 6], shadow: [Option<Pipe>; 6], glass: Option<Pipe>, ghost: Option<Pipe>,
    solid_code: wgpu::ShaderModule, post_code: wgpu::ShaderModule, main: wgpu::PipelineLayout, sun: wgpu::PipelineLayout, flat: wgpu::PipelineLayout, deep: wgpu::PipelineLayout,
    as_color: Option<(F, wgpu::PipelineLayout)>, many: Option<wgpu::PipelineLayout>, hdr: F, out: F, samples: u32,
}
const CORNER: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Unorm8x4, 3 => Uint8x4];
const COPY: [wgpu::VertexAttribute; 7] = wgpu::vertex_attr_array![4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Unorm8x4, 8 => Uint8x4, 9 => Float32, 10 => Uint32];
/// Colours that already hold their own alpha.
const OVER: wgpu::BlendState = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;
const fn blend(src: wgpu::BlendFactor, dst: wgpu::BlendFactor) -> wgpu::BlendState {
    let c = wgpu::BlendComponent { src_factor: src, dst_factor: dst, operation: wgpu::BlendOperation::Add };
    wgpu::BlendState { color: c, alpha: c }
}
/// The two shaders' whole text: all that is solid with its shadows, and what is done to the whole picture.
fn sources(t: &Tier) -> [String; 2] {
    let consts = format!("\nconst MAX_LIGHTS: i32 = {};\nconst PIECE: u32 = {}u;\nfn taps(uv: vec2f, i: i32, z: f32) -> f32 {{ return taps{}(uv, i, z); }}\n", t.lights, 3 * crate::scene::PIECE, match t.pcf { 0 | 1 => 1, 2..=4 => 4, _ => 9 });
    [format!("{COMMON}\n{}\n{consts}{}", atmos::AIR, include_str!("shaders/solid.wgsl")), format!("{COMMON}\n{}", include_str!("shaders/post.wgsl"))]
}
const FULL: &str = "@vertex fn full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0.0, 1.0); }\n";
const DEPTH_AS_COLOR: &str = "@group(0) @binding(0) var pic: texture_2d<f32>;
@group(0) @binding(1) var near_smp: sampler;
@fragment fn depth_one(@builtin(position) p: vec4f) -> @location(0) vec4f { return vec4f(textureSampleLevel(pic, near_smp, p.xy / vec2f(textureDimensions(pic)), 0.0).r, 0.0, 0.0, 1.0); }";
const DEPTH_OF_MANY: &str = "@group(0) @binding(0) var pic: texture_depth_multisampled_2d;
@fragment fn depth_one(@builtin(position) p: vec4f) -> @builtin(frag_depth) f32 { return textureLoad(pic, vec2i(p.xy), 0); }";
#[derive(Clone, Copy, PartialEq)]
enum Takes { Nothing, Meshes, Pieces }
struct What<'a> { label: &'a str, layout: &'a wgpu::PipelineLayout, module: &'a wgpu::ShaderModule, vs: &'a str, fs: Option<&'a str>, target: Option<(F, Option<wgpu::BlendState>)>, depth: Option<(F, bool, wgpu::CompareFunction, wgpu::DepthBiasState)>, two: bool, samples: u32, takes: Takes }
fn pipeline(d: &wgpu::Device, w: What) -> Pipe {
    let buffers = [
        Some(wgpu::VertexBufferLayout { array_stride: size_of::<Vertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &CORNER }),
        Some(wgpu::VertexBufferLayout { array_stride: size_of::<Instance>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &COPY }),
    ];
    let folded = [None, buffers[1].clone()];
    let targets = [w.target.map(|(format, blend)| wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })];
    d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(w.label), layout: Some(w.layout),
        vertex: wgpu::VertexState { module: w.module, entry_point: Some(w.vs), compilation_options: Default::default(), buffers: match w.takes { Takes::Nothing => &[], Takes::Meshes => &buffers, Takes::Pieces => &folded } },
        primitive: wgpu::PrimitiveState { cull_mode: if w.two { None } else { Some(wgpu::Face::Back) }, ..Default::default() },
        depth_stencil: w.depth.map(|(format, write, compare, bias)| wgpu::DepthStencilState { format, depth_write_enabled: Some(write), depth_compare: Some(compare), stencil: Default::default(), bias }),
        multisample: wgpu::MultisampleState { count: w.samples, ..Default::default() },
        fragment: w.fs.map(|fs| wgpu::FragmentState { module: w.module, entry_point: Some(fs), compilation_options: Default::default(), targets: if w.target.is_some() { &targets } else { &[] } }),
        multiview_mask: None, cache: None,
    })
}
impl Pipes {
    /// The shaders and layouts only: no pipeline is made before it is asked for.
    pub fn new(d: &wgpu::Device, l: &Layouts, t: &Tier, hdr: F, out: F) -> Self {
        let module = |label, code: String| d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(code.into()) });
        let [solid, post] = sources(t);
        let layout = |groups: &[&wgpu::BindGroupLayout]| { let g: Vec<_> = groups.iter().map(|g| Some(*g)).collect(); d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &g, immediate_size: 0 }) };
        Self {
            post: Default::default(), solid: Default::default(), shadow: Default::default(), glass: None, ghost: None,
            solid_code: module("solid", solid), post_code: module("post", post), main: layout(&[&l.globals, &l.root]), sun: layout(&[&l.cast, &l.root]), flat: layout(&[&l.globals, &l.post]), deep: layout(&[&l.globals, &l.post_depth]),
            as_color: l.as_color.map(|f| (f, layout(&[&l.post_gl]))), many: (t.samples > 1 && l.as_color.is_none()).then(|| layout(&[&l.post_ms])), hdr, out, samples: t.samples,
        }
    }
    /// Makes one; `make` keeps it.
    pub fn build(&self, d: &wgpu::Device, which: Which) -> Pipe {
        use wgpu::CompareFunction::{Always, GreaterEqual, LessEqual};
        let none = wgpu::DepthBiasState::default();
        let (hdr, samples) = (self.hdr, self.samples);
        let model = |label, fs, two, blend: Option<wgpu::BlendState>, write, fold| What { label, layout: &self.main, module: &self.solid_code, vs: if fold { "vs_fold" } else { "vs" }, fs: Some(fs), target: Some((hdr, blend)), depth: Some((DEPTH, write, GreaterEqual, none)), two, samples, takes: if fold { Takes::Pieces } else { Takes::Meshes } };
        let full = |label, layout, fs, format, blend, samples| What { label, layout, module: &self.post_code, vs: "full", fs: Some(fs), target: Some((format, blend)), depth: None, two: true, samples, takes: Takes::Nothing };
        const SOLID: [&str; 6] = ["solid", "solid, both sides", "fading", "solid pieces", "solid pieces, both sides", "fading pieces"];
        const SHADOW: [&str; 6] = ["shadow", "shadow, both sides", "shadow, thinned", "shadow of pieces", "shadow of pieces, both sides", "shadow of pieces, thinned"];
        let own;
        pipeline(d, match which {
            Which::Solid(p) => { let p = p.min(5) as usize; model(SOLID[p], "solid", p % 3 != 0, None, true, p >= 3) }
            Which::Glass => model("glass", "solid", true, Some(OVER), false, false),
            Which::Ghost => model("ghost", "ghost", false, Some(OVER), true, false),
            Which::Shadow(p) => { let p = p.min(5) as usize; What { label: SHADOW[p], layout: &self.sun, module: &self.solid_code, vs: if p >= 3 { "shadow_fold" } else { "shadow_vs" }, fs: (p % 3 == 2).then_some("shadow_fs"), target: None, depth: Some((SHADE, true, LessEqual, wgpu::DepthBiasState { constant: 2, slope_scale: 2.2, clamp: 0.0 })), two: p % 3 != 0, samples: 1, takes: if p >= 3 { Takes::Pieces } else { Takes::Meshes } } }
            Which::Post(k) => match k as usize {
                DEPTH_ONE => if let Some((format, layout)) = &self.as_color {
                    own = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("depth as colour"), source: wgpu::ShaderSource::Wgsl(format!("{FULL}{DEPTH_AS_COLOR}").into()) });
                    What { label: "depth as colour", layout, module: &own, vs: "full", fs: Some("depth_one"), target: Some((*format, None)), depth: None, two: true, samples: 1, takes: Takes::Nothing }
                } else if let Some(layout) = &self.many {
                    own = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("depth of many"), source: wgpu::ShaderSource::Wgsl(format!("{FULL}{DEPTH_OF_MANY}").into()) });
                    What { label: "depth of many", layout, module: &own, vs: "full", fs: Some("depth_one"), target: None, depth: Some((DEPTH, true, Always, none)), two: true, samples: 1, takes: Takes::Nothing }
                } else { What { target: None, depth: Some((DEPTH, true, Always, none)), ..full("depth copy", &self.deep, "depth_one", hdr, None, 1) } },
                OCCLUDE => full("occlusion", &self.deep, "occlude", F::R8Unorm, None, 1),
                OCCLUDE_PUT => What { depth: Some((DEPTH, false, Always, none)), ..full("occlusion laid on", &self.deep, "occlude_put", hdr, Some(blend(wgpu::BlendFactor::Dst, wgpu::BlendFactor::Zero)), samples) },
                BLOOM_FIRST => full("bloom first", &self.flat, "bloom_first", hdr, None, 1),
                BLOOM_DOWN => full("bloom down", &self.flat, "bloom_down", hdr, None, 1),
                BLOOM_UP => full("bloom up", &self.flat, "bloom_up", hdr, Some(blend(wgpu::BlendFactor::SrcAlpha, wgpu::BlendFactor::One)), 1),
                _ => full("present", &self.flat, "present", self.out, None, 1),
            },
        })
    }
    fn slot(&mut self, which: Which) -> &mut Option<Pipe> {
        match which { Which::Post(k) => &mut self.post[(k as usize).min(6)], Which::Solid(p) => &mut self.solid[p.min(5) as usize], Which::Shadow(p) => &mut self.shadow[p.min(5) as usize], Which::Glass => &mut self.glass, Which::Ghost => &mut self.ghost }
    }
    pub fn make(&mut self, d: &wgpu::Device, which: Which) { let p = self.build(d, which); *self.slot(which) = Some(p); }
    /// What is still to be made, in order: of what a first picture needs, or of all. Without shadows their pipelines are never wanted.
    pub fn missing(&mut self, all: bool, shadows: bool) -> Vec<Which> {
        ORDER[..if all { ORDER.len() } else { FIRST }].iter().copied().filter(|w| self.slot(*w).is_none() && (shadows || !matches!(w, Which::Shadow(_)))).collect()
    }
    /// The passes over the whole picture, by the numbers above; none before all are made.
    pub fn post(&self) -> Option<[&Pipe; 7]> { let p = &self.post; Some([p[0].as_ref()?, p[1].as_ref()?, p[2].as_ref()?, p[3].as_ref()?, p[4].as_ref()?, p[5].as_ref()?, p[6].as_ref()?]) }
    /// The pipeline for a draw, or until it is made the one that does its work as well.
    pub fn solid(&self, p: u8) -> Option<&Pipe> { let p = p.min(5) as usize; self.solid[p].as_ref().or(self.solid[if p < 3 { 2 } else { 5 }].as_ref()) }
    pub fn shadow(&self, p: u8) -> Option<&Pipe> { let p = p.min(5) as usize; self.shadow[p].as_ref().or(self.shadow[if p < 3 { 2 } else { 5 }].as_ref()) }
    pub fn glass(&self) -> Option<&Pipe> { self.glass.as_ref() }
    pub fn ghost(&self) -> Option<&Pipe> { self.ghost.as_ref() }
    /// Whether small models may be drawn as pieces yet.
    pub fn folds(&self, shadows: bool) -> bool { self.solid[5].is_some() && (!shadows || self.shadow[5].is_some()) }
}

pub struct Level { pub view: wgpu::TextureView, /// Reads the level before it, and the one after it.
    pub down: wgpu::BindGroup, pub up: Option<wgpu::BindGroup> }
/// What depends on the size of the scene.
pub struct Targets {
    pub size: (u32, u32), /// With many samples: the colour they are in.
    pub many: Option<wgpu::TextureView>, pub depth: wgpu::TextureView,
    pub hdr_tex: wgpu::Texture, pub hdr: wgpu::TextureView, pub scene_tex: wgpu::Texture, pub scene: wgpu::TextureView, pub scene_depth: wgpu::TextureView,
    pub depth_from: wgpu::BindGroup, pub ao: Option<(wgpu::TextureView, wgpu::BindGroup, wgpu::BindGroup)>, pub bloom: Vec<Level>, pub present: wgpu::BindGroup, pub bytes: u64,
}
pub struct Needs<'a> { pub d: &'a wgpu::Device, pub l: &'a Layouts, pub tier: &'a Tier, pub hdr: F, pub post: &'a wgpu::Buffer, pub black: &'a wgpu::TextureView }
impl Targets {
    pub fn new(n: &Needs, size: (u32, u32)) -> Self {
        use wgpu::TextureUsages as U;
        let mut bytes = 0u64;
        let hdr_bytes = if n.hdr == F::Rgba16Float { 8 } else { 4 };
        let mut make = |label, (w, h): (u32, u32), format, samples: u32, usage: U| {
            bytes += w as u64 * h as u64 * samples as u64 * match format { F::R8Unorm => 1, DEPTH | F::R32Float => 4, F::Rgba16Float => 8, _ => hdr_bytes };
            let t = n.d.create_texture(&wgpu::TextureDescriptor { label: Some(label), size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: samples, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[], texture_binding_view_dimension: None });
            let v = t.create_view(&Default::default()); (t, v)
        };
        let (draw, read) = (U::RENDER_ATTACHMENT, U::TEXTURE_BINDING);
        let s = n.tier.samples;
        let many = (s > 1).then(|| make("colour of many", size, n.hdr, s, draw).1);
        let depth = make("depth", size, DEPTH, s, draw | read).1;
        let (hdr_tex, hdr) = make("picture", size, n.hdr, 1, draw | read | U::COPY_SRC);
        let (scene_tex, scene) = make("picture of the solid", size, n.hdr, 1, draw | read | U::COPY_DST);
        let scene_depth = make("depth of the solid", size, n.l.as_color.unwrap_or(DEPTH), 1, draw | read).1;
        let group = |layout, a: &wgpu::TextureView, b: &wgpu::TextureView| n.d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: n.post.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(a) }, wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(b) }] });
        let depth_from = if n.l.as_color.is_some() {
            let near = n.d.create_sampler(&Default::default());
            n.d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &n.l.post_gl, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&depth) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&near) }] })
        } else if s > 1 { n.d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &n.l.post_ms, entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&depth) }] }) } else { group(&n.l.post_depth, &depth, n.black) };
        let half = |(w, h): (u32, u32)| ((w / 2).max(1), (h / 2).max(1));
        let ao = (n.tier.ao > 0).then(|| { let v = make("occlusion", half(size), F::R8Unorm, 1, draw | read).1; let a = group(&n.l.post_depth, &scene_depth, n.black); let b = group(&n.l.post_depth, &scene_depth, &v); (v, a, b) });
        let mut bloom: Vec<Level> = vec![]; let mut at = size;
        for _ in 0..n.tier.bloom {
            at = half(at); if at.0 < 4 || at.1 < 4 { break; }
            let view = make("bloom", at, n.hdr, 1, draw | read).1;
            let down = group(&n.l.post, bloom.last().map_or(&hdr, |b| &b.view), n.black);
            if let Some(b) = bloom.last_mut() { b.up = Some(group(&n.l.post, &view, n.black)); }
            bloom.push(Level { view, down, up: None });
        }
        let present = group(&n.l.post, &hdr, bloom.first().map_or(n.black, |b| &b.view));
        Self { size, many, depth, hdr_tex, hdr, scene_tex, scene, scene_depth, depth_from, ao, bloom, present, bytes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Needs a GPU. Says where a shader is wrong, which wgpu's own panic does not.
    #[test]
    #[ignore]
    fn shaders_are_sound() {
        fn block<T>(f: impl Future<Output = T>) -> T { let mut f = std::pin::pin!(f); let mut c = std::task::Context::from_waker(std::task::Waker::noop()); loop { if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut c) { return v; } } }
        let i = wgpu::Instance::default();
        let a = block(i.request_adapter(&Default::default())).unwrap();
        let (d, _q) = block(a.request_device(&Default::default())).unwrap();
        let mut bad = 0;
        for quality in [Quality::Low, Quality::Medium, Quality::High] { for code in sources(&tier(&Settings { quality, ..Default::default() }, false, 8192)) {
            let scope = d.push_error_scope(wgpu::ErrorFilter::Validation);
            let m = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(code.clone().into()) });
            for e in block(m.get_compilation_info()).messages { let l = e.location.map_or(0, |l| l.line_number as usize); println!("{}\n   > {}", e.message, code.lines().nth(l.max(1) - 1).unwrap_or("")); bad += 1; }
            block(scope.pop());
        } }
        assert_eq!(bad, 0);
    }
    /// Needs a GPU. How long each pipeline takes to make here (a native compile, not a browser's: read it for which are
    /// dear, not for how dear), in the order they are made, and how many different shader entries they are made of.
    /// `cargo test --profile fast -p fas_gfx timed -- --ignored --nocapture`; FAS_Q=low|medium picks the quality.
    /// Direct3D (compiled by FXC, as Chrome's WebGPU and, through ANGLE, its WebGL2 do on Windows) is the one to read.
    #[test]
    #[ignore]
    fn pipelines_are_timed() {
        fn block<T>(f: impl Future<Output = T>) -> T { let mut f = std::pin::pin!(f); let mut c = std::task::Context::from_waker(std::task::Waker::noop()); loop { if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut c) { return v; } } }
        let i = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());   // WGPU_BACKEND=dx12|vulkan|gl
        let a = block(i.request_adapter(&Default::default())).unwrap();
        let (d, _q) = block(a.request_device(&Default::default())).unwrap();
        let quality = match std::env::var("FAS_Q").as_deref() { Ok("low") => Quality::Low, Ok("medium") => Quality::Medium, _ => Quality::High };
        let t = tier(&Settings { quality, ..Default::default() }, false, 8192);
        let l = Layouts::new(&d, None);
        let began = std::time::Instant::now();
        let mut p = Pipes::new(&d, &l, &t, F::Rgba16Float, F::Rgba8Unorm);
        println!("{:?} with {:?}: the shaders read in {:.0} ms", a.get_info().backend, quality, began.elapsed().as_secs_f32() * 1e3);
        let (mut first, mut rest) = (0.0, 0.0);
        for (n, w) in ORDER.into_iter().enumerate() {
            let at = std::time::Instant::now(); p.make(&d, w); let ms = at.elapsed().as_secs_f32() * 1e3;
            if n < FIRST { first += ms } else { rest += ms }
            println!("{:>7.0} ms  {w:?}{}", ms, if n + 1 == FIRST { "   <- a first picture needs no more than these (and the sky and sea)" } else { "" });
        }
        println!("before a first picture {first:.0} ms, after it {rest:.0} ms. Shader entries: 4 vertex (vs, vs_fold, shadow_vs, shadow_fold) and 3 fragment (solid, ghost, shadow_fs) for 14 pipelines; 1 vertex and 6 fragment for the 7 passes over the picture.");
        assert!(p.post().is_some() && p.folds(true) && p.missing(true, true).is_empty());
    }
}
