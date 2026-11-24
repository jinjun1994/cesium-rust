use egui_wgpu::ScreenDescriptor;

pub struct EguiOverlay {
    pub ctx: egui::Context,
    pub renderer: egui_wgpu::Renderer,
    pub events: Vec<egui::Event>,
    pub pixels_per_point: f32,
}

impl EguiOverlay {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let ctx = egui::Context::default();
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = egui::Color32::from_rgba_unmultiplied(38, 38, 38, 224);
        visuals.panel_fill = egui::Color32::from_rgba_unmultiplied(38, 38, 38, 224);
        visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(48, 51, 54);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(48, 51, 54);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(68, 72, 76);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(24, 129, 102);
        visuals.selection.bg_fill = egui::Color32::from_rgb(24, 129, 102);
        ctx.set_visuals(visuals);
        let renderer = egui_wgpu::Renderer::new(
            device,
            format,
            egui_wgpu::RendererOptions::default(),
        );
        Self {
            ctx,
            renderer,
            events: Vec::new(),
            pixels_per_point: 1.0,
        }
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) {
        self.events.push(egui::Event::PointerMoved(egui::pos2(
            x / self.pixels_per_point,
            y / self.pixels_per_point,
        )));
    }

    pub fn pointer_button(
        &mut self,
        x: f32,
        y: f32,
        button: egui::PointerButton,
        pressed: bool,
    ) {
        self.events.push(egui::Event::PointerButton {
            pos: egui::pos2(x / self.pixels_per_point, y / self.pixels_per_point),
            button,
            pressed,
            modifiers: egui::Modifiers::default(),
        });
    }

    pub fn scroll(&mut self, dx: f32, dy: f32) {
        self.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(dx, dy),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::default(),
        });
    }

    pub fn wants_pointer_input(&self) -> bool {
        self.ctx.egui_wants_pointer_input() || self.ctx.is_pointer_over_egui()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_into(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        width: u32,
        height: u32,
        ui_fn: &mut dyn FnMut(&egui::Context),
    ) -> Vec<wgpu::CommandBuffer> {
        let ppp = self.pixels_per_point.max(0.5);
        let screen_rect = egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width as f32 / ppp, height as f32 / ppp),
        );
        let raw_input = egui::RawInput {
            screen_rect: Some(screen_rect),
            events: std::mem::take(&mut self.events),
            ..Default::default()
        };
        let full_output = self.ctx.run_ui(raw_input, |ui| ui_fn(ui.ctx()));
        let primitives = self.ctx.tessellate(full_output.shapes, full_output.pixels_per_point);
        for (id, deltas) in &full_output.textures_delta.set {
            for delta in deltas {
                self.renderer.update_texture(device, queue, *id, delta);
            }
        }
        let screen_descriptor = ScreenDescriptor {
            size_in_pixels: [width.max(1), height.max(1)],
            pixels_per_point: full_output.pixels_per_point,
        };
        let cmds = self.renderer.update_buffers(
            device,
            queue,
            encoder,
            &primitives,
            &screen_descriptor,
        );
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui overlay pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
            self.renderer.render(&mut pass.forget_lifetime(), &primitives, &screen_descriptor);
        }
        for id in &full_output.textures_delta.free {
            self.renderer.free_texture(id);
        }
        cmds
    }
}
