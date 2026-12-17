# R3F ecosystem: where to use each tool

This plan applies to the browser preview. The native Rust/OpenGL EXE does not run npm packages. Keep one scene file and a separate browser renderer; do not substitute a browser library for a native feature.

## Wired and verified

- **Drei** handles navigation, viewport guides, GLB loading, clips, sky, clouds, and studio staging. Paused GLB preview now uses **BakeShadows** by default and returns to live maps during playback. **Shadow maps** also offers **Live** and **Off**. This caches depth textures in memory, not baked lights or GI.
- **React postprocessing** handles the interactive effects stack, with a separate compatibility profile for the loft.
- **React Three Rapier** handles the browser's physics playground. Native uses its own Rapier simulation; neither uses Cannon or P2 alongside Rapier.
- **Composer Suite** already drives the opt-in VFX Lab; keep Shader/Material Composer and adapted particles as targeted integrations, not as a replacement for the editor or post composer.

The loft's Quadro P1000 WebGL2 test at a 1920 × 1080 browser window produced identical viewport pixels with live/cached maps: 3,565 caster draws in 115 live frames, none after a cached refresh. Cached maps resumed updating during playback and froze again on pause. All modes held about 60 FPS at the cap; the run did not establish a measurable speedup. The no-shadows setting was distinct. No external requests or browser errors.

## Next integration order

1. **Raster only on the Quadro P1000**: GPU ray tracing/path tracing is out of scope. Prioritize shadow maps, screen-space effects, static lightmaps, and measured render scales.
2. **CSG**: editor-only mesh Boolean prototype for a window cutout. Prove valid geometry/collision behavior before adding persistence or runtime editing.
3. **R3F test renderer**, matching the installed Fiber major: test component wiring in Node and keep browser GPU tests for pixels, materials, and frame timings. **gltfjsx** is an offline asset/code generation tool; do not route general GLBs through generated JSX or enable unsupported compression by default.
4. **A11y**: keep DOM controls accessible and add keyboard focus/meaningful labels to selectable objects. **XR**: separate entry point if immersive review is wanted and test hardware exists.

## Hold until a feature calls for them

- **Zustand, Jotai, Valtio:** pick one state model only if component state is no longer adequate. Zustand is already transitive under Fiber; that is not an editor-state integration.
- **react-spring, Framer Motion 3D:** possible UI/preview motion, not a second deterministic shot timeline. **use-gesture** is useful for a missing editor gesture, not a replacement for working OrbitControls. **maath** is helpful for a specific interpolation or sampling need.
- **Leva** is for a sandbox inspector; keep production editor controls in the current panel UI. **Miniplex** can help a future gameplay sandbox but would be a second entity model today. **Lamina** overlaps the current material/composer direction; prototype layer authoring before adopting another shader system.
- **react-three-next** is a starter, not a feature of the existing Vite preview. **React Three Flex** is for 3D layout and advertises React 18 peers in its npm release; do not downgrade the preview's React 19 for it. **Cannon** duplicates 3D physics; **P2** is only useful for a separate 2D physics workflow.
