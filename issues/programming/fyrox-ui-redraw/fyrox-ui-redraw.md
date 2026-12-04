# Investigate Fyrox UI redraws and widget tree updates

- **Status:** Open — research pending
- **Priority:** Normal
- **Complexity:** Moderate
- **Created:** 2026-12-03

## Caller question

A HUD actor creates a label once and blinks it while the surrounding HUD stays still. What happens when it toggles visibility, alternates opacity between zero and one, or removes and recreates the label? Establish what each operation means for the actor and how much work it triggers in the project's vendored Fyrox UI and wgpu renderer. [Fyrox UI integration and earlier visibility and opacity regressions](../fyrox-ui/)

The current world UI calls `ui.update` and checks `need_render` before publishing a HUD packet. When the render thread prepares HUD vertices, it multiplies vertex alpha by the draw command's opacity on the CPU and uploads the prepared vertex slice with `Queue::write_buffer`. These code paths identify where to measure how often a blink reaches each stage. [World UI update](../../../src/engine/world/ui.rs) · [HUD renderer](../../../src/engine/shared_systems/render/fyrox_hud.rs)

## Investigation

1. Run a graphical HUD at rest, then repeat the three operations above at the same blink rate with the same label and unchanged siblings. Include sending the current value again. Record the revision, observation interval, ticks, rendered frames and number of transitions so that work per tick, frame and transition can be compared.
2. Trace each case from the widget message through the frame that shows the change. Count hierarchy edits, layout passes and nodes actually measured or arranged, redraw requests, draw-cache rebuilds, HUD packet publications, and GPU buffer writes and bytes. Record whether work touches the label, its subtree or unrelated widgets. Distinguish drawing a frame with existing buffers from collecting fresh geometry.
3. Write a caller contract for adding/removing a widget, hiding/showing it and changing its opacity. For each, state what happens to the handle and descendants, layout space, hit testing and keyboard focus, and when the result becomes visible. Check the effect of changing a parent as well as the label itself.

## Result and optimization decision

[open] Report the counts alongside the contract. Confirm or refute whether only structural edits rebuild the hierarchy and whether a blink also rebuilds layout or draw data. Identify the lowest-cost operation that preserves the label's intended layout and input behavior.

[proposed] If opacity changes cause material work on unrelated geometry, evaluate retaining that geometry and sending only the changed opacity through the wgpu queue to a GPU buffer the shader reads. Compare CPU work and upload volume with the measured baseline, and account for inherited opacity and multiple changes before one frame. Record whether the measurements justify an implementation and agree on the contract with the author before changing the renderer.
