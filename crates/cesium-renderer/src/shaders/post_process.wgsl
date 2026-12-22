struct PostUniform {
    flags: vec4<u32>,
    bloom_bw: vec4<f32>,
    dof_ao: vec4<f32>,
    fog_color: vec4<f32>,
    edl: vec4<f32>,
    fog_by_distance: vec4<f32>,
};

@group(0) @binding(0) var color_tex: texture_2d<f32>;
@group(0) @binding(1) var depth_tex: texture_depth_2d;
@group(0) @binding(2) var post_sampler: sampler;
@group(0) @binding(3) var<uniform> params: PostUniform;
@group(0) @binding(4) var edl_depth_tex: texture_depth_2d;
@group(0) @binding(5) var class_count_tex: texture_2d<f32>;

struct PostOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex fn vs_post(@builtin(vertex_index) vid: u32) -> PostOut {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let p = pos[vid];
    let uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return PostOut(vec4<f32>(p, 0.0, 1.0), uv);
}

fn eye_distance(px: vec2<i32>) -> f32 {
    let d = textureLoad(depth_tex, px, 0);
    if d <= 0.000001 {
        return 1e9;
    }
    return params.dof_ao.w / d;
}

@fragment fn fs_post(v: PostOut) -> @location(0) vec4<f32> {
    let dims = vec2<f32>(f32(max(params.flags.y, 1u)), f32(max(params.flags.z, 1u)));
    let texel = 1.0 / dims;
    let px = clamp(vec2<i32>(v.uv * dims), vec2<i32>(0), vec2<i32>(dims) - vec2<i32>(1));
    var col = textureSampleLevel(color_tex, post_sampler, v.uv, 0.0).rgb;
    let flag = params.flags.x;

    if (flag & 2u) != 0u {
        let dist = eye_distance(px);
        let d_rel = abs(dist - params.dof_ao.x) / max(params.dof_ao.x, 1.0);
        let coc = smoothstep(0.0, max(params.dof_ao.y, 0.01), d_rel);
        if coc > 0.02 {
            var blur = vec3<f32>(0.0);
            var wsum = 0.0;
            let ign = fract(52.9829189 * fract(dot(vec2<f32>(px), vec2<f32>(0.06711056, 0.00583715))));
            let ang = ign * 6.2831853;
            let ca = cos(ang);
            let sa = sin(ang);
            let step = min(coc, 1.0) * 21.0 * texel;
            var disc = array<vec2<f32>, 12>(
                vec2<f32>( 0.000,  0.000),
                vec2<f32>( 0.350,  0.100),
                vec2<f32>(-0.260,  0.310),
                vec2<f32>( 0.050, -0.450),
                vec2<f32>( 0.620, -0.210),
                vec2<f32>(-0.660, -0.280),
                vec2<f32>( 0.280,  0.680),
                vec2<f32>(-0.420,  0.640),
                vec2<f32>( 0.880,  0.320),
                vec2<f32>(-0.920,  0.150),
                vec2<f32>( 0.480, -0.820),
                vec2<f32>(-0.550, -0.790)
            );
            for (var i = 0u; i < 12u; i = i + 1u) {
                let p = disc[i];
                let d2 = dot(p, p);
                let w = exp(-d2 * 1.4);
                let rx = p.x * ca - p.y * sa;
                let ry = p.x * sa + p.y * ca;
                blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>(rx, ry) * step, 0.0).rgb * w;
                wsum += w;
            }
            col = mix(col, blur / max(wsum, 1e-4), clamp(coc, 0.0, 1.0));
        }
    }

    if (flag & 4u) != 0u {
        let center_d = textureLoad(depth_tex, px, 0);
        var occ = 0.0;
        if center_d > 0.000001 {
            let max_px = vec2<i32>(dims) - vec2<i32>(1);
            var offsets = array<vec2<i32>, 8>(
                vec2<i32>( 2,  0), vec2<i32>(-2,  0), vec2<i32>( 0,  2), vec2<i32>( 0, -2),
                vec2<i32>( 4,  4), vec2<i32>(-4,  4), vec2<i32>( 4, -4), vec2<i32>(-4, -4)
            );
            let z_c = params.dof_ao.w / center_d;
            for (var i = 0u; i < 8u; i = i + 1u) {
                let sp = clamp(px + offsets[i], vec2<i32>(0), max_px);
                let sd = textureLoad(depth_tex, sp, 0);
                if sd > 0.000001 {
                    let z_s = params.dof_ao.w / sd;
                    let dz = z_c - z_s;
                    // Cap occlusion reach in physical eye-space meters (matching CesiumJS lengthCap)
                    // so foreground pipes do not cast dark outline halos onto distant walls.
                    if dz > 0.025 && dz < 0.40 {
                        let range_fade = 1.0 - smoothstep(0.12, 0.40, dz);
                        occ += clamp(dz / 0.26, 0.0, 1.0) * range_fade;
                    }
                }
            }
            occ = clamp((occ / 8.0) * params.dof_ao.z, 0.0, 0.60);
        }
        let ao = 1.0 - occ;
        if (flag & 64u) != 0u {
            return vec4<f32>(vec3<f32>(ao), 1.0);
        }
        col *= ao;
    }

    if (flag & 128u) != 0u {
        let pt_d = textureLoad(edl_depth_tex, px, 0);
        if pt_d > 0.000001 {
            let max_px = vec2<i32>(dims) - vec2<i32>(1);
            let rad = max(params.edl.y, 1.0);
            let r1 = i32(round(rad));
            let r2 = i32(round(rad * 2.0));
            var edl_offsets = array<vec2<i32>, 8>(
                vec2<i32>( r1,   0), vec2<i32>(-r1,   0), vec2<i32>(  0,  r1), vec2<i32>(  0, -r1),
                vec2<i32>( r2,  r2), vec2<i32>(-r2,  r2), vec2<i32>( r2, -r2), vec2<i32>(-r2, -r2)
            );
            let log_c = log2(params.dof_ao.w / pt_d);
            var resp = 0.0;
            for (var i = 0u; i < 8u; i = i + 1u) {
                let sp = clamp(px + edl_offsets[i], vec2<i32>(0), max_px);
                let sd = textureLoad(edl_depth_tex, sp, 0);
                if sd > 0.000001 {
                    let log_n = log2(params.dof_ao.w / sd);
                    resp += max(0.0, log_n - log_c);
                } else {
                    resp += 0.015;
                }
            }
            resp = resp / 8.0;
            let shade = exp(-resp * params.edl.x * 300.0);
            col *= clamp(shade, 0.0, 1.0);
        }
    }

    if (flag & 1u) != 0u {
        var glow_srgb = vec3<f32>(0.0);
        var wsum = 0.0;
        let step = 13.5 * texel;
        let lo = vec3<f32>(params.bloom_bw.y - 0.04);
        let hi = vec3<f32>(params.bloom_bw.y + 0.24);
        for (var x = -1; x <= 1; x = x + 1) {
            for (var y = -1; y <= 1; y = y + 1) {
                let d2 = f32(x * x + y * y);
                let w = exp(-d2 * 0.55);
                let s = textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>(f32(x), f32(y)) * step, 0.0).rgb;
                let s_srgb = pow(max(s, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
                let hp = s_srgb * smoothstep(lo, hi, s_srgb);
                glow_srgb += hp * w;
                wsum += w;
            }
        }
        let col_srgb = pow(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / 2.2));
        let comp_srgb = clamp(col_srgb + (glow_srgb / max(wsum, 1e-4)) * params.bloom_bw.x * 0.65, vec3<f32>(0.0), vec3<f32>(1.0));
        col = pow(comp_srgb, vec3<f32>(2.2));
    }

    if (flag & 8u) != 0u {
        let d = textureLoad(depth_tex, px, 0);
        var f = 0.0;
        if params.fog_by_distance.z > params.fog_by_distance.x {
            if d > 0.000001 {
                let dist = params.dof_ao.w / d;
                let t = clamp((dist - params.fog_by_distance.x) / (params.fog_by_distance.z - params.fog_by_distance.x), 0.0, 1.0);
                f = mix(params.fog_by_distance.y, params.fog_by_distance.w, t);
            } else {
                f = params.fog_by_distance.w;
            }
        } else if d > 0.000001 {
            let dist = params.dof_ao.w / d;
            f = 1.0 - exp(-pow(dist * params.fog_color.w, 2.0));
        }
        col = mix(col, params.fog_color.rgb, clamp(f, 0.0, 1.0));
    }

    if (flag & 16u) != 0u {
        let lum = dot(col, vec3<f32>(0.299, 0.587, 0.114));
        let g = max(params.bloom_bw.z, 2.0);
        let q = floor(lum * g + 0.5) / g;
        col = vec3<f32>(q);
    }

    if (flag & 32u) != 0u {
        col = clamp(col + vec3<f32>(params.bloom_bw.w), vec3<f32>(0.0), vec3<f32>(1.0));
    }

    if (flag & 256u) != 0u {
        let block = f32(max(params.flags.w, 1u));
        let block_uv = block * texel;
        let integral_pos = floor(v.uv / block_uv) * block_uv;
        let sub = block_uv * 0.25;
        var avg = vec3<f32>(0.0);
        for (var i = 0; i < 4; i = i + 1) {
            for (var j = 0; j < 4; j = j + 1) {
                let sample_uv = clamp(integral_pos + sub * vec2<f32>(f32(i) + 0.5, f32(j) + 0.5), vec2<f32>(0.0), vec2<f32>(1.0));
                avg += textureSampleLevel(color_tex, post_sampler, sample_uv, 0.0).rgb;
            }
        }
        col = avg / 16.0;
    }

    if (flag & 512u) != 0u {
        let aspect = dims.x / max(dims.y, 1.0);
        let intensity = params.edl.z;
        let halo_w = max(params.edl.w, 0.05);
        let d_center = (v.uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
        let r = length(d_center);
        let r_ell = length(vec2<f32>(d_center.x * 0.55, d_center.y * 1.15));
        let ang = atan2(d_center.y, d_center.x);
        let rays = 0.45 + 0.30 * sin(ang * 48.0) + 0.25 * cos(ang * 73.0);
        let center_s = textureSampleLevel(color_tex, post_sampler, vec2<f32>(0.5), 0.0).rgb;
        let center_lum = max(dot(center_s, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.25);
        let halo_r = exp(-pow((r_ell - halo_w * 0.84) / 0.012, 2.0));
        let halo_g = exp(-pow((r_ell - halo_w * 0.81) / 0.012, 2.0));
        let halo_b = exp(-pow((r_ell - halo_w * 0.78) / 0.012, 2.0));
        let halo = vec3<f32>(halo_r * 1.1, halo_g * 0.85, halo_b * 1.05) * 0.07 * smoothstep(0.55, 0.24, r_ell);
        let inner_ring = exp(-pow((r - 0.175) / 0.042, 2.0)) * vec3<f32>(0.20, 0.72, 1.0) * 1.15
            + exp(-pow((r - 0.215) / 0.022, 2.0)) * vec3<f32>(0.45, 0.25, 1.0) * 0.55;
        let core = exp(-r * 5.8) * vec3<f32>(0.75, 0.94, 1.0) * 3.1 * smoothstep(0.45, 0.08, r);
        let chroma = vec3<f32>(
            0.55 + 0.22 * sin(ang * 3.0),
            0.70 + 0.20 * sin(ang * 3.0 + 2.1),
            0.82 + 0.18 * sin(ang * 3.0 + 4.2),
        );
        let glow = exp(-r_ell * r_ell * 4.8) * smoothstep(0.66, 0.14, r_ell) * rays * chroma * 0.48;
        let g1 = exp(-dot(d_center - vec2<f32>(-0.165, -0.14), d_center - vec2<f32>(-0.165, -0.14)) / 0.0014)
            * vec3<f32>(1.0, 0.94, 0.70) * 1.1;
        let g2 = exp(-dot(d_center - vec2<f32>(0.155, 0.13), d_center - vec2<f32>(0.155, 0.13)) / 0.0016)
            * vec3<f32>(0.28, 0.85, 1.0) * 0.75;
        col += (halo + inner_ring + core + glow + g1 + g2) * center_lum * intensity;
    }

    return vec4<f32>(col, 1.0);
}

@fragment fn fs_class_composite(v: PostOut) -> @location(0) vec4<f32> {
    let p = vec2<i32>(v.clip.xy);
    let d = textureLoad(depth_tex, p, 0);
    if d <= 0.0 {
        discard;
    }
    let cnt = round(textureLoad(class_count_tex, p, 0).r);
    if cnt < 1.0 {
        discard;
    }
    let c = textureLoad(color_tex, p, 0);
    if c.a <= 0.001 {
        discard;
    }
    let a = clamp(c.a / cnt, 0.0, 1.0);
    return vec4<f32>(max(c.rgb, vec3<f32>(0.0)) / max(c.a, 0.001), a);
}
