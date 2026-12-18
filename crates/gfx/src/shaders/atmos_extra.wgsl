// Group 1 of the sky, the sea and the particles. Must match `Extra` in atmos.rs.
struct Extra {
  drift: vec4f,    // how far the low clouds and the high have been blown, in tiles of the noise
  rain: vec4f,     // how far rain has come, metres; w: how many fall, 0..1
  snow: vec4f,     // the same for snow; w: share that is snow
  bolt: vec4f,     // the way to it (x, z), its shape's number, how bright
  meteor: vec4f,   // where a shooting star is; w how bright
  trail: vec4f,    // where its tail ends; w the rainbow 0..1
  sea: vec4f,      // how lively the small waves are, whitecaps 0..1, the wind's way (x, z)
  // What moves on the sea, summed in f64 and wrapped (atmos/flow.rs): the shader counts places from the eye and adds these.
  phase: vec4f,              // each swell train's phase at the eye
  more: array<vec4f, 4>,     // waves that only light the water: k (x, z), height at calm 1, phase at the eye
  lay: array<vec4f, 6>,      // the ripple layers and the spindrift: its x axis (cos, sin), and where the eye is in it, in tiles
  lace: vec4f,               // where the eye is in the two layers of foam lace, in tiles
  flow: vec4f,               // how far the cat's paws (xy) and the gusts (zw) have been blown, in tiles
  eyew: vec4f,               // the eye's x and z wrapped to 1024 m; where it is in the froth, in tiles
  glow: vec4f,               // the sea's own light now, its blooms, unused, unused
};
@group(1) @binding(0) var<uniform> x: Extra;
@group(1) @binding(1) var ripple_tex: texture_2d<f32>;   // slopes in standard deviations (rg), foam (b), slope squared (a)
@group(1) @binding(2) var ripple_smp: sampler;

