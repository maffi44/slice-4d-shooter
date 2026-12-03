# Define actor tick phases within a world

- **Status:** Open — design pending
- **Priority:** High
- **Complexity:** Moderate
- **Created:** 2026-12-02
- **Parent:** [Parent task](../)
- **Stable address:** `issues/programming/world-systems-and-input/actor-tick-priority/`
- **Context:** [Network session and local server examples](actor-tick-priority-context.md)

## Task

Give actors a way to run work before ordinary gameplay ticks or after physics. Today the world runs a single actor tick pass in `HashMap` iteration order. A session controller that queues a network update during that pass cannot deliver it to a player before the player's tick in the same pass.

## Preferred proposal

[proposed] Add optional callbacks to the `Actor` trait. The world would call an early hook (for example, `pre_tick` or `early_tick`) on participating actors, drain its FIFO, run ordinary `tick` callbacks, drain the FIFO again, run physics, drain its messages and then call a late hook such as `post_physics_tick`. Existing actors could keep their ordinary `tick`. The context retains the earlier priority-level proposal and the reasons for preferring phases.

[open] Choose names for the new hooks and agree on the placement of the late hook, when messages it sends are delivered, and which remaining callbacks an actor receives if a queued command adds or removes it between phases.

## Completion criteria

- Document the agreed callbacks, their order relative to physics and message delivery, and how actor addition and removal affect later phases.
- Trace a packet already available to `SessionController` through its early callback and FIFO delivery. Verify that the player can use the update in its ordinary tick of the same simulation step.
- Verify that the late callback runs at the agreed point and that messages and commands preserve the world's [FIFO order](../../message-ordering/).
