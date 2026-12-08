//! Volumetric cumulus cloud billboard batching for `cesium-viewer`.

use cesium_formats::{Material, Pattern, Primitive, Vertex};
use cesium_math::{Cartographic, Ellipsoid};
use cesium_renderer::{GpuMesh, RenderError, Renderer};
use glam::{DMat4, DVec3};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CloudSpec {
    pub position_degrees: Option<[f64; 3]>,
    pub position_cartesian: Option<[f64; 3]>,
    pub lon: Option<f64>,
    pub lat: Option<f64>,
    pub height: Option<f64>,
    pub scale: Option<[f64; 2]>,
    pub maximum_size: Option<[f64; 3]>,
    pub color: Option<[f32; 4]>,
    pub slice: Option<f32>,
    pub brightness: Option<f32>,
    pub noise_detail: Option<f32>,
}

impl Default for CloudSpec {
    fn default() -> Self {
        Self {
            position_degrees: None,
            position_cartesian: None,
            lon: None,
            lat: None,
            height: None,
            scale: None,
            maximum_size: None,
            color: None,
            slice: None,
            brightness: None,
            noise_detail: None,
        }
    }
}

pub struct CloudManager {
    specs: Vec<CloudSpec>,
    mesh: Option<GpuMesh>,
}

impl CloudManager {
    pub fn new() -> Self {
        Self {
            specs: Vec::new(),
            mesh: None,
        }
    }

    pub fn clear(&mut self) {
        self.specs.clear();
        self.mesh = None;
    }

    pub fn mesh(&self) -> Option<&GpuMesh> {
        self.mesh.as_ref()
    }

    pub fn load_specs(
        &mut self,
        specs: Vec<CloudSpec>,
        renderer: &mut Renderer,
        camera_right: DVec3,
        camera_up: DVec3,
    ) -> Result<(), RenderError> {
        self.specs = specs;
        self.rebuild_mesh(renderer, camera_right, camera_up)
    }

    fn resolve_position(spec: &CloudSpec) -> Option<DVec3> {
        if let Some([x, y, z]) = spec.position_cartesian {
            return Some(DVec3::new(x, y, z));
        }
        if let Some([lon_deg, lat_deg, height]) = spec.position_degrees {
            let c = Cartographic::from_degrees(lon_deg, lat_deg, Some(height));
            return Ellipsoid::WGS84.cartographic_to_cartesian(c);
        }
        if let (Some(lon_deg), Some(lat_deg)) = (spec.lon, spec.lat) {
            let c = Cartographic::from_degrees(lon_deg, lat_deg, Some(spec.height.unwrap_or(0.0)));
            return Ellipsoid::WGS84.cartographic_to_cartesian(c);
        }
        None
    }

    fn rebuild_mesh(
        &mut self,
        renderer: &mut Renderer,
        camera_right: DVec3,
        camera_up: DVec3,
    ) -> Result<(), RenderError> {
        if self.specs.is_empty() {
            self.mesh = None;
            return Ok(());
        }

        let mut anchor = None;
        for spec in &self.specs {
            if let Some(p) = Self::resolve_position(spec) {
                anchor = Some(p);
                break;
            }
        }
        let Some(anchor) = anchor else {
            self.mesh = None;
            return Ok(());
        };

        let normal_v = -(camera_right.cross(camera_up)).normalize_or_zero();
        let normal = [normal_v.x as f32, normal_v.y as f32, normal_v.z as f32];
        let mut vertices = Vec::with_capacity(self.specs.len() * 4);
        let mut indices = Vec::with_capacity(self.specs.len() * 6);

        let mut first_slice = 0.36f32;
        let mut first_max = [25.0f32, 12.0, 15.0];
        let mut first_noise = 16.0f32;
        let mut first_brightness = 1.0f32;
        let mut first_color = [1.0f32; 4];

        for (i, spec) in self.specs.iter().enumerate() {
            let Some(pos) = Self::resolve_position(spec) else {
                continue;
            };
            let scale = spec.scale.unwrap_or([25.0, 12.0]);
            let half_w = scale[0].max(0.1) * 0.5;
            let half_h = scale[1].max(0.1) * 0.5;
            let color = spec.color.unwrap_or([1.0, 1.0, 1.0, 1.0]);
            let slice = spec.slice.unwrap_or(0.36);
            let max_size = spec.maximum_size.unwrap_or([25.0, 12.0, 15.0]);
            let brightness = spec.brightness.unwrap_or(1.0);
            let noise_detail = spec.noise_detail.unwrap_or(16.0);

            if i == 0 {
                first_slice = slice;
                first_max = [max_size[0] as f32, max_size[1] as f32, max_size[2] as f32];
                first_noise = noise_detail;
                first_brightness = brightness;
                first_color = color;
            }

            let rel = pos - anchor;
            let rx = camera_right * half_w;
            let uy = camera_up * half_h;
            let corners = [
                (rel - rx - uy, [0.0, 1.0]),
                (rel + rx - uy, [1.0, 1.0]),
                (rel + rx + uy, [1.0, 0.0]),
                (rel - rx + uy, [0.0, 0.0]),
            ];
            let base = vertices.len() as u32;
            for (c, uv) in corners {
                vertices.push(Vertex {
                    position: [c.x as f32, c.y as f32, c.z as f32],
                    normal,
                    uv,
                    feature_id: 0,
                    uv1: [slice, brightness],
                    color,
                    tangent: [1.0, 0.0, 0.0, 1.0],
                });
            }
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }

        if vertices.is_empty() {
            self.mesh = None;
            return Ok(());
        }

        let prim = Primitive {
            vertices,
            indices,
            material: Material {
                alpha_blend: true,
                unlit: true,
                double_sided: true,
                base_color: first_color,
                pattern: Some(Pattern {
                    kind: 12,
                    secondary: [first_slice, first_max[0], first_max[1], first_max[2]],
                    repeat: [first_noise, first_brightness],
                    offset: 0.0,
                    axis: 0,
                    thickness: [0.0, 0.0],
                    cell_alpha: 1.0,
                }),
                ..Default::default()
            },
            transform: DMat4::IDENTITY,
        };
        let model = DMat4::from_translation(anchor);
        self.mesh = Some(renderer.upload(&prim, model, false)?);
        Ok(())
    }
}
