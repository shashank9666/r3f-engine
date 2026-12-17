# Place Actors and Volumes
Use **Add > Volumes**, or search the Place Actors panel. Volumes are oriented boxes with editable location, rotation, and size. Select one in the Outliner to edit its effect. Outlines are editor guides, not rendered solids, and never appear in Game View. The **Add > All** list contains working items only.

| Volume | What it does |
| --- | --- |
| Blocking | Fixed Rapier collider with friction and restitution. |
| Camera Blocking | Stops free perspective camera motion during Play. Does not alter authored shot cameras. |
| Physics | Overrides the Y gravity of a dynamic body whose center is inside the box. |
| Trigger | Non-blocking overlap sensor with Output Log transitions and attached actor Blueprint Begin Overlap and End Overlap events. |
| Kill Z | Bounded runtime removal of dynamic bodies entering the volume. Stop restores the authored scene. |
| Post Process | While the perspective camera is inside, overrides the level grade with the selected effect settings. Later enabled volumes take precedence; switching is immediate. |
| Cull Distance | Inside the volume, hides actors outside the configured camera distance. The shortest overlapping limit wins. This changes rendering, not physics. |

**Import Actors from R3F Level** merges actors from an R3F JSON level, including material graphs and referenced actor Blueprint classes. Imports preserve transforms, remap Blueprint IDs and resolve class-name conflicts. The source Level Blueprint, GameMode, cameras, terrain and lighting do not replace those in the destination. Undo reverses the import in one step.

The browser preview accepts these scenes and supports invisible Blocking colliders; other volume effects and Blueprint logic run in the native editor. The engine does not yet provide navmesh, level-streaming, audio, Lightmass, or PCG volumes, or Unreal marketplace integrations. Optional browser rendering libraries do not supply these missing runtime systems.
