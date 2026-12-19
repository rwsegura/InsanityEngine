use crate::input::InputConfig;
use serde::Deserialize;
use std::{
    fs,
    num::NonZeroU32,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
pub struct Config {
    pub initial_scene: PathBuf,
    #[serde(flatten)]
    pub window: WindowConfig,
    #[serde(flatten)]
    pub input: InputConfig,
}

#[derive(Deserialize)]
pub struct WindowConfig {
    pub title: String,
    pub resolution: Resolution,
}

#[derive(Deserialize)]
pub struct Resolution {
    pub width: NonZeroU32,
    pub height: NonZeroU32,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, String> {
        let json = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(path, &json)
    }

    fn parse(path: &Path, json: &str) -> Result<Self, String> {
        let mut config: Self =
            serde_json::from_str(json).map_err(|e| format!("{}: {e}", path.display()))?;
        if config.initial_scene.as_os_str().is_empty() {
            return Err(format!("{}: initial_scene cannot be empty", path.display()));
        }
        config.initial_scene = path.with_file_name(config.initial_scene);
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_scene_relative_to_config_and_applies_window_settings() {
        let config = Config::parse(
            Path::new("project/resources/config.json"),
            r#"{
                "title": "Another Game",
                "initial_scene": "levels/intro.json",
                "resolution": {"width": 960, "height": 540}
            }"#,
        )
        .unwrap();
        assert_eq!(
            config.initial_scene,
            Path::new("project/resources/levels/intro.json")
        );
        assert_eq!(config.window.title, "Another Game");
        assert_eq!(config.window.resolution.width.get(), 960);
        assert_eq!(config.window.resolution.height.get(), 540);
    }

    #[test]
    fn rejects_invalid_settings_before_opening_a_window() {
        let valid = serde_json::json!({
            "title": "Test",
            "initial_scene": "scene.json",
            "resolution": {"width": 320, "height": 240}
        });
        for (field, value) in [
            ("initial_scene", serde_json::json!("")),
            ("resolution", serde_json::json!({"width": 0, "height": 240})),
            ("keyboard", serde_json::json!({"Jump": "MissingKey"})),
            ("mouse", serde_json::json!({"Fire": "MissingButton"})),
        ] {
            let mut config = valid.clone();
            config[field] = value;
            assert!(
                Config::parse(Path::new("config.json"), &config.to_string()).is_err(),
                "{field}"
            );
        }
    }
}
