use crate::utils::Vec2f;
use sfml::window;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
enum InputStatus {
    NONE = 0,
    PRESSED = 1,
}

type KeyMap = HashMap<String, window::Key>;
type MouseMap = HashMap<String, window::mouse::Button>;
type InputStatusMap = HashMap<String, InputStatus>;

#[derive(Clone)]
struct InputState {
    input_status_map: InputStatusMap,
    mouse_position: Vec2f,
}

impl InputState {
    pub fn new() -> InputState {
        InputState {
            input_status_map: InputStatusMap::new(),
            mouse_position: Vec2f::new(0.0, 0.0),
        }
    }

    pub fn update_with_map(&mut self, name_code_map: &KeyMap, name_mouse_map: &MouseMap) {
        for (input_name, key_code) in name_code_map {
            if key_code.is_pressed() {
                self.input_status_map
                    .insert(input_name.clone(), InputStatus::PRESSED);
            } else {
                self.input_status_map
                    .insert(input_name.clone(), InputStatus::NONE);
            }
        }

        for (input_name, mouse_code) in name_mouse_map {
            if mouse_code.is_pressed() {
                self.input_status_map
                    .insert(input_name.clone(), InputStatus::PRESSED);
            } else {
                self.input_status_map
                    .insert(input_name.clone(), InputStatus::NONE);
            }
        }

        let mouse_position = window::mouse::desktop_position();
        self.mouse_position = Vec2f::new(mouse_position.x as f32, mouse_position.y as f32);
    }

    pub fn get_input_status_for_key(&self, input_name: String) -> InputStatus {
        let status = self.input_status_map.get(&*input_name).unwrap();
        return *status;
    }

    pub fn get_mouse_position(&self) -> Vec2f {
        self.mouse_position.clone()
    }
}

pub struct InputController {
    key_code_map: KeyMap,
    mouse_code_map: MouseMap,
    current_state: InputState,
    previous_state: InputState,
}

impl InputController {
    pub fn new(key_code_map: KeyMap, mouse_code_map: MouseMap) -> InputController {
        InputController {
            key_code_map,
            mouse_code_map,
            current_state: InputState::new(),
            previous_state: InputState::new(),
        }
    }

    // Input Control Methods
    pub fn is_key_held(&self, key_name: String) -> bool {
        return self
            .current_state
            .get_input_status_for_key(key_name.clone())
            == InputStatus::PRESSED
            && self
                .previous_state
                .get_input_status_for_key(key_name.clone())
                == InputStatus::PRESSED;
    }

    pub fn is_key_pressed(&self, key_name: String) -> bool {
        return self
            .current_state
            .get_input_status_for_key(key_name.clone())
            == InputStatus::PRESSED
            && self
                .previous_state
                .get_input_status_for_key(key_name.clone())
                == InputStatus::NONE;
    }

    pub fn is_key_release(&self, key_name: String) -> bool {
        return self
            .current_state
            .get_input_status_for_key(key_name.clone())
            == InputStatus::NONE
            && self
                .previous_state
                .get_input_status_for_key(key_name.clone())
                == InputStatus::PRESSED;
    }

    // Mouse Position Methods
    pub fn get_current_mouse_position(&self) -> Vec2f {
        return self.current_state.get_mouse_position();
    }

    // Lifecycle Methods
    pub fn update_input_state(&mut self) {
        self.previous_state = self.current_state.clone();
        self.current_state = InputState::new();
        self.current_state
            .update_with_map(&self.key_code_map, &self.mouse_code_map)
    }
}

pub fn build_input_manager() -> InputController {
    InputController::new(KeyMap::new(), MouseMap::new())
}
