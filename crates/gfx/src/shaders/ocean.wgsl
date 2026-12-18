// The sea's surface, from above and from below.
@group(2) @binding(0) var scene_tex: texture_2d<f32>;
@group(2) @binding(1) var scene_depth: texture_2d<f32>;   // a depth texture, or the same numbers in an r32float one

// At its edges a triangle's middle may lie outside it: centroid keeps far crests from reading places that are not there.
// `rel` is the place counted from the eye: exact however far from the world's origin, where `world` has lost its millimetres.
struct Sea { @builtin(position) clip: vec4f, @location(0) @interpolate(perspective, centroid) world: vec3f, @location(1) @interpolate(perspective, centroid) rel: vec2f };
const RING_GROWS = 0.035;

@vertex fn vs(@location(0) ring: vec2f) -> Sea {
  let p = g.eye.xz + ring;
  let cell = length(ring) * RING_GROWS;
  var h = 0.0;
  for (var i = 0; i < 4; i++) {
    let t = g.trains[i];
    // Let go only where the grid is too coarse to carry it: a pixel or so high by then.
    let f = 1.0 - smoothstep(1.5, 2.9, length(t.xy) * cell);
    if (f > 0.0) { h += t.z * f * sin(dot(t.xy, ring) + x.phase[i]); }
  }
  var o: Sea;
  o.world = vec3f(p.x, h, p.y);
  o.rel = ring;
  o.clip = g.view_proj * vec4f(o.world, 1.0);
  return o;
}

struct Skin { slope: vec2f, fine: vec2f, vary: f32, high: f32 };
/// Which way across the slow noises each train's groups lie: four ways, none alike.
fn group_way(i: i32) -> vec2f { return vec2f(1.0 - f32(i) * 0.66, f32(i & 1) * 1.7 - 0.85); }
/// One layer of the ripple patch. `rel` is counted from the eye; where the eye is in the layer, and how it is turned, come
/// ready from the CPU (x.lay), so no big number is ever multiplied here. `soft` lets it go to its mean sooner (far off).
fn ripple(rel: vec2f, n: i32, tile: f32, amp: f32, soft: f32, s: ptr<function, Skin>) {
  let turn = x.lay[n].xy;
  let q = vec2f(rel.x * turn.x + rel.y * turn.y, -rel.x * turn.y + rel.y * turn.x);
  let k = textureSampleBias(ripple_tex, ripple_smp, q / tile + x.lay[n].zw, soft);
  let m = (k.rg * 2.0 - 1.0) * 4.0;
  let v = max(k.a * 32.0 - dot(m, m), 0.0);
  (*s).fine += vec2f(m.x * turn.x - m.y * turn.y, m.x * turn.y + m.y * turn.x) * amp;
  (*s).vary += v * amp * amp * 0.5;
}

fn sun_lit(p: vec3f) -> f32 {
  for (var i = 0; i < 3; i++) {
    if (g.shadow_far[i] <= 0.0) { break; }
    let q = (g.shadow[i] * vec4f(p, 1.0)).xyz;
    if (all(q.xy > vec2f(0.005)) && all(q.xy < vec2f(0.995)) && q.z < 1.0) { return textureSampleCompareLevel(shadow_map, shadow_cmp, q.xy, i, q.z); }
  }
  return 1.0;
}

fn scene_way(px: vec2f) -> f32 {
  // View depth of what is behind (the far plane is at infinity: near / depth).
  let z = textureLoad(scene_depth, vec2i(clamp(px, vec2f(0.0), g.screen.xy - 1.0)), 0).r;
  return air_near() / max(z, 1e-7);
}

