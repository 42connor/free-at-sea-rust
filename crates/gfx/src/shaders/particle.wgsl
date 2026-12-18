// Soft points turned to the eye: spray, smoke, bubbles, sparks, motes, splashes and leaves; and rain, snow and marine snow.
@group(2) @binding(0) var scene_tex: texture_2d<f32>;
@group(2) @binding(1) var scene_depth: texture_2d<f32>;

struct Dot {
  @builtin(position) clip: vec4f,
  @location(0) uv: vec2f,
  @location(1) tint: vec4f,
  @location(2) @interpolate(flat) kind: vec3f,   // which, and where in the noise it is cut from
  @location(3) soft: vec3f,                      // view depth, size, height over the water
};
fn corner(i: u32) -> vec2f { return vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0; }
fn lamps(p: vec3f) -> vec3f {
  var c = vec3f(0.0);
  for (var i = 0; i < i32(g.counts.x); i++) {
    let at = g.lights[i * 2];
    let d = distance(at.xyz, p);
    if (d < at.w) { let f = 1.0 - d / at.w; c += g.lights[i * 2 + 1].rgb * f * f; }
  }
  return c;
}

@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) at: vec4f, @location(1) color: vec4f, @location(2) way: vec4f) -> Dot {
  let kind = i32(way.w);
  let u = corner(i);
  let seen = normalize(at.xyz - g.eye.xyz + vec3f(1e-5, 0.0, 0.0));
  var side = normalize(cross(seen, vec3f(0.0, 1.0, 0.0)) + vec3f(1e-6, 0.0, 0.0));
  var up = cross(side, seen);
  var size = vec2f(at.w);
  let across = way.xyz - seen * dot(way.xyz, seen);
  let speed = length(across);
  if (speed > 0.05 && (kind == 0 || kind == 3 || kind == 5)) {
    // Drawn out along its way.
    up = across / speed;
    side = cross(seen, up);
    size.y *= 1.0 + min(speed * select(0.06, 0.35, kind == 3), select(1.2, 5.0, kind == 3));
  }
  let p = at.xyz + (side * u.x * size.x + up * u.y * size.y);
  var o: Dot;
  o.clip = g.view_proj * vec4f(p, 1.0);
  o.uv = u;
  // By its heading, which a thing thrown keeps: so its look does not jump as others come and go.
  o.kind = vec3f(f32(kind), normalize(way.xz + vec2f(1e-4, 0.0)) * 0.8 + color.xy * 3.0);
  let day = g.sun.rgb * smoothstep(-0.03, 0.05, g.sun_dir.y) * (1.0 - 0.8 * g.sun.w);
  let amb = (g.zenith.rgb + g.horizon.rgb) * 0.5;
  let mu = max(dot(seen, g.sun_dir.xyz), 0.0);
  let through = mu * mu * mu * mu;
  var c = color.rgb;
  if (kind == 3) { c = c * 5.0; }
  else if (kind == 4) { c = c * mix(amb + day * 0.4, vec3f(1.6), g.sun_dir.w); }
  else { c = c * (amb * 0.95 + day * (0.36 + select(0.9, 0.35, kind == 1) * through) + lamps(at.xyz)); }
  let lit = haze(c, at.xyz);
  o.tint = vec4f(lit, color.a);
  o.soft = vec3f(o.clip.w, at.w, at.y - air_swell(at.xz) + u.y * size.y * up.y);
  return o;
}

@fragment fn fs(v: Dot) -> @location(0) vec4f {
  let kind = i32(v.kind.x + 0.5);
  let r = length(v.uv);
  let n = textureSample(noise_tex, linear_rep, v.uv * 0.14 + v.kind.yz).rg;
  if (r > 1.0) { discard; }
  var a = 1.0;
  var c = v.tint.rgb;
  var add = 0.0;
  switch kind {
    case 0: { a = smoothstep(1.0, 0.1, r + (n.x - 0.5) * 1.2) * 0.8; a *= a; }
    case 1: {
      a = smoothstep(1.0, 0.15, r + (n.x - 0.5) * 1.3);
      let up = clamp(dot(vec3f(v.uv, 0.5 * (1.0 - r)), vec3f(0.25, 0.8, 0.3)), -0.6, 0.8);
      c *= 1.0 + 0.45 * up + (n.x - 0.5) * 0.6;
    }
    case 2: {
      let rim = smoothstep(0.55, 0.92, r) * smoothstep(1.0, 0.93, r);
      let spot = smoothstep(0.28, 0.05, length(v.uv - vec2f(-0.32, 0.42)));
      a = rim * 0.75 + spot + 0.10;
      c = c * (1.0 + 2.2 * spot + 0.6 * max(v.uv.y, 0.0));
    }
    case 3: { a = exp(-r * r * 5.0) * (1.0 - r); add = 1.0; }
    case 4: { a = exp(-r * r * 4.5) * (1.0 - r); add = 0.7 * g.sun_dir.w; }
    case 5: {
      // Torn water: drops round a soft heart.
      let d = smoothstep(0.50, 0.75, n.y) * smoothstep(1.0, 0.5, r);
      a = max(smoothstep(0.75, 0.0, r + (n.x - 0.5)) * 0.65, d);
    }
    default: {
      let q = vec2f(v.uv.x * 2.1 / max(1.0 - v.uv.y * v.uv.y, 0.05), v.uv.y);
      a = smoothstep(1.0, 0.85, abs(q.x));
      c *= 0.8 + 0.4 * smoothstep(0.0, 0.1, abs(v.uv.x));
    }
  }
  // Soft where it meets what is solid, and where it meets the sea.
  if (kind != 6) {
    let z = air_near() / max(textureLoad(scene_depth, vec2i(v.clip.xy), 0).r, 1e-7);
    a *= clamp((z - v.soft.x) / max(v.soft.y * 0.8, 0.02), 0.0, 1.0);
    if (kind != 2 && kind != 4 && g.eye.w < 0.5) { a *= smoothstep(-0.15, 0.5, v.soft.z / max(v.soft.y, 0.02)); }
  }
  a *= v.tint.a * smoothstep(air_near() * 1.5, air_near() * 1.5 + 0.5, v.soft.x);
  return vec4f(c * a, a * (1.0 - add));
}

