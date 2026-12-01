// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) fill: vec4<f32>,
    @location(3) gradient_vector: vec2<f32>,
    @location(4) @interpolate(flat) gradient: vec3<u32>,
}

@vertex fn vs_main(@location(0) position: vec2<f32>, @location(1) uv: vec2<f32>,
                   @location(2) color: vec4<f32>, @location(3) fill: vec4<f32>,
                   @location(4) gradient_vector: vec2<f32>, @location(5) gradient: vec3<u32>) -> VertexOut {
    return VertexOut(vec4(position, 0.0, 1.0), uv, color, fill, gradient_vector, gradient);
}

@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;

@group(0) @binding(2) var<uniform> texture_mode: u32;
@group(1) @binding(0) var fill_mask: texture_2d<f32>;

struct Stop { color:vec4<f32>, data:vec4<f32> }
@group(2) @binding(0) var<storage,read> stops:array<Stop>;

fn gradient_color(input:VertexOut) -> vec4<f32> {
    let count=input.gradient.y;
    if count == 0u {return vec4(1.0);}
    let t=clamp(select(input.gradient_vector.x,length(input.gradient_vector),input.gradient.z != 0u),0.0,1.0);
    var prev=stops[input.gradient.x];
    for(var i=1u;i<count;i++) {
        let next=stops[input.gradient.x+i];
        if t<=next.data.x {
            return mix(prev.color,next.color,clamp((t-prev.data.x)/max(next.data.x-prev.data.x,1e-8),0.0,1.0));
        }
        prev=next;
    }
    return prev.color;
}

@fragment fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    var color = textureSample(image, linear_sampler, input.uv);
    if texture_mode == 1u { color.a = 1.0; }
    if texture_mode == 2u { color = vec4(1.0,1.0,1.0,color.r); }
    if input.fill.w >= 0.0 {
        let mask = textureSampleLevel(fill_mask, linear_sampler, input.uv, 0.0);
        let horizontal = select(input.uv.x, 1.0-input.uv.x, input.fill.w == 1.0);
        let vertical = select(input.uv.y, 1.0-input.uv.y, input.fill.w == 2.0);
        let coord = select(horizontal, vertical, input.fill.w >= 2.0);
        let start = min(input.fill.y,input.fill.z);
        let span = abs(input.fill.z-input.fill.y);
        let edge = start + input.fill.x * span;
        if coord > start && coord < min(edge,start+span) {
            let glow = pow(max(0.0,1.0-(edge-coord)/span),5.0);
            color += mask + glow * mask * mask + vec4(pow(glow,20.0)*0.6*mask.a);
        }
    }
    return color * input.color * gradient_color(input);
}
