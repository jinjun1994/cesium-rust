//! GPU particle system batching and simulation for `cesium-viewer`.

use std::sync::Arc;

use cesium_formats::{Material, Primitive, Texture, TextureImage, TextureSampler, Vertex};
use cesium_math::{Cartesian2, Cartesian3, Cartographic, Color, Ellipsoid, FixedFrameTransforms, Matrix4};
use cesium_renderer::{
    BoxEmitter, CircleEmitter, ConeEmitter, GpuMesh, Particle, ParticleBurst, ParticleEmitter,
    ParticleForceCallback, ParticleSystem, ParticleSystemOptions, RenderError, Renderer,
    SphereEmitter,
};
use glam::{DMat4, DVec3};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ParticleBurstSpec {
    pub time: f64,
    pub minimum: f64,
    pub maximum: f64,
}

impl Default for ParticleBurstSpec {
    fn default() -> Self {
        Self {
            time: 0.0,
            minimum: 10.0,
            maximum: 50.0,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ParticleSystemSpec {
    pub position_degrees: Option<[f64; 3]>,
    pub position_cartesian: Option<[f64; 3]>,
    pub offset: Option<[f64; 3]>,
    pub emitter: Option<String>,
    pub emitter_radius: Option<f64>,
    pub emitter_angle: Option<f64>,
    pub emitter_dimensions: Option<[f64; 3]>,
    pub start_color: Option<[f32; 4]>,
    pub end_color: Option<[f32; 4]>,
    pub start_scale: Option<f64>,
    pub end_scale: Option<f64>,
    pub particle_size: Option<[f64; 2]>,
    pub size_in_meters: Option<bool>,
    pub emission_rate: Option<f64>,
    pub minimum_speed: Option<f64>,
    pub maximum_speed: Option<f64>,
    pub minimum_particle_life: Option<f64>,
    pub maximum_particle_life: Option<f64>,
    pub lifetime: Option<f64>,
    pub bursts: Vec<ParticleBurstSpec>,
    pub warmup_seconds: Option<f64>,
    pub gravity: Option<f64>,
}

impl Default for ParticleSystemSpec {
    fn default() -> Self {
        Self {
            position_degrees: None,
            position_cartesian: None,
            offset: None,
            emitter: None,
            emitter_radius: None,
            emitter_angle: None,
            emitter_dimensions: None,
            start_color: None,
            end_color: None,
            start_scale: None,
            end_scale: None,
            particle_size: None,
            size_in_meters: None,
            emission_rate: None,
            minimum_speed: None,
            maximum_speed: None,
            minimum_particle_life: None,
            maximum_particle_life: None,
            lifetime: None,
            bursts: Vec::new(),
            warmup_seconds: None,
            gravity: None,
        }
    }
}

pub struct ParticleManager {
    systems: Vec<ParticleSystem>,
    mesh: Option<GpuMesh>,
    soft_texture: Texture,
}

impl ParticleManager {
    pub fn new() -> Self {
        Self {
            systems: Vec::new(),
            mesh: None,
            soft_texture: Texture {
                image: Arc::new(build_soft_particle_image(64)),
                sampler: TextureSampler {
                    wrap_s: 33071,
                    wrap_t: 33071,
                    mag: 9729,
                    min: 9729,
                },
                tex_coord: 0,
            },
        }
    }

    pub fn clear(&mut self) {
        self.systems.clear();
        self.mesh = None;
    }

    pub fn is_empty(&self) -> bool {
        self.systems.is_empty()
    }

    pub fn mesh(&self) -> Option<&GpuMesh> {
        self.mesh.as_ref()
    }

    pub fn load_specs(
        &mut self,
        specs: Vec<ParticleSystemSpec>,
        renderer: &mut Renderer,
        camera_eye: DVec3,
        camera_right: DVec3,
        camera_up: DVec3,
        fovy: f64,
        viewport_h: f64,
    ) -> Result<(), RenderError> {
        self.clear();
        for spec in specs {
            let origin = resolve_origin(&spec);
            let model_matrix = FixedFrameTransforms::east_north_up_to_fixed_frame(origin.into(), None)
                .unwrap_or_else(|_| Matrix4::from(DMat4::from_translation(origin)));
            let emitter_model_matrix = if let Some(off) = spec.offset {
                Matrix4::from(DMat4::from_translation(DVec3::new(off[0], off[1], off[2])))
            } else {
                Matrix4::IDENTITY
            };

            let emitter: Box<dyn ParticleEmitter> = match spec.emitter.as_deref() {
                Some("sphere") => Box::new(
                    SphereEmitter::new(Some(spec.emitter_radius.unwrap_or(1.0))).unwrap_or_default(),
                ),
                Some("cone") => Box::new(ConeEmitter::new(Some(spec.emitter_angle.unwrap_or(0.5)))),
                Some("box") => {
                    let d = spec.emitter_dimensions.unwrap_or([10.0, 10.0, 10.0]);
                    Box::new(
                        BoxEmitter::new(Some(Cartesian3::new(d[0], d[1], d[2]))).unwrap_or_default(),
                    )
                }
                _ => Box::new(
                    CircleEmitter::new(Some(spec.emitter_radius.unwrap_or(1.0))).unwrap_or_default(),
                ),
            };

            let start_c = spec.start_color.unwrap_or([1.0, 1.0, 1.0, 0.85]);
            let end_c = spec.end_color.unwrap_or([1.0, 1.0, 1.0, 0.0]);
            let size = spec.particle_size.unwrap_or([25.0, 25.0]);
            let bursts: Option<Vec<ParticleBurst>> = if spec.bursts.is_empty() {
                None
            } else {
                Some(
                    spec.bursts
                        .iter()
                        .map(|b| ParticleBurst::new(Some(b.time), Some(b.minimum), Some(b.maximum)))
                        .collect(),
                )
            };

            let update_callback: Option<ParticleForceCallback> = spec.gravity.and_then(|g| {
                if g.abs() < 1e-6 {
                    None
                } else {
                    Some(Arc::new(move |particle: &mut Particle, dt: f64| {
                        let len = (particle.position.x * particle.position.x
                            + particle.position.y * particle.position.y
                            + particle.position.z * particle.position.z)
                            .sqrt();
                        if len > 1.0 {
                            let inv = g * dt / len;
                            particle.velocity.x += particle.position.x * inv;
                            particle.velocity.y += particle.position.y * inv;
                            particle.velocity.z += particle.position.z * inv;
                        }
                    }) as ParticleForceCallback)
                }
            });

            let mut sys = ParticleSystem::new(ParticleSystemOptions {
                show: Some(true),
                emitter: Some(emitter),
                model_matrix: Some(model_matrix),
                emitter_model_matrix: Some(emitter_model_matrix),
                emission_rate: Some(spec.emission_rate.unwrap_or(5.0)),
                bursts,
                loop_system: Some(true),
                start_scale: Some(spec.start_scale.unwrap_or(1.0)),
                end_scale: Some(spec.end_scale.unwrap_or(1.0)),
                start_color: Some(Color::new(start_c[0], start_c[1], start_c[2], start_c[3])),
                end_color: Some(Color::new(end_c[0], end_c[1], end_c[2], end_c[3])),
                image_size: Some(Cartesian2::new(size[0], size[1])),
                size_in_meters: Some(spec.size_in_meters.unwrap_or(false)),
                minimum_speed: Some(spec.minimum_speed.unwrap_or(1.0)),
                maximum_speed: Some(spec.maximum_speed.unwrap_or(4.0)),
                minimum_particle_life: Some(spec.minimum_particle_life.unwrap_or(1.2)),
                maximum_particle_life: Some(spec.maximum_particle_life.unwrap_or(1.2)),
                lifetime: Some(spec.lifetime.unwrap_or(f64::MAX)),
                update_callback,
                ..Default::default()
            });

            let warmup = spec.warmup_seconds.unwrap_or(2.0).clamp(0.0, 20.0);
            let step = 0.05;
            let mut t = 0.0;
            while t < warmup {
                sys.update(step);
                t += step;
            }
            self.systems.push(sys);
        }
        self.rebuild_mesh(renderer, camera_eye, camera_right, camera_up, fovy, viewport_h)
    }

    pub fn step_and_rebuild(
        &mut self,
        dt: f64,
        renderer: &mut Renderer,
        camera_eye: DVec3,
        camera_right: DVec3,
        camera_up: DVec3,
        fovy: f64,
        viewport_h: f64,
    ) -> Result<(), RenderError> {
        if self.systems.is_empty() {
            return Ok(());
        }
        if dt > 0.0 {
            let clamped = dt.min(0.1);
            for sys in &mut self.systems {
                sys.update(clamped);
            }
        }
        self.rebuild_mesh(renderer, camera_eye, camera_right, camera_up, fovy, viewport_h)
    }

    fn rebuild_mesh(
        &mut self,
        renderer: &mut Renderer,
        camera_eye: DVec3,
        camera_right: DVec3,
        camera_up: DVec3,
        fovy: f64,
        viewport_h: f64,
    ) -> Result<(), RenderError> {
        let total: usize = self.systems.iter().map(|s| s.particles().len()).sum();
        if total == 0 {
            self.mesh = None;
            return Ok(());
        }
        let anchor = self
            .systems
            .iter()
            .find_map(|s| s.particles().first())
            .map(|p| DVec3::new(p.position.x, p.position.y, p.position.z))
            .unwrap_or(DVec3::ZERO);

        let mut vertices = Vec::with_capacity(total * 4);
        let mut indices = Vec::with_capacity(total * 6);
        let normal_v = -(camera_right.cross(camera_up)).normalize_or_zero();
        let normal = [normal_v.x as f32, normal_v.y as f32, normal_v.z as f32];
        let tan_half_fovy = (fovy * 0.5).tan().max(1e-4);
        let vh = viewport_h.max(1.0);

        for sys in &self.systems {
            let size_in_meters = sys.size_in_meters;
            for p in sys.particles() {
                let pos = DVec3::new(p.position.x, p.position.y, p.position.z);
                let age = p.normalized_age().clamp(0.0, 1.0);
                let scale = p.start_scale + (p.end_scale - p.start_scale) * age;
                let (half_w, half_h) = if size_in_meters {
                    (p.image_size.x * scale * 0.5, p.image_size.y * scale * 0.5)
                } else {
                    let dist = (pos - camera_eye).length().max(1.0);
                    let m_per_px = (2.0 * dist * tan_half_fovy) / vh;
                    (
                        p.image_size.x * scale * 0.5 * m_per_px,
                        p.image_size.y * scale * 0.5 * m_per_px,
                    )
                };

                let r = p.start_color.red + (p.end_color.red - p.start_color.red) * age as f32;
                let g = p.start_color.green + (p.end_color.green - p.start_color.green) * age as f32;
                let b = p.start_color.blue + (p.end_color.blue - p.start_color.blue) * age as f32;
                let a = p.start_color.alpha + (p.end_color.alpha - p.start_color.alpha) * age as f32;
                let color = [
                    r.clamp(0.0, 1.0).powf(2.2),
                    g.clamp(0.0, 1.0).powf(2.2),
                    b.clamp(0.0, 1.0).powf(2.2),
                    a.clamp(0.0, 1.0),
                ];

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
                        uv1: [0.0, 0.0],
                        color,
                        tangent: [1.0, 0.0, 0.0, 1.0],
                    });
                }
                indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }

        let prim = Primitive {
            vertices,
            indices,
            transform: DMat4::from_translation(anchor),
            material: Material {
                alpha_blend: true,
                double_sided: true,
                unlit: true,
                textures: [Some(self.soft_texture.clone()), None, None, None, None],
                ..Default::default()
            },
        };
        let mut mesh = renderer.upload(&prim, prim.transform, false)?;
        mesh.z_index = 100;
        self.mesh = Some(mesh);
        Ok(())
    }
}

fn resolve_origin(spec: &ParticleSystemSpec) -> DVec3 {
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

fn build_soft_particle_image(size: u32) -> TextureImage {
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    let half = (size as f32 - 1.0) * 0.5;
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 - half) / half;
            let dy = (y as f32 - half) / half;
            let dist = (dx * dx + dy * dy).sqrt().min(1.0);
            let t = (1.0 - dist).clamp(0.0, 1.0);
            let smooth = t * t * (3.0 - 2.0 * t);
            let alpha = (smooth.powf(0.75) * 255.0).round() as u8;
            rgba.extend_from_slice(&[255, 255, 255, alpha]);
        }
    }
    TextureImage {
        width: size,
        height: size,
        rgba,
     compressed: None }
}
