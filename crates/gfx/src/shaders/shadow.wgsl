// The sun's view. After common.wgsl, atmos::AIR and solid.wgsl (for `place`).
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
