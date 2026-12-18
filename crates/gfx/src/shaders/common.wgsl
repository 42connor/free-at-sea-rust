// What every shader shares. Must match globals.rs. Group 0: this, the same for the whole frame.
struct Globals {
  view_proj: mat4x4f,       // reversed z: 1 near, 0 far (infinite far plane)
  inv_view_proj: mat4x4f,
  shadow: array<mat4x4f, 3>,
  shadow_far: vec4f,        // the three cascades' far distances; w = texel size 1/n
  eye: vec4f,               // xyz; w = 1 when the eye is under the water
  sun_dir: vec4f,           // toward it; w = night 0..1
  sun: vec4f,               // its light; w = overcast
  zenith: vec4f,            // w = mist
  horizon: vec4f,           // w = flash
  deep: vec4f,              // the sea's colour; w = murk
  sea: vec4f,               // calm, glow, rain, snow
  wind: vec4f,              // x, z, aurora, unused
  time: vec4f,              // seconds, dt, frame count, unused
  screen: vec4f,            // width, height, 1/width, 1/height (of the scene's target)
  trains: array<vec4f, 4>,  // fas_core swell trains: k*dir.x, k*dir.z, height*calm, speed
  lights: array<vec4f, 32>, // pairs: (pos, reach), (colour, 0); 16 lights, nearest first
  counts: vec4f,            // lights, wakes, ripples, dry boxes
  wakes: array<vec4f, 32>,  // pairs: (x, z, yaw, speed), (width, 0, 0, 0); 16
  ripples: array<vec4f, 16>,// (x, z, age, strength)
  dry: array<vec4f, 16>,    // pairs: min, max; 8
  holes: array<vec4f, 16>,  // added by SEA: dry dug space below the sea's level, spheres (x, y, z, radius)
  hole_n: vec4f,            // how many of them, and 1 when the eye is in one
};
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var shadow_map: texture_depth_2d_array;
@group(0) @binding(2) var shadow_cmp: sampler_comparison;
@group(0) @binding(3) var noise_tex: texture_2d<f32>;   // tiling 256²: r fbm, g worley, b blue noise, a ripple height
@group(0) @binding(4) var linear_rep: sampler;
@group(0) @binding(5) var linear_clamp: sampler;

// ---- Added by GFX ----
// time.w = what distances are multiplied by to choose a LOD (below 1 when zoomed in).
// shadow[i] takes a world point straight to (u, v, depth) of layer i, all 0..1 (v down). Depth grows AWAY from the sun,
// and the compare is LessEqual: 1 = lit. shadow_far.xyz are each cascade's reach from the eye (0 = no shadows at all).
// One tap, good in any stage: 1 lit, 0 in shade. Past the last cascade it is lit.
fn sun_shadow(p: vec3f) -> f32 {
  for (var i = 0; i < 3; i++) {
    let s = (g.shadow[i] * vec4f(p, 1.0)).xyz;
    if (g.shadow_far[i] > 0.0 && all(s > vec3f(0.005, 0.005, 0.0)) && all(s < vec3f(0.995, 0.995, 1.0))) {
      return textureSampleCompareLevel(shadow_map, shadow_cmp, s.xy, i, s.z);
    }
  }
  return 1.0;
}
// The swell's height at a point (fas_core::swell's sums). trains[i] = (k*dir.x, k*dir.z, height*calm, speed).
fn swell_height(p: vec2f) -> f32 {
  var h = 0.0;
  for (var i = 0; i < 4; i++) { let t = g.trains[i]; h += t.z * sin(dot(t.xy, p) - t.w * g.time.x); }
  return h;
}
