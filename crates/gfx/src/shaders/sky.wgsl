// The whole sky: the gradient, sun and moon, stars, the Milky Way, northern lights, clouds, lightning, a rainbow.
fn stars(d: vec3f) -> vec3f {
  var sum = vec3f(0.0);
  let low = 1.0 - smoothstep(0.05, 0.5, d.y);
  // One pixel's angle.
  let px = 2.0 * g.screen.w / max(length(vec3f(g.view_proj[0][1], g.view_proj[1][1], g.view_proj[2][1])), 0.1);
  for (var i = 0; i < 2; i++) {
    let scale = select(260.0, 105.0, i == 0);
    let q = d.xz / (1.0 + d.y) * scale + f32(i) * 17.31;
    let id = floor(q);
    let h = hash21(id);
    if (h < select(0.80, 0.86, i == 0)) { continue; }
    let k = hash22(id + 3.3);
    let off = (fract(q) - 0.5 - (k - 0.5) * 0.7) / scale * (1.0 + d.y);
    let r = length(off) / max(px * 0.62, 0.0004);
    let m = hash21(id + 11.7);
    let bright = select(0.05 + 0.10 * m, pow(m, 8.0) * 5.0 + 0.16 + 0.3 * m, i == 0);
    let tw = 1.0 - (0.22 + 0.5 * low) * (0.5 + 0.5 * sin(g.time.x * (1.7 + 5.0 * k.x) + h * 61.0));
    sum += mix(vec3f(0.66, 0.80, 1.0), vec3f(1.0, 0.80, 0.58), k.y * k.y) * exp(-r * r) * bright * tw;
  }
  return sum * mix(vec3f(1.0), vec3f(1.0, 0.78, 0.6) * 0.4, low);
}
const GALAXY_POLE = vec3f(0.4205, 0.5507, -0.7209);
fn galaxy(d: vec3f) -> vec3f {
  let e1 = normalize(cross(GALAXY_POLE, vec3f(0.0, 1.0, 0.0)));
  let e2 = cross(GALAXY_POLE, e1);
  let lat = dot(d, GALAXY_POLE);
  if (abs(lat) > 0.5) { return vec3f(0.0); }
  let p = vec2f(dot(d, e2), dot(d, e1));
  let heart = 0.5 + 0.5 * dot(normalize(p), vec2f(0.56, 0.83));
  let a = textureSampleLevel(noise_tex, linear_rep, vec2f(p.x * 0.35 + p.y * 0.22, lat * 0.9), 0.0).r;
  let b = textureSampleLevel(noise_tex, linear_rep, vec2f(p.x * 0.9 - p.y * 0.7, lat * 2.4) + 0.4, 0.0).r;
  let n = a * 0.6 + b * 0.4;
  let u = (lat - 0.04 * (a - 0.5)) / (0.10 + 0.12 * heart * heart);
  let band = exp(-u * u) * (0.15 + 1.3 * smoothstep(0.35, 0.75, n)) + 0.20 * exp(-u * u * 0.25);
  let l = (lat + 0.10 * (b - 0.5)) / (0.018 + 0.03 * heart);
  let lane = exp(-l * l) * smoothstep(0.2, 0.7, heart);
  return mix(vec3f(0.36, 0.48, 0.90), vec3f(1.0, 0.74, 0.60), heart * smoothstep(0.4, 0.75, n)) * band * (0.30 + 0.7 * heart) * (1.0 - 0.8 * lane) * 0.115;
}
/// Curtains of light, walked through: folded ribbons on the ground plan, tall and thin, green at the foot and violet above.
fn aurora(d: vec3f, jitter: f32) -> vec3f {
  var sum = vec3f(0.0);
  var soft = vec3f(0.0);
  let t = g.time.x;
  for (var i = 0; i < 20; i++) {
    let f = (f32(i) + jitter) / 20.0;
    let high = 0.75 + 1.15 * f * f;
    let q = d.xz * (high / (d.y + 0.16));
    let w = textureSampleLevel(noise_tex, linear_rep, q * 0.10 + vec2f(t * 0.0011, -t * 0.0007), 1.0).r;
    let v = textureSampleLevel(noise_tex, linear_rep, q * vec2f(0.20, 0.12) + w * 0.55 + vec2f(-t * 0.0016, t * 0.0009), 0.0).r;
    let line = 1.0 - smoothstep(0.0, 0.075, abs(v - 0.5));
    let ray = 0.45 + 0.9 * textureSampleLevel(noise_tex, linear_rep, vec2f(q.x * 0.9 + q.y * 0.5 + t * 0.004, w), 0.0).r;
    let tint = mix(mix(vec3f(0.10, 1.0, 0.42), vec3f(0.08, 0.75, 0.75), smoothstep(0.1, 0.45, f)), vec3f(0.62, 0.18, 0.85), smoothstep(0.35, 0.95, f));
    soft = mix(soft, tint * line * ray * smoothstep(0.30, 0.55, w), 0.5);
    sum += soft * exp(-f * 2.4) * smoothstep(0.0, 0.08, f + 0.03);
  }
  return sum * 0.20 * smoothstep(0.02, 0.22, d.y) * (1.0 - 0.6 * smoothstep(0.6, 1.0, d.y));
}
fn bolt_line(u: vec2f, seed: f32, wide: f32) -> f32 {
  let w = (textureSampleLevel(noise_tex, linear_rep, vec2f(seed, u.y * 0.55), 0.0).r - 0.5) * 0.30
        + (textureSampleLevel(noise_tex, linear_rep, vec2f(seed + 0.37, u.y * 3.1), 0.0).r - 0.5) * 0.07;
  let e = abs(u.x - w * smoothstep(0.62, 0.35, u.y));
  return wide / (e + wide * 0.35);
}
fn lightning(d: vec3f) -> vec3f {
  if (x.bolt.w < 0.02 || d.y < 0.0 || d.y > 0.75) { return vec3f(0.0); }
  let side = dot(d.xz, vec2f(-x.bolt.y, x.bolt.x));
  if (dot(d.xz, x.bolt.xy) < 0.1 || abs(side) > 0.5) { return vec3f(0.0); }
  let u = vec2f(side, d.y);
  var b = pow(bolt_line(u, x.bolt.z, 0.0016), 1.5);
  // A branch, thinner, that gives out on its way down.
  let fork = smoothstep(0.10, 0.22, u.y) * smoothstep(0.36, 0.30, u.y);
  b += pow(bolt_line(vec2f(u.x + (0.34 - u.y) * 0.45, u.y), x.bolt.z + 0.51, 0.0009), 1.5) * fork;
  return vec3f(0.72, 0.82, 1.0) * min(b, 6.0) * x.bolt.w * 2.2 * smoothstep(0.62, 0.40, d.y);
}
fn bump(t: f32, c: f32, w: f32) -> f32 { let e = (t - c) / w; return max(0.0, 1.0 - e * e); }
fn spectrum(t: f32) -> vec3f { return vec3f(bump(t, 0.08, 0.34) + 0.25 * bump(t, 1.0, 0.18), bump(t, 0.45, 0.3), bump(t, 0.82, 0.3)); }
fn rainbow(d: vec3f) -> vec3f {
  if (x.trail.w < 0.01) { return vec3f(0.0); }
  let off = degrees(acos(clamp(-dot(d, g.sun_dir.xyz), -1.0, 1.0)));
  var b = spectrum((42.4 - off) / 2.0) + spectrum((off - 50.4) / 3.2) * 0.3;
  b += vec3f(0.16) * smoothstep(28.0, 40.6, off) * (1.0 - smoothstep(40.6, 41.2, off));
  return b * x.trail.w * (0.05 + 0.07 * air_luma(g.sun.rgb)) * smoothstep(0.0, 0.04, d.y) * (1.0 - 0.4 * smoothstep(0.1, 0.7, d.y));
}

