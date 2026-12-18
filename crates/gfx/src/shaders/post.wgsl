// What happens to the picture once it is drawn. After common.wgsl. Group 1: the pass's own.
struct Post {
  lens: vec4f,    // tan of half the angle across and up, near, ambient occlusion taps
  over: vec4f,    // scope, hurt, dark, sharpening
  out: vec4f,     // the screen: width, height, 1/width, 1/height
  look: vec4f,    // exposure, 1 = write sRGB by hand, bloom, 1 = smooth edges here (no MSAA)
};
@group(1) @binding(0) var<uniform> post: Post;
@group(1) @binding(1) var pic: texture_2d<f32>;
@group(1) @binding(2) var pic2: texture_2d<f32>;
struct Full { @builtin(position) clip: vec4f, @location(0) uv: vec2f };
@vertex fn full(@builtin(vertex_index) i: u32) -> Full {
  let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  var o: Full; o.clip = vec4f(p * 2.0 - 1.0, 0.0, 1.0); o.uv = vec2f(p.x, 1.0 - p.y); return o;
}
fn at(p: vec2i) -> f32 { let s = vec2i(textureDimensions(pic)); return textureLoad(pic, clamp(p, vec2i(0), s - 1), 0).r; }
fn away(d: f32) -> f32 { return post.lens.z / max(d, 1e-7); }

// Depth to a texture of one sample. `pic` is the depth, read as plain numbers (WebGL2 reads it no other way).
@fragment fn depth_one(i: Full) -> @builtin(frag_depth) f32 { return at(vec2i(i.clip.xy)); }

// ---- Ambient occlusion, at half size: a spiral of taps about each point, against the plane the point lies on. ----
fn view_at(uv: vec2f, w: f32) -> vec3f { return vec3f((uv.x * 2.0 - 1.0) * post.lens.x * w, (1.0 - uv.y * 2.0) * post.lens.y * w, w); }
@fragment fn occlude(i: Full) -> @location(0) vec4f {
  let s = vec2f(textureDimensions(pic)); let c = vec2i(i.clip.xy) * 2; let uv = (vec2f(c) + 0.5) / s;
  let d = at(c); let w = away(d);
  if (w > 140.0) { return vec4f(1.0); }
  let p = view_at(uv, w);
  let r = at(c + vec2i(1, 0)); let l = at(c - vec2i(1, 0)); let u = at(c - vec2i(0, 1)); let b = at(c + vec2i(0, 1));
  let px = vec2f(1.0) / s;
  var dx = view_at(uv + vec2f(px.x, 0.0), away(r)) - p;
  if (abs(l - d) < abs(r - d)) { dx = p - view_at(uv - vec2f(px.x, 0.0), away(l)); }
  var dy = view_at(uv - vec2f(0.0, px.y), away(u)) - p;
  if (abs(b - d) < abs(u - d)) { dy = p - view_at(uv + vec2f(0.0, px.y), away(b)); }
  let n = normalize(cross(dx, dy)) ; // toward the eye: -z
  let nn = select(n, -n, dot(n, p) > 0.0);
  let reach = 0.35 + 0.012 * w;                         // metres, wider far off so that it still covers pixels
  let span = min(reach / (w * 2.0 * post.lens.y), 0.14); // of the height
  let count = i32(post.lens.w);
  // A 4 by 4 turn of the spiral, which the 4 by 4 blur takes out again.
  let cell = vec2i(i.clip.xy) & vec2i(3);
  let turn = f32((cell.x * 5 + cell.y * 3 + (cell.x ^ cell.y) * 4) & 15) / 16.0;
  var sum = 0.0;
  for (var k = 0; k < count; k++) {
    let a = (f32(k) + turn) / f32(count); let t = (f32(k) * 2.399963 + turn * 6.2831853);
    let q = uv + vec2f(cos(t) * s.y / s.x, sin(t)) * span * (a * 0.9 + 0.1);
    let z = at(vec2i(q * s)); let e = view_at((floor(q * s) + 0.5) / s, away(z)) - p;
    let len2 = dot(e, e);
    let f = max(1.0 - len2 / (reach * reach * 1.6), 0.0);
    sum += max(dot(e, nn) / sqrt(len2 + 1e-5) - 0.12, 0.0) * f;
  }
  var ao = clamp(1.0 - sum * 2.1 / f32(count), 0.0, 1.0);
  ao = mix(ao, 1.0, smoothstep(70.0, 140.0, w));
  return vec4f(ao);
}
// Multiplied onto the opaque picture. pic: depth, pic2: the half-size occlusion.
@fragment fn occlude_put(i: Full) -> @location(0) vec4f {
  let here = at(vec2i(i.clip.xy)); let w = away(here);
  if (w > 140.0) { return vec4f(1.0); }
  let hs = vec2f(textureDimensions(pic2)); let h = i.clip.xy * 0.5 - 0.5; let b = vec2i(floor(h));
  var sum = 0.0; var all = 0.0001;
  for (var y = -1; y < 3; y++) { for (var x = -1; x < 3; x++) {
    let q = clamp(b + vec2i(x, y), vec2i(0), vec2i(hs) - 1);
    let k = max(1.0 - abs(away(at(q * 2)) - w) / (0.03 * w + 0.08), 0.0);
    sum += textureLoad(pic2, q, 0).r * k; all += k;
  } }
  let ao = mix(1.0, sum / all, min(all, 1.0));
  // Shade takes a little of the air's blue rather than black.
  return vec4f(mix(vec3f(0.06, 0.07, 0.10), vec3f(1.0), ao), 1.0);
}

