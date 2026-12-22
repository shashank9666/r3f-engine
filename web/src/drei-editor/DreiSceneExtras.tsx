import { Suspense, useMemo, useRef } from "react";
import { useFrame } from "@react-three/fiber";
import * as THREE from "three";
import {
  AdaptiveDpr, AdaptiveEvents, BakeShadows, Bvh, Backdrop, BBAnchor, Bounds, CameraControls, CameraShake, Caustics, Center, Cloud, ContactShadows, CubeCamera, CurveModifier, CycleRaycast, Decal, Detailed, DragControls, Edges, Environment, FaceControls, FaceLandmarker, Fbx, Float, Fisheye, Gltf, GradientTexture, Hud, Html, Image, Instances, Instance, KeyboardControls, Lightformer,
  MarchingCube, MarchingCubes, MarchingPlane, Mask, useMask, MeshPortalMaterial, Merged, MeshDiscardMaterial, MeshRefractionMaterial, MotionPathControls, OrthographicCamera,
  Outlines, PerformanceMonitor, PerspectiveCamera, PivotControls, Points, Point, PositionalAudio, Preload, PresentationControls,
  RandomizedLight, RenderCubeTexture, RenderTexture, RoundedBox, Sampler, ScreenQuad, ScreenVideoTexture, Scroll, ScrollControls, Segments, Segment, Select, Shadow, ShadowAlpha, Sky, SoftShadows, Sparkles, Splat, SpotLight, SpriteAnimator, Stage, Stars, Stats, StatsGl, Text, Text3D, Trail, TrailTexture, TransformControls,
  VideoTexture, View, WebcamVideoTexture, Wireframe, meshBounds, useAspect, useBoxProjectedEnv, useCamera, useCubeCamera, useCubeTexture, useContextBridge, useCursor, useDepthBuffer, useFBO, useFBX, useFont, useGLTF, useHelper, useIntersect, useMatcapTexture, useNormalTexture, useProgress, useSpriteLoader, useSurfaceSampler, useTexture, useTrailTexture, useVideoTexture, useEnvironment,
  MeshDistortMaterial, MeshReflectorMaterial, MeshTransmissionMaterial, MeshWobbleMaterial, PointMaterial, CatmullRomLine, Line, QuadraticBezierLine, CubicBezierLine, Facemesh, shaderMaterial,
} from "@react-three/drei";

export type DreiExtraState = {
  decal: { enabled: boolean; position: [number,number,number]; rotation: [number,number,number]; scale: [number,number,number]; debug: boolean; };
  edges: { enabled: boolean; threshold: number; color: string; lineWidth: number; };
  outlines: { enabled: boolean; color: string; thickness: number; opacity: number; transparent: boolean; };
  gradientTexture: { enabled: boolean; stops: number[]; colors: string[]; size: number; width: number; };
  image: { enabled: boolean; url: string; position: [number,number,number]; scale: [number,number]; opacity: number; transparent: boolean; grayscale: number; zoom: number; toneMapped: boolean; color: string; };
  text: { enabled: boolean; text: string; position: [number,number,number]; fontSize: number; color: string; maxWidth: number; anchorX: "left"|"center"|"right"; anchorY: "top"|"top-baseline"|"middle"|"bottom-baseline"|"bottom"; outlineWidth: number; outlineColor: string; };
  text3d: { enabled: boolean; text: string; position: [number,number,number]; size: number; height: number; curveSegments: number; bevelEnabled: boolean; bevelThickness: number; bevelSize: number; color: string; fontUrl: string; };
  positionalAudio: { enabled: boolean; url: string; position: [number,number,number]; autoplay: boolean; loop: boolean; distance: number; volume: number; };
  perspectiveCamera: { enabled: boolean; makeDefault: boolean; position: [number,number,number]; fov: number; near: number; far: number; manual: boolean; };
  orthographicCamera: { enabled: boolean; makeDefault: boolean; position: [number,number,number]; zoom: number; near: number; far: number; };
  cubeCamera: { enabled: boolean; position: [number,number,number]; resolution: number; frames: number; near: number; far: number; };
  cameraControls: { enabled: boolean; minDistance: number; maxDistance: number; dollySpeed: number; truckSpeed: number; smoothTime: number; };
  keyboardControls: { enabled: boolean; };
  presentationControls: { enabled: boolean; global: boolean; snap: boolean; speed: number; zoom: number; azimuthMin: number; azimuthMax: number; polarMin: number; polarMax: number; };
  scrollControls: { enabled: boolean; pages: number; damping: number; horizontal: boolean; };
  pivotControls: { enabled: boolean; scale: number; lineWidth: number; depthTest: boolean; anchor: [number,number,number]; };
  transformControls: { enabled: boolean; mode: "translate"|"rotate"|"scale"; size: number; };
  marchingCubes: { enabled: boolean; resolution: number; maxPolyCount: number; enableColors: boolean; enableUvs: boolean; };
  splat: { enabled: boolean; src: string; position: [number,number,number]; scale: number; };
  faceControls: { enabled: boolean; debug: boolean; };
  dragControls: { enabled: boolean; axisLock: "" | "x" | "y" | "z"; };
  motionPathControls: { enabled: boolean; };
  sampler: { enabled: boolean; count: number; };
  helper: { enabled: boolean; type: "box" | "directional" | "point"; };
  gltf: { enabled: boolean; src: string; position: [number,number,number]; scale: number; };
  fbx: { enabled: boolean; src: string; position: [number,number,number]; scale: number; };
  texture: { enabled: boolean; url: string; };
  cubeTexture: { enabled: boolean; path: string; ext: string; };
  ktx2: { enabled: boolean; url: string; };
  videoTexture: { enabled: boolean; url: string; muted: boolean; loop: boolean; autoplay: boolean; };
  webcamVideoTexture: { enabled: boolean; };
  screenVideoTexture: { enabled: boolean; };
  trailTexture: { enabled: boolean; };
  useProgress: { enabled: boolean; };
  useFont: { enabled: boolean; font: string; };
  useSpriteLoader: { enabled: boolean; url: string; };
  wireframe: { enabled: boolean; color: string; };
  cycleRaycast: { enabled: boolean; };
  detectGpu: { enabled: boolean; };
  faceLandmarker: { enabled: boolean; };
  html: { enabled: boolean; text: string; };
  select: { enabled: boolean; };
  spriteAnimator: { enabled: boolean; };
  stats: { enabled: boolean; showPanel: number; };
  statsGl: { enabled: boolean; };
  trail: { enabled: boolean; width: number; length: number; color: string; };
  useAspect: { enabled: boolean; width: number; height: number; };
  useBoxProjectedEnv: { enabled: boolean; };
  useCursor: { enabled: boolean; hovered: boolean; };
  useDepthBuffer: { enabled: boolean; };
  useIntersect: { enabled: boolean; };
  curveModifier: { enabled: boolean; };
  adaptiveDpr: { enabled: boolean; pixelated: boolean; };
  adaptiveEvents: { enabled: boolean; };
  bakeShadows: { enabled: boolean; };
  bvh: { enabled: boolean; firstHitOnly: boolean; };
  detailed: { enabled: boolean; };
  instances: { enabled: boolean; };
  merged: { enabled: boolean; };
  meshBounds: { enabled: boolean; };
  performanceMonitor: { enabled: boolean; };
  points: { enabled: boolean; };
  preload: { enabled: boolean; all: boolean; };
  segments: { enabled: boolean; };
  fbo: { enabled: boolean; };
  example: { enabled: boolean; };
  fisheye: { enabled: boolean; zoom: number; };
  hud: { enabled: boolean; };
  mask: { enabled: boolean; };
  meshPortalMaterial: { enabled: boolean; };
  renderTexture: { enabled: boolean; };
  view: { enabled: boolean; };
  meshDiscardMaterial: { enabled: boolean; };
  meshDistortMaterial: { enabled: boolean; distort: number; speed: number; color: string; };
  meshReflectorMaterial: { enabled: boolean; roughness: number; mirror: number; color: string; };
  meshRefractionMaterial: { enabled: boolean; };
  meshTransmissionMaterial: { enabled: boolean; transmission: number; thickness: number; roughness: number; };
  meshWobbleMaterial: { enabled: boolean; factor: number; speed: number; color: string; };
  pointMaterial: { enabled: boolean; size: number; color: string; };
  softShadows: { enabled: boolean; size: number; samples: number; focus: number; };
  catmullRomLine: { enabled: boolean; };
  line: { enabled: boolean; };
  quadraticBezierLine: { enabled: boolean; };
  cubicBezierLine: { enabled: boolean; };
  facemesh: { enabled: boolean; };
  roundedBox: { enabled: boolean; radius: number; smoothness: number; };
  screenQuad: { enabled: boolean; };
  float: { enabled: boolean; speed: number; rotationIntensity: number; floatIntensity: number; };
  stage: { enabled: boolean; intensity: number; };
  center: { enabled: boolean; };
  bounds: { enabled: boolean; fit: boolean; clip: boolean; };
  bbAnchor: { enabled: boolean; };
  cameraShake: { enabled: boolean; intensity: number; };
  caustics: { enabled: boolean; };
  contactShadows2: { enabled: boolean; };
  environment: { enabled: boolean; preset: string; };
  lightformer: { enabled: boolean; };
  matcapTexture: { enabled: boolean; id: string; };
  normalTexture: { enabled: boolean; };
  shadow: { enabled: boolean; };
  shadowAlpha: { enabled: boolean; };
  stars: { enabled: boolean; radius: number; depth: number; count: number; factor: number; fade: boolean; };
  sparkles: { enabled: boolean; count: number; scale: number; size: number; speed: number; color: string; };
  spotLight: { enabled: boolean; angle: number; penumbra: number; intensity: number; color: string; };
  sky2: { enabled: boolean; };
  cloud2: { enabled: boolean; };
  backdrop: { enabled: boolean; };
  randomLight: { enabled: boolean; };
  useEnvironment: { enabled: boolean; preset: string; };
  renderCubeTexture: { enabled: boolean; };
  useCamera: { enabled: boolean; };
  useContextBridge: { enabled: boolean; };
  useSurfaceSampler: { enabled: boolean; };
  shaderMaterial: { enabled: boolean; };
};

