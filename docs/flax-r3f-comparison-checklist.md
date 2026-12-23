# Flax 1.13 vs R3F Engine: cinematic parity checklist

This compares the **R3F web editor** with Flax as a visual and workflow reference, not a port of Flax or a comparison against the separate Rust3D/FourJS projects. Scope: make, edit, preview and deliver a cinematic short on a **Quadro P1000 / 4 GB** without hardware ray tracing. Do not infer web feature support from native features. Baseline: local Flax 1.13, source reference `9967750`; R3F reflection baseline `3f7796c` plus the AA changes described below.

**Verified** = passed the specific proof listed, not full parity. **Partial** = implemented or prototyped, narrower than the goal or awaiting a comparison. **Gap** = unproven in this workflow or not wired. **Out of scope** = not needed for the short-film goal. P0 is current critical path; P3 is deferred research.

5 verified · 49 partial · 11 gaps · 1 out of scope. These are coverage counts, not a percentage of engine parity.

## Comparison procedure

1. Use identical GLB assets, UVs/PBR inputs, light positions and directions, camera frustum/orbit and animation times. Fix resolution, aspect, the output transfer function and render scale. Save both untouched and gray-card-matched frames; do not apply the daylight +2.28 EV offset to other scenes.
2. Benchmark motion and stills separately. Keep timestamps and labeled frames; inspect rail edges, window glass, trees, faces, floor reflections, moving contacts, and exposure continuity. Vary one effect at a time.
3. Confirm both engines are on the same adapter for a speed comparison. Record browser/driver/backend, output size, median and p95 frame time, dropped frames, and feature switches. A GIF's playback rate is not renderer FPS. Keep screenshots and export comparisons separate from performance claims.
4. A row closes only when a working entry point, proof file/test, constraints, and relevant capture/export match are recorded. Look at render and encode costs separately.

## Comparison harness

| ID | Rank | State | Area | R3F today vs reference | Acceptance check |
|---|---|---|---|---|---|
| C01 | P0 | Verified | Matched daylight frame | GLB + 960×540 locked camera; +2.28 EV Flax gray-card normalization in that scene only | Repeat without changing materials or lights; record raw and normalized outputs. |
| C02 | P0 | Verified | Matched shadow slide | 24 sampled frames over 3 s, Flax / R3F default / filtered | Compare the same shadow edge, extent, and temporal movement; these are not FPS readings. |
| C03 | P0 | Partial | Same-GPU and backend labeling | Both renderers confirmed on the P1000 for the shared 1080p AA visual test. A matched GPU timing pass is still needed. | Run both on P1000 with adapters recorded; label WebGL/ANGLE vs Flax D3D11, no mixed-adapter ranking. |
| C04 | P0 | Partial | Repeatable fixtures | Synthetic AA fixture and runner tracked; earlier matched captures remain local. | Version camera path, frame clock, scene assets, grade, switches and reference captures. |
| C05 | P1 | Partial | Benchmark capture manifest | AA runner writes adapter, dimensions, frame metrics, and reference deltas as JSON. | Capture versions, GPU, driver, internal size, DPR, shutter, frame times and pass toggles. |
| C06 | P1 | Gap | Scene suite | Daylight material setup verified; other cases not matched | Add interior/wet floor, foliage outdoors, night/emissive and 15-second two-character dialogue fixtures. |

## Lighting, shadows and reflections

