# Route pointer and keyboard input to an embedded world

- **Status:** Open — design pending
- **Priority:** High
- **Complexity:** Complex
- **Created:** 2026-12-02
- **Context:** [Пример ввода для экрана](embedded-world-input-context.md)
- **Parent:** [Parent task](../)
- **Design context:** [World systems and owner-supplied input](../../)

[proposed] Builds on [world step input](../). Use a rendered child and the existing graphical Fyrox tree. The actor that presents the child decides which pointer, keyboard and text events to send. Agree on who owns a click before ordinary parent actors read their actions.

**Caller example.** A click at the center of a child image with an uncropped 640×360 UI reaches the child at (320, 180). The parent player keeps running and does not fire. Dragging outside the image still delivers release or cancellation to the original recipient.

**Done when** a nested Fyrox button responds in one step, keyboard focus can be transferred and released, and hit testing handles aspect ratio, crop and a resize with an older displayed generation. Check a synthetic UV hit through the same input path. Geometry and occlusion belong to [in-world 4D screens](../../../in-world-4d-screens/).

## Pointer on a 4D screen, 2026-12-03

[proposed] The presenting actor converts a pointer-device raycast hit on its screen to UV and then to logical coordinates in the child's displayed content, using its crop, orientation and displayed texture generation. Supply motion before press and preserve release or cancellation for the captured child when the ray leaves the surface. An exclusive interaction must be routed before a parent weapon consumes the same press. The child consumes ordinary ordered input, independent of the ray's geometry. [World step](../) · [Screen geometry](../../../in-world-4d-screens/)