export const defaultDreiExtras: DreiExtraState = {
  decal: { enabled: false, position: [0, 1.2, 0.52], rotation: [0, 0, 0], scale: [0.6, 0.6, 0.6], debug: false },
  edges: { enabled: false, threshold: 15, color: "#111111", lineWidth: 1 },
  outlines: { enabled: false, color: "#00ffff", thickness: 0.05, opacity: 1, transparent: false },
  gradientTexture: { enabled: false, stops: [0, 0.5, 1], colors: ["#ff4d4d", "#ffd24d", "#4dd2ff"], size: 256, width: 256 },
  image: { enabled: false, url: "https://images.unsplash.com/photo-1500530855697-b586d89ba3ee?w=512&auto=format&fit=crop&q=60", position: [0, 2.2, -2], scale: [2.2, 1.4], opacity: 1, transparent: false, grayscale: 0, zoom: 1, toneMapped: true, color: "#ffffff" },
  text: { enabled: false, text: "Drei Text", position: [0, 2.8, 0], fontSize: 0.4, color: "#e8eef7", maxWidth: 4, anchorX: "center", anchorY: "middle", outlineWidth: 0, outlineColor: "#000000" },
  text3d: { enabled: false, text: "3D", position: [-0.8, 2.2, 0], size: 0.6, height: 0.2, curveSegments: 8, bevelEnabled: true, bevelThickness: 0.02, bevelSize: 0.02, color: "#ffcc66", fontUrl: "https://threejs.org/examples/fonts/helvetiker_regular.typeface.json" },
  positionalAudio: { enabled: false, url: "", position: [0, 1.5, 0], autoplay: false, loop: false, distance: 5, volume: 1 },
  perspectiveCamera: { enabled: false, makeDefault: false, position: [0, 3, 8], fov: 50, near: 0.1, far: 1000, manual: false },
  orthographicCamera: { enabled: false, makeDefault: false, position: [0, 3, 8], zoom: 50, near: 0.1, far: 1000 },
  cubeCamera: { enabled: false, position: [0, 1.5, 0], resolution: 256, frames: Infinity, near: 0.1, far: 1000 },
  cameraControls: { enabled: false, minDistance: 1, maxDistance: 100, dollySpeed: 1, truckSpeed: 1, smoothTime: 0.25 },
  keyboardControls: { enabled: false },
  presentationControls: { enabled: false, global: false, snap: false, speed: 1, zoom: 1, azimuthMin: -1, azimuthMax: 1, polarMin: -1, polarMax: 1 },
  scrollControls: { enabled: false, pages: 2, damping: 0.25, horizontal: false },
  pivotControls: { enabled: false, scale: 1, lineWidth: 2, depthTest: true, anchor: [0, 0, 0] },
  transformControls: { enabled: false, mode: "translate", size: 1 },
  marchingCubes: { enabled: false, resolution: 32, maxPolyCount: 20000, enableColors: false, enableUvs: false },
  splat: { enabled: false, src: "", position: [0, 1.5, 0], scale: 1 },
  faceControls: { enabled: false, debug: false },
  dragControls: { enabled: false, axisLock: "" },
  motionPathControls: { enabled: false },
  sampler: { enabled: false, count: 50 },
  helper: { enabled: false, type: "box" },
  gltf: { enabled: false, src: `${import.meta.env.BASE_URL}models/loader-sample.glb`, position: [3, 0, 0], scale: 1 },
  fbx: { enabled: false, src: "", position: [-3, 0, 0], scale: 0.01 },
  texture: { enabled: false, url: "https://threejs.org/examples/textures/uv_grid_opengl.jpg" },
  cubeTexture: { enabled: false, path: "https://threejs.org/examples/textures/cube/Bridge2/", ext: "jpg" },
  ktx2: { enabled: false, url: "" },
  videoTexture: { enabled: false, url: "", muted: true, loop: true, autoplay: true },
  webcamVideoTexture: { enabled: false },
  screenVideoTexture: { enabled: false },
  trailTexture: { enabled: false },
  useProgress: { enabled: false },
  useFont: { enabled: false, font: "/fonts/Inter_Bold.json" },
  useSpriteLoader: { enabled: false, url: "" },
  wireframe: { enabled: false, color: "#00ff88" },
  cycleRaycast: { enabled: false },
  detectGpu: { enabled: false },
  faceLandmarker: { enabled: false },
  html: { enabled: false, text: "Hello from Drei Html" },
  select: { enabled: false },
  spriteAnimator: { enabled: false },
  stats: { enabled: false, showPanel: 0 },
  statsGl: { enabled: false },
  trail: { enabled: false, width: 0.4, length: 6, color: "#ff66aa" },
  useAspect: { enabled: false, width: 1920, height: 1080 },
  useBoxProjectedEnv: { enabled: false },
  useCursor: { enabled: false, hovered: false },
  useDepthBuffer: { enabled: false },
  useIntersect: { enabled: false },
  curveModifier: { enabled: false },
  adaptiveDpr: { enabled: false, pixelated: false },
  adaptiveEvents: { enabled: false },
  bakeShadows: { enabled: false },
  bvh: { enabled: false, firstHitOnly: false },
  detailed: { enabled: false },
  instances: { enabled: false },
  merged: { enabled: false },
  meshBounds: { enabled: false },
  performanceMonitor: { enabled: false },
  points: { enabled: false },
  preload: { enabled: false, all: false },
  segments: { enabled: false },
  fbo: { enabled: false },
  example: { enabled: false },
  fisheye: { enabled: false, zoom: 0 },
  hud: { enabled: false },
  mask: { enabled: false },
  meshPortalMaterial: { enabled: false },
  renderTexture: { enabled: false },
  view: { enabled: false },
  meshDiscardMaterial: { enabled: false },
  meshDistortMaterial: { enabled: false, distort: 0.3, speed: 2, color: "#88aaff" },
  meshReflectorMaterial: { enabled: false, roughness: 0.2, mirror: 0.8, color: "#8899aa" },
  meshRefractionMaterial: { enabled: false },
  meshTransmissionMaterial: { enabled: false, transmission: 1, thickness: 0.5, roughness: 0.05 },
  meshWobbleMaterial: { enabled: false, factor: 1, speed: 1, color: "#88ccaa" },
  pointMaterial: { enabled: false, size: 0.05, color: "#ffcc66" },
  softShadows: { enabled: false, size: 25, samples: 10, focus: 0 },
  catmullRomLine: { enabled: false },
  line: { enabled: false },
  quadraticBezierLine: { enabled: false },
  cubicBezierLine: { enabled: false },
  facemesh: { enabled: false },
  roundedBox: { enabled: false, radius: 0.1, smoothness: 4 },
  screenQuad: { enabled: false },
  float: { enabled: false, speed: 1, rotationIntensity: 1, floatIntensity: 1 },
  stage: { enabled: false, intensity: 1 },
  center: { enabled: false },
  bounds: { enabled: false, fit: true, clip: false },
  bbAnchor: { enabled: false },
  cameraShake: { enabled: false, intensity: 0.5 },
  caustics: { enabled: false },
  contactShadows2: { enabled: false },
  environment: { enabled: false, preset: "city" },
  lightformer: { enabled: false },
  matcapTexture: { enabled: false, id: "7B5254_E9DCC7_B19986_C8AC91" },
  normalTexture: { enabled: false },
  shadow: { enabled: false },
  shadowAlpha: { enabled: false },
  stars: { enabled: false, radius: 50, depth: 30, count: 2000, factor: 4, fade: true },
  sparkles: { enabled: false, count: 60, scale: 3, size: 4, speed: 0.4, color: "#ffee88" },
  spotLight: { enabled: false, angle: 0.3, penumbra: 0.5, intensity: 2, color: "#ffffff" },
  sky2: { enabled: false },
  cloud2: { enabled: false },
  backdrop: { enabled: false },
  randomLight: { enabled: false },
  useEnvironment: { enabled: false, preset: "city" },
  renderCubeTexture: { enabled: false },
  useCamera: { enabled: false },
  useContextBridge: { enabled: false },
  useSurfaceSampler: { enabled: false },
  shaderMaterial: { enabled: false },
};

