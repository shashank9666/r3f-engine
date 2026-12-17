# Landscape Manage and Outliner

A new Basic Outdoor scene starts at world origin. Its pale 96 m square basin has a flat center at Y=0 and 16 terrain components. Older scenes keep their saved heights and default dimensions.

- In **Landscape Mode → Manage**, edit width in meters (8–512 m square), choose 1×1, 2×2, 4×4 or 8×8 components, or use **Frame Landscape**. Layout changes are saved with the scene. Size changes stretch the same samples and collider in world space; changing the component count changes the renderer's partition. The panel reports the actual quads per component and sample grid.
- **Import grayscale PNG** accepts 8- or 16-bit grayscale. The source is resampled to the native 33×33 grid, retaining all four endpoint positions. Midpoint is at 0 m; the full native range is -8 to +14 m. Import changes the terrain heights and is undoable. **Export 16-bit PNG** preserves the native height precision and refuses to overwrite an existing file.
- **Landscape > Component** and **HLOD > Terrain Proxies > Tile** frame real chunks. The near and far states share the identical authored terrain positions, triangles and shading normals, also used by the full-resolution collision mesh. Only foliage uses lower-detail proxy geometry. The ground no longer changes shape or shading at the proxy distance.
- Basic Outdoor opens with the editor grid off. Its subtle, filtered checker material stays in the same world coordinates across components. Press **G** to show or hide the regular grid; **Landscape Mode > Manage > Show Component Boundaries** is a separate guide that does not affect the material. Game View hides both editing guides.
- **Lighting** shows the controls backing the sun, sky, haze and clouds, not placeholder actors. In Color & Environment, Directional Light controls include sun angles, intensity and temperature, plus the sky disk and its apparent source angle. Changing disk size does not blur the shadow map.
- **Sculpt** provides Raise, Lower, Smooth and Flatten; Foliage remains a separate mode. No unsupported terrain tools are presented as working.

This layout was referenced against the local UE 5.9 Landscape Editor source and Epic's [Landscape Technical Guide](https://dev.epicgames.com/documentation/unreal-engine/landscape-technical-guide-in-unreal-engine). Unreal's section-size formulas, recommended vertex dimensions, edit layers, streaming and larger source grids are not implemented by this 33×33 runtime. World width and component count in this editor are not substitutes for UE's independent section-resolution controls.

## Terrain scale and World Settings

**Component Width** is the world size of one chunk (24 m per side in the 96 m, 4x4 Basic Outdoor template). Changing it resizes the level terrain while preserving the authored height samples. **Terrain Surface** gives the material its own **Checker Width** (0.20 m per square by default), separate **Grid Spacing** (1.00 m), and editable light/dark colors. Default tan colors approximate the UE 5.9 Open World screenshots, not a copy of Epic's material or a claim about its exact texel-to-metre scale. All three sizes are shown in metres in R3F.

In **World Settings**, GameMode Override uses the same Blueprint fallback as the toolbar. Override Gravity sets world Y gravity for Rapier and the browser preview; 0 disables the default downward acceleration. Liquid/region gravity overrides still apply through Physics Volumes. World Partition settings are not exposed as working in R3F.

Reference on the installed UE 5.9: `LandscapeEditorDetailCustomization_NewLandscape.cpp` and `LandscapeEditorDetailCustomization_ResizeLandscape.cpp` separate section sizes from component counts and overall resolution; the included OpenWorld template and the supplied screenshots were the visual reference. Sculpt controls use the radius/strength/feather defaults and named falloff profiles from the installed Landscape Editor, adapted to R3F's native terrain scale and editing model.
