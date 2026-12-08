# Replace the main actor with world cameras

- **Status:** Open — design pending
- **Priority:** High
- **Complexity:** Complex
- **Created:** 2026-12-08

## Scope

[accepted] Remove the special role of the main actor. Give gameplay callers an engine API to request cameras, update them and choose the main camera for a world. Keep the `ControlledActor` trait and the `SpawnControlledActor` command.

## Camera selection and shader data

[proposed] Each world can have several cameras. The first camera becomes main automatically. Making a second camera main clears the previous selection in the same operation. With no registered cameras, render from a default camera, provisionally at the 4D origin.

[proposed] Let the camera carry custom render data supplied by its gameplay owner. The renderer copies the selected camera’s data into the GPU buffer consumed by the shader. Today it inspects concrete actor variants for the CTF player’s rotation, the 2D/3D example’s slice and the obstacle course’s navigation and dithering. It also reads screen effects via `ControlledActor`. Specify which data travels with the view and its defaults so switching cameras clears values specific to the previous view. [Current render data path](../../../src/engine/shared_systems/render/render_data/dynamic_render_data.rs)

[open] Agree on camera ownership, release, the selection after the active camera is removed while others remain, and the shader payload layout. Trace one caller switching from the player’s view to a fixed camera and back.

## Migration and completion

- Load a world without a designated actor. Define the migration for the required JSON `main_actor` field, including fixed-camera maps and existing player maps. [World descriptor](../../../src/engine/world/world_descriptor.rs)
- Preserve local-player message routing across camera switches and player ID changes. Network peer-ID assignment, score, flag marks and tutorial links currently use `main_actor_id`. Choose an explicit gameplay recipient for these messages. [Network join](../../../src/actor/session_controller/net_session.rs) · [Actor ID history](../main-actor-id-collisions/)
- Verify first-camera selection, switching, removal and the empty-world fallback. Check that a nested world selects its own view independently and a headless world can still run gameplay. Verify CTF effects, the obstacle course and the retained 2D/3D view through the camera buffer, then document the approved caller contract.
