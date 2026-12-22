//! Strict, bounded binary containers and an explicitly limited static GLB decoder.
use base64::Engine;
use glam::{DMat4, DVec3, Vec3};
use serde_json::Value;
use std::{io::Cursor, sync::Arc};
use thiserror::Error;

mod pnts;
mod pnts_draco;
pub mod gltf_for_each;
pub mod gltf_pipeline;
pub mod meshopt;
pub use gltf_for_each::*;
pub use gltf_pipeline::*;
pub use pnts::{decode_point_cloud, parse_pnts, Pnts, PointCloud, PointVertex, PositionEncoding};

#[derive(Clone, Debug)]
pub struct DecodeLimits {
    pub max_input_bytes: usize,
    pub max_decoded_bytes: usize,
    pub max_vertices: usize,
    pub max_indices: usize,
    pub max_nodes: usize,
    pub max_depth: usize,
    pub max_images: usize,
    pub max_image_dimension: u32,
}
impl Default for DecodeLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 64 * 1024 * 1024,
            max_decoded_bytes: 512 * 1024 * 1024,
            max_vertices: 4_000_000,
            max_indices: 12_000_000,
            max_nodes: 100_000,
            max_depth: 64,
            max_images: 256,
            max_image_dimension: 4096,
        }
    }
}
#[derive(Debug, Error)]
pub enum DecodeError {
    #[error("truncated or invalid range at byte {0}")]
    Range(usize),
    #[error("integer overflow")]
    Overflow,
    #[error("resource limit exceeded: {0}")]
    Limit(&'static str),
    #[error("invalid asset: {0}")]
    Invalid(String),
    #[error("unsupported capability: {0}")]
    Unsupported(String),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Gltf(#[from] gltf::Error),
}
fn invalid(s: &str) -> DecodeError {
    DecodeError::Invalid(s.into())
}
pub fn checked_range(data: &[u8], offset: usize, length: usize) -> Result<&[u8], DecodeError> {
    let end = offset.checked_add(length).ok_or(DecodeError::Overflow)?;
    data.get(offset..end).ok_or(DecodeError::Range(offset))
}
fn u32_at(data: &[u8], offset: usize) -> Result<u32, DecodeError> {
    let b = checked_range(data, offset, 4)?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
pub fn check_input(data: &[u8], limits: &DecodeLimits) -> Result<(), DecodeError> {
    if data.len() > limits.max_input_bytes {
        return Err(DecodeError::Limit("input bytes"));
    }
    Ok(())
}
fn json_section(bytes: &[u8]) -> Result<Value, DecodeError> {
    if bytes.is_empty() {
        Ok(Value::Object(Default::default()))
    } else {
        Ok(serde_json::from_slice(bytes)?)
    }
}
fn finite_vec3(value: &Value) -> Result<DVec3, DecodeError> {
    let a = value
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or_else(|| invalid("expected vec3"))?;
    let mut out = [0.0; 3];
    for (o, v) in out.iter_mut().zip(a) {
        *o = v
            .as_f64()
            .filter(|v| v.is_finite())
            .ok_or_else(|| invalid("non-finite vec3"))?;
    }
    Ok(DVec3::from_array(out))
}

// Estimate the retained heap footprint of the decoded metadata tree. This
// covers values, array elements, object keys and strings, but not allocator or
// transient parser overhead.
fn metadata_footprint(value: &Value) -> Result<usize, DecodeError> {
    fn add(total: &mut usize, n: usize) -> Result<(), DecodeError> {
        *total = total.checked_add(n).ok_or(DecodeError::Overflow)?;
        Ok(())
    }
    let mut total = 0;
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        add(&mut total, std::mem::size_of::<Value>())?;
        match value {
            Value::String(s) => add(&mut total, s.len())?,
            Value::Array(values) => pending.extend(values),
            Value::Object(values) => {
                for (key, value) in values {
                    add(&mut total, std::mem::size_of::<String>())?;
                    add(&mut total, key.len())?;
                    pending.push(value);
                }
            }
            _ => {}
        }
    }
    Ok(total)
}

/// Materialize binary Batch Table properties into per-feature JSON values.
fn decode_batch_table(
    mut table: Value,
    binary: &[u8],
    count: usize,
    limits: &DecodeLimits,
) -> Result<Value, DecodeError> {
    let properties = table
        .as_object_mut()
        .ok_or_else(|| invalid("batch table object"))?;
    let mut decoded_size = 0usize;
    for (key, property) in properties.iter_mut() {
        if key == "HIERARCHY" || key == "extensions" || key == "extras" {
            continue;
        }
        if let Some(values) = property.as_array() {
            if values.len() != count {
                // Ignore mismatched custom properties or hierarchy arrays instead of failing the tile
                continue;
            }
            continue;
        }
        let Some(descriptor) = property.as_object() else {
            continue;
        };
        let Some(offset) = descriptor.get("byteOffset").and_then(Value::as_u64) else {
            continue;
        };
        let offset = usize::try_from(offset).map_err(|_| DecodeError::Overflow)?;
        let component = descriptor
            .get("componentType")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("batch property componentType"))?;
        let size = match component {
            "BYTE" | "UNSIGNED_BYTE" => 1,
            "SHORT" | "UNSIGNED_SHORT" => 2,
            "INT" | "UNSIGNED_INT" | "FLOAT" => 4,
            "DOUBLE" => 8,
            _ => return Err(invalid("batch property componentType")),
        };
        let components = match descriptor.get("type").and_then(Value::as_str) {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4" | "MAT2") => 4,
            Some("MAT3") => 9,
            Some("MAT4") => 16,
            _ => return Err(invalid("batch property type")),
        };
        if !offset.is_multiple_of(size) {
            return Err(invalid("batch property alignment"));
        }
        let n = count.checked_mul(components).ok_or(DecodeError::Overflow)?;
        let length = n.checked_mul(size).ok_or(DecodeError::Overflow)?;
        let bytes = checked_range(binary, offset, length)?;
        let estimated = n
            .checked_add(count)
            .and_then(|n| n.checked_mul(std::mem::size_of::<Value>()))
            .ok_or(DecodeError::Overflow)?;
        decoded_size = decoded_size
            .checked_add(estimated)
            .ok_or(DecodeError::Overflow)?;
        if decoded_size > limits.max_decoded_bytes {
            return Err(DecodeError::Limit("batch metadata"));
        }
        let mut values = Vec::with_capacity(count);
        for feature in 0..count {
            let mut row = Vec::with_capacity(components);
            for index in 0..components {
                let start = (feature * components + index) * size;
                let b = &bytes[start..start + size];
                let v = match component {
                    "BYTE" => Value::from(i8::from_le_bytes([b[0]])),
                    "UNSIGNED_BYTE" => Value::from(b[0]),
                    "SHORT" => Value::from(i16::from_le_bytes([b[0], b[1]])),
                    "UNSIGNED_SHORT" => Value::from(u16::from_le_bytes([b[0], b[1]])),
                    "INT" => Value::from(i32::from_le_bytes(
                        b.try_into().map_err(|_| DecodeError::Overflow)?,
                    )),
                    "UNSIGNED_INT" => Value::from(u32::from_le_bytes(
                        b.try_into().map_err(|_| DecodeError::Overflow)?,
                    )),
                    "FLOAT" => {
                        let v =
                            f32::from_le_bytes(b.try_into().map_err(|_| DecodeError::Overflow)?);
                        if !v.is_finite() {
                            return Err(invalid("non-finite batch property"));
                        }
                        Value::from(v)
                    }
                    "DOUBLE" => {
                        let v =
                            f64::from_le_bytes(b.try_into().map_err(|_| DecodeError::Overflow)?);
                        if !v.is_finite() {
                            return Err(invalid("non-finite batch property"));
                        }
                        Value::from(v)
                    }
                    _ => unreachable!(),
                };
                row.push(v);
            }
            values.push(if components == 1 {
                row.pop().ok_or_else(|| invalid("batch property"))?
            } else {
                Value::Array(row)
            });
        }
        *property = Value::Array(values);
    }
    Ok(table)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum B3dmHeader {
    Current,
    Legacy20,
    Legacy24,
}

#[derive(Debug)]
pub struct B3dm<'a> {
    pub header: B3dmHeader,
    pub batch_length: u32,
    pub rtc_center: DVec3,
    pub feature_table: Value,
    pub batch_table: Value,
    /// Estimated retained bytes for decoded batch metadata.
    pub batch_metadata_bytes: usize,
    pub feature_binary: &'a [u8],
    pub batch_binary: &'a [u8],
    pub glb: &'a [u8],
}
pub fn parse_b3dm<'a>(data: &'a [u8], limits: &DecodeLimits) -> Result<B3dm<'a>, DecodeError> {
    check_input(data, limits)?;
    if checked_range(data, 0, 4)? != b"b3dm" || u32_at(data, 4)? != 1 {
        return Err(invalid("b3dm magic/version"));
    }
    if u32_at(data, 8)? as usize != data.len() {
        return Err(invalid("b3dm byteLength"));
    }
    // Cesium detects the two historical header layouts using the first
    // bytes of the following JSON section or embedded glTF as a sentinel.
    const LEGACY_SENTINEL: u32 = 570_425_344;
    let a = u32_at(data, 12)?;
    let b = u32_at(data, 16)?;
    let c = u32_at(data, 20)?;
    let d = u32_at(data, 24)?;
    let (header, mut cursor, lengths, legacy_batch_length) = if c >= LEGACY_SENTINEL {
        (B3dmHeader::Legacy20, 20usize, [0, 0, b, 0], Some(a))
    } else if d >= LEGACY_SENTINEL {
        (B3dmHeader::Legacy24, 24usize, [0, 0, a, b], Some(c))
    } else {
        (B3dmHeader::Current, 28usize, [a, b, c, d], None)
    };
    let mut sections = Vec::new();
    for length in lengths {
        let length = length as usize;
        sections.push(checked_range(data, cursor, length)?);
        cursor = cursor.checked_add(length).ok_or(DecodeError::Overflow)?;
    }
    let feature_table = if sections[0].is_empty() {
        serde_json::json!({"BATCH_LENGTH": legacy_batch_length.unwrap_or(0)})
    } else {
        json_section(sections[0])?
    };
    let batch_table = json_section(sections[2])?;
    let count = feature_table
        .get("BATCH_LENGTH")
        .and_then(Value::as_u64)
        .ok_or_else(|| invalid("missing/integer BATCH_LENGTH"))?;
    let batch_length = u32::try_from(count).map_err(|_| DecodeError::Overflow)?;
    if count > limits.max_vertices as u64 {
        return Err(DecodeError::Limit("batch length"));
    }
    let rtc_center = match feature_table.get("RTC_CENTER") {
        None => DVec3::ZERO,
        Some(v) if v.is_array() => finite_vec3(v)?,
        Some(v) => {
            let offset = v
                .get("byteOffset")
                .and_then(Value::as_u64)
                .ok_or_else(|| invalid("RTC_CENTER offset"))?;
            let bytes = checked_range(
                sections[1],
                usize::try_from(offset).map_err(|_| DecodeError::Overflow)?,
                12,
            )?;
            let mut xyz = [0.0; 3];
            for i in 0..3 {
                xyz[i] = f32::from_le_bytes(
                    bytes[i * 4..i * 4 + 4]
                        .try_into()
                        .map_err(|_| invalid("RTC"))?,
                ) as f64;
            }
            if xyz.iter().any(|v| !v.is_finite()) {
                return Err(invalid("RTC_CENTER finite"));
            }
            DVec3::from_array(xyz)
        }
    };
    let glb = checked_range(data, cursor, data.len().saturating_sub(cursor))?;
    parse_glb(glb, limits)?;
    let batch_table = decode_batch_table(batch_table, sections[3], batch_length as usize, limits)?;
    let batch_metadata_bytes = metadata_footprint(&batch_table)?;
    if batch_metadata_bytes > limits.max_decoded_bytes {
        return Err(DecodeError::Limit("batch metadata"));
    }
    Ok(B3dm {
        header,
        batch_length,
        rtc_center,
        feature_table,
        batch_table,
        batch_metadata_bytes,
        feature_binary: sections[1],
        batch_binary: sections[3],
        glb,
    })
}
#[derive(Debug)]
pub struct Glb<'a> {
    pub json: Value,
    pub binary: Option<&'a [u8]>,
}
fn gltf1_to_gltf2(v: Value, bin_len: usize) -> Result<Value, DecodeError> {
    use std::collections::HashMap;
    let obj = v.as_object().ok_or_else(|| invalid("glTF 1.0 root"))?;
    let mut out = serde_json::Map::new();
    out.insert("asset".into(), serde_json::json!({ "version": "2.0" }));
    if let Some(ext) = obj.get("extensions").and_then(Value::as_object) {
        if let Some(rtc) = ext.get("CESIUM_rtc") {
            out.insert("extensions".into(), serde_json::json!({ "CESIUM_rtc": rtc }));
        }
    }
    out.insert("buffers".into(), serde_json::json!([{ "byteLength": bin_len }]));

    fn collect_map(obj: &serde_json::Map<String, Value>, key: &str) -> (Vec<Value>, HashMap<String, usize>) {
        let mut items = Vec::new();
        let mut idx = HashMap::new();
        if let Some(map) = obj.get(key).and_then(Value::as_object) {
            for (k, val) in map {
                idx.insert(k.clone(), items.len());
                items.push(val.clone());
            }
        }
        (items, idx)
    }

    let (mut bvs, bv_idx) = collect_map(obj, "bufferViews");
    for bv in &mut bvs {
        if let Some(m) = bv.as_object_mut() {
            m.insert("buffer".into(), Value::from(0));
        }
    }
    if !bvs.is_empty() {
        out.insert("bufferViews".into(), Value::Array(bvs));
    }

    let (mut accs, acc_idx) = collect_map(obj, "accessors");
    for acc in &mut accs {
        if let Some(m) = acc.as_object_mut() {
            if let Some(bv_name) = m.get("bufferView").and_then(Value::as_str).map(str::to_owned) {
                if let Some(&i) = bv_idx.get(&bv_name) {
                    m.insert("bufferView".into(), Value::from(i));
                }
            }
        }
    }
    if !accs.is_empty() {
        out.insert("accessors".into(), Value::Array(accs));
    }

    let (samplers, sampler_idx) = collect_map(obj, "samplers");
    if !samplers.is_empty() {
        out.insert("samplers".into(), Value::Array(samplers));
    }

    let (mut imgs, img_idx) = collect_map(obj, "images");
    for img in &mut imgs {
        if let Some(m) = img.as_object_mut() {
            if let Some(bin_ext) = m.get("extensions").and_then(|e| e.get("KHR_binary_glTF")).and_then(Value::as_object).cloned() {
                if let Some(bv_name) = bin_ext.get("bufferView").and_then(Value::as_str) {
                    if let Some(&i) = bv_idx.get(bv_name) {
                        m.insert("bufferView".into(), Value::from(i));
                    }
                }
                if let Some(mime) = bin_ext.get("mimeType") {
                    m.insert("mimeType".into(), mime.clone());
                }
                m.remove("extensions");
            }
        }
    }
    if !imgs.is_empty() {
        out.insert("images".into(), Value::Array(imgs));
    }

    let (mut texs, tex_idx) = collect_map(obj, "textures");
    for tex in &mut texs {
        if let Some(m) = tex.as_object_mut() {
            if let Some(s_name) = m.get("sampler").and_then(Value::as_str).map(str::to_owned) {
                if let Some(&i) = sampler_idx.get(&s_name) {
                    m.insert("sampler".into(), Value::from(i));
                }
            }
            if let Some(src_name) = m.get("source").and_then(Value::as_str).map(str::to_owned) {
                if let Some(&i) = img_idx.get(&src_name) {
                    m.insert("source".into(), Value::from(i));
                }
            }
        }
    }
    if !texs.is_empty() {
        out.insert("textures".into(), Value::Array(texs));
    }

    let (raw_mats, mat_idx) = collect_map(obj, "materials");
    let mut mats = Vec::with_capacity(raw_mats.len());
    for mat in raw_mats {
        let mut pbr = serde_json::Map::new();
        pbr.insert("metallicFactor".into(), Value::from(0.0));
        pbr.insert("roughnessFactor".into(), Value::from(1.0));
        if let Some(vals) = mat.get("values").and_then(Value::as_object) {
            let tex_key = vals.get("tex").or_else(|| vals.get("diffuse")).and_then(Value::as_str);
            if let Some(tk) = tex_key {
                if let Some(&i) = tex_idx.get(tk) {
                    pbr.insert("baseColorTexture".into(), serde_json::json!({ "index": i }));
                }
            } else if let Some(arr) = vals.get("diffuse").and_then(Value::as_array) {
                pbr.insert("baseColorFactor".into(), Value::Array(arr.clone()));
            }
        }
        let mut m2 = serde_json::Map::new();
        m2.insert("pbrMetallicRoughness".into(), Value::Object(pbr));
        let is_unlit_tech = mat
            .get("technique")
            .and_then(Value::as_str)
            .is_some_and(|t| t.to_ascii_lowercase().contains("unlit"));
        let is_kmc_const = mat
            .get("extensions")
            .and_then(|e| e.get("KHR_materials_common"))
            .and_then(|k| k.get("technique"))
            .and_then(Value::as_str)
            .is_some_and(|t| t.eq_ignore_ascii_case("CONSTANT"));
        let no_normals = obj
            .get("meshes")
            .and_then(Value::as_object)
            .is_some_and(|ms| {
                !ms.is_empty()
                    && ms.values().all(|m| {
                        m.get("primitives")
                            .and_then(Value::as_array)
                            .is_some_and(|ps| {
                                ps.iter().all(|p| {
                                    p.get("attributes")
                                        .and_then(Value::as_object)
                                        .is_some_and(|a| !a.contains_key("NORMAL"))
                                })
                            })
                    })
            });
        if is_unlit_tech || is_kmc_const || no_normals {
            m2.insert("extensions".into(), serde_json::json!({ "KHR_materials_unlit": {} }));
        }
        mats.push(Value::Object(m2));
    }
    if !mats.is_empty() {
        out.insert("materials".into(), Value::Array(mats));
    }

    let (mut meshes, mesh_idx) = collect_map(obj, "meshes");
    for mesh in &mut meshes {
        if let Some(prims) = mesh.get_mut("primitives").and_then(Value::as_array_mut) {
            for prim in prims {
                if let Some(pm) = prim.as_object_mut() {
                    if let Some(attrs) = pm.get_mut("attributes").and_then(Value::as_object_mut) {
                        for val in attrs.values_mut() {
                            if let Some(name) = val.as_str() {
                                if let Some(&i) = acc_idx.get(name) {
                                    *val = Value::from(i);
                                }
                            }
                        }
                    }
                    if let Some(ind_name) = pm.get("indices").and_then(Value::as_str).map(str::to_owned) {
                        if let Some(&i) = acc_idx.get(&ind_name) {
                            pm.insert("indices".into(), Value::from(i));
                        }
                    }
                    if let Some(mat_name) = pm.get("material").and_then(Value::as_str).map(str::to_owned) {
                        if let Some(&i) = mat_idx.get(&mat_name) {
                            pm.insert("material".into(), Value::from(i));
                        }
                    }
                }
            }
        }
    }
    if !meshes.is_empty() {
        out.insert("meshes".into(), Value::Array(meshes));
    }

    let (mut nodes, node_idx) = collect_map(obj, "nodes");
    for node in &mut nodes {
        if let Some(nm) = node.as_object_mut() {
            if let Some(ch) = nm.get("children").and_then(Value::as_array) {
                let mapped: Vec<Value> = ch.iter().filter_map(|v| v.as_str().and_then(|s| node_idx.get(s)).map(|&i| Value::from(i))).collect();
                nm.insert("children".into(), Value::Array(mapped));
            }
            if let Some(ms) = nm.remove("meshes") {
                if let Some(first) = ms.as_array().and_then(|a| a.first()).and_then(Value::as_str) {
                    if let Some(&i) = mesh_idx.get(first) {
                        nm.insert("mesh".into(), Value::from(i));
                    }
                }
            }
        }
    }
    if !nodes.is_empty() {
        out.insert("nodes".into(), Value::Array(nodes));
    }

    let (mut scenes, scene_idx) = collect_map(obj, "scenes");
    for sc in &mut scenes {
        if let Some(sm) = sc.as_object_mut() {
            if let Some(ns) = sm.get("nodes").and_then(Value::as_array) {
                let mapped: Vec<Value> = ns.iter().filter_map(|v| v.as_str().and_then(|s| node_idx.get(s)).map(|&i| Value::from(i))).collect();
                sm.insert("nodes".into(), Value::Array(mapped));
            }
        }
    }
    if !scenes.is_empty() {
        out.insert("scenes".into(), Value::Array(scenes));
    }
    if let Some(sc_name) = obj.get("scene").and_then(Value::as_str) {
        if let Some(&i) = scene_idx.get(sc_name) {
            out.insert("scene".into(), Value::from(i));
        }
    }
    Ok(Value::Object(out))
}

pub fn parse_glb<'a>(data: &'a [u8], limits: &DecodeLimits) -> Result<Glb<'a>, DecodeError> {
    check_input(data, limits)?;
    if checked_range(data, 0, 4)? != b"glTF" {
        return Err(invalid("GLB magic/version"));
    }
    let version = u32_at(data, 4)?;
    let glb_len = u32_at(data, 8)? as usize;
    if version == 1 {
        if glb_len < 20 || glb_len > data.len() {
            return Err(invalid("GLB byteLength"));
        }
        let scene_len = u32_at(data, 12)? as usize;
        let scene_fmt = u32_at(data, 16)?;
        if scene_fmt != 0 {
            return Err(invalid("GLB 1.0 format"));
        }
        let json_bytes = checked_range(data, 20, scene_len)?;
        let bin_start = 20usize.checked_add(scene_len).ok_or(DecodeError::Overflow)?;
        if bin_start > glb_len {
            return Err(invalid("GLB 1.0 sceneLength"));
        }
        let binary = (bin_start < glb_len).then_some(&data[bin_start..glb_len]);
        let json = gltf1_to_gltf2(json_section(json_bytes)?, binary.map_or(0, |b| b.len()))?;
        return Ok(Glb { json, binary });
    }
    if version != 2 {
        return Err(invalid("GLB magic/version"));
    }
    if glb_len < 12 || glb_len > data.len() {
        return Err(invalid("GLB byteLength"));
    }
    let data = &data[..glb_len];
    let mut cursor = 12usize;
    let mut json = None;
    let mut binary = None;
    let mut chunk = 0;
    while cursor < data.len() {
        let len = u32_at(data, cursor)? as usize;
        let kind = u32_at(data, cursor + 4)?;
        cursor = cursor.checked_add(8).ok_or(DecodeError::Overflow)?;
        let bytes = checked_range(data, cursor, len)?;
        match kind {
            0x4e4f534a if chunk == 0 => json = Some(json_section(bytes)?),
            0x004e4942 if chunk == 1 => binary = Some(bytes),
            0x4e4f534a | 0x004e4942 => return Err(invalid("GLB chunk order/duplicates")),
            _ if chunk == 0 => return Err(invalid("first GLB chunk must be JSON")),
            _ => {} // Unknown optional chunks are bounded and ignored per GLB spec.
        }
        chunk += 1;
        cursor = cursor.checked_add(len).ok_or(DecodeError::Overflow)?;
    }
    Ok(Glb {
        json: json.ok_or_else(|| invalid("missing GLB JSON"))?,
        binary,
    })
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub feature_id: u32,
    pub uv1: [f32; 2],
    pub color: [f32; 4],
    pub tangent: [f32; 4],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompressedTextureFormat {
    Bc1Rgba,
    Bc2Rgba,
    Bc3Rgba,
    Bc7Rgba,
    Etc2Rgb8,
    Etc2Rgba8,
    Astc4x4,
    Pvrtc4bppRgb,
}

