# Drei and postprocessing implementation checklist

Snapshot for R3F Engine, 2026-12-17. This file enumerates every top-level runtime export from the **installed** packages, read from the packages themselves. It also indexes every page and public symbol listed separately in the **official online documentation**. Documentation and installed versions can differ; the counts are exports or reference entries, not counts of distinct end-user features.

| Package | Installed version | Runtime exports |
| --- | --- | ---: |
| Drei | 10.7.7 | 218 |
| postprocessing | 6.39.6 | 127 |
| React Three Postprocessing | 3.2.2 | 73 |

**Wired** means the browser preview has a code path for the feature or uses that API; some are conditional on a control, asset, scene, or GPU capability. It does not imply every option has been visually verified. **Not wired** means no intentional application integration is tracked. **Building block** means the API is a class, hook, enum, pass, or utility used to build a feature, not necessarily a user-visible switch. Checkmarks are not inherited just because a transitive package exports a symbol.

The native Rust/OpenGL EXE does not import npm packages. The native-equivalent column describes independent working controls where applicable. Starting order: test compatible tools against an actual viewport/asset workflow, expose mutually exclusive modes as choices, and only add asset-dependent effects once the needed assets can be supplied. Do not instantiate all cameras, controllers, loaders, wall-clock effects, and diagnostic passes simultaneously.

## Drei: installed exports

