# Insanity Engine architecture

Insanity Engine is a 2D game engine for small teams. The design goal is for a designer to build and play a level, a gameplay programmer to change its rules in Lua, and a Rust developer to extend the engine without making the other two rewrite their work.

The [prototype](#current-prototype) runs a single JSON scene. The [target architecture](#target-architecture) below is a proposal. A locked door in a level illustrates how the proposed systems work together.

See the [Rust library guide](libraries.md) for crate recommendations, compatibility constraints and integration checks.

## Current prototype

| Area | What runs today |
| --- | --- |
| Startup | [main.rs](../src/main.rs) reads [config.json](../resources/config.json) and resolves the initial scene relative to that file. The [engine](../src/engine/mod.rs) applies the configured title and resolution when creating the window and uses the same dimensions for the camera. |
| Scenes | The [JSON loader](../src/entities/mod.rs) builds a [scene](../src/entities/scene.rs) of root [game objects](../src/entities/object.rs). Each owns a local transform, components and children. Changing scenes unloads the old tree, loads the new one and resets the clock. The loader does not call `on_create`. |
| Gameplay | A built-in factory selects Rust [components](../src/entities/component.rs). They can bind and query [input actions](../src/input/mod.rs) through `InsanityAPI`. The engine binds keyboard and mouse labels before scene load. A shared label stays active while either button is down. The demo's `PythonComponent` creates an [empty script component](../src/entities/script_component.rs) and executes no code. |
| Graphics | On load, each [static sprite](../src/entities/static_graphic_component.rs) registers a copy of its transform, image path and source rectangle. The [renderer](../src/graphics/controller.rs) caches textures in an atlas and rebuilds its batch when sprites are added. It has no removal or transform refresh path yet. |

On each drawable frame, the engine samples input, runs zero or more [fixed steps](../src/engine/timing.rs) at 60 Hz, calls `on_update` across the tree, then `on_late_update` across the tree, and finally draws and presents. Fixed steps catch up at most 250 ms per frame. Both frame callbacks receive the full elapsed time in seconds.

[Sprite placement](../src/graphics/static_graphics.rs) uses a top-left origin with positive Y downward. [Rotation](../src/utils/mod.rs) is a single number in degrees, such as `"rotation": 45.5`, and wraps at 360°. Replace legacy rotation vectors with `0.0` to preserve their original unrotated appearance. A child does not yet inherit its parent's transform.

## Target architecture

The editor and the standalone game share a scene data model, validation rules and Rust runtime. The editor owns the editable document. The runtime owns a separate, live instance of the scene. Gameplay communicates with the renderer, mixer and optional networking layer through engine commands and events.

```mermaid
flowchart TD
    Editor["Level editor"] -->|Save| Project["Project files<br/>Scenes, scripts and assets"]
    Editor -->|Play a copy| Loader["Shared loader and validation"]
    Project --> JSON["JSON scenes<br/>Temporary format"]
    JSON --> Loader
    Project -.-> Binary["Binary scenes<br/>Future option"]
    Binary -.-> Loader
    Loader --> Assets["Asset cache"]
    Loader --> Scene["Active scene and game objects"]
    Input["Input actions and clock"] --> Scene
    Scene --> Logic["Rust components and Lua scripts"]
    Scene --> FSM["One optional state machine per owner"]
    Logic <-->|Events and callbacks| FSM
    Logic <--> Commands["Engine commands and events"]
    FSM <--> Commands
    Commands <--> Network["Networking service"]
    Network <-->|TCP and UDP| Server["Game server"]
    Network <-->|HTTPS| Web["Web services"]
    Commands --> Visual["Transforms and animation"]
    Commands --> Audio["Audio mixer"]
    Visual --> Render["Sprite renderer and shaders"]
    Assets -.->|Clips and textures| Visual
    Assets -.->|Sounds| Audio
    Render --> Screen["Window"]
    Audio --> Device["Audio device"]
```

Keep gameplay code independent of device APIs. Start with high-level libraries and isolate window, input, graphics, audio and networking calls behind small Rust interfaces. Keep the current graphics stack while it serves the game. Validate Linux, Windows, macOS and mobile individually as the engine grows.

### Project files and ownership

- **Project.** A project manifest selects the startup scene, display settings and named input actions. Stable IDs let a script reference a door even after a designer renames it.
- **Scene files.** JSON is a temporary format that makes scenes easy to inspect and edit during development. Keep the scene schema versioned and independent of how files encode it. Before choosing a binary format, compare existing formats with a custom design on load time, file size and ease of migrating older scenes. Verify that loading the same level from either format produces the same objects, components and references.
- **Components.** A Rust registry maps each serialized component type to its constructor, editable fields, defaults and validation rules. The editor uses the same definitions to build its inspector. An unknown type produces an error with the scene and object name, and the editor preserves the original data on save.
- **Assets.** A catalog maps asset IDs to project-relative files. The cache shares loaded textures, clips, sounds, scripts and materials across instances. Each door owns its playback position and shader parameters, while all doors can share the same art.
- **Lifetime.** Validate the next scene and resolve required assets before replacing the active scene. On unload, exit active states, run component cleanup, cancel subscriptions, remove drawables and stop scene-owned sounds. Release unused assets once their last handle is gone. Persistent music belongs to the game and can continue across scenes.

### Frame and event order

1. **Collect input and network events.** Sample input once per frame. Map device events to actions such as `interact` and `pause`. Keep a press queued until a simulation step consumes it so slow frames cannot open a door twice and fast frames cannot lose the press. Drain a bounded number of network events, delivering UI results immediately and staging gameplay messages for the next fixed step.
2. **Run fixed steps.** Process scene controls first. While playing, update object behavior, movement and collision, then advance gameplay animations. Deliver events in order and commit requested transitions at the end of each step. Defer spawning and removing objects until traversal finishes.
3. **Update the view.** Run frame updates and late updates for UI and camera work. Compose parent and child transforms, then collect visible sprites and audio commands. A paused scene still processes resume controls and UI while gameplay time stands still.
4. **Present.** Submit the sprite list to the renderer and sound requests to the mixer. Neither backend calls into live game objects. Audio playback continues on its own clock between frames.

### State machines for scenes and game objects

Each scene and each game object can have **at most one state machine**. Store it in an optional `state_machine` field on the owner. The editor and loader reject a second attachment. A machine definition can be shared, but each owner has its own current state, elapsed time and event queue. Two doors can use the same definition and open independently.

Components register callbacks during `on_load`. A component can listen to either scope or both. The scope distinguishes identically named states on different machines.

| Scope | Who receives callbacks | Example |
| --- | --- | --- |
| `Object` | Subscribed components on that exact game object. Parents, children and siblings receive no implicit notifications. | The door's animator plays a clip when its door enters `Opening`. |
| `Scene` | Subscribed components anywhere in the owning scene, including on objects without a machine. | The door's animator pauses during the scene's `Playing → Paused` transition. The door stays in `Opening`. |

#### Transition and callback order

A transition names a source state, a triggering event, an optional read-only condition and a destination. Process events in arrival order and break ties by declaration order. If no transition matches the event and passes its condition, the state stays unchanged and no callbacks fire. For an accepted transition, complete each phase for all matching listeners in registration order before starting the next phase.

| Order | Callback | State visible to the listener | Example for `Locked → Opening` |
| --- | --- | --- | --- |
| 1 | `on_exit` | Source | The interaction component hides the locked prompt. |
| 2 | `on_transition` | Source, with the destination already decided | The material component clears the glow specifically for `Locked → Opening`. |
| 3 | `on_enter` | Destination, after the engine changes state and resets elapsed time | The animator starts the opening clip. |

Each callback receives the scope, owner ID, source, destination and triggering event. Listeners can filter by state for entry or exit, by a source and destination pair for transitions, or omit the filter to observe every occurrence of that phase. Conditions decide whether a transition is allowed. Callbacks can queue events for the next fixed step but cannot veto or recursively change state. Commit at most one transition per owner per step.

#### Door example

```mermaid
stateDiagram-v2
    direction LR
    [*] --> Locked
    Locked --> Opening : interact [has_key]
    Opening --> Open : clip_finished
    Opening : Play the opening clip
    Open : Disable the collider
```

The animator registers once for its own door and separately for scene controls. These illustrative calls use the same subscription rules for Rust and Lua.

```text
on_load:
    listen(Object, on_enter,       Opening,           play_opening_clip)
    listen(Scene,  on_transition, (Playing, Paused),  pause_clip)
    listen(Scene,  on_transition, (Paused, Playing),  resume_clip)
```

Resuming the scene continues the clip from its saved position. It does not re-enter `Opening`. When the clip finishes, the animator sends `clip_finished` to its own door. The collider component listens for that door's `on_enter(Open)` to make the doorway passable.

#### Subscription lifetime

Run all component load hooks before entering initial states. Initialization emits only `on_enter`, with no source or triggering event. A late subscriber can query the current state without replaying earlier callbacks. On teardown, emit only `on_exit` for each active state, with no destination or triggering event, while listeners are still loaded. Remove both object and scene subscriptions automatically when a component unloads, including when just one object is removed from a running scene.

### Lua and native extensions

Embed Lua for game-specific rules. A script component names a Lua module and exposes typed properties to the inspector. Each instance gets private state and lifecycle callbacks for load, fixed update, frame update, late update and unload. Lua components can supply named transition conditions and register the same object and scene callbacks as Rust components.

For example, a door script exposes a `required_key` property and a `has_key` condition. Designers can reuse it for different doors. Lua reads the player's inventory through an object handle and requests changes through the same command API as Rust components. The runtime checks handles so an unloaded object cannot be accessed by a stale reference.

Keep device access, resource ownership and performance-sensitive simulation in Rust. Report a failed Lua callback with the script, line, owner and callback name. Disable the failing instance and surface the error in the editor. The existing Python placeholder needs an explicit migration to a Lua component and a Lua file.

### Graphics, animation and shaders

**Sprite rendering.** Replace the append-only list with a snapshot of visible sprites after late update. Each entry contains a world transform, pivot, frame rectangle, layer, draw order and material. Apply the camera to world sprites and draw screen-space UI separately. Batch compatible neighbors while preserving the order of overlapping transparent sprites.

**Animation.** Start with sprite sheets. A clip defines ordered rectangles, frame durations, loop behavior and optional named markers. An animator tracks the current clip and elapsed time. Emit each crossed marker once, even when a step skips a frame. A non-looping clip holds its last frame and emits one completion event. This lets a door open at the same point in its animation at any display refresh rate.

**Shaders.** A material pairs a shader with textures and typed parameters. Ship a default sprite material and let designers adjust values such as tint, outline width or glow per instance. A locked door can glow when the player has its key. Validate shader inputs on import, show compilation errors in the editor and retain the last working material during live edits.

### Audio

Start with a Rust audio backend that supports a mixer, short sound effects and streamed music. Keep the backend choice behind a small playback API so a game can request a sound by asset ID, adjust a playing instance or fade it out.

- Decode frequently used effects such as a latch click ahead of time. Stream long music tracks and crossfade them on scene changes.
- Route music, effects and UI through separate volume controls into a master mix. Pause gameplay effects with the scene while menu sounds remain audible.
- Let a sound follow an object or play once at a world position. Use the camera as the default listener for distance attenuation and stereo panning.
- Queue playback commands from the game thread. Keep disk reads and Lua callbacks out of the audio callback. If no device is available, report it once and allow silent playtesting.

### Networking

Make networking an optional Rust service owned by the runtime. A single-player game can fetch a leaderboard without joining a multiplayer session. An offline game can skip network initialization entirely.

| API | Use it for | How the engine manages it |
| --- | --- | --- |
| [TCP](https://www.rfc-editor.org/rfc/rfc9293.html) | Reliable, ordered messages such as joining a room, chat and door interactions | Keep a TLS connection open for the session. Prefix each message with its length, reject oversized frames and buffer partial reads. A single read can contain part of a message or several messages. |
| [UDP](https://www.rfc-editor.org/rfc/rfc8085.html) | Frequent updates where newer data replaces older data, such as player positions | Use an authenticated datagram library with congestion control. Tag snapshots with a session ID and simulation tick. Discard duplicates and stale updates per player, interpolate between snapshots and skip retransmission of obsolete positions. |
| [HTTP](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.2.2) | Independent requests such as fetching a leaderboard with `GET` or submitting a score with `POST` | Reuse a pooled HTTPS client. Give each request an ID, deadline and cancellation handle. Return the status and a size-limited body, with separate errors for timeouts, connection failures and invalid data. |

**Game thread boundary.** Rust components and Lua scripts submit typed commands through `InsanityAPI`. Background tasks own sockets, perform requests and validate incoming messages. Only the game thread dispatches events to scripts and state machines. Bound the queues in both directions. Replace queued positions with newer ones, but report a full queue to the sender of a reliable command so it can handle the failure.

**Recovery and cleanup.** Detect stalled sessions with heartbeats and an idle timeout. Reconnect with capped exponential backoff and jitter, then request a fresh world snapshot before resuming play. Never replay unconfirmed interactions blindly. For HTTP, retry a transient failure once within the deadline only when repeating the operation is safe. A score submission needs server-side deduplication by submission ID before it can be retried.

Tag requests and subscriptions with their owner. On scene unload, cancel its pending requests, remove its subscriptions and discard late results. A game-owned session can survive level changes. Opening a local pause menu in multiplayer keeps the connection and shared simulation running.

**Example multiplayer room.** The client sends an interaction request over TCP. The server checks distance and key ownership, then broadcasts the accepted door transition and its start tick over TCP. Player movement arrives independently over UDP. Losing a position update cannot cancel the door opening. After a reconnect, the client restores the door from the server snapshot without replaying the latch sound.

### Level editor

The first editor should let a designer build a playable room without editing Rust or JSON.

1. **Lay out the room.** Drag assets from a browser onto a 2D canvas. Pan, zoom, snap to a grid and use the hierarchy to group objects. Support undo and redo for each edit.
2. **Configure a door.** Select it in the inspector, set position, rotation and scale, attach a Lua script and choose a key. Preview the opening clip, place a sound marker and tune the glow material.
3. **Connect behavior.** Show one state machine slot for the selected object or scene. Edit its transition table and inspect registered component callbacks by scope and phase. Flag missing states, actions and asset references before play. Selecting an error should focus the offending field.
4. **Play and inspect.** Start the shared runtime from an in-memory copy of the level. Show the current state, last event and script errors alongside the viewport. Stop to discard simulation changes, then save the authored scene for the standalone game.

## First playable level

Use one locked room as an integration test. Build it in stages so each change produces something a designer or developer can verify.

| Stage | Check |
| --- | --- |
| Scene and rendering | Move a parent and see both doors follow it. Reload the room twice and verify that each sprite appears once. |
| State machines and Lua | Interact without the key and stay locked. Pick up the key and interact again. Only the selected door enters `Opening`. |
| Component callbacks | Verify a failed key check emits nothing. On success, record exit, transition and entry in order for the selected door only. Remove it, then pause the scene and verify only live subscribers receive the change. |
| Animation, shaders and audio | The glow clears during `Locked → Opening`. The latch marker plays one click. Clip completion moves the door to `Open` and disables its blocking collider. |
| Scene controls | Pause halfway through opening. The clip and gameplay sounds pause, menu sounds play, and resuming finishes the transition exactly once. |
| Editor and game | Duplicate the door, assign a different key, play, stop and save. Launch the saved room in the standalone game and verify both doors start locked with their own keys. |
| Optional online play | Drop and reorder movement packets while two players open one door. Verify both clients see one opening, reconnect one client and confirm the door stays open. Leave the room during a leaderboard request and verify its response never reaches the next scene. |

## Open design questions

- Which audio backend can stream music and play responsive effects on the target devices?
- Should the editor run the game in a separate process to isolate playtest crashes?
- Which second platform and game genre would expose assumptions in the room demo?
