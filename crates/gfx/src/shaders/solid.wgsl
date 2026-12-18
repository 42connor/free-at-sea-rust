// Everything solid: models, what grows, the ground, glass and ghosts. After common.wgsl, atmos::AIR and a line of consts
// (MAX_LIGHTS, PIECE) and `fn taps` (the shadow filter this quality has: one of taps1, taps4, taps9 below).
// One fragment entry draws all of it but ghosts, whatever the pipeline culls or blends: a shader is compiled once.
// The sun's own view of it (the shadow maps) is at the end.
struct Root { rows: array<vec4f, 3>, extra: vec4f };   // extra: near ratio, fov ratio, 1 = the hand (eye space), unused
@group(1) @binding(0) var<uniform> root: Root;
// The small models' corners again (scene.rs, Folds), for drawing many models in one call.
@group(1) @binding(1) var fold_points: texture_2d<u32>;
@group(1) @binding(2) var fold_looks: texture_2d<u32>;
@group(1) @binding(3) var fold_ends: texture_2d<u32>;

struct Vert {
  @location(0) pos: vec3f, @location(1) normal: vec4f, @location(2) color: vec4f, @location(3) kind: vec4u,
  @location(4) r0: vec4f, @location(5) r1: vec4f, @location(6) r2: vec4f,
  @location(7) tint: vec4f, @location(8) anim: vec4u, @location(9) phase: f32,
  @location(10) more: u32,   // low half: half its length, a half float; high half: which piece of a fold
};
struct Copy {
  @location(4) r0: vec4f, @location(5) r1: vec4f, @location(6) r2: vec4f,
  @location(7) tint: vec4f, @location(8) anim: vec4u, @location(9) phase: f32, @location(10) more: u32,
};
fn fold_at(i: u32) -> vec2i { return vec2i(i32(i & 2047u), i32(i >> 11u)); }
/// Corner `k` of the piece a copy names, as the vertex buffers would have given it.
fn unfold(c: Copy, k: u32) -> Vert {
  let at = fold_at(textureLoad(fold_ends, fold_at((c.more >> 16u) * PIECE + k), 0).x);
  let p = textureLoad(fold_points, at, 0); let l = textureLoad(fold_looks, at, 0).xy;
  return Vert(bitcast<vec3f>(p.xyz), unpack4x8snorm(p.w), unpack4x8unorm(l.x), (vec4u(l.y) >> vec4u(0u, 8u, 16u, 24u)) & vec4u(255u),
    c.r0, c.r1, c.r2, c.tint, c.anim, c.phase, c.more);
}
struct Placed { rel: vec3f, normal: vec3f, dist: f32, scale: f32, flip: f32 };   // flip: -1 when mirrored

fn turn2(p: vec2f, a: f32) -> vec2f { let s = sin(a); let c = cos(a); return vec2f(c * p.x - s * p.y, s * p.x + c * p.y); }

