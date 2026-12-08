//! Progressive globe coverage. Tile Y is always north-down internally; TMS flips only in URLs.
use cesium_formats::{Material, Primitive, Vertex};
use cesium_math::{Camera, Cartographic, Sphere, WGS84_A};
use cesium_renderer::{BaseColorTexture, GpuMesh, RenderError, Renderer};
use glam::{DMat4, DVec3};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    f64::consts::{PI, TAU},
    io::Cursor,
};
use url::Url;

pub const MAX_IMAGE_BYTES: usize = 4 * 1024 * 1024;
const GPU_BUDGET: usize = 1024 * 1024 * 1024;
const MAX_LEAVES: usize = 384;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tile {
    pub z: u32,
    pub x: u32,
    pub y: u32,
}
impl Tile {
    pub fn parent(self) -> Option<Self> {
        (self.z > 0).then(|| Self {
            z: self.z - 1,
            x: self.x / 2,
            y: self.y / 2,
        })
    }
    fn children(self) -> [Self; 4] {
        std::array::from_fn(|i| Self {
            z: self.z + 1,
            x: self.x * 2 + (i as u32 % 2),
            y: self.y * 2 + (i as u32 / 2),
        })
    }
    pub fn key(self) -> String {
        format!("{}/{}/{}", self.z, self.x, self.y)
    }
    pub fn parse(s: &str) -> Option<Self> {
        let v: Vec<_> = s
            .split('/')
            .map(str::parse::<u32>)
            .collect::<Result<_, _>>()
            .ok()?;
        if v.len() != 3 || v[0] > 20 {
            return None;
        }
        Some(Self {
            z: v[0],
            x: v[1],
            y: v[2],
        })
    }
    pub fn quadkey(self) -> String {
        (0..self.z)
            .rev()
            .map(|i| char::from(b'0' + ((self.x >> i) & 1) as u8 + (((self.y >> i) & 1) * 2) as u8))
            .collect()
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Projection {
    Geographic,
    Mercator,
}
#[derive(Clone)]
pub struct Provider {
    pub projection: Projection,
    pub max_level: u32,
    pub credits: String,
    template: String,
    subdomains: Vec<String>,
    culture: String,
}
impl Provider {
    pub fn natural_earth() -> Self {
        Self::template("https://cesium.com/downloads/cesiumjs/releases/1.146/Build/Cesium/Assets/Textures/NaturalEarthII/{z}/{x}/{reverseY}.jpg", Projection::Geographic,2,"Natural Earth II · Cesium sample imagery").expect("static provider")
    }
    pub fn template(
        template: &str,
        projection: Projection,
        max_level: u32,
        credits: &str,
    ) -> Result<Self, String> {
        let check = template
            .replace("{z}", "0")
            .replace("{x}", "0")
            .replace("{y}", "0")
            .replace("{reverseY}", "0")
            .replace("{quadkey}", "0")
            .replace("{subdomain}", "t0")
            .replace("{culture}", "");
        let url = Url::parse(&check).map_err(|_| "invalid imagery URL")?;
        if !matches!(url.scheme(), "https" | "http" | "file") || check.contains('{') {
            return Err("invalid imagery template".into());
        }
        if max_level > 20 || (projection == Projection::Mercator && max_level < 1) {
            return Err("imagery level must be within 0..20 (Mercator starts at 1)".into());
        }
        Ok(Self {
            projection,
            max_level,
            credits: credits.into(),
            template: template.into(),
            subdomains: vec!["t0".into()],
            culture: String::new(),
        })
    }
    pub fn roots(&self) -> Vec<Tile> {
        match self.projection {
            Projection::Geographic => (0..2).map(|x| Tile { z: 0, x, y: 0 }).collect(),
            Projection::Mercator => (0..4)
                .map(|i| Tile {
                    z: 1,
                    x: i % 2,
                    y: i / 2,
                })
                .collect(),
        }
    }
    pub fn url(&self, t: Tile) -> Result<Url, String> {
        if t.z > 20 {
            return Err("invalid imagery tile level".into());
        }
        let n = 1u32 << t.z;
        let width = n * if self.projection == Projection::Geographic {
            2
        } else {
            1
        };
        if t.z > self.max_level || t.x >= width || t.y >= n {
            return Err("invalid imagery tile".into());
        }
        let s = self
            .template
            .replace("{z}", &t.z.to_string())
            .replace("{x}", &t.x.to_string())
            .replace("{y}", &t.y.to_string())
            .replace("{reverseY}", &(n - 1 - t.y).to_string())
            .replace("{quadkey}", &t.quadkey())
            .replace(
                "{subdomain}",
                &self.subdomains[((t.x + t.y + t.z) as usize) % self.subdomains.len()],
            )
            .replace("{culture}", &self.culture);
        Url::parse(&s).map_err(|_| "invalid imagery URL".into())
    }
    /// ion default global aerial imagery is asset 2. Do not embed Cesium's evaluation token.
    pub fn ion_url(token: &str) -> Result<Url, String> {
        if token.trim().is_empty() {
            return Err("Cesium ion access token required".into());
        }
        let mut u = Url::parse("https://api.cesium.com/v1/assets/2/endpoint").unwrap();
        u.query_pairs_mut().append_pair("access_token", token);
        Ok(u)
    }
    pub fn bing_metadata_url(endpoint: &Value) -> Result<Url, String> {
        if endpoint["type"] != "IMAGERY" || endpoint["externalType"] != "BING" {
            return Err("unsupported ion imagery provider; expected BING".into());
        }
        let o = &endpoint["options"];
        let raw_base = o["url"].as_str().ok_or("missing Bing URL")?.trim_end_matches('/');
        let base = if raw_base.starts_with("//") {
            format!("https:{raw_base}")
        } else {
            raw_base.to_owned()
        };
        let mut u = Url::parse(&format!(
            "{base}/REST/v1/Imagery/Metadata/{}",
            o["mapStyle"].as_str().unwrap_or("Aerial")
        ))
        .map_err(|_| "invalid Bing URL")?;
        if u.scheme() != "https" {
            u.set_scheme("https").map_err(|_| "invalid Bing scheme")?;
        }
        {
            let mut q = u.query_pairs_mut();
            q.append_pair("incl", "ImageryProviders")
                .append_pair("uriScheme", "https")
                .append_pair("key", o["key"].as_str().ok_or("missing Bing key")?)
                .append_pair("culture", o["culture"].as_str().unwrap_or("en-US"));
            if let Some(ml) = o["mapLayer"].as_str().filter(|s| !s.is_empty()) {
                q.append_pair("mapLayer", ml);
            }
        }
        Ok(u)
    }
    pub fn from_bing(endpoint: &Value, metadata: &Value) -> Result<Self, String> {
        Self::bing_metadata_url(endpoint)?;
        let r = &metadata["resourceSets"][0]["resources"][0];
        if metadata["statusCode"].as_u64().is_some_and(|c| c != 200) {
            return Err("Bing imagery metadata rejected".into());
        }
        let mut credits = vec!["Cesium ion".to_owned(), "Microsoft Bing".into()];
        if let Some(a) = endpoint["attributions"].as_array() {
            for c in a {
                if let Some(s) = c["html"].as_str() {
                    credits.push(s.into());
                }
            }
        }
        // Retain every returned attribution conservatively, including providers outside current view.
        if let Some(a) = r["imageryProviders"].as_array() {
            for c in a {
                if let Some(s) = c["attribution"].as_str() {
                    credits.push(s.into());
                }
            }
        }
        let img_url = r["imageUrl"].as_str().ok_or("missing Bing tile template")?;
        let template_str = if img_url.contains("n=z") {
            img_url.to_owned()
        } else if img_url.contains('?') {
            format!("{img_url}&n=z")
        } else {
            format!("{img_url}?n=z")
        };
        let mut p = Self::template(
            &template_str,
            Projection::Mercator,
            r["zoomMax"]
                .as_u64()
                .ok_or("missing Bing maximum level")?
                .min(20) as u32,
            &credits.join(" | "),
        )?;
        p.subdomains = r["imageUrlSubdomains"]
            .as_array()
            .ok_or("missing Bing subdomains")?
            .iter()
            .filter_map(|s| s.as_str().map(str::to_owned))
            .collect();
        if p.subdomains.is_empty() {
            return Err("empty Bing subdomains".into());
        }
        p.culture = endpoint["options"]["culture"]
            .as_str()
            .unwrap_or("en-US")
            .into();
        Ok(p)
    }
}
fn coord(t: Tile, p: Projection, u: f64, v: f64) -> (f64, f64) {
    let n = (1u32 << t.z) as f64;
    let x = (t.x as f64 + u)
        / (n * if p == Projection::Geographic {
            2.0
        } else {
            1.0
        });
    let y = (t.y as f64 + v) / n;
    (
        x * TAU - PI,
        if p == Projection::Geographic {
            PI * 0.5 - y * PI
        } else {
            (PI * (1.0 - 2.0 * y)).sinh().atan()
        },
    )
}
fn bounds_at(t: Tile, p: Projection, surface_h: f64) -> (Sphere, f64) {
    let (lon, lat) = coord(t, p, 0.5, 0.5);
    let (w, s) = coord(t, p, 0.0, 1.0);
    let (e, n) = coord(t, p, 1.0, 0.0);
    let angle = ((e - w).abs() + (n - s).abs()) * 0.5;
    let h = if surface_h == 0.0 {
        0.0
    } else {
        surface_h * (-angle * 8.0).exp()
    };
    (
        Sphere {
            center: Cartographic::radians(lon, lat, h).unwrap().to_ecef(),
            radius: WGS84_A * angle.min(2.0),
        },
        angle,
    )
}
fn visible(t: Tile, p: Projection, c: Camera, surface_h: f64) -> bool {
    let (b, angle) = bounds_at(t, p, surface_h);
    let vis_sphere = if surface_h != 0.0 {
        Sphere {
            center: b.center,
            radius: b.radius + surface_h.abs().max(500.0),
        }
    } else {
        b
    };
    if !c.visible(vis_sphere) {
        return false;
    }
    let horizon = (cesium_math::WGS84_B / c.eye.length())
        .clamp(0.0, 1.0)
        .acos();
    b.center
        .normalize()
        .dot(c.eye.normalize())
        .clamp(-1.0, 1.0)
        .acos()
        <= horizon + angle + 0.02
}
/// Disjoint adaptive coverage, limited independently of network availability.
fn select(p: &Provider, c: Camera, surface_h: f64) -> Vec<Tile> {
    let mut leaves: Vec<(f64, Tile)> = p
        .roots()
        .into_iter()
        .filter_map(|t| {
            visible(t, p.projection, c, surface_h).then(|| {
                let (b, angle) = bounds_at(t, p.projection, surface_h);
                (c.sse(b, WGS84_A * angle / 256.0), t)
            })
        })
        .collect();
    while leaves.len() + 3 <= MAX_LEAVES {
        let Some((best_i, _)) = leaves
            .iter()
            .enumerate()
            .filter(|(_, (sse, t))| t.z < p.max_level && *sse > 2.0)
            .max_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
        else {
            break;
        };
        let (_, t) = leaves.swap_remove(best_i);
        for child in t.children() {
            if visible(child, p.projection, c, surface_h) {
                let (b, angle) = bounds_at(child, p.projection, surface_h);
                leaves.push((c.sse(b, WGS84_A * angle / 256.0), child));
            }
        }
    }
    let mut out: Vec<Tile> = leaves.into_iter().map(|(_, t)| t).collect();
    out.sort_unstable();
    out
}
fn tile_2d_bounds(t: Tile, p: Projection) -> (f64, f64, f64, f64, f64) {
    let (w, s) = coord(t, p, 0.0, 1.0);
    let (e, n) = coord(t, p, 1.0, 0.0);
    let min_x = w.min(e) * WGS84_A;
    let max_x = w.max(e) * WGS84_A;
    let min_y = s.min(n) * WGS84_A;
    let max_y = s.max(n) * WGS84_A;
    let angle = (e - w).abs().max((n - s).abs());
    (min_x, max_x, min_y, max_y, angle)
}

fn sse_2d(t: Tile, p: Projection, c: Camera) -> f64 {
    let (_, _, _, _, angle) = tile_2d_bounds(t, p);
    let meters_per_texel = WGS84_A * angle / 256.0;
    let world_per_px = if c.fovy < 0.0 {
        2.0 * (-c.fovy) / (c.height.max(1) as f64)
    } else {
        2.0 * c.eye.z.abs() * (c.fovy * 0.5).tan() / (c.height.max(1) as f64)
    };
    meters_per_texel / world_per_px.max(1e-6)
}

fn visible_2d(t: Tile, p: Projection, c: Camera) -> bool {
    let (min_x, max_x, min_y, max_y, _) = tile_2d_bounds(t, p);
    let aspect = (c.width.max(1) as f64) / (c.height.max(1) as f64);
    let half_h = if c.fovy < 0.0 {
        (-c.fovy) * 1.25
    } else {
        c.eye.z.abs() * (c.fovy * 0.5).tan() * 1.25
    };
    let half_w = half_h * aspect;
    max_x >= c.eye.x - half_w
        && min_x <= c.eye.x + half_w
        && max_y >= c.eye.y - half_h
        && min_y <= c.eye.y + half_h
}

fn select_2d(p: &Provider, c: Camera) -> Vec<Tile> {
    let mut leaves: Vec<(f64, Tile)> = p
        .roots()
        .into_iter()
        .filter_map(|t| visible_2d(t, p.projection, c).then(|| (sse_2d(t, p.projection, c), t)))
        .collect();
    while leaves.len() + 3 <= MAX_LEAVES {
        let Some((best_i, _)) = leaves
            .iter()
            .enumerate()
            .filter(|(_, (sse, t))| t.z < p.max_level && *sse > 2.0)
            .max_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
        else {
            break;
        };
        let (_, t) = leaves.swap_remove(best_i);
        for child in t.children() {
            if visible_2d(child, p.projection, c) {
                leaves.push((sse_2d(child, p.projection, c), child));
            }
        }
    }
    let mut out: Vec<Tile> = leaves.into_iter().map(|(_, t)| t).collect();
    out.sort_unstable();
    out
}

/// Geometry samples the ellipsoid (or 2D flat plane) and parent UVs select just the covered quadrant.
fn patch(
    t: Tile,
    p: Projection,
    ancestor: Option<Tile>,
    height_m: f64,
    alpha_blend: bool,
    flat_2d: bool,
) -> Primitive {
    let steps = if flat_2d {
        4
    } else {
        (128u32 >> t.z.min(3)).max(16)
    };
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for y in 0..=steps {
        for x in 0..=steps {
            let u = x as f64 / steps as f64;
            let v = y as f64 / steps as f64;
            let (lon, lat) = coord(t, p, u, v);
            let (point, normal) = if flat_2d {
                (
                    DVec3::new(lon * WGS84_A, lat * WGS84_A, if height_m > 0.0 { 100.0 } else { 0.0 }),
                    DVec3::Z,
                )
            } else {
                (
                    Cartographic::radians(lon, lat, height_m).unwrap().to_ecef(),
                    DVec3::new(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()),
                )
            };
            let uv = if let Some(a) = ancestor {
                let scale = (1u32 << (t.z - a.z)) as f64;
                [
                    (t.x as f64 + u) / scale - a.x as f64,
                    (t.y as f64 + v) / scale - a.y as f64,
                ]
            } else {
                [(lon + PI) / TAU, (PI * 0.5 - lat) / PI]
            };
            vertices.push(Vertex {
                position: point.as_vec3().to_array(),
                normal: normal.as_vec3().to_array(),
                uv: uv.map(|x| x as f32),
                feature_id: 0,
                uv1: [0.0; 2],
                color: [1.0; 4],
                tangent: [0.0; 4],
            });
        }
    }
    for y in 0..steps {
        for x in 0..steps {
            let a = y * (steps + 1) + x;
            let b = a + steps + 1;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    // Skirts close T-junction cracks between neighboring resolutions without overlaying parents.
    for edge in 0..4 {
        for j in 0..steps {
            let a = match edge {
                0 => j,
                1 => j * (steps + 1) + steps,
                2 => steps * (steps + 1) + steps - j,
                _ => (steps - j) * (steps + 1),
            };
            let b = match edge {
                0 => a + 1,
                1 => a + steps + 1,
                2 => a - 1,
                _ => a - steps - 1,
            };
            let start = vertices.len() as u32;
            for id in [a, b] {
                let mut v = vertices[id as usize];
                let point = DVec3::from_array(v.position.map(f64::from))
                    - DVec3::from_array(v.normal.map(f64::from)) * (5000.0 / (1u32 << t.z) as f64);
                v.position = point.as_vec3().to_array();
                vertices.push(v);
            }
            indices.extend_from_slice(&[a, start, b, b, start, start + 1]);
        }
    }
    Primitive {
        vertices,
        indices,
        transform: DMat4::IDENTITY,
        material: Material {
            metallic: 0.0,
            roughness: 0.85,
            double_sided: true,
            alpha_blend,
            ..Default::default()
        },
    }
}
pub fn decode(bytes: &[u8]) -> Result<image::RgbaImage, String> {
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err("imagery download exceeds 4 MiB".into());
    }
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| "invalid imagery format")?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(1024);
    limits.max_image_height = Some(1024);
    limits.max_alloc = Some(8 * 1024 * 1024);
    reader.limits(limits);
    let image = reader
        .decode()
        .map_err(|_| "imagery decode failed or exceeds limits")?
        .to_rgba8();
    if image.width() < 2 || image.height() < 2 {
        return Err("empty imagery tile".into());
    }
    Ok(image)
}
struct Resident {
    mesh: GpuMesh,
    image: image::RgbaImage,
    last: u64,
}
#[derive(Default)]
struct RequestState {
    inflight: bool,
    attempts: u8,
    retry_at: u64,
}
pub struct Imagery {
    pub provider: Provider,
    pub is_overlay: bool,
    pub nearest: bool,
    pub split_direction: i8,
    pub z_index: i32,
    pub alpha: f32,
    pub brightness: f32,
    pub surface_height: f64,
    pub flat_2d: bool,
    resident: HashMap<Tile, Resident>,
    requests: HashMap<Tile, RequestState>,
    coverage: HashMap<(Tile, Option<Tile>), GpuMesh>,
    draws: Vec<(Tile, Option<Tile>)>,
    leaves: Vec<Tile>,
    frame: u64,
    pub errors: usize,
    revision: u64,
    recent_changes: VecDeque<(u64, Tile)>,
    last_camera: Option<Camera>,
}
impl Imagery {
    pub fn new(provider: Provider) -> Self {
        Self {
            provider,
            is_overlay: false,
            nearest: false,
            split_direction: 0,
            z_index: 0,
            alpha: 1.0,
            brightness: 1.0,
            surface_height: 0.0,
            flat_2d: false,
            resident: HashMap::new(),
            requests: HashMap::new(),
            coverage: HashMap::new(),
            draws: Vec::new(),
            leaves: Vec::new(),
            frame: 0,
            errors: 0,
            revision: 0,
            recent_changes: VecDeque::new(),
            last_camera: None,
        }
    }
    pub fn overlay(provider: Provider) -> Self {
        Self {
            is_overlay: true,
            ..Self::new(provider)
        }
    }
    pub fn overlay_with_options(provider: Provider, nearest: bool, split_direction: i8) -> Self {
        Self {
            is_overlay: true,
            nearest,
            split_direction,
            ..Self::new(provider)
        }
    }
    pub fn set_flat_2d(&mut self, flat_2d: bool) {
        if self.flat_2d != flat_2d {
            self.flat_2d = flat_2d;
            self.resident.clear();
            self.coverage.clear();
            self.draws.clear();
            self.requests.clear();
            self.leaves.clear();
            self.recent_changes.clear();
            self.revision = self.revision.wrapping_add(1);
        }
    }
    fn bump_revision(&mut self, t: Tile) {
        self.revision = self.revision.wrapping_add(1);
        if self.recent_changes.len() >= 1024 {
            self.recent_changes.pop_front();
        }
        self.recent_changes.push_back((self.revision, t));
    }
    pub fn update(
        &mut self,
        renderer: &mut Renderer,
        base: &GpuMesh,
        camera: Camera,
    ) -> Result<(), RenderError> {
        self.frame = self.frame.wrapping_add(1);
        self.last_camera = Some(camera);
        self.leaves = if self.flat_2d {
            select_2d(&self.provider, camera)
        } else {
            select(&self.provider, camera, self.surface_height)
        };
        self.draws.clear();
        for &tile in &self.leaves {
            let mut a = Some(tile);
            while let Some(t) = a {
                if self.resident.contains_key(&t) {
                    break;
                }
                a = t.parent();
            }
            if let Some(t) = a {
                self.resident.get_mut(&t).unwrap().last = self.frame;
            } else if self.is_overlay {
                continue;
            }
            let key = (tile, a);
            if a != Some(tile) && !self.coverage.contains_key(&key) {
                let source = a.map_or(base, |t| &self.resident[&t].mesh);
                let height_m = if self.is_overlay {
                    (4000.0 / (1u32 << tile.z.min(6)) as f64).max(120.0)
                        + (self.z_index as f64) * 20.0
                } else {
                    0.0
                };
                let mut mesh = renderer.upload_shared_globe(
                    &patch(
                        tile,
                        self.provider.projection,
                        a,
                        height_m,
                        self.is_overlay,
                        self.flat_2d,
                    ),
                    source,
                )?;
                mesh.split_direction = self.split_direction;
                mesh.z_index = self.z_index;
                self.coverage.insert(key, mesh);
            }
            self.draws.push(key);
        }
        let used: HashSet<_> = self.draws.iter().copied().collect();
        self.coverage.retain(|k, _| used.contains(k));
        // Pin ALL visible ancestors: eviction must never destroy progressive fallback.
        let mut pinned = HashSet::new();
        for &t in &self.leaves {
            let mut a = Some(t);
            while let Some(t) = a {
                pinned.insert(t);
                a = t.parent();
            }
        }
        while self.bytes() > GPU_BUDGET {
            let oldest = self
                .resident
                .iter()
                .filter(|(t, _)| !pinned.contains(t))
                .min_by_key(|(_, r)| r.last)
                .map(|(t, _)| *t)
                .or_else(|| {
                    self.resident
                        .iter()
                        .filter(|(t, _)| !self.leaves.contains(t))
                        .min_by_key(|(_, r)| r.last)
                        .map(|(t, _)| *t)
                });
            if let Some(t) = oldest {
                self.resident.remove(&t);
                self.bump_revision(t);
            } else {
                break;
            }
        }
        // Bounded request-state history; only current coverage, residents and active work survive.
        self.requests
            .retain(|t, s| s.inflight || pinned.contains(t) || self.resident.contains_key(t));
        Ok(())
    }
    pub fn take_requests(&mut self, max: usize) -> Vec<(Tile, Url)> {
        let mut wanted = HashSet::new();
        for &t in &self.leaves {
            let mut a = Some(t);
            while let Some(t) = a {
                if t.z
                    >= if self.provider.projection == Projection::Mercator {
                        1
                    } else {
                        0
                    }
                {
                    wanted.insert(t);
                }
                a = t.parent();
            }
        }
        let mut order: Vec<(Tile, f64)> = wanted
            .into_iter()
            .map(|t| {
                let sse = self.last_camera.map_or(0.0, |c| {
                    if self.flat_2d {
                        sse_2d(t, self.provider.projection, c)
                    } else {
                        let (b, angle) = bounds_at(t, self.provider.projection, self.surface_height);
                        c.sse(b, WGS84_A * angle / 256.0)
                    }
                });
                (t, sse)
            })
            .collect();
        order.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.z.cmp(&b.0.z)));
        let mut out = Vec::new();
        for (t, _) in order {
            if out.len() >= max.min(24) {
                break;
            }
            if self.resident.contains_key(&t) {
                continue;
            }
            let s = self.requests.entry(t).or_default();
            if s.inflight || s.attempts >= 2 || self.frame < s.retry_at {
                continue;
            }
            if let Ok(url) = self.provider.url(t) {
                s.inflight = true;
                s.attempts += 1;
                out.push((t, url));
            }
        }
        out
    }
    pub fn submit(
        &mut self,
        renderer: &mut Renderer,
        t: Tile,
        mut image: image::RgbaImage,
    ) -> Result<(), RenderError> {
        if !self.requests.get(&t).is_some_and(|s| s.inflight) {
            return Err(RenderError("stale imagery response".into()));
        }
        if image.width() > 1024 || image.height() > 1024 {
            return Err(RenderError("imagery dimensions exceed limits".into()));
        }
        let height_m = if self.is_overlay {
            (4000.0 / (1u32 << t.z.min(6)) as f64).max(120.0) + (self.z_index as f64) * 20.0
        } else {
            0.0
        };
        let primitive = patch(
            t,
            self.provider.projection,
            Some(t),
            height_m,
            self.is_overlay,
            self.flat_2d,
        );
        let bytes = primitive.vertices.len() * std::mem::size_of::<Vertex>()
            + primitive.indices.len() * 4
            + 128
            + image.as_raw().len() * 2;
        let mut pinned = HashSet::new();
        for &leaf in &self.leaves {
            let mut a = Some(leaf);
            while let Some(t) = a {
                pinned.insert(t);
                a = t.parent();
            }
        }
        let resident_budget = GPU_BUDGET - 16 * 1024 * 1024;
        while self
            .resident
            .values()
            .map(|r| r.mesh.bytes + r.image.as_raw().len())
            .sum::<usize>()
            + bytes
            > resident_budget
        {
            let oldest = self
                .resident
                .iter()
                .filter(|(t, _)| !pinned.contains(t))
                .min_by_key(|(_, r)| r.last)
                .map(|(t, _)| *t)
                .or_else(|| {
                    self.resident
                        .iter()
                        .filter(|(t, _)| !self.leaves.contains(t))
                        .min_by_key(|(_, r)| r.last)
                        .map(|(t, _)| *t)
                });
            if let Some(t) = oldest {
                self.resident.remove(&t);
                self.bump_revision(t);
            } else {
                return Err(RenderError(
                    "imagery cache full; retaining ancestor coverage".into(),
                ));
            }
        }
        if (self.alpha - 1.0).abs() > 1e-4 || (self.brightness - 1.0).abs() > 1e-4 {
            let b = self.brightness.max(0.0);
            let a = self.alpha.clamp(0.0, 1.0);
            for px in image.pixels_mut() {
                px[0] = (px[0] as f32 * b).clamp(0.0, 255.0).round() as u8;
                px[1] = (px[1] as f32 * b).clamp(0.0, 255.0).round() as u8;
                px[2] = (px[2] as f32 * b).clamp(0.0, 255.0).round() as u8;
                px[3] = (px[3] as f32 * a).clamp(0.0, 255.0).round() as u8;
            }
        }
        let mut mesh = renderer.upload_imagery_filtered(
            &primitive,
            &BaseColorTexture {
                width: image.width(),
                height: image.height(),
                rgba: image.as_raw(),
            },
            self.nearest,
        )?;
        mesh.split_direction = self.split_direction;
        mesh.z_index = self.z_index;
        self.resident.insert(
            t,
            Resident {
                mesh,
                image,
                last: self.frame,
            },
        );
        self.requests.remove(&t);
        self.bump_revision(t);
        Ok(())
    }
    pub fn cancel_requests(&mut self) {
        for state in self.requests.values_mut() {
            if state.inflight {
                state.inflight = false;
                state.attempts = state.attempts.saturating_sub(1);
                state.retry_at = 0;
            }
        }
    }
    pub fn fail(&mut self, t: Tile) {
        if let Some(s) = self.requests.get_mut(&t) {
            s.inflight = false;
            s.retry_at = if s.attempts >= 5 {
                u64::MAX
            } else {
                self.frame + 60 * (s.attempts.max(1) as u64)
            };
            self.errors += 1;
        }
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn changed_since(
        &self,
        since_rev: u64,
        west: f64,
        south: f64,
        east: f64,
        north: f64,
    ) -> bool {
        if since_rev == self.revision {
            return false;
        }
        if since_rev == 0 {
            return !self.resident.is_empty();
        }
        let Some(&(oldest_rev, _)) = self.recent_changes.front() else {
            return true;
        };
        if since_rev.saturating_add(1) < oldest_rev {
            return true;
        }
        for &(rev, tile) in &self.recent_changes {
            if rev <= since_rev {
                continue;
            }
            let (tw, ts) = coord(tile, self.provider.projection, 0.0, 1.0);
            let (te, tn) = coord(tile, self.provider.projection, 1.0, 0.0);
            if te > west && tw < east && tn > south && ts < north {
                return true;
            }
        }
        false
    }
    /// Sample the finest resident image; terrain owns reprojected tile textures.
    pub fn sample_color(&self, lon: f64, lat: f64) -> Option<image::Rgba<u8>> {
        if !lon.is_finite() || !lat.is_finite() || lat.abs() > std::f64::consts::FRAC_PI_2 {
            return None;
        }
        let fx = ((lon + PI) / TAU).clamp(0.0, 1.0 - f64::EPSILON);
        let fy = match self.provider.projection {
            Projection::Geographic => (PI * 0.5 - lat) / PI,
            Projection::Mercator => {
                if lat.abs() > 85.0511287798066f64.to_radians() {
                    return None;
                }
                (1.0 - (lat.tan() + 1.0 / lat.cos()).ln() / PI) * 0.5
            }
        }
        .clamp(0.0, 1.0 - f64::EPSILON);
        for z in (0..=self.provider.max_level).rev() {
            let n = (1u32 << z) as f64;
            let x = fx
                * n
                * if self.provider.projection == Projection::Geographic {
                    2.0
                } else {
                    1.0
                };
            let y = fy * n;
            let t = Tile {
                z,
                x: x.floor() as u32,
                y: y.floor() as u32,
            };
            if let Some(r) = self.resident.get(&t) {
                let w_max = r.image.width().saturating_sub(1);
                let h_max = r.image.height().saturating_sub(1);
                let u = (x - x.floor()) * w_max as f64;
                let v = (y - y.floor()) * h_max as f64;
                if self.nearest {
                    let px = (u.round() as u32).min(w_max);
                    let py = (v.round() as u32).min(h_max);
                    return Some(*r.image.get_pixel(px, py));
                }
                let x0 = (u.floor() as u32).min(w_max);
                let y0 = (v.floor() as u32).min(h_max);
                let x1 = (x0 + 1).min(w_max);
                let y1 = (y0 + 1).min(h_max);
                let fx = u - x0 as f64;
                let fy = v - y0 as f64;
                let p00 = r.image.get_pixel(x0, y0).0;
                let p10 = r.image.get_pixel(x1, y0).0;
                let p01 = r.image.get_pixel(x0, y1).0;
                let p11 = r.image.get_pixel(x1, y1).0;
                let mut out = [0u8; 4];
                for c in 0..4 {
                    let top = p00[c] as f64 * (1.0 - fx) + p10[c] as f64 * fx;
                    let bot = p01[c] as f64 * (1.0 - fx) + p11[c] as f64 * fx;
                    out[c] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
                }
                return Some(image::Rgba(out));
            }
        }
        None
    }
    /// Fast batch-sampled terrain atlas using precomputed axis coordinates and row-level tile caching.
    pub fn sample_atlas(
        &self,
        lons: &[f64],
        lats: &[f64],
        base: &image::RgbaImage,
    ) -> image::RgbaImage {
        let dim = lons.len() as u32;
        let is_geo = self.provider.projection == Projection::Geographic;
        let x_scale = if is_geo { 2.0 } else { 1.0 };
        let max_lat_rad = 85.0511287798066f64.to_radians();
        let fxs: Vec<Option<f64>> = lons
            .iter()
            .map(|&lon| {
                if lon.is_finite() {
                    Some(((lon + PI) / TAU).clamp(0.0, 1.0 - f64::EPSILON))
                } else {
                    None
                }
            })
            .collect();
        let fys: Vec<Option<f64>> = lats
            .iter()
            .map(|&lat| {
                if !lat.is_finite() || lat.abs() > std::f64::consts::FRAC_PI_2 {
                    return None;
                }
                let fy = if is_geo {
                    (PI * 0.5 - lat) / PI
                } else {
                    if lat.abs() > max_lat_rad {
                        return None;
                    }
                    (1.0 - (lat.tan() + 1.0 / lat.cos()).ln() / PI) * 0.5
                };
                Some(fy.clamp(0.0, 1.0 - f64::EPSILON))
            })
            .collect();
        let mut levels: Vec<u32> = self.resident.keys().map(|t| t.z).collect();
        levels.sort_unstable_by(|a, b| b.cmp(a));
        levels.dedup();
        let mut out = image::RgbaImage::new(dim, dim);
        let raw = out.as_mut();
        let bw = (base.width() - 1) as f64;
        let bh = (base.height() - 1) as f64;
        let mut cached: Option<(Tile, &image::RgbaImage)> = None;
        for (y_idx, &fy_opt) in fys.iter().enumerate() {
            let lat = lats[y_idx];
            for (x_idx, &fx_opt) in fxs.iter().enumerate() {
                let mut sampled = None;
                if let (Some(fx), Some(fy)) = (fx_opt, fy_opt) {
                    for &z in &levels {
                        let n = (1u32 << z) as f64;
                        let gx = fx * n * x_scale;
                        let gy = fy * n;
                        let t = Tile {
                            z,
                            x: gx.floor() as u32,
                            y: gy.floor() as u32,
                        };
                        let img_opt = if let Some((ct, cimg)) = cached {
                            if ct == t {
                                Some(cimg)
                            } else {
                                self.resident.get(&t).map(|r| {
                                    cached = Some((t, &r.image));
                                    &r.image
                                })
                            }
                        } else {
                            self.resident.get(&t).map(|r| {
                                cached = Some((t, &r.image));
                                &r.image
                            })
                        };
                        if let Some(img) = img_opt {
                            let w_max = img.width().saturating_sub(1);
                            let h_max = img.height().saturating_sub(1);
                            let u = (gx - gx.floor()) * w_max as f64;
                            let v = (gy - gy.floor()) * h_max as f64;
                            if self.nearest {
                                let px = (u.round() as u32).min(w_max);
                                let py = (v.round() as u32).min(h_max);
                                sampled = Some(img.get_pixel(px, py).0);
                            } else {
                                let x0 = (u.floor() as u32).min(w_max);
                                let y0 = (v.floor() as u32).min(h_max);
                                let x1 = (x0 + 1).min(w_max);
                                let y1 = (y0 + 1).min(h_max);
                                let ufx = (u - x0 as f64) as f32;
                                let vfy = (v - y0 as f64) as f32;
                                let p00 = img.get_pixel(x0, y0).0;
                                let p10 = img.get_pixel(x1, y0).0;
                                let p01 = img.get_pixel(x0, y1).0;
                                let p11 = img.get_pixel(x1, y1).0;
                                let inv_x = 1.0 - ufx;
                                let inv_y = 1.0 - vfy;
                                let mut rgba = [0u8; 4];
                                for c in 0..4 {
                                    let top = p00[c] as f32 * inv_x + p10[c] as f32 * ufx;
                                    let bot = p01[c] as f32 * inv_x + p11[c] as f32 * ufx;
                                    rgba[c] = (top * inv_y + bot * vfy).round().clamp(0.0, 255.0) as u8;
                                }
                                sampled = Some(rgba);
                            }
                            break;
                        }
                    }
                }
                let rgba = sampled.unwrap_or_else(|| {
                    let lon = lons[x_idx];
                    let bx = ((lon + PI) / TAU * bw).round().clamp(0.0, bw) as u32;
                    let by = ((PI * 0.5 - lat) / PI * bh).round().clamp(0.0, bh) as u32;
                    base.get_pixel(bx, by).0
                });
                let off = (y_idx * dim as usize + x_idx) * 4;
                raw[off..off + 4].copy_from_slice(&rgba);
            }
        }
        out
    }
    pub fn meshes(&self) -> Vec<&GpuMesh> {
        self.draws
            .iter()
            .filter_map(|(t, a)| {
                if *a == Some(*t) {
                    self.resident.get(t).map(|r| &r.mesh)
                } else {
                    self.coverage.get(&(*t, *a))
                }
            })
            .collect()
    }
    pub fn gpu_bytes(&self) -> usize {
        self.resident.values().map(|r| r.mesh.bytes).sum::<usize>()
            + self.coverage.values().map(|m| m.bytes).sum::<usize>()
    }
    pub fn bytes(&self) -> usize {
        self.resident
            .values()
            .map(|r| r.mesh.bytes + r.image.as_raw().len())
            .sum::<usize>()
            + self.coverage.values().map(|m| m.bytes).sum::<usize>()
    }
    pub fn stats(&self) -> String {
        format!(
            "imagery {} ready / {} regions | requests {} | LOD {} | failures {}",
            self.resident.len(),
            self.draws.len(),
            self.requests.values().filter(|s| s.inflight).count(),
            self.leaves.iter().map(|t| t.z).max().unwrap_or(0),
            self.errors
        )
    }
}
/// Mercator stops at ±85.051°; the bundled geographic image fills both polar caps.
pub fn polar_patch(north: bool) -> Primitive {
    let mut mesh = cesium_formats::globe_mesh(128, 8);
    for y in 0..=8 {
        for x in 0..=128 {
            let lon = x as f64 / 128.0 * TAU - PI;
            let fraction = y as f64 / 8.0;
            let limit = PI.sinh().atan();
            let lat = if north {
                PI * 0.5 - fraction * (PI * 0.5 - limit)
            } else {
                -limit - fraction * (PI * 0.5 - limit)
            };
            let v = &mut mesh.vertices[(y * 129 + x) as usize];
            v.position = Cartographic::radians(lon, lat, 0.0)
                .unwrap()
                .to_ecef()
                .as_vec3()
                .to_array();
            v.normal = DVec3::new(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin())
                .as_vec3()
                .to_array();
            v.uv = [x as f32 / 128.0, ((PI * 0.5 - lat) / PI) as f32];
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a native GPU or Mesa Vulkan software adapter"]
    fn progressive_coverage_cache_and_cancellation() {
        pollster::block_on(async {
            let instance = cesium_renderer::instance();
            let (_, device, queue) = cesium_renderer::device(&instance, None).await.unwrap();
            let mut renderer =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 800, 600)
                    .unwrap();
            let mut scene = crate::Scene::new(&mut renderer, None).unwrap();
            scene
                .set_imagery(
                    &mut renderer,
                    Provider::template(
                        "https://example.com/{z}/{x}/{y}.jpg",
                        Projection::Mercator,
                        8,
                        "test",
                    )
                    .unwrap(),
                )
                .unwrap();
            let layer = scene.imagery.as_mut().unwrap();
            let roots = layer.take_requests(4);
            assert_eq!(roots.len(), 4);
            assert!(roots.iter().all(|(t, _)| t.z == 1));
            for (t, _) in roots {
                layer
                    .submit(
                        &mut renderer,
                        t,
                        image::RgbaImage::from_pixel(16, 16, image::Rgba([80, 140, 60, 255])),
                    )
                    .unwrap();
            }
            scene.update_imagery(&mut renderer).unwrap();
            let layer = scene.imagery.as_mut().unwrap();
            assert!(layer.draws.iter().all(|(_, a)| a.is_some()));
            assert_eq!(layer.meshes().len(), layer.draws.len());
            let requests = layer.take_requests(4);
            let cancelled = requests[0].0;
            layer.cancel_requests();
            assert!(layer
                .submit(&mut renderer, cancelled, image::RgbaImage::new(16, 16))
                .is_err());
            let repeat = layer.take_requests(4);
            assert_eq!(
                requests.iter().map(|(t, _)| *t).collect::<Vec<_>>(),
                repeat.iter().map(|(t, _)| *t).collect::<Vec<_>>()
            );
            for (t, _) in repeat {
                layer.fail(t);
            }
            assert!(layer
                .take_requests(4)
                .iter()
                .all(|(t, _)| !requests.iter().any(|(old, _)| old == t)));
            layer.cancel_requests();
            // Large valid images cannot exhaust the cache even while visible ancestors are pinned.
            for _ in 0..30 {
                let work = layer.take_requests(4);
                if work.is_empty() {
                    break;
                }
                for (t, _) in work {
                    if layer
                        .submit(
                            &mut renderer,
                            t,
                            image::RgbaImage::from_pixel(
                                1024,
                                1024,
                                image::Rgba([60, 120, 170, 255]),
                            ),
                        )
                        .is_err()
                    {
                        layer.fail(t);
                    }
                }
                assert!(layer.bytes() <= GPU_BUDGET);
            }
            scene.update_imagery(&mut renderer).unwrap();
            let layer = scene.imagery.as_ref().unwrap();
            assert_eq!(layer.meshes().len(), layer.draws.len());
            assert!(layer.draws.iter().all(|(_, a)| a.is_some()));
            scene.orbit.zoom(100.0);
            scene.orbit.zoom(100.0);
            assert!(scene.orbit.height() < 20.0);
            scene.update_imagery(&mut renderer).unwrap();
            let layer = scene.imagery.as_ref().unwrap();
            assert!(!layer.meshes().is_empty());
            assert_eq!(layer.meshes().len(), layer.draws.len());
            let target = cesium_renderer::attachment(
                &renderer.device,
                800,
                600,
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
            renderer.resize(800, 600).unwrap();
        });
    }
    #[test]
    fn quadkeys_tms_and_poles() {
        assert_eq!(Tile { z: 3, x: 3, y: 5 }.quadkey(), "213");
        let p = Provider::natural_earth();
        assert!(p
            .url(Tile { z: 2, x: 7, y: 0 })
            .unwrap()
            .as_str()
            .ends_with("/2/7/3.jpg"));
        assert!(p.url(Tile { z: 2, x: 8, y: 0 }).is_err());
        assert!(p.url(Tile { z: 32, x: 0, y: 0 }).is_err());
        assert!(
            (coord(Tile { z: 0, x: 0, y: 0 }, Projection::Geographic, 0.0, 0.0).1 - PI * 0.5).abs()
                < 1e-10
        );
        assert!(
            (coord(Tile { z: 1, x: 0, y: 0 }, Projection::Mercator, 0.0, 0.0)
                .1
                .to_degrees()
                - 85.05112878)
                .abs()
                < 1e-7
        );
    }
    #[test]
    fn refinement_and_parent_uv() {
        let p = Provider::template(
            "https://example.com/{z}/{x}/{y}.jpg",
            Projection::Mercator,
            18,
            "",
        )
        .unwrap();
        let far = crate::Orbit::earth().camera(1280, 800);
        let mut orbit = crate::Orbit::earth();
        orbit.zoom(100.0);
        let a = select(&p, far, 0.0);
        let b = select(&p, orbit.camera(1280, 800), 0.0);
        assert!(a.len() <= MAX_LEAVES && b.len() <= MAX_LEAVES);
        assert!(b.iter().map(|t| t.z).max() > a.iter().map(|t| t.z).max());
        let mesh = patch(
            Tile { z: 2, x: 3, y: 1 },
            Projection::Mercator,
            Some(Tile { z: 1, x: 1, y: 0 }),
            0.0,
            false,
            false,
        );
        assert_eq!(mesh.vertices[0].uv, [0.5, 0.5]);
        let n = ((128u32 >> 2) + 1).pow(2) as usize;
        assert_eq!(mesh.vertices[n - 1].uv, [1.0, 1.0]);
    }
    #[test]
    fn metadata_credentials_and_bounded_decode() {
        let e = serde_json::json!({"type":"IMAGERY","externalType":"BING","options":{"url":"https://dev.virtualearth.net","key":"test","mapStyle":"Aerial"},"attributions":[{"html":"provider credit"}]});
        let m = serde_json::json!({"statusCode":200,"resourceSets":[{"resources":[{"imageUrl":"https://{subdomain}.example.com/{quadkey}.jpeg?mkt={culture}","imageUrlSubdomains":["t0","t1"],"zoomMax":20,"imageryProviders":[{"attribution":"source credit"}]}]}]});
        let p = Provider::from_bing(&e, &m).unwrap();
        assert!(p.credits.contains("source credit"));
        assert!(p
            .url(Tile { z: 1, x: 1, y: 0 })
            .unwrap()
            .path()
            .ends_with("1.jpeg"));
        assert!(Provider::ion_url("").is_err());
        assert!(decode(&vec![0; MAX_IMAGE_BYTES + 1]).is_err());
        assert!(decode(b"broken jpeg").is_err());
    }
}
