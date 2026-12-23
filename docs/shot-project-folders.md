# R3F shot project folders

In desktop Chrome or Edge, use **File > Save Project Folder** and choose a parent
directory. R3F writes a new `*.r3f-project` folder without overwriting an earlier
save. To restore it, use **File > Open Project Folder** and choose the folder that
contains `project.json`. Legacy scene + probe folders still open here.

A shot project contains the base scene, scene lighting and core post values,
world reflection settings, perspective/orthographic cameras and their transforms
and lenses, and the per-clip camera cut tracks at 24 fps. It keeps source files in
`models/` and, if imported, the current VRMA in `animations/`. The active clip and
camera preview choice are restored. Cut frames in JSON are zero-based.

Use **Add > Import model into scene** to add another actor. Select it in
the Outliner and set **Actor Animation** in Object Properties. Each actor has
its own clip, start frame, speed, and loop setting. For a VRM actor, **Import
Actor VRMA** appends a motion to that actor's clip list. Choose **Blend to clip**
to crossfade to a second clip. Blend start is a one-based frame on the 24 fps
timeline; duration is in frames. The second clip starts at its frame zero and
the weight eases in and out. PNG export samples those weights and poses from
the same clock as the primary model. Without a primary animation, actors still
preview with the simulation clock, but PNG export requires a primary clip.
Project folders preserve actor source models, imported VRMA files, transforms,
visibility, clip choices and transition timing.

### Arrange multiple clips

With an actor clip selected, click **Enable Clip Strips** in **Actor Animation**.
Set the source with **Add clip**, then **Add Clip Strip**. Set each strip's start,
source In/Out, playback speed and incoming fade from Object Properties. Starts
and source frames are one-based in the UI (24 fps). The preceding pose holds
through gaps. Each incoming strip takes over at its start and can crossfade
with its immediate predecessor; fades cannot overlap each other. Click a strip
in the visible lane to select its actor and seek to its start.

This is one sequential lane per actor (up to 64 strips), using the primary
clip's playback/export range. Enablement, trims, speeds, fades and the order
are portable. Returning to single-clip mode discards that actor's strip edits
and restores its original single-clip settings. Graph editing, layered face
and body actions, independently sized sequences, dialogue sync and live rig
edit persistence remain open. Non-model/camera additions, custom LUTs, overlays,
local surface reflections and browser-only effect controls remain out of scope
for project save.

Run `python web/tools/png-sequence-smoke.py OUTPUT_DIR --project` from the
repository root. The test uses Chrome with an in-memory folder picker, not
the native directory dialog. Use `--actors` for multi-actor timing or `--strips` for the three-strip timeline fixture.
For the real-avatar fixture, add `--vrm --vrm-a=PATH --vrm-b=PATH --motion=PATH`
instead. Use two local VRM files and a suitable VRMA file. The fixture retains
only the output comparison and does not require committing those assets.
