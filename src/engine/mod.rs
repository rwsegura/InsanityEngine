use sfml::graphics::RenderWindow;
use sfml::window::{ContextSettings, Style};

use crate::entities::scene::GameScene;
use crate::graphics::{build_drawable_graphics_manager, DrawableGraphicsManager};
use crate::input::{build_input_manager, InputController};

pub struct InsanityAPI {
    drawable_graphics_manager: DrawableGraphicsManager,
    input_manager: InputController,
}

impl InsanityAPI {
    pub fn graphics_manager(&mut self) -> &mut DrawableGraphicsManager {
        &mut self.drawable_graphics_manager
    }
}

pub struct InsanityEngine {
    insanity_api: InsanityAPI,
    current_scene: Option<GameScene>,
}

impl InsanityEngine {
    pub fn new(
        drawable_graphics_manager: DrawableGraphicsManager,
        input_manager: InputController,
    ) -> InsanityEngine {
        InsanityEngine {
            insanity_api: InsanityAPI {
                drawable_graphics_manager,
                input_manager,
            },
            current_scene: None,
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
        return;
    }

    pub fn run_engine(&mut self) {
        while self
            .insanity_api
            .drawable_graphics_manager
            .is_window_active()
        {
            self.update_controllers();
            self.current_scene
                .as_ref()
                .unwrap()
                .on_update_scene(&mut self.insanity_api);
        }
    }

    fn update_controllers(&mut self) {
        self.insanity_api
            .drawable_graphics_manager
            .render_drawable_objects();
        self.insanity_api.input_manager.update_input_state();
    }
}

pub fn build_insanity_engine() -> InsanityEngine {
    let ctx_sett = ContextSettings {
        depth_bits: 24,
        srgb_capable: false,
        ..Default::default()
    };

    let mut window = RenderWindow::new(
        (800, 600),
        "Insanity Engine Rust",
        Style::default(),
        &ctx_sett,
    )
    .expect("REASON");
    window.set_vertical_sync_enabled(true);

    let drawable_graphics_manager = build_drawable_graphics_manager(window);

    let input_manager = build_input_manager();

    InsanityEngine::new(drawable_graphics_manager, input_manager)
}
