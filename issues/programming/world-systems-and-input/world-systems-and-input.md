# Let the world owner select presentation systems and supply input

- **Status:** Closed
- **Priority:** High
- **Created:** 2026-12-02
- **Closed:** 2026-12-08
- **Resolution:** Done
- **Context:** [Разбор текущего кода, варианты API и этапы реализации](world-systems-and-input-context.md)

## Accepted world owner contract

[accepted] The engine and an actor that owns a child world make the same two decisions. At creation, the owner chooses graphics (renderer and UI together) and audio independently for that instance. At each simulation step, the owner supplies the input that the instance may see. Actors read local actions and use the available world systems. A headless root and a local server simulation inside a graphical game can then run the same map without presentation. An interactive tutorial can render with UI, receive a synthetic pointer and stay silent. [Fyrox integration and review](../fyrox-ui/)

[accepted] On 2026-12-03 the author withdrew the identical headless widget tree requirement. Each executable selects its host devices at startup. Actors handle the presence of output systems and retain their own simulation state. The author has approved the creation API. See the dated proposal in this task’s context. [Earlier headless caller contract](../headless-caller-contract/)

## Accepted decisions

1. [accepted] Load one descriptor through the existing resource API. Choose each instance's systems on the ready descriptor. A world can request host-supported systems for a child even when the parent has none.
2. [accepted] Use `construct_world(config, shared) -> Result<World, WorldCreateError>`. Graphics bundles renderer and lazy UI. Implement direct output and silent worlds first. Reserve spatial output for the [separate audio task](spatial-world-audio/). GPU loaders can publish a ready payload indicating an unavailable backend.
3. [accepted] Each world owns its input. Its owner supplies gameplay actions and logical pointer input before simulation. The descriptor shares a typed action profile. Instances own holds, transitions, axes and ordered pointer/UI input.

## Subtasks and review ownership

| Work | Scope and status |
|---|---|
| [Stage 1. Construct isolated worlds](world-construction/) | Accepted on 2026-12-03. The stage log follows one canonical map through construction and records verification of optional graphics and Direct audio. |
| [Stage 2. WorldInput](world-step-input/) | Accepted on 2026-12-04 with its action-binding and embedded-input subtasks. The verification log follows all three caller scenarios. |
| [Separate headless executable](headless-engine-binary/) | Accepted on 2026-12-08. Both hosts own their startup and scheduling and share the engine tick and root transitions. |
| [Actor tick phases](actor-tick-priority/) | Accepted on 2026-12-08. The session controller runs before ordinary ticks. Late callbacks run after physics message delivery. |
| [Spatial world output](spatial-world-audio/) | Deferred to its own backlog task. The accepted scope covers Direct audio and silent worlds. |

[accepted] The author closed the [Fyrox UI integration review](../fyrox-ui/) and both implementation stages. On 2026-12-08 the author accepted the headless executable and closed the parent review. The child task for Spatial tracks the remaining audio feature. The [headless caller contract](../headless-caller-contract/) supplies the cross-system acceptance cases. The [short-press task](../input-button-state/), [4D screen geometry](../in-world-4d-screens/) and [authoritative server](../network-authoritative-server-and-transport/) have their own deliverables.

## Completion criteria

- Trace creation, use and destruction of a graphical CTF root, a silent interactive child, an audio-only child and a simulation-only instance of the same level. Verify equivalent gameplay effects, independent listeners for audible worlds, and cleanup on world replacement.
- A simulation-only instance allocates no widget tree, dynamic texture producer or audio context. The descriptor may retain shared PNGs, pipelines and WAVs. Verify per-instance isolation, cache reuse and the agreed behavior of required dependency failures.
- Deliver clicks, keyboard text and gameplay actions to the intended world in the same simulation step, including focus changes, drag cancellation, short presses and multiple bindings. Verify that an owner can send filtered input, synthetic input or none. Use a synthetic screen hit for the input test. Actual screen geometry belongs to [in-world 4D screens](../in-world-4d-screens/).
- Migrate current and retained alternate actors, startup and map transitions. Verify graphical CTF, offscreen and headless behavior, and record which local Fyrox changes remain necessary. Update the engine architecture, README, affected tests and decision history to match the approved contract. The staged checks and caller examples are in the context.