// ---- What falls everywhere: no copy has any data of its own, only its number.
struct Drop { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) tint: vec4f, @location(2) @interpolate(flat) kind: f32 };
@vertex fn fall_vs(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> Drop {
  let f = f32(n);
  let h = vec3f(hash21(vec2f(f, 1.7)), hash21(vec2f(f, 37.1)), hash21(vec2f(f, 91.3)));
  let under = g.eye.w > 0.5;
  let snow = !under && hash21(vec2f(f, 7.9)) < x.snow.w;
  var o: Drop;
  o.clip = vec4f(0.0, 0.0, -1.0, 1.0);
  let t = g.time.x;
  // Near ones and far ones: each lives in a box that goes with the eye, and comes back in at the other side.
  let ring = f32(n % 3u);
  var box = select(vec3f(14.0, 12.0, 14.0), vec3f(40.0, 26.0, 40.0), ring == 1.0);
  if (ring == 2.0) { box = vec3f(24.0, 18.0, 24.0); }
  var off = x.rain.xyz;
  if (snow) { off = x.snow.xyz; box = box * vec3f(0.8, 0.7, 0.8); }
  if (under) { off = vec3f(t * 0.05, -t * 0.035, t * 0.03); box = select(vec3f(22.0, 14.0, 22.0), vec3f(9.0, 7.0, 9.0), ring == 0.0); }
  var rel = (fract(h + (off - g.eye.xyz) / box) - 0.5) * box;
  var p = g.eye.xyz + rel;
  if (snow || under) {
    let sway = select(0.35, 0.18, under);
    p += vec3f(sin(t * 0.9 + h.x * 40.0), 0.5 * sin(t * 0.7 + h.y * 50.0), cos(t * 0.8 + h.z * 45.0)) * sway;
    rel = p - g.eye.xyz;
  }
  let dist = length(rel);
  let seen = rel / max(dist, 0.01);
  let level = air_swell(p.xz);
  if (under == (p.y > level) || dist < 0.35) { return o; }
  if (g.counts.w > 0.5 && air_in_dry(p)) { return o; }
  let u = corner(i);
  let px = 2.0 * g.screen.w / max(length(vec3f(g.view_proj[0][1], g.view_proj[1][1], g.view_proj[2][1])), 0.1) * dist;
  let edge = 1.0 - smoothstep(0.36, 0.5, max(max(abs(rel.x) / box.x, abs(rel.z) / box.z), abs(rel.y) / box.y));
  let amb = sky_color(vec3f(seen.x, max(seen.y, 0.15), seen.z));
  let sun = g.sun.rgb * smoothstep(-0.03, 0.05, g.sun_dir.y) * (1.0 - 0.8 * g.sun.w);
  if (under) {
    let size = 0.0035 + 0.007 * h.y * h.y;
    let wide = max(size, px * 0.75);
    let side = normalize(cross(seen, vec3f(0.0, 1.0, 0.0)) + vec3f(1e-5, 0.0, 0.0));
    p += (side * u.x + cross(side, seen) * u.y) * wide;
    let c = g.deep.rgb * 14.0 * exp(-AIR_DOWN * max(-p.y, 0.0)) + vec3f(0.0, 0.25, 0.30) * g.sea.y * g.sun_dir.w;
    o.tint = vec4f(air_diver(c, seen, dist), 0.65 * edge * (size * size) / (wide * wide));
    o.kind = 1.0;
  } else if (snow) {
    let size = 0.010 + 0.016 * h.y;
    let wide = max(size, px * 0.8);
    let side = normalize(cross(seen, vec3f(0.0, 1.0, 0.0)) + vec3f(1e-5, 0.0, 0.0));
    p += (side * u.x + cross(side, seen) * u.y) * wide;
    o.tint = vec4f(amb * 1.25 + sun * 0.35 + lamps(p) * 0.6, 0.9 * edge * (size * size) / (wide * wide));
    o.kind = 1.0;
  } else {
    let fallen = normalize(vec3f(g.wind.x * 0.55, -9.0, g.wind.y * 0.55));
    let side = normalize(cross(seen, fallen) + vec3f(1e-5, 0.0, 0.0));
    let size = 0.0016;
    let wide = max(size, px * 0.62);
    p += side * u.x * wide + fallen * u.y * (0.20 + 0.22 * h.y);
    let mu = max(dot(seen, g.sun_dir.xyz), 0.0);
    o.tint = vec4f(amb * 1.35 + 0.015 + sun * (0.15 + 0.9 * mu * mu * mu * mu) + lamps(p) * 0.8 + vec3f(0.6, 0.7, 1.0) * g.horizon.w, 0.42 * edge * clamp(size / wide * 2.4, 0.12, 1.0));
    o.kind = 0.0;
  }
  o.uv = u;
  o.clip = g.view_proj * vec4f(p, 1.0);
  return o;
}
@fragment fn fall_fs(v: Drop) -> @location(0) vec4f {
  var a = v.tint.a;
  if (v.kind > 0.5) { a *= smoothstep(1.0, 0.25, length(v.uv)); }
  else { a *= max(1.0 - v.uv.x * v.uv.x, 0.0) * smoothstep(1.0, 0.2, abs(v.uv.y)); }
  return vec4f(v.tint.rgb * a, a);
}
