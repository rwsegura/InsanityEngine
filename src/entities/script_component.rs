use crate::engine::{InsanityAPI, InsanityEngine};
use crate::entities::component;
use crate::entities::component::BaseComponent;
use crate::entities::object::GameObject;

pub struct ScriptComponent {}

impl ScriptComponent {
    pub fn new() -> ScriptComponent {
        ScriptComponent {}
    }
}

impl BaseComponent for ScriptComponent {
    // Lifecycle Functions
    fn on_create(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}
    fn on_load(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}
    fn on_unload(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}

    // Update Functions
    fn on_update(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}
    fn on_late_update(&self, api: &mut InsanityAPI, parent_object: &GameObject) {}
}
