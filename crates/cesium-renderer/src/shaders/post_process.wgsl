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
        let coc = clamp(abs(dist - params.dof_ao.x) / max(params.dof_ao.x * 0.5, 1.0), 0.0, 1.0) * params.dof_ao.y;
        if coc > 0.05 {
            var blur = col;
            let r = min(coc, 2.0) * 5.0 * texel;
            let r_in = r * 0.45;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>( r.x,  0.0), 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>(-r.x,  0.0), 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>( 0.0,  r.y), 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>( 0.0, -r.y), 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>( r.x,  r.y) * 0.7, 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>(-r.x,  r.y) * 0.7, 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>( r.x, -r.y) * 0.7, 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>(-r.x, -r.y) * 0.7, 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>( r_in.x,  0.0), 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>(-r_in.x,  0.0), 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>( 0.0,  r_in.y), 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>( 0.0, -r_in.y), 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>( r_in.x,  r_in.y) * 0.7, 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>(-r_in.x,  r_in.y) * 0.7, 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>( r_in.x, -r_in.y) * 0.7, 0.0).rgb;
            blur += textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>(-r_in.x, -r_in.y) * 0.7, 0.0).rgb;
            col = mix(col, blur / 17.0, clamp(coc, 0.0, 1.0));
        }
    }

    if (flag & 4u) != 0u {
        let center_d = textureLoad(depth_tex, px, 0);
        var occ = 0.0;
        if center_d > 0.000001 {
            let max_px = vec2<i32>(dims) - vec2<i32>(1);
            var offsets = array<vec2<i32>, 8>(
                vec2<i32>( 3,  0), vec2<i32>(-3,  0), vec2<i32>( 0,  3), vec2<i32>( 0, -3),
                vec2<i32>( 5,  5), vec2<i32>(-5,  5), vec2<i32>( 5, -5), vec2<i32>(-5, -5)
            );
            for (var i = 0u; i < 8u; i = i + 1u) {
                let sp = clamp(px + offsets[i], vec2<i32>(0), max_px);
                let sd = textureLoad(depth_tex, sp, 0);
                let diff = (sd - center_d) / max(center_d, 1e-5);
                if diff > 0.002 && diff < 0.25 {
                    occ += clamp(diff * 12.0, 0.0, 1.0);
                }
            }
            occ = clamp((occ / 8.0) * params.dof_ao.z, 0.0, 0.85);
        }
        let ao = 1.0 - occ;
        if (flag & 64u) != 0u {
            return vec4<f32>(vec3<f32>(ao), 1.0);
        }
        col *= ao;
    }

    if (flag & 128u) != 0u {
        let center_d = textureLoad(depth_tex, px, 0);
        if center_d > 0.000001 {
            let max_px = vec2<i32>(dims) - vec2<i32>(1);
            let rad = max(params.edl.y, 1.0);
            let r1 = i32(round(rad));
            let r2 = i32(round(rad * 2.0));
            var edl_offsets = array<vec2<i32>, 8>(
                vec2<i32>( r1,   0), vec2<i32>(-r1,   0), vec2<i32>(  0,  r1), vec2<i32>(  0, -r1),
                vec2<i32>( r2,  r2), vec2<i32>(-r2,  r2), vec2<i32>( r2, -r2), vec2<i32>(-r2, -r2)
            );
            let log_c = log2(params.dof_ao.w / center_d);
            var resp = 0.0;
            for (var i = 0u; i < 8u; i = i + 1u) {
                let sp = clamp(px + edl_offsets[i], vec2<i32>(0), max_px);
                let sd = textureLoad(depth_tex, sp, 0);
                if sd > 0.000001 {
                    let log_n = log2(params.dof_ao.w / sd);
                    resp += max(0.0, log_c - log_n);
                }
            }
            resp = resp / 8.0;
            let shade = exp(-resp * params.edl.x * 300.0);
            col *= clamp(shade, 0.0, 1.0);
        }
    }

    if (flag & 1u) != 0u {
        var glow = vec3<f32>(0.0);
        var wsum = 0.0;
        let step = 4.5 * texel;
        for (var x = -2; x <= 2; x = x + 1) {
            for (var y = -2; y <= 2; y = y + 1) {
                let d2 = f32(x * x + y * y);
                let w = exp(-d2 * 0.28);
                let s = textureSampleLevel(color_tex, post_sampler, v.uv + vec2<f32>(f32(x), f32(y)) * step, 0.0).rgb;
                let lum = dot(s, vec3<f32>(0.2126, 0.7152, 0.0722));
                glow += s * smoothstep(params.bloom_bw.y - 0.15, params.bloom_bw.y + 0.25, lum) * w;
                wsum += w;
            }
        }
        col += (glow / max(wsum, 1e-4)) * params.bloom_bw.x;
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
        var avg = vec3<f32>(0.0);
        for (var i = 0; i < 16; i = i + 1) {
            for (var j = 0; j < 16; j = j + 1) {
                let sample_uv = clamp(integral_pos + texel * vec2<f32>(f32(i), f32(j)), vec2<f32>(0.0), vec2<f32>(1.0));
                avg += textureSampleLevel(color_tex, post_sampler, sample_uv, 0.0).rgb;
            }
        }
        col = avg / 256.0;
    }

    return vec4<f32>(col, 1.0);
}

@fragment fn fs_class_composite(v: PostOut) -> @location(0) vec4<f32> {
    let p = vec2<i32>(v.clip.xy);
    let d = textureLoad(depth_tex, p, 0);
    if d <= 0.0 {
        discard;
    }
    let c = textureLoad(color_tex, p, 0);
    if c.a <= 0.001 {
        discard;
    }
    let a = clamp(c.a, 0.0, 1.0);
    return vec4<f32>(c.rgb / max(c.a, 0.001), a);
}
