# Release held input when a physical window device disconnects

- **Status:** Backlog — long-term
- **Priority:** Long-term
- **Complexity:** Complex
- **Created:** 2026-12-04
- **Origin:** [WorldInput review, finding 2](../world-systems-and-input/world-step-input/)

## Reproduction

Hold W on a USB keyboard, unplug it while the game has focus, and keep the window focused. If the backend delivers device removal without a separate key-up, the world can keep moving. The same ambiguity applies to mouse buttons on Windows.

A Linux x86_64 replay on 2026-12-04 exercised the current engine in a temporary checkout. The test exposed the existing X11 ID constructor in a temporary winit 0.30.13 copy to supply two distinct IDs. Submit W pressed as XInput master keyboard 3, step, deliver `DeviceEvent::Removed` for physical keyboard 17 through the host adapter, step again. Observed `pressed(walk) == true`, `just_released(walk) == false`. Sending `Focus(false)` then released the action. This reproduces the engine state transition with synthetic IDs. Physical hotplug still needs verification.

In the pinned winit X11 backend, window keyboard events use VIRTUAL_CORE_KEYBOARD and hierarchy removal reports the removed device ID. On Windows, window keyboard and mouse events use DEVICE_ID and WM_INPUT_DEVICE_CHANGE reports the raw device ID. The window packet alone cannot determine whether the removed keyboard or a surviving keyboard held W. Clearing all window holds on any removal would also stop a player holding W on a surviving keyboard.

## Completion criteria

Verify key and mouse hot-unplug on Windows and X11, including two keyboards holding the same action, a surviving mouse button and an independent gamepad or manual hold. Preserve text, repeat, modifiers and the observed order of window events. Investigate the per-device raw input available on each backend and document the fallback and its trade-offs for backends exposing only aggregate input. Test late releases and focus changes after removal. Record which cases used physical hardware.
