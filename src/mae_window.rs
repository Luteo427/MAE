use crate::studio::Studio;
use egui::ViewportId;
use mae::Result;
use std::{
    num::NonZeroU32,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};
struct View {
    window: Arc<Window>,
    ctx: egui::Context,
    input: egui_winit::State,
    painter: egui_wgpu::winit::Painter,
}
impl View {
    fn new(el: &ActiveEventLoop) -> Result<Self> {
        let window = Arc::new(
            el.create_window(
                Window::default_attributes()
                    .with_title("MAE Studio")
                    .with_inner_size(winit::dpi::LogicalSize::new(1220, 780))
                    .with_min_inner_size(winit::dpi::LogicalSize::new(760, 500)),
            )?,
        );
        let ctx = egui::Context::default();
        let mut painter = pollster::block_on(egui_wgpu::winit::Painter::new(
            ctx.clone(),
            Default::default(),
            1,
            None,
            false,
            true,
        ));
        pollster::block_on(painter.set_window(ViewportId::ROOT, Some(window.clone())))?;
        let input = egui_winit::State::new(
            ctx.clone(),
            ViewportId::ROOT,
            &*window,
            Some(window.scale_factor() as f32),
            window.theme(),
            painter.max_texture_side(),
        );
        Ok(Self {
            window,
            ctx,
            input,
            painter,
        })
    }
}
struct App {
    studio: Studio,
    view: Option<View>,
    error: Option<String>,
    dirty: bool,
    next: Instant,
}
impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.view.is_none() {
            match View::new(el) {
                Ok(v) => {
                    v.window.request_redraw();
                    self.view = Some(v)
                }
                Err(e) => {
                    self.error = Some(e.to_string());
                    el.exit()
                }
            }
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Some(v) = &self.view {
            let now = Instant::now();
            if now >= self.next {
                if self.dirty || self.studio.playing() {
                    v.window.request_redraw()
                }
                self.next = now + Duration::from_millis(32)
            }
            el.set_control_flow(ControlFlow::WaitUntil(self.next))
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(v) = &mut self.view else { return };
        let response = v.input.on_window_event(&v.window, &event);
        if response.repaint {
            self.dirty = true
        }
        match event {
            WindowEvent::CloseRequested => {
                if self.studio.can_discard() {
                    el.exit()
                }
            }
            WindowEvent::Resized(sz) => {
                if let (Some(w), Some(h)) = (NonZeroU32::new(sz.width), NonZeroU32::new(sz.height))
                {
                    v.painter.on_window_resized(ViewportId::ROOT, w, h);
                    v.window.request_redraw()
                }
            }
            WindowEvent::RedrawRequested => {
                let input = v.input.take_egui_input(&v.window);
                let output = v.ctx.run(input, |ctx| self.studio.ui(ctx));
                v.input
                    .handle_platform_output(&v.window, output.platform_output);
                let p = v.ctx.tessellate(output.shapes, output.pixels_per_point);
                v.painter.paint_and_update_textures(
                    ViewportId::ROOT,
                    output.pixels_per_point,
                    [0.07, 0.08, 0.09, 1.],
                    &p,
                    &output.textures_delta,
                    vec![],
                );
                self.dirty = output
                    .viewport_output
                    .values()
                    .any(|o| o.repaint_delay.is_zero());
                if std::env::var_os("MAE_SMOKE_FRAME").is_some() {
                    el.exit()
                }
            }
            _ => {}
        }
    }
}
pub fn open(studio: Studio) -> Result<()> {
    let mut a = App {
        studio,
        view: None,
        error: None,
        dirty: true,
        next: Instant::now(),
    };
    EventLoop::new()?.run_app(&mut a)?;
    if let Some(e) = a.error {
        Err(e.into())
    } else {
        Ok(())
    }
}
