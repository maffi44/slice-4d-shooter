# Closed tasks

Newest closure first. A task is listed here only after the author confirms its closure; resolutions are defined in the [issue README](README.md#closing-a-task). Open tasks: [open-tasks.md](open-tasks.md).

## Programming

| Task | Opened | Closed | Resolution |
|---|---|---|---|
| [Let the world owner select presentation systems and supply input](programming/world-systems-and-input/) | 2026-12-02 | 2026-12-08 | Done |
| [Run the headless engine in its own binary](programming/world-systems-and-input/headless-engine-binary/) | 2026-12-03 | 2026-12-08 | Done |
| [Define actor tick phases within a world](programming/world-systems-and-input/actor-tick-priority/) | 2026-12-02 | 2026-12-08 | Done |
| [Supply ordered input to each world simulation step](programming/world-systems-and-input/world-step-input/) | 2026-12-02 | 2026-12-04 | Done |
| [Select gameplay action bindings per world](programming/world-systems-and-input/world-step-input/world-action-bindings/) | 2026-12-02 | 2026-12-04 | Done |
| [Route pointer and keyboard input to an embedded world](programming/world-systems-and-input/world-step-input/embedded-world-input/) | 2026-12-02 | 2026-12-04 | Done |
| [Preserve short presses and multiple input bindings](programming/input-button-state/) | 2026-11-16 | 2026-12-04 | Done |
| [Construct isolated worlds with optional graphics and direct audio](programming/world-systems-and-input/world-construction/) | 2026-12-03 | 2026-12-03 | Done |
| [Run a world with or without its HUD](programming/world-systems-and-input/world-construction/optional-world-ui/) | 2026-12-02 | 2026-12-03 | Done |
| [Give each audible world its own listener and sources](programming/world-systems-and-input/world-construction/world-audio-ownership/) | 2026-12-02 | 2026-12-03 | Done |
| [Construct worlds with different systems from one loaded descriptor](programming/world-systems-and-input/world-construction/world-presentation-preparation/) | 2026-12-02 | 2026-12-03 | Done |
| [Integrate Fyrox UI for actor-owned world HUDs](programming/fyrox-ui/) | 2026-11-24 | 2026-12-03 | Done |
| [Render resources for worlds and dynamic UI textures](programming/render-resources/) | 2026-11-20 | 2026-11-28 | Done |
| [Schedule scene, texture and UI passes per world](programming/world-render-passes/) | 2026-11-24 | 2026-11-28 | Done |
| [Maps out of sync with the parser](programming/maps-out-of-sync-with-parser/) | 2026-11-16 | 2026-11-25 | Obsolete — affected maps archived by author decision |
| [Extract the shared network protocol into a workspace library](programming/shared-network-protocol/) | 2026-11-24 | 2026-11-24 | Done |
| [Clean dependencies and obsolete build configuration](programming/dependency-and-build-cleanup/) | 2026-11-16 | 2026-11-24 | Done |
| [Recover a lost presentation surface](programming/lost-render-surface/) | 2026-11-24 | 2026-11-24 | Done |
| [Bound the lifetime of runtime resource registry entries](programming/resource-registry-retention/) | 2026-11-24 | 2026-11-24 | Done — manual engine maintenance helper |
| [Research: show GPU-rendered wgpu textures in Fyrox UI without CPU copies](programming/fyrox-ui-gpu-textures/) | 2026-11-24 | 2026-11-24 | Done |
| [Unify typed resource requests across actors and engine startup](programming/unified-resource-requests/) | 2026-11-23 | 2026-11-24 | Done |
| [Generate the embedded asset catalog from Rust markers](programming/embedded-asset-catalog/) | 2026-11-23 | 2026-11-23 | Done |
| [Close connections when their owner is removed](programming/session-connection-lifetime/) | 2026-11-16 | 2026-11-23 | Done |
| [Keep the captured flag attached when its carrier changes ID](programming/flag-carrier-id-changes/) | 2026-11-20 | 2026-11-22 | Done |
| [Emit PlayerBeatLevel once per completed level](programming/single-level-completion-event/) | 2026-11-20 | 2026-11-22 | Done |
| [Resolve the root world's WorldFinished behavior](programming/root-world-finished/) | 2026-11-20 | 2026-11-22 | Done |
| [Skip sound source construction when playback is unavailable](programming/headless-sound-builder-allocation/) | 2026-11-20 | 2026-11-22 | Done |
| [Exclude the displaced actor's old ID from replacement candidates](programming/reserve-displaced-actor-id/) | 2026-11-20 | 2026-11-22 | Done |
| [Configurable target render frame rate](programming/render-frame-rate-setting/) | 2026-11-20 | 2026-11-20 | Done — commit `d7bcf17` |
| [Define and preserve message ordering](programming/message-ordering/) | 2026-11-16 | 2026-11-20 | Done — reviewed by the author |
| [Deliver broadcast messages by reference](programming/borrow-broadcast-messages/) | 2026-11-16 | 2026-11-20 | Done — reviewed by the author |
| [Preserve main_actor_id during actor ID collisions](programming/main-actor-id-collisions/) | 2026-11-16 | 2026-11-20 | Done — closed at the author's request without separate review |
| [Limit the render rate to the simulation rate](programming/render-rate-limit/) | 2026-11-20 | 2026-11-20 | Superseded — the 60 FPS cap felt worse in play; replaced by [configurable target render frame rate](programming/render-frame-rate-setting/) |
| [Prepare and validate worlds asynchronously](programming/async-world-preparation/) | 2026-11-16 | 2026-11-20 | Done — reviewed by the author; commit `858c5ae` |
| [Resource System](programming/resource-system/) | 2026-11-12 | 2026-11-20 | Done — reviewed by the author; commit `858c5ae` |
| [Responsive engine startup and MainLoop ownership](programming/nonblocking-engine-startup/) | 2026-11-16 | 2026-11-20 | Done — reviewed by the author; commit `76d73d9` |
| [OpenGL context contention during rendering](programming/opengl-context-contention/) | 2026-11-17 | 2026-11-20 | Done — OpenGL backend removed; reviewed by the author; commit `76d73d9` |
| [Engine refactoring: isolated, nestable worlds](programming/engine-refactoring-world-isolation/) | 2026-11-12 | 2026-11-16 | Done — accepted by the author; commit `caea9ec` |
