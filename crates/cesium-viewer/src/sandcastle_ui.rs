use crate::PointCloudOptions;
use cesium_renderer::{EdgeDisplayMode, GlobeRenderConfig, PostProcessConfig};

#[derive(Clone, Debug, Default)]
pub struct SandcastleUi {
    pub active_case: Option<String>,
    // Bloom
    pub bloom_enabled: bool,
    pub bloom_glow_only: bool,
    pub bloom_contrast: f32,
    pub bloom_brightness: f32,
    pub bloom_delta: f32,
    pub bloom_sigma: f32,
    pub bloom_step_size: f32,
    // Depth of Field
    pub dof_enabled: bool,
    pub dof_focal_distance: f32,
    pub dof_delta: f32,
    pub dof_sigma: f32,
    pub dof_step_size: f32,
    // Ambient Occlusion
    pub ao_enabled: bool,
    pub ao_only: bool,
    pub ao_intensity: f32,
    pub ao_bias: f32,
    pub ao_length_cap: f32,
    pub ao_step_count: f32,
    pub ao_direction_count: f32,
    // Point Cloud Shading
    pub pc_max_sse: f32,
    pub pc_attenuation: bool,
    pub pc_edl: bool,
    pub pc_geom_scale: f32,
    pub pc_max_attenuation: f32,
    pub pc_base_resolution: f32,
    pub pc_edl_strength: f32,
    pub pc_edl_radius: f32,
    // Edge Visibility
    pub edge_mode: usize,
    // Classification
    pub show_classification: bool,
    // Terrain Exaggeration
    pub terrain_exaggeration: f32,
    pub terrain_relative_height: f32,
    pub visualize_relative_height: bool,
    // 3D Tiles Inspector
    pub inspector_tileset_open: bool,
    pub inspector_display_open: bool,
    pub inspector_colorize_tiles: bool,
    pub inspector_wireframe: bool,
    pub inspector_max_sse: f32,
    // Clipping
    pub clip_enabled: bool,
    pub clip_union: bool,
    pub clip_distance: f32,
    // HDR
    pub hdr_enabled: bool,
    pub hdr_tonemapper: usize,
    pub hdr_exposure: f32,
}

impl SandcastleUi {
    pub fn set_case(&mut self, case_id: Option<&str>) {
        self.active_case = case_id.filter(|s| !s.is_empty()).map(str::to_string);
        // Reset defaults matching Sandcastle initial states
        self.bloom_enabled = true;
        self.bloom_glow_only = false;
        self.bloom_contrast = 128.0;
        self.bloom_brightness = -0.3;
        self.bloom_delta = 1.0;
        self.bloom_sigma = 2.0;
        self.bloom_step_size = 1.0;

        self.dof_enabled = true;
        self.dof_focal_distance = 87.0;
        self.dof_delta = 1.0;
        self.dof_sigma = 2.0;
        self.dof_step_size = 1.0;

        self.ao_enabled = true;
        self.ao_only = false;
        self.ao_intensity = 3.0;
        self.ao_bias = 0.1;
        self.ao_length_cap = 0.26;
        self.ao_step_count = 32.0;
        self.ao_direction_count = 8.0;

        self.pc_max_sse = 16.0;
        self.pc_attenuation = true;
        self.pc_edl = true;
        self.pc_geom_scale = 1.0;
        self.pc_max_attenuation = 0.0;
        self.pc_base_resolution = 0.0;
        self.pc_edl_strength = 1.0;
        self.pc_edl_radius = 1.0;

        self.edge_mode = 0;
        self.show_classification = true;
        self.terrain_exaggeration = 2.0;
        self.terrain_relative_height = 2400.0;
        self.visualize_relative_height = true;

        self.inspector_tileset_open = false;
        self.inspector_display_open = false;
        self.inspector_colorize_tiles = false;
        self.inspector_wireframe = false;
        self.inspector_max_sse = 16.0;

        self.clip_enabled = true;
        self.clip_union = false;
        self.clip_distance = -20.0;

        self.hdr_enabled = true;
        self.hdr_tonemapper = 0;
        self.hdr_exposure = 1.0;
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self.active_case.as_deref(),
            Some(
                "bloom"
                    | "depth-of-field"
                    | "ambient-occlusion"
                    | "high-dynamic-range"
                    | "3d-tiles-point-cloud-shading"
                    | "3d-tiles-edge-visibility"
                    | "3d-tiles-photogrammetry-classification"
                    | "3d-tiles-point-cloud-classification"
                    | "terrain-exaggeration"
                    | "3d-tiles-inspector"
                    | "many-clipping-planes-dev"
                    | "terrain-clipping-planes"
                    | "3d-tiles-clipping-planes"
                    | "clipping-regions"
                    | "web-map-tile-service-picking"
                    | "clamp-model-to-ground"
                    | "image-based-lighting"
            )
        )
    }
}

