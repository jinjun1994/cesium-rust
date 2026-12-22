//! Equirectangular panorama sphere rendering for `cesium-viewer`.

use std::sync::Arc;

use cesium_formats::{Material, Primitive, Texture, TextureImage, TextureSampler, Vertex};
use cesium_math::{Cartographic, Ellipsoid, FixedFrameTransforms, Matrix4};
use cesium_renderer::{GpuMesh, RenderError, Renderer};
use glam::{DMat4, DVec3};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PanoramaSpec {
    pub position_degrees: Option<[f64; 3]>,
    pub position_cartesian: Option<[f64; 3]>,
    pub radius: Option<f64>,
    pub repeat_horizontal: Option<f64>,
    pub repeat_vertical: Option<f64>,
}

impl Default for PanoramaSpec {
    fn default() -> Self {
        Self {
            position_degrees: None,
            position_cartesian: None,
            radius: None,
            repeat_horizontal: None,
            repeat_vertical: None,
        }
    }
}

pub struct PanoramaManager {
    mesh: Option<GpuMesh>,
}

impl PanoramaManager {
    pub fn new() -> Self {
        Self { mesh: None }
    }

    pub fn clear(&mut self) {
        self.mesh = None;
    }

    pub fn mesh(&self) -> Option<&GpuMesh> {
        self.mesh.as_ref()
    }

    pub fn load(
        &mut self,
        spec: &PanoramaSpec,
        image_bytes: &[u8],
        renderer: &mut Renderer,
    ) -> Result<(), RenderError> {
        let img = image::load_from_memory(image_bytes)
            .map_err(|e| RenderError(format!("panorama image decode failed: {e}")))?
            .to_rgba8();
        let (width, height) = img.dimensions();
        if width < 2 || height < 2 {
            return Err(RenderError("panorama image too small".into()));
        }

        let origin = resolve_origin(spec);
        let enu = FixedFrameTransforms::east_north_up_to_fixed_frame(origin.into(), None)
            .unwrap_or_else(|_| Matrix4::from(DMat4::from_translation(origin)));
        let transform: DMat4 = enu.into();

        let radius = spec.radius.unwrap_or(500.0).max(10.0) as f32;
        let rep_h = spec.repeat_horizontal.unwrap_or(1.0) as f32;
        let rep_v = spec.repeat_vertical.unwrap_or(1.0) as f32;

        let lon_segs = 64usize;
        let lat_segs = 32usize;
        let mut vertices = Vec::with_capacity((lon_segs + 1) * (lat_segs + 1));
        let mut indices = Vec::with_capacity(lon_segs * lat_segs * 6);

        for iy in 0..=lat_segs {
            let v_frac = iy as f32 / lat_segs as f32;
            // phi from +PI/2 (top/+Z) to -PI/2 (bottom/-Z)
            let phi = std::f32::consts::FRAC_PI_2 - v_frac * std::f32::consts::PI;
            let cos_phi = phi.cos();
            let sin_phi = phi.sin();

            for ix in 0..=lon_segs {
                let u_frac = ix as f32 / lon_segs as f32;
                // Map u=0.75 to +Y (North) matching CesiumJS EquirectangularPanorama orientation
                let az = (u_frac - 0.75) * std::f32::consts::TAU;
                let dir = [az.sin() * cos_phi, az.cos() * cos_phi, sin_phi];
                let pos = [dir[0] * radius, dir[1] * radius, dir[2] * radius];
                let normal = [-dir[0], -dir[1], -dir[2]];
                vertices.push(Vertex {
                    position: pos,
                    normal,
                    uv: [u_frac * rep_h, v_frac * rep_v],
                    feature_id: 0,
                    uv1: [0.0, 0.0],
                    color: [1.0, 1.0, 1.0, 1.0],
                    tangent: [1.0, 0.0, 0.0, 1.0],
                });
            }
        }

        let stride = (lon_segs + 1) as u32;
        for iy in 0..lat_segs as u32 {
            for ix in 0..lon_segs as u32 {
                let a = iy * stride + ix;
                let b = a + 1;
                let c = a + stride;
                let d = c + 1;
                // Inward-facing winding
                indices.extend_from_slice(&[a, b, c, b, d, c]);
            }
        }

        let tex = Texture {
            image: Arc::new(TextureImage {
                width,
                height,
                rgba: img.into_raw(),
             compressed: None }),
            sampler: TextureSampler {
                wrap_s: 10497, // Repeat
                wrap_t: 33071, // ClampToEdge
                mag: 9729,     // Linear
                min: 9729,     // Linear
            },
            tex_coord: 0,
        };

        let prim = Primitive {
            vertices,
            indices,
            transform,
            material: Material {
                unlit: true,
                double_sided: true,
                alpha_blend: false,
                textures: [Some(tex), None, None, None, None],
                ..Default::default()
            },
        };

        let mesh = renderer.upload(&prim, transform, false)?;
        self.mesh = Some(mesh);
        Ok(())
    }
}

fn resolve_origin(spec: &PanoramaSpec) -> DVec3 {
    if let Some(c) = spec.position_cartesian {
        return DVec3::new(c[0], c[1], c[2]);
    }
    if let Some([lon_deg, lat_deg, h]) = spec.position_degrees {
        let carto = Cartographic::from_degrees(lon_deg, lat_deg, Some(h));
        return Ellipsoid::WGS84
            .cartographic_to_cartesian(carto)
            .unwrap_or(DVec3::ZERO);
    }
    DVec3::ZERO
}
