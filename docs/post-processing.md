# Post processing in R3F Engine

Open **Window > Post Processing** in Lit view. Use search to find a working control, reset settings individually, or bypass all effects with **Preview in viewport** without changing the saved level. **Exposure / Tone Mapping** opens the scene's display controls. For a local grade, place a **Post Process Volume** and edit its effects under Details. The native perspective camera uses those settings only while inside the volume.

## Reference and compatibility

The [pmndrs effect reference](https://pmndrs.github.io/postprocessing/public/docs/identifiers.html) is a catalog for a Three.js/WebGL library. The native Windows EXE has a separate OpenGL renderer and does not load npm effects. Matching names describe comparable controls, not pixel-identical rendering or the same underlying shaders. Asset-dependent effects need a real asset/selection workflow, not just a toggle.

| Effect group | Native behavior |
| --- | --- |
| Lighting and glow | HDR bloom with exposed-linear threshold. Ambient occlusion is a short-range, depth-based contact effect rather than an indirect-light solution. |
| Camera and focus | Depth of field and adjustable focus distance/range, camera-only reprojection blur, and screen-space tilt shift. Native DoF has one implementation rather than separate Bokeh and Realistic Bokeh classes. |
| Grade | Saturation, hue shift, brightness, contrast, grayscale, sepia, gamma, exposure and tone mapping. Color Depth sets bits per channel; 8 leaves the display output unquantized. |
| Stylization | Pixelation uses screen pixels per block. Scanlines and dot screen have separate intensity controls. |
| Lens and detail | Vignette, grain, chromatic aberration, radial lens distortion, sharpening, and FXAA. |
| Depth diagnostics | Depth Preview displays the scene depth buffer. Depth Outline draws depth edges; this is not selection-based outlining. |

Bypass and neutral defaults preserve the old render path. Depth options depend on actual depth data. Native effect controls are shared by level and volume settings and use the same saved ranges.

## Browser preview

The browser uses [React Three Postprocessing](https://react-postprocessing.docs.pmnd.rs/) and pmndrs effects where available. It reads the shared effect values from a level JSON. Open **Post Effects** for display exposure and tone mapping, then expand the lighting, lens, grade, stylization, and quality groups. All shared post fields have a preview control. Prefer 75% render scale for heavy combinations and 100% for shot review. Browser-specific effects and overrides are session-only; they do not edit the source scene.

| Catalog item | Status |
| --- | --- |
| ASCII, Glitch, Screen Grid, SMAA, Shock Wave, additional Bokeh modes, selection Outline, 3D LUT | Browser preview only. |
| Vignette, Tone Mapping, Brightness/Contrast, Hue/Saturation, FXAA, Bloom, DoF, SSAO, Noise, Chromatic Aberration, Lens Distortion, Color Average, Sepia, Gamma, Color Depth, Pixelation, Scanline, Dot Screen, Tilt Shift, Depth | Browser and native controls; algorithms and option ranges can differ. |
| God Rays, Selective Bloom, Texture overlays, 1D LUTs | Browser only. God Rays use the staged sun. Selective Bloom uses the selected scene actor. Texture overlays use a local image. 1D `.cube` LUTs support a single curve applied equally to R/G/B. |
| N8AO, Pointer Autofocus, Sun Lens Flare | Raster-only browser options. Choose SSAO or N8AO, not both. Autofocus uses the pointer and requires Scene DOF. Lens flare is tied to the procedural sun, not placed lights. |
| Halftone, Linocut, Kuwahara, Ramp and Water | Adjustable browser stylization. The selector runs one of these filters at a time. |
| Camera Motion Blur | Browser and native camera-only reprojection; resets on cuts and projection or render-size changes. No moving-object blur. |
| Native lens flares, temporal AA, auto exposure, per-object motion vectors | Not implemented in R3F. |
