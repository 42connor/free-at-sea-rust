//! The frame's uniform, shared by every shader (shaders/common.wgsl must match).
use bytemuck::{Pod, Zeroable};
use fas_draw::{Camera, Frame};
use glam::{DMat4, Mat4, Vec2, Vec3, Vec4, vec2};
pub const LIGHTS: usize = 16; pub const WAKES: usize = 16; pub const RIPPLES: usize = 16; pub const DRY: usize = 8; pub const HOLES: usize = 16;
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Globals {
    pub view_proj: Mat4, pub inv_view_proj: Mat4, pub shadow: [Mat4; 3], pub shadow_far: Vec4, pub eye: Vec4, pub sun_dir: Vec4, pub sun: Vec4, pub zenith: Vec4, pub horizon: Vec4, pub deep: Vec4, pub sea: Vec4, pub wind: Vec4, pub time: Vec4, pub screen: Vec4,
    pub trains: [Vec4; 4], pub lights: [Vec4; LIGHTS * 2], pub counts: Vec4, pub wakes: [Vec4; WAKES * 2], pub ripples: [Vec4; RIPPLES], pub dry: [Vec4; DRY * 2],
    /// Added by SEA: dry dug space below the sea's level, spheres (x, y, z, radius); then how many, and 1 when the eye is in one.
    pub holes: [Vec4; HOLES], pub hole_n: Vec4,
}
pub const COMMON: &str = include_str!("shaders/common.wgsl");

/// fas_core::swell::TRAINS again (gfx does not know the core): direction, length, height, speed.
pub const TRAINS: [(Vec2, f32, f32, f32); 4] = [
    (Vec2::new(1.0, 0.35), 88.0, 0.62, 0.84), (Vec2::new(0.8, -0.6), 47.0, 0.30, 1.14),
    (Vec2::new(-0.2, 1.0), 23.0, 0.12, 1.64), (Vec2::new(1.0, 0.9), 12.5, 0.055, 2.22),
];
/// How high the swell stands at a point, as the shaders draw it.
pub fn swell(x: f32, z: f32, time: f32, calm: f32) -> f32 {
    TRAINS.iter().map(|&(d, len, high, speed)| { let k = d.normalize() * (std::f32::consts::TAU / len); high * calm * (k.x * x + k.y * z - speed * time).sin() }).sum()
}
/// A number that is safe to hand to the GPU.
pub fn sane(v: f32) -> f32 { if v.is_finite() { v } else { 0.0 } }

/// The eye as the renderer uses it.
#[derive(Clone, Copy, Debug)]
pub struct Eye { pub pos: Vec3, pub fwd: Vec3, pub right: Vec3, pub up: Vec3, /// Tan of half the angle, across and up.
    pub tan: Vec2, pub near: f32, pub view_proj: Mat4, pub inverse: Mat4 }
