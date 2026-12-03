# Construct worlds with different systems from one loaded descriptor

- **Status:** Implemented — awaiting author review
- **Priority:** High
- **Complexity:** Complex
- **Created:** 2026-12-02
- **Parent:** [Parent task](../)
- **Design context:** [World systems and owner-supplied input](../../)

[accepted] Keep `resources.load::<WorldResource>(level, retention)`. One canonical level has one descriptor and one spare actor set. Prepare what the host supports once. Pass the instance configuration and shared systems to the ready descriptor. A caller may construct silent, audio-only, graphical or simulation-only instances from it. The owner selects each descendant independently.

[accepted] The synchronous operation is `construct_world(config, shared) -> Result<World, WorldCreateError>`. Check capabilities and descriptor data before taking the spare or registering the new instance. An incompatible graphical request returns an error naming the map and the missing facility. Preserve the previous root on a failed transition.

[accepted] Unify explicit requests under `load<T>`. A GPU asset loader that has no GPU provider publishes a ready resource with a typed backend-unavailable error in its data. Constructor dependency collection and its ordinary await include this handle. With a provider, wait for the device and create the GPU object. Invalid keys and actual load failures propagate as resource errors. Explicit PNG pixel and WAV sample requests depend only on CPU decoding.

[accepted] The world loader requests its scene pipeline and sky. Inspect both typed payloads after their loads settle. Publish the GPU section when both are usable, or a descriptor without that section when the host lacks a GPU. A failed required load propagates. Cold preparation and retention of unused shared assets are accepted costs. [Decisions and checks](world-presentation-preparation-context.md)

**Done when** one loaded descriptor constructs all host-supported compositions, concurrent loads share the canonical cache entry, failed construction leaves usable spares and live worlds intact, and startup, repeated activation, runtime spawns and FinalTrigger preserve real resource diagnostics with no cold file I/O in the tick. A simulation-only instance owns no output systems. Its shared descriptor may hold media. [Asynchronous preparation](../../../async-world-preparation/)

The shared map loader, actor dependency barrier and synchronous construction API are implemented. Cache identity and output availability are checked before activation. The [preparation history](world-presentation-preparation-context.md) records the failure and retry cases.
