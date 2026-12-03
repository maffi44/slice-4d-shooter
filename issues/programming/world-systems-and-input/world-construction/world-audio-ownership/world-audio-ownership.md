# Give each audible world its own listener and sources

- **Status:** Implemented — awaiting author review
- **Priority:** High
- **Complexity:** Complex
- **Created:** 2026-12-02
- **Parent:** [Parent task](../)
- **Design context:** [World systems and owner-supplied input](../../)

[Research and device-free mix probe](world-audio-ownership-context.md)

[accepted] Sound is selected per instance. A graphical host can select a silent root when opening the sound device fails. Keep one device and application volume. Tie listener, playback handles, pending buffer attachment and source cleanup to the audible world.

**Caller example.** A player in one world turns while a second world plays a spatial sound. Turning the first listener has no effect on the second. The same weapon in a silent world can charge, fire and finish without a playback handle.

**Done when** two audible instances have independent listeners and unambiguous source handles, dropping one releases its loops and pending playbacks, and configuring a third as silent creates no audio context. Exercise a valid shared WAV handle in the silent world. The descriptor may hold a decoded WAV even for that silent world. [World construction](../world-presentation-preparation/)

## First playable stage, 2026-12-03

[accepted] Implement direct world output and silent worlds. Direct retains ordinary and spatial sources relative to the world's listener. Reserve Spatial for the subsequent [spatial world output](../../spatial-world-audio/) task. [accepted] While reserved, return WorldCreateError::SpatialAudioNotImplemented before registration or activation. The [research](world-audio-ownership-context.md) records the mixer evidence.

Direct output uses one Fyrox context per audible world. Device-free sample comparisons cover two active contexts, delayed attachment, application gain and teardown. See the [audio history](world-audio-ownership-context.md).