fn place(v: Vert) -> Placed {
  var p = v.pos; var n = v.normal.xyz;
  let kind = v.anim.x;
  if (kind != 0u) {
    let amp = f32(v.anim.y) / 255.0; let ph = v.phase; let h = max(unpack2x16float(v.more).x, 0.001);
    if (kind == 1u || kind == 2u) {          // swim, fluke: a wave running from the nose to the tail
      let u = clamp(0.5 - 0.5 * p.x / h, 0.0, 1.0);
      let k = select(2.6, 4.6, kind == 1u);
      let a = amp * h * (0.05 + 0.34 * u * u);
      let off = a * sin(ph - k * u);
      let lean = (a * cos(ph - k * u) * k - amp * h * 0.68 * u * sin(ph - k * u)) * 0.5 / h; // d(off)/dx
      if (kind == 1u) { p.z += off; n = vec3f(n.x - lean * n.z, n.y, n.z); }
      else { p.y += off; n = vec3f(n.x - lean * n.y, n.y, n.z); }
    } else if (kind == 3u) {                 // flap: the tips lag behind the shoulders
      let s = clamp(abs(p.z) / h, 0.0, 1.0);
      let a = amp * 1.1 * s * sin(ph - 1.1 * s) * sign(p.z);
      let r = turn2(p.zy, a); p = vec3f(p.x, r.y, r.x);
      let m = turn2(n.zy, a); n = vec3f(n.x, m.y, m.x);
    } else if (kind == 4u) {                 // pulse: the skirt closes as the bell lengthens
      let low = clamp(0.5 - 0.5 * p.y / h, 0.0, 1.0);
      let s = sin(ph - low * 1.2) * amp;
      let w = 1.0 - s * 0.35 * (0.3 + low);
      p = vec3f(p.x * w, p.y * (1.0 + s * 0.16), p.z * w);
    } else {                                 // spins: amp is sixteenths of a turn a second
      let a = ph + fract(g.time.x * amp * 16.0) * 6.2831853;
      if (kind == 5u) { let q = turn2(p.yz, a); p = vec3f(p.x, q); let m = turn2(n.yz, a); n = vec3f(n.x, m); }
      else { let q = turn2(p.zx, a); p = vec3f(q.y, p.y, q.x); let m = turn2(n.zx, a); n = vec3f(m.y, n.y, m.x); }
    }
  }
  let a = v.r0.xyz; let b = v.r1.xyz; let c = v.r2.xyz;
  let bc = cross(b, c);
  let flip = select(-1.0, 1.0, dot(a, bc) >= 0.0);
  n = vec3f(dot(bc, n), dot(cross(c, a), n), dot(cross(a, b), n)) * flip;
  let m = vec3f(dot(a, p), dot(b, p), dot(c, p));
  let o4 = vec4f(v.r0.w, v.r1.w, v.r2.w, 1.0);
  let ra = root.rows[0]; let rb = root.rows[1]; let rc = root.rows[2];
  // The eye is taken from the copy's place before its corners are added: nothing shakes far from the origin.
  let o = vec3f(dot(ra, o4), dot(rb, o4), dot(rc, o4));
  let gap = o - g.eye.xyz * (1.0 - root.extra.z);
  var out: Placed;
  var w = vec3f(dot(ra.xyz, m), dot(rb.xyz, m), dot(rc.xyz, m));
  let scale = sqrt(max(max(a.x * a.x + b.x * b.x + c.x * c.x, a.y * a.y + b.y * b.y + c.y * c.y), a.z * a.z + b.z * b.z + c.z * c.z));
  n = normalize(vec3f(dot(ra.xyz, n), dot(rb.xyz, n), dot(rc.xyz, n)) + vec3f(0.0, 1e-9, 0.0));
  if (v.kind.y != 0u) {
    let sway = f32(v.kind.y) / 255.0 * min(scale, 2.5);
    let t = g.time.x; let gale = length(g.wind.xy); let q = w + o;
    if (v.kind.x == 6u) {
      let dir = g.wind.xy / max(gale, 0.01);
      let along = dot(dir, o.xz);
      let gust = 0.55 + 0.3 * sin(t * 1.1 - along * 0.09) + 0.15 * sin(t * 2.3 - along * 0.23 + o.x);
      let push = sway * (0.05 + 0.022 * gale) * gust;
      let shake = sway * (0.012 + 0.003 * gale) * vec3f(sin(t * 5.1 + q.x * 2.7 + q.y), sin(t * 4.3 + q.z * 3.1), sin(t * 5.9 + q.z * 2.3 + q.x));
      w += vec3f(dir.x * push, -push * push * 0.5, dir.y * push) + shake;
    } else if (v.kind.x == 7u) {
      w += n * sway * (0.03 + 0.008 * gale) * (sin(t * (2.2 + gale * 0.28) - dot(w, vec3f(2.1, 1.3, 2.7))) + 0.4 * sin(t * (4.1 + gale * 0.5) + dot(w, vec3f(5.3, 3.1, 4.7))));
    } else if (v.kind.x == 8u) {
      let deep = sway * 0.22;
      w += vec3f(sin(t * 0.8 + o.x * 0.35 - v.pos.y * 0.7), 0.0, cos(t * 0.63 + o.z * 0.31 - v.pos.y * 0.6)) * deep;
    }
  }
  out.rel = gap + w; out.normal = n; out.scale = scale; out.flip = flip;
  out.dist = length(gap) * g.time.w / max(scale, 1e-4);
  return out;
}
// The distances between which this mesh of a model is drawn, kept in its corners' two spare bytes (0: no bound).
fn bound(code: u32) -> f32 { return select(0.25 * exp2(f32(code) / 16.0), 0.0, code == 0u); }
const NOWHERE = vec4f(0.0, 0.0, 2.0, 1.0);   // behind every clip plane that matters: z > w