| Export | Status |
| --- | --- |
| `AccumulativeShadows` | Wired |
| `AdaptiveDpr` | Not wired |
| `AdaptiveEvents` | Not wired |
| `ArcballControls` | Alternative control mode |
| `AsciiRenderer` | Not wired |
| `BBAnchor` | Not wired |
| `Backdrop` | Not wired |
| `BakeShadows` | Cached shadow maps for paused GLBs |
| `Billboard` | Not wired |
| `Bounds` | Not wired |
| `Box` | Not wired |
| `Bvh` | Not wired |
| `CameraControls` | Alternative control mode |
| `CameraControlsImpl` | Not wired |
| `CameraShake` | Not wired |
| `Capsule` | Not wired |
| `CatmullRomLine` | Not wired |
| `Caustics` | Not wired |
| `Center` | Not wired |
| `Circle` | Not wired |
| `Clone` | Not wired |
| `Cloud` | Wired |
| `CloudInstance` | Not wired |
| `Clouds` | Wired |
| `ComputedAttribute` | Building block; no standalone toggle |
| `Cone` | Not wired |
| `ContactShadows` | Planar contact option for authored browser floors |
| `CubeCamera` | Not wired |
| `CubeTexture` | Not wired |
| `CubicBezierLine` | Not wired |
| `CurveModifier` | Not wired |
| `CycleRaycast` | Not wired |
| `Cylinder` | Not wired |
| `Decal` | Not wired |
| `Detailed` | Not wired |
| `DetectGPU` | Not wired |
| `DeviceOrientationControls` | Alternative control mode |
| `Dodecahedron` | Not wired |
| `DragControls` | Alternative control mode |
| `Edges` | Not wired |
| `Effects` | Not wired |
| `Environment` | Not wired |
| `EnvironmentCube` | Not wired |
| `EnvironmentMap` | Not wired |
| `EnvironmentPortal` | Not wired |
| `Example` | Not wired |
| `Extrude` | Not wired |
| `FaceControls` | Alternative control mode |
| `FaceLandmarker` | Not wired |
| `FaceLandmarkerDefaults` | Not wired |
| `Facemesh` | Not wired |
| `FacemeshDatas` | Not wired |
| `FacemeshEye` | Not wired |
| `FacemeshEyeDefaults` | Not wired |
| `Fbo` | Not wired |
| `Fbx` | Not wired |
| `FirstPersonControls` | Alternative control mode |
| `Fisheye` | Not wired |
| `Float` | Not wired |
| `FlyControls` | Alternative control mode |
| `GizmoHelper` | Wired |
| `GizmoViewcube` | Not wired |
| `GizmoViewport` | Wired |
| `Gltf` | Not wired |
| `GradientTexture` | Not wired |
| `GradientType` | Building block; no standalone toggle |
| `Grid` | Wired |
| `Helper` | Not wired |
| `Html` | Not wired |
| `Hud` | Not wired |
| `Icosahedron` | Not wired |
| `Image` | Not wired |
| `Instance` | Not wired |
| `InstancedAttribute` | Building block; no standalone toggle |
| `Instances` | Not wired |
| `IsObject` | Not wired |
| `KeyboardControls` | Not wired |
| `Ktx2` | Not wired |
| `Lathe` | Not wired |
| `Lightformer` | Not wired |
| `Line` | Not wired |
| `Loader` | Building block; no standalone toggle |
| `MapControls` | Alternative control mode |
| `MarchingCube` | Not wired |
| `MarchingCubes` | Not wired |
| `MarchingPlane` | Not wired |
| `Mask` | Not wired |
| `MatcapTexture` | Not wired |
| `Merged` | Not wired |
| `MeshDiscardMaterial` | Building block; no standalone toggle |
| `MeshDistortMaterial` | Building block; no standalone toggle |
| `MeshPortalMaterial` | Building block; no standalone toggle |
| `MeshReflectorMaterial` | Building block; no standalone toggle |
| `MeshRefractionMaterial` | Building block; no standalone toggle |
| `MeshTransmissionMaterial` | Building block; no standalone toggle |
| `MeshWobbleMaterial` | Building block; no standalone toggle |
| `MotionPathControls` | Not wired |
| `MultiMaterial` | Building block; no standalone toggle |
| `NormalTexture` | Not wired |
| `Octahedron` | Not wired |
| `OrbitControls` | Wired |
| `OrthographicCamera` | Not wired |
| `Outlines` | Not wired |
| `PerformanceMonitor` | Not wired |
| `PerspectiveCamera` | Not wired |
| `PivotControls` | Not wired |
| `Plane` | Not wired |
| `Point` | Not wired |
| `PointMaterial` | Building block; no standalone toggle |
| `PointMaterialImpl` | Not wired |
| `PointerLockControls` | Alternative control mode |
| `Points` | Not wired |
| `PointsBuffer` | Not wired |
| `Polyhedron` | Not wired |
| `PositionMesh` | Not wired |
| `PositionPoint` | Not wired |
| `PositionalAudio` | Not wired |
| `Preload` | Not wired |
| `PresentationControls` | Alternative control mode |
| `Progress` | Not wired |
| `QuadraticBezierLine` | Not wired |
| `RandomizedLight` | Wired |
| `RenderCubeTexture` | Not wired |
| `RenderTexture` | Not wired |
| `Resize` | Not wired |
| `Ring` | Not wired |
| `RoundedBox` | Not wired |
| `RoundedBoxGeometry` | Not wired |
| `Sampler` | Not wired |
| `ScreenQuad` | Not wired |
| `ScreenSizer` | Not wired |
| `ScreenSpace` | Not wired |
| `ScreenVideoTexture` | Not wired |
| `Scroll` | Not wired |
| `ScrollControls` | Not wired |
| `Segment` | Not wired |
| `SegmentObject` | Not wired |
| `Segments` | Not wired |
| `Select` | Not wired |
| `Shadow` | Not wired |
| `ShadowAlpha` | Not wired |
| `Shape` | Not wired |
| `Sky` | Wired |
| `SoftShadows` | Not wired |
| `Sparkles` | Not wired |
| `Sphere` | Not wired |
| `Splat` | Not wired |
| `SpotLight` | Not wired |
| `SpotLightShadow` | Not wired |
| `SpriteAnimator` | Not wired |
| `Stage` | Not wired |
| `Stars` | Not wired |
| `Stats` | Not wired |
| `StatsGl` | Not wired |
| `Svg` | Not wired |
| `Tetrahedron` | Not wired |
| `Text` | Not wired |
| `Text3D` | Not wired |
| `Texture` | Not wired |
| `Torus` | Not wired |
| `TorusKnot` | Not wired |
| `TrackballControls` | Alternative control mode |
| `Trail` | Not wired |
| `TrailTexture` | Not wired |
| `TransformControls` | Not wired |
| `Tube` | Not wired |
| `VideoTexture` | Not wired |
| `View` | Not wired |
| `WebcamVideoTexture` | Not wired |
| `Wireframe` | Not wired |
| `accumulativeContext` | Building block; no standalone toggle |
| `calcPosFromAngles` | Not wired |
| `calculateScaleFactor` | Not wired |
| `checkIfFrameIsEmpty` | Not wired |
| `createInstances` | Not wired |
| `getFirstFrame` | Building block; no standalone toggle |
| `isWebGL2Available` | Building block; no standalone toggle |
| `meshBounds` | Not wired |
| `shaderMaterial` | Building block; no standalone toggle |
| `useAnimations` | Wired |
| `useAspect` | Building block; no standalone toggle |
| `useBVH` | Building block; no standalone toggle |
| `useBounds` | Building block; no standalone toggle |
| `useBoxProjectedEnv` | Building block; no standalone toggle |
| `useCamera` | Building block; no standalone toggle |
| `useContextBridge` | Building block; no standalone toggle |
| `useCubeCamera` | Building block; no standalone toggle |
| `useCubeTexture` | Building block; no standalone toggle |
| `useCursor` | Building block; no standalone toggle |
| `useDepthBuffer` | Building block; no standalone toggle |
| `useDetectGPU` | Building block; no standalone toggle |
| `useEnvironment` | Building block; no standalone toggle |
| `useFBO` | Building block; no standalone toggle |
| `useFBX` | Building block; no standalone toggle |
| `useFaceControls` | Building block; no standalone toggle |
| `useFaceLandmarker` | Building block; no standalone toggle |
| `useFont` | Building block; no standalone toggle |
| `useGLTF` | Wired |
| `useGizmoContext` | Building block; no standalone toggle |
| `useHelper` | Building block; no standalone toggle |
| `useIntersect` | Building block; no standalone toggle |
| `useKTX2` | Building block; no standalone toggle |
| `useKeyboardControls` | Building block; no standalone toggle |
| `useMask` | Building block; no standalone toggle |
| `useMatcapTexture` | Building block; no standalone toggle |
| `useMotion` | Building block; no standalone toggle |
| `useNormalTexture` | Building block; no standalone toggle |
| `usePerformanceMonitor` | Building block; no standalone toggle |
| `useProgress` | Building block; no standalone toggle |
| `useScroll` | Building block; no standalone toggle |
| `useSelect` | Building block; no standalone toggle |
| `useSpriteAnimator` | Building block; no standalone toggle |
| `useSpriteLoader` | Building block; no standalone toggle |
| `useSurfaceSampler` | Building block; no standalone toggle |
| `useTexture` | Building block; no standalone toggle |
| `useTrail` | Building block; no standalone toggle |
| `useTrailTexture` | Building block; no standalone toggle |
| `useVideoTexture` | Building block; no standalone toggle |

