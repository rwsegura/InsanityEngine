# Insanity Engine — Project evaluation

Reviewed December 16, 2026 at commit `69ab11f`.

**Recommendation: modernize the engine incrementally.** The existing Rust prototype has a useful separation of responsibilities, a component-based design, and data-driven scenes. Restore a reproducible build, fix texture and scene lifetimes, and give components a way to update gameplay state before adding more features.

## 1. Dependency health

All four direct dependencies were behind the latest published releases at review time. The locked versions come from [Cargo.lock](Cargo.lock). The version requirements in [Cargo.toml](Cargo.toml) allow some newer releases.

| Package | Locked | Latest at review | Recommendation |
| --- | --- | --- | --- |
| [sfml](https://docs.rs/crate/sfml/0.25.1) | 0.20.0 | 0.25.1 | Upgrade and migrate affected APIs |
| [serde](https://docs.rs/crate/serde/1.0.230) | 1.0.152 | 1.0.230 | Refresh the lockfile |
| [serde_json](https://docs.rs/crate/serde_json/1.0.157) | 1.0.91 | 1.0.157 | Refresh the lockfile |
| [rlua](https://docs.rs/crate/rlua/0.20.1) | 0.19.4 | 0.20.1 | Remove the unused dependency |

### Toolchain and SFML

The review environment used Rust 1.67.0 and native SFML 3.1.0. A fresh build of the locked Rust bindings failed against the installed SFML headers. The existing build directory also produced unresolved SFML symbols during linking.

Upgrade to stable Rust first. The sfml 0.25.1 bindings require Rust 1.86 or newer, CMake, and a C++ toolchain. Document the native prerequisites, add a `rust-toolchain.toml`, and declare the minimum tested Rust version in the manifest. The project uses edition 2021. Consider edition 2024 as a separate migration once the build works. [SFML prerequisites](https://docs.rs/crate/sfml/0.25.1)

### Scripting

The [scene loader](src/entities/mod.rs) accepts `PythonComponent` entries, but the [script callbacks](src/entities/script_component.rs) are empty. The declared Lua dependency is unused. The maintainers deprecated `rlua` in favor of `mlua`. Remove `rlua` now and consider `mlua` when implementing Lua scripting. [Deprecation notice](https://docs.rs/crate/rlua/0.20.1)

## 2. Automated checks

| Check | Observed result |
| --- | --- |
| `cargo build --locked --offline` | Failed to link the executable due to unresolved SFML symbols |
| Same build with a fresh target directory | Failed compiling the SFML bindings because the installed headers lack `sf::Int64` |
| `cargo test --locked --offline` | Passed with zero tests using existing build artifacts |
| `cargo clippy --locked --offline --all-targets` | Reported 83 warnings per target, including duplicates |
| `cargo fmt --check` | Reported formatting differences |
| `cargo audit` | Unavailable in the review environment |
| Git working tree | Clean before the assessment |

The build failure prevented a runtime check of the demo. Dependency vulnerability status remains unverified. The performance and gameplay findings below come from source inspection.

## 3. Architecture

```mermaid
flowchart TD
    Main[main.rs] --> Engine[InsanityEngine]
    Engine --> API[InsanityAPI]
    Engine --> Scene[GameScene]
    API --> Graphics[Graphics Manager]
    API --> Input[Input Controller]
    Graphics --> SFML[SFML]
    Input --> SFML
    Scene --> Object[GameObject]
    Object --> Child[Child GameObjects]
    Object --> Component[BaseComponent]
    Component --> Static[StaticGraphicsComponent]
    Component --> Script[ScriptComponent]
    JSON[Scene JSON] --> Scene
```

### Strengths worth preserving

- Graphics, input, entities, and engine management have distinct modules.
- Scenes own objects, and objects own their components and children. This makes ownership easy to follow.
- The `BaseComponent`, `Drawable`, and `GraphicsData` traits provide extension points.
- JSON scene definitions let authors change content independently of Rust source code.
- Load, unload, update, and late-update hooks provide a foundation for gameplay.
- The committed lockfile records the exact Rust dependency versions used by the application.

## 4. Priority findings

### Critical — Textures reload every frame

The [static renderer](src/graphics/static_graphics.rs#L51) calls `Texture::from_file` and creates an empty texture during every render for each texture group. At 60 FPS, ten distinct textures could trigger 600 file loads per second. The graphics cache retains drawing information while the texture itself is discarded after rendering.

Load each texture once in an asset manager, retain it for its useful lifetime, and let drawables reference it by identifier. Report failed asset loads with the file path. Verify that rendering additional frames causes no extra texture loads.

### Critical — Unloading a scene leaves its drawables registered

The [static graphics component](src/entities/static_graphic_component.rs#L33) registers a drawable on load and has an empty unload callback. The [graphics manager](src/graphics/mod.rs) retains those entries when scenes change. Repeated transitions can accumulate obsolete sprites, memory use, and draw calls.

Make render data scene-owned or return registration handles that components can release on unload. Test repeated transitions between two scenes and verify that only the active scene's drawables remain.

### High — Scene parsing can panic or silently ignore mistakes

The [scene loader](src/entities/mod.rs#L40) unwraps JSON parsing and individual component fields. Missing fields and incorrect types can terminate the engine. Unknown component types silently become `NullComponent` instances.

Deserialize component definitions into a tagged enum and return a `Result` containing the scene path and relevant object or component details. For example, this representation accepts the existing rectangle field names and legacy script tag.

```rust
#[derive(Deserialize)]
#[serde(tag = "type")]
enum ComponentData {
    #[serde(rename_all = "camelCase")]
    StaticGraphicsComponent {
        texture: String,
        rect_x: i32,
        rect_y: i32,
        rect_w: i32,
        rect_h: i32,
    },
    #[serde(alias = "PythonComponent")]
    ScriptComponent { file: String },
}
```

The alias preserves the JSON format. Script execution still needs an implementation and an explicit language choice.

### High — Frame ordering and timing

The [engine loop](src/engine/mod.rs#L41) renders and presents the frame before polling input and updating the scene. Gameplay changes therefore miss the current frame. The update callbacks also lack elapsed time, making per-frame movement sensitive to frame rate.

Recommended frame order:

1. Process window events and exit if the window closed.
2. Poll input and calculate elapsed time.
3. Update the scene, then run late updates.
4. Render and present the frame.

Consider a fixed timestep when adding physics or simulation.

### High — Components have limited access to mutable state

The [component callbacks](src/entities/component.rs) receive `&self` and an immutable parent object. This complicates movement, timers, health, and animation. The [engine API](src/engine/mod.rs) also exposes graphics access while input remains private.

Use mutable component callbacks and a context providing scoped access to the transform, input, timing, and required services. Borrow the object's fields separately so a component can update its state and the transform without borrowing the entire parent during component iteration.

### Medium — Input state handling

The [input controller](src/input/mod.rs) clones the full state and allocates a fresh map each frame. Queries clone strings and unwrap missing actions. An action pressed on the first frame can trigger a panic when the previous state is empty. The controller currently starts with empty bindings.

Load configured bindings, initialize both state buffers, define behavior for unknown actions, accept borrowed `&str` names, and reuse the buffers. Test first-frame presses, holds, releases, and unknown actions.

### Medium — Rendering correctness

The [renderer](src/graphics/static_graphics.rs) collects rotation but never applies it. The [transform](src/utils/mod.rs) stores rotation as a two-dimensional vector, while a 2D sprite needs a single angle. Transforms are copied during registration, and grouping sprites by texture in a hash map leaves their order across texture groups unspecified.

Define a rotation unit and a migration for existing scenes. Provide a way to refresh changed transforms and establish explicit layer ordering for overlapping sprites.

## 5. Rust best practices

The module boundaries, trait usage, ownership model, and committed lockfile are sound foundations. Error handling, borrowing, resource management, formatting, and automated testing need attention.

| Current pattern | Recommended practice |
| --- | --- |
| `&Vec<T>` parameters | Accept slices with `&[T]` |
| Owned strings for read-only lookups | Borrow `&str` |
| `contains_key()` followed by insertion and lookup | Use `HashMap::entry()` |
| `unwrap()` on external data | Propagate errors with `Result` and `?` |
| `InputStatus::PRESSED` and `NONE` | Use `Pressed` and `None` |
| `get_transform()` | Prefer `transform()` |
| Explicit returns at function end | Use tail expressions |
| Cloning small numeric value types | Derive `Copy` where appropriate |

Remove unused imports, unnecessary mutable bindings, and redundant clones. Review unused lifecycle methods individually. For example, the object hierarchy defines an `on_create` traversal, but scene startup currently invokes only `on_load`.

## 6. Feature status

| Feature | Status |
| --- | --- |
| Window creation | Implemented, build blocked by SFML compatibility |
| Static sprites | Implemented with texture lifetime and rendering issues |
| JSON scene loading and object hierarchy | Implemented |
| Lifecycle and input tracking | Partial |
| Configuration | File exists, startup uses hardcoded settings |
| Scripting | Placeholder |
| Scene cleanup, asset management, and delta time | Missing |
| Tests, CI, and setup documentation | Missing |

The [configuration file](resources/config.json) defines a title, resolution, initial scene, and input bindings. Its initial scene name uses different capitalization from [testscene.json](resources/testscene.json). Resolve that mismatch when wiring configuration into [startup](src/main.rs) so the demo loads on case-sensitive filesystems.

## 7. Technology direction

Keep SFML during modernization. It fits the current goal of developing a custom 2D engine and keeps the migration focused. The existing object-component model is sufficient at this scale. Revisit a full entity component system if actual gameplay or performance requirements justify the change.

| Technology | Best fit |
| --- | --- |
| SFML | Continuing the existing custom engine |
| Macroquad | Lightweight 2D development with a simpler graphics API |
| wgpu | Building a custom GPU rendering backend |
| Bevy | Developing around an established Rust ECS and engine ecosystem |

## 8. Modernization roadmap

### Phase 1 — Restore a reproducible build

- [ ] Upgrade Rust and document native build prerequisites.
- [ ] Upgrade SFML and migrate affected APIs.
- [ ] Refresh Serde and serde_json and remove unused rlua.
- [ ] Resolve compiler and Clippy warnings and apply rustfmt.
- [ ] Verify a clean build and launch the three-sprite demo.

### Phase 2 — Stabilize the engine

- [ ] Cache textures and release scene drawables on unload.
- [ ] Correct frame ordering and add delta time.
- [ ] Load configuration and initialize input bindings.
- [ ] Introduce typed scene parsing and actionable errors.
- [ ] Fix input transitions and rendering order.

### Phase 3 — Improve maintainability

- [ ] Redesign component mutation and access to engine services.
- [ ] Add regression tests for scene parsing, input transitions, and lifecycle behavior.
- [ ] Add CI for formatting, Clippy, tests, and a clean executable build.
- [ ] Document setup and the scene format in a README.
- [ ] Establish dependency auditing.

### Phase 4 — Resume feature development

- [ ] Implement Lua scripting through mlua if Lua remains the preferred language.
- [ ] Add dynamic sprites, animation components, and camera management.
- [ ] Add collision detection and audio management.

## 9. Qualitative assessment

| Category | Score out of 10 |
| --- | ---: |
| Architecture | 7 |
| Code organization | 7 |
| Rust idioms | 5 |
| Performance | 3 |
| Error handling | 3 |
| Dependency health | 2 |
| Testing and tooling | 2 |
| Extensibility | 6 |
| **Overall** | **4.5** |

These scores reflect engineering judgment from source inspection and local build checks. The performance score reflects the per-frame texture loading identified in code. Runtime benchmarks remain pending until the executable builds.
