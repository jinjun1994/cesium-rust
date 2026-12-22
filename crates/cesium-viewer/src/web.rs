use crate::{limits, Scene};
use cesium_formats::decode_content;
use cesium_renderer::{device, instance, Renderer};
use cesium_tiles::{ContentState, Tileset};
use url::Url;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
fn js(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}
struct Running {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    scene: Scene,
    // Browser WebGPU keeps its external instance alive for the device lifetime.
    _adapter: wgpu::Adapter,
    _instance: wgpu::Instance,
}
#[wasm_bindgen]
pub struct WebViewer {
    running: Option<Running>,
    last_pick: String,
    rr_cursor: usize,
}
#[wasm_bindgen]
pub async fn attach_canvas(canvas: HtmlCanvasElement) -> Result<WebViewer, JsValue> {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&info.to_string()));
    }));
    let w = canvas.width();
    let h = canvas.height();
    let instance = instance();
    let surface = instance
        .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
        .map_err(js)?;
    let (adapter, device, queue) = device(&instance, Some(&surface)).await.map_err(js)?;
    let (base_format, format) =
        cesium_renderer::surface_formats(&surface.get_capabilities(&adapter)).map_err(js)?;
    let mut config = surface
        .get_default_config(&adapter, w.max(1), h.max(1))
        .ok_or_else(|| js("no surface configuration"))?;
    config.format = base_format;
    if base_format != format {
        config.view_formats = vec![format];
    }
    surface.configure(&device, &config);
    let mut renderer = Renderer::new(device, queue, format, w, h).map_err(js)?;
    let scene = Scene::new(&mut renderer, None).map_err(js)?;
    Ok(WebViewer {
        running: Some(Running {
            surface,
            config,
            renderer,
            scene,
            _adapter: adapter,
            _instance: instance,
        }),
        last_pick: "null".into(),
        rr_cursor: 0,
    })
}
#[wasm_bindgen]
impl WebViewer {
    #[wasm_bindgen(js_name=cameraCommand)]
    pub fn camera_command(&mut self, json: &str) -> Result<(), JsValue> {
        if json.len() > 16384 {
            return Err(js("camera command byte limit"));
        }
        let command: crate::camera_control::Command = serde_json::from_str(json).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.camera_command(command).map_err(js)?;
        r.renderer.invalidate_pick();
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(getter,js_name=cameraState)]
    pub fn camera_state(&self) -> String {
        self.running
            .as_ref()
            .map_or_else(|| "null".into(), |r| r.scene.camera_state().to_string())
    }
    #[wasm_bindgen(js_name=setPrimitiveInstances)]
    pub fn set_primitive_instances(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene
            .set_primitive_instances(&mut r.renderer, bytes)
            .map_err(js)?;
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(getter,js_name=maximumAliasedLineWidth)]
    pub fn maximum_aliased_line_width(&self) -> u32 {
        1
    }
    #[wasm_bindgen(js_name=setEntities)]
    pub fn set_entities(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        let specs = crate::entities::decode(bytes).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_entities(&mut r.renderer, specs).map_err(js)?;
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(js_name=setGroupedEntities)]
    pub fn set_grouped_entities(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene
            .set_grouped_entities(&mut r.renderer, bytes)
            .map_err(js)
    }
    #[wasm_bindgen(getter,js_name=entityGroups)]
    pub fn entity_groups(&self) -> String {
        self.running
            .as_ref()
            .map(|r| serde_json::to_string(r.scene.entity_groups()).unwrap())
            .unwrap_or_else(|| "[]".into())
    }
    #[wasm_bindgen(js_name=showEntityGroup)]
    pub fn show_entity_group(&mut self, id: &str, show: bool) -> bool {
        self.running.as_mut().is_some_and(|r| {
            let ok = r.scene.show_entity_group(id, show);
            r.renderer.invalidate_pick();
            ok
        })
    }
    #[wasm_bindgen(js_name=projectCartesian)]
    pub fn project_cartesian(&self, value: &str) -> Result<String, JsValue> {
        if value.len() > 1024 {
            return Err(js("position limit"));
        }
        let p: [f64; 3] = serde_json::from_str(value).map_err(js)?;
        let r = self
            .running
            .as_ref()
            .ok_or_else(|| js("viewer destroyed"))?;
        serde_json::to_string(&r.scene.cartesian_to_canvas(
            glam::DVec3::from_array(p),
            r.renderer.width,
            r.renderer.height,
        ))
        .map_err(js)
    }
    #[wasm_bindgen(js_name=loadCzml)]
    pub fn load_czml(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        let (specs, clock) = crate::entities::czml(bytes).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_entities(&mut r.renderer, specs).map_err(js)?;
        r.scene.clock = clock;
        r.scene.tick(0.);
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(js_name=setClock)]
    pub fn set_clock(&mut self, json: &str) -> Result<(), JsValue> {
        let c: crate::clock::Clock = serde_json::from_str(json).map_err(js)?;
        c.validate().map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.clock = c;
        r.scene.tick(0.);
        r.scene.refresh_timed_paths(&mut r.renderer).map_err(js)?;
        r.renderer.invalidate_pick();
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(getter,js_name=clockState)]
    pub fn clock_state(&self) -> String {
        self.running
            .as_ref()
            .map(|r| serde_json::to_string(&r.scene.clock).unwrap())
            .unwrap_or("null".into())
    }
    #[wasm_bindgen(js_name=advanceTime)]
    pub fn advance_time(&mut self, elapsed: f64) {
        if let Some(r) = &mut self.running {
            let before = r.scene.orbit.camera(1, 1);
            r.scene.tick(elapsed);
            let after = r.scene.orbit.camera(1, 1);
            if before.eye != after.eye || before.camera_to_ecef != after.camera_to_ecef {
                r.renderer.invalidate_pick();
                self.last_pick = "null".into();
            }
        }
    }
    #[wasm_bindgen(js_name=upsertEntities)]
    pub fn upsert_entities(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        let specs = crate::entities::decode(bytes).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene
            .upsert_entities(&mut r.renderer, specs)
            .map_err(js)?;
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(getter,js_name=entitySpecs)]
    pub fn entity_specs(&self) -> String {
        self.running
            .as_ref()
            .map(|r| serde_json::to_string(&r.scene.entity_specs()).unwrap())
            .unwrap_or("[]".into())
    }
    #[wasm_bindgen(js_name=showEntity)]
    pub fn show_entity(&mut self, id: &str, show: bool) -> bool {
        if let Some(r) = &mut self.running {
            let found = r.scene.show_entity(id, show);
            if found {
                r.renderer.invalidate_pick();
                self.last_pick = "null".into();
            }
            return found;
        }
        false
    }
    #[wasm_bindgen(js_name=removeEntity)]
    pub fn remove_entity(&mut self, id: &str) -> bool {
        if let Some(r) = &mut self.running {
            let removed = r.scene.remove_entity(id);
            if removed {
                r.renderer.invalidate_pick();
                self.last_pick = "null".into();
            }
            return removed;
        }
        false
    }
    #[wasm_bindgen(js_name=clearEntities)]
    pub fn clear_entities(&mut self) {
        if let Some(r) = &mut self.running {
            r.scene.clear_entities();
            r.renderer.invalidate_pick();
            self.last_pick = "null".into();
        }
    }
    #[wasm_bindgen(js_name=zoomToEntities)]
    pub fn zoom_to_entities(&mut self, json: &str) -> Result<(), JsValue> {
        if json.len() > 65536 {
            return Err(js("entity framing id byte limit"));
        }
        let ids: Vec<String> = serde_json::from_str(json).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene
            .zoom_to_entities(&ids, r.renderer.width, r.renderer.height)
            .map_err(js)?;
        r.renderer.invalidate_pick();
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(js_name=focusEntity)]
    pub fn focus_entity(&mut self, id: &str, range: f64) -> bool {
        if let Some(r) = &mut self.running {
            let found = r.scene.focus_entity(id, range);
            if found {
                r.renderer.invalidate_pick();
                self.last_pick = "null".into();
            }
            found
        } else {
            false
        }
    }
    #[wasm_bindgen(js_name=renderFrame)]
    pub fn render_frame(&mut self, pick_x: i32, pick_y: i32) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        if let Some(feature) = r.renderer.poll_pick() {
            r.renderer.selected = feature;
            self.last_pick=match feature {Some(f)=>serde_json::json!({"mesh":f.mesh.to_string(),"feature":f.feature,"properties":r.scene.properties(f)}).to_string(),None=>"null".into()};
        }
        if r.renderer.width == 0 || r.renderer.height == 0 {
            return Ok(());
        }
        r.scene.select(r.renderer.width, r.renderer.height);
        r.scene.update_imagery(&mut r.renderer).map_err(js)?;
        r.scene.update_terrain(&mut r.renderer).map_err(js)?;
        let texture = match r.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                r.surface.configure(&r.renderer.device, &r.config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(())
            }
            other => return Err(js(format!("surface: {other:?}"))),
        };
        let pick = if pick_x >= 0 && pick_y >= 0 {
            Some((pick_x as u32, pick_y as u32))
        } else {
            None
        };
        let view = texture.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(r.renderer.format()),
            ..Default::default()
        });
        let _ = r.scene.step_particles(0.0, &mut r.renderer);
        r.scene.render_ui(&mut r.renderer, &view, pick).map_err(js)?;

        r.renderer.queue.present(texture);
        Ok(())
    }
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.renderer.resize(width, height).map_err(js)?;
        if width > 0 && height > 0 {
            r.config.width = width;
            r.config.height = height;
            r.surface.configure(&r.renderer.device, &r.config);
        }
        Ok(())
    }
    pub fn orbit(&mut self, dx: f64, dy: f64) {
        if dx.is_finite() && dy.is_finite() {
            if let Some(r) = &mut self.running {
                r.scene.camera_drag(dx, dy);
                r.renderer.invalidate_pick();
                self.last_pick = "null".into();
            }
        }
    }
    pub fn zoom(&mut self, delta: f64) {
        if delta.is_finite() {
            if let Some(r) = &mut self.running {
                r.scene.camera_zoom(delta);
                r.renderer.invalidate_pick();
                self.last_pick = "null".into();
            }
        }
    }
    #[wasm_bindgen(js_name=focusGlobe)]
    pub fn focus_globe(&mut self) {
        if let Some(r) = &mut self.running {
            r.scene.focus_globe();
            r.renderer.invalidate_pick();
            self.last_pick = "null".into();
        }
    }
    #[wasm_bindgen(js_name=showGlobe)]
    pub fn show_globe(&mut self) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        let scene = Scene::new(&mut r.renderer, None).map_err(js)?;
        r.renderer
            .resize(r.renderer.width, r.renderer.height)
            .map_err(js)?;
        r.renderer.selected = None;
        r.scene = scene;
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(js_name=addGeoJson)]
    pub fn add_geojson(&mut self, bytes: &[u8], style: &str) -> Result<u32, JsValue> {
        let options: crate::geojson::Style = serde_json::from_str(style).map_err(js)?;
        let data = crate::geojson::decode(bytes, &options, &Default::default()).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.add_geojson(&mut r.renderer, data).map_err(js)
    }
    #[wasm_bindgen(js_name=removeGeoJson)]
    pub fn remove_geojson(&mut self, id: u32) -> bool {
        if let Some(r) = &mut self.running {
            let removed = r.scene.remove_geojson(id);
            if removed {
                r.renderer.invalidate_pick();
                self.last_pick = "null".into();
            }
            return removed;
        }
        false
    }
    #[wasm_bindgen(js_name=clearGeoJson)]
    pub fn clear_geojson(&mut self) {
        if let Some(r) = &mut self.running {
            r.scene.clear_geojson();
            r.renderer.invalidate_pick();
            self.last_pick = "null".into();
        }
    }
    #[wasm_bindgen(js_name=focusGeoJson)]
    pub fn focus_geojson(&mut self, id: u32) -> bool {
        if let Some(r) = &mut self.running {
            let found = r.scene.focus_geojson(id);
            if found {
                r.renderer.invalidate_pick();
                self.last_pick = "null".into();
            }
            found
        } else {
            false
        }
    }
    #[wasm_bindgen(js_name=loadBytes)]
    pub fn load_bytes(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.renderer
            .resize(r.renderer.width, r.renderer.height)
            .map_err(js)?;
        r.renderer.selected = None;
        if bytes.starts_with(b"pnts") {
            let cloud = cesium_formats::decode_point_cloud(bytes, &limits()).map_err(js)?;
            r.scene
                .add_static_points(&mut r.renderer, cloud)
                .map_err(js)?;
        } else {
            let c = decode_content(bytes, &limits()).map_err(js)?;
            r.scene.add_static(&mut r.renderer, c).map_err(js)?;
        }
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(getter, js_name=pointCloudOptions)]
    pub fn point_cloud_options(&self) -> String {
        self.running.as_ref().map_or_else(
            || "null".into(),
            |r| {
                serde_json::to_string(&r.scene.point_cloud_options())
                    .unwrap_or_else(|_| "null".into())
            },
        )
    }

    /// Set the implemented point shading options using camelCase JSON.
    #[wasm_bindgen(js_name=setPointCloudOptions)]
    pub fn set_point_cloud_options(&mut self, json: &str) -> Result<(), JsValue> {
        let options: crate::PointCloudOptions = serde_json::from_str(json).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_point_cloud_options(options).map_err(js)?;
        r.renderer.invalidate_pick();
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(js_name=loadTileset)]
    pub fn load_tileset(&mut self, bytes: &[u8], base: &str) -> Result<(), JsValue> {
        let t = Tileset::parse(bytes, Url::parse(base).map_err(js)?, &limits()).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_tileset(t);
        r.renderer.selected = None;
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(js_name=addTileset)]
    pub fn add_tileset(
        &mut self,
        bytes: &[u8],
        base: &str,
        clip_enabled: bool,
    ) -> Result<u32, JsValue> {
        let t = Tileset::parse(bytes, Url::parse(base).map_err(js)?, &limits()).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        Ok(r.scene.add_tileset(t, clip_enabled) as u32)
    }
    #[wasm_bindgen(js_name=clearTileset)]
    pub fn clear_tileset(&mut self) {
        if let Some(r) = &mut self.running {
            r.scene.clear_tileset();
            r.renderer.selected = None;
            self.last_pick = "null".into();
        }
    }
    #[wasm_bindgen(js_name=setTilesetStyle)]
    pub fn set_tileset_style(&mut self, style_json: Option<String>) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene
            .set_tileset_style(style_json.as_deref())
            .map_err(js)
    }
    #[wasm_bindgen(js_name=setExtraTilesetStyle)]
    pub fn set_extra_tileset_style(
        &mut self,
        ts_index: u32,
        style_json: Option<String>,
    ) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        let idx = usize::try_from(ts_index)
            .ok()
            .and_then(|v| v.checked_sub(1))
            .ok_or_else(|| js("invalid extra tileset index"))?;
        r.scene
            .set_extra_tileset_style(idx, style_json.as_deref())
            .map_err(js)
    }
    #[wasm_bindgen(js_name=setEdgeDisplayMode)]
    pub fn set_edge_display_mode(&mut self, mode: &str) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.edge_display_mode = match mode {
            "EDGES_ONLY" | "EdgesOnly" | "edges_only" => cesium_renderer::EdgeDisplayMode::EdgesOnly,
            "SURFACES_AND_EDGES" | "SurfacesAndEdges" | "surfaces_and_edges" => {
                cesium_renderer::EdgeDisplayMode::SurfacesAndEdges
            }
            _ => cesium_renderer::EdgeDisplayMode::SurfacesOnly,
        };
        r.scene.request_render();
        Ok(())
    }
    #[wasm_bindgen(js_name=setDebugColorizeTiles)]
    pub fn set_debug_colorize_tiles(&mut self, enabled: bool) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_debug_colorize_tiles(enabled);
        Ok(())
    }
    #[wasm_bindgen(js_name=setSandcastleUi)]
    pub fn set_sandcastle_ui(&mut self, case_id: Option<String>) -> bool {
        let Some(r) = &mut self.running else {
            return false;
        };
        r.scene.sandcastle_ui.set_case(case_id.as_deref());
        r.scene.request_render();
        r.scene.sandcastle_ui.is_active()
    }
    #[wasm_bindgen(js_name=isSandcastleUiActive)]
    pub fn is_sandcastle_ui_active(&self) -> bool {
        self.running
            .as_ref()
            .is_some_and(|r| r.scene.sandcastle_ui.is_active())
    }
    #[wasm_bindgen(js_name=uiPointerMove)]
    pub fn ui_pointer_move(&mut self, x: f32, y: f32) {
        if let Some(r) = &mut self.running {
            r.renderer.egui.pointer_move(x, y);
            r.scene.request_render();
        }
    }
    #[wasm_bindgen(js_name=uiPointerButton)]
    pub fn ui_pointer_button(&mut self, x: f32, y: f32, button: u8, pressed: bool) {
        if let Some(r) = &mut self.running {
            let btn = match button {
                1 => egui::PointerButton::Middle,
                2 => egui::PointerButton::Secondary,
                _ => egui::PointerButton::Primary,
            };
            r.renderer.egui.pointer_button(x, y, btn, pressed);
            r.scene.request_render();
        }
    }
    #[wasm_bindgen(js_name=uiScroll)]
    pub fn ui_scroll(&mut self, dx: f32, dy: f32) {
        if let Some(r) = &mut self.running {
            r.renderer.egui.scroll(dx, dy);
            r.scene.request_render();
        }
    }
    #[wasm_bindgen(js_name=uiWantsPointer)]
    pub fn ui_wants_pointer(&self) -> bool {
        self.running
            .as_ref()
            .is_some_and(|r| r.renderer.egui.wants_pointer_input())
    }
    #[wasm_bindgen(js_name=setMaxSse)]
    pub fn set_max_sse(&mut self, sse: f64) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        if sse.is_finite() && sse > 0.0 {
            r.scene.max_sse = sse;
            r.scene.request_render();
        }
        Ok(())
    }
    #[wasm_bindgen(js_name=setTilesetModelMatrix)]
    pub fn set_tileset_model_matrix(&mut self, matrix: &[f64]) -> Result<(), JsValue> {
        if matrix.len() != 16 || matrix.iter().any(|v| !v.is_finite()) {
            return Err(js("16 finite matrix elements required"));
        }
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene
            .set_tileset_model_matrix(glam::DMat4::from_cols_slice(matrix));
        Ok(())
    }
    #[wasm_bindgen(js_name=tilesetMetadata)]
    pub fn tileset_metadata(&self) -> JsValue {
        let Some(meta) = self
            .running
            .as_ref()
            .and_then(|r| r.scene.tileset.as_ref())
            .and_then(|t| t.metadata.as_ref())
        else {
            return JsValue::NULL;
        };
        serde_json::to_string(meta)
            .map(|s| JsValue::from_str(&s))
            .unwrap_or(JsValue::NULL)
    }
    #[wasm_bindgen(js_name=setSplitPosition)]
    pub fn set_split_position(&mut self, position: f32) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.renderer.split_position = position.clamp(0.0, 1.0);
        r.scene.request_render();
        Ok(())
    }
    #[wasm_bindgen(js_name=setDrapeImagery)]
    pub fn set_drape_imagery(
        &mut self,
        west_deg: f64,
        south_deg: f64,
        east_deg: f64,
        north_deg: f64,
        rgba: &[u8],
        width: u32,
        height: u32,
    ) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        let rect = [
            west_deg.to_radians() as f32,
            south_deg.to_radians() as f32,
            east_deg.to_radians() as f32,
            north_deg.to_radians() as f32,
        ];
        r.renderer
            .set_drape_imagery(rect, rgba, width, height)
            .map_err(js)?;
        r.scene.request_render();
        Ok(())
    }
    #[wasm_bindgen(js_name=clearDrapeImagery)]
    pub fn clear_drape_imagery(&mut self) {
        if let Some(r) = &mut self.running {
            r.renderer.clear_drape_imagery();
            r.scene.request_render();
        }
    }
    #[wasm_bindgen(js_name=setTilesetSplitDirection)]
    pub fn set_tileset_split_direction(&mut self, dir: i8) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_tileset_split_direction(dir);
        Ok(())
    }
    #[wasm_bindgen(js_name=setExtraTilesetSplitDirection)]
    pub fn set_extra_tileset_split_direction(&mut self, ts_index: u32, dir: i8) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        let idx = usize::try_from(ts_index)
            .ok()
            .and_then(|v| v.checked_sub(1))
            .ok_or_else(|| js("invalid extra tileset index"))?;
        r.scene
            .set_extra_tileset_split_direction(idx, dir)
            .map_err(js)
    }
    #[wasm_bindgen(js_name=setExtraTilesetClassification)]
    pub fn set_extra_tileset_classification(
        &mut self,
        ts_index: u32,
        classification: bool,
    ) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        let idx = usize::try_from(ts_index)
            .ok()
            .and_then(|v| v.checked_sub(1))
            .ok_or_else(|| js("invalid extra tileset index"))?;
        r.scene
            .set_extra_tileset_classification(idx, classification)
            .map_err(js)
    }
    #[wasm_bindgen(js_name=setPostProcess)]
    pub fn set_post_process(&mut self, config_json: Option<String>) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        let config = match config_json.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                serde_json::from_str::<cesium_renderer::PostProcessConfig>(text)
                    .map_err(|e| js(&format!("invalid post-process config: {e}")))?
            }
            _ => cesium_renderer::PostProcessConfig::default(),
        };
        r.renderer.post_process = config;
        Ok(())
    }
    #[wasm_bindgen(js_name=setGlobeRender)]
    pub fn set_globe_render(&mut self, config_json: Option<String>) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        let config = match config_json.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                serde_json::from_str::<cesium_renderer::GlobeRenderConfig>(text)
                    .map_err(|e| js(&format!("invalid globe render config: {e}")))?
            }
            _ => cesium_renderer::GlobeRenderConfig::default(),
        };
        r.scene
            .set_allow_underground(config.translucency_enabled || !config.back_face_culling);
        r.renderer.globe_render = config;
        r.renderer.render_dirty = true;
        Ok(())
    }
    #[wasm_bindgen(js_name=setClippingPlanes)]
    pub fn set_clipping_planes(&mut self, config_json: Option<String>) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        let config = match config_json.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                Some(serde_json::from_str::<cesium_renderer::ClippingPlanesConfig>(text)
                    .map_err(|e| js(&format!("invalid clipping config: {e}")))?)
            }
            _ => None,
        };
        r.renderer.clipping_planes = config;
        r.renderer.render_dirty = true;
        Ok(())
    }
    #[wasm_bindgen(js_name=setVoxels)]
    pub fn set_voxels(&mut self, spec_json: Option<String>) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        match spec_json.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                let spec = serde_json::from_str::<crate::voxels::VoxelSpec>(text)
                    .map_err(|e| js(&format!("invalid voxels: {e}")))?;
                r.scene
                    .set_voxels(spec, &mut r.renderer)
                    .map_err(js)
            }
            _ => {
                r.scene.clear_voxels();
                Ok(())
            }
        }
    }
    #[wasm_bindgen(js_name=setClouds)]
    pub fn set_clouds(&mut self, specs_json: Option<String>) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        match specs_json.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                let specs = serde_json::from_str::<Vec<crate::clouds::CloudSpec>>(text)
                    .map_err(|e| js(&format!("invalid clouds: {e}")))?;
                r.scene
                    .set_clouds(specs, &mut r.renderer)
                    .map_err(js)
            }
            _ => {
                r.scene.clear_clouds();
                Ok(())
            }
        }
    }
    #[wasm_bindgen(js_name=setPanorama)]
    pub fn set_panorama(&mut self, spec_json: Option<String>, image_bytes: Option<Vec<u8>>) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        match (spec_json.as_deref(), image_bytes.as_deref()) {
            (Some(text), Some(bytes)) if !text.trim().is_empty() && !bytes.is_empty() => {
                let spec = serde_json::from_str::<crate::panorama::PanoramaSpec>(text)
                    .map_err(|e| js(&format!("invalid panorama spec: {e}")))?;
                r.scene
                    .set_panorama(spec, bytes, &mut r.renderer)
                    .map_err(js)
            }
            _ => {
                r.scene.clear_panorama();
                Ok(())
            }
        }
    }
    #[wasm_bindgen(js_name=setParticleSystems)]
    pub fn set_particle_systems(&mut self, specs_json: Option<String>) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        match specs_json.as_deref() {
            Some(text) if !text.trim().is_empty() => {
                let specs = serde_json::from_str::<Vec<crate::particles::ParticleSystemSpec>>(text)
                    .map_err(|e| js(&format!("invalid particle systems: {e}")))?;
                r.scene
                    .set_particle_systems(specs, &mut r.renderer)
                    .map_err(js)
            }
            _ => {
                r.scene.clear_particle_systems();
                Ok(())
            }
        }
    }
    #[wasm_bindgen(js_name=setCustomShader)]
    pub fn set_custom_shader(&mut self, glsl: Option<String>) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.renderer.set_custom_shader(glsl.as_deref()).map_err(js)?;
        r.scene.request_render();
        Ok(())
    }
    #[wasm_bindgen(js_name=setOrthographic)]
    pub fn set_orthographic(&mut self, half_height: f64) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_orthographic(half_height);
        Ok(())
    }
    #[wasm_bindgen(js_name=setSceneMode)]
    pub fn set_scene_mode(&mut self, mode: &str) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        let m = match mode {
            "2D" | "SCENE2D" | "2d" => cesium_math::SceneMode::Scene2D,
            "CV" | "COLUMBUS_VIEW" | "columbus" => cesium_math::SceneMode::ColumbusView,
            _ => cesium_math::SceneMode::Scene3D,
        };
        r.scene.set_scene_mode(&mut r.renderer, m).map_err(js)
    }
    #[wasm_bindgen(js_name=setView2D)]
    pub fn set_view_2d(&mut self, lon_deg: f64, lat_deg: f64, height: f64, heading_rad: f64) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_view_2d(lon_deg, lat_deg, height, heading_rad).map_err(js)
    }
    #[wasm_bindgen(js_name=setPublicTerrain)]
    pub fn set_public_terrain(&mut self) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene
            .set_terrain(&mut r.renderer, crate::terrain::Provider::public_terrain())
            .map_err(js)
    }
    #[wasm_bindgen(js_name=setTerrariumTerrain)]
    pub fn set_terrarium_terrain(&mut self, template: &str, max_level: u32) -> Result<(), JsValue> {
        let provider = crate::terrain::Provider::terrarium(template, max_level).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_terrain(&mut r.renderer, provider).map_err(js)
    }
    #[wasm_bindgen(js_name=setTerrainLayer)]
    pub fn set_terrain_layer(
        &mut self,
        bytes: &[u8],
        source: &str,
        authorization: &str,
    ) -> Result<(), JsValue> {
        let mut provider =
            crate::terrain::Provider::layer(bytes, Url::parse(source).map_err(js)?).map_err(js)?;
        if !authorization.is_empty() {
            provider = provider
                .with_authorization(authorization.into())
                .map_err(js)?;
        }
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_terrain(&mut r.renderer, provider).map_err(js)
    }
    #[wasm_bindgen(js_name=cancelTerrainRequests)]
    pub fn cancel_terrain_requests(&mut self) {
        if let Some(layer) = self.running.as_mut().and_then(|r| r.scene.terrain.as_mut()) {
            layer.cancel_requests();
        }
    }
    #[wasm_bindgen(js_name=clearTerrain)]
    pub fn clear_terrain(&mut self) {
        if let Some(r) = &mut self.running {
            r.scene.clear_terrain();
        }
    }
    #[wasm_bindgen(js_name=setTerrainOptions)]
    pub fn set_terrain_options(&mut self, exaggeration: f64, sse: f64) -> Result<(), JsValue> {
        self.running
            .as_mut()
            .and_then(|r| r.scene.terrain.as_mut())
            .ok_or_else(|| js("terrain not enabled"))?
            .options(exaggeration, sse)
            .map_err(js)
    }
    #[wasm_bindgen(js_name=sampleHeight)]
    pub fn sample_height(&self, longitude: f64, latitude: f64) -> Option<f64> {
        self.running
            .as_ref()?
            .scene
            .terrain
            .as_ref()?
            .height_at(longitude.to_radians(), latitude.to_radians())
    }
    #[wasm_bindgen(js_name=focusLocation)]
    pub fn focus_location(
        &mut self,
        longitude: f64,
        latitude: f64,
        height: f64,
    ) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene
            .focus_location(longitude, latitude, height)
            .map_err(js)?;
        r.renderer.invalidate_pick();
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(js_name=lookAtTerrain)]
    pub fn look_at_terrain(&mut self, lon: f64, lat: f64, range: f64) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.look_at_terrain(lon, lat, range).map_err(js)?;
        r.renderer.invalidate_pick();
        self.last_pick = "null".into();
        Ok(())
    }
    #[wasm_bindgen(js_name=takeTerrainRequests)]
    pub fn take_terrain_requests(&mut self, max: u32) -> Result<String, JsValue> {
        let Some(layer) = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?
            .scene
            .terrain
            .as_mut()
        else {
            return Ok("[]".into());
        };
        let authorization = layer.provider.authorization().map(str::to_owned);
        let accept = layer.provider.accept().to_owned();
        let requests:Vec<_>=layer.take_requests(max.min(8) as usize).into_iter().map(|(tile,url)|serde_json::json!({"id":tile.key(),"url":url.as_str(),"authorization":authorization,"accept":accept})).collect();
        serde_json::to_string(&requests).map_err(js)
    }
    #[wasm_bindgen(js_name=submitTerrain)]
    pub fn submit_terrain(&mut self, id: &str, bytes: &[u8]) -> Result<(), JsValue> {
        let tile = crate::imagery::Tile::parse(id).ok_or_else(|| js("terrain tile key"))?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        let layer = r
            .scene
            .terrain
            .as_mut()
            .ok_or_else(|| js("terrain disabled"))?;
        let data = crate::terrain::decode(bytes, layer.provider.format).map_err(js)?;
        layer
            .submit(&mut r.renderer, tile, data, r.scene.imagery.as_ref())
            .map_err(js)
    }
    #[wasm_bindgen(js_name=failTerrain)]
    pub fn fail_terrain(&mut self, id: &str, permanent: Option<bool>) {
        if let Some(layer) = self.running.as_mut().and_then(|r| r.scene.terrain.as_mut()) {
            if let Some(tile) = crate::imagery::Tile::parse(id) {
                if permanent.unwrap_or(false) {
                    layer.fail_permanent(tile);
                } else {
                    layer.fail(tile);
                }
            }
        }
    }
    #[wasm_bindgen(getter,js_name=terrainCredits)]
    pub fn terrain_credits(&self) -> String {
        self.running
            .as_ref()
            .and_then(|r| r.scene.terrain.as_ref())
            .map_or(String::new(), |t| t.provider.credits.clone())
    }
    #[wasm_bindgen(js_name=setImageryTemplate)]
    pub fn set_imagery_template(
        &mut self,
        template: &str,
        geographic: bool,
        max: u32,
        credits: &str,
    ) -> Result<(), JsValue> {
        let p = crate::imagery::Provider::template(
            template,
            if geographic {
                crate::imagery::Projection::Geographic
            } else {
                crate::imagery::Projection::Mercator
            },
            max,
            credits,
        )
        .map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_imagery(&mut r.renderer, p).map_err(js)
    }
    #[wasm_bindgen(js_name=addImageryOverlay)]
    pub fn add_imagery_overlay(
        &mut self,
        template: &str,
        geographic: bool,
        max: u32,
        credits: &str,
        nearest: Option<bool>,
        split_direction: Option<i8>,
        alpha: Option<f32>,
        brightness: Option<f32>,
    ) -> Result<(), JsValue> {
        let p = crate::imagery::Provider::template(
            template,
            if geographic {
                crate::imagery::Projection::Geographic
            } else {
                crate::imagery::Projection::Mercator
            },
            max,
            credits,
        )
        .map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene
            .add_overlay_imagery_styled(
                &mut r.renderer,
                p,
                nearest.unwrap_or(false),
                split_direction.unwrap_or(0),
                alpha.unwrap_or(1.0),
                brightness.unwrap_or(1.0),
            )
            .map_err(js)
    }
    #[wasm_bindgen(js_name=clearImageryOverlays)]
    pub fn clear_imagery_overlays(&mut self) {
        if let Some(r) = &mut self.running {
            r.scene.clear_overlay_imagery();
        }
    }
    #[wasm_bindgen(js_name=setWorldImagery)]
    pub fn set_world_imagery(&mut self, endpoint: &str, metadata: &str) -> Result<(), JsValue> {
        let e = serde_json::from_str(endpoint).map_err(js)?;
        let m = serde_json::from_str(metadata).map_err(js)?;
        let p = crate::imagery::Provider::from_bing(&e, &m).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.set_imagery(&mut r.renderer, p).map_err(js)
    }
    #[wasm_bindgen(js_name=cancelRequests)]
    pub fn cancel_requests(&mut self) {
        if let Some(r) = &mut self.running {
            if let Some(layer) = &mut r.scene.imagery {
                layer.cancel_requests();
            }
            for overlay in &mut r.scene.overlay_imagery {
                overlay.cancel_requests();
            }
            if let Some(layer) = &mut r.scene.terrain {
                layer.cancel_requests();
            }
            if let Some(set) = &mut r.scene.tileset {
                for tile in &mut set.tiles {
                    if tile.state == ContentState::Downloading {
                        tile.state = ContentState::Unrequested;
                    }
                }
            }
        }
    }
    #[wasm_bindgen(js_name=takeImageryRequests)]
    pub fn take_imagery_requests(&mut self, max: u32) -> Result<String, JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        let mut a = Vec::new();
        if let Some(layer) = &mut r.scene.imagery {
            a.extend(
                layer
                    .take_requests(max as usize)
                    .into_iter()
                    .map(|(t, u)| serde_json::json!({"id":t.key(),"url":u.as_str()})),
            );
        }
        for (idx, overlay) in r.scene.overlay_imagery.iter_mut().enumerate() {
            a.extend(
                overlay
                    .take_requests(max as usize)
                    .into_iter()
                    .map(|(t, u)| serde_json::json!({"id":format!("ov:{idx}:{}", t.key()),"url":u.as_str()})),
            );
        }
        Ok(serde_json::to_string(&a).map_err(js)?)
    }
    #[wasm_bindgen(js_name=submitImagery)]
    pub fn submit_imagery(&mut self, key: &str, bytes: &[u8]) -> Result<(), JsValue> {
        let image = crate::imagery::decode(bytes).map_err(js)?;
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        if let Some(rest) = key.strip_prefix("ov:") {
            let (idx_str, tile_key) = rest
                .split_once(':')
                .ok_or_else(|| js("invalid overlay tile key"))?;
            let idx: usize = idx_str
                .parse()
                .map_err(|_| js("invalid overlay layer index"))?;
            let tile = crate::imagery::Tile::parse(tile_key)
                .ok_or_else(|| js("invalid tile key"))?;
            let layer = r
                .scene
                .overlay_imagery
                .get_mut(idx)
                .ok_or_else(|| js("no overlay imagery layer"))?;
            return layer.submit(&mut r.renderer, tile, image).map_err(js);
        }
        let tile = crate::imagery::Tile::parse(key).ok_or_else(|| js("invalid tile key"))?;
        let layer = r
            .scene
            .imagery
            .as_mut()
            .ok_or_else(|| js("no imagery layer"))?;
        layer.submit(&mut r.renderer, tile, image).map_err(js)
    }
    #[wasm_bindgen(js_name=failImagery)]
    pub fn fail_imagery(&mut self, key: &str) {
        let Some(r) = &mut self.running else {
            return;
        };
        if let Some(rest) = key.strip_prefix("ov:") {
            if let Some((idx_str, tile_key)) = rest.split_once(':') {
                if let (Ok(idx), Some(t)) = (
                    idx_str.parse::<usize>(),
                    crate::imagery::Tile::parse(tile_key),
                ) {
                    if let Some(layer) = r.scene.overlay_imagery.get_mut(idx) {
                        layer.fail(t);
                    }
                }
            }
            return;
        }
        if let (Some(t), Some(i)) = (crate::imagery::Tile::parse(key), &mut r.scene.imagery) {
            i.fail(t);
        }
    }
    #[wasm_bindgen(getter,js_name=imageryCredits)]
    pub fn imagery_credits(&self) -> String {
        self.running
            .as_ref()
            .map_or(String::new(), |r| r.scene.imagery_credits().into())
    }
    #[wasm_bindgen(js_name=takeRequests)]
    pub fn take_requests(&mut self, max: u32) -> Result<String, JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        if r.renderer.width == 0 || r.renderer.height == 0 {
            return Ok("[]".into());
        }
        let requested = r.scene.select(r.renderer.width, r.renderer.height);
        let mut result = Vec::new();
        let cap = (max.max(1) as usize).min(12);
        let mut extra_iters: Vec<(usize, std::vec::IntoIter<usize>)> = r
            .scene
            .extra_tilesets
            .iter()
            .enumerate()
            .map(|(idx, extra)| {
                let reqs = extra
                    .last_selection
                    .as_ref()
                    .map(|s| s.requests.clone())
                    .unwrap_or_default();
                (idx, reqs.into_iter())
            })
            .collect();
        let mut main_iter = requested.into_iter();
        let n_extras = extra_iters.len();
        let start = if n_extras > 0 { self.rr_cursor % n_extras } else { 0 };
        self.rr_cursor = self.rr_cursor.wrapping_add(1);
        while result.len() < cap {
            let mut progressed = false;
            if let Some(t) = &mut r.scene.tileset {
                let mut main_taken = 0;
                while main_taken < 4 && result.len() < cap {
                    let Some(id) = main_iter.next() else { break; };
                    if t.tiles[id].state == ContentState::Unrequested {
                        if let Some(url) = t.tiles[id].uri.as_ref() {
                            result.push(serde_json::json!({"id":id,"url":url.as_str(),"tilesetIndex":0}));
                            t.tiles[id].state = ContentState::Downloading;
                            progressed = true;
                            main_taken += 1;
                        }
                    }
                }
            }
            for step in 0..n_extras {
                if result.len() >= cap {
                    break;
                }
                let slot = (start + step) % n_extras;
                let (idx, iter) = &mut extra_iters[slot];
                let extra = &mut r.scene.extra_tilesets[*idx];
                let ts_index = *idx + 1;
                while let Some(id) = iter.next() {
                    if extra.tileset.tiles[id].state == ContentState::Unrequested {
                        if let Some(url) = extra.tileset.tiles[id].uri.as_ref() {
                            let packed = ((ts_index as u32) << 24) | (id as u32 & 0x00FF_FFFF);
                            result.push(serde_json::json!({"id":packed,"url":url.as_str(),"tilesetIndex":ts_index}));
                            extra.tileset.tiles[id].state = ContentState::Downloading;
                            progressed = true;
                            break;
                        }
                    }
                }
            }
            if !progressed {
                break;
            }
        }
        Ok(serde_json::Value::Array(result).to_string())
    }
    #[wasm_bindgen(js_name=submitTile)]
    pub fn submit_tile(&mut self, packed_id: u32, bytes: &[u8]) -> Result<(), JsValue> {
        let r = self
            .running
            .as_mut()
            .ok_or_else(|| js("viewer destroyed"))?;
        r.scene.select(r.renderer.width, r.renderer.height);
        let ts_index = (packed_id >> 24) as usize;
        let id = (packed_id & 0x00FF_FFFF) as usize;
        if bytes.iter().find(|v| !v.is_ascii_whitespace()) == Some(&b'{') {
            if let Ok(val) = serde_json::from_slice::<serde_json::Value>(bytes) {
                if val.get("root").is_some() || val.get("geometricError").is_some() {
                    let tileset = if ts_index == 0 {
                        r.scene.tileset.as_mut().ok_or_else(|| js("no tileset"))?
                    } else {
                        &mut r
                            .scene
                            .extra_tilesets
                            .get_mut(ts_index - 1)
                            .ok_or_else(|| js("no extra tileset"))?
                            .tileset
                    };
                    return tileset
                        .attach_external(id, bytes, &limits())
                        .map_err(js);
                }
            }
        }
        if bytes.starts_with(b"pnts") {
            let cloud = cesium_formats::decode_point_cloud(bytes, &limits()).map_err(js)?;
            r.scene
                .commit_point_tile(&mut r.renderer, id, cloud)
                .map_err(js)
        } else {
            let c = decode_content(bytes, &limits()).map_err(js)?;
            if ts_index == 0 {
                r.scene
                    .commit_tile(&mut r.renderer, id, c)
                    .map_err(js)
            } else {
                r.scene
                    .commit_extra_tile(&mut r.renderer, ts_index - 1, id, c)
                    .map_err(js)
            }
        }
    }
    #[wasm_bindgen(js_name=failTile)]
    pub fn fail_tile(&mut self, packed_id: u32) {
        if let Some(r) = &mut self.running {
            let ts_index = (packed_id >> 24) as usize;
            let id = (packed_id & 0x00FF_FFFF) as usize;
            if ts_index == 0 {
                if let Some(t) = &mut r.scene.tileset {
                    if let Some(tile) = t.tiles.get_mut(id) {
                        tile.state = ContentState::PermanentFailure;
                        r.scene.errors += 1;
                    }
                }
            } else if let Some(extra) = r.scene.extra_tilesets.get_mut(ts_index - 1) {
                if let Some(tile) = extra.tileset.tiles.get_mut(id) {
                    tile.state = ContentState::PermanentFailure;
                    r.scene.errors += 1;
                }
            }
        }
    }
    #[wasm_bindgen(getter,js_name=lastPick)]
    pub fn last_pick(&self) -> String {
        self.last_pick.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn stats(&self) -> String {
        self.running
            .as_ref()
            .map(|r| r.scene.stats())
            .unwrap_or_else(|| "destroyed".into())
    }
    #[wasm_bindgen(getter, js_name=frameStats)]
    pub fn frame_stats(&self) -> String {
        let Some(r) = self.running.as_ref() else {
            return "null".into();
        };
        let Some(summary) = r.renderer.stats_summary() else {
            return "null".into();
        };
        let last = &summary.last_frame;
        let vertex_bytes = last.resident_mesh_bytes;
        let texture_bytes = last.resident_texture_bytes;
        let uniform_bytes = last.uniform_buffer_bytes;
        let total_vram_bytes = vertex_bytes + texture_bytes + uniform_bytes;
        serde_json::json!({
            "vertexVramBytes": vertex_bytes,
            "textureVramBytes": texture_bytes,
            "uniformVramBytes": uniform_bytes,
            "totalVramBytes": total_vram_bytes,
            "cpuFrameMs": last.total_cpu_ms(),
            "cpuP50Ms": summary.cpu_p50_ms,
            "cpuP95Ms": summary.cpu_p95_ms,
            "drawCalls": last.draw_calls,
            "triangles": last.triangles_drawn,
            "objectCount": last.object_count,
        })
        .to_string()
    }
    pub fn destroy(&mut self) {
        if let Some(r) = self.running.take() {
            r.renderer.device.destroy();
        }
        self.last_pick = "null".into();
    }
}

#[wasm_bindgen(js_name=bingMetadataUrl)]
pub fn bing_metadata_url(endpoint: &str) -> Result<String, JsValue> {
    let e = serde_json::from_str(endpoint).map_err(js)?;
    crate::imagery::Provider::bing_metadata_url(&e)
        .map(|u| u.to_string())
        .map_err(js)
}
