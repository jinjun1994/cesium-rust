struct GlobalUniform {
    projection: mat4x4<f32>,
    sun_direction_eye: vec4<f32>,
    viewport_exposure: vec4<f32>,
    sky_zenith_eye: vec4<f32>,
    eye_to_ecef_x: vec4<f32>,
    eye_to_ecef_y: vec4<f32>,
    eye_to_ecef_z: vec4<f32>,
    globe_limit_rect: vec4<f32>,
    globe_color_to_alpha: vec4<f32>,
    globe_base_color: vec4<f32>,
    globe_translucency: vec4<f32>,
    globe_translucency2: vec4<f32>,
    globe_imagery_adj: vec4<f32>,
    globe_imagery_adj2: vec4<f32>,
    shadow_matrix: mat4x4<f32>,
    shadow_params: vec4<f32>,
    clipping_params: vec4<f32>,
    clipping_edge_style: vec4<f32>,
    clipping_planes: array<vec4<f32>, 32>,
    drape_rect: vec4<f32>,
    sky_shift: vec4<f32>,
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
    let px = max(abs(global.projection[0][0]), 0.001);
    let py = max(abs(global.projection[1][1]), 0.001);
    let ray = normalize(vec3<f32>(v.ndc.x / px, v.ndc.y / py, -1.0));
    let zenith = normalize(global.sky_zenith_eye.xyz);
    let sun_dir = normalize(global.sun_direction_eye.xyz);
    let alt = global.sky_zenith_eye.w;
    let alt_fade = 1.0 - smoothstep(10000.0, 250000.0, alt);

    let earth_r = 6378137.0;
    let c_eye = -zenith * (earth_r + alt);
    let t_closest = dot(c_eye, ray);
    if global.globe_translucency.x > 0.5 && global.globe_base_color.a > 0.004 && t_closest > 0.0 && length(ray * t_closest - c_eye) < earth_r {
        return vec4<f32>(global.globe_base_color.rgb * global.viewport_exposure.z, 1.0);
    }

    var sky = vec3<f32>(0.0);
    if alt_fade > 0.001 && global.viewport_exposure.w >= 0.0 {
        let elev = clamp(dot(ray, zenith), -0.2, 1.0);
        let horizon_t = exp(-max(elev, 0.0) * 4.5);
        let zenith_col = vec3<f32>(0.055, 0.175, 0.44);
        let horizon_col = vec3<f32>(0.58, 0.86, 0.92);
        let sun_glow = pow(max(dot(ray, sun_dir), 0.0), 40.0) * vec3<f32>(0.04, 0.03, 0.02);
        let globe_hidden = (u32(global.globe_imagery_adj2.y + 0.5) & 4u) != 0u;
        let haze_col = select(vec3<f32>(0.282, 0.329, 0.369), vec3<f32>(1.0, 1.0, 1.0), globe_hidden);
        let sky_above = mix(zenith_col, horizon_col, horizon_t) + sun_glow;
        let ground_blend = smoothstep(-0.05, -0.25, dot(ray, zenith));
        let day_fade = select(1.0, smoothstep(-0.18, 0.06, dot(zenith, sun_dir)), (u32(global.globe_imagery_adj2.y + 0.5) & 1u) != 0u);
        sky += mix(sky_above, haze_col, ground_blend) * alt_fade * day_fade;
    }

    let space_fade = smoothstep(40000.0, 280000.0, alt);
    if space_fade > 0.001 && global.viewport_exposure.w >= 0.0 {
        let cam_ecef = vec3<f32>(global.eye_to_ecef_x.w, global.eye_to_ecef_y.w, global.eye_to_ecef_z.w);
        let c_eye = -vec3<f32>(
            dot(global.eye_to_ecef_x.xyz, cam_ecef),
            dot(global.eye_to_ecef_y.xyz, cam_ecef),
            dot(global.eye_to_ecef_z.xyz, cam_ecef),
        );
        let t_closest = dot(c_eye, ray);
        if t_closest > 0.0 {
            let closest_vec = ray * t_closest - c_eye;
            let b = length(closest_vec);
            let limb_n = closest_vec / max(b, 1.0);
            let limb_ecef = global.eye_to_ecef_x.xyz * limb_n.x
                + global.eye_to_ecef_y.xyz * limb_n.y
                + global.eye_to_ecef_z.xyz * limb_n.z;
            let earth_r = 6378137.0 / sqrt(max(
                limb_ecef.x * limb_ecef.x
                    + limb_ecef.y * limb_ecef.y
                    + limb_ecef.z * limb_ecef.z * 1.0067395,
                0.5,
            ));
            let high_alt = smoothstep(4500000.0, 6500000.0, global.sky_zenith_eye.w);
            let max_limb = mix(72000.0, 56000.0, high_alt);
            let scale_h = mix(14500.0, 10000.0, high_alt);
            let limb_gain = mix(12.5, 7.5, high_alt);
            let limb_alt = b - earth_r;
            if limb_alt > -24000.0 && limb_alt < max_limb {
                let h_pos = max(limb_alt, 0.0);
                let limb_t = exp(-h_pos / scale_h) * (1.0 - smoothstep(max_limb * 0.45, max_limb, limb_alt));
                let enable_lighting = (u32(global.globe_imagery_adj2.y + 0.5) & 1u) != 0u;
                let sun_lit = select(1.0, smoothstep(-0.30, 0.30, dot(limb_n, sun_dir)), enable_lighting);
                let tau = limb_t * limb_gain * sun_lit;
                let rayleigh = vec3<f32>(0.16, 0.42, 1.00);
                let limb_col = (vec3<f32>(1.0) - exp(-tau * rayleigh)) * vec3<f32>(0.92, 0.93, 0.95);
                sky += limb_col * space_fade;
            }
        }
    }

    let sh = global.sky_shift.xyz;
    if abs(sh.x) + abs(sh.y) + abs(sh.z) > 0.0001 {
        let srgb = pow(max(sky, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
        let k = vec4<f32>(0.0, -1.0 / 3.0, 2.0 / 3.0, -1.0);
        let p = mix(vec4<f32>(srgb.bg, k.wz), vec4<f32>(srgb.gb, k.xy), step(srgb.b, srgb.g));
        let q = mix(vec4<f32>(p.xyw, srgb.r), vec4<f32>(srgb.r, p.yzx), step(p.x, srgb.r));
        let d = q.x - min(q.w, q.y);
        let e = 1.0e-10;
        let hue = fract(abs(q.z + (q.w - q.y) / (6.0 * d + e)) + sh.x);
        let sat = clamp(d / (q.x + e) + sh.y, 0.0, 1.0);
        let bri = clamp(q.x + sh.z, 0.0, 1.0);
        let k2 = vec4<f32>(1.0, 2.0 / 3.0, 1.0 / 3.0, 3.0);
        let p2 = abs(fract(vec3<f32>(hue) + k2.xyz) * 6.0 - vec3<f32>(k2.w));
        let srgb2 = bri * mix(vec3<f32>(k2.x), clamp(p2 - vec3<f32>(k2.x), vec3<f32>(0.0), vec3<f32>(1.0)), sat);
        sky = pow(max(srgb2, vec3<f32>(0.0)), vec3<f32>(2.2));
    }

    return vec4<f32>(sky * global.viewport_exposure.z, 1.0);
}