| ID | Rank | State | Area | R3F today vs reference | Acceptance check |
|---|---|---|---|---|---|
| L01 | P0 | Partial | Exposure and color output | ACES/EV work; browser versus Flax normalization is fixture-specific | Use gray, white, bright emissive and color chart; compare direct/composer/export. |
| L02 | P1 | Partial | Direct light controls | Sun and hemisphere in web viewport; light authoring needs per-type review | Directional, point, spot and area-equivalent photometry; verify intensity, range, color and bounds. |
| L03 | P1 | Partial | Sky and image-based lighting | Drei sky and HDRI environment available | Check rotation, HDRI background independence, diffuse fill and glossy orientation. |
| L04 | P1 | Partial | Shadow filtering | Directional PCF softness passes the benchmark; not Flax shadow-cache parity | Test sun, spot and point edges, thin geometry, bias and resolution scaling. |
| L05 | P1 | Partial | Contact shadows | Drei planar ground contact tested in paused view only | Under moving character and props; compare to Flax per-light contact rays. |
| L06 | P2 | Gap | Wide outdoor shadow range | No matched cascades or stable split strategies verified | Orbit over outdoor set, look for seams, swimming and hard distance cutoff. |
| L07 | P2 | Partial | Shadow caching | Paused GLB BakeShadows path; no like-for-like cache timing | Move a dynamic caster with static scenery and show shadows remain correct. |
| L08 | P0 | Verified | Local hero-object reflection | One cubemap on selected glossy target; no other material changed in original proof | Keep select, bake, clear; compare control mesh and confirm export. |
| L09 | P0 | Verified | Shared world probe | Static 360° cube stays valid as a visible prop leaves the camera; settings restore in base-scene Chrome test | Check neutral, glossy and rough materials, HDRI priority, re-bake and file persistence. |
| L10 | P0 | Partial | Live screen-space detail | Opt-in prototype traces one opaque PBR receiver in perspective mode | R3F Chrome check: reflection followed the moving red target, but the color was weak and edging visible; the no-hit frame matched baked-only. Grade/AA and export comparisons remain open. |
| L11 | P1 | Gap | Reflection volumes and parallax | One shared origin plus manual hero-object override | Two adjacent rooms; test nearest volume, blending, planar surfaces and off-camera fallback. |
| L12 | P1 | Gap | SSR temporal stability and roughness | Prototype is bounded screen-space only | Camera pans and occlusions; check popping, edge holes, alpha, roughness levels, no ghosts. |
| L13 | P1 | Partial | Ambient occlusion | SSAO / N8AO controls; this is not bounce light | Compare small creases, contact shadows through motion and the absence of broad geometry halos. |
| L14 | P2 | Gap | Static diffuse bounce / lightmaps | World probe is not spatial diffuse GI | Match colored bounce and shadowed corner in room; evaluate a baked lightmap first. |
| L15 | P3 | Gap | Dynamic diffuse GI | No Flax-like DDGI or SDF system in web editor | Defer until measurements justify it; no RTX requirement. |

## Materials, geometry and environment

| ID | Rank | State | Area | R3F today vs reference | Acceptance check |
|---|---|---|---|---|---|
| M01 | P0 | Partial | PBR benchmark | Glossy and matte sample meshes compared; inputs and tone need fuller isolation | Use same albedo/metal/roughness/normal/AO maps and compare roughness steps. |
| M02 | P1 | Partial | glTF/GLB texture fidelity | Import available | Check sRGB base color/emission, linear roughness/metal/normal, UV transforms, double-sided settings. |
| M03 | P1 | Partial | Alpha cutout, transparency and glass | Three materials and media paths exist; no wet-scene comparison | Test rails through glass, alpha foliage, overlapping panes and correct render order. |
| M04 | P1 | Partial | Wet materials / clearcoat / transmission | Drei materials exist, not equivalent to unified editor workflow | Author rough puddle, clearcoat and glass; compare reflections and controls on real assets. |
| M05 | P2 | Partial | Textured materials and instances | Base scene graph limited; not Flax node/instance workflow | One reusable parent material and variants; compare clone/relink/serialization. |
| M06 | P2 | Partial | Projection decals | Add menu places decals | Test align, depth bias, moving receiver, material channels and reopen. |
| M07 | P1 | Partial | Sky, clouds and fog | Outdoor preview paths exist; not a full Flax atmosphere | Match horizon, wind, clouds and exposure; track no clipping planes or horizon seams. |
| M08 | P2 | Gap | True volumetric lighting | God rays are screen-space; no matched lit 3D fog | Use moving shaft behind occluder, density layering and bounded fallbacks; no fake parity. |
| M09 | P2 | Partial | Terrain tools and heightmaps | Native features do not establish web editor parity | Verify web terrain import, editable scale, seams, height/material layers and persistence. |
| M10 | P2 | Partial | Foliage and repeated set dressing | Drei/Three instancing available; no stress proof | Brush placement, LOD, wind and 10k instances with frametimes. |
| M11 | P2 | Partial | Particles and atmospheric effects | Emitter editor exists; full asset workflow incomplete | Deterministic seed, spawn/update, sprite blending, motion and export. |

## Postprocessing and camera

