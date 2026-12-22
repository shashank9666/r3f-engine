# Animation import and rig preview

This is the **web preview** workspace. It does not import these models into the native Rust scene, rewrite an input file, create Sequencer keys, or export animation.

1. Use **Open Model** or drag one GLB, glTF, FBX or VRM into the viewport. For a textual glTF with separate resources, select the model and its matching local BIN/image files together. Remote resources and path traversal are blocked; no model is uploaded. Required Draco and KTX2/Basis compression is not supported.
2. Open **Animation & Rig**. Select an embedded clip, scrub using the mouse or arrow keys, select a speed, and choose loop or play once. Frame numbers use a 24 fps reference; imported motion is sampled in seconds.
3. For a skinned model, choose a bone and adjust its local XYZ rotation offsets during playback or while paused. These are nondestructive FK preview offsets. **Reset pose** clears only those offsets; **Show skeleton** overlays the rig.
4. For separate VRM Animation, open a VRM avatar first, then choose **VRMA motion** in the panel. The official Pixiv VRM library maps compatible humanoid tracks to that avatar. FBX and glTF embedded clips play on their own model; this workflow does not retarget arbitrary FBX animation onto a different skeleton.

## VRM avatars: face keys and the full rig

**Open VRM** (or drag a `.vrm` into the viewport) selects an avatar exported from VRoid Studio or any other VRM exporter. **VRM 1.0 is the preferred spec** and loads natively; **VRM 0.x** files load through the same pipeline and are normalized on import (rotation, humanoid names, blendshapes become expressions), which the footer reports as `VRM 0.x → 1.0`.

Once selected, the panel describes the avatar it found:

- **Bones** — the complete poseable rig, grouped in the bone picker as *Body*, *Face* (eyes and jaw), *Fingers* (all five fingers per hand, three joints each) and *Tail, ears & extras*. The extras group is every non-humanoid `Bone` in the file: tails, furry ears, hair and accessories, discovered by traversing the raw skeleton. Humanoid bones are posed on their normalized twins so `vrm.update()` keeps the solve; duplicate bone names are numbered.
- **IK chains** — the four limb chains plus a three-joint chain per finger and one per contiguous extension run (three tail or ear bones hanging together). A chain rooted on a humanoid bone is skipped because `vrm.update()` rewrites that root. The existing pin rules apply: overlapping chains cannot both be pinned.
- **Face keys** — every expression the avatar carries, presets (Mouth A/I/U/E/O, blink, happy, angry, sorrow, relaxed, look directions…) and custom blendshapes, each with a weight slider.

Face keys land on the timeline like any other channel. Drag a slider to preview a shape live; once an expression has keys the same slider edits the key at the playhead, so scrub or play to review the result. **●** writes a key at the current frame, **×** clears that expression's keys, and **Clear face keys** removes them all. Keys snap to the 24 fps display grid and replace a key already sitting on that frame; a keyed clip called *Face keys* appears in the clip list automatically, so avatars with no embedded animation still have a transport to key against. Weights are linearly sampled between keys. This is preview state only: keys are not written to the file and are not exported.

### 10-second demo dance

`web/public/dance.vrma` is a 10 s looping VRMA dance (120 BPM, 20 beats) with five two-second phrases — alternating arm pumps, side sway, knee dips, torso twists and a two-arm finale — plus hips translation and Happy / Mouth A / Blink expression tracks. Open any VRM avatar, then use **VRMA motion** (or drag `dance.vrma` into the viewport) to play it on that avatar. The clip's expression tracks drive the face automatically; dragging a face slider previews an override until you switch clips, and keyed face expressions take precedence.

Regenerate it with `node tools/make-dance-vrma.mjs [out.vrma]` from `web/`.

## Placing hands and feet with IK

Open **Animation & Rig → Limb placement (IK)**. Choose a hand or foot on a VRM, or choose the endpoint of any three consecutive bones on a skinned GLB/glTF or FBX. Pause on the pose you want and click **Pin at current pose**. The yellow diamond marks the target in viewport world space.

- **X/Y/Z** move the target from its pin location. A 100% offset is the length of both limb segments together, not the size of the model.
- **Bend** turns the elbow or knee around the line to the target. The solver keeps the original limb lengths and sampled hand or foot orientation.
- Pins stay at their world positions through playback and scrubbing. Independent arms and legs can be pinned at once. Overlapping chains cannot both control the same part of the skeleton.
- **Outside reach** means the limb stops at its closest reachable point without stretching. **Release target** restores the underlying clip plus FK offsets; **Reset pose** clears all FK offsets and IK pins.

This is a raster web-preview control for already-rigged models, not automatic rigging, weight painting, FK/IK switching or animation export. Pins are not saved to the asset. Non-uniformly scaled, reflected or degenerate chains are not solved. Generic rigs need a direct three-joint hierarchy without helper nodes between those joints.
