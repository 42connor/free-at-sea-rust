//! What is drawn, said without saying how: the contract between whatever makes pictures of the world (`fas_models`,
//! `fas_view`) and whatever puts them on the screen (`fas_gfx`). No GPU types here, so models can be built and tested
//! anywhere. Lengths are metres, y is up, the still sea is y = 0. Colours are LINEAR rgb unless they say otherwise.
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};

/// How a surface takes light. Kept in each vertex so that one pipeline draws everything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mat {
    /// Painted, wooden, stone: rough and dull.
    Matte = 0,
    /// Wet or polished: skin of a fish, varnish, wet rock.
    Sheen = 1,
    Metal = 2,
    /// Seen through (drawn in the see-through pass; alpha from the instance's tint.a).
    Glass = 3,
    /// Gives its own light after dark (lamps, windows): scaled by the night.
    Lamp = 4,
    /// Gives its own light always (fire, glowing life).
    Glow = 5,
    /// Leaves and grass: lit from both sides, moved by the wind by `sway`.
    Leaf = 6,
    /// Canvas and cloth: lit from both sides, flutters by `sway`.
    Cloth = 7,
    /// Weed and soft coral: lit from both sides, moved by the swell by `sway`.
    Weed = 8,
}

/// One corner. 24 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct Vertex {
    pub pos: [f32; 3],
    /// Unit normal, snorm8 (w unused).
    pub normal: [i8; 4],
    /// sRGB-encoded colour, and baked ambient light in a (255 = open).
    pub color: [u8; 4],
    /// [Mat, sway 0..255, spare, spare].
    pub kind: [u8; 4],
}

fn srgb8_slow(linear: f32) -> u8 {
    let c = linear.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0 + 0.5) as u8
}
/// Linear to sRGB without a power each time: a guess from a table, then stepped to the exact one. Every corner of every model asks three times.
pub fn srgb8(linear: f32) -> u8 {
    static TABLE: std::sync::OnceLock<([u8; 1025], [f32; 257])> = std::sync::OnceLock::new();
    let (guess, from) = TABLE.get_or_init(|| {
        // from[k]: the least linear value that comes out as k.
        let from = std::array::from_fn(|k| { if k == 0 { return f32::NEG_INFINITY; } if k > 255 { return f32::INFINITY; } let s = (k as f32 - 0.5) / 255.0; if s <= 0.040_45 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) } });
        (std::array::from_fn(|i| { let r = i as f32 / 1024.0; srgb8_slow(r * r) }), from)
    });
    let c = if linear.is_nan() { 0.0 } else { linear.clamp(0.0, 1.0) };
    let mut k = guess[(c.sqrt() * 1024.0) as usize] as usize;
    while c >= from[k + 1] { k += 1; }
    while c < from[k] { k -= 1; }
    k as u8
}
#[cfg(test)]
mod tests {
    #[test]
    fn the_quick_srgb_is_the_slow_one() {
        for i in -10..=1_000_010 { let c = i as f32 * 1e-6; let (a, b) = (super::srgb8(c) as i32, super::srgb8_slow(c) as i32); assert!(a == b || ((a - b).abs() == 1 && super::srgb8_slow(c + 2e-6) != super::srgb8_slow(c - 2e-6)), "{c}: {a} {b}"); }
        assert_eq!(super::srgb8(f32::NAN), 0);
    }
}
/// A hex colour (0xA87F4F, as art-direction.md gives them) as linear rgb.
pub fn hex(h: u32) -> Vec3 {
    let f = |v: u32| {
        let c = (v & 255) as f32 / 255.0;
        if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    Vec3::new(f(h >> 16), f(h >> 8), f(h))
}

impl Vertex {
    pub fn new(pos: Vec3, normal: Vec3, color: Vec3, mat: Mat) -> Self {
        let n = normal.normalize_or_zero() * 127.0;
        Self {
            pos: pos.to_array(),
            normal: [n.x as i8, n.y as i8, n.z as i8, 0],
            color: [srgb8(color.x), srgb8(color.y), srgb8(color.z), 255],
            kind: [mat as u8, 0, 0, 0],
        }
    }
    pub fn ao(mut self, open: f32) -> Self { self.color[3] = (open.clamp(0.0, 1.0) * 255.0) as u8; self }
    pub fn sway(mut self, s: f32) -> Self { self.kind[1] = (s.clamp(0.0, 1.0) * 255.0) as u8; self }
}

/// A mesh: triangles, counter-clockwise seen from outside.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshData {
    pub verts: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.verts.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), v| {
            let p = Vec3::from(v.pos);
            (a.min(p), b.max(p))
        })
    }
    pub fn is_empty(&self) -> bool { self.indices.is_empty() }
    pub fn triangles(&self) -> usize { self.indices.len() / 3 }
}