| ID | Rank | State | Area | R3F today vs reference | Acceptance check |
|---|---|---|---|---|---|
| P01 | P0 | Verified | AA edge quality | Visual 1080p comparison against Flax on P1000 passed for rail edges and masked leaves. R3F also measured at 720p. This is spatial AA only. | Use narrow rail and alpha cutout; compare aliasing at 100% crop. |
| P02 | P0 | Partial | Temporal AA | Opt-in static eight-sample resolve; the first cut frame and moving view fall back to SMAA. No object motion vectors or in-motion reprojection. | Static settle and cutoff verified; full dynamic TAA, skinned-motion ghosting, and capture parity remain open. |
| P03 | P0 | Partial | Post stack and output gamma | Composer paths work; direct and capture equivalence not proven for whole stack | Run toggle matrix and compare in linear/HDR and final sRGB. |
| P04 | P1 | Partial | DOF and focus | Bokeh options and depth tools present | Rack focus between two near faces; no halos at silhouette or focus breathing unless authored. |
| P05 | P1 | Partial | Motion blur | Camera shutter reprojects depth; not skinned/model motion vectors | Test static cam + moving actor, moving cam, cuts and paused start; object blur separate. |
| P06 | P1 | Partial | Bloom and emissive | Additive Bloom preserves scene detail by default. Static WebM regression passed in Add and Normal modes. | Match Flax emissive threshold and highlights at locked exposure; verify moving lights. |
| P07 | P2 | Partial | Color grading and LUTs | LUT and saturation/contrast controls present | Reopen project, reference chart and export; ensure no double transforms. |
| P08 | P2 | Partial | Lens effects | Vignette, lens flare, distortion, grain etc. available | Match subtle cinema preset; check safe frame, alpha and blend options. |
| P09 | P2 | Gap | Per-shot/volume effects | Native schema and web global overrides are not proof of blended authored volumes | Blend exposure and DOF through room volumes, priority and camera override. |
| P10 | P0 | Partial | Shot cameras and framing | Perspective and orthographic cuts are editable and sample the right camera in PNG export. | Check animated camera channels, safe frame and exact aspect/overscan. |
| P11 | P1 | Gap | Filmback and focal length matching | Current baseline is FOV matched, not physical lens parity | Document vertical/horizontal FOV, filmback and focal-length equivalence. |

## Editor, assets and animation

| ID | Rank | State | Area | R3F today vs reference | Acceptance check |
|---|---|---|---|---|---|
| E01 | P0 | Partial | Project open and save | Base scene + probe file workflow verified via browser test picker; asset API is not a complete UI | Round-trip a real project with imported GLB, VRM, HDRI, media and post settings; test native picker. |
| E02 | P0 | Partial | Viewport tools and properties | Selection, Move/Scale, Blender-style menus, Object vs World exist | Verify rotate, multiselect, gizmo orientation, snap, keyboard and Undo across common tools. |
| E03 | P0 | Partial | Drei tools in real scene | Add catalog and Properties integrate many; docs/drei-editor-coverage.md lists gaps | Test actual editing, discoverability, copy/delete/undo and project reload, not demo count. |
| E04 | P1 | Partial | Outliner hierarchy | Scene items, selection and object properties; no Flax-like hierarchy comparison | Group, search, reparent preserving world transform, hide and restore. |
| E05 | P1 | Partial | Content browser and references | Local imports available; full folder-managed asset catalog not verified | Reuse models and materials, thumbnails, relink a moved file and report missing sources. |
| E06 | P1 | Partial | Workspace modes and docking | Viewport shading modes and fixed layout available | Restore layout and retain camera/editor state across workspaces; parity not assumed. |
| E07 | P0 | Partial | Rig import and compatibility | GLB and two textured VRM actors passed project save/reopen with embedded or imported clips. | Check FBX and glTF companions, additional VRM rigs, axes, scale, and contact with a production scene. |
| E08 | P0 | Partial | Body animation, IK and face | Targeted IK and facial tests exist; editable film-level retargeting still needs proof | Foot glide, planted feet, arcs, asymmetrical breathing, blink and expression edits on both rigs. |
| E09 | P1 | Partial | Retargeting and action reuse | VRMA can be imported separately on each actor and saved; two distinct avatars played the same source motion. | Retarget walk/idle with foot contact and root motion, then verify separate FBX sources. |
| E10 | P1 | Partial | Curve editor and action layering | Per-actor sequential clip strips with trims, retiming and crossfades; no graph or separate face/body layers | Edit tangent, retime, blend, layer face/body separately and undo. |
| E11 | P0 | Partial | Shot timeline and cuts | Project folders retain cut tracks, cameras, and each imported actor’s clip selection, start, speed and loop. | Verify a real multi-actor five-shot dialogue sequence, clip layering and screen direction. |
| E12 | P1 | Partial | Dialogue, audio, subtitles | Video audio capture and production workflow available; exact sync not proven | Match spoken syllables to visemes and closed caption frames; test seek and audible export. |
| E13 | P2 | Partial | Physics, collisions and fracture | Rapier and web/native scene preview support; not a game simulation parity goal | Verification for cinematics: prop drop, collision, repeatable reset and baked output. |

