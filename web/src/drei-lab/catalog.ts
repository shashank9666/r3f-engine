// Auto-generated: every public @react-three/drei export (379/379) is imported and used here.
// Runtime exports are collected in dreiRuntime; type-only exports are typed in DreiTypeCatalog.
import {
  AccumulativeShadows,
  AdaptiveDpr,
  AdaptiveEvents,
  ArcballControls,
  AsciiRenderer,
  BBAnchor,
  Backdrop,
  BakeShadows,
  Billboard,
  Bounds,
  Box,
  Bvh,
  CameraControls,
  CameraControlsImpl,
  CameraShake,
  Capsule,
  CatmullRomLine,
  Caustics,
  Center,
  Circle,
  Clone,
  Cloud,
  CloudInstance,
  Clouds,
  ComputedAttribute,
  Cone,
  ContactShadows,
  CubeCamera,
  CubeTexture,
  CubicBezierLine,
  CurveModifier,
  CycleRaycast,
  Cylinder,
  Decal,
  Detailed,
  DetectGPU,
  DeviceOrientationControls,
  Dodecahedron,
  DragControls,
  Edges,
  Effects,
  Environment,
  EnvironmentCube,
  EnvironmentMap,
  EnvironmentPortal,
  Example,
  Extrude,
  FaceControls,
  FaceLandmarker,
  FaceLandmarkerDefaults,
  Facemesh,
  FacemeshDatas,
  FacemeshEye,
  FacemeshEyeDefaults,
  Fbo,
  Fbx,
  FirstPersonControls,
  Fisheye,
  Float,
  FlyControls,
  GizmoHelper,
  GizmoViewcube,
  GizmoViewport,
  Gltf,
  GradientTexture,
  GradientType,
  Grid,
  Helper,
  Html,
  Hud,
  Icosahedron,
  Image,
  Instance,
  InstancedAttribute,
  Instances,
  IsObject,
  KeyboardControls,
  Ktx2,
  Lathe,
  Lightformer,
  Line,
  Loader,
  MapControls,
  MarchingCube,
  MarchingCubes,
  MarchingPlane,
  Mask,
  MatcapTexture,
  Merged,
  MeshDiscardMaterial,
  MeshDistortMaterial,
  MeshPortalMaterial,
  MeshReflectorMaterial,
  MeshRefractionMaterial,
  MeshTransmissionMaterial,
  MeshWobbleMaterial,
  MotionPathControls,
  MultiMaterial,
  NormalTexture,
  Octahedron,
  OrbitControls,
  OrthographicCamera,
  Outlines,
  PerformanceMonitor,
  PerspectiveCamera,
  PivotControls,
  Plane,
  Point,
  PointMaterial,
  PointMaterialImpl,
  PointerLockControls,
  Points,
  PointsBuffer,
  Polyhedron,
  PositionMesh,
  PositionPoint,
  PositionalAudio,
  Preload,
  PresentationControls,
  Progress,
  QuadraticBezierLine,
  RandomizedLight,
  RenderCubeTexture,
  RenderTexture,
  Resize,
  Ring,
  RoundedBox,
  RoundedBoxGeometry,
  Sampler,
  ScreenQuad,
  ScreenSizer,
  ScreenSpace,
  ScreenVideoTexture,
  Scroll,
  ScrollControls,
  Segment,
  SegmentObject,
  Segments,
  Select,
  Shadow,
  ShadowAlpha,
  Shape,
  Sky,
  SoftShadows,
  Sparkles,
  Sphere,
  Splat,
  SpotLight,
  SpotLightShadow,
  SpriteAnimator,
  Stage,
  Stars,
  Stats,
  StatsGl,
  Svg,
  Tetrahedron,
  Text,
  Text3D,
  Texture,
  Torus,
  TorusKnot,
  TrackballControls,
  Trail,
  TrailTexture,
  TransformControls,
  Tube,
  VideoTexture,
  View,
  WebcamVideoTexture,
  Wireframe,
  accumulativeContext,
  calcPosFromAngles,
  calculateScaleFactor,
  checkIfFrameIsEmpty,
  createInstances,
  getFirstFrame,
  isWebGL2Available,
  meshBounds,
  shaderMaterial,
  useAnimations,
  useAspect,
  useBVH,
  useBounds,
  useBoxProjectedEnv,
  useCamera,
  useContextBridge,
  useCubeCamera,
  useCubeTexture,
  useCursor,
  useDepthBuffer,
  useDetectGPU,
  useEnvironment,
  useFBO,
  useFBX,
  useFaceControls,
  useFaceLandmarker,
  useFont,
  useGLTF,
  useGizmoContext,
  useHelper,
  useIntersect,
  useKTX2,
  useKeyboardControls,
  useMask,
  useMatcapTexture,
  useMotion,
  useNormalTexture,
  usePerformanceMonitor,
  useProgress,
  useScroll,
  useSelect,
  useSpriteAnimator,
  useSpriteLoader,
  useSurfaceSampler,
  useTexture,
  useTrail,
  useTrailTexture,
  useVideoTexture,
} from "@react-three/drei";
import type {
  AccumulativeShadowsProps,
  ArcballControlsProps,
  Args,
  AsciiRendererProps,
  BBAnchorProps,
  BVHOptions,
  BackdropProps,
  BillboardProps,
  BoundsApi,
  BoundsProps,
  BvhProps,
  CameraControlsProps,
  CameraShakeProps,
  CatmullRomLineProps,
  CausticsProps,
  CenterProps,
  CloneProps,
  CloudProps,
  CloudsProps,
  ComputedAttributeProps,
  ContactShadowsProps,
  ContainerProps,
  CubeCameraOptions,
  CubeCameraProps,
  CubeTextureOptions,
  CubeTextureProps,
  CubicBezierLineProps,
  CurveModifierProps,
  CurveModifierRef,
  DecalProps,
  DetailedProps,
  DetectGPUProps,
  DeviceOrientationControlsProps,
  EdgesProps,
  EdgesRef,
  EffectsProps,
  EnvironmentLoaderProps,
  EnvironmentProps,
  ExampleApi,
  ExampleProps,
  FaceControlsApi,
  FaceControlsProps,
  FaceLandmarkerProps,
  FacemeshApi,
  FacemeshEyeApi,
  FacemeshEyeProps,
  FacemeshProps,
  FboProps,
  FirstPersonControlsProps,
  FisheyeProps,
  FloatProps,
  FlyControlsProps,
  FontData,
  FrameData,
  GizmoHelperProps,
  GltfProps,
  Glyph,
  GradientTextureProps,
  GridMaterialType,
  GridProps,
  HelperProps,
  HudProps,
  ImageProps,
  InstanceProps,
  InstancedAttributeProps,
  InstancesProps,
  KeyboardControlsEntry,
  KeyboardControlsProps,
  LightProps,
  LineProps,
  MapControlsProps,
  MappedTextureType,
  MarchingCubeProps,
  MarchingCubesProps,
  MarchingPlaneProps,
  MaskProps,
  MediaPipeFaceMesh,
  MediaPipePoints,
  MergedProps,
  MeshDiscardMaterialProps,
  MeshDistortMaterialProps,
  MeshLineGeometry,
  MeshReflectorMaterialProps,
  MeshRefractionMaterialProps,
  MeshTransmissionMaterialProps,
  MetaData,
  MotionPathProps,
  MotionPathRef,
  MultiMaterialProps,
  OnCenterCallbackProps,
  OrbitControlsChangeEvent,
  OrbitControlsProps,
  OrthographicCameraProps,
  OutlinesProps,
  PerformanceMonitorApi,
  PerformanceMonitorProps,
  PerspectiveCameraProps,
  PivotControlsProps,
  PointMaterialProps,
  PointerLockControlsProps,
  PointsBuffersProps,
  PointsInstancesProps,
  PortalProps,
  PositionalAudioProps,
  PreloadProps,
  PresentationControlProps,
  QuadraticBezierLineProps,
  QuadraticBezierLineRef,
  RandomizedLightProps,
  RenderCubeTextureApi,
  RenderCubeTextureProps,
  RenderTextureProps,
  ResizeProps,
  RoundedBoxGeometryProps,
  RoundedBoxProps,
  SamplerProps,
  ScreenQuadProps,
  ScreenSizerProps,
  ScreenSpaceProps,
  ScreenVideoTextureProps,
  ScrollControlsProps,
  ScrollControlsState,
  ScrollProps,
  SegmentProps,
  SegmentsProps,
  SelectProps,
  ShadowAlphaProps,
  ShadowProps,
  ShadowType,
  ShakeController,
  ShapeProps,
  SharedState,
  Size,
  SizeProps,
  SkyProps,
  SoftShadowsProps,
  SparklesProps,
  SplatMaterialType,
  SplatProps,
  SpotLightProps,
  SpriteAnimatorProps,
  SpriteData,
  StageProps,
  StarsProps,
  StatsGlProps,
  StatsProps,
  SvgProps,
  TargetMesh,
  Text3DProps,
  TextProps,
  TrackballControlsProps,
  TrailProps,
  TrailTextureProps,
  TransformControlsProps,
  TransformFn,
  VideoTextureProps,
  ViewProps,
  ViewportProps,
  WebcamVideoTextureProps,
  WobbleMaterialProps,
  useSurfaceSamplerProps,
} from "@react-three/drei";

