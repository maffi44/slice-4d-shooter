# Define actor tick phases within a world

- **Status:** Closed
- **Priority:** High
- **Created:** 2026-12-02
- **Closed:** 2026-12-08
- **Resolution:** Done
- **Parent:** [Parent task](../)
- **Stable address:** `issues/programming/world-systems-and-input/actor-tick-priority/`
- **Context:** [Network session and local server examples](actor-tick-priority-context.md)

## Task

The CTF session controller receives packets from the shared transport before ordinary gameplay ticks. A late callback lets an actor use physics results and send messages before the world updates its graphics.

## Accepted implementation, 2026-12-08

[accepted] Actors can implement `pre_tick`, `tick` and `post_physics_tick` independently. The whole session controller tick runs in `pre_tick`.

The world prepares input, runs the early callbacks, ordinary callbacks, physics and late callbacks, in that order. Between phases and after the last phase it drains the existing FIFO. A newly added actor can run in each remaining phase. An actor removed by command receives `on_removed_from_world` once and skips all subsequent phases. This also covers bulk effect removal. A change of actor ID preserves its membership. The [context](actor-tick-priority-context.md) records the teardown boundary, traversal cost and verification.

## Completion criteria

- Document the agreed callbacks, their order relative to physics and message delivery, and how actor addition and removal affect later phases.
- Trace a packet already available to `SessionController` through its early callback and FIFO delivery. Verify that the player can use the update in its ordinary tick of the same simulation step.
- Verify that the late callback runs at the agreed point and that messages and commands preserve the world's [FIFO order](../../message-ordering/).
