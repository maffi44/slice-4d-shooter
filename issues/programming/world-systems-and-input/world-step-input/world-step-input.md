# Supply ordered input to each world simulation step

- **Status:** Closed
- **Priority:** High
- **Created:** 2026-12-02
- **Closed:** 2026-12-04
- **Resolution:** Done
- **Context:** [WorldInput и сырой ввод хоста](world-step-input-context.md)
- **Parent:** [Parent task](../)
- **Design context:** [World systems and owner-supplied input](../)

**Approved design:** [Согласованная архитектура для реализации](world-step-input-context.md#согласованная-архитектура-для-реализации).

## Accepted caller contract, 2026-12-04

[accepted] Shared input collects an ordered, read-only raw event batch for the host tick. Engine and actors can read it repeatedly to drive any worlds they own. Each world starts with a disabled logical cursor and neutral local state. Its owner supplies input before the single `simulate(shared)` entry. A step processes supplied changes once. An empty step preserves absolute values and holds.

[accepted] The owner independently selects raw events for action bindings and for UI, and can write actions or the logical cursor directly. The cursor has a mode, normalized position and ordered button changes even with an empty action schema. Gameplay actors decide how cursor mode, UI focus or a ray hit affect their behavior. Fyrox receives ordered UI input through the world input system. A physical press may reach both gameplay and UI.

[accepted] At feed time select All, WithoutPointer or OnlyPointer from the borrowed raw batch. Feed Fyrox at step start. Preserve order within each submitted sequence. A screen owner can submit a synthetic pointer sequence first, then the remaining events via WithoutPointer. The root normally submits All in original order. See the context for focus, modifiers and cancellation at a source change.

[accepted] Disabling the logical cursor cancels its active gesture and preserves keyboard focus. Expose pressed/just_pressed/just_released for common actor queries and a borrowed ordered button-event slice for actors that act on every occurrence. Button events are Pressed and Released. Forced loss of the last held source emits one Released. Gameplay ignores OS key repeats. All CTF controls, including settings, use local actions.

[accepted] Actors select the cursor mode for their own world with the local `SetCursorEnabled(bool)` command. Menu startup commands precede the first input batch. The focused window mirrors the root’s requested mode. Alt+Tab releases the physical mouse and restores the root mode on return.

**Done when** two worlds can interpret the same shared batch independently, a third can step with neutral input, and a UI-only screen accepts a synthetic click and real text in order. Verify CTF shortcuts, held state, substeps, focus loss, root replacement and the [short-press and multiple-binding cases](../../input-button-state/). [Bindings](world-action-bindings/) · [Embedded worlds](embedded-world-input/)

## Accepted implementation

The CTF root feeds the host batch, actors resolve typed IDs before attachment, and each world consumes only its submitted input. The CPU regressions exercise CTF settings, independent worlds, routed text and pointer cancellation. The Vulkan regression exercises a fixed-camera child and a resized, cropped presentation. See the dated implementation and verification log in the [context](world-step-input-context.md).
