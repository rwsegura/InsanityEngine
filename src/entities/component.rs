use crate::engine::InsanityAPI;
use crate::entities::object::GameObject;

pub trait BaseComponent {
    fn on_create(&self, _api: &mut InsanityAPI, _parent_object: &GameObject) {}
    fn on_load(&self, _api: &mut InsanityAPI, _parent_object: &GameObject) {}
    fn on_unload(&self, _api: &mut InsanityAPI, _parent_object: &GameObject) {}

    /// Runs once per simulation step, before the frame updates.
    fn fixed_update(
        &self,
        _api: &mut InsanityAPI,
        _parent_object: &GameObject,
        _delta_seconds: f32,
    ) {
    }
    /// Runs once per rendered frame with elapsed time in seconds.
    fn on_update(&self, _api: &mut InsanityAPI, _parent_object: &GameObject, _delta_seconds: f32) {}
    /// Runs after all objects have updated, with the same frame delta.
    fn on_late_update(
        &self,
        _api: &mut InsanityAPI,
        _parent_object: &GameObject,
        _delta_seconds: f32,
    ) {
    }
}

pub struct NullComponent {}

impl NullComponent {
    pub fn new() -> NullComponent {
        NullComponent {}
    }
}

impl BaseComponent for NullComponent {}
