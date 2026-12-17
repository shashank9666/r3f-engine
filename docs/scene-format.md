# Scene format v1

A scene is one UTF-8 JSON file, up to 1 MiB, with a version, a name and an ordered list of up to 256 objects. Array order is the hierarchy order. The editor selects the first object on load. Names may repeat.

```json
{
  "version": 1,
  "name": "First drop",
  "objects": [
    {
      "name": "Ball",
      "shape": "sphere",
      "position": [0, 3, 0],
      "rotation": [0, 0, 0],
      "size": [1, 1, 1],
      "color": [255, 96, 39],
      "dynamic": true,
      "friction": 0.58,
      "restitution": 0.48
    },
    {
      "name": "Floor",
      "shape": "box",
      "position": [0, -0.25, 0],
      "rotation": [0, 0, 0],
      "size": [10, 0.5, 10],
      "color": [63, 80, 102],
      "dynamic": false,
      "friction": 0.58,
      "restitution": 0.18
    }
  ]
}
```

The fields in the example are required. Both readers reject unknown fields. Coordinates use a right-handed world with +Y up.

| Field | Meaning |
| --- | --- |
| `name` | A non-blank scene or object name with up to 64 printable characters |
| `shape` | `box` or `sphere` |
| `position` | Center in meters, each component from −1000 to 1000 |
| `rotation` | Intrinsic XYZ Euler angles in degrees, each from −360 to 360 |
| `size` | Full XYZ dimensions in meters from 0.05 to 100. A sphere repeats its diameter three times |
| `color` | sRGB bytes from 0 to 255, ordered red, green, blue |
| `dynamic` | True for a simulated body, false for a fixed collider |
| `friction` | Surface friction coefficient from 0 to 1 |
| `restitution` | Bounce coefficient from 0 to 1 |

Both runtimes use gravity of −9.81 m/s² along Y and a 1/60-second timestep. Colliders are ideal boxes or spheres. The background grid is a visual guide. Place a fixed box under an object to catch it.

Optional v1 fields are supported by both readers. Older files without them still open:

- Scene `lighting`: `tone_mapping` (`none`, `aces`, or `neutral`), `exposure_ev` (−6…6), `sky_brightness` (0…4), `sun_azimuth` (−180…180° from +Z toward +X), and `sun_elevation` (−90…90°). Missing fields preserve the old lighting and exposure.
- Optional environment extensions on scene lighting: sun strength (0–8, default 1), fog density (0–0.08, default 0), and cloud cover (0–1, default 0). Landscape HLOD distance is optional (10–200 m); it affects rendering, not collision. The browser accepts these saved settings but does not reproduce these native effects.
- Optional light and sky fields: `use_sun_temperature`, `sun_temperature_k` (1700–12000 K), `sun_disk`, and `sun_source_angle_deg` (0.1–5°, apparent diameter only). Existing levels retain the legacy sun tint when color temperature is unset or off. Native sphere fracture stores convex `sphere_octant` and `sphere_octant_mirrored` pieces with their own transforms; both are distinct from a sphere or box.
- Box-derived solid fracture pieces can store an optional `fracture_mesh` on a `shape: "box"` actor. Each entry in `faces` stores outward-wound `vertices` and an `interior` boolean. Vertices are in normalized local bounds (about -0.5 to 0.5 per axis) and scale with the actor. The native editor and browser preview both render cut surfaces separately from the original surface and use the convex shape for automatic collision. Older box and sphere-octant scenes need no migration.
- Dynamic solid fracture chunks can share an optional `fracture_bond: {group, break_impulse}`. Group IDs are nonzero scene-local integers; all members use the same positive impulse threshold. Native Play keeps the group together until sufficiently strong contact. The browser reads this data but simulates only loose chunks. Imported actor groups are renumbered to avoid joining unrelated chunks in the target scene.
- Optional landscape layout fields: `size_m` (8–512, legacy default 32), `components` (1/2/4/8 per axis, default 4), and `pale_basin` (default false). Size changes the real X/Z extents and brush/collider coordinates. Components repartition the same 33×33 authored heights, so they do not increase sample resolution. Heightmap PNGs import into that grid; 16-bit export maps black to -8 m, midpoint 32768 to 0 m, and white to +14 m.
- Optional native display grading, `lighting.post`: `enabled` (true), `saturation` and `contrast` (0–2, default 1), `vignette_intensity` (0–1, default 0), `vignette_radius` (0–1, default 0.55), and `vignette_softness` (0.01–1, default 0.45). Camera motion blur (0–1, default 0) is included in the same block. The browser reads these fields and applies browser equivalents, including camera-only motion blur. Preview overrides do not edit the scene JSON.
- Optional viewport `bookmarks`: up to nine ascending unique slots (1–9), each containing a saved camera pose, projection, and optional viewport-only vertical field of view (15–110 degrees). Bookmarks do not change the shot camera. The browser accepts the records but does not restore them.
- Scene `shot_camera`: `focus` XYZ, `yaw` and `pitch` in radians, and `radius` in meters. The browser opens at the saved framing; native uses it when piloted.
- Object `keys`: sorted unique `frame` indices (0…36,000 at 24 fps) with `position`, `rotation`, and `size` as above. Native animation preview evaluates these tracks. Web physics preview accepts them but uses the base transforms.

An object can also set `animate_in_physics: true` (native playback follows position/rotation keys; `dynamic` must be false, and all keys must use the same size) and/or `contact_signal: true` (turns the object green for the rest of the simulation after its first contact). Both default to false and do not change the authored pose, material, or keys. The native runtime evaluates at 60 Hz; the optional web preview accepts the fields but does not simulate them.

A scene can have a `landscape` object with 1,089 finite `heights` in X-major order within each Z row, all in meters (−8 to 14). It spans −16 to +16 m along X and Z. Optional `trees` are sorted unique cell IDs (0 to 575); the native renderer places procedural trees at deterministic offsets and samples their base heights from the mesh. The terrain collider uses those same triangles; foliage is visual only. The browser preview accepts the field but does not render it.

A transform key can specify outgoing `easing` of `linear` (default), `smooth`, or `hold`. Native preview and animated colliders both use the same interpolation.

Dope Sheet v1 optional data: `camera_keys` is a sorted array of `{frame,camera,easing}` with the same camera structure as `shot_camera`. `rig` is a single rigid-part FK study with world `position`, a `name`, and parent-first `joints`. Each joint has a local `offset` and `rotation`, visual `part_center` and `size`, `color`, and optional local-rotation `keys` with frame and easing. The native editor evaluates both. The browser preview accepts these fields without evaluating rig and camera tracks.

In addition to Linear, Smooth, and Hold, key easing can be `ease_in`, `ease_out`, or `ease_in_out`. It is applied from each key toward its successor; legacy keys stay Linear.

The free editor camera, selection, undo history and simulated poses are transient. The native renderer adds rounded box edges and markings on wide, thin slabs. The web preview uses plain box geometry and a post-processing vignette. The two Rapier builds may diverge after contact.

See [Drop Yard](../scenes/drop-yard.json) for a complete level. The native reader is in [scene.rs](../src/scene.rs) and the web reader is in [scene.ts](../web/src/scene.ts).