// ---- Bloom ----
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn tap(uv: vec2f) -> vec3f { return textureSampleLevel(pic, linear_clamp, uv, 0.0).rgb; }
fn soft(c: vec3f) -> vec4f { let k = 1.0 / (1.0 + lum(c)); return vec4f(c * k, k); }
@fragment fn bloom_first(i: Full) -> @location(0) vec4f {
  let e = 1.0 / vec2f(textureDimensions(pic));
  let s = soft(tap(i.uv + e * vec2f(-1.0, -1.0))) + soft(tap(i.uv + e * vec2f(1.0, -1.0))) + soft(tap(i.uv + e * vec2f(-1.0, 1.0))) + soft(tap(i.uv + e * vec2f(1.0, 1.0)));
  let c = min(s.rgb / s.a, vec3f(24.0)); let l = lum(c);
  return vec4f(c * (smoothstep(0.85, 2.4, l) * 0.96 + 0.04), 1.0);
}
@fragment fn bloom_down(i: Full) -> @location(0) vec4f {
  let e = 1.0 / vec2f(textureDimensions(pic));
  let c = tap(i.uv) * 4.0 + tap(i.uv + e * vec2f(-1.0, -1.0)) + tap(i.uv + e * vec2f(1.0, -1.0)) + tap(i.uv + e * vec2f(-1.0, 1.0)) + tap(i.uv + e * vec2f(1.0, 1.0));
  return vec4f(c / 8.0, 1.0);
}
@fragment fn bloom_up(i: Full) -> @location(0) vec4f {
  let e = 1.0 / vec2f(textureDimensions(pic));
  let c = (tap(i.uv + e * vec2f(-1.0, 0.0)) + tap(i.uv + e * vec2f(1.0, 0.0)) + tap(i.uv + e * vec2f(0.0, -1.0)) + tap(i.uv + e * vec2f(0.0, 1.0))) * 2.0
    + tap(i.uv + e * vec2f(-0.5, -0.5) * 2.0) + tap(i.uv + e * vec2f(0.5, -0.5) * 2.0) + tap(i.uv + e * vec2f(-0.5, 0.5) * 2.0) + tap(i.uv + e * vec2f(0.5, 0.5) * 2.0);
  return vec4f(c / 12.0, 0.75);   // blended: this + what is there
}

