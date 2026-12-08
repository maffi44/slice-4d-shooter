# Run the headless engine in its own binary

- **Status:** Closed
- **Priority:** High
- **Created:** 2026-12-03
- **Closed:** 2026-12-08
- **Resolution:** Done
- **Parent:** [World systems and owner-supplied input](../)
- **Context:** [Точки входа, ограничения и варианты миграции](headless-engine-binary-context.md)

[accepted] Give the graphical clients and the headless simulation independent entry points. The headless binary owns its startup and tick loop. Remove headless mode selection from the shared engine loader and the windowed `MainLoop`. Both hosts use the same resource loading, world construction, simulation and root replacement.

**Caller example.** Launch the CTF map with `game-client -l capture_the_flag_map` or with `game-headless -l capture_the_flag_map`. The graphical host requests a window-sized view and Direct audio when available. The headless host supplies a simulation-only root. Both can advance to the next map.

[accepted] Pass the loader an owned Tokio runtime and an `EngineDeviceRequest`. It selects graphics (`Disabled` or `Window` with optional backend) and independently requests audio output. The engine loader creates the requested devices. Only the windowed runner services surface requests. The headless entry point waits for the loaded engine data, activates the root, calls the common tick and sleeps for the time remaining in its period. Both runners use the same settings shutdown operation. The [design review of 2026-12-08](headless-engine-binary-context.md#2026-12-08) traces the caller and the failure paths.

[accepted] The console executable lives in the existing Cargo package. Both old CLI flags have been removed. The graphical winit runner owns gilrs in `MainLoop::gamepad_input` and drains its events immediately before the engine tick. Build dependencies are shared by the four executables. The existing [headless caller contract](../../headless-caller-contract/) covers observable world behavior.

## Completion criteria

- Start CTF from each executable and exercise root replacement. Headless startup and shutdown work without a display, GPU or sound device. The windowed client remains responsive during loading and can cancel it on close.
- With audio requested and the device unavailable, the graphical root and its replacement still render. With both outputs disabled, GPU resource requests resolve and a host tick does not open or poll a physical gamepad.
- Both hosts use the common tick and construction paths. Verify normal quit and a failed mandatory root transition, including the diagnostic, exit status and completion of queued settings writes.
- Verify the existing graphical variants and the new binary on the supported build targets. Update CLI help, README and the architecture reference with the agreed launch commands and the owners of startup and scheduling.