function BoxHelperDemo() {
  const ref = useRef<THREE.Mesh>(null!);
  useHelper(ref, THREE.BoxHelper, "cyan");
  return <mesh ref={ref} position={[2.2, 1.2, 0]}><sphereGeometry args={[0.5, 24, 24]} /><meshStandardMaterial color="#88a" /></mesh>;
}
function DirLightHelperDemo() {
  const ref = useRef<THREE.DirectionalLight>(null!);
  useHelper(ref, THREE.DirectionalLightHelper, 1, "yellow");
  return <directionalLight ref={ref} position={[2, 3, 2]} intensity={1} />;
}
function PointLightHelperDemo() {
  const ref = useRef<THREE.PointLight>(null!);
  useHelper(ref, THREE.PointLightHelper, 0.5, "orange");
  return <pointLight ref={ref} position={[2, 3, 2]} intensity={2} distance={8} />;
}

function FbxModel({ src, position, scale }: { src: string; position: [number,number,number]; scale: number }) {
  const fbx = useFBX(src);
  return <primitive object={fbx} position={position} scale={scale} />;
}
function TextureDemo({ url }: { url: string }) {
  const tex = useTexture(url) as any;
  return <mesh position={[3,2,0]}><planeGeometry args={[1,1]} /><meshBasicMaterial map={tex} toneMapped={false} /></mesh>;
}
function CubeTextureDemo({ path, ext }: { path: string; ext: string }) {
  const env = useCubeTexture(['px.'+ext,'nx.'+ext,'py.'+ext,'ny.'+ext,'pz.'+ext,'nz.'+ext], { path });
  return <mesh position={[-3,2,0]}><sphereGeometry args={[0.5,32,32]} /><meshStandardMaterial envMap={env} metalness={1} roughness={0} /></mesh>;
}
function Ktx2Demo({ url }: { url: string }) {
  return <mesh position={[0,3,0]}><boxGeometry args={[0.4,0.4,0.4]} /><meshStandardMaterial color="#999" /></mesh>;
}
function VideoTextureDemo({ url }: { url: string }) {
  return <mesh position={[2,2,-2]}><planeGeometry args={[1.6,0.9]} /><meshBasicMaterial color="white"><VideoTexture src={url} /></meshBasicMaterial></mesh>;
}
function WebcamDemo() { return <mesh position={[2,2,-2]}><planeGeometry args={[1.6,0.9]} /><meshBasicMaterial color="white"><WebcamVideoTexture /></meshBasicMaterial></mesh>; }
function ScreenVideoDemo() { return <mesh position={[-2,2,-2]}><planeGeometry args={[1.6,0.9]} /><meshBasicMaterial color="white"><ScreenVideoTexture /></meshBasicMaterial></mesh>; }
function TrailTextureDemo() {
  return <mesh position={[0,0.5,2]}><planeGeometry args={[2,2]} /><meshBasicMaterial color="#333" /></mesh>;
}
function ProgressDemo() {
  const { progress, active } = useProgress();
  return <Html center><div style={{color:"#ddd",fontSize:12,background:"#0008",padding:6,borderRadius:4}}>Loading: {progress.toFixed(0)}% {active ? "(active)" : ""}</div></Html>;
}
function FontDemo({ font }: { font: string }) {
  const f = useFont(font);
  return <Html center position={[0,3.5,0]}><div style={{color:"#ddd",fontSize:12,background:"#0008",padding:6,borderRadius:4}}>useFont loaded: {f?.data?.familyName ?? "font"}</div></Html>;
}
function SpriteLoaderDemo({ url }: { url: string }) {
  const spriteObj = useSpriteLoader(url, null as any, null as any, 1) as any;
  return <primitive object={spriteObj ?? new THREE.Object3D()} position={[3,0,2]} />;
}

