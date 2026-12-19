mod engine;
mod entities;
mod graphics;
mod input;
mod utils;

use std::{path::Path, process::ExitCode};
use utils::config::Config;

fn main() -> ExitCode {
    match load_engine(Path::new("./resources/config.json")) {
        Ok(mut engine) => {
            engine.run_engine();
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Startup failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn load_engine(path: &Path) -> Result<engine::InsanityEngine, String> {
    let config = Config::load(path)?;
    let mut engine = engine::build_insanity_engine(config.window, config.input);
    let scene = entities::build_game_scene(&config.initial_scene, &engine)?;
    engine.set_active_scene(scene);
    Ok(engine)
}
