@group(0) @binding(0) var quadro: texture_2d<f32>;
@group(0) @binding(1) var filtro: sampler;

struct Vertice {
  @builtin(position) posicao: vec4f,
  @location(0) uv: vec2f,
}

// Um triângulo que cobre a área toda.
@vertex
fn vertice(@builtin(vertex_index) i: u32) -> Vertice {
  let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return Vertice(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}

@fragment
fn cor(v: Vertice) -> @location(0) vec4f {
  return vec4f(textureSample(quadro, filtro, v.uv).rgb, 1.0);
}
