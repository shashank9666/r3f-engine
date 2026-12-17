# Composer Suite fit for R3F Engine

This is [hmans Composer Suite](https://github.com/hmans/composer-suite), not a replacement for the existing pmndrs post-processing effects. This audit used the web preview's Three r180 / React 19 / R3F 9 dependency line. The native Rust/OpenGL editor cannot load these JavaScript packages directly.

| Suite area | Useful work in R3F Engine | Current decision |
| --- | --- | --- |
| Shader Composer and its Three, noise, toybox, R3F and post-processing utilities | Procedural materials and browser shader/effect graph nodes | The opt-in browser **VFX Lab** uses Shader Composer to animate instanced fireflies on the GPU. General saved material-graph import is not implemented. |
| Material Composer and its patching/React adapters | Layered materials, textured masks, Fresnel, surface modulation | An isolated material-module graph compiled to shader source. Keep native Material Graph and serialized assets unchanged. |
| VFX Composer and React bindings | GPU particle emitters for dust, sparks, smoke and weather | VFX Lab adapts v0.4.0 buffer updates on that emitter only. No Three global patch. Off by default and loaded only when requested. |
| Render Composer and stage helpers | Effect pipeline experiments and test stages | Do not run two composers on the same viewport. Keep the current, benchmarked post-processing stack; compare any replacement on a separate renderer first. |
| Timeline, Camera, Input, UI and State | Short effect cues, runtime camera rigs, gamepad, runtime HUD and gameplay state | Installed in the isolated compatibility lab with matching React 18 / R3F 8. They are not linked into the modern preview or a replacement for native Sequencer, editor panels, and project state. |
| Audio, event and utility packages | Later, scoped runtime/game integration | Installed in the isolated lab; not shipped in the current browser bundle or native renderer. |

## Where to try it

- Run the current browser preview: `npm --prefix web run dev`. Open any R3F scene (the default scene works) and toggle **VFX Lab** in the toolbar. The imported GLB walkthrough keeps the benchmarked stack and does not automatically enable it.
- Reproduce the complete compatibility inventory: `npm --prefix labs/composer-suite ci --ignore-scripts`, then `npm --prefix labs/composer-suite run check`. See the [lab README](../labs/composer-suite/README.md). Installation is not the same as engine integration; the check exercises the shader/material graph and VFX buffer paths.
- Shader Composer and VFX Composer are pinned for the opt-in demo. Drei, the existing postprocessing composer, the current React version and the native EXE are not replaced.
