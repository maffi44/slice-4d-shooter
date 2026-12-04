# Select gameplay action bindings per world

- **Status:** Closed
- **Priority:** High
- **Created:** 2026-12-02
- **Closed:** 2026-12-04
- **Resolution:** Done
- **Context:** [Общий ресурс привязок](world-action-bindings-context.md)
- **Parent:** [Parent task](../)
- **Design context:** [World systems and owner-supplied input](../../)

[accepted] The map can reference an action/binding resource by path. Its descriptor loads that resource through load, making the logical actions, value types and default physical bindings available to WorldInput. Several maps can share a definition. Each world allocates its own mutable action table from that description. The owner may write logical actions directly or use bindings to interpret a physical device or its own actions. An actor resolves named actions at attachment and reads its own world's state in the tick. A missing profile selects an empty action table. Migrate bundled maps that require controls to an explicit profile. An action with empty bindings can be driven directly by its owner. A world with no actions still has a logical cursor and UI input. Resolve missing required actions at setup. See [world step input](../).

**Caller example.** A tutorial and the CTF world can map Space to different actions. A presenting actor can also trigger Next in the tutorial without generating a Space event. Two instances of the same descriptor have independent held actions, edges and cursor positions.

**Done when** legacy controls and the settings shortcuts still work, a level can declare a new action without extending the engine-wide action list, and an owner can supply that action with no physical input. The mapping of ordered pointer and text events into the child's UI belongs to [embedded input](../embedded-world-input/).

[superseded] Named profiles in game code were the earlier starting point. The author's 2026-12-03 proposal makes the descriptor the source of each world's action schema. A named physical binding profile remains a possible mapping into that schema.

Implemented with the `input_profile` map key and JSON `.input` resource. The CTF map explicitly selects `input/ctf`. The loader and runtime-spawn cases are recorded in the [context](world-action-bindings-context.md).
