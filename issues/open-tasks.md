# Open tasks

Sorted by priority, then status group (awaiting review → decision pending → not implemented → backlog), then creation date. Jump to [tasks by complexity](#by-complexity). Rules: [issue README](README.md). Closed tasks: [closed-tasks.md](closed-tasks.md).

## Programming

| Task | Priority | Complexity | Status | Created | Review |
|---|---|---|---|---|---|
| [Define actor tick phases within a world](programming/world-systems-and-input/actor-tick-priority/) | High | Moderate | Open — design pending | 2026-12-02 | — |
| [Let the world owner select presentation systems and supply input](programming/world-systems-and-input/) | High | Very complex | Open — design pending | 2026-12-02 | — |
| [Run the headless engine in its own binary](programming/world-systems-and-input/headless-engine-binary/) | High | Complex | Open — design pending | 2026-12-03 | — |
| [Design the player actor architecture](programming/player-actor-architecture/) | High | Very complex | Open — design pending | 2026-12-04 | — |
| [In-world 4D screens](programming/in-world-4d-screens/) | High | Very complex | Backlog — design pending | 2026-11-12 | — |
| [Global allocator: keep, replace or remove?](programming/global-allocator/) | Normal | Moderate | Open — decision or implementation pending | 2026-11-13 | 12 |
| [Engine tick scheduling](programming/engine-tick-rate/) | Normal | Moderate | Open — decision or implementation pending | 2026-11-13 | — |
| [Do not silently ignore panics in background threads and tasks](programming/unobserved-panics/) | Normal | Complex | Open — decision or implementation pending | 2026-11-20 | — |
| [Research surface presentation, frame pacing and graphics menu settings](programming/vsync-research/) | Normal | Complex | Open — research pending | 2026-11-20 | — |
| [Define delivery of pending requests when replacing the root world](programming/root-replacement-mailbox/) | Normal | Moderate | Open — design pending | 2026-11-20 | — |
| [Discover bundled destination maps from level JSON](programming/discover-linked-maps/) | Normal | Moderate | Open — design pending | 2026-11-24 | — |
| [Clarify engine names and code layout](programming/engine-code-style/) | Normal | Moderate | Open — design pending | 2026-11-28 | — |
| [Confine headless mode to engine startup](programming/headless-caller-contract/) | Normal | Complex | Open — design pending | 2026-11-28 | — |
| [Investigate Fyrox UI redraws and widget tree updates](programming/fyrox-ui-redraw/) | Normal | Moderate | Open — research pending | 2026-12-03 | — |
| [Frame server TCP messages and bound reads](programming/server-tcp-framing/) | Normal | Complex | Open — not implemented | 2026-11-16 | 7 |
| [Separate real elapsed time and simulation time if needed](programming/world-time-semantics/) | Normal | Moderate | Open — not implemented | 2026-11-16 | 9 |
| [Separate development CI from release deployment](programming/ci-validation-and-release/) | Normal | Complex | Open — not implemented | 2026-11-16 | 13 |
| [Split mixed responsibilities into logical submodules](programming/logical-module-splitting/) | Normal | Complex | Open — not implemented | 2026-11-16 | 15 |
| [Preserve user settings when the FPS field is invalid](programming/preserve-invalid-user-settings/) | Normal | Moderate | Open — not implemented | 2026-11-20 | — |
| [Wait for the next render deadline without a fixed sleep ceiling](programming/render-deadline-wait/) | Normal | Moderate | Open — not implemented | 2026-11-20 | — |
| [Authoritative server and transport](programming/network-authoritative-server-and-transport/) | Normal | Very complex | Backlog — design pending | 2026-11-12 | — |
| [Position a child world's audio at a screen](programming/world-systems-and-input/spatial-world-audio/) | Normal | Complex | Backlog — design pending | 2026-12-03 | — |
| [Customize the cursor drawn by each world](programming/world-cursor-appearance/) | Normal | Moderate | Backlog — design pending | 2026-12-04 | — |
| [Configure and save player action bindings](programming/user-action-bindings/) | Normal | Moderate | Backlog — design pending | 2026-12-04 | — |
| [Review the engine for cache-friendly memory layout](programming/cache-friendly-memory-layout/) | Long-term | Complex | Open — research pending | 2026-11-20 | — |
| [Server side of the engine: many cheap session instances](programming/server-engine/) | Long-term | Very complex | Open — design pending | 2026-11-20 | — |
| [GPU upload grouping and coherent data](programming/gpu-data-grouping/) | Long-term | Complex | Backlog — long-term | 2026-11-16 | 1 |
| [Protect GPU upload buffers from overflow](programming/gpu-buffer-overflow/) | Long-term | Moderate | Backlog — long-term | 2026-11-16 | 5 |
| [Interpolate actor state between simulation ticks for rendering](programming/render-frame-interpolation/) | Long-term | Complex | Backlog — long-term | 2026-11-20 | — |
| [Release held input when a physical window device disconnects](programming/window-device-disconnect/) | Long-term | Complex | Backlog — long-term | 2026-12-04 | — |

## By complexity

Estimates cover the work and verification described in each task. Within each group, higher-priority tasks appear first. See the [estimation scale](README.md#complexity-estimates).

### Very simple


### Simple


### Moderate

- [Define actor tick phases within a world](programming/world-systems-and-input/actor-tick-priority/)
- [Global allocator: keep, replace or remove?](programming/global-allocator/)
- [Engine tick scheduling](programming/engine-tick-rate/)
- [Define delivery of pending requests when replacing the root world](programming/root-replacement-mailbox/)
- [Discover bundled destination maps from level JSON](programming/discover-linked-maps/)
- [Clarify engine names and code layout](programming/engine-code-style/)
- [Investigate Fyrox UI redraws and widget tree updates](programming/fyrox-ui-redraw/)
- [Separate real elapsed time and simulation time if needed](programming/world-time-semantics/)
- [Preserve user settings when the FPS field is invalid](programming/preserve-invalid-user-settings/)
- [Wait for the next render deadline without a fixed sleep ceiling](programming/render-deadline-wait/)
- [Customize the cursor drawn by each world](programming/world-cursor-appearance/)
- [Configure and save player action bindings](programming/user-action-bindings/)
- [Protect GPU upload buffers from overflow](programming/gpu-buffer-overflow/)

### Complex

- [Run the headless engine in its own binary](programming/world-systems-and-input/headless-engine-binary/)
- [Do not silently ignore panics in background threads and tasks](programming/unobserved-panics/)
- [Research surface presentation, frame pacing and graphics menu settings](programming/vsync-research/)
- [Confine headless mode to engine startup](programming/headless-caller-contract/)
- [Frame server TCP messages and bound reads](programming/server-tcp-framing/)
- [Separate development CI from release deployment](programming/ci-validation-and-release/)
- [Split mixed responsibilities into logical submodules](programming/logical-module-splitting/)
- [Position a child world's audio at a screen](programming/world-systems-and-input/spatial-world-audio/)
- [Review the engine for cache-friendly memory layout](programming/cache-friendly-memory-layout/)
- [GPU upload grouping and coherent data](programming/gpu-data-grouping/)
- [Interpolate actor state between simulation ticks for rendering](programming/render-frame-interpolation/)
- [Release held input when a physical window device disconnects](programming/window-device-disconnect/)

### Very complex

- [Let the world owner select presentation systems and supply input](programming/world-systems-and-input/)
- [Design the player actor architecture](programming/player-actor-architecture/)
- [In-world 4D screens](programming/in-world-4d-screens/)
- [Authoritative server and transport](programming/network-authoritative-server-and-transport/)
- [Server side of the engine: many cheap session instances](programming/server-engine/)
