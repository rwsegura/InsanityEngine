use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Vec2f {
    pub x: f32,
    pub y: f32,
}

impl Vec2f {
    pub fn new(x: f32, y: f32) -> Vec2f {
        Vec2f { x, y }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Transform {
    pub position: Vec2f,
    pub rotation: Vec2f,
    pub scale: Vec2f,
}

impl Transform {
    pub fn new(position: Vec2f, rotation: Vec2f, scale: Vec2f) -> Transform {
        Transform {
            position,
            rotation,
            scale,
        }
    }
}

#[derive(Clone)]
pub struct Rect {
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
}

impl Rect {
    pub fn new(x: i64, y: i64, width: i64, height: i64) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }
}