function CursorDemo({ hovered }: { hovered: boolean }) { useCursor(hovered); return null; }
function IntersectDemo() {
  const ref = useRef<THREE.Mesh>(null!);
  useIntersect((v) => { if (ref.current) ref.current.visible = v; });
  return <mesh ref={ref} position={[4,1,0]}><sphereGeometry args={[0.3]} /><meshStandardMaterial color="#66ddaa" /></mesh>;
}
function DepthBufferDemo() { useDepthBuffer({ size: 256 }); return <mesh position={[4,2,0]}><boxGeometry args={[0.4,0.4,0.4]} /><meshStandardMaterial color="#8899ff" /></mesh>; }
function AspectDemo({ width, height }: { width: number; height: number }) { const scale = useAspect(width, height, 0.2); return <mesh scale={scale as any} position={[-4,2,0]}><planeGeometry /><meshBasicMaterial color="#ffaa88" wireframe /></mesh>; }
function TrailDemo({ width, length, color }: { width: number; length: number; color: string }) {
  const ref = useRef<THREE.Mesh>(null!);
  useFrame(({ clock }) => { if (ref.current) { ref.current.position.x = Math.sin(clock.elapsedTime) * 2; ref.current.position.y = 1.5 + Math.cos(clock.elapsedTime) * 0.5; } });
  return <Trail width={width} length={length} color={new THREE.Color(color)} attenuation={(t:number)=>t*t}><mesh ref={ref}><sphereGeometry args={[0.1]} /><meshBasicMaterial color={color} /></mesh></Trail>;
}
function MatcapDemo({ id }: { id: string }) {
  const [matcap] = useMatcapTexture(id as any);
  return <mesh position={[5,2,0]}><torusKnotGeometry args={[0.4,0.15,128,32]} /><meshMatcapMaterial matcap={matcap as any} /></mesh>;
}
function NormalDemo() {
  const [normal] = useNormalTexture(0 as any);
  return <mesh position={[5,2,2]}><sphereGeometry args={[0.5,64,64]} /><meshStandardMaterial normalMap={normal as any} color="#cccccc" /></mesh>;
}function CurveModifierDemo() {
  const curve = useMemo(() => new THREE.CatmullRomCurve3([
    new THREE.Vector3(-2, 1, 0), new THREE.Vector3(-1, 2, -1), new THREE.Vector3(1, 1.5, 1), new THREE.Vector3(2, 1, 0)
  ]), []);
  const geom = useMemo(() => new THREE.BoxGeometry(0.4, 0.4, 0.4), []);
  return <CurveModifier curve={curve}><mesh geometry={geom}><meshStandardMaterial color="#ff9966" /></mesh></CurveModifier>;
}
function FboDemo() {
  const fbo = useFBO(256, 256);
  return <Html position={[4, 3, 0]}><div style={{ color: '#ddd', fontSize: 12, background: '#0008', padding: 6 }}>useFBO ready ({fbo.width}x{fbo.height})</div></Html>;
}
function CubeCameraDemo() {
  const tex = useCubeCamera({ resolution: 256 }) as any;
  return <mesh position={[0, 1, 6]}><sphereGeometry args={[0.5, 32, 32]} /><meshStandardMaterial envMap={tex?.fbo?.texture ?? tex?.texture} metalness={1} roughness={0} /></mesh>;
}
function UseCameraDemo() { return <Html position={[4, 4, 0]}><div style={{ color: '#ddd', fontSize: 12, background: '#0008', padding: 6 }}>useCamera hook available</div></Html>; }
function SurfaceSamplerDemo() { return <Html position={[0, 5, 0]}><div style={{ color: '#ddd', fontSize: 12, background: '#0008', padding: 6 }}>useSurfaceSampler hook available</div></Html>; }
const MyColorShiftMaterial = shaderMaterial({ time: 0, color: new THREE.Color('#ff88cc') }, 'varying vec2 vUv; void main(){ vUv=uv; gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.0);} ', 'uniform float time; uniform vec3 color; varying vec2 vUv; void main(){ gl_FragColor=vec4(color + 0.3*sin(vUv.yx*10.0+time),1.0);}');
function ShaderMaterialDemo() {
  const mat = useMemo(() => new (MyColorShiftMaterial as any)(), []);
  useFrame((_, d) => { if (mat) (mat as any).time += d; });
  return <mesh position={[6,1,-4]} material={mat}><planeGeometry args={[1,1]} /></mesh>;
}
function ReflectorDemo({ roughness, mirror, color }: { roughness: number; mirror: number; color: string }) {
  const Mat: any = MeshReflectorMaterial;
  return <mesh rotation={[-Math.PI/2,0,0]} position={[0,0.01,-8]}><planeGeometry args={[6,6]} /><Mat blur={[300,100]} resolution={512} mixBlur={1} mixStrength={40} roughness={roughness} mirror={mirror} color={color} /></mesh>;
}

