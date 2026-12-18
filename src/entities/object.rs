use crate::engine::InsanityAPI;
use crate::entities::component;
use crate::utils::Transform;

pub struct GameObject {
    name: String,
    transform: Transform,
    children: Vec<GameObject>,
    components: Vec<Box<dyn component::BaseComponent>>,
}

impl GameObject {
    pub fn new(name: String, transform: Transform) -> GameObject {
        GameObject {
            name,
            transform,
            children: vec![],
            components: vec![],
        }
    }

    pub fn get_transform(&self) -> Transform {
        self.transform.clone()
    }

    pub fn add_game_object(&mut self, game_object: GameObject) {
        self.children.push(game_object);
    }

    pub fn add_game_component(&mut self, game_component: Box<dyn component::BaseComponent>) {
        self.components.push(game_component);
    }

    // Lifecycle Functions
    pub fn on_create(&self, api: &mut InsanityAPI) {
        for component in &self.components {
            component.on_create(api, self);
        }

        for child in &self.children {
            child.on_create(api);
        }
    }

    pub fn on_load(&self, api: &mut InsanityAPI) {
        for component in &self.components {
            component.on_load(api, self);
        }

        for child in &self.children {
            child.on_load(api);
        }
    }

    pub fn on_unload(&self, api: &mut InsanityAPI) {
        for component in &self.components {
            component.on_unload(api, self);
        }

        for child in &self.children {
            child.on_unload(api);
        }
    }

    // Update Functions
    pub fn fixed_update(&self, api: &mut InsanityAPI, delta_seconds: f32) {
        for component in &self.components {
            component.fixed_update(api, self, delta_seconds);
        }

        for child in &self.children {
            child.fixed_update(api, delta_seconds);
        }
    }

    pub fn on_update(&self, api: &mut InsanityAPI, delta_seconds: f32) {
        for component in &self.components {
            component.on_update(api, self, delta_seconds);
        }

        for child in &self.children {
            child.on_update(api, delta_seconds);
        }
    }

    pub fn on_late_update(&self, api: &mut InsanityAPI, delta_seconds: f32) {
        for component in &self.components {
            component.on_late_update(api, self, delta_seconds);
        }

        for child in &self.children {
            child.on_late_update(api, delta_seconds);
        }
    }
}
