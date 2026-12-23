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

This is a one-preview-model workflow. It does not save non-camera additions,
custom LUTs, overlays, local surface reflections, browser-only effect controls,
or live rig edits. Those are separate production-project gaps. Only GLB was
round-tripped in the browser fixture; FBX, glTF companions and VRM/VRMA use the
same import path but need their own end-to-end fixtures.

Run `python web/tools/png-sequence-smoke.py OUTPUT_DIR --project` from the
repository root. The test uses Chrome with an in-memory folder picker, not
the native directory dialog.
