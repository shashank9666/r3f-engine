# Native editor menus and render output

The Windows editor takes its menu layout from the supplied references, but only shows real engine actions.

- **File:** Search the menu, create and open levels/projects, reopen recent files, open the Content Drawer, and save or export. Import and export operate on R3F JSON. Export All and Export Selected create new files rather than changing the working project's save path. There is no project ZIP or multi-file Save All.
- **Edit:** Actor Cut, Copy, Paste, Duplicate, Delete, selectable Undo History, editor preferences, a searchable keyboard shortcut reference, and World Settings. Actor clipboard shortcuts do not override focused text input. Shortcuts are not remappable.
- **Window:** Search existing windows and viewport controls. Environment Light Mixer directly edits the native sun, sky, clouds, and haze. Post Processing, Outliner, Layers, Details, World Settings, Sequencer, Place Actors, Output Log, and Diagnostics are reachable from the menu.
- **Build:** Validate the level or rebuild its actual landscape geometry and, when configured and populated, foliage proxies. The log reports counts. Lighting Info reports real-time settings; there are no dummy commands for lightmap baking, precomputed visibility, navigation, PCG, texture streaming, or World Partition.

## Quick Render and Movie Render Queue

Open the camera dropdown on the top toolbar. Choose a viewport still, shot-camera still, keyed sequence through the shot camera, or keyed sequence through the current viewport camera. Choose dimensions, an inclusive frame range, and an output folder in Quick Render Settings. Queue jobs freeze scene data at submission, so edits won't change frames midway through a job. Outputs are scene-only, without editor labels, grids, and gizmos.

Stills and sequence frames are PNGs. At 24 fps, a range of 0 through 23 is one second. For MP4, enable **Also encode MP4 (FFmpeg, video only)** before queuing a sequence. The app needs FFmpeg with libx264 on PATH; odd dimensions are padded to the nearest even dimensions for H.264. The original PNGs remain available even if MP4 encoding fails. Each job has a new output folder. Cancel After This Frame keeps completed PNGs and does not start encoding an incomplete sequence.

Exports sample authored transform, rig, and camera keys; they do not bake a live physics simulation, motion blur, or dialogue audio. Shot-camera output requires a saved/keyed Shot Camera. Render Queue works on the current level; it is not Unreal's renderer or project packager.


### Viewport orbit sensitivity

The viewport speed button and **Edit > Editor Preferences** expose **Orbit Speed** (0.05× to 4×, default 1×). It changes how far the perspective camera rotates around its pivot for a given drag, not the WASD travel speed. **F** focuses the selected actor. **Alt + left-drag** orbits without grabbing the gizmo or applying a landscape brush; regular orbit dragging is still available. This is a per-session editor setting.