pub struct UiActions {
    pub pc_options: Option<PointCloudOptions>,
    pub edge_mode: Option<EdgeDisplayMode>,
    pub colorize_tiles: Option<bool>,
    pub max_sse: Option<f64>,
    pub show_classification: Option<bool>,
    pub terrain_exaggeration: Option<f64>,
    pub post_process_changed: bool,
    pub globe_render_changed: bool,
}

fn toggle_pill(ui: &mut egui::Ui, value: &mut bool) -> egui::Response {
    let desired_size = egui::vec2(28.0, 16.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let radius = rect.height() * 0.5;
        let bg = if *value {
            egui::Color32::from_rgb(0x18, 0x81, 0x66)
        } else {
            egui::Color32::from_rgb(0x52, 0x57, 0x5d)
        };
        ui.painter().rect_filled(rect, radius, bg);
        let knob_x = if *value {
            rect.right() - radius
        } else {
            rect.left() + radius
        };
        ui.painter().circle_filled(
            egui::pos2(knob_x, rect.center().y),
            radius - 2.0,
            egui::Color32::WHITE,
        );
    }
    response
}

fn switch_row(ui: &mut egui::Ui, label: &str, value: &mut bool) -> bool {
    ui.horizontal(|ui| {
        ui.add_sized([78.0, 18.0], egui::Label::new(label).truncate());
        toggle_pill(ui, value).changed()
    })
    .inner
}

fn labeled_slider(
    ui: &mut egui::Ui,
    label: &str,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    show_value: bool,
) -> bool {
    ui.horizontal(|ui| {
        ui.add_sized([78.0, 18.0], egui::Label::new(label).truncate());
        let visuals = ui.visuals_mut();
        visuals.selection.bg_fill = egui::Color32::from_rgb(0x18, 0x81, 0x66);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(0xb0, 0xb0, 0xb0);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0xd0, 0xd0, 0xd0);
        ui.add(egui::Slider::new(val, range).show_value(show_value))
            .changed()
    })
    .inner
}