## Delivery, performance and stability

| ID | Rank | State | Area | R3F today vs reference | Acceptance check |
|---|---|---|---|---|---|
| D01 | P0 | Partial | Same viewport/export effects | Decoded full-viewport and 9:16 WebM verified for ACES/EV, SMAA and static Bloom. DOF/SSR/probes keep this partial. | Compare decoded before/after frames, same grade/AA/DOF/reflections; allow codec loss. |
| D02 | P0 | Partial | Video formats and duration | Short browser WebM + portrait/audio verified. Cold 1.25 s and long recordings are not verified. | Exercise 15s, 60s and multi-minute streaming at 24/30 fps in landscape and 9:16; report drops. |
| D03 | P1 | Partial | Deterministic frame stepping and image sequence | Render → Export PNG Sequence samples the selected clip at frame / fps. An animated GLB produced 13 byte-identical frames across two repeated exports. | Verify VRMA and face keys, animated cameras between cuts, physics, time-dependent post effects, and audio alignment. |
| D04 | P1 | Gap | GPU encoder availability | Browser capture may use software encoding; GPU render is separate | Expose chosen encoder where detectable and measure render vs encode; no FFmpeg required. |
| D05 | P0 | Partial | Frame budget on Quadro P1000 4GB | First timed R3F microbenchmark verified on P1000; no matched Flax or production-scene budget claim. | Record median/p95 GPU/CPU frame time at 720p and 1080p; target ≤41.7 ms sustained at 24 fps. |
| D06 | P1 | Partial | Pass-level GPU timing | Disjoint-aware GPU frame timers in AA fixture; true pass-level timings still open. | Timer queries where available, budget snapshots, disjoint handling and warm-up runs. |
| D07 | P1 | Partial | Quality scaling and GPU limits | DPR, render scale and GPU-gated passes available | Low/mid/high quality, context loss, invalid assets and shader error fallback. |
| D08 | P2 | Gap | LOD/culling and texture budget | No matched heavy scene or VRAM claim | Measure draw calls, geometry and texture residency under long outdoor shot. |
| D09 | P0 | Partial | Regression checks | Unit tests and Chrome smoke paths exist | CI repeatable fixtures for post, motion, project round-trip, fullscreen resize and export. |
| D10 | P2 | Out of scope | Flax engine-level parity | R3F is an animation editor on a browser renderer | Do not clone Flax’s scripting/runtime, gameplay/networking stack, console targets or render backend. |

## Next passes, in order

1. **WebM matches Rendered view (D01, P03, P04, P06).** Bloom off/on smoke checks and frame replacement are in place. Next test a visible DOF rack and compare corresponding viewport and decoded frames.
2. **Reflections and lighting (L08–L15, M03, M07).** Compare a glossy ball, a rough receiver, and a wet floor as a prop moves on and off screen. Verify the baked fallback, glass and cutout foliage, moving contact shadows and one baked interior bounce test. Keep SSR opt-in until artifacts and cost are known.
3. **15-second production fixture (E01, E07–E12, D01–D03).** Two VRMs, five editable cuts, planted feet, expression keys, and synced dialogue. Reopen the full project, then export landscape and 9:16 with the same effects.
4. **Long exports and performance (D02, D04–D09).** Verify 60-second and multi-minute browser WebMs without FFmpeg. Measure dropped frames and separate render and encode cost at 720p and 1080p on the P1000.
5. **Deferred research (P02, L15).** The matched spatial AA check is done. Keep SMAA for moving shots while dynamic TAA and dynamic diffuse GI remain open; neither is required for the first production fixture.

## Evidence log

- R3F SSR smoke: 768×432 Chrome, 50% trace size, perspective camera, ACES and FXAA; no statement about GPU speed. Red-color floor pixels moved from the left test region to the right as the target moved. The no-hit floor crop had zero mean channel difference to baked-only. Visible color is weak and the silhouette can outline; do not enable by default or call it production-ready.
- SSR is one opaque PBR receiver, full-scene prepasses at a reduced size, no ray tracing, no stereo, no multi-bounce, no material roughness-aware/historical resolve. Probe or material reflection remains on pixels with no valid SSR hit. Verify transparency, roughness and export before promoting the option.