struct Vary {
  @invariant @builtin(position) clip: vec4f,
  // Centroid: the middle of a pixel may lie off the triangle, and what is guessed there goes wrong (even below nought).
  @location(0) @interpolate(perspective, centroid) world: vec4f,        // w: how high the sea stands here
  @location(1) @interpolate(perspective, centroid) normal: vec3f,
  @location(2) @interpolate(perspective, centroid) color: vec4f,        // linear; a: baked openness
  @location(3) @interpolate(flat) what: vec4f, // Mat, flags + 256 * glow, alpha, -1 when mirrored
  @location(4) @interpolate(flat) cut: vec2f,
};
fn decode(c: vec3f) -> vec3f { return c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878); }

@vertex fn vs(v: Vert) -> Vary { return show(v); }
@vertex fn vs_fold(c: Copy, @builtin(vertex_index) k: u32) -> Vary { return show(unfold(c, k)); }
fn show(v: Vert) -> Vary {
  let p = place(v);
  var o: Vary;
  let hand = root.extra.z > 0.5;
  var cut = vec2f(1.0, 0.0);
  if (!hand) {
    let near = bound(v.kind.z); let far = bound(v.kind.w);
    if (far > 0.0) { cut.x = (far - p.dist) / (far * 0.1); }
    if (near > 0.0) { cut.y = (near - p.dist) / (near * 0.1); }
  }
  let c = g.view_proj * vec4f(p.rel, 0.0);
  o.clip = vec4f(c.xy * root.extra.y, g.wind.w * root.extra.x, c.w);
  if (cut.x <= 0.0 || cut.y >= 1.0) { o.clip = NOWHERE; }
  let world = p.rel + g.eye.xyz;
  var line = -1000.0;
  if (world.y < 8.0) { line = swell_height(world.xz); }
  o.world = vec4f(world, line);
  o.normal = p.normal;
  o.color = vec4f(decode(v.color.rgb) * v.tint.rgb, v.color.a);
  o.what = vec4f(f32(v.kind.x), f32(v.anim.z) + 256.0 * f32(v.anim.w), v.tint.a, p.flip);
  o.cut = cut;
  return o;
}

