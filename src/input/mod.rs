use crate::utils::Vec2f;
use ascending_graphics::winit::event::WindowEvent;
use ascending_input::{Bindings, Button, InputHandler, Key, MouseButton, Named};
use serde::Deserialize;
use std::{collections::HashMap, time::Duration};

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct InputConfig {
    keyboard: HashMap<String, KeyboardKey>,
    mouse: HashMap<String, MouseButton>,
}

#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "a single character or a named key such as Space or ArrowUp"
)]
enum KeyboardKey {
    Character(char),
    Named(Named),
}

#[derive(Default)]
struct Binding {
    buttons: Vec<Button>,
    previous: bool,
    current: bool,
}

pub struct InputController {
    handler: InputHandler<String, String>,
    bindings: HashMap<String, Binding>,
}

impl InputController {
    pub fn bind(&mut self, name: impl Into<String>, button: impl Into<Button>) {
        self.bindings.insert(
            name.into(),
            Binding {
                buttons: vec![button.into()],
                ..Binding::default()
            },
        );
    }

    pub fn handle_event(&mut self, event: &WindowEvent) {
        self.handler.window_updates(event);
        // Only the sampled state is exposed to components.
        while self.handler.pop_event().is_some() {}
    }

    pub fn update_input_state(&mut self) {
        for binding in self.bindings.values_mut() {
            binding.previous = binding.current;
            binding.current = binding
                .buttons
                .iter()
                .any(|button| self.handler.is_button_down(*button, None));
        }
    }

    pub fn is_key_held(&self, name: &str) -> bool {
        self.bindings
            .get(name)
            .is_some_and(|b| b.current && b.previous)
    }

    pub fn is_key_pressed(&self, name: &str) -> bool {
        self.bindings
            .get(name)
            .is_some_and(|b| b.current && !b.previous)
    }

    pub fn is_key_release(&self, name: &str) -> bool {
        self.bindings
            .get(name)
            .is_some_and(|b| !b.current && b.previous)
    }

    pub fn get_current_mouse_position(&self) -> Vec2f {
        let (x, y) = self.handler.physical_mouse_position().unwrap_or_default();
        Vec2f::new(x as f32, y as f32)
    }
}

pub fn build_input_manager(config: InputConfig) -> InputController {
    let mut input = InputController {
        handler: InputHandler::new(Bindings::new(), Duration::from_millis(250)),
        bindings: HashMap::new(),
    };
    for (label, key) in config.keyboard {
        let key = match key {
            KeyboardKey::Character(c) => Key::Character(c),
            KeyboardKey::Named(name) => Key::Named(name),
        };
        input.bind(label, key);
    }
    for (label, button) in config.mouse {
        input
            .bindings
            .entry(label)
            .or_default()
            .buttons
            .push(button.into());
    }
    input
}

#[cfg(test)]
mod tests {
    use super::*;
    use ascending_graphics::winit::event::{DeviceId, ElementState, MouseButton};

    #[test]
    fn configured_labels_track_characters_named_keys_and_mouse_buttons() {
        use ascending_input::Location;
        let config: crate::utils::config::Config = serde_json::from_str(
            r#"{
            "title": "Test",
            "initial_scene": "scene.json",
            "resolution": {"width": 320, "height": 240},
            "keyboard": {"Forward": "W", "Jump": "Space"},
            "mouse": {"Jump": "Left", "Aim": "Right"}
        }"#,
        )
        .unwrap();
        let mut input = build_input_manager(config.input);
        input
            .handler
            .keys
            .insert(Key::Character('w'), Location::Standard);
        input
            .handler
            .keys
            .insert(Key::Named(Named::Space), Location::Standard);
        input.update_input_state();
        assert!(input.is_key_pressed("Forward"));
        assert!(input.is_key_pressed("Jump"));
        assert!(!input.is_key_pressed("Aim"));

        input.handler.keys.clear();
        for button in [MouseButton::Left, MouseButton::Right] {
            input.handle_event(&WindowEvent::MouseInput {
                device_id: DeviceId::dummy(),
                state: ElementState::Pressed,
                button,
            });
        }
        input.update_input_state();
        assert!(input.is_key_release("Forward"));
        assert!(input.is_key_held("Jump"));
        assert!(input.is_key_pressed("Aim"));
        input.handle_event(&WindowEvent::Focused(false));
        input.update_input_state();
        assert!(input.is_key_release("Jump"));
    }

    #[test]
    fn rebinding_replaces_both_configured_buttons_and_resets_previous_state() {
        use ascending_input::Location;
        let config =
            serde_json::from_str(r#"{"keyboard":{"Use":"E"},"mouse":{"Use":"Left"}}"#).unwrap();
        let mut input = build_input_manager(config);
        input
            .handler
            .keys
            .insert(Key::Character('e'), Location::Standard);
        input.handle_event(&WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            state: ElementState::Pressed,
            button: MouseButton::Left,
        });
        input.update_input_state();
        assert!(input.is_key_pressed("Use"));
        assert!(!input.is_key_pressed("use"));

        input.bind("Use", Key::Named(Named::Enter));
        input.update_input_state();
        assert!(!input.is_key_held("Use"));
        assert!(!input.is_key_pressed("Use"));
        assert!(!input.is_key_release("Use"));

        input
            .handler
            .keys
            .insert(Key::Named(Named::Enter), Location::Standard);
        input.update_input_state();
        assert!(input.is_key_pressed("Use"));
    }

    #[test]
    fn keyboard_state_and_window_coordinates() {
        use ascending_input::{Key, Location, PhysicalPosition};
        let mut input = build_input_manager(InputConfig::default());
        input.bind("left", Key::Character('a'));
        input
            .handler
            .keys
            .insert(Key::Character('a'), Location::Standard);
        input.handle_event(&WindowEvent::CursorMoved {
            device_id: DeviceId::dummy(),
            position: PhysicalPosition::new(12.5, 30.0),
        });
        input.update_input_state();
        assert!(input.is_key_pressed("left"));
        let cursor = input.get_current_mouse_position();
        assert_eq!((cursor.x, cursor.y), (12.5, 30.0));
        input.handler.keys.clear();
        input.update_input_state();
        assert!(input.is_key_release("left"));
    }

    #[test]
    fn mouse_transitions_and_focus_loss() {
        let mut input = build_input_manager(InputConfig::default());
        input.bind("fire", MouseButton::Left);
        input.handle_event(&WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            state: ElementState::Pressed,
            button: MouseButton::Left,
        });
        input.update_input_state();
        assert!(input.is_key_pressed("fire"));
        assert!(!input.is_key_held("fire"));
        input.update_input_state();
        assert!(input.is_key_held("fire"));
        input.handle_event(&WindowEvent::Focused(false));
        input.update_input_state();
        assert!(input.is_key_release("fire"));
        input.update_input_state();
        assert!(!input.is_key_release("fire"));
        assert!(!input.is_key_pressed("missing"));
    }
}