## postprocessing: installed exports

| Export | Status | Native equivalent or limitation |
| --- | --- | --- |
| `ASCIIEffect` | Wired |  |
| `ASCIITexture` | Not wired |  |
| `AdaptiveLuminanceMaterial` | Building block; no standalone toggle |  |
| `AdaptiveLuminancePass` | Building block; no standalone toggle |  |
| `BlendFunction` | Wired |  |
| `BlendMode` | Building block; no standalone toggle |  |
| `BloomEffect` | Wired | HDR bloom |
| `BlurPass` | Building block; no standalone toggle |  |
| `BokehEffect` | Wired | depth-of-field only; not this class |
| `BokehMaterial` | Building block; no standalone toggle |  |
| `BoxBlurMaterial` | Building block; no standalone toggle |  |
| `BoxBlurPass` | Building block; no standalone toggle |  |
| `BrightnessContrastEffect` | Wired | brightness and contrast |
| `ChromaticAberrationEffect` | Wired | chromatic aberration |
| `CircleOfConfusionMaterial` | Building block; no standalone toggle |  |
| `ClearMaskPass` | Building block; no standalone toggle |  |
| `ClearPass` | Building block; no standalone toggle |  |
| `ColorAverageEffect` | Wired | grayscale |
| `ColorChannel` | Not wired |  |
| `ColorDepthEffect` | Wired | quantization |
| `ColorEdgesMaterial` | Building block; no standalone toggle |  |
| `ConvolutionMaterial` | Building block; no standalone toggle |  |
| `CopyMaterial` | Building block; no standalone toggle |  |
| `CopyPass` | Building block; no standalone toggle |  |
| `DepthComparisonMaterial` | Building block; no standalone toggle |  |
| `DepthCopyMaterial` | Building block; no standalone toggle |  |
| `DepthCopyMode` | Building block; no standalone toggle |  |
| `DepthCopyPass` | Building block; no standalone toggle |  |
| `DepthDownsamplingMaterial` | Building block; no standalone toggle |  |
| `DepthDownsamplingPass` | Building block; no standalone toggle |  |
| `DepthEffect` | Wired | depth preview |
| `DepthMaskMaterial` | Building block; no standalone toggle |  |
| `DepthOfFieldEffect` | Wired | depth-of-field |
| `DepthPass` | Building block; no standalone toggle |  |
| `DepthPickingPass` | Building block; no standalone toggle |  |
| `DepthSavePass` | Building block; no standalone toggle |  |
| `DepthTestStrategy` | Building block; no standalone toggle |  |
| `Disposable` | Not wired |  |
| `DotScreenEffect` | Wired | dot screen |
| `DownsamplingMaterial` | Building block; no standalone toggle |  |
| `EdgeDetectionMaterial` | Building block; no standalone toggle |  |
| `EdgeDetectionMode` | Building block; no standalone toggle |  |
| `Effect` | Wired |  |
| `EffectAttribute` | Wired |  |
| `EffectComposer` | Wired |  |
| `EffectMaterial` | Building block; no standalone toggle |  |
| `EffectPass` | Wired |  |
| `EffectShaderData` | Building block; no standalone toggle |  |
| `EffectShaderSection` | Building block; no standalone toggle |  |
| `FXAAEffect` | Wired | native FXAA |
| `GammaCorrectionEffect` | Wired | gamma |
| `GaussKernel` | Building block; no standalone toggle |  |
| `GaussianBlurMaterial` | Building block; no standalone toggle |  |
| `GaussianBlurPass` | Building block; no standalone toggle |  |
| `GlitchEffect` | Wired |  |
| `GlitchMode` | Wired |  |
| `GodRaysEffect` | Wired |  |
| `GodRaysMaterial` | Building block; no standalone toggle |  |
| `GridEffect` | Wired |  |
| `HueSaturationEffect` | Wired | hue shift and saturation |
| `ImmutableTimer` | Not wired |  |
| `Initializable` | Not wired |  |
| `KawaseBlurMaterial` | Building block; no standalone toggle |  |
| `KawaseBlurPass` | Building block; no standalone toggle |  |
| `KernelSize` | Not wired |  |
| `LUT1DEffect` | Wired |  |
| `LUT3DEffect` | Wired |  |
| `LUT3dlLoader` | Building block; no standalone toggle |  |
| `LUTCubeLoader` | Wired |  |
| `LUTEffect` | Not wired |  |
| `LUTOperation` | Building block; no standalone toggle |  |
| `LambdaPass` | Building block; no standalone toggle |  |
| `LensDistortionEffect` | Wired | radial lens distortion |
| `LookupTexture` | Wired |  |
| `LookupTexture3D` | Not wired |  |
| `LuminanceMaterial` | Building block; no standalone toggle |  |
| `LuminancePass` | Building block; no standalone toggle |  |
| `MaskFunction` | Building block; no standalone toggle |  |
| `MaskMaterial` | Building block; no standalone toggle |  |
| `MaskPass` | Building block; no standalone toggle |  |
| `MipmapBlurPass` | Building block; no standalone toggle |  |
| `NoiseEffect` | Wired | film grain |
| `NoiseTexture` | Not wired |  |
| `NormalPass` | Building block; no standalone toggle |  |
| `OutlineEdgesMaterial` | Building block; no standalone toggle |  |
| `OutlineEffect` | Wired | depth-edge outline only; no actor-selection outline |
| `OutlineMaterial` | Building block; no standalone toggle |  |
| `OverrideMaterialManager` | Building block; no standalone toggle |  |
| `Pass` | Building block; no standalone toggle |  |
| `PixelationEffect` | Wired | pixelation |
| `PredicationMode` | Building block; no standalone toggle |  |
| `RawImageData` | Building block; no standalone toggle |  |
| `RealisticBokehEffect` | Wired | depth-of-field only; not this class |
| `RenderPass` | Wired |  |
| `Resizable` | Not wired |  |
| `Resizer` | Not wired |  |
| `Resolution` | Not wired |  |
| `SMAAAreaImageData` | Building block; no standalone toggle |  |
| `SMAAEffect` | Wired |  |
| `SMAAImageGenerator` | Not wired |  |
| `SMAAImageLoader` | Building block; no standalone toggle |  |
| `SMAAPreset` | Wired |  |
| `SMAASearchImageData` | Building block; no standalone toggle |  |
| `SMAAWeightsMaterial` | Building block; no standalone toggle |  |
| `SSAOEffect` | Wired | depth-based contact AO approximation |
| `SSAOMaterial` | Building block; no standalone toggle |  |
| `SavePass` | Building block; no standalone toggle |  |
| `ScanlineEffect` | Wired | scanlines |
| `Section` | Building block; no standalone toggle |  |
| `Selection` | Not wired |  |
| `SelectiveBloomEffect` | Wired |  |
| `SepiaEffect` | Wired | sepia |
| `ShaderPass` | Building block; no standalone toggle |  |
| `ShockWaveEffect` | Wired |  |
| `TetrahedralUpscaler` | Not wired |  |
| `TextureEffect` | Wired |  |
| `TiltShiftBlurMaterial` | Building block; no standalone toggle |  |
| `TiltShiftBlurPass` | Building block; no standalone toggle |  |
| `TiltShiftEffect` | Wired | screen-space tilt shift |
| `Timer` | Not wired |  |
| `ToneMappingEffect` | Wired | None, Neutral, ACES-inspired |
| `ToneMappingMode` | Wired |  |
| `UpsamplingMaterial` | Building block; no standalone toggle |  |
| `VignetteEffect` | Not wired | native vignette |
| `VignetteTechnique` | Building block; no standalone toggle |  |
| `WebGLExtension` | Building block; no standalone toggle |  |
| `version` | Not wired |  |