@fragment fn fs(v: Sea, @builtin(front_facing) facing: bool) -> @location(0) vec4f {
  let p = v.world;
  let rel = v.rel;
  if (air_dry_any() && air_in_dry(p)) { discard; }
  // The place wrapped to 1024 m, for what is hashed by cells.
  let pw = x.eyew.xy + rel;
  let to_eye = vec3f(-rel.x, g.eye.y - p.y, -rel.y);
  let dist = length(to_eye);
  let V = to_eye / dist;
  // Far off a triangle is a line, and which way it faces is a toss-up: there the eye's side of the sea decides.
  let front = select(facing, (g.eye.w < 0.5), (dist > 150.0));
  let t = g.time.x;
  let wind = x.sea.zw;
  let over = g.sun.w;
  let night = g.sun_dir.w;
  let rain = g.sea.z;
  let footprint = abs(dpdx(rel)) + abs(dpdy(rel));
  let close = 1.0 - smoothstep(30.0, 140.0, dist);

  // The swell's own slope, each train let go as it gets finer than a pixel. Far off they are bent out of line, as a
  // real sea's are over a few of their lengths, so they never print a lattice.
  var s: Skin;
  let patchy = textureSampleLevel(noise_tex, linear_rep, p.xz / 1370.0 + vec2f(t * 0.0006, t * 0.0003), 0.0).r;
  let patchy2 = textureSampleLevel(noise_tex, linear_rep, p.zx / 310.0 - x.flow.xy, 0.0).r;
  let gusts = textureSampleLevel(noise_tex, linear_rep, p.xz / 96.0 - x.flow.zw, 0.0).r;
  let off = vec2f(patchy, patchy2) - 0.5;
  // (By the slowest noise alone, and gently: the crests wander, they are not wound into whorls.)
  let bend = smoothstep(150.0, 1200.0, dist) * 45.0;
  let bent = rel + off.x * vec2f(0.8, -0.6) * bend;
  // Waves come in groups: away from the eye each train is higher here and lower there, and no two alike.
  let groups = smoothstep(90.0, 600.0, dist) * 2.2;
  var tops = 0.0;
  for (var i = 0; i < 4; i++) {
    let w = g.trains[i];
    let f = 1.0 - smoothstep(0.7, 2.6, dot(abs(w.xy), footprint));
    let a = dot(w.xy, bent) + x.phase[i];
    let z = w.z * max(1.0 + groups * dot(group_way(i), off), 0.2);
    s.slope += w.xy * (z * f * cos(a));
    s.vary += dot(w.xy, w.xy) * z * z * 0.25 * (1.0 - f * f);
    s.high += z * sin(a);
    tops += abs(w.z);
  }
  // And between the trains that things float by run others that only catch the light, of lengths and ways that never
  // fall in step with them: from the air the swell is a sea, not a corrugated sheet.
  for (var i = 0; i < 3; i++) {
    let w = x.more[i];
    let f = 1.0 - smoothstep(0.7, 2.6, dot(abs(w.xy), footprint));
    let z = w.z * g.sea.x * max(1.0 - groups * dot(group_way(i).yx, off), 0.2);
    s.slope += w.xy * (z * f * cos(dot(w.xy, bent) + w.w));
    s.vary += dot(w.xy, w.xy) * z * z * 0.25 * (1.0 - f * f);
  }
  let high = s.high / (tops * 0.75 + 0.02);

  // The small waves, from one baked patch laid five ways. Cat's paws: patches where the wind is down on the water.
  let gust = mix(0.55, 1.35, smoothstep(0.30, 0.72, patchy * 0.5 + patchy2 * 0.5));
  let lively = x.sea.x * mix(gust, 1.0, 0.4 * x.sea.y);
  // The two broad layers are the ones a tile could be told in from the air. So each is pushed about by the slowest noise
  // (gently: no row of tiles lies straight, and nothing is smeared), they take turns to lead from place to place, and far off they go to their mean early.
  let trade = clamp((gusts - 0.5) * 2.6, -0.6, 0.6);
  let far = smoothstep(220.0, 1500.0, dist);
  ripple(rel + off.x * vec2f(30.0, 22.0), 0, 41.0, 0.050 * lively * (1.0 + trade), far * 1.5, &s);
  ripple(rel + off.x * vec2f(-13.0, 19.0), 1, 17.3, 0.052 * lively * (1.0 - trade), far, &s);
  let broad = s.fine;
  let small = max(lively, 0.5);
  ripple(rel, 2, 6.1, 0.046 * small, 0.0, &s);
  ripple(rel, 3, 1.9, 0.034 * small, 0.0, &s);
  let bends = mix(broad, s.fine, 0.25);
  // The least breath wrinkles water, and calm or not the sun never lies on it whole: hand-wide ripples that only mirror,
  // and bend nothing seen through them. They are for the near water only: some metres off they go over into `vary`, well
  // before the mips would do it, or the sea sparkles from frame to frame.
  let tiny = 0.044 * max(small, 0.8);
  let near_by = 1.0 - smoothstep(3.0, 12.0, dist);
  let before = s.fine;
  ripple(rel, 4, 0.67, tiny, 0.0, &s);
  s.vary += tiny * tiny * (1.0 - near_by * near_by);
  s.fine = mix(before, s.fine, near_by);

  // What moves on the water marks it: tilt, and white.
  var push = vec2f(0.0);
  var cover = 0.0;
  var churn = 0.0;
  var stir = 0.0;      // water lately troubled: it glows after the white has gone
  let warp = textureSampleLevel(noise_tex, linear_rep, p.xz * 0.045 + t * vec2f(0.006, -0.004), 0.0).r - 0.5;
  if (dist < 260.0) {
    for (var i = 0; i < i32(g.counts.z); i++) {
      let r = g.ripples[i];
      let e = p.xz - r.xy;
      let len = length(e) + 1e-4;
      let radius = r.z * 1.7;
      if (r.z > 9.0 || len > radius + 2.5) { continue; }
      let fade = r.w * exp(-r.z * 0.45) / (1.0 + radius * 0.22);
      let a = len - radius;
      let b = len - radius * 0.55;
      let packet = exp(-a * a / (0.10 + r.z * 0.16));
      push += e / len * (packet * cos(a * 6.5) + 0.45 * exp(-b * b / (0.2 + r.z * 0.10)) * cos(b * 11.0)) * fade * 0.55;
      let spot = (1.0 - smoothstep(0.0, 0.5 + r.z * 0.9, len)) * exp(-r.z * 1.1) * min(r.w, 1.6);
      cover += spot * 0.9 + packet * exp(-r.z * 2.2) * r.w * 0.3;
      churn += spot * 0.8;
      stir += (1.0 - smoothstep(0.0, 0.8 + radius, len)) * exp(-r.z * 0.55) * min(r.w, 1.6) * 0.7 + packet * exp(-r.z * 0.7) * r.w * 0.6;
    }
  }
  if (dist < 900.0) {
    for (var i = 0; i < i32(g.counts.y); i++) {
      let k = g.wakes[i * 2];
      let wide = max(g.wakes[i * 2 + 1].x, 0.4);
      let e = p.xz - k.xy;
      let f = vec2f(cos(k.z), sin(k.z));
      let way = clamp(k.w / 9.0, 0.0, 1.0);
      let reach = (9.0 + 26.0 * way) * wide;
      let back = -dot(e, f);
      let side = dot(e, vec2f(-f.y, f.x));
      let aside = abs(side);
      if (k.w < 0.2 || back < -wide * 2.0 || back > reach * 1.6 || aside > wide + (back + wide * 2.0) * 0.40) { continue; }
      let aft = max(back, 0.0);
      let run = max(back + wide, 0.0);
      // Churned water straight astern: white, then lace, then only a pale smooth track.
      let ragged = aside + warp * (wide * 0.8 + aft * 0.10);
      let half = wide * 0.5 + aft * 0.035;
      let ribbon = (1.0 - smoothstep(half * 0.45, half, ragged)) * smoothstep(-wide * 0.6, wide * 0.2, back);
      cover += ribbon * exp(-aft / (reach * 0.22)) * (0.25 + 0.75 * way) * 1.05;
      churn += ribbon * exp(-aft / (reach * 0.5)) * (0.2 + 0.8 * way);
      stir += (1.0 - smoothstep(half * 0.5, half * 1.5, ragged)) * smoothstep(-wide * 0.6, wide * 0.2, back) * exp(-aft / (reach * 0.8)) * (0.3 + 0.7 * way);
      // The arms of the V: a herringbone of short waves slanting off the track, at the angle every wake has.
      let off = aside - (wide * 0.45 + run * 0.34) + warp * wide * 0.5;
      let arm_w = wide * 0.35 + run * 0.055;
      let arm = exp(-off * off / (arm_w * arm_w));
      let hold = (0.35 + 0.65 * way) * exp(-run / (reach * 0.55)) * smoothstep(0.0, wide * 1.2, run);
      let kw = 3.0 / (0.5 + wide * 0.45);
      let comb = cos((aside * 0.82 - back * 0.57) * kw);
      push += (vec2f(-f.y, f.x) * sign(side) * 0.82 - f * 0.57) * comb * arm * hold * 0.34;
      cover += arm * max(comb, 0.0) * hold * way * exp(-run / (reach * 0.16)) * 0.7;
      stir += arm * hold * 0.35;
      let within = 1.0 - smoothstep(0.3, 1.0, aside / (wide * 0.45 + run * 0.34));
      push -= f * cos(back * kw * 0.62) * within * way * exp(-run / (reach * 0.5)) * smoothstep(wide * 0.5, wide * 2.0, back) * 0.20;
      // The small waves are beaten flat in the track.
      let calm_in = 1.0 - 0.6 * ribbon * exp(-aft / reach);
      s.fine *= calm_in;
      let bow = vec2f((back + wide * 1.1) / (wide * 0.7), (aside - wide * 0.42) / (wide * 0.22));
      cover += exp(-dot(bow, bow)) * way * 0.9;
    }
  }
  var pocked = 0.0;
  if (rain > 0.01 && dist < 45.0) {
    let near = 1.0 - smoothstep(12.0, 45.0, dist);
    for (var i = 0; i < 3; i++) {
      let q = pw * (2253.0 + f32(i) * 1403.0) / 1024.0 + f32(i) * 17.0;
      let id = floor(q);
      let beat = t * (1.1 + 0.5 * hash21(id)) + hash21(id + 5.7) * 9.0;
      let h = hash22(id + floor(beat) * 3.7);
      if (h.x + 0.001 > 0.25 + 0.75 * rain) { continue; }
      let age = fract(beat);
      let e = fract(q) - 0.5 - (h - 0.5) * 0.45;
      let len = length(e) + 1e-4;
      let a = len - age * 0.40;
      let ring = exp(-a * a * 420.0) * (1.0 - age) * (1.0 - age);
      push += e / len * ring * cos(a * 44.0) * 0.85 * near;
      pocked += ring * near + smoothstep(0.07, 0.0, len) * smoothstep(0.12, 0.0, age) * near * 2.0;
    }
  }
  s.vary += rain * 0.012 * smoothstep(8.0, 60.0, dist);
  s.vary += 0.00035 + 0.004 * smoothstep(400.0, 4000.0, dist) * lively;

  let slope = s.slope + s.fine + push;
  let N = normalize(vec3f(-slope.x, 1.0, -slope.y));

  // White: the lace is one even pattern, so a cover of 0.3 whitens three tenths of it; far off it settles to its mean.
  // (Carried on the swell's slope close by only: far off that draws the lace out into threads.)
  let lp = rel + s.slope * (1.5 * (1.0 - smoothstep(40.0, 220.0, dist))) + warp * 1.6 + off.x * vec2f(-7.0, 5.0);
  let lace = textureSample(ripple_tex, ripple_smp, lp / 7.7 + x.lace.xy).b * 0.62
           + textureSample(ripple_tex, ripple_smp, vec2f(lp.y, -lp.x) / 2.6 + x.lace.zw).b * 0.38;
  // (Sampled here, before any way out: a browser allows textureSample only where every pixel comes.)
  let froth = mix(0.5, textureSample(ripple_tex, ripple_smp, lp * 1.9 + x.eyew.zw + lace * 0.2).b, close);
  let caps = x.sea.y;
  var streak = 0.0;
  if (caps > 0.01) {
    let lead = smoothstep(0.06, -0.05, dot(s.slope, wind) / max(tops, 0.4));
    let gusty = mix(smoothstep(0.42, 0.66, gusts * 0.65 + patchy2 * 0.35), 1.0, 0.45 * caps * caps);
    let breaks = smoothstep(0.60 - 0.45 * caps, 1.15 - 0.40 * caps, high + s.fine.x * 0.8) * (0.35 + 0.65 * lead) * gusty;
    // What broke a moment ago lies behind the crest still, thinning as the lace lets it: the swell as it stood then.
    // (The two long trains make the crests: they are enough to say where one was.)
    var was = 0.0;
    for (var i = 0; i < 2; i++) {
      let w = g.trains[i];
      was += w.z * max(1.0 + groups * dot(group_way(i), off), 0.2) * sin(dot(w.xy, bent) + x.phase[i] + w.w * 1.8);
    }
    let high_was = was * 1.19 / (tops * 0.75 + 0.02);
    let left = smoothstep(0.60 - 0.45 * caps, 1.15 - 0.40 * caps, high_was + s.fine.y * 0.8) * gusty;
    cover += breaks * (0.55 + 0.85 * caps) + left * (0.20 + 0.34 * caps);
    churn += breaks * 0.5 * caps + left * 0.2 * caps;
    stir += left * 0.6;
    // Spindrift: the foam of a gale drawn out in lines downwind.
    let line = x.lay[5];
    let along = vec2f(rel.x * line.x + rel.y * line.y, -rel.x * line.y + rel.y * line.x) / vec2f(260.0, 17.0) + line.zw;
    streak = smoothstep(0.52, 0.80, textureSampleLevel(noise_tex, linear_rep, along + warp * 0.05, 0.0).r) * smoothstep(0.45, 1.0, caps);
    cover += streak * 0.36 * (0.6 + 0.4 * high);
  }

  let sun_vis = smoothstep(-0.03, 0.04, g.sun_dir.y);
  var lit = sun_vis;
  if (lit > 0.0) { lit *= sun_lit(p + vec3f(0.0, 0.05, 0.0)) * cloud_shadow(p); }
  let ambient = sky_color(vec3f(0.0, 1.0, 0.0)) * 0.5 + sky_color(normalize(vec3f(-V.x, 0.35, -V.z))) * 0.5;
  let white = ambient * mix(0.78, 1.05, over) + g.sun.rgb * lit * (0.14 + 0.24 * max(dot(N, g.sun_dir.xyz), 0.0)) * (1.0 - 0.75 * over);

  if (!front) { return vec4f(max(from_below(v, V, dist, s, slope, white, cover, churn, lace, lit, pocked), vec3f(0.0)), 1.0); }

  // ---- What is under it, seen through it.
  let sea_z = 1.0 / v.clip.w;
  let I = -V;
  // Bent by the broad waves and only a touch by the small: light through clear shallows sways, it does not fizz. Far off,
  // where a wave is less than a pixel deep, not at all.
  let sway = (s.slope + bends + push) * (1.0 - smoothstep(60.0, 260.0, dist));
  let Nw = normalize(vec3f(-sway.x, 1.0, -sway.y));
  let bent_in = refract(I, Nw, 1.0 / AIR_IOR);
  let flat_in = refract(I, vec3f(0.0, 1.0, 0.0), 1.0 / AIR_IOR);
  var px = v.clip.xy;
  var way = scene_way(px) / sea_z;                 // 1 at the surface
  var bed = g.eye.xyz - V * dist * way;
  var depth = max(p.y - bed.y, 0.0);
  let q = vec4f(p + (bent_in - flat_in) * (1.7 * (1.0 - exp(-depth * 0.9))), 1.0);   // the same over a thing and the bed beside it, or its edge is torn
  let qc = g.view_proj * q;
  let moved = (qc.xy / qc.w * vec2f(0.5, -0.5) + 0.5) * g.screen.xy;
  let way2 = scene_way(moved) / sea_z;
  let bed2 = p.y - (g.eye.y - V.y * dist * way2);
  // What stands before the water, or barely in it, is not behind it: let go of by degrees, not cut.
  let fair = smoothstep(0.0, 0.35, bed2) * smoothstep(1.0, 1.0 + 0.3 / max(dist, 1.0), way2);
  // Nor is there anything past the edge of the screen: near it the bend is let go of too.
  let edge = min(moved, g.screen.xy - moved) * g.screen.w;
  let inside = smoothstep(0.0, 0.06, min(edge.x, edge.y));
  if (qc.w > 0.0 && fair * inside > 0.0) {
    let to = mix(px, moved, fair * inside);
    let way3 = scene_way(to) / sea_z;
    let bed3 = p.y - (g.eye.y - V.y * dist * way3);
    if (way3 > 1.0 && bed3 > 0.0) { px = to; way = way3; depth = bed3; }
  }
  let straight = max(way - 1.0, 0.0) * dist;
  let water = min(straight, depth / max(-flat_in.y, 0.2));
  let behind = textureSampleLevel(scene_tex, linear_clamp, px * g.screen.zw, 0.0).rgb;
  let shade = mix(0.55, 1.0, lit * (1.0 - night) + night * 0.8);
  let w = air_water(0.0, flat_in, water, 1.0);
  // Faces turned to the sky and the sun take more of its light in; tops are thin and bright, troughs deep.
  let lean = clamp(dot(s.slope + s.fine * 0.6, -normalize(g.sun_dir.xz + vec2f(1e-4, 0.0))) * 1.6, -0.45, 0.6);
  let lifted = clamp(high, -1.0, 1.0);
  var body = w.add * shade * (1.0 + 0.30 * lean) * mix(vec3f(0.80, 0.84, 0.90), vec3f(1.10, 1.20, 1.14), 0.5 + 0.5 * lifted);
  let deep_enough = 1.0 - exp(-water * 0.25);
  body *= mix(1.0, 0.72, smoothstep(0.4, 1.0, over));
  // Against the sun its light comes through the thin tops, green-blue.
  let against = max(dot(normalize(V.xz + vec2f(1e-5, 0.0)), -normalize(g.sun_dir.xz + vec2f(1e-4, 0.0))), 0.0);
  let thin = smoothstep(0.0, 1.0, high) * smoothstep(0.02, 0.30, dot(slope, V.xz) * -1.0 + 0.10 + 0.10 * against);
  let glow = vec3f(0.010, 0.150, 0.125) * g.sun.rgb * lit * (1.0 - 0.8 * over) * (1.0 - 0.9 * night);
  body += glow * (thin * (0.10 + 0.75 * against * against * against) * (0.35 + 0.65 * (1.0 - g.sun_dir.y)) * (0.4 + min(tops, 2.0) * 0.5) + clamp(dot(s.fine, -V.xz), 0.0, 0.35) * close * 0.45) * deep_enough;
  churn = min(churn, 1.0);
  body = mix(body, (g.deep.rgb * 2.2 + vec3f(0.02, 0.12, 0.105) * ambient * 1.5) * shade, churn * 0.55);
  var col = behind * w.keep * (1.0 - churn * 0.5) + body;

  // ---- The sky in it.
  let sigma = sqrt(s.vary);
  let cos_v = max(dot(N, V), 0.015 + sigma * 0.12);
  let m = 1.0 - min(cos_v, 1.0);
  let fres = clamp(0.02 + 0.98 * pow(m, 5.0 * exp(-2.69 * sigma)) / (1.0 + 22.7 * sigma * sqrt(sigma)), 0.0, 1.0);
  var R = reflect(-V, N);
  R.y = abs(R.y) + sigma * 0.9 * (1.0 - R.y);
  R = normalize(R);
  var mirror = sky_color(R);
  let k = clouds_mirrored(R);
  mirror = mix(mirror, k.rgb, k.a * (1.0 - smoothstep(0.12, 0.34, sigma)));
  // What stands on the water keeps the sky's light off it close by: a soft dark foot under hulls and rocks.
  col = col * (1.0 - fres) + mirror * fres * mix(0.82, 1.0, lit * (1.0 - over) + over);

  // ---- The sun broken on it: as bright as the facets that face halfway to it are many. What a pixel cannot show of
  // the waves is in `vary`, so the path stays whole and never sparkles at random.
  if (lit > 0.0) {
    let L = g.sun_dir.xyz;
    let H = normalize(L + V);
    let e = -H.xz / H.y - slope;
    let vv = s.vary * 1.15 + 0.0005;
    let facets = exp(-dot(e, e) / (2.0 * vv)) / (6.2832 * vv);
    let fh = 0.02 + 0.98 * pow(1.0 - max(dot(L, H), 0.0), 5.0);
    let h2 = H.y * H.y;
    var glint = fh * facets / (4.0 * h2 * h2 * max(cos_v, 0.06)) * smoothstep(0.0, 0.06, L.y + 0.03);
    // Close by the path is single flashes that come and go; they are let go of before a pixel holds more than one.
    if (dist < 70.0 && glint > 0.02) {
      let cell = pw * 6.0;
      let id = floor(cell);
      let flash = smoothstep(0.72, 1.0, hash21(id + floor(t * 2.6 + hash21(id + 3.1) * 9.0) * 1.7)) * smoothstep(0.5, 0.12, length(fract(cell) - 0.5));
      glint *= 1.0 + 3.0 * flash * (1.0 - smoothstep(10.0, 70.0, dist));
    }
    col += g.sun.rgb * min(glint * 0.85, 60.0) * lit * (1.0 - smoothstep(0.3, 0.85, over)) * mix(1.0, 1.4, night);
  }

  // ---- Shore and hulls: white where it thins, running up in lines.
  let shallow = (1.0 - smoothstep(0.0, 1.5, depth)) * (1.0 - smoothstep(200.0, 500.0, dist));
  if (shallow > 0.0 && straight < 60.0) {
    let wash = 0.5 + 0.5 * sin(depth * 5.0 - t * 0.9 + warp * 9.0 + patchy2 * 6.0);
    cover += (1.0 - smoothstep(0.0, 0.16 + 0.10 * wash, depth)) * 0.72 + shallow * shallow * pow(wash, 6.0) * 0.50;
  }
  let soft = mix(0.10, 0.34, smoothstep(10.0, 220.0, dist));
  let c1 = min(cover, 1.15);
  // Up close it is bubbles, thick and thin, not one coat of paint.
  let foam = smoothstep(1.0 - c1 - soft * 0.5, 1.0 - c1 + soft * 1.6, lace + (froth - 0.5) * 0.22) * smoothstep(0.02, 0.14, cover) * (0.45 + 0.25 * lace + 0.35 * froth);
  col = mix(col, white * (0.72 + 0.30 * lace + 0.22 * froth), min(foam, 0.95));
  col = mix(col, white * 0.75, clamp(pocked * 0.45 + rain * 0.10 * smoothstep(20.0, 120.0, dist), 0.0, 0.6));

  // ---- Lamps and fires on the water: a pool, and a long broken glint toward the eye.
  for (var i = 0; i < i32(g.counts.x); i++) {
    let at = g.lights[i * 2];
    let to = at.xyz - p;
    let d = length(to);
    if (d > at.w * 6.0) { continue; }
    let L = to / max(d, 0.01);
    let fall = 1.0 / (1.0 + d * d * 12.0 / (at.w * at.w)) * (1.0 - smoothstep(at.w * 3.0, at.w * 6.0, d));
    let H = normalize(L + V);
    let e = -H.xz / max(H.y, 0.05) - slope;
    let vv = s.vary + 0.0025;
    let spec = fres * exp(-dot(e, e) / (2.0 * vv)) / (6.2832 * vv) * 0.22;
    col += g.lights[i * 2 + 1].rgb * fall * ((g.deep.rgb * 2.0 + 0.02 + foam * 0.5) * max(dot(N, L), 0.0) + min(spec, 12.0));
  }

  // ---- The sea's own light, where it is broken.
  // Whatever troubles it lights it: foam, a wake and the track left behind it, a stroke, a drop of rain, a crest going
  // over. And where the plankton is thick, in patches that drift with the wind, every wave top is drawn in light.
  let shine = x.glow.x;
  if (shine > 0.004) {
    let broken = min(foam * 0.9 + churn * 0.8 + pocked * 1.1 + smoothstep(0.25, 0.9, length(push)) * 0.5 + min(stir, 1.2) * 0.8, 1.7);
    let bloom_ = smoothstep(0.52, 0.70, gusts * 0.5 + patchy2 * 0.5) * (0.12 + 0.88 * smoothstep(0.05, 1.0, high + 0.3)) * x.glow.y;
    if (broken + bloom_ > 0.01) {
      let f = pw * 9.0;
      let id = floor(f);
      let spark = smoothstep(0.35, 0.05, length(fract(f) - 0.3 - 0.4 * hash22(id))) * smoothstep(0.65, 1.0, hash21(id + floor(t * 2.0 + hash21(id) * 5.0))) * close;
      // Blue-green, greener in some waters than others.
      let hue = mix(vec3f(0.02, 0.50, 0.62), vec3f(0.03, 0.60, 0.36), smoothstep(0.42, 0.62, patchy));
      // In a bloom only one point in a few is alight at a time: a scatter, not a net.
      let few = step(0.86, hash21(id + 7.7)) * smoothstep(0.40, 0.75, lace);
      col += hue * shine * ((broken * (0.35 + 0.9 * lace) + bloom_ * (0.02 + 0.22 * lace * lace)) * 0.34 + spark * (broken + bloom_ * 0.5 * few) * 3.0);
    }
  }
  // The last miles go soft: no hard line where the sea ends, from a deck or from the air.
  return vec4f(max(air_haze_kept(col, p, 1.0 - 0.85 * smoothstep(2500.0, 16000.0, dist)), vec3f(0.0)), 1.0);
}

