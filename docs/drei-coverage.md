# Drei coverage map

This inventories all 134 pages in the official [Drei documentation index](https://drei.docs.pmnd.rs/llms.txt) captured for the browser integration. Links are reference pages, **not** claims that the engine implements each helper. Drei is a React Three Fiber library. Its React Native entry point is unrelated to this project's Windows Rust/OpenGL editor.

Use one fitting helper per job, keep diagnostics and presentation effects opt-in, and avoid mounting alternatives at once. A feature needs a tested entry point before it counts as shipped. See [Post processing](post-processing.md) for the separate effect catalog.

## Used by this build

The browser preview mounts Drei **OrbitControls** for camera navigation, **Grid** for viewport guides, and **GizmoHelper + GizmoViewport** for the clickable orientation control. It still uses Rapier for physics and the React postprocessing composer for image effects, rather than mounting an overlapping Drei Effects composer. Optional browser staging uses Sky, Cloud/Clouds, AccumulativeShadows, and RandomizedLight. Open GLB uses useGLTF and useAnimations for self-contained browser model preview. Paused GLBs can opt out of the default cached shadow maps powered by BakeShadows; animation resumes live updates. Camera movement does not rebake the map. This caches depth in memory, not baked lighting. **Drei Floor Contact Shadows** is a separate two-frame planar contact mode for scenes with a flat authored floor; it is not offered for arbitrary GLBs. Other pages below are tracked as references, not mounted in the preview by default.

## getting-started

Version and installation reference. The React Native entry point is not the Rust desktop engine.

- [Introduction](https://drei.docs.pmnd.rs/getting-started/introduction)

## abstractions

Browser scene authoring and previews: mesh decoration, text, animation, audio and scene widgets.

- [AsciiRenderer](https://drei.docs.pmnd.rs/abstractions/ascii-renderer)
- [Billboard](https://drei.docs.pmnd.rs/abstractions/billboard)
- [Clone](https://drei.docs.pmnd.rs/abstractions/clone)
- [ComputedAttribute](https://drei.docs.pmnd.rs/abstractions/computed-attribute)
- [Decal](https://drei.docs.pmnd.rs/abstractions/decal)
- [Edges](https://drei.docs.pmnd.rs/abstractions/edges)
- [Effects](https://drei.docs.pmnd.rs/abstractions/effects)
- [GradientTexture](https://drei.docs.pmnd.rs/abstractions/gradient-texture)
- [Image](https://drei.docs.pmnd.rs/abstractions/image)
- [MarchingCubes](https://drei.docs.pmnd.rs/abstractions/marching-cubes)
- [Outlines](https://drei.docs.pmnd.rs/abstractions/outlines)
- [PositionalAudio](https://drei.docs.pmnd.rs/abstractions/positional-audio)
- [Sampler](https://drei.docs.pmnd.rs/abstractions/sampler)
- [ScreenSizer](https://drei.docs.pmnd.rs/abstractions/screen-sizer)
- [ScreenSpace](https://drei.docs.pmnd.rs/abstractions/screen-space)
- [Splat](https://drei.docs.pmnd.rs/abstractions/splat)
- [Svg](https://drei.docs.pmnd.rs/abstractions/svg)
- [Text](https://drei.docs.pmnd.rs/abstractions/text)
- [Text3D](https://drei.docs.pmnd.rs/abstractions/text3d)
- [Trail](https://drei.docs.pmnd.rs/abstractions/trail)
- [useAnimations](https://drei.docs.pmnd.rs/abstractions/use-animations)

## cameras

Browser camera and render-to-texture workflows. Native cameras and animation tracks remain native.

- [CubeCamera](https://drei.docs.pmnd.rs/cameras/cube-camera)
- [OrthographicCamera](https://drei.docs.pmnd.rs/cameras/orthographic-camera)
- [PerspectiveCamera](https://drei.docs.pmnd.rs/cameras/perspective-camera)

## controls

Choose one control system for each viewport mode. These are alternatives, not layers to stack on every camera.

- [CameraControls](https://drei.docs.pmnd.rs/controls/camera-controls)
- [FaceControls](https://drei.docs.pmnd.rs/controls/face-controls)
- [Controls](https://drei.docs.pmnd.rs/controls/introduction)
- [KeyboardControls](https://drei.docs.pmnd.rs/controls/keyboard-controls)
- [MotionPathControls](https://drei.docs.pmnd.rs/controls/motion-path-controls)
- [PresentationControls](https://drei.docs.pmnd.rs/controls/presentation-controls)
- [ScrollControls](https://drei.docs.pmnd.rs/controls/scroll-controls)

## gizmos

Browser transform widgets, orientation and viewport guides.

- [DragControls](https://drei.docs.pmnd.rs/gizmos/drag-controls)
- [GizmoHelper](https://drei.docs.pmnd.rs/gizmos/gizmo-helper)
- [Grid](https://drei.docs.pmnd.rs/gizmos/grid)
- [Helper / useHelper](https://drei.docs.pmnd.rs/gizmos/helper-use-helper)
- [PivotControls](https://drei.docs.pmnd.rs/gizmos/pivot-controls)
- [TransformControls](https://drei.docs.pmnd.rs/gizmos/transform-controls)

## loaders

Browser asset import and previews. Media and cameras require a separate authorization and asset workflow.

- [CubeTexture / useCubeTexture](https://drei.docs.pmnd.rs/loaders/cube-texture-use-cube-texture)
- [Fbx / useFBX](https://drei.docs.pmnd.rs/loaders/fbx-use-fbx)
- [Gltf / useGLTF](https://drei.docs.pmnd.rs/loaders/gltf-use-gltf)
- [Ktx2 / useKTX2](https://drei.docs.pmnd.rs/loaders/ktx2-use-ktx2)
- [Loader](https://drei.docs.pmnd.rs/loaders/loader)
- [Progress / useProgress](https://drei.docs.pmnd.rs/loaders/progress-use-progress)
- [ScreenVideoTexture](https://drei.docs.pmnd.rs/loaders/screen-video-texture)
- [Texture / useTexture](https://drei.docs.pmnd.rs/loaders/texture-use-texture)
- [TrailTexture / useTrailTexture](https://drei.docs.pmnd.rs/loaders/trail-texture-use-trail-texture)
- [useFont](https://drei.docs.pmnd.rs/loaders/use-font)
- [useSpriteLoader](https://drei.docs.pmnd.rs/loaders/use-sprite-loader)
- [VideoTexture / useVideoTexture](https://drei.docs.pmnd.rs/loaders/video-texture-use-video-texture)
- [WebcamVideoTexture](https://drei.docs.pmnd.rs/loaders/webcam-video-texture)

## misc

Selection, diagnostics, preview plumbing and specialized input/media. Scope by editor feature.

- [CubeCamera / useCubeCamera](https://drei.docs.pmnd.rs/misc/cube-camera-use-cube-camera)
- [CycleRaycast](https://drei.docs.pmnd.rs/misc/cycle-raycast)
- [DetectGPU / useDetectGPU](https://drei.docs.pmnd.rs/misc/detect-gpu-use-detect-gpu)
- [Example](https://drei.docs.pmnd.rs/misc/example)
- [FaceLandmarker](https://drei.docs.pmnd.rs/misc/face-landmarker)
- [Fbo / useFBO](https://drei.docs.pmnd.rs/misc/fbo-use-fbo)
- [Html](https://drei.docs.pmnd.rs/misc/html)
- [Select](https://drei.docs.pmnd.rs/misc/select)
- [Sprite Animator](https://drei.docs.pmnd.rs/misc/sprite-animator)
- [StatsGl](https://drei.docs.pmnd.rs/misc/stats-gl)
- [Stats](https://drei.docs.pmnd.rs/misc/stats)
- [Trail / useTrail](https://drei.docs.pmnd.rs/misc/trail-use-trail)
- [useAspect](https://drei.docs.pmnd.rs/misc/use-aspect)
- [useBoxProjectedEnv](https://drei.docs.pmnd.rs/misc/use-box-projected-env)
- [useCamera](https://drei.docs.pmnd.rs/misc/use-camera)
- [useContextBridge](https://drei.docs.pmnd.rs/misc/use-context-bridge)
- [useCursor](https://drei.docs.pmnd.rs/misc/use-cursor)
- [useDepthBuffer](https://drei.docs.pmnd.rs/misc/use-depth-buffer)
- [useIntersect](https://drei.docs.pmnd.rs/misc/use-intersect)
- [useSurfaceSampler](https://drei.docs.pmnd.rs/misc/use-surface-sampler)
- [Wireframe](https://drei.docs.pmnd.rs/misc/wireframe)

## modifiers

Browser-side geometric deformation when a workflow needs it.

- [CurveModifier](https://drei.docs.pmnd.rs/modifiers/curve-modifier)

## performances

Use only after profiling. Batching, BVH and adaptive quality solve different bottlenecks.

- [AdaptiveDpr](https://drei.docs.pmnd.rs/performances/adaptive-dpr)
- [AdaptiveEvents](https://drei.docs.pmnd.rs/performances/adaptive-events)
- [BakeShadows](https://drei.docs.pmnd.rs/performances/bake-shadows)
- [Bvh](https://drei.docs.pmnd.rs/performances/bvh)
- [Detailed](https://drei.docs.pmnd.rs/performances/detailed)
- [Instances](https://drei.docs.pmnd.rs/performances/instances)
- [Merged](https://drei.docs.pmnd.rs/performances/merged)
- [meshBounds](https://drei.docs.pmnd.rs/performances/mesh-bounds)
- [PerformanceMonitor](https://drei.docs.pmnd.rs/performances/performance-monitor)
- [Points](https://drei.docs.pmnd.rs/performances/points)
- [Preload](https://drei.docs.pmnd.rs/performances/preload)
- [Segments](https://drei.docs.pmnd.rs/performances/segments)

## portals

HUDs, inset views and buffer/texture workflows. Optional tools, not default effects.

- [Fisheye](https://drei.docs.pmnd.rs/portals/fisheye)
- [Hud](https://drei.docs.pmnd.rs/portals/hud)
- [Mask](https://drei.docs.pmnd.rs/portals/mask)
- [MeshPortalMaterial](https://drei.docs.pmnd.rs/portals/mesh-portal-material)
- [RenderCubeTexture](https://drei.docs.pmnd.rs/portals/render-cube-texture)
- [RenderTexture](https://drei.docs.pmnd.rs/portals/render-texture)
- [View](https://drei.docs.pmnd.rs/portals/view)

## shaders

Browser material library and quality options; not native shaders.

- [MeshDiscardMaterial](https://drei.docs.pmnd.rs/shaders/mesh-discard-material)
- [MeshDistortMaterial](https://drei.docs.pmnd.rs/shaders/mesh-distort-material)
- [MeshReflectorMaterial](https://drei.docs.pmnd.rs/shaders/mesh-reflector-material)
- [MeshRefractionMaterial](https://drei.docs.pmnd.rs/shaders/mesh-refraction-material)
- [MeshTransmissionMaterial](https://drei.docs.pmnd.rs/shaders/mesh-transmission-material)
- [MeshWobbleMaterial](https://drei.docs.pmnd.rs/shaders/mesh-wobble-material)
- [PointMaterial](https://drei.docs.pmnd.rs/shaders/point-material)
- [shaderMaterial](https://drei.docs.pmnd.rs/shaders/shader-material)
- [SoftShadows](https://drei.docs.pmnd.rs/shaders/soft-shadows)

## shapes

Browser geometry helpers for authoring and camera paths.

- [CatmullRomLine](https://drei.docs.pmnd.rs/shapes/catmull-rom-line)
- [CubicBezierLine](https://drei.docs.pmnd.rs/shapes/cubic-bezier-line)
- [Facemesh](https://drei.docs.pmnd.rs/shapes/facemesh)
- [Line](https://drei.docs.pmnd.rs/shapes/line)
- [Mesh](https://drei.docs.pmnd.rs/shapes/mesh)
- [QuadraticBezierLine](https://drei.docs.pmnd.rs/shapes/quadratic-bezier-line)
- [RoundedBox](https://drei.docs.pmnd.rs/shapes/rounded-box)
- [ScreenQuad](https://drei.docs.pmnd.rs/shapes/screen-quad)

## staging

Optional browser look development, sky, lighting, shadows and studio scenes.

- [AccumulativeShadows](https://drei.docs.pmnd.rs/staging/accumulative-shadows)
- [Backdrop](https://drei.docs.pmnd.rs/staging/backdrop)
- [BBAnchor](https://drei.docs.pmnd.rs/staging/bb-anchor)
- [Bounds](https://drei.docs.pmnd.rs/staging/bounds)
- [CameraShake](https://drei.docs.pmnd.rs/staging/camera-shake)
- [Caustics](https://drei.docs.pmnd.rs/staging/caustics)
- [Center](https://drei.docs.pmnd.rs/staging/center)
- [Cloud](https://drei.docs.pmnd.rs/staging/cloud)
- [ContactShadows](https://drei.docs.pmnd.rs/staging/contact-shadows)
- [Environment](https://drei.docs.pmnd.rs/staging/environment)
- [Float](https://drei.docs.pmnd.rs/staging/float)
- [Lightformer](https://drei.docs.pmnd.rs/staging/lightformer)
- [MatcapTexture / useMatcapTexture](https://drei.docs.pmnd.rs/staging/matcap-texture-use-matcap-texture)
- [NormalTexture / useNormalTexture](https://drei.docs.pmnd.rs/staging/normal-texture-use-normal-texture)
- [RandomizedLight](https://drei.docs.pmnd.rs/staging/randomized-light)
- [Resize](https://drei.docs.pmnd.rs/staging/resize)
- [ShadowAlpha](https://drei.docs.pmnd.rs/staging/shadow-alpha)
- [Shadow](https://drei.docs.pmnd.rs/staging/shadow)
- [Sky](https://drei.docs.pmnd.rs/staging/sky)
- [Sparkles](https://drei.docs.pmnd.rs/staging/sparkles)
- [SpotLightShadow](https://drei.docs.pmnd.rs/staging/spot-light-shadow)
- [SpotLight](https://drei.docs.pmnd.rs/staging/spot-light)
- [Stage](https://drei.docs.pmnd.rs/staging/stage)
- [Stars](https://drei.docs.pmnd.rs/staging/stars)
- [useEnvironment](https://drei.docs.pmnd.rs/staging/use-environment)
