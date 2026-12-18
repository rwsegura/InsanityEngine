use crate::entities::component::BaseComponent;

pub struct ScriptComponent {}

impl ScriptComponent {
    pub fn new() -> ScriptComponent {
        ScriptComponent {}
    }
}

impl BaseComponent for ScriptComponent {}