/// Everything along `d`. `disc`: how sharp the sun is drawn (1 as it is; less, spread by the ripples it is seen through).
fn sky_all(d: vec3f, disc: f32, jitter: f32) -> vec3f {
  let base = sky_color(d);
  var c = base;
  let night = g.sun_dir.w;
  let over = g.sun.w;
  let y = max(d.y, 0.0);
  let k = clouds(d, base, true);
  let open = 1.0 - k.a;
  // Mares' tails, far above the weather.
  let fair = (1.0 - smoothstep(0.3, 0.8, over)) * smoothstep(0.02, 0.30, d.y) * (1.0 - 0.9 * night);
  if (fair * open > 0.02) {
    // Flat on a high deck as the low clouds are on theirs, so that it thins to lines along the horizon. The comb is short
    // and its way wanders: long straight fibres would all run to one point and stand up there as drips or rays.
    let q = d.xz / (y + 0.085) * 0.085 + x.drift.zw;
    let mass = textureSampleLevel(noise_tex, linear_rep, q * 0.83 + 0.2, 0.0).r;
    let turn = 0.5 + 3.2 * (textureSampleLevel(noise_tex, linear_rep, q * 0.31 + 0.6, 1.0).r - 0.5);
    let along = vec2f(cos(turn), sin(turn));
    // Drawn out by reading the fibres three times along their way, which bends with it and never shears.
    let fibre = q * 4.3 + mass * 0.22;
    let step = along * 0.034;
    let fine = (textureSampleLevel(noise_tex, linear_rep, fibre - step, 0.0).r + textureSampleLevel(noise_tex, linear_rep, fibre, 0.0).r + textureSampleLevel(noise_tex, linear_rep, fibre + step, 0.0).r) / 3.0;
    let wide = textureSampleLevel(noise_tex, linear_rep, q * 1.9 + along * 0.05, 0.0).r;
    let mu = max(dot(d, g.sun_dir.xyz), 0.0);
    let veil = smoothstep(0.42, 0.80, mass) * smoothstep(0.30, 0.78, wide * 0.5 + fine * 0.5) * fair;
    c += (g.horizon.rgb * 0.45 + g.sun.rgb * (0.07 + 0.30 * mu * mu * mu * mu)) * veil * 0.75;
  }
  if (night > 0.4 && open > 0.01 && d.y > 0.0) {
    let dark = smoothstep(0.55, 0.97, night) * (1.0 - smoothstep(0.06, 0.22, air_luma(c))) * open;
    if (dark > 0.01) { c += (stars(d) * smoothstep(0.0, 0.10, d.y) + galaxy(d) * smoothstep(0.02, 0.3, d.y)) * dark; }
    if (g.wind.z > 0.01) { c += aurora(d, jitter) * g.wind.z * smoothstep(0.5, 0.95, night) * open; }
    if (x.meteor.w > 0.01) {
      let ab = x.meteor.xyz - x.trail.xyz;
      let h = clamp(dot(d - x.trail.xyz, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
      let e = length(d - x.trail.xyz - ab * h) / (0.0005 + 0.0011 * h);
      c += vec3f(0.85, 0.92, 1.0) * exp(-e * e) * h * h * x.meteor.w * 2.5 * open;
    }
  }
  // The sun, or by night the moon. The angle from its middle, in radians.
  let moon = smoothstep(0.6, 0.9, night);
  let s = dot(d, g.sun_dir.xyz);
  let a = sqrt(max(2.0 * (1.0 - s), 0.0));
  let low = 1.0 - smoothstep(0.02, 0.35, g.sun_dir.y);
  let r = mix(0.0105 * (1.0 + 0.6 * low), 0.0165, moon) / disc;
  let light = mix(g.sun.rgb, vec3f(air_luma(g.sun.rgb)) * vec3f(1.05, 1.0, 0.90), moon * 0.7);
  if (a < r * 1.1) {
    let edge = smoothstep(r, r * 0.93, a);
    let limb = sqrt(max(1.0 - a * a / (r * r), 0.0));
    let east = normalize(cross(g.sun_dir.xyz, vec3f(0.0, 1.0, 0.0)) + vec3f(1e-4, 0.0, 0.0));
    let face = vec2f(dot(d - g.sun_dir.xyz, east), dot(d - g.sun_dir.xyz, cross(east, g.sun_dir.xyz))) / r;
    let seas = textureSampleLevel(noise_tex, linear_rep, face * 0.11 + vec2f(0.13, 0.42), 0.0).r;
    let pits = textureSampleLevel(noise_tex, linear_rep, face * 0.45 + 0.7, 0.0).r;
    let full = mix(18.0 * (0.55 + 0.45 * limb) * disc * disc, 4.6 * (0.30 + 0.70 * smoothstep(0.32, 0.60, seas)) * (0.8 + 0.35 * pits) * (0.75 + 0.25 * limb), moon);
    c = mix(c, light * full, edge * open * (1.0 - 0.95 * smoothstep(0.4, 0.9, over)));
  }
  let thin = open * (1.0 - smoothstep(0.35, 0.9, over)) * smoothstep(-0.12, 0.02, g.sun_dir.y);
  c += light * (exp(-a * 60.0) * mix(0.75, 0.30, moon) + exp(-a * 14.0) * mix(0.10 + 0.16 * low, 0.10, moon)) * thin;
  c += rainbow(d) * (1.0 - 0.6 * k.a);
  c = mix(c, k.rgb, k.a);
  c += light * exp(-a * 26.0) * 0.5 * k.a * (1.0 - k.a) * smoothstep(-0.05, 0.05, g.sun_dir.y);
  return c + lightning(d);
}
