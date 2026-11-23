//! Procedural 3D Voxel grid mesh builder for `cesium-viewer`.

use cesium_formats::{Material, Primitive, Vertex};
use cesium_renderer::{GpuMesh, RenderError, Renderer};
use glam::{DMat4, DVec3};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct VoxelSpec {
    pub dimensions: [u32; 3],
    pub half_extents: [f64; 3],
    pub center: Option<[f64; 3]>,
    pub seed: u32,
    pub density: f32,
    pub unlit: bool,
}

impl Default for VoxelSpec {
    fn default() -> Self {
        Self {
            dimensions: [16, 16, 16],
            half_extents: [6_378_137.0, 6_378_137.0, 6_378_137.0],
            center: None,
            seed: 1,
            density: 0.5,
            unlit: false,
        }
    }
}

pub struct VoxelManager {
    mesh: Option<GpuMesh>,
}

impl VoxelManager {
    pub fn new() -> Self {
        Self { mesh: None }
    }

    pub fn clear(&mut self) {
        self.mesh = None;
    }

    pub fn mesh(&self) -> Option<&GpuMesh> {
        self.mesh.as_ref()
    }

    pub fn load_spec(&mut self, spec: &VoxelSpec, renderer: &mut Renderer) -> Result<(), RenderError> {
        let nx = spec.dimensions[0].clamp(1, 32) as usize;
        let ny = spec.dimensions[1].clamp(1, 32) as usize;
        let nz = spec.dimensions[2].clamp(1, 32) as usize;

        let mut grid = vec![None; nx * ny * nz];
        let mut state = spec.seed.max(1) as u64;
        let mut next_f32 = || -> f32 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((state >> 32) as u32) as f32 / (u32::MAX as f32)
        };

        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    if next_f32() <= spec.density {
                        let r = next_f32();
                        let g = next_f32();
                        let b = next_f32();
                        grid[z * ny * nx + y * nx + x] = Some([r, g, b, 1.0]);
                    }
                }
            }
        }

        let hx = spec.half_extents[0];
        let hy = spec.half_extents[1];
        let hz = spec.half_extents[2];
        let dx = (2.0 * hx / nx as f64) as f32;
        let dy = (2.0 * hy / ny as f64) as f32;
        let dz = (2.0 * hz / nz as f64) as f32;
        let ox = -(hx as f32);
        let oy = -(hy as f32);
        let oz = -(hz as f32);

        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        let is_filled = |x: isize, y: isize, z: isize| -> bool {
            if x < 0 || y < 0 || z < 0 || x >= nx as isize || y >= ny as isize || z >= nz as isize {
                return false;
            }
            grid[z as usize * ny * nx + y as usize * nx + x as usize].is_some()
        };

        let faces: [([isize; 3], [f32; 3], [[f32; 3]; 4]); 6] = [
            ([1, 0, 0], [1.0, 0.0, 0.0], [[1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 1.0, 1.0], [1.0, 0.0, 1.0]]),
            ([-1, 0, 0], [-1.0, 0.0, 0.0], [[0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]]),
            ([0, 1, 0], [0.0, 1.0, 0.0], [[0.0, 1.0, 0.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, 0.0]]),
            ([0, -1, 0], [0.0, -1.0, 0.0], [[0.0, 0.0, 1.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0]]),
            ([0, 0, 1], [0.0, 0.0, 1.0], [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0]]),
            ([0, 0, -1], [0.0, 0.0, -1.0], [[1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]]),
        ];

        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    let Some(color) = grid[z * ny * nx + y * nx + x] else {
                        continue;
                    };
                    let px = ox + x as f32 * dx;
                    let py = oy + y as f32 * dy;
                    let pz = oz + z as f32 * dz;
                    for (dir, normal, corners) in &faces {
                        if is_filled(x as isize + dir[0], y as isize + dir[1], z as isize + dir[2]) {
                            continue;
                        }
                        let base = vertices.len() as u32;
                        for c in corners {
                            vertices.push(Vertex {
                                position: [px + c[0] * dx, py + c[1] * dy, pz + c[2] * dz],
                                normal: *normal,
                                uv: [0.0, 0.0],
                                feature_id: 0,
                                uv1: [0.0, 0.0],
                                color,
                                tangent: [1.0, 0.0, 0.0, 1.0],
                            });
                        }
                        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
                    }
                }
            }
        }

        if vertices.is_empty() {
            self.mesh = None;
            return Ok(());
        }

        let prim = Primitive {
            vertices,
            indices,
            material: Material {
                unlit: spec.unlit,
                lambert: !spec.unlit,
                metallic: 0.0,
                roughness: 0.85,
                base_color: [1.0, 1.0, 1.0, 1.0],
                ..Default::default()
            },
            transform: DMat4::IDENTITY,
        };
        let center = spec.center.map(|c| DVec3::new(c[0], c[1], c[2])).unwrap_or(DVec3::ZERO);
        let model = DMat4::from_translation(center);
        self.mesh = Some(renderer.upload(&prim, model, false)?);
        Ok(())
    }
}