// ---- The light ----
// How far off a copy's own skin shade is looked up, more where two levels of it stand in one another's shadow.
var<private> loose: f32 = 0.0;
fn taps1(uv: vec2f, i: i32, z: f32) -> f32 { return textureSampleCompareLevel(shadow_map, shadow_cmp, uv, i, z); }
fn taps4(uv: vec2f, i: i32, z: f32) -> f32 {
  let e = g.shadow_far.w;
  return (taps1(uv + vec2f(-0.9, -0.4) * e, i, z) + taps1(uv + vec2f(0.4, -0.9) * e, i, z) + taps1(uv + vec2f(0.9, 0.4) * e, i, z) + taps1(uv + vec2f(-0.4, 0.9) * e, i, z)) * 0.25;
}
// A 5 by 5 tent in nine bilinear taps (Castano): an edge that moves a texel changes no pixel by more than a fifth.
fn taps9(uv: vec2f, i: i32, z: f32) -> f32 {
  let e = g.shadow_far.w;
  let q = uv / e + 0.5; let b = floor(q); let f = q - b; let base = (b - 0.5) * e;
  let wu = vec3f(4.0 - 3.0 * f.x, 7.0, 1.0 + 3.0 * f.x); let wv = vec3f(4.0 - 3.0 * f.y, 7.0, 1.0 + 3.0 * f.y);
  let u = base.x + vec3f((3.0 - 2.0 * f.x) / wu.x - 2.0, (3.0 + f.x) / wu.y, f.x / wu.z + 2.0) * e;
  let v = base.y + vec3f((3.0 - 2.0 * f.y) / wv.x - 2.0, (3.0 + f.y) / wv.y, f.y / wv.z + 2.0) * e;
  let r0 = vec3f(taps1(vec2f(u.x, v.x), i, z), taps1(vec2f(u.y, v.x), i, z), taps1(vec2f(u.z, v.x), i, z));
  let r1 = vec3f(taps1(vec2f(u.x, v.y), i, z), taps1(vec2f(u.y, v.y), i, z), taps1(vec2f(u.z, v.y), i, z));
  let r2 = vec3f(taps1(vec2f(u.x, v.z), i, z), taps1(vec2f(u.y, v.z), i, z), taps1(vec2f(u.z, v.z), i, z));
  return (dot(r0, wu) * wv.x + dot(r1, wu) * wv.y + dot(r2, wu) * wv.z) / 144.0;
}
/// Where `p` falls in map `i` (u, v, depth), held off its own face by a texel and a half of that map.
fn in_map(i: i32, p: vec3f, n: vec3f) -> vec3f {
  let m = g.shadow[i];
  let texel = g.shadow_far.w / max(length(vec3f(m[0].x, m[1].x, m[2].x)), 1e-6);
  return (m * vec4f(p + n * (texel * 1.6 + loose * 0.3) + g.sun_dir.xyz * loose, 1.0)).xyz;
}
/// How far inside a map's edge that is, as a share of its width; nought or less outside it.
fn inside(s: vec3f) -> f32 { return select(-1.0, min(min(s.x, 1.0 - s.x), min(s.y, 1.0 - s.y)) - 0.004, s.z < 1.0); }
/// 1 in the sun, 0 in shade: from the finest map that holds `p`, filtered; toward that map's edge the next is let in
/// (one tap of it, which is as soft as many of the finer), so that no seam shows where one map ends.
fn lit(p: vec3f, n: vec3f, open: f32) -> f32 {
  let beyond = smoothstep(0.15, 0.6, open);       // past the maps, what is baked as closed in stays dark
  if (g.shadow_far.x <= 0.0) { return beyond; }
  let s0 = in_map(0, p, n); let s1 = in_map(1, p, n); let s2 = in_map(2, p, n);
  let e0 = inside(s0); let e1 = inside(s1); let e2 = inside(s2);
  var i = 0; var s = s0; var e = e0; var t = s1; var f = e1;
  if (e0 <= 0.0) {
    if (e1 > 0.0) { i = 1; s = s1; e = e1; t = s2; f = e2; } else { i = 2; s = s2; e = e2; f = -1.0; }
  }
  if (e <= 0.0) { return beyond; }
  var got = taps(s.xy, i, s.z);
  let w = e / 0.06;
  if (w < 1.0) {
    var next = beyond;
    if (f > 0.0) { next = mix(beyond, taps1(t.xy, i + 1, t.z), min(f / 0.06, 1.0)); }
    got = mix(next, got, w);
  }
  return got;
}
fn ign(p: vec2f) -> f32 { return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715)))); }

