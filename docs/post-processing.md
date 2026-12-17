# Native and React Three post-processing controls

Start in Lit view, and open **Window → Post Processing**. Each effect is saved with the level. **Preview in viewport** compares on/off without modifying the file, and exposure/tone mapping stay active. If no image effect needs an offscreen frame, the desktop uses the legacy direct path.

| Group | Native controls | What they actually do |
| --- | --- | --- |
| Lighting & Glow | Bloom intensity (0–2), threshold (0–4), ambient occlusion (0–1) | HDR bright-pass glow before tone mapping; threshold is exposed-linear. Short-range depth-based contact occlusion (perspective only), not indirect light. |
| Camera & Focus | Depth of field (0–1), focus distance (0.1–500 m), focus range (0.1–60 m), camera motion blur (0–1) | Manual depth blur rejects depth discontinuities; start with focus on the subject distance. Camera-only reprojection from the prior viewport view; no independently moving-object, sky, or deformation blur. Both depth effects are perspective-only. |
| Color Grade | Saturation, contrast, vignette intensity, radius, softness | Display-space grade. Quick link to scene exposure and tone mapping. |
| Lens & Finishing | Grain, chromatic aberration, sharpening, signed radial lens distortion, FXAA | Grain is a stable spatial pattern; chromatic aberration shifts color channels toward screen edges. Sharpen is a local filter; FXAA is a native luma-edge filter, not temporal AA. Distortion also remaps native mouse picking and transform handles. |

For a quick bloom test, try **0.35 intensity**, **0.8 threshold** on a well-lit scene. A setting of zero intensity disables that effect. Lens controls alter the viewport image but not saved camera lens parameters.

The optional web viewer uses the installed [React Three Postprocessing library](https://react-postprocessing.docs.pmnd.rs/) for Bloom, DepthOfField, SSAO, Noise, ChromaticAberration, Sharpness, LensDistortion, FXAA, HueSaturation, BrightnessContrast, and ToneMapping. It uses a custom composer vignette for the native radius/softness controls. WebGL HDR-dependent effects are gated on support; appearance need not be pixel-identical to native. No browser motion vectors are supplied.

Still open: local post-process volumes, LUT assets, lens flares and god rays, auto exposure, temporal AA/SMAA, true velocity-buffer blur, physically calibrated bokeh, and the library's additional selection, mask, debug and stylization effects. There are no placeholders for these controls. See the upstream [effect reference](https://pmndrs.github.io/postprocessing/public/docs/identifiers.html) for the broader catalog.