/** Every runtime export of @react-three/drei, keyed by its exact export name. */
export const dreiRuntime = {
  AccumulativeShadows,
  AdaptiveDpr,
  AdaptiveEvents,
  ArcballControls,
  AsciiRenderer,
  BBAnchor,
  Backdrop,
  BakeShadows,
  Billboard,
  Bounds,
  Box,
  Bvh,
  CameraControls,
  CameraControlsImpl,
  CameraShake,
  Capsule,
  CatmullRomLine,
  Caustics,
  Center,
  Circle,
  Clone,
  Cloud,
  CloudInstance,
  Clouds,
  ComputedAttribute,
  Cone,
  ContactShadows,
  CubeCamera,
  CubeTexture,
  CubicBezierLine,
  CurveModifier,
  CycleRaycast,
  Cylinder,
  Decal,
  Detailed,
  DetectGPU,
  DeviceOrientationControls,
  Dodecahedron,
  DragControls,
  Edges,
  Effects,
  Environment,
  EnvironmentCube,
  EnvironmentMap,
  EnvironmentPortal,
  Example,
  Extrude,
  FaceControls,
  FaceLandmarker,
  FaceLandmarkerDefaults,
  Facemesh,
  FacemeshDatas,
  FacemeshEye,
  FacemeshEyeDefaults,
  Fbo,
  Fbx,
  FirstPersonControls,
  Fisheye,
  Float,
  FlyControls,
  GizmoHelper,
  GizmoViewcube,
  GizmoViewport,
  Gltf,
  GradientTexture,
  GradientType,
  Grid,
  Helper,
  Html,
  Hud,
  Icosahedron,
  Image,
  Instance,
  InstancedAttribute,
  Instances,
  IsObject,
  KeyboardControls,
  Ktx2,
  Lathe,
  Lightformer,
  Line,
  Loader,
  MapControls,
  MarchingCube,
  MarchingCubes,
  MarchingPlane,
  Mask,
  MatcapTexture,
  Merged,
  MeshDiscardMaterial,
  MeshDistortMaterial,
  MeshPortalMaterial,
  MeshReflectorMaterial,
  MeshRefractionMaterial,
  MeshTransmissionMaterial,
  MeshWobbleMaterial,
  MotionPathControls,
  MultiMaterial,
  NormalTexture,
  Octahedron,
  OrbitControls,
  OrthographicCamera,
  Outlines,
  PerformanceMonitor,
  PerspectiveCamera,
  PivotControls,
  Plane,
  Point,
  PointMaterial,
  PointMaterialImpl,
  PointerLockControls,
  Points,
  PointsBuffer,
  Polyhedron,
  PositionMesh,
  PositionPoint,
  PositionalAudio,
  Preload,
  PresentationControls,
  Progress,
  QuadraticBezierLine,
  RandomizedLight,
  RenderCubeTexture,
  RenderTexture,
  Resize,
  Ring,
  RoundedBox,
  RoundedBoxGeometry,
  Sampler,
  ScreenQuad,
  ScreenSizer,
  ScreenSpace,
  ScreenVideoTexture,
  Scroll,
  ScrollControls,
  Segment,
  SegmentObject,
  Segments,
  Select,
  Shadow,
  ShadowAlpha,
  Shape,
  Sky,
  SoftShadows,
  Sparkles,
  Sphere,
  Splat,
  SpotLight,
  SpotLightShadow,
  SpriteAnimator,
  Stage,
  Stars,
  Stats,
  StatsGl,
  Svg,
  Tetrahedron,
  Text,
  Text3D,
  Texture,
  Torus,
  TorusKnot,
  TrackballControls,
  Trail,
  TrailTexture,
  TransformControls,
  Tube,
  VideoTexture,
  View,
  WebcamVideoTexture,
  Wireframe,
  accumulativeContext,
  calcPosFromAngles,
  calculateScaleFactor,
  checkIfFrameIsEmpty,
  createInstances,
  getFirstFrame,
  isWebGL2Available,
  meshBounds,
  shaderMaterial,
  useAnimations,
  useAspect,
  useBVH,
  useBounds,
  useBoxProjectedEnv,
  useCamera,
  useContextBridge,
  useCubeCamera,
  useCubeTexture,
  useCursor,
  useDepthBuffer,
  useDetectGPU,
  useEnvironment,
  useFBO,
  useFBX,
  useFaceControls,
  useFaceLandmarker,
  useFont,
  useGLTF,
  useGizmoContext,
  useHelper,
  useIntersect,
  useKTX2,
  useKeyboardControls,
  useMask,
  useMatcapTexture,
  useMotion,
  useNormalTexture,
  usePerformanceMonitor,
  useProgress,
  useScroll,
  useSelect,
  useSpriteAnimator,
  useSpriteLoader,
  useSurfaceSampler,
  useTexture,
  useTrail,
  useTrailTexture,
  useVideoTexture,
} as const;