fn hash21(p: vec2f) -> f32 {
  var q = fract(vec3f(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
fn hash22(p: vec2f) -> vec2f {
  var q = fract(vec3f(p.xyx) * vec3f(0.1031, 0.1030, 0.0973));
  q += dot(q, q.yzx + 33.33);
  return fract((q.xx + q.yz) * q.zy);
}

const CLOUD_HIGH = 1100.0;
fn cloud_at(p: vec2f) -> vec2f { return p / 9000.0 + x.drift.xy; }
fn cloud_edge() -> f32 { return mix(0.565, 0.36, smoothstep(0.0, 0.75, g.sun.w)); }
fn cloud_thick(q: vec2f, fine: bool) -> f32 {
  let a = textureSampleLevel(noise_tex, linear_rep, q, 0.0).r;
  let b = textureSampleLevel(noise_tex, linear_rep, q * 3.7 + vec2f(0.31, 0.77), 0.0).r;
  var n = a * 0.60 + b * 0.28;
  if (fine) {
    n += textureSampleLevel(noise_tex, linear_rep, q * 13.1 - x.drift.xy * 2.0, 0.0).r * 0.085;
    n += textureSampleLevel(noise_tex, linear_rep, q * 41.0 + x.drift.yx * 5.0, 0.0).r * 0.035;
  } else { n += 0.06; }
  return n;
}
/// The low deck along `d`: its colour, and how much of it there is.
fn clouds(d: vec3f, base: vec3f, fine: bool) -> vec4f {
  if (d.y < 0.004) { return vec4f(0.0); }
  let over = g.sun.w;
  let q = cloud_at(g.eye.xz + d.xz * (CLOUD_HIGH / (d.y + 0.07)));
  let n = cloud_thick(q, fine);
  let edge = cloud_edge();
  let soft = mix(0.085, 0.16, over);
  var a = smoothstep(edge, edge + soft, n);
  let storm = smoothstep(0.55, 1.0, over);
  a = max(a, storm);
  if (a < 0.003) { return vec4f(0.0); }
  let thick = smoothstep(edge, edge + 0.30, n);
  let night = g.sun_dir.w;
  let mu = max(dot(d, g.sun_dir.xyz), 0.0);
  let up = smoothstep(-0.08, 0.10, g.sun_dir.y);
  // Lit where it thins toward the sun.
  let to_sun = normalize(g.sun_dir.xz + vec2f(1e-4, 0.0)) * 0.018;
  let ahead = cloud_thick(q + to_sun, false);
  let facing = clamp((n - ahead) * 5.5 + 0.55, 0.0, 1.0);
  let amb = mix(g.horizon.rgb, g.zenith.rgb, 0.45);
  let shade = amb * (1.05 - 0.42 * thick) + g.sun.rgb * 0.06 * up;
  let bright = g.sun.rgb * (0.20 + 0.34 * facing) + g.horizon.rgb * 0.35;
  var c = mix(shade, bright, up * (0.25 + 0.75 * facing) * (1.0 - 0.55 * thick));
  let mu2 = mu * mu;
  let mu8 = mu2 * mu2 * mu2 * mu2;
  c += g.sun.rgb * (mu8 * mu8 * 1.1 + mu2 * 0.10) * (1.0 - thick) * up * mix(1.0, 0.5, night);
  let tw = air_twilight();
  if (tw > 0.0) {
    // Under a low sun the bellies take its colour: gold toward it, rose away.
    let az = dot(normalize(d.xz), normalize(g.sun_dir.xz + vec2f(1e-4, 0.0))) * 0.5 + 0.5;
    let warm = mix(vec3f(1.0, 0.50, 0.58), mix(vec3f(1.0, 0.28, 0.12), vec3f(1.0, 0.62, 0.30), smoothstep(-0.03, 0.2, g.sun_dir.y)), az * az);
    let low = 1.0 - smoothstep(0.12, 0.45, g.sun_dir.y);
    c = mix(c, warm * air_luma(c) * 1.5, tw * low * 0.65 * (0.45 + 0.55 * az));
    c += warm * air_luma(g.horizon.rgb) * tw * low * (0.10 + 0.55 * az * az) * (1.0 - 0.6 * thick);
  }
  c *= mix(1.0, 0.55 + 1.6 * mu8, night * (1.0 - storm));
  if (storm > 0.0) {
    // A lid in rolls, with ragged paler scud under it.
    let grey = air_luma(g.horizon.rgb) * vec3f(0.84, 0.95, 1.02);
    let roll = smoothstep(0.30, 0.72, n);
    let scud = textureSampleLevel(noise_tex, linear_rep, q * vec2f(2.3, 4.1) + x.drift.zw * 3.0, 0.0).r;
    let lid = grey * mix(0.66, 0.20, roll) * (0.80 + 0.55 * smoothstep(0.45, 0.8, scud)) * mix(1.1, 0.8, smoothstep(0.1, 0.7, d.y));
    c = mix(c, lid, storm);
  }
  let toward = pow(max(dot(normalize(d.xz), x.bolt.xy), 0.0), 6.0);
  c += vec3f(0.60, 0.72, 1.0) * g.horizon.w * over * (0.12 + 1.6 * toward * exp(-d.y * 2.5)) * (0.35 + 1.1 * n);
  // Far off it goes into the haze.
  let far = exp(-d.y * mix(13.0, 8.0, storm));
  c = mix(c, base, far);
  return vec4f(c, a * (1.0 - far * far));
}
/// The low deck as ripples show it: soft, and cheap.
fn clouds_mirrored(d: vec3f) -> vec4f {
  let over = g.sun.w;
  let q = cloud_at(g.eye.xz + d.xz * (CLOUD_HIGH / (max(d.y, 0.0) + 0.07)));
  let n = textureSampleLevel(noise_tex, linear_rep, q, 2.5).r * 0.75 + textureSampleLevel(noise_tex, linear_rep, q * 3.7 + vec2f(0.31, 0.77), 3.0).r * 0.25;
  let edge = cloud_edge();
  let a = smoothstep(edge - 0.06, edge + 0.22, n);
  let up = smoothstep(-0.08, 0.10, g.sun_dir.y);
  let grey = air_luma(g.horizon.rgb) * vec3f(0.74, 0.95, 1.10) * mix(0.70, 0.32, a);
  let c = mix(g.horizon.rgb * 0.75 + g.sun.rgb * (0.16 * up), grey, smoothstep(0.55, 1.0, over));
  return vec4f(c, max(a, smoothstep(0.55, 1.0, over)) * 0.8 * smoothstep(0.02, 0.2, d.y));
}
/// How much of the sun comes past the clouds to a point of the sea.
fn cloud_shadow(p: vec3f) -> f32 {
  let over = g.sun.w;
  if (g.sun_dir.y < 0.03) { return 1.0; }
  let q = cloud_at(p.xz + g.sun_dir.xz / max(g.sun_dir.y, 0.12) * CLOUD_HIGH);
  let edge = cloud_edge();
  return 1.0 - 0.72 * smoothstep(edge - 0.01, edge + 0.14, cloud_thick(q, false)) * (1.0 - smoothstep(0.6, 1.0, over));
}
