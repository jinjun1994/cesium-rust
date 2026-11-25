//! Conservative collection framing from the actual resident geometry, including outline-only shapes.
use crate::{camera_control::LookOffset, RenderError, Scene};
use glam::DVec3;
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub center: DVec3,
    pub radius: f64,
}
pub fn bounds(points: &[DVec3]) -> Option<Bounds> {
    if points.is_empty() {
        return None;
    }
    let bs = cesium_math::BoundingSphere::from_points(points).ok()?;
    Some(Bounds {
        center: bs.center,
        radius: bs.radius,
    })
}
impl Scene {
    /// Empty ids selects all visible, currently available entities. Unknown explicit IDs fail atomically.
    pub fn zoom_to_entities(
        &mut self,
        ids: &[String],
        width: u32,
        height: u32,
    ) -> Result<(), RenderError> {
        if width == 0 || height == 0 || width > 16384 || height > 16384 || ids.len() > 256 {
            return Err(RenderError("entity framing viewport/id limit".into()));
        }
        if ids.iter().any(|id| !self.entities.contains_key(id)) {
            return Err(RenderError("entity framing unknown id".into()));
        }
        let mut spheres = Vec::new();
        let mut keys: Vec<&String> = self.entities.keys().collect();
        keys.sort();
        for id in keys {
            let e = &self.entities[id];
            if !self.entity_group_visible(id) {
                continue;
            }
            if !ids.is_empty() && !ids.contains(id) {
                continue;
            }
            let Some(model) = e.spec.model(self.clock.current_time) else {
                continue;
            };
            let prims = e.spec.primitives().map_err(RenderError)?;
            let mut entity_points = Vec::new();
            if e.spec.shape.screen() {
                entity_points.push(model.transform_point3(DVec3::ZERO));
            } else {
                for p in &prims {
                    let xform = model * p.transform;
                    for v in &p.vertices {
                        entity_points.push(
                            xform.transform_point3(DVec3::from_array(v.position.map(f64::from))),
                        );
                    }
                }
            }
            if let Ok(mut bs) = cesium_math::BoundingSphere::from_points(&entity_points) {
                match e.spec.shape {
                    crate::entities::Shape::Model { scale, .. } if e.model_radius > 0.0 => {
                        bs.radius = bs.radius.max(e.model_radius * scale.max(1e-6));
                    }
                    crate::entities::Shape::Cylinder {
                        length,
                        top_radius,
                        bottom_radius,
                        ..
                    } => {
                        let max_r = top_radius.max(bottom_radius);
                        bs.center = model.transform_point3(DVec3::ZERO);
                        bs.radius = (max_r * max_r + (length * 0.5) * (length * 0.5)).sqrt();
                    }
                    crate::entities::Shape::Plane { dimensions, .. } => {
                        bs.radius =
                            bs.radius.max(dimensions[0].max(dimensions[1]) * std::f64::consts::SQRT_2);
                    }
                    crate::entities::Shape::Ellipse {
                        semi_major,
                        height,
                        extruded_height,
                        ..
                    } => {
                        let h0 = height.unwrap_or(0.0);
                        let dh = extruded_height.map_or(0.0, |eh| (eh - h0).abs() * 0.5);
                        bs.radius = bs.radius.max(semi_major + dh);
                    }
                    crate::entities::Shape::Point { .. } => {
                        bs.radius = bs.radius.max(50.0);
                    }
                    _ => {}
                }
                spheres.push(bs);
            }
        }
        let b = if spheres.is_empty() {
            return Err(RenderError("no visible entity bounds".into()));
        } else {
            cesium_math::BoundingSphere::from_bounding_spheres(&spheres)
                .map(|bs| Bounds {
                    center: bs.center,
                    radius: bs.radius,
                })
                .map_err(|_| RenderError("no visible entity bounds".into()))?
        };
        let vertical = cesium_math::Camera::cesium_fovy(width, height) * 0.5;
        let horizontal = (vertical.tan() * width as f64 / height as f64).atan();
        let (center, target) = if b.center.length() < 100.0 {
            let c = cesium_math::Cartographic::degrees(0., 0., 0.).unwrap();
            let t = c.to_ecef();
            (c, t)
        } else {
            let c = cesium_math::Cartographic::from_ecef(b.center)
                .map_err(|e| RenderError(e.to_string()))?;
            (c, b.center)
        };
        // ECEF linear interpolation may put a sampled point below the ellipsoid.
        // Keep the eye above ground without changing the object's position/occlusion.
        let clearance_range = if center.height < -0.01 {
            (100. - center.height) * std::f64::consts::SQRT_2
        } else {
            (0.5 - center.height).max(0.0) * std::f64::consts::SQRT_2
        };
        let radius = if b.radius <= 0.01 { 1.5 } else { b.radius };
        let range = (radius / vertical.min(horizontal).tan())
            .max(clearance_range)
            .min(29_000_000.);
        let orbit = LookOffset {
            heading: 0.,
            pitch: -std::f64::consts::FRAC_PI_4,
            range,
        }
        .orbit(target)?;
        self.release_camera();
        self.orbit = orbit;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_enclose_corners_and_empty_fails() {
        assert!(bounds(&[]).is_none());
        let p = [DVec3::new(-4., -3., -2.), DVec3::new(4., 3., 2.)];
        let b = bounds(&p).unwrap();
        assert_eq!(b.center, DVec3::ZERO);
        for v in p {
            assert!(v.distance(b.center) <= b.radius);
        }
        assert!(bounds(&[DVec3::splat(f64::NAN)]).is_none());
    }
}
