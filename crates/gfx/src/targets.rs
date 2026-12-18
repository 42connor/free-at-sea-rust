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

pub struct Pipes {
    /// The last three of each draw pieces.
    pub solid: [wgpu::RenderPipeline; 6], pub glass: wgpu::RenderPipeline, pub ghost: wgpu::RenderPipeline, pub shadow: [wgpu::RenderPipeline; 6],
    pub depth_one: wgpu::RenderPipeline, pub occlude: wgpu::RenderPipeline, pub occlude_put: wgpu::RenderPipeline,
    pub bloom_first: wgpu::RenderPipeline, pub bloom_down: wgpu::RenderPipeline, pub bloom_up: wgpu::RenderPipeline, pub present: wgpu::RenderPipeline,
}
const CORNER: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Unorm8x4, 3 => Uint8x4];
const COPY: [wgpu::VertexAttribute; 7] = wgpu::vertex_attr_array![4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Unorm8x4, 8 => Uint8x4, 9 => Float32, 10 => Uint32];
/// Colours that already hold their own alpha.
const OVER: wgpu::BlendState = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;
const fn blend(src: wgpu::BlendFactor, dst: wgpu::BlendFactor) -> wgpu::BlendState {
    let c = wgpu::BlendComponent { src_factor: src, dst_factor: dst, operation: wgpu::BlendOperation::Add };
    wgpu::BlendState { color: c, alpha: c }
}
/// The three shaders' whole text: solid, shadow, post.
fn sources(t: &Tier) -> [String; 3] {
    let consts = format!("\nconst PCF: i32 = {};\nconst MAX_LIGHTS: i32 = {};\nconst PIECE: u32 = {}u;\n", t.pcf, t.lights, 3 * crate::scene::PIECE);
    let solid = format!("{COMMON}\n{}\n{consts}{}", atmos::AIR, include_str!("shaders/solid.wgsl"));
    let cast = format!("{solid}\n{}", include_str!("shaders/shadow.wgsl"));
    [solid, cast, format!("{COMMON}\n{}", include_str!("shaders/post.wgsl"))]
}
const DEPTH_AS_COLOR: &str = "@group(0) @binding(0) var pic: texture_2d<f32>;
@group(0) @binding(1) var near_smp: sampler;
@vertex fn full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0.0, 1.0); }
@fragment fn depth_one(@builtin(position) p: vec4f) -> @location(0) vec4f { return vec4f(textureSampleLevel(pic, near_smp, p.xy / vec2f(textureDimensions(pic)), 0.0).r, 0.0, 0.0, 1.0); }";
impl Pipes {
    pub fn new(d: &wgpu::Device, l: &Layouts, t: &Tier, hdr: F, out: F) -> Self {
        let module = |label, code: String| d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(code.into()) });
        let [solid, cast, post] = sources(t);
        let (solid, cast, post) = (module("solid", solid), module("shadow", cast), module("post", post));
        let layout = |groups: &[&wgpu::BindGroupLayout]| { let g: Vec<_> = groups.iter().map(|g| Some(*g)).collect(); d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &g, immediate_size: 0 }) };
        let buffers = [
            Some(wgpu::VertexBufferLayout { array_stride: size_of::<Vertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &CORNER }),
            Some(wgpu::VertexBufferLayout { array_stride: size_of::<Instance>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &COPY }),
        ];
        let folded = [None, buffers[1].clone()];
        enum Takes { Nothing, Meshes, Pieces }
        struct What<'a> { label: &'a str, layout: &'a wgpu::PipelineLayout, module: &'a wgpu::ShaderModule, vs: &'a str, fs: Option<&'a str>, target: Option<(F, Option<wgpu::BlendState>)>, depth: Option<(F, bool, wgpu::CompareFunction, wgpu::DepthBiasState)>, two: bool, samples: u32, meshes: Takes }
        let make = |w: What| {
            let targets = [w.target.map(|(format, blend)| wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })];
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(w.label), layout: Some(w.layout),
                vertex: wgpu::VertexState { module: w.module, entry_point: Some(w.vs), compilation_options: Default::default(), buffers: match w.meshes { Takes::Nothing => &[], Takes::Meshes => &buffers, Takes::Pieces => &folded } },
                primitive: wgpu::PrimitiveState { cull_mode: if w.two { None } else { Some(wgpu::Face::Back) }, ..Default::default() },
                depth_stencil: w.depth.map(|(format, write, compare, bias)| wgpu::DepthStencilState { format, depth_write_enabled: Some(write), depth_compare: Some(compare), stencil: Default::default(), bias }),
                multisample: wgpu::MultisampleState { count: w.samples, ..Default::default() },
                fragment: w.fs.map(|fs| wgpu::FragmentState { module: w.module, entry_point: Some(fs), compilation_options: Default::default(), targets: if w.target.is_some() { &targets } else { &[] } }),
                multiview_mask: None, cache: None,
            })
        };
        use wgpu::CompareFunction::{Always, GreaterEqual, LessEqual};
        let none = wgpu::DepthBiasState::default();
        let main = layout(&[&l.globals, &l.root]); let sun = layout(&[&l.cast, &l.root]);
        let flat = layout(&[&l.globals, &l.post]); let deep = layout(&[&l.globals, &l.post_depth]);
        let model = |label, fs, two, blend: Option<wgpu::BlendState>, write, fold| make(What { label, layout: &main, module: &solid, vs: if fold { "vs_fold" } else { "vs" }, fs: Some(fs), target: Some((hdr, blend)), depth: Some((DEPTH, write, GreaterEqual, none)), two, samples: t.samples, meshes: if fold { Takes::Pieces } else { Takes::Meshes } });
        let shade = |label, fs, two, fold| make(What { label, layout: &sun, module: &cast, vs: if fold { "shadow_fold" } else { "shadow_vs" }, fs, target: None, depth: Some((SHADE, true, LessEqual, wgpu::DepthBiasState { constant: 2, slope_scale: 2.2, clamp: 0.0 })), two, samples: 1, meshes: if fold { Takes::Pieces } else { Takes::Meshes } });
        let full = |label, layout, fs, format, blend, samples| make(What { label, layout, module: &post, vs: "full", fs: Some(fs), target: Some((format, blend)), depth: None, two: true, samples, meshes: Takes::Nothing });
        let depth_one = if let Some(format) = l.as_color {
            let named = module("depth as colour", DEPTH_AS_COLOR.into()); let own = layout(&[&l.post_gl]);
            make(What { label: "depth as colour", layout: &own, module: &named, vs: "full", fs: Some("depth_one"), target: Some((format, None)), depth: None, two: true, samples: 1, meshes: Takes::Nothing })
        } else if t.samples > 1 {
            let many = module("depth of many", "@group(0) @binding(0) var pic: texture_depth_multisampled_2d;\n@vertex fn full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0.0, 1.0); }\n@fragment fn depth_one(@builtin(position) p: vec4f) -> @builtin(frag_depth) f32 { return textureLoad(pic, vec2i(p.xy), 0); }".into());
            let own = layout(&[&l.post_ms]);
            make(What { label: "depth of many", layout: &own, module: &many, vs: "full", fs: Some("depth_one"), target: None, depth: Some((DEPTH, true, Always, none)), two: true, samples: 1, meshes: Takes::Nothing })
        } else { make(What { label: "depth copy", layout: &deep, module: &post, vs: "full", fs: Some("depth_one"), target: None, depth: Some((DEPTH, true, Always, none)), two: true, samples: 1, meshes: Takes::Nothing }) };
        Self {
            solid: [model("solid", "solid", false, None, true, false), model("solid, both sides", "solid", true, None, true, false), model("fading", "fading", true, None, true, false),
                model("solid pieces", "solid", false, None, true, true), model("solid pieces, both sides", "solid", true, None, true, true), model("fading pieces", "fading", true, None, true, true)],
            glass: model("glass", "glass", true, Some(OVER), false, false), ghost: model("ghost", "ghost", false, Some(OVER), true, false),
            shadow: [shade("shadow", None, false, false), shade("shadow, both sides", None, true, false), shade("shadow, thinned", Some("shadow_fs"), true, false),
                shade("shadow of pieces", None, false, true), shade("shadow of pieces, both sides", None, true, true), shade("shadow of pieces, thinned", Some("shadow_fs"), true, true)],
            depth_one,
            occlude: full("occlusion", &deep, "occlude", F::R8Unorm, None, 1),
            occlude_put: make(What { label: "occlusion laid on", layout: &deep, module: &post, vs: "full", fs: Some("occlude_put"), target: Some((hdr, Some(blend(wgpu::BlendFactor::Dst, wgpu::BlendFactor::Zero)))), depth: Some((DEPTH, false, Always, none)), two: true, samples: t.samples, meshes: Takes::Nothing }),
            bloom_first: full("bloom first", &flat, "bloom_first", hdr, None, 1), bloom_down: full("bloom down", &flat, "bloom_down", hdr, None, 1),
            bloom_up: full("bloom up", &flat, "bloom_up", hdr, Some(blend(wgpu::BlendFactor::SrcAlpha, wgpu::BlendFactor::One)), 1),
            present: full("present", &flat, "present", out, None, 1),
        }
    }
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
        for quality in [Quality::Low, Quality::High] { for code in sources(&tier(&Settings { quality, ..Default::default() }, false, 8192)) {
            let scope = d.push_error_scope(wgpu::ErrorFilter::Validation);
            let m = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(code.clone().into()) });
            for e in block(m.get_compilation_info()).messages { let l = e.location.map_or(0, |l| l.line_number as usize); println!("{}\n   > {}", e.message, code.lines().nth(l.max(1) - 1).unwrap_or("")); bad += 1; }
            block(scope.pop());
        } }
        assert_eq!(bad, 0);
    }
}
