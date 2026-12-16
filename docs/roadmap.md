# Editor roadmap

The goal is to build a level, test gameplay, and cut a short camera sequence in one desktop project. The native editor and the optional web preview share a file format. Each new scene feature needs an explicit preview behavior and a test that opens an older scene.

## Available in 0.2.0

- Place boxes and spheres, move, rotate and scale them with optional snapping, and edit their transforms in the inspector.
- Search the Outliner, group actors by mobility, edit properties in Details and add primitives from the Content Drawer.
- Switch between lit surfaces, unlit colors, wireframes and world normals. Expand the viewport with F11.
- Simulate dynamic and fixed bodies. Pause, step and stop without overwriting the level.
- Save and reopen a scene locally or preview it in React Three Fiber.

## Proposed milestones

The order reflects dependencies between tools. Each row describes a hands-on test for the milestone.

| Milestone | Editor work | Completion test |
| --- | --- | --- |
| 1. Level layout | Orthographic views, fly navigation, local and world axes, transform pivots, parenting and multi-selection | Arrange a staircase from a top view, rotate it as a group, undo the edit and reopen it |
| 2. Content and materials | Asset drawer, glTF and GLB import, stable asset IDs, mesh inspection, texture slots and a material preview sphere | Import a model once, place two instances and update their shared material |
| 3. Terrain and lighting | Heightmap tiles, brush radius and falloff, raise, smooth, flatten, paint, sun and sky controls | Sculpt a valley, undo one stroke and roll a Rapier sphere down the saved slope |
| 4. Cameras and animation | Camera objects, lens controls, picture-in-picture preview, keyframe tracks, timeline scrubbing and cuts | Animate a five-second camera move, scrub back to frame zero and play the shot from the camera |
| 5. World building | Editable splines, instance distribution, foliage tools, seeds, collision proxies and level of detail | Draw a path through the valley, scatter props along its edges and regenerate the same layout on reload |
| 6. Gameplay | Input maps, character movement, behavior components, events, visual scripting and reusable prefabs | Walk through the scene, trigger an object and reset the simulation from the editor |
| 7. Delivery and scale | Runtime-only player, project packaging, frame profiling, streaming and per-platform build settings | Run an exported game on a second PC without the editor or a development server |

Further work includes skeletal animation, mesh editing, fracture simulation and node-based materials. The roadmap describes intended workflows and does not commit to release dates.