impl CompressedTextureFormat {
    pub fn block_size(self) -> (u32, u32) {
        match self {
            Self::Pvrtc4bppRgb => (4, 4),
            _ => (4, 4),
        }
    }

    pub fn block_bytes(self) -> u32 {
        match self {
            Self::Bc1Rgba | Self::Etc2Rgb8 | Self::Pvrtc4bppRgb => 8,
            Self::Bc2Rgba | Self::Bc3Rgba | Self::Bc7Rgba | Self::Etc2Rgba8 | Self::Astc4x4 => 16,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TextureImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub compressed: Option<(CompressedTextureFormat, Vec<u8>)>,
}
#[derive(Clone, Copy, Debug)]
pub struct TextureSampler {
    pub wrap_s: u32,
    pub wrap_t: u32,
    pub mag: u32,
    pub min: u32,
}
impl Default for TextureSampler {
    fn default() -> Self {
        Self {
            wrap_s: 10497,
            wrap_t: 10497,
            mag: 9729,
            min: 9987,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Texture {
    pub image: Arc<TextureImage>,
    pub sampler: TextureSampler,
    pub tex_coord: u32,
}
impl Texture {
    pub fn sample_nearest(&self, u: f32, v: f32) -> [u8; 4] {
        let wrap = |t: f32, mode: u32| match mode {
            33071 => t.clamp(0.0, 1.0),
            33648 => {
                let p = t.rem_euclid(2.0);
                if p > 1.0 { 2.0 - p } else { p }
            }
            _ => t.rem_euclid(1.0),
        };
        let w = self.image.width.max(1);
        let h = self.image.height.max(1);
        let uu = wrap(u, self.sampler.wrap_s);
        let vv = wrap(v, self.sampler.wrap_t);
        let px = ((uu * w as f32).floor() as u32).min(w - 1);
        let py = ((vv * h as f32).floor() as u32).min(h - 1);
        let idx = ((py * w + px) * 4) as usize;
        if idx + 3 < self.image.rgba.len() {
            [
                self.image.rgba[idx],
                self.image.rgba[idx + 1],
                self.image.rgba[idx + 2],
                self.image.rgba[idx + 3],
            ]
        } else {
            [0, 0, 0, 0]
        }
    }

    pub fn gpu_bytes(&self) -> usize {
        if let Some((_, bytes)) = &self.image.compressed {
            return bytes.len();
        }
        let (mut w, mut h) = (self.image.width, self.image.height);
        let mut total = 0;
        while w > 0 && h > 0 {
            total += w as usize * h as usize * 4;
            if w == 1 && h == 1 {
                break;
            }
            w = (w / 2).max(1);
            h = (h / 2).max(1);
        }
        total
    }
}
impl Primitive {
    pub fn gpu_bytes(&self) -> usize {
        self.vertices.len() * std::mem::size_of::<Vertex>()
            + self.indices.len() * 4
            + 128
            + self
                .material
                .textures
                .iter()
                .flatten()
                .map(Texture::gpu_bytes)
                .sum::<usize>()
    }
}
#[derive(Clone, Debug)]
pub struct Pattern {
    pub kind: u32,
    pub secondary: [f32; 4],
    pub repeat: [f32; 2],
    pub offset: f32,
    pub axis: u32,
    pub thickness: [f32; 2],
    pub cell_alpha: f32,
}
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum PrimitiveTopology {
    #[default]
    Triangles,
    Lines,
    Points,
}
#[derive(Clone, Debug)]
pub struct FeatureIdTexture {
    pub texture: Texture,
    pub channels: Vec<u8>,
    pub null_feature_id: Option<u32>,
}
impl FeatureIdTexture {
    pub fn sample_feature_id(&self, u: f32, v: f32) -> u32 {
        let rgba = self.texture.sample_nearest(u, v);
        let mut fid = 0u32;
        for (shift, &ch) in self.channels.iter().take(4).enumerate() {
            let byte = rgba.get(ch as usize).copied().unwrap_or(0) as u32;
            fid |= byte << (shift * 8);
        }
        fid
    }
}
#[derive(Clone, Debug)]
pub struct Material {
    pub alpha_blend: bool,
    pub pattern: Option<Pattern>,
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub double_sided: bool,
    pub face_forward: bool,
    pub two_pass: bool,
    pub lambert: bool,
    pub alpha_mask: Option<f32>,
    pub emissive: [f32; 3],
    pub normal_scale: f32,
    pub occlusion_strength: f32,
    pub unlit: bool,
    pub topology: PrimitiveTopology,
    pub point_size: f32,
    pub clearcoat_factor: f32,
    pub clearcoat_roughness: f32,
    pub silhouette_size: f32,
    pub depth_fail: bool,
    pub classification: bool,
    pub color_blend: Option<([f32; 4], u32, f32)>,
    pub textures: [Option<Texture>; 5], // baseColor, metallicRoughness, normal, occlusion, emissive
    pub feature_id_texture: Option<FeatureIdTexture>,
}
impl Default for Material {
    fn default() -> Self {
        Self {
            alpha_blend: false,
            pattern: None,
            base_color: [1.0; 4],
            metallic: 1.0,
            roughness: 1.0,
            double_sided: false,
            face_forward: true,
            two_pass: false,
            lambert: false,
            alpha_mask: None,
            emissive: [0.0; 3],
            normal_scale: 1.0,
            occlusion_strength: 1.0,
            unlit: false,
            topology: PrimitiveTopology::Triangles,
            point_size: 3.0,
            clearcoat_factor: 0.0,
            clearcoat_roughness: 0.0,
            silhouette_size: 0.0,
            depth_fail: false,
            classification: false,
            color_blend: None,
            textures: std::array::from_fn(|_| None),
            feature_id_texture: None,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Primitive {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub transform: DMat4,
    pub material: Material,
}
#[derive(Debug)]
pub struct Content {
    pub tile_frame: bool,
    pub primitives: Vec<Primitive>,
    pub edge_primitives: Vec<Primitive>,
    pub rtc_center: DVec3,
    pub metadata: Value,
    pub decoded_bytes: usize,
}

fn decode_images(
    g: &gltf::Gltf,
    binary: Option<&[u8]>,
    limits: &DecodeLimits,
) -> Result<(Vec<Arc<TextureImage>>, usize), DecodeError> {
    if g.images().len() > limits.max_images {
        return Err(DecodeError::Limit("image count"));
    }
    let mut images = Vec::new();
    let mut total = 0usize;
    for img in g.images() {
        let owned;
        let (bytes, mime) = match img.source() {
            gltf::image::Source::View { view, mime_type } => (
                checked_range(
                    binary.ok_or_else(|| invalid("image missing BIN"))?,
                    view.offset(),
                    view.length(),
                )?,
                mime_type,
            ),
            gltf::image::Source::Uri { uri, .. } => {
                if let Some((prefix, data)) = uri.split_once(',') {
                    let mime = prefix
                        .strip_prefix("data:")
                        .and_then(|v| v.strip_suffix(";base64"))
                        .ok_or_else(|| {
                            DecodeError::Unsupported(
                                "image URI must be PNG/JPEG base64 data URI".into(),
                            )
                        })?;
                    owned = base64::engine::general_purpose::STANDARD
                        .decode(data)
                        .map_err(|_| invalid("invalid image base64"))?;
                    (owned.as_slice(), mime)
                } else {
                    images.push(Arc::new(TextureImage {
                        width: 1,
                        height: 1,
                        rgba: vec![255, 255, 255, 255],
                        compressed: None,
                    }));
                    total = total.saturating_add(4);
                    continue;
                }
            }
        };
        if mime == "image/ktx2" {
            if let Some(tex_img) = decode_ktx2_texture_image(bytes) {
                let sz = tex_img.compressed.as_ref().map_or(tex_img.rgba.len(), |(_, b)| b.len());
                total = total.saturating_add(sz);
                images.push(Arc::new(tex_img));
                continue;
            }
            images.push(Arc::new(TextureImage {
                width: 1,
                height: 1,
                rgba: vec![255, 255, 255, 255],
                compressed: None,
            }));
            total = total.saturating_add(4);
            continue;
        }
        let format = match mime {
            "image/png" => image::ImageFormat::Png,
            "image/jpeg" => image::ImageFormat::Jpeg,
            _ => return Err(DecodeError::Unsupported("image must be PNG/JPEG".into())),
        };
        let remaining = limits
            .max_decoded_bytes
            .checked_sub(total)
            .ok_or(DecodeError::Limit("decoded image bytes"))?;
        let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
        let mut bounded = image::Limits::default();
        bounded.max_image_width = Some(limits.max_image_dimension);
        bounded.max_image_height = Some(limits.max_image_dimension);
        bounded.max_alloc = Some(remaining as u64);
        reader.limits(bounded);
        let rgba = reader
            .decode()
            .map_err(|e| DecodeError::Invalid(format!("image decode failed: {e}")))?
            .to_rgba8();
        total = total
            .checked_add(rgba.as_raw().len())
            .ok_or(DecodeError::Overflow)?;
        if total > limits.max_decoded_bytes {
            return Err(DecodeError::Limit("decoded image bytes"));
        }
        images.push(Arc::new(TextureImage {
            width: rgba.width(),
            height: rgba.height(),
            rgba: rgba.into_raw(),
            compressed: None,
        }));
    }
    Ok((images, total))
}
fn decode_ktx2_texture_image(bytes: &[u8]) -> Option<TextureImage> {
    use cesium_math::{get_ktx2_supported_formats, KTX2SupportedFormats, KTX2Transcoder, PixelFormat};
    if bytes.len() < 104 || bytes[0..12] != [0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A] {
        return None;
    }
    let vk_format = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
    let width = u32::from_le_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    let height = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
    let supercompression = u32::from_le_bytes([bytes[44], bytes[45], bytes[46], bytes[47]]);
    if width == 0 || height == 0 {
        return None;
    }
    // Pre-compressed KTX2 payload without supercompression (BC1/BC2/BC3/BC7/ETC2/ASTC)
    let direct_fmt = match vk_format {
        131..=134 => Some(CompressedTextureFormat::Bc1Rgba),
        135..=136 => Some(CompressedTextureFormat::Bc2Rgba),
        137..=138 => Some(CompressedTextureFormat::Bc3Rgba),
        145..=146 => Some(CompressedTextureFormat::Bc7Rgba),
        147..=148 => Some(CompressedTextureFormat::Etc2Rgb8),
        151..=152 => Some(CompressedTextureFormat::Etc2Rgba8),
        157..=158 => Some(CompressedTextureFormat::Astc4x4),
        _ => None,
    };
    if supercompression == 0 || supercompression == 2 {
        if let Some(fmt) = direct_fmt {
            let level0_off = u64::from_le_bytes(bytes[80..88].try_into().ok()?) as usize;
            let level0_len = u64::from_le_bytes(bytes[88..96].try_into().ok()?) as usize;
            if level0_off > 0 && level0_off + level0_len <= bytes.len() && level0_len > 0 {
                let slice = &bytes[level0_off..level0_off + level0_len];
                if supercompression == 0 {
                    return Some(TextureImage {
                        width,
                        height,
                        rgba: Vec::new(),
                        compressed: Some((fmt, slice.to_vec())),
                    });
                } else {
                    use std::io::Read;
                    let uncomp_len = u64::from_le_bytes(bytes[96..104].try_into().ok()?) as usize;
                    let mut decoder = flate2::read::ZlibDecoder::new(slice);
                    let mut out = Vec::with_capacity(uncomp_len.min(64 * 1024 * 1024));
                    if decoder.read_to_end(&mut out).is_ok() && !out.is_empty() {
                        return Some(TextureImage {
                            width,
                            height,
                            rgba: Vec::new(),
                            compressed: Some((fmt, out)),
                        });
                    }
                }
            }
        }
    }
    // BasisU / UASTC / ETC1S transcoding path (desktop priority: BC7/S3TC, mobile: ASTC/ETC2)
    let supported = get_ktx2_supported_formats().unwrap_or(KTX2SupportedFormats {
        bc7: true,
        s3tc: true,
        etc: true,
        astc: true,
        ..Default::default()
    });
    let res = KTX2Transcoder::transcode(bytes, Some(supported)).ok()?;
    let fmt = match res.internal_format {
        PixelFormat::RGBA_BC7 => CompressedTextureFormat::Bc7Rgba,
        PixelFormat::RGBA_DXT5 => CompressedTextureFormat::Bc3Rgba,
        PixelFormat::RGBA_DXT3 => CompressedTextureFormat::Bc2Rgba,
        PixelFormat::RGBA_DXT1 | PixelFormat::RGB_DXT1 => CompressedTextureFormat::Bc1Rgba,
        PixelFormat::RGB8_ETC2 | PixelFormat::RGB_ETC1 => CompressedTextureFormat::Etc2Rgb8,
        PixelFormat::RGBA8_ETC2_EAC => CompressedTextureFormat::Etc2Rgba8,
        PixelFormat::RGBA_ASTC => CompressedTextureFormat::Astc4x4,
        PixelFormat::RGB_PVRTC_4BPPV1 => CompressedTextureFormat::Pvrtc4bppRgb,
        _ => return None,
    };
    Some(TextureImage {
        width: res.width.max(1),
        height: res.height.max(1),
        rgba: Vec::new(),
        compressed: Some((fmt, res.buffer_view)),
    })
}
fn resolve_texture(
    texture: gltf::Texture<'_>,
    tex_coord: u32,
    images: &[Arc<TextureImage>],
) -> Result<Texture, DecodeError> {
    if tex_coord > 1 {
        return Err(DecodeError::Unsupported(
            "only TEXCOORD_0/1 are supported".into(),
        ));
    }
    let s = texture.sampler();
    let img_idx = if let Some(src) = texture.source() {
        src.index()
    } else if let Some(ext) = texture.extensions() {
        ext.get("KHR_texture_basisu")
            .and_then(|b| b.get("source"))
            .and_then(|v| v.as_u64())
            .map(|i| i as usize)
            .unwrap_or(0)
    } else {
        0
    };
    let image = images
        .get(img_idx)
        .cloned()
        .unwrap_or_else(|| Arc::new(TextureImage {
            width: 1,
            height: 1,
            rgba: vec![255, 255, 255, 255],
            compressed: None,
        }));
    Ok(Texture {
        image,
        tex_coord,
        sampler: TextureSampler {
            wrap_s: s.wrap_s().as_gl_enum(),
            wrap_t: s.wrap_t().as_gl_enum(),
            mag: s.mag_filter().map_or(9729, |v| v.as_gl_enum()),
            min: s.min_filter().map_or(9987, |v| v.as_gl_enum()),
        },
    })
}
fn select_mesh_feature_entry(prim_json: Option<&Value>) -> Option<&Value> {
    let ids = prim_json?
        .get("extensions")?
        .get("EXT_mesh_features")?
        .get("featureIds")?
        .as_array()?;
    ids.iter()
        .find(|e| e.get("propertyTable").is_some())
        .or_else(|| ids.first())
}
fn extract_feature_id_texture(
    entry: &Value,
    gltf: &gltf::Document,
    images: &[Arc<TextureImage>],
) -> Option<FeatureIdTexture> {
    let tex_info = entry.get("texture")?;
    let tex_idx = tex_info.get("index")?.as_u64()? as usize;
    let tex_coord = tex_info.get("texCoord").and_then(Value::as_u64).unwrap_or(0) as u32;
    let channels: Vec<u8> = tex_info
        .get("channels")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_u64().map(|n| n as u8))
                .collect()
        })
        .filter(|c: &Vec<u8>| !c.is_empty())
        .unwrap_or_else(|| vec![0]);
    let gltf_tex = gltf.textures().nth(tex_idx)?;
    let texture = resolve_texture(gltf_tex, tex_coord, images).ok()?;
    let null_feature_id = entry
        .get("nullFeatureId")
        .and_then(Value::as_u64)
        .map(|v| v as u32);
    Some(FeatureIdTexture {
        texture,
        channels,
        null_feature_id,
    })
}
fn wrap_tex_coord(v: f32, wrap: u32) -> f32 {
    if !v.is_finite() {
        return 0.0;
    }
    match wrap {
        33071 => v.clamp(0.0, 1.0), // CLAMP_TO_EDGE
        33648 => {
            let m = v.rem_euclid(2.0);
            if m <= 1.0 { m } else { 2.0 - m }
        }
        _ => v.rem_euclid(1.0), // REPEAT
    }
}
fn sample_feature_id_texture(
    entry: &Value,
    g: &gltf::Gltf,
    images: &[Arc<TextureImage>],
    uvs: &[[f32; 2]],
    uv1: &[[f32; 2]],
) -> Option<Vec<u32>> {
    let tex_info = entry.get("texture")?;
    let tex_idx = tex_info.get("index").and_then(Value::as_u64)? as usize;
    let tex_coord = tex_info.get("texCoord").and_then(Value::as_u64).unwrap_or(0) as usize;
    let coords = match tex_coord {
        0 => uvs,
        1 => uv1,
        _ => return None,
    };
    let channels: Vec<usize> = tex_info
        .get("channels")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_u64().map(|c| c as usize))
                .collect()
        })
        .filter(|v: &Vec<usize>| !v.is_empty())
        .unwrap_or_else(|| vec![0]);
    let tex = g.textures().nth(tex_idx)?;
    let resolved = resolve_texture(tex, tex_coord.min(1) as u32, images).ok()?;
    let w = resolved.image.width as usize;
    let h = resolved.image.height as usize;
    if w == 0 || h == 0 || resolved.image.rgba.len() < w * h * 4 {
        return None;
    }
    let wrap_s = resolved.sampler.wrap_s;
    let wrap_t = resolved.sampler.wrap_t;
    let null_id = entry
        .get("nullFeatureId")
        .and_then(Value::as_u64)
        .map(|v| v as u32);
    let null_fallback = entry
        .get("featureCount")
        .and_then(Value::as_u64)
        .unwrap_or(65_535)
        .min(1_000_000) as u32;
    let mut out = Vec::with_capacity(coords.len());
    for &[u, v] in coords {
        let su = wrap_tex_coord(u, wrap_s);
        let sv = wrap_tex_coord(v, wrap_t);
        let px = ((su * w as f32).floor() as isize).clamp(0, w as isize - 1) as usize;
        let py = ((sv * h as f32).floor() as isize).clamp(0, h as isize - 1) as usize;
        let base = (py * w + px) * 4;
        let mut id = 0u32;
        for (shift_idx, &ch) in channels.iter().enumerate() {
            if ch < 4 && shift_idx < 4 {
                id |= (resolved.image.rgba[base + ch] as u32) << (shift_idx * 8);
            }
        }
        out.push(if null_id == Some(id) { null_fallback } else { id });
    }
    Some(out)
}
fn wgs84_ecef(lon: f64, lat: f64, h: f64) -> DVec3 {
    const A: f64 = 6378137.0;
    const E2: f64 = 0.0066943799901413165;
    let (slat, clat) = lat.sin_cos();
    let (slon, clon) = lon.sin_cos();
    let n = A / (1.0 - E2 * slat * slat).sqrt();
    DVec3::new((n + h) * clat * clon, (n + h) * clat * slon, (n * (1.0 - E2) + h) * slat)
}

fn zigzag_u16(v: u16) -> i32 {
    ((v >> 1) as i32) ^ -((v & 1) as i32)
}

fn read_ft_u32_array(ft: &Value, bin: &[u8], key: &str, len: usize) -> Option<Vec<u32>> {
    let off = ft.get(key)?.get("byteOffset")?.as_u64()? as usize;
    let bytes = checked_range(bin, off, len.checked_mul(4)?).ok()?;
    Some(
        bytes
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect(),
    )
}

fn read_ft_f32_array(ft: &Value, bin: &[u8], key: &str, len: usize) -> Option<Vec<f32>> {
    let off = ft.get(key)?.get("byteOffset")?.as_u64()? as usize;
    let bytes = checked_range(bin, off, len.checked_mul(4)?).ok()?;
    Some(
        bytes
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
            .collect(),
    )
}

fn read_ft_batch_ids(ft: &Value, bin: &[u8], keys: &[&str], len: usize) -> Option<Vec<u32>> {
    let obj = keys.iter().find_map(|k| ft.get(*k))?;
    let off = obj.get("byteOffset")?.as_u64()? as usize;
    let comp = obj.get("componentType").and_then(Value::as_str).unwrap_or("UNSIGNED_SHORT");
    match comp {
        "UNSIGNED_BYTE" => {
            let bytes = checked_range(bin, off, len).ok()?;
            Some(bytes.iter().map(|&b| b as u32).collect())
        }
        "UNSIGNED_INT" => {
            let bytes = checked_range(bin, off, len.checked_mul(4)?).ok()?;
            Some(bytes.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect())
        }
        _ => {
            let bytes = checked_range(bin, off, len.checked_mul(2)?).ok()?;
            Some(bytes.chunks_exact(2).map(|c| u16::from_le_bytes(c.try_into().unwrap()) as u32).collect())
        }
    }
}

fn decode_vctr(data: &[u8], limits: &DecodeLimits) -> Result<Content, DecodeError> {
    check_input(data, limits)?;
    if data.len() < 12 || !matches!(u32_at(data, 4)?, 0 | 1) {
        return Err(invalid("vctr header"));
    }
    let byte_len = u32_at(data, 8)? as usize;
    if byte_len == 0 {
        return Ok(Content {
            tile_frame: true,
            primitives: Vec::new(),
            edge_primitives: Vec::new(),
            rtc_center: DVec3::ZERO,
            metadata: Value::Null,
            decoded_bytes: data.len(),
        });
    }
    if data.len() < 44 || byte_len > data.len() || byte_len < 44 {
        return Err(invalid("vctr byteLength"));
    }
    let ft_json_len = u32_at(data, 12)? as usize;
    let ft_bin_len = u32_at(data, 16)? as usize;
    let bt_json_len = u32_at(data, 20)? as usize;
    let bt_bin_len = u32_at(data, 24)? as usize;
    let indices_len = u32_at(data, 28)? as usize;
    let poly_pos_len = u32_at(data, 32)? as usize;
    let line_pos_len = u32_at(data, 36)? as usize;
    let pt_pos_len = u32_at(data, 40)? as usize;

    let mut cur = 44usize;
    let ft_json_bytes = checked_range(data, cur, ft_json_len)?;
    cur += ft_json_len;
    let ft_bin = checked_range(data, cur, ft_bin_len)?;
    cur += ft_bin_len;
    let bt_json_bytes = checked_range(data, cur, bt_json_len)?;
    cur += bt_json_len;
    let bt_bin = checked_range(data, cur, bt_bin_len)?;
    cur += bt_bin_len;
    let indices_bytes = checked_range(data, cur, indices_len)?;
    cur += indices_len;
    let poly_pos_bytes = checked_range(data, cur, poly_pos_len)?;
    cur += poly_pos_len;
    let line_pos_bytes = checked_range(data, cur, line_pos_len)?;
    cur += line_pos_len;
    let _pt_pos_bytes = checked_range(data, cur, pt_pos_len)?;

    let ft = json_section(ft_json_bytes)?;
    let reg = ft
        .get("REGION")
        .and_then(Value::as_array)
        .filter(|a| a.len() >= 6)
        .ok_or_else(|| invalid("vctr REGION"))?;
    let west = reg[0].as_f64().unwrap_or(0.0);
    let south = reg[1].as_f64().unwrap_or(0.0);
    let east = reg[2].as_f64().unwrap_or(0.0);
    let north = reg[3].as_f64().unwrap_or(0.0);
    let min_h = reg[4].as_f64().unwrap_or(0.0);
    let max_h = reg[5].as_f64().unwrap_or(0.0);

    let rtc_center = wgs84_ecef((west + east) * 0.5, (south + north) * 0.5, (min_h + max_h) * 0.5);
    let to_local_y_up = |ecef: DVec3| -> [f32; 3] {
        let d = ecef - rtc_center;
        [d.x as f32, d.z as f32, -d.y as f32]
    };

    let mut primitives = Vec::new();
    let mut max_batch_id: usize = 0;

    let poly_len = ft.get("POLYGONS_LENGTH").and_then(Value::as_u64).unwrap_or(0) as usize;
    if poly_len > 0 && poly_pos_len >= 4 && indices_len >= 6 {
        let counts = read_ft_u32_array(&ft, ft_bin, "POLYGON_COUNTS", poly_len)
            .or_else(|| read_ft_u32_array(&ft, ft_bin, "POLYGON_COUNT", poly_len))
            .unwrap_or_else(|| vec![0; poly_len]);
        let idx_counts = read_ft_u32_array(&ft, ft_bin, "POLYGON_INDEX_COUNTS", poly_len)
            .or_else(|| read_ft_u32_array(&ft, ft_bin, "POLYGON_INDEX_COUNT", poly_len))
            .unwrap_or_else(|| vec![0; poly_len]);
        let total_verts: usize = counts.iter().map(|&c| c as usize).sum();
        let total_indices: usize = idx_counts.iter().map(|&c| c as usize).sum();
        let min_hs = read_ft_f32_array(&ft, ft_bin, "POLYGON_MINIMUM_HEIGHTS", poly_len);
        let max_hs = read_ft_f32_array(&ft, ft_bin, "POLYGON_MAXIMUM_HEIGHTS", poly_len);
        let batch_ids = read_ft_batch_ids(
            &ft,
            ft_bin,
            &["POLYGON_BATCH_IDS", "POLYGON_BATCH_ID", "BATCH_ID"],
            poly_len,
        );
        if total_verts > 0 && poly_pos_bytes.len() >= total_verts * 4 && total_indices > 0 {
            let mut us = Vec::with_capacity(total_verts);
            let mut vs = Vec::with_capacity(total_verts);
            let mut u_acc = 0i32;
            let mut v_acc = 0i32;
            for i in 0..total_verts {
                let ru = u16::from_le_bytes([poly_pos_bytes[i * 2], poly_pos_bytes[i * 2 + 1]]);
                u_acc += zigzag_u16(ru);
                us.push((u_acc as f64 / 32767.0).clamp(0.0, 1.0));
                let vo = total_verts * 2 + i * 2;
                let rv = u16::from_le_bytes([poly_pos_bytes[vo], poly_pos_bytes[vo + 1]]);
                v_acc += zigzag_u16(rv);
                vs.push((v_acc as f64 / 32767.0).clamp(0.0, 1.0));
            }
            let raw_indices: Vec<u32> = if indices_bytes.len() >= total_indices * 4 {
                indices_bytes[..total_indices * 4]
                    .chunks_exact(4)
                    .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
                    .collect()
            } else {
                indices_bytes[..total_indices * 2]
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes(c.try_into().unwrap()) as u32)
                    .collect()
            };

            let mut vertices = Vec::with_capacity(total_verts * 2);
            let mut indices = Vec::with_capacity(total_indices * 3);
            let mut v_off = 0usize;
            let mut i_off = 0usize;
            for p in 0..poly_len {
                let vc = counts[p] as usize;
                let ic = idx_counts[p] as usize;
                let bid = batch_ids.as_ref().and_then(|b| b.get(p).copied()).unwrap_or(p as u32);
                max_batch_id = max_batch_id.max(bid as usize + 1);
                let h_bot_raw = min_hs
                    .as_ref()
                    .and_then(|h| h.get(p).copied())
                    .map(|v| v as f64)
                    .unwrap_or(min_h);
                let h_top_raw = max_hs
                    .as_ref()
                    .and_then(|h| h.get(p).copied())
                    .map(|v| v as f64)
                    .unwrap_or(max_h);
                let (h_bot, h_top) = if h_top_raw > h_bot_raw + 0.5 {
                    (h_bot_raw, h_top_raw)
                } else {
                    (h_bot_raw - 5.0, h_bot_raw + 15.0)
                };
                let top_base = vertices.len() as u32;
                for k in 0..vc {
                    let lon = west + (east - west) * us[v_off + k];
                    let lat = south + (north - south) * vs[v_off + k];
                    let ecef = wgs84_ecef(lon, lat, h_top);
                    let n_ecef = ecef.normalize();
                    vertices.push(Vertex {
                        position: to_local_y_up(ecef),
                        normal: [n_ecef.x as f32, n_ecef.z as f32, -n_ecef.y as f32],
                        uv: [0.0, 0.0],
                        feature_id: bid,
                        uv1: [0.0, 0.0],
                        color: [1.0, 1.0, 1.0, 1.0],
                        tangent: [1.0, 0.0, 0.0, 1.0],
                    });
                }
                let bot_base = vertices.len() as u32;
                for k in 0..vc {
                    let lon = west + (east - west) * us[v_off + k];
                    let lat = south + (north - south) * vs[v_off + k];
                    let ecef = wgs84_ecef(lon, lat, h_bot);
                    let n_ecef = ecef.normalize();
                    vertices.push(Vertex {
                        position: to_local_y_up(ecef),
                        normal: [-n_ecef.x as f32, -n_ecef.z as f32, n_ecef.y as f32],
                        uv: [0.0, 0.0],
                        feature_id: bid,
                        uv1: [0.0, 0.0],
                        color: [1.0, 1.0, 1.0, 1.0],
                        tangent: [1.0, 0.0, 0.0, 1.0],
                    });
                }
                let is_global = v_off > 0
                    && raw_indices[i_off..i_off + ic]
                        .iter()
                        .all(|&idx| (idx as usize) >= v_off && (idx as usize) < v_off + vc);
                let mut boundary_edges = std::collections::HashSet::<(u32, u32)>::new();
                for tri in raw_indices[i_off..i_off + ic].chunks_exact(3) {
                    let map_idx = |raw: u32| -> Option<usize> {
                        let u = raw as usize;
                        if is_global {
                            u.checked_sub(v_off).filter(|&x| x < vc)
                        } else if u < vc {
                            Some(u)
                        } else {
                            None
                        }
                    };
                    let (Some(a), Some(b), Some(c)) = (map_idx(tri[0]), map_idx(tri[1]), map_idx(tri[2])) else {
                        continue;
                    };
                    let ua = us[v_off + a];
                    let va = vs[v_off + a];
                    let ub = us[v_off + b];
                    let vb = vs[v_off + b];
                    let uc = us[v_off + c];
                    let vc_y = vs[v_off + c];
                    let area2 = (ub - ua) * (vc_y - va) - (vb - va) * (uc - ua);
                    if area2.abs() < 1e-16 {
                        continue;
                    }
                    let (i0, i1, i2) = if area2 > 0.0 {
                        (a as u32, b as u32, c as u32)
                    } else {
                        (a as u32, c as u32, b as u32)
                    };
                    indices.extend_from_slice(&[top_base + i0, top_base + i1, top_base + i2]);
                    indices.extend_from_slice(&[bot_base + i0, bot_base + i2, bot_base + i1]);
                    for &(e0, e1) in &[(i0, i1), (i1, i2), (i2, i0)] {
                        if !boundary_edges.remove(&(e1, e0)) {
                            boundary_edges.insert((e0, e1));
                        }
                    }
                }
                for (e0, e1) in boundary_edges {
                    let t0 = top_base + e0;
                    let t1 = top_base + e1;
                    let b0 = bot_base + e0;
                    let b1 = bot_base + e1;
                    indices.extend_from_slice(&[t0, b0, b1, t0, b1, t1]);
                }
                v_off += vc;
                i_off += ic;
            }
            if !vertices.is_empty() && !indices.is_empty() {
                primitives.push(Primitive {
                    vertices,
                    indices,
                    transform: DMat4::IDENTITY,
                    material: Material {
                        unlit: true,
                        classification: true,
                        ..Material::default()
                    },
                });
            }
        }
    }

    let line_len = ft.get("POLYLINES_LENGTH").and_then(Value::as_u64).unwrap_or(0) as usize;
    if line_len > 0 && line_pos_len >= 6 {
        let counts = read_ft_u32_array(&ft, ft_bin, "POLYLINE_COUNTS", line_len)
            .or_else(|| read_ft_u32_array(&ft, ft_bin, "POLYLINE_COUNT", line_len))
            .unwrap_or_else(|| vec![0; line_len]);
        let total_verts: usize = counts.iter().map(|&c| c as usize).sum();
        let batch_ids = read_ft_batch_ids(
            &ft,
            ft_bin,
            &["POLYLINE_BATCH_IDS", "POLYLINE_BATCH_ID", "BATCH_ID"],
            line_len,
        );
        if total_verts > 1 && line_pos_bytes.len() >= total_verts * 6 {
            let mut u_acc = 0i32;
            let mut v_acc = 0i32;
            let mut h_acc = 0i32;
            let mut vertices = Vec::with_capacity(total_verts);
            let mut indices = Vec::new();
            let mut v_off = 0usize;
            for p in 0..line_len {
                let vc = counts[p] as usize;
                let bid = batch_ids.as_ref().and_then(|b| b.get(p).copied()).unwrap_or(p as u32);
                max_batch_id = max_batch_id.max(bid as usize + 1);
                let base_v = vertices.len() as u32;
                for k in 0..vc {
                    let i = v_off + k;
                    let ru = u16::from_le_bytes([line_pos_bytes[i * 2], line_pos_bytes[i * 2 + 1]]);
                    let vo = total_verts * 2 + i * 2;
                    let rv = u16::from_le_bytes([line_pos_bytes[vo], line_pos_bytes[vo + 1]]);
                    let ho = total_verts * 4 + i * 2;
                    let rh = u16::from_le_bytes([line_pos_bytes[ho], line_pos_bytes[ho + 1]]);
                    u_acc += zigzag_u16(ru);
                    v_acc += zigzag_u16(rv);
                    h_acc += zigzag_u16(rh);
                    let u = (u_acc as f64 / 32767.0).clamp(0.0, 1.0);
                    let v = (v_acc as f64 / 32767.0).clamp(0.0, 1.0);
                    let h_t = (h_acc as f64 / 32767.0).clamp(0.0, 1.0);
                    let ecef = wgs84_ecef(
                        west + (east - west) * u,
                        south + (north - south) * v,
                        min_h + (max_h - min_h) * h_t,
                    );
                    vertices.push(Vertex {
                        position: to_local_y_up(ecef),
                        normal: [0.0, 1.0, 0.0],
                        uv: [0.0, 0.0],
                        feature_id: bid,
                        uv1: [0.0, 0.0],
                        color: [1.0, 1.0, 1.0, 1.0],
                        tangent: [1.0, 0.0, 0.0, 1.0],
                    });
                    if k > 0 {
                        indices.push(base_v + k as u32 - 1);
                        indices.push(base_v + k as u32);
                    }
                }
                v_off += vc;
            }
            if !vertices.is_empty() && !indices.is_empty() {
                primitives.push(Primitive {
                    vertices,
                    indices,
                    transform: DMat4::IDENTITY,
                    material: Material {
                        unlit: true,
                        topology: PrimitiveTopology::Lines,
                        ..Material::default()
                    },
                });
            }
        }
    }

    let metadata = if bt_json_len > 0 && max_batch_id > 0 {
        decode_batch_table(json_section(bt_json_bytes)?, bt_bin, max_batch_id, limits)
            .unwrap_or_else(|_| Value::Object(Default::default()))
    } else {
        Value::Object(Default::default())
    };
    Ok(Content {
        tile_frame: true,
        primitives,
        edge_primitives: vec![],
        rtc_center,
        metadata,
        decoded_bytes: data.len(),
    })
}

fn decode_geom(data: &[u8], limits: &DecodeLimits) -> Result<Content, DecodeError> {
    check_input(data, limits)?;
    if data.len() < 28 {
        return Err(invalid("geom header"));
    }
    let ft_json_len = u32::from_le_bytes([data[12], data[13], data[14], data[15]]) as usize;
    let ft_bin_len = u32::from_le_bytes([data[16], data[17], data[18], data[19]]) as usize;
    let bt_json_len = u32::from_le_bytes([data[20], data[21], data[22], data[23]]) as usize;
    let bt_bin_len = u32::from_le_bytes([data[24], data[25], data[26], data[27]]) as usize;
    let mut cur = 28usize;
    let ft_json_bytes = checked_range(data, cur, ft_json_len)?;
    cur += ft_json_len;
    let ft_bin = checked_range(data, cur, ft_bin_len)?;
    cur += ft_bin_len;
    let bt_json_bytes = checked_range(data, cur, bt_json_len)?;
    cur += bt_json_len;
    let bt_bin = checked_range(data, cur, bt_bin_len)?;
    let ft: Value = json_section(ft_json_bytes)?;
    let rtc_center = ft
        .get("RTC_CENTER")
        .and_then(|v| v.as_array())
        .filter(|a| a.len() >= 3)
        .map(|a| {
            DVec3::new(
                a[0].as_f64().unwrap_or(0.0),
                a[1].as_f64().unwrap_or(0.0),
                a[2].as_f64().unwrap_or(0.0),
            )
        })
        .unwrap_or(DVec3::ZERO);

    let read_f32_slice = |key: &str, len_key: &str, stride: usize| -> Vec<f32> {
        let count = ft.get(len_key).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let offset = ft
            .get(key)
            .and_then(|v| v.get("byteOffset"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        let needed = count.saturating_mul(stride).saturating_mul(4);
        if count == 0 || offset + needed > ft_bin.len() {
            return Vec::new();
        }
        ft_bin[offset..offset + needed]
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect()
    };

    let read_batch_ids = |key: &str, count: usize, base_id: u32| -> Vec<u32> {
        if let Some(offset) = ft
            .get(key)
            .and_then(|v| v.get("byteOffset"))
            .and_then(|v| v.as_u64())
        {
            let off = offset as usize;
            if off + count * 2 <= ft_bin.len() {
                return ft_bin[off..off + count * 2]
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]) as u32)
                    .collect();
            }
        }
        (0..count).map(|i| base_id + i as u32).collect()
    };

    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let to_y_up = |p: DVec3| -> [f32; 3] { [p.x as f32, p.z as f32, -p.y as f32] };
    let to_y_up_n = |n: DVec3| -> [f32; 3] {
        let v = n.try_normalize().unwrap_or(DVec3::Z);
        [v.x as f32, v.z as f32, -v.y as f32]
    };