/// A mesh with its coarser versions, finest first: each with the distance (metres, for an instance of scale 1) out to
/// which it is drawn. Past the last it is not drawn at all.
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub lods: Vec<(MeshData, f32)>,
}
impl Model {
    pub fn single(mesh: MeshData, far: f32) -> Self { Self { lods: vec![(mesh, far)] } }
}

/// The number a model has: given by whoever keeps the library (`fas_models::Library`), dense from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ModelId(pub u16);

/// How a model's vertices are moved by the vertex shader, besides its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Anim {
    #[default]
    None = 0,
    /// A fish's body wave side to side, growing toward the tail (-x is the tail; models swim toward +x).
    Swim = 1,
    /// A whale's or a dolphin's: up and down.
    Fluke = 2,
    /// Wings: what is far from x's axis (|z|) goes up and down. Birds, rays.
    Flap = 3,
    /// A jelly's bell: squeezes in and out about y.
    Pulse = 4,
    /// Turns about its own x axis, `amp` turns a second (propellers).
    SpinX = 5,
    /// Turns about its own y axis.
    SpinY = 6,
}

/// One copy of a model. 64 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct Instance {
    /// The affine transform's three rows (x, y, z; translation in w).
    pub rows: [[f32; 4]; 3],
    /// Multiplies the model's colour; unorm8, linear; a is how solid it is (glass, ghosts, fading).
    pub tint: [u8; 4],
    /// [Anim, amp 0..255 → 0..1 (or turns a second /16), flags, spare]. Flags: 1 = a ghost (blue-lit, see-through), 2 = ghost refused (red), 4 = highlighted, 8 = casts no shadow.
    pub anim: [u8; 4],
    /// The moment of the wave its animation is at, radians.
    pub phase: f32,
    pub spare: f32,
}
pub const GHOST: u8 = 1;
pub const REFUSED: u8 = 2;
pub const LIT: u8 = 4;
pub const NO_SHADOW: u8 = 8;

impl Instance {
    pub fn new(m: Mat4) -> Self {
        let r = m.transpose();
        Self { rows: [r.x_axis.to_array(), r.y_axis.to_array(), r.z_axis.to_array()], tint: [255; 4], anim: [0; 4], phase: 0.0, spare: 0.0 }
    }
    pub fn at(pos: Vec3, yaw: f32, scale: f32) -> Self { Self::new(Mat4::from_scale_rotation_translation(Vec3::splat(scale), turn(yaw), pos)) }
    pub fn tinted(mut self, c: Vec3) -> Self {
        for (t, v) in self.tint.iter_mut().zip(c.to_array()) { *t = (v.clamp(0.0, 1.0) * 255.0) as u8; }
        self
    }
    pub fn alpha(mut self, a: f32) -> Self { self.tint[3] = (a.clamp(0.0, 1.0) * 255.0) as u8; self }
    pub fn anim(mut self, kind: Anim, amp: f32, phase: f32) -> Self { self.anim[0] = kind as u8; self.anim[1] = (amp.clamp(0.0, 1.0) * 255.0) as u8; self.phase = phase; self }
    pub fn flag(mut self, f: u8) -> Self { self.anim[2] |= f; self }
    /// Makes it shine with its own colour (the model's times the tint), in the dark too: 0 not at all, 1 six times as
    /// bright as white paper in the sun; from about 0.2 the bloom takes it up. Kept in `anim[3]`.
    pub fn glow(mut self, k: f32) -> Self { self.anim[3] = (k.clamp(0.0, 1.0) * 255.0) as u8; self }
    pub fn pos(&self) -> Vec3 { Vec3::new(self.rows[0][3], self.rows[1][3], self.rows[2][3]) }
    pub fn mat(&self) -> Mat4 { Mat4::from_cols(self.rows[0].into(), self.rows[1].into(), self.rows[2].into(), Vec4::W).transpose() }
}

/// The one rule for headings everywhere: yaw 0 looks along +x, and turns toward +z (clockwise from above). Models face +x.
pub fn turn(yaw: f32) -> Quat { Quat::from_rotation_y(-yaw) }
pub fn ahead(yaw: f32) -> Vec3 { Vec3::new(yaw.cos(), 0.0, yaw.sin()) }

