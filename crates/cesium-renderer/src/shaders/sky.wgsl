struct GlobalUniform {
    projection: mat4x4<f32>,
    sun_direction_eye: vec4<f32>,
    viewport_exposure: vec4<f32>,
    sky_zenith_eye: vec4<f32>,
};
@group(0) @binding(0) var<uniform> global: GlobalUniform;

struct SkyOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex fn vs_sky(@builtin(vertex_index) vid: u32) -> SkyOut {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let p = pos[vid];
    return SkyOut(vec4<f32>(p, 0.0, 1.0), p);
}

@fragment fn fs_sky(v: SkyOut) -> @location(0) vec4<f32> {
    let alt_fade = 1.0 - smoothstep(10000.0, 250000.0, global.sky_zenith_eye.w);
    if alt_fade <= 0.001 {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let px = max(abs(global.projection[0][0]), 0.001);
    let py = max(abs(global.projection[1][1]), 0.001);
    let ray = normalize(vec3<f32>(v.ndc.x / px, v.ndc.y / py, -1.0));
    let zenith = normalize(global.sky_zenith_eye.xyz);
    let elev = clamp(dot(ray, zenith), -0.2, 1.0);
    let horizon_t = pow(clamp(1.0 - max(elev, 0.0) * 1.45, 0.0, 1.0), 2.2);
    let zenith_col = vec3<f32>(0.18, 0.43, 0.78);
    let horizon_col = vec3<f32>(0.72, 0.85, 0.96);
    let sun_dir = normalize(global.sun_direction_eye.xyz);
    let sun_glow = pow(max(dot(ray, sun_dir), 0.0), 20.0) * vec3<f32>(0.16, 0.14, 0.10);
    let sky = (mix(zenith_col, horizon_col, horizon_t) + sun_glow) * alt_fade;
    return vec4<f32>(sky * global.viewport_exposure.z, 1.0);
}
