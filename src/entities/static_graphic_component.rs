use crate::engine::InsanityAPI;
use crate::entities::component;
use crate::entities::object::GameObject;
use crate::graphics::Drawable;
use crate::utils::{Rect, Transform};

pub struct StaticGraphicsComponent {
    texture_key: String,
    texture_rect: Rect,
}

impl StaticGraphicsComponent {
    pub fn new(key: String, rect: Rect) -> StaticGraphicsComponent {
        StaticGraphicsComponent {
            texture_key: key,
            texture_rect: rect,
        }
    }
}

impl component::BaseComponent for StaticGraphicsComponent {
    // Lifecycle Functions
    fn on_create(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}
    fn on_load(&self, api: &mut InsanityAPI, parent_object: &GameObject) {
        let data = StaticGraphicsData::new(
            self.texture_key.clone(),
            self.texture_rect.clone(),
            parent_object.get_transform(),
        );
        api.graphics_manager().add_new_static_object(Box::new(data));
    }
    fn on_unload(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}

    // Update Functions
    fn on_update(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}
    fn on_late_update(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}
}

struct StaticGraphicsData {
    texture_key: String,
    texture_rect: Rect,
    transform: Transform,
}

impl StaticGraphicsData {
    pub fn new(
        texture_key: String,
        texture_rect: Rect,
        transform: Transform,
    ) -> StaticGraphicsData {
        StaticGraphicsData {
            texture_key,
            texture_rect,
            transform,
        }
    }
}

impl Drawable for StaticGraphicsData {
    fn texture_key(&self) -> String {
        self.texture_key.clone()
    }

    fn texture_frame(&self) -> Rect {
        self.texture_rect.clone()
    }

    fn transform(&self) -> Transform {
        self.transform.clone()
    }
}