struct Lit { color: vec3f, alpha: f32 };
fn light(i: Vary, front: bool) -> Lit {
  let mat = i32(i.what.x + 0.5); let flags = u32(i.what.y + 0.5);
  let hand = root.extra.z > 0.5;
  let p = i.world.xyz;
  let away = g.eye.xyz - p; let far = length(away); let v = away / max(far, 1e-4);
  var n = normalize(i.normal);
  if (front != (i.what.w > 0.0)) { n = -n; }
  let thin = mat >= 6;
  let open = i.color.a;
  var albedo = i.color.rgb;
  let night = g.sun_dir.w;
  // Wet: the sea's own reach, and rain on what faces up.
  let over = p.y - i.world.w;
  let splash = 0.35 + 0.15 * g.sea.x;
  var wet = 1.0 - smoothstep(-0.05, splash, over);
  let under = over < 0.0 && !(g.hole_n.x > 0.5 && (air_in_dry(p + n * 0.7) || air_in_dry(p + vec3f(0.0, 0.7, 0.0))));   // (SEA) a hole dug dry has no sea in it
  wet = max(wet, g.sea.z * (1.0 - g.sea.w) * clamp(n.y * 0.7 + 0.45, 0.0, 1.0) * 0.8 * open);
  if (hand || mat == 4 || mat == 5) { wet = 0.0; }
  albedo *= mix(vec3f(1.0), vec3f(0.5, 0.54, 0.58), wet * select(1.0, 0.45, thin || mat == 2));
  if (g.sea.w > 0.0 && !under) { albedo = mix(albedo, vec3f(0.82, 0.86, 0.92), g.sea.w * smoothstep(0.35, 0.85, n.y) * open * 0.75); }

  // What reaches down through the water.
  var sun = g.sun.rgb; var down = vec3f(1.0);
  if (under) {
    let thick = -over * (0.5 + 0.5 * g.deep.w);
    down = exp(-thick * vec3f(0.095, 0.030, 0.020));
    sun *= down;
  }
  let l = g.sun_dir.xyz; let nl = dot(n, l);
  var shade = 1.0;
  if (hand) { shade = 0.8; } else if (nl > -0.35 || thin) { shade = lit(p, select(n, n * sign(nl + 1e-4), thin), open); }
  if (under && !hand) { sun *= 1.0 + caustics(p) * clamp(nl + 0.3, 0.0, 1.0); }
  var gloss = 0.0; var shine = 24.0;
  if (mat == 1) { gloss = 0.35; shine = 90.0; } else if (mat == 2) { gloss = 0.8; shine = 60.0; } else if (mat == 0) { gloss = 0.035; shine = 14.0; }
  gloss = max(gloss, wet * 0.38 * select(1.0, 0.0, under)); shine = mix(shine, 110.0, wet);

  // The sun: hard on what is solid, wrapped and shining through what is thin.
  var direct = max(nl, 0.0);
  var through = 0.0;
  if (thin) {
    direct = max((nl + 0.35) / 1.35, 0.0);
    through = pow(max(dot(-v, l), 0.0), 3.0) * 0.8 + max(-nl, 0.0) * 0.45;
  }
  let body = albedo * (1.0 - select(0.0, 0.7, mat == 2));
  var c = body * sun * direct * shade;
  if (through > 0.0) { c += albedo * vec3f(1.05, 1.1, 0.55) * sun * through * shade * 0.55; }

  // The sky's dome above, what the sun throws back up below.
  let up = n.y * 0.5 + 0.5;
  let sky = mix(g.horizon.rgb, g.zenith.rgb, clamp(n.y, 0.0, 1.0) * 0.65) * 1.0 + g.horizon.rgb * 0.14;
  let ground = (g.sun.rgb * max(l.y, 0.0) * 0.17 + g.horizon.rgb * 0.30) * vec3f(0.95, 0.87, 0.74);
  var dome = mix(ground, sky, smoothstep(0.0, 1.0, up)) + vec3f(0.015, 0.021, 0.034);
  if (under) { dome = dome * down * vec3f(0.75, 1.0, 1.1) + g.deep.rgb * 0.5; }
  dome += vec3f(0.75, 0.8, 1.0) * g.horizon.w * (0.3 + 0.7 * up);
  c += body * dome * open * mix(1.0, open, 0.35);

  // Glints.
  let hv = normalize(l + v);
  let facing = clamp(dot(n, v), 0.0, 1.0);
  let edge = pow(1.0 - facing, 5.0);
  let spec = pow(max(dot(n, hv), 0.0), shine) * (shine + 8.0) * 0.04;
  let tone = select(vec3f(1.0), albedo * 1.4 + 0.05, mat == 2);
  c += tone * sun * min(spec * gloss * direct * shade * (1.0 - 0.85 * g.sun.w) * select(1.0, 0.4, thin), 6.0);
  // The sky as a face mirrors it, looked up once: what is wet or sheened mirrors what is above it either way up, metal
  // and glass the horizon when they look down.
  var mirror = vec3f(0.0);
  if (gloss > 0.1 || mat == 3) {
    let r = reflect(-v, n);
    mirror = sky_color(normalize(vec3f(r.x, select(abs(r.y) + 0.02, max(r.y, 0.03), mat == 2 || mat == 3), r.z)));
  }
  if (gloss > 0.1) { c += (tone * gloss * (0.12 + 0.88 * edge) + albedo * select(0.0, 0.55, mat == 2)) * mirror * down * open; }
  // A thin bright rim toward the sky: what gives the low shapes their edge.
  let rim = pow(1.0 - facing, 3.0) * clamp(up, 0.15, 1.0) * open;
  c += (g.horizon.rgb * 0.16 + sun * 0.05 * shade * clamp(dot(-v, l) * 0.5 + 0.5, 0.0, 1.0)) * rim * (albedo * 0.7 + 0.3) * down;

  // Lamps and fires.
  let many = min(i32(g.counts.x), MAX_LIGHTS);
  for (var k = 0; k < many; k++) {
    let a = g.lights[k * 2]; let to = a.xyz - p; let d2 = dot(to, to); let reach = a.w;
    if (d2 < reach * reach) {
      let d = sqrt(d2); let ld = to / max(d, 1e-3);
      let x = d2 / (reach * reach); let fall = (1.0 - x) * (1.0 - x) / (1.0 + d2 * 12.0 / (reach * reach));
      var f = dot(n, ld);
      f = select(max(f * 0.85 + 0.15, 0.0), abs(f) * 0.7 + 0.3, thin);
      let h2 = pow(max(dot(n, normalize(ld + v)), 0.0), shine) * gloss * 2.0;
      c += (albedo * f + tone * h2 * max(f, 0.0)) * g.lights[k * 2 + 1].rgb * fall * (0.4 + 0.6 * open);
    }
  }
  // Their own light.
  if (mat == 4) { let on = clamp(night * 1.5 + g.sun.w * 0.25 - 0.1, 0.0, 1.0); c = mix(c, albedo * 2.6, on); }
  if (mat == 5) { c = albedo * (2.2 + 0.25 * sin(g.time.x * 7.0 + p.x * 3.0)); }
  if ((flags & 4u) != 0u) { c += (albedo * 0.35 + vec3f(1.0, 0.82, 0.5) * (0.06 + 0.5 * rim)) * (0.75 + 0.25 * sin(g.time.x * 4.0)) * (0.35 + 0.65 * max(g.sun.r, 0.4)); }
  // Its own glow, as its copy asks (Instance::glow): its colour again, up to six times, for the bloom to take up.
  c += i.color.rgb * (f32((flags >> 8u) & 255u) * (6.0 / 255.0));
  var o: Lit; o.alpha = i.what.z;
  var k = 1.0;
  if (mat == 3) {                      // glass: a tint, the sky in it and the sun's spark
    let f = 0.05 + 0.75 * edge;
    k = clamp(0.08 + 0.18 * i.what.z + f, 0.0, 0.95);
    c = (albedo * (dome * 0.5 + g.sun.rgb * max(abs(nl), 0.2) * shade * 0.18) * (1.0 - f) * 0.6 + mirror * f + sun * min(spec * 0.9 * shade, 5.0)) / k;
    o.alpha = k;
  }
  if (!hand) { c = haze(c, p); }
  o.color = c * k;
  return o;
}
fn clean(c: vec3f) -> vec3f { return clamp(c, vec3f(0.0), vec3f(60.0)); }

