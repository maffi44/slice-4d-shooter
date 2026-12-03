# Integrate Fyrox UI for actor-owned world HUDs

- **Status:** Implemented — awaiting author review
- **Priority:** High
- **Complexity:** Very complex
- **Created:** 2026-11-24
- **Context:** [Design history and verification](fyrox-ui-context.md)
- **Author review guide:** [Как игровой HUD перешёл на Fyrox UI](fyrox-ui-review.md) · [How the game HUD moved to Fyrox UI](fyrox-ui-review.en.md)

The combined [world pass](../world-render-passes/) and [dynamic texture](../render-resources/) stage demonstrated the scanner and was accepted on 2026-11-28. The [GPU texture probe](../fyrox-ui-gpu-textures/) established that Fyrox images can consume these outputs.

## Review continuation, 2026-12-03

[accepted] The integration review remains open while its architectural findings are addressed in [world systems and owner-supplied input](../world-systems-and-input/). [Isolated world construction](../world-systems-and-input/world-construction/) is implemented and awaits author review. When the author accepts the overall refactoring, record the outcome here and close this review together with the parent.

## Goal

Each actor builds its own widgets with Fyrox builders, keeps their handles, and requests texture assets through the shared resource loader. Remove the engine's catalog of gameplay widget types and HUD artwork. Migrate all HUD callers, including retained alternate players. Worlds may have independent offscreen interfaces, with one native gameplay window.

## Implemented design reviewed in November

The author superseded the headless tree guarantee on 2026-12-03. The November decisions below describe the original integration. The [optional UI migration](../world-systems-and-input/world-construction/optional-world-ui/) records the implemented per-world contract and remaining graphical patches. The vendor audit is in this task’s context.

- [accepted] Every world that receives an actor's first UI request creates a real Fyrox `UserInterface`, including headless and offscreen worlds. The actor uses the same native builders, typed handles and widget messages in both modes. The world owns the pool and dispatches messages at the same simulation points. The actor owns its subtree's lifetime. All created descendants, parent links, child order and declared properties are queryable in either mode. Actor-visible custom widget updates also run in both.
- [accepted] Requested position and texture extent are available in either mode when supplied by the caller. Computed bounds and the dimensions of an actual output generation use `Option`. `None` means that the result is unavailable, including before a graphical world's first output. Keep the last complete generation and its dimensions together across pause and resize.
- [accepted] Run draw collection and publication only for graphical presentation. Use the existing world HUD pass with an owned, replaceable draw packet. The [native builder example and headless probe](fyrox-ui-context.md#2026-11-28--same-fyrox-widget-tree-in-both-modes) specify which work the headless pump must preserve.
- [accepted] Each actor defines its gameplay UI. Shared game prefabs are permitted in actor modules. The engine owns world pools, input routing, layout and the wgpu pass. A CTF settings actor maps host shortcuts, including Escape to exit, onto engine requests.
- [accepted] The window forwards input to the active root UI. Actors may observe routed widget notifications through the world's event slice. The same window can display the independent HUD of an offscreen child.

## Implementation and review

The player HUD, scanner displays, masked bars, score and flags, tutorial, session prompts, alternate player HUDs and minimap use native Fyrox controls. The temporary widget registry and rendering pipelines have been removed. The wgpu backend accepts textured and solid triangles, font atlas pages, linear and radial brushes, scissor and stencil clips and masked fills. Dynamic textures and child images use native Fyrox resource handles.

Review the game in a single window at different scene scales, including overlapping scanner marks during a fade, tutorial toggle, both teams, weapon switching and network status. Current behavior retains the RGBA8 scanner producer and its ordinary opacity fade. Automated checks and comparison results are recorded in the [implementation history](fyrox-ui-context.md). The [architecture reference](../../../docs/engine-architecture.md) documents the caller contract.
