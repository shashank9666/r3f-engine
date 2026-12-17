# Static Mesh Editor

Select a box, sphere, or fracture piece in the level and click **Open Static Mesh Editor** in Details. Orbit, pan, zoom, switch projection, and choose Lit, Unlit, Wireframe, or Normals without editing the level camera. **Frame Mesh** (F) resets the inspector camera; G toggles the inspector grid. Escape or Back returns to the level.

Mesh statistics use submitted renderer geometry, not authored unique point counts. The bounds use the visible geometry's local, scaled size. Native primitives currently have one material slot and no UV streams or LOD variants. **Open Material Graph** opens the selected actor's material in a separate editor.

Collision uses one Rapier collider: Automatic selects box, sphere, or convex hull based on the shape; Box Bounds generates a fitted local cuboid without altering the visible mesh. Show Collision draws the actual box extents and principal outlines for Auto. Friction and restitution apply the next time you press Play. Changes persist with the actor in the project and support the same save/undo workflow as other Details fields. This is an inspector for supported built-in geometry; mesh asset reimport, sockets, UV views and LOD generation are not implemented.
