//! EXT_meshopt_compression and KHR_meshopt_compression decoder for glTF.
use crate::DecodeError;
use serde_json::Value;

/// Decodes bufferViews compressed with `EXT_meshopt_compression` or `KHR_meshopt_compression`.
/// Returns newly assembled binary buffer if any meshopt extensions were unpacked.
pub fn decode_meshopt_buffers(
    json: &mut Value,
    binary: Option<&[u8]>,
) -> Result<Option<Vec<u8>>, DecodeError> {
    let buffer_views = match json.get_mut("bufferViews").and_then(Value::as_array_mut) {
        Some(views) => views,
        None => return Ok(None),
    };

    let has_meshopt = buffer_views.iter().any(|bv| {
        bv.get("extensions")
            .and_then(|ext| {
                ext.get("EXT_meshopt_compression")
                    .or_else(|| ext.get("KHR_meshopt_compression"))
            })
            .is_some()
    });

    if !has_meshopt {
        return Ok(None);
    }

    let bin = binary.unwrap_or(&[]);
    let mut new_bin = bin.to_vec();

    for bv in buffer_views.iter_mut() {
        let ext_val = match bv.get_mut("extensions").and_then(Value::as_object_mut) {
            Some(exts) => {
                if let Some(val) = exts.remove("EXT_meshopt_compression") {
                    val
                } else if let Some(val) = exts.remove("KHR_meshopt_compression") {
                    val
                } else {
                    continue;
                }
            }
            None => continue,
        };

        let src_offset = ext_val.get("byteOffset").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let src_len = ext_val.get("byteLength").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let count = ext_val.get("count").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let stride = ext_val.get("byteStride").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let mode = ext_val.get("mode").and_then(|v| v.as_str()).unwrap_or("ATTRIBUTES");
        let filter = ext_val.get("filter").and_then(|v| v.as_str()).unwrap_or("NONE");

        if src_offset + src_len > bin.len() {
            return Err(DecodeError::Invalid("meshopt buffer offset out of bounds".into()));
        }
        let src = &bin[src_offset..src_offset + src_len];

        let mut decoded = vec![0u8; count * stride];

        match mode {
            "ATTRIBUTES" => {
                meshoptimizer::decode_vertex_buffer(
                    &mut decoded,
                    count,
                    stride,
                    src,
                    src_len,
                )
                .map_err(|e| DecodeError::Invalid(format!("meshopt decode vertex: {:?}", e)))?;

                match filter {
                    "OCTAHEDRAL" => {
                        meshoptimizer::decode_filter_oct(&mut decoded, count, stride)
                            .map_err(|e| DecodeError::Invalid(format!("meshopt filter oct: {:?}", e)))?;
                    }
                    "QUATERNION" => {
                        meshoptimizer::decode_filter_quat(&mut decoded, count, stride)
                            .map_err(|e| DecodeError::Invalid(format!("meshopt filter quat: {:?}", e)))?;
                    }
                    "EXPONENTIAL" => {
                        meshoptimizer::decode_filter_exp(&mut decoded, count, stride)
                            .map_err(|e| DecodeError::Invalid(format!("meshopt filter exp: {:?}", e)))?;
                    }
                    _ => {}
                }
            }
            "TRIANGLES" => {
                if stride == 2 {
                    let mut indices = vec![0u16; count];
                    meshoptimizer::decode_index_buffer(
                        &mut indices,
                        count,
                        src,
                        src_len,
                    )
                    .map_err(|e| DecodeError::Invalid(format!("meshopt decode triangles u16: {:?}", e)))?;
                    decoded.copy_from_slice(bytemuck::cast_slice(&indices));
                } else if stride == 4 {
                    let mut indices = vec![0u32; count];
                    meshoptimizer::decode_index_buffer(
                        &mut indices,
                        count,
                        src,
                        src_len,
                    )
                    .map_err(|e| DecodeError::Invalid(format!("meshopt decode triangles u32: {:?}", e)))?;
                    decoded.copy_from_slice(bytemuck::cast_slice(&indices));
                } else {
                    return Err(DecodeError::Invalid("invalid meshopt triangle index stride".into()));
                }
            }
            "INDICES" => {
                if stride == 2 {
                    let mut indices = vec![0u16; count];
                    meshoptimizer::decode_index_sequence(
                        &mut indices,
                        count,
                        src,
                        src_len,
                    )
                    .map_err(|e| DecodeError::Invalid(format!("meshopt decode index seq u16: {:?}", e)))?;
                    decoded.copy_from_slice(bytemuck::cast_slice(&indices));
                } else if stride == 4 {
                    let mut indices = vec![0u32; count];
                    meshoptimizer::decode_index_sequence(
                        &mut indices,
                        count,
                        src,
                        src_len,
                    )
                    .map_err(|e| DecodeError::Invalid(format!("meshopt decode index seq u32: {:?}", e)))?;
                    decoded.copy_from_slice(bytemuck::cast_slice(&indices));
                } else {
                    return Err(DecodeError::Invalid("invalid meshopt index seq stride".into()));
                }
            }
            _ => return Err(DecodeError::Invalid(format!("unsupported meshopt mode: {}", mode))),
        }

        while new_bin.len() % 4 != 0 {
            new_bin.push(0);
        }
        let new_offset = new_bin.len();
        new_bin.extend_from_slice(&decoded);

        if let Some(bv_obj) = bv.as_object_mut() {
            bv_obj.insert("buffer".into(), serde_json::json!(0));
            bv_obj.insert("byteOffset".into(), serde_json::json!(new_offset));
            bv_obj.insert("byteLength".into(), serde_json::json!(decoded.len()));
            if let Some(exts) = bv_obj.get_mut("extensions").and_then(Value::as_object_mut) {
                if exts.is_empty() {
                    bv_obj.remove("extensions");
                }
            }
        }
    }

    if let Some(req) = json.get_mut("extensionsRequired").and_then(Value::as_array_mut) {
        req.retain(|v| v.as_str() != Some("EXT_meshopt_compression") && v.as_str() != Some("KHR_meshopt_compression"));
    }

    if let Some(buffers) = json.get_mut("buffers").and_then(Value::as_array_mut) {
        if let Some(buf0) = buffers.get_mut(0) {
            buf0["byteLength"] = serde_json::json!(new_bin.len());
        }
        if buffers.len() > 1 {
            buffers.truncate(1);
        }
    }

    Ok(Some(new_bin))
}
