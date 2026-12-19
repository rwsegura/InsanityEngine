# Insanity Engine

Insanity Engine is a 2D game engine written in Rust using [ascending_graphics](https://crates.io/crates/ascending_graphics) and [ascending_input](https://crates.io/crates/ascending_input) with WGPU and Winit. The long-term goal is to give small indie teams a powerful engine they can customize for each game. The design pairs editable JSON scenes with reusable components so developers can change a level's layout independently of the Rust code that defines how objects behave.

## Current state

The engine is an early prototype. The included demo loads a scene from JSON, draws static sprites in a 400 × 400 window, and tracks keyboard and mouse input. Game objects have transforms, components, and children.

The sample scene includes a `PythonComponent` entry. Script execution is still a placeholder, so the demo doesn't require Python.

## Run the demo

Install Rust with rustup and use a graphical desktop with a WGPU-compatible driver. The repository selects nightly Rust because two transitive dependencies of `ascending_graphics`, `bytey_derive` and `mmap_bytey_derive`, require the unstable `proc_macro_diagnostic` feature.

From the repository root, run the demo in a graphical desktop session:

```sh
cargo run --locked
```

## Configure startup

Edit [resources/config.json](resources/config.json) and restart the engine. For example, this configuration opens a widescreen window and lets either Space or the left mouse button trigger `Jump`.

```json
{
  "title": "My Game",
  "initial_scene": "testscene.json",
  "resolution": { "width": 960, "height": 540 },
  "keyboard": { "Forward": "W", "Jump": "Space", "Pause": "Escape" },
  "mouse": { "Jump": "Left", "Aim": "Right" }
}
```

- `initial_scene` resolves relative to the directory containing the config file. Use `levels/intro.json` for `resources/levels/intro.json`. Texture paths still resolve from the working directory.
- `width` and `height` are positive integers in physical pixels. They also set the camera's initial dimensions.
- `keyboard` and `mouse` are optional maps from case-sensitive action labels to buttons. Use single characters such as `W` or `1`, or named keys such as `Space`, `ArrowUp`, `Enter` and `Escape`. Mouse buttons include `Left`, `Right`, `Middle`, `Back` and `Forward`.

## Change the scene

Open [resources/testscene.json](resources/testscene.json) and find the first object, `Test Object`. In its `transform`, change `position` to:

```json
"position": { "x": 200, "y": 80 }
```

Save the file and restart the demo. The sprite should move 200 pixels right and 80 pixels down from the top-left corner. To change which part of [Test.png](resources/Test.png) it displays, edit the object's `StaticGraphicsComponent`. The fields `rectX` and `rectY` select the top-left pixel in the texture, while `rectW` and `rectH` set the width and height.

## Update components

Each frame, the engine samples input and calls these optional `BaseComponent` methods on objects and their children in order.

1. `fixed_update` runs zero or more times with a constant step of 1/60 second. Use this for simulation and physics.
2. `on_update` runs once with the elapsed frame time in seconds.
3. `on_late_update` runs after all objects have updated and receives the same frame time.

Each hook receives `&self`, `&mut InsanityAPI`, `&GameObject`, and `delta_seconds: f32`. The first frame starts with zero elapsed time. Fractional steps carry into the next frame. After a stall, fixed updates catch up at most 250 ms per frame and discard excess time. Frame updates still receive the full elapsed time. Change `FIXED_HZ` in [timing.rs](src/engine/timing.rs) to adjust the simulation rate.

## Bind input

The engine binds configured actions before component `on_load` hooks run. In `on_update`, query `api.input_manager().is_key_pressed("Forward")` for the first frame, `is_key_held("Forward")` for subsequent frames and `is_key_release("Forward")` when the last bound button is released. The same methods work for mouse actions. Mouse coordinates are physical pixels relative to the window’s top-left corner.

Components can still add or replace a binding with `api.input_manager().bind("Forward", ascending_input::Key::Character('w'))`.

## Explore the code

| Location | Responsibility |
| --- | --- |
| [src/main.rs](src/main.rs) | Loads the project configuration and starts the engine |
| [src/utils/config.rs](src/utils/config.rs) | Reads window settings, initial scene path and input maps |
| [src/engine](src/engine) | Creates the window, switches scenes, and runs the main loop |
| [src/entities](src/entities) | Loads scenes and defines game objects and component lifecycle hooks |
| [src/graphics](src/graphics) | Caches textures in an atlas and batches static sprites |
| [src/input](src/input) | Tracks keyboard and mouse state across frames |
| [src/utils](src/utils) | Defines shared vector, rectangle, and transform types |
