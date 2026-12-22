//! Small viewer SDK. Native streaming and browser static loading share the same renderer.
use cesium_formats::{
    globe_mesh, globe_mesh_2d, gltf_y_up_to_z_up, Content, DecodeLimits, Material, PointCloud,
    Primitive, Vertex,
};
use cesium_math::{linear_part, Camera};
use cesium_renderer::{BaseColorTexture, FeatureRef, GpuMesh, PointStyle, RenderError, Renderer};
use cesium_streaming::Residency;
use cesium_tiles::{ContentState, Selection, Tileset};
use glam::{DMat3, DMat4, DVec3};
use std::collections::{BTreeMap, HashMap};

#[cfg(not(target_arch = "wasm32"))]
pub mod native;
#[cfg(target_arch = "wasm32")]
pub mod web;

pub mod camera_control;
pub mod clock;
#[cfg(test)]
mod ellipsoid_tests;
pub mod entities;
pub mod entity_framing;
pub mod entity_material;
pub mod entity_resources;
pub mod geodesic;
mod geographic;
#[cfg(test)]
mod geographic_case_tests;
pub mod geojson;
pub mod sandcastle_ui;
pub mod imagery;
pub mod clouds;
pub mod panorama;
pub mod particles;
pub mod voxels;
pub mod label;
pub mod label_appearance;
pub mod outline;
pub mod plane;
#[cfg(test)]
mod primitive_fill_tests;
pub mod primitive_instances;
pub mod screen;
pub mod screen_options;
pub mod terrain;
pub mod tile_style;
pub mod widgets;

pub fn limits() -> DecodeLimits {
    DecodeLimits {
        max_input_bytes: 512 * 1024 * 1024,
        max_decoded_bytes: 512 * 1024 * 1024,
        max_nodes: 1_000_000,
        ..Default::default()
    }
}
pub struct Orbit {
    pub target: DVec3,
    pub distance: f64,
    pub yaw: f64,
    pub pitch: f64,
    basis: DMat3,
    minimum_distance: f64,
    globe_mode: bool,
    pub orthographic: Option<f64>,
    view: Option<camera_control::Pose>,
}
impl Orbit {
    pub fn new(target: DVec3, radius: f64) -> Self {
        let up = target.try_normalize().unwrap_or(DVec3::Z);
        let east = if up.z.abs() > 0.99 {
            DVec3::X
        } else {
            DVec3::Z.cross(up).normalize()
        };
        Self {
            target,
            distance: (radius * 4.0).max(100.0),
            yaw: 0.5,
            pitch: 0.6,
            basis: DMat3::from_cols(east, up.cross(east), up),
            minimum_distance: 1.0,
            globe_mode: false,
            orthographic: None,
            view: None,
        }
    }
    pub fn earth() -> Self {
        let mut orbit = Self::new(DVec3::ZERO, cesium_math::WGS84_A);
        orbit.distance = cesium_math::WGS84_A * 2.02;
        orbit.globe_mode = true;
        orbit.minimum_distance = 10.0; // Minimum radial height above the local WGS84 surface.
        orbit.yaw = 96.0f64.to_radians();
        orbit.pitch = 26.0f64.to_radians();
        orbit
    }
    fn direction(&self) -> DVec3 {
        self.basis
            * DVec3::new(
                self.yaw.cos() * self.pitch.cos(),
                self.yaw.sin() * self.pitch.cos(),
                self.pitch.sin(),
            )
    }
    fn surface_radius(&self) -> f64 {
        cesium_math::ray_ellipsoid(DVec3::ZERO, self.direction()).expect("finite earth direction")
    }
    pub fn height(&self) -> f64 {
        if let Some(view) = self.view {
            return cesium_math::Cartographic::from_ecef(view.eye).map_or(10., |c| c.height);
        }
        if self.globe_mode {
            self.distance - self.surface_radius()
        } else {
            self.distance
        }
    }
    pub fn drag(&mut self, dx: f64, dy: f64) {
        if let Some(view) = &mut self.view {
            view.drag(dx, dy);
            return;
        }
        if !dx.is_finite() || !dy.is_finite() {
            return;
        }
        let height = self.height();
        let speed = if self.globe_mode {
            (height / cesium_math::WGS84_A).clamp(1e-6, 1.0)
        } else {
            1.0
        };
        self.yaw = (self.yaw - dx * 0.005 * speed).rem_euclid(std::f64::consts::TAU);
        let limit = if self.globe_mode {
            std::f64::consts::FRAC_PI_2 - 1e-6
        } else {
            1.4
        };
        self.pitch = (self.pitch + dy * 0.005 * speed).clamp(-limit, limit);
        if self.globe_mode {
            self.distance = self.surface_radius() + height.max(self.minimum_distance);
        }
    }
    /// Positive steps zoom in. Globe zoom scales height, rather than distance to Earth's centre.
    pub fn zoom(&mut self, delta: f64) {
        if let Some(view) = &mut self.view {
            view.zoom(delta);
            return;
        }
        if !delta.is_finite() {
            return;
        }
        let scale = (-delta.clamp(-100.0, 100.0) * 0.1).exp();
        let surface = if self.globe_mode {
            self.surface_radius()
        } else {
            0.0
        };
        self.distance = surface
            + ((self.distance - surface) * scale)
                .clamp(self.minimum_distance, 100_000_000.0 - surface);
    }
    pub fn camera(&self, w: u32, h: u32) -> Camera {
        let mut camera = if let Some(view) = self.view {
            view.camera(w, h)
        } else {
            let dir = DVec3::new(
                self.yaw.cos() * self.pitch.cos(),
                self.yaw.sin() * self.pitch.cos(),
                self.pitch.sin(),
            );
            let mut camera = Camera::look_at(
                self.target + self.basis * dir * self.distance,
                self.target,
                self.basis.z_axis,
                w,
                h,
            )
            .expect("bounded orbit camera");
            camera.near = if self.globe_mode {
                (self.height() * 0.01).clamp(0.1, 1000.0)
            } else {
                (self.distance * 1e-5).clamp(0.1, 1000.0)
            };
            camera
        };
        if let Some(h) = self.orthographic {
            let half_h = if h > 0.0 {
                h
            } else {
                (self.distance * (camera.fovy * 0.5).tan()).max(0.5)
            };
            camera.fovy = -half_h;
        }
        camera
    }
}
struct ResidentContent {
    meshes: Vec<GpuMesh>,
    edge_meshes: Vec<GpuMesh>,
    metadata: serde_json::Value,
    point_resolution: Option<f64>,
}

/// Implemented subset of Cesium point cloud shading options.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct PointCloudOptions {
    pub point_size: f32,
    pub attenuation: bool,
    pub geometric_error_scale: f64,
    pub maximum_attenuation: Option<f32>,
    pub base_resolution: Option<f64>,
    pub normal_shading: bool,
    pub back_face_culling: bool,
}
impl Default for PointCloudOptions {
    fn default() -> Self {
        Self {
            point_size: 1.0,
            attenuation: false,
            geometric_error_scale: 1.0,
            maximum_attenuation: None,
            base_resolution: None,
            normal_shading: true,
            back_face_culling: false,
        }
    }
}
impl PointCloudOptions {
    fn style(
        self,
        tile_error: Option<f64>,
        estimate: f64,
        default_max: f32,
    ) -> Result<PointStyle, RenderError> {
        let positive = |v: f64| v.is_finite() && v >= 0.0;
        if !positive(self.geometric_error_scale)
            || self.base_resolution.is_some_and(|v| !positive(v))
        {
            return Err(RenderError("invalid point cloud options".into()));
        }
        let error = tile_error
            .filter(|&v| v > 0.0)
            .or(self.base_resolution)
            .unwrap_or(estimate)
            * self.geometric_error_scale;
        if !positive(error) || error > f32::MAX as f64 {
            return Err(RenderError("point geometric error out of range".into()));
        }
        let style = PointStyle {
            size: self.point_size,
            geometric_error: self.attenuation.then_some(error as f32),
            maximum_attenuation: self.maximum_attenuation.unwrap_or(default_max),
            normal_shading: self.normal_shading,
            back_face_culling: self.back_face_culling,
        };
        // Renderer validates again when the style is applied to an actual mesh.
        if !style.size.is_finite()
            || !(1.0..=4096.0).contains(&style.size)
            || !style.maximum_attenuation.is_finite()
            || !(1.0..=4096.0).contains(&style.maximum_attenuation)
        {
            return Err(RenderError("invalid point cloud size".into()));
        }
        Ok(style)
    }
}

fn estimated_point_resolution(cloud: &PointCloud) -> f64 {
    if cloud.points.is_empty() {
        return 0.0;
    }
    let mut min = DVec3::splat(f64::INFINITY);
    let mut max = DVec3::splat(f64::NEG_INFINITY);
    for p in &cloud.points {
        let v = DVec3::from_array(p.position.map(f64::from));
        min = min.min(v);
        max = max.max(v);
    }
    let d = max - min;
    (d.x * d.y * d.z / cloud.points.len() as f64).cbrt()
}
struct GeoLayer {
    meshes: Vec<GpuMesh>,
    features: Vec<serde_json::Value>,
    center: DVec3,
    radius: f64,
}
struct ResidentEntity {
    spec: entities::Entity,
    ground_height: Option<f64>,
    terrain_revision: u64,
    mesh: GpuMesh,
    local_transform: DMat4,
    extra_meshes: Vec<(GpuMesh, DMat4)>,
    model_radius: f64,
    outline: Option<GpuMesh>,
    visible: bool,
}

#[allow(clippy::too_many_arguments)]
fn tile_debug_color(id: usize) -> [f32; 4] {
    let h = ((id as f64 * 0.618033988749895) % 1.0) * 6.0;
    let x = 1.0 - ((h % 2.0) - 1.0).abs();
    let (r, g, b) = match h as u32 % 6 {
        0 => (1.0, x, 0.2),
        1 => (x, 1.0, 0.2),
        2 => (0.2, 1.0, x),
        3 => (0.2, x, 1.0),
        4 => (x, 0.2, 1.0),
        _ => (1.0, 0.2, x),
    };
    [r as f32, g as f32, b as f32, 1.0]
}

