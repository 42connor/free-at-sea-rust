// The air and the water between things and the eye. Appended after common.wgsl by every solid shader; needs group 0 only.
// sky_color(dir), haze(color, world_pos) and caustics(world_pos) are for all; what begins with air_ is this file's own.
const AIR_ABSORB = vec3f(0.135, 0.038, 0.021);   // clear sea water takes red within metres, blue hardly at all (per metre)
const AIR_SCATTER = vec3f(0.018, 0.026, 0.030);
const AIR_DOWN = vec3f(0.140, 0.038, 0.027);     // how the day fades going down (per metre)
const CAUSTIC_MEAN = 0.60;   // less than its true mean, some 1.1: clear shallows are to shine
const AIR_IOR = 1.333;

fn air_luma(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn air_day() -> f32 { return 1.0 - smoothstep(0.35, 0.95, g.sun_dir.w); }
/// How much the hour colours the sky: read from the horizon itself, which is warm about sunrise and sunset only.
fn air_twilight() -> f32 {
  return smoothstep(0.06, 0.42, (g.horizon.r - g.horizon.b) / max(g.horizon.r, 0.02)) * (1.0 - smoothstep(0.2, 0.7, g.sun.w));
}

/// The sky without its disc, stars and clouds: what is reflected, what distance fades to, what lights from above.
fn sky_color(dir: vec3f) -> vec3f {
  let y = clamp(dir.y, 0.0, 1.0);
  let over = g.sun.w;
  // Red is let go of soonest going up, blue last, as air does it.
  let t = (1.0 - exp(-y * vec3f(4.4, 3.5, 2.7))) / vec3f(0.988, 0.970, 0.933);
  var c = mix(g.horizon.rgb, g.zenith.rgb, t);
  let flat_d = normalize(dir.xz + vec2f(1e-5, 0.0));
  let flat_s = normalize(g.sun_dir.xz + vec2f(1e-5, 0.0));
  let az = dot(flat_d, flat_s) * 0.5 + 0.5;
  let s = max(dot(dir, g.sun_dir.xyz), 0.0);
  let sy = g.sun_dir.y;
  let low = 1.0 - smoothstep(0.05, 0.5, sy);
  let clear = 1.0 - smoothstep(0.25, 0.85, over);
  // Round the sun the air itself is bright.
  let s4 = s * s * s * s;
  let s16 = s4 * s4 * s4 * s4;
  c += g.sun.rgb * (s4 * (0.018 + 0.06 * low) + s16 * s16 * (0.04 + 0.09 * low)) * clear * mix(1.0, 0.35, g.sun_dir.w);
  let tw = air_twilight();
  if (tw > 0.0) {
    // Gold with the sun a hand up, orange as it touches, red once down; rose above; opposite, the earth's shadow under a pink belt.
    let lowness = 1.0 - smoothstep(0.0, 0.4, sy);
    let toward = az * az;
    let away = (1.0 - az) * (1.0 - az);
    let band = mix(mix(vec3f(1.0, 0.17, 0.05), vec3f(1.0, 0.34, 0.08), smoothstep(-0.05, 0.01, sy)), vec3f(1.0, 0.58, 0.22), smoothstep(0.02, 0.24, sy));
    let hug = exp(-y * mix(4.5, 9.0, lowness));
    let lum = air_luma(g.horizon.rgb);
    var add = band * hug * (0.10 + 1.0 * toward * toward) * (0.35 + 1.0 * lowness);
    let r1 = (y - 0.20) / 0.15;
    add += vec3f(0.95, 0.40, 0.52) * exp(-r1 * r1) * toward * lowness * 0.5;
    let r2 = (y - 0.12) / 0.07;
    add += vec3f(0.85, 0.48, 0.62) * exp(-r2 * r2) * away * lowness * 0.42;
    c = mix(c, c * vec3f(0.62, 0.74, 1.0), (1.0 - smoothstep(0.02, 0.11, y)) * away * smoothstep(0.08, -0.03, sy) * tw);
    c += add * lum * tw;
  }
  // Weather: everything greyer and darker, the lid heaviest overhead, the light left low along the horizon.
  let lid = smoothstep(0.15, 1.0, over);
  if (lid > 0.0) {
    let grey = air_luma(g.horizon.rgb);
    let under = vec3f(0.86, 0.97, 1.05) * grey * mix(0.80, 0.34, smoothstep(0.0, 0.55, y)) * mix(1.0, 0.72, over);
    c = mix(c, under, lid * 0.94);
  }
  return c + vec3f(0.55, 0.68, 1.0) * g.horizon.w * (0.10 + 0.55 * lid) * (0.4 + 0.6 * y);
}

fn air_swell(p: vec2f) -> f32 {
  var h = 0.0;
  for (var i = 0; i < 4; i++) { let t = g.trains[i]; h += t.z * sin(dot(t.xy, p) - t.w * g.time.x); }
  return h;
}
fn air_crest() -> f32 { return abs(g.trains[0].z) + abs(g.trains[1].z) + abs(g.trains[2].z) + abs(g.trains[3].z); }
fn air_near() -> f32 { return g.view_proj[3][2]; }
fn air_ahead() -> vec3f { return vec3f(g.view_proj[0][3], g.view_proj[1][3], g.view_proj[2][3]); }
/// Whether this look starts under the water: asked of the lens, pixel by pixel, when the eye is at the surface.
fn air_lens_under(dir: vec3f) -> bool {
  // In a hole dug dry the eye is in air, however far below the sea's level.
  if (g.hole_n.y > 0.5) { return false; }
  if (abs(g.eye.y) > air_crest() + 0.6) { return g.eye.y < 0.0; }
  let q = g.eye.xyz + dir * (air_near() / max(dot(dir, air_ahead()), 0.05));
  return q.y < air_swell(q.xz);
}
/// Whether there is any dry room or dry hole at all: ask before the two below.
fn air_dry_any() -> bool { return g.counts.w > 0.5 || g.hole_n.x > 0.5; }
fn air_in_dry(p: vec3f) -> bool {
  for (var i = 0; i < i32(g.counts.w); i++) {
    if (all(p >= g.dry[i * 2].xyz) && all(p <= g.dry[i * 2 + 1].xyz)) { return true; }
  }
  for (var i = 0; i < i32(g.hole_n.x); i++) {
    let d = p - g.holes[i].xyz;
    if (dot(d, d) < g.holes[i].w * g.holes[i].w) { return true; }
  }
  return false;
}
/// How far of the way from the eye along `dir` is through dry rooms.
fn air_dry_way(dir: vec3f, dist: f32) -> f32 {
  var dry = 0.0;
  let inv = 1.0 / (dir + vec3f(1e-6));
  for (var i = 0; i < i32(g.counts.w); i++) {
    let a = (g.dry[i * 2].xyz - g.eye.xyz) * inv;
    let b = (g.dry[i * 2 + 1].xyz - g.eye.xyz) * inv;
    let lo = min(a, b);
    let hi = max(a, b);
    let t0 = max(max(lo.x, lo.y), max(lo.z, 0.0));
    let t1 = min(min(hi.x, hi.y), min(hi.z, dist));
    dry += max(t1 - t0, 0.0);
  }
  for (var i = 0; i < i32(g.hole_n.x); i++) {
    let c = g.holes[i].xyz - g.eye.xyz;
    let along = dot(c, dir);
    let half2 = g.holes[i].w * g.holes[i].w - (dot(c, c) - along * along);
    if (half2 > 0.0) { let half = sqrt(half2); dry += max(min(along + half, dist) - max(along - half, 0.0), 0.0); }
  }
  return min(dry, dist);
}

/// What the air does to a colour at `p`.
fn air_haze(c: vec3f, p: vec3f) -> vec3f { return air_haze_kept(c, p, 1.0); }
/// The same, keeping only `keep` of what the air would let through: the sea's last miles go soft into the sky.
fn air_haze_kept(c: vec3f, p: vec3f, keep: f32) -> vec3f {
  let v = p - g.eye.xyz;
  let dist = length(v);
  let dir = v / max(dist, 1e-4);
  let over = g.sun.w;
  let rain = max(g.sea.z, g.sea.w);
  var thick = mix(0.00017, 0.00034, over) * (1.0 + 1.2 * over * over + 3.2 * rain);
  thick *= exp(-max(0.0, 0.5 * (g.eye.y + p.y)) / 1600.0);
  thick += 0.010 * g.zenith.w * g.zenith.w * exp(-max(min(g.eye.y, p.y), 0.0) * 0.02);
  let t = exp(-dist * thick * vec3f(0.85, 1.0, 1.18)) * keep;
  return c * t + sky_color(vec3f(dir.x, max(dir.y, 0.0), dir.z)) * (1.0 - t);
}

/// Shafts of sun standing in the water about the way to the sun, 0 to some 2, 1 on average.
fn air_shafts(dir: vec3f, sun: vec3f, far: f32) -> f32 {
  let side = normalize(cross(sun, vec3f(0.0, 0.0, 1.0)));
  let up = cross(side, sun);
  let q = vec2f(dot(dir, side), dot(dir, up));
  let r = length(q) + 1e-4;
  let ring = q / r;
  let t = g.time.x;
  let at = vec2f(dot(g.eye.xyz, side), dot(g.eye.xyz, up)) * 0.006;
  let a = textureSampleLevel(noise_tex, linear_rep, ring * 0.33 + at + vec2f(t * 0.006, -t * 0.004), 1.5).r;
  let b = textureSampleLevel(noise_tex, linear_rep, ring * 0.85 - at + vec2f(-t * 0.009, t * 0.007), 1.0).r;
  let ray = smoothstep(0.50, 0.95, a * 0.55 + b * 0.6);
  return mix(1.0, 0.72 + 2.6 * ray, smoothstep(0.03, 0.25, r) * far);
}

struct AirWater { keep: vec3f, add: vec3f };
/// `dist` metres of water looked through along `dir` from `z` metres down: what it keeps of what is behind, and the light it adds.
/// `gain`: 1 seen from above, when looking straight down into bottomless water gives the sea's own colour; more for an eye used to the blue.
fn air_water(z: f32, dir: vec3f, dist: f32, gain: f32) -> AirWater {
  let murk = max(g.deep.w, 0.05);
  let ext = AIR_ABSORB * (0.75 + 0.25 * murk) + AIR_SCATTER * murk;
  let down = AIR_DOWN * (0.7 + 0.3 * murk);
  let k = max(ext - down * dir.y, ext * 0.30);
  var o: AirWater;
  o.keep = exp(-ext * dist);
  let lit = exp(-down * max(z, 0.0));
  o.add = g.deep.rgb * gain * (ext + down) * lit * (1.0 - exp(-k * dist)) / k;
  return o;
}
fn air_sun_in_water() -> vec3f { return normalize(vec3f(g.sun_dir.x / AIR_IOR, sqrt(max(1.0 - (1.0 - g.sun_dir.y * g.sun_dir.y) / (AIR_IOR * AIR_IOR), 0.0)), g.sun_dir.z / AIR_IOR)); }
/// The same for an eye in the water: with the sun's side of it brighter, and shafts.
fn air_diver(c: vec3f, dir: vec3f, dist: f32) -> vec3f {
  let z = max(-g.eye.y, 0.0);
  var w = air_water(z, dir, dist, 3.0);
  let sun = air_sun_in_water();
  let day = air_day() * (1.0 - 0.8 * g.sun.w) * smoothstep(-0.02, 0.2, g.sun_dir.y);
  let mu = max(dot(dir, sun), 0.0);
  let mu4 = mu * mu * mu * mu;
  var glow = 1.0 + day * (0.35 * mu + 1.3 * mu4);
  if (day > 0.01 && z < 60.0) { glow *= mix(1.0, air_shafts(dir, sun, 1.0 - exp(-dist * 0.09)), day * exp(-z * 0.035) * (0.20 + 0.8 * mu)); }
  // Pale and greener just under the top, where the day is still in the water.
  let top = exp(-z * 0.10) * day;
  w.add *= glow * mix(vec3f(1.0), vec3f(1.35, 1.22, 1.02), top);
  return c * w.keep + w.add;
}

/// What lies between `p` and the eye, laid over its lit colour: aerial haze, or (both being in the sea) the water's
/// absorption, scatter and shafts. Looking down from the air the sea's own surface adds its water, so nothing is done
/// here. The light lost on its way down to `p` is for whoever lights `p` (solid.wgsl does).
fn haze(color: vec3f, p: vec3f) -> vec3f {
  let v = p - g.eye.xyz;
  let dist = length(v);
  let dir = v / max(dist, 1e-4);
  let under = air_lens_under(dir);
  let top = air_crest();
  var sunk = p.y < -top;
  // Far off the sea is drawn flatter than it is: a shore's foot in a trough may show, and must have its haze.
  if (!sunk && p.y < top) { sunk = under || (dist < 250.0 && p.y < air_swell(p.xz)); }
  if (!sunk) { return air_haze(color, p); }
  if (!under) { return color; }
  var way = dist;
  if (air_dry_any()) { way -= air_dry_way(dir, dist); }
  if (way < 0.01) { return color; }
  return air_diver(color, dir, way);
}

/// The net of light the surface throws down: a share to add to the sun's light at `p` (about 0.5 on average, -0.6 to 8 in the thinnest lines). 0 above water.
fn caustics(p: vec3f) -> f32 {
  let top = air_crest();
  if (p.y > top) { return 0.0; }
  let z = max(air_swell(p.xz) - p.y, 0.0);
  let day = air_day() * (1.0 - smoothstep(0.1, 0.8, g.sun.w)) * smoothstep(0.02, 0.25, g.sun_dir.y);
  let strong = day * smoothstep(0.05, 0.9, z) * exp(-z * 0.075);
  if (strong < 0.01) { return 0.0; }
  if (air_dry_any() && air_in_dry(p)) { return 0.0; }
  let sun = air_sun_in_water();
  let q = p.xz + sun.xz / sun.y * -p.y;
  let t = g.time.x;
  // As wide as a pixel is down there, lying flat as it does: finer than that only flickers.
  let way = distance(p, g.eye.xyz);
  let lod = max(log2(0.0015 * way * sqrt(way / max(abs(g.eye.y - p.y), 0.6)) * 10.6) + 0.7, 0.3) + z * 0.05;
  let bend = (textureSampleLevel(noise_tex, linear_rep, q * 0.015 + vec2f(t * 0.006, -t * 0.008), 1.0).ra - 0.5) * 0.10;
  let a = textureSampleLevel(noise_tex, linear_rep, q * 0.036 + bend + vec2f(t * 0.0075, t * 0.0045), lod).g;
  let b = textureSampleLevel(noise_tex, linear_rep, vec2f(q.y, -q.x) * 0.047 - bend + vec2f(-t * 0.006, t * 0.0080), lod).g;
  let m = min(a, b);
  let net = pow(m, 3.0) * 3.4 + pow(m, 11.0) * 6.0;
  return (net - CAUSTIC_MEAN) * strong * (1.0 - smoothstep(2.5, 5.0, lod));
}