/// The ceiling a diver sees: the whole sky squeezed into a round window overhead, and outside it a mirror of the deep.
fn from_below(v: Sea, V: vec3f, dist: f32, s: Skin, slope_in: vec2f, white: vec3f, cover: f32, churn: f32, lace: f32, lit: f32, pocked: f32) -> vec3f {
  let I = -V;
  let far = smoothstep(6.0, 90.0, dist);
  let slope = slope_in * mix(1.35, 0.8, far);
  let N = normalize(vec3f(slope.x, -1.0, slope.y));       // down, toward the eye
  let ci = max(-dot(I, N), 0.0);
  let sin2 = AIR_IOR * AIR_IOR * (1.0 - ci * ci);
  var f = 1.0;
  var above = vec3f(0.0);
  if (sin2 < 1.0) {
    let ct = sqrt(1.0 - sin2);
    let out = normalize(AIR_IOR * I + (AIR_IOR * ci - ct) * N);
    f = 0.02 + 0.98 * pow(1.0 - ct, 5.0);
    // Sky and clouds and a broad sun: stars and northern lights do not come through, and leaving them out halves the shader.
    let up = vec3f(out.x, max(out.y, 0.01), out.z);
    above = sky_color(up);
    let k = clouds(up, above, true);
    let off = max(2.0 - 2.0 * dot(up, g.sun_dir.xyz), 0.0);
    above = (mix(above, k.rgb, k.a) + g.sun.rgb * (3.5 * exp(-off * 900.0) + 0.25 * exp(-off * 60.0)) * (1.0 - 0.8 * k.a) * lit * (1.0 - g.sun.w)) * 1.15;
    above += g.sun.rgb * pow(max(dot(out, g.sun_dir.xyz), 0.0), 40.0) * 0.9 * lit;
    // Hulls and land over the water, a little stirred.
    let px = v.clip.xy + slope.xy * vec2f(1.0, -1.0) * g.screen.y * 0.10 / (1.0 + dist * 0.15);
    let z = scene_way(px) * v.clip.w;
    if (z > 1.0 && z < 4000.0) { above = mix(above, textureSampleLevel(scene_tex, linear_clamp, px * g.screen.zw, 0.0).rgb, 0.9); }
  }
  let R = reflect(I, N);
  let day = air_day() * (1.0 - 0.7 * g.sun.w);
  let w = air_water(0.0, normalize(vec3f(R.x, min(R.y, -0.02), R.z)), 400.0, 2.6);
  // The net of light lies along the underside too, quick and bright near the window.
  let net = smoothstep(0.35, 1.0, abs(s.fine.x + s.fine.y) * 5.0 + lace * 0.35) * day * max(g.sun_dir.y, 0.0);
  let mirror = w.add * (1.0 + 0.9 * net * (1.0 - far)) * vec3f(1.1, 1.12, 1.05);
  var c = mix(above, mirror, f);
  let thick = clamp(smoothstep(0.75, 1.15, lace + cover) * smoothstep(0.02, 0.2, cover) + churn * 0.4 + pocked * 0.3, 0.0, 0.9);
  c = mix(c, (white * 0.55 + g.deep.rgb * 2.0) * vec3f(0.75, 1.0, 1.0), thick);
  var way = dist;
  if (air_dry_any()) { way -= air_dry_way(I, dist); }
  // By night the troubled water overhead is lit from within.
  c += vec3f(0.02, 0.50, 0.62) * x.glow.x * (thick * 0.5 + smoothstep(0.55, 1.0, lace + abs(s.fine.x + s.fine.y) * 2.0) * 0.05 * (1.0 - far));
  return air_diver(c, I, way);
}