## R3F anti-aliasing motion run

- Verified adapter: NVIDIA Quadro P1000, ANGLE D3D11, WebGL 2, headless Chrome. Frame timer queries sampled 72 frames per mode after 24 warm-up frames; p95 varied in this short run. Around 16.7 ms between browser callbacks reflected refresh pacing, not uncapped speed. The result is a controlled R3F microbenchmark, not a Flax speed ranking or a guarantee for a full film scene.
- A locked slide through fine railings and alpha-cutout leaves, ACES, fixed DPR and render resolution. Each mode is compared at three identical positions against that renderer's 2x spatial reference, box-downsampled. RGB delta is an image-fidelity check, not a standalone measure of temporal flicker.

| Render resolution | AA | GPU ms median | GPU ms p95 | RGB delta to 2x reference (lower is better) |
|---|---|---:|---:|---:|
| 1280x720 | Off | 0.42 | 0.55 | 1.211 |
| 1280x720 | FXAA | 1.15 | 1.27 | 1.215 |
| 1280x720 | SMAA High | 5.80 | 17.15 | 1.104 |
| 1280x720 | 4x MSAA | 4.77 | 18.57 | 1.015 |
| 1920x1080 | Off | 0.68 | 16.89 | 0.798 |
| 1920x1080 | FXAA | 1.51 | 17.79 | 0.818 |
| 1920x1080 | SMAA High | 4.06 | 18.32 | 0.738 |
| 1920x1080 | 4x MSAA | 15.01 | 17.36 | 0.671 |

Recommendation for this scene: **FXAA** for the cheapest preview; **SMAA High** for a middle ground; **4x MSAA** for the cleanest test result when there is budget. At 1080p, 4x MSAA was closest to the spatial reference but had the highest median cost. Keep temporal AA and the exact Flax comparison open.

Reproduce from the repository root in Windows with existing web npm dependencies, desktop Chrome, Python Pillow and Playwright:

```powershell
python web/tools/aa-motion/run.py D:\R3F-AA
```

