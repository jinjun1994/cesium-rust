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
    pub cesium_multi_tile: bool,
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
            cesium_multi_tile: false,
        }
    }
}

/// Minimal MT19937 generator matching Cesium's `MersenneTwister(seed).random()`.
struct Mt19937 {
    mt: [u32; 624],
    mti: usize,
}

impl Mt19937 {
    fn new(seed: u32) -> Self {
        let mut mt = [0u32; 624];
        mt[0] = seed;
        for i in 1..624 {
            let s = mt[i - 1] ^ (mt[i - 1] >> 30);
            mt[i] = 1812433253u32
                .wrapping_mul(s)
                .wrapping_add(i as u32);
        }
        Self { mt, mti: 624 }
    }

    fn next_u32(&mut self) -> u32 {
        if self.mti >= 624 {
            const UPPER_MASK: u32 = 0x8000_0000;
            const LOWER_MASK: u32 = 0x7fff_ffff;
            const MATRIX_A: u32 = 0x9908_b0df;
            for kk in 0..227 {
                let y = (self.mt[kk] & UPPER_MASK) | (self.mt[kk + 1] & LOWER_MASK);
                self.mt[kk] = self.mt[kk + 397] ^ (y >> 1) ^ if y & 1 != 0 { MATRIX_A } else { 0 };
            }
            for kk in 227..623 {
                let y = (self.mt[kk] & UPPER_MASK) | (self.mt[kk + 1] & LOWER_MASK);
                self.mt[kk] = self.mt[kk - 227] ^ (y >> 1) ^ if y & 1 != 0 { MATRIX_A } else { 0 };
            }
            let y = (self.mt[623] & UPPER_MASK) | (self.mt[0] & LOWER_MASK);
            self.mt[623] = self.mt[396] ^ (y >> 1) ^ if y & 1 != 0 { MATRIX_A } else { 0 };
            self.mti = 0;
        }
        let mut y = self.mt[self.mti];
        self.mti += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }

    fn next_f32(&mut self) -> f32 {
        (self.next_u32() as f64 * (1.0 / 4294967296.0)) as f32
    }
}

fn hsl_to_linear_rgb(h: f32, s: f32, l: f32) -> [f32; 3] {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = h.rem_euclid(1.0) * 6.0;
    let x = c * (1.0 - ((hp % 2.0) - 1.0).abs());
    let (r1, g1, b1) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - 0.5 * c;
    [
        (r1 + m).clamp(0.0, 1.0).powf(2.2),
        (g1 + m).clamp(0.0, 1.0).powf(2.2),
        (b1 + m).clamp(0.0, 1.0).powf(2.2),
    ]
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
        if spec.cesium_multi_tile && nx == 16 && ny == 16 && nz == 16 {
            for tz in 0..4usize {
                for ty in 0..4usize {
                    for tx in 0..4usize {
                        let seed = (tz * 16 + ty * 4 + tx) as u32;
                        let mut rng = Mt19937::new(seed);
                        for cz in 0..4usize {
                            for cy in 0..4usize {
                                let lerper_y = cy as f32 / 3.0;
                                for cx in 0..4usize {
                                    let h = rng.next_f32();
                                    let s = 1.0 - lerper_y * 0.2;
                                    let alpha = (rng.next_f32() + 0.5).floor();
                                    if alpha > 0.0 {
                                        let [r, g, b] = hsl_to_linear_rgb(h, s, 0.5);
                                        let gx = tx * 4 + cx;
                                        let gy = ty * 4 + cy;
                                        let gz = tz * 4 + cz;
                                        grid[gz * ny * nx + gy * nx + gx] = Some([r, g, b, 1.0]);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            let mut state = spec.seed.max(1) as u64;
            let mut next_f32 = || -> f32 {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                ((state >> 32) as u32) as f32 / (u32::MAX as f32)
            };

            for z in 0..nz {
                for y in 0..ny {
                    let lerper_y = if ny > 1 { y as f32 / (ny - 1) as f32 } else { 0.0 };
                    for x in 0..nx {
                        let h = next_f32();
                        let s = 1.0 - lerper_y * 0.2;
                        let l = 0.5;
                        if next_f32() <= spec.density {
                            let [r, g, b] = hsl_to_linear_rgb(h, s, l);
                            grid[z * ny * nx + y * nx + x] = Some([r, g, b, 1.0]);
                        }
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