/// What is drawn this frame only, gathered by model: things that move. The renderer keeps its buffers from frame to frame.
#[derive(Default)]
pub struct DrawList {
    pub by_model: Vec<Vec<Instance>>,
}
impl DrawList {
    pub fn clear(&mut self) { for v in &mut self.by_model { v.clear(); } }
    pub fn push(&mut self, m: ModelId, i: Instance) {
        let n = m.0 as usize;
        if self.by_model.len() <= n { self.by_model.resize_with(n + 1, Vec::new); }
        self.by_model[n].push(i);
    }
    pub fn len(&self) -> usize { self.by_model.iter().map(Vec::len).sum() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}

/// A set of copies that stays as it is between changes: what grows on a chunk of land, a structure's parts. Uploaded once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SetKey(pub u64);

/// A piece of ground, meshed in world metres about `origin` (add it to each vertex).
#[derive(Clone, Debug, Default)]
pub struct ChunkMesh {
    pub origin: Vec3,
    pub mesh: MeshData,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChunkKey { pub lod: u8, pub x: i32, pub z: i32 }

/// Changes to what the renderer keeps. Made by the view as things change, drained by the renderer.
pub enum Upload {
    Chunk(ChunkKey, ChunkMesh),
    DropChunk(ChunkKey),
    /// The copies of a static set, in the set's own frame.
    Set(SetKey, Vec<(ModelId, Vec<Instance>)>),
    DropSet(SetKey),
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub yaw: f32,
    /// Up is positive.
    pub pitch: f32,
    pub roll: f32,
    /// The whole vertical angle seen, radians.
    pub fov: f32,
    pub near: f32,
}
impl Camera {
    pub fn forward(&self) -> Vec3 { let (s, c) = self.pitch.sin_cos(); Vec3::new(self.yaw.cos() * c, s, self.yaw.sin() * c) }
    pub fn right(&self) -> Vec3 { Vec3::new(-self.yaw.sin(), 0.0, self.yaw.cos()) }
}

/// The light, the air and the weather of the moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub zenith: Vec3,
    pub horizon: Vec3,
    /// The sun's (by night the moon's) light.
    pub sun: Vec3,
    /// Toward the sun (or moon).
    pub sun_dir: Vec3,
    /// 0 day to 1 night.
    pub night: f32,
    /// Cloud: 0 clear, 0.35 broken, 1 a storm's lid.
    pub overcast: f32,
    pub rain: f32,
    /// Snow instead of rain, 0 to 1.
    pub snow: f32,
    /// Standing mist, 0 to 1.
    pub mist: f32,
    /// Lightning now, 0 to 1.
    pub flash: f32,
    pub wind: Vec2,
    /// Northern lights, 0 to 1.
    pub aurora: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sea {
    /// The deep's colour.
    pub deep: Vec3,
    /// The swell's height against an ordinary sea (fas_core::swell draws the same trains).
    pub calm: f32,
    /// How far a diver sees against ordinary water: over 1 is murkier.
    pub murk: f32,
    /// The sea's own light where it is broken, at night, 0 to 1 and beyond for a glowing sea.
    pub glow: f32,
}
/// A lamp, a fire: reach in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light { pub pos: Vec3, pub reach: f32, pub color: Vec3 }
/// A hull's wake or a swimmer's: where, which way, how fast (m/s), how wide (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wake { pub pos: Vec2, pub yaw: f32, pub speed: f32, pub width: f32 }
/// Rings spreading from a splash: `age` seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ripple { pub pos: Vec2, pub age: f32, pub strength: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Puff { Spray, Smoke, Bubble, Spark, Mote, Splash, Leaf }
/// One soft point of something in the air or the water, turned to the eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle { pub pos: Vec3, pub size: f32, pub color: Vec4, pub kind: Puff, pub vel: Vec3 }

/// Everything one picture needs besides what the renderer already holds.
pub struct Frame<'a> {
    /// Seconds, the swell's own clock: must be the one the simulation floats things by.
    pub time: f32,
    pub dt: f32,
    pub camera: Camera,
    pub sky: Sky,
    pub sea: Sea,
    pub draws: &'a DrawList,
    /// Drawn over everything with the near plane pulled in and no shadow: the hand and what it holds (eye space: +x ahead, +y up, +z right).
    pub hand: &'a DrawList,
    /// Where each static set that moves is now (structures riding the swell); sets not named stand at the origin.
    pub set_roots: &'a [(SetKey, Mat4)],
    pub lights: &'a [Light],
    pub wakes: &'a [Wake],
    pub ripples: &'a [Ripple],
    pub particles: &'a [Particle],
    /// Dry rooms under water: boxes (min, max) with the sea not drawn inside.
    pub dry: &'a [(Vec3, Vec3)],
    /// Dry dug space below the sea's level: spheres (x, y, z, radius) with no sea, fog or waterline inside. The first 16 are used.
    pub holes: &'a [[f32; 4]],
    pub uploads: Vec<Upload>,
    /// The telescope's round, 0 none to 1 full. The hurt red, 0 to 1. Dark (sleep), 0 to 1.
    pub scope: f32,
    pub hurt: f32,
    pub dark: f32,
}
