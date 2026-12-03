# Run a world with or without its HUD

- **Status:** Implemented — awaiting author review
- **Priority:** High
- **Complexity:** Complex
- **Created:** 2026-12-02
- **Context:** [Граница симуляции и HUD](optional-world-ui-context.md)
- **Parent:** [Parent task](../)
- **Design context:** [World systems and owner-supplied input](../../)

[accepted] A world without graphics has no UI system. Actors keep simulation state independently of widget lifetime. [accepted] First migrate activation, tick, messages, removal, input and all HUD consumers to optional UI. Keep existing render and audio contracts during this first playable step. Use the approved world construction API in the parent stage.

**Caller example.** A rendered world whose actors never request widgets can defer the Fyrox tree. The earlier explicit scene-only switch is an alternative in the [creation API discussion](../../). A simulation-only CTF player can scan and publish the same contact and gameplay messages. A graphical CTF root still shows its scanner images.

**Done when** the graphical root passes its existing HUD checks, a world with UI disabled constructs no widget tree or scanner image producers, and both run the agreed gameplay scenario. Replace the old headless tree checks with simulation checks and retain graphical regressions. Remove headless-only Fyrox changes after the last caller migrates. Verify each remaining upstream difference against a graphical defect or move a required host integration out of the fork. See the [vendor audit](../../../fyrox-ui/). Asset reads during map preparation belong to [world preparation](../world-presentation-preparation/). [Earlier headless contract](../../../headless-caller-contract/) · [Fyrox review](../../../fyrox-ui/)

The graphical regressions now exercise the native CTF tree and its actor-owned lifetime. The paired simulation checks scanner contacts and outgoing messages. The vendor audit and graphical consumers are recorded in the [UI history](optional-world-ui-context.md).
