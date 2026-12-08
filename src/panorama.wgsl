struct Motion {
    offset: vec2<f32>,
    scale: vec2<f32>,
    opacity: vec4<f32>,
}

@group(0) @binding(0) var photo: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(2) var<uniform> motion: Motion;

struct Vertex {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs(@builtin(vertex_index) index: u32) -> Vertex {
    let uv = array(vec2(0.0, 0.0), vec2(2.0, 0.0), vec2(0.0, 2.0))[index];
    return Vertex(vec4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}

@fragment
fn fs(vertex: Vertex) -> @location(0) vec4<f32> {
    let sample = textureSample(photo, linear_sampler, motion.offset + vertex.uv * motion.scale);
    return vec4(sample.rgb, motion.opacity.x);
}
