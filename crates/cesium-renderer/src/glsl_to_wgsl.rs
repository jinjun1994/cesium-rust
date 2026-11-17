//! Lightweight runtime GLSL-to-WGSL fragment shader transpiler for Cesium `CustomShader` and `Material` GLSL.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Computes a stable 64-bit hash key for caching compiled custom shader pipelines.
pub fn shader_key(glsl: &str) -> u64 {
    let mut h = DefaultHasher::new();
    glsl.hash(&mut h);
    h.finish()
}

/// Transpiles a Cesium GLSL fragment snippet (`fragmentMain` or standalone expression/body)
/// into a complete WGSL shader module compatible with `Renderer`'s `@group(0..2)` layouts.
pub fn transpile_fragment_glsl(glsl: &str) -> Result<String, String> {
    if glsl.trim().is_empty() {
        return Err("empty GLSL source".into());
    }
    let body = translate_glsl_body(glsl);
    let wgsl = format!(
        r#"struct GlobalUniform {{ projection:mat4x4<f32>, sun_direction_eye:vec4<f32>, viewport_exposure:vec4<f32>, sky_zenith_eye:vec4<f32>, eye_to_ecef_x:vec4<f32>, eye_to_ecef_y:vec4<f32>, eye_to_ecef_z:vec4<f32>, globe_limit_rect:vec4<f32>, globe_color_to_alpha:vec4<f32>, globe_base_color:vec4<f32>, globe_translucency:vec4<f32>, globe_translucency2:vec4<f32>, globe_imagery_adj:vec4<f32>, globe_imagery_adj2:vec4<f32>, shadow_matrix:mat4x4<f32>, shadow_params:vec4<f32> }};
struct ObjectUniform {{ model_view_relative:mat4x4<f32>, normal_col0:vec4<f32>, normal_col1:vec4<f32>, normal_col2:vec4<f32>, feature_params:vec4<u32>, screen_params:vec4<f32> }};
struct MaterialUniform {{ base_color:vec4<f32>, factors:vec4<f32>, emissive_normal:vec4<f32>, params:vec4<f32>, uv_sets:vec4<u32>, extras:vec4<u32>, secondary:vec4<f32>, pattern:vec4<f32> }};
@group(0) @binding(0) var<uniform> global:GlobalUniform;
@group(1) @binding(0) var<uniform> object:ObjectUniform;
@group(2) @binding(0) var<uniform> material:MaterialUniform;
struct VertexInput {{
 @location(0) position:vec3<f32>, @location(1) normal:vec3<f32>, @location(2) uv:vec2<f32>, @location(3) feature_id:u32,
 @location(4) uv1:vec2<f32>, @location(5) color:vec4<f32>, @location(6) tangent:vec4<f32>,
}};
struct VertexOutput {{
 @builtin(position) position:vec4<f32>, @location(0) normal:vec3<f32>, @location(1) eye_position:vec3<f32>,
 @location(2) @interpolate(flat) feature_id:u32, @location(3) uv:vec2<f32>, @location(4) uv1:vec2<f32>, @location(5) color:vec4<f32>,
}};
@vertex fn vs_main(v:VertexInput) -> VertexOutput {{
 var out:VertexOutput;
 let eye = object.model_view_relative * vec4<f32>(v.position, 1.0);
 out.position = global.projection * eye;
 out.eye_position = eye.xyz;
 out.normal = mat3x3<f32>(object.normal_col0.xyz, object.normal_col1.xyz, object.normal_col2.xyz) * v.normal;
 out.feature_id = v.feature_id;
 out.uv = v.uv;
 out.uv1 = v.uv1;
 out.color = v.color;
 return out;
}}
@fragment fn fs_custom(v:VertexOutput) -> @location(0) vec4<f32> {{
 let positionEC = v.eye_position;
 let normalEC = normalize(v.normal);
 let st = v.uv;
 var outColor = material.base_color;
{body}
 return vec4<f32>(outColor.rgb * global.viewport_exposure.z, outColor.a);
}}
"#
    );
    Ok(wgsl)
}

fn translate_glsl_body(glsl: &str) -> String {
    let mut lines = Vec::new();
    for raw in glsl.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed.starts_with("precision ")
            || trimmed.starts_with("uniform ")
            || trimmed.starts_with("in ")
            || trimmed.starts_with("out ")
            || trimmed.starts_with("varying ")
            || trimmed.starts_with("attribute ")
        {
            continue;
        }
        let mut s = raw.to_string();
        // Type constructors and variable declarations
        for (glsl_ty, wgsl_ty) in [
            ("vec4", "vec4<f32>"),
            ("vec3", "vec3<f32>"),
            ("vec2", "vec2<f32>"),
            ("ivec4", "vec4<i32>"),
            ("ivec3", "vec3<i32>"),
            ("ivec2", "vec2<i32>"),
            ("mat4", "mat4x4<f32>"),
            ("mat3", "mat3x3<f32>"),
        ] {
            s = replace_ident(&s, glsl_ty, wgsl_ty);
        }
        for (glsl_fn, wgsl_fn) in [
            ("atan", "atan2"),
            ("dFdx", "dpdx"),
            ("dFdy", "dpdy"),
            ("czm_frameNumber", "0.0"),
        ] {
            s = replace_ident(&s, glsl_fn, wgsl_fn);
        }
        // Convert C-style `float x = ...;` / `vec3<f32> x = ...;` local declarations to `var x: ... = ...;`
        let t = s.trim();
        let mut converted = s.clone();
        for (decl_ty, wgsl_decl) in [
            ("float ", "f32"),
            ("int ", "i32"),
            ("bool ", "bool"),
            ("vec4<f32> ", "vec4<f32>"),
            ("vec3<f32> ", "vec3<f32>"),
            ("vec2<f32> ", "vec2<f32>"),
        ] {
            if let Some(rest) = t.strip_prefix(decl_ty) {
                if let Some((name, init)) = rest.split_once('=') {
                    let name = name.trim();
                    if name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                        converted = format!(" var {name}: {wgsl_decl} ={init}");
                        break;
                    }
                }
            }
        }
        lines.push(converted);
    }
    lines.join("\n")
}

fn replace_ident(input: &str, from: &str, to: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if input[i..].starts_with(from) {
            let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let next_i = i + from.len();
            let next_ok = next_i >= bytes.len()
                || !(bytes[next_i].is_ascii_alphanumeric() || bytes[next_i] == b'_');
            if prev_ok && next_ok {
                out.push_str(to);
                i = next_i;
                continue;
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transpiles_custom_glsl_fragment() {
        let glsl = r#"
            uniform float time;
            float band = smoothstep(0.35, 0.38, st.y) * (1.0 - smoothstep(0.62, 0.65, st.y));
            vec3 stripe = vec3(0.5 + 0.5 * cos(st.y * 40.0));
            outColor = mix(vec4(0.08, 0.35, 0.85, 1.0), vec4(stripe, 1.0), band);
        "#;
        let wgsl = transpile_fragment_glsl(glsl).expect("transpile");
        assert!(wgsl.contains("var band: f32 ="));
        assert!(wgsl.contains("var stripe: vec3<f32> ="));
        assert!(wgsl.contains("@fragment fn fs_custom"));
        assert!(!wgsl.contains("uniform float time"));
    }
}
