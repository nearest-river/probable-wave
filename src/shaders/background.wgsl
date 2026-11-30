
struct Background {
  color: vec4<f32>,
  vertices: array<vec4<f32>,8>,
};

@group(0) @binding(0)
var<uniform> background: Background;

const INDICES: array<u32,24>=array<u32,24>(
  0u, 4u, 1u,  1u, 4u, 5u, // top
  1u, 5u, 2u,  2u, 5u, 6u, // right
  2u, 6u, 3u,  3u, 6u, 7u, // bottom
  3u, 7u, 0u,  0u, 7u, 4u, // left
);

@vertex
fn vs_main(@builtin(vertex_index) i: u32)-> @builtin(position) vec4<f32> {
  return vec4(background.vertices[INDICES[i]].xy,0.0,1.0);
}

@fragment
fn fs_main()-> @location(0) vec4<f32> {
  return background.color;
}