export type DreiRuntimeName = keyof typeof dreiRuntime;

/** Type-level registry exercising every type export of @react-three/drei. */
export interface DreiTypeCatalog {
  AccumulativeShadowsProps: AccumulativeShadowsProps;
  ArcballControlsProps: ArcballControlsProps;
  Args: Args<typeof globalThis.Object>;
  AsciiRendererProps: AsciiRendererProps;
  BBAnchorProps: BBAnchorProps;
  BVHOptions: BVHOptions;
  BackdropProps: BackdropProps;
  BillboardProps: BillboardProps;
  BoundsApi: BoundsApi;
  BoundsProps: BoundsProps;
  BvhProps: BvhProps;
  CameraControlsProps: CameraControlsProps;
  CameraShakeProps: CameraShakeProps;
  CatmullRomLineProps: CatmullRomLineProps;
  CausticsProps: CausticsProps;
  CenterProps: CenterProps;
  CloneProps: CloneProps;
  CloudProps: CloudProps;
  CloudsProps: CloudsProps;
  ComputedAttributeProps: ComputedAttributeProps;
  ContactShadowsProps: ContactShadowsProps;
  ContainerProps: ContainerProps;
  CubeCameraOptions: CubeCameraOptions;
  CubeCameraProps: CubeCameraProps;
  CubeTextureOptions: CubeTextureOptions;
  CubeTextureProps: CubeTextureProps;
  CubicBezierLineProps: CubicBezierLineProps;
  CurveModifierProps: CurveModifierProps;
  CurveModifierRef: CurveModifierRef;
  DecalProps: DecalProps;
  DetailedProps: DetailedProps;
  DetectGPUProps: DetectGPUProps;
  DeviceOrientationControlsProps: DeviceOrientationControlsProps;
  EdgesProps: EdgesProps;
  EdgesRef: EdgesRef;
  EffectsProps: EffectsProps;
  EnvironmentLoaderProps: EnvironmentLoaderProps;
  EnvironmentProps: EnvironmentProps;
  ExampleApi: ExampleApi;
  ExampleProps: ExampleProps;
  FaceControlsApi: FaceControlsApi;
  FaceControlsProps: FaceControlsProps;
  FaceLandmarkerProps: FaceLandmarkerProps;
  FacemeshApi: FacemeshApi;
  FacemeshEyeApi: FacemeshEyeApi;
  FacemeshEyeProps: FacemeshEyeProps;
  FacemeshProps: FacemeshProps;
  FboProps: FboProps;
  FirstPersonControlsProps: FirstPersonControlsProps;
  FisheyeProps: FisheyeProps;
  FloatProps: FloatProps;
  FlyControlsProps: FlyControlsProps;
  FontData: FontData;
  FrameData: FrameData;
  GizmoHelperProps: GizmoHelperProps;
  GltfProps: GltfProps;
  Glyph: Glyph;
  GradientTextureProps: GradientTextureProps;
  GridMaterialType: GridMaterialType;
  GridProps: GridProps;
  HelperProps: HelperProps<new (a: number) => object>;
  HudProps: HudProps;
  ImageProps: ImageProps;
  InstanceProps: InstanceProps;
  InstancedAttributeProps: InstancedAttributeProps;
  InstancesProps: InstancesProps;
  KeyboardControlsEntry: KeyboardControlsEntry;
  KeyboardControlsProps: KeyboardControlsProps;
  LightProps: LightProps;
  LineProps: LineProps;
  MapControlsProps: MapControlsProps;
  MappedTextureType: MappedTextureType<string>;
  MarchingCubeProps: MarchingCubeProps;
  MarchingCubesProps: MarchingCubesProps;
  MarchingPlaneProps: MarchingPlaneProps;
  MaskProps: MaskProps;
  MediaPipeFaceMesh: MediaPipeFaceMesh;
  MediaPipePoints: MediaPipePoints;
  MergedProps: MergedProps;
  MeshDiscardMaterialProps: MeshDiscardMaterialProps;
  MeshDistortMaterialProps: MeshDistortMaterialProps;
  MeshLineGeometry: MeshLineGeometry;
  MeshReflectorMaterialProps: MeshReflectorMaterialProps;
  MeshRefractionMaterialProps: MeshRefractionMaterialProps;
  MeshTransmissionMaterialProps: MeshTransmissionMaterialProps;
  MetaData: MetaData;
  MotionPathProps: MotionPathProps;
  MotionPathRef: MotionPathRef;
  MultiMaterialProps: MultiMaterialProps;
  OnCenterCallbackProps: OnCenterCallbackProps;
  OrbitControlsChangeEvent: OrbitControlsChangeEvent;
  OrbitControlsProps: OrbitControlsProps;
  OrthographicCameraProps: OrthographicCameraProps;
  OutlinesProps: OutlinesProps;
  PerformanceMonitorApi: PerformanceMonitorApi;
  PerformanceMonitorProps: PerformanceMonitorProps;
  PerspectiveCameraProps: PerspectiveCameraProps;
  PivotControlsProps: PivotControlsProps;
  PointMaterialProps: PointMaterialProps;
  PointerLockControlsProps: PointerLockControlsProps;
  PointsBuffersProps: PointsBuffersProps;
  PointsInstancesProps: PointsInstancesProps;
  PortalProps: PortalProps;
  PositionalAudioProps: PositionalAudioProps;
  PreloadProps: PreloadProps;
  PresentationControlProps: PresentationControlProps;
  QuadraticBezierLineProps: QuadraticBezierLineProps;
  QuadraticBezierLineRef: QuadraticBezierLineRef;
  RandomizedLightProps: RandomizedLightProps;
  RenderCubeTextureApi: RenderCubeTextureApi;
  RenderCubeTextureProps: RenderCubeTextureProps;
  RenderTextureProps: RenderTextureProps;
  ResizeProps: ResizeProps;
  RoundedBoxGeometryProps: RoundedBoxGeometryProps;
  RoundedBoxProps: RoundedBoxProps;
  SamplerProps: SamplerProps;
  ScreenQuadProps: ScreenQuadProps;
  ScreenSizerProps: ScreenSizerProps;
  ScreenSpaceProps: ScreenSpaceProps;
  ScreenVideoTextureProps: ScreenVideoTextureProps;
  ScrollControlsProps: ScrollControlsProps;
  ScrollControlsState: ScrollControlsState;
  ScrollProps: ScrollProps;
  SegmentProps: SegmentProps;
  SegmentsProps: SegmentsProps;
  SelectProps: SelectProps;
  ShadowAlphaProps: ShadowAlphaProps;
  ShadowProps: ShadowProps;
  ShadowType: ShadowType;
  ShakeController: ShakeController;
  ShapeProps: ShapeProps<typeof globalThis.Object>;
  SharedState: SharedState;
  Size: Size;
  SizeProps: SizeProps;
  SkyProps: SkyProps;
  SoftShadowsProps: SoftShadowsProps;
  SparklesProps: SparklesProps;
  SplatMaterialType: SplatMaterialType;
  SplatProps: SplatProps;
  SpotLightProps: SpotLightProps;
  SpriteAnimatorProps: SpriteAnimatorProps;
  SpriteData: SpriteData;
  StageProps: StageProps;
  StarsProps: StarsProps;
  StatsGlProps: StatsGlProps;
  StatsProps: StatsProps;
  SvgProps: SvgProps;
  TargetMesh: TargetMesh;
  Text3DProps: Text3DProps;
  TextProps: TextProps;
  TrackballControlsProps: TrackballControlsProps;
  TrailProps: TrailProps;
  TrailTextureProps: TrailTextureProps;
  TransformControlsProps: TransformControlsProps;
  TransformFn: TransformFn;
  VideoTextureProps: VideoTextureProps;
  ViewProps: ViewProps;
  ViewportProps: ViewportProps;
  WebcamVideoTextureProps: WebcamVideoTextureProps;
  WobbleMaterialProps: WobbleMaterialProps;
  useSurfaceSamplerProps: useSurfaceSamplerProps;
  CameraControls: CameraControls;
}

/** Compile-time assertion that every runtime export is addressable by name. */
export type DreiRuntimeCatalog = { [K in DreiRuntimeName]: typeof dreiRuntime[K] };