## React Three Postprocessing wrappers: installed exports

| Export | Status |
| --- | --- |
| `ASCII` | Wired |
| `Autofocus` | Wired in the browser preview |
| `Bloom` | Wired |
| `BrightnessContrast` | Wired |
| `ChromaticAberration` | Wired |
| `ColorAverage` | Wired |
| `ColorDepth` | Wired |
| `Depth` | Wired |
| `DepthOfField` | Wired |
| `DepthPicking` | Not wired |
| `DotScreen` | Wired |
| `EMPTY_ARRAY` | Not wired |
| `EffectComposer` | Wired |
| `EffectComposerContext` | Building block; no standalone toggle |
| `EffectGroup` | Wired |
| `FXAA` | Wired |
| `Glitch` | Wired |
| `GodRays` | Wired |
| `Grid` | Wired |
| `Halftone` | Wired in the browser preview |
| `HalftoneEffect` | Wired in the browser preview |
| `HalftoneShape` | Not wired |
| `HueSaturation` | Wired |
| `Kuwahara` | Wired in the browser preview |
| `KuwaharaEffect` | Wired in the browser preview |
| `LUT` | Wired |
| `LensDistortion` | Wired |
| `LensFlare` | Wired in the browser preview |
| `LensFlareEffect` | Wired in the browser preview |
| `Linocut` | Wired in the browser preview |
| `LinocutEffect` | Wired in the browser preview |
| `N8AO` | Wired in the browser preview |
| `Noise` | Wired |
| `Outline` | Wired |
| `Pixelation` | Wired |
| `Ramp` | Wired in the browser preview |
| `RampEffect` | Wired in the browser preview |
| `RampType` | Building block; no standalone toggle |
| `SMAA` | Wired |
| `SSAO` | Wired |
| `Scanline` | Wired |
| `Select` | Wired |
| `Selection` | Wired |
| `SelectiveBloom` | Wired |
| `Sepia` | Wired |
| `Sharpness` | Wired |
| `SharpnessEffect` | Not wired |
| `ShockWave` | Not wired |
| `Texture` | Wired |
| `TiltShift` | Wired |
| `TiltShift2` | Not wired |
| `TiltShiftEffect` | Not wired |
| `ToneMapping` | Wired |
| `Vignette` | Not wired |
| `WaterEffect` | Wired in the browser preview |
| `WaterEffectImpl` | Wired in the browser preview |
| `applyPierced` | Building block; no standalone toggle |
| `createEffectComponent` | Building block; no standalone toggle |
| `disposePassWithoutEffects` | Not wired |
| `groupPasses` | Building block; no standalone toggle |
| `readGroupChildren` | Not wired |
| `readPierced` | Building block; no standalone toggle |
| `resolveRef` | Building block; no standalone toggle |
| `selectionContext` | Building block; no standalone toggle |
| `updateIfChanged` | Not wired |
| `useDepthPicking` | Building block; no standalone toggle |
| `useDispose` | Building block; no standalone toggle |
| `useLiveDefaults` | Building block; no standalone toggle |
| `useMergeRefs` | Building block; no standalone toggle |
| `useSelectionSync` | Building block; no standalone toggle |
| `useVector2` | Building block; no standalone toggle |
| `useVector3` | Building block; no standalone toggle |
| `wrapEffect` | Not wired |

