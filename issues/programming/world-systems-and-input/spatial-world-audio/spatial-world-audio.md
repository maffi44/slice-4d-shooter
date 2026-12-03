# Position a child world's audio at a screen

- **Status:** Backlog — design pending
- **Priority:** Normal
- **Complexity:** Complex
- **Created:** 2026-12-03
- **Context:** [Отложенная реализация Spatial](spatial-world-audio-context.md)
- **Parent:** [Parent task](../)

[accepted] Follow direct [world audio ownership](../world-construction/world-audio-ownership/). Implement the reserved Spatial output mode for the entire mix of an audible world. The emitting screen belongs to a listening world. Its listener and screen pose determine external attenuation and direction. The child retains its own listener and source positions.

**Caller example.** Walk away from a playing screen, turn in place and walk past it. Both child sounds become quieter together and move with the screen. Removing the screen and its owned world stops its loops.

[open] Compare stereo placement and point emission, lifetime of the listener handle, route changes, and the cost of routing a mixed block on one device. The prior task's context contains the Fyrox 1.0.1 source audit and device-free mix probe. Coordinate with [in-world screens](../../in-world-4d-screens/).

**Done when** the owner can select the spatial route and update its position during playback. Verify motion and turning of the outside listener while the child listener stays still, transition between Direct and Spatial, removal of either endpoint, and callback cost and latency with several audible worlds.
