# Native placement and camera moves

Use the Add toolbar dropdown to search placeable items, browse Basic, Shapes and Cinematic, or open the floating Place Actors panel. Recent items are remembered in this editor session. Content Drawer is the existing browser for bundled content; Open R3F Level opens a scene instead of importing it into the current one. The editor does not offer Epic marketplace actions or advertise unsupported formats or actor types.

Cinematic opens these tools:
- **Shot Camera from View** creates the level's shot camera from the current perspective pose. If the camera already exists, the existing pose is preserved. The viewport's **Save view as Shot Camera** is the explicit replacement command.
- **Camera Rail Move** makes an eased, straight camera-relative sideways move. **Camera Crane Move** makes an eased vertical move. Both translate the eye and target together, and let you choose a signed distance.
- **Camera Shake** makes nine deterministic keys over the chosen range with the exact original orientation at both ends.
- **Level Sequence (Sequencer)** opens the current level timeline.

Moves are authored into the existing shot-camera track, can be retimed, and can be undone in a single step. The editor refuses to overwrite any key in the requested inclusive frame range. They are editable motion presets, not independent rig actors, spline assets, or a camera shake emitter. There is one shot-camera track per level.
