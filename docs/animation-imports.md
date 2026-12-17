# Animation import and rig preview

This is the **web preview** workspace. It does not import these models into the native Rust scene, rewrite an input file, create Sequencer keys, or export animation.

1. Use **Open Model** or drag one GLB, glTF, FBX or VRM into the viewport. For a textual glTF with separate resources, select the model and its matching local BIN/image files together. Remote resources and path traversal are blocked; no model is uploaded. Required Draco and KTX2/Basis compression is not supported.
2. Open **Animation & Rig**. Select an embedded clip, scrub using the mouse or arrow keys, select a speed, and choose loop or play once. Frame numbers use a 24 fps reference; imported motion is sampled in seconds.
3. For a skinned model, choose a bone and adjust its local XYZ rotation offsets during playback or while paused. These are nondestructive FK preview offsets. **Reset pose** clears only those offsets; **Show skeleton** overlays the rig.
4. For separate VRM Animation, open a VRM avatar first, then choose **VRMA motion** in the panel. The official Pixiv VRM library maps compatible humanoid tracks to that avatar. FBX and glTF embedded clips play on their own model; this workflow does not retarget arbitrary FBX animation onto a different skeleton.

The test fixtures in the animation-fixtures lab are generated locally and not published as bundled artwork. The Windows P1000 browser validation covered embedded GLB/glTF/FBX, a local glTF BIN companion, generic skinned FK offsets/reset, and a VRMA arm track on a VRM avatar. The retarget demo used a synthetic avatar, not a production character or an arbitrary vendor rig.

## Placing hands and feet with IK

Open **Animation & Rig → Limb placement (IK)**. Choose a hand or foot on a VRM, or choose the endpoint of any three consecutive bones on a skinned GLB/glTF or FBX. Pause on the pose you want and click **Pin at current pose**. The yellow diamond marks the target in viewport world space.

- **X/Y/Z** move the target from its pin location. A 100% offset is the length of both limb segments together, not the size of the model.
- **Bend** turns the elbow or knee around the line to the target. The solver keeps the original limb lengths and sampled hand or foot orientation.
- Pins stay at their world positions through playback and scrubbing. Independent arms and legs can be pinned at once. Overlapping chains cannot both control the same part of the skeleton.
- **Outside reach** means the limb stops at its closest reachable point without stretching. **Release target** restores the underlying clip plus FK offsets; **Reset pose** clears all FK offsets and IK pins.

This is a raster web-preview control for already-rigged models, not automatic rigging, weight painting, FK/IK switching or animation export. Pins are not saved to the asset. Non-uniformly scaled, reflected or degenerate chains are not solved. Generic rigs need a direct three-joint hierarchy without helper nodes between those joints.
