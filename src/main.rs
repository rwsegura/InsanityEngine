mod engine;
mod entities;
mod graphics;
mod input;
mod utils;

fn main() {
    let mut insanity_engine = engine::build_insanity_engine();
    let game_scene = entities::build_game_scene("./resources/testscene.json", &insanity_engine);

    insanity_engine.set_active_scene(game_scene);
    insanity_engine.run_engine();
}