// The waterline across the lens, when the eye is at the surface: a dark lip with a bright edge, as water has against glass.
struct Lip { @builtin(position) clip: vec4f, @location(0) dir: vec3f };
@vertex fn lip_vs(@builtin(vertex_index) i: u32) -> Lip {
  let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
  var o: Lip;
  o.clip = vec4f(p, 1.0, 1.0);
  let h = g.inv_view_proj * vec4f(p, 0.0, 1.0);
  o.dir = h.xyz - g.eye.xyz * h.w;
  return o;
}
@fragment fn lip_fs(v: Lip) -> @location(0) vec4f {
  let d = normalize(v.dir);
  let q = g.eye.xyz + d * (air_near() / max(dot(d, air_ahead()), 0.05));
  let e = (q.y - air_swell(q.xz)) / air_near();
  if (air_dry_any() && air_in_dry(q)) { return vec4f(0.0); }
  let dark = smoothstep(0.030, 0.0, abs(e + 0.006));
  let edge = smoothstep(0.007, 0.0, abs(e - 0.014));
  let c = g.deep.rgb * 0.9 * dark + (sky_color(vec3f(d.x, 0.4, d.z)) * 0.8) * edge;
  return vec4f(c, clamp(dark * 0.62 + edge * 0.5, 0.0, 0.9));
}
