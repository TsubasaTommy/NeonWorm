struct Uniforms {
    num_bars: f32,
    bar_width: f32,
    bar_gap: f32,
    lerp_t: f32,
    color_base: vec4<f32>,
    color_peak: vec4<f32>,
    time: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

struct VertexInput {
    @location(0) position: vec2<f32>,
};

struct InstanceInput {
    @location(1) height_prev: f32,
    @location(2) height_curr: f32,
    @location(3) bar_index: f32,
    @location(4) _padding: f32,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) bar_height: f32,
};

@vertex
fn vs_main(vert: VertexInput, inst: InstanceInput) -> VertexOutput {
    var out: VertexOutput;

    // GPU-side linear interpolation between DSP frames
    let height = mix(inst.height_prev, inst.height_curr, u.lerp_t);

    // Bar layout: evenly distributed across screen width
    let total_bar_width = 2.0 / u.num_bars;
    let actual_width = total_bar_width * (1.0 - u.bar_gap);
    let x_offset = -1.0 + inst.bar_index * total_bar_width + total_bar_width * u.bar_gap * 0.5;

    let x = x_offset + vert.position.x * actual_width;
    let y = -1.0 + vert.position.y * height * 2.0;

    out.clip_position = vec4<f32>(x, y, 0.0, 1.0);
    out.uv = vec2<f32>(vert.position.x, vert.position.y);
    out.bar_height = height;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Gradient from base (bottom) to peak (top)
    let color = mix(u.color_base, u.color_peak, in.uv.y);

    // Neon glow effect: brighten near the top
    let glow = smoothstep(0.7, 1.0, in.uv.y) * 0.4 * in.bar_height;

    return color + vec4<f32>(glow, glow * 0.6, glow * 0.2, 0.0);
}
