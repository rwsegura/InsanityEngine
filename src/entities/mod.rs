mod component;
mod object;
pub mod scene;
mod script_component;
mod static_graphic_component;

#[cfg(test)]
pub(crate) use {component::BaseComponent, object::GameObject};

use crate::engine::InsanityEngine;
use crate::entities::script_component::ScriptComponent;
use crate::entities::static_graphic_component::StaticGraphicsComponent;
use crate::utils::{Rect, Transform};
use serde::{Deserialize, Serialize};
use std::{fs::File, path::Path};

#[derive(Serialize, Deserialize)]
struct GameObjectData {
    name: String,
    transform: Transform,
    children: Vec<GameObjectData>,
    components: Vec<serde_json::Value>,
}

#[derive(Serialize, Deserialize)]
struct GameSceneData {
    name: String,
    game_objects: Vec<GameObjectData>,
}

pub fn build_game_scene(path: &Path, api: &InsanityEngine) -> Result<scene::GameScene, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let scene_data: GameSceneData =
        serde_json::from_reader(file).map_err(|e| format!("{}: {e}", path.display()))?;

    let mut scene = scene::GameScene::new(scene_data.name);
    for game_object in &scene_data.game_objects {
        let new_object = build_game_object(game_object, api);
        scene.add_game_object(new_object);
    }

    Ok(scene)
}

fn build_game_object(
    game_object_data: &GameObjectData,
    api: &InsanityEngine,
) -> object::GameObject {
    let mut new_object = object::GameObject::new(
        game_object_data.name.clone(),
        game_object_data.transform.clone(),
    );

    for game_component in &game_object_data.components {
        let component = build_game_component(game_component, api);
        new_object.add_game_component(component);
    }

    for game_object in &game_object_data.children {
        let child_object = build_game_object(game_object, api);
        new_object.add_game_object(child_object);
    }

    return new_object;
}

fn build_game_component(
    game_component_data: &serde_json::Value,
    api: &InsanityEngine,
) -> Box<dyn component::BaseComponent> {
    let component_type = &game_component_data["type"];

    match component_type.as_str().unwrap() {
        "StaticGraphicsComponent" => build_static_graphics_component(game_component_data, api),
        "PythonComponent" => build_python_component(game_component_data, api),
        _ => Box::new(component::NullComponent::new()),
    }
}

fn build_static_graphics_component(
    game_component_data: &serde_json::Value,
    api: &InsanityEngine,
) -> Box<StaticGraphicsComponent> {
    let texture_key = game_component_data["texture"].as_str().unwrap();
    let rect_x = game_component_data["rectX"].as_i64().unwrap();
    let rect_y = game_component_data["rectY"].as_i64().unwrap();
    let rect_w = game_component_data["rectW"].as_i64().unwrap();
    let rect_h = game_component_data["rectH"].as_i64().unwrap();

    let rect = Rect::new(rect_x, rect_y, rect_w, rect_h);

    let component = Box::new(StaticGraphicsComponent::new(
        String::from(texture_key),
        rect,
    ));
    return component;
}

fn build_python_component(
    game_component_data: &serde_json::Value,
    api: &InsanityEngine,
) -> Box<ScriptComponent> {
    Box::new(ScriptComponent::new())
}

fn debug_scene_data(scene_data: &GameSceneData) {
    println!("Scene Name: {}", scene_data.name);

    for object in &scene_data.game_objects {
        println!("Object Name: {}", object.name);

        for component in &object.components {
            println!("Component Type: {}", component["type"]);
        }
    }
}
