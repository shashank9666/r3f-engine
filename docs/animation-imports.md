# Animation import and rig preview

This is the **web preview** workspace. It does not import these models into the native Rust scene, rewrite an input file, create Sequencer keys, or export animation.

1. Use **Open Model** or drag one GLB, glTF, FBX or VRM into the viewport. For a textual glTF with separate resources, select the model and its matching local BIN/image files together. Remote resources and path traversal are blocked; no model is uploaded. Required Draco and KTX2/Basis compression is not supported.
2. Open **Animation & Rig**. Select an embedded clip, scrub using the mouse or arrow keys, select a speed, and choose loop or play once. Frame numbers use a 24 fps reference; imported motion is sampled in seconds.
3. For a skinned model, choose a bone and adjust its local XYZ rotation offsets during playback or while paused. These are nondestructive FK preview offsets. **Reset pose** clears only those offsets; **Show skeleton** overlays the rig.
4. For separate VRM Animation, open a VRM avatar first, then choose **VRMA motion** in the panel. The official Pixiv VRM library maps compatible humanoid tracks to that avatar. FBX and glTF embedded clips play on their own model; this workflow does not retarget arbitrary FBX animation onto a different skeleton.

The test fixtures in the animation-fixtures lab are generated locally and not published as bundled artwork. The Windows P1000 browser validation covered embedded GLB/glTF/FBX, a local glTF BIN companion, generic skinned FK offsets/reset, and a VRMA arm track on a VRM avatar. The retarget demo used a synthetic avatar, not a production character or an arbitrary vendor rig.
