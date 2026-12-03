# Supply ordered input to each world simulation step

- **Status:** Open — design pending
- **Priority:** High
- **Complexity:** Complex
- **Created:** 2026-12-02
- **Context:** [WorldInput и сырой ввод хоста](world-step-input-context.md)
- **Parent:** [Parent task](../)
- **Design context:** [World systems and owner-supplied input](../)

[proposed] May start with the existing CTF action list, the current Fyrox UI and the current resource loader. Collect physical input on the host. The world owner supplies logical action changes and routes input to a child UI when needed. Agree on press ownership, cancellation, and empty input before changing callers. Preserve root shortcuts, text, repeats, gamepad axes and relative mouse motion.

**Caller example.** The owner feeds the root a physical press and ticks a child whose WorldInput is neutral. Only the root sees the press. The owner can later drive the same child with a synthetic event, without a window or widget coordinate conversion.

**Done when** actors including the CTF settings controller read their world's input, UI notifications and gameplay actions reach the same simulation step, and empty input, focus loss, substeps and world replacement do not replay or strand presses. Apply the [existing short-press and multiple-binding cases](../../input-button-state/) to the local action state. A prior fix there can be reused. This step establishes the delivery API needed by [embedded views](embedded-world-input/) and [per-world bindings](world-action-bindings/).

## Main proposal from the author, 2026-12-03

[proposed] Each WorldInput holds the resolved, immutable action and binding definition selected by the level descriptor, plus independent mutable input state. Let the owner apply a shared raw input batch or supply actions directly. Its owner can drive actions from host bindings, parent actions, bots or other game state, and can supply a logical cursor from a raycast. A world can run with a neutral table throughout. See [action definitions and bindings](world-action-bindings/).

Prefer one `simulate(shared)` entry. An owner with input writes changes into the child's table and ordered UI event buffer before the step, for example via a short-lived `child.input_mut()` borrow. Resolve action names against the descriptor once, use compact indices during play, and reuse storage. At step start the world makes that step's input readable to all actors. At completion consume transitions, relative motion, wheel and text once. [proposed] With no new input a fresh world stays neutral; previously held buttons, absolute axes and cursor positions persist until changed or explicitly cancelled. A movement action can be pressed and released in the same step. Preserve both transitions. For a disconnected source or a captured pointer that vanishes, cancel it explicitly. An authoritative full snapshot per step would instead have to specify what omission and release mean.

A final action bitset and the last cursor position lose the order of a press at A followed by a release at B. Preserve ordered pointer, key, text, modifier and focus events for UI. A physical event captured by UI must not also produce a gameplay action through host bindings by accident. Owner-injected semantic actions do not require synthetic key presses. Preserve the current settings controller shortcuts during migration. [Embedded screen input](embedded-world-input/)

[superseded] The previous primary example passed a slice of raw events to every simulate. It remains an alternative for batching but forces empty arguments at simulation-only call sites. A separate simulate_with_custom_input duplicates the simulation entry point. The exact write API can be settled when the input task begins.
