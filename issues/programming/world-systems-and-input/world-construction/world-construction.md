# Construct isolated worlds with optional graphics and direct audio

- **Status:** Closed
- **Priority:** High
- **Created:** 2026-12-03
- **Closed:** 2026-12-03
- **Resolution:** Done
- **Parent:** [World systems and owner-supplied input](../)
- **Implementation brief:** [Этап 1. Согласованный API, порядок миграции и приёмка](world-construction-context.md)

[accepted] This is the first implementation session following the [Fyrox UI review](../../fyrox-ui/). One loaded descriptor can construct a root or an actor-owned child with the requested systems. Startup alone interprets the headless flag. Implement the complete stage in the three child tasks below.

| Work in this stage | Result for the caller |
|---|---|
| [Shared descriptor and resources](world-presentation-preparation/) | One load per canonical map, synchronous fallible construction, typed GPU availability inside loaded assets |
| [Optional UI and Fyrox cleanup](optional-world-ui/) | Optional graphics groups renderer and lazy UI. A simulation-only scanner preserves gameplay without creating a HUD |
| [World audio ownership](world-audio-ownership/) | Each audible world owns its direct output, listener and sources. Requesting Spatial returns a construction error |

**Done when** the implementation brief's four compositions, error cases, lifecycle, graphical regressions and verification checklist have been exercised, the implementation reference and vendor notice match the actual code, and the results are ready for author review. The [WorldInput stage](../world-step-input/), [spatial mixer](../spatial-world-audio/) and [actor phases](../actor-tick-priority/) are later work. Completion of this stage returns to the parent for review.

The author accepted this implementation on 2026-12-03. Startup, root replacement and nested ownership use the approved construction API. The four configurations, failure paths and graphical and audio regressions are recorded in the [implementation and verification log](world-construction-context.md#реализация-и-проверка-2026-12-03).

Post-commit review of 7ef0538 reproduced defects in listener orientation, host device lifetime and pending-font text editing. The author accepted those fixes. The follow-up implements inline graphics storage, the `source_handle` field name and orderly shutdown on a failed mandatory root transition. The author accepted the follow-up in the same review. [Review decisions and checks](world-construction-context.md#решения-по-ревью-2026-12-03)
