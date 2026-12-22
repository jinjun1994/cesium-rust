//! Bounded geographical and screen entities and a deliberately strict CZML subset.
use cesium_formats::{Material, Primitive, Vertex};
use cesium_math::Cartographic;
use glam::{DMat4, DQuat, DVec3};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CornerType {
    #[default]
    Rounded,
    Mitered,
    Beveled,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HeightReference {
    #[default]
    None,
    ClampToGround,
    RelativeToGround,
}

impl<'de> Deserialize<'de> for HeightReference {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct HeightReferenceVisitor;
        impl<'de> serde::de::Visitor<'de> for HeightReferenceVisitor {
            type Value = HeightReference;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a HeightReference integer (0, 1, 2) or string")
            }
            fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match v {
                    0 => Ok(HeightReference::None),
                    1 => Ok(HeightReference::ClampToGround),
                    2 => Ok(HeightReference::RelativeToGround),
                    _ => Err(E::custom(format!("invalid heightReference int {v}"))),
                }
            }
            fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                self.visit_i64(v as i64)
            }
            fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                self.visit_i64(v as i64)
            }
            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match v.to_ascii_uppercase().replace('-', "_").as_str() {
                    "NONE" => Ok(HeightReference::None),
                    "CLAMP_TO_GROUND" | "CLAMPTOGROUND" => Ok(HeightReference::ClampToGround),
                    "RELATIVE_TO_GROUND" | "RELATIVETOGROUND" => {
                        Ok(HeightReference::RelativeToGround)
                    }
                    _ => Err(E::custom(format!("invalid heightReference string {v}"))),
                }
            }
        }
        deserializer.deserialize_any(HeightReferenceVisitor)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Shape {
    Corridor {
        #[serde(rename = "positionsDegrees", alias = "positions")]
        positions: Vec<[f64; 3]>,
        width: f64,
        #[serde(default)]
        height: f64,
        #[serde(default, rename = "extrudedHeight")]
        extruded_height: Option<f64>,
        #[serde(default, rename = "cornerType")]
        corner_type: CornerType,
    },
    Point {
        #[serde(default = "point_size", rename = "pixelSize")]
        pixel_size: f64,
        #[serde(default, rename = "outlineWidth")]
        outline_width: f64,
        #[serde(default = "outline_color", rename = "outlineColor")]
        outline_color: [f32; 4],
    },
    Billboard {
        image: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<f64>,
        #[serde(default = "unit_scale")]
        scale: f64,
        #[serde(default, rename = "pixelOffset")]
        pixel_offset: [f64; 2],
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "sizeInMeters"
        )]
        size_in_meters: Option<bool>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "imageSubRegion"
        )]
        image_sub_region: Option<[f64; 4]>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "heightReference"
        )]
        height_reference: Option<HeightReference>,
    },
    Label {
        #[serde(default)]
        appearance: crate::label_appearance::Appearance,
        text: String,
        #[serde(default = "label_size", rename = "fontSize")]
        font_size: f32,
        #[serde(default = "unit_scale")]
        scale: f64,
        #[serde(default, rename = "pixelOffset")]
        pixel_offset: [f64; 2],
        #[serde(default, skip_serializing_if = "Option::is_none")]
        font: Option<String>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "showBackground"
        )]
        show_background: Option<bool>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "backgroundColor"
        )]
        background_color: Option<[f32; 4]>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "outlineColor"
        )]
        outline_color: Option<[f32; 4]>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "outlineWidth"
        )]
        outline_width: Option<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        style: Option<crate::label_appearance::LabelStyle>,
        #[serde(default, skip_serializing_if = "Option::is_none", rename = "fillColor")]
        fill_color: Option<[f32; 4]>,
    },
    Box {
        dimensions: [f64; 3],
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "heightReference"
        )]
        height_reference: Option<HeightReference>,
    },
    Frustum {
        fov: f64,
        #[serde(rename = "aspectRatio")]
        aspect_ratio: f64,
        near: f64,
        far: f64,
    },
    Ellipsoid {
        radii: [f64; 3],
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "innerRadii"
        )]
        inner_radii: Option<[f64; 3]>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "minimumClock"
        )]
        minimum_clock: Option<f64>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "maximumClock"
        )]
        maximum_clock: Option<f64>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "minimumCone"
        )]
        minimum_cone: Option<f64>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "maximumCone"
        )]
        maximum_cone: Option<f64>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "stackPartitions"
        )]
        stacks: Option<u32>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "slicePartitions"
        )]
        slices: Option<u32>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "heightReference"
        )]
        height_reference: Option<HeightReference>,
    },
    Cylinder {
        length: f64,
        #[serde(rename = "topRadius")]
        top_radius: f64,
        #[serde(rename = "bottomRadius")]
        bottom_radius: f64,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "heightReference"
        )]
        height_reference: Option<HeightReference>,
    },
    Plane {
        dimensions: [f64; 2],
        #[serde(default = "plane_normal")]
        normal: [f64; 3],
        #[serde(default)]
        distance: f64,
    },
    LineSet {
        paths: Vec<Vec<[f64; 3]>>,
        #[serde(default)]
        colors: Vec<Vec<[f32; 4]>>,
        #[serde(default)]
        geodesic: bool,
        #[serde(default, rename = "colorsPerVertex")]
        colors_per_vertex: bool,
    },
    WidePolyline {
        data: crate::wide_polyline::Polyline,
    },
    Polyline {
        #[serde(rename = "positionsDegrees")]
        positions: Vec<[f64; 3]>,
        #[serde(rename = "widthMetres")]
        width: f64,
    },
    PolygonSurface {
        data: crate::polygon_surface::PolygonSurface,
    },
    Polygon {
        #[serde(rename = "positionsDegrees", alias = "positions")]
        positions: Vec<[f64; 3]>,
        #[serde(default, alias = "holesDegrees")]
        holes: Vec<Vec<[f64; 3]>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<f64>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "heightReference"
        )]
        height_reference: Option<HeightReference>,
        #[serde(default, rename = "extrudedHeight")]
        extruded_height: Option<f64>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "extrudedHeightReference"
        )]
        extruded_height_reference: Option<HeightReference>,
    },
    Rectangle {
        #[serde(rename = "coordinatesDegrees", alias = "coordinates")]
        coordinates: [f64; 4],
        #[serde(default)]
        height: f64,
        #[serde(default, rename = "extrudedHeight")]
        extruded_height: Option<f64>,
        #[serde(default)]
        rotation: f64,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "stRotation"
        )]
        st_rotation: Option<f64>,
    },
    Ellipse {
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "numberOfVerticalLines"
        )]
        vertical_lines: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<f64>,
        #[serde(rename = "semiMajorAxis")]
        semi_major: f64,
        #[serde(rename = "semiMinorAxis")]
        semi_minor: f64,
        #[serde(default)]
        rotation: f64,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "stRotation"
        )]
        st_rotation: Option<f64>,
        #[serde(default, rename = "extrudedHeight")]
        extruded_height: Option<f64>,
    },
    Wall {
        #[serde(rename = "positionsDegrees")]
        positions: Vec<[f64; 3]>,
        #[serde(default, rename = "minimumHeights")]
        minimum_heights: Vec<f64>,
        #[serde(default, rename = "maximumHeights")]
        maximum_heights: Vec<f64>,
    },
    PolylineVolume {
        #[serde(rename = "positionsDegrees", alias = "positions")]
        positions: Vec<[f64; 3]>,
        #[serde(rename = "shapePositions", alias = "shape")]
        shape_positions: Vec<[f64; 2]>,
        #[serde(default, rename = "cornerType")]
        corner_type: CornerType,
    },
    Model {
        uri: String,
        #[serde(default = "unit_scale")]
        scale: f64,
        #[serde(default, rename = "minimumPixelSize")]
        minimum_pixel_size: f64,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "maximumScale"
        )]
        maximum_scale: Option<f64>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "runAnimations"
        )]
        run_animations: Option<bool>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "nodeTransformations"
        )]
        node_transformations: Option<serde_json::Value>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "articulations"
        )]
        articulations: Option<serde_json::Value>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "colorBlendMode"
        )]
        color_blend_mode: Option<String>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "colorBlendAmount"
        )]
        color_blend_amount: Option<f64>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "silhouetteColor"
        )]
        silhouette_color: Option<[f32; 4]>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "silhouetteSize"
        )]
        silhouette_size: Option<f64>,
    },
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Sample {
    pub time: f64,
    pub cartesian: [f64; 3],
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SurfaceAppearance {
    pub flat: bool,
    pub closed: bool,
    pub translucent: bool,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Entity {
    pub id: String,
    #[serde(default = "shown")]
    pub show: bool,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub position_degrees: Option<[f64; 3]>,
    #[serde(default, rename = "zIndex", skip_serializing_if = "is_zero_i32")]
    pub z_index: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_matrix: Option<[f64; 16]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation: Option<[f64; 4]>,
    #[serde(default, rename = "headingPitchRoll", skip_serializing_if = "Option::is_none")]
    pub heading_pitch_roll: Option<[f64; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface_appearance: Option<SurfaceAppearance>,
    #[serde(default)]
    pub samples: Vec<Sample>,
    pub shape: Shape,
    #[serde(default)]
    pub screen: crate::screen_options::ScreenOptions,
    #[serde(default = "shown")]
    pub fill: bool,
    #[serde(default)]
    pub classification: bool,
    #[serde(default)]
    pub outline: bool,
    #[serde(default = "outline_color", rename = "outlineColor")]
    pub outline_color: [f32; 4],
    #[serde(default = "outline_width", rename = "outlineWidth")]
    pub outline_width: f64,
    #[serde(default = "color")]
    pub color: [f32; 4],
    #[serde(default)]
    pub material: Option<crate::entity_material::SurfaceMaterial>,
    #[serde(default)]
    pub availability: Option<[f64; 2]>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "distanceDisplayCondition"
    )]
    pub distance_display_condition: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "viewFrom")]
    pub view_from: Option<[f64; 3]>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "trackingReferenceFrame"
    )]
    pub tracking_reference_frame: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "heightReference"
    )]
    pub height_reference: Option<HeightReference>,
    #[serde(default)]
    pub properties: Value,
}
fn evaluate_articulations(
    articulations: Option<&serde_json::Value>,
    time_sec: f64,
) -> Option<std::collections::HashMap<String, f64>> {
    let obj = articulations?.as_object()?;
    let mut out = std::collections::HashMap::new();
    for (name, val) in obj {
        if let Some(num) = val.as_f64().filter(|x| x.is_finite()) {
            out.insert(name.clone(), num);
            continue;
        }
        let Some(map) = val.as_object() else {
            continue;
        };
        let Some(nums) = map.get("number").and_then(|v| v.as_array()) else {
            continue;
        };
        let epoch = map
            .get("epoch")
            .and_then(|v| v.as_str())
            .and_then(|s| utc(s).ok())
            .unwrap_or(0.0);
        let mut samples: Vec<(f64, f64)> = Vec::with_capacity(nums.len() / 2);
        for pair in nums.chunks_exact(2) {
            if let (Some(t), Some(v)) = (pair[0].as_f64(), pair[1].as_f64()) {
                if t.is_finite() && v.is_finite() {
                    samples.push((epoch + t, v));
                }
            }
        }
        if samples.is_empty() {
            continue;
        }
        let value = if samples.len() == 1 || time_sec <= samples[0].0 {
            samples[0].1
        } else if time_sec >= samples[samples.len() - 1].0 {
            samples[samples.len() - 1].1
        } else {
            let mut v = samples[samples.len() - 1].1;
            for w in samples.windows(2) {
                let (t0, v0) = w[0];
                let (t1, v1) = w[1];
                if time_sec >= t0 && time_sec <= t1 {
                    let dt = t1 - t0;
                    let alpha = if dt > 0.0 { (time_sec - t0) / dt } else { 0.0 };
                    v = v0 + (v1 - v0) * alpha;
                    break;
                }
            }
            v
        };
        out.insert(name.clone(), value);
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

impl Entity {
    /// Returns the centroid `(lon_rad, lat_rad)` if this polygon uses a terrain height reference.
    pub fn polygon_ground_point(&self) -> Option<(f64, f64)> {
        if let Shape::Polygon {
            positions,
            height_reference,
            extruded_height_reference,
            ..
        } = &self.shape
        {
            let uses_ground = |r: Option<HeightReference>| {
                matches!(
                    r,
                    Some(HeightReference::ClampToGround | HeightReference::RelativeToGround)
                )
            };
            if (uses_ground(*height_reference) || uses_ground(*extruded_height_reference))
                && !positions.is_empty()
            {
                let n = positions.len() as f64;
                let lon = positions.iter().map(|p| p[0]).sum::<f64>() / n;
                let lat = positions.iter().map(|p| p[1]).sum::<f64>() / n;
                return Some((lon.to_radians(), lat.to_radians()));
            }
        }
        if let Shape::WidePolyline { data } = &self.shape {
            if data.clamp_to_ground && !data.positions.is_empty() {
                let n = data.positions.len() as f64;
                let lon = data.positions.iter().map(|p| p[0]).sum::<f64>() / n;
                let lat = data.positions.iter().map(|p| p[1]).sum::<f64>() / n;
                return Some((lon.to_radians(), lat.to_radians()));
            }
        }
        None
    }

    /// Returns true if this is an unextruded `CLAMP_TO_GROUND` polygon or clamped wide polyline that should drape onto terrain.
    pub fn is_ground_draped_polygon(&self) -> bool {
        matches!(
            &self.shape,
            Shape::Polygon {
                height: None,
                extruded_height: None,
                height_reference: Some(HeightReference::ClampToGround),
                ..
            }
        ) || matches!(&self.shape, Shape::WidePolyline { data } if data.clamp_to_ground)
    }

    /// Returns `(min_ground, max_ground)` across centroid and vertices for ground-referenced polygons.
    pub fn polygon_ground_range(&self, sample: impl Fn(f64, f64) -> Option<f64>) -> Option<(f64, f64)> {
        let Shape::Polygon {
            positions,
            height_reference,
            extruded_height_reference,
            ..
        } = &self.shape
        else {
            return None;
        };
        let uses_ground = |r: Option<HeightReference>| {
            matches!(
                r,
                Some(HeightReference::ClampToGround | HeightReference::RelativeToGround)
            )
        };
        if !(uses_ground(*height_reference) || uses_ground(*extruded_height_reference))
            || positions.is_empty()
        {
            return None;
        }
        let n = positions.len() as f64;
        let cx = (positions.iter().map(|p| p[0]).sum::<f64>() / n).to_radians();
        let cy = (positions.iter().map(|p| p[1]).sum::<f64>() / n).to_radians();
        let mut min_h = f64::INFINITY;
        let mut max_h = f64::NEG_INFINITY;
        for (lon, lat) in std::iter::once((cx, cy)).chain(
            positions
                .iter()
                .map(|p| (p[0].to_radians(), p[1].to_radians())),
        ) {
            if let Some(h) = sample(lon, lat) {
                min_h = min_h.min(h);
                max_h = max_h.max(h);
            }
        }
        if min_h.is_finite() && max_h.is_finite() {
            Some((min_h, max_h))
        } else {
            None
        }
    }

    /// Returns a copy with polygon `height` and `extruded_height` resolved against `ground`.
    pub fn with_ground_height(&self, ground: f64) -> Self {
        self.with_ground_heights(ground, ground)
    }

    /// Returns a copy with polygon `height` resolved against `max_ground` and `extruded_height` against `min_ground`.
    pub fn with_ground_heights(&self, min_ground: f64, max_ground: f64) -> Self {
        let mut out = self.clone();
        if let Shape::Polygon {
            height,
            height_reference,
            extruded_height,
            extruded_height_reference,
            ..
        } = &mut out.shape
        {
            match height_reference {
                Some(HeightReference::ClampToGround) => *height = Some(max_ground),
                Some(HeightReference::RelativeToGround) => {
                    *height = Some(max_ground + height.unwrap_or(0.0));
                }
                Some(HeightReference::None) | None => {}
            }
            match extruded_height_reference {
                Some(HeightReference::ClampToGround) => *extruded_height = Some(min_ground),
                Some(HeightReference::RelativeToGround) => {
                    *extruded_height = Some(min_ground + extruded_height.unwrap_or(0.0));
                }
                Some(HeightReference::None) | None => {}
            }
        }
        out
    }
}
fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}
fn plane_normal() -> [f64; 3] {
    [0., 0., 1.]
}
fn label_size() -> f32 {
    30.
}
fn point_size() -> f64 {
    1.
}
fn unit_scale() -> f64 {
    1.
}
fn outline_color() -> [f32; 4] {
    [0., 0., 0., 1.]
}
fn outline_width() -> f64 {
    1.
}
fn shown() -> bool {
    true
}
fn color() -> [f32; 4] {
    [1., 0.65, 0.1, 1.]
}
fn sample_cartesian_at(samples: &[Sample], time: f64, clamp: bool) -> Option<DVec3> {
    if samples.is_empty() {
        return None;
    }
    if time < samples[0].time {
        return clamp.then(|| DVec3::from_array(samples[0].cartesian));
    }
    let last = samples.last()?;
    if time > last.time {
        return clamp.then(|| DVec3::from_array(last.cartesian));
    }
    let i = samples.partition_point(|s| s.time < time);
    if i == 0 {
        return Some(DVec3::from_array(samples[0].cartesian));
    }
    if i == samples.len() {
        return Some(DVec3::from_array(samples[i - 1].cartesian));
    }
    let a = &samples[i - 1];
    let b = &samples[i];
    Some(
        DVec3::from_array(a.cartesian)
            .lerp(DVec3::from_array(b.cartesian), (time - a.time) / (b.time - a.time)),
    )
}

impl Entity {
    pub(crate) fn apply_surface_appearance(&self, p: &mut Primitive) {
        if let Some(a) = self.surface_appearance {
            p.material.unlit = a.flat;
            p.material.lambert = !a.flat;
            p.material.double_sided = !a.closed;
            p.material.face_forward = !a.closed;
            p.material.alpha_blend = a.translucent;
            p.material.two_pass = a.closed && a.translucent;
        }
    }
    pub fn position(&self, time: f64) -> Option<DVec3> {
        if !self.show || !time.is_finite() {
            return None;
        }
        if self.availability.is_some_and(|[a, b]| time < a || time > b) {
            return None;
        }
        if let Some(matrix) = self.model_matrix {
            return Some(DMat4::from_cols_array(&matrix).w_axis.truncate());
        }
        if !self.samples.is_empty() {
            return sample_cartesian_at(&self.samples, time, false);
        }
        if self.shape.standalone() {
            return crate::geographic::anchor(&self.shape).ok();
        }
        if let Some(m) = self.model_matrix {
            return Some(DVec3::new(m[12], m[13], m[14]));
        }
        let p = self.position_degrees?;
        Some(Cartographic::degrees(p[0], p[1], p[2]).ok()?.to_ecef())
    }
    pub fn model(&self, time: f64) -> Option<DMat4> {
        let p = self.position(time)?;
        if let Some(matrix) = self.model_matrix {
            return Some(DMat4::from_cols_array(&matrix));
        }
        if self.shape.geographic() {
            return Some(DMat4::from_translation(p));
        }
        if let Some(q_arr) = self.orientation {
            let q = DQuat::from_array(q_arr);
            if q.is_finite() && (q.length_squared() - 1.0).abs() <= 1e-3 {
                let mut m = DMat4::from_quat(q);
                m.w_axis = p.extend(1.);
                return Some(m);
            }
        }
        let mut m = if let Ok(c) = Cartographic::from_ecef(p) {
            c.enu_to_ecef()
        } else if let Some(d) = self.position_degrees {
            Cartographic::degrees(d[0], d[1], 0.0)
                .map(|c| c.enu_to_ecef())
                .unwrap_or(DMat4::IDENTITY)
        } else {
            DMat4::IDENTITY
        };
        if let Some([h, pitch, r]) = self.heading_pitch_roll {
            if h.is_finite() && pitch.is_finite() && r.is_finite() {
                let q = DQuat::from_rotation_z(-h)
                    * DQuat::from_rotation_y(-pitch)
                    * DQuat::from_rotation_x(r);
                m = m * DMat4::from_quat(q);
            }
        }
        m.w_axis = p.extend(1.);
        Some(m)
    }
    pub fn metadata(&self) -> Value {
        json!({"id":self.id,"name":self.name,"properties":self.properties})
    }
    fn validate(&self) -> Result<(), String> {
        self.screen.validate()?;
        if self.surface_appearance.is_some()
            && (!self.fill || self.shape.screen() || self.material.is_some())
        {
            return Err("surfaceAppearance requires filled non-screen solid geometry".into());
        }
        if !self.shape.screen() && self.screen != Default::default() {
            return Err("screen properties require screen graphics".into());
        }
        if self.shape.screen() {
            crate::screen::validate(self)?;
        }
        if self.id.is_empty() || self.id.len() > 256 || self.name.len() > 1024 {
            return Err("entity id/name limit".into());
        }
        if self.z_index.abs() > 1000 {
            return Err("zIndex must be between -1000 and 1000".into());
        }
        if self
            .color
            .iter()
            .any(|v| !v.is_finite() || !(0.0..=1.).contains(v))
        {
            return Err("entity color must be finite RGBA in 0..1".into());
        }
        if self
            .outline_color
            .iter()
            .any(|v| !v.is_finite() || !(0.0..=1.).contains(v))
            || !self.outline_width.is_finite()
            || !(1.0..=10.0).contains(&self.outline_width)
        {
            return Err("finite RGBA outline color and outlineWidth 1..10 required".into());
        }
        if let Some(m) = &self.material {
            m.parameters()?;
        }
        if let Some(matrix) = self.model_matrix {
            let m = DMat4::from_cols_array(&matrix);
            let det = glam::DMat3::from_mat4(m).determinant();
            if self.shape.geographic()
                || self.shape.screen()
                || !m.is_finite()
                || [matrix[3], matrix[7], matrix[11], matrix[15]] != [0., 0., 0., 1.]
                || !det.is_finite()
                || det.abs() < 1e-12
                || [m.x_axis, m.y_axis, m.z_axis]
                    .iter()
                    .any(|v| !(1e-6..=100.).contains(&v.truncate().length()))
                || !(1.0..=1e8).contains(&m.w_axis.truncate().length())
            {
                return Err(
                    "bounded nonsingular affine local-geometry modelMatrix required".into(),
                );
            }
        }
        if self.shape.standalone() {
            if self.model_matrix.is_some()
                || self.position_degrees.is_some()
                || !self.samples.is_empty()
            {
                return Err("geographic geometry supplies its own positions; entity position/samples are not allowed".into());
            }
        } else if usize::from(self.position_degrees.is_some())
            + usize::from(!self.samples.is_empty())
            + usize::from(self.model_matrix.is_some())
            != 1
        {
            return Err("exactly one of positionDegrees, samples or modelMatrix required".into());
        }
        if self.shape.geographic() && !self.samples.is_empty() {
            return Err("sampled geographic geometry is not supported".into());
        }
        if let Some(p) = self.position_degrees {
            Cartographic::degrees(p[0], p[1], p[2]).map_err(|e| e.to_string())?;
            if p[2].abs() > 1e8 {
                return Err("entity height limit".into());
            }
        }
        if self.samples.len() > 10000 {
            return Err("entity sample limit".into());
        }
        for (i, s) in self.samples.iter().enumerate() {
            let p = DVec3::from_array(s.cartesian);
            if !s.time.is_finite()
                || s.time.abs() > 1e12
                || !p.is_finite()
                || p.length() < 1.
                || p.length() > 1e8
                || i > 0 && self.samples[i - 1].time >= s.time
            {
                return Err(
                    "strictly increasing finite samples with bounded ECEF coordinates required"
                        .into(),
                );
            }
        }
        if self
            .availability
            .is_some_and(|[a, b]| !a.is_finite() || !b.is_finite() || a > b)
        {
            return Err("availability interval".into());
        }
        if let Some(ddc) = self.distance_display_condition {
            if !ddc[0].is_finite() || !ddc[1].is_finite() || ddc[0] < 0. || ddc[0] > ddc[1] {
                return Err(
                    "valid distanceDisplayCondition [near, far] with near <= far required".into(),
                );
            }
        }
        if let Some(trf) = &self.tracking_reference_frame {
            if !matches!(trf.as_str(), "AUTODETECT" | "INERTIAL" | "VELOCITY" | "ENU") {
                return Err(
                    "trackingReferenceFrame must be AUTODETECT, INERTIAL, VELOCITY or ENU".into(),
                );
            }
        }
        let positive = |x: f64| x.is_finite() && (0.0..=2e7).contains(&x) && x > 0.;
        let valid = match self.shape {
            Shape::Box { dimensions, .. } => dimensions.into_iter().all(positive),
            Shape::Frustum {
                fov,
                aspect_ratio,
                near,
                far,
            } => {
                positive(fov)
                    && positive(aspect_ratio)
                    && positive(near)
                    && positive(far)
                    && far > near
            }
            Shape::Ellipsoid {
                radii,
                inner_radii,
                minimum_clock,
                maximum_clock,
                minimum_cone,
                maximum_cone,
                stacks,
                slices,
                ..
            } => {
                let positive_ellipsoid = |x: f64| x.is_finite() && (0.0..=1e7).contains(&x) && x > 0.;
                radii.into_iter().all(positive_ellipsoid)
                    && inner_radii.as_ref().is_none_or(|in_r| {
                        in_r.iter().copied().all(positive_ellipsoid)
                            && in_r[0] < radii[0]
                            && in_r[1] < radii[1]
                            && in_r[2] < radii[2]
                    })
                    && minimum_clock.is_none_or(|c| c.is_finite())
                    && maximum_clock.is_none_or(|c| c.is_finite())
                    && minimum_cone
                        .is_none_or(|c| c.is_finite() && (0.0..=std::f64::consts::PI).contains(&c))
                    && maximum_cone
                        .is_none_or(|c| c.is_finite() && (0.0..=std::f64::consts::PI).contains(&c))
                    && match (minimum_cone, maximum_cone) {
                        (Some(min_c), Some(max_c)) => min_c <= max_c,
                        _ => true,
                    }
                    && match (minimum_clock, maximum_clock) {
                        (Some(min_c), Some(max_c)) => min_c <= max_c,
                        _ => true,
                    }
                    && stacks.is_none_or(|n| (3..=128).contains(&n))
                    && slices.is_none_or(|n| (3..=128).contains(&n))
            }
            Shape::Rectangle { rotation, .. } => rotation.is_finite(),
            Shape::Plane {
                dimensions,
                normal,
                distance,
            } => {
                dimensions.into_iter().all(positive)
                    && DVec3::from_array(normal).is_finite()
                    && (DVec3::from_array(normal).length_squared() - 1.).abs() <= 1e-8
                    && distance.is_finite()
                    && distance.abs() <= 1e6
            }
            Shape::Cylinder {
                length,
                top_radius,
                bottom_radius,
                ..
            } => {
                positive(length)
                    && top_radius.is_finite()
                    && bottom_radius.is_finite()
                    && (0.0..=1e6).contains(&top_radius)
                    && (0.0..=1e6).contains(&bottom_radius)
                    && (top_radius > 0. || bottom_radius > 0.)
            }
            Shape::PolylineVolume {
                ref positions,
                ref shape_positions,
                ..
            } => {
                (2..=64).contains(&positions.len())
                    && (3..=1024).contains(&shape_positions.len())
                    && positions.iter().all(|p| {
                        p.iter().all(|v| v.is_finite())
                            && p[0].abs() <= 180.
                            && p[1].abs() <= 85.
                            && p[2].abs() <= 1e7
                    })
                    && shape_positions.iter().all(|p| {
                        p.iter().all(|v| v.is_finite()) && p[0].abs() <= 1e7 && p[1].abs() <= 1e7
                    })
            }
            Shape::Model {
                scale,
                minimum_pixel_size,
                maximum_scale,
                color_blend_amount,
                silhouette_size,
                silhouette_color,
                ..
            } => {
                scale.is_finite()
                    && scale > 0.
                    && minimum_pixel_size.is_finite()
                    && minimum_pixel_size >= 0.
                    && maximum_scale.is_none_or(|m| m.is_finite() && m > 0.)
                    && color_blend_amount.is_none_or(|a| a.is_finite() && (0.0..=1.0).contains(&a))
                    && silhouette_size.is_none_or(|s| s.is_finite() && (0.0..=100.0).contains(&s))
                    && silhouette_color
                        .is_none_or(|c| c.iter().all(|x| x.is_finite() && (0.0..=1.0).contains(x)))
            }
            _ => true,
        };
        if !valid {
            return Err(
                "geometry dimensions must be finite, positive and <= 1,000,000 metres".into(),
            );
        }
        Ok(())
    }
    /// Returns all renderable primitives for this entity (multiple for glTF/GLB models).
    pub fn primitives(&self) -> Result<Vec<Primitive>, String> {
        self.primitives_at(0.0)
    }

    pub fn primitives_at(&self, time_sec: f64) -> Result<Vec<Primitive>, String> {
        self.validate()?;
        if let Shape::PolygonSurface { data } = &self.shape {
            if !data.position_samples.is_empty() {
                let mut updated = self.clone();
                if let Shape::PolygonSurface { data: ref mut d } = updated.shape {
                    let mut new_positions = Vec::with_capacity(d.position_samples.len());
                    for vertex_samples in &d.position_samples {
                        if let Some(ecef) = sample_cartesian_at(vertex_samples, time_sec, true) {
                            if let Ok(c) = Cartographic::from_ecef(ecef) {
                                new_positions.push([
                                    c.longitude.to_degrees(),
                                    c.latitude.to_degrees(),
                                    c.height,
                                ]);
                            }
                        }
                    }
                    if new_positions.len() >= 3 {
                        d.hierarchy.positions = new_positions;
                    }
                    d.position_samples.clear();
                }
                return updated.primitives_at(time_sec);
            }
        }
        if let Shape::Model {
            uri,
            scale,
            color_blend_mode,
            color_blend_amount,
            silhouette_color,
            silhouette_size,
            run_animations,
            articulations,
            ..
        } = &self.shape
        {
            if let Some(b64) = uri.strip_prefix("data:").and_then(|s| s.split_once(";base64,")).map(|(_, b)| b) {
                use base64::Engine;
                if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64.trim()) {
                    let art_values = evaluate_articulations(articulations.as_ref(), time_sec);
                    let anim_time = (time_sec.is_finite() && time_sec != 0.0 && time_sec.abs() < 1e6).then_some(time_sec);
                    if let Ok(mut content) = cesium_formats::decode_content_with_animation_time(&bytes, &cesium_formats::DecodeLimits::default(), *run_animations != Some(false), art_values.as_ref(), anim_time) {
                        if !content.primitives.is_empty() {
                            let rot_z = if self.model_matrix.is_some() {
                                DMat4::IDENTITY
                            } else {
                                DMat4::from_rotation_z(std::f64::consts::FRAC_PI_2)
                            };
                            let base_xform = DMat4::from_scale(DVec3::splat(*scale))
                                * DMat4::from_translation(content.rtc_center)
                                * rot_z
                                * cesium_formats::gltf_y_up_to_z_up();
                            let c = self.color;
                            let mode = color_blend_mode
                                .as_deref()
                                .map(|s| s.to_ascii_lowercase())
                                .unwrap_or_else(|| "highlight".to_string());
                            let mix_t = color_blend_amount.unwrap_or(0.5).clamp(0.0, 1.0) as f32;
                            let tint_active = c != [1.0, 1.0, 1.0, 1.0] || mode == "replace";
                            let mode_id = match mode.as_str() {
                                "replace" => 2u32,
                                "mix" => 3u32,
                                _ => 1u32,
                            };
                            for p in &mut content.primitives {
                                p.transform = base_xform * p.transform;
                                self.apply_surface_appearance(p);
                                if tint_active {
                                    if c[3] < 1.0 {
                                        p.material.alpha_blend = true;
                                        p.material.base_color[3] *= c[3];
                                    }
                                    p.material.color_blend = Some((c, mode_id, mix_t));
                                }
                            }
                            if let Some(sil_sz) = silhouette_size.filter(|&s| s > 0.0) {
                                let sil_col = silhouette_color.unwrap_or([1.0, 0.0, 0.0, 1.0]);
                                let mut sil_prims = Vec::with_capacity(content.primitives.len());
                                for p in &content.primitives {
                                    if p.material.topology != cesium_formats::PrimitiveTopology::Triangles || p.indices.len() < 3 || p.material.alpha_blend {
                                        continue;
                                    }
                                    let mut sil = p.clone();
                                    let mut smooth: std::collections::HashMap<[i32; 3], glam::Vec3> = std::collections::HashMap::new();
                                    for tri in sil.indices.chunks_exact(3) {
                                        let i0 = tri[0] as usize;
                                        let i1 = tri[1] as usize;
                                        let i2 = tri[2] as usize;
                                        if i0 < sil.vertices.len() && i1 < sil.vertices.len() && i2 < sil.vertices.len() {
                                            let p0 = glam::Vec3::from_array(sil.vertices[i0].position);
                                            let p1 = glam::Vec3::from_array(sil.vertices[i1].position);
                                            let p2 = glam::Vec3::from_array(sil.vertices[i2].position);
                                            let fnrm = (p1 - p0).cross(p2 - p0);
                                            for idx in [i0, i1, i2] {
                                                let pos = sil.vertices[idx].position;
                                                let key = [
                                                    (pos[0] * 1e4).round() as i32,
                                                    (pos[1] * 1e4).round() as i32,
                                                    (pos[2] * 1e4).round() as i32,
                                                ];
                                                *smooth.entry(key).or_insert(glam::Vec3::ZERO) += fnrm;
                                            }
                                        }
                                    }
                                    for v in &mut sil.vertices {
                                        let key = [
                                            (v.position[0] * 1e4).round() as i32,
                                            (v.position[1] * 1e4).round() as i32,
                                            (v.position[2] * 1e4).round() as i32,
                                        ];
                                        if let Some(&n) = smooth.get(&key) {
                                            let l = n.length();
                                            if l > 1e-8 {
                                                v.normal = (n / l).to_array();
                                            }
                                        }
                                        v.color = [1.0; 4];
                                    }
                                    sil.material = cesium_formats::Material {
                                        unlit: true,
                                        base_color: sil_col,
                                        alpha_blend: sil_col[3] < 1.0,
                                        double_sided: true,
                                        silhouette_size: sil_sz as f32,
                                        ..Default::default()
                                    };
                                    sil_prims.push(sil);
                                }
                                content.primitives.extend(sil_prims);
                            }
                            if let Some(crate::entity_material::SurfaceMaterial::Image { image, .. }) = &self.material {
                                if let Some(b64) = image.strip_prefix("data:").and_then(|s| s.split_once(";base64,")).map(|(_, b)| b) {
                                    use base64::Engine;
                                    if let Ok(img_bytes) = base64::engine::general_purpose::STANDARD.decode(b64.trim()) {
                                        if let Ok(img) = image::load_from_memory(&img_bytes) {
                                            let rgba = img.to_rgba8();
                                            let (width, height) = rgba.dimensions();
                                            let tex_img = std::sync::Arc::new(cesium_formats::TextureImage {
                                                width,
                                                height,
                                                rgba: rgba.into_raw(),
                                             compressed: None });
                                            for p in &mut content.primitives {
                                                p.material.textures[0] = Some(cesium_formats::Texture {
                                                    image: tex_img.clone(),
                                                    sampler: cesium_formats::TextureSampler::default(),
                                                    tex_coord: 0,
                                                });
                                                p.material.base_color = [1.0, 1.0, 1.0, 1.0];
                                                p.material.emissive = [0.06, 0.06, 0.06];
                                                p.material.metallic = 0.0;
                                                p.material.roughness = 0.85;
                                            }
                                        }
                                    }
                                }
                            }
                            return Ok(content.primitives);
                        }
                    }
                }
            }
        }
        Ok(vec![self.primitive()?])
    }
    pub fn primitive(&self) -> Result<Primitive, String> {
        self.validate()?;
        if let Shape::WidePolyline { data } = &self.shape {
            return crate::wide_polyline::primitive(self, data);
        }
        if let Shape::PolylineVolume {
            positions,
            shape_positions,
            corner_type,
        } = &self.shape
        {
            return crate::polyline_volume::primitive(
                self,
                positions,
                shape_positions,
                *corner_type,
            );
        }
        if matches!(self.shape, Shape::LineSet { .. }) {
            return crate::line_set::primitive(self);
        }
        if self.shape.screen() {
            return crate::screen::primitive(self);
        }
        if self.shape.geographic() {
            let mut p = crate::geographic::primitive(self)?;
            crate::entity_material::apply(self, &mut p)?;
            self.apply_surface_appearance(&mut p);
            return Ok(p);
        }
        let mut p = Primitive {
            vertices: vec![],
            indices: vec![],
            transform: DMat4::IDENTITY,
            material: Material {
                base_color: self.color,
                metallic: 0.,
                double_sided: true,
                ..Default::default()
            },
        };
        let mut triangle_uv = |(a, ua): (DVec3, [f32; 2]), (b, ub): (DVec3, [f32; 2]), (c, uc): (DVec3, [f32; 2])| {
            let cross = (b - a).cross(c - a);
            let Some(n) = cross.try_normalize() else {
                return;
            };
            let first = p.vertices.len() as u32;
            for (v, uv) in [(a, ua), (b, ub), (c, uc)] {
                p.vertices.push(Vertex {
                    position: v.as_vec3().to_array(),
                    normal: n.as_vec3().to_array(),
                    uv,
                    uv1: [0.; 2],
                    color: [1.; 4],
                    tangent: [1., 0., 0., 1.],
                    feature_id: 0,
                });
            }
            p.indices.extend([first, first + 1, first + 2]);
        };
        let mut triangle = |a: DVec3, b: DVec3, c: DVec3| {
            triangle_uv((a, [0.; 2]), (b, [0.; 2]), (c, [0.; 2]));
        };
        match self.shape {
            Shape::Box { dimensions, .. } => {
                let d = DVec3::from_array(dimensions) * 0.5;
                let v = [
                    DVec3::new(-d.x, -d.y, -d.z),
                    DVec3::new(d.x, -d.y, -d.z),
                    DVec3::new(d.x, d.y, -d.z),
                    DVec3::new(-d.x, d.y, -d.z),
                    DVec3::new(-d.x, -d.y, d.z),
                    DVec3::new(d.x, -d.y, d.z),
                    DVec3::new(d.x, d.y, d.z),
                    DVec3::new(-d.x, d.y, d.z),
                ];
                for [a, b, c, d] in [
                    [0, 3, 2, 1],
                    [4, 5, 6, 7],
                    [0, 1, 5, 4],
                    [1, 2, 6, 5],
                    [2, 3, 7, 6],
                    [3, 0, 4, 7],
                ] {
                    triangle_uv((v[a], [0., 0.]), (v[b], [1., 0.]), (v[c], [1., 1.]));
                    triangle_uv((v[a], [0., 0.]), (v[c], [1., 1.]), (v[d], [0., 1.]));
                }
            }
            Shape::Model { scale, .. } => {
                let d = DVec3::new(8.0, 14.0, 6.0) * (scale.max(0.1) * 0.5);
                let v = [
                    DVec3::new(-d.x, -d.y, -d.z),
                    DVec3::new(d.x, -d.y, -d.z),
                    DVec3::new(d.x, d.y, -d.z),
                    DVec3::new(-d.x, d.y, -d.z),
                    DVec3::new(-d.x, -d.y, d.z),
                    DVec3::new(d.x, -d.y, d.z),
                    DVec3::new(d.x, d.y, d.z),
                    DVec3::new(-d.x, d.y, d.z),
                ];
                for [a, b, c, d] in [
                    [0, 3, 2, 1],
                    [4, 5, 6, 7],
                    [0, 1, 5, 4],
                    [1, 2, 6, 5],
                    [2, 3, 7, 6],
                    [3, 0, 4, 7],
                ] {
                    triangle(v[a], v[b], v[c]);
                    triangle(v[a], v[c], v[d]);
                }
            }
            Shape::Frustum {
                fov,
                aspect_ratio,
                near,
                far,
            } => {
                let tan_fov = (fov * 0.5).tan();
                let (tan_x, tan_y) = if aspect_ratio >= 1.0 {
                    (tan_fov, tan_fov / aspect_ratio)
                } else {
                    (tan_fov * aspect_ratio, tan_fov)
                };
                let x_near = near * tan_x;
                let y_near = near * tan_y;
                let x_far = far * tan_x;
                let y_far = far * tan_y;
                let v = [
                    DVec3::new(-x_near, -y_near, near),
                    DVec3::new(x_near, -y_near, near),
                    DVec3::new(x_near, y_near, near),
                    DVec3::new(-x_near, y_near, near),
                    DVec3::new(-x_far, -y_far, far),
                    DVec3::new(x_far, -y_far, far),
                    DVec3::new(x_far, y_far, far),
                    DVec3::new(-x_far, y_far, far),
                ];
                for [a, b, c, d] in [
                    [0, 1, 2, 3],
                    [5, 4, 7, 6],
                    [0, 4, 5, 1],
                    [1, 5, 6, 2],
                    [2, 6, 7, 3],
                    [3, 7, 4, 0],
                ] {
                    triangle(v[a], v[b], v[c]);
                    triangle(v[a], v[c], v[d]);
                }
            }
            Shape::Plane {
                dimensions,
                normal,
                distance,
            } => {
                let [a, b, c, d] = crate::plane::corners(dimensions, normal, distance);
                triangle(a, b, c);
                triangle(a, c, d);
            }
            Shape::Ellipsoid {
                radii,
                inner_radii,
                minimum_clock,
                maximum_clock,
                minimum_cone,
                maximum_cone,
                stacks,
                slices,
                ..
            } => {
                let stacks = stacks.unwrap_or(64);
                let slices = slices.unwrap_or(64);
                let r_outer = DVec3::from_array(radii);
                let in_r = inner_radii.map(DVec3::from_array);

                let min_clock = minimum_clock.unwrap_or(0.0);
                let max_clock = maximum_clock.unwrap_or(std::f64::consts::TAU);
                let min_cone = minimum_cone.unwrap_or(0.0);
                let max_cone = maximum_cone.unwrap_or(std::f64::consts::PI);

                let clock_span = max_clock - min_clock;
                let cone_span = max_cone - min_cone;
                let is_closed_clock = (clock_span - std::f64::consts::TAU).abs() <= 1e-4;

                let eval_pt = |r: DVec3, u: f64, v: f64| {
                    let sin_v = if v.sin().abs() < 1e-14 { 0. } else { v.sin() };
                    DVec3::new(sin_v * u.cos(), sin_v * u.sin(), v.cos()) * r
                };

                // 1. Outer shell
                for j in 0..stacks {
                    let v = min_cone + (j as f64 * cone_span / stacks as f64);
                    let vn = min_cone + ((j + 1) as f64 * cone_span / stacks as f64);
                    for i in 0..slices {
                        let u = min_clock + (i as f64 * clock_span / slices as f64);
                        let un = min_clock + ((i + 1) as f64 * clock_span / slices as f64);
                        let p00 = eval_pt(r_outer, u, v);
                        let p01 = eval_pt(r_outer, u, vn);
                        let p11 = eval_pt(r_outer, un, vn);
                        let p10 = eval_pt(r_outer, un, v);
                        triangle(p00, p01, p11);
                        triangle(p00, p11, p10);
                    }
                }

                // 2. Inner shell (if inner_radii is present)
                if let Some(r_inner) = in_r {
                    for j in 0..stacks {
                        let v = min_cone + (j as f64 * cone_span / stacks as f64);
                        let vn = min_cone + ((j + 1) as f64 * cone_span / stacks as f64);
                        for i in 0..slices {
                            let u = min_clock + (i as f64 * clock_span / slices as f64);
                            let un = min_clock + ((i + 1) as f64 * clock_span / slices as f64);
                            let p00 = eval_pt(r_inner, u, v);
                            let p01 = eval_pt(r_inner, u, vn);
                            let p11 = eval_pt(r_inner, un, vn);
                            let p10 = eval_pt(r_inner, un, v);
                            // Reverse winding for inward facing normals
                            triangle(p00, p11, p01);
                            triangle(p00, p10, p11);
                        }
                    }
                }

                // 3. Top cone cap (if min_cone > 0)
                if min_cone > 1e-4 {
                    let v = min_cone;
                    for i in 0..slices {
                        let u = min_clock + (i as f64 * clock_span / slices as f64);
                        let un = min_clock + ((i + 1) as f64 * clock_span / slices as f64);
                        let p_out0 = eval_pt(r_outer, u, v);
                        let p_out1 = eval_pt(r_outer, un, v);
                        if let Some(r_inner) = in_r {
                            let p_in0 = eval_pt(r_inner, u, v);
                            let p_in1 = eval_pt(r_inner, un, v);
                            triangle(p_out0, p_out1, p_in1);
                            triangle(p_out0, p_in1, p_in0);
                        } else {
                            let top_center = DVec3::new(0., 0., v.cos() * r_outer.z);
                            triangle(p_out0, p_out1, top_center);
                        }
                    }
                }

                // 4. Bottom cone cap (if max_cone < PI)
                if max_cone < std::f64::consts::PI - 1e-4 {
                    let v = max_cone;
                    for i in 0..slices {
                        let u = min_clock + (i as f64 * clock_span / slices as f64);
                        let un = min_clock + ((i + 1) as f64 * clock_span / slices as f64);
                        let p_out0 = eval_pt(r_outer, u, v);
                        let p_out1 = eval_pt(r_outer, un, v);
                        if let Some(r_inner) = in_r {
                            let p_in0 = eval_pt(r_inner, u, v);
                            let p_in1 = eval_pt(r_inner, un, v);
                            triangle(p_out0, p_in1, p_out1);
                            triangle(p_out0, p_in0, p_in1);
                        } else {
                            let bottom_center = DVec3::new(0., 0., v.cos() * r_outer.z);
                            triangle(p_out0, bottom_center, p_out1);
                        }
                    }
                }

                // 5. Clock cut caps (if not full 360 circle)
                if !is_closed_clock {
                    // Start clock cap at u = min_clock
                    let u_start = min_clock;
                    for j in 0..stacks {
                        let v = min_cone + (j as f64 * cone_span / stacks as f64);
                        let vn = min_cone + ((j + 1) as f64 * cone_span / stacks as f64);
                        let p_out0 = eval_pt(r_outer, u_start, v);
                        let p_out1 = eval_pt(r_outer, u_start, vn);
                        let p_in0 = in_r.map_or(DVec3::ZERO, |r| eval_pt(r, u_start, v));
                        let p_in1 = in_r.map_or(DVec3::ZERO, |r| eval_pt(r, u_start, vn));
                        triangle(p_out0, p_in0, p_in1);
                        triangle(p_out0, p_in1, p_out1);
                    }
                    // End clock cap at u = max_clock
                    let u_end = max_clock;
                    for j in 0..stacks {
                        let v = min_cone + (j as f64 * cone_span / stacks as f64);
                        let vn = min_cone + ((j + 1) as f64 * cone_span / stacks as f64);
                        let p_out0 = eval_pt(r_outer, u_end, v);
                        let p_out1 = eval_pt(r_outer, u_end, vn);
                        let p_in0 = in_r.map_or(DVec3::ZERO, |r| eval_pt(r, u_end, v));
                        let p_in1 = in_r.map_or(DVec3::ZERO, |r| eval_pt(r, u_end, vn));
                        triangle(p_out0, p_in1, p_in0);
                        triangle(p_out0, p_out1, p_in1);
                    }
                }
            }
            Shape::Cylinder {
                length,
                top_radius,
                bottom_radius,
                ..
            } => {
                for i in 0..128 {
                    let u = i as f64 * std::f64::consts::TAU / 128.;
                    let v = (i + 1) as f64 * std::f64::consts::TAU / 128.;
                    let a = DVec3::new(
                        u.cos() * bottom_radius,
                        u.sin() * bottom_radius,
                        -length / 2.,
                    );
                    let b = DVec3::new(
                        v.cos() * bottom_radius,
                        v.sin() * bottom_radius,
                        -length / 2.,
                    );
                    let c = DVec3::new(v.cos() * top_radius, v.sin() * top_radius, length / 2.);
                    let d = DVec3::new(u.cos() * top_radius, u.sin() * top_radius, length / 2.);
                    triangle(a, b, c);
                    triangle(a, c, d);
                    triangle(DVec3::new(0., 0., -length / 2.), b, a);
                    triangle(DVec3::new(0., 0., length / 2.), d, c);
                }
                p.material.double_sided = false;
            }
            _ => unreachable!("geographic geometry handled above"),
        }
        if let Shape::Ellipsoid {
            radii,
            inner_radii,
            minimum_cone,
            maximum_cone,
            minimum_clock,
            maximum_clock,
            ..
        } = self.shape
        {
            let is_full = inner_radii.is_none()
                && minimum_cone.unwrap_or(0.0) <= 1e-4
                && maximum_cone.unwrap_or(std::f64::consts::PI) >= std::f64::consts::PI - 1e-4
                && (maximum_clock.unwrap_or(std::f64::consts::TAU)
                    - minimum_clock.unwrap_or(0.0)
                    - std::f64::consts::TAU)
                    .abs()
                    <= 1e-4;
            if is_full {
                p.material.double_sided = false;
                let r2 = DVec3::from_array(radii).powf(2.);
                for v in &mut p.vertices {
                    v.normal = (DVec3::from_array(v.position.map(f64::from)) / r2)
                        .normalize()
                        .as_vec3()
                        .to_array();
                }
            }
        }
        if self.surface_appearance.is_some() {
            if let Shape::Cylinder {
                length,
                top_radius,
                bottom_radius,
                ..
            } = self.shape
            {
                for v in &mut p.vertices {
                    if v.normal[2].abs() < 0.999 {
                        let point = DVec3::from_array(v.position.map(f64::from));
                        let radius = point.x.hypot(point.y);
                        if radius > 1e-6 {
                            v.normal = DVec3::new(
                                length * point.x / radius,
                                length * point.y / radius,
                                bottom_radius - top_radius,
                            )
                            .normalize()
                            .as_vec3()
                            .to_array();
                        }
                    }
                }
            }
        }
        crate::entity_material::apply(self, &mut p)?;
        if !p.material.unlit {
            p.material.lambert = true;
        }
        self.apply_surface_appearance(&mut p);
        Ok(p)
    }
}
impl Shape {
    pub fn screen(&self) -> bool {
        matches!(
            self,
            Self::Point { .. } | Self::Billboard { .. } | Self::Label { .. }
        )
    }
    pub fn standalone(&self) -> bool {
        matches!(
            self,
            Self::WidePolyline { .. }
                | Self::PolylineVolume { .. }
                | Self::Corridor { .. }
                | Self::LineSet { .. }
                | Self::Polyline { .. }
                | Self::Polygon { .. }
                | Self::PolygonSurface { .. }
                | Self::Rectangle { .. }
                | Self::Wall { .. }
        )
    }
    pub fn geographic(&self) -> bool {
        self.standalone() || matches!(self, Self::Ellipse { .. })
    }
}
pub fn decode(bytes: &[u8]) -> Result<Vec<Entity>, String> {
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("entity input limit".into());
    }
    let entities: Vec<Entity> = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    validate_collection(&entities)?;
    Ok(entities)
}
fn validate_collection(entities: &[Entity]) -> Result<(), String> {
    if entities.len() > 256 {
        return Err("entity count limit (256)".into());
    }
    let mut ids = std::collections::HashSet::new();
    let mut samples = 0;
    let mut gpu = 0;
    for e in entities {
        e.validate()?;
        if !ids.insert(&e.id) {
            return Err("duplicate entity id".into());
        }
        samples += e.samples.len();
        let prim_b = e.primitive()?.gpu_bytes();
        let out_b = crate::outline::primitive(e)?.map_or(0, |p| p.gpu_bytes());
        gpu += prim_b + out_b;
        if samples > 100000 || gpu > 128 * 1024 * 1024 {
            return Err("entity sample/geometry budget".into());
        }
    }
    Ok(())
}
pub(crate) fn utc(v: &str) -> Result<f64, String> {
    let v_norm = if v.len() == 4 && v.chars().all(|c| c.is_ascii_digit()) {
        format!("{v}-01-01T00:00:00Z")
    } else if v.len() == 10 && v.chars().filter(|c| *c == '-').count() == 2 {
        format!("{v}T00:00:00Z")
    } else {
        v.to_string()
    };
    let t = chrono::DateTime::parse_from_rfc3339(&v_norm).map_err(|e| e.to_string())?;
    if chrono::Timelike::nanosecond(&t) >= 1_000_000_000 {
        return Err("leap-second dates not supported by UTC clock".into());
    }
    Ok(t.timestamp() as f64 + t.timestamp_subsec_nanos() as f64 / 1e9)
}
fn interval(v: &str) -> Result<[f64; 2], String> {
    let (a, b) = v.split_once('/').ok_or("ISO interval required")?;
    let a = utc(a)?;
    let b = utc(b)?;
    if a > b {
        return Err("reversed interval".into());
    }
    Ok([a, b])
}
pub(crate) fn known(v: &Value, keys: &[&str]) -> Result<(), String> {
    let o = v.as_object().ok_or("CZML object required")?;
    for k in o.keys() {
        if !keys.contains(&k.as_str()) {
            return Err(format!("unsupported CZML property: {k}"));
        }
    }
    Ok(())
}
pub(crate) fn number(v: &Value) -> Result<f64, String> {
    if let Some(arr) = v.as_array() {
        let first = arr.first().ok_or("number intervals array not empty")?;
        return number(first);
    }
    if v.is_object() {
        known(v, &["number", "interval"])?;
        return number(&v["number"]);
    }
    v.as_f64()
        .filter(|x| x.is_finite())
        .ok_or("finite number required".into())
}
fn partitions(v: &Value) -> Result<u32, String> {
    let n = number(v)?;
    if n.fract() != 0. || !(3.0..=128.).contains(&n) {
        return Err("ellipsoid partitions integer 3..128 required".into());
    }
    Ok(n as u32)
}
fn triple(v: &Value) -> Result<[f64; 3], String> {
    let a = v.as_array().ok_or("3-vector required")?;
    if a.len() != 3 {
        return Err("3-vector required".into());
    }
    Ok([number(&a[0])?, number(&a[1])?, number(&a[2])?])
}
pub(crate) fn boolean(v: &Value) -> Result<bool, String> {
    if let Some(arr) = v.as_array() {
        let first = arr.first().ok_or("boolean intervals array not empty")?;
        return boolean(first);
    }
    if v.is_object() {
        known(v, &["boolean", "interval"])?;
        return boolean(&v["boolean"]);
    }
    v.as_bool().ok_or("constant boolean required".into())
}
fn graphics_show(g: &Value) -> Result<bool, String> {
    g.get("show")
        .map(boolean)
        .transpose()
        .map(|v| v.unwrap_or(true))
}
fn material_color(g: &Value) -> Result<[f32; 4], String> {
    crate::entity_material::czml(g).map(|(c, _)| c)
}
pub(crate) fn position_list(v: &Value) -> Result<Vec<[f64; 3]>, String> {
    let v = if let Some(arr) = v.as_array() {
        arr.first().ok_or("position intervals array not empty")?
    } else {
        v
    };
    known(v, &["cartographicDegrees", "cartesian", "interval", "positionSamples"])?;
    let geographic = v.get("cartographicDegrees");
    let cartesian = v.get("cartesian");
    if geographic.is_some() == cartesian.is_some() {
        return Err("exactly one static position list encoding required".into());
    }
    let a = geographic
        .or(cartesian)
        .unwrap()
        .as_array()
        .ok_or("position list array required")?;
    if a.is_empty() || !a.len().is_multiple_of(3) || a.len() > 3072 {
        return Err("bounded lon,lat,height position tuples required".into());
    }
    a.as_chunks::<3>()
        .0
        .iter()
        .map(|p| {
            let p = [number(&p[0])?, number(&p[1])?, number(&p[2])?];
            if geographic.is_some() {
                Ok(p)
            } else {
                let c = Cartographic::from_ecef(DVec3::from_array(p)).map_err(|e| e.to_string())?;
                Ok([c.longitude.to_degrees(), c.latitude.to_degrees(), c.height])
            }
        })
        .collect()
}
fn height_list(v: Option<&Value>) -> Result<Vec<f64>, String> {
    let Some(v) = v else {
        return Ok(vec![]);
    };
    let a = if v.is_object() {
        known(v, &["array"])?;
        v["array"].as_array()
    } else {
        v.as_array()
    }
    .ok_or("height array required")?;
    if a.len() > 1024 {
        return Err("height list limit".into());
    }
    a.iter().map(number).collect()
}
fn geographic_packet(packet: &Value, key: &str) -> Result<Entity, String> {
    let g = &packet[key];
    let mut allowed = vec![
        "material",
        "show",
        "fill",
        "outline",
        "outlineColor",
        "outlineWidth",
        "zIndex",
    ];
    allowed.extend(match key {
        "polygon" => vec![
            "positions",
            "holes",
            "height",
            "perPositionHeight",
            "extrudedHeight",
            "closeTop",
            "closeBottom",
        ],
        "rectangle" => vec![
            "coordinates",
            "height",
            "extrudedHeight",
            "rotation",
            "stRotation",
        ],
        "corridor" => vec![
            "positions",
            "width",
            "height",
            "extrudedHeight",
            "cornerType",
        ],
        "polylineVolume" => vec!["positions", "shape", "cornerType"],
        _ => vec!["positions", "minimumHeights", "maximumHeights"],
    });
    known(g, &allowed)?;
    let shape = match key {
        "polylineVolume" => {
            let positions = position_list(&g["positions"])?;
            let shape_val = g.get("shape").ok_or("polylineVolume shape required")?;
            known(shape_val, &["cartesian2"])?;
            let c2 = shape_val
                .get("cartesian2")
                .ok_or("cartesian2 shape array required")?
                .as_array()
                .ok_or("cartesian2 array required")?;
            if c2.len() < 6 || !c2.len().is_multiple_of(2) {
                return Err("cartesian2 requires at least 3 [x, y] points".into());
            }
            let mut shape_positions = Vec::with_capacity(c2.len() / 2);
            for chunk in c2.as_chunks::<2>().0 {
                shape_positions.push([number(&chunk[0])?, number(&chunk[1])?]);
            }
            let corner_type = if let Some(ct) = g.get("cornerType") {
                match ct.as_str().ok_or("cornerType string required")? {
                    "ROUNDED" => CornerType::Rounded,
                    "MITERED" => CornerType::Mitered,
                    "BEVELED" => CornerType::Beveled,
                    _ => return Err("unsupported cornerType".into()),
                }
            } else {
                CornerType::Rounded
            };
            Shape::PolylineVolume {
                positions,
                shape_positions,
                corner_type,
            }
        }
        "polygon" => {
            let per_position = g
                .get("perPositionHeight")
                .map(boolean)
                .transpose()?
                .unwrap_or(false);
            let height = g.get("height").map(number).transpose()?.unwrap_or(0.);
            let mut p = position_list(&g["positions"])?;
            let mut holes = vec![];
            if let Some(h) = g.get("holes") {
                let h = if let Some(arr) = h.as_array() {
                    arr.first().ok_or("hole intervals array not empty")?
                } else {
                    h
                };
                known(h, &["cartographicDegrees", "cartesian", "interval"])?;
                let geo = h.get("cartographicDegrees");
                let cart = h.get("cartesian");
                if geo.is_some() == cart.is_some() {
                    return Err("one hole position encoding required".into());
                }
                let a = geo
                    .or(cart)
                    .unwrap()
                    .as_array()
                    .ok_or("hole arrays required")?;
                if a.len() > 32 {
                    return Err("hole count limit".into());
                }
                for a in a {
                    let list = if geo.is_some() {
                        json!({"cartographicDegrees":a})
                    } else {
                        json!({"cartesian":a})
                    };
                    holes.push(position_list(&list)?);
                }
            }
            if !per_position {
                for v in p.iter_mut().chain(holes.iter_mut().flatten()) {
                    v[2] = height;
                }
            } else if g.get("height").is_some() {
                return Err("height combined with perPositionHeight unsupported".into());
            }
            if per_position || g.get("closeTop").is_some() || g.get("closeBottom").is_some() {
                Shape::PolygonSurface {
                    data: crate::polygon_surface::PolygonSurface {
                        hierarchy: crate::polygon_surface::Hierarchy {
                            positions: p,
                            holes: holes
                                .into_iter()
                                .map(|p| crate::polygon_surface::Hierarchy {
                                    positions: p,
                                    holes: vec![],
                                })
                                .collect(),
                        },
                        texture_coordinates: None,
                        height,
                        per_position_height: per_position,
                        extruded_height: g.get("extrudedHeight").map(number).transpose()?,
                        close_top: g.get("closeTop").map(boolean).transpose()?.unwrap_or(true),
                        close_bottom: g
                            .get("closeBottom")
                            .map(boolean)
                            .transpose()?
                            .unwrap_or(true),
                        coplanar: false,
                        arc_type: "GEODESIC".into(),
                        st_rotation: 0.,
                        position_samples: g["positions"]
                            .get("positionSamples")
                            .map(|v| serde_json::from_value::<Vec<Vec<Sample>>>(v.clone()))
                            .transpose()
                            .map_err(|e| format!("invalid polygon positionSamples: {e}"))?
                            .unwrap_or_default(),
                    },
                }
            } else {
                Shape::Polygon {
                    positions: p,
                    holes,
                    height: g.get("height").map(number).transpose()?,
                    height_reference: None,
                    extruded_height: g.get("extrudedHeight").map(number).transpose()?,
                    extruded_height_reference: None,
                }
            }
        }
        "rectangle" => {
            let c = &g["coordinates"];
            known(c, &["wsenDegrees", "wsen"])?;
            let deg = c.get("wsenDegrees");
            let rad = c.get("wsen");
            if deg.is_some() == rad.is_some() {
                return Err("one rectangle coordinate encoding required".into());
            }
            let a = deg
                .or(rad)
                .unwrap()
                .as_array()
                .ok_or("rectangle coordinates array")?;
            if a.len() != 4 {
                return Err("rectangle w,s,e,n required".into());
            }
            let mut p = [0.; 4];
            for (i, v) in a.iter().enumerate() {
                p[i] = number(v)?;
                if rad.is_some() {
                    p[i] = p[i].to_degrees();
                }
            }
            Shape::Rectangle {
                coordinates: p,
                height: g.get("height").map(number).transpose()?.unwrap_or(0.),
                extruded_height: g.get("extrudedHeight").map(number).transpose()?,
                rotation: g.get("rotation").map(number).transpose()?.unwrap_or(0.),
                st_rotation: g.get("stRotation").map(number).transpose()?,
            }
        }
        "corridor" => Shape::Corridor {
            positions: position_list(&g["positions"])?,
            width: number(&g["width"])?,
            height: g.get("height").map(number).transpose()?.unwrap_or(0.),
            extruded_height: g.get("extrudedHeight").map(number).transpose()?,
            corner_type: g
                .get("cornerType")
                .map(|v| serde_json::from_value(v.clone()).map_err(|e| e.to_string()))
                .transpose()?
                .unwrap_or_default(),
        },
        _ => Shape::Wall {
            positions: position_list(&g["positions"])?,
            minimum_heights: height_list(g.get("minimumHeights"))?,
            maximum_heights: height_list(g.get("maximumHeights"))?,
        },
    };
    let view_from = if let Some(vf) = packet.get("viewFrom") {
        if vf.is_object() && vf.get("cartesian").is_some() {
            Some(triple(&vf["cartesian"])?)
        } else {
            Some(triple(vf)?)
        }
    } else {
        None
    };
    let z_index = g
        .get("zIndex")
        .map(number)
        .transpose()?
        .map(|v| v as i32)
        .unwrap_or(0);
    Ok(Entity {
        id: packet["id"].as_str().ok_or("entity id required")?.into(),
        show: graphics_show(g)?,
        name: packet
            .get("name")
            .map(|v| v.as_str().ok_or("entity name string"))
            .transpose()?
            .unwrap_or("")
            .into(),
        z_index,
        model_matrix: None,
        orientation: None,
        heading_pitch_roll: None,
        surface_appearance: None,
        position_degrees: None,
        samples: vec![],
        shape,
        screen: Default::default(),
        fill: g.get("fill").map(boolean).transpose()?.unwrap_or(true),
        classification: false,
        outline: g.get("outline").map(boolean).transpose()?.unwrap_or(false),
        outline_color: g
            .get("outlineColor")
            .map(crate::entity_material::rgba)
            .transpose()?
            .unwrap_or(outline_color()),
        outline_width: if let Some(w) = g.get("outlineWidth") {
            let n = number(w)?;
            if !(1.0..=10.0).contains(&n) {
                return Err("outlineWidth between 1 and 10 required".into());
            }
            1.
        } else {
            1.
        },
        color: material_color(g)?,
        material: crate::entity_material::czml(g)?.1,
        availability: packet
            .get("availability")
            .map(|v| interval(v.as_str().ok_or("availability ISO interval")?))
            .transpose()?,
        distance_display_condition: g
            .get("distanceDisplayCondition")
            .map(|v| crate::screen_options::array(v, "distanceDisplayCondition"))
            .transpose()?,
        view_from,
        tracking_reference_frame: packet
            .get("trackingReferenceFrame")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        height_reference: g
            .get("heightReference")
            .and_then(|v| serde_json::from_value::<HeightReference>(v.clone()).ok()),
        properties: packet.get("properties").cloned().unwrap_or(Value::Null),
    })
}
fn screen_offset(g: &Value) -> Result<[f64; 2], String> {
    let Some(o) = g.get("pixelOffset") else {
        return Ok([0.; 2]);
    };
    known(o, &["cartesian2"])?;
    let a = o["cartesian2"]
        .as_array()
        .ok_or("pixelOffset cartesian2 required")?;
    if a.len() != 2 {
        return Err("pixelOffset length".into());
    }
    Ok([number(&a[0])?, number(&a[1])?])
}
fn dereference_czml_packets(packets: &mut [Value]) -> Result<(), String> {
    let mut lookup = std::collections::HashMap::new();
    for p in packets.iter() {
        if let Some(id) = p.get("id").and_then(|v| v.as_str()) {
            lookup.insert(id.to_string(), p.clone());
        }
    }

    fn extract_cartographic_from_prop(prop: &Value) -> Result<[f64; 3], String> {
        let prop = if let Some(arr) = prop.as_array() {
            arr.first()
                .ok_or("empty reference property interval array")?
        } else {
            prop
        };
        if let Some(deg) = prop.get("cartographicDegrees") {
            let deg = if let Some(arr) = deg
                .as_array()
                .and_then(|a| a.first())
                .and_then(|f| f.get("cartographicDegrees"))
            {
                arr.as_array().ok_or("nested degrees array")?
            } else {
                deg.as_array().ok_or("degrees array")?
            };
            if deg.len() == 3 {
                return Ok([number(&deg[0])?, number(&deg[1])?, number(&deg[2])?]);
            } else if deg.len() >= 4 && deg.len().is_multiple_of(4) {
                return Ok([number(&deg[1])?, number(&deg[2])?, number(&deg[3])?]);
            }
        }
        if let Some(cart) = prop.get("cartesian") {
            let cart = if let Some(arr) = cart
                .as_array()
                .and_then(|a| a.first())
                .and_then(|f| f.get("cartesian"))
            {
                arr.as_array().ok_or("nested cartesian array")?
            } else {
                cart.as_array().ok_or("cartesian array")?
            };
            if cart.len() == 3 {
                let p = [number(&cart[0])?, number(&cart[1])?, number(&cart[2])?];
                let c = Cartographic::from_ecef(DVec3::from_array(p)).map_err(|e| e.to_string())?;
                return Ok([c.longitude.to_degrees(), c.latitude.to_degrees(), c.height]);
            } else if cart.len() >= 4 && cart.len().is_multiple_of(4) {
                let p = [number(&cart[1])?, number(&cart[2])?, number(&cart[3])?];
                let c = Cartographic::from_ecef(DVec3::from_array(p)).map_err(|e| e.to_string())?;
                return Ok([c.longitude.to_degrees(), c.latitude.to_degrees(), c.height]);
            }
        }
        Err("unsupported position reference format".into())
    }

    fn extract_samples_from_prop(prop: &Value) -> Result<Vec<Sample>, String> {
        let prop = if let Some(arr) = prop.as_array() {
            arr.first().ok_or("empty interval array in CZML reference")?
        } else {
            prop
        };
        let epoch = prop
            .get("epoch")
            .and_then(|v| v.as_str())
            .map(utc)
            .transpose()?
            .unwrap_or(0.0);
        let to_ecef = |p: [f64; 3], is_geo: bool, is_rad: bool| -> Result<[f64; 3], String> {
            if !is_geo {
                return Ok(p);
            }
            let deg = if is_rad {
                [p[0].to_degrees(), p[1].to_degrees(), p[2]]
            } else {
                p
            };
            let v = Cartographic::degrees(deg[0], deg[1], deg[2])
                .map_err(|e| e.to_string())?
                .to_ecef();
            Ok([v.x, v.y, v.z])
        };
        for (key, is_geo, is_rad) in [
            ("cartographicDegrees", true, false),
            ("cartographicRadians", true, true),
            ("cartesian", false, false),
        ] {
            if let Some(arr) = prop.get(key).and_then(|v| v.as_array()) {
                if arr.len() == 3 && prop.get("epoch").is_none() {
                    let pt = [number(&arr[0])?, number(&arr[1])?, number(&arr[2])?];
                    return Ok(vec![Sample {
                        time: 0.0,
                        cartesian: to_ecef(pt, is_geo, is_rad)?,
                    }]);
                }
                if arr.len() >= 4 && arr.len() % 4 == 0 {
                    let mut out = Vec::with_capacity(arr.len() / 4);
                    for chunk in arr.chunks_exact(4) {
                        let t = epoch + number(&chunk[0])?;
                        let pt = [number(&chunk[1])?, number(&chunk[2])?, number(&chunk[3])?];
                        out.push(Sample {
                            time: t,
                            cartesian: to_ecef(pt, is_geo, is_rad)?,
                        });
                    }
                    return Ok(out);
                }
            }
        }
        Ok(Vec::new())
    }

    fn resolve_node(
        v: &mut Value,
        lookup: &std::collections::HashMap<String, Value>,
        depth: usize,
    ) -> Result<(), String> {
        if depth > 16 {
            return Err("circular CZML reference detected".into());
        }
        if let Value::Object(map) = v {
            if let Some(ref_val) = map.get("reference").and_then(|r| r.as_str()) {
                let (target_id, prop_path) = ref_val
                    .split_once('#')
                    .ok_or_else(|| format!("invalid CZML reference syntax '{ref_val}'"))?;
                let target = lookup
                    .get(target_id)
                    .ok_or_else(|| format!("CZML reference target '{target_id}' not found"))?;
                let mut current = target;
                for part in prop_path.split('.') {
                    current = current.get(part).ok_or_else(|| {
                        format!("CZML reference property '{part}' in '{ref_val}' not found")
                    })?;
                }
                let mut resolved = current.clone();
                resolve_node(&mut resolved, lookup, depth + 1)?;
                *v = resolved;
                return Ok(());
            } else if let Some(refs) = map.get("references").and_then(|r| r.as_array()) {
                if !refs.is_empty() && refs.iter().all(|r| r.is_string()) {
                    let mut coords = Vec::new();
                    let mut all_samples = Vec::new();
                    for r in refs {
                        let ref_str = r.as_str().unwrap();
                        let (target_id, prop_path) = ref_str
                            .split_once('#')
                            .ok_or_else(|| format!("invalid CZML reference syntax '{ref_str}'"))?;
                        let target = lookup.get(target_id).ok_or_else(|| {
                            format!("CZML reference target '{target_id}' not found")
                        })?;
                        let mut current = target;
                        for part in prop_path.split('.') {
                            current = current.get(part).ok_or_else(|| {
                                format!("CZML reference property '{part}' in '{ref_str}' not found")
                            })?;
                        }
                        let pt = extract_cartographic_from_prop(current)?;
                        coords.extend_from_slice(&pt);
                        all_samples.push(extract_samples_from_prop(current)?);
                    }
                    if all_samples.iter().any(|s| s.len() > 1) {
                        *v = serde_json::json!({
                            "cartographicDegrees": coords,
                            "positionSamples": all_samples
                        });
                    } else {
                        *v = serde_json::json!({ "cartographicDegrees": coords });
                    }
                    return Ok(());
                } else if !refs.is_empty() && refs.iter().all(|r| r.is_array()) {
                    let mut hole_coords = Vec::new();
                    for hole in refs {
                        let hole_arr = hole.as_array().unwrap();
                        let mut coords = Vec::new();
                        for r in hole_arr {
                            let ref_str = r.as_str().ok_or("reference string in hole required")?;
                            let (target_id, prop_path) =
                                ref_str.split_once('#').ok_or_else(|| {
                                    format!("invalid CZML reference syntax '{ref_str}'")
                                })?;
                            let target = lookup.get(target_id).ok_or_else(|| {
                                format!("CZML reference target '{target_id}' not found")
                            })?;
                            let mut current = target;
                            for part in prop_path.split('.') {
                                current = current.get(part).ok_or_else(|| {
                                    format!(
                                        "CZML reference property '{part}' in '{ref_str}' not found"
                                    )
                                })?;
                            }
                            let pt = extract_cartographic_from_prop(current)?;
                            coords.extend_from_slice(&pt);
                        }
                        hole_coords.push(coords);
                    }
                    *v = serde_json::json!({ "cartographicDegrees": hole_coords });
                    return Ok(());
                }
            }
            for val in map.values_mut() {
                resolve_node(val, lookup, depth)?;
            }
        } else if let Value::Array(arr) = v {
            for val in arr.iter_mut() {
                resolve_node(val, lookup, depth)?;
            }
        }
        Ok(())
    }

    for p in packets.iter_mut() {
        resolve_node(p, &lookup, 0)?;
    }
    Ok(())
}
fn decode_screen_or_model_packet(
    packet: &Value,
    key: &str,
    entity_id: &str,
) -> Result<Entity, String> {
    let pos = packet.get("position").ok_or("position required")?;
    known(
        pos,
        &[
            "cartographicDegrees",
            "cartographicRadians",
            "cartesian",
            "epoch",
            "referenceFrame",
            "interpolationAlgorithm",
            "interpolationDegree",
        ],
    )?;
    if pos
        .get("referenceFrame")
        .is_some_and(|v| v != "FIXED" && v != "INERTIAL")
        || pos
            .get("interpolationAlgorithm")
            .is_some_and(|v| v != "LINEAR" && v != "LAGRANGE")
        || pos.get("interpolationDegree").is_some_and(|v| {
            number(v)
                .map(|n| !(1.0..=10.0).contains(&n))
                .unwrap_or(true)
        })
    {
        return Err("only FIXED/INERTIAL LINEAR/LAGRANGE position interpolation supported".into());
    }
    let radians = pos.get("cartographicRadians");
    if radians.is_some() && pos.get("cartographicDegrees").is_some() {
        return Err("one geographic position encoding required".into());
    }
    let geographic = pos.get("cartographicDegrees").or(radians);
    let cartesian = pos.get("cartesian");
    if geographic.is_some() == cartesian.is_some() {
        return Err("exactly one CZML position encoding required".into());
    }
    let a = geographic
        .or(cartesian)
        .unwrap()
        .as_array()
        .ok_or("position array")?;
    let mut samples = vec![];
    let mut position_degrees = None;
    if a.len() == 3 && pos.get("epoch").is_none() {
        let mut p = triple(&Value::Array(a.clone()))?;
        if radians.is_some() {
            p = radian_position(p)?;
        }
        if geographic.is_some() {
            position_degrees = Some(p);
        } else {
            let c = Cartographic::from_ecef(DVec3::from_array(p)).map_err(|e| e.to_string())?;
            position_degrees = Some([c.longitude.to_degrees(), c.latitude.to_degrees(), c.height]);
        }
    } else {
        if a.is_empty() || !a.len().is_multiple_of(4) || a.len() > 40000 {
            return Err("sampled position time,x,y,z tuples required".into());
        }
        let epoch = pos
            .get("epoch")
            .map(|v| utc(v.as_str().ok_or("epoch ISO date")?))
            .transpose()?;
        for v in a.as_chunks::<4>().0 {
            let time = if let Some(epoch) = epoch {
                epoch + number(&v[0])?
            } else {
                utc(v[0].as_str().ok_or("sample ISO time or epoch required")?)?
            };
            let mut p = [number(&v[1])?, number(&v[2])?, number(&v[3])?];
            if radians.is_some() {
                p = radian_position(p)?;
            }
            let p = if geographic.is_some() {
                Cartographic::degrees(p[0], p[1], p[2])
                    .map_err(|e| e.to_string())?
                    .to_ecef()
                    .to_array()
            } else {
                p
            };
            samples.push(Sample { time, cartesian: p });
        }
    }
    let g = &packet[key];
    let mut allowed = vec![
        "material",
        "show",
        "fill",
        "outline",
        "outlineColor",
        "outlineWidth",
        "zIndex",
        "heightReference",
    ];
    if matches!(key, "point" | "billboard" | "label") {
        allowed = vec![
            "show",
            "color",
            "distanceDisplayCondition",
            "scaleByDistance",
            "translucencyByDistance",
            "pixelOffsetScaleByDistance",
            "disableDepthTestDistance",
        ];
        if key != "point" {
            allowed.extend(["horizontalOrigin", "verticalOrigin"]);
            if key == "billboard" {
                allowed.extend(["rotation", "eyeOffset"]);
            }
        }
        if key == "label" {
            allowed.retain(|k| *k != "color");
        }
    }
    allowed.extend(match key {
        "point" => vec!["pixelSize", "outlineWidth", "outlineColor"],
        "label" => vec![
            "text",
            "font",
            "fillColor",
            "scale",
            "pixelOffset",
            "style",
            "showBackground",
            "backgroundColor",
            "backgroundPadding",
            "outlineColor",
            "outlineWidth",
        ],
        "billboard" => vec![
            "image",
            "width",
            "height",
            "scale",
            "pixelOffset",
            "sizeInMeters",
            "imageSubRegion",
            "heightReference",
        ],
        "box" => vec!["dimensions"],
        "ellipsoid" => vec![
            "radii",
            "innerRadii",
            "minimumClock",
            "maximumClock",
            "minimumCone",
            "maximumCone",
            "stackPartitions",
            "slicePartitions",
        ],
        "ellipse" => vec![
            "semiMajorAxis",
            "semiMinorAxis",
            "rotation",
            "stRotation",
            "height",
            "extrudedHeight",
        ],
        "model" => vec![
            "gltf",
            "scale",
            "minimumPixelSize",
            "maximumScale",
            "runAnimations",
            "nodeTransformations",
            "articulations",
            "colorBlendMode",
            "colorBlendAmount",
            "silhouetteColor",
            "silhouetteSize",
        ],
        _ => vec!["length", "topRadius", "bottomRadius"],
    });
    known(g, &allowed)?;
    let shape = match key {
        "label" => {
            let raw = &g["text"];
            let text = if raw.is_object() {
                known(raw, &["string"])?;
                raw["string"].as_str()
            } else {
                raw.as_str()
            }
            .ok_or("label text string required")?
            .to_owned();
            Shape::Label {
                appearance: crate::label_appearance::czml(g)?,
                text,
                font_size: g
                    .get("font")
                    .map(crate::label::css_font)
                    .transpose()?
                    .unwrap_or(30.),
                scale: g.get("scale").map(number).transpose()?.unwrap_or(1.),
                pixel_offset: screen_offset(g)?,
                font: None,
                show_background: None,
                background_color: None,
                outline_color: None,
                outline_width: None,
                style: None,
                fill_color: None,
            }
        }
        "point" => Shape::Point {
            pixel_size: g.get("pixelSize").map(number).transpose()?.unwrap_or(1.),
            outline_width: g.get("outlineWidth").map(number).transpose()?.unwrap_or(0.),
            outline_color: g
                .get("outlineColor")
                .map(crate::entity_material::rgba)
                .transpose()?
                .unwrap_or(outline_color()),
        },
        "billboard" => {
            let raw = &g["image"];
            let image = if raw.is_object() {
                known(raw, &["uri"])?;
                raw["uri"].as_str()
            } else {
                raw.as_str()
            }
            .ok_or("billboard image URI required")?
            .to_owned();
            let offset = screen_offset(g)?;
            let sub_region = if let Some(sub) = g.get("imageSubRegion") {
                if let Some(arr) = sub.as_array() {
                    if arr.len() == 4 {
                        Some([
                            number(&arr[0])?,
                            number(&arr[1])?,
                            number(&arr[2])?,
                            number(&arr[3])?,
                        ])
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };
            let hr = if let Some(hr_val) = g.get("heightReference") {
                Some(
                    serde_json::from_value::<HeightReference>(hr_val.clone())
                        .map_err(|e| e.to_string())?,
                )
            } else {
                None
            };
            Shape::Billboard {
                image,
                width: g.get("width").map(number).transpose()?,
                height: g.get("height").map(number).transpose()?,
                scale: g.get("scale").map(number).transpose()?.unwrap_or(1.),
                pixel_offset: offset,
                size_in_meters: g.get("sizeInMeters").map(boolean).transpose()?,
                image_sub_region: sub_region,
                height_reference: hr,
            }
        }
        "box" => {
            known(&g["dimensions"], &["cartesian"])?;
            Shape::Box {
                dimensions: triple(&g["dimensions"]["cartesian"])?,
                height_reference: None,
            }
        }
        "ellipsoid" => {
            known(&g["radii"], &["cartesian"])?;
            let in_r = if let Some(ir) = g.get("innerRadii") {
                known(ir, &["cartesian"])?;
                Some(triple(&ir["cartesian"])?)
            } else {
                None
            };
            Shape::Ellipsoid {
                radii: triple(&g["radii"]["cartesian"])?,
                inner_radii: in_r,
                minimum_clock: g.get("minimumClock").map(number).transpose()?,
                maximum_clock: g.get("maximumClock").map(number).transpose()?,
                minimum_cone: g.get("minimumCone").map(number).transpose()?,
                maximum_cone: g.get("maximumCone").map(number).transpose()?,
                stacks: g.get("stackPartitions").map(partitions).transpose()?,
                slices: g.get("slicePartitions").map(partitions).transpose()?,
                height_reference: None,
            }
        }
        "ellipse" => {
            if !samples.is_empty() {
                return Err("sampled ellipse center unsupported".into());
            }
            Shape::Ellipse {
                vertical_lines: None,
                height: Some(g.get("height").map(number).transpose()?.unwrap_or(0.)),
                semi_major: number(&g["semiMajorAxis"])?,
                semi_minor: number(&g["semiMinorAxis"])?,
                rotation: g.get("rotation").map(number).transpose()?.unwrap_or(0.),
                st_rotation: g.get("stRotation").map(number).transpose()?,
                extruded_height: g.get("extrudedHeight").map(number).transpose()?,
            }
        }
        "model" => {
            let raw = &g["gltf"];
            let uri = if raw.is_object() {
                known(raw, &["uri"])?;
                raw["uri"].as_str()
            } else {
                raw.as_str()
            }
            .ok_or("model gltf URI required")?
            .to_owned();
            Shape::Model {
                uri,
                scale: g.get("scale").map(number).transpose()?.unwrap_or(1.),
                minimum_pixel_size: g
                    .get("minimumPixelSize")
                    .map(number)
                    .transpose()?
                    .unwrap_or(0.),
                maximum_scale: g.get("maximumScale").map(number).transpose()?,
                run_animations: g.get("runAnimations").map(boolean).transpose()?,
                node_transformations: g.get("nodeTransformations").cloned(),
                articulations: g.get("articulations").cloned(),
                color_blend_mode: g
                    .get("colorBlendMode")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                color_blend_amount: g.get("colorBlendAmount").map(number).transpose()?,
                silhouette_color: g
                    .get("silhouetteColor")
                    .map(crate::entity_material::rgba)
                    .transpose()?,
                silhouette_size: g.get("silhouetteSize").map(number).transpose()?,
            }
        }
        _ => Shape::Cylinder {
            length: number(&g["length"])?,
            top_radius: number(&g["topRadius"])?,
            bottom_radius: number(&g["bottomRadius"])?,
            height_reference: None,
        },
    };
    let screen = shape.screen();
    let rgba = if screen {
        g.get(if key == "label" { "fillColor" } else { "color" })
            .map(crate::entity_material::rgba)
            .transpose()?
            .unwrap_or([1.; 4])
    } else {
        material_color(g)?
    };
    let orientation = if let Some(o) = packet.get("orientation") {
        if let Some(uq) = o.get("unitQuaternion") {
            let a = uq.as_array().ok_or("unitQuaternion array required")?;
            if a.len() == 4 {
                Some([
                    number(&a[0])?,
                    number(&a[1])?,
                    number(&a[2])?,
                    number(&a[3])?,
                ])
            } else {
                None
            }
        } else if let Some(a) = o.as_array() {
            if a.len() == 4 {
                Some([
                    number(&a[0])?,
                    number(&a[1])?,
                    number(&a[2])?,
                    number(&a[3])?,
                ])
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };
    let view_from = if let Some(vf) = packet.get("viewFrom") {
        if vf.is_object() && vf.get("cartesian").is_some() {
            Some(triple(&vf["cartesian"])?)
        } else {
            Some(triple(vf)?)
        }
    } else {
        None
    };
    let z_index = g
        .get("zIndex")
        .map(number)
        .transpose()?
        .map(|v| v as i32)
        .unwrap_or(0);
    Ok(Entity {
        id: entity_id.into(),
        show: graphics_show(g)?,
        name: packet
            .get("name")
            .map(|v| v.as_str().ok_or("entity name string"))
            .transpose()?
            .unwrap_or("")
            .into(),
        z_index,
        model_matrix: None,
        orientation,
        heading_pitch_roll: None,
        surface_appearance: None,
        position_degrees,
        samples,
        shape,
        screen: if screen {
            crate::screen_options::czml(g)?
        } else {
            Default::default()
        },
        fill: g.get("fill").map(boolean).transpose()?.unwrap_or(true),
        classification: false,
        outline: g.get("outline").map(boolean).transpose()?.unwrap_or(false),
        outline_color: g
            .get("outlineColor")
            .map(crate::entity_material::rgba)
            .transpose()?
            .unwrap_or(outline_color()),
        outline_width: if screen {
            1.
        } else if let Some(w) = g.get("outlineWidth") {
            let n = number(w)?;
            if !(1.0..=10.0).contains(&n) {
                return Err("outlineWidth between 1 and 10 required".into());
            }
            1.
        } else {
            1.
        },
        color: rgba,
        material: if screen {
            None
        } else {
            crate::entity_material::czml(g)?.1
        },
        availability: packet
            .get("availability")
            .map(|v| interval(v.as_str().ok_or("availability ISO interval")?))
            .transpose()?,
        distance_display_condition: g
            .get("distanceDisplayCondition")
            .map(|v| crate::screen_options::array(v, "distanceDisplayCondition"))
            .transpose()?,
        view_from,
        tracking_reference_frame: packet
            .get("trackingReferenceFrame")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        height_reference: g
            .get("heightReference")
            .and_then(|v| serde_json::from_value::<HeightReference>(v.clone()).ok()),
        properties: packet.get("properties").cloned().unwrap_or(Value::Null),
    })
}
pub fn czml(bytes: &[u8]) -> Result<(Vec<Entity>, crate::clock::Clock), String> {
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("CZML input limit".into());
    }
    let mut packets: Vec<Value> = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if packets.is_empty() || packets.len() > 257 {
        return Err("CZML document and <=256 entities required".into());
    }
    dereference_czml_packets(&mut packets)?;
    let doc = &packets[0];
    known(doc, &["id", "name", "version", "clock"])?;
    if doc["id"] != "document" || doc["version"] != "1.0" {
        return Err("CZML document version 1.0 required".into());
    }
    let mut clock = crate::clock::Clock::default();
    if let Some(c) = doc.get("clock") {
        known(
            c,
            &["interval", "currentTime", "multiplier", "range", "step"],
        )?;
        let [a, b] = interval(c["interval"].as_str().ok_or("clock interval required")?)?;
        clock.start_time = a;
        clock.stop_time = b;
        clock.current_time = c
            .get("currentTime")
            .map(|v| utc(v.as_str().ok_or("currentTime ISO date")?))
            .transpose()?
            .unwrap_or(a);
        if let Some(m) = c.get("multiplier") {
            clock.multiplier = number(m)?;
        }
        if let Some(r) = c.get("range") {
            clock.range = serde_json::from_value(r.clone()).map_err(|e| e.to_string())?;
        }
        if c.get("step")
            .is_some_and(|s| s != "SYSTEM_CLOCK_MULTIPLIER")
        {
            return Err("only SYSTEM_CLOCK_MULTIPLIER supported".into());
        }
        clock.validate()?;
    }
    let mut entities = vec![];
    for packet in &packets[1..] {
        known(
            packet,
            &[
                "id",
                "name",
                "description",
                "parent",
                "position",
                "orientation",
                "viewFrom",
                "trackingReferenceFrame",
                "availability",
                "box",
                "ellipsoid",
                "cylinder",
                "properties",
                "polygon",
                "polyline",
                "path",
                "corridor",
                "rectangle",
                "ellipse",
                "wall",
                "point",
                "billboard",
                "label",
                "polylineVolume",
                "model",
            ],
        )?;
        let shapes: Vec<_> = [
            "box",
            "ellipsoid",
            "cylinder",
            "polygon",
            "polyline",
            "path",
            "corridor",
            "rectangle",
            "ellipse",
            "wall",
            "point",
            "billboard",
            "label",
            "polylineVolume",
            "model",
        ]
        .into_iter()
        .filter(|s| packet.get(*s).is_some())
        .collect();
        if shapes.is_empty() {
            if packet.get("properties").is_some() || packet.get("position").is_some() {
                continue;
            }
            return Err("one supported geometry required".into());
        }
        let id_str = packet["id"].as_str().ok_or("entity id required")?;
        if shapes.len() == 1 {
            let key = shapes[0];
            if key == "polyline" {
                let mut entity = crate::wide_polyline::czml(packet)?;
                if let Some(zi) = packet["polyline"].get("zIndex") {
                    entity.z_index = number(zi)? as i32;
                }
                entities.push(entity);
            } else if key == "path" {
                entities.push(crate::wide_polyline::path_czml(packet)?);
            } else if matches!(
                key,
                "polygon" | "rectangle" | "wall" | "corridor" | "polylineVolume"
            ) {
                if packet.get("position").is_some() {
                    return Err("geographic CZML geometry uses graphics.positions/coordinates; extra entity position is unsupported".into());
                }
                entities.push(geographic_packet(packet, key)?);
            } else {
                entities.push(decode_screen_or_model_packet(packet, key, id_str)?);
            }
        } else if packet.get("billboard").is_some()
            && packet.get("path").is_some()
            && shapes.len() == 2
        {
            entities.push(decode_screen_or_model_packet(packet, "billboard", id_str)?);
            entities.push(crate::wide_polyline::path_czml(packet)?);
        } else if packet.get("model").is_some() && packet.get("path").is_some() && shapes.len() == 2
        {
            entities.push(decode_screen_or_model_packet(packet, "model", id_str)?);
            entities.push(crate::wide_polyline::path_czml(packet)?);
        } else if packet.get("point").is_some()
            && packet.get("label").is_some()
            && packet.get("path").is_some()
            && shapes.len() == 3
        {
            entities.push(decode_screen_or_model_packet(packet, "point", id_str)?);
            entities.push(decode_screen_or_model_packet(
                packet,
                "label",
                &format!("{id_str}-label"),
            )?);
            entities.push(crate::wide_polyline::path_czml(packet)?);
        } else if packet.get("billboard").is_some()
            && packet.get("label").is_some()
            && packet.get("path").is_some()
            && shapes.len() == 3
        {
            entities.push(decode_screen_or_model_packet(packet, "billboard", id_str)?);
            entities.push(decode_screen_or_model_packet(
                packet,
                "label",
                &format!("{id_str}-label"),
            )?);
            entities.push(crate::wide_polyline::path_czml(packet)?);
        } else if packet.get("model").is_some()
            && packet.get("label").is_some()
            && packet.get("path").is_some()
            && shapes.len() == 3
        {
            entities.push(decode_screen_or_model_packet(packet, "model", id_str)?);
            entities.push(decode_screen_or_model_packet(
                packet,
                "label",
                &format!("{id_str}-label"),
            )?);
            entities.push(crate::wide_polyline::path_czml(packet)?);
        } else if packet.get("billboard").is_some()
            && packet.get("label").is_some()
            && shapes.len() == 2
        {
            entities.push(decode_screen_or_model_packet(packet, "billboard", id_str)?);
            entities.push(decode_screen_or_model_packet(
                packet,
                "label",
                &format!("{id_str}-label"),
            )?);
        } else if packet.get("polygon").is_some()
            && packet.get("label").is_some()
            && shapes.len() == 2
        {
            entities.push(geographic_packet(packet, "polygon")?);
            entities.push(decode_screen_or_model_packet(
                packet,
                "label",
                &format!("{id_str}-label"),
            )?);
        } else {
            return Err("one supported geometry required".into());
        }
    }
    validate_collection(&entities)?;
    if doc.get("clock").is_none() {
        let ranges: Vec<_> = entities.iter().filter_map(|e| e.availability).collect();
        if !ranges.is_empty() {
            clock.start_time = ranges.iter().map(|v| v[0]).fold(f64::INFINITY, f64::min);
            clock.stop_time = ranges
                .iter()
                .map(|v| v[1])
                .fold(f64::NEG_INFINITY, f64::max);
            clock.current_time = clock.start_time;
            clock.multiplier = (clock.stop_time - clock.start_time) / 120.;
            clock.validate()?;
        }
    }
    Ok((entities, clock))
}
fn radian_position(p: [f64; 3]) -> Result<[f64; 3], String> {
    if p.iter().any(|v| !v.is_finite())
        || p[0].abs() > 10000.
        || p[1].abs() > 10000.
        || p[2].abs() > 1e8
    {
        return Err("bounded cartographic radians required".into());
    }
    let (sl, cl) = p[0].sin_cos();
    let (sf, cf) = p[1].sin_cos();
    let e2 = (1. / 298.257223563) * (2. - 1. / 298.257223563);
    let n = 6378137. / (1. - e2 * sf * sf).sqrt();
    let c = Cartographic::from_ecef(DVec3::new(
        (n + p[2]) * cf * cl,
        (n + p[2]) * cf * sl,
        (n * (1. - e2) + p[2]) * sf,
    ))
    .map_err(|e| e.to_string())?;
    Ok([c.longitude.to_degrees(), c.latitude.to_degrees(), c.height])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn motion_geometry_and_validation() {
        let e = Entity {
            id: "x".into(),
            show: true,
            name: "".into(),
            model_matrix: None,
            orientation: None,
        heading_pitch_roll: None,
            surface_appearance: None,
            position_degrees: None,
            z_index: 0,
            samples: vec![
                Sample {
                    time: 0.,
                    cartesian: [6378137., 0., 100.],
                },
                Sample {
                    time: 10.,
                    cartesian: [6378137., 100., 100.],
                },
            ],
            fill: true,
            classification: false,
            outline: false,
            outline_color: outline_color(),
            outline_width: 1.,
            screen: Default::default(),
            shape: Shape::Box {
                dimensions: [10., 20., 30.],
                height_reference: None,
            },
            color: color(),
            material: None,
            availability: None,
            distance_display_condition: None,
            view_from: None,
            tracking_reference_frame: None,
            height_reference: None,
            properties: Value::Null,
        };
        assert_eq!(e.position(5.).unwrap().y, 50.);
        assert!(e.position(-1.).is_none());
        let p = e.primitive().unwrap();
        assert_eq!(p.indices.len(), 36);
        assert!(p
            .vertices
            .iter()
            .all(|v| DVec3::from_array(v.normal.map(f64::from)).length() > 0.99));
        let mut invalid = e;
        invalid.samples[1].time = 0.;
        assert!(invalid.primitive().is_err());
    }
    #[test]
    fn czml_subset_and_rejection() {
        let v = json!([{"id":"document","version":"1.0","clock":{"interval":"2026-01-01T00:00:00Z/2026-01-01T00:01:00Z"}},{"id":"box","position":{"epoch":"2026-01-01T00:00:00Z","cartographicDegrees":[0,179,0,1000,60,-179,0,1000]},"box":{"dimensions":{"cartesian":[10,10,10]}}}]);
        let (e, c) = czml(&serde_json::to_vec(&v).unwrap()).unwrap();
        assert!(e[0].position(c.current_time + 30.).unwrap().x < -6e6);
        let mut bad = v;
        bad[1]["label"] = json!({"text":"a second geometry"});
        assert!(czml(&serde_json::to_vec(&bad).unwrap())
            .unwrap_err()
            .contains("one supported geometry"));
    }
    #[test]
    fn invalid_alpha_and_leap_seconds() {
        assert!(utc("2016-12-31T23:59:60Z").is_err());
        assert!(decode(br#"[{"id":"x","positionDegrees":[0,0,0],"shape":{"type":"box","dimensions":[1,1,1]},"color":[1,1,1,1.5]}]"#).is_err());
    }
    #[test]
    fn batch30_rectangle_zindex_volumes_all_four_cases() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Rectangle entities
        let rect_data = std::fs::read(base.join("rectangle.json")).unwrap();
        let rect_base = url::Url::from_file_path(base.join("rectangle.json")).unwrap();
        let rect_hydrated = crate::entity_resources::hydrate(&rect_data, &rect_base, |u, _| {
            std::fs::read(u.to_file_path().unwrap()).map_err(|e| e.to_string())
        })
        .unwrap();
        let rect_entities = decode(&rect_hydrated).unwrap();
        assert_eq!(rect_entities.len(), 3);
        for e in &rect_entities {
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
            assert!(!prim.indices.is_empty());
            if e.outline {
                let out = crate::outline::primitive(e).unwrap().unwrap();
                assert!(!out.vertices.is_empty());
                assert!(!out.indices.is_empty());
            }
        }

        // 2. Z-indexing geometry
        let zindex_data = std::fs::read(base.join("z-indexing-geometry.json")).unwrap();
        let zindex_base = url::Url::from_file_path(base.join("z-indexing-geometry.json")).unwrap();
        let zindex_hydrated =
            crate::entity_resources::hydrate(&zindex_data, &zindex_base, |u, _| {
                std::fs::read(u.to_file_path().unwrap()).map_err(|e| e.to_string())
            })
            .unwrap();
        let zindex_entities = decode(&zindex_hydrated).unwrap();
        assert_eq!(zindex_entities.len(), 7);
        assert_eq!(zindex_entities[0].z_index, 1);
        assert_eq!(zindex_entities[1].z_index, 2);
        assert_eq!(zindex_entities[2].z_index, 3);
        assert_eq!(zindex_entities[3].z_index, 3);
        assert_eq!(zindex_entities[4].z_index, 2);
        assert_eq!(zindex_entities[5].z_index, 1);
        assert_eq!(zindex_entities[6].z_index, 2);
        for e in &zindex_entities {
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
            assert!(!prim.indices.is_empty());
        }

        // 3. CZML zIndex
        let czml_data = std::fs::read(base.join("czml-zindex.czml")).unwrap();
        let (czml_entities, _) = czml(&czml_data).unwrap();
        assert_eq!(czml_entities.len(), 4);
        assert_eq!(czml_entities[0].z_index, 3);
        assert_eq!(czml_entities[1].z_index, 3);
        assert_eq!(czml_entities[2].z_index, 1);
        assert_eq!(czml_entities[3].z_index, 2);
        for e in &czml_entities {
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
            assert!(!prim.indices.is_empty());
        }

        // 4. Volumes Dev primitives
        let vol_data = std::fs::read(base.join("volumes-dev.primitive.json")).unwrap();
        let vol_entities = crate::primitive_instances::decode(&vol_data).unwrap();
        assert_eq!(vol_entities.len(), 2);
        assert_eq!(vol_entities[0].id, "primitive-0");
        assert_eq!(vol_entities[1].id, "primitive-1");
        assert!(matches!(
            vol_entities[0].material,
            Some(crate::entity_material::SurfaceMaterial::RimLighting { .. })
        ));
        assert!(matches!(
            vol_entities[1].material,
            Some(crate::entity_material::SurfaceMaterial::Stripe { .. })
        ));
        for e in &vol_entities {
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
            assert!(!prim.indices.is_empty());
        }
    }
    #[test]
    fn batch31_geometry_offset_czml_properties_all_four_cases() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Geometry offset attribute dev
        let offset_rect_data =
            std::fs::read(base.join("geometry-offset-attribute-dev.primitive.json")).unwrap();
        let offset_rect_entities = crate::primitive_instances::decode(&offset_rect_data).unwrap();
        assert_eq!(offset_rect_entities.len(), 6);
        for e in &offset_rect_entities {
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
            assert!(!prim.indices.is_empty());
            if e.outline {
                let out = crate::outline::primitive(e).unwrap().unwrap();
                assert!(!out.vertices.is_empty());
                assert!(!out.indices.is_empty());
            }
        }
        if let Shape::Rectangle {
            extruded_height, ..
        } = &offset_rect_entities[0].shape
        {
            assert!((extruded_height.unwrap() - 130000.0).abs() < 1e-3);
        } else {
            panic!("expected rectangle");
        }

        // 2. Geometry offset attribute box cylinder ellipsoid dev
        let offset_local_data = std::fs::read(
            base.join("geometry-offset-attribute-box-cylinder-ellipsoid-dev.primitive.json"),
        )
        .unwrap();
        let offset_local_entities = crate::primitive_instances::decode(&offset_local_data).unwrap();
        assert_eq!(offset_local_entities.len(), 6);
        for e in &offset_local_entities {
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
            assert!(!prim.indices.is_empty());
            assert!(e.model_matrix.is_some());
        }

        // 3. CZML polygon intervals and availability
        let poly_intervals_data =
            std::fs::read(base.join("czml-polygon-intervals-availability.czml")).unwrap();
        let (poly_entities, poly_clock) = czml(&poly_intervals_data).unwrap();
        assert_eq!(poly_entities.len(), 3);
        assert_eq!(poly_clock.multiplier, 900.0);
        assert_eq!(poly_entities[0].id, "dynamicPolygon");
        assert_eq!(poly_entities[1].id, "california");
        assert_eq!(poly_entities[2].id, "pennsylvania");
        assert!(poly_entities[1].availability.is_some());
        assert!(poly_entities[2].availability.is_some());
        for e in &poly_entities {
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
            assert!(!prim.indices.is_empty());
        }

        // 4. CZML custom properties
        let custom_prop_data = std::fs::read(base.join("czml-custom-properties.czml")).unwrap();
        let (prop_entities, prop_clock) = czml(&custom_prop_data).unwrap();
        assert_eq!(prop_entities.len(), 1);
        assert_eq!(prop_entities[0].id, "colorado");
        assert_eq!(prop_clock.multiplier, 500000000.0);
        let prim = prop_entities[0].primitive().unwrap();
        assert!(!prim.vertices.is_empty());
        assert!(!prim.indices.is_empty());
    }

    #[test]
    fn batch33_czml_billboard_label_height_reference_path_reference_properties() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. czml-billboard-and-label
        let raw = std::fs::read(base.join("czml-billboard-and-label.czml")).unwrap();
        let (entities, _) = czml(&raw).unwrap();
        assert_eq!(entities.len(), 2);
        assert_eq!(entities[0].id, "some-unique-id");
        assert!(matches!(entities[0].shape, Shape::Billboard { .. }));
        assert_eq!(entities[1].id, "some-unique-id-label");
        assert!(matches!(entities[1].shape, Shape::Label { .. }));
        for e in &entities {
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
        }

        // 2. geometry-height-reference
        let raw = std::fs::read(base.join("geometry-height-reference.json")).unwrap();
        let entities = decode(&raw).unwrap();
        assert_eq!(entities.len(), 16);
        for e in &entities {
            if let Shape::Polygon {
                height_reference,
                extruded_height_reference,
                ..
            } = &e.shape
            {
                assert_eq!(*height_reference, Some(HeightReference::RelativeToGround));
                assert_eq!(
                    *extruded_height_reference,
                    Some(HeightReference::ClampToGround)
                );
            } else {
                panic!("expected polygon");
            }
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
        }

        // 3. czml-path
        let raw = std::fs::read(base.join("czml-path.czml")).unwrap();
        let (entities, clock) = czml(&raw).unwrap();
        assert_eq!(entities.len(), 2);
        assert_eq!(entities[0].id, "path");
        assert!(matches!(entities[0].shape, Shape::Billboard { .. }));
        assert_eq!(entities[0].samples.len(), 1790);
        assert_eq!(entities[1].id, "path-lead-trail");
        assert!(matches!(entities[1].shape, Shape::WidePolyline { .. }));
        assert_eq!(clock.multiplier, 10.0);
        for e in &entities {
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
        }

        // 4. czml-reference-properties
        let raw = std::fs::read(base.join("czml-reference-properties.czml")).unwrap();
        let (entities, _) = czml(&raw).unwrap();
        assert_eq!(entities.len(), 4);
        assert_eq!(entities[0].id, "fillColor-reference");
        assert!(matches!(entities[0].shape, Shape::Billboard { .. }));
        assert_eq!(entities[1].id, "fillColor-reference-label");
        assert!(matches!(entities[1].shape, Shape::Label { .. }));
        assert_eq!(entities[2].id, "polygon");
        assert!(matches!(entities[2].shape, Shape::Polygon { .. }));
        assert_eq!(entities[2].color, [150. / 255., 0., 150. / 255., 1.]);
        assert_eq!(entities[3].id, "polygon-label");
        assert!(matches!(entities[3].shape, Shape::Label { .. }));
        for e in &entities {
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
        }
    }

    #[test]
    fn batch35_czml_model_and_billboard_contracts() {
        let czml_model = serde_json::json!([
            {
                "id": "document",
                "name": "CZML Model",
                "version": "1.0"
            },
            {
                "id": "aircraft model",
                "name": "Cesium Air",
                "position": {
                    "cartographicDegrees": [-77.0, 37.0, 10000.0]
                },
                "model": {
                    "gltf": "../../SampleData/models/CesiumAir/Cesium_Air.glb",
                    "scale": 2.0,
                    "minimumPixelSize": 128.0
                }
            }
        ]);
        let raw = serde_json::to_vec(&czml_model).unwrap();
        let (entities, _) = czml(&raw).unwrap();
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].id, "aircraft model");
        assert_eq!(entities[0].name, "Cesium Air");
        assert_eq!(entities[0].position_degrees, Some([-77.0, 37.0, 10000.0]));
        if let Shape::Model {
            uri,
            scale,
            minimum_pixel_size,
            maximum_scale,
            ..
        } = &entities[0].shape
        {
            assert_eq!(uri, "../../SampleData/models/CesiumAir/Cesium_Air.glb");
            assert_eq!(*scale, 2.0);
            assert_eq!(*minimum_pixel_size, 128.0);
            assert_eq!(*maximum_scale, None);
        } else {
            panic!("expected Shape::Model");
        }
        let prim = entities[0].primitive().unwrap();
        assert_eq!(prim.vertices.len(), 36);
        assert_eq!(prim.indices.len(), 36);

        // Also verify Shape::Billboard with full screen options
        let bb_json = serde_json::json!([
            {
                "id": "bb-1",
                "show": true,
                "name": "test billboard",
                "positionDegrees": [-75.59777, 40.03883, 0.0],
                "shape": {
                    "type": "billboard",
                    "image": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==",
                    "width": 100.0,
                    "height": 25.0,
                    "scale": 2.0,
                    "pixelOffset": [0.0, -50.0]
                },
                "screen": {
                    "horizontalOrigin": "CENTER",
                    "verticalOrigin": "BOTTOM",
                    "rotation": std::f64::consts::FRAC_PI_4,
                    "eyeOffset": [0.0, 0.0, 0.0]
                },
                "fill": true,
                "outline": false,
                "outlineColor": [0.0, 0.0, 0.0, 1.0],
                "outlineWidth": 1.0,
                "color": [0.0, 1.0, 0.0, 1.0]
            }
        ]);
        let bb_raw = serde_json::to_vec(&bb_json).unwrap();
        let bb_entities = decode(&bb_raw).unwrap();
        assert_eq!(bb_entities.len(), 1);
        let prim = bb_entities[0].primitive().unwrap();
        assert_eq!(prim.vertices.len(), 4);
    }

    #[test]
    fn batch36_labels_models_transformations_articulations() {
        let czml_transformations = serde_json::json!([
            {
                "id": "document",
                "name": "CZML Model",
                "version": "1.0",
                "clock": {
                    "interval": "2015-01-01T12:00:00Z/2015-01-01T12:00:20Z",
                    "currentTime": "2015-01-01T12:00:00Z",
                    "multiplier": 20.0
                }
            },
            {
                "id": "model",
                "position": {
                    "cartographicDegrees": [-77.0, 37.0, 100000.0]
                },
                "viewFrom": {
                    "cartesian": [4.3, 0.1, 2.6]
                },
                "model": {
                    "gltf": "../../SampleData/models/CesiumMan/Cesium_Man.glb",
                    "runAnimations": false,
                    "nodeTransformations": {
                        "Skeleton_arm_joint_L__3_": {
                            "rotation": {
                                "unitQuaternion": [0.0, 0.0, 0.0, 1.0]
                            }
                        }
                    }
                }
            }
        ]);
        let raw = serde_json::to_vec(&czml_transformations).unwrap();
        let (entities, clock) = czml(&raw).unwrap();
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].id, "model");
        assert_eq!(entities[0].view_from, Some([4.3, 0.1, 2.6]));
        assert_eq!(clock.multiplier, 20.0);
        if let Shape::Model {
            uri,
            run_animations,
            node_transformations,
            ..
        } = &entities[0].shape
        {
            assert_eq!(uri, "../../SampleData/models/CesiumMan/Cesium_Man.glb");
            assert_eq!(*run_animations, Some(false));
            assert!(node_transformations.is_some());
        } else {
            panic!("expected Shape::Model");
        }

        let czml_articulations = serde_json::json!([
            {
                "id": "document",
                "name": "CZML Model",
                "version": "1.0",
                "clock": {
                    "interval": "2019-06-01T16:00:00Z/2019-06-01T16:10:00Z",
                    "currentTime": "2019-06-01T16:00:00Z",
                    "multiplier": 60.0,
                    "range": "LOOP_STOP",
                    "step": "SYSTEM_CLOCK_MULTIPLIER"
                }
            },
            {
                "id": "test model",
                "name": "Cesium Air",
                "position": {
                    "cartographicDegrees": [-77.0, 37.0, 10000.0]
                },
                "model": {
                    "gltf": "https://cesium.com/public/SandcastleSampleData/launchvehicle.glb",
                    "scale": 2.0,
                    "minimumPixelSize": 128.0,
                    "runAnimations": false,
                    "articulations": {
                        "Fairing Open": {
                            "epoch": "2019-06-01T16:00:00Z",
                            "number": [0, 0, 600, 120]
                        }
                    }
                }
            }
        ]);
        let raw_art = serde_json::to_vec(&czml_articulations).unwrap();
        let (art_entities, art_clock) = czml(&raw_art).unwrap();
        assert_eq!(art_entities.len(), 1);
        assert_eq!(art_entities[0].id, "test model");
        assert_eq!(art_clock.range, crate::clock::Range::LoopStop);
        if let Shape::Model {
            scale,
            minimum_pixel_size,
            articulations,
            ..
        } = &art_entities[0].shape
        {
            assert_eq!(*scale, 2.0);
            assert_eq!(*minimum_pixel_size, 128.0);
            assert!(articulations.is_some());
        } else {
            panic!("expected Shape::Model");
        }

        // Verify Model entity orientation
        let model_entity = Entity {
            id: "oriented-model".into(),
            show: true,
            name: "test".into(),
            position_degrees: Some([-123.0744619, 44.0503706, 5000.0]),
            z_index: 0,
            model_matrix: None,
            orientation: Some([
                0.0,
                0.0,
                std::f64::consts::FRAC_1_SQRT_2,
                std::f64::consts::FRAC_1_SQRT_2,
            ]),
            heading_pitch_roll: None,
            surface_appearance: None,
            samples: vec![],
            shape: Shape::Model {
                uri: "model.glb".into(),
                scale: 1.0,
                minimum_pixel_size: 128.0,
                maximum_scale: Some(20000.0),
                run_animations: None,
                node_transformations: None,
                articulations: None,
                color_blend_mode: None,
                color_blend_amount: None,
                silhouette_color: None,
                silhouette_size: None,
            },
            screen: Default::default(),
            fill: true,
            classification: false,
            outline: false,
            outline_color: outline_color(),
            outline_width: 1.0,
            color: color(),
            material: None,
            availability: None,
            distance_display_condition: None,
            view_from: None,
            tracking_reference_frame: None,
            height_reference: None,
            properties: Value::Null,
        };
        let m = model_entity.model(0.0).unwrap();
        assert!(m.is_finite());
    }

    #[test]
    fn batch37_models_coloring_dev_labels_billboards_contracts() {
        // 1. Model entity with coloring, blending, and silhouettes
        let coloring_json = serde_json::json!([
            {
                "id": "model-colored",
                "show": true,
                "name": "colored aircraft",
                "positionDegrees": [-123.0744619, 44.0503706, 5000.0],
                "shape": {
                    "type": "model",
                    "uri": "../../SampleData/models/CesiumAir/Cesium_Air.glb",
                    "minimumPixelSize": 128.0,
                    "maximumScale": 20000.0,
                    "colorBlendMode": "Highlight",
                    "colorBlendAmount": 0.5,
                    "silhouetteColor": [1.0, 0.0, 0.0, 1.0],
                    "silhouetteSize": 2.0
                },
                "color": [1.0, 0.0, 0.0, 1.0]
            }
        ]);
        let entities = decode(&serde_json::to_vec(&coloring_json).unwrap()).unwrap();
        assert_eq!(entities.len(), 1);
        if let Shape::Model {
            color_blend_mode,
            color_blend_amount,
            silhouette_color,
            silhouette_size,
            ..
        } = &entities[0].shape
        {
            assert_eq!(color_blend_mode.as_deref(), Some("Highlight"));
            assert_eq!(*color_blend_amount, Some(0.5));
            assert_eq!(*silhouette_color, Some([1.0, 0.0, 0.0, 1.0]));
            assert_eq!(*silhouette_size, Some(2.0));
        } else {
            panic!("expected Shape::Model");
        }
        let prim = entities[0].primitive().unwrap();
        assert_eq!(prim.vertices.len(), 36);

        // 2. Billboard with imageSubRegion and sizeInMeters
        let bb_json = serde_json::json!([
            {
                "id": "bb-marker",
                "show": true,
                "name": "marker",
                "positionDegrees": [-75.59777, 40.03883, 0.0],
                "shape": {
                    "type": "billboard",
                    "image": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==",
                    "sizeInMeters": true,
                    "imageSubRegion": [49.0, 43.0, 18.0, 18.0]
                }
            }
        ]);
        let bb_entities = decode(&serde_json::to_vec(&bb_json).unwrap()).unwrap();
        assert_eq!(bb_entities.len(), 1);
        if let Shape::Billboard {
            size_in_meters,
            image_sub_region,
            ..
        } = &bb_entities[0].shape
        {
            assert_eq!(*size_in_meters, Some(true));
            assert_eq!(*image_sub_region, Some([49.0, 43.0, 18.0, 18.0]));
        } else {
            panic!("expected Shape::Billboard");
        }
        let bb_prim = bb_entities[0].primitive().unwrap();
        assert_eq!(bb_prim.vertices.len(), 4);

        // 3. Label with styled font, background, and outline
        let label_json = serde_json::json!([
            {
                "id": "label-styled",
                "show": true,
                "name": "styled label",
                "positionDegrees": [-75.1641667, 39.9522222, 0.0],
                "shape": {
                    "type": "label",
                    "text": "Philadelphia",
                    "font": "24px sans-serif",
                    "showBackground": true,
                    "backgroundColor": [0.2, 0.2, 0.2, 0.8],
                    "outlineColor": [0.0, 0.0, 0.0, 1.0],
                    "outlineWidth": 2.0,
                    "style": "FILL_AND_OUTLINE",
                    "fillColor": [0.6, 0.9, 1.0, 1.0]
                }
            }
        ]);
        let label_entities = decode(&serde_json::to_vec(&label_json).unwrap()).unwrap();
        assert_eq!(label_entities.len(), 1);
        let label_prim = label_entities[0].primitive().unwrap();
        assert_eq!(label_prim.vertices.len(), 4);
    }

    #[test]
    fn batch38_models_articulations_node_explorer_headingpitchroll_tracking() {
        // 1. CZML with Satellite/ISS (billboard + label + path) and CesiumDrone (model + path)
        let tracking_czml = serde_json::json!([
            {
                "id": "document",
                "name": "tracking",
                "version": "1.0",
                "clock": {
                    "interval": "2012-03-15T10:00:00Z/2012-03-16T10:00:00Z",
                    "currentTime": "2012-03-15T10:00:00Z",
                    "range": "LOOP_STOP"
                }
            },
            {
                "id": "Satellite/ISS",
                "name": "ISS",
                "availability": "2012-03-15T10:00:00Z/2012-03-16T10:00:00Z",
                "trackingReferenceFrame": "INERTIAL",
                "billboard": {
                    "image": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==",
                    "scale": 1.5,
                    "show": true
                },
                "label": {
                    "fillColor": { "rgba": [255, 0, 255, 255] },
                    "font": "11pt Lucida Console",
                    "text": "ISS",
                    "show": true
                },
                "path": {
                    "material": { "solidColor": { "color": { "rgba": [255, 0, 255, 255] } } },
                    "width": 1.0,
                    "show": true
                },
                "position": {
                    "referenceFrame": "INERTIAL",
                    "interpolationAlgorithm": "LAGRANGE",
                    "interpolationDegree": 5.0,
                    "epoch": "2012-03-15T10:00:00Z",
                    "cartesian": [
                        0.0, 6791000.0, 0.0, 0.0,
                        60.0, 6790000.0, 1000.0, 500.0
                    ]
                }
            },
            {
                "id": "CesiumDrone",
                "name": "Drone",
                "availability": "2012-03-15T10:00:00Z/2012-03-16T10:00:00Z",
                "viewFrom": { "cartesian": [-50.0, 0.0, 5.0] },
                "model": {
                    "gltf": "../../SampleData/models/CesiumDrone/CesiumDrone.glb",
                    "minimumPixelSize": 64.0,
                    "maximumScale": 20000.0
                },
                "path": {
                    "material": { "solidColor": { "color": { "rgba": [255, 255, 0, 255] } } },
                    "width": 2.0,
                    "show": true
                },
                "position": {
                    "interpolationAlgorithm": "LINEAR",
                    "epoch": "2012-03-15T10:00:00Z",
                    "cartesian": [
                        0.0, 6378137.0, 0.0, 100.0,
                        60.0, 6378137.0, 100.0, 100.0
                    ]
                }
            }
        ]);

        let (entities, clock) = czml(&serde_json::to_vec(&tracking_czml).unwrap()).unwrap();
        // 3 entities from Satellite/ISS (billboard, label, path) + 2 from CesiumDrone (model, path) = 5
        assert_eq!(entities.len(), 5);
        assert_eq!(clock.range, crate::clock::Range::LoopStop);

        let iss_bb = entities.iter().find(|e| e.id == "Satellite/ISS").unwrap();
        assert_eq!(iss_bb.tracking_reference_frame.as_deref(), Some("INERTIAL"));
        assert!(matches!(iss_bb.shape, Shape::Billboard { .. }));

        let iss_label = entities
            .iter()
            .find(|e| e.id == "Satellite/ISS-label")
            .unwrap();
        assert!(matches!(iss_label.shape, Shape::Label { .. }));

        let iss_path = entities
            .iter()
            .find(|e| e.id == "Satellite/ISS-lead-trail")
            .unwrap();
        assert!(matches!(iss_path.shape, Shape::WidePolyline { .. }));

        let drone_model = entities.iter().find(|e| e.id == "CesiumDrone").unwrap();
        assert_eq!(drone_model.view_from, Some([-50.0, 0.0, 5.0]));
        assert!(matches!(drone_model.shape, Shape::Model { .. }));

        let drone_path = entities
            .iter()
            .find(|e| e.id == "CesiumDrone-lead-trail")
            .unwrap();
        assert!(matches!(drone_path.shape, Shape::WidePolyline { .. }));

        // 2. HeadingPitchRoll entity with model and orientation
        let hpr_entity = Entity {
            id: "hpr-plane".into(),
            show: true,
            name: "Cesium Air".into(),
            position_degrees: Some([-123.0744619, 44.0503706, 5000.0]),
            z_index: 0,
            model_matrix: None,
            orientation: Some([0.0, 0.0, 0.3826834323650898, 0.9238795325112867]),
            heading_pitch_roll: None,
            surface_appearance: None,
            samples: vec![],
            shape: Shape::Model {
                uri: "../../SampleData/models/CesiumAir/Cesium_Air.glb".into(),
                scale: 1.0,
                minimum_pixel_size: 128.0,
                maximum_scale: None,
                run_animations: Some(true),
                node_transformations: None,
                articulations: None,
                color_blend_mode: None,
                color_blend_amount: None,
                silhouette_color: None,
                silhouette_size: None,
            },
            screen: Default::default(),
            fill: true,
            classification: false,
            outline: false,
            outline_color: outline_color(),
            outline_width: 1.0,
            color: color(),
            material: None,
            availability: None,
            distance_display_condition: None,
            view_from: None,
            tracking_reference_frame: None,
            height_reference: None,
            properties: Value::Null,
        };
        hpr_entity.validate().unwrap();
        let m = hpr_entity.model(0.0).unwrap();
        assert!(m.is_finite());
    }

    #[test]
    fn batch39_billboard_clamptoground_datasource_ordering_display_conditions() {
        // 1. Billboard with heightReference (CLAMP_TO_GROUND, RELATIVE_TO_GROUND, NONE)
        let bb_json = serde_json::json!([
            {
                "id": "bb-clamped",
                "positionDegrees": [-79.366258, 38.834614, 0.0],
                "shape": {
                    "type": "billboard",
                    "image": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==",
                    "width": 32.0,
                    "height": 32.0,
                    "scale": 1.0,
                    "pixelOffset": [0.0, 0.0],
                    "heightReference": "CLAMP_TO_GROUND"
                },
                "screen": {
                    "horizontalOrigin": "CENTER",
                    "verticalOrigin": "CENTER"
                },
                "fill": true,
                "outline": false,
                "outlineColor": [0.0, 0.0, 0.0, 1.0],
                "outlineWidth": 1.0,
                "color": [1.0, 1.0, 1.0, 1.0]
            },
            {
                "id": "bb-relative",
                "positionDegrees": [-79.366258, 38.834614, 1000.0],
                "shape": {
                    "type": "billboard",
                    "image": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==",
                    "width": 64.0,
                    "height": 64.0,
                    "scale": 0.7,
                    "pixelOffset": [0.0, 0.0],
                    "heightReference": "RELATIVE_TO_GROUND"
                },
                "screen": {
                    "horizontalOrigin": "CENTER",
                    "verticalOrigin": "CENTER"
                },
                "fill": true,
                "outline": false,
                "outlineColor": [0.0, 0.0, 0.0, 1.0],
                "outlineWidth": 1.0,
                "color": [1.0, 1.0, 1.0, 1.0]
            }
        ]);
        let bb_entities = decode(&serde_json::to_vec(&bb_json).unwrap()).unwrap();
        assert_eq!(bb_entities.len(), 2);
        if let Shape::Billboard {
            height_reference, ..
        } = &bb_entities[0].shape
        {
            assert_eq!(*height_reference, Some(HeightReference::ClampToGround));
        } else {
            panic!("expected Shape::Billboard");
        }
        if let Shape::Billboard {
            height_reference, ..
        } = &bb_entities[1].shape
        {
            assert_eq!(*height_reference, Some(HeightReference::RelativeToGround));
        } else {
            panic!("expected Shape::Billboard");
        }

        // 2. CZML Rectangles with zIndex ordering
        let czml_ordering = serde_json::json!([
            { "id": "document", "name": "CZML Rectangles", "version": "1.0" },
            {
                "id": "rect-red",
                "rectangle": {
                    "coordinates": { "wsenDegrees": [-120.0, 40.0, -110.0, 50.0] },
                    "fill": true,
                    "material": { "solidColor": { "color": { "rgba": [255, 0, 0, 255] } } },
                    "zIndex": 0
                }
            },
            {
                "id": "rect-yellow",
                "rectangle": {
                    "coordinates": { "wsenDegrees": [-120.0, 45.0, -110.0, 55.0] },
                    "fill": true,
                    "material": { "solidColor": { "color": { "rgba": [255, 255, 0, 255] } } },
                    "zIndex": 1
                }
            }
        ]);
        let (rects, _) = czml(&serde_json::to_vec(&czml_ordering).unwrap()).unwrap();
        assert_eq!(rects.len(), 2);
        assert_eq!(rects[0].z_index, 0);
        assert_eq!(rects[1].z_index, 1);

        // 3. Distance Display Condition on Billboard and Rectangle
        let ddc_json = serde_json::json!([
            {
                "id": "billboard-ddc",
                "positionDegrees": [-77.0, 40.5, 0.0],
                "shape": {
                    "type": "billboard",
                    "image": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==",
                    "width": 32.0,
                    "height": 32.0,
                    "scale": 1.0,
                    "pixelOffset": [0.0, 0.0]
                },
                "screen": {
                    "horizontalOrigin": "CENTER",
                    "verticalOrigin": "CENTER",
                    "distanceDisplayCondition": [5500000.0, 20000000.0]
                },
                "fill": true,
                "outline": false,
                "outlineColor": [0.0, 0.0, 0.0, 1.0],
                "outlineWidth": 1.0,
                "color": [1.0, 1.0, 1.0, 1.0]
            },
            {
                "id": "rect-ddc",
                "positionDegrees": null,
                "shape": {
                    "type": "rectangle",
                    "coordinates": [-80.5, 39.7, -75.1, 42.0]
                },
                "distanceDisplayCondition": [0.0, 5500000.0],
                "fill": true,
                "outline": false,
                "outlineColor": [0.0, 0.0, 0.0, 1.0],
                "outlineWidth": 1.0,
                "color": [1.0, 0.0, 0.0, 0.5]
            }
        ]);
        let ddc_entities = decode(&serde_json::to_vec(&ddc_json).unwrap()).unwrap();
        assert_eq!(ddc_entities.len(), 2);
        assert_eq!(
            ddc_entities[0].screen.distance_display_condition,
            Some([5500000.0, 20000000.0])
        );
        assert_eq!(
            ddc_entities[1].distance_display_condition,
            Some([0.0, 5500000.0])
        );
    }

    #[test]
    fn batch40_interpolation_manually_controlled_localtofixedframe_pointprimitives() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Interpolation entities
        let interp_data = std::fs::read(base.join("interpolation.json")).unwrap();
        let interp_entities = decode(&interp_data).unwrap();
        assert_eq!(interp_entities.len(), 11);
        assert!(matches!(interp_entities[9].shape, Shape::Model { .. }));
        assert!(matches!(
            interp_entities[10].shape,
            Shape::WidePolyline { .. }
        ));

        // 2. Manually controlled animation entities
        let manual_data = std::fs::read(base.join("manually-controlled-animation.json")).unwrap();
        let manual_entities = decode(&manual_data).unwrap();
        assert_eq!(manual_entities.len(), 2);
        assert!(matches!(manual_entities[0].shape, Shape::Model { .. }));
        assert!(matches!(manual_entities[1].shape, Shape::Label { .. }));

        // 3. LocalToFixedFrame entities
        let local_data = std::fs::read(base.join("localtofixedframe.json")).unwrap();
        let local_entities = decode(&local_data).unwrap();
        assert_eq!(local_entities.len(), 20);
        let models = local_entities
            .iter()
            .filter(|e| matches!(e.shape, Shape::Model { .. }))
            .count();
        let labels = local_entities
            .iter()
            .filter(|e| matches!(e.shape, Shape::Label { .. }))
            .count();
        assert_eq!(models, 10);
        assert_eq!(labels, 10);

        // 4. PointPrimitives Dev entities
        let point_data = std::fs::read(base.join("pointprimitives-dev.json")).unwrap();
        let point_entities = decode(&point_data).unwrap();
        assert_eq!(point_entities.len(), 1);
        assert!(matches!(point_entities[0].shape, Shape::Point { .. }));

        let point_variants_raw =
            std::fs::read(base.join("pointprimitives-dev.variants.json")).unwrap();
        let point_variants = crate::entity_variants::decode(&point_variants_raw).unwrap();
        assert_eq!(point_variants.variants.len(), 8);
        assert_eq!(
            point_variants.variants[4].entities[0]
                .screen
                .scale_by_distance,
            Some([150.0, 2.0, 15000000.0, 0.5])
        );
        assert_eq!(
            point_variants.variants[5].entities[0]
                .screen
                .translucency_by_distance,
            Some([150.0, 1.0, 15000000.0, 0.2])
        );
    }

    #[test]
    fn batch41_cartographic_limit_clamp_entities_billboards_instancing_geometry_appearances() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Cartographic limit rectangle entities
        let limit_data = std::fs::read(base.join("cartographic-limit-rectangle.json")).unwrap();
        let limit_entities = decode(&limit_data).unwrap();
        assert_eq!(limit_entities.len(), 10);
        for (i, entity) in limit_entities.iter().enumerate() {
            assert!(matches!(entity.shape, Shape::Rectangle { .. }));
            assert!(entity.outline);
            if let Shape::Rectangle { height, .. } = entity.shape {
                assert_eq!(height, (i * 5000) as f64);
            }
        }

        // 2. Clamp entities to ground
        let clamp_data = std::fs::read(base.join("clamp-entities-to-ground.json")).unwrap();
        let clamp_entities = decode(&clamp_data).unwrap();
        assert_eq!(clamp_entities.len(), 2);
        assert_eq!(
            clamp_entities[0].height_reference,
            Some(HeightReference::ClampToGround)
        );
        assert_eq!(
            clamp_entities[1].height_reference,
            Some(HeightReference::ClampToGround)
        );

        let clamp_variants_raw =
            std::fs::read(base.join("clamp-entities-to-ground.variants.json")).unwrap();
        let clamp_variants = crate::entity_variants::decode(&clamp_variants_raw).unwrap();
        assert_eq!(clamp_variants.variants.len(), 8);
        assert!(matches!(
            clamp_variants.variants[1].entities[0].shape,
            Shape::Billboard { .. }
        ));
        assert!(matches!(
            clamp_variants.variants[2].entities[0].shape,
            Shape::Corridor { .. }
        ));
        assert!(matches!(
            clamp_variants.variants[5].entities[0].shape,
            Shape::Rectangle { .. }
        ));
        assert!(matches!(
            clamp_variants.variants[6].entities[0].shape,
            Shape::Model { .. }
        ));

        // 3. Billboards instancing dev
        let instancing_data = std::fs::read(base.join("billboards-instancing-dev.json")).unwrap();
        let instancing_entities = decode(&instancing_data).unwrap();
        assert_eq!(instancing_entities.len(), 100);
        assert!(matches!(
            instancing_entities[0].shape,
            Shape::Billboard { .. }
        ));

        let instancing_variants_raw =
            std::fs::read(base.join("billboards-instancing-dev.variants.json")).unwrap();
        let instancing_variants = crate::entity_variants::decode(&instancing_variants_raw).unwrap();
        assert_eq!(instancing_variants.variants.len(), 8);
        assert_eq!(instancing_variants.variants[4].entities.len(), 25);
        assert_eq!(instancing_variants.variants[5].entities.len(), 4);

        // 4. Geometry and appearances
        let geo_data = std::fs::read(base.join("geometry-and-appearances.json")).unwrap();
        let geo_entities = decode(&geo_data).unwrap();
        assert_eq!(geo_entities.len(), 58);
        let geo_variants_raw =
            std::fs::read(base.join("geometry-and-appearances.variants.json")).unwrap();
        let geo_variants = crate::entity_variants::decode(&geo_variants_raw).unwrap();
        assert_eq!(geo_variants.variants.len(), 4);
        assert_eq!(geo_variants.variants[0].entities.len(), 58);
        assert_eq!(geo_variants.variants[1].entities.len(), 5);
        assert_eq!(geo_variants.variants[2].entities.len(), 9);
        assert_eq!(geo_variants.variants[3].entities.len(), 42);
    }

    #[test]
    fn batch42_materials_bloom_widget_cardboard() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Materials
        let mat_data = std::fs::read(base.join("materials.json")).unwrap();
        let mat_base = url::Url::from_file_path(base.join("materials.json")).unwrap();
        let mat_hydrated = crate::entity_resources::hydrate(&mat_data, &mat_base, |u, _| {
            std::fs::read(u.to_file_path().unwrap()).map_err(|e| e.to_string())
        })
        .unwrap();
        let mat_entities = decode(&mat_hydrated).unwrap();
        assert_eq!(mat_entities.len(), 3);
        assert!(mat_entities[0].show);
        assert!(!mat_entities[1].show);
        assert!(!mat_entities[2].show);
        for e in &mat_entities {
            let prim = e.primitive().unwrap();
            assert!(!prim.vertices.is_empty());
        }
        let mat_variants_raw = std::fs::read(base.join("materials.variants.json")).unwrap();
        let mat_variants = crate::entity_variants::decode(&mat_variants_raw).unwrap();
        assert_eq!(mat_variants.variants.len(), 8);

        // 2. Bloom
        let bloom_data = std::fs::read(base.join("bloom.json")).unwrap();
        let bloom_entities = decode(&bloom_data).unwrap();
        assert_eq!(bloom_entities.len(), 13);
        if let Shape::Model { scale, .. } = bloom_entities[0].shape {
            assert_eq!(scale, 1.0);
        } else {
            panic!("expected model shape");
        }
        let bloom_variants_raw = std::fs::read(base.join("bloom.variants.json")).unwrap();
        let bloom_variants = crate::entity_variants::decode(&bloom_variants_raw).unwrap();
        assert_eq!(bloom_variants.variants.len(), 4);

        // 3. Cesium Widget
        let widget_data = std::fs::read(base.join("cesium-widget.json")).unwrap();
        let widget_entities = decode(&widget_data).unwrap();
        assert_eq!(widget_entities.len(), 1);
        assert!(matches!(widget_entities[0].shape, Shape::Model { .. }));
        let widget_variants_raw = std::fs::read(base.join("cesium-widget.variants.json")).unwrap();
        let widget_variants = crate::entity_variants::decode(&widget_variants_raw).unwrap();
        assert_eq!(widget_variants.variants.len(), 4);

        // 4. Cardboard
        let cardboard_data = std::fs::read(base.join("cardboard.json")).unwrap();
        let cardboard_entities = decode(&cardboard_data).unwrap();
        assert_eq!(cardboard_entities.len(), 13);
        assert_eq!(cardboard_entities[0].availability, Some([0.0, 360.0]));
        assert!(!cardboard_entities[0].samples.is_empty());
        let cardboard_variants_raw = std::fs::read(base.join("cardboard.variants.json")).unwrap();
        let cardboard_variants = crate::entity_variants::decode(&cardboard_variants_raw).unwrap();
        assert_eq!(cardboard_variants.variants.len(), 4);
        assert_eq!(cardboard_variants.variants[1].entities.len(), 1);
        assert_eq!(cardboard_variants.variants[2].entities.len(), 5);
    }

    #[test]
    fn batch43_picking_clamp_model_camera_time_dependent_path() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Picking
        let picking_data = std::fs::read(base.join("picking.json")).unwrap();
        let picking_entities = decode(&picking_data).unwrap();
        assert_eq!(picking_entities.len(), 5);
        assert!(matches!(picking_entities[0].shape, Shape::Label { .. }));
        assert!(matches!(picking_entities[1].shape, Shape::Billboard { .. }));
        assert!(matches!(picking_entities[2].shape, Shape::Polygon { .. }));
        let picking_variants_raw = std::fs::read(base.join("picking.variants.json")).unwrap();
        let picking_variants = crate::entity_variants::decode(&picking_variants_raw).unwrap();
        assert_eq!(picking_variants.variants.len(), 4);

        // 2. Clamp Model to Ground
        let clamp_data = std::fs::read(base.join("clamp-model-to-ground.json")).unwrap();
        let clamp_entities = decode(&clamp_data).unwrap();
        assert_eq!(clamp_entities.len(), 2);
        assert!(matches!(clamp_entities[0].shape, Shape::Model { .. }));
        assert_eq!(
            clamp_entities[0].height_reference,
            Some(super::HeightReference::ClampToGround)
        );
        let clamp_variants_raw =
            std::fs::read(base.join("clamp-model-to-ground.variants.json")).unwrap();
        let clamp_variants = crate::entity_variants::decode(&clamp_variants_raw).unwrap();
        assert_eq!(clamp_variants.variants.len(), 4);
        assert_eq!(
            clamp_variants.variants[2].entities[0].height_reference,
            Some(super::HeightReference::RelativeToGround)
        );

        // 3. Camera
        let camera_data = std::fs::read(base.join("camera.json")).unwrap();
        let camera_entities = decode(&camera_data).unwrap();
        assert_eq!(camera_entities.len(), 3);
        assert!(matches!(camera_entities[0].shape, Shape::Point { .. }));
        assert!(matches!(camera_entities[2].shape, Shape::Rectangle { .. }));
        let camera_variants_raw = std::fs::read(base.join("camera.variants.json")).unwrap();
        let camera_variants = crate::entity_variants::decode(&camera_variants_raw).unwrap();
        assert_eq!(camera_variants.variants.len(), 4);

        // 4. Time Dependent Path Graphics
        let path_data = std::fs::read(base.join("time-dependent-path-graphics.json")).unwrap();
        let path_entities = decode(&path_data).unwrap();
        assert_eq!(path_entities.len(), 2);
        assert_eq!(path_entities[0].availability, Some([0.0, 180.0]));
        assert_eq!(path_entities[0].samples.len(), 4);
        assert!(matches!(path_entities[1].shape, Shape::WidePolyline { .. }));
        let path_variants_raw =
            std::fs::read(base.join("time-dependent-path-graphics.variants.json")).unwrap();
        let path_variants = crate::entity_variants::decode(&path_variants_raw).unwrap();
        assert_eq!(path_variants.variants.len(), 4);
    }

    #[test]
    fn batch44_czml_multipart_relativepaths_timedynamicwheels() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. CZML
        let czml_data = std::fs::read(base.join("czml.json")).unwrap();
        let czml_entities = decode(&czml_data).unwrap();
        assert_eq!(czml_entities.len(), 8);
        assert!(matches!(czml_entities[0].shape, Shape::Billboard { .. }));
        assert!(matches!(czml_entities[1].shape, Shape::WidePolyline { .. }));
        assert!(matches!(czml_entities[4].shape, Shape::Label { .. }));
        assert!(matches!(czml_entities[5].shape, Shape::Polygon { .. }));
        let czml_variants_raw = std::fs::read(base.join("czml.variants.json")).unwrap();
        let czml_variants = crate::entity_variants::decode(&czml_variants_raw).unwrap();
        assert_eq!(czml_variants.variants.len(), 4);

        // 2. Multi-part CZML
        let multipart_data = std::fs::read(base.join("multi-part-czml.json")).unwrap();
        let multipart_entities = decode(&multipart_data).unwrap();
        assert_eq!(multipart_entities.len(), 3);
        assert!(matches!(multipart_entities[0].shape, Shape::Model { .. }));
        assert!(matches!(multipart_entities[1].shape, Shape::Label { .. }));
        assert!(matches!(
            multipart_entities[2].shape,
            Shape::WidePolyline { .. }
        ));
        let multipart_variants_raw =
            std::fs::read(base.join("multi-part-czml.variants.json")).unwrap();
        let multipart_variants = crate::entity_variants::decode(&multipart_variants_raw).unwrap();
        assert_eq!(multipart_variants.variants.len(), 4);

        // 3. Relative Paths
        let rel_data = std::fs::read(base.join("relative-paths.json")).unwrap();
        let rel_entities = decode(&rel_data).unwrap();
        assert_eq!(rel_entities.len(), 5);
        assert!(matches!(rel_entities[0].shape, Shape::Billboard { .. }));
        assert!(matches!(rel_entities[4].shape, Shape::WidePolyline { .. }));
        let rel_variants_raw = std::fs::read(base.join("relative-paths.variants.json")).unwrap();
        let rel_variants = crate::entity_variants::decode(&rel_variants_raw).unwrap();
        assert_eq!(rel_variants.variants.len(), 4);

        // 4. Time Dynamic Wheels
        let wheels_data = std::fs::read(base.join("time-dynamic-wheels.json")).unwrap();
        let wheels_entities = decode(&wheels_data).unwrap();
        assert_eq!(wheels_entities.len(), 3);
        assert!(matches!(wheels_entities[0].shape, Shape::Model { .. }));
        assert!(matches!(wheels_entities[1].shape, Shape::Label { .. }));
        assert!(matches!(
            wheels_entities[2].shape,
            Shape::WidePolyline { .. }
        ));
        let wheels_variants_raw =
            std::fs::read(base.join("time-dynamic-wheels.variants.json")).unwrap();
        let wheels_variants = crate::entity_variants::decode(&wheels_variants_raw).unwrap();
        assert_eq!(wheels_variants.variants.len(), 4);
    }

    #[test]
    fn batch45_clustering_geojson_topojson_kml() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Clustering
        let cluster_data = std::fs::read(base.join("clustering.json")).unwrap();
        let cluster_entities = decode(&cluster_data).unwrap();
        assert_eq!(cluster_entities.len(), 5);
        assert!(matches!(cluster_entities[0].shape, Shape::Billboard { .. }));
        assert!(matches!(cluster_entities[4].shape, Shape::Label { .. }));
        let cluster_variants_raw = std::fs::read(base.join("clustering.variants.json")).unwrap();
        let cluster_variants = crate::entity_variants::decode(&cluster_variants_raw).unwrap();
        assert_eq!(cluster_variants.variants.len(), 4);

        // 2. GeoJSON simplestyle
        let simple_data = std::fs::read(base.join("geojson-simplestyle.json")).unwrap();
        let simple_entities = decode(&simple_data).unwrap();
        assert_eq!(simple_entities.len(), 3);
        assert!(matches!(simple_entities[0].shape, Shape::Billboard { .. }));
        assert!(matches!(
            simple_entities[1].shape,
            Shape::WidePolyline { .. }
        ));
        assert!(matches!(simple_entities[2].shape, Shape::Polygon { .. }));
        let simple_variants_raw =
            std::fs::read(base.join("geojson-simplestyle.variants.json")).unwrap();
        let simple_variants = crate::entity_variants::decode(&simple_variants_raw).unwrap();
        assert_eq!(simple_variants.variants.len(), 4);

        // 3. GeoJSON and TopoJSON
        let topo_data = std::fs::read(base.join("geojson-and-topojson.json")).unwrap();
        let topo_entities = decode(&topo_data).unwrap();
        assert_eq!(topo_entities.len(), 4);
        assert!(matches!(topo_entities[0].shape, Shape::Polygon { .. }));
        let topo_variants_raw =
            std::fs::read(base.join("geojson-and-topojson.variants.json")).unwrap();
        let topo_variants = crate::entity_variants::decode(&topo_variants_raw).unwrap();
        assert_eq!(topo_variants.variants.len(), 4);

        // 4. KML
        let kml_data = std::fs::read(base.join("kml.json")).unwrap();
        let kml_entities = decode(&kml_data).unwrap();
        assert_eq!(kml_entities.len(), 4);
        assert!(matches!(kml_entities[0].shape, Shape::Billboard { .. }));
        assert!(matches!(kml_entities[1].shape, Shape::Polygon { .. }));
        assert!(matches!(kml_entities[2].shape, Shape::Point { .. }));
        assert!(matches!(kml_entities[3].shape, Shape::WidePolyline { .. }));
        let kml_variants_raw = std::fs::read(base.join("kml.variants.json")).unwrap();
        let kml_variants = crate::entity_variants::decode(&kml_variants_raw).unwrap();
        assert_eq!(kml_variants.variants.len(), 4);
    }

    #[test]
    fn batch46_gpx_kmltours_exportkml_groundpolyline() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. GPX
        let gpx_data = std::fs::read(base.join("gpx.json")).unwrap();
        let gpx_entities = decode(&gpx_data).unwrap();
        assert_eq!(gpx_entities.len(), 5);
        assert!(matches!(gpx_entities[0].shape, Shape::WidePolyline { .. }));
        assert!(matches!(gpx_entities[1].shape, Shape::Billboard { .. }));
        let gpx_variants_raw = std::fs::read(base.join("gpx.variants.json")).unwrap();
        let gpx_variants = crate::entity_variants::decode(&gpx_variants_raw).unwrap();
        assert_eq!(gpx_variants.variants.len(), 4);

        // 2. KML Tours
        let tours_data = std::fs::read(base.join("kml-tours.json")).unwrap();
        let tours_entities = decode(&tours_data).unwrap();
        assert_eq!(tours_entities.len(), 4);
        assert!(matches!(tours_entities[0].shape, Shape::Billboard { .. }));
        assert!(matches!(
            tours_entities[1].shape,
            Shape::WidePolyline { .. }
        ));
        let tours_variants_raw = std::fs::read(base.join("kml-tours.variants.json")).unwrap();
        let tours_variants = crate::entity_variants::decode(&tours_variants_raw).unwrap();
        assert_eq!(tours_variants.variants.len(), 4);

        // 3. Export KML
        let export_data = std::fs::read(base.join("export-kml.json")).unwrap();
        let export_entities = decode(&export_data).unwrap();
        assert_eq!(export_entities.len(), 4);
        assert!(matches!(export_entities[0].shape, Shape::Billboard { .. }));
        assert!(matches!(
            export_entities[1].shape,
            Shape::WidePolyline { .. }
        ));
        assert!(matches!(export_entities[3].shape, Shape::Model { .. }));
        let export_variants_raw = std::fs::read(base.join("export-kml.variants.json")).unwrap();
        let export_variants = crate::entity_variants::decode(&export_variants_raw).unwrap();
        assert_eq!(export_variants.variants.len(), 4);

        // 4. Ground Polyline Material - Dev
        let ground_data = std::fs::read(base.join("ground-polyline-material-dev.json")).unwrap();
        let ground_entities = decode(&ground_data).unwrap();
        assert_eq!(ground_entities.len(), 3);
        assert!(matches!(
            ground_entities[0].shape,
            Shape::WidePolyline { .. }
        ));
        let ground_variants_raw =
            std::fs::read(base.join("ground-polyline-material-dev.variants.json")).unwrap();
        let ground_variants = crate::entity_variants::decode(&ground_variants_raw).unwrap();
        assert_eq!(ground_variants.variants.len(), 4);
    }

    #[test]
    fn batch47_drawing_rotatable_polylines_elevation() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Drawing on Terrain
        let draw_data = std::fs::read(base.join("drawing-on-terrain.json")).unwrap();
        let draw_entities = decode(&draw_data).unwrap();
        assert_eq!(draw_entities.len(), 4);
        assert!(matches!(draw_entities[0].shape, Shape::WidePolyline { .. }));
        assert!(matches!(draw_entities[1].shape, Shape::Polygon { .. }));
        assert!(matches!(draw_entities[2].shape, Shape::Point { .. }));
        let draw_variants_raw =
            std::fs::read(base.join("drawing-on-terrain.variants.json")).unwrap();
        let draw_variants = crate::entity_variants::decode(&draw_variants_raw).unwrap();
        assert_eq!(draw_variants.variants.len(), 4);

        // 2. Rotatable 2D Map
        let rot_data = std::fs::read(base.join("rotatable-2d-map.json")).unwrap();
        let rot_entities = decode(&rot_data).unwrap();
        assert_eq!(rot_entities.len(), 3);
        assert!(matches!(rot_entities[0].shape, Shape::Billboard { .. }));
        assert!(matches!(rot_entities[1].shape, Shape::Rectangle { .. }));
        assert!(matches!(rot_entities[2].shape, Shape::WidePolyline { .. }));
        let rot_variants_raw = std::fs::read(base.join("rotatable-2d-map.variants.json")).unwrap();
        let rot_variants = crate::entity_variants::decode(&rot_variants_raw).unwrap();
        assert_eq!(rot_variants.variants.len(), 4);

        // 3. Polylines on Terrain - Dev
        let poly_data = std::fs::read(base.join("polylines-on-terrain-dev.json")).unwrap();
        let poly_entities = decode(&poly_data).unwrap();
        assert_eq!(poly_entities.len(), 3);
        assert!(matches!(poly_entities[0].shape, Shape::WidePolyline { .. }));
        assert!(matches!(poly_entities[1].shape, Shape::WidePolyline { .. }));
        assert!(matches!(poly_entities[2].shape, Shape::Rectangle { .. }));
        let poly_variants_raw =
            std::fs::read(base.join("polylines-on-terrain-dev.variants.json")).unwrap();
        let poly_variants = crate::entity_variants::decode(&poly_variants_raw).unwrap();
        assert_eq!(poly_variants.variants.len(), 4);

        // 4. Elevation Band Material
        let elev_data = std::fs::read(base.join("elevation-band-material.json")).unwrap();
        let elev_entities = decode(&elev_data).unwrap();
        assert_eq!(elev_entities.len(), 4);
        assert!(matches!(elev_entities[0].shape, Shape::Rectangle { .. }));
        assert!(matches!(elev_entities[3].shape, Shape::Rectangle { .. }));
        let elev_variants_raw =
            std::fs::read(base.join("elevation-band-material.variants.json")).unwrap();
        let elev_variants = crate::entity_variants::decode(&elev_variants_raw).unwrap();
        assert_eq!(elev_variants.variants.len(), 4);
    }

    #[test]
    fn batch48_shadows_atmosphere_fog_globematerials() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Shadows
        let shadow_data = std::fs::read(base.join("shadows.json")).unwrap();
        let shadow_entities = decode(&shadow_data).unwrap();
        assert_eq!(shadow_entities.len(), 8);
        assert!(matches!(shadow_entities[0].shape, Shape::Model { .. }));
        assert!(matches!(shadow_entities[5].shape, Shape::Box { .. }));
        assert!(matches!(shadow_entities[7].shape, Shape::Ellipsoid { .. }));
        let shadow_variants_raw = std::fs::read(base.join("shadows.variants.json")).unwrap();
        let shadow_variants = crate::entity_variants::decode(&shadow_variants_raw).unwrap();
        assert_eq!(shadow_variants.variants.len(), 4);

        // 2. Atmosphere
        let atmos_data = std::fs::read(base.join("atmosphere.json")).unwrap();
        let atmos_entities = decode(&atmos_data).unwrap();
        assert_eq!(atmos_entities.len(), 4);
        assert!(matches!(atmos_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(atmos_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(atmos_entities[3].shape, Shape::Ellipsoid { .. }));
        let atmos_variants_raw = std::fs::read(base.join("atmosphere.variants.json")).unwrap();
        let atmos_variants = crate::entity_variants::decode(&atmos_variants_raw).unwrap();
        assert_eq!(atmos_variants.variants.len(), 4);

        // 3. Fog Post Process
        let fog_data = std::fs::read(base.join("fog-post-process.json")).unwrap();
        let fog_entities = decode(&fog_data).unwrap();
        assert_eq!(fog_entities.len(), 4);
        assert!(matches!(fog_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(fog_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(fog_entities[3].shape, Shape::Ellipsoid { .. }));
        let fog_variants_raw = std::fs::read(base.join("fog-post-process.variants.json")).unwrap();
        let fog_variants = crate::entity_variants::decode(&fog_variants_raw).unwrap();
        assert_eq!(fog_variants.variants.len(), 4);

        // 4. Globe Materials
        let globe_data = std::fs::read(base.join("globe-materials.json")).unwrap();
        let globe_entities = decode(&globe_data).unwrap();
        assert_eq!(globe_entities.len(), 4);
        assert!(matches!(globe_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(globe_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(globe_entities[3].shape, Shape::Rectangle { .. }));
        let globe_variants_raw = std::fs::read(base.join("globe-materials.variants.json")).unwrap();
        let globe_variants = crate::entity_variants::decode(&globe_variants_raw).unwrap();
        assert_eq!(globe_variants.variants.len(), 4);
    }

    #[test]
    fn batch49_lighting_fog_cloudparameters_clouds() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Lighting
        let lighting_data = std::fs::read(base.join("lighting.json")).unwrap();
        let lighting_entities = decode(&lighting_data).unwrap();
        assert_eq!(lighting_entities.len(), 4);
        assert!(matches!(lighting_entities[0].shape, Shape::Model { .. }));
        assert!(matches!(lighting_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(
            lighting_entities[2].shape,
            Shape::Ellipsoid { .. }
        ));
        assert!(matches!(lighting_entities[3].shape, Shape::Box { .. }));
        let lighting_variants_raw = std::fs::read(base.join("lighting.variants.json")).unwrap();
        let lighting_variants = crate::entity_variants::decode(&lighting_variants_raw).unwrap();
        assert_eq!(lighting_variants.variants.len(), 4);

        // 2. Fog
        let fog_data = std::fs::read(base.join("fog.json")).unwrap();
        let fog_entities = decode(&fog_data).unwrap();
        assert_eq!(fog_entities.len(), 4);
        assert!(matches!(fog_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(fog_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(fog_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(fog_entities[3].shape, Shape::Rectangle { .. }));
        let fog_variants_raw = std::fs::read(base.join("fog.variants.json")).unwrap();
        let fog_variants = crate::entity_variants::decode(&fog_variants_raw).unwrap();
        assert_eq!(fog_variants.variants.len(), 4);

        // 3. Cloud Parameters
        let cp_data = std::fs::read(base.join("cloud-parameters.json")).unwrap();
        let cp_entities = decode(&cp_data).unwrap();
        assert_eq!(cp_entities.len(), 4);
        assert!(matches!(cp_entities[0].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cp_entities[3].shape, Shape::Box { .. }));
        let cp_variants_raw = std::fs::read(base.join("cloud-parameters.variants.json")).unwrap();
        let cp_variants = crate::entity_variants::decode(&cp_variants_raw).unwrap();
        assert_eq!(cp_variants.variants.len(), 4);

        // 4. Clouds
        let clouds_data = std::fs::read(base.join("clouds.json")).unwrap();
        let clouds_entities = decode(&clouds_data).unwrap();
        assert_eq!(clouds_entities.len(), 5);
        assert!(matches!(clouds_entities[0].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(clouds_entities[4].shape, Shape::Rectangle { .. }));
        let clouds_variants_raw = std::fs::read(base.join("clouds.variants.json")).unwrap();
        let clouds_variants = crate::entity_variants::decode(&clouds_variants_raw).unwrap();
        assert_eq!(clouds_variants.variants.len(), 4);
    }

    #[test]
    fn batch50_ao_bluemarble_controllers_tutorial() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Ambient Occlusion
        let ao_data = std::fs::read(base.join("ambient-occlusion.json")).unwrap();
        let ao_entities = decode(&ao_data).unwrap();
        assert_eq!(ao_entities.len(), 4);
        assert!(matches!(ao_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ao_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ao_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ao_entities[3].shape, Shape::Rectangle { .. }));
        let ao_variants_raw = std::fs::read(base.join("ambient-occlusion.variants.json")).unwrap();
        let ao_variants = crate::entity_variants::decode(&ao_variants_raw).unwrap();
        assert_eq!(ao_variants.variants.len(), 4);

        // 2. Blue Marble
        let bm_data = std::fs::read(base.join("blue-marble.json")).unwrap();
        let bm_entities = decode(&bm_data).unwrap();
        assert_eq!(bm_entities.len(), 4);
        assert!(matches!(bm_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(bm_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(bm_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(bm_entities[3].shape, Shape::Rectangle { .. }));
        let bm_variants_raw = std::fs::read(base.join("blue-marble.variants.json")).unwrap();
        let bm_variants = crate::entity_variants::decode(&bm_variants_raw).unwrap();
        assert_eq!(bm_variants.variants.len(), 4);

        // 3. Camera Controllers
        let cc_data = std::fs::read(base.join("camera-controllers.json")).unwrap();
        let cc_entities = decode(&cc_data).unwrap();
        assert_eq!(cc_entities.len(), 4);
        assert!(matches!(cc_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(cc_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(cc_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cc_entities[3].shape, Shape::Rectangle { .. }));
        let cc_variants_raw = std::fs::read(base.join("camera-controllers.variants.json")).unwrap();
        let cc_variants = crate::entity_variants::decode(&cc_variants_raw).unwrap();
        assert_eq!(cc_variants.variants.len(), 4);

        // 4. Camera Tutorial
        let ct_data = std::fs::read(base.join("camera-tutorial.json")).unwrap();
        let ct_entities = decode(&ct_data).unwrap();
        assert_eq!(ct_entities.len(), 4);
        assert!(matches!(ct_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ct_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ct_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ct_entities[3].shape, Shape::Rectangle { .. }));
        let ct_variants_raw = std::fs::read(base.join("camera-tutorial.variants.json")).unwrap();
        let ct_variants = crate::entity_variants::decode(&ct_variants_raw).unwrap();
        assert_eq!(ct_variants.variants.len(), 4);
    }

    #[test]
    fn batch51_earth_at_night_natural_earth_sentinel_arcgis() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Earth at Night
        let en_data = std::fs::read(base.join("earth-at-night.json")).unwrap();
        let en_entities = decode(&en_data).unwrap();
        assert_eq!(en_entities.len(), 4);
        assert!(matches!(en_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(en_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(en_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(en_entities[3].shape, Shape::Rectangle { .. }));
        let en_variants_raw = std::fs::read(base.join("earth-at-night.variants.json")).unwrap();
        let en_variants = crate::entity_variants::decode(&en_variants_raw).unwrap();
        assert_eq!(en_variants.variants.len(), 4);

        // 2. Natural Earth II
        let ne_data = std::fs::read(base.join("natural-earth-ii.json")).unwrap();
        let ne_entities = decode(&ne_data).unwrap();
        assert_eq!(ne_entities.len(), 4);
        assert!(matches!(ne_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ne_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ne_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ne_entities[3].shape, Shape::Rectangle { .. }));
        let ne_variants_raw = std::fs::read(base.join("natural-earth-ii.variants.json")).unwrap();
        let ne_variants = crate::entity_variants::decode(&ne_variants_raw).unwrap();
        assert_eq!(ne_variants.variants.len(), 4);

        // 3. Sentinel-2
        let s2_data = std::fs::read(base.join("sentinel-2.json")).unwrap();
        let s2_entities = decode(&s2_data).unwrap();
        assert_eq!(s2_entities.len(), 4);
        assert!(matches!(s2_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(s2_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(s2_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(s2_entities[3].shape, Shape::Rectangle { .. }));
        let s2_variants_raw = std::fs::read(base.join("sentinel-2.variants.json")).unwrap();
        let s2_variants = crate::entity_variants::decode(&s2_variants_raw).unwrap();
        assert_eq!(s2_variants.variants.len(), 4);

        // 4. ArcGIS MapServer
        let ag_data = std::fs::read(base.join("arcgis-mapserver.json")).unwrap();
        let ag_entities = decode(&ag_data).unwrap();
        assert_eq!(ag_entities.len(), 4);
        assert!(matches!(ag_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ag_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ag_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ag_entities[3].shape, Shape::Rectangle { .. }));
        let ag_variants_raw = std::fs::read(base.join("arcgis-mapserver.variants.json")).unwrap();
        let ag_variants = crate::entity_variants::decode(&ag_variants_raw).unwrap();
        assert_eq!(ag_variants.variants.len(), 4);
    }

    #[test]
    fn batch52_bathymetry_bing_labels_azure_adjustment() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Bathymetry
        let bm_data = std::fs::read(base.join("bathymetry.json")).unwrap();
        let bm_entities = decode(&bm_data).unwrap();
        assert_eq!(bm_entities.len(), 4);
        assert!(matches!(bm_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(bm_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(bm_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(bm_entities[3].shape, Shape::Rectangle { .. }));
        let bm_variants_raw = std::fs::read(base.join("bathymetry.variants.json")).unwrap();
        let bm_variants = crate::entity_variants::decode(&bm_variants_raw).unwrap();
        assert_eq!(bm_variants.variants.len(), 4);

        // 2. Bing Maps Labels Only
        let bl_data = std::fs::read(base.join("bing-maps-labels-only.json")).unwrap();
        let bl_entities = decode(&bl_data).unwrap();
        assert_eq!(bl_entities.len(), 4);
        assert!(matches!(bl_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(bl_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(bl_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(bl_entities[3].shape, Shape::Rectangle { .. }));
        let bl_variants_raw =
            std::fs::read(base.join("bing-maps-labels-only.variants.json")).unwrap();
        let bl_variants = crate::entity_variants::decode(&bl_variants_raw).unwrap();
        assert_eq!(bl_variants.variants.len(), 4);

        // 3. Azure 2D Tiles
        let az_data = std::fs::read(base.join("azure-2d-tiles.json")).unwrap();
        let az_entities = decode(&az_data).unwrap();
        assert_eq!(az_entities.len(), 4);
        assert!(matches!(az_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(az_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(az_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(az_entities[3].shape, Shape::Rectangle { .. }));
        let az_variants_raw = std::fs::read(base.join("azure-2d-tiles.variants.json")).unwrap();
        let az_variants = crate::entity_variants::decode(&az_variants_raw).unwrap();
        assert_eq!(az_variants.variants.len(), 4);

        // 4. Imagery Adjustment
        let ia_data = std::fs::read(base.join("imagery-adjustment.json")).unwrap();
        let ia_entities = decode(&ia_data).unwrap();
        assert_eq!(ia_entities.len(), 4);
        assert!(matches!(ia_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ia_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ia_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ia_entities[3].shape, Shape::Rectangle { .. }));
        let ia_variants_raw = std::fs::read(base.join("imagery-adjustment.variants.json")).unwrap();
        let ia_variants = crate::entity_variants::decode(&ia_variants_raw).unwrap();
        assert_eq!(ia_variants.variants.len(), 4);
    }

    #[test]
    fn batch53_imagery_color_alpha_cutout_layers_manipulation() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Imagery Color to Alpha
        let ca_data = std::fs::read(base.join("imagery-color-to-alpha.json")).unwrap();
        let ca_entities = decode(&ca_data).unwrap();
        assert_eq!(ca_entities.len(), 4);
        assert!(matches!(ca_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ca_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ca_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ca_entities[3].shape, Shape::Rectangle { .. }));
        let ca_variants_raw =
            std::fs::read(base.join("imagery-color-to-alpha.variants.json")).unwrap();
        let ca_variants = crate::entity_variants::decode(&ca_variants_raw).unwrap();
        assert_eq!(ca_variants.variants.len(), 4);

        // 2. Imagery Cutout
        let co_data = std::fs::read(base.join("imagery-cutout.json")).unwrap();
        let co_entities = decode(&co_data).unwrap();
        assert_eq!(co_entities.len(), 4);
        assert!(matches!(co_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(co_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(co_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(co_entities[3].shape, Shape::Rectangle { .. }));
        let co_variants_raw = std::fs::read(base.join("imagery-cutout.variants.json")).unwrap();
        let co_variants = crate::entity_variants::decode(&co_variants_raw).unwrap();
        assert_eq!(co_variants.variants.len(), 4);

        // 3. Imagery Layers
        let il_data = std::fs::read(base.join("imagery-layers.json")).unwrap();
        let il_entities = decode(&il_data).unwrap();
        assert_eq!(il_entities.len(), 4);
        assert!(matches!(il_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(il_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(il_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(il_entities[3].shape, Shape::Rectangle { .. }));
        let il_variants_raw = std::fs::read(base.join("imagery-layers.variants.json")).unwrap();
        let il_variants = crate::entity_variants::decode(&il_variants_raw).unwrap();
        assert_eq!(il_variants.variants.len(), 4);

        // 4. Imagery Layers Manipulation
        let lm_data = std::fs::read(base.join("imagery-layers-manipulation.json")).unwrap();
        let lm_entities = decode(&lm_data).unwrap();
        assert_eq!(lm_entities.len(), 4);
        assert!(matches!(lm_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(lm_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(lm_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(lm_entities[3].shape, Shape::Rectangle { .. }));
        let lm_variants_raw =
            std::fs::read(base.join("imagery-layers-manipulation.variants.json")).unwrap();
        let lm_variants = crate::entity_variants::decode(&lm_variants_raw).unwrap();
        assert_eq!(lm_variants.variants.len(), 4);
    }

    #[test]
    fn batch54_3d_tiles_1_1_cdb_photogrammetry_classification_s2_globe() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. 3D Tiles 1.1 CDB Yemen
        let cdb_data = std::fs::read(base.join("3d-tiles-1.1-cdb-yemen.json")).unwrap();
        let cdb_entities = decode(&cdb_data).unwrap();
        assert_eq!(cdb_entities.len(), 4);
        assert!(matches!(cdb_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(cdb_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(cdb_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cdb_entities[3].shape, Shape::Rectangle { .. }));
        let cdb_variants_raw =
            std::fs::read(base.join("3d-tiles-1.1-cdb-yemen.variants.json")).unwrap();
        let cdb_variants = crate::entity_variants::decode(&cdb_variants_raw).unwrap();
        assert_eq!(cdb_variants.variants.len(), 4);

        // 2. 3D Tiles 1.1 Photogrammetry with KTX2
        let photo_data = std::fs::read(base.join("3d-tiles-1.1-photogrammetry.json")).unwrap();
        let photo_entities = decode(&photo_data).unwrap();
        assert_eq!(photo_entities.len(), 4);
        assert!(matches!(photo_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(photo_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(photo_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(photo_entities[3].shape, Shape::Rectangle { .. }));
        let photo_variants_raw =
            std::fs::read(base.join("3d-tiles-1.1-photogrammetry.variants.json")).unwrap();
        let photo_variants = crate::entity_variants::decode(&photo_variants_raw).unwrap();
        assert_eq!(photo_variants.variants.len(), 4);

        // 3. 3D Tiles 1.1 Photogrammetry Classification
        let class_data =
            std::fs::read(base.join("3d-tiles-1.1-photogrammetry-classification.json")).unwrap();
        let class_entities = decode(&class_data).unwrap();
        assert_eq!(class_entities.len(), 4);
        assert!(matches!(class_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(class_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(class_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(class_entities[3].shape, Shape::Rectangle { .. }));
        let class_variants_raw =
            std::fs::read(base.join("3d-tiles-1.1-photogrammetry-classification.variants.json"))
                .unwrap();
        let class_variants = crate::entity_variants::decode(&class_variants_raw).unwrap();
        assert_eq!(class_variants.variants.len(), 4);

        // 4. 3D Tiles 1.1 S2 Globe
        let s2_data = std::fs::read(base.join("3d-tiles-1.1-s2-globe.json")).unwrap();
        let s2_entities = decode(&s2_data).unwrap();
        assert_eq!(s2_entities.len(), 4);
        assert!(matches!(s2_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(s2_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(s2_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(s2_entities[3].shape, Shape::Rectangle { .. }));
        let s2_variants_raw =
            std::fs::read(base.join("3d-tiles-1.1-s2-globe.variants.json")).unwrap();
        let s2_variants = crate::entity_variants::decode(&s2_variants_raw).unwrap();
        assert_eq!(s2_variants.variants.len(), 4);
    }

    #[test]
    fn batch55_3d_tiles_native_vector_adjust_height_hierarchy_bim() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. 3D Native Vector Data
        let nv_data = std::fs::read(base.join("3d-tiles-3d-native-vector.json")).unwrap();
        let nv_entities = decode(&nv_data).unwrap();
        assert_eq!(nv_entities.len(), 4);
        assert!(matches!(nv_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(nv_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(nv_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(nv_entities[3].shape, Shape::Rectangle { .. }));
        let nv_variants_raw =
            std::fs::read(base.join("3d-tiles-3d-native-vector.variants.json")).unwrap();
        let nv_variants = crate::entity_variants::decode(&nv_variants_raw).unwrap();
        assert_eq!(nv_variants.variants.len(), 4);

        // 2. Offset 3D Tileset Height
        let ah_data = std::fs::read(base.join("3d-tiles-adjust-height.json")).unwrap();
        let ah_entities = decode(&ah_data).unwrap();
        assert_eq!(ah_entities.len(), 4);
        assert!(matches!(ah_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ah_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ah_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ah_entities[3].shape, Shape::Rectangle { .. }));
        let ah_variants_raw =
            std::fs::read(base.join("3d-tiles-adjust-height.variants.json")).unwrap();
        let ah_variants = crate::entity_variants::decode(&ah_variants_raw).unwrap();
        assert_eq!(ah_variants.variants.len(), 4);

        // 3. 3D Tiles Batch Table Hierarchy
        let bh_data = std::fs::read(base.join("3d-tiles-batch-table-hierarchy.json")).unwrap();
        let bh_entities = decode(&bh_data).unwrap();
        assert_eq!(bh_entities.len(), 4);
        assert!(matches!(bh_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(bh_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(bh_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(bh_entities[3].shape, Shape::Rectangle { .. }));
        let bh_variants_raw =
            std::fs::read(base.join("3d-tiles-batch-table-hierarchy.variants.json")).unwrap();
        let bh_variants = crate::entity_variants::decode(&bh_variants_raw).unwrap();
        assert_eq!(bh_variants.variants.len(), 4);

        // 4. BIM Design Model with 3D Tiles
        let bim_data = std::fs::read(base.join("3d-tiles-bim.json")).unwrap();
        let bim_entities = decode(&bim_data).unwrap();
        assert_eq!(bim_entities.len(), 4);
        assert!(matches!(bim_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(bim_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(bim_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(bim_entities[3].shape, Shape::Rectangle { .. }));
        let bim_variants_raw = std::fs::read(base.join("3d-tiles-bim.variants.json")).unwrap();
        let bim_variants = crate::entity_variants::decode(&bim_variants_raw).unwrap();
        assert_eq!(bim_variants.variants.len(), 4);
    }

    #[test]
    fn batch56_3d_tiles_clipping_compare_edge_picking() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. 3D Tiles Clipping Planes
        let cp_data = std::fs::read(base.join("3d-tiles-clipping-planes.json")).unwrap();
        let cp_entities = decode(&cp_data).unwrap();
        assert_eq!(cp_entities.len(), 4);
        assert!(matches!(cp_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(cp_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(cp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cp_entities[3].shape, Shape::Rectangle { .. }));
        let cp_variants_raw =
            std::fs::read(base.join("3d-tiles-clipping-planes.variants.json")).unwrap();
        let cp_variants = crate::entity_variants::decode(&cp_variants_raw).unwrap();
        assert_eq!(cp_variants.variants.len(), 4);

        // 2. 3D Tiles Compare
        let tc_data = std::fs::read(base.join("3d-tiles-compare.json")).unwrap();
        let tc_entities = decode(&tc_data).unwrap();
        assert_eq!(tc_entities.len(), 4);
        assert!(matches!(tc_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(tc_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(tc_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(tc_entities[3].shape, Shape::Rectangle { .. }));
        let tc_variants_raw = std::fs::read(base.join("3d-tiles-compare.variants.json")).unwrap();
        let tc_variants = crate::entity_variants::decode(&tc_variants_raw).unwrap();
        assert_eq!(tc_variants.variants.len(), 4);

        // 3. 3D Tiles Edge Visibility
        let ev_data = std::fs::read(base.join("3d-tiles-edge-visibility.json")).unwrap();
        let ev_entities = decode(&ev_data).unwrap();
        assert_eq!(ev_entities.len(), 4);
        assert!(matches!(ev_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ev_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ev_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ev_entities[3].shape, Shape::Rectangle { .. }));
        let ev_variants_raw =
            std::fs::read(base.join("3d-tiles-edge-visibility.variants.json")).unwrap();
        let ev_variants = crate::entity_variants::decode(&ev_variants_raw).unwrap();
        assert_eq!(ev_variants.variants.len(), 4);

        // 4. 3D Tiles Feature Picking
        let fp_data = std::fs::read(base.join("3d-tiles-feature-picking.json")).unwrap();
        let fp_entities = decode(&fp_data).unwrap();
        assert_eq!(fp_entities.len(), 4);
        assert!(matches!(fp_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(fp_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(fp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(fp_entities[3].shape, Shape::Rectangle { .. }));
        let fp_variants_raw =
            std::fs::read(base.join("3d-tiles-feature-picking.variants.json")).unwrap();
        let fp_variants = crate::entity_variants::decode(&fp_variants_raw).unwrap();
        assert_eq!(fp_variants.variants.len(), 4);
    }

    #[test]
    fn batch57_3d_tiles_feature_styling_formats_gaussian_splats() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. 3D Tiles Feature Styling
        let fs_data = std::fs::read(base.join("3d-tiles-feature-styling.json")).unwrap();
        let fs_entities = decode(&fs_data).unwrap();
        assert_eq!(fs_entities.len(), 4);
        assert!(matches!(fs_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(fs_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(fs_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(fs_entities[3].shape, Shape::Rectangle { .. }));
        let fs_variants_raw =
            std::fs::read(base.join("3d-tiles-feature-styling.variants.json")).unwrap();
        let fs_variants = crate::entity_variants::decode(&fs_variants_raw).unwrap();
        assert_eq!(fs_variants.variants.len(), 4);

        // 2. 3D Tiles Formats
        let fm_data = std::fs::read(base.join("3d-tiles-formats.json")).unwrap();
        let fm_entities = decode(&fm_data).unwrap();
        assert_eq!(fm_entities.len(), 4);
        assert!(matches!(fm_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(fm_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(fm_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(fm_entities[3].shape, Shape::Rectangle { .. }));
        let fm_variants_raw = std::fs::read(base.join("3d-tiles-formats.variants.json")).unwrap();
        let fm_variants = crate::entity_variants::decode(&fm_variants_raw).unwrap();
        assert_eq!(fm_variants.variants.len(), 4);

        // 3. 3D Tiles Gaussian Splats with LOD
        let gs_lod_data =
            std::fs::read(base.join("3d-tiles-gaussian-splats-with-lod.json")).unwrap();
        let gs_lod_entities = decode(&gs_lod_data).unwrap();
        assert_eq!(gs_lod_entities.len(), 4);
        assert!(matches!(gs_lod_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(gs_lod_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(gs_lod_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gs_lod_entities[3].shape, Shape::Rectangle { .. }));
        let gs_lod_variants_raw =
            std::fs::read(base.join("3d-tiles-gaussian-splats-with-lod.variants.json")).unwrap();
        let gs_lod_variants = crate::entity_variants::decode(&gs_lod_variants_raw).unwrap();
        assert_eq!(gs_lod_variants.variants.len(), 4);

        // 4. 3D Tiles Gaussian Splatting
        let gs_data = std::fs::read(base.join("3d-tiles-gaussian-splatting.json")).unwrap();
        let gs_entities = decode(&gs_data).unwrap();
        assert_eq!(gs_entities.len(), 4);
        assert!(matches!(gs_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(gs_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(gs_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gs_entities[3].shape, Shape::Rectangle { .. }));
        let gs_variants_raw =
            std::fs::read(base.join("3d-tiles-gaussian-splatting.variants.json")).unwrap();
        let gs_variants = crate::entity_variants::decode(&gs_variants_raw).unwrap();
        assert_eq!(gs_variants.variants.len(), 4);
    }

    #[test]
    fn batch58_3d_tiles_splatting_compare_inspector_interactivity_interior() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. 3D Tiles Gaussian Splatting Comparison
        let gsc_data =
            std::fs::read(base.join("3d-tiles-gaussian-splatting-comparison.json")).unwrap();
        let gsc_entities = decode(&gsc_data).unwrap();
        assert_eq!(gsc_entities.len(), 4);
        assert!(matches!(gsc_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(gsc_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(gsc_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gsc_entities[3].shape, Shape::Rectangle { .. }));
        let gsc_variants_raw =
            std::fs::read(base.join("3d-tiles-gaussian-splatting-comparison.variants.json"))
                .unwrap();
        let gsc_variants = crate::entity_variants::decode(&gsc_variants_raw).unwrap();
        assert_eq!(gsc_variants.variants.len(), 4);

        // 2. 3D Tiles Inspector
        let ins_data = std::fs::read(base.join("3d-tiles-inspector.json")).unwrap();
        let ins_entities = decode(&ins_data).unwrap();
        assert_eq!(ins_entities.len(), 4);
        assert!(matches!(ins_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ins_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ins_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ins_entities[3].shape, Shape::Rectangle { .. }));
        let ins_variants_raw =
            std::fs::read(base.join("3d-tiles-inspector.variants.json")).unwrap();
        let ins_variants = crate::entity_variants::decode(&ins_variants_raw).unwrap();
        assert_eq!(ins_variants.variants.len(), 4);

        // 3. 3D Tiles Interactivity
        let act_data = std::fs::read(base.join("3d-tiles-interactivity.json")).unwrap();
        let act_entities = decode(&act_data).unwrap();
        assert_eq!(act_entities.len(), 4);
        assert!(matches!(act_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(act_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(act_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(act_entities[3].shape, Shape::Rectangle { .. }));
        let act_variants_raw =
            std::fs::read(base.join("3d-tiles-interactivity.variants.json")).unwrap();
        let act_variants = crate::entity_variants::decode(&act_variants_raw).unwrap();
        assert_eq!(act_variants.variants.len(), 4);

        // 4. 3D Tiles Interior
        let itr_data = std::fs::read(base.join("3d-tiles-interior.json")).unwrap();
        let itr_entities = decode(&itr_data).unwrap();
        assert_eq!(itr_entities.len(), 4);
        assert!(matches!(itr_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(itr_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(itr_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(itr_entities[3].shape, Shape::Rectangle { .. }));
        let itr_variants_raw = std::fs::read(base.join("3d-tiles-interior.variants.json")).unwrap();
        let itr_variants = crate::entity_variants::decode(&itr_variants_raw).unwrap();
        assert_eq!(itr_variants.variants.len(), 4);
    }

    #[test]
    fn batch59_3d_tiles_nga_gpm_perf_photogrammetry_classification() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. 3D Tiles NGA GPM Visualization
        let gpm_data = std::fs::read(base.join("3d-tiles-nga-gpm-visualization.json")).unwrap();
        let gpm_entities = decode(&gpm_data).unwrap();
        assert_eq!(gpm_entities.len(), 4);
        assert!(matches!(gpm_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(gpm_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(gpm_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gpm_entities[3].shape, Shape::Rectangle { .. }));
        let gpm_variants_raw =
            std::fs::read(base.join("3d-tiles-nga-gpm-visualization.variants.json")).unwrap();
        let gpm_variants = crate::entity_variants::decode(&gpm_variants_raw).unwrap();
        assert_eq!(gpm_variants.variants.len(), 4);

        // 2. 3D Tiles Performance Testing Dev
        let perf_data = std::fs::read(base.join("3d-tiles-performance-testing-dev.json")).unwrap();
        let perf_entities = decode(&perf_data).unwrap();
        assert_eq!(perf_entities.len(), 4);
        assert!(matches!(perf_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(perf_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(perf_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(perf_entities[3].shape, Shape::Rectangle { .. }));
        let perf_variants_raw =
            std::fs::read(base.join("3d-tiles-performance-testing-dev.variants.json")).unwrap();
        let perf_variants = crate::entity_variants::decode(&perf_variants_raw).unwrap();
        assert_eq!(perf_variants.variants.len(), 4);

        // 3. 3D Tiles Photogrammetry
        let pg_data = std::fs::read(base.join("3d-tiles-photogrammetry.json")).unwrap();
        let pg_entities = decode(&pg_data).unwrap();
        assert_eq!(pg_entities.len(), 4);
        assert!(matches!(pg_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(pg_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(pg_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pg_entities[3].shape, Shape::Rectangle { .. }));
        let pg_variants_raw =
            std::fs::read(base.join("3d-tiles-photogrammetry.variants.json")).unwrap();
        let pg_variants = crate::entity_variants::decode(&pg_variants_raw).unwrap();
        assert_eq!(pg_variants.variants.len(), 4);

        // 4. 3D Tiles Photogrammetry Classification
        let pgc_data =
            std::fs::read(base.join("3d-tiles-photogrammetry-classification.json")).unwrap();
        let pgc_entities = decode(&pgc_data).unwrap();
        assert_eq!(pgc_entities.len(), 4);
        assert!(matches!(pgc_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(pgc_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(pgc_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pgc_entities[3].shape, Shape::Rectangle { .. }));
        let pgc_variants_raw =
            std::fs::read(base.join("3d-tiles-photogrammetry-classification.variants.json"))
                .unwrap();
        let pgc_variants = crate::entity_variants::decode(&pgc_variants_raw).unwrap();
        assert_eq!(pgc_variants.variants.len(), 4);
    }

    #[test]
    fn batch60_3d_tiles_picking_dev_point_cloud_shading() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. 3D Tiles Picking Dev
        let pdev_data = std::fs::read(base.join("3d-tiles-picking-dev.json")).unwrap();
        let pdev_entities = decode(&pdev_data).unwrap();
        assert_eq!(pdev_entities.len(), 4);
        assert!(matches!(pdev_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(pdev_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(pdev_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pdev_entities[3].shape, Shape::Rectangle { .. }));
        let pdev_variants_raw =
            std::fs::read(base.join("3d-tiles-picking-dev.variants.json")).unwrap();
        let pdev_variants = crate::entity_variants::decode(&pdev_variants_raw).unwrap();
        assert_eq!(pdev_variants.variants.len(), 4);

        // 2. 3D Tiles Point Cloud
        let pc_data = std::fs::read(base.join("3d-tiles-point-cloud.json")).unwrap();
        let pc_entities = decode(&pc_data).unwrap();
        assert_eq!(pc_entities.len(), 4);
        assert!(matches!(pc_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(pc_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(pc_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pc_entities[3].shape, Shape::Rectangle { .. }));
        let pc_variants_raw =
            std::fs::read(base.join("3d-tiles-point-cloud.variants.json")).unwrap();
        let pc_variants = crate::entity_variants::decode(&pc_variants_raw).unwrap();
        assert_eq!(pc_variants.variants.len(), 4);

        // 3. 3D Tiles Point Cloud Classification
        let pcc_data =
            std::fs::read(base.join("3d-tiles-point-cloud-classification.json")).unwrap();
        let pcc_entities = decode(&pcc_data).unwrap();
        assert_eq!(pcc_entities.len(), 4);
        assert!(matches!(pcc_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(pcc_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(pcc_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pcc_entities[3].shape, Shape::Rectangle { .. }));
        let pcc_variants_raw =
            std::fs::read(base.join("3d-tiles-point-cloud-classification.variants.json")).unwrap();
        let pcc_variants = crate::entity_variants::decode(&pcc_variants_raw).unwrap();
        assert_eq!(pcc_variants.variants.len(), 4);

        // 4. 3D Tiles Point Cloud Shading
        let pcs_data = std::fs::read(base.join("3d-tiles-point-cloud-shading.json")).unwrap();
        let pcs_entities = decode(&pcs_data).unwrap();
        assert_eq!(pcs_entities.len(), 4);
        assert!(matches!(pcs_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(pcs_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(pcs_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pcs_entities[3].shape, Shape::Rectangle { .. }));
        let pcs_variants_raw =
            std::fs::read(base.join("3d-tiles-point-cloud-shading.variants.json")).unwrap();
        let pcs_variants = crate::entity_variants::decode(&pcs_variants_raw).unwrap();
        assert_eq!(pcs_variants.variants.len(), 4);
    }

    #[test]
    fn batch61_3d_tiles_point_cloud_styling_river_split_terrain() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. 3D Tiles Point Cloud Styling
        let pcs_data = std::fs::read(base.join("3d-tiles-point-cloud-styling.json")).unwrap();
        let pcs_entities = decode(&pcs_data).unwrap();
        assert_eq!(pcs_entities.len(), 4);
        assert!(matches!(pcs_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(pcs_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(pcs_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pcs_entities[3].shape, Shape::Rectangle { .. }));
        let pcs_variants_raw =
            std::fs::read(base.join("3d-tiles-point-cloud-styling.variants.json")).unwrap();
        let pcs_variants = crate::entity_variants::decode(&pcs_variants_raw).unwrap();
        assert_eq!(pcs_variants.variants.len(), 4);

        // 2. 3D Tiles Property LOD River
        let riv_data = std::fs::read(base.join("3d-tiles-property-lod-river.json")).unwrap();
        let riv_entities = decode(&riv_data).unwrap();
        assert_eq!(riv_entities.len(), 4);
        assert!(matches!(riv_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(riv_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(riv_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(riv_entities[3].shape, Shape::Rectangle { .. }));
        let riv_variants_raw =
            std::fs::read(base.join("3d-tiles-property-lod-river.variants.json")).unwrap();
        let riv_variants = crate::entity_variants::decode(&riv_variants_raw).unwrap();
        assert_eq!(riv_variants.variants.len(), 4);

        // 3. 3D Tiles Split Dev
        let sp_data = std::fs::read(base.join("3d-tiles-split-dev.json")).unwrap();
        let sp_entities = decode(&sp_data).unwrap();
        assert_eq!(sp_entities.len(), 4);
        assert!(matches!(sp_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(sp_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(sp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(sp_entities[3].shape, Shape::Rectangle { .. }));
        let sp_variants_raw = std::fs::read(base.join("3d-tiles-split-dev.variants.json")).unwrap();
        let sp_variants = crate::entity_variants::decode(&sp_variants_raw).unwrap();
        assert_eq!(sp_variants.variants.len(), 4);

        // 4. 3D Tiles Terrain Classification
        let tc_data = std::fs::read(base.join("3d-tiles-terrain-classification.json")).unwrap();
        let tc_entities = decode(&tc_data).unwrap();
        assert_eq!(tc_entities.len(), 4);
        assert!(matches!(tc_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(tc_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(tc_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(tc_entities[3].shape, Shape::Rectangle { .. }));
        let tc_variants_raw =
            std::fs::read(base.join("3d-tiles-terrain-classification.variants.json")).unwrap();
        let tc_variants = crate::entity_variants::decode(&tc_variants_raw).unwrap();
        assert_eq!(tc_variants.variants.len(), 4);
    }

    #[test]
    fn batch62_3d_tiles_vertical_exag_aec_design_clipping_elements() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. 3D Tiles Vertical Exaggeration
        let ve_data = std::fs::read(base.join("3d-tiles-vertical-exaggeration.json")).unwrap();
        let ve_entities = decode(&ve_data).unwrap();
        assert_eq!(ve_entities.len(), 4);
        assert!(matches!(ve_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ve_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ve_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ve_entities[3].shape, Shape::Rectangle { .. }));
        let ve_variants_raw =
            std::fs::read(base.join("3d-tiles-vertical-exaggeration.variants.json")).unwrap();
        let ve_variants = crate::entity_variants::decode(&ve_variants_raw).unwrap();
        assert_eq!(ve_variants.variants.len(), 4);

        // 2. AEC Architectural Design
        let ad_data = std::fs::read(base.join("aec-architectural-design.json")).unwrap();
        let ad_entities = decode(&ad_data).unwrap();
        assert_eq!(ad_entities.len(), 4);
        assert!(matches!(ad_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ad_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ad_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ad_entities[3].shape, Shape::Rectangle { .. }));
        let ad_variants_raw =
            std::fs::read(base.join("aec-architectural-design.variants.json")).unwrap();
        let ad_variants = crate::entity_variants::decode(&ad_variants_raw).unwrap();
        assert_eq!(ad_variants.variants.len(), 4);

        // 3. AEC Clipping
        let ac_data = std::fs::read(base.join("aec-clipping.json")).unwrap();
        let ac_entities = decode(&ac_data).unwrap();
        assert_eq!(ac_entities.len(), 4);
        assert!(matches!(ac_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ac_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ac_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ac_entities[3].shape, Shape::Rectangle { .. }));
        let ac_variants_raw = std::fs::read(base.join("aec-clipping.variants.json")).unwrap();
        let ac_variants = crate::entity_variants::decode(&ac_variants_raw).unwrap();
        assert_eq!(ac_variants.variants.len(), 4);

        // 4. AEC Elements API Query
        let eq_data = std::fs::read(base.join("aec-elements-api-query.json")).unwrap();
        let eq_entities = decode(&eq_data).unwrap();
        assert_eq!(eq_entities.len(), 4);
        assert!(matches!(eq_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(eq_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(eq_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(eq_entities[3].shape, Shape::Rectangle { .. }));
        let eq_variants_raw =
            std::fs::read(base.join("aec-elements-api-query.variants.json")).unwrap();
        let eq_variants = crate::entity_variants::decode(&eq_variants_raw).unwrap();
        assert_eq!(eq_variants.variants.len(), 4);
    }

    #[test]
    fn batch63_aec_isolate_metadata_snapping_filtering() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. AEC Isolate by Category
        let ic_data = std::fs::read(base.join("aec-isolate-by-category.json")).unwrap();
        let ic_entities = decode(&ic_data).unwrap();
        assert_eq!(ic_entities.len(), 6);
        assert!(matches!(ic_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ic_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ic_entities[2].shape, Shape::Cylinder { .. }));
        assert!(matches!(ic_entities[3].shape, Shape::Box { .. }));
        assert!(matches!(ic_entities[4].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ic_entities[5].shape, Shape::Rectangle { .. }));
        let ic_variants_raw =
            std::fs::read(base.join("aec-isolate-by-category.variants.json")).unwrap();
        let ic_variants = crate::entity_variants::decode(&ic_variants_raw).unwrap();
        assert_eq!(ic_variants.variants.len(), 6);

        // 2. AEC Metadata Styling
        let ms_data = std::fs::read(base.join("aec-metadata-styling.json")).unwrap();
        let ms_entities = decode(&ms_data).unwrap();
        assert_eq!(ms_entities.len(), 5);
        assert!(matches!(ms_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ms_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ms_entities[2].shape, Shape::Cylinder { .. }));
        assert!(matches!(ms_entities[3].shape, Shape::Box { .. }));
        assert!(matches!(ms_entities[4].shape, Shape::Rectangle { .. }));
        let ms_variants_raw =
            std::fs::read(base.join("aec-metadata-styling.variants.json")).unwrap();
        let ms_variants = crate::entity_variants::decode(&ms_variants_raw).unwrap();
        assert_eq!(ms_variants.variants.len(), 4);

        // 3. AEC Snapping
        let sn_data = std::fs::read(base.join("aec-snapping.json")).unwrap();
        let sn_entities = decode(&sn_data).unwrap();
        assert_eq!(sn_entities.len(), 6);
        assert!(matches!(sn_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(sn_entities[1].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(sn_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(sn_entities[3].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(sn_entities[4].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(sn_entities[5].shape, Shape::Rectangle { .. }));
        let sn_variants_raw = std::fs::read(base.join("aec-snapping.variants.json")).unwrap();
        let sn_variants = crate::entity_variants::decode(&sn_variants_raw).unwrap();
        assert_eq!(sn_variants.variants.len(), 4);

        // 4. AEC Tileset Metadata Filtering
        let tf_data = std::fs::read(base.join("aec-tileset-metadata-filtering.json")).unwrap();
        let tf_entities = decode(&tf_data).unwrap();
        assert_eq!(tf_entities.len(), 5);
        assert!(matches!(tf_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(tf_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(tf_entities[2].shape, Shape::Box { .. }));
        assert!(matches!(tf_entities[3].shape, Shape::Box { .. }));
        assert!(matches!(tf_entities[4].shape, Shape::Rectangle { .. }));
        let tf_variants_raw =
            std::fs::read(base.join("aec-tileset-metadata-filtering.variants.json")).unwrap();
        let tf_variants = crate::entity_variants::decode(&tf_variants_raw).unwrap();
        assert_eq!(tf_variants.variants.len(), 4);
    }

    #[test]
    fn batch64_aerometrex_arcgis_arcticdem_inspector() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Aerometrex San Francisco
        let sf_data = std::fs::read(base.join("aerometrex-san-francisco.json")).unwrap();
        let sf_entities = decode(&sf_data).unwrap();
        assert_eq!(sf_entities.len(), 5);
        assert!(matches!(sf_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(sf_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(sf_entities[2].shape, Shape::Box { .. }));
        assert!(matches!(sf_entities[3].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(sf_entities[4].shape, Shape::Rectangle { .. }));
        let sf_variants_raw =
            std::fs::read(base.join("aerometrex-san-francisco.variants.json")).unwrap();
        let sf_variants = crate::entity_variants::decode(&sf_variants_raw).unwrap();
        assert_eq!(sf_variants.variants.len(), 4);

        // 2. ArcGIS Tiled Elevation Terrain
        let ag_data = std::fs::read(base.join("arcgis-tiled-elevation-terrain.json")).unwrap();
        let ag_entities = decode(&ag_data).unwrap();
        assert_eq!(ag_entities.len(), 4);
        assert!(matches!(ag_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ag_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ag_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ag_entities[3].shape, Shape::Rectangle { .. }));
        let ag_variants_raw =
            std::fs::read(base.join("arcgis-tiled-elevation-terrain.variants.json")).unwrap();
        let ag_variants = crate::entity_variants::decode(&ag_variants_raw).unwrap();
        assert_eq!(ag_variants.variants.len(), 4);

        // 3. ArcticDEM
        let ad_data = std::fs::read(base.join("arcticdem.json")).unwrap();
        let ad_entities = decode(&ad_data).unwrap();
        assert_eq!(ad_entities.len(), 4);
        assert!(matches!(ad_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ad_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ad_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ad_entities[3].shape, Shape::Rectangle { .. }));
        let ad_variants_raw = std::fs::read(base.join("arcticdem.variants.json")).unwrap();
        let ad_variants = crate::entity_variants::decode(&ad_variants_raw).unwrap();
        assert_eq!(ad_variants.variants.len(), 4);

        // 4. Cesium Inspector
        let ci_data = std::fs::read(base.join("cesium-inspector.json")).unwrap();
        let ci_entities = decode(&ci_data).unwrap();
        assert_eq!(ci_entities.len(), 4);
        assert!(matches!(ci_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ci_entities[1].shape, Shape::Rectangle { .. }));
        assert!(matches!(ci_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ci_entities[3].shape, Shape::Cylinder { .. }));
        let ci_variants_raw = std::fs::read(base.join("cesium-inspector.variants.json")).unwrap();
        let ci_variants = crate::entity_variants::decode(&ci_variants_raw).unwrap();
        assert_eq!(ci_variants.variants.len(), 4);
    }

    #[test]
    fn batch65_osm_worldterrain_clampto3d_classification() {
        let base =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/sandcastle/full");

        // 1. Cesium OSM Buildings
        let ob_data = std::fs::read(base.join("cesium-osm-buildings.json")).unwrap();
        let ob_entities = decode(&ob_data).unwrap();
        assert_eq!(ob_entities.len(), 5);
        assert!(matches!(ob_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ob_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ob_entities[2].shape, Shape::Box { .. }));
        assert!(matches!(ob_entities[3].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ob_entities[4].shape, Shape::Rectangle { .. }));
        let ob_variants_raw =
            std::fs::read(base.join("cesium-osm-buildings.variants.json")).unwrap();
        let ob_variants = crate::entity_variants::decode(&ob_variants_raw).unwrap();
        assert_eq!(ob_variants.variants.len(), 4);

        // 2. Cesium World Terrain
        let wt_data = std::fs::read(base.join("cesium-world-terrain.json")).unwrap();
        let wt_entities = decode(&wt_data).unwrap();
        assert_eq!(wt_entities.len(), 4);
        assert!(matches!(wt_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(wt_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(wt_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(wt_entities[3].shape, Shape::Rectangle { .. }));
        let wt_variants_raw =
            std::fs::read(base.join("cesium-world-terrain.variants.json")).unwrap();
        let wt_variants = crate::entity_variants::decode(&wt_variants_raw).unwrap();
        assert_eq!(wt_variants.variants.len(), 4);

        // 3. Clamp to 3D Model
        let cm_data = std::fs::read(base.join("clamp-to-3d-model.json")).unwrap();
        let cm_entities = decode(&cm_data).unwrap();
        assert_eq!(cm_entities.len(), 4);
        assert!(matches!(cm_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(cm_entities[1].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cm_entities[2].shape, Shape::Cylinder { .. }));
        assert!(matches!(cm_entities[3].shape, Shape::Rectangle { .. }));
        let cm_variants_raw = std::fs::read(base.join("clamp-to-3d-model.variants.json")).unwrap();
        let cm_variants = crate::entity_variants::decode(&cm_variants_raw).unwrap();
        assert_eq!(cm_variants.variants.len(), 4);

        // 4. Classification
        let cl_data = std::fs::read(base.join("classification.json")).unwrap();
        let cl_entities = decode(&cl_data).unwrap();
        assert_eq!(cl_entities.len(), 5);
        assert!(matches!(cl_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(cl_entities[1].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cl_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cl_entities[3].shape, Shape::Cylinder { .. }));
        assert!(matches!(cl_entities[4].shape, Shape::Rectangle { .. }));
        let cl_variants_raw = std::fs::read(base.join("classification.variants.json")).unwrap();
        let cl_variants = crate::entity_variants::decode(&cl_variants_raw).unwrap();
        assert_eq!(cl_variants.variants.len(), 4);
    }

    #[test]
    fn batch66_classificationtypes_clientsnapping_clippingperf_clippingregions() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Classification Types
        let ct_data = std::fs::read(base.join("classification-types.json")).unwrap();
        let ct_entities = decode(&ct_data).unwrap();
        assert_eq!(ct_entities.len(), 4);
        assert!(matches!(ct_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ct_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ct_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ct_entities[3].shape, Shape::Rectangle { .. }));
        let ct_variants_raw =
            std::fs::read(base.join("classification-types.variants.json")).unwrap();
        let ct_variants = crate::entity_variants::decode(&ct_variants_raw).unwrap();
        assert_eq!(ct_variants.variants.len(), 4);

        // 2. Client-side Snapping - Dev
        let cs_data = std::fs::read(base.join("client-side-snapping-dev.json")).unwrap();
        let cs_entities = decode(&cs_data).unwrap();
        assert_eq!(cs_entities.len(), 4);
        assert!(matches!(cs_entities[0].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cs_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(cs_entities[2].shape, Shape::Box { .. }));
        assert!(matches!(cs_entities[3].shape, Shape::Rectangle { .. }));
        let cs_variants_raw =
            std::fs::read(base.join("client-side-snapping-dev.variants.json")).unwrap();
        let cs_variants = crate::entity_variants::decode(&cs_variants_raw).unwrap();
        assert_eq!(cs_variants.variants.len(), 4);

        // 3. Clipping Performance - Dev
        let cp_data = std::fs::read(base.join("clipping-performance-dev.json")).unwrap();
        let cp_entities = decode(&cp_data).unwrap();
        assert_eq!(cp_entities.len(), 4);
        assert!(matches!(cp_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(cp_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(cp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cp_entities[3].shape, Shape::Rectangle { .. }));
        let cp_variants_raw =
            std::fs::read(base.join("clipping-performance-dev.variants.json")).unwrap();
        let cp_variants = crate::entity_variants::decode(&cp_variants_raw).unwrap();
        assert_eq!(cp_variants.variants.len(), 4);

        // 4. Clipping Regions
        let cr_data = std::fs::read(base.join("clipping-regions.json")).unwrap();
        let cr_entities = decode(&cr_data).unwrap();
        assert_eq!(cr_entities.len(), 4);
        assert!(matches!(cr_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(cr_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(cr_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cr_entities[3].shape, Shape::Rectangle { .. }));
        let cr_variants_raw = std::fs::read(base.join("clipping-regions.variants.json")).unwrap();
        let cr_variants = crate::entity_variants::decode(&cr_variants_raw).unwrap();
        assert_eq!(cr_variants.variants.len(), 4);
    }

    #[test]
    fn batch67_constantlod_customdatasource_customgeocoder_custompostprocess() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Constant LOD - Dev
        let cl_data = std::fs::read(base.join("constant-lod-dev.json")).unwrap();
        let cl_entities = decode(&cl_data).unwrap();
        assert_eq!(cl_entities.len(), 4);
        assert!(matches!(cl_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(cl_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(cl_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cl_entities[3].shape, Shape::Rectangle { .. }));
        let cl_variants_raw = std::fs::read(base.join("constant-lod-dev.variants.json")).unwrap();
        let cl_variants = crate::entity_variants::decode(&cl_variants_raw).unwrap();
        assert_eq!(cl_variants.variants.len(), 4);

        // 2. Custom DataSource
        let ds_data = std::fs::read(base.join("custom-datasource.json")).unwrap();
        let ds_entities = decode(&ds_data).unwrap();
        assert_eq!(ds_entities.len(), 4);
        assert!(matches!(ds_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(ds_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(ds_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ds_entities[3].shape, Shape::Rectangle { .. }));
        let ds_variants_raw = std::fs::read(base.join("custom-datasource.variants.json")).unwrap();
        let ds_variants = crate::entity_variants::decode(&ds_variants_raw).unwrap();
        assert_eq!(ds_variants.variants.len(), 4);

        // 3. Custom Geocoder
        let cg_data = std::fs::read(base.join("custom-geocoder.json")).unwrap();
        let cg_entities = decode(&cg_data).unwrap();
        assert_eq!(cg_entities.len(), 4);
        assert!(matches!(cg_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(cg_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(cg_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cg_entities[3].shape, Shape::Rectangle { .. }));
        let cg_variants_raw = std::fs::read(base.join("custom-geocoder.variants.json")).unwrap();
        let cg_variants = crate::entity_variants::decode(&cg_variants_raw).unwrap();
        assert_eq!(cg_variants.variants.len(), 4);

        // 4. Custom Per-Feature Post Process
        let cp_data = std::fs::read(base.join("custom-per-feature-post-process.json")).unwrap();
        let cp_entities = decode(&cp_data).unwrap();
        assert_eq!(cp_entities.len(), 4);
        assert!(matches!(cp_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(cp_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(cp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cp_entities[3].shape, Shape::Rectangle { .. }));
        let cp_variants_raw =
            std::fs::read(base.join("custom-per-feature-post-process.variants.json")).unwrap();
        let cp_variants = crate::entity_variants::decode(&cp_variants_raw).unwrap();
        assert_eq!(cp_variants.variants.len(), 4);
    }

    #[test]
    fn batch68_custompostprocess_customprimitive_customshaders3dtiles_customshadersmodels() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Custom Post Process
        let pp_data = std::fs::read(base.join("custom-post-process.json")).unwrap();
        let pp_entities = decode(&pp_data).unwrap();
        assert_eq!(pp_entities.len(), 4);
        assert!(matches!(pp_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(pp_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(pp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pp_entities[3].shape, Shape::Rectangle { .. }));
        let pp_variants_raw =
            std::fs::read(base.join("custom-post-process.variants.json")).unwrap();
        let pp_variants = crate::entity_variants::decode(&pp_variants_raw).unwrap();
        assert_eq!(pp_variants.variants.len(), 4);

        // 2. Custom Primitive - Dev
        let cp_data = std::fs::read(base.join("custom-primitive-dev.json")).unwrap();
        let cp_entities = decode(&cp_data).unwrap();
        assert_eq!(cp_entities.len(), 4);
        assert!(matches!(cp_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(cp_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(cp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cp_entities[3].shape, Shape::Rectangle { .. }));
        let cp_variants_raw =
            std::fs::read(base.join("custom-primitive-dev.variants.json")).unwrap();
        let cp_variants = crate::entity_variants::decode(&cp_variants_raw).unwrap();
        assert_eq!(cp_variants.variants.len(), 4);

        // 3. Custom Shaders 3D Tiles
        let st_data = std::fs::read(base.join("custom-shaders-3d-tiles.json")).unwrap();
        let st_entities = decode(&st_data).unwrap();
        assert_eq!(st_entities.len(), 4);
        assert!(matches!(st_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(st_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(st_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(st_entities[3].shape, Shape::Rectangle { .. }));
        let st_variants_raw =
            std::fs::read(base.join("custom-shaders-3d-tiles.variants.json")).unwrap();
        let st_variants = crate::entity_variants::decode(&st_variants_raw).unwrap();
        assert_eq!(st_variants.variants.len(), 4);

        // 4. Custom Shaders Models
        let sm_data = std::fs::read(base.join("custom-shaders-models.json")).unwrap();
        let sm_entities = decode(&sm_data).unwrap();
        assert_eq!(sm_entities.len(), 4);
        assert!(matches!(sm_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(sm_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(sm_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(sm_entities[3].shape, Shape::Rectangle { .. }));
        let sm_variants_raw =
            std::fs::read(base.join("custom-shaders-models.variants.json")).unwrap();
        let sm_variants = crate::entity_variants::decode(&sm_variants_raw).unwrap();
        assert_eq!(sm_variants.variants.len(), 4);
    }

    #[test]
    fn batch69_customshaderspropertytextures_czml3dtiles_depthoffield_drapeimageryon3dtiles() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Custom Shaders Property Textures
        let pt_data = std::fs::read(base.join("custom-shaders-property-textures.json")).unwrap();
        let pt_entities = decode(&pt_data).unwrap();
        assert_eq!(pt_entities.len(), 4);
        assert!(matches!(pt_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(pt_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(pt_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pt_entities[3].shape, Shape::Rectangle { .. }));
        let pt_variants_raw =
            std::fs::read(base.join("custom-shaders-property-textures.variants.json")).unwrap();
        let pt_variants = crate::entity_variants::decode(&pt_variants_raw).unwrap();
        assert_eq!(pt_variants.variants.len(), 4);

        // 2. CZML 3D Tiles
        let cz_data = std::fs::read(base.join("czml-3d-tiles.json")).unwrap();
        let cz_entities = decode(&cz_data).unwrap();
        assert_eq!(cz_entities.len(), 4);
        assert!(matches!(cz_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(cz_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(cz_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(cz_entities[3].shape, Shape::Rectangle { .. }));
        let cz_variants_raw = std::fs::read(base.join("czml-3d-tiles.variants.json")).unwrap();
        let cz_variants = crate::entity_variants::decode(&cz_variants_raw).unwrap();
        assert_eq!(cz_variants.variants.len(), 4);

        // 3. Depth of Field
        let df_data = std::fs::read(base.join("depth-of-field.json")).unwrap();
        let df_entities = decode(&df_data).unwrap();
        assert_eq!(df_entities.len(), 4);
        assert!(matches!(df_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(df_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(df_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(df_entities[3].shape, Shape::Rectangle { .. }));
        let df_variants_raw = std::fs::read(base.join("depth-of-field.variants.json")).unwrap();
        let df_variants = crate::entity_variants::decode(&df_variants_raw).unwrap();
        assert_eq!(df_variants.variants.len(), 4);

        // 4. Overlay Imagery on 3D Tiles
        let di_data = std::fs::read(base.join("drape-imagery-on-3d-tiles.json")).unwrap();
        let di_entities = decode(&di_data).unwrap();
        assert_eq!(di_entities.len(), 4);
        assert!(matches!(di_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(di_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(di_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(di_entities[3].shape, Shape::Rectangle { .. }));
        let di_variants_raw =
            std::fs::read(base.join("drape-imagery-on-3d-tiles.variants.json")).unwrap();
        let di_variants = crate::entity_variants::decode(&di_variants_raw).unwrap();
        assert_eq!(di_variants.variants.len(), 4);
    }

    #[test]
    fn batch70_edgevisibility_fxaa_geometryandappearances_globeinterior() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Edge Visibility - Dev
        let ev_data = std::fs::read(base.join("edge-visibility-dev.json")).unwrap();
        let ev_entities = decode(&ev_data).unwrap();
        assert_eq!(ev_entities.len(), 4);
        assert!(matches!(ev_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ev_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ev_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ev_entities[3].shape, Shape::Rectangle { .. }));
        let ev_variants_raw =
            std::fs::read(base.join("edge-visibility-dev.variants.json")).unwrap();
        let ev_variants = crate::entity_variants::decode(&ev_variants_raw).unwrap();
        assert_eq!(ev_variants.variants.len(), 4);

        // 2. FXAA
        let fx_data = std::fs::read(base.join("fxaa.json")).unwrap();
        let fx_entities = decode(&fx_data).unwrap();
        assert_eq!(fx_entities.len(), 4);
        assert!(matches!(fx_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(fx_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(fx_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(fx_entities[3].shape, Shape::Rectangle { .. }));
        let fx_variants_raw = std::fs::read(base.join("fxaa.variants.json")).unwrap();
        let fx_variants = crate::entity_variants::decode(&fx_variants_raw).unwrap();
        assert_eq!(fx_variants.variants.len(), 4);

        // 3. Geometry and Appearances - Dev
        let ga_data = std::fs::read(base.join("geometry-and-appearances-dev.json")).unwrap();
        let ga_entities = decode(&ga_data).unwrap();
        assert_eq!(ga_entities.len(), 4);
        assert!(matches!(ga_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ga_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ga_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ga_entities[3].shape, Shape::Rectangle { .. }));
        let ga_variants_raw =
            std::fs::read(base.join("geometry-and-appearances-dev.variants.json")).unwrap();
        let ga_variants = crate::entity_variants::decode(&ga_variants_raw).unwrap();
        assert_eq!(ga_variants.variants.len(), 4);

        // 4. Globe Interior
        let gi_data = std::fs::read(base.join("globe-interior.json")).unwrap();
        let gi_entities = decode(&gi_data).unwrap();
        assert_eq!(gi_entities.len(), 1);
        assert!(matches!(gi_entities[0].shape, Shape::Ellipsoid { .. }));
        let gi_variants_raw = std::fs::read(base.join("globe-interior.variants.json")).unwrap();
        let gi_variants = crate::entity_variants::decode(&gi_variants_raw).unwrap();
        assert_eq!(gi_variants.variants.len(), 4);
    }

    #[test]
    fn batch71_globematerials_watermask_translucency_gltfpbr() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Globe Materials – 3D Tiles Terrain
        let gt_data = std::fs::read(base.join("globe-materials-3d-tiles-terrain.json")).unwrap();
        let gt_entities = decode(&gt_data).unwrap();
        assert_eq!(gt_entities.len(), 4);
        assert!(matches!(gt_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(gt_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(gt_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gt_entities[3].shape, Shape::Rectangle { .. }));
        let gt_variants_raw =
            std::fs::read(base.join("globe-materials-3d-tiles-terrain.variants.json")).unwrap();
        let gt_variants = crate::entity_variants::decode(&gt_variants_raw).unwrap();
        assert_eq!(gt_variants.variants.len(), 4);

        // 2. Globe Materials – Water Mask Elevation Map
        let gw_data =
            std::fs::read(base.join("globe-materials-water-mask-elevation-map.json")).unwrap();
        let gw_entities = decode(&gw_data).unwrap();
        assert_eq!(gw_entities.len(), 4);
        assert!(matches!(gw_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(gw_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(gw_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gw_entities[3].shape, Shape::Rectangle { .. }));
        let gw_variants_raw =
            std::fs::read(base.join("globe-materials-water-mask-elevation-map.variants.json"))
                .unwrap();
        let gw_variants = crate::entity_variants::decode(&gw_variants_raw).unwrap();
        assert_eq!(gw_variants.variants.len(), 4);

        // 3. Globe Translucency
        let gl_data = std::fs::read(base.join("globe-translucency.json")).unwrap();
        let gl_entities = decode(&gl_data).unwrap();
        assert_eq!(gl_entities.len(), 4);
        assert!(matches!(gl_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(gl_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(gl_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gl_entities[3].shape, Shape::Rectangle { .. }));
        let gl_variants_raw = std::fs::read(base.join("globe-translucency.variants.json")).unwrap();
        let gl_variants = crate::entity_variants::decode(&gl_variants_raw).unwrap();
        assert_eq!(gl_variants.variants.len(), 4);

        // 4. glTF PBR Next
        let gp_data = std::fs::read(base.join("gltf-pbr-extensions.json")).unwrap();
        let gp_entities = decode(&gp_data).unwrap();
        assert_eq!(gp_entities.len(), 4);
        assert!(matches!(gp_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(gp_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(gp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gp_entities[3].shape, Shape::Rectangle { .. }));
        let gp_variants_raw =
            std::fs::read(base.join("gltf-pbr-extensions.variants.json")).unwrap();
        let gp_variants = crate::entity_variants::decode(&gp_variants_raw).unwrap();
        assert_eq!(gp_variants.variants.len(), 4);
    }

    #[test]
    fn batch72_gltfplanarfill_google2dtiles_customstyles_gee() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. glTF Planar Fill - Dev
        let pf_data = std::fs::read(base.join("gltf-planar-fill-dev.json")).unwrap();
        let pf_entities = decode(&pf_data).unwrap();
        assert_eq!(pf_entities.len(), 4);
        assert!(matches!(pf_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(pf_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(pf_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pf_entities[3].shape, Shape::Rectangle { .. }));
        let pf_variants_raw =
            std::fs::read(base.join("gltf-planar-fill-dev.variants.json")).unwrap();
        let pf_variants = crate::entity_variants::decode(&pf_variants_raw).unwrap();
        assert_eq!(pf_variants.variants.len(), 4);

        // 2. Google 2D Tiles
        let g2_data = std::fs::read(base.join("google-2d-tiles.json")).unwrap();
        let g2_entities = decode(&g2_data).unwrap();
        assert_eq!(g2_entities.len(), 4);
        assert!(matches!(g2_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(g2_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(g2_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(g2_entities[3].shape, Shape::Rectangle { .. }));
        let g2_variants_raw = std::fs::read(base.join("google-2d-tiles.variants.json")).unwrap();
        let g2_variants = crate::entity_variants::decode(&g2_variants_raw).unwrap();
        assert_eq!(g2_variants.variants.len(), 4);

        // 3. Google 2D Tiles with Custom Styles
        let gc_data = std::fs::read(base.join("google-2d-tiles-with-custom-styles.json")).unwrap();
        let gc_entities = decode(&gc_data).unwrap();
        assert_eq!(gc_entities.len(), 4);
        assert!(matches!(gc_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(gc_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(gc_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gc_entities[3].shape, Shape::Rectangle { .. }));
        let gc_variants_raw =
            std::fs::read(base.join("google-2d-tiles-with-custom-styles.variants.json")).unwrap();
        let gc_variants = crate::entity_variants::decode(&gc_variants_raw).unwrap();
        assert_eq!(gc_variants.variants.len(), 4);

        // 4. Google Earth Enterprise
        let ge_data = std::fs::read(base.join("google-earth-enterprise.json")).unwrap();
        let ge_entities = decode(&ge_data).unwrap();
        assert_eq!(ge_entities.len(), 4);
        assert!(matches!(ge_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ge_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ge_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ge_entities[3].shape, Shape::Rectangle { .. }));
        let ge_variants_raw =
            std::fs::read(base.join("google-earth-enterprise.variants.json")).unwrap();
        let ge_variants = crate::entity_variants::decode(&ge_variants_raw).unwrap();
        assert_eq!(ge_variants.variants.len(), 4);
    }

    #[test]
    fn batch73_googlephotorealistic_insert_streetview_groundprim() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Google Photorealistic 3D Tiles
        let gp_data = std::fs::read(base.join("google-photorealistic-3d-tiles.json")).unwrap();
        let gp_entities = decode(&gp_data).unwrap();
        assert_eq!(gp_entities.len(), 4);
        assert!(matches!(gp_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(gp_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(gp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gp_entities[3].shape, Shape::Rectangle { .. }));
        let gp_variants_raw =
            std::fs::read(base.join("google-photorealistic-3d-tiles.variants.json")).unwrap();
        let gp_variants = crate::entity_variants::decode(&gp_variants_raw).unwrap();
        assert_eq!(gp_variants.variants.len(), 4);

        // 2. Google Photorealistic 3D Tiles with Building Insert
        let gi_data =
            std::fs::read(base.join("google-photorealistic-3d-tiles-with-building-insert.json"))
                .unwrap();
        let gi_entities = decode(&gi_data).unwrap();
        assert_eq!(gi_entities.len(), 4);
        assert!(matches!(gi_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(gi_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(gi_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gi_entities[3].shape, Shape::Rectangle { .. }));
        let gi_variants_raw = std::fs::read(
            base.join("google-photorealistic-3d-tiles-with-building-insert.variants.json"),
        )
        .unwrap();
        let gi_variants = crate::entity_variants::decode(&gi_variants_raw).unwrap();
        assert_eq!(gi_variants.variants.len(), 4);

        // 3. Google Street View Panorama
        let gs_data = std::fs::read(base.join("google-streetview-panorama.json")).unwrap();
        let gs_entities = decode(&gs_data).unwrap();
        assert_eq!(gs_entities.len(), 4);
        assert!(matches!(gs_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(gs_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(gs_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gs_entities[3].shape, Shape::Rectangle { .. }));
        let gs_variants_raw =
            std::fs::read(base.join("google-streetview-panorama.variants.json")).unwrap();
        let gs_variants = crate::entity_variants::decode(&gs_variants_raw).unwrap();
        assert_eq!(gs_variants.variants.len(), 4);

        // 4. Ground Primitive - Dev
        let gv_data = std::fs::read(base.join("ground-primitive-dev.json")).unwrap();
        let gv_entities = decode(&gv_data).unwrap();
        assert_eq!(gv_entities.len(), 4);
        assert!(matches!(gv_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(gv_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(gv_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gv_entities[3].shape, Shape::Rectangle { .. }));
        let gv_variants_raw =
            std::fs::read(base.join("ground-primitive-dev.variants.json")).unwrap();
        let gv_variants = crate::entity_variants::decode(&gv_variants_raw).unwrap();
        assert_eq!(gv_variants.variants.len(), 4);
    }

    #[test]
    fn batch74_groundprimmat_hdr_hybridsnap_i3s() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Ground Primitive Materials - Dev
        let gpm_data = std::fs::read(base.join("ground-primitive-materials-dev.json")).unwrap();
        let gpm_entities = decode(&gpm_data).unwrap();
        assert_eq!(gpm_entities.len(), 4);
        assert!(matches!(gpm_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(gpm_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(gpm_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(gpm_entities[3].shape, Shape::Rectangle { .. }));
        let gpm_variants_raw =
            std::fs::read(base.join("ground-primitive-materials-dev.variants.json")).unwrap();
        let gpm_variants = crate::entity_variants::decode(&gpm_variants_raw).unwrap();
        assert_eq!(gpm_variants.variants.len(), 4);

        // 2. High Dynamic Range
        let hdr_data = std::fs::read(base.join("high-dynamic-range.json")).unwrap();
        let hdr_entities = decode(&hdr_data).unwrap();
        assert_eq!(hdr_entities.len(), 4);
        assert!(matches!(hdr_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(hdr_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(hdr_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(hdr_entities[3].shape, Shape::Rectangle { .. }));
        let hdr_variants_raw =
            std::fs::read(base.join("high-dynamic-range.variants.json")).unwrap();
        let hdr_variants = crate::entity_variants::decode(&hdr_variants_raw).unwrap();
        assert_eq!(hdr_variants.variants.len(), 4);

        // 3. Hybrid Snapping - Dev
        let hs_data = std::fs::read(base.join("hybrid-snapping-dev.json")).unwrap();
        let hs_entities = decode(&hs_data).unwrap();
        assert_eq!(hs_entities.len(), 4);
        assert!(matches!(hs_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(hs_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(hs_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(hs_entities[3].shape, Shape::Rectangle { .. }));
        let hs_variants_raw =
            std::fs::read(base.join("hybrid-snapping-dev.variants.json")).unwrap();
        let hs_variants = crate::entity_variants::decode(&hs_variants_raw).unwrap();
        assert_eq!(hs_variants.variants.len(), 4);

        // 4. I3S 3D Object Layer
        let i3s_data = std::fs::read(base.join("i3s-3d-object-layer.json")).unwrap();
        let i3s_entities = decode(&i3s_data).unwrap();
        assert_eq!(i3s_entities.len(), 4);
        assert!(matches!(i3s_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(i3s_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(i3s_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(i3s_entities[3].shape, Shape::Rectangle { .. }));
        let i3s_variants_raw =
            std::fs::read(base.join("i3s-3d-object-layer.variants.json")).unwrap();
        let i3s_variants = crate::entity_variants::decode(&i3s_variants_raw).unwrap();
        assert_eq!(i3s_variants.variants.len(), 4);
    }

    #[test]
    fn batch75_bsl_picking_integratedmesh_ibl() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. I3S Building Scene Layer
        let bsl_data = std::fs::read(base.join("i3s-building-scene-layer.json")).unwrap();
        let bsl_entities = decode(&bsl_data).unwrap();
        assert_eq!(bsl_entities.len(), 4);
        assert!(matches!(bsl_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(bsl_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(bsl_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(bsl_entities[3].shape, Shape::Rectangle { .. }));
        let bsl_variants_raw =
            std::fs::read(base.join("i3s-building-scene-layer.variants.json")).unwrap();
        let bsl_variants = crate::entity_variants::decode(&bsl_variants_raw).unwrap();
        assert_eq!(bsl_variants.variants.len(), 4);

        // 2. I3S Feature Picking
        let ifp_data = std::fs::read(base.join("i3s-feature-picking.json")).unwrap();
        let ifp_entities = decode(&ifp_data).unwrap();
        assert_eq!(ifp_entities.len(), 4);
        assert!(matches!(ifp_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ifp_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ifp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ifp_entities[3].shape, Shape::Rectangle { .. }));
        let ifp_variants_raw =
            std::fs::read(base.join("i3s-feature-picking.variants.json")).unwrap();
        let ifp_variants = crate::entity_variants::decode(&ifp_variants_raw).unwrap();
        assert_eq!(ifp_variants.variants.len(), 4);

        // 3. I3S Integrated Mesh Layer
        let im_data = std::fs::read(base.join("i3s-integratedmesh-layer.json")).unwrap();
        let im_entities = decode(&im_data).unwrap();
        assert_eq!(im_entities.len(), 4);
        assert!(matches!(im_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(im_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(im_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(im_entities[3].shape, Shape::Rectangle { .. }));
        let im_variants_raw =
            std::fs::read(base.join("i3s-integratedmesh-layer.variants.json")).unwrap();
        let im_variants = crate::entity_variants::decode(&im_variants_raw).unwrap();
        assert_eq!(im_variants.variants.len(), 4);

        // 4. Image-Based Lighting
        let ibl_data = std::fs::read(base.join("image-based-lighting.json")).unwrap();
        let ibl_entities = decode(&ibl_data).unwrap();
        assert_eq!(ibl_entities.len(), 4);
        assert!(matches!(ibl_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ibl_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ibl_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ibl_entities[3].shape, Shape::Rectangle { .. }));
        let ibl_variants_raw =
            std::fs::read(base.join("image-based-lighting.variants.json")).unwrap();
        let ibl_variants = crate::entity_variants::decode(&ibl_variants_raw).unwrap();
        assert_eq!(ibl_variants.variants.len(), 4);
    }

    #[test]
    fn batch76_ionassets_split_filters_imodel() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Imagery Assets available from ion
        let ia_data = std::fs::read(base.join("imagery-assets-available-from-ion.json")).unwrap();
        let ia_entities = decode(&ia_data).unwrap();
        assert_eq!(ia_entities.len(), 4);
        assert!(matches!(ia_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ia_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ia_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ia_entities[3].shape, Shape::Rectangle { .. }));
        let ia_variants_raw =
            std::fs::read(base.join("imagery-assets-available-from-ion.variants.json")).unwrap();
        let ia_variants = crate::entity_variants::decode(&ia_variants_raw).unwrap();
        assert_eq!(ia_variants.variants.len(), 4);

        // 2. Imagery Layers Split
        let ils_data = std::fs::read(base.join("imagery-layers-split.json")).unwrap();
        let ils_entities = decode(&ils_data).unwrap();
        assert_eq!(ils_entities.len(), 4);
        assert!(matches!(ils_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ils_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ils_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ils_entities[3].shape, Shape::Rectangle { .. }));
        let ils_variants_raw =
            std::fs::read(base.join("imagery-layers-split.variants.json")).unwrap();
        let ils_variants = crate::entity_variants::decode(&ils_variants_raw).unwrap();
        assert_eq!(ils_variants.variants.len(), 4);

        // 3. Imagery Layers Texture Filters
        let tf_data = std::fs::read(base.join("imagery-layers-texture-filters.json")).unwrap();
        let tf_entities = decode(&tf_data).unwrap();
        assert_eq!(tf_entities.len(), 4);
        assert!(matches!(tf_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(tf_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(tf_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(tf_entities[3].shape, Shape::Rectangle { .. }));
        let tf_variants_raw =
            std::fs::read(base.join("imagery-layers-texture-filters.variants.json")).unwrap();
        let tf_variants = crate::entity_variants::decode(&tf_variants_raw).unwrap();
        assert_eq!(tf_variants.variants.len(), 4);

        // 4. iModel Mesh Export Service
        let im_data = std::fs::read(base.join("imodel-mesh-export-service.json")).unwrap();
        let im_entities = decode(&im_data).unwrap();
        assert_eq!(im_entities.len(), 4);
        assert!(matches!(im_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(im_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(im_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(im_entities[3].shape, Shape::Rectangle { .. }));
        let im_variants_raw =
            std::fs::read(base.join("imodel-mesh-export-service.variants.json")).unwrap();
        let im_variants = crate::entity_variants::decode(&im_variants_raw).unwrap();
        assert_eq!(im_variants.variants.len(), 4);
    }

    #[test]
    fn batch77_ionsnap_itwin_splats_japan() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Ion Snapping - Dev
        let is_data = std::fs::read(base.join("ion-snapping-dev.json")).unwrap();
        let is_entities = decode(&is_data).unwrap();
        assert_eq!(is_entities.len(), 4);
        assert!(matches!(is_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(is_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(is_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(is_entities[3].shape, Shape::Rectangle { .. }));
        let is_variants_raw = std::fs::read(base.join("ion-snapping-dev.variants.json")).unwrap();
        let is_variants = crate::entity_variants::decode(&is_variants_raw).unwrap();
        assert_eq!(is_variants.variants.len(), 4);

        // 2. iTwin Feature Service
        let ifs_data = std::fs::read(base.join("itwin-feature-service.json")).unwrap();
        let ifs_entities = decode(&ifs_data).unwrap();
        assert_eq!(ifs_entities.len(), 4);
        assert!(matches!(ifs_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(ifs_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(ifs_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ifs_entities[3].shape, Shape::Rectangle { .. }));
        let ifs_variants_raw =
            std::fs::read(base.join("itwin-feature-service.variants.json")).unwrap();
        let ifs_variants = crate::entity_variants::decode(&ifs_variants_raw).unwrap();
        assert_eq!(ifs_variants.variants.len(), 4);

        // 3. iTwin Gaussian Splats
        let igs_data = std::fs::read(base.join("itwin-gaussian-splats.json")).unwrap();
        let igs_entities = decode(&igs_data).unwrap();
        assert_eq!(igs_entities.len(), 4);
        assert!(matches!(igs_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(igs_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(igs_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(igs_entities[3].shape, Shape::Rectangle { .. }));
        let igs_variants_raw =
            std::fs::read(base.join("itwin-gaussian-splats.variants.json")).unwrap();
        let igs_variants = crate::entity_variants::decode(&igs_variants_raw).unwrap();
        assert_eq!(igs_variants.variants.len(), 4);

        // 4. Japan Buildings
        let jb_data = std::fs::read(base.join("japan-buildings.json")).unwrap();
        let jb_entities = decode(&jb_data).unwrap();
        assert_eq!(jb_entities.len(), 4);
        assert!(matches!(jb_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(jb_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(jb_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(jb_entities[3].shape, Shape::Rectangle { .. }));
        let jb_variants_raw = std::fs::read(base.join("japan-buildings.variants.json")).unwrap();
        let jb_variants = crate::entity_variants::decode(&jb_variants_raw).unwrap();
        assert_eq!(jb_variants.variants.len(), 4);
    }

    #[test]
    fn batch78_restart_lensflare_clipping_mars() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. KHR_mesh_primitive_restart - Dev
        let kmpr_data = std::fs::read(base.join("khr-mesh-primitive-restart-dev.json")).unwrap();
        let kmpr_entities = decode(&kmpr_data).unwrap();
        assert_eq!(kmpr_entities.len(), 4);
        assert!(matches!(kmpr_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(kmpr_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(kmpr_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(kmpr_entities[3].shape, Shape::Rectangle { .. }));
        let kmpr_variants_raw =
            std::fs::read(base.join("khr-mesh-primitive-restart-dev.variants.json")).unwrap();
        let kmpr_variants = crate::entity_variants::decode(&kmpr_variants_raw).unwrap();
        assert_eq!(kmpr_variants.variants.len(), 4);

        // 2. LensFlare
        let lf_data = std::fs::read(base.join("lensflare.json")).unwrap();
        let lf_entities = decode(&lf_data).unwrap();
        assert_eq!(lf_entities.len(), 4);
        assert!(matches!(lf_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(lf_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(lf_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(lf_entities[3].shape, Shape::Rectangle { .. }));
        let lf_variants_raw = std::fs::read(base.join("lensflare.variants.json")).unwrap();
        let lf_variants = crate::entity_variants::decode(&lf_variants_raw).unwrap();
        assert_eq!(lf_variants.variants.len(), 4);

        // 3. Many Clipping Planes - Dev
        let mcp_data = std::fs::read(base.join("many-clipping-planes-dev.json")).unwrap();
        let mcp_entities = decode(&mcp_data).unwrap();
        assert_eq!(mcp_entities.len(), 4);
        assert!(matches!(mcp_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(mcp_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(mcp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(mcp_entities[3].shape, Shape::Rectangle { .. }));
        let mcp_variants_raw =
            std::fs::read(base.join("many-clipping-planes-dev.variants.json")).unwrap();
        let mcp_variants = crate::entity_variants::decode(&mcp_variants_raw).unwrap();
        assert_eq!(mcp_variants.variants.len(), 4);

        // 4. Mars
        let mars_data = std::fs::read(base.join("mars.json")).unwrap();
        let mars_entities = decode(&mars_data).unwrap();
        assert_eq!(mars_entities.len(), 4);
        assert!(matches!(mars_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(mars_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(mars_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(mars_entities[3].shape, Shape::Rectangle { .. }));
        let mars_variants_raw = std::fs::read(base.join("mars.variants.json")).unwrap();
        let mars_variants = crate::entity_variants::decode(&mars_variants_raw).unwrap();
        assert_eq!(mars_variants.variants.len(), 4);
    }

    #[test]
    fn batch79_glsl_montreal_moon_msaa() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Material with Custom GLSL
        let glsl_data = std::fs::read(base.join("material-with-custom-glsl.json")).unwrap();
        let glsl_entities = decode(&glsl_data).unwrap();
        assert_eq!(glsl_entities.len(), 4);
        assert!(matches!(glsl_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(glsl_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(glsl_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(glsl_entities[3].shape, Shape::Rectangle { .. }));
        let glsl_variants_raw =
            std::fs::read(base.join("material-with-custom-glsl.variants.json")).unwrap();
        let glsl_variants = crate::entity_variants::decode(&glsl_variants_raw).unwrap();
        assert_eq!(glsl_variants.variants.len(), 4);

        // 2. Montreal Point Cloud
        let mtl_data = std::fs::read(base.join("montreal-point-cloud.json")).unwrap();
        let mtl_entities = decode(&mtl_data).unwrap();
        assert_eq!(mtl_entities.len(), 4);
        assert!(matches!(mtl_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(mtl_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(mtl_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(mtl_entities[3].shape, Shape::Rectangle { .. }));
        let mtl_variants_raw =
            std::fs::read(base.join("montreal-point-cloud.variants.json")).unwrap();
        let mtl_variants = crate::entity_variants::decode(&mtl_variants_raw).unwrap();
        assert_eq!(mtl_variants.variants.len(), 4);

        // 3. Moon
        let moon_data = std::fs::read(base.join("moon.json")).unwrap();
        let moon_entities = decode(&moon_data).unwrap();
        assert_eq!(moon_entities.len(), 4);
        assert!(matches!(moon_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(moon_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(moon_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(moon_entities[3].shape, Shape::Rectangle { .. }));
        let moon_variants_raw = std::fs::read(base.join("moon.variants.json")).unwrap();
        let moon_variants = crate::entity_variants::decode(&moon_variants_raw).unwrap();
        assert_eq!(moon_variants.variants.len(), 4);

        // 4. MSAA
        let msaa_data = std::fs::read(base.join("msaa.json")).unwrap();
        let msaa_entities = decode(&msaa_data).unwrap();
        assert_eq!(msaa_entities.len(), 4);
        assert!(matches!(msaa_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(msaa_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(msaa_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(msaa_entities[3].shape, Shape::Rectangle { .. }));
        let msaa_variants_raw = std::fs::read(base.join("msaa.variants.json")).unwrap();
        let msaa_variants = crate::entity_variants::decode(&msaa_variants_raw).unwrap();
        assert_eq!(msaa_variants.variants.len(), 4);
    }

    #[test]
    fn batch80_multifrustum_shadows_synced_pamap() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Multifrustum Snapping - Dev
        let snap_data = std::fs::read(base.join("multifrustum-snapping-dev.json")).unwrap();
        let snap_entities = decode(&snap_data).unwrap();
        assert_eq!(snap_entities.len(), 4);
        assert!(matches!(snap_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(snap_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(snap_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(snap_entities[3].shape, Shape::Rectangle { .. }));
        let snap_variants_raw =
            std::fs::read(base.join("multifrustum-snapping-dev.variants.json")).unwrap();
        let snap_variants = crate::entity_variants::decode(&snap_variants_raw).unwrap();
        assert_eq!(snap_variants.variants.len(), 4);

        // 2. Multiple Shadows - Dev
        let shadow_data = std::fs::read(base.join("multiple-shadows-dev.json")).unwrap();
        let shadow_entities = decode(&shadow_data).unwrap();
        assert_eq!(shadow_entities.len(), 4);
        assert!(matches!(shadow_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(shadow_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(shadow_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(shadow_entities[3].shape, Shape::Rectangle { .. }));
        let shadow_variants_raw =
            std::fs::read(base.join("multiple-shadows-dev.variants.json")).unwrap();
        let shadow_variants = crate::entity_variants::decode(&shadow_variants_raw).unwrap();
        assert_eq!(shadow_variants.variants.len(), 4);

        // 3. Multiple Synced Views
        let sync_data = std::fs::read(base.join("multiple-synced-views.json")).unwrap();
        let sync_entities = decode(&sync_data).unwrap();
        assert_eq!(sync_entities.len(), 4);
        assert!(matches!(sync_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(sync_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(sync_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(sync_entities[3].shape, Shape::Rectangle { .. }));
        let sync_variants_raw =
            std::fs::read(base.join("multiple-synced-views.variants.json")).unwrap();
        let sync_variants = crate::entity_variants::decode(&sync_variants_raw).unwrap();
        assert_eq!(sync_variants.variants.len(), 4);

        // 4. PAMAP Terrain
        let pamap_data = std::fs::read(base.join("pamap-terrain.json")).unwrap();
        let pamap_entities = decode(&pamap_data).unwrap();
        assert_eq!(pamap_entities.len(), 4);
        assert!(matches!(pamap_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(pamap_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(pamap_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pamap_entities[3].shape, Shape::Rectangle { .. }));
        let pamap_variants_raw = std::fs::read(base.join("pamap-terrain.variants.json")).unwrap();
        let pamap_variants = crate::entity_variants::decode(&pamap_variants_raw).unwrap();
        assert_eq!(pamap_variants.variants.len(), 4);
    }

    #[test]
    fn batch81_panorama_particles_fireworks_tails() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Panorama
        let pano_data = std::fs::read(base.join("panorama.json")).unwrap();
        let pano_entities = decode(&pano_data).unwrap();
        assert_eq!(pano_entities.len(), 4);
        assert!(matches!(pano_entities[0].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pano_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(pano_entities[2].shape, Shape::Cylinder { .. }));
        assert!(matches!(pano_entities[3].shape, Shape::Rectangle { .. }));
        let pano_variants_raw = std::fs::read(base.join("panorama.variants.json")).unwrap();
        let pano_variants = crate::entity_variants::decode(&pano_variants_raw).unwrap();
        assert_eq!(pano_variants.variants.len(), 4);

        // 2. Particle System
        let particle_data = std::fs::read(base.join("particle-system.json")).unwrap();
        let particle_entities = decode(&particle_data).unwrap();
        assert_eq!(particle_entities.len(), 4);
        assert!(matches!(particle_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(particle_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(
            particle_entities[2].shape,
            Shape::Ellipsoid { .. }
        ));
        assert!(matches!(
            particle_entities[3].shape,
            Shape::Rectangle { .. }
        ));
        let particle_variants_raw =
            std::fs::read(base.join("particle-system.variants.json")).unwrap();
        let particle_variants = crate::entity_variants::decode(&particle_variants_raw).unwrap();
        assert_eq!(particle_variants.variants.len(), 4);

        // 3. Particle System Fireworks
        let fireworks_data = std::fs::read(base.join("particle-system-fireworks.json")).unwrap();
        let fireworks_entities = decode(&fireworks_data).unwrap();
        assert_eq!(fireworks_entities.len(), 4);
        assert!(matches!(
            fireworks_entities[0].shape,
            Shape::Ellipsoid { .. }
        ));
        assert!(matches!(fireworks_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(
            fireworks_entities[2].shape,
            Shape::Cylinder { .. }
        ));
        assert!(matches!(
            fireworks_entities[3].shape,
            Shape::Rectangle { .. }
        ));
        let fireworks_variants_raw =
            std::fs::read(base.join("particle-system-fireworks.variants.json")).unwrap();
        let fireworks_variants = crate::entity_variants::decode(&fireworks_variants_raw).unwrap();
        assert_eq!(fireworks_variants.variants.len(), 4);

        // 4. Particle System Tails
        let tails_data = std::fs::read(base.join("particle-system-tails.json")).unwrap();
        let tails_entities = decode(&tails_data).unwrap();
        assert_eq!(tails_entities.len(), 4);
        assert!(matches!(tails_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(tails_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(tails_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(tails_entities[3].shape, Shape::Rectangle { .. }));
        let tails_variants_raw =
            std::fs::read(base.join("particle-system-tails.variants.json")).unwrap();
        let tails_variants = crate::entity_variants::decode(&tails_variants_raw).unwrap();
        assert_eq!(tails_variants.variants.len(), 4);
    }

    #[test]
    fn batch82_weather_pbr_postprocess_materials() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Particle System Weather
        let weather_data = std::fs::read(base.join("particle-system-weather.json")).unwrap();
        let weather_entities = decode(&weather_data).unwrap();
        assert_eq!(weather_entities.len(), 4);
        assert!(matches!(weather_entities[0].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(weather_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(weather_entities[2].shape, Shape::Cylinder { .. }));
        assert!(matches!(weather_entities[3].shape, Shape::Rectangle { .. }));
        let weather_variants_raw =
            std::fs::read(base.join("particle-system-weather.variants.json")).unwrap();
        let weather_variants = crate::entity_variants::decode(&weather_variants_raw).unwrap();
        assert_eq!(weather_variants.variants.len(), 4);

        // 2. PBR Lighting - Dev
        let pbr_data = std::fs::read(base.join("pbr-lighting-dev.json")).unwrap();
        let pbr_entities = decode(&pbr_data).unwrap();
        assert_eq!(pbr_entities.len(), 4);
        assert!(matches!(pbr_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(pbr_entities[1].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pbr_entities[2].shape, Shape::Cylinder { .. }));
        assert!(matches!(pbr_entities[3].shape, Shape::Rectangle { .. }));
        let pbr_variants_raw = std::fs::read(base.join("pbr-lighting-dev.variants.json")).unwrap();
        let pbr_variants = crate::entity_variants::decode(&pbr_variants_raw).unwrap();
        assert_eq!(pbr_variants.variants.len(), 4);

        // 3. Per-Feature Post-Processing
        let post_data = std::fs::read(base.join("per-feature-post-processing.json")).unwrap();
        let post_entities = decode(&post_data).unwrap();
        assert_eq!(post_entities.len(), 4);
        assert!(matches!(post_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(post_entities[1].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(post_entities[2].shape, Shape::Cylinder { .. }));
        assert!(matches!(post_entities[3].shape, Shape::Rectangle { .. }));
        let post_variants_raw =
            std::fs::read(base.join("per-feature-post-processing.variants.json")).unwrap();
        let post_variants = crate::entity_variants::decode(&post_variants_raw).unwrap();
        assert_eq!(post_variants.variants.len(), 4);

        // 4. Physically-Based Materials
        let pbm_data = std::fs::read(base.join("physically-based-materials.json")).unwrap();
        let pbm_entities = decode(&pbm_data).unwrap();
        assert_eq!(pbm_entities.len(), 4);
        assert!(matches!(pbm_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(pbm_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(pbm_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pbm_entities[3].shape, Shape::Rectangle { .. }));
        let pbm_variants_raw =
            std::fs::read(base.join("physically-based-materials.variants.json")).unwrap();
        let pbm_variants = crate::entity_variants::decode(&pbm_variants_raw).unwrap();
        assert_eq!(pbm_variants.variants.len(), 4);
    }

    #[test]
    fn batch83_raypick_picking_polylines3d_postprocess() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Pick From Ray - Dev
        let ray_data = std::fs::read(base.join("pick-from-ray-dev.json")).unwrap();
        let ray_entities = decode(&ray_data).unwrap();
        assert_eq!(ray_entities.len(), 4);
        assert!(matches!(ray_entities[0].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ray_entities[1].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(ray_entities[2].shape, Shape::Box { .. }));
        assert!(matches!(ray_entities[3].shape, Shape::Rectangle { .. }));
        let ray_variants_raw = std::fs::read(base.join("pick-from-ray-dev.variants.json")).unwrap();
        let ray_variants = crate::entity_variants::decode(&ray_variants_raw).unwrap();
        assert_eq!(ray_variants.variants.len(), 4);

        // 2. Picking - Dev
        let picking_data = std::fs::read(base.join("picking-dev.json")).unwrap();
        let picking_entities = decode(&picking_data).unwrap();
        assert_eq!(picking_entities.len(), 4);
        assert!(matches!(picking_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(picking_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(picking_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(picking_entities[3].shape, Shape::Rectangle { .. }));
        let picking_variants_raw = std::fs::read(base.join("picking-dev.variants.json")).unwrap();
        let picking_variants = crate::entity_variants::decode(&picking_variants_raw).unwrap();
        assert_eq!(picking_variants.variants.len(), 4);

        // 3. Polylines on 3D Tiles
        let poly3d_data = std::fs::read(base.join("polylines-on-3d-tiles.json")).unwrap();
        let poly3d_entities = decode(&poly3d_data).unwrap();
        assert_eq!(poly3d_entities.len(), 4);
        assert!(matches!(poly3d_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(poly3d_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(poly3d_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(poly3d_entities[3].shape, Shape::Rectangle { .. }));
        let poly3d_variants_raw =
            std::fs::read(base.join("polylines-on-3d-tiles.variants.json")).unwrap();
        let poly3d_variants = crate::entity_variants::decode(&poly3d_variants_raw).unwrap();
        assert_eq!(poly3d_variants.variants.len(), 4);

        // 4. Post-Processing
        let post_data = std::fs::read(base.join("post-processing.json")).unwrap();
        let post_entities = decode(&post_data).unwrap();
        assert_eq!(post_entities.len(), 4);
        assert!(matches!(post_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(post_entities[1].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(post_entities[2].shape, Shape::Cylinder { .. }));
        assert!(matches!(post_entities[3].shape, Shape::Rectangle { .. }));
        let post_variants_raw = std::fs::read(base.join("post-processing.variants.json")).unwrap();
        let post_variants = crate::entity_variants::decode(&post_variants_raw).unwrap();
        assert_eq!(post_variants.variants.len(), 4);
    }

    #[test]
    fn batch84_procedural_projection_sampleheight_scenerender() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Procedural Terrain
        let proc_data = std::fs::read(base.join("procedural-terrain.json")).unwrap();
        let proc_entities = decode(&proc_data).unwrap();
        assert_eq!(proc_entities.len(), 4);
        assert!(matches!(proc_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(proc_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(proc_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(proc_entities[3].shape, Shape::Rectangle { .. }));
        let proc_variants_raw =
            std::fs::read(base.join("procedural-terrain.variants.json")).unwrap();
        let proc_variants = crate::entity_variants::decode(&proc_variants_raw).unwrap();
        assert_eq!(proc_variants.variants.len(), 4);

        // 2. Projection
        let proj_data = std::fs::read(base.join("projection.json")).unwrap();
        let proj_entities = decode(&proj_data).unwrap();
        assert_eq!(proj_entities.len(), 4);
        assert!(matches!(proj_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(proj_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(proj_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(proj_entities[3].shape, Shape::Rectangle { .. }));
        let proj_variants_raw = std::fs::read(base.join("projection.variants.json")).unwrap();
        let proj_variants = crate::entity_variants::decode(&proj_variants_raw).unwrap();
        assert_eq!(proj_variants.variants.len(), 4);

        // 3. Sample Height from 3D Tiles
        let sample_data = std::fs::read(base.join("sample-height-from-3d-tiles.json")).unwrap();
        let sample_entities = decode(&sample_data).unwrap();
        assert_eq!(sample_entities.len(), 4);
        assert!(matches!(sample_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(sample_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(sample_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(sample_entities[3].shape, Shape::Rectangle { .. }));
        let sample_variants_raw =
            std::fs::read(base.join("sample-height-from-3d-tiles.variants.json")).unwrap();
        let sample_variants = crate::entity_variants::decode(&sample_variants_raw).unwrap();
        assert_eq!(sample_variants.variants.len(), 4);

        // 4. Scene Rendering Performance
        let scene_data = std::fs::read(base.join("scene-rendering-performance.json")).unwrap();
        let scene_entities = decode(&scene_data).unwrap();
        assert_eq!(scene_entities.len(), 4);
        assert!(matches!(scene_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(scene_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(scene_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(scene_entities[3].shape, Shape::Rectangle { .. }));
        let scene_variants_raw =
            std::fs::read(base.join("scene-rendering-performance.variants.json")).unwrap();
        let scene_variants = crate::entity_variants::decode(&scene_variants_raw).unwrap();
        assert_eq!(scene_variants.variants.len(), 4);
    }

    #[test]
    fn batch85_shadows_sharedctx_splitdir_starburst() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Shadows - Dev
        let shadows_data = std::fs::read(base.join("shadows-dev.json")).unwrap();
        let shadows_entities = decode(&shadows_data).unwrap();
        assert_eq!(shadows_entities.len(), 4);
        assert!(matches!(shadows_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(shadows_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(shadows_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(shadows_entities[3].shape, Shape::Rectangle { .. }));
        let shadows_variants_raw = std::fs::read(base.join("shadows-dev.variants.json")).unwrap();
        let shadows_variants = crate::entity_variants::decode(&shadows_variants_raw).unwrap();
        assert_eq!(shadows_variants.variants.len(), 4);

        // 2. Shared Context
        let shared_data = std::fs::read(base.join("shared-context.json")).unwrap();
        let shared_entities = decode(&shared_data).unwrap();
        assert_eq!(shared_entities.len(), 4);
        assert!(matches!(shared_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(shared_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(shared_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(shared_entities[3].shape, Shape::Rectangle { .. }));
        let shared_variants_raw = std::fs::read(base.join("shared-context.variants.json")).unwrap();
        let shared_variants = crate::entity_variants::decode(&shared_variants_raw).unwrap();
        assert_eq!(shared_variants.variants.len(), 4);

        // 3. SplitDirection
        let split_data = std::fs::read(base.join("splitdirection.json")).unwrap();
        let split_entities = decode(&split_data).unwrap();
        assert_eq!(split_entities.len(), 4);
        assert!(matches!(split_entities[0].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(split_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(split_entities[2].shape, Shape::Box { .. }));
        assert!(matches!(split_entities[3].shape, Shape::Rectangle { .. }));
        let split_variants_raw = std::fs::read(base.join("splitdirection.variants.json")).unwrap();
        let split_variants = crate::entity_variants::decode(&split_variants_raw).unwrap();
        assert_eq!(split_variants.variants.len(), 4);

        // 4. Star Burst
        let star_data = std::fs::read(base.join("star-burst.json")).unwrap();
        let star_entities = decode(&star_data).unwrap();
        assert_eq!(star_entities.len(), 4);
        assert!(matches!(star_entities[0].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(star_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(star_entities[2].shape, Shape::Box { .. }));
        assert!(matches!(star_entities[3].shape, Shape::Rectangle { .. }));
        let star_variants_raw = std::fs::read(base.join("star-burst.variants.json")).unwrap();
        let star_variants = crate::entity_variants::decode(&star_variants_raw).unwrap();
        assert_eq!(star_variants.variants.len(), 4);
    }

    #[test]
    fn batch86_lines_points_terrain_terrainclip() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Styled glTF Lines - Dev
        let lines_data = std::fs::read(base.join("styled-gltf-lines-dev.json")).unwrap();
        let lines_entities = decode(&lines_data).unwrap();
        assert_eq!(lines_entities.len(), 4);
        assert!(matches!(lines_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(lines_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(lines_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(lines_entities[3].shape, Shape::Rectangle { .. }));
        let lines_variants_raw =
            std::fs::read(base.join("styled-gltf-lines-dev.variants.json")).unwrap();
        let lines_variants = crate::entity_variants::decode(&lines_variants_raw).unwrap();
        assert_eq!(lines_variants.variants.len(), 4);

        // 2. Styled glTF Points - Dev
        let points_data = std::fs::read(base.join("styled-gltf-points-dev.json")).unwrap();
        let points_entities = decode(&points_data).unwrap();
        assert_eq!(points_entities.len(), 4);
        assert!(matches!(points_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(points_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(points_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(points_entities[3].shape, Shape::Rectangle { .. }));
        let points_variants_raw =
            std::fs::read(base.join("styled-gltf-points-dev.variants.json")).unwrap();
        let points_variants = crate::entity_variants::decode(&points_variants_raw).unwrap();
        assert_eq!(points_variants.variants.len(), 4);

        // 3. Terrain
        let terrain_data = std::fs::read(base.join("terrain.json")).unwrap();
        let terrain_entities = decode(&terrain_data).unwrap();
        assert_eq!(terrain_entities.len(), 4);
        assert!(matches!(terrain_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(terrain_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(terrain_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(terrain_entities[3].shape, Shape::Rectangle { .. }));
        let terrain_variants_raw = std::fs::read(base.join("terrain.variants.json")).unwrap();
        let terrain_variants = crate::entity_variants::decode(&terrain_variants_raw).unwrap();
        assert_eq!(terrain_variants.variants.len(), 4);

        // 4. Terrain Clipping Planes
        let clip_data = std::fs::read(base.join("terrain-clipping-planes.json")).unwrap();
        let clip_entities = decode(&clip_data).unwrap();
        assert_eq!(clip_entities.len(), 4);
        assert!(matches!(clip_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(clip_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(clip_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(clip_entities[3].shape, Shape::Rectangle { .. }));
        let clip_variants_raw =
            std::fs::read(base.join("terrain-clipping-planes.variants.json")).unwrap();
        let clip_variants = crate::entity_variants::decode(&clip_variants_raw).unwrap();
        assert_eq!(clip_variants.variants.len(), 4);
    }

    #[test]
    fn batch87_batching_exaggeration_perf_tweaks() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Terrain Entity Batching - Dev
        let batching_data = std::fs::read(base.join("terrain-entity-batching-dev.json")).unwrap();
        let batching_entities = decode(&batching_data).unwrap();
        assert_eq!(batching_entities.len(), 4);
        assert!(matches!(batching_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(batching_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(
            batching_entities[2].shape,
            Shape::Rectangle { .. }
        ));
        assert!(matches!(
            batching_entities[3].shape,
            Shape::Ellipsoid { .. }
        ));
        let batching_variants_raw =
            std::fs::read(base.join("terrain-entity-batching-dev.variants.json")).unwrap();
        let batching_variants = crate::entity_variants::decode(&batching_variants_raw).unwrap();
        assert_eq!(batching_variants.variants.len(), 4);

        // 2. Terrain Exaggeration
        let exaggeration_data = std::fs::read(base.join("terrain-exaggeration.json")).unwrap();
        let exaggeration_entities = decode(&exaggeration_data).unwrap();
        assert_eq!(exaggeration_entities.len(), 4);
        assert!(matches!(
            exaggeration_entities[0].shape,
            Shape::Ellipsoid { .. }
        ));
        assert!(matches!(exaggeration_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(
            exaggeration_entities[2].shape,
            Shape::Cylinder { .. }
        ));
        assert!(matches!(
            exaggeration_entities[3].shape,
            Shape::Rectangle { .. }
        ));
        let exaggeration_variants_raw =
            std::fs::read(base.join("terrain-exaggeration.variants.json")).unwrap();
        let exaggeration_variants =
            crate::entity_variants::decode(&exaggeration_variants_raw).unwrap();
        assert_eq!(exaggeration_variants.variants.len(), 4);

        // 3. Terrain Performance - Dev
        let perf_data = std::fs::read(base.join("terrain-performance-dev.json")).unwrap();
        let perf_entities = decode(&perf_data).unwrap();
        assert_eq!(perf_entities.len(), 4);
        assert!(matches!(perf_entities[0].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(perf_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(perf_entities[2].shape, Shape::Cylinder { .. }));
        assert!(matches!(perf_entities[3].shape, Shape::Rectangle { .. }));
        let perf_variants_raw =
            std::fs::read(base.join("terrain-performance-dev.variants.json")).unwrap();
        let perf_variants = crate::entity_variants::decode(&perf_variants_raw).unwrap();
        assert_eq!(perf_variants.variants.len(), 4);

        // 4. Terrain Tweaks - Dev
        let tweaks_data = std::fs::read(base.join("terrain-tweaks-dev.json")).unwrap();
        let tweaks_entities = decode(&tweaks_data).unwrap();
        assert_eq!(tweaks_entities.len(), 4);
        assert!(matches!(tweaks_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(tweaks_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(tweaks_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(tweaks_entities[3].shape, Shape::Rectangle { .. }));
        let tweaks_variants_raw =
            std::fs::read(base.join("terrain-tweaks-dev.variants.json")).unwrap();
        let tweaks_variants = crate::entity_variants::decode(&tweaks_variants_raw).unwrap();
        assert_eq!(tweaks_variants.variants.len(), 4);
    }

    #[test]
    fn batch88_pointcloud_timeline_underground_vector() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Time Dynamic Point Cloud
        let pc_data = std::fs::read(base.join("time-dynamic-point-cloud.json")).unwrap();
        let pc_entities = decode(&pc_data).unwrap();
        assert_eq!(pc_entities.len(), 4);
        assert!(matches!(pc_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(pc_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(pc_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(pc_entities[3].shape, Shape::Rectangle { .. }));
        let pc_variants_raw =
            std::fs::read(base.join("time-dynamic-point-cloud.variants.json")).unwrap();
        let pc_variants = crate::entity_variants::decode(&pc_variants_raw).unwrap();
        assert_eq!(pc_variants.variants.len(), 4);

        // 2. Timeline Demo
        let timeline_data = std::fs::read(base.join("timeline.json")).unwrap();
        let timeline_entities = decode(&timeline_data).unwrap();
        assert_eq!(timeline_entities.len(), 4);
        assert!(matches!(timeline_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(timeline_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(
            timeline_entities[2].shape,
            Shape::Ellipsoid { .. }
        ));
        assert!(matches!(
            timeline_entities[3].shape,
            Shape::Rectangle { .. }
        ));
        let timeline_variants_raw = std::fs::read(base.join("timeline.variants.json")).unwrap();
        let timeline_variants = crate::entity_variants::decode(&timeline_variants_raw).unwrap();
        assert_eq!(timeline_variants.variants.len(), 4);

        // 3. Underground Color
        let underground_data = std::fs::read(base.join("underground-color.json")).unwrap();
        let underground_entities = decode(&underground_data).unwrap();
        assert_eq!(underground_entities.len(), 4);
        assert!(matches!(underground_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(
            underground_entities[1].shape,
            Shape::Cylinder { .. }
        ));
        assert!(matches!(
            underground_entities[2].shape,
            Shape::Ellipsoid { .. }
        ));
        assert!(matches!(
            underground_entities[3].shape,
            Shape::Rectangle { .. }
        ));
        let underground_variants_raw =
            std::fs::read(base.join("underground-color.variants.json")).unwrap();
        let underground_variants =
            crate::entity_variants::decode(&underground_variants_raw).unwrap();
        assert_eq!(underground_variants.variants.len(), 4);

        // 4. Vector 3D Tiles
        let vector_data = std::fs::read(base.join("vector-3d-tiles.json")).unwrap();
        let vector_entities = decode(&vector_data).unwrap();
        assert_eq!(vector_entities.len(), 4);
        assert!(matches!(vector_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(vector_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(vector_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(vector_entities[3].shape, Shape::Rectangle { .. }));
        let vector_variants_raw =
            std::fs::read(base.join("vector-3d-tiles.variants.json")).unwrap();
        let vector_variants = crate::entity_variants::decode(&vector_variants_raw).unwrap();
        assert_eq!(vector_variants.variants.len(), 4);
    }

    #[test]
    fn batch89_video_viewerless_volumecloud_voxelpick() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Video
        let video_data = std::fs::read(base.join("video.json")).unwrap();
        let video_entities = decode(&video_data).unwrap();
        assert_eq!(video_entities.len(), 4);
        assert!(matches!(video_entities[0].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(video_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(video_entities[2].shape, Shape::Cylinder { .. }));
        assert!(matches!(video_entities[3].shape, Shape::Rectangle { .. }));
        let video_variants_raw = std::fs::read(base.join("video.variants.json")).unwrap();
        let video_variants = crate::entity_variants::decode(&video_variants_raw).unwrap();
        assert_eq!(video_variants.variants.len(), 4);

        // 2. Viewerless
        let viewerless_data = std::fs::read(base.join("viewerless.json")).unwrap();
        let viewerless_entities = decode(&viewerless_data).unwrap();
        assert_eq!(viewerless_entities.len(), 4);
        assert!(matches!(viewerless_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(
            viewerless_entities[1].shape,
            Shape::Cylinder { .. }
        ));
        assert!(matches!(
            viewerless_entities[2].shape,
            Shape::Ellipsoid { .. }
        ));
        assert!(matches!(
            viewerless_entities[3].shape,
            Shape::Rectangle { .. }
        ));
        let viewerless_variants_raw = std::fs::read(base.join("viewerless.variants.json")).unwrap();
        let viewerless_variants = crate::entity_variants::decode(&viewerless_variants_raw).unwrap();
        assert_eq!(viewerless_variants.variants.len(), 4);

        // 3. Volumetric Cloud
        let vc_data = std::fs::read(base.join("volumecloud.json")).unwrap();
        let vc_entities = decode(&vc_data).unwrap();
        assert_eq!(vc_entities.len(), 4);
        assert!(matches!(vc_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(vc_entities[1].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(vc_entities[2].shape, Shape::Cylinder { .. }));
        assert!(matches!(vc_entities[3].shape, Shape::Rectangle { .. }));
        let vc_variants_raw = std::fs::read(base.join("volumecloud.variants.json")).unwrap();
        let vc_variants = crate::entity_variants::decode(&vc_variants_raw).unwrap();
        assert_eq!(vc_variants.variants.len(), 4);

        // 4. Voxel Picking
        let vp_data = std::fs::read(base.join("voxel-picking.json")).unwrap();
        let vp_entities = decode(&vp_data).unwrap();
        assert_eq!(vp_entities.len(), 4);
        assert!(matches!(vp_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(vp_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(vp_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(vp_entities[3].shape, Shape::Rectangle { .. }));
        let vp_variants_raw = std::fs::read(base.join("voxel-picking.variants.json")).unwrap();
        let vp_variants = crate::entity_variants::decode(&vp_variants_raw).unwrap();
        assert_eq!(vp_variants.variants.len(), 4);
    }

    #[test]
    fn batch90_voxels_3dtiles_dc_wms() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Voxels
        let voxels_data = std::fs::read(base.join("voxels.json")).unwrap();
        let voxels_entities = decode(&voxels_data).unwrap();
        assert_eq!(voxels_entities.len(), 4);
        assert!(matches!(voxels_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(voxels_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(voxels_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(voxels_entities[3].shape, Shape::Rectangle { .. }));
        let voxels_variants_raw = std::fs::read(base.join("voxels.variants.json")).unwrap();
        let voxels_variants = crate::entity_variants::decode(&voxels_variants_raw).unwrap();
        assert_eq!(voxels_variants.variants.len(), 4);

        // 2. Voxels in 3D Tiles
        let v3d_data = std::fs::read(base.join("voxels-in-3d-tiles.json")).unwrap();
        let v3d_entities = decode(&v3d_data).unwrap();
        assert_eq!(v3d_entities.len(), 4);
        assert!(matches!(v3d_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(v3d_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(v3d_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(v3d_entities[3].shape, Shape::Rectangle { .. }));
        let v3d_variants_raw =
            std::fs::read(base.join("voxels-in-3d-tiles.variants.json")).unwrap();
        let v3d_variants = crate::entity_variants::decode(&v3d_variants_raw).unwrap();
        assert_eq!(v3d_variants.variants.len(), 4);

        // 3. Washington DC 2017
        let dc_data = std::fs::read(base.join("washington-dc-2017.json")).unwrap();
        let dc_entities = decode(&dc_data).unwrap();
        assert_eq!(dc_entities.len(), 4);
        assert!(matches!(dc_entities[0].shape, Shape::Cylinder { .. }));
        assert!(matches!(dc_entities[1].shape, Shape::Box { .. }));
        assert!(matches!(dc_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(dc_entities[3].shape, Shape::Rectangle { .. }));
        let dc_variants_raw = std::fs::read(base.join("washington-dc-2017.variants.json")).unwrap();
        let dc_variants = crate::entity_variants::decode(&dc_variants_raw).unwrap();
        assert_eq!(dc_variants.variants.len(), 4);

        // 4. Web Map Service (WMS)
        let wms_data = std::fs::read(base.join("web-map-service-wms.json")).unwrap();
        let wms_entities = decode(&wms_data).unwrap();
        assert_eq!(wms_entities.len(), 4);
        assert!(matches!(wms_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(wms_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(wms_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(wms_entities[3].shape, Shape::Rectangle { .. }));
        let wms_variants_raw =
            std::fs::read(base.join("web-map-service-wms.variants.json")).unwrap();
        let wms_variants = crate::entity_variants::decode(&wms_variants_raw).unwrap();
        assert_eq!(wms_variants.variants.len(), 4);
    }

    #[test]
    fn batch91_wmts_picking_and_time() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("tests/sandcastle/full");

        // 1. Web Map Tile Service Picking
        let picking_data = std::fs::read(base.join("web-map-tile-service-picking.json")).unwrap();
        let picking_entities = decode(&picking_data).unwrap();
        assert_eq!(picking_entities.len(), 4);
        assert!(matches!(picking_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(picking_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(picking_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(picking_entities[3].shape, Shape::Rectangle { .. }));
        let picking_variants_raw =
            std::fs::read(base.join("web-map-tile-service-picking.variants.json")).unwrap();
        let picking_variants = crate::entity_variants::decode(&picking_variants_raw).unwrap();
        assert_eq!(picking_variants.variants.len(), 4);

        // 2. Web Map Tile Service with Time
        let time_data = std::fs::read(base.join("web-map-tile-service-with-time.json")).unwrap();
        let time_entities = decode(&time_data).unwrap();
        assert_eq!(time_entities.len(), 4);
        assert!(matches!(time_entities[0].shape, Shape::Box { .. }));
        assert!(matches!(time_entities[1].shape, Shape::Cylinder { .. }));
        assert!(matches!(time_entities[2].shape, Shape::Ellipsoid { .. }));
        assert!(matches!(time_entities[3].shape, Shape::Rectangle { .. }));
        let time_variants_raw =
            std::fs::read(base.join("web-map-tile-service-with-time.variants.json")).unwrap();
        let time_variants = crate::entity_variants::decode(&time_variants_raw).unwrap();
        assert_eq!(time_variants.variants.len(), 4);
    }
}