    let mut push_tri = |a: DVec3, b: DVec3, c: DVec3, m: &glam::DMat4, bid: u32| {
        let pa = m.transform_point3(a);
        let pb = m.transform_point3(b);
        let pc = m.transform_point3(c);
        let n = (pb - pa).cross(pc - pa);
        let nf = to_y_up_n(n);
        let base = vertices.len() as u32;
        for pt in [pa, pb, pc] {
            vertices.push(Vertex {
                position: to_y_up(pt),
                normal: nf,
                uv: [0.0, 0.0],
                feature_id: bid,
                uv1: [0.0, 0.0],
                color: [1.0, 1.0, 1.0, 1.0],
                tangent: [1.0, 0.0, 0.0, 1.0],
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    };

    let mut next_id = 0u32;
    let boxes = read_f32_slice("BOXES", "BOXES_LENGTH", 19);
    let box_count = boxes.len() / 19;
    let box_ids = read_batch_ids("BOX_BATCH_IDS", box_count, next_id);
    next_id += box_count as u32;
    let cube_faces: [([f64; 3], [f64; 3], [f64; 3], [f64; 3]); 6] = [
        ([0.5, -0.5, -0.5], [0.5, 0.5, -0.5], [0.5, 0.5, 0.5], [0.5, -0.5, 0.5]),
        ([-0.5, -0.5, 0.5], [-0.5, 0.5, 0.5], [-0.5, 0.5, -0.5], [-0.5, -0.5, -0.5]),
        ([-0.5, 0.5, -0.5], [-0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [0.5, 0.5, -0.5]),
        ([-0.5, -0.5, 0.5], [-0.5, -0.5, -0.5], [0.5, -0.5, -0.5], [0.5, -0.5, 0.5]),
        ([-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5]),
        ([0.5, -0.5, -0.5], [-0.5, -0.5, -0.5], [-0.5, 0.5, -0.5], [0.5, 0.5, -0.5]),
    ];
    for (i, chunk) in boxes.chunks_exact(19).enumerate() {
        let mut arr = [0.0f64; 16];
        for (j, &v) in chunk[3..19].iter().enumerate() {
            arr[j] = v as f64;
        }
        let m = glam::DMat4::from_cols_array(&arr)
            * glam::DMat4::from_scale(DVec3::new(
                chunk[0] as f64,
                chunk[1] as f64,
                chunk[2] as f64,
            ));
        let bid = box_ids.get(i).copied().unwrap_or(0);
        for (p0, p1, p2, p3) in cube_faces {
            let v0 = DVec3::from_array(p0);
            let v1 = DVec3::from_array(p1);
            let v2 = DVec3::from_array(p2);
            let v3 = DVec3::from_array(p3);
            push_tri(v0, v1, v2, &m, bid);
            push_tri(v0, v2, v3, &m, bid);
        }
    }

    let cyls = read_f32_slice("CYLINDERS", "CYLINDERS_LENGTH", 18);
    let cyl_count = cyls.len() / 18;
    let cyl_ids = read_batch_ids("CYLINDER_BATCH_IDS", cyl_count, next_id);
    next_id += cyl_count as u32;
    let segs = 16usize;
    for (i, chunk) in cyls.chunks_exact(18).enumerate() {
        let mut arr = [0.0f64; 16];
        for (j, &v) in chunk[2..18].iter().enumerate() {
            arr[j] = v as f64;
        }
        let m = glam::DMat4::from_cols_array(&arr);
        let r = (chunk[0] as f64).max(0.01);
        let hz = (chunk[1] as f64).max(0.01) * 0.5;
        let bid = cyl_ids.get(i).copied().unwrap_or(0);
        for s in 0..segs {
            let a0 = (s as f64 / segs as f64) * std::f64::consts::TAU;
            let a1 = ((s + 1) as f64 / segs as f64) * std::f64::consts::TAU;
            let b0 = DVec3::new(r * a0.cos(), r * a0.sin(), -hz);
            let b1 = DVec3::new(r * a1.cos(), r * a1.sin(), -hz);
            let t0 = DVec3::new(r * a0.cos(), r * a0.sin(), hz);
            let t1 = DVec3::new(r * a1.cos(), r * a1.sin(), hz);
            push_tri(b0, b1, t1, &m, bid);
            push_tri(b0, t1, t0, &m, bid);
            push_tri(DVec3::new(0.0, 0.0, hz), t0, t1, &m, bid);
            push_tri(DVec3::new(0.0, 0.0, -hz), b1, b0, &m, bid);
        }
    }

    let mut primitives = Vec::new();
    if !vertices.is_empty() && !indices.is_empty() {
        primitives.push(Primitive {
            vertices,
            indices,
            transform: DMat4::IDENTITY,
            material: Material {
                double_sided: true,
                unlit: true,
                ..Material::default()
            },
        });
    }

    let max_batch_id = next_id.max(1) as usize;
    let metadata = if bt_json_len > 0 {
        decode_batch_table(json_section(bt_json_bytes)?, bt_bin, max_batch_id, limits)
            .unwrap_or_else(|_| Value::Object(Default::default()))
    } else {
        Value::Object(Default::default())
    };
    Ok(Content {
        tile_frame: true,
        primitives,
        edge_primitives: vec![],
        rtc_center,
        metadata,
        decoded_bytes: data.len(),
    })
}

fn decode_cmpt(data: &[u8], limits: &DecodeLimits, depth: usize) -> Result<Content, DecodeError> {
    if depth >= limits.max_depth {
        return Err(DecodeError::Limit("cmpt nesting depth"));
    }
    check_input(data, limits)?;
    if data.len() < 16 || u32_at(data, 4)? != 1 {
        return Err(invalid("cmpt header"));
    }
    let byte_len = u32_at(data, 8)? as usize;
    if byte_len > data.len() || byte_len < 16 {
        return Err(invalid("cmpt byteLength"));
    }
    let tiles_len = u32_at(data, 12)? as usize;
    let mut cursor = 16usize;
    let mut combined = Content {
        tile_frame: true,
        primitives: Vec::new(),
        edge_primitives: Vec::new(),
        rtc_center: DVec3::ZERO,
        metadata: Value::Null,
        decoded_bytes: 0,
    };
    let mut has_rtc = false;
    let z_up_to_y_up = DMat4::from_cols_array(&[
        1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]);
    for _ in 0..tiles_len {
        if cursor + 12 > byte_len {
            return Err(invalid("cmpt inner tile header"));
        }
        let inner_len = u32_at(data, cursor + 8)? as usize;
        if inner_len < 12 || cursor + inner_len > byte_len {
            return Err(invalid("cmpt inner tile byteLength"));
        }
        let inner = &data[cursor..cursor + inner_len];
        cursor += inner_len;
        if inner.starts_with(b"pnts") {
            continue;
        }
        let mut child = if inner.starts_with(b"cmpt") {
            decode_cmpt(inner, limits, depth + 1)?
        } else {
            decode_content(inner, limits)?
        };
        if !has_rtc {
            combined.rtc_center = child.rtc_center;
            combined.tile_frame = child.tile_frame;
            has_rtc = true;
        } else if child.rtc_center != combined.rtc_center {
            let delta = z_up_to_y_up.transform_vector3(child.rtc_center - combined.rtc_center);
            let offset = DMat4::from_translation(delta);
            for prim in &mut child.primitives {
                prim.transform = offset * prim.transform;
            }
            for prim in &mut child.edge_primitives {
                prim.transform = offset * prim.transform;
            }
        }
        combined.decoded_bytes = combined
            .decoded_bytes
            .checked_add(child.decoded_bytes)
            .ok_or(DecodeError::Overflow)?;
        if combined.decoded_bytes > limits.max_decoded_bytes {
            return Err(DecodeError::Limit("decoded bytes"));
        }
        if combined.metadata.is_null() && !child.metadata.is_null() {
            combined.metadata = child.metadata;
        }
        combined.primitives.extend(child.primitives);
        combined.edge_primitives.extend(child.edge_primitives);
    }
    Ok(combined)
}

fn decode_structural_metadata(json: &Value, binary: Option<&[u8]>) -> Value {
    let Some(bin) = binary else {
        return Value::Object(Default::default());
    };
    let Some(ext) = json.get("extensions").and_then(|e| e.get("EXT_structural_metadata")) else {
        return Value::Object(Default::default());
    };
    let buffer_views = json.get("bufferViews").and_then(Value::as_array);
    let classes = ext
        .get("schema")
        .and_then(|s| s.get("classes"))
        .and_then(Value::as_object);
    let Some(tables) = ext.get("propertyTables").and_then(Value::as_array) else {
        return Value::Object(Default::default());
    };
    let mut metadata_map = serde_json::Map::new();
    for table in tables {
        let count = table.get("count").and_then(Value::as_u64).unwrap_or(0) as usize;
        if count == 0 {
            continue;
        }
        let class_name = table.get("class").and_then(Value::as_str).unwrap_or("");
        let class_props = classes
            .and_then(|c| c.get(class_name))
            .and_then(|c| c.get("properties"))
            .and_then(Value::as_object);
        let Some(props) = table.get("properties").and_then(Value::as_object) else {
            continue;
        };
        for (prop_name, prop_val) in props {
            let Some(bv_idx) = prop_val.get("values").and_then(Value::as_u64).map(|v| v as usize) else {
                continue;
            };
            let Some(bv) = buffer_views.and_then(|bvs| bvs.get(bv_idx)) else {
                continue;
            };
            let offset = bv.get("byteOffset").and_then(Value::as_u64).unwrap_or(0) as usize;

            if let Some(so_idx) = prop_val.get("stringOffsets").and_then(Value::as_u64).map(|v| v as usize) {
                if let Some(so_bv) = buffer_views.and_then(|bvs| bvs.get(so_idx)) {
                    let so_offset = so_bv.get("byteOffset").and_then(Value::as_u64).unwrap_or(0) as usize;
                    let so_len = so_bv.get("byteLength").and_then(Value::as_u64).unwrap_or(0) as usize;
                    let offset_type = class_props
                        .and_then(|cp| cp.get(prop_name))
                        .and_then(|p| p.get("stringOffsetType"))
                        .and_then(Value::as_str);

                    let bytes_per_offset = if offset_type == Some("UINT64") || (offset_type.is_none() && so_len >= (count + 1) * 8) {
                        8
                    } else if offset_type == Some("UINT16") || (offset_type.is_none() && so_len == (count + 1) * 2) {
                        2
                    } else if offset_type == Some("UINT8") || (offset_type.is_none() && so_len == count + 1) {
                        1
                    } else {
                        4
                    };

                    let mut offsets = Vec::with_capacity(count + 1);
                    for j in 0..=count {
                        let off = so_offset + j * bytes_per_offset;
                        let o = match bytes_per_offset {
                            8 => {
                                if off + 8 <= bin.len() {
                                    u64::from_le_bytes(bin[off..off + 8].try_into().unwrap()) as usize
                                } else { 0 }
                            }
                            2 => {
                                if off + 2 <= bin.len() {
                                    u16::from_le_bytes(bin[off..off + 2].try_into().unwrap()) as usize
                                } else { 0 }
                            }
                            1 => {
                                if off < bin.len() {
                                    bin[off] as usize
                                } else { 0 }
                            }
                            _ => {
                                if off + 4 <= bin.len() {
                                    u32::from_le_bytes(bin[off..off + 4].try_into().unwrap()) as usize
                                } else { 0 }
                            }
                        };
                        offsets.push(o);
                    }

                    let mut arr = Vec::with_capacity(count);
                    for i in 0..count {
                        let start = offset + offsets[i];
                        let end = offset + offsets[i + 1];
                        if start <= end && end <= bin.len() {
                            let s = std::str::from_utf8(&bin[start..end]).unwrap_or("");
                            arr.push(serde_json::json!(s));
                        } else {
                            arr.push(serde_json::Value::Null);
                        }
                    }
                    metadata_map.insert(prop_name.clone(), Value::Array(arr));
                    continue;
                }
            }

            let prop_type = class_props
                .and_then(|cp| cp.get(prop_name))
                .and_then(|p| p.get("type"))
                .and_then(Value::as_str)
                .unwrap_or("SCALAR");

            if prop_type == "BOOLEAN" {
                let mut arr = Vec::with_capacity(count);
                for i in 0..count {
                    let byte_idx = offset + i / 8;
                    let bit_idx = i % 8;
                    if byte_idx < bin.len() {
                        let b = (bin[byte_idx] & (1 << bit_idx)) != 0;
                        arr.push(serde_json::json!(b));
                    } else {
                        arr.push(serde_json::Value::Null);
                    }
                }
                metadata_map.insert(prop_name.clone(), Value::Array(arr));
                continue;
            }

            let comp_type = class_props
                .and_then(|cp| cp.get(prop_name))
                .and_then(|p| p.get("componentType"))
                .and_then(Value::as_str)
                .unwrap_or("FLOAT32");
            let mut arr = Vec::with_capacity(count);
            for i in 0..count {
                let val = match comp_type {
                    "INT64" => {
                        let off = offset + i * 8;
                        if off + 8 <= bin.len() {
                            let n = i64::from_le_bytes(bin[off..off + 8].try_into().unwrap());
                            serde_json::json!(n)
                        } else {
                            serde_json::Value::Null
                        }
                    }
                    "UINT64" => {
                        let off = offset + i * 8;
                        if off + 8 <= bin.len() {
                            let n = u64::from_le_bytes(bin[off..off + 8].try_into().unwrap());
                            serde_json::json!(n)
                        } else {
                            serde_json::Value::Null
                        }
                    }
                    "FLOAT64" => {
                        let off = offset + i * 8;
                        if off + 8 <= bin.len() {
                            let n = f64::from_le_bytes(bin[off..off + 8].try_into().unwrap());
                            serde_json::json!(n)
                        } else {
                            serde_json::Value::Null
                        }
                    }
                    "FLOAT32" => {
                        let off = offset + i * 4;
                        if off + 4 <= bin.len() {
                            let n = f32::from_le_bytes(bin[off..off + 4].try_into().unwrap());
                            serde_json::json!(n)
                        } else {
                            serde_json::Value::Null
                        }
                    }
                    "INT32" => {
                        let off = offset + i * 4;
                        if off + 4 <= bin.len() {
                            let n = i32::from_le_bytes(bin[off..off + 4].try_into().unwrap());
                            serde_json::json!(n)
                        } else {
                            serde_json::Value::Null
                        }
                    }
                    "UINT32" => {
                        let off = offset + i * 4;
                        if off + 4 <= bin.len() {
                            let n = u32::from_le_bytes(bin[off..off + 4].try_into().unwrap());
                            serde_json::json!(n)
                        } else {
                            serde_json::Value::Null
                        }
                    }
                    "INT16" => {
                        let off = offset + i * 2;
                        if off + 2 <= bin.len() {
                            let n = i16::from_le_bytes(bin[off..off + 2].try_into().unwrap());
                            serde_json::json!(n)
                        } else {
                            serde_json::Value::Null
                        }
                    }
                    "UINT16" => {
                        let off = offset + i * 2;
                        if off + 2 <= bin.len() {
                            let n = u16::from_le_bytes(bin[off..off + 2].try_into().unwrap());
                            serde_json::json!(n)
                        } else {
                            serde_json::Value::Null
                        }
                    }
                    "INT8" => {
                        let off = offset + i;
                        if off < bin.len() {
                            serde_json::json!(bin[off] as i8)
                        } else {
                            serde_json::Value::Null
                        }
                    }
                    "UINT8" => {
                        let off = offset + i;
                        if off < bin.len() {
                            serde_json::json!(bin[off])
                        } else {
                            serde_json::Value::Null
                        }
                    }
                    _ => serde_json::Value::Null,
                };
                arr.push(val);
            }
            metadata_map.insert(prop_name.clone(), Value::Array(arr));
        }
    }
    Value::Object(metadata_map)
}

pub fn decode_content(data: &[u8], limits: &DecodeLimits) -> Result<Content, DecodeError> {
    decode_content_with_options(data, limits, true)
}

pub fn decode_content_with_options(
    data: &[u8],
    limits: &DecodeLimits,
    apply_animations: bool,
) -> Result<Content, DecodeError> {
    decode_content_with_articulations(data, limits, apply_animations, None)
}

pub fn decode_content_with_articulations(
    data: &[u8],
    limits: &DecodeLimits,
    apply_animations: bool,
    articulations: Option<&std::collections::HashMap<String, f64>>,
) -> Result<Content, DecodeError> {
    decode_content_with_animation_time(data, limits, apply_animations, articulations, None)
}

pub fn decode_content_with_animation_time(
    data: &[u8],
    limits: &DecodeLimits,
    apply_animations: bool,
    articulations: Option<&std::collections::HashMap<String, f64>>,
    animation_time: Option<f64>,
) -> Result<Content, DecodeError> {
    if data.starts_with(b"pnts") {
        return Err(DecodeError::Unsupported("pnts tile content".into()));
    }
    if data.starts_with(b"cmpt") {
        return decode_cmpt(data, limits, 0);
    }
    if data.starts_with(b"vctr") {
        return decode_vctr(data, limits);
    }
    if data.starts_with(b"geom") {
        return decode_geom(data, limits);
    }
    let mut instance_positions: Vec<DVec3> = Vec::new();
    let (glb, mut rtc_center, mut metadata, batch_length, metadata_bytes) = if data.starts_with(b"i3dm") {
        check_input(data, limits)?;
        if data.len() < 32 || u32_at(data, 4)? != 1 {
            return Err(invalid("i3dm header"));
        }
        let byte_len = u32_at(data, 8)? as usize;
        if byte_len > data.len() || byte_len < 32 {
            return Err(invalid("i3dm byteLength"));
        }
        let ft_json_len = u32_at(data, 12)? as usize;
        let ft_bin_len = u32_at(data, 16)? as usize;
        let bt_json_len = u32_at(data, 20)? as usize;
        let bt_bin_len = u32_at(data, 24)? as usize;
        let gltf_format = u32_at(data, 28)?;
        let mut cursor = 32usize;
        let ft_json = checked_range(data, cursor, ft_json_len)?;
        cursor += ft_json_len;
        let ft_bin = checked_range(data, cursor, ft_bin_len)?;
        cursor += ft_bin_len;
        let bt_json = checked_range(data, cursor, bt_json_len)?;
        cursor += bt_json_len;
        let bt_bin = checked_range(data, cursor, bt_bin_len)?;
        cursor += bt_bin_len;
        let feature_table = json_section(ft_json)?;
        let count = feature_table
            .get("INSTANCES_LENGTH")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize;
        if let Some(pos_off) = feature_table
            .get("POSITION")
            .and_then(|v| v.get("byteOffset"))
            .and_then(Value::as_u64)
        {
            let off = pos_off as usize;
            for i in 0..count.min(4096) {
                if let Ok(b) = checked_range(ft_bin, off + i * 12, 12) {
                    let x = f32::from_le_bytes(b[0..4].try_into().unwrap()) as f64;
                    let y = f32::from_le_bytes(b[4..8].try_into().unwrap()) as f64;
                    let z = f32::from_le_bytes(b[8..12].try_into().unwrap()) as f64;
                    if x.is_finite() && y.is_finite() && z.is_finite() {
                        instance_positions.push(DVec3::new(x, y, z));
                    }
                }
            }
        }
        let rtc = match feature_table.get("RTC_CENTER") {
            Some(v) if v.is_array() => finite_vec3(v).unwrap_or(DVec3::ZERO),
            _ => DVec3::ZERO,
        };
        if gltf_format != 1 {
            return Ok(Content {
                tile_frame: true,
                primitives: vec![],
                edge_primitives: vec![],
                rtc_center: rtc,
                metadata: Value::Object(Default::default()),
                decoded_bytes: 0,
            });
        }
        let glb = checked_range(data, cursor, byte_len.saturating_sub(cursor))?;
        let bt = decode_batch_table(json_section(bt_json)?, bt_bin, count, limits)?;
        (glb, rtc, bt, None, 0)
    } else if data.starts_with(b"b3dm") {
        let b = parse_b3dm(data, limits)?;
        (
            b.glb,
            b.rtc_center,
            b.batch_table,
            Some(b.batch_length),
            b.batch_metadata_bytes,
        )
    } else {
        (
            data,
            DVec3::ZERO,
            Value::Object(Default::default()),
            None,
            0,
        )
    };
    let owned_bin: Vec<u8>;
    let mut json_gltf = false;
    let mut container = if glb.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{') {
        check_input(glb, limits)?;
        let mut json: Value = serde_json::from_slice(glb).map_err(|_| invalid("glTF JSON"))?;
        let uri = json
            .get("buffers")
            .and_then(|b| b.get(0))
            .and_then(|b| b.get("uri"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        owned_bin = if let Some(b64) = uri
            .as_deref()
            .and_then(|u| u.strip_prefix("data:"))
            .and_then(|s| s.split_once(";base64,"))
            .map(|(_, b)| b)
        {
            use base64::Engine;
            if let Some(buf0) = json.get_mut("buffers").and_then(|b| b.get_mut(0)).and_then(Value::as_object_mut) {
                buf0.remove("uri");
            }
            base64::engine::general_purpose::STANDARD
                .decode(b64.trim())
                .map_err(|_| invalid("glTF data URI"))?
        } else {
            Vec::new()
        };
        json_gltf = true;
        Glb {
            json,
            binary: (!owned_bin.is_empty()).then_some(owned_bin.as_slice()),
        }
    } else {
        parse_glb(glb, limits)?
    };
    if rtc_center == DVec3::ZERO {
        if let Some(center) = container
            .json
            .get("extensions")
            .and_then(|e| e.get("CESIUM_RTC"))
            .and_then(|r| r.get("center"))
            .and_then(|v| finite_vec3(v).ok())
        {
            rtc_center = center;
        }
    }
    if metadata.as_object().map_or(true, |m| m.is_empty()) {
        metadata = decode_structural_metadata(&container.json, container.binary);
    }
    // Historical b3dm used BATCHID before glTF custom attributes required an
    // underscore. Normalize only that legacy semantic before glTF validation.
    let mut normalized = json_gltf;
    if batch_length.is_some() {
        if let Some(meshes) = container
            .json
            .get_mut("meshes")
            .and_then(Value::as_array_mut)
        {
            for mesh in meshes {
                if let Some(primitives) = mesh.get_mut("primitives").and_then(Value::as_array_mut) {
                    for primitive in primitives {
                        if let Some(attributes) = primitive
                            .get_mut("attributes")
                            .and_then(Value::as_object_mut)
                        {
                            if let Some(value) = attributes.remove("BATCHID") {
                                if attributes.contains_key("_BATCHID") {
                                    return Err(invalid("duplicate batch ID semantics"));
                                }
                                attributes.insert("_BATCHID".into(), value);
                                normalized = true;
                            }
                        }
                    }
                }
            }
        }
    }
    let meshopt_bin = meshopt::decode_meshopt_buffers(&mut container.json, container.binary)?;
    let repacked_glb: Option<Vec<u8>> = if let Some(ref new_bin) = meshopt_bin {
        Some(encode_glb(&container.json, new_bin))
    } else if normalized || (glb.starts_with(b"glTF") && matches!(u32_at(glb, 4), Ok(1))) {
        Some(encode_glb(&container.json, container.binary.unwrap_or(&[])))
    } else {
        None
    };
    if repacked_glb.is_some() {
        container = parse_glb(repacked_glb.as_deref().unwrap(), limits)?;
    }
    let has_draco = container
        .json
        .get("extensionsRequired")
        .or_else(|| container.json.get("extensionsUsed"))
        .and_then(Value::as_array)
        .is_some_and(|arr| {
            arr.iter()
                .any(|v| v.as_str() == Some("KHR_draco_mesh_compression"))
        });
    let has_primitive_restart = container
        .json
        .get("extensionsRequired")
        .or_else(|| container.json.get("extensionsUsed"))
        .and_then(Value::as_array)
        .is_some_and(|arr| {
            arr.iter()
                .any(|v| v.as_str() == Some("KHR_mesh_primitive_restart"))
        });
    let has_quantization = container
        .json
        .get("extensionsRequired")
        .or_else(|| container.json.get("extensionsUsed"))
        .and_then(Value::as_array)
        .is_some_and(|arr| {
            arr.iter()
                .any(|v| v.as_str() == Some("KHR_mesh_quantization"))
        });
    let has_spz = container
        .json
        .get("extensionsRequired")
        .or_else(|| container.json.get("extensionsUsed"))
        .and_then(Value::as_array)
        .is_some_and(|arr| {
            arr.iter().any(|v| {
                matches!(
                    v.as_str(),
                    Some("KHR_gaussian_splatting" | "KHR_gaussian_splatting_compression_spz_2")
                )
            })
        });
    if has_spz {
        let primitives = decode_gaussian_spz(&container, limits)?;
        let decoded_bytes = primitives.iter().map(|p| p.vertices.len() * std::mem::size_of::<Vertex>() + p.indices.len() * 4).sum();
        return Ok(Content {
            tile_frame: data.starts_with(b"b3dm") || data.starts_with(b"i3dm"),
            primitives,
            edge_primitives: vec![],
            rtc_center,
            metadata,
            decoded_bytes,
        });
    }
    let has_unlit = container
        .json
        .get("extensionsRequired")
        .or_else(|| container.json.get("extensionsUsed"))
        .and_then(Value::as_array)
        .is_some_and(|arr| {
            arr.iter()
                .any(|v| v.as_str() == Some("KHR_materials_unlit") || v.as_str() == Some("EXT_mesh_polygon"))
        });
    let slice = repacked_glb.as_deref().unwrap_or(glb);
    let g = match gltf::Gltf::from_slice(slice) {
        Ok(g) => g,
        Err(_) => gltf::Gltf::from_slice_without_validation(slice)?,
    };
    for ext in g.extensions_required() {
        if ext != "CESIUM_RTC"
            && ext != "KHR_materials_unlit"
            && ext != "KHR_draco_mesh_compression"
            && ext != "KHR_mesh_primitive_restart"
            && ext != "KHR_mesh_quantization"
            && ext != "EXT_mesh_features"
            && ext != "EXT_mesh_primitive_edge_visibility"
            && ext != "EXT_structural_metadata"
            && ext != "KHR_texture_transform"
            && ext != "EXT_feature_metadata"
            && ext != "KHR_texture_basisu"
            && ext != "KHR_materials_pbrSpecularGlossiness"
            && ext != "KHR_materials_specular"
            && ext != "KHR_materials_transmission"
            && ext != "KHR_materials_clearcoat"
            && ext != "EXT_meshopt_compression"
            && ext != "KHR_meshopt_compression"
            && ext != "CESIUM_primitive_outline"
        {
            return Err(DecodeError::Unsupported(format!("required glTF extension: {ext}")));
        }
    }
    if g.buffers()
        .any(|b| matches!(b.source(), gltf::buffer::Source::Uri(_)))
    {
        return Err(DecodeError::Unsupported("external/data URI buffers".into()));
    }
    validate_accessors(&g, container.binary, limits, has_draco)?;
    let mut image_limits = limits.clone();
    image_limits.max_decoded_bytes = limits
        .max_decoded_bytes
        .checked_sub(metadata_bytes)
        .ok_or(DecodeError::Limit("decoded bytes"))?;
    let (images, image_bytes) = decode_images(&g, container.binary, &image_limits)?;
    if g.nodes().len() > limits.max_nodes {
        return Err(DecodeError::Limit("nodes"));
    }
    let scene = container
        .json
        .get("scene")
        .and_then(Value::as_u64)
        .and_then(|idx| g.scenes().nth(idx as usize))
        .or_else(|| g.scenes().next())
        .ok_or_else(|| invalid("no glTF scene"))?;
    let json_nodes = container
        .json
        .get("nodes")
        .and_then(Value::as_array)
        .map(Vec::as_slice);
    let (world_mats, _) = compute_gltf_world_transforms(
        &g,
        &scene,
        Some(&container.json),
        json_nodes,
        container.binary,
        limits,
        apply_animations,
        articulations,
        animation_time,
    )?;
    let mut stack: Vec<_> = scene
        .nodes()
        .map(|n| (n, DMat4::IDENTITY, 0usize, Vec::<usize>::new()))
        .collect();
    let mut primitives = Vec::new();
    let mut edge_primitives = Vec::new();
    let mut total_vertices = 0usize;
    let mut total_indices = 0usize;
    let mut decoded_bytes = 0usize;
    let mut visits = 0usize;
    while let Some((node, _parent, depth, mut ancestors)) = stack.pop() {
        visits += 1;
        if visits > limits.max_nodes {
            return Err(DecodeError::Limit("node visits"));
        }
        if depth > limits.max_depth {
            return Err(DecodeError::Limit("node depth"));
        }
        if ancestors.contains(&node.index()) {
            return Err(invalid("glTF node cycle"));
        }
        ancestors.push(node.index());
        let transform = world_mats[node.index()];
        if !transform.is_finite() {
            return Err(invalid("singular/non-finite node transform"));
        }
        if transform.determinant().abs() < 1e-20 {
            // Zero-scale / collapsed nodes (e.g. hidden AGI_articulations stages) are valid in glTF.
            continue;
        }
        for child in node.children() {
            stack.push((child, transform, depth + 1, ancestors.clone()));
        }
        let skin_joints: Option<Vec<DMat4>> = node.skin().map(|skin| {
            let inv_mesh = transform.inverse();
            let reader = skin.reader(|b| match b.source() {
                gltf::buffer::Source::Bin => container.binary,
                _ => None,
            });
            let ibms: Vec<DMat4> = reader
                .read_inverse_bind_matrices()
                .map(|it| {
                    it.map(|m| DMat4::from_cols_array_2d(&m.map(|col| col.map(f64::from))))
                        .collect()
                })
                .unwrap_or_default();
            skin.joints()
                .enumerate()
                .map(|(i, joint)| {
                    let ibm = ibms.get(i).copied().unwrap_or(DMat4::IDENTITY);
                    let j_world = world_mats
                        .get(joint.index())
                        .copied()
                        .unwrap_or(DMat4::IDENTITY);
                    inv_mesh * j_world * ibm
                })
                .collect()
        });
        if let Some(mesh) = node.mesh() {
            for primitive in mesh.primitives() {
                let prim_mode = primitive.mode();
                if primitive.morph_targets().next().is_some() {
                    return Err(DecodeError::Unsupported("morph targets".into()));
                }
                let accessor = primitive
                    .get(&gltf::Semantic::Positions)
                    .ok_or_else(|| invalid("missing POSITION"))?;
                total_vertices = total_vertices
                    .checked_add(accessor.count())
                    .ok_or(DecodeError::Overflow)?;
                let index_count = primitive.indices().map_or(accessor.count(), |a| a.count());
                total_indices = total_indices
                    .checked_add(index_count)
                    .ok_or(DecodeError::Overflow)?;
                if total_vertices > limits.max_vertices || total_indices > limits.max_indices {
                    return Err(DecodeError::Limit("geometry count"));
                }
                decoded_bytes = total_vertices
                    .checked_mul(std::mem::size_of::<Vertex>())
                    .and_then(|v| total_indices.checked_mul(4).and_then(|i| v.checked_add(i)))
                    .and_then(|n| n.checked_add(image_bytes))
                    .and_then(|n| n.checked_add(metadata_bytes))
                    .ok_or(DecodeError::Overflow)?;
                if decoded_bytes > limits.max_decoded_bytes {
                    return Err(DecodeError::Limit("decoded bytes"));
                }
                let prim_json = container
                    .json
                    .get("meshes")
                    .and_then(|m| m.get(mesh.index()))
                    .and_then(|m| m.get("primitives"))
                    .and_then(|p| p.get(primitive.index()));
                let mesh_feature_entry = select_mesh_feature_entry(prim_json);
                let feature_attr_idx = mesh_feature_entry
                    .and_then(|e| e.get("attribute"))
                    .and_then(Value::as_u64);
                let draco_ext = prim_json
                    .and_then(|p| p.get("extensions"))
                    .and_then(|e| e.get("KHR_draco_mesh_compression"))
                    .cloned();
                let (positions, indices, normals, uvs, mut ids, uv1, colors, tangents, skin_inputs) = if let Some(ext) = draco_ext {
                    let bv_idx = ext
                        .get("bufferView")
                        .and_then(Value::as_u64)
                        .and_then(|v| usize::try_from(v).ok())
                        .ok_or_else(|| invalid("Draco bufferView"))?;
                    let bv = container
                        .json
                        .get("bufferViews")
                        .and_then(|b| b.get(bv_idx))
                        .ok_or_else(|| invalid("Draco missing bufferView"))?;
                    let byte_offset = bv
                        .get("byteOffset")
                        .and_then(Value::as_u64)
                        .and_then(|v| usize::try_from(v).ok())
                        .unwrap_or(0);
                    let byte_length = bv
                        .get("byteLength")
                        .and_then(Value::as_u64)
                        .and_then(|v| usize::try_from(v).ok())
                        .ok_or_else(|| invalid("Draco bufferView byteLength"))?;
                    let bin = container
                        .binary
                        .ok_or_else(|| invalid("Draco missing binary buffer"))?;
                    let stream = checked_range(bin, byte_offset, byte_length)?;
                    let decoder_limits = draco_core::DecodeLimits::default()
                        .with_max_points(limits.max_vertices as u64)
                        .with_max_decoded_bytes(limits.max_decoded_bytes as u64);
                    let mut buffer = draco_core::DecoderBuffer::new(stream).with_limits(decoder_limits);
                    let mut draco_mesh = draco_core::Mesh::new();
                    draco_core::MeshDecoder::new()
                        .decode(&mut buffer, &mut draco_mesh)
                        .map_err(|e| invalid(&format!("Draco mesh decode: {e:?}")))?;
                    let n_pts = draco_mesh.num_points();
                    if n_pts == 0 || n_pts > limits.max_vertices {
                        return Err(DecodeError::Limit("Draco vertex count"));
                    }
                    let attrs = ext.get("attributes").and_then(Value::as_object);
                    let find_attr = |semantic: &str| -> Option<&draco_core::PointAttribute> {
                        let id = attrs?.get(semantic)?.as_u64()? as u32;
                        (0..draco_mesh.num_attributes())
                            .map(|i| draco_mesh.attribute(i))
                            .find(|a| a.unique_id() == id)
                    };
                    let pos_attr = find_attr("POSITION")
                        .ok_or_else(|| invalid("Draco missing POSITION"))?;
                    let positions: Vec<[f32; 3]> = pos_attr
                        .read_f32s(n_pts, 3)
                        .chunks_exact(3)
                        .map(|c| [c[0], c[1], c[2]])
                        .collect();
                    let mut indices = Vec::with_capacity(draco_mesh.num_faces() * 3);
                    for f in 0..draco_mesh.num_faces() {
                        let [a, b, c] = draco_mesh.face(draco_core::FaceIndex(f as u32));
                        indices.push(a.0);
                        indices.push(b.0);
                        indices.push(c.0);
                    }
                    let normals: Vec<[f32; 3]> = find_attr("NORMAL")
                        .map(|a| {
                            a.read_f32s(n_pts, 3)
                                .chunks_exact(3)
                                .map(|c| [c[0], c[1], c[2]])
                                .collect()
                        })
                        .unwrap_or_default();
                    let uvs: Vec<[f32; 2]> = find_attr("TEXCOORD_0")
                        .map(|a| {
                            a.read_f32s(n_pts, 2)
                                .chunks_exact(2)
                                .map(|c| [c[0], c[1]])
                                .collect()
                        })
                        .unwrap_or_else(|| vec![[0.0; 2]; positions.len()]);
                    let ids: Vec<u32> = feature_attr_idx
                        .and_then(|n| {
                            find_attr(&format!("_FEATURE_ID_{n}"))
                                .or_else(|| find_attr(&format!("FEATURE_ID_{n}")))
                        })
                        .or_else(|| find_attr("_BATCHID"))
                        .or_else(|| find_attr("BATCHID"))
                        .or_else(|| find_attr("_FEATURE_ID_0"))
                        .or_else(|| find_attr("FEATURE_ID_0"))
                        .or_else(|| find_attr("_FEATURE_ID"))
                        .or_else(|| find_attr("FEATURE_ID"))
                        .map(|a| a.read_f32s(n_pts, 1).into_iter().map(|v| v as u32).collect())
                        .unwrap_or_else(|| vec![0; positions.len()]);
                    let uv1: Vec<[f32; 2]> = find_attr("TEXCOORD_1")
                        .map(|a| {
                            a.read_f32s(n_pts, 2)
                                .chunks_exact(2)
                                .map(|c| [c[0], c[1]])
                                .collect()
                        })
                        .unwrap_or_else(|| vec![[0.0; 2]; positions.len()]);
                    let colors: Vec<[f32; 4]> = find_attr("COLOR_0")
                        .map(|a| {
                            let nc = a.num_components() as usize;
                            if nc == 3 {
                                a.read_f32s(n_pts, 3)
                                    .chunks_exact(3)
                                    .map(|c| [c[0], c[1], c[2], 1.0])
                                    .collect()
                            } else {
                                a.read_f32s(n_pts, 4)
                                    .chunks_exact(4)
                                    .map(|c| [c[0], c[1], c[2], c[3]])
                                    .collect()
                            }
                        })
                        .unwrap_or_else(|| vec![[1.0; 4]; positions.len()]);
                    let tangents: Vec<[f32; 4]> = find_attr("TANGENT")
                        .map(|a| {
                            a.read_f32s(n_pts, 4)
                                .chunks_exact(4)
                                .map(|c| [c[0], c[1], c[2], c[3]])
                                .collect()
                        })
                        .unwrap_or_else(|| vec![[0.0; 4]; positions.len()]);
                    (positions, indices, normals, uvs, ids, uv1, colors, tangents, None)
                } else {
                    let reader = primitive.reader(|b| match b.source() {
                        gltf::buffer::Source::Bin => container.binary,
                        _ => None,
                    });
                    let mut positions: Vec<_> = if accessor.data_type() == gltf::accessor::DataType::F32 {
                        reader
                            .read_positions()
                            .map(|p| p.collect())
                            .or_else(|| read_accessor_vec3(&accessor, container.binary))
                    } else {
                        read_accessor_vec3(&accessor, container.binary)
                    }
                    .ok_or_else(|| invalid("POSITION buffer"))?;
                    if let Some(dm) = container
                        .json
                        .get("accessors")
                        .and_then(|a| a.get(accessor.index()))
                        .and_then(|a| a.get("extensions"))
                        .and_then(|e| e.get("WEB3D_quantized_attributes"))
                        .and_then(|q| q.get("decodeMatrix"))
                        .and_then(Value::as_array)
                    {
                        if dm.len() == 16 {
                            let mut m = [0.0f64; 16];
                            for (dst, src) in m.iter_mut().zip(dm.iter()) {
                                *dst = src.as_f64().unwrap_or(0.0);
                            }
                            let mat = DMat4::from_cols_array(&m);
                            for p in &mut positions {
                                let v = mat.transform_point3(DVec3::from_array(p.map(f64::from)));
                                *p = [v.x as f32, v.y as f32, v.z as f32];
                            }
                        }
                    }
                    if positions.len() != accessor.count()
                        || positions.iter().flatten().any(|v| !v.is_finite())
                    {
                        return Err(invalid("positions"));
                    }
                    let raw_indices: Vec<u32> = match reader.read_indices() {
                        Some(i) => i.into_u32().collect(),
                        None => (0..positions.len() as u32).collect(),
                    };
                    if raw_indices.len() != index_count {
                        return Err(invalid("primitive indices"));
                    }
                    let restart = primitive.indices().and_then(|a| match a.data_type() {
                        gltf::accessor::DataType::U8 => Some(u8::MAX as u32),
                        gltf::accessor::DataType::U16 => Some(u16::MAX as u32),
                        gltf::accessor::DataType::U32 => Some(u32::MAX),
                        _ => None,
                    });
                    let (_, indices) =
                        expand_primitive_indices(prim_mode, &raw_indices, restart, positions.len())?;
                    let normals: Vec<[f32; 3]> = if primitive
                        .get(&gltf::Semantic::Normals)
                        .map_or(false, |a| a.data_type() == gltf::accessor::DataType::F32)
                    {
                        reader
                            .read_normals()
                            .map(|n| n.collect())
                            .or_else(|| {
                                primitive
                                    .get(&gltf::Semantic::Normals)
                                    .and_then(|a| read_accessor_vec3(&a, container.binary))
                            })
                            .unwrap_or_default()
                    } else {
                        primitive
                            .get(&gltf::Semantic::Normals)
                            .and_then(|a| read_accessor_vec3(&a, container.binary))
                            .unwrap_or_default()
                    };
                    let uv_quant_matrix = primitive
                        .get(&gltf::Semantic::TexCoords(0))
                        .and_then(|a| container.json.get("accessors").and_then(|arr| arr.get(a.index())))
                        .and_then(|a| a.get("extensions"))
                        .and_then(|e| e.get("WEB3D_quantized_attributes"))
                        .and_then(|q| q.get("decodeMatrix"))
                        .and_then(Value::as_array)
                        .filter(|dm| dm.len() == 9)
                        .map(|dm| {
                            let mut m = [0.0f64; 9];
                            for (dst, src) in m.iter_mut().zip(dm.iter()) {
                                *dst = src.as_f64().unwrap_or(0.0);
                            }
                            m
                        });
                    let mut uvs: Vec<_> = match reader.read_tex_coords(0) {
                        Some(gltf::mesh::util::ReadTexCoords::U16(it)) if uv_quant_matrix.is_some() => {
                            it.map(|[u, v]| [u as f32, v as f32]).collect()
                        }
                        Some(gltf::mesh::util::ReadTexCoords::U8(it)) if uv_quant_matrix.is_some() => {
                            it.map(|[u, v]| [u as f32, v as f32]).collect()
                        }
                        Some(v) => v.into_f32().collect(),
                        None => vec![[0.0; 2]; positions.len()],
                    };
                    if let Some(m) = uv_quant_matrix {
                        for uv in &mut uvs {
                            let u = uv[0] as f64;
                            let v = uv[1] as f64;
                            *uv = [
                                (m[0] * u + m[3] * v + m[6]) as f32,
                                (m[1] * u + m[4] * v + m[7]) as f32,
                            ];
                        }
                    }
                    let ids = if let Some(a) = feature_attr_idx
                        .and_then(|n| {
                            primitive
                                .get(&gltf::Semantic::Extras(format!("_FEATURE_ID_{n}")))
                                .or_else(|| primitive.get(&gltf::Semantic::Extras(format!("FEATURE_ID_{n}"))))
                        })
                        .or_else(|| primitive.get(&gltf::Semantic::Extras("_BATCHID".into())))
                        .or_else(|| primitive.get(&gltf::Semantic::Extras("BATCHID".into())))
                        .or_else(|| primitive.get(&gltf::Semantic::Extras("_FEATURE_ID_0".into())))
                        .or_else(|| primitive.get(&gltf::Semantic::Extras("FEATURE_ID_0".into())))
                        .or_else(|| primitive.get(&gltf::Semantic::Extras("_FEATURE_ID".into())))
                        .or_else(|| primitive.get(&gltf::Semantic::Extras("FEATURE_ID".into())))
                    {
                        read_batch_ids(a, container.binary, positions.len(), batch_length)?
                    } else {
                        if batch_length.is_some_and(|n| n > 1) {
                            return Err(invalid("missing _BATCHID for batched content"));
                        }
                        vec![0; positions.len()]
                    };
                    let uv1: Vec<_> = reader
                        .read_tex_coords(1)
                        .map(|v| v.into_f32().collect())
                        .unwrap_or_else(|| vec![[0.0; 2]; positions.len()]);
                    let colors: Vec<_> = reader
                        .read_colors(0)
                        .map(|v| v.into_rgba_f32().collect())
                        .unwrap_or_else(|| vec![[1.0; 4]; positions.len()]);
                    let tangents: Vec<_> = reader
                        .read_tangents()
                        .map(|v| v.collect())
                        .unwrap_or_else(|| vec![[0.0; 4]; positions.len()]);
                    let skin_inputs = if skin_joints.is_some() {
                        match (reader.read_joints(0), reader.read_weights(0)) {
                            (Some(j), Some(w)) => Some((
                                j.into_u16().collect::<Vec<[u16; 4]>>(),
                                w.into_f32().collect::<Vec<[f32; 4]>>(),
                            )),
                            _ => None,
                        }
                    } else {
                        None
                    };
                    (positions, indices, normals, uvs, ids, uv1, colors, tangents, skin_inputs)
                };
                if let Some(entry) = mesh_feature_entry {
                    if let Some(sampled_ids) =
                        sample_feature_id_texture(entry, &g, &images, &uvs, &uv1)
                    {
                        ids = sampled_ids;
                    }
                }
                let topology = match prim_mode {
                    gltf::mesh::Mode::Points => PrimitiveTopology::Points,
                    gltf::mesh::Mode::Lines
                    | gltf::mesh::Mode::LineLoop
                    | gltf::mesh::Mode::LineStrip => PrimitiveTopology::Lines,
                    gltf::mesh::Mode::Triangles
                    | gltf::mesh::Mode::TriangleStrip
                    | gltf::mesh::Mode::TriangleFan => PrimitiveTopology::Triangles,
                };
                if positions.iter().flatten().any(|v| !v.is_finite()) {
                    return Err(invalid("positions"));
                }
                if indices.is_empty()
                    || (topology == PrimitiveTopology::Triangles && !indices.len().is_multiple_of(3))
                    || (topology == PrimitiveTopology::Lines && !indices.len().is_multiple_of(2))
                    || indices.iter().any(|i| *i as usize >= positions.len())
                {
                    return Err(invalid("primitive indices"));
                }
                let mut positions = positions;
                let mut normals = normals;
                let mut tangents = tangents;
                if normals.is_empty() {
                    if topology == PrimitiveTopology::Triangles {
                        let mut generated = vec![Vec3::ZERO; positions.len()];
                        for t in indices.as_chunks::<3>().0 {
                            let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
                            let n = (Vec3::from(positions[b]) - Vec3::from(positions[a]))
                                .cross(Vec3::from(positions[c]) - Vec3::from(positions[a]));
                            for i in [a, b, c] {
                                generated[i] += n;
                            }
                        }
                        normals = generated
                            .into_iter()
                            .map(|n| n.try_normalize().unwrap_or(Vec3::Z).to_array())
                            .collect();
                    } else {
                        normals = vec![[0.0, 0.0, 1.0]; positions.len()];
                    }
                }
                if normals.len() != positions.len()
                    || normals.iter().flatten().any(|v| !v.is_finite())
                {
                    return Err(invalid("normals"));
                }
                if let (Some(joints_mats), Some((joints, weights))) =
                    (skin_joints.as_deref(), skin_inputs.as_ref())
                {
                    apply_linear_blend_skinning(
                        joints_mats,
                        joints,
                        weights,
                        &mut positions,
                        &mut normals,
                        &mut tangents,
                    );
                }
                if uvs.len() != positions.len() || uvs.iter().flatten().any(|v| !v.is_finite()) {
                    return Err(invalid("UV count"));
                }
                let mat = primitive.material();
                let pbr = mat.pbr_metallic_roughness();
                let mut textures: [Option<Texture>; 5] = std::array::from_fn(|_| None);
                for (slot, info) in [pbr.base_color_texture(), pbr.metallic_roughness_texture()]
                    .into_iter()
                    .enumerate()
                {
                    if let Some(info) = info {
                        textures[slot] =
                            Some(resolve_texture(info.texture(), info.tex_coord(), &images)?);
                    }
                }
                if let Some(info) = mat.normal_texture() {
                    textures[2] = Some(resolve_texture(info.texture(), info.tex_coord(), &images)?);
                }
                if let Some(info) = mat.occlusion_texture() {
                    textures[3] = Some(resolve_texture(info.texture(), info.tex_coord(), &images)?);
                }
                if let Some(info) = mat.emissive_texture() {
                    textures[4] = Some(resolve_texture(info.texture(), info.tex_coord(), &images)?);
                }
                for t in textures.iter().flatten() {
                    if primitive
                        .get(&gltf::Semantic::TexCoords(t.tex_coord))
                        .is_none()
                    {
                        return Err(invalid("texture coordinate attribute missing"));
                    }
                }
                if uv1.len() != positions.len()
                    || colors.len() != positions.len()
                    || tangents.len() != positions.len()
                    || uv1
                        .iter()
                        .flatten()
                        .chain(colors.iter().flatten())
                        .chain(tangents.iter().flatten())
                        .any(|v| !v.is_finite())
                {
                    return Err(invalid("UV1/color/tangent attributes"));
                }
                let cc_ext = mat.index().and_then(|idx| {
                    container
                        .json
                        .get("materials")?
                        .get(idx)?
                        .get("extensions")?
                        .get("KHR_materials_clearcoat")
                });
                let clearcoat_factor = cc_ext
                    .and_then(|c| c.get("clearcoatFactor"))
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0) as f32;
                let clearcoat_roughness = cc_ext
                    .and_then(|c| c.get("clearcoatRoughnessFactor"))
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0) as f32;
                let point_size = mat
                    .index()
                    .and_then(|idx| {
                        container
                            .json
                            .get("materials")?
                            .get(idx)?
                            .get("extensions")?
                            .get("BENTLEY_materials_point_style")?
                            .get("diameter")?
                            .as_f64()
                    })
                    .filter(|d| d.is_finite() && *d > 0.0)
                    .map(|d| d as f32)
                    .unwrap_or(3.0);
                let material = Material {
                    alpha_blend: mat.alpha_mode() == gltf::material::AlphaMode::Blend,
                    pattern: None,
                    base_color: pbr.base_color_factor(),
                    metallic: pbr.metallic_factor(),
                    roughness: pbr.roughness_factor(),
                    double_sided: mat.double_sided(),
                    face_forward: true,
                    two_pass: false,
                    lambert: false,
                    emissive: mat.emissive_factor(),
                    normal_scale: mat.normal_texture().map_or(1.0, |i| i.scale()),
                    occlusion_strength: mat.occlusion_texture().map_or(1.0, |i| i.strength()),
                    textures,
                    unlit: has_unlit
                        || mat.index().and_then(|idx| {
                            container
                                .json
                                .get("materials")?
                                .get(idx)?
                                .get("extensions")?
                                .get("KHR_materials_unlit")
                        }).is_some()
                        || topology != PrimitiveTopology::Triangles,
                    topology,
                    point_size,
                    clearcoat_factor,
                    clearcoat_roughness,
                    silhouette_size: 0.0,
                    depth_fail: false,
                    classification: false,
                    color_blend: None,
                    alpha_mask: (mat.alpha_mode() == gltf::material::AlphaMode::Mask)
                        .then(|| mat.alpha_cutoff().unwrap_or(0.5)),
                    feature_id_texture: mesh_feature_entry
                        .and_then(|e| extract_feature_id_texture(e, &g, &images)),
                };
                let vertices: Vec<Vertex> = positions
                    .into_iter()
                    .enumerate()
                    .map(|(i, position)| Vertex {
                        position,
                        normal: normals[i],
                        uv: uvs[i],
                        feature_id: ids[i],
                        uv1: uv1[i],
                        color: colors[i],
                        tangent: tangents[i],
                    })
                    .collect();
                if let Some(edge_prim) = extract_edge_primitive(
                    &g,
                    container.binary,
                    &container.json,
                    mesh.index(),
                    primitive.index(),
                    topology,
                    &indices,
                    &vertices,
                    transform,
                ) {
                    edge_primitives.push(edge_prim);
                }
                primitives.push(Primitive {
                    vertices,
                    indices,
                    transform,
                    material,
                });
            }
        }
        if primitives.len() > limits.max_nodes {
            return Err(DecodeError::Limit("primitive count"));
        }
    }
    if primitives.is_empty() && !data.starts_with(b"b3dm") && !data.starts_with(b"i3dm") {
        return Err(invalid("no renderable triangle primitives"));
    }
    if !instance_positions.is_empty() && !primitives.is_empty() {
        let base = primitives;
        let mut expanded = Vec::with_capacity((base.len() * instance_positions.len()).min(4096));
        for pos in &instance_positions {
            let xform = DMat4::from_translation(*pos);
            for p in &base {
                if expanded.len() >= limits.max_nodes {
                    break;
                }
                let mut inst = p.clone();
                inst.transform = xform * p.transform;
                expanded.push(inst);
            }
        }
        primitives = expanded;
        let mut expanded_edges = Vec::with_capacity((edge_primitives.len() * instance_positions.len()).min(4096));
        for pos in &instance_positions {
            let xform = DMat4::from_translation(*pos);
            for p in &edge_primitives {
                if expanded_edges.len() >= limits.max_nodes {
                    break;
                }
                let mut inst = p.clone();
                inst.transform = xform * p.transform;
                expanded_edges.push(inst);
            }
        }
        edge_primitives = expanded_edges;
    }
    Ok(Content {
        tile_frame: data.starts_with(b"b3dm") || data.starts_with(b"i3dm"),
        primitives,
        edge_primitives,
        rtc_center,
        metadata,
        decoded_bytes,
    })
}

fn json_node_local_matrix(node_json: &Value) -> Option<DMat4> {
    if let Some(arr) = node_json.get("matrix").and_then(Value::as_array) {
        if arr.len() == 16 {
            let mut vals = [0.0f64; 16];
            if arr.iter().enumerate().all(|(i, v)| match v.as_f64() {
                Some(x) if x.is_finite() => {
                    vals[i] = x;
                    true
                }
                _ => false,
            }) {
                return Some(DMat4::from_cols_array(&vals));
            }
        }
    }
    let has_t = node_json.get("translation").is_some();
    let has_r = node_json.get("rotation").is_some();
    let has_s = node_json.get("scale").is_some();
    if !has_t && !has_r && !has_s {
        return None;
    }
    let t = if let Some(arr) = node_json.get("translation").and_then(Value::as_array) {
        if arr.len() != 3 {
            return None;
        }
        let x = arr[0].as_f64()?;
        let y = arr[1].as_f64()?;
        let z = arr[2].as_f64()?;
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return None;
        }
        DVec3::new(x, y, z)
    } else {
        DVec3::ZERO
    };
    let r = if let Some(arr) = node_json.get("rotation").and_then(Value::as_array) {
        if arr.len() != 4 {
            return None;
        }
        let x = arr[0].as_f64()?;
        let y = arr[1].as_f64()?;
        let z = arr[2].as_f64()?;
        let w = arr[3].as_f64()?;
        if !x.is_finite() || !y.is_finite() || !z.is_finite() || !w.is_finite() {
            return None;
        }
        let q = glam::DQuat::from_xyzw(x, y, z, w);
        if q.length_squared() <= 0.0 {
            glam::DQuat::IDENTITY
        } else {
            q.normalize()
        }
    } else {
        glam::DQuat::IDENTITY
    };
    let s = if let Some(arr) = node_json.get("scale").and_then(Value::as_array) {
        if arr.len() != 3 {
            return None;
        }
        let x = arr[0].as_f64()?;
        let y = arr[1].as_f64()?;
        let z = arr[2].as_f64()?;
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return None;
        }
        DVec3::new(x, y, z)
    } else {
        DVec3::ONE
    };
    Some(DMat4::from_scale_rotation_translation(s, r, t))
}

fn apply_gltf_articulations(
    json_root: Option<&Value>,
    json_nodes: Option<&[Value]>,
    local_mats: &mut [DMat4],
    articulation_values: Option<&std::collections::HashMap<String, f64>>,
) {
    let (Some(root), Some(nodes)) = (json_root, json_nodes) else {
        return;
    };
    let Some(art_list) = root
        .get("extensions")
        .and_then(|e| e.get("AGI_articulations"))
        .and_then(|a| a.get("articulations"))
        .and_then(Value::as_array)
    else {
        return;
    };

    #[derive(Clone)]
    struct StageSpec {
        name: String,
        stage_type: String,
        min_val: f64,
        max_val: f64,
        initial_val: f64,
    }

    let mut art_map: std::collections::HashMap<String, Vec<StageSpec>> =
        std::collections::HashMap::new();
    for art in art_list {
        let Some(name) = art.get("name").and_then(Value::as_str) else {
            continue;
        };
        let Some(stages) = art.get("stages").and_then(Value::as_array) else {
            continue;
        };
        let mut parsed = Vec::with_capacity(stages.len());
        for s in stages {
            let Some(sname) = s.get("name").and_then(Value::as_str) else {
                continue;
            };
            let Some(stype) = s.get("type").and_then(Value::as_str) else {
                continue;
            };
            let min_val = s.get("minimumValue").and_then(Value::as_f64).unwrap_or(f64::NEG_INFINITY);
            let max_val = s.get("maximumValue").and_then(Value::as_f64).unwrap_or(f64::INFINITY);
            let initial_val = s.get("initialValue").and_then(Value::as_f64).unwrap_or(0.0);
            parsed.push(StageSpec {
                name: sname.to_string(),
                stage_type: stype.to_string(),
                min_val,
                max_val,
                initial_val,
            });
        }
        art_map.insert(name.to_string(), parsed);
    }

    if art_map.is_empty() {
        return;
    }

    for (idx, node) in nodes.iter().enumerate() {
        if idx >= local_mats.len() {
            break;
        }
        let Some(art_name) = node
            .get("extensions")
            .and_then(|e| e.get("AGI_articulations"))
            .and_then(|a| a.get("articulationName"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        let Some(stages) = art_map.get(art_name) else {
            continue;
        };
        let mut art_mat = DMat4::IDENTITY;
        for stage in stages {
            let key = format!("{art_name} {}", stage.name);
            let raw = articulation_values
                .and_then(|m| m.get(&key))
                .copied()
                .unwrap_or(stage.initial_val);
            if !raw.is_finite() {
                continue;
            }
            let val = raw.clamp(stage.min_val.min(stage.max_val), stage.max_val.max(stage.min_val));
            match stage.stage_type.as_str() {
                "xRotate" => art_mat *= DMat4::from_rotation_x(val.to_radians()),
                "yRotate" => art_mat *= DMat4::from_rotation_y(val.to_radians()),
                "zRotate" => art_mat *= DMat4::from_rotation_z(val.to_radians()),
                "xTranslate" => art_mat *= DMat4::from_translation(DVec3::new(val, 0.0, 0.0)),
                "yTranslate" => art_mat *= DMat4::from_translation(DVec3::new(0.0, val, 0.0)),
                "zTranslate" => art_mat *= DMat4::from_translation(DVec3::new(0.0, 0.0, val)),
                "xScale" => art_mat *= DMat4::from_scale(DVec3::new(val, 1.0, 1.0)),
                "yScale" => art_mat *= DMat4::from_scale(DVec3::new(1.0, val, 1.0)),
                "zScale" => art_mat *= DMat4::from_scale(DVec3::new(1.0, 1.0, val)),
                "uniformScale" => art_mat *= DMat4::from_scale(DVec3::splat(val)),
                _ => {}
            }
        }
        local_mats[idx] *= art_mat;
    }
}

fn sample_gltf_keyframe_indices(
    inputs: &[f32],
    time_sec: Option<f64>,
    interp: gltf::animation::Interpolation,
) -> (usize, usize, f32, usize) {
    let stride = if interp == gltf::animation::Interpolation::CubicSpline {
        3
    } else {
        1
    };
    let val_offset = usize::from(stride == 3);
    let Some(raw_time) = time_sec.filter(|t| t.is_finite()) else {
        return (0, 0, 0.0, val_offset);
    };
    if inputs.len() <= 1 {
        return (0, 0, 0.0, val_offset);
    }
    let min_t = f64::from(inputs[0]);
    let max_t = f64::from(*inputs.last().unwrap_or(&inputs[0]));
    let t = if max_t > min_t {
        if raw_time <= min_t {
            min_t as f32
        } else {
            (min_t + (raw_time - min_t).rem_euclid(max_t - min_t)) as f32
        }
    } else {
        inputs[0]
    };
    let pos = inputs.partition_point(|&k| k <= t);
    if pos == 0 {
        return (0, 0, 0.0, val_offset);
    }
    if pos >= inputs.len() {
        let last = (inputs.len() - 1) * stride + val_offset;
        return (last, last, 0.0, 0);
    }
    let i0 = pos - 1;
    let i1 = pos;
    let k0 = i0 * stride + val_offset;
    if interp == gltf::animation::Interpolation::Step {
        return (k0, k0, 0.0, 0);
    }
    let k1 = i1 * stride + val_offset;
    let dt = (inputs[i1] - inputs[i0]).max(1e-9);
    let alpha = ((t - inputs[i0]) / dt).clamp(0.0, 1.0);
    (k0, k1, alpha, 0)
}

fn sample_vec3_channel(
    inputs: &[f32],
    values: &[[f32; 3]],
    time_sec: Option<f64>,
    interp: gltf::animation::Interpolation,
) -> Option<[f32; 3]> {
    let (k0, k1, alpha, off) = sample_gltf_keyframe_indices(inputs, time_sec, interp);
    let v0 = *values.get(k0 + off)?;
    if k0 == k1 || alpha <= 0.0 {
        return Some(v0);
    }
    let v1 = *values.get(k1 + off).unwrap_or(&v0);
    Some([
        v0[0] + (v1[0] - v0[0]) * alpha,
        v0[1] + (v1[1] - v0[1]) * alpha,
        v0[2] + (v1[2] - v0[2]) * alpha,
    ])
}

fn sample_quat_channel(
    inputs: &[f32],
    values: &[[f32; 4]],
    time_sec: Option<f64>,
    interp: gltf::animation::Interpolation,
) -> Option<[f32; 4]> {
    let (k0, k1, alpha, off) = sample_gltf_keyframe_indices(inputs, time_sec, interp);
    let v0 = *values.get(k0 + off)?;
    if k0 == k1 || alpha <= 0.0 {
        return Some(v0);
    }
    let v1 = *values.get(k1 + off).unwrap_or(&v0);
    let q0 = glam::DQuat::from_array(v0.map(f64::from)).normalize();
    let q1 = glam::DQuat::from_array(v1.map(f64::from)).normalize();
    let q = q0.slerp(q1, f64::from(alpha));
    Some([q.x as f32, q.y as f32, q.z as f32, q.w as f32])
}

fn compute_gltf_world_transforms(
    g: &gltf::Gltf,
    scene: &gltf::Scene,
    json_root: Option<&Value>,
    json_nodes: Option<&[Value]>,
    binary: Option<&[u8]>,
    limits: &DecodeLimits,
    apply_animations: bool,
    articulations: Option<&std::collections::HashMap<String, f64>>,
    animation_time: Option<f64>,
) -> Result<(Vec<DMat4>, Vec<DMat4>), DecodeError> {
    let n_nodes = g.nodes().len();
    let mut local_mats: Vec<DMat4> = g
        .nodes()
        .map(|node| {
            if let Some(m) = json_nodes
                .and_then(|nodes| nodes.get(node.index()))
                .and_then(json_node_local_matrix)
            {
                return m;
            }
            let m = node.transform().matrix();
            DMat4::from_cols_array(&[
                m[0][0] as f64, m[0][1] as f64, m[0][2] as f64, m[0][3] as f64,
                m[1][0] as f64, m[1][1] as f64, m[1][2] as f64, m[1][3] as f64,
                m[2][0] as f64, m[2][1] as f64, m[2][2] as f64, m[2][3] as f64,
                m[3][0] as f64, m[3][1] as f64, m[3][2] as f64, m[3][3] as f64,
            ])
        })
        .collect();
    if apply_animations {
        if let Some(anim) = g.animations().next() {
            let mut override_t: Vec<Option<[f32; 3]>> = vec![None; n_nodes];
        let mut override_r: Vec<Option<[f32; 4]>> = vec![None; n_nodes];
        let mut override_s: Vec<Option<[f32; 3]>> = vec![None; n_nodes];
        for ch in anim.channels() {
            let idx = ch.target().node().index();
            if idx >= n_nodes {
                continue;
            }
            let reader = ch.reader(|b| match b.source() {
                gltf::buffer::Source::Bin => binary,
                _ => None,
            });
            let interp = ch.sampler().interpolation();
            let inputs: Vec<f32> = if animation_time.is_some() {
                reader
                    .read_inputs()
                    .map(|it| it.collect())
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            if let Some(outputs) = reader.read_outputs() {
                match outputs {
                    gltf::animation::util::ReadOutputs::Translations(it) => {
                        let vals: Vec<[f32; 3]> = it.collect();
                        if let Some(t) = sample_vec3_channel(&inputs, &vals, animation_time, interp) {
                            override_t[idx] = Some(t);
                        }
                    }
                    gltf::animation::util::ReadOutputs::Rotations(it) => {
                        let vals: Vec<[f32; 4]> = it.into_f32().collect();
                        if let Some(r) = sample_quat_channel(&inputs, &vals, animation_time, interp) {
                            override_r[idx] = Some(r);
                        }
                    }
                    gltf::animation::util::ReadOutputs::Scales(it) => {
                        let vals: Vec<[f32; 3]> = it.collect();
                        if let Some(s) = sample_vec3_channel(&inputs, &vals, animation_time, interp) {
                            override_s[idx] = Some(s);
                        }
                    }
                    gltf::animation::util::ReadOutputs::MorphTargetWeights(_) => {}
                }
            }
        }
        for node in g.nodes() {
            let idx = node.index();
            if override_t[idx].is_some() || override_r[idx].is_some() || override_s[idx].is_some() {
                let (dt, dr, ds) = node.transform().decomposed();
                let t = DVec3::from_array(override_t[idx].unwrap_or(dt).map(f64::from));
                let r = glam::DQuat::from_array(override_r[idx].unwrap_or(dr).map(f64::from))
                    .normalize();
                let s = DVec3::from_array(override_s[idx].unwrap_or(ds).map(f64::from));
                local_mats[idx] = DMat4::from_scale_rotation_translation(s, r, t);
            }
        }
    }
    }
    apply_gltf_articulations(json_root, json_nodes, &mut local_mats, articulations);
    let mut world_mats = local_mats.clone();
    let mut stack: Vec<(gltf::Node, DMat4, usize, Vec<usize>)> = scene
        .nodes()
        .map(|n| (n, DMat4::IDENTITY, 0usize, Vec::new()))
        .collect();
    let mut visits = 0usize;
    while let Some((node, parent, depth, mut ancestors)) = stack.pop() {
        visits += 1;
        if visits > limits.max_nodes {
            return Err(DecodeError::Limit("node visits"));
        }
        if depth > limits.max_depth {
            return Err(DecodeError::Limit("node depth"));
        }
        if ancestors.contains(&node.index()) {
            return Err(invalid("glTF node cycle"));
        }
        ancestors.push(node.index());
        let world = parent * local_mats[node.index()];
        world_mats[node.index()] = world;
        for child in node.children() {
            stack.push((child, world, depth + 1, ancestors.clone()));
        }
    }
    Ok((world_mats, local_mats))
}

fn apply_linear_blend_skinning(
    joint_mats: &[DMat4],
    joints: &[[u16; 4]],
    weights: &[[f32; 4]],
    positions: &mut [[f32; 3]],
    normals: &mut [[f32; 3]],
    tangents: &mut [[f32; 4]],
) {
    let n = positions.len().min(joints.len()).min(weights.len());
    for i in 0..n {
        let j = joints[i];
        let w = weights[i];
        let sum = w[0] + w[1] + w[2] + w[3];
        if sum <= 1e-6 {
            continue;
        }
        let inv_sum = 1.0 / sum as f64;
        let mut m = DMat4::ZERO;
        for k in 0..4 {
            let wk = w[k] as f64 * inv_sum;
            if wk.abs() > 1e-8 {
                if let Some(&jm) = joint_mats.get(j[k] as usize) {
                    m += jm * wk;
                }
            }
        }
        let p = m.transform_point3(DVec3::from_array(positions[i].map(f64::from)));
        if p.is_finite() {
            positions[i] = [p.x as f32, p.y as f32, p.z as f32];
        }
        let n_vec = m.transform_vector3(DVec3::from_array(normals[i].map(f64::from)));
        if n_vec.is_finite() && n_vec.length_squared() > 1e-12 {
            let nn = n_vec.normalize();
            normals[i] = [nn.x as f32, nn.y as f32, nn.z as f32];
        }
        let t = tangents[i];
        let t_len_sq = t[0] * t[0] + t[1] * t[1] + t[2] * t[2];
        if t_len_sq > 1e-12 {
            let tv = m.transform_vector3(DVec3::new(t[0] as f64, t[1] as f64, t[2] as f64));
            if tv.is_finite() && tv.length_squared() > 1e-12 {
                let tn = tv.normalize();
                tangents[i] = [tn.x as f32, tn.y as f32, tn.z as f32, t[3]];
            }
        }
    }
}
fn expand_primitive_indices(
    mode: gltf::mesh::Mode,
    raw: &[u32],
    restart: Option<u32>,
    vertex_count: usize,
) -> Result<(PrimitiveTopology, Vec<u32>), DecodeError> {
    let is_restart = |idx: u32| restart == Some(idx) && (idx as usize) >= vertex_count;
    let mut out = Vec::new();
    let topology = match mode {
        gltf::mesh::Mode::Points => {
            for &idx in raw {
                if !is_restart(idx) {
                    out.push(idx);
                }
            }
            PrimitiveTopology::Points
        }
        gltf::mesh::Mode::Lines => {
            for sub in raw.split(|&idx| is_restart(idx)) {
                for pair in sub.chunks_exact(2) {
                    out.extend_from_slice(pair);
                }
            }
            PrimitiveTopology::Lines
        }
        gltf::mesh::Mode::LineStrip => {
            for sub in raw.split(|&idx| is_restart(idx)) {
                for w in sub.windows(2) {
                    out.push(w[0]);
                    out.push(w[1]);
                }
            }
            PrimitiveTopology::Lines
        }
        gltf::mesh::Mode::LineLoop => {
            for sub in raw.split(|&idx| is_restart(idx)) {
                if sub.len() >= 2 {
                    for w in sub.windows(2) {
                        out.push(w[0]);
                        out.push(w[1]);
                    }
                    out.push(*sub.last().unwrap());
                    out.push(sub[0]);
                }
            }
            PrimitiveTopology::Lines
        }
        gltf::mesh::Mode::Triangles => {
            for sub in raw.split(|&idx| is_restart(idx)) {
                for tri in sub.chunks_exact(3) {
                    out.extend_from_slice(tri);
                }
            }
            PrimitiveTopology::Triangles
        }
        gltf::mesh::Mode::TriangleStrip => {
            for sub in raw.split(|&idx| is_restart(idx)) {
                for (i, w) in sub.windows(3).enumerate() {
                    if i % 2 == 0 {
                        out.extend_from_slice(&[w[0], w[1], w[2]]);
                    } else {
                        out.extend_from_slice(&[w[1], w[0], w[2]]);
                    }
                }
            }
            PrimitiveTopology::Triangles
        }
        gltf::mesh::Mode::TriangleFan => {
            for sub in raw.split(|&idx| is_restart(idx)) {
                if sub.len() >= 3 {
                    let first = sub[0];
                    for w in sub[1..].windows(2) {
                        out.extend_from_slice(&[first, w[0], w[1]]);
                    }
                }
            }
            PrimitiveTopology::Triangles
        }
    };
    if out.iter().any(|&i| i as usize >= vertex_count) {
        return Err(invalid("primitive index out of range"));
    }
    Ok((topology, out))
}
fn read_edge_visibility_bytes(accessor: &gltf::Accessor<'_>, bin: Option<&[u8]>) -> Option<Vec<u8>> {
    use gltf::accessor::DataType;
    if accessor.dimensions() != gltf::accessor::Dimensions::Scalar {
        return None;
    }
    let elem_size = match accessor.data_type() {
        DataType::U8 => 1usize,
        DataType::U16 => 2usize,
        DataType::U32 => 4usize,
        _ => return None,
    };
    let view = accessor.view()?;
    if view.buffer().index() != 0 {
        return None;
    }
    let bin = bin?;
    let stride = view.stride().unwrap_or(elem_size);
    let base = view.offset() + accessor.offset();
    let count = accessor.count();
    let mut out = Vec::with_capacity(count * elem_size);
    for i in 0..count {
        let off = base + i * stride;
        out.extend_from_slice(bin.get(off..off + elem_size)?);
    }
    Some(out)
}

fn read_scalar_u32(accessor: &gltf::Accessor<'_>, bin: Option<&[u8]>) -> Option<Vec<u32>> {
    use gltf::accessor::DataType;
    if accessor.dimensions() != gltf::accessor::Dimensions::Scalar {
        return None;
    }
    let view = accessor.view()?;
    if view.buffer().index() != 0 {
        return None;
    }
    let bin = bin?;
    let comp_size = match accessor.data_type() {
        DataType::U8 => 1usize,
        DataType::U16 => 2usize,
        DataType::U32 => 4usize,
        _ => return None,
    };
    let stride = view.stride().unwrap_or(comp_size);
    let base = view.offset() + accessor.offset();
    let count = accessor.count();
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let off = base + i * stride;
        let s = bin.get(off..off + comp_size)?;
        let v = match accessor.data_type() {
            DataType::U8 => s[0] as u32,
            DataType::U16 => u16::from_le_bytes([s[0], s[1]]) as u32,
            DataType::U32 => u32::from_le_bytes([s[0], s[1], s[2], s[3]]),
            _ => return None,
        };
        out.push(v);
    }
    Some(out)
}

#[allow(clippy::too_many_arguments)]
fn extract_edge_primitive(
    g: &gltf::Gltf,
    bin: Option<&[u8]>,
    json: &Value,
    mesh_idx: usize,
    prim_idx: usize,
    topology: PrimitiveTopology,
    indices: &[u32],
    vertices: &[Vertex],
    transform: DMat4,
) -> Option<Primitive> {
    let exts = json
        .get("meshes")?
        .get(mesh_idx)?
        .get("primitives")?
        .get(prim_idx)?
        .get("extensions")?;
    let mut edge_indices = Vec::new();
    let mut edge_color = [1.0f32, 1.0, 1.0, 1.0];

    if let Some(ev) = exts.get("EXT_mesh_primitive_edge_visibility") {
        if let Some(cf) = ev
            .get("material")
            .and_then(|m| m.get("colorFactor"))
            .and_then(Value::as_array)
            .filter(|a| a.len() >= 3)
        {
            edge_color = [
                cf[0].as_f64().unwrap_or(1.0) as f32,
                cf[1].as_f64().unwrap_or(1.0) as f32,
                cf[2].as_f64().unwrap_or(1.0) as f32,
                cf.get(3).and_then(Value::as_f64).unwrap_or(1.0) as f32,
            ];
        }
        if topology == PrimitiveTopology::Triangles {
            if let Some(vis_acc_idx) = ev.get("visibility").and_then(Value::as_u64) {
                if let Some(vis_acc) = g.accessors().nth(vis_acc_idx as usize) {
                    if let Some(vis_bytes) = read_edge_visibility_bytes(&vis_acc, bin) {
                        let mut seen = std::collections::HashSet::new();
                        let mut edge_index = 0usize;
                        for tri in indices.chunks_exact(3) {
                            let [v0, v1, v2] = [tri[0], tri[1], tri[2]];
                            for (a, b) in [(v0, v1), (v1, v2), (v2, v0)] {
                                let byte_idx = edge_index / 4;
                                let shift = (edge_index % 4) * 2;
                                edge_index += 1;
                                if byte_idx >= vis_bytes.len() {
                                    break;
                                }
                                let vis_type = (vis_bytes[byte_idx] >> shift) & 0x3;
                                // 0=hidden, 1=silhouette-only, 2+=crease/always-visible
                                if vis_type >= 2 {
                                    let key = (a.min(b), a.max(b));
                                    if seen.insert(key) {
                                        edge_indices.push(a);
                                        edge_indices.push(b);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(line_strings) = ev.get("lineStrings").and_then(Value::as_array) {
            for ls in line_strings {
                let Some(idx_acc) = ls
                    .get("indices")
                    .and_then(Value::as_u64)
                    .and_then(|i| g.accessors().nth(i as usize))
                else {
                    continue;
                };
                let Some(raw) = read_scalar_u32(&idx_acc, bin) else {
                    continue;
                };
                let restart = ls.get("restartIndex").and_then(Value::as_u64).map(|v| v as u32);
                let mut prev: Option<u32> = None;
                for curr in raw {
                    if restart == Some(curr) || (curr as usize) >= vertices.len() {
                        prev = None;
                        continue;
                    }
                    if let Some(p) = prev {
                        edge_indices.push(p);
                        edge_indices.push(curr);
                    }
                    prev = Some(curr);
                }
            }
        }
    }

    if let Some(outline) = exts.get("CESIUM_primitive_outline") {
        if exts.get("EXT_mesh_primitive_edge_visibility").is_none() {
            edge_color = [0.0f32, 0.0, 0.0, 1.0];
        }
        if let Some(idx_acc) = outline
            .get("indices")
            .and_then(Value::as_u64)
            .and_then(|i| g.accessors().nth(i as usize))
        {
            if let Some(raw) = read_scalar_u32(&idx_acc, bin) {
                for pair in raw.chunks_exact(2) {
                    if (pair[0] as usize) < vertices.len() && (pair[1] as usize) < vertices.len() {
                        edge_indices.push(pair[0]);
                        edge_indices.push(pair[1]);
                    }
                }
            }
        }
    }

    if edge_indices.is_empty() {
        return None;
    }
    let is_cesium_outline = exts.get("EXT_mesh_primitive_edge_visibility").is_none()
        && exts.get("CESIUM_primitive_outline").is_some();
    Some(Primitive {
        vertices: vertices.to_vec(),
        indices: edge_indices,
        transform,
        material: Material {
            base_color: edge_color,
            unlit: true,
            alpha_blend: is_cesium_outline,
            topology: PrimitiveTopology::Lines,
            ..Material::default()
        },
    })
}

fn read_accessor_vec3(accessor: &gltf::Accessor<'_>, bin: Option<&[u8]>) -> Option<Vec<[f32; 3]>> {
    use gltf::accessor::DataType;
    if accessor.dimensions() != gltf::accessor::Dimensions::Vec3 {
        return None;
    }
    let view = accessor.view()?;
    if view.buffer().index() != 0 {
        return None;
    }
    let bin = bin?;
    let comp_size = match accessor.data_type() {
        DataType::F32 => 4usize,
        DataType::I16 | DataType::U16 => 2usize,
        DataType::I8 | DataType::U8 => 1usize,
        _ => return None,
    };
    let stride = view.stride().unwrap_or(comp_size * 3);
    let base = view.offset() + accessor.offset();
    let norm = accessor.normalized();
    let count = accessor.count();
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let off = base + i * stride;
        if off + comp_size * 3 > bin.len() {
            return None;
        }
        let s = &bin[off..];
        let v = match accessor.data_type() {
            DataType::F32 => [
                f32::from_le_bytes(s[0..4].try_into().ok()?),
                f32::from_le_bytes(s[4..8].try_into().ok()?),
                f32::from_le_bytes(s[8..12].try_into().ok()?),
            ],
            DataType::I16 => {
                let d = if norm { 32767.0 } else { 1.0 };
                [
                    (i16::from_le_bytes(s[0..2].try_into().ok()?) as f32 / d).max(-1.0),
                    (i16::from_le_bytes(s[2..4].try_into().ok()?) as f32 / d).max(-1.0),
                    (i16::from_le_bytes(s[4..6].try_into().ok()?) as f32 / d).max(-1.0),
                ]
            }
            DataType::U16 => {
                let d = if norm { 65535.0 } else { 1.0 };
                [
                    u16::from_le_bytes(s[0..2].try_into().ok()?) as f32 / d,
                    u16::from_le_bytes(s[2..4].try_into().ok()?) as f32 / d,
                    u16::from_le_bytes(s[4..6].try_into().ok()?) as f32 / d,
                ]
            }
            DataType::I8 => {
                let d = if norm { 127.0 } else { 1.0 };
                [
                    (s[0] as i8 as f32 / d).max(-1.0),
                    (s[1] as i8 as f32 / d).max(-1.0),
                    (s[2] as i8 as f32 / d).max(-1.0),
                ]
            }
            DataType::U8 => {
                let d = if norm { 255.0 } else { 1.0 };
                [s[0] as f32 / d, s[1] as f32 / d, s[2] as f32 / d]
            }
            _ => return None,
        };
        out.push(v);
    }
    Some(out)
}

fn validate_accessors(
    g: &gltf::Gltf,
    bin: Option<&[u8]>,
    limits: &DecodeLimits,
    allow_draco: bool,
) -> Result<(), DecodeError> {
    let bin = bin.unwrap_or(&[]);
    if let Some(buf0) = g.buffers().find(|b| b.index() == 0) {
        if buf0.length() > bin.len() {
            return Err(invalid("BIN buffer length"));
        }
    }
    for view in g.views() {
        if view.buffer().index() == 0 {
            let end = view
                .offset()
                .checked_add(view.length())
                .ok_or(DecodeError::Overflow)?;
            if end > view.buffer().length() {
                return Err(invalid("bufferView exceeds declared buffer"));
            }
            checked_range(bin, view.offset(), view.length())?;
        }
    }
    for accessor in g.accessors() {
        let count = accessor.count();
        let size = accessor.size();
        if count == 0 || count > limits.max_indices || count > u32::MAX as usize {
            return Err(DecodeError::Limit("accessor count"));
        }
        let check = |view: gltf::buffer::View<'_>,
                     offset: usize,
                     count: usize,
                     size: usize|
         -> Result<(), DecodeError> {
            let stride = view.stride().unwrap_or(size);
            if stride < size || !stride.is_multiple_of(accessor.data_type().size()) {
                return Err(invalid("accessor stride"));
            }
            let len = (count - 1)
                .checked_mul(stride)
                .and_then(|n| n.checked_add(size))
                .ok_or(DecodeError::Overflow)?;
            let bytes = checked_range(bin, view.offset(), view.length())?;
            checked_range(bytes, offset, len)?;
            Ok(())
        };
        if let Some(view) = accessor.view() {
            if view.buffer().index() == 0 {
                check(view, accessor.offset(), count, size)?;
            }
        } else if accessor.sparse().is_none() && !allow_draco {
            return Err(invalid("accessor has no storage"));
        }
        if let Some(sparse) = accessor.sparse() {
            let n = sparse.count();
            if n == 0 || n > count {
                return Err(invalid("sparse count"));
            }
            let indices = sparse.indices();
            let values = sparse.values();
            if indices.view().stride().is_some() || values.view().stride().is_some() {
                return Err(invalid("sparse views cannot have stride"));
            }
            if indices.view().buffer().index() == 0 && values.view().buffer().index() == 0 {
                let index_size = indices.index_type().size();
                let index_bytes = checked_range(bin, indices.view().offset(), indices.view().length())?;
                let index_bytes = checked_range(
                    index_bytes,
                    indices.offset(),
                    n.checked_mul(index_size).ok_or(DecodeError::Overflow)?,
                )?;
                let value_bytes = checked_range(bin, values.view().offset(), values.view().length())?;
                checked_range(
                    value_bytes,
                    values.offset(),
                    n.checked_mul(size).ok_or(DecodeError::Overflow)?,
                )?;
                let mut previous = None;
                for b in index_bytes.chunks_exact(index_size) {
                    let id = match index_size {
                        1 => b[0] as u32,
                        2 => u16::from_le_bytes([b[0], b[1]]) as u32,
                        4 => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                        _ => return Err(invalid("sparse index type")),
                    };
                    if id as usize >= count || previous.is_some_and(|p| id <= p) {
                        return Err(invalid("sparse indices must increase and be in range"));
                    }
                    previous = Some(id);
                }
            }
        }
    }
    Ok(())
}
fn read_batch_ids(
    a: gltf::Accessor<'_>,
    bin: Option<&[u8]>,
    count: usize,
    batch: Option<u32>,
) -> Result<Vec<u32>, DecodeError> {
    if a.count() != count
        || a.dimensions() != gltf::accessor::Dimensions::Scalar
        || a.normalized()
        || a.sparse().is_some()
    {
        return Err(DecodeError::Unsupported("batch accessor layout".into()));
    }
    let view = a.view().ok_or_else(|| invalid("batch buffer view"))?;
    if view.buffer().index() != 0 {
        return Ok(vec![0; count]);
    }
    let data = checked_range(
        bin.ok_or_else(|| invalid("batch BIN"))?,
        view.offset(),
        view.length(),
    )?;
    let size = a.data_type().size();
    let stride = view.stride().unwrap_or(size);
    if stride < size {
        return Err(invalid("batch stride"));
    }
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let off = i
            .checked_mul(stride)
            .and_then(|v| v.checked_add(a.offset()))
            .ok_or(DecodeError::Overflow)?;
        let b = checked_range(data, off, size)?;
        let id = match a.data_type() {
            gltf::accessor::DataType::U8 => b[0] as u32,
            gltf::accessor::DataType::U16 => u16::from_le_bytes([b[0], b[1]]) as u32,
            gltf::accessor::DataType::U32 => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            gltf::accessor::DataType::F32 => {
                let v = f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                if !v.is_finite() || v < 0.0 || v.fract() != 0.0 || v as f64 > u32::MAX as f64 {
                    return Err(invalid("batch ID integer"));
                }
                v as u32
            }
            _ => return Err(invalid("batch ID type")),
        };
        if batch.is_some_and(|n| id >= n) {
            return Err(invalid("batch ID exceeds BATCH_LENGTH"));
        }
        out.push(id);
    }
    Ok(out)
}
fn decode_gaussian_spz(container: &Glb<'_>, limits: &DecodeLimits) -> Result<Vec<Primitive>, DecodeError> {
    use std::io::Read;
    let bin = container
        .binary
        .ok_or_else(|| invalid("SPZ missing binary buffer"))?;
    let meshes = container
        .json
        .get("meshes")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("SPZ missing meshes"))?;
    let mut node_xforms: std::collections::HashMap<usize, DMat4> = std::collections::HashMap::new();
    if let Some(nodes) = container.json.get("nodes").and_then(Value::as_array) {
        for n in nodes {
            let m = if let Some(mat) = n.get("matrix").and_then(Value::as_array).filter(|a| a.len() == 16) {
                let mut arr = [0.0; 16];
                for (i, v) in mat.iter().enumerate() {
                    arr[i] = v.as_f64().unwrap_or(if i % 5 == 0 { 1.0 } else { 0.0 });
                }
                DMat4::from_cols_array(&arr)
            } else {
                let t = n.get("translation").and_then(Value::as_array).filter(|a| a.len() == 3)
                    .map(|a| DVec3::new(a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0), a[2].as_f64().unwrap_or(0.0)))
                    .unwrap_or(DVec3::ZERO);
                let r = n.get("rotation").and_then(Value::as_array).filter(|a| a.len() == 4)
                    .map(|a| glam::DQuat::from_xyzw(a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0), a[2].as_f64().unwrap_or(0.0), a[3].as_f64().unwrap_or(1.0)))
                    .unwrap_or(glam::DQuat::IDENTITY);
                let s = n.get("scale").and_then(Value::as_array).filter(|a| a.len() == 3)
                    .map(|a| DVec3::new(a[0].as_f64().unwrap_or(1.0), a[1].as_f64().unwrap_or(1.0), a[2].as_f64().unwrap_or(1.0)))
                    .unwrap_or(DVec3::ONE);
                DMat4::from_scale_rotation_translation(s, r, t)
            };
            if let Some(mi) = n.get("mesh").and_then(Value::as_u64).and_then(|v| usize::try_from(v).ok()) {
                node_xforms.insert(mi, m);
            }
        }
    }
    let mut primitives = Vec::new();
    for (mi, mesh) in meshes.iter().enumerate() {
        let transform = node_xforms.get(&mi).copied().unwrap_or(DMat4::IDENTITY);
        let Some(prims) = mesh.get("primitives").and_then(Value::as_array) else { continue };
        for prim in prims {
            let bv_idx = prim
                .get("extensions")
                .and_then(|e| e.get("KHR_gaussian_splatting"))
                .and_then(|e| e.get("extensions"))
                .and_then(|e| e.get("KHR_gaussian_splatting_compression_spz_2"))
                .and_then(|e| e.get("bufferView"))
                .and_then(Value::as_u64)
                .and_then(|v| usize::try_from(v).ok())
                .ok_or_else(|| invalid("SPZ bufferView"))?;
            let bv = container
                .json
                .get("bufferViews")
                .and_then(|b| b.get(bv_idx))
                .ok_or_else(|| invalid("SPZ missing bufferView"))?;
            let byte_offset = bv.get("byteOffset").and_then(Value::as_u64).and_then(|v| usize::try_from(v).ok()).unwrap_or(0);
            let byte_length = bv.get("byteLength").and_then(Value::as_u64).and_then(|v| usize::try_from(v).ok()).ok_or_else(|| invalid("SPZ bufferView length"))?;
            let gz = checked_range(bin, byte_offset, byte_length)?;
            let mut decoder = flate2::read::GzDecoder::new(gz);
            let mut raw = Vec::new();
            decoder
                .take((limits.max_decoded_bytes as u64).saturating_add(1))
                .read_to_end(&mut raw)
                .map_err(|_| invalid("SPZ gzip decode"))?;
            if raw.len() > limits.max_decoded_bytes {
                return Err(DecodeError::Limit("SPZ decoded bytes"));
            }
            if raw.len() < 16 {
                return Err(invalid("SPZ header"));
            }
            let magic = u32::from_le_bytes(raw[0..4].try_into().unwrap());
            let version = u32::from_le_bytes(raw[4..8].try_into().unwrap());
            let num_points = u32::from_le_bytes(raw[8..12].try_into().unwrap()) as usize;
            let fractional_bits = raw[13];
            if magic != 0x5053_474e || !(2..=3).contains(&version) {
                return Err(invalid("SPZ magic/version"));
            }
            if num_points > limits.max_vertices {
                return Err(DecodeError::Limit("SPZ vertex count"));
            }
            let pos_bytes = num_points * 9;
            let alpha_off = 16 + pos_bytes;
            let color_off = alpha_off + num_points;
            let scale_off = color_off + num_points * 3;
            let rot_off = scale_off + num_points * 3;
            let rot_stride = if version >= 3 { 4 } else { 3 };
            let needed = rot_off;
            if raw.len() < needed {
                return Err(invalid("SPZ truncated payload"));
            }
            let has_rot = raw.len() >= rot_off + num_points * rot_stride;
            let scale = 1.0f32 / (1u32 << fractional_bits.min(24)) as f32;
            const SH_C0: f32 = 0.28209479;
            let mut vertices = Vec::with_capacity(num_points);
            for i in 0..num_points {
                let p = &raw[16 + i * 9..16 + i * 9 + 9];
                let dec24 = |b0: u8, b1: u8, b2: u8| -> f32 {
                    let mut v = (b0 as i32) | ((b1 as i32) << 8) | ((b2 as i32) << 16);
                    if (v & 0x80_0000) != 0 {
                        v |= !0xFF_FFFF;
                    }
                    v as f32 * scale
                };
                let position = [dec24(p[0], p[1], p[2]), dec24(p[3], p[4], p[5]), dec24(p[6], p[7], p[8])];
                let a = raw[alpha_off + i] as f32 / 255.0;
                let c = &raw[color_off + i * 3..color_off + i * 3 + 3];
                let dec_col = |b: u8| -> f32 {
                    (0.5 + SH_C0 * ((b as f32 / 255.0 - 0.5) / 0.15)).clamp(0.0, 1.0).powf(2.2)
                };
                let sc = &raw[scale_off + i * 3..scale_off + i * 3 + 3];
                let dec_scale = |b: u8| -> f32 { (b as f32 / 16.0 - 10.0).exp() };
                let sx = dec_scale(sc[0]);
                let sy = dec_scale(sc[1]);
                let sz = dec_scale(sc[2]);
                let s_diam = (sx * sy * sz).cbrt() * 4.0;
                let quat = if has_rot {
                    let r = &raw[rot_off + i * rot_stride..rot_off + i * rot_stride + rot_stride];
                    if version >= 3 {
                        let mut comp = u32::from_le_bytes([r[0], r[1], r[2], r[3]]);
                        let i_largest = (comp >> 30) as usize;
                        let mut q = [0.0f32; 4];
                        let mut sum_sq = 0.0f32;
                        for idx in (0..4).rev() {
                            if idx != i_largest {
                                let mag = (comp & 0x1ff) as f32 / 511.0 * std::f32::consts::FRAC_1_SQRT_2;
                                let neg = (comp >> 9) & 1 != 0;
                                comp >>= 10;
                                let val = if neg { -mag } else { mag };
                                q[idx] = val;
                                sum_sq += val * val;
                            }
                        }
                        q[i_largest] = (1.0 - sum_sq).max(0.0).sqrt();
                        q
                    } else {
                        let rx = r[0] as f32 / 127.5 - 1.0;
                        let ry = r[1] as f32 / 127.5 - 1.0;
                        let rz = r[2] as f32 / 127.5 - 1.0;
                        let rw = (1.0 - rx * rx - ry * ry - rz * rz).max(0.0).sqrt();
                        [rx, ry, rz, rw]
                    }
                } else {
                    [0.0, 0.0, 0.0, 1.0]
                };
                vertices.push(Vertex {
                    position,
                    normal: [sx, sy, sz],
                    uv: [0.0, 0.0],
                    feature_id: 0,
                    uv1: [s_diam, -1.0],
                    color: [dec_col(c[0]), dec_col(c[1]), dec_col(c[2]), a],
                    tangent: quat,
                });
            }
            let indices: Vec<u32> = (0..num_points as u32).collect();
            primitives.push(Primitive {
                vertices,
                indices,
                transform,
                material: Material {
                    base_color: [1.0, 1.0, 1.0, 1.0],
                    metallic: 0.0,
                    roughness: 1.0,
                    double_sided: true,
                    unlit: true,
                    alpha_blend: true,
                    alpha_mask: None,
                    topology: PrimitiveTopology::Points,
                    point_size: 7.5,
                    ..Default::default()
                },
            });
        }
    }
    Ok(primitives)
}
/// Y-up glTF to Z-up tile frame; used exactly once at the load boundary.
pub fn gltf_y_up_to_z_up() -> DMat4 {
    DMat4::from_rotation_x(std::f64::consts::FRAC_PI_2)
}

/// Low-resolution WGS84 background. It is not a terrain provider.
pub fn globe_mesh(longitudes: u32, latitudes: u32) -> Primitive {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for y in 0..=latitudes {
        let lat = std::f64::consts::FRAC_PI_2 - y as f64 * std::f64::consts::PI / latitudes as f64;
        for x in 0..=longitudes {
            let lon = -std::f64::consts::PI + x as f64 * std::f64::consts::TAU / longitudes as f64;
            let c =
                cesium_math::Cartographic::radians(lon, lat, 0.0).expect("generated coordinates");
            let p = c.to_ecef();
            let n = DVec3::new(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin());
            vertices.push(Vertex {
                position: p.as_vec3().to_array(),
                normal: n.as_vec3().to_array(),
                uv: [x as f32 / longitudes as f32, y as f32 / latitudes as f32],
                feature_id: 0,
                uv1: [0.0; 2],
                color: [1.0; 4],
                tangent: [0.0; 4],
            });
        }
    }
    for y in 0..latitudes {
        for x in 0..longitudes {
            let a = y * (longitudes + 1) + x;
            let b = a + longitudes + 1;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    Primitive {
        vertices,
        indices,
        transform: DMat4::IDENTITY,
        material: Material {
            base_color: [1.0, 1.0, 1.0, 1.0],
            metallic: 0.0,
            roughness: 0.85,
            double_sided: true,
            alpha_mask: None,
            topology: PrimitiveTopology::Triangles,
            ..Default::default()
        },
    }
}

/// Equirectangular 2D globe plane (`SceneMode::Scene2D`) matching `globe_mesh` UVs.
pub fn globe_mesh_2d(longitudes: u32, latitudes: u32) -> Primitive {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for y in 0..=latitudes {
        let lat = std::f64::consts::FRAC_PI_2 - y as f64 * std::f64::consts::PI / latitudes as f64;
        for x in 0..=longitudes {
            let lon = -std::f64::consts::PI + x as f64 * std::f64::consts::TAU / longitudes as f64;
            let p = DVec3::new(lon * cesium_math::WGS84_A, lat * cesium_math::WGS84_A, 0.0);
            vertices.push(Vertex {
                position: p.as_vec3().to_array(),
                normal: [0.0, 0.0, 1.0],
                uv: [x as f32 / longitudes as f32, y as f32 / latitudes as f32],
                feature_id: 0,
                uv1: [0.0; 2],
                color: [1.0; 4],
                tangent: [1.0, 0.0, 0.0, 1.0],
            });
        }
    }
    for y in 0..latitudes {
        for x in 0..longitudes {
            let a = y * (longitudes + 1) + x;
            let b = a + longitudes + 1;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    Primitive {
        vertices,
        indices,
        transform: DMat4::IDENTITY,
        material: Material {
            base_color: [1.0, 1.0, 1.0, 1.0],
            metallic: 0.0,
            roughness: 1.0,
            double_sided: true,
            unlit: true,
            alpha_mask: None,
            topology: PrimitiveTopology::Triangles,
            ..Default::default()
        },
    }
}

pub(crate) fn encode_glb(json: &Value, bin: &[u8]) -> Vec<u8> {
    let mut j = serde_json::to_vec(json).unwrap();
    while !j.len().is_multiple_of(4) {
        j.push(b' ');
    }
    let mut b = bin.to_vec();
    while !b.len().is_multiple_of(4) {
        b.push(0);
    }
    let mut out = b"glTF".to_vec();
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&((28 + j.len() + b.len()) as u32).to_le_bytes());
    out.extend_from_slice(&(j.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend(j);
    out.extend_from_slice(&(b.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend(b);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const GLB: &[u8] = include_bytes!("../../../tests/fixtures/triangle.glb");
    const B3DM: &[u8] = include_bytes!("../../../tests/fixtures/triangle.b3dm");
    #[test]
    fn cesium_binary_batch_table_reference_asset() {
        let bytes = include_bytes!("../../../tests/fixtures/cesium-batch-table-binary.b3dm");
        let content = decode_content(bytes, &DecodeLimits::default()).unwrap();
        let metadata = &content.metadata;
        for i in 0..10 {
            let values = metadata["cartographic"][i].as_array().unwrap();
            assert_eq!(values[0], metadata["Longitude"][i]);
            assert_eq!(values[1], metadata["Latitude"][i]);
            assert_eq!(values[2], metadata["Height"][i]);
            assert_eq!(metadata["code"][i], 255);
        }
        let ids: std::collections::BTreeSet<_> = content
            .primitives
            .iter()
            .flat_map(|p| p.vertices.iter().map(|v| v.feature_id))
            .collect();
        assert_eq!(ids, (0..10).collect());
    }

    #[test]
    fn metadata_and_geometry_share_decoded_budget() {
        let bytes = include_bytes!("../../../tests/fixtures/cesium-batch-table-binary.b3dm");
        let limits = DecodeLimits::default();
        let metadata_bytes = parse_b3dm(bytes, &limits).unwrap().batch_metadata_bytes;
        let complete = decode_content(bytes, &limits).unwrap();
        assert!(metadata_bytes > 0);
        assert!(complete.decoded_bytes > metadata_bytes + 1);
        let bounded = DecodeLimits {
            max_decoded_bytes: complete.decoded_bytes - 1,
            ..limits
        };
        // Each portion fits alone, while their combined retained size does not.
        assert!(metadata_bytes < bounded.max_decoded_bytes);
        assert!(complete.decoded_bytes - metadata_bytes < bounded.max_decoded_bytes);
        assert!(parse_b3dm(bytes, &bounded).is_ok());
        assert!(matches!(
            decode_content(bytes, &bounded),
            Err(DecodeError::Limit(_))
        ));
    }

    #[test]
    fn binary_batch_property_types_and_bounds() {
        let mut bytes = Vec::new();
        for v in [0.0_f64, 1.0] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        for v in [2.0_f32, 3.0, 4.0, 5.0] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        for v in [6_i32, 7, 8, 9, 10, 11] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        for v in 12_u32..20 {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        for v in 20_i16..28 {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        for v in 28_u16..46 {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        bytes.extend(46_u8..78);
        let table = serde_json::json!({
            "scalar":{"byteOffset":0,"componentType":"DOUBLE","type":"SCALAR"},
            "vec2":{"byteOffset":16,"componentType":"FLOAT","type":"VEC2"},
            "vec3":{"byteOffset":32,"componentType":"INT","type":"VEC3"},
            "vec4":{"byteOffset":56,"componentType":"UNSIGNED_INT","type":"VEC4"},
            "mat2":{"byteOffset":88,"componentType":"SHORT","type":"MAT2"},
            "mat3":{"byteOffset":104,"componentType":"UNSIGNED_SHORT","type":"MAT3"},
            "mat4":{"byteOffset":140,"componentType":"UNSIGNED_BYTE","type":"MAT4"}
        });
        let decoded =
            decode_batch_table(table.clone(), &bytes, 2, &DecodeLimits::default()).unwrap();
        assert_eq!(decoded["scalar"][1], 1.0);
        assert_eq!(decoded["vec2"][1], serde_json::json!([4.0, 5.0]));
        assert_eq!(decoded["vec3"][1], serde_json::json!([9, 10, 11]));
        assert_eq!(decoded["vec4"][1], serde_json::json!([16, 17, 18, 19]));
        assert_eq!(decoded["mat2"][1], serde_json::json!([24, 25, 26, 27]));
        assert_eq!(
            decoded["mat3"][1],
            serde_json::json!([37, 38, 39, 40, 41, 42, 43, 44, 45])
        );
        assert_eq!(
            decoded["mat4"][1],
            serde_json::json!((62..78).collect::<Vec<_>>())
        );
        assert!(decode_batch_table(
            table.clone(),
            &bytes[..bytes.len() - 1],
            2,
            &DecodeLimits::default()
        )
        .is_err());
        let mut bad = table.clone();
        bad["vec3"]["byteOffset"] = 33.into();
        assert!(decode_batch_table(bad, &bytes, 2, &DecodeLimits::default()).is_err());
        let mut bad = table.clone();
        bad["vec3"].as_object_mut().unwrap().remove("componentType");
        assert!(decode_batch_table(bad, &bytes, 2, &DecodeLimits::default()).is_err());
        let limits = DecodeLimits {
            max_decoded_bytes: 1,
            ..Default::default()
        };
        assert!(decode_batch_table(table, &bytes, 2, &limits).is_err());
        let signed =
            serde_json::json!({"x":{"byteOffset":0,"componentType":"BYTE","type":"SCALAR"}});
        assert_eq!(
            decode_batch_table(signed, &[255, 127], 2, &DecodeLimits::default()).unwrap()["x"],
            serde_json::json!([-1, 127])
        );
        let floating =
            serde_json::json!({"x":{"byteOffset":0,"componentType":"FLOAT","type":"SCALAR"}});
        assert!(decode_batch_table(
            floating,
            &f32::NAN.to_le_bytes(),
            1,
            &DecodeLimits::default()
        )
        .is_err());
    }
    #[test]
    fn cesium_legacy_b3dm_headers_and_reference_content() {
        let cases: [(&[u8], B3dmHeader); 2] = [
            (
                include_bytes!("../../../tests/fixtures/cesium-batched-deprecated-20.b3dm"),
                B3dmHeader::Legacy20,
            ),
            (
                include_bytes!("../../../tests/fixtures/cesium-batched-deprecated-24.b3dm"),
                B3dmHeader::Legacy24,
            ),
        ];
        for (data, expected) in cases {
            let parsed = parse_b3dm(data, &DecodeLimits::default()).unwrap();
            assert_eq!(parsed.header, expected);
            assert_eq!(parsed.batch_length, 10);
            assert_eq!(parsed.feature_table["BATCH_LENGTH"], 10);
            assert_eq!(parsed.batch_table["id"].as_array().unwrap().len(), 10);
            assert!(parsed.glb.starts_with(b"glTF"));
            let content = decode_content(data, &DecodeLimits::default())
                .expect("decode legacy reference content");
            assert_eq!(content.metadata["id"].as_array().unwrap().len(), 10);
            let ids: std::collections::BTreeSet<_> = content
                .primitives
                .iter()
                .flat_map(|p| p.vertices.iter().map(|v| v.feature_id))
                .collect();
            assert_eq!(ids, (0..10).collect());
        }
    }

    #[test]
    fn cesium_b3dm_invalid_version_empty_payload_and_truncated_legacy() {
        let limits = DecodeLimits::default();
        let mut bad = B3DM.to_vec();
        bad[4..8].copy_from_slice(&2u32.to_le_bytes());
        assert!(parse_b3dm(&bad, &limits).is_err());
        let mut empty = b"b3dm".to_vec();
        for value in [1u32, 28, 0, 0, 0, 0] {
            empty.extend_from_slice(&value.to_le_bytes());
        }
        assert!(parse_b3dm(&empty, &limits).is_err());
        for data in [
            include_bytes!("../../../tests/fixtures/cesium-batched-deprecated-20.b3dm").as_slice(),
            include_bytes!("../../../tests/fixtures/cesium-batched-deprecated-24.b3dm").as_slice(),
        ] {
            for n in 0..data.len() {
                assert!(parse_b3dm(&data[..n], &limits).is_err());
            }
        }
    }
    #[test]
    fn blend_material_decode() {
        let c = decode_content(
            include_bytes!("../../../tests/fixtures/transparent.glb"),
            &Default::default(),
        )
        .unwrap();
        let m = &c.primitives[0].material;
        assert!(m.alpha_blend);
        assert_eq!(m.alpha_mask, None);
        assert_eq!(m.base_color[3], 0.5);
        assert!(m.textures[0].is_some());
    }
    #[test]
    fn containers_and_decode() {
        let c = decode_content(B3DM, &DecodeLimits::default()).unwrap();
        assert_eq!(c.primitives.len(), 1);
        assert_eq!(c.primitives[0].indices, vec![0, 1, 2]);
        assert_eq!(c.metadata["name"][0], "fixture triangle");
    }
    #[test]
    fn every_truncation_rejected_without_panic() {
        for asset in [GLB, B3DM] {
            for n in 0..asset.len() {
                assert!(decode_content(&asset[..n], &DecodeLimits::default()).is_err());
            }
        }
    }
    #[test]
    fn range_overflow_and_limits() {
        assert!(checked_range(&[], usize::MAX, 1).is_err());
        let limits = DecodeLimits {
            max_vertices: 2,
            ..Default::default()
        };
        assert!(decode_content(GLB, &limits).is_err());
        let mut bad = B3DM.to_vec();
        bad[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse_b3dm(&bad, &DecodeLimits::default()).is_err());
    }
    #[test]
    fn test_snowdon_decoding() {
        for name in ["arch_root.glb", "pipes_root.glb", "site_root.glb"] {
            let path = format!("tests/SampleData/models/snowdon/{}", name);
            if let Ok(bytes) = std::fs::read(&path) {
                let res = decode_content(&bytes, &Default::default());
                match res {
                    Ok(c) => println!("{}: OK, primitives={}, rtc={:?}", name, c.primitives.len(), c.rtc_center),
                    Err(e) => println!("{}: ERR {:?}", name, e),
                }
            }
        }
    }

    #[test]
    fn sparse_and_stride() {
        for asset in [
            include_bytes!("../../../tests/fixtures/sparse.glb").as_slice(),
            include_bytes!("../../../tests/fixtures/stride.glb").as_slice(),
        ] {
            let c = decode_content(asset, &Default::default()).unwrap();
            assert_eq!(c.primitives[0].vertices[2].position, [0.0, 40.0, 0.0]);
        }
        let asset = include_bytes!("../../../tests/fixtures/sparse.glb");
        let parsed = parse_glb(asset, &Default::default()).unwrap();
        let mut bin = parsed.binary.unwrap().to_vec();
        bin[1] = 0;
        assert!(decode_content(&encode_glb(&parsed.json, &bin), &Default::default()).is_err());
    }
    #[test]
    fn accessor_and_cycles_rejected() {
        let parsed = parse_glb(GLB, &Default::default()).unwrap();
        for field in ["count", "byteOffset"] {
            let mut j = parsed.json.clone();
            j["accessors"][0][field] = Value::from(u32::MAX);
            assert!(
                decode_content(&encode_glb(&j, parsed.binary.unwrap()), &Default::default())
                    .is_err()
            );
        }
        let mut j = parsed.json.clone();
        j["nodes"][0]["children"] = serde_json::json!([0]);
        assert!(
            decode_content(&encode_glb(&j, parsed.binary.unwrap()), &Default::default()).is_err()
        );
        j = parsed.json.clone();
        j["materials"][0]["emissiveFactor"] = serde_json::json!([1.0, 0.0, 0.0]);
        assert_eq!(
            decode_content(&encode_glb(&j, parsed.binary.unwrap()), &Default::default())
                .unwrap()
                .primitives[0]
                .material
                .emissive,
            [1.0, 0.0, 0.0]
        );
    }
    #[test]
    fn deterministic_corruption_smoke() {
        let mut seed = 0x12345678u64;
        for _ in 0..512 {
            let mut data = B3DM.to_vec();
            for _ in 0..3 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let i = (seed as usize) % data.len();
                data[i] ^= (seed >> 32) as u8;
            }
            let _ = decode_content(
                &data,
                &DecodeLimits {
                    max_vertices: 1000,
                    max_indices: 3000,
                    ..Default::default()
                },
            );
        }
    }
    #[test]
    fn globe_seam_and_axes_match_equirectangular_uvs() {
        let mesh = globe_mesh(8, 4);
        let stride = 9usize;
        let equator = 2 * stride;
        let west = mesh.vertices[equator];
        let middle = mesh.vertices[equator + 4];
        let east = mesh.vertices[equator + 8];
        assert_eq!(west.uv, [0.0, 0.5]);
        assert_eq!(middle.uv, [0.5, 0.5]);
        assert_eq!(east.uv, [1.0, 0.5]);
        assert!(west.position[0] < 0.0);
        assert!(middle.position[0] > 0.0);
        assert!((west.position[0] - east.position[0]).abs() < 1.0);
    }
    #[test]
    fn embedded_and_data_uri_material_channels() {
        for data in [
            include_bytes!("../../../tests/fixtures/textured.glb").as_slice(),
            include_bytes!("../../../tests/fixtures/textured-data-uri.glb").as_slice(),
        ] {
            let content = decode_content(data, &Default::default()).unwrap();
            let p = &content.primitives[0];
            assert!(p.material.textures.iter().all(Option::is_some));
            assert_eq!(p.material.textures[0].as_ref().unwrap().tex_coord, 1);
            assert_eq!(
                p.material.textures[0].as_ref().unwrap().sampler.wrap_s,
                33648
            );
            assert_eq!(p.material.normal_scale, 0.6);
            assert_eq!(p.vertices[0].color, [1.0; 4]);
            assert_eq!(p.vertices[0].tangent, [1.0, 0.0, 0.0, 1.0]);
            let limit = DecodeLimits {
                max_decoded_bytes: 100,
                ..Default::default()
            };
            assert!(decode_content(data, &limit).is_err());
            let limit = DecodeLimits {
                max_image_dimension: 2,
                ..Default::default()
            };
            assert!(decode_content(data, &limit).is_err());
            let parsed = parse_glb(data, &Default::default()).unwrap();
            let mut json = parsed.json.clone();
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] =
                serde_json::json!(2);
            assert!(decode_content(
                &encode_glb(&json, parsed.binary.unwrap()),
                &Default::default()
            )
            .is_err());
        }
    }
    #[test]
    fn axis_rotation() {
        let q = gltf_y_up_to_z_up().transform_vector3(DVec3::Y);
        assert!(q.distance(DVec3::Z) < 1e-14);
    }
    #[test]
    fn draco_glb_decodes() {
        let data = include_bytes!("../../../tests/SampleData/models/ParcLeadMine/ParcLeadMine.glb");
        let content = decode_content(data, &DecodeLimits::default()).unwrap();
        assert!(!content.primitives.is_empty());
        assert!(!content.primitives[0].vertices.is_empty());
    }
    #[test]
    fn primitive_restart_line_strip_decodes() {
        let data = include_bytes!(
            "../../../tests/SampleData/models/PrimitiveRestart/PrimitiveRestartLineStrip.glb"
        );
        let content = decode_content(data, &DecodeLimits::default()).unwrap();
        assert_eq!(content.primitives.len(), 1);
        assert_eq!(
            content.primitives[0].material.topology,
            PrimitiveTopology::Lines
        );
        assert!(!content.primitives[0].indices.is_empty());
    }
    #[test]
    fn json_node_local_matrix_preserves_f64_ecef_translation() {
        let tx = 1234127.2294710164_f64;
        let ty = -5086011.666443127_f64;
        let tz = 3633337.0413351045_f64;
        let node = serde_json::json!({ "translation": [tx, ty, tz] });
        let mat = json_node_local_matrix(&node).unwrap();
        let tr = mat.w_axis.truncate();
        assert!((tr.x - tx).abs() < 1e-6);
        assert!((tr.y - ty).abs() < 1e-6);
        assert!((tr.z - tz).abs() < 1e-6);
    }
    #[test]
    fn agi_articulations_applies_stage_transforms() {
        let root = serde_json::json!({
            "extensions": {
                "AGI_articulations": {
                    "articulations": [
                        {
                            "name": "Fairing",
                            "stages": [
                                {
                                    "name": "Open",
                                    "type": "zRotate",
                                    "minimumValue": -180.0,
                                    "maximumValue": 180.0,
                                    "initialValue": 0.0
                                },
                                {
                                    "name": "Separate",
                                    "type": "xTranslate",
                                    "minimumValue": -100.0,
                                    "maximumValue": 100.0,
                                    "initialValue": 5.0
                                }
                            ]
                        }
                    ]
                }
            }
        });
        let nodes = vec![serde_json::json!({
            "extensions": {
                "AGI_articulations": {
                    "articulationName": "Fairing"
                }
            }
        })];
        let mut mats = vec![DMat4::IDENTITY];
        let mut overrides = std::collections::HashMap::new();
        overrides.insert("Fairing Open".to_string(), 90.0);
        overrides.insert("Fairing Separate".to_string(), -20.0);
        apply_gltf_articulations(Some(&root), Some(&nodes), &mut mats, Some(&overrides));
        let p = mats[0].transform_point3(DVec3::new(1.0, 0.0, 0.0));
        // xTranslate(-20) then zRotate(90deg) => x' = -(-19)? No: zRotate(90) * xTranslate(-20) * (1,0,0) = zRotate(90) * (-19, 0, 0) = (0, -19, 0)
        assert!(p.distance(DVec3::new(0.0, -19.0, 0.0)) < 1e-10);
    }

    #[test]
    fn gltf_animation_channel_sampling() {
        let inputs = [0.0_f32, 1.0, 2.0];
        let vals = [[0.0_f32, 0.0, 0.0], [10.0, 0.0, 0.0], [20.0, 0.0, 0.0]];
        assert_eq!(
            sample_vec3_channel(&inputs, &vals, None, gltf::animation::Interpolation::Linear),
            Some([0.0, 0.0, 0.0])
        );
        let mid = sample_vec3_channel(&inputs, &vals, Some(0.5), gltf::animation::Interpolation::Linear)
            .unwrap();
        assert!((mid[0] - 5.0).abs() < 1e-5);
        // Wraps modulo 2.0: t = 2.5 -> t = 0.5
        let wrap = sample_vec3_channel(&inputs, &vals, Some(2.5), gltf::animation::Interpolation::Linear)
            .unwrap();
        assert!((wrap[0] - 5.0).abs() < 1e-5);
        // Step interpolation holds keyframe 0 at t = 0.75
        let step = sample_vec3_channel(&inputs, &vals, Some(0.75), gltf::animation::Interpolation::Step)
            .unwrap();
        assert_eq!(step, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn zero_scale_gltf_node_skipped_gracefully() {
        let mut bin = Vec::new();
        for f in [0.0_f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0] {
            bin.extend_from_slice(&f.to_le_bytes());
        }
        let json = serde_json::json!({
            "asset": { "version": "2.0" },
            "scene": 0,
            "scenes": [{ "nodes": [0, 1] }],
            "nodes": [
                { "mesh": 0, "scale": [0.0, 0.0, 0.0] },
                { "mesh": 0 }
            ],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
            "buffers": [{ "byteLength": bin.len() }],
            "bufferViews": [{ "buffer": 0, "byteOffset": 0, "byteLength": bin.len() }],
            "accessors": [{
                "bufferView": 0,
                "componentType": 5126,
                "count": 3,
                "type": "VEC3",
                "min": [0.0, 0.0, 0.0],
                "max": [1.0, 1.0, 0.0]
            }]
        });
        let glb = encode_glb(&json, &bin);
        let decoded = decode_content(&glb, &DecodeLimits::default()).unwrap();
        assert_eq!(decoded.primitives.len(), 1);
    }

    #[test]
    fn bentley_materials_point_style_sets_point_size() {
        let mut bin = Vec::new();
        for f in [0.0_f32, 0.0, 0.0, 1.0, 0.0, 0.0] {
            bin.extend_from_slice(&f.to_le_bytes());
        }
        let json = serde_json::json!({
            "asset": { "version": "2.0" },
            "extensionsUsed": ["BENTLEY_materials_point_style"],
            "scene": 0,
            "scenes": [{ "nodes": [0] }],
            "nodes": [{ "mesh": 0 }],
            "materials": [{
                "pbrMetallicRoughness": { "baseColorFactor": [0.0, 0.0, 1.0, 1.0] },
                "extensions": { "BENTLEY_materials_point_style": { "diameter": 14.0 } }
            }],
            "meshes": [{ "primitives": [{ "mode": 0, "material": 0, "attributes": { "POSITION": 0 } }] }],
            "buffers": [{ "byteLength": bin.len() }],
            "bufferViews": [{ "buffer": 0, "byteOffset": 0, "byteLength": bin.len() }],
            "accessors": [{
                "bufferView": 0,
                "componentType": 5126,
                "count": 2,
                "type": "VEC3",
                "min": [0.0, 0.0, 0.0],
                "max": [1.0, 0.0, 0.0]
            }]
        });
        let glb = encode_glb(&json, &bin);
        let decoded = decode_content(&glb, &DecodeLimits::default()).unwrap();
        assert_eq!(decoded.primitives.len(), 1);
        assert_eq!(decoded.primitives[0].material.topology, PrimitiveTopology::Points);
        assert!((decoded.primitives[0].material.point_size - 14.0).abs() < 1e-6);
    }
}
