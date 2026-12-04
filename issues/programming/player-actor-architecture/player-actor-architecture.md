# Design the player actor architecture

- **Status:** Open — design pending
- **Priority:** High
- **Complexity:** Very complex
- **Created:** 2026-12-04
- **Context:** [Предложение автора об обработке ввода игроком](player-actor-architecture-context.md)

Design the gameplay code that runs inside the player actor. The author would like different game modes to share one actor implementation wherever their behavior agrees. Use the existing [MainPlayer](../../../src/actor/main_player.rs) and [Device](../../../src/actor/device.rs) as starting points.

## Design questions

- Which behavior and state are common to the player across modes? How does a mode describe what changes, and what would adding a second mode require?
- What counts as a player device, how is it described, and which state and actions belong to the device or to the player holding it?
- How should the player interpret movement, primary fire and other actions during play, in a menu and while interacting with an in-world screen? The [world input design](../world-systems-and-input/world-step-input/) supplies actions, cursor state and UI input. The player decides which gameplay actions to act on.

**Done when** the author agrees on the responsibilities of the player, modes and devices, and can trace three examples through the design: adding a mode that reuses player behavior, adding a device, and switching to text entry during a held device action and back to play. The examples should show what code or description changes and who owns the state at each step.