impl Eye {
    pub fn new(c: &Camera, aspect: f32) -> Self {
        let aspect = if aspect.is_finite() && aspect > 0.01 { aspect } else { 1.0 };
        let c = Camera { eye: c.eye.to_array().map(sane).into(), yaw: sane(c.yaw), pitch: sane(c.pitch).clamp(-1.5607, 1.5607), roll: sane(c.roll), fov: sane(c.fov).clamp(0.01, 2.8), near: sane(c.near).clamp(0.005, 10.0) };
        let fwd = c.forward().normalize_or(Vec3::X);
        let r0 = c.right(); let u0 = r0.cross(fwd);
        // Positive roll tips the head to the right.
        let (s, k) = c.roll.sin_cos();
        let (right, up) = (r0 * k - u0 * s, u0 * k + r0 * s);
        let ty = (c.fov * 0.5).tan(); let tan = vec2(ty * aspect, ty);
        let proj = DMat4::perspective_infinite_reverse_rh(c.fov as f64, aspect as f64, c.near as f64);
        let view = DMat4::look_to_rh(c.eye.as_dvec3(), fwd.as_dvec3(), up.as_dvec3());
        let vp = proj * view;
        Self { pos: c.eye, fwd, right, up, tan, near: c.near, view_proj: vp.as_mat4(), inverse: vp.inverse().as_mat4() }
    }
}
impl Globals {
    /// All but the shadows' part. `lod` goes in time.w, the near plane in wind.w.
    pub fn fill(&mut self, f: &Frame, e: &Eye, size: (u32, u32), lod: f32, count: u32) {
        let s = &f.sky;
        let v = |c: Vec3, w: f32| Vec4::new(sane(c.x), sane(c.y), sane(c.z), sane(w));
        let calm = sane(f.sea.calm); let time = sane(f.time);
        let in_hole = f.holes.iter().take(HOLES).any(|h| Vec3::new(h[0], h[1], h[2]).distance(e.pos) < h[3]);
        let dry = in_hole || f.dry.iter().any(|(a, b)| e.pos.cmpge(*a).all() && e.pos.cmple(*b).all());
        self.view_proj = e.view_proj; self.inv_view_proj = e.inverse;
        self.eye = v(e.pos, if !dry && e.pos.y < swell(e.pos.x, e.pos.z, time, calm) { 1.0 } else { 0.0 });
        self.sun_dir = v(s.sun_dir.normalize_or(Vec3::Y), s.night); self.sun = v(s.sun, s.overcast);
        self.zenith = v(s.zenith, s.mist); self.horizon = v(s.horizon, s.flash);
        self.deep = v(f.sea.deep, f.sea.murk); self.sea = Vec4::new(calm, sane(f.sea.glow), sane(s.rain), sane(s.snow));
        self.wind = Vec4::new(sane(s.wind.x), sane(s.wind.y), sane(s.aurora), e.near);
        self.time = Vec4::new(time, sane(f.dt), (count % 4096) as f32, lod);
        self.screen = Vec4::new(size.0 as f32, size.1 as f32, 1.0 / size.0 as f32, 1.0 / size.1 as f32);
        for (t, (d, len, high, speed)) in self.trains.iter_mut().zip(TRAINS) { let k = d.normalize() * (std::f32::consts::TAU / len); *t = Vec4::new(k.x, k.y, high * calm, speed); }
        // The nearest lights, counted from where their reach ends.
        let mut best = [(f32::MAX, 0usize); LIGHTS]; let mut n = 0;
        for (i, l) in f.lights.iter().enumerate() {
            let d = l.pos.distance(e.pos) - l.reach;
            if !d.is_finite() || l.reach <= 0.0 || d > 400.0 || (l.pos - e.pos).dot(e.fwd) < -l.reach { continue; }
            if n == LIGHTS && d >= best[n - 1].0 { continue; }
            if n < LIGHTS { n += 1; }
            let mut j = n - 1;
            while j > 0 && best[j - 1].0 > d { best[j] = best[j - 1]; j -= 1; }
            best[j] = (d, i);
        }
        for (k, b) in best[..n].iter().enumerate() { let l = &f.lights[b.1]; self.lights[k * 2] = v(l.pos, l.reach); self.lights[k * 2 + 1] = v(l.color, 0.0); }
        for (k, w) in f.wakes.iter().take(WAKES).enumerate() { self.wakes[k * 2] = Vec4::new(sane(w.pos.x), sane(w.pos.y), sane(w.yaw), sane(w.speed)); self.wakes[k * 2 + 1] = Vec4::new(sane(w.width), 0.0, 0.0, 0.0); }
        for (k, r) in f.ripples.iter().take(RIPPLES).enumerate() { self.ripples[k] = Vec4::new(sane(r.pos.x), sane(r.pos.y), sane(r.age), sane(r.strength)); }
        for (k, (a, b)) in f.dry.iter().take(DRY).enumerate() { self.dry[k * 2] = v(*a, 0.0); self.dry[k * 2 + 1] = v(*b, 0.0); }
        let mut holes = 0;
        for h in f.holes.iter().filter(|h| h.iter().all(|v| v.is_finite()) && h[3] > 0.0).take(HOLES) { self.holes[holes] = Vec4::from_array(*h); holes += 1; }
        for h in &mut self.holes[holes..] { *h = Vec4::ZERO; }
        self.hole_n = Vec4::new(holes as f32, if in_hole { 1.0 } else { 0.0 }, 0.0, 0.0);
        self.counts = Vec4::new(n as f32, f.wakes.len().min(WAKES) as f32, f.ripples.len().min(RIPPLES) as f32, f.dry.len().min(DRY) as f32);
    }
}
