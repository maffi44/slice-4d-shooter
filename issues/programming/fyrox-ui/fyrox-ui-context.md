# Fyrox UI integration evidence

[Current task](fyrox-ui.md)

## 2026-11-24 — Standalone UI and multiple destinations

The project pins Fyrox core, resource and sound to 0.36.2. Use the matching UI release as the first integration candidate. In that version, an independent `UserInterface` owns its node pool, focus state and drawing context. `UiContainer` can hold several interfaces. `UserInterface::draw` returns a borrowed drawing context. A render thread therefore needs owned, reusable draw data or another explicit handoff with a proven lifetime. [Fyrox UI 0.36.2 source](https://docs.rs/crate/fyrox-ui/0.36.2/source/src/lib.rs)

`ImageBuilder::with_texture` takes a Fyrox `TextureResource`. Image drawing emits a texture reference in the command list. The wgpu backend must resolve it to the current view. The drawing commands also carry triangle ranges, brushes, opacity, clip bounds and optional clipping geometry. Text commands identify a font, height and atlas page. [Image source](https://docs.rs/crate/fyrox-ui/0.36.2/source/src/image.rs) · [Drawing commands](https://docs.rs/crate/fyrox-ui/0.36.2/source/src/draw.rs)

[proposed] First experiment: register a GPU-rendered pattern behind an identifiable Fyrox texture resource, display it in an ordinary image alongside clipped text, then resize and replace the target. Check orientation, alpha and generation changes without GPU readback or pixel re-upload. Publish owned draw data from the simulation/UI thread and encode it on the existing render thread. Verify reuse across draws, bounded handoff and safe retirement of referenced textures. The integration experiment has not yet run.

Offscreen interfaces and native windows exercise different engine code. The Fyrox Book demonstrates rendering an additional UI into a texture with the *Fyrox engine renderer*. Slice owns its wgpu device, surfaces and event loop. Today `MainLoop::window_event` ignores its window ID, and `RenderLoop::render_frame` acquires one surface before drawing any worlds. An additional interface alone cannot route input or keep a second window rendering if acquisition of the first fails. [Fyrox Book on rendering](https://fyrox-book.github.io/ui/rendering.html)

[proposed] The world owns its optional UI tree. An active actor owns its subtree's lifetime and holds handles into that tree. A shared wgpu backend encodes each interface into the specified target. For native output, associate each winit window ID with its destination, size, scale and focused interface. Define UI capture versus gameplay input before migrating interactive widgets. Share device resources across compatible surfaces. Verify two offscreen targets first, then two actual windows with independent focus and surface lifecycle.

[open] Agree which gameplay action opens the second native window, what should happen to its world on close, and which resolution to use if one world feeds differently sized views. A two-window demonstration can test the platform contract before choosing a player-facing feature. See the [staged plan](../world-render-passes/).

## 2026-11-24 — Fyrox updated to 1.0.1

At the author's request, all dependencies were updated, and Fyrox core, resource and sound moved from 0.36.2 to 1.0.1. The 0.36.2 source references above must be rechecked against `fyrox-ui` 1.0 before the integration experiment. The resource manager now keeps an in-memory UUID registry. See the update notes in [dependency cleanup](../dependency-and-build-cleanup/).


## 2026-11-24 — GPU texture path checked

The separate research task [GPU textures in Fyrox UI](../fyrox-ui-gpu-textures/) analyzed `fyrox-ui` 1.0.1 and ran an isolated wgpu probe outside the repository. In 1.0.1, `UserInterface::update` fills the public `drawing_context` instead of `draw` returning a borrowed context. An `Image` with `TextureResource::new_render_target` displayed a texture produced only on the GPU, clipped next to text, through a key-to-view registry. Content updates and target recreation did not copy pixels through the CPU. The image-to-texture part of the first experiment proposed above is covered. Gradients, clipping geometry, sRGB handling and the render-thread handoff are still open.

## 2026-11-28 — Checks carried over from the world renderer review

[accepted] Trace these four cases across the producer, world publication and widget backend during migration. Fix a defect at the layer that owns it if it persists with Fyrox.

- **World image aspect ratio.** The current widget uses its stock image dimensions or a 1×1 fallback. Switching to a resized world view refreshes the binding alone. Display a 16:9 child in a height-constrained image, change the child's aspect ratio while paused, then resume it. Check the layout against the dimensions of the actual sampled output both before and after the new generation arrives.
- **HUD preparation cost.** A newly ready scanner plane or one inserted widget currently causes the simulation thread to prepare all images and bars again, allocating their uniform buffers and bind groups. The report did not measure tick latency. Trace allocations and verify an unrelated existing widget retains its GPU resources when one producer or widget changes.
- **Headless HUD state.** CTF opacity updates lazily create widgets and parents, including in worlds without a renderer. Define the observable widget hierarchy with the [headless caller contract](../headless-caller-contract/). Exercise hierarchy queries and scanner messages with rendering disabled.
- **Scanner fade.** Overlapping marks can sum to alpha 2. The current sRGB RGBA8 target clamps it to 1 before the widget multiplies by 0.5, yielding 0.5 where the original shader could yield 1. Compare overlapping marks during fade and agree on the intended result. Check both the scanner output format and the compositor's opacity arithmetic.

## 2026-11-28 — Architecture fit and caller contract

Investigated Slice `70f9a69` and locally installed `fyrox-ui` 1.0.1. The author requested design and agreement before migration. The earlier Vulkan probe established texture sampling. Two new standalone CPU probes exercised layout, ownership and draw-data handoff on Linux. Neither was a client run.

### Scanner and HUD ownership

Today `WScanner::attach_displays` returns early when `WorldContext::render` is absent. In a rendered world it creates ZX and ZW producers and binds each to two team images. In either mode `process_w_scanner` advances the scan, sends `ScannerTurnedOn`, queries physics and updates enemy projections, then writes the reload bar. The projections participate in aiming. A blanket early return there would change play. Meanwhile `make_hud_transparency_as_death_screen_effect` touches individual images, and `UISystem::get_mut_ui_element` creates them and their parents. The tutorial toggles stored visibility; the window handler reads it for Y/H. The session controller reads opacity back to advance a fade.

[proposed] The world owns the UI and its handles' namespace. The actor owns the lifetime of its HUD subtree, including the scanner's two production handles. A widget stores a non-owning image reference. Other actors can hold non-owning handles or send the HUD owner messages, e.g. the session controller supplies score and connection status. Scope handles to the world instance and generation so a stale handle cannot select a replacement actor's widget. Actor ID changes and displacements must preserve an existing subtree. Dropping the actor or replacing its world retires its subtree and producers. Apply retirements before subsequent observable hierarchy reads and before publishing the next draw packet.

[superseded] The earlier subset proposal was to expose the hierarchy explicitly created for gameplay, the parent/children relation, local visibility and any other properties the caller actually needs to read back. Writes to a contracted property are visible to the next read in the same tick, before layout or rendering. For the first HUD, treat tutorial visibility as queryable and keep scanner charge, team and enemy contacts in their existing gameplay owners. Move visual-only fade, blinking and artwork into the graphical HUD. Construct decorative Fyrox nodes through a presentation builder invoked only when that world has a graphical UI. This keeps Fyrox available for custom widgets without having to reproduce its arbitrary widget API in a headless session.

Historical caller sketch for the subset proposal:

```rust
// Activation of the player in either mode.
let scanner = world.ui.add_group(hud.root());
let left = world.ui.add_image(scanner.handle());
let zx = world.create_dynamic_texture(ScannerPlane::Zx, size, resources);
world.ui.set_image(left, zx.image())?;
// The player retains scanner and zx. The right plane follows the same path.
assert_eq!(world.ui.parent(left), Some(scanner.handle()));
```

In this example the registered group and image cost a small record each in both modes. Dropping the group invalidates both handles. The four team-specific visual bindings may share the two logical sources. A headless session validates world ownership and records the image assignment without requesting a shader, spawning a preparation task, reading a font/PNG, creating a Fyrox node, sorting, laying out or drawing. Allocate the logical store on first use. Headless state scales with queryable nodes, independently of the number of decorative widgets. Put any output-only computation inside the graphical update so that evaluating setter arguments doesn't do the work on the caller's tick. A render-paused graphical world still processes input, logical changes and retirement.

[superseded] The scope of headless hierarchy queries was open at this point. Promising access to every Fyrox descendant, computed rectangle or animated opacity would materially change the per-session cost. If gameplay needs the current fade opacity, retain that value and advance it in both modes. A logical source can be assigned immediately; a headless request for GPU readiness must complete with an explicit “no presentation” outcome. Preserve graphical pending, success and failure. Keep generic audio/resource policy in the [headless caller task](../headless-caller-contract/). Allocate world identity independently of GPU registration for logical keys; enforce local ownership and the existing inter-world sampling order when resolving a rendered output.

### Single-world rendering and resize

[proposed] The simulation/event-loop thread owns each graphical `UserInterface`, dispatches input and drains widget messages. The render thread owns GPU buffers, texture bindings and encoding. In 1.0.1 `update` calls layout, widget updates and draw collection each time, even when individual nodes' drawing can be reused. Publish at a world tick boundary; avoid rebuilding a packet for an idle interface where no input, animation, resource or size change needs an update. Run interactive UI updates independently of the world's render cadence.

CPU probe: built a 40×40 image in a 100×100 canvas, called `update`, extracted `RenderData` with `DrawingContext::copy_render_data_and_clear` and moved it to a Rust thread. The reader received one command. Hit testing at (10,10) still selected the image after extraction. Dropping the last `RcUiNodeHandle` for the canvas left the child live until `poll_message_queue` drained the removal, then both handles were invalid. This provides a graphical cleanup primitive and shows why queued removal alone cannot guarantee an immediate logical query.

[proposed] Keep at most one pending complete HUD packet per rendered world plus the one being drawn. A newer publication supersedes unconsumed data. Recycle vertex, index and command storage when the reader releases it. Publish the structural plan and corresponding image bindings coherently, so dropping intermediate packets cannot lose a texture or font-atlas change. Keep resource identities alive through encoding, cache GPU storage and bindings by source and generation, and upload dirty glyph pages before their first draw. Content changes in a scanner target reuse its view. Preserve command order, transforms, brushes, opacity, scissor and stencil clipping. Masked bars need the existing second texture, fill direction and bright edge; validate a HUD material for this case. The CPU handoff test does not verify GPU lifetime or color blending.

CPU resize probe: put an unconstrained Fyrox image on a canvas with `sync_with_texture_size` enabled. Switched an empty render-target resource from 160×90 to 90×160 via `ImageMessage::Texture`, drained messages and updated at 800×600. With aspect preservation off, desired size stayed 160×90 until explicit layout invalidation, then became 90×160. With `keep_aspect_ratio` on, the corresponding three results were 160×285, 160×285 and 90×51. The 1.0.1 image message invalidates visuals, and the measurement path multiplies width by width/height when computing height. A changing binding alone cannot implement the child-world aspect contract.

[proposed] Publish the completed source generation and its actual pixel size from the render slot. For a height-constrained world image compute width as height × source width / source height, update the image's size through the widget API and invalidate measurement on generation-size changes. Bind the matching generation for that layout; keep the previous completed view until the new dimensions have reached the consuming UI. Retired sources must disappear even if a cached packet still names them. Exercise a paused child, resume at a different aspect and observe both the parent pixels and the widget bounds.

### Playable stages and decisions

1. Exercise the HUD backend offscreen with a static image, text, nonrectangular clipping, gradients, a masked bar and a live scanner image. Check sRGB, order and alpha, recycled packets under a slow consumer, and that one widget change reuses unrelated GPU resources. Compare overlapping marks halfway through a fade, where the old shader could give alpha 1 and the current target gives 0.5. [open] Agree on the intended appearance before changing the producer format.
2. Migrate the scanner and then the remaining HUD in playable steps, using one compositor per widget. Compare the CTF and retained alternate-player HUDs at normal and reduced scene resolution. Compare scanner messages, hierarchy reads, same-tick visibility and subtree removal in headless and graphical worlds; count nodes, asset reads, layout/draw calls and producer tasks across multiple headless worlds. Exercise root replacement and a parent sampling a slower nested world.
3. Native windows require a local change to presentation. Currently `MainLoop::window_event` ignores the window ID and any close exits; `RenderLoop::render_frame` acquires its sole surface before encoding worlds. Route each `WindowId` to a UI/output, physical size, DPI, focus and surface state. Translate pointer coordinates into that UI's coordinate space once; route raw device motion only to the focused, captured gameplay window. Let interactive UI consume events before forwarding unhandled gameplay input; keep passive HUDs transparent to play. Encode a shared world once per due frame and present to each available surface independently. A lost, minimized or closed secondary surface must allow the primary to continue. Recreate surfaces on the event-loop thread and select a compatible presentation pipeline per surface format.

[superseded] The proposal for the third stage was to demonstrate the second window with a separate world/UI and an explicit demonstration owner that releases it on close. For one world mirrored to two windows it proposed one configured world resolution and scaling the finished image per window. The one-window decision below supersedes this stage and the window questions from 2026-11-24.

## 2026-11-28 — One window, actor-built widgets and optional measurements

[accepted] The game uses one native window. Fyrox 1.0.1 takes a UI size in `UserInterface::new` and receives translated events through `process_os_event`. Independent world UIs render offscreen and can be composited into the same window. The author removed native multi-window support from this migration and requested an architecture note. A separate task would need a gameplay use case.

[accepted] Actors build concrete widgets with Fyrox builders and keep handles to the subtrees they own. Request static texture assets through the shared resource loader, and assign scanner producer images to ordinary image widgets. Migrate all existing player variants and other HUD owners. The engine supplies the node pool, rendering and image resolution. The temporary catalog of gameplay-specific widgets and PNGs is to be removed.

[accepted] The requested extent of a 256×256 scanner texture is 256×256 in both modes. A measured rectangle is in its world UI's coordinate system. Return `None` when the measurement or completed image is unavailable. A graphical child can legitimately have no first frame. The author approved this meaning and the working design for sizing a child image from the sampled generation. A CPU probe in Fyrox 1.0.1 laid out a 40×30 widget at (0,0) and a second widget of extent 0×0 on an 800×600 canvas. Both zeros were valid graphical results. Using missing dimensions in aspect calculations would additionally divide by zero.

[superseded] The following question was settled in favour of the full node pool. A native Fyrox node handle addresses a slot in a particular graphical UI's pool. The graphical builder can run only when that UI exists. Determine whether gameplay also needs public parent/child traversal in headless sessions. Such traversal requires storing the declared relationships independently of rendered nodes; limiting queries to the actor's gameplay state permits skipping that storage.

### First implementation steps

- `ResourceLoader` now supplies a native Fyrox `TextureResource` for catalog or disk PNGs. The blocking decoder produces a 2D RGBA8 texture with its actual size. The resource regression feeds the shared handle to a real `ImageBuilder`, checks its measured size and verifies zero cache entries and preparation dependencies for a headless media request. A disk fixture checks exact RGBA values and the source path in a malformed-PNG error.
- `World::output_info()` reports the extent and generation of the last world target submitted for drawing. Before first submission it returns `None`. The render thread publishes one coherent pair after queue submission, and only for new target generations. The offscreen regression queries a child drawing every second frame, checks 16×12 across a paused resize, then 24×16 after resuming. GPU queue ordering makes the output usable by subsequent draws without synchronously waiting for GPU completion. Connecting this publication to Fyrox image layout is part of the widget migration.

Verification on Linux, uncommitted changes over `70f9a69`: workspace bin check and release build passed. The client test run excluding socket tests passed 34 tests. The separate ignored offscreen regression passed on Vulkan llvmpipe. The headless release client reached engine readiness with the CTF map. The windowed run could not open the X display. The full workspace test run stopped at the vendored Matchbox tests because the sandbox denied local socket binding. Windows GNU checking stopped at the uncached `clipboard-win` dependency and crates.io was unreachable. These checks cover the resource loader and output publication; the running game still renders the legacy HUD.

## 2026-11-28 — Same Fyrox widget tree in both modes

[accepted] The author requires full actor-facing widget functionality in headless worlds. Each live world creates its Fyrox pool on first use. Actors build and inspect every node in their subtrees using Fyrox itself. A prepared actor may request assets in its constructor and attach its widgets in `on_added_to_world`, once the destination pool is known. Handles belong to that world's pool for their entire lifetime. The cost of those nodes is part of running the actor. This supersedes the graphical-only builder and the proposal to maintain only a subset of HUD properties in headless.

For example, the same scanner activation in either mode can use the following Fyrox calls, with `ui` borrowed from its world and `zx` the source identity for its ZX plane:

```rust
let ctx = &mut ui.build_ctx();
let left = ImageBuilder::new(WidgetBuilder::new()).with_texture(zx).build(ctx);
let panel = CanvasBuilder::new(WidgetBuilder::new().with_child(left)).build(ctx);
let owner = RcUiNodeHandle::new(panel, ui.sender());
assert_eq!(ui[left].parent(), panel.to_base::<fyrox_ui::UiNode>());
assert_eq!(ui[panel].children(), &[left.to_base::<fyrox_ui::UiNode>()]);
```

The scanner retains the owner, the image handle and the producer. Headless binding must preserve the assigned source identity so that two widgets can refer to the same plane. Its requested size is known in both modes. The optional actual extent describes a submitted image. The existing early return in scanner attachment and the PNG loader's `load_media` result alone do not meet this final image-assignment contract.

**CPU probe.** Ran the same native `CanvasBuilder` and `ImageBuilder` subtree on Linux with `DISPLAY` and `WAYLAND_DISPLAY` unset. Both runs verified parent and child handles, sent `DesiredPosition(3,5)` and visibility changes, drained routed messages and read the resulting widget properties. Dropping the last owning handle and draining its removal invalidated both nodes. One run collected draw commands; the other performed all these operations with an empty drawing context. This was an isolated Fyrox 1.0.1 probe, outside the game.

**Execution constraint.** A second probe hid the parent. After message dispatch its local visibility was false while the child's cached global visibility was still true. Fyrox's layout-event processing propagated the change. That queue also sorts children after a z-index change. Both results can be observed by actors. A headless pump that only drains widget messages loses these semantics and can accumulate layout invalidations. Conversely, the stock `UserInterface::update` performs layout, calls subscribed widgets' `update`, and collects draw data. Its public `UiUpdateSwitches` does not disable that last step. The stock constructor also attempts to initialize an OS clipboard. [Fyrox UI 1.0.1 source](https://docs.rs/crate/fyrox-ui/1.0.1/source/src/lib.rs)

[proposed] Use the same world simulation points for message dispatch, derived state and observable widget callbacks. State set via `ui.send` is observable after dispatch in both modes. Provide an explicit boundary inside Fyrox for the headless pump if the public API cannot execute these updates independently of drawing. Keep invalidations bounded, including for custom controls, and skip platform clipboard access, output-only assets, draw collection, render packets and GPU work in headless. Preserve child order wherever `children()` exposes it. Only perform geometry work required for observable behavior. The agreed external query for actual presentation bounds may return `None`; cached numeric fields of a raw Fyrox node do not establish a presented rectangle.

## 2026-11-30 — CTF tutorial and demo controls

[accepted] The CTF player constructs the tutorial's real Fyrox subtree on attachment. The same PNG handle can be assigned and observed in headless sessions. An explicit pixel request promotes that identity to a loading resource. The 16:9 artwork fills the viewport height and crops equally at the sides. Visible changes and removal are dispatched after the actor/message/physics phases in both modes.

The local Fyrox 1.0.1 changes preserve widget update callbacks, routed messages, inherited visibility and observable sibling order. The dedicated headless constructor skips the native clipboard and font decoding. The graphical backend exchanges complete draw buffers through the render slot's one-packet mailbox and uploads an RGBA8 image on first visible use. A pause may replace a pending packet. Each render slot retains its draw buffers and vertex buffer. Worlds on the same device share the image pipeline and cache of uploaded PNGs. A weak source reference lets the render thread discard an upload after resource expiry. The initial pass implements textured triangles, solid tint, opacity and rectangular scissoring. Fonts, gradients, stencil clips, masks and producer-backed images are outstanding.

[accepted] The author assigned host hotkeys to a demo actor and requested exit on Escape. The map opts into `CtfSettingsController`. The input system retains ordered physical button events for the tick so a press and release between ticks survive. I/O and P react to the initial press. J/K and N/M preserve the previous press, repeat and release adjustments and save on release. Enter and left click request cursor capture. Y/H ask the player that owns the tutorial to open its link. The engine executes root-world requests and leaves nested-world requests to their owner. The fullscreen toggle was removed. Other maps can select their own input policy.


Verification on Linux with the uncommitted tree based on `70f9a69`: the release workspace build and all client-bin checks passed. The client suite excluding local-network tests passed 37 tests, and the protocol suite passed 3. The real CTF player regression traversed and removed its headless tutorial, observed the unloaded image identity and dispatched a short H press. A separate control regression compared ordered messages, update counts, z-index, geometry availability and subtree removal across graphical and headless Fyrox pools. Injecting CTF settings input through a full engine tick checked scale, shadows, sensitivity, audio gain and Escape. The Vulkan llvmpipe offscreen test toggled the CTF tutorial, compared a sampled RGBA pixel with a reference and recovered the original blue pixel on hide. A headless release launch reached engine readiness. The native window launch stopped at XOpenDisplay, Matchbox's 12 socket tests failed at local bind with EPERM, and offline Windows GNU checking lacked `clipboard-win 5.4.3`.

## 2026-11-30 — Full actor HUD migration

[accepted] The author approved one native window, the full native Fyrox tree in headless sessions, and optional computed results. The stock 1.0.1 interface ties logical updates to layout and initializes clipboard and default font resources; its image measurement also needed a resize fix. The published crate was available. The local source keeps those changes reviewable and preserves upstream notices. The game continues to use the registry versions of the other Fyrox crates.

[accepted] All existing game elements now belong to actors. The player builds a proportional scanner frame with two producer handles, team images, arrows, masks and bars. A single ZX image is shared by both left displays; ZW is shared by both right displays. Each producer has a distinct identity, including headless. A newly attached player requests the current HUD state so it can join a running match. The session controller supplies score and each flag supplies its current visibility, then publishes subsequent changes through the messenger. The UI engine only handles ordinary draw commands, widgets and images. Render-thread draws snapshot masked-fill parameters with geometry, cache font atlas pages and a per-world vertex buffer, and resolve live producer bindings against the current slot.

[accepted] Window input goes through the active root UI. Passive game artwork is excluded from picking. The gameplay recipient of a press receives its releases and repeats across focus changes. Worlds dispatch native notifications just before actors tick. Focus loss resets native capture and held window inputs. This path permits an actor to add a button and observe its click without changes in the host event loop.

[accepted] A child publishes its submitted extent and generation. A stock height-constrained image recomputes width from the source aspect. An extent-tagged draw can keep a previously sampled compatible view while the parent's layout catches up. Removal invalidates even a cached view. Fixed-size scanner images can sample on the producer's first due frame. Both worlds share the one native presentation window.

[open] The migration retains the existing RGBA8 scanner output. Overlapping marks saturate before the widget applies opacity. Half opacity thus displays a fully covered texel at 50%. An artistic change to this fade would require a separate decision.

### Verification on Linux

Uncommitted working tree based on `70f9a69`. Compared CTF offscreen frames at 160×120 on Vulkan llvmpipe against the captures from the [world pass review](../world-render-passes/). At native scene scale the active scanner frame matched the previous world renderer in all 19,200 pixels. At 0.5 scene scale ten pixels differed from the earlier CTF reference, six by more than three channel levels. The central scene region matched. These captures cover the initial HUD and the scanner ring.

The offscreen regression uses the real player and texture loaders, toggles the tutorial, reads back text from a glyph atlas, verifies both sides of a triangular stencil clip and samples an interpolated gradient. The parent first retains an 8×6 image during a paused child resize, then measures and draws it at 9×6 after resumption; dropping the child restores the parent scene. Two coincident scanner contacts at half opacity produce approximately [188, 0, 188, 255] over blue in the sRGB output. A slow-consumer check publishes two opacity changes before encoding, verifies the latest value and compares the retained GPU vertex buffer and unrelated image binding.

The headless CTF test walks the actor's tutorial and scanner hierarchy, checks the unloaded PNG, shared 256×256 plane identities, score delivery and independent session/player lifetimes. A real Fyrox button receives a click at scaled physical coordinates. An input regression checks ownership of press and release across focus changes.

The locked offline release workspace build and native workspace bins check passed without compiler warnings. The client suite passed 38 tests with the nine local-network tests filtered out. The protocol suite passed three tests. The adapter-dependent Vulkan regression ran separately and passed. The headless release client reached `engine: ready` before the timed stop. The full workspace run attempted all targets. Local socket binds returned EPERM in the nine client network tests (run by each client bin) and 24 Matchbox integration tests. Native window startup reached `XOpenDisplayFailed` in this environment. The offline Windows GNU bins check could not fetch `clipboard-win 5.4.3`. Interactive window review and Windows validation remain outstanding.

## 2026-11-30 — Review of the uncommitted integration

Standalone CPU probes exercised the vendored library used by the Linux client. The following cases remain open.

- [open] Sending `WidgetMessage::Text("abc")` to an empty `TextBox` yielded `abc` in a graphical interface and `cba` in headless. Each headless insertion attempted font measurement, logged the unloaded font and fell back to character index zero. Preserve editing order independently of screen geometry.
- [open] Pressing the mouse outside a button, moving onto it and releasing generated a `ButtonMessage::Click`. The engine forwards the release to Fyrox before checking gameplay ownership. Route the entire press sequence to its original recipient.
- [open] Sending `WidgetMessage::Opacity(Some(0.25))` to a canvas with an image changed the canvas property while the image draw command retained opacity 1.0. Explicitly invalidating the image produced 0.25. Cached descendant draws must reflect changes to inherited opacity.
- [open] Starting a drag on an image increased the live node count from two to three. Losing window focus and draining messages left three nodes. The focus handler drops the drag preview handle before removing the preview subtree.
- [open] The session HUD hides and immediately shows the same network title on successive ticks. Applying that sequence to a stationary visible image set `need_render` on every update. Leaving visibility alone kept it false. Update visibility when the title or its intended visibility changes.

The release workspace build, native bins check, headless startup and separate software Vulkan regression passed on the working tree over `70f9a69`. The workspace run passed 38 tests per client bin and three protocol tests. Local socket restrictions blocked nine tests per client bin and 24 Matchbox tests. Native window startup failed at XOpenDisplay, and offline Windows GNU checking lacked `clipboard-win 5.4.3`.

### 2026-11-30 — Fixes following the five review findings

- Text boxes maintain Unicode character ranges for editing without requiring a measured font. The regression sends the same Fyrox messages to both modes and checks insertion, selection replacement, deletion and moving across a hard line break. The headless font stays unloaded.
- InputSystem records the recipient of the first physical press. Repeats and releases consult that record before dispatch. Background mouse presses still reach raw-event subscribers so popups can dismiss themselves. A button regression routes physical events through both systems and counts UI clicks and gameplay edges.
- A cached widget draw records the effective opacity and enabled state used to generate it. When either changes, children inherit the new value through nested containers. A child's explicit opacity still overrides its parent's value. The regression inspects the native image command after each transition.
- Focus loss removes the drag preview while its handle is still available. The regression drags a widget with a child, drains notifications after cancellation and checks the original tree and absence of a drop notification.
- NetSession owns the currently visible status as an optional HUD part and updates visibility only on transitions. A graphical OnChanges regression checks transitions between the connected titles and the offline prompt, including ticks with the prompt hidden.

Verified on Linux in the uncommitted tree over `70f9a69`. The locked offline release workspace build and native bins check passed without compiler warnings. All five regression scenarios passed in each client bin (42 tests passed per bin). The text regression exercised all three wrap modes. The input regression also verified popup dismissal and an unmatched release over the button after focus loss. Three protocol tests passed. The separate offscreen Vulkan test on llvmpipe passed, including the scanner and resized child world. The headless release client reached `engine: ready`. The sandbox denied local socket binds in nine client tests per bin and 24 Matchbox tests. The native window launch reported `XOpenDisplayFailed`. The Windows GNU offline check lacked `clipboard-win 5.4.3`. The integration awaits author review.

## 2026-12-02 — Input routing review of 9f787f6

[proposed] The author wants actor-owned worlds to receive interactive UI input when their output is presented in another world. Collect ordered input once per engine tick. A presentation owner can map a pointer into a child UI and route events before gameplay reads that tick. Keep the recipient of a physical press through repeat, release or cancellation. Derive gameplay actions after routing. A single capture bit on Jump would conflate Space consumed by a text box with a gamepad South press that still belongs to gameplay.

[open] Decide whether interaction with a child blocks the corresponding parent gameplay input. Exclusive routing requires choosing the destination before parent actors tick. A child first invoked by an actor during its tick cannot retroactively consume an earlier actor's shot. A Fyrox image can provide widget-local coordinates and texture UVs. Picking geometry and its UVs belongs with [in-world 4D screens](../in-world-4d-screens/).

## 2026-12-02 — Optional world systems and owner-supplied input

[proposed] The author reconsidered the cost of requiring every headless actor to be able to build and query a Fyrox tree. A graphical host with a silent tutorial view and a simulation-only local server needs different choices for instances of the same level. The new task follows the consequences through actor activation, map preparation, sound ownership and input routing for embedded worlds. The existing integration remains under review. [World systems and input](../world-systems-and-input/) · [Earlier headless caller contract](../headless-caller-contract/)

## 2026-12-03 — Граница отката локальных изменений Fyrox

[accepted] Автор снял требование строить дерево без графики. Первый этап после согласования API — убрать создание такого UI в игре и вернуть headless-изменения в vendored Fyrox к поведению 1.0.1. Оконная интеграция всё ещё проходит ревью. [Необязательный UI](../world-systems-and-input/world-construction/optional-world-ui/)

Сравнение каталогов src в рабочем дереве на 9f787f6 и в локальной копии опубликованного крейта 1.0.1 выявило восемь изменённых файлов. В lib.rs уходят new_headless, поле режима, обход инициализации clipboard/шрифта и особый цикл update/layout. В build.rs исчезает has_presentation, в font/mod.rs проверяется надобность вынесенного UUID. В image.rs и text_box.rs есть потребители has_presentation. Их оконные ветки нужны и после удаления проверки. [Локальный NOTICE](../../../vendor/fyrox-ui/NOTICE)

[proposed] Проверять по поведению каждого изменения. Для lib.rs/widget.rs сохранить регрессии OnChanges, наследования opacity/enabled, фонового клика и потери фокуса с удалением drag preview. Для image.rs/draw.rs проверить пропорции и смену размера изображения дочернего мира до и после layout. В formatted_text.rs/text_box.rs переплетены учёт Unicode и строк, обработка выделения и путь без метрик шрифта. Отдельно воспроизвести оконное редактирование, в том числе с ещё не готовым шрифтом, перед выбором исправлений. Изменения публичного API вроде keyboard_focus, measured_bounds и метаданных draw-команды сами по себе не являются исправлениями upstream. Проверить их оконных потребителей, перенести в интеграцию игры, где это возможно, и отдельно предъявить автору остаток, если без него теряется оконное поведение. Обновить NOTICE по фактическому diff. [Проверки виджетов](../../../src/engine/world/ui/tests.rs) · [Внеэкранный рендер](../../../src/engine/shared_systems/render/render_scheduler/tests.rs)

## 2026-12-03 — Ревью продолжается в рефакторинге миров

[accepted] Текущая интеграция служит работающей базой для сравнения. Дальнейшую работу ведёт [родительская задача](../world-systems-and-input/), первым реализуется [создание изолированного мира](../world-systems-and-input/world-construction/). При подтверждённом автором закрытии общего рефакторинга закрыть также ревью интеграции и записать итог здесь.

## 2026-12-03 — Graphical regressions after world construction

The migration removed the headless widget tree and its vendor patches. The native CTF widget assertions now run on a graphical child. The same scanner scenario checks contacts and outgoing messages on a graphical world and a simulation-only world. A graphical Unicode regression reproduced the empty-layout failure when the upstream text mapping was restored. The guard and the other graphical differences are recorded in [the UI stage](../world-systems-and-input/world-construction/optional-world-ui/) and the [vendor notice](../../../vendor/fyrox-ui/NOTICE). Overall acceptance remains with the [parent review](../world-systems-and-input/).

## 2026-12-03 — Pending fonts in a graphical editor

A graphical TextBox on 7ef0538 reversed Cyrillic input while its font was loading. The patch preserves logical character ranges until glyphs can be measured and remaps the caret and selection after wrapping. The [optional UI review](../world-systems-and-input/world-construction/optional-world-ui/) records the reproduction, fix and regression. The overall integration awaits author review.

## 2026-12-04 — Закрытие ревью

[accepted] Автор подтвердил, что ревью интеграции Fyrox UI завершилось 3 декабря. Дальнейшие архитектурные задачи учитываются в [задаче систем мира](../world-systems-and-input/).
