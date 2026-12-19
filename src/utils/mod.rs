pub mod config;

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
    /// Sprite rotation in degrees, with 360 equivalent to 0.
    #[serde(deserialize_with = "deserialize_rotation")]
    pub rotation: f32,
    pub scale: Vec2f,
}

fn deserialize_rotation<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<f32, D::Error> {
    let degrees = f32::deserialize(deserializer)?;
    if !degrees.is_finite() {
        return Err(serde::de::Error::custom("rotation must be finite"));
    }
    Ok(degrees.rem_euclid(360.0))
}

impl Transform {
    pub fn new(position: Vec2f, rotation: f32, scale: Vec2f) -> Transform {
        Transform {
            position,
            rotation: rotation.rem_euclid(360.0),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_rotations_that_overflow_a_finite_f32() {
        let json = r#"{"position":{"x":0,"y":0},"rotation":1e40,"scale":{"x":1,"y":1}}"#;
        let error = serde_json::from_str::<Transform>(json)
            .err()
            .expect("rotation overflow");
        assert!(error.to_string().contains("rotation must be finite"));
    }

    #[test]
    fn rotation_wraps_and_round_trips_as_a_number() {
        let transform = Transform::new(Vec2f::new(0., 0.), -15.5, Vec2f::new(1., 1.));
        let mut json = serde_json::to_value(transform).unwrap();
        assert_eq!(json["rotation"], 344.5);

        for (angle, expected) in [(0.0, 0.0), (45.5, 45.5), (360.0, 0.0), (450.0, 90.0)] {
            json["rotation"] = angle.into();
            let loaded: Transform = serde_json::from_value(json.clone()).unwrap();
            assert_eq!(loaded.rotation, expected);
        }
    }
}