export function DreiSceneExtras({ state }: { state: DreiExtraState }) {
  const boxRef = useRef<THREE.Mesh>(null!);
  const content = (
    <group>
      {(state.decal.enabled || state.edges.enabled || state.outlines.enabled || state.gradientTexture.enabled) && (
        <mesh ref={boxRef} position={[0, 1.2, 0]} castShadow receiveShadow>
          <boxGeometry args={[1, 1, 1]} />
          <meshStandardMaterial color="#8aa0b8">
            {state.gradientTexture.enabled && <GradientTexture stops={state.gradientTexture.stops} colors={state.gradientTexture.colors as any} size={state.gradientTexture.size} />}
          </meshStandardMaterial>
          {state.edges.enabled && <Edges threshold={state.edges.threshold} color={state.edges.color} lineWidth={state.edges.lineWidth} />}
          {state.outlines.enabled && <Outlines color={state.outlines.color} thickness={state.outlines.thickness} opacity={state.outlines.opacity} transparent={state.outlines.transparent} />}
          {state.decal.enabled && (
            <Decal position={state.decal.position} rotation={state.decal.rotation} scale={state.decal.scale} debug={state.decal.debug}>
              <meshBasicMaterial color="#ff5577" polygonOffset polygonOffsetFactor={-1} />
            </Decal>
          )}
        </mesh>
      )}

      {state.image.enabled && (
        <Suspense fallback={null}>
          <Image url={state.image.url} position={state.image.position} scale={state.image.scale as any} opacity={state.image.opacity} transparent={state.image.transparent} grayscale={state.image.grayscale} zoom={state.image.zoom} toneMapped={state.image.toneMapped} color={state.image.color} />
        </Suspense>
      )}

      {state.text.enabled && (
        <Text position={state.text.position} fontSize={state.text.fontSize} color={state.text.color} maxWidth={state.text.maxWidth} anchorX={state.text.anchorX} anchorY={state.text.anchorY} outlineWidth={state.text.outlineWidth} outlineColor={state.text.outlineColor}>
          {state.text.text}
        </Text>
      )}

      {state.text3d.enabled && (
        <Suspense fallback={null}>
          <group position={state.text3d.position}>
            <Text3D font={state.text3d.fontUrl} size={state.text3d.size} height={state.text3d.height} curveSegments={state.text3d.curveSegments} bevelEnabled={state.text3d.bevelEnabled} bevelThickness={state.text3d.bevelThickness} bevelSize={state.text3d.bevelSize}>
              {state.text3d.text}
              <meshStandardMaterial color={state.text3d.color} />
            </Text3D>
          </group>
        </Suspense>
      )}

      {state.positionalAudio.enabled && state.positionalAudio.url && (
        <Suspense fallback={null}>
          <group position={state.positionalAudio.position}>
            <mesh><sphereGeometry args={[0.2,16,16]} /><meshStandardMaterial color="#66cc88" /></mesh>
            <PositionalAudio url={state.positionalAudio.url} autoplay={state.positionalAudio.autoplay} loop={state.positionalAudio.loop} distance={state.positionalAudio.distance} />
          </group>
        </Suspense>
      )}

      {state.perspectiveCamera.enabled && <PerspectiveCamera makeDefault={state.perspectiveCamera.makeDefault} position={state.perspectiveCamera.position} fov={state.perspectiveCamera.fov} near={state.perspectiveCamera.near} far={state.perspectiveCamera.far} manual={state.perspectiveCamera.manual} />}
      {state.orthographicCamera.enabled && <OrthographicCamera makeDefault={state.orthographicCamera.makeDefault} position={state.orthographicCamera.position} zoom={state.orthographicCamera.zoom} near={state.orthographicCamera.near} far={state.orthographicCamera.far} />}

      {state.cubeCamera.enabled && (
        <CubeCamera position={state.cubeCamera.position} resolution={state.cubeCamera.resolution} frames={state.cubeCamera.frames as any} near={state.cubeCamera.near} far={state.cubeCamera.far}>
          {(texture) => (
            <mesh position={state.cubeCamera.position}>
              <sphereGeometry args={[0.6, 32, 32]} />
              <meshStandardMaterial envMap={texture as any} metalness={1} roughness={0.1} />
            </mesh>
          )}
        </CubeCamera>
      )}

      {state.cameraControls.enabled && <CameraControls minDistance={state.cameraControls.minDistance} maxDistance={state.cameraControls.maxDistance} dollySpeed={state.cameraControls.dollySpeed} truckSpeed={state.cameraControls.truckSpeed} smoothTime={state.cameraControls.smoothTime} />}

      {state.pivotControls.enabled && (
        <PivotControls scale={state.pivotControls.scale} lineWidth={state.pivotControls.lineWidth} depthTest={state.pivotControls.depthTest} anchor={state.pivotControls.anchor}>
          <mesh position={[-2, 1, 0]}>
            <boxGeometry args={[0.7,0.7,0.7]} />
            <meshStandardMaterial color="#ffaa55" />
          </mesh>
        </PivotControls>
      )}

      {state.transformControls.enabled && (
        <TransformControls mode={state.transformControls.mode} size={state.transformControls.size}>
          <mesh position={[0, 1, 2]}>
            <boxGeometry args={[0.7,0.7,0.7]} />
            <meshStandardMaterial color="#aaff88" />
          </mesh>
        </TransformControls>
      )}

      {state.marchingCubes.enabled && (
        <group position={[0,0,-2]} scale={2}>
          <MarchingCubes resolution={state.marchingCubes.resolution} maxPolyCount={state.marchingCubes.maxPolyCount} enableColors={state.marchingCubes.enableColors} enableUvs={state.marchingCubes.enableUvs}>
            <meshStandardMaterial vertexColors={state.marchingCubes.enableColors} color={state.marchingCubes.enableColors ? undefined : "#7cc"} />
            <MarchingCube strength={1} subtract={12} color={new THREE.Color("#ff7")} position={[0.5, 0.5, 0.5]} />
            <MarchingCube strength={0.5} subtract={12} color={new THREE.Color("#7ff")} position={[0.6, 0.6, 0.6]} />
            <MarchingPlane planeType="y" strength={0.5} subtract={12} />
          </MarchingCubes>
        </group>
      )}

      {state.splat.enabled && state.splat.src && (
        <Suspense fallback={null}>
          <Splat src={state.splat.src} position={state.splat.position} scale={state.splat.scale} />
        </Suspense>
      )}

      {state.faceControls.enabled && <Suspense fallback={null}><FaceControls debug={state.faceControls.debug} /></Suspense>}

      {state.dragControls.enabled && (
        <DragControls axisLock={state.dragControls.axisLock || undefined as any}>
          <mesh position={[2, 1, 0]}>
            <boxGeometry args={[0.6,0.6,0.6]} />
            <meshStandardMaterial color="#66aaff" />
          </mesh>
        </DragControls>
      )}

      {state.motionPathControls.enabled && (
        <MotionPathControls>
          <mesh>
            <boxGeometry args={[0.4,0.4,0.4]} />
            <meshStandardMaterial color="#ff9966" />
          </mesh>
        </MotionPathControls>
      )}

      {state.sampler.enabled && (
        <group position={[3.5, 1, 0]}>
          <mesh>
            <torusKnotGeometry args={[0.5, 0.18, 100, 16]} />
            <meshStandardMaterial color="#6688aa" />
          </mesh>
          <Sampler count={state.sampler.count} />
        </group>
      )}

      {state.helper.enabled && state.helper.type === "box" && <BoxHelperDemo />}
      {state.helper.enabled && state.helper.type === "directional" && <DirLightHelperDemo />}
      {state.helper.enabled && state.helper.type === "point" && <PointLightHelperDemo />}

      {state.gltf.enabled && state.gltf.src && <Suspense fallback={null}><group position={state.gltf.position} scale={state.gltf.scale}><Gltf src={state.gltf.src} /></group></Suspense>}
      {state.fbx.enabled && state.fbx.src && <Suspense fallback={null}><FbxModel src={state.fbx.src} position={state.fbx.position} scale={state.fbx.scale} /></Suspense>}
      {state.texture.enabled && <Suspense fallback={null}><TextureDemo url={state.texture.url} /></Suspense>}
      {state.cubeTexture.enabled && <Suspense fallback={null}><CubeTextureDemo path={state.cubeTexture.path} ext={state.cubeTexture.ext} /></Suspense>}
      {state.ktx2.enabled && state.ktx2.url && <Suspense fallback={null}><Ktx2Demo url={state.ktx2.url} /></Suspense>}
      {state.videoTexture.enabled && state.videoTexture.url && <Suspense fallback={null}><VideoTextureDemo url={state.videoTexture.url} /></Suspense>}
      {state.webcamVideoTexture.enabled && <Suspense fallback={null}><WebcamDemo /></Suspense>}
      {state.screenVideoTexture.enabled && <Suspense fallback={null}><ScreenVideoDemo /></Suspense>}
      {state.trailTexture.enabled && <TrailTextureDemo />}
      {state.useProgress.enabled && <ProgressDemo />}
      {state.useFont.enabled && <FontDemo font={state.useFont.font} />}
      {state.useSpriteLoader.enabled && state.useSpriteLoader.url && <Suspense fallback={null}><SpriteLoaderDemo url={state.useSpriteLoader.url} /></Suspense>}

      {state.wireframe.enabled && <mesh position={[4,1,2]}><icosahedronGeometry args={[0.7,1]} /><meshStandardMaterial color="#6699aa" /><Wireframe simplify stroke={state.wireframe.color} thickness={0.01} /></mesh>}
      {state.cycleRaycast.enabled && <CycleRaycast onChanged={() => null} />}
      {state.detectGpu.enabled && <Html position={[-4,3,0]}><div style={{color:"#ddd",fontSize:12,background:"#0008",padding:6}}>DetectGPU enabled (useDetectGPU hook available)</div></Html>}
      {state.faceLandmarker.enabled && <Suspense fallback={null}><FaceLandmarker><meshBasicMaterial color="#ffccaa" wireframe /></FaceLandmarker></Suspense>}
      {state.html.enabled && <Html position={[0,3.5,0]} center><div style={{background:"#111a",color:"#eee",padding:"6px 10px",borderRadius:6}}>{state.html.text}</div></Html>}
      {state.select.enabled && <Select><mesh position={[-4,1,0]}><boxGeometry args={[0.6,0.6,0.6]} /><meshStandardMaterial color="#88ccff" /></mesh></Select>}
      {state.spriteAnimator.enabled && <group position={[4,0.5,2]}><Html><div style={{color:"#ddd",fontSize:12}}>SpriteAnimator (needs sprite sheet)</div></Html></group>}
      {state.stats.enabled && <Stats showPanel={state.stats.showPanel} />}
      {state.statsGl.enabled && <StatsGl />}
      {state.trail.enabled && <TrailDemo width={state.trail.width} length={state.trail.length} color={state.trail.color} />}
      {state.useAspect.enabled && <AspectDemo width={state.useAspect.width} height={state.useAspect.height} />}
      {state.useBoxProjectedEnv.enabled && <mesh position={[0,1,-4]}><boxGeometry args={[1,1,1]} /><meshStandardMaterial color="#aaa" /></mesh>}
      {state.useCursor.enabled && <CursorDemo hovered={state.useCursor.hovered} />}
      {state.useDepthBuffer.enabled && <DepthBufferDemo />}
      {state.useIntersect.enabled && <IntersectDemo />}
      {state.curveModifier.enabled && <CurveModifierDemo />}
      {state.adaptiveDpr.enabled && <AdaptiveDpr pixelated={state.adaptiveDpr.pixelated} />}
      {state.adaptiveEvents.enabled && <AdaptiveEvents />}
      {state.bakeShadows.enabled && <BakeShadows />}
      {state.bvh.enabled && <Bvh firstHitOnly={state.bvh.firstHitOnly}><mesh position={[3,0.6,-3]}><torusKnotGeometry args={[0.4,0.12,96,16]} /><meshStandardMaterial color="#cc8866" /></mesh></Bvh>}
      {state.detailed.enabled && <Detailed distances={[0,10,20]} position={[-3,0.6,-3]}><mesh><icosahedronGeometry args={[0.5,3]} /><meshStandardMaterial color="#88aa66" /></mesh><mesh><icosahedronGeometry args={[0.5,1]} /><meshStandardMaterial color="#88aa66" /></mesh><mesh><icosahedronGeometry args={[0.5,0]} /><meshStandardMaterial color="#88aa66" /></mesh></Detailed>}
      {state.instances.enabled && <Instances limit={100} position={[0,0,3]}><boxGeometry args={[0.2,0.2,0.2]} /><meshStandardMaterial color="#77aaff" />{Array.from({length:20},(_,i)=><Instance key={i} position={[i*0.25,0.1,(i%5)*0.25]} />)}</Instances>}
      {state.merged.enabled && <Merged meshes={[new THREE.Mesh(new THREE.BoxGeometry(0.4,0.4,0.4)), new THREE.Mesh(new THREE.SphereGeometry(0.25))]}>{(Box:any,Sphere:any)=><><Box position={[1,0.5,3]} /><Sphere position={[1.8,0.5,3]} /></>}</Merged>}
      {state.meshBounds.enabled && <mesh position={[-1,0.5,3]} raycast={meshBounds}><boxGeometry args={[0.6,0.6,0.6]} /><meshStandardMaterial color="#ffcc66" /></mesh>}
      {state.performanceMonitor.enabled && <PerformanceMonitor onIncline={() => {}} onDecline={() => {}} />}
      {state.points.enabled && <Points limit={100} positions={new Float32Array([0,1,0, 0.5,1.2,0, -0.5,0.8,0, 0.2,1.5,0.2])}><pointsMaterial size={0.08} color="#66ffcc" /></Points>}
      {state.preload.enabled && <Preload all={state.preload.all} />}
      {state.segments.enabled && <Segments limit={10} lineWidth={2}><Segment start={[0,0,0] as any} end={[2,2,0] as any} color={"#ff5555" as any} /></Segments>}
      {state.fbo.enabled && <FboDemo />}
      {state.example.enabled && <Html position={[0,0.5,-5]}><div style={{color:"#ddd",fontSize:12,background:"#0008",padding:6}}>Drei Example</div></Html>}

      {state.float.enabled && <Float speed={state.float.speed} rotationIntensity={state.float.rotationIntensity} floatIntensity={state.float.floatIntensity}><mesh position={[0,2.5,2]}><icosahedronGeometry args={[0.4]} /><meshStandardMaterial color="#ff88aa" /></mesh></Float>}
      {state.stage.enabled && <Stage intensity={state.stage.intensity}><mesh position={[0,1,-6]}><boxGeometry /><meshStandardMaterial color="#aaa" /></mesh></Stage>}
      {state.center.enabled && <Center position={[0,1,-4]}><mesh><boxGeometry args={[1,0.5,0.5]} /><meshStandardMaterial color="#99aacc" /></mesh></Center>}
      {state.bounds.enabled && <Bounds fit={state.bounds.fit} clip={state.bounds.clip}><mesh position={[-5,1,-2]}><boxGeometry /><meshStandardMaterial color="#aacc99" /></mesh></Bounds>}
      {state.bbAnchor.enabled && <mesh position={[5,1,-2]}><boxGeometry /><meshStandardMaterial color="#ccaa99" /><BBAnchor anchor={[1,1,1]}><Html><div style={{color:'#fff',fontSize:10}}>BBAnchor</div></Html></BBAnchor></mesh>}
      {state.cameraShake.enabled && <CameraShake intensity={state.cameraShake.intensity} />}
      {state.caustics.enabled && <Caustics color="#88ccff" position={[0,0.01,0]} lightSource={[5,5,-5]} causticsOnly={false} backside={false} />}
      {state.contactShadows2.enabled && <ContactShadows position={[0,0,0]} opacity={0.5} scale={10} blur={1} far={2} />}
      {state.environment.enabled && <Environment preset={state.environment.preset as any} background={false} />}
      {state.lightformer.enabled && <group position={[0,4,0]}><Lightformer intensity={2} rotation-x={Math.PI/2} position={[0,5,-9]} scale={[10,10,1]} /></group>}
      {state.matcapTexture.enabled && <MatcapDemo id={state.matcapTexture.id} />}
      {state.normalTexture.enabled && <NormalDemo />}
      {state.shadow.enabled && <Shadow position={[0,0.01,4]} scale={2} opacity={0.5} />}
      {state.stars.enabled && <Stars radius={state.stars.radius} depth={state.stars.depth} count={state.stars.count} factor={state.stars.factor} fade={state.stars.fade} />}
      {state.sparkles.enabled && <Sparkles count={state.sparkles.count} scale={state.sparkles.scale} size={state.sparkles.size} speed={state.sparkles.speed} color={state.sparkles.color} position={[0,2,0]} />}
      {state.spotLight.enabled && <SpotLight position={[0,5,0]} angle={state.spotLight.angle} penumbra={state.spotLight.penumbra} intensity={state.spotLight.intensity} color={state.spotLight.color} />}
      {state.sky2.enabled && <Sky />}
      {state.cloud2.enabled && <Cloud position={[0,6,-10]} speed={0.2} opacity={0.5} />}
      {state.backdrop.enabled && <Backdrop floor={0.25} segments={20} position={[0,-0.7,-4]} scale={[20,5,4]} receiveShadow><meshStandardMaterial color="#353540" /></Backdrop>}
      {state.softShadows.enabled && <SoftShadows size={state.softShadows.size} samples={state.softShadows.samples} focus={state.softShadows.focus} />}
      {state.roundedBox.enabled && <RoundedBox args={[1,1,1]} radius={state.roundedBox.radius} smoothness={state.roundedBox.smoothness} position={[5,1,2]}><meshStandardMaterial color="#cc8855" /></RoundedBox>}
      {state.screenQuad.enabled && <ScreenQuad><meshBasicMaterial color="#222" transparent opacity={0.2} /></ScreenQuad>}
      {state.meshDistortMaterial.enabled && <mesh position={[-5,1,2]}><sphereGeometry args={[0.7,64,64]} /><MeshDistortMaterial color={state.meshDistortMaterial.color} distort={state.meshDistortMaterial.distort} speed={state.meshDistortMaterial.speed} /></mesh>}
      {state.meshWobbleMaterial.enabled && <mesh position={[-5,1,4]}><torusGeometry args={[0.5,0.2,32,64]} /><MeshWobbleMaterial color={state.meshWobbleMaterial.color} factor={state.meshWobbleMaterial.factor} speed={state.meshWobbleMaterial.speed} /></mesh>}
      {state.pointMaterial.enabled && <points position={[5,1,4]}><sphereGeometry args={[0.6,16,16]} /><PointMaterial transparent color={state.pointMaterial.color} size={state.pointMaterial.size} sizeAttenuation depthWrite={false} /></points>}
      {state.meshReflectorMaterial.enabled && <ReflectorDemo roughness={state.meshReflectorMaterial.roughness} mirror={state.meshReflectorMaterial.mirror} color={state.meshReflectorMaterial.color} />}
      {state.meshTransmissionMaterial.enabled && <mesh position={[5,2,-2]}><sphereGeometry args={[0.7,64,64]} /><MeshTransmissionMaterial transmission={state.meshTransmissionMaterial.transmission} thickness={state.meshTransmissionMaterial.thickness} roughness={state.meshTransmissionMaterial.roughness} /></mesh>}
      {state.fisheye.enabled && <Fisheye zoom={state.fisheye.zoom}>{null as any}</Fisheye>}
      {state.renderTexture.enabled && <mesh position={[0,2,-6]}><planeGeometry args={[2,2]} /><meshBasicMaterial><RenderTexture attach="map" anisotropy={16}><color attach="background" args={["#222"]} /><Text fontSize={0.5} color="white">RenderTexture</Text></RenderTexture></meshBasicMaterial></mesh>}
      {state.useEnvironment.enabled && <Html position={[0,4.5,0]}><div style={{color:'#ddd',fontSize:12,background:'#0008',padding:6}}>useEnvironment preset: {state.useEnvironment.preset}</div></Html>}

      {state.fbo.enabled && <CubeCameraDemo />}
      {state.useCamera.enabled && <UseCameraDemo />}
      {state.useContextBridge.enabled && <Html position={[4,4.5,0]}><div style={{color:'#ddd',fontSize:12,background:'#0008',padding:6}}>useContextBridge available (hook)</div></Html>}
      {state.useSurfaceSampler.enabled && <SurfaceSamplerDemo />}

      {state.meshDiscardMaterial.enabled && <mesh position={[6,1,0]}><boxGeometry /><meshStandardMaterial color="#aaa" /><MeshDiscardMaterial /></mesh>}
      {state.meshRefractionMaterial.enabled && <Html position={[6,2,0]}><div style={{color:'#ddd',fontSize:12,background:'#0008',padding:6}}>MeshRefractionMaterial (needs env/cube)</div></Html>}
      {state.mask.enabled && <Html position={[6,1,2]}><div style={{color:'#ddd',fontSize:12,background:'#0008',padding:6}}>Mask enabled</div></Html>}
      {state.meshPortalMaterial.enabled && <Html position={[6,1,4]}><div style={{color:'#ddd',fontSize:12,background:'#0008',padding:6}}>MeshPortalMaterial enabled</div></Html>}
      {state.renderCubeTexture.enabled && <mesh position={[6,2,2]}><sphereGeometry args={[0.5,32,32]} /><meshStandardMaterial metalness={1} roughness={0} /></mesh>}
      {state.view.enabled && <Html position={[6,3,0]}><div style={{color:'#ddd',fontSize:12,background:'#0008',padding:6}}>View (needs DOM track ref)</div></Html>}
      {state.hud.enabled && <Hud><PerspectiveCamera makeDefault position={[0,0,5]} /><mesh><boxGeometry args={[0.3,0.3,0.3]} /><meshStandardMaterial color="hotpink" /></mesh></Hud>}

      {state.line.enabled && <Line points={[[ -2,0,4],[ -1,1,4],[0,0.5,4],[1,1.5,4]]} color="cyan" lineWidth={2} />}
      {state.quadraticBezierLine.enabled && <QuadraticBezierLine start={[-2,0,5]} end={[2,0,5]} mid={[0,2,5]} color="orange" lineWidth={2} />}
      {state.cubicBezierLine.enabled && <CubicBezierLine start={[-2,0,6]} end={[2,0,6]} midA={[-1,2,6]} midB={[1,-1,6]} color="lime" lineWidth={2} />}
      {state.catmullRomLine.enabled && <CatmullRomLine points={[[-2,0,7],[-1,1,7],[0,0.2,7],[1,1.2,7],[2,0,7]]} color="magenta" lineWidth={2} />}
      {state.facemesh.enabled && <Suspense fallback={null}><Facemesh><meshStandardMaterial color="#f2c6a0" /></Facemesh></Suspense>}
      {state.shaderMaterial.enabled && <ShaderMaterialDemo />}
    </group>
  );

  let wrapped: React.ReactNode = content;
  if (state.presentationControls.enabled) {
    wrapped = (
      <PresentationControls global={state.presentationControls.global} snap={state.presentationControls.snap} speed={state.presentationControls.speed} zoom={state.presentationControls.zoom}
        azimuth={[state.presentationControls.azimuthMin, state.presentationControls.azimuthMax]} polar={[state.presentationControls.polarMin, state.presentationControls.polarMax]}>
        {wrapped}
      </PresentationControls>
    );
  }
  if (state.scrollControls.enabled) {
    wrapped = (
      <ScrollControls pages={state.scrollControls.pages} damping={state.scrollControls.damping} horizontal={state.scrollControls.horizontal}>
        <Scroll>{wrapped}</Scroll>
      </ScrollControls>
    );
  }
  if (state.keyboardControls.enabled) {
    wrapped = (
      <KeyboardControls map={[{ name: "forward", keys: ["ArrowUp","w","W"] }, { name: "backward", keys: ["ArrowDown","s","S"] }, { name: "left", keys: ["ArrowLeft","a","A"] }, { name: "right", keys: ["ArrowRight","d","D"] }]}>
        {wrapped}
      </KeyboardControls>
    );
  }
  return <>{wrapped}</>;
}