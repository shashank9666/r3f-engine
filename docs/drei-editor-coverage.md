# Drei in the scene editor

Scope: the web Layout editor and the locked `@react-three/drei` 10.7.7 version. The Add menu creates objects in the current scene. The catalog in `web/src/drei-editor/AddCatalog.ts` is the single source for what it exposes. The old lab source is not part of this workflow and is not counted as coverage.

## Where things go

- **Add / Shift+A:** search across meshes, curves, text and media, world and lighting, cameras, particles, and material objects. File-backed objects use a local picker. No remote example model is loaded.
- **Outliner / Properties:** selection and visibility, move/rotate/scale, name and applicable properties. On compatible meshes, **Geometry & overlays** exposes Edges, Outlines, Wireframe, Center, Resize, and a Trail that follows the actual scene object.
- **View:** navigation, view cube or axes, ASCII or shaded output, FPS and GPU panels, adaptive picking. Camera objects switch to their own view via Properties. A Camera Monitor can display one of the scene cameras without changing the editor camera.
- **Capture objects:** screen/webcam feeds do not request access on add or page load. Starting capture is a separate action. Hiding/removing the object, stopping capture, or opening another scene stops its tracks.
- **Local media:** selecting a model adds to the scene; opening a model separately remains the animation-and-rig workflow. Audio starts from Properties. For Sprite Strip, use a single horizontal row and set its frame count. For image-based lighting, import a local HDR/EXR or add a procedurally lit studio environment.
- Editor-added objects currently live in the session, not the source scene JSON. They are not exported as a complete editable project yet.

## Coverage audit

“Live” means there is an actual editor path, not just an import, export name, or generic demo. “Partial” means the underlying workflow exists but not every named Drei API or variant is integrated. Internal hooks should support an editor operation rather than become fake menu entries.

| Area | Live editor paths or internal use | Not yet wired or partial |
| --- | --- | --- |
| Abstractions | AsciiRenderer (View); Billboard, Decal, GradientTexture, Image, MarchingCubes, PositionalAudio, Sampler, ScreenSizer, ScreenSpace, Splat, Svg, Text and Text3D (Add); Edges, Outlines and Trail (Add or mesh properties). | Clone and ComputedAttribute still need reusable linked objects/attribute editing. Effects uses the editor's real postprocessing stack, not the Drei Effects wrapper. Model animation has its own mixer instead of the useAnimations hook. Surface Scatter currently authors scatter on its own surface, not a user-picked target. |
| Cameras | CubeCamera reflection/refraction captures; PerspectiveCamera and OrthographicCamera with live camera view. | No generic API-export widget; camera monitor uses useFBO with the selected camera. |
| Controls | CameraControls, OrbitControls, MapControls, TrackballControls, ArcballControls and FlyControls are working View modes. | FaceControls, KeyboardControls binding editor, MotionPathControls, PresentationControls and ScrollControls are not yet authorable. |
| Gizmos | GizmoHelper, GizmoViewcube, GizmoViewport, Grid, TransformControls and camera helpers through useHelper. | DragControls, PivotControls and user-configurable non-camera helpers. |
| Loaders | Local Ktx2/useKTX2; local image, SVG, audio, sprite and video workflows; model import supports GLB/glTF, FBX and VRM. Text uses bundled fonts; Text3D uses Drei's font load. Screen and webcam feeds use browser permission APIs plus Drei VideoTexture; SpriteAnimator uses its loader. | FBX/GLTF editor import uses the existing loaders, not the Drei Fbx/Gltf wrappers. ScreenVideoTexture/WebcamVideoTexture wrappers are not used; feeds are managed explicitly so activation and cancellation are controlled in the editor. Dedicated cubemap/texture-channel authoring, Loader/Progress integration, and TrailTexture are not yet wired. |
| Misc | Html labels, Stats, StatsGl, Wireframe and FBO-backed camera monitors. | CycleRaycast, DetectGPU, FaceLandmarker, Select, and explicit authoring for useAspect, useBoxProjectedEnv, useCamera, useContextBridge, useCursor, useDepthBuffer, useIntersect and useSurfaceSampler; some underlying behaviors already exist via other implementation paths. Example is not an editor feature. |
| Modifiers | Center, Resize, mesh overlays and Trail in Geometry & overlays. | CurveModifier, arbitrary mesh scatter source, editable curves/control-point tools and the complete target/modifier system. |
| Performance | AdaptiveEvents option, Instances, Points and Segments. BakeShadows still used by existing model mode. | AdaptiveDpr, Bvh, Detailed, Merged, meshBounds, PerformanceMonitor and Preload authoring or tuning. |
| Portals | Gizmo uses its isolated overlay; camera monitor renders a scene camera to a texture. | Dedicated Fisheye, Hud authoring, Mask, MeshPortalMaterial, RenderCubeTexture, RenderTexture and View editor workflows. |
| Shaders | MeshDistortMaterial, MeshReflectorMaterial, MeshRefractionMaterial, MeshTransmissionMaterial, MeshWobbleMaterial and PointMaterial used by live objects. | Apply/swap shaders on arbitrary existing materials, MeshDiscardMaterial, shaderMaterial authoring and SoftShadows. |
| Shapes | All 19 Drei mesh shape constructors exposed, plus RoundedBox, four editable-transform line types and Segments. | Facemesh and ScreenQuad. Mesh itself is an underlying scene primitive rather than another menu entry. Curve control points and mesh topology cannot yet be edited interactively. |
| Staging | AccumulativeShadows with RandomizedLight in an isolated bake pass, Backdrop, Center, Cloud, ContactShadows, Environment/useEnvironment, Float, Lightformer, Resize, Shadow, Sky, Sparkles, SpotLight and Stars. | BBAnchor, Bounds, CameraShake, Caustics, MatcapTexture, NormalTexture, ShadowAlpha, SpotLightShadow and dedicated Stage presets. |

## Verification expectations

A new integration must have a real creation/import/selection path or a real internal caller, appropriate cleanup, and a runtime check. Check that Add creates an independently selectable object; that camera, shadow and render tools do not hijack the normal viewport when turned off; and that media capture stops on cleanup. Do not use the old labs to satisfy an editor requirement.

## Blender-style Layout and transforms

- File, Edit, Render, Window and Help stay in the application bar. View, Select, Add and Object are viewport menus. F3 searches the commands that can actually run. Layout, Modeling, Animation and Rendering are working views of this editor, not implementations of Blender's full editors or plugin menus.
- Outliner clicks only select. Adding a Particle Emitter creates an independent object. Use its explicit Remove button or Delete to remove it. The selected emitter has its own count, speed, tint, visibility and transform.
- Drag the viewport gizmo or enter X/Y/Z values in Object Properties. G/R/S begins a modal transform on the selected object while the pointer is in the viewport. X/Y/Z constrains the transform; click or Enter confirms and Esc cancels. Ctrl+Z and Ctrl+Shift+Z undo or redo transforms only. Rapier geometry changes commit matching colliders and can be edited while simulation is stopped; native spheres resize uniformly.
- The camera inspector exposes lens field of view or orthographic zoom, near/far clipping, frustum visibility, and perspective zoom, sensor width, shift, and manual aspect. Camera properties belong to that object. World Settings holds the existing scene-wide render, physics, environment and viewport controls.
- The timeline tracks real 60 Hz simulation steps and supports scrubbing loaded animation clips at 24 FPS. It does not rewind arbitrary physics steps.