fn blend_style_pixel(
    base: [u8; 4],
    color: Option<[f32; 4]>,
    visible: bool,
    blend_mode: u32,
    blend_amount: f32,
    any_transparent: &mut bool,
) -> [u8; 4] {
    if !visible {
        *any_transparent = true;
        return [0, 0, 0, 0];
    }
    if let Some(c) = color {
        let to_lin = |s: f32| {
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        let to_srgb = |l: f32| {
            let l = l.clamp(0.0, 1.0);
            let s = if l <= 0.0031308 {
                l * 12.92
            } else {
                1.055 * l.powf(1.0 / 2.4) - 0.055
            };
            (s * 255.0).round().clamp(0.0, 255.0) as u8
        };
        let (r, g, b) = match blend_mode {
            1 => (
                (c[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                (c[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                (c[2].clamp(0.0, 1.0) * 255.0).round() as u8,
            ),
            2 => {
                let t = blend_amount.clamp(0.0, 1.0);
                (
                    to_srgb(to_lin(base[0] as f32 / 255.0) * (1.0 - t) + to_lin(c[0]) * t),
                    to_srgb(to_lin(base[1] as f32 / 255.0) * (1.0 - t) + to_lin(c[1]) * t),
                    to_srgb(to_lin(base[2] as f32 / 255.0) * (1.0 - t) + to_lin(c[2]) * t),
                )
            }
            _ => (
                to_srgb(to_lin(base[0] as f32 / 255.0) * c[0]),
                to_srgb(to_lin(base[1] as f32 / 255.0) * c[1]),
                to_srgb(to_lin(base[2] as f32 / 255.0) * c[2]),
            ),
        };
        let a = (base[3] as f32 * c[3]).clamp(0.0, 255.0).round() as u8;
        if a < 255 {
            *any_transparent = true;
        }
        [r, g, b, a]
    } else {
        base
    }
}

fn apply_feature_id_texture_style(
    p: &mut cesium_formats::Primitive,
    fit: &cesium_formats::FeatureIdTexture,
    metadata: &serde_json::Value,
    bth: Option<&cesium_renderer::batch_table_hierarchy::BatchTableHierarchy>,
    style: &crate::tile_style::TileStyle,
    feature_cache: &mut HashMap<u32, (bool, Option<[f32; 4]>)>,
) {
    let base_tex = p.material.textures[0].as_ref();
    let eval_fid = |fid: u32, cache: &mut HashMap<u32, (bool, Option<[f32; 4]>)>| {
        if fit.null_feature_id == Some(fid) {
            (true, None)
        } else {
            *cache.entry(fid).or_insert_with(|| {
                style.evaluate_feature_with_hierarchy(fid, metadata, bth)
            })
        }
    };
    let (w, h, rgba, any_transparent) = if let Some(bt) = base_tex.filter(|bt| {
        bt.tex_coord != fit.texture.tex_coord
            && p.material.topology == cesium_formats::PrimitiveTopology::Triangles
            && p.indices.len() >= 3
    }) {
        let w = bt.image.width.max(1);
        let h = bt.image.height.max(1);
        let mut rgba = if bt.image.rgba.len() == (w * h * 4) as usize {
            bt.image.rgba.clone()
        } else {
            let mut buf = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h {
                let v = (y as f32 + 0.5) / h as f32;
                for x in 0..w {
                    let u = (x as f32 + 0.5) / w as f32;
                    buf.extend_from_slice(&bt.sample_nearest(u, v));
                }
            }
            buf
        };
        let mut any_transparent = false;
        let vert_uv = |v: &cesium_formats::Vertex, tc: u32| -> [f32; 2] {
            if tc == 1 { v.uv1 } else { v.uv }
        };
        for tri in p.indices.chunks_exact(3) {
            let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            if i0 >= p.vertices.len() || i1 >= p.vertices.len() || i2 >= p.vertices.len() {
                continue;
            }
            let a = vert_uv(&p.vertices[i0], bt.tex_coord);
            let b = vert_uv(&p.vertices[i1], bt.tex_coord);
            let c = vert_uv(&p.vertices[i2], bt.tex_coord);
            let fa = vert_uv(&p.vertices[i0], fit.texture.tex_coord);
            let fb = vert_uv(&p.vertices[i1], fit.texture.tex_coord);
            let fc = vert_uv(&p.vertices[i2], fit.texture.tex_coord);
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if area.abs() < 1e-12 {
                continue;
            }
            let inv_area = 1.0 / area;
            let min_u = a[0].min(b[0]).min(c[0]);
            let max_u = a[0].max(b[0]).max(c[0]);
            let min_v = a[1].min(b[1]).min(c[1]);
            let max_v = a[1].max(b[1]).max(c[1]);
            let shift_u0 = min_u.floor() as i32;
            let shift_u1 = max_u.floor() as i32;
            let shift_v0 = min_v.floor() as i32;
            let shift_v1 = max_v.floor() as i32;
            if (shift_u1 - shift_u0).abs() > 4 || (shift_v1 - shift_v0).abs() > 4 {
                continue;
            }
            for su in shift_u0..=shift_u1 {
                for sv in shift_v0..=shift_v1 {
                    let x0 = (((min_u - su as f32) * w as f32).floor() as i32).clamp(0, w as i32 - 1);
                    let x1 = (((max_u - su as f32) * w as f32).ceil() as i32).clamp(0, w as i32 - 1);
                    let y0 = (((min_v - sv as f32) * h as f32).floor() as i32).clamp(0, h as i32 - 1);
                    let y1 = (((max_v - sv as f32) * h as f32).ceil() as i32).clamp(0, h as i32 - 1);
                    for py in y0..=y1 {
                        let pv = (py as f32 + 0.5) / h as f32 + sv as f32;
                        for px in x0..=x1 {
                            let pu = (px as f32 + 0.5) / w as f32 + su as f32;
                            let w0 = ((b[0] - pu) * (c[1] - pv) - (b[1] - pv) * (c[0] - pu)) * inv_area;
                            let w1 = ((c[0] - pu) * (a[1] - pv) - (c[1] - pv) * (a[0] - pu)) * inv_area;
                            let w2 = 1.0 - w0 - w1;
                            if w0 >= -1e-3 && w1 >= -1e-3 && w2 >= -1e-3 {
                                let fu = w0 * fa[0] + w1 * fb[0] + w2 * fc[0];
                                let fv = w0 * fa[1] + w1 * fb[1] + w2 * fc[1];
                                let fid = fit.sample_feature_id(fu, fv);
                                let (visible, color) = eval_fid(fid, feature_cache);
                                let idx = ((py as u32 * w + px as u32) * 4) as usize;
                                let base = [rgba[idx], rgba[idx + 1], rgba[idx + 2], rgba[idx + 3]];
                                let out = blend_style_pixel(
                                    base,
                                    color,
                                    visible,
                                    style.color_blend_mode,
                                    style.color_blend_amount,
                                    &mut any_transparent,
                                );
                                rgba[idx..idx + 4].copy_from_slice(&out);
                            }
                        }
                    }
                }
            }
        }
        (w, h, rgba, any_transparent)
    } else {
        let (w, h) = match base_tex {
            Some(bt) => (
                bt.image.width.max(fit.texture.image.width).max(1),
                bt.image.height.max(fit.texture.image.height).max(1),
            ),
            None => (
                fit.texture.image.width.max(1),
                fit.texture.image.height.max(1),
            ),
        };
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        let mut any_transparent = false;
        for y in 0..h {
            let v = (y as f32 + 0.5) / h as f32;
            for x in 0..w {
                let u = (x as f32 + 0.5) / w as f32;
                let fid = fit.sample_feature_id(u, v);
                let (visible, color) = eval_fid(fid, feature_cache);
                let base = base_tex
                    .map(|bt| bt.sample_nearest(u, v))
                    .unwrap_or([255, 255, 255, 255]);
                let out = blend_style_pixel(
                    base,
                    color,
                    visible,
                    style.color_blend_mode,
                    style.color_blend_amount,
                    &mut any_transparent,
                );
                rgba.extend_from_slice(&out);
            }
        }
        (w, h, rgba, any_transparent)
    };
    let sampler = base_tex.map(|bt| bt.sampler).unwrap_or(fit.texture.sampler);
    let tex_coord = base_tex
        .map(|bt| bt.tex_coord)
        .unwrap_or(fit.texture.tex_coord);
    p.material.textures[0] = Some(cesium_formats::Texture {
        image: std::sync::Arc::new(cesium_formats::TextureImage {
            width: w,
            height: h,
            rgba,
         compressed: None }),
        sampler,
        tex_coord,
    });
    p.material.base_color = [1.0, 1.0, 1.0, 1.0];
    if style.unlit {
        p.material.unlit = true;
    }
    if any_transparent {
        p.material.alpha_blend = true;
    }
    for v in &mut p.vertices {
        v.color = [1.0, 1.0, 1.0, 1.0];
    }
}

fn commit_content_to_slot(
    renderer: &mut Renderer,
    id: usize,
    mut content: Content,
    model: DMat4,
    clip_enabled: bool,
    style: Option<&tile_style::TileStyle>,
    debug_colorize_tiles: bool,
    cache: &mut Residency<usize>,
    contents: &mut HashMap<usize, ResidentContent>,
    tileset: Option<&mut Tileset>,
) -> Result<(), RenderError> {
    if let Some(style) = style {
        let bth = content
            .metadata
            .get("extensions")
            .and_then(|e| e.get("3DTILES_batch_table_hierarchy"))
            .and_then(|ext| {
                cesium_renderer::batch_table_hierarchy::BatchTableHierarchy::new(Some(ext), None)
                    .ok()
            });
        let mut extra_prims = Vec::new();
        for p in &mut content.primitives {
            let mut feature_cache: HashMap<u32, (bool, Option<[f32; 4]>)> = HashMap::new();
            if let Some(fit) = p.material.feature_id_texture.clone() {
                apply_feature_id_texture_style(
                    p,
                    &fit,
                    &content.metadata,
                    bth.as_ref(),
                    style,
                    &mut feature_cache,
                );
                continue;
            }
            let mut styled_color = false;
            let mut has_unstyled = false;
            let mut has_opaque = false;
            let mut has_blend = false;
            for v in &mut p.vertices {
                let (visible, color) = *feature_cache.entry(v.feature_id).or_insert_with(|| {
                    style.evaluate_feature_with_hierarchy(
                        v.feature_id,
                        &content.metadata,
                        bth.as_ref(),
                    )
                });
                if !visible {
                    v.color = [0.0, 0.0, 0.0, 0.0];
                    v.position = [f32::NAN, f32::NAN, f32::NAN];
                } else if let Some(c) = color {
                    v.color = [c[0], c[1], c[2], c[3]];
                    styled_color = true;
                    if c[3] < 1.0 {
                        has_blend = true;
                    } else {
                        has_opaque = true;
                    }
                } else {
                    has_unstyled = true;
                }
            }
            let split_textured_unstyled = styled_color
                && has_unstyled
                && !content.metadata.is_null()
                && p.material.textures[0].is_some()
                && !p.indices.is_empty();
            if styled_color && !split_textured_unstyled {
                p.material.base_color = [1.0, 1.0, 1.0, 1.0];
                if !content.metadata.is_null() {
                    p.material.textures[0] = None;
                }
            }
            if !p.indices.is_empty() {
                let step = match p.material.topology {
                    cesium_formats::PrimitiveTopology::Lines => 2,
                    cesium_formats::PrimitiveTopology::Points => 1,
                    _ => 3,
                };
                if split_textured_unstyled {
                    let mut unstyled_idx = Vec::new();
                    let mut opaque_idx = Vec::new();
                    let mut blend_idx = Vec::new();
                    for chunk in p.indices.chunks_exact(step) {
                        let all_visible = chunk.iter().all(|&idx| {
                            let f_id = p.vertices[idx as usize].feature_id;
                            feature_cache.get(&f_id).map(|(v, _)| *v).unwrap_or(true)
                        });
                        if !all_visible {
                            continue;
                        }
                        let any_styled = chunk.iter().any(|&idx| {
                            let f_id = p.vertices[idx as usize].feature_id;
                            feature_cache
                                .get(&f_id)
                                .and_then(|(_, c)| *c)
                                .is_some()
                        });
                        if !any_styled {
                            unstyled_idx.extend_from_slice(chunk);
                        } else if chunk.iter().any(|&idx| p.vertices[idx as usize].color[3] < 1.0) {
                            blend_idx.extend_from_slice(chunk);
                        } else {
                            opaque_idx.extend_from_slice(chunk);
                        }
                    }
                    let mut styled_template = p.clone();
                    styled_template.material.base_color = [1.0, 1.0, 1.0, 1.0];
                    styled_template.material.textures[0] = None;
                    p.indices = unstyled_idx;
                    if !opaque_idx.is_empty() {
                        let mut op = styled_template.clone();
                        op.indices = opaque_idx;
                        op.material.alpha_blend = false;
                        extra_prims.push(op);
                    }
                    if !blend_idx.is_empty() {
                        styled_template.indices = blend_idx;
                        styled_template.material.alpha_blend = true;
                        styled_template.material.double_sided = true;
                        styled_template.material.unlit = true;
                        extra_prims.push(styled_template);
                    }
                } else if has_opaque && has_blend {
                    let mut opaque_idx = Vec::new();
                    let mut blend_idx = Vec::new();
                    for chunk in p.indices.chunks_exact(step) {
                        let all_visible = chunk.iter().all(|&idx| {
                            let f_id = p.vertices[idx as usize].feature_id;
                            feature_cache.get(&f_id).map(|(v, _)| *v).unwrap_or(true)
                        });
                        if !all_visible {
                            continue;
                        }
                        let is_blend = chunk.iter().any(|&idx| p.vertices[idx as usize].color[3] < 1.0);
                        if is_blend {
                            blend_idx.extend_from_slice(chunk);
                        } else {
                            opaque_idx.extend_from_slice(chunk);
                        }
                    }
                    p.indices = opaque_idx;
                    p.material.alpha_blend = false;
                    if !blend_idx.is_empty() {
                        let mut bp = p.clone();
                        bp.indices = blend_idx;
                        bp.material.alpha_blend = true;
                        extra_prims.push(bp);
                    }
                } else {
                    if has_blend {
                        p.material.alpha_blend = true;
                        p.material.double_sided = true;
                        if styled_color {
                            p.material.unlit = true;
                        }
                    }
                    let mut filtered = Vec::with_capacity(p.indices.len());
                    for chunk in p.indices.chunks_exact(step) {
                        let all_visible = chunk.iter().all(|&idx| {
                            let f_id = p.vertices[idx as usize].feature_id;
                            feature_cache.get(&f_id).map(|(v, _)| *v).unwrap_or(true)
                        });
                        if all_visible {
                            filtered.extend_from_slice(chunk);
                        }
                    }
                    p.indices = filtered;
                }
            }
        }
        content.primitives.extend(extra_prims);
        content
            .primitives
            .retain(|p| !p.indices.is_empty() && !p.vertices.is_empty());
    }
    if debug_colorize_tiles {
        let tc = tile_debug_color(id);
        for p in &mut content.primitives {
            p.material.base_color = tc;
            p.material.pattern = cesium_formats::Material::default().pattern;
            for v in &mut p.vertices {
                v.color = [1.0, 1.0, 1.0, 1.0];
            }
        }
    }
    let mut meshes = Vec::new();
    for p in &content.primitives {
        let mut m = if clip_enabled {
            renderer.upload_tileset(p, model * p.transform, true)?
        } else {
            renderer.upload_unclipped_tileset(p, model * p.transform, true)?
        };
        m.classification = p.material.classification;
        meshes.push(m);
    }
    let mut edge_meshes = Vec::with_capacity(content.edge_primitives.len());
    for p in &content.edge_primitives {
        edge_meshes.push(renderer.upload_tileset(p, model * p.transform, false)?);
    }
    let bytes: usize = meshes.iter().map(|m| m.bytes).sum();
    cache.remove(&id);
    let evicted = cache.make_room_or_grow(bytes);
    if !evicted.is_empty() {
        if let Some(t) = tileset {
            for key in evicted {
                contents.remove(&key);
                t.tiles[key].state = ContentState::Unrequested;
            }
        } else {
            for key in evicted {
                contents.remove(&key);
            }
        }
    }
    cache
        .insert(id, bytes)
        .map_err(|e| RenderError(e.to_string()))?;
    contents.insert(
        id,
        ResidentContent {
            meshes,
            edge_meshes,
            metadata: content.metadata,
            point_resolution: None,
        },
    );
    Ok(())
}

fn subdivide_draped_primitive(p: &mut cesium_formats::Primitive, max_edge_m: f64) {
    if p.indices.len() < 3 {
        return;
    }
    let max_edge_sq = (max_edge_m * max_edge_m) as f32;
    let lerp_v = |a: &cesium_formats::Vertex, b: &cesium_formats::Vertex| -> cesium_formats::Vertex {
        let mid = |x: f32, y: f32| 0.5 * (x + y);
        cesium_formats::Vertex {
            position: [mid(a.position[0], b.position[0]), mid(a.position[1], b.position[1]), mid(a.position[2], b.position[2])],
            normal: [mid(a.normal[0], b.normal[0]), mid(a.normal[1], b.normal[1]), mid(a.normal[2], b.normal[2])],
            uv: [mid(a.uv[0], b.uv[0]), mid(a.uv[1], b.uv[1])],
            feature_id: a.feature_id,
            uv1: [mid(a.uv1[0], b.uv1[0]), mid(a.uv1[1], b.uv1[1])],
            color: [mid(a.color[0], b.color[0]), mid(a.color[1], b.color[1]), mid(a.color[2], b.color[2]), mid(a.color[3], b.color[3])],
            tangent: [mid(a.tangent[0], b.tangent[0]), mid(a.tangent[1], b.tangent[1]), mid(a.tangent[2], b.tangent[2]), mid(a.tangent[3], b.tangent[3])],
        }
    };
    let dist_sq = |a: [f32; 3], b: [f32; 3]| -> f32 {
        let dx = a[0] - b[0];
        let dy = a[1] - b[1];
        let dz = a[2] - b[2];
        dx * dx + dy * dy + dz * dz
    };
    for _ in 0..5 {
        let mut next_indices = Vec::with_capacity(p.indices.len() * 2);
        let mut changed = false;
        for tri in p.indices.chunks_exact(3) {
            let (i0, i1, i2) = (tri[0], tri[1], tri[2]);
            let (v0, v1, v2) = (p.vertices[i0 as usize], p.vertices[i1 as usize], p.vertices[i2 as usize]);
            let d01 = dist_sq(v0.position, v1.position);
            let d12 = dist_sq(v1.position, v2.position);
            let d20 = dist_sq(v2.position, v0.position);
            if d01.max(d12).max(d20) > max_edge_sq && p.vertices.len() < 100_000 {
                let m01 = p.vertices.len() as u32;
                p.vertices.push(lerp_v(&v0, &v1));
                let m12 = p.vertices.len() as u32;
                p.vertices.push(lerp_v(&v1, &v2));
                let m20 = p.vertices.len() as u32;
                p.vertices.push(lerp_v(&v2, &v0));
                next_indices.extend_from_slice(&[
                    i0, m01, m20,
                    m01, i1, m12,
                    m20, m12, i2,
                    m01, m12, m20,
                ]);
                changed = true;
            } else {
                next_indices.extend_from_slice(&[i0, i1, i2]);
            }
        }
        p.indices = next_indices;
        if !changed {
            break;
        }
    }
}

fn upload_entity(
    renderer: &mut Renderer,
    spec: entities::Entity,
    current_time: f64,
    ground_height: Option<f64>,
    terrain: Option<&terrain::Terrain>,
) -> Result<ResidentEntity, RenderError> {
    let draped = spec.is_ground_draped_polygon();
    let resolved = if draped {
        spec.clone()
    } else if let Some((min_h, max_h)) = terrain.and_then(|t| {
        spec.polygon_ground_range(|lon, lat| t.height_at(lon, lat).map(|h| h * t.exaggeration))
    }) {
        spec.with_ground_heights(min_h, max_h)
    } else {
        ground_height.map_or_else(|| spec.clone(), |g| spec.with_ground_height(g))
    };
    let mut path_visible = true;
    let mut prims = if let entities::Shape::WidePolyline { data } = &resolved.shape {
        let (sliced, vis) = crate::wide_polyline::slice_for_time(data, current_time);
        path_visible = vis;
        vec![crate::wide_polyline::primitive_on_terrain(&resolved, &sliced, terrain).map_err(RenderError)?]
    } else {
        resolved.primitives_at(current_time).map_err(RenderError)?
    };
    let model = spec.model(current_time);
    let base_model = model.unwrap_or(DMat4::IDENTITY);
    if draped && !matches!(resolved.shape, entities::Shape::WidePolyline { .. }) {
        if let Some(t) = terrain {
            let inv_base = base_model.inverse();
            for p in &mut prims {
                subdivide_draped_primitive(p, 80.0);
                let to_world = base_model * p.transform;
                let inv_full = p.transform.inverse() * inv_base;
                for v in &mut p.vertices {
                    let world =
                        to_world.transform_point3(DVec3::from_array(v.position.map(f64::from)));
                    if let Ok(c) = cesium_math::Cartographic::from_ecef(world) {
                        if let Some(h) = t.height_at(c.longitude, c.latitude) {
                            if let Ok(cart) = cesium_math::Cartographic::radians(
                                c.longitude,
                                c.latitude,
                                h * t.exaggeration + 18.0,
                            ) {
                                let local = inv_full.transform_point3(cart.to_ecef());
                                v.position = local.to_array().map(|x| x as f32);
                            }
                        }
                    }
                }
            }
        }
    }
    let mut min = DVec3::splat(f64::INFINITY);
    let mut max = DVec3::splat(f64::NEG_INFINITY);
    let mut any = false;
    for p in &prims {
        for v in &p.vertices {
            let pt = p.transform.transform_point3(DVec3::from_array(v.position.map(f64::from)));
            min = min.min(pt);
            max = max.max(pt);
            any = true;
        }
    }
    let model_radius = if any { (max - min).length() * 0.5 } else { 0.0 };
    let model = spec.model(current_time);
    let base_model = model.unwrap_or(DMat4::IDENTITY);
    let first = prims.remove(0);
    let local_transform = first.transform;
    let mut mesh = if spec.shape.screen() {
        renderer.upload_screen(&first, base_model * local_transform, true)?
    } else if matches!(spec.shape, entities::Shape::WidePolyline { .. }) {
        renderer.upload_wide_line(&first, base_model * local_transform, true)?
    } else {
        renderer.upload(&first, base_model * local_transform, true)?
    };
    mesh.z_index = spec.z_index;
    mesh.classification = spec.classification;
    if spec.shape.screen() {
        Renderer::configure_screen_distance(
            &mut mesh,
            spec.screen.distance(),
            crate::screen::pixel_offset(&spec),
            spec.screen.rotation as f32,
        )?;
    }
    let mut extra_meshes = Vec::with_capacity(prims.len());
    for p in prims {
        let local = p.transform;
        let mut m = renderer.upload(&p, base_model * local, true)?;
        m.z_index = spec.z_index;
        m.classification = spec.classification;
        extra_meshes.push((m, local));
    }
    let mut outline = crate::outline::primitive(&resolved)
        .map_err(RenderError)?
        .map(|p| renderer.upload_lines(&p, base_model, true))
        .transpose()?;
    if let Some(o) = &mut outline {
        o.z_index = spec.z_index;
    }
    Ok(ResidentEntity {
        spec,
        ground_height,
        terrain_revision: terrain.map_or(0, |t| t.tile_revision),
        mesh,
        local_transform,
        extra_meshes,
        model_radius,
        outline,
        visible: model.is_some() && path_visible,
    })
}
pub struct ExtraTileset {
    pub tileset: Tileset,
    pub style: Option<tile_style::TileStyle>,
    pub contents: HashMap<usize, ResidentContent>,
    pub cache: Residency<usize>,
    pub draws: Vec<usize>,
    pub last_selection: Option<Selection>,
    pub clip_enabled: bool,
    pub split_direction: i8,
    pub classification: bool,
}

impl ExtraTileset {
    pub fn new(tileset: Tileset, clip_enabled: bool) -> Self {
        let style = tileset
            .default_style
            .as_ref()
            .and_then(|v| tile_style::TileStyle::from_json(v).ok());
        Self {
            tileset,
            style,
            contents: HashMap::new(),
            cache: Residency::new(256 * 1024 * 1024),
            draws: Vec::new(),
            last_selection: None,
            clip_enabled,
            split_direction: 0,
            classification: false,
        }
    }
}

pub struct Scene {
    pub clock: clock::Clock,
    entities: BTreeMap<String, ResidentEntity>,
    entity_groups: Vec<entity_groups::EntityGroup>,
    pub tileset: Option<Tileset>,
    pub extra_tilesets: Vec<ExtraTileset>,
    pub orbit: Orbit,
    pub max_sse: f64,
    point_cloud_options: PointCloudOptions,
    tileset_style: Option<tile_style::TileStyle>,
    pub debug_colorize_tiles: bool,
    pub edge_display_mode: cesium_renderer::EdgeDisplayMode,
    pub tileset_split_direction: i8,
    pub tileset_model_matrix: DMat4,
    contents: HashMap<usize, ResidentContent>,
    cache: Residency<usize>,
    globe: Option<GpuMesh>,
    globe_2d: Option<GpuMesh>,
    pub scene_mode: cesium_math::SceneMode,
    pub imagery: Option<imagery::Imagery>,
    pub overlay_imagery: Vec<imagery::Imagery>,
    pub terrain: Option<terrain::Terrain>,
    poles: Vec<GpuMesh>,
    draws: Vec<usize>,
    pub last_selection: Option<Selection>,
    pub errors: usize,
    geo_layers: BTreeMap<u32, GeoLayer>,
    next_geo_id: u32,
    terrain_focus: Option<(f64, f64)>,
    camera_control: camera_control::Control,
    clouds: clouds::CloudManager,
    panorama: panorama::PanoramaManager,
    particles: particles::ParticleManager,
    voxels: voxels::VoxelManager,
    pub sandcastle_ui: sandcastle_ui::SandcastleUi,
    request_render_mode: std::sync::atomic::AtomicBool,
    dirty: std::sync::atomic::AtomicBool,
}
fn resolve_relative_path(
    spec: &entities::Entity,
    lookup: &dyn Fn(&str, f64) -> Option<DVec3>,
    current_time: f64,
) -> entities::Entity {
    let mut out = spec.clone();
    let entities::Shape::WidePolyline { ref mut data } = out.shape else {
        return out;
    };
    let Some(ref rel_id) = data.relative_to else {
        return out;
    };
    let Some(ref_now) = lookup(rel_id, current_time) else {
        return out;
    };
    if data.times.len() != data.positions.len() {
        return out;
    }
    for (t, pos_deg) in data.times.iter().zip(data.positions.iter_mut()) {
        let Ok(c) = cesium_math::Cartographic::degrees(pos_deg[0], pos_deg[1], pos_deg[2]) else {
            continue;
        };
        let Some(ref_t) = lookup(rel_id, *t) else {
            continue;
        };
        let rel = ref_now + (c.to_ecef() - ref_t);
        if let Ok(rc) = cesium_math::Cartographic::from_ecef(rel) {
            *pos_deg = [rc.longitude.to_degrees(), rc.latitude.to_degrees(), rc.height];
        }
    }
    out
}

impl Scene {
    pub fn new(renderer: &mut Renderer, tileset: Option<Tileset>) -> Result<Self, RenderError> {
        let (target, radius) = tileset
            .as_ref()
            .map(|t| (t.tiles[t.root].bounds.center, t.tiles[t.root].bounds.radius))
            .unwrap_or((DVec3::ZERO, cesium_math::WGS84_A));
        let map = image::load_from_memory(include_bytes!("../../../assets/earth-base-color.png"))
            .map_err(|e| RenderError(format!("Earth texture: {e}")))?
            .to_rgba8();
        let globe = Some(renderer.upload_globe(
            &globe_mesh(256, 128),
            &BaseColorTexture {
                width: map.width(),
                height: map.height(),
                rgba: map.as_raw(),
            },
        )?);
        let orbit = if tileset.is_some() {
            Orbit::new(target, radius)
        } else {
            Orbit::earth()
        };
        Ok(Self {
            clock: Default::default(),
            entities: BTreeMap::new(),
            entity_groups: vec![],
            tileset,
            extra_tilesets: Vec::new(),
            orbit,
            max_sse: 16.0,
            point_cloud_options: PointCloudOptions::default(),
            tileset_style: None,
            debug_colorize_tiles: false,
            edge_display_mode: cesium_renderer::EdgeDisplayMode::SurfacesOnly,
            tileset_split_direction: 0,
            tileset_model_matrix: DMat4::IDENTITY,
            contents: HashMap::new(),
            cache: Residency::new(256 * 1024 * 1024),
            globe,
            globe_2d: None,
            scene_mode: cesium_math::SceneMode::Scene3D,
            imagery: None,
            overlay_imagery: Vec::new(),
            terrain: None,
            poles: Vec::new(),
            draws: Vec::new(),
            last_selection: None,
            errors: 0,
            geo_layers: BTreeMap::new(),
            next_geo_id: 0,
            terrain_focus: None,
            camera_control: Default::default(),
            clouds: clouds::CloudManager::new(),
            panorama: panorama::PanoramaManager::new(),
            particles: particles::ParticleManager::new(),
            voxels: voxels::VoxelManager::new(),
            sandcastle_ui: sandcastle_ui::SandcastleUi::default(),
            request_render_mode: std::sync::atomic::AtomicBool::new(false),
            dirty: std::sync::atomic::AtomicBool::new(true),
        })
    }
    /// Replace entities atomically after decoding and uploading the entire bounded collection.
    pub fn set_entities(
        &mut self,
        renderer: &mut Renderer,
        specs: Vec<entities::Entity>,
    ) -> Result<(), RenderError> {
        // Validate collection budgets even for callers using the Rust API directly.
        let encoded = serde_json::to_vec(&specs).map_err(|e| RenderError(e.to_string()))?;
        let specs = entities::decode(&encoded).map_err(RenderError)?;
        let spec_map: BTreeMap<String, entities::Entity> =
            specs.iter().map(|s| (s.id.clone(), s.clone())).collect();
        let mut residents = BTreeMap::new();
        for spec in specs {
            let ground = self.terrain.as_ref().and_then(|t| {
                spec.polygon_ground_point()
                    .and_then(|(lon, lat)| t.height_at(lon, lat).map(|h| h * t.exaggeration))
            });
            let eval_spec = resolve_relative_path(
                &spec,
                &|id, t| spec_map.get(id).and_then(|e| e.position(t)),
                self.clock.current_time,
            );
            let mut resident = upload_entity(
                renderer,
                eval_spec,
                self.clock.current_time,
                ground,
                self.terrain.as_ref(),
            )?;
            resident.spec = spec;
            residents.insert(resident.spec.id.clone(), resident);
        }
        self.stop_tracking();
        self.entities = residents;
        self.entity_groups.clear();
        renderer.invalidate_pick();
        Ok(())
    }
    pub fn entity_specs(&self) -> Vec<entities::Entity> {
        self.entities.values().map(|e| e.spec.clone()).collect()
    }
    /// Upsert complete entity specs atomically, preserving unrelated resident meshes and IDs.
    pub fn upsert_entities(
        &mut self,
        renderer: &mut Renderer,
        updates: Vec<entities::Entity>,
    ) -> Result<(), RenderError> {
        let bytes = serde_json::to_vec(&updates).map_err(|e| RenderError(e.to_string()))?;
        let updates = entities::decode(&bytes).map_err(RenderError)?;
        let mut merged: BTreeMap<_, _> = self
            .entity_specs()
            .into_iter()
            .map(|e| (e.id.clone(), e))
            .collect();
        for e in &updates {
            merged.insert(e.id.clone(), e.clone());
        }
        let bytes = serde_json::to_vec(&merged.into_values().collect::<Vec<_>>())
            .map_err(|e| RenderError(e.to_string()))?;
        entities::decode(&bytes).map_err(RenderError)?;
        let mut residents = Vec::new();
        for spec in updates {
            let ground = self.terrain.as_ref().and_then(|t| {
                spec.polygon_ground_point()
                    .and_then(|(lon, lat)| t.height_at(lon, lat).map(|h| h * t.exaggeration))
            });
            residents.push(upload_entity(
                renderer,
                spec,
                self.clock.current_time,
                ground,
                self.terrain.as_ref(),
            )?);
        }
        for resident in residents {
            self.entities.insert(resident.spec.id.clone(), resident);
        }
        renderer.invalidate_pick();
        Ok(())
    }
    pub fn show_entity(&mut self, id: &str, show: bool) -> bool {
        let Some(e) = self.entities.get_mut(id) else {
            return false;
        };
        if !show
            && self
                .camera_control
                .tracked
                .as_ref()
                .is_some_and(|(tracked, _)| tracked == id)
        {
            self.camera_control.tracked = None;
            self.camera_control.mode = "orbit";
        }
        e.spec.show = show;
        let model = e.spec.model(self.clock.current_time);
        e.visible = model.is_some()
            && self
                .entity_groups
                .iter()
                .all(|g| g.show || !g.entity_ids.contains(&e.spec.id));
        if let Some(m) = model {
            e.mesh.model = m;
            if let Some(o) = &mut e.outline {
                o.model = m;
            }
        }
        true
    }
    pub fn remove_entity(&mut self, id: &str) -> bool {
        if self
            .camera_control
            .tracked
            .as_ref()
            .is_some_and(|(tracked, _)| tracked == id)
        {
            self.stop_tracking();
        }
        self.entities.remove(id).is_some()
    }
    pub fn clear_entities(&mut self) {
        self.stop_tracking();
        self.entities.clear();
        self.entity_groups.clear();
    }
    pub fn refresh_timed_paths(&mut self, renderer: &mut Renderer) -> Result<(), RenderError> {
        let ids: Vec<String> = self
            .entities
            .iter()
            .filter_map(|(id, e)| match &e.spec.shape {
                entities::Shape::WidePolyline { data }
                    if (!data.times.is_empty()
                        && (data.lead_time.is_some() || data.trail_time.is_some()))
                        || data.relative_to.is_some() =>
                {
                    Some(id.clone())
                }
                entities::Shape::PolygonSurface { data } if !data.position_samples.is_empty() => {
                    Some(id.clone())
                }
                entities::Shape::Model {
                    run_animations,
                    articulations,
                    ..
                } if articulations.is_some()
                    || (*run_animations != Some(false)
                        && self.clock.current_time != 0.0
                        && self.clock.current_time.abs() < 1e6) =>
                {
                    Some(id.clone())
                }
                _ => None,
            })
            .collect();
        for id in ids {
            if let Some(old) = self.entities.remove(&id) {
                let eval_spec = resolve_relative_path(
                    &old.spec,
                    &|ref_id, t| self.entities.get(ref_id).and_then(|e| e.spec.position(t)),
                    self.clock.current_time,
                );
                let mut resident = upload_entity(
                    renderer,
                    eval_spec,
                    self.clock.current_time,
                    old.ground_height,
                    self.terrain.as_ref(),
                )?;
                resident.spec = old.spec;
                self.entities.insert(id, resident);
            }
        }
        Ok(())
    }
    pub fn tick(&mut self, elapsed: f64) {
        self.clock.tick(elapsed);
        self.advance_camera(elapsed);
        let cam = self.orbit.camera(960, 540);
        for entity in self.entities.values_mut() {
            let model = entity.spec.model(self.clock.current_time);
            entity.visible = model.is_some()
                && self
                    .entity_groups
                    .iter()
                    .all(|g| g.show || !g.entity_ids.contains(&entity.spec.id));
            if let Some(model) = model {
                let mut scale_mat = DMat4::IDENTITY;
                if entity.model_radius > 0.0 {
                    if let entities::Shape::Model {
                        minimum_pixel_size,
                        maximum_scale,
                        scale,
                        ..
                    } = entity.spec.shape
                    {
                        if minimum_pixel_size > 0.0 {
                            let dist = cam.eye.distance(model.w_axis.truncate());
                            let world_per_px =
                                2.0 * dist * (cam.fovy * 0.5).tan() / (cam.height.max(1) as f64);
                            let mut extra = ((minimum_pixel_size * world_per_px)
                                / (2.0 * entity.model_radius))
                                .max(1.0);
                            if let Some(max_s) = maximum_scale {
                                extra = extra.min((max_s / scale.max(1e-6)).max(1.0));
                            }
                            scale_mat = DMat4::from_scale(DVec3::splat(extra));
                        }
                    }
                }
                let scaled = model * scale_mat;
                entity.mesh.model = scaled * entity.local_transform;
                for (m, local) in &mut entity.extra_meshes {
                    m.model = scaled * *local;
                }
                if let Some(o) = &mut entity.outline {
                    o.model = scaled;
                }
            }
        }
    }
    pub fn focus_entity(&mut self, id: &str, range: f64) -> bool {
        if !range.is_finite() || !(10.0..=30_000_000.0).contains(&range) {
            return false;
        }
        let Some(position) = self
            .entities
            .get(id)
            .and_then(|e| e.spec.position(self.clock.current_time))
        else {
            return false;
        };
        self.release_camera();
        self.orbit = Orbit::new(position, range / 4.0);
        true
    }
    /// Transactional independent GeoJSON layer. Existing Earth, imagery and tile content remain visible.
    pub fn add_geojson(
        &mut self,
        renderer: &mut Renderer,
        data: geojson::Data,
    ) -> Result<u32, RenderError> {
        let bytes = data.primitives.iter().map(|p| p.gpu_bytes()).sum::<usize>();
        let used = self
            .geo_layers
            .values()
            .flat_map(|l| l.meshes.iter())
            .map(|m| m.bytes)
            .sum::<usize>();
        if self.geo_layers.len() >= 32
            || used.checked_add(bytes).is_none_or(|v| v > 64 * 1024 * 1024)
        {
            return Err(RenderError("GeoJSON layer/GPU budget".into()));
        }
        let next = self
            .next_geo_id
            .checked_add(1)
            .ok_or_else(|| RenderError("GeoJSON layer id overflow".into()))?;
        let mut meshes = Vec::new();
        for primitive in &data.primitives {
            meshes.push(renderer.upload(primitive, primitive.transform, true)?);
        }
        let id = self.next_geo_id;
        self.next_geo_id = next;
        self.geo_layers.insert(
            id,
            GeoLayer {
                meshes,
                features: data.features,
                center: data.center,
                radius: data.radius,
            },
        );
        Ok(id)
    }
    pub fn remove_geojson(&mut self, id: u32) -> bool {
        self.geo_layers.remove(&id).is_some()
    }
    pub fn clear_geojson(&mut self) {
        self.geo_layers.clear();
    }
    pub fn focus_geojson(&mut self, id: u32) -> bool {
        let Some(layer) = self.geo_layers.get(&id) else {
            return false;
        };
        let Ok(position) = cesium_math::Cartographic::from_ecef(layer.center) else {
            return false;
        };
        let mut orbit = Orbit::earth();
        orbit.yaw = position.longitude;
        let limit = std::f64::consts::FRAC_PI_2 - 1e-6;
        let surface = cesium_math::Cartographic::radians(position.longitude, position.latitude, 0.)
            .unwrap()
            .to_ecef();
        orbit.pitch = surface
            .z
            .atan2(surface.truncate().length())
            .clamp(-limit, limit);
        orbit.distance = orbit.surface_radius() + (layer.radius * 4.0).clamp(500.0, 30000000.0);
        self.release_camera();
        self.orbit = orbit;
        true
    }
    pub fn set_imagery(
        &mut self,
        renderer: &mut Renderer,
        provider: imagery::Provider,
    ) -> Result<(), RenderError> {
        let base = self
            .globe
            .as_ref()
            .ok_or_else(|| RenderError("imagery requires a globe scene".into()))?;
        self.poles.clear();
        if provider.projection == imagery::Projection::Mercator {
            for north in [true, false] {
                self.poles
                    .push(renderer.upload_shared_globe(&imagery::polar_patch(north), base)?);
            }
        }
        self.imagery = Some(imagery::Imagery::new(provider));
        if let Some(t) = &mut self.terrain {
            t.invalidate_drape();
        }
        self.update_imagery(renderer)
    }
    pub fn add_overlay_imagery(
        &mut self,
        renderer: &mut Renderer,
        provider: imagery::Provider,
    ) -> Result<(), RenderError> {
        self.add_overlay_imagery_with_options(renderer, provider, false, 0)
    }
    pub fn add_overlay_imagery_with_options(
        &mut self,
        renderer: &mut Renderer,
        provider: imagery::Provider,
        nearest: bool,
        split_direction: i8,
    ) -> Result<(), RenderError> {
        let base = self
            .globe
            .as_ref()
            .ok_or_else(|| RenderError("imagery requires a globe scene".into()))?;
        let mut layer = imagery::Imagery::overlay_with_options(provider, nearest, split_direction);
        layer.z_index = (self.overlay_imagery.len() as i32) + 1;
        if renderer.width > 0 && renderer.height > 0 {
            layer.update(
                renderer,
                base,
                self.orbit.camera(renderer.width, renderer.height),
            )?;
        }
        self.overlay_imagery.push(layer);
        Ok(())
    }
    pub fn add_overlay_imagery_styled(
        &mut self,
        renderer: &mut Renderer,
        provider: imagery::Provider,
        nearest: bool,
        split_direction: i8,
        alpha: f32,
        brightness: f32,
    ) -> Result<(), RenderError> {
        let base = self
            .globe
            .as_ref()
            .ok_or_else(|| RenderError("imagery requires a globe scene".into()))?;
        let mut layer = imagery::Imagery::overlay_with_options(provider, nearest, split_direction);
        layer.z_index = (self.overlay_imagery.len() as i32) + 1;
        layer.alpha = alpha;
        layer.brightness = brightness;
        if renderer.width > 0 && renderer.height > 0 {
            layer.update(
                renderer,
                base,
                self.orbit.camera(renderer.width, renderer.height),
            )?;
        }
        self.overlay_imagery.push(layer);
        Ok(())
    }
    pub fn clear_overlay_imagery(&mut self) {
        self.overlay_imagery.clear();
    }
    pub fn update_imagery(&mut self, renderer: &mut Renderer) -> Result<(), RenderError> {
        if renderer.width > 0 && renderer.height > 0 {
            let cam = self.orbit.camera(renderer.width, renderer.height);
            let surface_h = self
                .terrain
                .as_ref()
                .and_then(|t| {
                    let eye_c = cesium_math::Cartographic::from_ecef(cam.eye).ok()?;
                    let exag_h = |h: f64| {
                        (h * t.exaggeration - t.gpu_relative_height)
                            * t.gpu_vertical_exaggeration
                            + t.gpu_relative_height
                    };
                    let mut samples = Vec::with_capacity(5);
                    samples.push(t.height_at(eye_c.longitude, eye_c.latitude).map(&exag_h));
                    if self.orbit.view.is_none() {
                        samples.push(
                            cesium_math::Cartographic::from_ecef(self.orbit.target)
                                .ok()
                                .and_then(|tc| t.height_at(tc.longitude, tc.latitude))
                                .map(&exag_h),
                        );
                    }
                    let forward = -cam.camera_to_ecef.z_axis;
                    for d in [500.0, 1500.0, 3500.0] {
                        samples.push(
                            cesium_math::Cartographic::from_ecef(cam.eye + forward * d)
                                .ok()
                                .and_then(|c| t.height_at(c.longitude, c.latitude))
                                .map(&exag_h),
                        );
                    }
                    let h = samples.into_iter().flatten().fold(0.0_f64, f64::max);
                    let h = (h / 100.0).round() * 100.0;
                    let cap = (eye_c.height.max(0.0) + 1500.0).min(9000.0);
                    Some(h.clamp(0.0, cap))
                })
                .unwrap_or(0.0);
            let flat_2d = self.scene_mode != cesium_math::SceneMode::Scene3D;
            let base_opt = if flat_2d {
                self.globe_2d.as_ref()
            } else {
                self.globe.as_ref()
            };
            if let (Some(layer), Some(base)) = (&mut self.imagery, base_opt) {
                layer.set_flat_2d(flat_2d);
                layer.surface_height = surface_h;
                layer.update(renderer, base, cam)?;
            }
            if let Some(base) = base_opt {
                for overlay in &mut self.overlay_imagery {
                    overlay.set_flat_2d(flat_2d);
                    overlay.surface_height = surface_h;
                    overlay.update(renderer, base, cam)?;
                }
            }
        }
        Ok(())
    }
    pub fn set_tileset(&mut self, t: Tileset) {
        let (target, radius) = (t.tiles[t.root].bounds.center, t.tiles[t.root].bounds.radius);
        let default_style = t
            .default_style
            .as_ref()
            .and_then(|v| tile_style::TileStyle::from_json(v).ok());
        self.clear_tileset();
        self.tileset = Some(t);
        self.tileset_style = default_style;
        self.release_camera();
        self.orbit = crate::camera_control::LookOffset {
            heading: 0.0,
            pitch: -0.5,
            range: radius.clamp(100.0, 30_000_000.0),
        }
        .orbit(target)
        .unwrap_or_else(|_| Orbit::new(target, radius));
    }
    pub fn clear_tileset(&mut self) {
        self.tileset = None;
        self.tileset_style = None;
        self.tileset_split_direction = 0;
        self.tileset_model_matrix = DMat4::IDENTITY;
        self.edge_display_mode = cesium_renderer::EdgeDisplayMode::default();
        self.contents.clear();
        self.draws.clear();
        self.cache = Residency::new(1024 * 1024 * 1024);
        self.extra_tilesets.clear();
    }
    pub fn add_tileset(&mut self, t: Tileset, clip_enabled: bool) -> usize {
        self.extra_tilesets.push(ExtraTileset::new(t, clip_enabled));
        self.request_render();
        self.extra_tilesets.len()
    }
    pub fn set_tileset_model_matrix(&mut self, matrix: DMat4) {
        self.tileset_model_matrix = matrix;
        self.contents.clear();
        self.draws.clear();
        if let Some(t) = &mut self.tileset {
            for tile in &mut t.tiles {
                if tile.state == ContentState::GpuReady {
                    tile.state = ContentState::Unrequested;
                }
            }
        }
        self.request_render();
    }
    pub fn set_tileset_split_direction(&mut self, dir: i8) {
        self.tileset_split_direction = dir;
        for c in self.contents.values_mut() {
            for m in &mut c.meshes {
                m.split_direction = dir;
            }
            for m in &mut c.edge_meshes {
                m.split_direction = dir;
            }
        }
        self.request_render();
    }
    pub fn set_extra_tileset_split_direction(&mut self, idx: usize, dir: i8) -> Result<(), RenderError> {
        let extra = self
            .extra_tilesets
            .get_mut(idx)
            .ok_or_else(|| RenderError("no extra tileset".into()))?;
        extra.split_direction = dir;
        for c in extra.contents.values_mut() {
            for m in &mut c.meshes {
                m.split_direction = dir;
            }
            for m in &mut c.edge_meshes {
                m.split_direction = dir;
            }
        }
        self.request_render();
        Ok(())
    }
    pub fn set_extra_tileset_classification(&mut self, idx: usize, classification: bool) -> Result<(), RenderError> {
        let extra = self
            .extra_tilesets
            .get_mut(idx)
            .ok_or_else(|| RenderError("no extra tileset".into()))?;
        extra.classification = classification;
        let mesh_cls = classification;
        for c in extra.contents.values_mut() {
            for m in &mut c.meshes {
                m.classification = mesh_cls;
            }
        }
        self.request_render();
        Ok(())
    }
    pub fn set_tileset_style(&mut self, style_json: Option<&str>) -> Result<(), RenderError> {
        let parsed = match style_json {
            Some(s) if !s.trim().is_empty() && s.trim() != "null" => {
                let v: serde_json::Value =
                    serde_json::from_str(s).map_err(|e| RenderError(e.to_string()))?;
                Some(tile_style::TileStyle::from_json(&v).map_err(RenderError)?)
            }
            _ => None,
        };
        self.tileset_style = parsed;
        if !self.contents.is_empty() {
            self.contents.clear();
            self.draws.clear();
            self.cache = Residency::new(1024 * 1024 * 1024);
            if let Some(t) = &mut self.tileset {
                for tile in &mut t.tiles {
                    if tile.state == ContentState::GpuReady {
                        tile.state = ContentState::Unrequested;
                    }
                }
            }
        }
        self.request_render();
        Ok(())
    }
    pub fn set_debug_colorize_tiles(&mut self, enabled: bool) {
        if self.debug_colorize_tiles == enabled {
            return;
        }
        self.debug_colorize_tiles = enabled;
        if !self.contents.is_empty() {
            self.contents.clear();
            self.draws.clear();
            self.cache = Residency::new(1024 * 1024 * 1024);
            if let Some(t) = &mut self.tileset {
                for tile in &mut t.tiles {
                    if tile.state == ContentState::GpuReady {
                        tile.state = ContentState::Unrequested;
                    }
                }
            }
        }
        for extra in &mut self.extra_tilesets {
            if !extra.contents.is_empty() {
                extra.contents.clear();
                extra.draws.clear();
                extra.cache = Residency::new(1024 * 1024 * 1024);
                for tile in &mut extra.tileset.tiles {
                    if tile.state == ContentState::GpuReady {
                        tile.state = ContentState::Unrequested;
                    }
                }
            }
        }
        self.request_render();
    }
    pub fn set_extra_tileset_style(
        &mut self,
        ts_idx: usize,
        style_json: Option<&str>,
    ) -> Result<(), RenderError> {
        let parsed = match style_json {
            Some(s) if !s.trim().is_empty() && s.trim() != "null" => {
                let v: serde_json::Value =
                    serde_json::from_str(s).map_err(|e| RenderError(e.to_string()))?;
                Some(tile_style::TileStyle::from_json(&v).map_err(RenderError)?)
            }
            _ => None,
        };
        let extra = self
            .extra_tilesets
            .get_mut(ts_idx)
            .ok_or_else(|| RenderError("no extra tileset".into()))?;
        extra.style = parsed;
        if !extra.contents.is_empty() {
            extra.contents.clear();
            extra.draws.clear();
            extra.cache = Residency::new(1024 * 1024 * 1024);
            for tile in &mut extra.tileset.tiles {
                if tile.state == ContentState::GpuReady {
                    tile.state = ContentState::Unrequested;
                }
            }
        }
        self.request_render();
        Ok(())
    }
    pub fn imagery_credits(&self) -> &str {
        self.imagery
            .as_ref()
            .map_or("NASA Earth Observatory · Blue Marble", |i| {
                i.provider.credits.as_str()
            })
    }
    pub fn add_static(
        &mut self,
        renderer: &mut Renderer,
        content: Content,
    ) -> Result<(), RenderError> {
        self.clear_geojson();
        self.clear_entities();
        self.globe = None;
        self.imagery = None;
        self.terrain = None;
        self.poles.clear();
        self.tileset = None;
        self.contents.clear();
        self.cache = Residency::new(1024 * 1024 * 1024);
        let base = if content.tile_frame {
            DMat4::from_translation(content.rtc_center) * gltf_y_up_to_z_up()
        } else {
            DMat4::IDENTITY
        };
        let mut center = DVec3::ZERO;
        let mut n = 0usize;
        for p in &content.primitives {
            for v in &p.vertices {
                center += (base * p.transform)
                    .transform_point3(DVec3::from_array(v.position.map(|x| x as f64)));
                n += 1;
            }
        }
        if n == 0 {
            return Err(RenderError("empty content".into()));
        }
        center /= n as f64;
        let mut radius = 1f64;
        for p in &content.primitives {
            for v in &p.vertices {
                radius = radius.max(
                    center.distance(
                        (base * p.transform)
                            .transform_point3(DVec3::from_array(v.position.map(|x| x as f64))),
                    ),
                );
            }
        }
        self.orbit = Orbit::new(center, radius);
        self.commit(renderer, 0, content, base)?;
        self.draws = vec![0];
        Ok(())
    }
    pub fn commit_tile(
        &mut self,
        renderer: &mut Renderer,
        id: usize,
        content: Content,
    ) -> Result<(), RenderError> {
        let t = self
            .tileset
            .as_ref()
            .ok_or_else(|| RenderError("no tileset".into()))?;
        let world = t
            .tiles
            .get(id)
            .ok_or_else(|| RenderError("stale tile key".into()))?
            .world_transform;
        let model = self.tileset_model_matrix
            * world
            * DMat4::from_translation(content.rtc_center)
            * gltf_y_up_to_z_up();
        self.commit(renderer, id, content, model)?;
        if let Some(c) = self.contents.get_mut(&id) {
            for m in &mut c.meshes {
                m.split_direction = self.tileset_split_direction;
            }
            for m in &mut c.edge_meshes {
                m.split_direction = self.tileset_split_direction;
            }
        }
        if let Some(t) = &mut self.tileset {
            t.tiles[id].state = ContentState::GpuReady;
        }
        Ok(())
    }
    pub fn commit_extra_tile(
        &mut self,
        renderer: &mut Renderer,
        ts_idx: usize,
        id: usize,
        content: Content,
    ) -> Result<(), RenderError> {
        let extra = self
            .extra_tilesets
            .get_mut(ts_idx)
            .ok_or_else(|| RenderError("no extra tileset".into()))?;
        let world = extra
            .tileset
            .tiles
            .get(id)
            .ok_or_else(|| RenderError("stale extra tile key".into()))?
            .world_transform;
        let model = self.tileset_model_matrix
            * world
            * DMat4::from_translation(content.rtc_center)
            * gltf_y_up_to_z_up();
        let mut content = content;
        if extra.classification {
            for p in &mut content.primitives {
                p.material.unlit = true;
            }
        }
        commit_content_to_slot(
            renderer,
            id,
            content,
            model,
            extra.clip_enabled,
            extra.style.as_ref(),
            self.debug_colorize_tiles,
            &mut extra.cache,
            &mut extra.contents,
            Some(&mut extra.tileset),
        )?;
        if let Some(c) = extra.contents.get_mut(&id) {
            let mesh_cls = extra.classification;
            for m in &mut c.meshes {
                m.split_direction = extra.split_direction;
                m.classification = m.classification || mesh_cls;
            }
            for m in &mut c.edge_meshes {
                m.split_direction = extra.split_direction;
            }
        }
        extra.tileset.tiles[id].state = ContentState::GpuReady;
        Ok(())
    }
    /// Current point cloud shading options, including settings for future tiles.
    pub fn point_cloud_options(&self) -> PointCloudOptions {
        self.point_cloud_options
    }

    /// Apply sizing changes to resident point clouds and future uploads.
    pub fn set_point_cloud_options(
        &mut self,
        options: PointCloudOptions,
    ) -> Result<(), RenderError> {
        options.style(None, 0.0, 1.0)?;
        let is_tileset = self.tileset.is_some();
        let default_max = if is_tileset { self.max_sse as f32 } else { 1.0 };
        let styles: Vec<_> = self
            .contents
            .iter()
            .filter_map(|(&id, content)| {
                content.point_resolution.map(|resolution| {
                    let error = self
                        .tileset
                        .as_ref()
                        .and_then(|t| t.tiles.get(id))
                        .map(|t| t.geometric_error);
                    options
                        .style(error, resolution, default_max)
                        .map(|style| (id, style))
                })
            })
            .collect::<Result<_, _>>()?;
        for (id, style) in styles {
            for mesh in &mut self.contents.get_mut(&id).unwrap().meshes {
                Renderer::configure_points(mesh, style)?;
            }
        }
        self.point_cloud_options = options;
        self.request_render();
        Ok(())
    }

    /// Display a standalone PNTS file in its own coordinate frame.
    pub fn add_static_points(
        &mut self,
        renderer: &mut Renderer,
        cloud: PointCloud,
    ) -> Result<(), RenderError> {
        if cloud.points.is_empty() {
            return Err(RenderError("empty point cloud".into()));
        }
        let mut min = DVec3::splat(f64::INFINITY);
        let mut max = DVec3::splat(f64::NEG_INFINITY);
        for point in &cloud.points {
            let position = DVec3::from_array(point.position.map(f64::from));
            min = min.min(position);
            max = max.max(position);
        }
        let local_center = (min + max) * 0.5;
        let radius = cloud
            .points
            .iter()
            .map(|point| DVec3::from_array(point.position.map(f64::from)).distance(local_center))
            .fold(1.0_f64, f64::max);
        let resolution = estimated_point_resolution(&cloud);
        let style = self.point_cloud_options.style(None, resolution, 1.0)?;
        let mut primitive = point_primitive(&cloud)?;
        if let Some(style) = &self.tileset_style {
            let mut feature_cache: HashMap<u32, (bool, Option<[f32; 4]>)> = HashMap::new();
            for v in &mut primitive.vertices {
                let (visible, color) = *feature_cache
                    .entry(v.feature_id)
                    .or_insert_with(|| style.evaluate_feature_with_hierarchy(v.feature_id, &cloud.metadata, None));
                if !visible {
                    v.color = [0.0, 0.0, 0.0, 0.0];
                    v.position = [f32::NAN, f32::NAN, f32::NAN];
                } else if let Some(c) = color {
                    v.color = [c[0], c[1], c[2], c[3]];
                    if c[3] < 1.0 {
                        primitive.material.alpha_blend = true;
                    }
                }
            }
            primitive.indices.retain(|&idx| !primitive.vertices[idx as usize].position[0].is_nan());
        }
        let mut cache = Residency::new(1024 * 1024 * 1024);
        cache
            .make_room(primitive.gpu_bytes())
            .map_err(|e| RenderError(e.to_string()))?;
        let mut mesh =
            renderer.upload_points(&primitive, DMat4::from_translation(cloud.origin), true)?;
        Renderer::configure_points(&mut mesh, style)?;
        cache
            .insert(0, mesh.bytes)
            .map_err(|e| RenderError(e.to_string()))?;
        self.clear_geojson();
        self.clear_entities();
        self.globe = None;
        self.imagery = None;
        self.terrain = None;
        self.poles.clear();
        self.tileset = None;
        self.contents.clear();
        self.cache = cache;
        self.orbit = Orbit::new(cloud.origin + local_center, radius);
        self.contents.insert(
            0,
            ResidentContent {
                meshes: vec![mesh],
                edge_meshes: Vec::new(),
                metadata: cloud.metadata,
                point_resolution: Some(resolution),
            },
        );
        self.draws = vec![0];
        Ok(())
    }

    /// Upload PNTS content in its native tile coordinate frame, including its RTC origin.
    pub fn commit_point_tile(
        &mut self,
        renderer: &mut Renderer,
        id: usize,
        cloud: PointCloud,
    ) -> Result<(), RenderError> {
        let world = self
            .tileset
            .as_ref()
            .ok_or_else(|| RenderError("no tileset".into()))?
            .tiles
            .get(id)
            .ok_or_else(|| RenderError("stale tile key".into()))?
            .world_transform;
        let model = world * DMat4::from_translation(cloud.origin);
        let resolution =
            estimated_point_resolution(&cloud) * cesium_math::scale_bound(linear_part(world));
        let tile_error = self.tileset.as_ref().unwrap().tiles[id].geometric_error;
        let style =
            self.point_cloud_options
                .style(Some(tile_error), resolution, self.max_sse as f32)?;
        let mut primitive = point_primitive(&cloud)?;
        if let Some(style) = &self.tileset_style {
            let mut feature_cache: HashMap<u32, (bool, Option<[f32; 4]>)> = HashMap::new();
            for v in &mut primitive.vertices {
                let (visible, color) = *feature_cache
                    .entry(v.feature_id)
                    .or_insert_with(|| style.evaluate_feature_with_hierarchy(v.feature_id, &cloud.metadata, None));
                if !visible {
                    v.color = [0.0, 0.0, 0.0, 0.0];
                    v.position = [f32::NAN, f32::NAN, f32::NAN];
                } else if let Some(c) = color {
                    v.color = [c[0], c[1], c[2], c[3]];
                    if c[3] < 1.0 {
                        primitive.material.alpha_blend = true;
                    }
                }
            }
            primitive.indices.retain(|&idx| !primitive.vertices[idx as usize].position[0].is_nan());
        }
        self.cache.remove(&id);
        let evicted = self.cache.make_room_or_grow(primitive.gpu_bytes());
        for key in evicted {
            self.contents.remove(&key);
            if let Some(t) = &mut self.tileset {
                t.tiles[key].state = ContentState::Unrequested;
            }
        }
        let mut mesh = renderer.upload_points(&primitive, model, true)?;
        Renderer::configure_points(&mut mesh, style)?;
        self.cache
            .insert(id, mesh.bytes)
            .map_err(|e| RenderError(e.to_string()))?;
        self.contents.insert(
            id,
            ResidentContent {
                meshes: vec![mesh],
                edge_meshes: Vec::new(),
                metadata: cloud.metadata,
                point_resolution: Some(resolution),
            },
        );
        if let Some(t) = &mut self.tileset {
            t.tiles[id].state = ContentState::GpuReady;
        }
        Ok(())
    }
    fn commit(
        &mut self,
        renderer: &mut Renderer,
        id: usize,
        content: Content,
        model: DMat4,
    ) -> Result<(), RenderError> {
        commit_content_to_slot(
            renderer,
            id,
            content,
            model,
            true,
            self.tileset_style.as_ref(),
            self.debug_colorize_tiles,
            &mut self.cache,
            &mut self.contents,
            self.tileset.as_mut(),
        )
    }
    pub fn select(&mut self, w: u32, h: u32) -> Vec<usize> {
        let cam = self.orbit.camera(w, h);
        for extra in &mut self.extra_tilesets {
            extra.cache.begin_frame();
            let sel = extra.tileset.select(cam, self.max_sse);
            extra.draws = sel.draws.clone();
            for &id in &sel.retain {
                extra.cache.pin(id);
            }
            extra.last_selection = Some(sel);
        }
        self.cache.begin_frame();
        if let Some(t) = &self.tileset {
            let selection = t.select(cam, self.max_sse);
            self.draws = selection.draws.clone();
            for &id in &selection.retain {
                self.cache.pin(id);
            }
            let requests = selection.requests.clone();
            self.last_selection = Some(selection);
            requests
        } else {
            for id in &self.draws {
                self.cache.pin(*id);
            }
            vec![]
        }
    }
    pub fn render(
        &self,
        renderer: &mut Renderer,
        target: &wgpu::TextureView,
        pick: Option<(u32, u32)>,
    ) -> Result<(), RenderError> {
        let mut meshes = Vec::new();
        if self.scene_mode != cesium_math::SceneMode::Scene3D {
            if let Some(layer) = &self.imagery {
                meshes.extend(layer.meshes());
            } else if let Some(g2) = &self.globe_2d {
                meshes.push(g2);
            }
        } else if let Some(terrain) = &self.terrain {
            meshes.extend(terrain.meshes());
            for overlay in &self.overlay_imagery {
                meshes.extend(overlay.meshes());
            }
        } else if let Some(layer) = &self.imagery {
            meshes.extend(layer.meshes());
            meshes.extend(self.poles.iter());
            for overlay in &self.overlay_imagery {
                meshes.extend(overlay.meshes());
            }
        } else if let Some(g) = &self.globe {
            meshes.push(g);
            for overlay in &self.overlay_imagery {
                meshes.extend(overlay.meshes());
            }
        }
        let mut sorted_entities: Vec<&ResidentEntity> =
            self.entities.values().filter(|e| e.visible).collect();
        sorted_entities.sort_by_key(|e| e.spec.z_index);
        for e in sorted_entities {
            if e.spec.fill {
                meshes.push(&e.mesh);
                for (m, _) in &e.extra_meshes {
                    meshes.push(m);
                }
            }
            if let Some(o) = &e.outline {
                meshes.push(o);
            }
        }
        for layer in self.geo_layers.values() {
            meshes.extend(layer.meshes.iter());
        }
        for id in &self.draws {
            if let Some(c) = self.contents.get(id) {
                if self.edge_display_mode != cesium_renderer::EdgeDisplayMode::EdgesOnly {
                    meshes.extend(c.meshes.iter());
                }
                if self.edge_display_mode != cesium_renderer::EdgeDisplayMode::SurfacesOnly {
                    meshes.extend(c.edge_meshes.iter());
                }
            }
        }
        for extra in &self.extra_tilesets {
            for id in &extra.draws {
                if let Some(c) = extra.contents.get(id) {
                    if self.edge_display_mode != cesium_renderer::EdgeDisplayMode::EdgesOnly {
                        meshes.extend(c.meshes.iter());
                    }
                    if self.edge_display_mode != cesium_renderer::EdgeDisplayMode::SurfacesOnly {
                        meshes.extend(c.edge_meshes.iter());
                    }
                }
            }
        }
        if let Some(cm) = self.clouds.mesh() {
            meshes.push(cm);
        }
        if let Some(pnm) = self.panorama.mesh() {
            meshes.push(pnm);
        }
        if let Some(vm) = self.voxels.mesh() {
            meshes.push(vm);
        }
        if let Some(pm) = self.particles.mesh() {
            meshes.push(pm);
        }
        self.dirty
            .store(false, std::sync::atomic::Ordering::Relaxed);
        renderer.clock_time = self.clock.current_time;
        renderer.render(
            target,
            self.orbit.camera(renderer.width, renderer.height),
            &meshes,
            pick,
        )
    }
    pub fn render_ui(
        &mut self,
        renderer: &mut Renderer,
        target: &wgpu::TextureView,
        pick: Option<(u32, u32)>,
    ) -> Result<(), RenderError> {
        if !self.sandcastle_ui.is_active() {
            return self.render(renderer, target, pick);
        }
        let mut ui_state = self.sandcastle_ui.clone();
        let mut pp = renderer.post_process.clone();
        let mut gr = renderer.globe_render.clone();
        let mut actions = None;
        let res = {
            let mut meshes = Vec::new();
            if self.scene_mode != cesium_math::SceneMode::Scene3D {
                if let Some(layer) = &self.imagery {
                    meshes.extend(layer.meshes());
                } else if let Some(g2) = &self.globe_2d {
                    meshes.push(g2);
                }
            } else if let Some(terrain) = &self.terrain {
                meshes.extend(terrain.meshes());
                for overlay in &self.overlay_imagery {
                    meshes.extend(overlay.meshes());
                }
            } else if let Some(layer) = &self.imagery {
                meshes.extend(layer.meshes());
                meshes.extend(self.poles.iter());
                for overlay in &self.overlay_imagery {
                    meshes.extend(overlay.meshes());
                }
            } else if let Some(g) = &self.globe {
                meshes.push(g);
                for overlay in &self.overlay_imagery {
                    meshes.extend(overlay.meshes());
                }
            }
            let mut sorted_entities: Vec<&ResidentEntity> =
                self.entities.values().filter(|e| e.visible).collect();
            sorted_entities.sort_by_key(|e| e.spec.z_index);
            for e in sorted_entities {
                if e.spec.fill {
                    meshes.push(&e.mesh);
                    for (m, _) in &e.extra_meshes {
                        meshes.push(m);
                    }
                }
                if let Some(o) = &e.outline {
                    meshes.push(o);
                }
            }
            for layer in self.geo_layers.values() {
                meshes.extend(layer.meshes.iter());
            }
            for id in &self.draws {
                if let Some(c) = self.contents.get(id) {
                    if self.edge_display_mode != cesium_renderer::EdgeDisplayMode::EdgesOnly {
                        meshes.extend(c.meshes.iter());
                    }
                    if self.edge_display_mode != cesium_renderer::EdgeDisplayMode::SurfacesOnly {
                        meshes.extend(c.edge_meshes.iter());
                    }
                }
            }
            for extra in &self.extra_tilesets {
                for id in &extra.draws {
                    if let Some(c) = extra.contents.get(id) {
                        if self.edge_display_mode != cesium_renderer::EdgeDisplayMode::EdgesOnly {
                            meshes.extend(c.meshes.iter());
                        }
                        if self.edge_display_mode != cesium_renderer::EdgeDisplayMode::SurfacesOnly {
                            meshes.extend(c.edge_meshes.iter());
                        }
                    }
                }
            }
            if let Some(cm) = self.clouds.mesh() {
                meshes.push(cm);
            }
            if let Some(pnm) = self.panorama.mesh() {
                meshes.push(pnm);
            }
            if let Some(vm) = self.voxels.mesh() {
                meshes.push(vm);
            }
            if let Some(pm) = self.particles.mesh() {
                meshes.push(pm);
            }
            self.dirty
                .store(false, std::sync::atomic::Ordering::Relaxed);
            renderer.clock_time = self.clock.current_time;
            renderer.render_with_ui(
                target,
                self.orbit.camera(renderer.width, renderer.height),
                &meshes,
                pick,
                Some(&mut |ctx| {
                    actions = Some(sandcastle_ui::draw_sandcastle_ui(
                        ctx,
                        &mut ui_state,
                        &mut pp,
                        &mut gr,
                    ));
                }),
            )
        };
        self.sandcastle_ui = ui_state;
        if let Some(act) = actions {
            if act.post_process_changed {
                renderer.post_process = pp;
                self.request_render();
            }
            if act.globe_render_changed {
                renderer.globe_render = gr;
                self.request_render();
            }
            if let Some(opts) = act.pc_options {
                let _ = self.set_point_cloud_options(opts);
            }
            if let Some(mode) = act.edge_mode {
                self.edge_display_mode = mode;
                self.request_render();
            }
            if let Some(colorize) = act.colorize_tiles {
                self.set_debug_colorize_tiles(colorize);
            }
            if let Some(sse) = act.max_sse {
                self.max_sse = sse.clamp(1.0, 64.0);
                self.request_render();
            }
            if let Some(show_cls) = act.show_classification {
                for idx in 0..self.extra_tilesets.len() {
                    if self.extra_tilesets[idx].classification {
                        let _ = self.set_extra_tileset_classification(idx, show_cls);
                    }
                }
            }
            if let Some(exag) = act.terrain_exaggeration {
                if let Some(t) = &mut self.terrain {
                    let sse = t.max_sse;
                    let _ = t.options(exag, sse);
                }
            }
        }
        res
    }
    pub fn request_render(&self) {
        self.dirty.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    pub fn set_clouds(
        &mut self,
        specs: Vec<clouds::CloudSpec>,
        renderer: &mut Renderer,
    ) -> Result<(), RenderError> {
        let cam = self.orbit.camera(renderer.width, renderer.height);
        let right = cam.camera_to_ecef.x_axis.normalize_or_zero();
        let up = cam.camera_to_ecef.y_axis.normalize_or_zero();
        self.clouds.load_specs(specs, renderer, right, up)?;
        self.request_render();
        Ok(())
    }
    pub fn clear_clouds(&mut self) {
        self.clouds.clear();
        self.request_render();
    }
    pub fn set_panorama(
        &mut self,
        spec: panorama::PanoramaSpec,
        image_bytes: &[u8],
        renderer: &mut Renderer,
    ) -> Result<(), RenderError> {
        self.panorama.load(&spec, image_bytes, renderer)?;
        self.request_render();
        Ok(())
    }
    pub fn clear_panorama(&mut self) {
        self.panorama.clear();
        self.request_render();
    }
    pub fn set_voxels(
        &mut self,
        spec: voxels::VoxelSpec,
        renderer: &mut Renderer,
    ) -> Result<(), RenderError> {
        self.voxels.load_spec(&spec, renderer)?;
        self.request_render();
        Ok(())
    }
    pub fn clear_voxels(&mut self) {
        self.voxels.clear();
        self.request_render();
    }
    pub fn set_particle_systems(
        &mut self,
        specs: Vec<particles::ParticleSystemSpec>,
        renderer: &mut Renderer,
    ) -> Result<(), RenderError> {
        let cam = self.orbit.camera(renderer.width, renderer.height);
        let right = cam.camera_to_ecef.x_axis.normalize_or_zero();
        let up = cam.camera_to_ecef.y_axis.normalize_or_zero();
        self.particles.load_specs(
            specs,
            renderer,
            cam.eye,
            right,
            up,
            cam.fovy,
            renderer.height.max(1) as f64,
        )?;
        self.request_render();
        Ok(())
    }
    pub fn clear_particle_systems(&mut self) {
        self.particles.clear();
        self.request_render();
    }
    pub fn set_orthographic(&mut self, half_height: f64) {
        self.orbit.orthographic = if half_height > 0.0 {
            Some(half_height)
        } else if half_height < 0.0 {
            Some(-1.0)
        } else {
            None
        };
        self.request_render();
    }
    pub fn set_scene_mode(
        &mut self,
        renderer: &mut Renderer,
        mode: cesium_math::SceneMode,
    ) -> Result<(), RenderError> {
        self.scene_mode = mode;
        let flat_2d = mode != cesium_math::SceneMode::Scene3D;
        renderer.globe_render.show_ground_atmosphere = !flat_2d;
        if let Some(layer) = &mut self.imagery {
            layer.set_flat_2d(flat_2d);
        }
        for overlay in &mut self.overlay_imagery {
            overlay.set_flat_2d(flat_2d);
        }
        if flat_2d && self.globe_2d.is_none() {
            let map = image::load_from_memory(include_bytes!("../../../assets/earth-base-color.png"))
                .map_err(|e| RenderError(format!("Earth texture: {e}")))?
                .to_rgba8();
            self.globe_2d = Some(renderer.upload_globe(
                &globe_mesh_2d(128, 64),
                &BaseColorTexture {
                    width: map.width(),
                    height: map.height(),
                    rgba: map.as_raw(),
                },
            )?);
        }
        self.request_render();
        Ok(())
    }
    pub fn set_view_2d(
        &mut self,
        lon_deg: f64,
        lat_deg: f64,
        height: f64,
        heading_rad: f64,
    ) -> Result<(), RenderError> {
        if !lon_deg.is_finite()
            || !lat_deg.is_finite()
            || !height.is_finite()
            || !heading_rad.is_finite()
        {
            return Err(RenderError("finite 2D view parameters required".into()));
        }
        let x = lon_deg.to_radians() * cesium_math::WGS84_A;
        let y = lat_deg.to_radians() * cesium_math::WGS84_A;
        let eye = DVec3::new(x, y, (height * 0.85).clamp(10.0, 100_000_000.0));
        self.orbit.view = Some(camera_control::Pose {
            eye,
            rotation: glam::DQuat::from_rotation_z(-heading_rad),
        });
        self.request_render();
        Ok(())
    }
    pub fn step_particles(&mut self, dt: f64, renderer: &mut Renderer) -> Result<(), RenderError> {
        if self.particles.is_empty() {
            return Ok(());
        }
        let cam = self.orbit.camera(renderer.width, renderer.height);
        let right = cam.camera_to_ecef.x_axis.normalize_or_zero();
        let up = cam.camera_to_ecef.y_axis.normalize_or_zero();
        self.particles.step_and_rebuild(
            dt,
            renderer,
            cam.eye,
            right,
            up,
            cam.fovy,
            renderer.height.max(1) as f64,
        )?;
        self.request_render();
        Ok(())
    }
    pub fn is_dirty(&self) -> bool {
        self.dirty.load(std::sync::atomic::Ordering::Relaxed)
    }
    pub fn mark_clean(&self) {
        self.dirty
            .store(false, std::sync::atomic::Ordering::Relaxed);
    }
    pub fn set_request_render_mode(&self, enabled: bool) {
        self.request_render_mode
            .store(enabled, std::sync::atomic::Ordering::Relaxed);
    }
    pub fn request_render_mode(&self) -> bool {
        self.request_render_mode
            .load(std::sync::atomic::Ordering::Relaxed)
    }
    pub fn properties(&self, feature: FeatureRef) -> Option<serde_json::Value> {
        if let Some(e) = self.entities.values().find(|e| {
            (e.mesh.id == feature.mesh && e.spec.fill
                || e.outline.as_ref().is_some_and(|o| o.id == feature.mesh))
                && e.visible
        }) {
            return Some(e.spec.metadata());
        }
        if let Some(layer) = self
            .geo_layers
            .values()
            .find(|l| l.meshes.iter().any(|m| m.id == feature.mesh))
        {
            return layer.features.get(feature.feature as usize).cloned();
        }
        let c = self
            .contents
            .values()
            .find(|c| c.meshes.iter().any(|m| m.id == feature.mesh))?;
        let mut out = serde_json::Map::new();
        for (k, v) in c.metadata.as_object()? {
            if let Some(v) = v.as_array().and_then(|a| a.get(feature.feature as usize)) {
                out.insert(k.clone(), v.clone());
            }
        }
        Some(serde_json::Value::Object(out))
    }
    pub fn set_terrain(
        &mut self,
        renderer: &mut Renderer,
        provider: terrain::Provider,
    ) -> Result<(), RenderError> {
        if self.globe.is_none() {
            return Err(RenderError("terrain requires an Earth scene".into()));
        }
        let layer = terrain::Terrain::new(renderer, provider)?;
        self.terrain = Some(layer);
        Ok(())
    }
    pub fn clear_terrain(&mut self) {
        self.terrain = None;
    }
    pub fn focus_location(&mut self, lon: f64, lat: f64, height: f64) -> Result<(), RenderError> {
        if !lon.is_finite()
            || !lat.is_finite()
            || lat.abs() > 90.0
            || !height.is_finite()
            || !(10.0..=30_000_000.0).contains(&height)
        {
            return Err(RenderError("location longitude/latitude/height".into()));
        }
        if self.globe.is_none() {
            return Err(RenderError("location requires Earth scene".into()));
        }
        self.release_camera();
        self.orbit = Orbit::earth();
        self.orbit.yaw = lon.to_radians().rem_euclid(std::f64::consts::TAU);
        // Orbit angles are geocentric. Convert the requested geodetic latitude
        // to the radial direction through the WGS84 surface point.
        let surface = cesium_math::Cartographic::degrees(lon, lat, 0.)
            .map_err(|e| RenderError(e.to_string()))?
            .to_ecef();
        self.orbit.pitch = surface.z.atan2(surface.truncate().length()).clamp(
            -std::f64::consts::FRAC_PI_2 + 1e-6,
            std::f64::consts::FRAC_PI_2 - 1e-6,
        );
        self.orbit.distance = self.orbit.surface_radius() + height;
        Ok(())
    }
    pub fn look_at_terrain(&mut self, lon: f64, lat: f64, range: f64) -> Result<(), RenderError> {
        self.focus_location(lon, lat, range)?;
        let lon = lon.to_radians();
        let lat = lat.to_radians();
        let height = self
            .terrain
            .as_ref()
            .and_then(|t| t.height_at(lon, lat).map(|h| h * t.exaggeration))
            .unwrap_or(0.0);
        self.orbit = Orbit::new(
            cesium_math::Cartographic::radians(lon, lat, height)
                .map_err(|e| RenderError(e.to_string()))?
                .to_ecef(),
            range / 4.0,
        );
        self.terrain_focus = Some((lon, lat));
        Ok(())
    }
    pub fn update_terrain(&mut self, renderer: &mut Renderer) -> Result<(), RenderError> {
        let Some(terrain) = &mut self.terrain else {
            return Ok(());
        };
        if let Some((lon, lat)) = self.terrain_focus {
            if !self.orbit.globe_mode {
                if let Some(h) = terrain.height_at(lon, lat) {
                    self.orbit.target =
                        cesium_math::Cartographic::radians(lon, lat, h * terrain.exaggeration)
                            .unwrap()
                            .to_ecef();
                }
            }
        }
        if self.orbit.view.is_none() {
            let camera = self.orbit.camera(renderer.width, renderer.height);
            if let Ok(position) = cesium_math::Cartographic::from_ecef(camera.eye) {
                let height = terrain
                    .height_at(position.longitude, position.latitude)
                    .unwrap_or(0.0)
                    * terrain.exaggeration;
                if position.height < height + 10.0 {
                    let outward = DVec3::new(
                        position.latitude.cos() * position.longitude.cos(),
                        position.latitude.cos() * position.longitude.sin(),
                        position.latitude.sin(),
                    );
                    let direction = (camera.eye - self.orbit.target).normalize();
                    self.orbit.distance +=
                        (height + 10.0 - position.height) / direction.dot(outward).max(0.1);
                }
            }
        }
        terrain.update(
            renderer,
            self.orbit.camera(renderer.width, renderer.height),
            self.imagery.as_ref(),
        )?;
        let needs_terrain_refresh = terrain.has_unrefreshed(self.imagery.as_ref());
        let mut reclamped = false;
        for resident in self.entities.values_mut() {
            let Some((lon, lat)) = resident.spec.polygon_ground_point() else {
                continue;
            };
            let Some(h) = terrain.height_at(lon, lat).map(|h| h * terrain.exaggeration) else {
                continue;
            };
            let needs_drape = resident.spec.is_ground_draped_polygon()
                && resident.terrain_revision != terrain.tile_revision;
            if needs_drape || resident.ground_height.is_none_or(|prev| (prev - h).abs() > 0.5) {
                let mut rebuilt = upload_entity(
                    renderer,
                    resident.spec.clone(),
                    self.clock.current_time,
                    Some(h),
                    Some(terrain),
                )?;
                rebuilt.visible = resident.visible;
                *resident = rebuilt;
                reclamped = true;
            }
        }
        if reclamped {
            renderer.invalidate_pick();
        }
        if needs_terrain_refresh {
            self.request_render();
        }
        Ok(())
    }
    pub fn focus_globe(&mut self) {
        if self.globe.is_some() {
            self.release_camera();
            self.orbit = Orbit::earth();
            self.terrain_focus = None;
        }
    }
    pub fn stats(&self) -> String {
        let geo_bytes = self
            .geo_layers
            .values()
            .flat_map(|l| l.meshes.iter())
            .map(|m| m.bytes)
            .sum::<usize>();
        let geo_draws = self
            .geo_layers
            .values()
            .map(|l| l.meshes.len())
            .sum::<usize>();
        let globe_bytes = self.globe.as_ref().map_or(0, |g| g.bytes);
        let draw_calls = self
            .draws
            .iter()
            .filter_map(|id| self.contents.get(id))
            .map(|c| c.meshes.len())
            .sum::<usize>()
            + self.terrain.as_ref().map_or_else(
                || {
                    self.imagery
                        .as_ref()
                        .map_or(usize::from(self.globe.is_some()), |i| {
                            i.meshes().len() + self.poles.len()
                        })
                },
                |t| t.meshes().len(),
            );
        let terrain_status = self
            .terrain
            .as_ref()
            .map_or("terrain off".into(), |t| t.stats());
        format!(
            "Earth {} | height {:.1} m | resident {} | GPU {:.1} MiB | draws {} | errors {} | GeoJSON {} layers | Entities {} | {} | {}",
            if self.globe.is_some() { "yes" } else { "no" },
            self.orbit.height(),
            self.contents.len(),
            (self.cache.budget.used()
                + geo_bytes
                + self.entities.values().map(|e|e.mesh.bytes+e.extra_meshes.iter().map(|(m,_)|m.bytes).sum::<usize>()+e.outline.as_ref().map_or(0,|o|o.bytes)).sum::<usize>()
                + globe_bytes
                + self.imagery.as_ref().map_or(0, |i| i.gpu_bytes())
                + self.terrain.as_ref().map_or(0,|t|t.gpu_bytes())
                + self.poles.iter().map(|m| m.bytes).sum::<usize>()) as f64
                / 1048576.0,
            draw_calls+geo_draws+self.entities.values().filter(|e|e.visible).map(|e|if e.spec.fill {1+e.extra_meshes.len()} else {0}+usize::from(e.outline.is_some())).sum::<usize>(),
            self.errors,
            self.geo_layers.len(),
            self.entities.len(),
            self.imagery
                .as_ref()
                .map_or("offline base".into(), |i| i.stats()),
            terrain_status
        )
    }
}
/// Checked feature-preserving transformed normal, useful to API consumers.
pub fn normal_matrix(model: DMat4) -> Option<DMat3> {
    let a = linear_part(model);
    if !a.is_finite() || a.determinant().abs() < 1e-20 {
        None
    } else {
        Some(a.inverse().transpose())
    }
}

#[cfg(test)]
mod earth_tests {
    use super::*;
    #[test]
    fn global_camera_stays_outside_and_sees_earth() {
        let mut orbit = Orbit::earth();
        let sphere = cesium_math::Sphere {
            center: DVec3::ZERO,
            radius: cesium_math::WGS84_A,
        };
        let c = orbit.camera(1280, 800);
        assert!(c.visible(sphere));
        assert!(c.eye.length() > sphere.radius);
        assert_eq!(orbit.target, DVec3::ZERO);
        orbit.zoom(10000.0);
        let position = cesium_math::Cartographic::from_ecef(orbit.camera(1280, 800).eye).unwrap();
        assert!(position.height > 9.9);
        orbit.zoom(-10000.0);
        assert!(orbit.distance <= 100_000_000.0);
    }
    #[test]
    fn globe_zoom_reaches_close_view_and_roundtrips() {
        let mut orbit = Orbit::earth();
        let initial = orbit.height();
        orbit.zoom(10.0);
        assert!(orbit.height() < initial * 0.4);
        orbit.zoom(-10.0);
        assert!((orbit.height() - initial).abs() < 1e-6);
        for _ in 0..100 {
            orbit.zoom(2.0);
        }
        assert!(orbit.height() < 11.0);
        assert!(orbit.camera(800, 600).near < 1.0);
        let position = cesium_math::Cartographic::from_ecef(orbit.camera(800, 600).eye).unwrap();
        assert!(position.height > 9.9);
        orbit.drag(20000.0, 20000.0);
        assert!((orbit.height() - 10.0).abs() < 1e-6);
        let before = orbit.distance;
        orbit.zoom(f64::NAN);
        orbit.zoom(f64::INFINITY);
        assert_eq!(orbit.distance, before);
        orbit.zoom(-2.0);
        assert!(orbit.height() > 12.0);
        // Surface distance varies with latitude. Rotation must preserve clearance, including poles.
        for latitude in [-1.4, 0.0, 1.4] {
            orbit.pitch = latitude;
            orbit.distance = orbit.surface_radius() + 10.0;
            orbit.drag(1000.0, 1000.0);
            assert!(
                cesium_math::Cartographic::from_ecef(orbit.camera(800, 600).eye)
                    .unwrap()
                    .height
                    > 9.9
            );
        }
    }
    #[test]
    fn bundled_map_has_global_two_to_one_extent() {
        let map = image::load_from_memory(include_bytes!("../../../assets/earth-base-color.png"))
            .unwrap();
        assert_eq!(map.width(), 1024);
        assert_eq!(map.width(), map.height() * 2);
    }
    #[test]
    fn request_render_dirty_lifecycle() {
        let scene = Scene {
            clock: Default::default(),
            entities: BTreeMap::new(),
            entity_groups: vec![],
            tileset: None,
            extra_tilesets: Vec::new(),
            orbit: Orbit::earth(),
            max_sse: 16.0,
            point_cloud_options: PointCloudOptions::default(),
            tileset_style: None,
            debug_colorize_tiles: false,
            edge_display_mode: cesium_renderer::EdgeDisplayMode::SurfacesOnly,
            tileset_split_direction: 0,
            tileset_model_matrix: DMat4::IDENTITY,
            contents: HashMap::new(),
            cache: Residency::new(1024),
            globe: None,
            globe_2d: None,
            scene_mode: cesium_math::SceneMode::Scene3D,
            imagery: None,
            overlay_imagery: Vec::new(),
            terrain: None,
            poles: Vec::new(),
            draws: Vec::new(),
            last_selection: None,
            errors: 0,
            geo_layers: BTreeMap::new(),
            next_geo_id: 0,
            terrain_focus: None,
            camera_control: Default::default(),
            clouds: clouds::CloudManager::new(),
            panorama: panorama::PanoramaManager::new(),
            particles: particles::ParticleManager::new(),
            voxels: voxels::VoxelManager::new(),
            sandcastle_ui: sandcastle_ui::SandcastleUi::default(),
            request_render_mode: std::sync::atomic::AtomicBool::new(false),
            dirty: std::sync::atomic::AtomicBool::new(true),
        };
        assert!(scene.is_dirty());
        assert!(!scene.request_render_mode());
        scene.mark_clean();
        assert!(!scene.is_dirty());
        scene.set_request_render_mode(true);
        assert!(scene.request_render_mode());
        scene.request_render();
        assert!(scene.is_dirty());
    }
}

mod extended_instances;
mod line_set;
pub mod wide_polyline;

mod corridor;

pub mod entity_groups;
mod scene_projection;

pub mod scene_recipes;

pub mod polygon_surface;

pub mod polyline_volume;

pub mod entity_variants;

// Reuse the mesh vertex layout while keeping PNTS coordinates in the tile frame.
fn point_primitive(cloud: &PointCloud) -> Result<Primitive, RenderError> {
    let count = u32::try_from(cloud.points.len())
        .map_err(|_| RenderError("point count overflow".into()))?;
    let vertices = cloud
        .points
        .iter()
        .map(|p| Vertex {
            position: p.position,
            normal: p.normal,
            uv: [0.; 2],
            feature_id: p.feature_id,
            uv1: [0.; 2],
            color: [
                cesium_math::srgb_to_linear(p.color[0] as f64) as f32,
                cesium_math::srgb_to_linear(p.color[1] as f64) as f32,
                cesium_math::srgb_to_linear(p.color[2] as f64) as f32,
                p.color[3],
            ],
            tangent: [0.; 4],
        })
        .collect();
    let material = Material {
        unlit: true,
        lambert: cloud.has_normals,
        double_sided: true,
        alpha_blend: cloud.points.iter().any(|p| p.color[3] < 1.),
        ..Default::default()
    };
    Ok(Primitive {
        vertices,
        indices: (0..count).collect(),
        transform: DMat4::IDENTITY,
        material,
    })
}

#[cfg(test)]
mod point_cloud_render_tests {
    use super::*;

    #[test]
    fn sizing_options_follow_geometric_error_and_defaults() {
        let defaults = PointCloudOptions::default();
        let style = defaults.style(Some(3.0), 2.0, 16.0).unwrap();
        assert_eq!(style.size, 1.0);
        assert_eq!(style.geometric_error, None);
        assert!(defaults.normal_shading);
        assert!(!defaults.back_face_culling);
        let options: PointCloudOptions = serde_json::from_str(r#"{"attenuation":true,"pointSize":3,"geometricErrorScale":2,"baseResolution":0.5,"maximumAttenuation":8,"normalShading":false,"backFaceCulling":true}"#).unwrap();
        assert!(!options.normal_shading);
        assert!(options.back_face_culling);
        assert_eq!(
            options.style(Some(3.0), 4.0, 16.0).unwrap().geometric_error,
            Some(6.0)
        );
        assert_eq!(
            options.style(Some(0.0), 4.0, 16.0).unwrap().geometric_error,
            Some(1.0)
        );
        assert_eq!(
            PointCloudOptions {
                base_resolution: None,
                ..options
            }
            .style(None, 4.0, 16.0)
            .unwrap()
            .geometric_error,
            Some(8.0)
        );
        assert!(PointCloudOptions {
            point_size: 0.0,
            ..options
        }
        .style(None, 0.0, 1.0)
        .is_err());
        assert!(serde_json::from_str::<PointCloudOptions>(r#"{"eyeDomeLighting":true}"#).is_err());
    }

    #[test]
    #[ignore = "requires a native GPU or Mesa Vulkan software adapter"]
    fn standalone_pnts_uploads_renders_and_retains_metadata() {
        pollster::block_on(async {
            let inst = cesium_renderer::instance();
            let (_, device, queue) = cesium_renderer::device(&inst, None).await.unwrap();
            let mut renderer =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64).unwrap();
            let mut scene = Scene::new(&mut renderer, None).unwrap();
            let cloud = cesium_formats::decode_point_cloud(
                include_bytes!("../../../tests/fixtures/cesium-pointcloud-batched.pnts"),
                &DecodeLimits::default(),
            )
            .unwrap();
            let id = cloud.points[0].feature_id;
            scene.add_static_points(&mut renderer, cloud).unwrap();
            let options = PointCloudOptions {
                point_size: 5.0,
                attenuation: true,
                base_resolution: Some(2.0),
                maximum_attenuation: Some(12.0),
                normal_shading: false,
                back_face_culling: true,
                ..Default::default()
            };
            scene.set_point_cloud_options(options).unwrap();
            assert_eq!(scene.point_cloud_options(), options);
            let style = scene.contents[&0].meshes[0].point_style().unwrap();
            assert_eq!(style.size, 5.0);
            assert_eq!(style.geometric_error, Some(2.0));
            assert_eq!(style.maximum_attenuation, 12.0);
            assert!(!style.normal_shading);
            assert!(style.back_face_culling);
            assert!(scene.tileset.is_none());
            assert!(scene.globe.is_none());
            assert_eq!(scene.draws, [0]);
            let resident = &scene.contents[&0];
            assert_eq!(resident.metadata["name"][0], "section0");
            let feature = FeatureRef {
                mesh: resident.meshes[0].id,
                feature: id,
            };
            assert_eq!(
                scene.properties(feature).unwrap()["name"],
                resident.metadata["name"][id as usize]
            );
            let target = cesium_renderer::attachment(
                &renderer.device,
                64,
                64,
                renderer.format(),
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            );
            scene
                .render(
                    &mut renderer,
                    &target.create_view(&Default::default()),
                    None,
                )
                .unwrap();
            renderer
                .device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: Some(std::time::Duration::from_secs(30)),
                })
                .unwrap();
        });
    }

    #[test]
    fn scene_renders_draco_point_cloud() {
        pollster::block_on(async {
            let inst = cesium_renderer::instance();
            let (_, device, queue) = cesium_renderer::device(&inst, None).await.unwrap();
            let mut renderer =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64).unwrap();
            let mut scene = Scene::new(&mut renderer, None).unwrap();
            let cloud = cesium_formats::decode_point_cloud(
                include_bytes!("../../../tests/fixtures/cesium-pointcloud-draco-batched.pnts"),
                &DecodeLimits::default(),
            )
            .unwrap();
            let id = cloud.points[0].feature_id;
            scene.add_static_points(&mut renderer, cloud).unwrap();
            let target = cesium_renderer::attachment(
                &renderer.device,
                64,
                64,
                renderer.format(),
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            );
            scene
                .render(
                    &mut renderer,
                    &target.create_view(&Default::default()),
                    None,
                )
                .unwrap();
            renderer
                .device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: Some(std::time::Duration::from_secs(30)),
                })
                .unwrap();
            let resident = &scene.contents[&0];
            let feature = FeatureRef {
                mesh: resident.meshes[0].id,
                feature: id,
            };
            assert_eq!(
                scene.properties(feature).unwrap()["name"],
                resident.metadata["name"][id as usize]
            );
        });
    }

    #[test]
    fn upstream_batched_points_preserve_geometry_color_and_feature_ids() {
        let cloud = cesium_formats::decode_point_cloud(
            include_bytes!("../../../tests/fixtures/cesium-pointcloud-batched.pnts"),
            &DecodeLimits::default(),
        )
        .unwrap();
        let p = point_primitive(&cloud).unwrap();
        assert_eq!(p.vertices.len(), cloud.points.len());
        assert_eq!(p.indices.len(), cloud.points.len());
        for (i, (vertex, point)) in p.vertices.iter().zip(&cloud.points).enumerate() {
            assert_eq!(p.indices[i] as usize, i);
            assert_eq!(vertex.position, point.position);
            assert_eq!(vertex.color, point.color);
            assert_eq!(vertex.feature_id, point.feature_id);
        }
        assert!(p.material.unlit);
        assert_eq!(p.transform, DMat4::IDENTITY);
    }

    #[test]
    fn scene_2d_renders_globe_2d() {
        pollster::block_on(async {
            let inst = cesium_renderer::instance();
            let (_, device, queue) = cesium_renderer::device(&inst, None).await.unwrap();
            let mut renderer =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64).unwrap();
            let mut scene = Scene::new(&mut renderer, None).unwrap();
            scene.set_scene_mode(&mut renderer, cesium_math::SceneMode::Scene2D).unwrap();
            scene.set_view_2d(-95.0, 38.0, 11_000_000.0, 0.0).unwrap();
            let target = cesium_renderer::attachment(
                &renderer.device,
                64,
                64,
                renderer.format(),
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            );
            scene
                .render(
                    &mut renderer,
                    &target.create_view(&Default::default()),
                    None,
                )
                .unwrap();
            let buf = renderer.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: 64 * 64 * 4,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut enc = renderer.device.create_command_encoder(&Default::default());
            enc.copy_texture_to_buffer(
                target.as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: &buf,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(64 * 4),
                        rows_per_image: Some(64),
                    },
                },
                wgpu::Extent3d { width: 64, height: 64, depth_or_array_layers: 1 },
            );
            renderer.queue.submit([enc.finish()]);
            let slice = buf.slice(..);
            slice.map_async(wgpu::MapMode::Read, |_| {});
            renderer.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            let data = slice.get_mapped_range().unwrap();
            let center = &data[(32 * 64 + 32) * 4..(32 * 64 + 32) * 4 + 4];
            println!("2D center pixel: {:?}", center);
            assert!(center[0] > 0 || center[1] > 0 || center[2] > 0, "2D globe center was black: {:?}", center);
        });
    }

    #[test]
    fn apply_style_cross_texcoord_samples_uv1() {
        use cesium_formats::{
            FeatureIdTexture, Material, Primitive, PrimitiveTopology, Texture,
            TextureImage, TextureSampler, Vertex,
        };
        use std::sync::Arc;

        // 2x1 base texture on TEXCOORD_0 (both pixels white)
        let base_tex = Texture {
            image: Arc::new(TextureImage {
                width: 2,
                height: 1,
                rgba: vec![255, 255, 255, 255, 255, 255, 255, 255],
             compressed: None }),
            sampler: TextureSampler::default(),
            tex_coord: 0,
        };
        // 2x1 feature ID texture on TEXCOORD_1: left pixel (u1 < 0.5) => fid 0, right pixel (u1 >= 0.5) => fid 1
        let fit = FeatureIdTexture {
            texture: Texture {
                image: Arc::new(TextureImage {
                    width: 2,
                    height: 1,
                    rgba: vec![0, 0, 0, 255, 1, 0, 0, 255],
                 compressed: None }),
                sampler: TextureSampler::default(),
                tex_coord: 1,
            },
            channels: vec![0],
            null_feature_id: None,
        };
        // Triangle covering base UV [0,1]x[0,1], with UV1 flipped horizontally (u1 = 1 - u0)
        let v = |u0: f32, v0: f32, u1: f32, v1: f32| Vertex {
            position: [0.0, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [u0, v0],
            feature_id: 0,
            uv1: [u1, v1],
            color: [1.0; 4],
            tangent: [1.0, 0.0, 0.0, 1.0],
        };
        let mut prim = Primitive {
            vertices: vec![
                v(0.0, 0.0, 1.0, 0.0),
                v(1.0, 0.0, 0.0, 0.0),
                v(1.0, 1.0, 0.0, 1.0),
                v(0.0, 1.0, 1.0, 1.0),
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
            transform: DMat4::IDENTITY,
            material: Material {
                alpha_blend: false,
                pattern: None,
                base_color: [1.0; 4],
                metallic: 0.0,
                roughness: 1.0,
                double_sided: true,
                face_forward: false,
                two_pass: false,
                lambert: false,
                emissive: [0.0; 3],
                normal_scale: 1.0,
                occlusion_strength: 1.0,
                textures: [Some(base_tex), None, None, None, None],
                unlit: true,
                topology: PrimitiveTopology::Triangles,
                point_size: 1.0,
                clearcoat_factor: 0.0,
                clearcoat_roughness: 0.0,
                silhouette_size: 0.0,
                depth_fail: false,
                classification: false,
                color_blend: None,
                alpha_mask: None,
                feature_id_texture: Some(fit),
            },
        };
        let metadata = serde_json::json!({
            "batchLength": 2,
            "class": ["a", "b"]
        });
        let style = crate::tile_style::TileStyle::from_json(&serde_json::json!({
            "color": {
                "conditions": [
                    ["${class} === 'b'", "color('red')"],
                    ["true", "color('blue')"]
                ]
            }
        }))
        .unwrap();
        let fit = prim.material.feature_id_texture.clone().unwrap();
        let mut cache = HashMap::new();
        apply_feature_id_texture_style(&mut prim, &fit, &metadata, None, &style, &mut cache);
        let baked = &prim.material.textures[0].as_ref().unwrap().image.rgba;
        // Left base pixel (u0=0.25 => u1=0.75 => fid=1 => 'b' => red)
        assert!(baked[0] > 200 && baked[2] < 30, "expected red at left pixel, got {:?}", &baked[0..4]);
        // Right base pixel (u0=0.75 => u1=0.25 => fid=0 => 'a' => blue)
        assert!(baked[6] > 200 && baked[4] < 30, "expected blue at right pixel, got {:?}", &baked[4..8]);
    }
}
