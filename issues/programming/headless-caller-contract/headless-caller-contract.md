# Unify graphical and headless APIs for gameplay

- **Status:** Open — design pending
- **Priority:** Normal
- **Complexity:** Complex
- **Created:** 2026-11-28

## Scope and decisions

[accepted] Actors should request media, construct UI, and use world and shared systems through the same API in graphical and headless sessions. Preserve simulation, scanner messages and all state exposed to gameplay. Headless sessions should skip driver access, presentation, playback, media reads and per-tick work that has no observable result.

Today `load_media` and the world's optional renderer expose the distinction to callers. The CTF player now builds its complete Fyrox tree during activation. Opacity updates modify the owned handles in either mode. Review this case together with the [Fyrox HUD migration](../fyrox-ui/).

[accepted] A caller can read its requested position or extent in either mode. A query for a measured widget rectangle or the actual extent of a produced texture returns an optional result. A graphical world awaiting its first render and a headless world can both lack that result. In a paused world with a completed texture, the actual extent belongs to that generation until a replacement is ready.

[accepted] Headless actors construct the same complete Fyrox tree using the same builders. They can inspect parent and child handles, their order and widget properties, deliver widget messages and remove the subtree. Keep observable widget updates and message delivery on the world's simulation schedule. The actor that owns an image can inspect its assigned source in either mode. Worlds that never use widgets can defer creating their UI. See the [Fyrox integration](../fyrox-ui/).

[open] Specify media handle readiness, failures and lifetimes. A resource with an optional internal backend payload is one candidate. Distinguish media needed only for output from data also needed by simulation.

## Completion criteria

- Agree on examples for a scanner image, a sound request and a queryable widget subtree. Run the same actor code in both modes and compare observable state, messages and completion behavior.
- Implement the contract across resource loading, rendering, audio and UI. Verify that headless sessions avoid output-only asset reads, device initialization, GPU allocation and draw submission.
- Verify which HUD allocations and tick updates can be skipped in multiple headless worlds. Preserve the query results and hierarchy changes promised by the agreed contract. Document the API and remaining per-world costs.
