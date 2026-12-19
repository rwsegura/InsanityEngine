# Insanity Engine Architecture

This is a living design document. **Current structure** describes the Rust engine as implemented, independent of SDK and library choices. **Project goals** describe what the engine should become, not what it supports today.

## Current structure

Insanity Engine is a single Rust executable that loads one active scene and runs a desktop window loop. The demo scene contains three static sprites sourced from one image.

| Area | Responsibility today | Source |
| --- | --- | --- |
| Startup and runtime | Creates the window, graphics manager, and input controller; loads a hard-coded demo scene; owns the active scene and drives the frame loop. | [Entry point](../src/main.rs), [engine](../src/engine/mod.rs) |
| Scene loading | Reads a JSON scene into an in-memory tree. A scene owns root game objects; each object owns its transform, children, and components. A built-in factory maps component names from the scene file to Rust implementations. | [Loader](../src/entities/mod.rs), [scene](../src/entities/scene.rs), [game object](../src/entities/object.rs), [demo scene](../resources/testscene.json) |
| Component lifecycle | Objects forward load, unload, update, and late-update callbacks to their components and children. On a scene change, the engine unloads the old scene before loading the new one. A creation callback exists but is not called by startup or scene loading. | [Component contract](../src/entities/component.rs), [object](../src/entities/object.rs), [scene](../src/entities/scene.rs) |
| Rendering | A static graphics component registers a copy of its object's transform, texture path, and source rectangle when loaded. The graphics manager groups registrations by texture path and caches the grouped draw data, not the textures. The window controller clears, draws, handles close events, and presents. | [Static graphics component](../src/entities/static_graphic_component.rs), [graphics manager](../src/graphics/mod.rs), [window controller](../src/graphics/controller.rs), [sprite rendering](../src/graphics/static_graphics.rs) |
| Input | Maps named actions to keyboard keys or mouse buttons. Polls current state and compares it with the previous frame for pressed, held, and released queries. The default runtime starts with empty bindings and does not expose input through the component-facing engine API. | [Input](../src/input/mod.rs), [engine API](../src/engine/mod.rs) |
| Shared data and config | The engine defines its own 2D vector, transform, and rectangle types. The example config lists window and input settings, but startup does not read it. | [Shared types](../src/utils/mod.rs), [example config](../resources/config.json) |

### Startup and frame flow

1. Create the runtime and load the demo scene from disk.
2. Activate the scene. Load callbacks walk the object tree and register static drawables.
3. Each iteration, clear and draw the frame, process window events, and present.
4. Poll input, then run an update pass across the scene followed by a late-update pass. There is no explicit timestep passed to components.

### What is not in place yet

- **Asset and scene lifetime:** Textures are loaded from disk during rendering, and the static graphics component does not unregister its drawable on unload.
- **Dynamic rendering:** Sprites use the position, rotation, and scale captured at load time. Scene files store rotation as a single number in degrees, such as `"rotation": 45.5`. Angles wrap at 360°. Replace old rotation vectors with the desired angle or use `0.0` to preserve the previous unrotated appearance. Parent/child ownership organizes the scene tree but does not compose transforms for drawing.
- **Gameplay extensions:** Native components are defined by a Rust trait and selected by the built-in scene loader. There is no external component registration API. The script component is a placeholder and does not load or execute script files.
- **Platform boundary:** Windowing, rendering, and device input are separated by responsibility in the source tree, but there is no swappable platform backend today. Desktop and mobile portability are goals, not verified support.

## Project goals

1. **Build a capable general-purpose 2D engine.** Make it useful for developing different kinds of 2D games, not just the needs of the current demo.
2. **Keep it flexible and portable.** Design for Linux, Windows, macOS, and mobile. Treat platform support as something to validate, not something to assume.
3. **Support scripts and native extensions.** Use a scripting language for high-level gameplay while allowing developers to extend the engine with Rust components.
4. **Learn and apply good engine design.** Use the project to understand why engine patterns work and what tradeoffs they introduce.
5. **Start with high-level libraries and keep the option to go lower.** Use existing libraries for leverage, but keep the engine flexible enough to replace a subsystem or build it at a lower level when the project needs more control.

## Open design questions

- What small games would exercise different parts of the engine and show that it is becoming general-purpose?
- What should scripts be able to do, and what should stay in native Rust components?
- Which second platform should be used to validate the portability boundary first?

This document does not select a rendering SDK, scripting language, or platform rollout order.