// Where a copy is coming, going or thinned it has holes in a fine pattern, the two levels of a model filling each
// other's; a whole copy has none. Glass (its own triangles, drawn blended) fades instead.
@fragment fn solid(i: Vary, @builtin(front_facing) front: bool) -> @location(0) vec4f {
  let glass = i.what.x > 2.5 && i.what.x < 3.5;
  if (!glass) {
    let d = ign(i.clip.xy);
    if (d >= i.cut.x || d < i.cut.y || d * 0.98 + 0.01 > i.what.z) { discard; }
    loose = 0.35 * max(i.cut.y, 0.0) * clamp(g.time.w * distance(i.world.xyz, g.eye.xyz) * 0.03, 0.0, 1.5);
  }
  let o = light(i, front);
  if (glass) { return vec4f(clean(o.color), o.alpha) * clamp(min(i.cut.x, 1.0 - i.cut.y), 0.0, 1.0); }
  return vec4f(clean(o.color), 1.0);
}
@fragment fn ghost(i: Vary, @builtin(front_facing) front: bool) -> @location(0) vec4f {
  let n = normalize(i.normal); let v = normalize(g.eye.xyz - i.world.xyz);
  let edge = pow(1.0 - abs(dot(n, v)), 2.0);
  let flags = u32(i.what.y + 0.5);
  let hue = select(vec3f(0.16, 0.55, 1.0), vec3f(1.0, 0.14, 0.08), (flags & 2u) != 0u);
  let bright = 0.35 + 0.9 * max(max(g.horizon.r, g.horizon.g), g.horizon.b);
  let lines = 0.92 + 0.08 * sin(i.world.y * 40.0 - g.time.x * 3.0);
  let body = mix(dot(i.color.rgb, vec3f(0.3, 0.6, 0.1)) * vec3f(1.0), hue, 0.8) * (0.55 + 0.45 * n.y) + hue * 0.25;
  let a = clamp((0.42 + 0.4 * edge) * i.what.z, 0.0, 1.0);
  return vec4f(clean((body + hue * edge * 1.2) * bright * lines * a), a);
}

