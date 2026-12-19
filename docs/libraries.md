# Rust libraries for Insanity Engine

This guide maps the [target architecture](architecture.md#target-architecture) to Rust crates. Keep the current renderer and use JSON for the first playable room while evaluating [binary scene formats](architecture.md#project-files-and-ownership). Add stable object IDs, Lua scripting and audio as each feature needs them. The editor and online play can ship independently.

Only the dependencies in the [current stack](#current-stack) are in use today. The other crates are candidates. Their integration checks describe what to verify before adopting them.

## Current stack

Versions below come from [Cargo.lock](../Cargo.lock). [Cargo.toml](../Cargo.toml) lists the engine's direct dependencies.

| Crate | Resolved version | Role |
| --- | --- | --- |
| [`ascending_graphics`](https://docs.rs/ascending_graphics/latest/ascending_graphics/) | 0.48.0 | Window, GPU setup, texture atlas and sprite batches in the [graphics controller](../src/graphics/controller.rs). |
| `ascending_input` | 0.6.2 | Keyboard and mouse events behind the engine's [named actions](../src/input/mod.rs). |
| `pollster` | 0.4.0 | Waits for GPU initialization at startup. Keep blocking waits out of frame callbacks. |
| `serde` and `serde_json` | 1.0.230 and 1.0.157 | Read and write scene data. Share the [scene definitions](../src/entities/mod.rs) with the editor so both understand the same files. |

The graphics crate already exposes `wgpu` 31.0.1, `winit` 0.30.13, `glam` 0.34.3, `image` 0.25.10 and `naga` 31.0.1 through its default features. Use those exports inside the graphics module. Matching versions matter when two libraries exchange a GPU device, texture or window.

## Scenes, gameplay and tools

| Need | Recommendation | How it fits |
| --- | --- | --- |
| Persistent IDs | [`uuid`](https://docs.rs/uuid/latest/uuid/) with `v4` and `serde` | Give each authored object and asset an ID. Preserve it on rename and save. Generate fresh IDs when duplicating objects and remap references inside the copied subtree. |
| Live object handles | [`slotmap`](https://docs.rs/slotmap/latest/slotmap/) | Keep a registry of live objects. Resolve saved UUIDs to runtime keys on load. Pair keys with a scene generation so a delayed Lua event cannot address an object in a replacement scene. |
| Lua scripting | [`mlua`](https://docs.rs/mlua/latest/mlua/) | Start with [`lua54` and `vendored`](https://docs.rs/crate/mlua/latest/features) to build Lua 5.4 with the game. Keep the interpreter on the game thread. Give each script instance a table of private state and expose checked handles and commands. |
| Collision and physics | [`rapier2d`](https://docs.rs/rapier2d/latest/rapier2d/) | Introduce it when the room needs collision queries or moving bodies. Step the world in `fixed_update`, define a pixels-per-meter conversion and map collider events back to object handles. |
| Diagnostics | [`tracing`](https://docs.rs/tracing/latest/tracing/) and [`tracing-subscriber`](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/) | Record scene loads, script errors and state transitions with scene and object IDs. Use the same events for terminal output and an editor console. |

### State machines

Use Serde for the single optional `state_machine` field on each scene and game object. Share the transition definition and give each owner its own runtime instance. Keep [callback ordering and subscription scope](architecture.md#state-machines-for-scenes-and-game-objects) in the engine so Rust and Lua components see the same events.

Store listeners by machine owner and phase (`on_exit`, `on_transition`, `on_enter`) in registration order. Each registration points to a live component handle and a callback. Track subscriptions by component as well, so unloading one object removes its listeners from the scene machine. Serialize only the definition. Rebuild subscriptions during `on_load`.

Consider [`statig`](https://docs.rs/statig/latest/statig/) for hierarchical machines defined in Rust, such as a network connection lifecycle. Its method-based state definitions suit behavior compiled into the engine. A designer changing the door's transitions should only need to save the scene.

## Rendering and audio

| Feature | First choice | Integration check |
| --- | --- | --- |
| Sprite animation | Drive `ascending_graphics::Image::set_uv` from a fixed-step clip player. Reserve `AnimImage` for simple, evenly timed loops. | Refresh the existing batch when a frame changes. Skip across multiple frames and confirm the latch marker fires once. |
| Materials and shaders | Use WGSL with the existing `wgpu` device. Parse shader source with [`naga`](https://docs.rs/naga/latest/naga/front/wgsl/) and check the pipeline against the actual device. | Give two doors the same material with different glow values. A broken shader edit should leave the last working pipeline visible. |
| Audio | [`kira`](https://docs.rs/kira/latest/kira/) provides static and streaming sounds, mixer tracks, fades and spatial audio. Cache short effects, stream music and keep playback handles with their owners. | Pause the room while menu sounds continue. Unload the room and verify the music survives, the latch stops and play remains possible without an audio device. |

## Level editor

Start with a separate desktop application using [`egui`](https://docs.rs/egui/latest/egui/) for the hierarchy, inspector, transition table and canvas. Use [`eframe`](https://docs.rs/crate/eframe/latest) to host its window. Extract the scene types and validation rules into a shared Rust library. For **Play**, launch the game with a temporary snapshot of the unsaved document and the original project's asset root. Stopping the game leaves the editable level intact.

**Renderer compatibility.** [`egui-wgpu` 0.38.1](https://docs.rs/crate/egui-wgpu/latest) depends on `wgpu` 30, while the engine locks `wgpu` 31. The two versions have distinct Rust types. Separate processes let each renderer own its device. Before embedding a live viewport, find compatible releases of [`egui-winit`](https://docs.rs/egui-winit/latest/egui_winit/) and `egui-wgpu`, then verify that both can use the engine's window and GPU device.

For live asset edits, use [`notify`](https://docs.rs/notify/latest/notify/) to watch the project directory. Group repeated save events, validate the replacement and swap it in at a frame boundary. Keep a manual reload action for filesystems that miss notifications.

## Optional networking

Use one [`tokio`](https://docs.rs/tokio/latest/tokio/) runtime for background I/O. Keep the window loop on the main thread. Exchange typed commands and events through bounded channels as described in the [networking design](architecture.md#networking). Let a game enable HTTP independently of multiplayer.

| Traffic | Libraries | Integration check |
| --- | --- | --- |
| HTTP and HTTPS | Reuse one asynchronous [`reqwest::Client`](https://docs.rs/reqwest/latest/reqwest/) with JSON support for leaderboards and web APIs. Set deadlines, cap response sizes and cancel scene-owned work on unload. | Delay a leaderboard response until the player leaves the level. The next scene should receive no callback. |
| Reliable TCP messages | Wrap Tokio's `TcpStream` with [`tokio-rustls`](https://docs.rs/tokio-rustls/latest/tokio_rustls/). Use [`tokio-util`'s length-delimited codec](https://docs.rs/tokio-util/latest/tokio_util/codec/length_delimited/index.html) with an explicit maximum frame size. | Split one message across reads, combine two in one read and reject an oversized frame. |
| Movement over UDP | Prefer [`quinn`](https://docs.rs/quinn/latest/quinn/) when we control both peers. Use [QUIC datagrams](https://docs.rs/quinn/latest/quinn/struct.Connection.html#method.send_datagram) for replaceable snapshots. Track simulation ticks per player and drop stale snapshots. | Deliver snapshots out of order and lose several in a row. Verify the next fresh snapshot restores movement without reversing time. |

**Choose the wire protocol with the server.** QUIC runs over UDP and requires a QUIC peer. For an existing raw UDP protocol, use [Tokio's `UdpSocket`](https://docs.rs/tokio/latest/tokio/net/struct.UdpSocket.html) with the server's protocol library. A socket alone leaves authentication and congestion control to the application. If both peers support QUIC, evaluate reliable QUIC streams alongside datagrams before maintaining a second TCP connection.

## Adoption order

1. **Load the room twice.** Add IDs and diagnostics. Resolve references after each load and reject stale handles. Fix sprite removal and batch refresh with the current renderer.
2. **Make the door playable.** Add Lua, the transition table and animation markers. Add collision and audio when the door needs to block the player and play its latch sound.
3. **Build the editor.** Round-trip a level through the shared scene library. Play an unsaved change and verify the saved file stays untouched.
4. **Add online features as needed.** Exercise HTTP independently, then test multiplayer against a local server under packet loss and reconnects.

Before adopting a crate, check its license, native build requirements and target support. Run `cargo tree --locked -d` to inspect duplicate versions and `cargo test --locked` for regressions. Test the feature on each supported platform before promising portability.
