use crate::engine::InsanityAPI;
use crate::entities::object;

pub struct GameScene {
    name: String,
    game_objects: Vec<object::GameObject>,
}

impl GameScene {
    pub fn new(name: String) -> GameScene {
        GameScene {
            name,
            game_objects: vec![],
        }
    }

    pub fn add_game_object(&mut self, game_object: object::GameObject) {
        self.game_objects.push(game_object);
    }

    pub fn on_begin_scene(&self, api: &mut InsanityAPI) {
        for game_object in &self.game_objects {
            game_object.on_load(api);
        }
    }

    pub fn on_end_scene(&self, api: &mut InsanityAPI) {
        for game_object in &self.game_objects {
            game_object.on_unload(api);
        }
    }

    pub fn fixed_update(&self, api: &mut InsanityAPI, delta_seconds: f32) {
        for game_object in &self.game_objects {
            game_object.fixed_update(api, delta_seconds);
        }
    }

    pub fn on_update_scene(&self, api: &mut InsanityAPI, delta_seconds: f32) {
        for game_object in &self.game_objects {
            game_object.on_update(api, delta_seconds);
        }

        for game_object in &self.game_objects {
            game_object.on_late_update(api, delta_seconds);
        }
    }
}
