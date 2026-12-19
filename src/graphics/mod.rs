mod controller;
mod static_graphics;

use crate::utils::{Rect, Transform};
pub use controller::GraphicsController;

pub trait Drawable {
    fn texture_key(&self) -> String;
    fn texture_frame(&self) -> Rect;
    fn transform(&self) -> Transform;
}

#[derive(Default)]
pub struct DrawableGraphicsManager {
    objects: Vec<Box<dyn Drawable>>,
}

impl DrawableGraphicsManager {
    #[cfg(test)]
    pub(crate) fn drawables(&self) -> &[Box<dyn Drawable>] {
        &self.objects
    }

    pub fn add_new_static_object(&mut self, drawable: Box<dyn Drawable>) {
        self.objects.push(drawable);
    }
}

pub fn build_drawable_graphics_manager() -> DrawableGraphicsManager {
    DrawableGraphicsManager::default()
}
