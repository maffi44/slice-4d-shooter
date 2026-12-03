# Confine headless mode to engine startup

- **Status:** Open — design pending
- **Priority:** Normal
- **Complexity:** Complex
- **Created:** 2026-11-28

## Current contract direction, 2026-12-03

[accepted] The author withdrew the requirement for identical widget trees. Host startup selects the facilities and root composition. Each world owner chooses the systems for its instance. Actors can observe their presence. Scanner contacts, targeting and gameplay messages belong to simulation even when all output is absent.

[superseded] Stage 1 uses `--headless` to select the host during engine startup. The follow-up requested on 2026-12-03 moves this choice to separate executable entry points. The new subtask owns the CLI migration and startup split. [Separate headless executable](../world-systems-and-input/headless-engine-binary/)

[accepted] Offer independent sound and one graphics option covering both renderer and UI. A world with graphics can build its first Fyrox tree on demand. Keep the optional last-submitted output query for graphical owners, including a paused view. The implementation owner is [stage 1 of world systems and input](../world-systems-and-input/world-construction/). Review these acceptance cases there.

## Completion criteria

- Trace the startup choice through the root and a simulation-only child in a windowed host. Outside startup, runtime decisions use the available systems or the dependencies of the requested resource. Remove mode fields from shared systems, loaders and Fyrox.
- Compare scanner contacts and outgoing messages for the same inputs. With graphics absent there is no UI system, widget subtree, scanner image identity or render slot. With sound absent there is no world audio context. Exercise the four choices, including an audio-only world.
- Verify successful loads with an unavailable GPU payload, terminal failures for broken resources and reuse of shared descriptor assets across worlds with different systems. See [preparation](../world-systems-and-input/world-construction/world-presentation-preparation/).

## Earlier contract and review history

[superseded] Actors should request media, construct UI, and use world and shared systems through the same API in graphical and headless sessions. Preserve simulation, scanner messages and all state exposed to gameplay. Headless sessions should skip driver access, presentation, playback, media reads and per-tick work that has no observable result.

Today `load_media` and the world's optional renderer expose the distinction to callers. The CTF player now builds its complete Fyrox tree during activation. Opacity updates modify the owned handles in either mode. Review this case together with the [Fyrox HUD migration](../fyrox-ui/).

[superseded] A caller can read its requested position or extent in either mode. A query for a measured widget rectangle or the actual extent of a produced texture returns an optional result. A graphical world awaiting its first render and a headless world can both lack that result. In a paused world with a completed texture, the actual extent belongs to that generation until a replacement is ready.

[superseded] Headless actors construct the same complete Fyrox tree using the same builders. They can inspect parent and child handles, their order and widget properties, deliver widget messages and remove the subtree. Keep observable widget updates and message delivery on the world's simulation schedule. The actor that owns an image can inspect its assigned source in either mode. Worlds that never use widgets can defer creating their UI. See the [Fyrox integration](../fyrox-ui/).

[proposed] Specify media handle readiness, failures and lifetimes. A resource with an optional internal backend payload is one candidate. Distinguish media needed only for output from data also needed by simulation.

### Original completion criteria

- Agree on examples for a scanner image, a sound request and a queryable widget subtree. Run the same actor code in both modes and compare observable state, messages and completion behavior.
- Implement the contract across resource loading, rendering, audio and UI. Verify that headless sessions avoid output-only asset reads, device initialization, GPU allocation and draw submission.
- Verify which HUD allocations and tick updates can be skipped in multiple headless worlds. Preserve the query results and hierarchy changes promised by the agreed contract. Document the API and remaining per-world costs.

## 2026-12-02 — Premise under review

[open] During the Fyrox review the author proposed allowing actors to observe the absence of presentation systems in each world. Keeping an identical, queryable widget tree currently incurs per-session work and requires a local Fyrox update path. Review the earlier guarantees above against the silent tutorial and simulation-only server examples before implementing this task. Its disposition depends on the author's design decision. [World systems and input](../world-systems-and-input/)
