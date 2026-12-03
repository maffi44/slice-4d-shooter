# Let the world owner select presentation systems and supply input

- **Status:** Open — design pending
- **Priority:** High
- **Complexity:** Very complex
- **Created:** 2026-12-02
- **Context:** [Разбор текущего кода, варианты API и этапы реализации](world-systems-and-input-context.md)

## Proposal from the Fyrox UI review

[proposed] Give the engine and an actor that owns a child world the same two decisions. At creation, the owner selects audio, rendering and UI for that instance. At each simulation step, the owner supplies the input that the instance may see. Actors read local actions and use the available world systems. A headless root and a local server simulation inside a graphical game can then run the same map without presentation. An interactive tutorial can render with UI, receive a synthetic pointer and stay silent. [Fyrox integration and review](../fyrox-ui/)

[accepted] On 2026-12-03 the author withdrew the identical headless widget tree requirement. Startup alone interprets the host mode. Actors handle the presence of output systems and retain their own simulation state. The author has approved the creation API. See the dated proposal in this task’s context. [Earlier headless caller contract](../headless-caller-contract/)

## Decisions for author review

1. [accepted] Load one descriptor through the existing resource API. Choose each instance's systems on the ready descriptor. A world can request host-supported systems for a child even when the parent has none.
2. [accepted] Use `construct_world(config, shared) -> Result<World, WorldCreateError>`. Graphics bundles renderer and lazy UI. Implement direct output and silent worlds first. Reserve spatial output for the [separate audio task](spatial-world-audio/). GPU loaders can publish a ready payload indicating an unavailable backend.
3. [accepted] Each world will own its input in a subsequent step. Its owner supplies gameplay actions and logical pointer input before simulation. [proposed] The descriptor declares actions, each world owns its mutable table, and UI events retain their order. Discuss the exact API in the input tasks.

## Subtasks and review ownership

| Work | Scope and status |
|---|---|
| [Stage 1. Construct isolated worlds](world-construction/) | Implemented, awaiting author review. The stage log follows one canonical map through construction and records verification of optional graphics and Direct audio. |
| [Stage 2. WorldInput](world-step-input/) | Design pending. Includes a shared action/binding resource and owner-directed input for embedded views. |
| [Separate headless executable](headless-engine-binary/) | Design pending. Give each host its own startup and scheduling, with a common engine tick and root transition contract. Verify both launch paths at parent review. |
| [Actor tick phases](actor-tick-priority/) | Separate review finding for early networking and late simulation. Its FIFO boundaries require a design decision. |
| [Spatial world output](spatial-world-audio/) | Deferred implementation of the reserved audio mode. The parent records its disposition at review. |

[accepted] The [Fyrox UI integration review](../fyrox-ui/) continues in this parent task. When the author confirms completion of the overall refactoring, record acceptance of both this task and the integration review and move both to the closed list. Reconcile the remaining child cards and any deferred work explicitly at that review. Accepting stage 1 alone completes one milestone. The [headless caller contract](../headless-caller-contract/) supplies the cross-system acceptance cases. The [short-press task](../input-button-state/), [4D screen geometry](../in-world-4d-screens/) and [authoritative server](../network-authoritative-server-and-transport/) have their own deliverables.

## Completion criteria for the eventual implementation

- Trace creation, use and destruction of a graphical CTF root, a silent interactive child, an audio-only child and a simulation-only instance of the same level. Verify equivalent gameplay effects, independent listeners for audible worlds, and cleanup on world replacement.
- A simulation-only instance allocates no widget tree, dynamic texture producer or audio context. The descriptor may retain shared PNGs, pipelines and WAVs. Verify per-instance isolation, cache reuse and the agreed behavior of required dependency failures.
- Deliver clicks, keyboard text and gameplay actions to the intended world in the same simulation step, including focus changes, drag cancellation, short presses and multiple bindings. Verify that an owner can send filtered input, synthetic input or none. Use a synthetic screen hit for the input test. Actual screen geometry belongs to [in-world 4D screens](../in-world-4d-screens/).
- Migrate current and retained alternate actors, startup and map transitions. Verify graphical CTF, offscreen and headless behavior, and record which local Fyrox changes remain necessary. Update the engine architecture, README, affected tests and decision history to match the approved contract. The staged checks and caller examples are in the context.
