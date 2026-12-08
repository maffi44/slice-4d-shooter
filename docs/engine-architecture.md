# Engine architecture reference

Implementation reference updated 2026-12-08. For working rules see [AGENTS.md](../AGENTS.md); for task status see the [open tasks](../issues/open-tasks.md).

## Engine architecture (`src/engine.rs`, `src/engine/main_loop.rs`)

The design, its rationale and history are in [engine-refactoring-world-isolation](../issues/programming/engine-refactoring-world-isolation/) (context Part I: rationale, Part III: historical target architecture; the main task tracks current status). Summary:

**`Engine`** owns the root world, the shared systems, a private `Arc<ResourceSystem>` for cache maintenance and the optional window. It contains no loading state or startup handles. The engine knows only the root world. Nested worlds are owned and simulated by actors.

Startup is separate from simulation ([decision and implementation context](../issues/programming/nonblocking-engine-startup/)):

```rust
// Graphical client
let device_request = EngineDeviceRequest {
    graphics: GraphicsRequest::Window { backend: args.graphic_backend },
    audio: true,
};
MainLoop::run(runtime, args.start_level, device_request)?;
```

- Each executable creates the Tokio runtime with `engine::create_runtime()` and transfers it to `engine::load(runtime, level, device_request)`. Map/settings loading overlaps any requested GPU discovery. A dedicated loading thread coordinates dependencies and attempts to open audio only when requested. The ready shared systems own the runtime.
- Graphical `MainLoop` opens the winit event loop before starting the loader or opening input devices. An unavailable display returns an error before device initialization. First `resumed` creates the window (duplicate resumes are guarded). The loader requests a surface through its result channel; only window/surface creation happens in the event-loop callback, preserving Metal's main-thread requirement. Adapter/device, shared GPU resources, UI/upscale pipelines and world pipelines are built off that thread. CPU map preparation overlaps GPU discovery; world GPU finalization requires the device.
- Loading uses `ControlFlow::Wait`. A queued result followed by `EventLoopProxy::send_event(AppEvent::Loading)` wakes `user_event`; there are no polling simulation ticks. Results queued before the proxy/first resume are drained after window creation. The render thread can show the splash once ready; the window is initially blank.
- On success, `Engine::new(LoadedEngine, window)` consumes the completed load and activates the root world. The loading object is dropped, simulation timing is initialized, and `WaitUntil` starts regular ticks. Latest window dimensions are applied at activation. Initial actor construction and required sound decoding have already finished when the descriptor is published.
- Close during loading hides the window immediately and requests cancellation between stages. The event loop continues dispatching until already-started blocking work finishes and releases its resources; then it exits. A driver call cannot be forcibly aborted. Queued surface replies are dropped before joining a loader, preventing a shutdown wait on an unanswered main-thread request. Worker failures/panics become a terminal loading error, not an endless loading state. MainLoop retains the final window owner through cleanup.
- `game-headless` passes `EngineDeviceRequest { graphics: GraphicsRequest::Disabled, audio: false }`. GPU resource loaders resolve with `GpuUnavailable`. The binary calls `loader.wait()` on its main thread, consumes the result with `Engine::new(loaded, None)`, then runs the common tick and sleeps for the remaining tick period. A blocking caller that receives a window surface request releases the worker and gets an error.
- On initial activation and root replacement, the engine uses the current window size for graphics and selects Direct audio when a device opened. A graphical process can continue silently after audio initialization fails. Both runners save and flush settings on a normal exit or a failed mandatory root transition.