// ---- To the screen: smoothing or sharpening, bloom, tone, grading, and what is laid over it. ----
fn tone(x0: vec3f) -> vec3f {
  // ACES as Stephen Hill fitted it: rolls off to white as film does.
  let x = x0 * post.look.x;
  let a = vec3f(dot(x, vec3f(0.59719, 0.35458, 0.04823)), dot(x, vec3f(0.07600, 0.90834, 0.01566)), dot(x, vec3f(0.02840, 0.13383, 0.83777)));
  let b = (a * (a + 0.0245786) - 0.000090537) / (a * (0.983729 * a + 0.4329510) + 0.238081);
  let c = vec3f(dot(b, vec3f(1.60475, -0.53108, -0.07367)), dot(b, vec3f(-0.10208, 1.10813, -0.00605)), dot(b, vec3f(-0.00327, -0.07276, 1.07602)));
  return clamp(c, vec3f(0.0), vec3f(1.0));
}
fn squash(c: vec3f) -> vec3f { return c / (1.0 + lum(c)); }
fn spread(c: vec3f) -> vec3f { return c / max(1.0 - lum(c), 0.004); }
@fragment fn present(i: Full) -> @location(0) vec4f {
  var uv = i.uv; let e = g.screen.zw;
  if (g.eye.w > 0.5) { uv += vec2f(sin(uv.y * 14.0 + g.time.x * 1.3), cos(uv.x * 11.0 + g.time.x * 1.1)) * 0.0011; }
  let mid = squash(tap(uv));
  var c = mid;
  if (post.look.w > 0.5) {
    // Edges smoothed along their own direction (after FXAA), for when there is no MSAA.
    let nw = lum(squash(tap(uv + e * vec2f(-0.5, -0.5)))); let ne = lum(squash(tap(uv + e * vec2f(0.5, -0.5))));
    let sw = lum(squash(tap(uv + e * vec2f(-0.5, 0.5)))); let se = lum(squash(tap(uv + e * vec2f(0.5, 0.5)))); let m = lum(mid);
    let lo = min(m, min(min(nw, ne), min(sw, se))); let hi = max(m, max(max(nw, ne), max(sw, se)));
    if (hi - lo > max(0.02, hi * 0.07)) {
      var d = vec2f((sw + se) - (nw + ne), (nw + sw) - (ne + se));
      let cut = 1.0 / (min(abs(d.x), abs(d.y)) + max((nw + ne + sw + se) * 0.03, 0.004));
      d = clamp(d * cut, vec2f(-6.0), vec2f(6.0)) * e;
      let a = 0.5 * (squash(tap(uv - d * 0.1667)) + squash(tap(uv + d * 0.1667)));
      let b = a * 0.5 + 0.25 * (squash(tap(uv - d * 0.5)) + squash(tap(uv + d * 0.5)));
      let lb = lum(b); c = select(b, a, lb < lo || lb > hi);
    }
  }
  if (post.over.w > 0.0) {
    // Contrast-adaptive sharpening: more where the picture is flat, none where it would ring.
    let a = squash(tap(uv - vec2f(0.0, e.y))); let b = squash(tap(uv - vec2f(e.x, 0.0))); let d = squash(tap(uv + vec2f(e.x, 0.0))); let f = squash(tap(uv + vec2f(0.0, e.y)));
    let lo = min(c, min(min(a, b), min(d, f))); let hi = max(c, max(max(a, b), max(d, f)));
    let k = -sqrt(clamp(min(lo, 1.0 - hi) / max(hi, vec3f(1e-4)), vec3f(0.0), vec3f(1.0))) * 0.19 * post.over.w;
    c = clamp((c + (a + b + d + f) * k) / (1.0 + 4.0 * k), lo, hi);
  }
  c = spread(c);
  let glow = textureSampleLevel(pic2, linear_clamp, uv, 0.0).rgb;
  c += glow * post.look.z;
  c = tone(c);
  // A gentle grade: shadows a touch cooler, lights a touch warmer, colour a little rested, as paint is.
  let l = lum(c);
  c = mix(vec3f(l), c, 0.98);
  c *= mix(vec3f(0.97, 0.995, 1.04), vec3f(1.025, 1.005, 0.965), smoothstep(0.05, 0.75, l));
  let q = (i.uv - 0.5) * vec2f(post.out.x * post.out.w, 1.0); let r = length(q);
  c *= 1.0 - 0.28 * smoothstep(0.45, 1.15, r);
  if (post.over.y > 0.0) {
    let edge = smoothstep(0.18, 0.85, length(i.uv - 0.5) * 1.35);
    c = mix(c, vec3f(0.42, 0.015, 0.01) * (0.35 + l), clamp(post.over.y, 0.0, 1.0) * (edge * 0.85 + 0.1));
  }
  if (post.over.x > 0.0) {
    let k = clamp(post.over.x, 0.0, 1.0); let size = mix(1.1, 0.44, k);
    let in_it = 1.0 - smoothstep(size - 0.004, size + 0.004, r);
    let ring = smoothstep(size - 0.06, size, r);
    c = c * (1.0 - ring * 0.65 * k) * mix(vec3f(1.0), vec3f(1.0, 0.985, 0.95), k) * in_it + vec3f(0.010, 0.008, 0.006) * (1.0 - in_it);
  }
  let dark = clamp(post.over.z, 0.0, 1.0);
  if (dark > 0.0) { c *= (1.0 - dark) * (1.0 - dark * smoothstep(0.0, 0.7, r)); }
  c = clamp(c, vec3f(0.0), vec3f(1.0));
  let s = select(1.055 * pow(max(c, vec3f(1e-6)), vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308));
  let n = (fract(52.9829189 * fract(dot(i.clip.xy, vec2f(0.06711056, 0.00583715)))) - 0.5) / 255.0;
  if (post.look.y > 0.5) { return vec4f(s + n, 1.0); }
  return vec4f(c + n * 0.3 * (c + 0.02), 1.0);
}
