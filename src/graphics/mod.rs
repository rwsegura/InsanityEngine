mod controller;
mod static_graphics;

use crate::utils::{Rect, Transform};
use controller::GraphicsController;
use controller::GraphicsData;
use sfml::cpp::FBox;
use sfml::graphics::RenderWindow;
use std::collections::HashMap;

pub trait Drawable {
    fn texture_key(&self) -> String;
    fn texture_frame(&self) -> Rect;
    fn transform(&self) -> Transform;
}

pub struct DrawableGraphicsManager {
    graphics_controller: GraphicsController,
    cache_static_graphics_data: Vec<Box<dyn GraphicsData>>,
    static_drawable_map: HashMap<String, Vec<Box<dyn Drawable>>>,
}

impl DrawableGraphicsManager {
    pub fn new(graphics_controller: GraphicsController) -> DrawableGraphicsManager {
        DrawableGraphicsManager {
            graphics_controller,
            cache_static_graphics_data: vec![],
            static_drawable_map: Default::default(),
        }
    }

    pub fn is_window_active(&self) -> bool {
        self.graphics_controller.is_active()
    }

    fn generate_static_data(&mut self) {
        for value in &self.static_drawable_map {
            let graphics_data =
                static_graphics::build_static_graphics_data(value.0.clone(), value.1);

            self.cache_static_graphics_data.push(graphics_data);
        }
    }

    pub fn render_drawable_objects(&mut self) {
        self.graphics_controller.refresh_graphics_scene();

        if self.cache_static_graphics_data.is_empty() {
            self.generate_static_data();
        }

        self.graphics_controller
            .render_graphics(&self.cache_static_graphics_data);
    }

    pub fn add_new_static_object(&mut self, drawable: Box<dyn Drawable>) {
        let texture_key = drawable.texture_key();
        if !self.static_drawable_map.contains_key(&texture_key) {
            self.static_drawable_map.insert(texture_key.clone(), vec![]);
        }

        self.static_drawable_map
            .get_mut(&texture_key)
            .as_mut()
            .unwrap()
            .push(drawable);

        // TODO: Optimize this later
        self.cache_static_graphics_data.clear();
    }
}

pub fn build_drawable_graphics_manager(
    render_window: FBox<RenderWindow>,
) -> DrawableGraphicsManager {
    let graphics_controller = GraphicsController::new(render_window);
    DrawableGraphicsManager::new(graphics_controller)
}