The package library contains the shared engine and actors. The three graphical entry points share `src/game_client.rs` and the winit runner in `src/engine/main_loop.rs`. The console executable owns its startup and tick loop in `src/game_headless/`. See the [host split](../issues/programming/world-systems-and-input/headless-engine-binary/) and the [repository map](../AGENTS.md#repository-map).

**`EngineSharedSystems`** (`src/engine/shared_systems.rs`), once per application, all `pub` fields:
- `global_settings: GlobalSettings`: `user` (`user_settings.json`: sensitivity, volume, render scale, shadows, `target_render_frame_rate`; loaded next to the executable first, otherwise in the platform config dir; saved to the selected path) + `connection` (compiled in from `src/assets/settings/connection_settings.json`, overridable only by a `connection_settings.json` next to the executable)
- `time: GlobalTimeSystem`: engine tick timing, counters, wall clock (no session time)
- `input: InputSystem` stores the ordered raw events. The winit runner feeds window/device events and owns gilrs. It opens the gamepad backend on the runtime’s blocking pool and receives the result through its event loop. Immediately before each engine tick it appends all pending gamepad events. If gilrs cannot open, keyboard and mouse remain available. World owners borrow `shared.input.raw_events()` until the end of that tick.
- `net: NetSystem`: transport only (connection handles, WebSocket/WebRTC, raw packets)
- `resources`: the actor-facing `ResourceLoader` for the application cache
- `audio: Option<AudioSystem>` owns the output device and attaches pending buffers for audible worlds. The master volume is stored in user settings.
- `gpu: Option<GpuContext>`, `render: Option<RenderScheduler>` (`None` in a ready headless engine; present in a ready graphical engine)
- `runtime`: tokio, 2 async workers (networking, resource I/O and settings persistence), plus its blocking pool for CPU/native work

**`World`** (`src/engine/world.rs`), one isolated simulation:
- `input: WorldInput` owns pending input, held sources, per-step action values and logical pointer state.
- `actors: Actors` (`world/actors.rs`)
- `messenger: Messenger` (`world/messenger.rs`): the message bus and the whole message pump
- `physics: PhysicsSystem`
- `time: WorldTimeSystem` (`world/time.rs`): the world's elapsed interval since its previous `simulate()`, subject to the simulation-time clamp
- `graphics: Option<WorldGraphics>` stores the renderer and lazy UI inline. Each world reserves space for the block. Creating a graphical world avoids a separate heap allocation for it.
- `audio: Option<WorldAudio>` owns the listener, source pool and registration for this instance.

A ready descriptor belongs to one host cache. Each call to `construct_world` validates the requested composition before consuming the spare actor set, registering outputs or invoking callbacks. An incompatible host, a missing GPU scene or missing Direct device produces a map-specific construction error. Spatial returns `WorldCreateError::SpatialAudioNotImplemented`. A supported retry uses the same descriptor. [Creation contract and decisions](../issues/programming/world-systems-and-input/world-construction/)

```rust
let handle = shared.resources.load::<WorldResource>(level, Retention::WhileUsed);
// A loading caller can await. An owner in a tick polls handle.try_read instead.
let ready = handle.await?;
let descriptor = ready.data_ref().0.as_ref().unwrap().clone();
let mut tutorial = descriptor.construct_world(
    WorldConfig { graphics: Some(view), audio: None }, shared,
)?;
let server = descriptor.construct_world(
    WorldConfig { graphics: None, audio: None }, shared,
)?;
tutorial.simulate(shared);
```

The guard ends at the descriptor clone. Construction refills the spare from parsed JSON and warm handles, swaps the independent actor sets under a short lock and releases the lock before callbacks. A rendered parent registers its slot before adding actors, so children created during activation have later slots. On a root transition the engine selects the newly constructed output and then drops the old world. If construction fails, `replace_root` returns `WorldCreateError` with the old root and presentation intact. A root actor’s `ReplaceRootWorld` request commits the application to that transition. On failure the engine stops consuming root messages, completes `post_simulate` and returns the error from the tick. Both runners save and flush user settings, then return an error naming the target map and the cause. The client exits with a failure status.

During initial map preparation, constructors execute on a loading worker. They request their own assets and leave gameplay effects for activation. For example, `MachineGun` owns a typed sound-buffer handle and requests `embedded_asset!("sounds/machinegun_shot.wav")` in its constructor. The macro returns an `embedded/` key. Before compilation, `build.rs` scans Rust token trees under `src/` for direct `embedded_asset!("relative/path")` invocations and emits one `include_bytes!` per distinct key. Paths are relative to `src/assets/` and use forward slashes. The scan precedes macro expansion and includes literal markers in conditional and test code. The sound loader looks up the static bytes on a cache miss. Gameplay sound decodes can overlap during preparation. Devices and actors spawned during gameplay can use the same request API. A sound played while its buffer is pending gets a silent source that can receive controls until the buffer is attached. Playback code runs only when the actor receives `world.audio`.

**Typed resource loading.** Actors receive a concrete `ResourceLoader`. Constructors borrow it and tick callbacks use `shared.resources` directly. `load<T>(key, retention)` returns a Fyrox `Resource<T>` immediately. Each world preparation lends a dependency list to its constructors and awaits every recorded handle, including cache hits. Activation refills the spare through the ordinary shared loader. Pipeline and cubemap keys are validated on every host. Without a GPU provider a cache miss publishes `Err(GpuUnavailable)` inside a successful typed resource, before fetching BSP geometry or sky files. With a provider, loaders wait for device publication and return real backend objects. Provider closure, encountered file/decode errors and GPU validation errors fail the outer load. The world loader requests the mandatory scene and sky. Only a fully prepared pair enables graphics. A broken required asset fails the shared map load even for a caller intending a simulation-only instance.

```rust
// Shotgun constructor; the field's SoundBufferResource supplies the type.
shotgun_shot_sound: resources.load(embedded_asset!("sounds/shotgun_shot.wav"), Retention::Session),

// Trigger activation or transition. The tick polls the saved handle with try_read.
self.next_world = Some(shared.resources.load(&self.next_level_name, Retention::WhileUsed));

// EngineLoader starts the map before waiting for settings or the device.
let initial = resources.load::<WorldResource>(&initial_world, Retention::WhileUsed);
```

The engine owns the cache through a private `Arc<ResourceSystem>`. The ordinary loader shares this allocation for its lifetime. The engine updates the cache once per tick after `shared.pre_simulate()` and before world simulation. The manager shares pending work and ready data by logical path. Each asset type maps the key to the extension its Fyrox loader owns. A cache miss resolves catalog bytes or reads a file on Tokio, then runs the same decoder or parser for both sources. Blocking work uses the runtime's blocking pool. The Fyrox handle publishes readiness or failure directly to waiters. A tick uses `try_read` for one short inspection and can defer a pending or busy handle until the next tick. An unloaded handle has no active load and returns a terminal error on inspection, matching the result of awaiting it. Fyrox 1.0 maps every requested path to a UUID in its registry and saves the registry through the manager's `ResourceIo` after each change. `ResourceSystem` gives the manager `LoaderOwnedIo`, which neither reads nor writes, and marks the registry loaded without scanning a folder. The registry therefore stays in memory, a tick that requests a new path does no file I/O, and only the loaders read files. UUID/path entries survive cache expiry. For a long-running workload with observed registry growth, `Engine::prune_resource_registry()` can explicitly remove mappings for already evicted resources and return the number removed. It holds the manager state for the scan and runs only on an explicit call. See [registry retention](../issues/programming/resource-registry-retention/).

HUD images use `resources.load::<Texture>(key, Retention::WhileUsed)`. PNGs decode to shared RGBA8 pixels and WAVs to shared samples on loading workers on all hosts. The CTF tutorial artwork alone occupies 31.6 MiB decoded. The single canonical descriptor and spare set trade that cold-load and retention cost for repeatable, synchronous instance creation. Dynamic texture targets belong to each graphical instance.

A session request pins the shared handle until shutdown, including promotion after the initial request. Ordinary resources expire after 60 seconds of unused cache-update time. Startup and transitions load the same world key. The loading worker publishes device readiness before awaiting the initial map. GPU-dependent loads on a graphical host await publication. Closing the publisher before readiness fails the wait. Returning to a session-pinned map creates a fresh simulation from the retained descriptor. A final trigger with `async_preload` requests the destination on addition. Otherwise it requests the destination at transition time. In both cases it polls each tick and sends one replacement message on success or logs one error on failure. Older maps may retain the boolean `async_load` field with either value.

Engine tick (`Engine::tick`), target 60 Hz (`GlobalTimeSystem::new(60)`). Note: The average period is currently a bit longer than 16.(6) ms, see [engine-tick-rate](../issues/programming/engine-tick-rate/):

1. `shared.pre_simulate()` starts frame timing, polls the network and updates audio.
2. `resource_system.update(shared.time.prev_frame_duration())` advances cache expiry.
3. Feed the root actions and UI from the raw batch, call `root_world.simulate(&mut shared)`, then handle the root world's `OuterWorldMessage`s (quit, replace root world, ...)
4. `shared.post_simulate()` flushes the network, clears tick input and finishes frame timing.

The winit runner owns the physical window, cursor grab, visibility and resize. The engine feeds the root and handles its FIFO requests after simulation. CTF actors own gameplay, settings shortcuts, tutorial links and connection requests.

### Actor tick phases

After setting world time and consuming the owner’s input, `World::simulate` runs four phases in order. It drains the same message and command FIFO to completion after **each** phase.

1. `pre_tick`. CTF’s `SessionController` drains packets already polled by the host. For example, a relayed hit goes through `NetSession` and applies damage before the player updates the hit effect in its ordinary tick.
2. `tick`. Actors apply gameplay for the step.
3. Physics updates colliders and sends contact messages.
4. `post_physics_tick`. Actors can use the physics results and delivered contacts. The final FIFO drain completes before UI and render data are updated.

Each callback is optional. Actors within one phase run in unspecified order. A spawn during a drain calls `on_added_to_world` and joins the next phase. For example, a player spawned by an early network packet gets an ordinary tick and physics in the same step. Individual and bulk removal commands call `on_removed_from_world` once per removed actor. Messages emitted by that hook join the tail of the FIFO. Remaining callbacks apply only to actors still in the world. Changing an ID preserves the actor’s membership. Dropping the whole world releases its actors and resources through Rust destructors. [Actor phase decisions](../issues/programming/world-systems-and-input/actor-tick-priority/)

### World input

A map selects a JSON action resource with `"input_profile": "input/ctf"`. The loader resolves the key to `input/ctf.input`, checks binding types and prepares typed IDs for each actor before publishing the descriptor. Dynamically spawned actors bind before insertion or callbacks. A failed binding identifies the map, profile, actor and action. An omitted profile gives an empty schema. A screen can declare `"main_actor": {"fixed_camera": {}}` and `"actors": []`. It can also supply a camera transform. [Bundled profile](../src/assets/input/ctf.input)

To add a tutorial command, declare `{"name":"tutorial.next","type":"button","bindings":["key.Space","pad.South"]}` in the profile's `actions` array. The actor calls `profile.require_button("tutorial.next")?` in `bind_actions`, stores the typed ID, and reads `world.input.just_pressed(id)` in its tick. The owner can use the same schema with `child.input_mut().actions()`. An empty bindings array supports exclusively manual input. An ID is valid in instances sharing its schema. The other types are `axis2` (last absolute value) and `delta2` (sum for this step). Relative mouse motion retains the FPS look factor of −0.003. Bindings `mouse.wheel_lines` and `mouse.wheel_pixels` accumulate in their original units. The obstacle-course actor applies its existing navigation increments to each. Fyrox receives scroll lines directly and pixel deltas scaled into UI coordinates.

```rust
let raw = shared.input.raw_events();
left.input_mut().update_actions_from(raw);
right.input_mut().update_actions_from(raw);
left.simulate(shared);
right.simulate(shared);
server.simulate(shared);
```

Each owner submission appends changes for the next simulation step. The world owns those changes even if the host clears its batch before the step. Keyboard, mouse, individual pads and direct owner input have independent holds. Logical edges occur on the first press and last release. Focus loss releases window inputs, a disconnect releases holds tracked under the reported device ID, and `reset_actions()` releases every contribution. Gameplay ignores key repeats. A second step preserves holds, absolute axes and cursor position while consuming each edge, delta and UI event once. `just_pressed` and `just_released` can both be true. Use `button_events()` when every transition matters. Actors and Messenger callbacks borrow the same state for the step. Window backends can report different IDs for a window key press and the physical device removal. [Hot-unplug limitation](../issues/programming/window-device-disconnect/)

Every world starts with its logical pointer disabled. A menu actor can enable its own pointer in `on_world_started` through the local FIFO:

```rust
world.messenger.send_command(Command {
    sender: self.get_id().expect("active menu controller"),
    command_type: CommandType::SetCursorEnabled(true),
});
```

Activation processes startup commands before the first input batch. A command sent during a step takes effect for the next batch, so every actor and message callback reads the same cursor mode in the current step. The owner can queue cursor operations directly before simulating a child. A child’s mode affects its own UI.

When the root is installed or requests a cursor mode, the host applies that mode to the focused window. CTF starts with the pointer captured and hidden. On loss of focus the host immediately releases the mouse. On return it restores the current root’s mode. Opening a tutorial link follows the same focus lifecycle. The host remembers which native grab succeeded to avoid repeated system calls. If a grab fails, the mouse stays visible and an explicit capture request or focus gain retries it.

The CTF settings actor sends one adjust/save pair per scale or shadow press. It honors a cursor-capture press only in the current window focus interval. The window owner also checks native focus before grabbing. Sensitivity and volume change once on press, then by elapsed world time while held. Release queues a save, including forced release. The session controller reads the connect action. The player reads movement, look, scanner and device controls through its own bound IDs. Player and settings code inspect widget focus and pointer mode when deciding how to interpret these actions.

```rust
let input = screen.input_mut();
input.set_cursor_enabled(true);
input.set_cursor_position_on_output(uv, displayed_output);
input.cursor_button(MouseButton::Left, ElementState::Pressed);
input.cursor_button(MouseButton::Left, ElementState::Released);
input.feed_ui(shared.input.raw_events(), UiInput::WithoutPointer);
screen.simulate(shared);
if screen.has_keyboard_focus() {
    shared.input.request_window_ime();
}
```

The window enables native text composition while a root widget has keyboard focus or a routed child requests it that host tick. The host collects committed IME text and keyboard events with their platform text. Text already in the batch reaches the newly focused field in the same step.

The presenting actor converts a hit inside the displayed image rectangle to child UV using its crop and orientation. It retains the displayed generation and extent for picking across resizes. A centered hit in an uncropped 640 × 360 image reaches (320, 180). If the current layout has a different extent, picking temporarily uses the displayed extent, then the normal graphical update restores the requested one. This reproduces size-dependent layout for the current widget tree. `set_cursor_position(uv)` uses the current UI extent. The actor can keep the last position, release the button or disable the pointer when the hit leaves its screen.

The root feeds `UiInput::All` in observation order. `WithoutPointer` keeps keyboard, text and modifiers, and `OnlyPointer` selects cursor motion, buttons, wheel and touch. Source loss crosses these filters. A graphical world drains Fyrox messages between events, so a press can focus a TextBox before the first character and a release can deliver a Button click in the same step. A background press dismisses a popup. Disabling the logical cursor cancels capture, drag and repeat without activating a button. Keyboard focus survives. The owner can transfer it with `release_keyboard_focus()`. Seed a new keyboard route with `RawEvent::Modifiers(shared.input.initial_modifiers())` before its first batch if a modifier was already held. A full window focus loss clears both routes. A simulation-only world processes input without creating widgets. [Implementation and verification](../issues/programming/world-systems-and-input/world-step-input/)

**Communication model:** actors communicate with other actors through Messenger; they can access shared systems directly through EngineSharedSystems. They push into their world's `Messenger`:
- broadcast `Message`s, direct `(ActorID, Message)` pairs
- `Command`s: `SpawnActor`, `SpawnControlledActor`, `RemoveActor`, `ChangeMyId` (an actor changes only its own id), `RemoveAllHolesAndEffects`, `SetCursorEnabled`
- Actor ids: random non-zero `u128`; `0` is reserved for the outer world. If an inserted actor or a `ChangeMyId` target takes an id that is in use, the previous holder moves to a fresh random id (the generator explicitly excludes the id reserved for the incoming actor); every moved actor broadcasts `IWasChangedMyId` from its previous id (the displaced actor's notification is queued first, so FIFO receivers never rename one reference twice), and `Actors::main_actor_id` keeps identifying the same actor. Queued messages are resolved by id at delivery time (a vacated id drops them, a reused id reaches its new holder). Details: [main actor ID collisions](../issues/programming/main-actor-id-collisions/).
- `send_to_outer_world(OuterWorldMessage)`: requests to the world's owner (the engine for the root world)

The capture-the-flag status identifies the carrier by its session peer ID. The flag resolves that peer in its own world on capture or when the player appears. Position requests then use the local actor ID and follow its rename notifications. A join snapshot can arrive before the remote doll spawns. [Carrier binding and message order](../issues/programming/flag-carrier-id-changes/)

`Messenger::process_messages` drains everything until empty in one FIFO order: broadcast messages, direct messages and commands are handled in the order they were sent, and items sent during handling are appended after everything already queued. Successive state updates therefore end with the last one sent (NetSession queues packets in arrival order); a direct message sent after `SpawnActor` reaches the new actor, one sent after `RemoveActor` is dropped, and `RemoveActor` followed by `SpawnActor` with the same id leaves the new actor. Storage is one `VecDeque` of items; `SpawnActor` boxes its `ActorWrapper` so a queue slot stays message-sized. The outer-world mailbox is FIFO too. Rationale: [message ordering](../issues/programming/message-ordering/). The owner-to-world API uses reserved sender id `0`. SessionController also uses it for some server-originated events; relayed player messages preserve the remote player ID, so network messages do not universally have sender `0`.

**Nested worlds:** an actor calls `descriptor.construct_world(config, shared)?`, calls `world.simulate(shared)` when it wants, talks to it with `send_broadcast_message`/`send_direct_message` and `take_outer_world_messages`, and controls rendering with `set_render_rate`, `set_output_resolution`, `set_output_scale`. `output_texture_id()` identifies the world's texture. Dropping the world releases its render-state ownership token; the render loop subsequently removes the expired slot.

### Actors (`src/actor.rs`, `src/actor/`)
- `trait Actor` callbacks get `(&mut self, world: &mut WorldContext, shared: &mut EngineSharedSystems)`:
  - `pre_tick`, `tick`, `post_physics_tick`, `recieve_message` (the misspelling is intentional and used everywhere), `on_added_to_world`, `on_world_started`, `on_removed_from_world`
  - `recieve_message` gets `&Message`: Messenger keeps ownership of the popped message during delivery, so a broadcast is borrowed by every recipient instead of cloned per actor. A handler that stores or forwards payload data copies/clones only that data; it must not keep the reference beyond the callback.
  - `WorldContext` = `input`, `messenger`, `physics`, `time` (`world.time.delta()`), `main_actor_id`
  - Every callback also receives `graphics: Option<&mut WorldGraphics>` and `audio: Option<&mut WorldAudio>`. A device can borrow its owner’s HUD or audio while updating gameplay independently.
  - also `get_physical_element`, `get_visual_element`, id handling
- `trait ControlledActor` covers player-like actors (camera, screen effects, team, spawn).
- `enum ActorWrapper` and its `impl Actor` are generated by the `actor_wrapper!` macro in `actor.rs`. **To add a new actor:**
  1. create `src/actor/<name>.rs` and add `pub mod` in `actor.rs`
  2. add one line `Name(Type),` to the `actor_wrapper!` invocation
  3. if the actor has messages, add a `SpecificActorMessage` variant
  4. if it is placed from maps, handle it in `parse_json_actors` (`src/engine/world/world_descriptor.rs`)
- `main_player/` is the main player: inner state, `constants.rs` (gameplay values, formerly `PlayerSettings`). `device/` holds weapons and tools (holegun, machinegun, shotgun, obstaclesgun, rotator); devices are not actors.
- Actors resolve their named controls in `bind_actions` and read `world.input` during callbacks. A world owner can also read the host batch to drive its children.

### Levels & assets
- Maps are JSON files in `src/assets/maps/`. The world resource loader resolves a name like `capture_the_flag_map` by trying these paths in order:
  1. `./<name>.json`
  2. `./assets/maps/<name>.json`
  3. `./src/assets/maps/<name>.json`
  4. `../../../src/assets/maps/<name>.json`

  Missing files fall through to the generated embedded catalog. A present but unreadable or malformed override reports its path. CLI names and trigger destinations follow the same order. The bare level name, its `.json` spelling and its bundled marker share a cache key. Distinct logical paths retain distinct identities. To ship another bundled map, add its literal marker to `src/engine/shared_systems/resources/source.rs`.
- WAV keys search the catalog first, then the corresponding disk path. A plain `sounds/name.wav` key and its bundled marker share a buffer.
- `capture_the_flag_map` is the only bundled level. The original JSON files for historical maps live in `old_maps_archive/` and are excluded from the catalog.
- Textures, skyboxes and shaders are embedded at compile time via `include_bytes!`/`include_str!`. Sounds go through fyrox-sound. The splash screen is `media/slice_4d_shooter_poster.png`.
- Settings: `GlobalSettings::load` asynchronously reads configuration and creates a default file if needed. `save()` queues a small snapshot for one async writer; writes remain ordered and do not block tick/window callbacks. Normal exit queues the final save and awaits `flush()` before runtime destruction. This waits for file writes, not power-loss durability (`fsync`). Gameplay values are constants, not settings.

### Rendering (`src/engine/shared_systems/render/`)

The graphical game uses one native winit window. During startup the platform shows the fullscreen splash texture until the first world is presented. Gameplay UI starts with world activation. Each rendered world can have its own offscreen output and HUD. A parent can display a child's output in the same window. The [Fyrox UI migration](../issues/programming/fyrox-ui/) uses this presentation model.

The native client enables Vulkan, DX12 and Metal in both the wgpu feature list and the instance backend mask. The CLI accepts `vulkan`, `dx12` and `metal`. Device creation first tries the default limits and then downlevel limits. Adapter initialization logs the selected GPU and backend. See [OpenGL removal](../issues/programming/opengl-context-contention/) and [native dependency cleanup](../issues/programming/dependency-and-build-cleanup/).

Asynchronous CPU/GPU preparation and the existing separate simulation/render threads remain. No single GPU owner thread, GL-only serialization, or mandatory preload of every shader was introduced.

- `GpuContext` owns the device, queue, shared layouts and fullscreen geometry. World outputs use the fixed sRGB format `WORLD_OUTPUT_FORMAT`. The device stays valid across surface replacement.
- `RenderScheduler` runs on its own thread. A rendered world reserves an empty slot before actor activation. At the end of activation and on structural changes it publishes an immutable `WorldPlan`. Each eligible frame encodes due slots in reverse registration order. One encoder and one submission cover their texture producers, scenes, optional bloom/upscale, HUDs and the final window draw. Ordinary uniform updates reuse the plan. The scheduler preserves the configured frame cap and the idle-GPU check. With no drawable surface it periodically flushes queued writes at a minimum interval of 100 ms.
- `presentation.rs` owns the render thread’s surface, original adapter, configuration and pending size. The window thread retains the original instance and a sender for the render inbox. It forwards resizes during splash and play. On `Lost` the render thread drops the old surface and wakes winit once. The window thread creates the replacement for the current window and returns it and its physical size in the same FIFO as resizes. Before acquiring a frame, the render thread applies the latest nonzero size and checks replacement format compatibility with the existing pipelines. `Outdated` schedules reconfiguration. Close and shutdown can proceed while a request is outstanding.
- Actors keep using the same world, device resources and connections throughout recovery. After a frame is submitted and presented on the replacement, a later loss can request another replacement. A failed replacement, loss before its first presentation, or device loss reaches `MainLoop` during loading or play. The application exits with an error and flushes settings if already running. See [lost surface recovery](../issues/programming/lost-render-surface/).
- `world/render.rs` owns each world's typed uniform buffers, active scene and producer registrations. Simulation collects and uploads world inputs. Multiple writes still have the existing [upload coherence limitation](../issues/programming/gpu-data-grouping/).
- `resources/graphics.rs` loads CPU level data, device pipelines and cubemap textures. Scene and XWZ minimap requests share the parsed geometry, lazily built BSP tree and static render data. The scanner pipeline is shared across levels. GPU preparation uses blocking workers. Each instance binds its own world buffers and sky. `visual_settings_of_environment.sky_box` accepts a path to a `.cubemap` descriptor with six named face paths relative to the descriptor. `sky_box_filter` selects `linear` (default) or `nearest`.
- `graphics.ui.widgets()` creates one native Fyrox interface when a world first needs it. The actor constructs widgets in its build context during activation and keeps the handles. An owned `RcUiNodeHandle` queues removal of the entire subtree on drop. The player owns the scanner frame and its children, weapon and health bars, score marks and tutorial. The session controller owns match and network status. Flags and the session send gameplay updates to the player through the messenger. Alternate players construct their own trees. Shared game artwork and controls live in `src/actor/hud/` and `src/actor/hud.rs`.
- At the start of simulation the world routes queued input and exposes widget notifications to actors. After actor, messenger and physics work it applies pending widget changes and updates subscribed controls. A world without graphics skips UI input, dispatch, layout, visual collection and publication. Scanner contacts, timers, aiming and network messages remain actor state. Tutorial links require a visible panel in a real UI. A graphical TextBox accepts edits while its font loads and preserves character positions across the first measured layout. [Local Fyrox changes](../vendor/fyrox-ui/NOTICE)
- For a graphical world the simulation publishes changed Fyrox geometry and mask parameters as one replaceable packet. The render thread reuses vertex and brush buffers per world and shares static image and glyph atlas uploads across worlds. Commands preserve Fyrox draw order, transforms, opacity, gradient stops and clips. Rectangle clips use scissors. Arbitrary clip triangles use a stencil attachment allocated on demand. A masked fill material supplies the second image and fill direction for game artwork.

For example, a player creates a scanner plane during activation, assigns its image to both team variants and keeps the producer. A new actor can also use the same source with a stock Fyrox image.

```rust
if let Some(graphics) = world.graphics.as_deref_mut() {
    let zx = graphics.render.create_dynamic_texture(&mut shared.resources,
        DynamicTextureType::Scanner(ScannerPlane::Zx), UVec2::splat(256));
    let ui = graphics.ui.widgets();
    let image = ImageBuilder::new(WidgetBuilder::new())
        .with_texture(zx.image())
        .build(&mut ui.build_ctx());
    self.image = Some(RcUiNodeHandle::new(image, ui.sender()));
    self.scanner = Some(zx);
}
```

The graphical producer prepares asynchronously. `try_ready()` polls it and `ready().await` completes independently of world ticks. The scheduler renders ready producers ahead of the HUD in the same frame. An image can outlive the producer. Once the world publishes its removal, sampling stops. World teardown cancels unfinished preparation.

To add a dynamic texture type, select its WGSL and pipeline layout in `render/pipelines.rs`. In `world/render/dynamic_texture_type.rs`, add the variant, select its pipeline and optional level, and bind the world or instance inputs it needs. The resource loader starts the pipeline request immediately. The world prepares the target and bindings independently on a blocking worker. A successful preparation marks the plan for publication on the next world update. Use `Uniform<T>` for writable shader inputs with a matching WGSL layout. A compatible replacement scene starts with `set_scene`; its old draw remains active through loading and on failure.

A parent passes `child.output_image()` to `ImageBuilder::with_opt_texture`. An intrinsic-size image measures from the submitted extent. After a resize it can keep drawing its previous view until layout observes the new aspect. A world-output source must have a later slot than its consumer. Dynamic producers are scoped to the consuming world. The UI skips an unready child and samples its most recent complete output between due frames. Resizing while paused takes effect on the child's next draw. The default `with_upscale: true` composes the HUD at nominal resolution after bloom. `false` composites at scene resolution. `WorldRenderConfig::with_upscale` overrides the level setting for one view. The window samples the finished output once.

`world.output_info()` returns `None` until the world submits its first output and for a world without graphics. A submitted target exposes its generation and actual pixel extent in one snapshot. Requesting a new resolution while paused leaves the previous snapshot available until a draw using the replacement is submitted.

### Direct audio

The host owns one Fyrox SoundEngine. `Some(WorldAudioOutput::Direct)` registers one SoundContext for that world. Listener and source positions use the 4D projection `(x, y + w, z)` and the linear distance model. A listener facing along W keeps its last usable XYZ orientation and still follows its new position. Ordinary sounds use zero spatial blend. Each primary bus applies the application's master volume once. Changing the master volume also affects sources already playing.

Actor helpers can borrow `world.audio.as_deref()`. Each `SoundHandle` pairs the world identity with `source_handle`, the generational handle into that world’s Fyrox source pool. A runtime spawn can play a pending buffer. The host checks pending decodes before simulation and attaches each buffer to its original context, including when a child is paused. Dropping the world unregisters that context and releases its pending entries and loops. Direct outputs mix independently on the host device. Host shutdown detaches the mixer state before stopping the device, allowing an in-flight callback to finish and the device thread to join. [Lifecycle and mix verification](../issues/programming/world-systems-and-input/world-construction/world-audio-ownership/)

### Physics (`src/engine/world/physics/`)
SDF-based 4D colliders, one `PhysicsSystem` per world:
- static, kinematic (players) and dynamic colliders
- areas (triggers)
- `common_physical_functions.rs` holds the SDF primitives

Math uses `glam::Vec4`. W is the 4th spatial axis.

### Networking
- `src/engine/shared_systems/net.rs`: `NetSystem` is a protocol-agnostic transport: `connect(ConnectionConfig) -> ConnectionHandle`, `state(&handle)`, `send(&handle, packet, reliability)`, `receive(&handle)`, `local_peer_id(&handle)`. WebSocket (matchmaking) and WebRTC via `matchbox_socket` (game server; reliable channel 0, unreliable channel 1).
- **Connection operations and errors:** operations through a handle return `Result<_, ConnectionError>`: `send(&handle, ..) -> Result<(), ConnectionError>`, `receive(&handle) -> Result<Drain<Packet>, ConnectionError>`. `ConnectionError::Connecting` means the connection is not established yet; `ConnectionError::Disconnected(reason)` means it is closed. `receive` returns packets that arrived before a disconnect first and reports `Disconnected` only once they are taken, like a socket read returning data before end-of-stream: a server's last answer before it closes the connection is not lost. `Ok` from `send` means the packet was handed to the transport, not delivered. Queries are not operations and return plain values: `state(&handle) -> ConnectionState` for the owner's state machine and `local_peer_id(&handle) -> Option<u128>` (WebRTC only, `None` until assigned). Use each handle with the `NetSystem` that issued it. A foreign handle yields `Disconnected(UnknownConnection)` for state and operations and `None` for the local peer id.
- **Connection ownership.** Moving a `ConnectionHandle` transfers ownership. Cloning it shares the same connection and receive queue. Each caller releases its share by dropping the handle. At the start of its next tick, `NetSystem` removes entries whose last handle has gone and drops their transports before polling. A handle contains one private `Arc<()>`. Its allocation address identifies the entry, whose `Weak` keeps that address reserved until removal. For example, if a controller passes a clone to a nested world, dropping the controller leaves the nested world's connection usable. Application shutdown drops the registry itself.
- Dropping a WebSocket transport cancels its single I/O task through the event receiver, including a pending handshake, blocked write or close. Each WebRTC transport owns its Matchbox socket task and aborts it on drop, including during the initial signaling handshake. Matchbox 0.15 native peer guards asynchronously close the peer connections and release their ICE sockets. WebRTC sends use the fallible enqueue operation. See [connection lifetime](../issues/programming/session-connection-lifetime/).
- `src/actor/session_controller.rs` + `session_controller/net_session.rs`: **all game-session logic** (press `G` to connect, matchmaking request, joining, decoding server messages into actor messages, connection UI, session/server time). Other actors send network data to it with `send_to_session_controller(messenger, from, SessionControllerMessage::...)` (a broadcast). The current game actors route session traffic through SessionController, so a world without one has no game session. This is a gameplay convention, not an engine restriction: actors can access shared transport directly.
- The workspace library `net_protocol` owns wire layouts and Alkahest codecs. Its `gameplay` module serves the client and game server. Its `matchmaking` module serves both the client WebSocket exchange and the TCP exchange between servers. All three applications depend directly on the library.
- `message.to_packet()` returns an owned `Vec<u8>`. At a Matchbox send site, pass `message.to_packet().into()` to transfer the allocation to the transport. For a received gameplay packet, `ServerMessage::from_packet(&packet)` borrows the bytes and returns the decoded message on success. Matchmaking decoders likewise accept `&[u8]` and preserve deserialization errors. To extend an exchange, edit its protocol module and the sending and receiving handlers together. A wire-format change requires compatible peers. See [shared network protocol](../issues/programming/shared-network-protocol/).


## Current limitations and decision history

Simulation intervals over 0.35 s currently fall back to about one nominal tick; this is not an unrestricted real-time clock. See [world time semantics](../issues/programming/world-time-semantics/).

World removal unregisters rendering and releases its actors’ connection handles. Connections shared with surviving owners stay registered. UI images can sample the native texture handle of a later-registered world. [In-world screens](../issues/programming/in-world-4d-screens/) covers displaying it on 4D geometry. At the root, `WorldFinished` lets simulation continue. `QuitApplication` requests a normal exit. A nested world's owner chooses its own response to `WorldFinished`: [root WorldFinished decision](../issues/programming/root-world-finished/).

The [refactoring task](../issues/programming/engine-refactoring-world-isolation/) links its historical context: Part I for rationale, §19 for discussions, §24.9 for implementation rounds. Current proposals are recorded in the linked follow-up tasks; they are not implemented architecture.

Startup loading now lives in a separate EngineLoader and uses event notifications; see [implementation and verification](../issues/programming/nonblocking-engine-startup/). Actor activation remains synchronous, and supported native platforms still need runtime verification beyond the Linux environment used for this implementation.