pub fn draw_sandcastle_ui(
    ctx: &egui::Context,
    state: &mut SandcastleUi,
    post_process: &mut PostProcessConfig,
    globe_render: &mut GlobeRenderConfig,
) -> UiActions {
    let mut actions = UiActions {
        pc_options: None,
        edge_mode: None,
        colorize_tiles: None,
        max_sse: None,
        show_classification: None,
        terrain_exaggeration: None,
        post_process_changed: false,
        globe_render_changed: false,
    };
    let Some(case_id) = state.active_case.clone() else {
        return actions;
    };

    let frame = egui::Frame::window(&ctx.style_of(egui::Theme::Dark))
        .fill(egui::Color32::from_rgba_unmultiplied(38, 38, 38, 224))
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(68, 68, 68)))
        .corner_radius(4.0)
        .inner_margin(egui::Margin::same(8));

    egui::Area::new(egui::Id::new("sandcastle_toolbar"))
        .fixed_pos(egui::pos2(5.0, 5.0))
        .show(ctx, |ui| {
            frame.show(ui, |ui| {
                ui.style_mut().spacing.item_spacing = egui::vec2(6.0, 4.0);
                ui.style_mut().spacing.slider_width = 76.0;
                match case_id.as_str() {
                    "bloom" => {
                        let mut changed = false;
                        changed |= switch_row(ui, "Bloom", &mut state.bloom_enabled);
                        changed |= switch_row(ui, "Glow only", &mut state.bloom_glow_only);
                        changed |= labeled_slider(ui, "Contrast", &mut state.bloom_contrast, -255.0..=255.0, false);
                        changed |= labeled_slider(ui, "Brightness", &mut state.bloom_brightness, -1.0..=1.0, false);
                        changed |= labeled_slider(ui, "Delta", &mut state.bloom_delta, 0.1..=5.0, false);
                        changed |= labeled_slider(ui, "Sigma", &mut state.bloom_sigma, 0.5..=5.0, false);
                        changed |= labeled_slider(ui, "Step Size", &mut state.bloom_step_size, 0.1..=5.0, false);
                        if changed {
                            post_process.bloom = state.bloom_enabled;
                            post_process.bloom_threshold = if state.bloom_glow_only {
                                0.0
                            } else {
                                0.75
                            };
                            let contrast_scale = (state.bloom_contrast / 128.0).clamp(0.25, 2.0);
                            post_process.bloom_intensity =
                                ((1.0 + state.bloom_brightness) * contrast_scale).clamp(0.1, 3.0);
                            actions.post_process_changed = true;
                        }
                    }
                    "high-dynamic-range" => {
                        let mut changed = false;
                        changed |= switch_row(ui, "HDR", &mut state.hdr_enabled);
                        let labels = [
                            "PBR Neutral",
                            "Aces",
                            "Reinhard",
                            "Modified_Reinhard",
                            "Filmic",
                        ];
                        let prev = state.hdr_tonemapper;
                        egui::ComboBox::from_label("Tonemapper")
                            .selected_text(labels[state.hdr_tonemapper.min(labels.len() - 1)])
                            .show_ui(ui, |ui| {
                                for (i, label) in labels.iter().enumerate() {
                                    ui.selectable_value(&mut state.hdr_tonemapper, i, *label);
                                }
                            });
                        if state.hdr_tonemapper != prev {
                            changed = true;
                        }
                        changed |= labeled_slider(
                            ui,
                            "Exposure",
                            &mut state.hdr_exposure,
                            0.0..=10.0,
                            true,
                        );
                        if changed {
                            post_process.brightness = Some((state.hdr_exposure - 1.0) * 0.15);
                            actions.post_process_changed = true;
                        }
                    }
                    "depth-of-field" => {
                        let mut changed = false;
                        changed |= switch_row(ui, "Depth of Field", &mut state.dof_enabled);
                        changed |= labeled_slider(ui, "Focal Distance", &mut state.dof_focal_distance, 0.0..=500.0, false);
                        changed |= labeled_slider(ui, "Delta", &mut state.dof_delta, 0.1..=2.0, false);
                        changed |= labeled_slider(ui, "Sigma", &mut state.dof_sigma, 0.5..=5.0, false);
                        changed |= labeled_slider(ui, "Step Size", &mut state.dof_step_size, 0.0..=10.0, false);
                        if changed {
                            post_process.depth_of_field = state.dof_enabled;
                            post_process.focal_distance = state.dof_focal_distance;
                            post_process.dof_delta = state.dof_delta;
                            actions.post_process_changed = true;
                        }
                    }
                    "ambient-occlusion" => {
                        let mut changed = false;
                        changed |= switch_row(ui, "Ambient Occlusion", &mut state.ao_enabled);
                        changed |= switch_row(ui, "Ambient Occlusion Only", &mut state.ao_only);
                        changed |= labeled_slider(ui, "Intensity", &mut state.ao_intensity, 1.0..=10.0, true);
                        changed |= labeled_slider(ui, "Length Cap", &mut state.ao_length_cap, 0.0..=1.0, true);
                        changed |= labeled_slider(ui, "Step Count", &mut state.ao_step_count, 1.0..=64.0, true);
                        changed |= labeled_slider(ui, "Direction Count", &mut state.ao_direction_count, 1.0..=16.0, true);
                        changed |= labeled_slider(ui, "Bias", &mut state.ao_bias, 0.0..=1.0, true);
                        if changed {
                            post_process.ambient_occlusion = state.ao_enabled;
                            post_process.ao_only = state.ao_only;
                            post_process.ao_intensity = state.ao_intensity;
                            actions.post_process_changed = true;
                        }
                    }
                    "3d-tiles-point-cloud-shading" => {
                        let mut changed = false;
                        changed |= ui
                            .add(egui::Slider::new(&mut state.pc_max_sse, 0.0..=32.0).text("Maximum Screen Space Error"))
                            .changed();
                        ui.label(egui::RichText::new("Attenuation").strong());
                        changed |= ui
                            .add(egui::Slider::new(&mut state.pc_geom_scale, 0.0..=2.0).text("Geometric Error Scale"))
                            .changed();
                        changed |= ui
                            .add(egui::Slider::new(&mut state.pc_max_attenuation, 0.0..=16.0).text("Maximum Attenuation"))
                            .changed();
                        changed |= ui
                            .add(egui::Slider::new(&mut state.pc_base_resolution, 0.0..=10.0).text("Base Resolution"))
                            .changed();
                        ui.label(egui::RichText::new("Eye Dome Lighting").strong());
                        changed |= ui
                            .add(egui::Slider::new(&mut state.pc_edl_strength, 0.0..=10.0).text("Eye Dome Lighting Strength"))
                            .changed();
                        changed |= ui
                            .add(egui::Slider::new(&mut state.pc_edl_radius, 0.0..=10.0).text("Eye Dome Lighting Radius"))
                            .changed();
                        changed |= switch_row(ui, "Enable Attenuation", &mut state.pc_attenuation);
                        changed |= switch_row(ui, "Enable Eye Dome Lighting", &mut state.pc_edl);
                        if changed {
                            actions.max_sse = Some(state.pc_max_sse as f64);
                            actions.pc_options = Some(PointCloudOptions {
                                attenuation: state.pc_attenuation,
                                point_size: 2.0,
                                geometric_error_scale: state.pc_geom_scale as f64,
                                base_resolution: (state.pc_base_resolution > 0.0)
                                    .then_some(state.pc_base_resolution as f64),
                                maximum_attenuation: (state.pc_max_attenuation > 0.0)
                                    .then_some(state.pc_max_attenuation),
                                normal_shading: true,
                                back_face_culling: false,
                            });
                            post_process.edl = state.pc_edl;
                            post_process.edl_strength = state.pc_edl_strength;
                            post_process.edl_radius = state.pc_edl_radius;
                            actions.post_process_changed = true;
                        }
                    }
                    "3d-tiles-edge-visibility" => {
                        let labels = ["Surfaces and Edges", "Edges Only", "Surfaces Only"];
                        let prev = state.edge_mode;
                        egui::ComboBox::from_label("Display Mode")
                            .selected_text(labels[state.edge_mode])
                            .show_ui(ui, |ui| {
                                for (i, label) in labels.iter().enumerate() {
                                    ui.selectable_value(&mut state.edge_mode, i, *label);
                                }
                            });
                        if state.edge_mode != prev {
                            actions.edge_mode = Some(match state.edge_mode {
                                1 => EdgeDisplayMode::EdgesOnly,
                                2 => EdgeDisplayMode::SurfacesOnly,
                                _ => EdgeDisplayMode::SurfacesAndEdges,
                            });
                        }
                    }
                    "3d-tiles-photogrammetry-classification" | "3d-tiles-point-cloud-classification" => {
                        if switch_row(ui, "Show classification", &mut state.show_classification) {
                            actions.show_classification = Some(state.show_classification);
                        }
                    }
                    "terrain-exaggeration" => {
                        let mut changed = false;
                        changed |= ui
                            .add(egui::Slider::new(&mut state.terrain_exaggeration, 1.0..=5.0).text("Exaggeration"))
                            .changed();
                        changed |= ui
                            .add(egui::Slider::new(&mut state.terrain_relative_height, -1000.0..=9000.0).text("Relative Height"))
                            .changed();
                        changed |= switch_row(ui, "Visualize Relative Height", &mut state.visualize_relative_height);
                        if ui.button("Remove Exaggeration").clicked() {
                            state.terrain_exaggeration = 1.0;
                            changed = true;
                        }
                        if changed {
                            actions.terrain_exaggeration = Some(state.terrain_exaggeration as f64);
                            globe_render.vertical_exaggeration = state.terrain_exaggeration;
                            globe_render.vertical_exaggeration_relative_height =
                                state.terrain_relative_height;
                            actions.globe_render_changed = true;
                        }
                    }
                    "3d-tiles-inspector" => {
                        ui.label(egui::RichText::new("3D Tiles Inspector").strong());
                        ui.separator();
                        ui.collapsing("Tileset", |ui| {
                            if ui
                                .add(egui::Slider::new(&mut state.inspector_max_sse, 1.0..=64.0).text("Maximum SSE"))
                                .changed()
                            {
                                actions.max_sse = Some(state.inspector_max_sse as f64);
                            }
                        });
                        ui.collapsing("Display", |ui| {
                            if ui.checkbox(&mut state.inspector_colorize_tiles, "Colorize tiles").changed() {
                                actions.colorize_tiles = Some(state.inspector_colorize_tiles);
                            }
                            ui.checkbox(&mut state.inspector_wireframe, "Wireframe");
                        });
                    }
                    "many-clipping-planes-dev" => {
                        labeled_slider(ui, "Distance", &mut state.clip_distance, -100.0..=100.0, true);
                        switch_row(ui, "union", &mut state.clip_union);
                        switch_row(ui, "enabled", &mut state.clip_enabled);
                    }
                    "terrain-clipping-planes" | "3d-tiles-clipping-planes" | "clipping-regions" => {
                        switch_row(ui, "Clipping Planes Enabled", &mut state.clip_enabled);
                        switch_row(ui, "Edge Styling Enabled", &mut state.inspector_wireframe);
                    }
                    "web-map-tile-service-picking" => {
                        ui.label("KVP");
                        switch_row(ui, "Enable Feature Picking", &mut state.show_classification);
                    }
                    "clamp-model-to-ground" => {
                        ui.label("Clamp to ground");
                        switch_row(ui, "Show 3D tileset", &mut state.show_classification);
                        switch_row(ui, "Show globe", &mut state.pc_attenuation);
                        switch_row(ui, "Track entity", &mut state.pc_edl);
                    }
                    "image-based-lighting" => {
                        if switch_row(
                            ui,
                            "Use procedural environment lighting",
                            &mut state.inspector_colorize_tiles,
                        ) {
                            globe_render.ibl_intensity =
                                if state.inspector_colorize_tiles { 1.0 } else { 0.35 };
                            actions.globe_render_changed = true;
                        }
                    }
                    _ => {}
                }
            });
        });

    actions
}
