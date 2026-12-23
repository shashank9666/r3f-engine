# World reflection probe (web editor)

Open **World Settings → World Reflection Probe** and enable it in paused Rendered view.
Set X/Y/Z in scene units, select 64, 128 (default), or 256 pixels per cube face, then use
**Bake World Reflection** after moving the probe or changing the set. Strength changes live.
The capture sees geometry outside the current view. It is reused during playback and video
export; it is not a live mirror, SSR, ray tracing, or per-object parallax correction.

This is one shared environment for PBR materials without their own environment map.
The existing **Bake Local Reflection** in Object Properties still overrides the world
map for that selected mesh. A visible Environment/HDRI object takes precedence; hide it
to activate the world probe. Use the local bake when a hero prop needs a more accurate
reflection origin. No GPU texture or still image is stored.

**File → Save Project Folder** stores the base scene and probe metadata in
`project.json`. **Open Project Folder** rebuilds the cube at the stored location
in paused Rendered view. The folder can also store a preview model and authored
cameras and cuts; see [shot project scope](shot-project-folders.md). Non-camera
scene additions and local surface reflection overrides are not saved.

The editor uses a bounded, explicitly refreshed cubemap rather than a per-frame
multipass effect. The next comparison is dynamic on-screen detail with a cubemap
fallback and a matched motion test; this feature does not claim Flax parity.
