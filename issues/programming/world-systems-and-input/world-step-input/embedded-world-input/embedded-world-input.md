# Route pointer and keyboard input to an embedded world

- **Status:** Closed
- **Priority:** High
- **Created:** 2026-12-02
- **Closed:** 2026-12-04
- **Resolution:** Done
- **Context:** [Пример ввода для экрана](embedded-world-input-context.md)
- **Parent:** [Parent task](../)
- **Design context:** [World systems and owner-supplied input](../../)

[accepted] Builds on [world step input](../). Use a rendered child and the existing graphical Fyrox tree. The actor that presents the child decides which pointer, keyboard and text events to send. The gameplay actor decides what to do with Fire and a ray hit. The owner feeds the child through its world input.

**Caller example.** A click at the center of a child image with an uncropped 640×360 UI reaches the child at (320, 180). The player can keep running while its device actor chooses interaction for that press. On leaving the image the owner can retain the last position, deliver release or cancel a gesture according to its interaction policy.

**Done when** a nested Fyrox button responds in one step, keyboard focus can be transferred and released, and hit testing handles aspect ratio, crop and a resize with an older displayed generation. Check a synthetic UV hit through the same input path. Geometry and occlusion belong to [in-world 4D screens](../../../in-world-4d-screens/).

## Pointer on a 4D screen, 2026-12-03

[proposed] The presenting actor converts a pointer-device raycast hit on its screen to UV and then to logical coordinates in the child's displayed content, using its crop, orientation and displayed texture generation. Supply motion before press and preserve release or cancellation for the captured child when the ray leaves the surface. The actor responsible for the weapon decides whether this interaction replaces its shot. The child consumes ordinary ordered input, independent of the ray's geometry. [World step](../) · [Screen geometry](../../../in-world-4d-screens/)

Implemented through `WorldInput::feed_ui`, direct cursor operations and displayed-output picking. The parent test actor drives a graphical child using its own Fire transitions and the shared keyboard batch. See the [verification case](embedded-world-input-context.md).
