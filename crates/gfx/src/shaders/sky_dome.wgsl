struct Dome { @builtin(position) clip: vec4f, @location(0) dir: vec3f };
@vertex fn vs(@builtin(vertex_index) i: u32) -> Dome {
  let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
  var o: Dome;
  o.clip = vec4f(p, 0.0, 1.0);
  let h = g.inv_view_proj * vec4f(p, 0.0, 1.0);
  o.dir = h.xyz - g.eye.xyz * h.w;
  return o;
}
@fragment fn fs(v: Dome) -> @location(0) vec4f {
  let d = normalize(v.dir);
  let grain = textureLoad(noise_tex, vec2i(v.clip.xy) & vec2i(255), 0).b;
  if (air_lens_under(d)) {
    var way = 4000.0;
    if (g.counts.w > 0.5) { way -= air_dry_way(d, way); }
    return vec4f(air_diver(vec3f(0.0), d, way), 1.0);
  }
  return vec4f(sky_all(d, 1.0, grain) * (1.0 + (grain - 0.5) * 0.012), 1.0);
}
