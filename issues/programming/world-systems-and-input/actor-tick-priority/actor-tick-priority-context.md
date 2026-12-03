# Context for actor tick priority

[Current task](actor-tick-priority.md)

## 2026-12-02 — Examples from the Fyrox UI review

[accepted] The author requested a high-priority task for actor-selected tick order while reviewing world ownership. The world owns the traversal. An owner such as the engine or a parent actor still decides when to simulate its world.

**Early network input.** [proposed] Give `SessionController` the highest priority. It owns `NetSession` and calls it from its tick. The transport has already polled the connection when the root world starts ticking. The session drains available packets and queues the corresponding gameplay messages. If the session queues a player update and a normal-priority actor then queues another message, the existing FIFO delivers the session's update first. The author considers that ordering sufficient for the basic example. [Session controller](../../../../src/actor/session_controller.rs) · [Packet handling](../../../../src/actor/session_controller/net_session.rs) · [Message ordering](../../message-ordering/)

**Late local simulation.** [proposed] In a bot match, a client-side `LocalServer` actor could own a separate server world. Give the owner the lowest priority so player actors submit their inputs first. If the proposed local transport makes those inputs available by the owner's tick, the owner can call `server_world.simulate(shared)` on the same thread and the server can use them in the same parent tick. This illustrates why an actor might request `VeryLow`. The hosting idea belongs to [authoritative server and transport](../../network-authoritative-server-and-transport/).

**Optional delivery between tick groups.** [proposed] The author also suggested grouping actor ticks into successive passes, for example high, normal and low, and draining the world's FIFO between passes. A network update queued in the high group could then reach a player before its normal-priority tick. The current world drains the FIFO after the actor loop, so a player that reads the update in its own tick must wait until its next tick. An intermediate drain also executes queued commands. For example, a high-priority actor could remove a player before the normal group runs. Which boundaries merit a drain and how lifecycle changes affect the remaining groups are open if this variant is pursued. [World simulation](../../../../src/engine/world.rs) · [FIFO pump](../../../../src/engine/world/messenger.rs)

## 2026-12-02 — Author's preferred proposal after considering priority groups

[proposed] The author prefers explicit phases on the `Actor` trait. Actors can place individual operations where they belong in the simulation. For example, `SessionController` could drain `NetSession` and enqueue player updates in `pre_tick` while keeping HUD animation in its ordinary `tick`. This expresses the dependency directly and avoids assigning a priority to the whole actor or sorting actors by that priority. The earlier five levels and the variant with a FIFO drain between priority groups remain alternatives.

The proposed order within one world step is:

1. Run the actors' `pre_tick` callbacks, then drain the world's FIFO. A player can now receive the session update before its ordinary tick.
2. Run ordinary `tick` callbacks, then drain the FIFO.
3. Run physics and drain the resulting messages, as the world does today.
4. Run a late actor callback. The author suggested `post_tick` or, for work that needs the physics result, `post_physics_tick`. A future `LocalServer` owner could use a late phase to simulate its child world after client actors have submitted input.

[open] The author clarified that all new hook names are provisional. Suggestions include `pre_tick` or `early_tick` for the early phase and `post_tick` or `post_physics_tick` for the late phase. The final names should reflect where each callback runs. The exact late-phase boundary and delivery point for messages emitted there still need agreement. When choosing the traversal, account for the cost of extra passes in worlds where few actors use the optional hooks.
