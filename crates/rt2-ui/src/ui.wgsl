struct Globals {
    size: vec2<f32>,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;

struct VertexIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
}

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    var out: VertexOut;
    let ndc = vec2<f32>(v.pos.x / globals.size.x * 2.0 - 1.0, 1.0 - v.pos.y / globals.size.y * 2.0);
    out.position = vec4<f32>(ndc, 0.0, 1.0);
    out.uv = v.uv;
    out.color = v.color;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let t = textureSample(atlas, atlas_sampler, in.uv);
    // A negative alpha marks a monochrome image (`Kind::MonoImage`): the vertex colour lit by
    // the image's brightness, as a phosphor is; dark parts are unlit, so what is behind shows
    // through. The alpha is the colour's, negated.
    if (in.color.a < 0.0) {
        let l = dot(t.rgb, vec3<f32>(0.299, 0.587, 0.114));
        let lit = pow(smoothstep(0.04, 0.96, l), 0.85) * 0.8;
        return vec4<f32>(in.color.rgb, t.a * lit * -in.color.a);
    }
    return t * in.color;
}