The runner records the actual renderer. Optional `--adapter-luid=HIGH,LOW` and `--expect-gpu=NAME` affect only the temporary Chrome process. See [Chromium's adapter selector](https://chromium.googlesource.com/chromium/src/+/master/ui/gl/gl_switches.cc). The fixture writes a panel per resolution and a results JSON. It does not change Windows graphics preferences.

## Matched Flax AA visual pass

- 1920×1080, vertical FOV 45°, near/far 0.20/100 m, same camera endpoints, and 12 sampled positions. R3F rendered its fixture and exported those same meshes, transforms and cutout texture to GLB for Flax. Both reported NVIDIA Quadro P1000 with D3D11; Chrome rendering used ANGLE.
- Captured 36 R3F frames (off, FXAA, SMAA High) and 48 Flax 1.13.7015.2 frames (off, FXAA, SMAA, TAA). The Flax TAA camera advanced between sampled frames to warm and use the history. The comparison sheet uses 1:1 crops, not a downscaled full frame.
- Flax kept the raw captures and a second visibility pass with a flat sky and +3 EV in that fixture only. Lighting and tone response are **not** identical, so this is a geometry/edge comparison, not a cross-engine pixel/color score. Screenshot readback and differences in frame submission make this unsuitable for a Flax vs R3F speed claim.
- R3F SMAA reduced obvious stair-stepping on the diagonal rail versus Off. In the Flax TAA crops, the rail and mask edges are softer, but some thin fence posts trail during the move. Retain SMAA for a predictable no-history option. The R3F temporal gate remains: moving silhouettes and alpha cutouts, no first-frame history after a camera cut, and visible ghosting checks.
- Local proof: `Flax vs R3F - AA Motion.gif` and `Flax vs R3F - AA Crops.png`. The GIF plays sampled camera positions, not renderer frame rate.

## Experimental static temporal preview (R3F)

Enable **Post Effects → Anti-Aliasing & Quality → Static temporal (Experimental)**. It combines up to eight centered subpixel samples in a paused, still base scene. It resets on movement, lens changes, resize and editor scene changes. The first frame after a camera cut and every frame during movement use SMAA, with no reused image history.

Playback, WebM recording, imported assets, active world/local reflections, animated environments, incompatible depth effects, non-perspective cameras and unsupported buffers use SMAA instead. This is **not** motion-vector TAA or Flax's dynamic temporal resolve and is **off by default**.

P1000 / ANGLE D3D11, 1280×720, rail-and-cutout fixture: on the selected stationary crop, mean RGB delta to a 2× unfiltered spatial reference dropped from 1.534 (SMAA) to 1.302 (static temporal + SMAA). The first cut frame was identical to SMAA; four moving frames were within 0.000002 mean RGB per channel. These are fixture-specific image comparisons, not a full-scene or speed guarantee. Reproduce with `python web/tools/aa-motion/temporal-smoke.py OUTPUT_DIR`; optional adapter flags are the same as the motion benchmark.

## WebM export smoke on Quadro P1000

The Chrome MediaRecorder path previously returned zero bytes for the editor's canvas. VP9 also returned no video from a minimal 2D canvas on this setup despite advertising support. R3F now prefers VP8, stages the completed render in a separate 2D canvas, and waits for encoder readiness before stopping a short timed recording. There is no FFmpeg or promise of hardware encoding.

- Tested normal **File → Export Video** with ACES Filmic, +1.2 EV and SMAA High. From a 1.25-second request, Chrome decoded 1.21 s for full viewport (940×717) and 1.208 s for portrait (396×704, exactly 9:16, VP8 + an Opus test-tone track).
- First / middle mean RGB deltas against the viewport were 1.29 / 1.20 of 255 for full viewport and 0.99 / 0.97 for portrait, after center-cropping the reference. The smoke uses the actual browser download for viewport and a test writable handle for the portrait stream, not the Windows save dialog.
- Bloom regression: the normal 2D staging blend layered translucent post output over the last video frame, so brightness built up during capture. The staging canvas now replaces every frame. New previews default to additive Bloom; an explicitly saved blend remains honored.
- Browser export at fixed ACES/+1.2 EV/SMAA on the P1000: two 2.5-second WebM variants (940×717 viewport and 396×704 portrait with Opus) passed with additive Bloom and with the old Normal blend. Worst mean RGB difference across checked first/middle frames was 1.15 levels out of 255 against the corresponding viewport; first-to-middle drift was below 0.73. The Normal test uses a black preview matte to match opaque WebM. No FFmpeg used. This does not establish constant frame rate or whole-stack parity.
- Add `--bloom` or `--bloom-normal` to `python web/tools/webm-parity.py OUTPUT_DIR` to reproduce. DOF, reflection probes, SSR, the native picker, and long recordings remain open. A 1.25-second cold recording truncated during debugging and is not signed off; 2.5 seconds is the verified fixture, not an app-imposed minimum.
- Reproduce: `python web/tools/webm-parity.py OUTPUT_DIR` with desktop Chrome, Playwright and Pillow. Optional `--adapter-luid=HIGH,LOW` and `--expect-gpu=NAME` match the AA benchmark.

## Frame-exact PNG sequence (R3F)

- Open an animated model and select its clip, then use **Render → Export PNG Sequence**. Enter an inclusive frame range and 24/25/30/60 fps. Choose a parent folder in desktop Chrome or Edge. The editor writes a fresh subfolder with numbered PNGs and a completed `sequence.json`; no FFmpeg. A cancelled or failed job can leave PNGs but no completed manifest.
- The renderer samples each clip time independently of playback speed or screen refresh. It captures the Rendered view at the current viewport resolution, without editor grid or orientation guides. This is a one-clip export, not an offline timeline render queue. Audio, procedural animation, simulation, full VRM spring-bone determinism and time-dependent effects are not verified.
- P1000 / ANGLE D3D11: exported frames 6–18 at 24 fps (13 PNGs, 860×631) from an animated GLB. The marker moved in every frame. The complete PNG set matched byte for byte across two runs. The test uses the real editor, with a mock writable directory instead of the native folder UI.
- Reproduce with `python web/tools/png-sequence-smoke.py OUTPUT_DIR`; the same optional `--adapter-luid=HIGH,LOW` is supported.

## Clip camera cuts (R3F)

- After importing an animated clip, add scene cameras from **Add**, then set a cut in the **Camera cuts** row. The row uses the timeline’s one-based 24 fps frame labels. A new cut on an existing frame replaces it; the first camera also covers time before the first mark. **Preview cuts** follows the clip playhead. Select **Use timeline camera cuts** for frame-exact PNG output.
- The cut track is per clip. Preview and realtime playback are not the exact export clock. The export manifest records the 24 fps cut indices (zero-based), camera IDs, and names. File > Save Project Folder bundles the source model, cameras and cuts; see [shot project scope](shot-project-folders.md). Authored camera motion between shots is separate.
- P1000 / ANGLE D3D11: five shots with four switches between perspective and orthographic cameras. All 13 exported frames matched their corresponding fixed-camera reference pixel for pixel, including the cut boundaries. A repeated export also matched. Reproduce with `python web/tools/png-sequence-smoke.py OUTPUT_DIR --cuts`.

## Official Flax references

- [Rendering overview](https://docs.flaxengine.com/manual/graphics/overview/index.html), [quality settings](https://docs.flaxengine.com/manual/editor/game-settings/graphics-settings.html), [profiler](https://docs.flaxengine.com/manual/editor/profiling/profiler.html)
- [Shadows](https://docs.flaxengine.com/manual/graphics/lighting/shadows.html), [reflections](https://docs.flaxengine.com/manual/graphics/lighting/reflections/index.html), [SSR](https://docs.flaxengine.com/manual/graphics/post-effects/screen-space-reflections.html), [GI](https://docs.flaxengine.com/manual/graphics/lighting/gi/index.html)
- [Materials](https://docs.flaxengine.com/manual/graphics/materials/basics/index.html), [decals](https://docs.flaxengine.com/manual/graphics/decals/index.html), [terrain](https://docs.flaxengine.com/manual/terrain/editing.html), [volumetric fog](https://docs.flaxengine.com/manual/graphics/fog-effects/volumetric-fog.html)
- [Anti-aliasing](https://docs.flaxengine.com/manual/graphics/post-effects/anti-aliasing.html), [post effects](https://docs.flaxengine.com/manual/graphics/post-effects/index.html)
- [Editor interface](https://docs.flaxengine.com/manual/editor/interface.html), [Content Window](https://docs.flaxengine.com/manual/editor/windows/content-window.html), [retargeting](https://docs.flaxengine.com/manual/animation/animation/retargeting.html), [scene animation and cut-scene rendering](https://docs.flaxengine.com/manual/animation/scene-animations/scene-animation.html)
## Shot project round-trip on Quadro P1000

- Chrome/ANGLE D3D11: saved and reopened an animated GLB, two scene cameras and five cuts through the editor. The bundled source GLB matched byte for byte; all 13 decoded PNG frames matched the pre-save export pixel for pixel. The test uses a mock directory picker, not the Windows dialog. Reproduce with `python web/tools/png-sequence-smoke.py OUTPUT_DIR --project`.
- Multi-actor extension: additional scene models and their independent single-clip tracks survive save/reopen. Use `--actors` for the three-model GLB fixture. Two real VRM actors now pass the motion/transition fixture below. Next production work: an independent sequence duration, facial/action layers and dialogue sync.

## Real VRM actor crossfade fixture

- Two local VRM avatars with independently imported VRMA motion, one staggered and one with a seven-frame crossfade, plus the primary GLB clock. The transition advances the second clip from its own frame zero; the fixture uses shifted samples of the same VRMA source. It does not test foot planting or transitions between distinct source motions.
- The run checks bundled source bytes, camera cuts, all transition settings and decoded PNG frames after reopening. Disabling the transition leaves the pre-fade render unchanged and changes the sampled pose during the fade. See [fixture invocation](shot-project-folders.md).
- P1000 / ANGLE D3D11: 13 decoded PNGs after reopen differed by at most 0.00000131 mean RGB levels out of 255. Disabling the transition changed the mid-fade frame by 0.667 mean RGB levels, with no observed pre-fade difference. This was a controlled editor fixture with an in-memory directory picker.

## Actor clip strip fixture

- On the P1000, edited a three-strip lane (source trims and two timed transitions), clicked a strip to seek, saved/reopened the project, and exported across five camera cuts. All 13 decoded PNG frames matched before and after reopen. Removing strip 3 left the earlier frame unchanged and changed a later pose. Run `python web/tools/png-sequence-smoke.py OUTPUT_DIR --strips`.
- The fixture uses animated GLBs on the primary clip clock. It is not yet a full VRM dialogue or cross-rig body/face layering test.
