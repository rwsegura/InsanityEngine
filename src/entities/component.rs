use crate::engine::InsanityAPI;
use crate::entities::object::GameObject;

pub trait BaseComponent {
    // Lifecycle Functions
    fn on_create(&self, api: &mut InsanityAPI, parent_object: &GameObject);
    fn on_load(&self, api: &mut InsanityAPI, parent_object: &GameObject);
    fn on_unload(&self, api: &mut InsanityAPI, parent_object: &GameObject);

    // Update Functions
    fn on_update(&self, api: &mut InsanityAPI, parent_object: &GameObject);
    fn on_late_update(&self, api: &mut InsanityAPI, parent_object: &GameObject);
}

pub struct NullComponent {}

impl NullComponent {
    pub fn new() -> NullComponent {
        NullComponent {}
    }
}

impl BaseComponent for NullComponent {
    // Lifecycle Functions
    fn on_create(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}
    fn on_load(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}
    fn on_unload(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}

    // Update Functions
    fn on_update(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}
    fn on_late_update(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}
}