// ---- The sun's view: the shadow maps. Group 0 is then the globals and this alone (targets.rs, `cast`). ----
struct Cast { light: mat4x4f, spare: vec4f };
@group(0) @binding(6) var<uniform> caster: Cast;
struct ShadowVary { @builtin(position) clip: vec4f, @location(0) @interpolate(flat) alpha: f32 };
@vertex fn shadow_vs(v: Vert) -> ShadowVary { return cast_one(v); }
@vertex fn shadow_fold(c: Copy, @builtin(vertex_index) k: u32) -> ShadowVary { return cast_one(unfold(c, k)); }
fn cast_one(v: Vert) -> ShadowVary {
  let p = place(v);
  let near = bound(v.kind.z); let far = bound(v.kind.w);
  var o: ShadowVary;
  o.clip = caster.light * vec4f(p.rel + g.eye.xyz, 1.0);
  o.alpha = v.tint.a;
  // 128: its level was chosen as it was sent.
  if ((v.anim.z & 11u) != 0u || ((v.anim.z & 128u) == 0u && ((far > 0.0 && p.dist >= far * 0.95) || p.dist < near * 0.95))) { o.clip = NOWHERE; }
  return o;
}
@fragment fn shadow_fs(i: ShadowVary) { if (ign(i.clip.xy) * 0.98 + 0.01 > i.alpha) { discard; } }