## Drei: official documentation index (134 entries)

Source: [Drei documentation index](https://drei.docs.pmnd.rs/llms.txt).

- [Introduction](https://drei.docs.pmnd.rs/getting-started/introduction)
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
- [CubeCamera](https://drei.docs.pmnd.rs/cameras/cube-camera)
- [OrthographicCamera](https://drei.docs.pmnd.rs/cameras/orthographic-camera)
- [PerspectiveCamera](https://drei.docs.pmnd.rs/cameras/perspective-camera)
- [CameraControls](https://drei.docs.pmnd.rs/controls/camera-controls)
- [FaceControls](https://drei.docs.pmnd.rs/controls/face-controls)
- [Controls](https://drei.docs.pmnd.rs/controls/introduction)
- [KeyboardControls](https://drei.docs.pmnd.rs/controls/keyboard-controls)
- [MotionPathControls](https://drei.docs.pmnd.rs/controls/motion-path-controls)
- [PresentationControls](https://drei.docs.pmnd.rs/controls/presentation-controls)
- [ScrollControls](https://drei.docs.pmnd.rs/controls/scroll-controls)
- [DragControls](https://drei.docs.pmnd.rs/gizmos/drag-controls)
- [GizmoHelper](https://drei.docs.pmnd.rs/gizmos/gizmo-helper)
- [Grid](https://drei.docs.pmnd.rs/gizmos/grid)
- [Helper / useHelper](https://drei.docs.pmnd.rs/gizmos/helper-use-helper)
- [PivotControls](https://drei.docs.pmnd.rs/gizmos/pivot-controls)
- [TransformControls](https://drei.docs.pmnd.rs/gizmos/transform-controls)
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
- [CurveModifier](https://drei.docs.pmnd.rs/modifiers/curve-modifier)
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
- [Fisheye](https://drei.docs.pmnd.rs/portals/fisheye)
- [Hud](https://drei.docs.pmnd.rs/portals/hud)
- [Mask](https://drei.docs.pmnd.rs/portals/mask)
- [MeshPortalMaterial](https://drei.docs.pmnd.rs/portals/mesh-portal-material)
- [RenderCubeTexture](https://drei.docs.pmnd.rs/portals/render-cube-texture)
- [RenderTexture](https://drei.docs.pmnd.rs/portals/render-texture)
- [View](https://drei.docs.pmnd.rs/portals/view)
- [MeshDiscardMaterial](https://drei.docs.pmnd.rs/shaders/mesh-discard-material)
- [MeshDistortMaterial](https://drei.docs.pmnd.rs/shaders/mesh-distort-material)
- [MeshReflectorMaterial](https://drei.docs.pmnd.rs/shaders/mesh-reflector-material)
- [MeshRefractionMaterial](https://drei.docs.pmnd.rs/shaders/mesh-refraction-material)
- [MeshTransmissionMaterial](https://drei.docs.pmnd.rs/shaders/mesh-transmission-material)
- [MeshWobbleMaterial](https://drei.docs.pmnd.rs/shaders/mesh-wobble-material)
- [PointMaterial](https://drei.docs.pmnd.rs/shaders/point-material)
- [shaderMaterial](https://drei.docs.pmnd.rs/shaders/shader-material)
- [SoftShadows](https://drei.docs.pmnd.rs/shaders/soft-shadows)
- [CatmullRomLine](https://drei.docs.pmnd.rs/shapes/catmull-rom-line)
- [CubicBezierLine](https://drei.docs.pmnd.rs/shapes/cubic-bezier-line)
- [Facemesh](https://drei.docs.pmnd.rs/shapes/facemesh)
- [Line](https://drei.docs.pmnd.rs/shapes/line)
- [Mesh](https://drei.docs.pmnd.rs/shapes/mesh)
- [QuadraticBezierLine](https://drei.docs.pmnd.rs/shapes/quadratic-bezier-line)
- [RoundedBox](https://drei.docs.pmnd.rs/shapes/rounded-box)
- [ScreenQuad](https://drei.docs.pmnd.rs/shapes/screen-quad)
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

## postprocessing: official public reference index (118 entries)

Source: [postprocessing API reference](https://pmndrs.github.io/postprocessing/public/docs/identifiers.html). Names are included so documented APIs not exported by the installed version are not silently omitted.

- `EffectComposer`
- `EffectShaderData`
- `GaussKernel`
- `OverrideMaterialManager`
- `Resolution`
- `Selection`
- `Timer`
- `Disposable`
- `ImmutableTimer`
- `Initializable`
- `Resizable`
- `ASCIIEffect`
- `BloomEffect`
- `BokehEffect`
- `BrightnessContrastEffect`
- `ChromaticAberrationEffect`
- `ColorAverageEffect`
- `ColorDepthEffect`
- `DepthEffect`
- `DepthOfFieldEffect`
- `DotScreenEffect`
- `Effect`
- `FXAAEffect`
- `GammaCorrectionEffect`
- `GlitchEffect`
- `GodRaysEffect`
- `GridEffect`
- `HueSaturationEffect`
- `LUT1DEffect`
- `LUT3DEffect`
- `LensDistortionEffect`
- `NoiseEffect`
- `OutlineEffect`
- `PixelationEffect`
- `RealisticBokehEffect`
- `SMAAEffect`
- `SSAOEffect`
- `ScanlineEffect`
- `SelectiveBloomEffect`
- `SepiaEffect`
- `ShockWaveEffect`
- `TextureEffect`
- `TiltShiftEffect`
- `ToneMappingEffect`
- `VignetteEffect`
- `BlendMode`
- `BlendFunction`
- `ColorChannel`
- `DepthCopyMode`
- `DepthTestStrategy`
- `EdgeDetectionMode`
- `EffectAttribute`
- `EffectShaderSection`
- `GlitchMode`
- `KernelSize`
- `LUTOperation`
- `MaskFunction`
- `PredicationMode`
- `SMAAPreset`
- `ToneMappingMode`
- `VignetteTechnique`
- `WebGLExtension`
- `LUT3dlLoader`
- `LUTCubeLoader`
- `SMAAImageLoader`
- `AdaptiveLuminanceMaterial`
- `BokehMaterial`
- `BoxBlurMaterial`
- `CircleOfConfusionMaterial`
- `CopyMaterial`
- `DepthComparisonMaterial`
- `DepthCopyMaterial`
- `DepthDownsamplingMaterial`
- `DepthMaskMaterial`
- `DownsamplingMaterial`
- `EdgeDetectionMaterial`
- `EffectMaterial`
- `GaussianBlurMaterial`
- `GodRaysMaterial`
- `KawaseBlurMaterial`
- `LuminanceMaterial`
- `MaskMaterial`
- `OutlineMaterial`
- `SMAAWeightsMaterial`
- `SSAOMaterial`
- `TiltShiftBlurMaterial`
- `UpsamplingMaterial`
- `AdaptiveLuminancePass`
- `BoxBlurPass`
- `ClearMaskPass`
- `ClearPass`
- `CopyPass`
- `DepthCopyPass`
- `DepthDownsamplingPass`
- `DepthPass`
- `DepthPickingPass`
- `EffectPass`
- `GaussianBlurPass`
- `KawaseBlurPass`
- `LambdaPass`
- `LuminancePass`
- `MaskPass`
- `MipmapBlurPass`
- `NormalPass`
- `Pass`
- `RenderPass`
- `ShaderPass`
- `TiltShiftBlurPass`
- `ASCIITexture`
- `NoiseTexture`
- `RawImageData`
- `LookupTexture`
- `TetrahedralUpscaler`
- `SMAAAreaImageData`
- `SMAAImageGenerator`
- `SMAASearchImageData`
- `IdManager`
- `getSafeSamples`

## Implementation gates

- Checked on browser: Drei orbit, Home reset, orientation gizmo, sky, clouds, and paused studio shadows; the sky/studio test made no external asset requests.
- Checked on browser: Sepia, Pixelation, Depth Edges, Tilt Shift, Brightness, Hue Shift, ASCII, and SMAA changed actual viewport pixels.
- Checked on browser: God Rays from the staged sun; Selective Bloom produces no effect without a selection; the local image overlay changes pixels and restores the baseline on removal.
- Checked on browser: self-contained GLB loads with selectable animation clips; Play changes pixels, Stop restores the posed baseline, and external asset references are blocked. GLB preview does not import into the native editor.
- Wired browser LUTs: local 3D `.cube` LUT and 1D `.cube` single curves; separate RGB curves for 1D LUTs are not supported. Actor outline and Shock Wave are browser-only.
- Remaining catalog work: other Drei loaders and asset workflows, performance helpers, alternative control modes, portal/view tools, animation and shape authoring, and React wrapper-specific effects. Building blocks do not become individual editor features merely by importing them.
- Separate native jobs: native LUT workflow, selection masks, additional AA, and any true volumetric cloud or shadow integration. Browser parity is not native parity.
## Composer Suite (separate WebGL toolset)

See [Composer Suite coverage and compatibility](composer-suite.md) for the isolated installation and opt-in VFX Lab. It does not replace Drei or the post-processing pipeline.
