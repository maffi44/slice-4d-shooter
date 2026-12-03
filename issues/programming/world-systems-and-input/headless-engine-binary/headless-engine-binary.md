# Run the headless engine in its own binary

- **Status:** Open — design pending
- **Priority:** High
- **Complexity:** Complex
- **Created:** 2026-12-03
- **Parent:** [World systems and owner-supplied input](../)
- **Context:** [Точки входа, ограничения и варианты миграции](headless-engine-binary-context.md)

[accepted] Give the graphical clients and the headless simulation independent entry points. The headless binary owns its startup and tick loop. Remove headless mode selection from the shared engine loader and the windowed `MainLoop`. Both hosts use the same resource loading, world construction, simulation and root replacement.

**Caller example.** Launch the CTF map with `game-client -l capture_the_flag_map` or with the proposed `game-headless -l capture_the_flag_map`. The graphical host requests a window-sized view and Direct audio when available. The headless host supplies a simulation-only root. Both can advance to the next map.

[open] Choose the binary name and migration for the existing `--headless` and `-headless` options. Decide whether the new artifact also needs to build without graphical dependencies. The existing [headless caller contract](../../headless-caller-contract/) covers observable world behavior.

## Completion criteria

- Start CTF from each executable and exercise root replacement. Headless startup and shutdown work without a display, GPU or sound device. The windowed client remains responsive during loading and can cancel it on close.
- Both hosts use the common tick and construction paths. Verify normal quit and a failed mandatory root transition, including the diagnostic, exit status and completion of queued settings writes.
- Verify the existing graphical variants and the new binary on the supported build targets. Update CLI help, README and the architecture reference with the agreed launch commands and the owners of startup and scheduling.
