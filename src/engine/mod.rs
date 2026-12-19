mod timing;
use crate::entities::scene::GameScene;
use crate::graphics::GraphicsController;
use crate::graphics::{DrawableGraphicsManager, build_drawable_graphics_manager};
use crate::input::{InputConfig, InputController, build_input_manager};
use crate::utils::config::WindowConfig;
use ascending_graphics::winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::WindowId,
};
use std::time::Instant;
use timing::{FIXED_DELTA_SECONDS, FrameClock};

pub struct InsanityAPI {
    drawable_graphics_manager: DrawableGraphicsManager,
    input_manager: InputController,
}

impl InsanityAPI {
    pub fn input_manager(&mut self) -> &mut InputController {
        &mut self.input_manager
    }

    pub fn graphics_manager(&mut self) -> &mut DrawableGraphicsManager {
        &mut self.drawable_graphics_manager
    }
}

pub struct InsanityEngine {
    insanity_api: InsanityAPI,
    current_scene: Option<GameScene>,
    window: WindowConfig,
    graphics: Option<GraphicsController>,
    clock: FrameClock,
}

impl InsanityEngine {
    pub fn new(
        window: WindowConfig,
        drawable_graphics_manager: DrawableGraphicsManager,
        input_manager: InputController,
    ) -> InsanityEngine {
        InsanityEngine {
            insanity_api: InsanityAPI {
                drawable_graphics_manager,
                input_manager,
            },
            current_scene: None,
            window,
            graphics: None,
            clock: FrameClock::default(),
        }
    }

    pub fn set_active_scene(&mut self, current_scene: GameScene) {
        if self.current_scene.is_some() {
            self.current_scene
                .as_mut()
                .unwrap()
                .on_end_scene(&mut self.insanity_api);
        }
        self.current_scene = Some(current_scene);
        self.current_scene
            .as_mut()
            .unwrap()
            .on_begin_scene(&mut self.insanity_api);
        self.clock = FrameClock::default();
    }

    pub fn run_engine(&mut self) {
        EventLoop::new()
            .expect("create event loop")
            .run_app(self)
            .expect("run event loop");
    }
}

fn update_frame(
    clock: &mut FrameClock,
    now: Instant,
    api: &mut InsanityAPI,
    scene: Option<&GameScene>,
) {
    let (delta_seconds, steps) = clock.tick(now);
    api.input_manager().update_input_state();
    if let Some(scene) = scene {
        for _ in 0..steps {
            scene.fixed_update(api, FIXED_DELTA_SECONDS);
        }
        scene.on_update_scene(api, delta_seconds);
    }
}

impl ApplicationHandler for InsanityEngine {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.graphics.is_none() {
            self.graphics = Some(GraphicsController::new(events, &self.window));
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.graphics = None;
        self.clock = FrameClock::default();
    }

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(graphics) = &mut self.graphics else {
            return;
        };
        if id != graphics.window().id() {
            return;
        }
        if matches!(event, WindowEvent::CloseRequested | WindowEvent::Destroyed) {
            events.exit();
            return;
        }
        self.insanity_api.input_manager.handle_event(&event);
        if matches!(event, WindowEvent::Resized(size) if size.width == 0 || size.height == 0) {
            self.clock = FrameClock::default();
        }
        if graphics.begin_frame(&event) {
            update_frame(
                &mut self.clock,
                Instant::now(),
                &mut self.insanity_api,
                self.current_scene.as_ref(),
            );
            graphics.render(&self.insanity_api.drawable_graphics_manager);
        }
    }
}

pub fn build_insanity_engine(window: WindowConfig, input: InputConfig) -> InsanityEngine {
    InsanityEngine::new(
        window,
        build_drawable_graphics_manager(),
        build_input_manager(input),
    )
}

#[cfg(test)]
mod tests;
