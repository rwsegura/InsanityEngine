# Insanity Engine

Insanity Engine is a 2D game engine written in Rust using [SFML](https://www.sfml-dev.org/). The long-term goal is to give small indie teams a powerful engine they can customize for each game. The design pairs editable JSON scenes with reusable components so developers can change a level's layout independently of the Rust code that defines how objects behave.

## Current state

The engine is an early prototype. The included demo loads a scene from JSON, draws static sprites in an 800 × 600 window, and tracks keyboard and mouse input. Game objects have transforms, components, and children.

The sample scene includes a `PythonComponent` entry. Script execution is still a placeholder, so the demo doesn't require Python.

## Run the demo

Install Rust 1.86 or newer with Cargo, CMake, and a C++ compiler. The SFML crate builds the native library during the first build.

On Debian or Ubuntu, install the native build tools and development libraries with:

```sh
sudo apt install build-essential cmake libgl1-mesa-dev libx11-dev libxcursor-dev libxrandr-dev libfreetype6-dev libopenal-dev libvorbis-dev
```

From the repository root, run the demo in a graphical desktop session:

```sh
cargo run --locked
```

The engine resolves scene and texture paths from the working directory. If an asset fails to load, check that you're running from the directory containing `Cargo.toml` and `resources/`.

## Change the scene

Open [resources/testscene.json](resources/testscene.json) and find the first object, `Test Object`. In its `transform`, change `position` to:

```json
"position": { "x": 200, "y": 80 }
```

Save the file and restart the demo. The sprite should move 200 pixels right and 80 pixels down from the top-left corner. To change which part of [Test.png](resources/Test.png) it displays, edit the object's `StaticGraphicsComponent`. The fields `rectX` and `rectY` select the top-left pixel in the texture, while `rectW` and `rectH` set the width and height.

## Explore the code

| Location | Responsibility |
| --- | --- |
| [src/main.rs](src/main.rs) | Selects the startup scene and starts the engine |
| [src/engine](src/engine) | Creates the window, switches scenes, and runs the main loop |
| [src/entities](src/entities) | Loads scenes and defines game objects and component lifecycle hooks |
| [src/graphics](src/graphics) | Groups drawables by texture and renders sprites |
| [src/input](src/input) | Tracks keyboard and mouse state across frames |
| [src/utils](src/utils) | Defines shared vector, rectangle, and transform types |
