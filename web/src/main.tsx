import { lazy, Suspense, useEffect, useMemo, useRef, useState, type RefObject } from "react";
import { createRoot } from "react-dom/client";
import { Canvas, useThree } from "@react-three/fiber";
import { BakeShadows } from "@react-three/drei";
import { Physics, RigidBody, BallCollider, CuboidCollider, ConvexHullCollider } from "@react-three/rapier";
import { BufferGeometry, Float32BufferAttribute, Color, MathUtils, Vector3, SRGBColorSpace, TextureLoader, type Texture, type Mesh, type HemisphereLight, type DirectionalLight, type AnimationClip } from "three";
import { OutdoorSky, StudioShadows, GroundContactShadows, previewSun } from "./DreiEnvironment";
import { AnimatedModel, ModelBoundary, type PreviewRigActions } from "./LocalGlbModel";
import { AnimationPanel, type AnimationSnapshot } from "./AnimationPanel";
import type { PreviewAsset } from "./AnimationAsset";
import { vrmSpecLabel } from "./VrmAvatar";
import { DreiViewport, defaultViewportOptions, type ViewportOptions } from "./DreiViewport";

import { defaultEnvironmentOptions, type EnvironmentOptions } from "./DreiEnvironment";
import { DreiSceneExtras, defaultDreiExtras, type DreiExtraState } from "./drei-editor/DreiSceneExtras";
import { DreiScenePanel, SceneImportObject, type SceneImport, type SceneTool } from "./drei-editor/SceneImports";
import { fractureGeometry } from "./FractureMesh";
import { DirectSceneRender, ScenePostEffects, defaultBrowserEffects, type BrowserEffects } from "./PostEffects";
import { Select, Selection } from "@react-three/postprocessing";
import { parsePreviewLut, type PreviewLut } from "./PreviewLut";
import { PostPanel, type DisplayOverrides, type PostOverrides } from "./PostPanel";
import { Icon } from "./ui/Icons";
import { MenuBar, type MenuItem } from "./ui/Modal";
import { OpenFileModal, SettingsModal, ShortcutsModal } from "./ui/Dialogs";
import { ToastStack, useToasts } from "./ui/Toasts";
import { DreiLab } from "./drei-lab/DreiLab";
import { EngineInspector } from "./ui/EngineInspector";
import { DreiExtrasInspector } from "./ui/DreiExtrasInspector";
import { PostFxLab } from "./postfx-lab/PostFxLab";
import { ShaderLab } from "./shader-lab/ShaderLab";
import { ThreeLab } from "./three-lab/ThreeLab";
import { FiberLab } from "./fiber-lab/FiberLab";
import { RapierLab } from "./rapier-lab/RapierLab";
import { VrmLab } from "./vrm-lab/VrmLab";
import ComposerSuiteLab from "./composer-suite-lab/ComposerSuiteLab";
import { Lab_leva } from "./labs/leva/Lab";
import { Lab_zustand } from "./labs/zustand/Lab";
import { Lab_maath } from "./labs/maath/Lab";
import { Lab_use_gesture } from "./labs/use-gesture/Lab";
import { Lab_miniplex } from "./labs/miniplex/Lab";
import { Lab_jotai } from "./labs/jotai/Lab";
import { Lab_valtio } from "./labs/valtio/Lab";
import { Lab_spring_three } from "./labs/spring-three/Lab";
import { Lab_framer_motion } from "./labs/framer-motion/Lab";
import { Lab_gltfjsx } from "./labs/gltfjsx/Lab";
import { Lab_csg } from "./labs/csg/Lab";
import { Lab_xr } from "./labs/xr/Lab";
import { Lab_a11y } from "./labs/a11y/Lab";
import { Lab_gpu_pathtracer } from "./labs/gpu-pathtracer/Lab";
import { Lab_test_renderer } from "./labs/test-renderer/Lab";
import example from "../../scenes/drop-yard.json";
import { materialSurface, schema, type SceneObject, type Scene } from "./scene";
import "./style.css";

const ComposerVfxLab = lazy(() => import("./ComposerVfxLab"));

function StageLight({ settings, skyActive, hemi, beam, rays, setSun }: {
  settings: Scene["lighting"]; skyActive: boolean; hemi: RefObject<HemisphereLight | null>;
  beam: RefObject<DirectionalLight | null>; rays: boolean; setSun: (sun:Mesh|null)=>void;
}) {
  const { gl } = useThree();
  const brightness = settings?.sky_brightness ?? 1;
  const ev = settings?.exposure_ev ?? 0;
  const sun = previewSun(settings).multiplyScalar(16);
  // Match the native Y-up sun direction; the browser's material/sky model remains independent.
  const background = new Color("#576f86").multiplyScalar(brightness);
  useEffect(() => { gl.toneMappingExposure = 2 ** ev; }, [gl, ev]);
  return <>
    <color attach="background" args={[background]} />
    <fog attach="fog" args={[background, skyActive ? 55 : 23, skyActive ? 145 : 65]} />
    <hemisphereLight ref={hemi} args={["#e0eeff", "#787680", 1.75 * brightness]} />
    <directionalLight ref={beam}
      position={sun} intensity={sun.y > 0 ? 2.45 : 0} color="#fff3dd" castShadow={sun.y > 0}
      shadow-mapSize={[2048, 2048]} shadow-bias={-0.0002} shadow-normalBias={0.015}
      shadow-camera-left={-12} shadow-camera-right={12}
      shadow-camera-top={12} shadow-camera-bottom={-12}
    />
    {rays && sun.y > 0 && <mesh ref={setSun} position={sun.clone().multiplyScalar(3.75)}>
      <sphereGeometry args={[0.85, 24, 16]} />
      <meshBasicMaterial color="#fff1bc" toneMapped={false} depthWrite={false} transparent fog={false} />
    </mesh>}
  </>;
}

// Mirrors native mesh_ops::sphere_octant_mesh: authored center-of-mass pivot,
// radial outer normals, and three flat quarter-disc caps.
function octantMesh(size: SceneObject["size"], sign: number) {
  const n = 16;
  const positions: number[] = [];
  const normals: number[] = [];
  const ring = (i: number, j: number) => {
    const a = i * Math.PI / (2 * n);
    const b = j * Math.PI / (2 * n);
    return new Vector3(j === n ? 0 : Math.sin(a) * Math.cos(b), i === n ? 0 : Math.cos(a),
      Math.sin(a) * Math.sin(b));
  };
  const scale = new Vector3(sign * size[0], size[1], size[2]);
  const normalScale = new Vector3(sign / size[0], 1 / size[1], 1 / size[2]);
  const emit = (a: Vector3, b: Vector3, c: Vector3, hard?: Vector3) => {
    const points = [a, b, c];
    const p = points.map(v => v.clone().multiplyScalar(0.5).addScalar(-0.1875).multiply(scale));
    const normalsHere = points.map(v => (hard ?? v).clone().multiply(normalScale).normalize());
    const cross = p[1].clone().sub(p[0]).cross(p[2].clone().sub(p[0]));
    if (cross.lengthSq() === 0) return;
    const order = cross.dot(normalsHere[0]) < 0 ? [0, 2, 1] : [0, 1, 2];
    for (const i of order) {
      positions.push(...p[i].toArray());
      normals.push(...normalsHere[i].toArray());
    }
  };
  const origin = new Vector3();
  const negX = new Vector3(-1, 0, 0), negY = new Vector3(0, -1, 0), negZ = new Vector3(0, 0, -1);
  for (let i = 0; i < n; i++) {
    for (let j = 0; j < n; j++) {
      const a = ring(i,j), b = ring(i+1,j), c = ring(i+1,j+1), d = ring(i,j+1);
      emit(a,b,c);
      emit(a,c,d);
    }
    emit(origin, ring(i,n), ring(i+1,n), negX);
    emit(origin, ring(n,i), ring(n,i+1), negY);
    emit(origin, ring(i,0), ring(i+1,0), negZ);
  }
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(positions, 3));
  geometry.setAttribute("normal", new Float32BufferAttribute(normals, 3));
  return { geometry, hull: new Float32Array(positions) };
}

function useBodyVisual(object: SceneObject) {
  const [x, y, z] = object.size;
  const [rx, ry, rz] = object.rotation.map(MathUtils.degToRad);
  const [r, g, b] = object.color;
  const mat = object.material && materialSurface(object.material, object.color);
  const color = mat ? new Color().setRGB(...mat.color) : new Color((r << 16) | (g << 8) | b);
  const sphere = object.shape === "sphere";
  const sign = object.shape === "sphere_octant" ? 1 : object.shape === "sphere_octant_mirrored" ? -1 : 0;
  const fracture = object.fracture_mesh;
  const cutColor = fracture ? new Color((Math.round(r*.74)<<16) | (Math.round(g*.58)<<8) | Math.round(b*.40)) : null;
  const shard = useMemo(() => fracture ? fractureGeometry(fracture,[x,y,z])
    : sign ? octantMesh([x, y, z], sign) : null, [fracture, sign, x, y, z]);
  useEffect(() => () => { shard?.geometry.dispose(); }, [shard]);
  return { x,y,z, rx,ry,rz, color, mat, sphere, sign, fracture, cutColor, shard };
}

function BodyMesh({ object }: { object: SceneObject }) {
  const v = useBodyVisual(object);
  if (object.volume?.kind === "blocking") return null;
  return (
    <mesh castShadow receiveShadow name={object.name} position={object.position} rotation={[v.rx, v.ry, v.rz]}>
      {v.shard
        ? <primitive object={v.shard.geometry} attach="geometry" />
        : v.sphere ? <sphereGeometry args={[v.x / 2, 48, 32]} />
        : <boxGeometry args={object.size} />}
      <meshStandardMaterial attach={v.fracture ? "material-0" : "material"} color={v.color} roughness={v.mat?.roughness ?? 0.46}
        metalness={v.mat?.metallic ?? 0} emissive={v.mat ? new Color().setRGB(...v.mat.emission) : undefined} />
      {v.cutColor && <meshStandardMaterial attach="material-1" color={v.cutColor} roughness={.85} />}
    </mesh>
  );
}

function PlainScene({ scene, outlined: _outlined }: { scene: Scene; outlined: number }) {
  return <>{scene.objects.map((o, index) => <BodyMesh key={index} object={o} />)}</>;
}

function Body({ object }: { object: SceneObject }) {
  const v = useBodyVisual(object);
  const contact = { friction: object.friction, restitution: object.restitution };
  if (object.volume) {
    if (object.volume.kind !== "blocking") return null;
    return <RigidBody type="fixed" position={object.position} rotation={[v.rx,v.ry,v.rz]} colliders={false}>
      <CuboidCollider args={[v.x / 2, v.y / 2, v.z / 2]} {...contact} />
    </RigidBody>;
  }
  return (
    <RigidBody
      type={object.dynamic ? "dynamic" : "fixed"}
      position={object.position}
      rotation={[v.rx, v.ry, v.rz]}
      ccd={object.dynamic}
      colliders={false}
    >
      {object.collision_shape === "box_bounds" && v.sign
        ? <CuboidCollider args={[v.x / 4, v.y / 4, v.z / 4]} position={[v.sign * v.x / 16, v.y / 16, v.z / 16]} {...contact} />
        : object.collision_shape === "box_bounds"
        ? <CuboidCollider args={[v.x / 2, v.y / 2, v.z / 2]} {...contact} />
        : v.shard
        ? <ConvexHullCollider args={[v.shard.hull]} {...contact} />
        : v.sphere ? <BallCollider args={[v.x / 2]} {...contact} />
        : <CuboidCollider args={[v.x / 2, v.y / 2, v.z / 2]} {...contact} />}
      <mesh castShadow receiveShadow name={object.name}>
        {v.shard
          ? <primitive object={v.shard.geometry} attach="geometry" />
          : v.sphere ? <sphereGeometry args={[v.x / 2, 48, 32]} />
          : <boxGeometry args={object.size} />}
        <meshStandardMaterial attach={v.fracture ? "material-0" : "material"} color={v.color} roughness={v.mat?.roughness ?? 0.46}
          metalness={v.mat?.metallic ?? 0} emissive={v.mat ? new Color().setRGB(...v.mat.emission) : undefined} />
        {v.cutColor && <meshStandardMaterial attach="material-1" color={v.cutColor} roughness={.85} />}
      </mesh>
    </RigidBody>
  );
}

function Preview() {
  const [scene, setScene] = useState<Scene>(() => schema.parse(example));
  const [revision, reload] = useState(0);
  const [camera, home] = useState(0);
  const [playing, play] = useState(false);
  const [vfxLab, setVfxLab] = useState(false);
  const [environment, setEnvironment] = useState<"scene" | "off" | "sky" | "clouds" | "studio" | "contact">("scene");
  const outdoor = environment === "sky" || environment === "clouds"
    || (environment === "scene" && scene.lighting?.cloud_cover !== undefined);
  const clouds = environment !== "sky";
  const studio = environment === "studio" && !playing;
  const { toasts, push, dismiss } = useToasts();
  const showError = (text: string) => { if (text) push("error", text); };
  const [theme, setTheme] = useState<"blender" | "light">(() =>
    localStorage.getItem("r3f-studio-theme") === "light" ? "light" : "blender");
  const [dialog, setDialog] = useState<"open" | "shortcuts" | "settings" | "drei-lab" | "postfx-lab" | "shader-lab" | "three-lab" | "fiber-lab" | "rapier-lab" | "vrm-lab" | "composer-suite-lab" | "lab-leva" | "lab-zustand" | "lab-maath" | "lab-use-gesture" | "lab-miniplex" | "lab-jotai" | "lab-valtio" | "lab-spring-three" | "lab-framer-motion" | "lab-gltfjsx" | "lab-csg" | "lab-xr" | "lab-a11y" | "lab-gpu-pathtracer" | "lab-test-renderer" | null>(null);
  const [dragActive, setDragActive] = useState(false);
  const dragDepth = useRef(0);
  const input = useRef<HTMLInputElement>(null);
  const modelInput = useRef<HTMLInputElement>(null);
  const vrmInput = useRef<HTMLInputElement>(null);
  const motionInput = useRef<HTMLInputElement>(null);
  const sceneImportInput = useRef<HTMLInputElement>(null);
  const [dreiItems, setDreiItems] = useState<SceneImport[]>([]);
  const [dreiSelected, setDreiSelected] = useState<number | null>(null);
  const [dreiMode, setDreiMode] = useState<SceneTool>("translate");
  const nextSceneItem = useRef(0);
  const sceneImportSession = useRef(0);
  const sceneItemAssets = useRef(new Map<number, PreviewAsset>());
  useEffect(() => () => {
    sceneImportSession.current++;
    const assets = [...sceneItemAssets.current.values()];
    sceneItemAssets.current.clear();
    if (assets.length) void import("./AnimationAsset").then(({ releaseAsset }) => {
      for (const asset of assets) releaseAsset(asset.scene);
    });
  }, []);
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem("r3f-studio-theme", theme);
  }, [theme]);
  const [model, setModel] = useState<PreviewAsset | null>(null);
  const [shadowMode, setShadowMode] = useState<"live" | "cached" | "off">("cached");
  const [snapshot, setSnapshot] = useState<AnimationSnapshot>({clips:[],bones:[],ik:[],face:[],time:0});
  const [extraClips, setExtraClips] = useState<AnimationClip[]>([]);
  const [clip, setClip] = useState(0);
  const [speed, setSpeed] = useState(1);
  const [loop, setLoop] = useState(true);
  const [showRig, setShowRig] = useState(false);
  const [animationOpen, setAnimationOpen] = useState(false);
  const controlsRef = useRef<PreviewRigActions>(null);
  const modelGeneration = useRef(0);
  const motionGeneration = useRef(0);
  useEffect(() => () => {
    if (model) void import("./AnimationAsset").then(s => s.releaseAsset(model.scene));
  }, [model]);
  const [openPost, setOpenPost] = useState(false);
  const [display, setDisplay] = useState<DisplayOverrides>({});
  const [renderScale, setRenderScale] = useState(0);
  const [engineRenderer, setEngineRenderer] = useState({ dpr: 1.5, shadows: true });
  const [enginePhysics, setEnginePhysics] = useState({ gravityY: scene.gravity_y ?? -9.81, debug: false, paused: false, wireframe: false, shadows: true });
  const [viewportOpts, setViewportOpts] = useState<ViewportOptions>(defaultViewportOptions);
  const [envOpts, setEnvOpts] = useState<EnvironmentOptions>(defaultEnvironmentOptions);
  const [dreiExtras, setDreiExtras] = useState<DreiExtraState>(defaultDreiExtras);
  const anyDreiExtra = useMemo(() => Object.values(dreiExtras).some((v: any) => v && typeof v === "object" && "enabled" in v && v.enabled), [dreiExtras]);
  const [inspectorOpen, setInspectorOpen] = useState(true);
  const contactShadows = environment === "contact" && !model && !playing && !vfxLab;
  const [overrides, setOverrides] = useState<PostOverrides>({});
  const [browser, setBrowser] = useState<BrowserEffects>(defaultBrowserEffects);
  const [outlined, setOutlined] = useState(-1);
  const [pulse, setPulse] = useState(0);
  const [lut, setLut] = useState<PreviewLut | null>(null);
  const [lutName, setLutName] = useState("");
  const lutRequest = useRef(0);
  const [overlay, setOverlay] = useState<Texture | null>(null);
  const [overlayName, setOverlayName] = useState("");
  const overlayRequest = useRef(0);
  const [sun, setSun] = useState<Mesh | null>(null);
  const hemi = useRef<HemisphereLight>(null);
  const beam = useRef<DirectionalLight>(null);
  const lights = useMemo(() => [hemi, beam], []);
  useEffect(() => () => { overlay?.dispose(); }, [overlay]);
  useEffect(() => () => { lut?.texture.dispose(); }, [lut]);
  useEffect(() => {
    function onKey(e: KeyboardEvent) {
      if (dialog) {
        if (e.key === "Escape" && (dialog === "drei-lab" || dialog === "postfx-lab" || dialog === "shader-lab" || dialog === "three-lab" || dialog === "fiber-lab" || dialog === "rapier-lab" || dialog === "vrm-lab" || dialog === "composer-suite-lab" || dialog === "lab-leva" || dialog === "lab-zustand" || dialog === "lab-maath" || dialog === "lab-use-gesture" || dialog === "lab-miniplex" || dialog === "lab-jotai" || dialog === "lab-valtio" || dialog === "lab-spring-three" || dialog === "lab-framer-motion" || dialog === "lab-gltfjsx" || dialog === "lab-csg" || dialog === "lab-xr" || dialog === "lab-a11y" || dialog === "lab-gpu-pathtracer" || dialog === "lab-test-renderer")) setDialog(null);
        return;
      }
      const target = e.target as HTMLElement | null;
      const tag = target?.tagName;
      if (tag === "INPUT" || tag === "SELECT" || tag === "TEXTAREA") return;
      const mod = e.ctrlKey || e.metaKey;
      if (mod && e.key.toLowerCase() === "o") { e.preventDefault(); setDialog("open"); return; }
      if (mod && e.key === ",") { e.preventDefault(); setDialog("settings"); return; }
      if (mod) return;
      if (e.key === "Escape") {
        if (animationOpen) setAnimationOpen(false);
        else if (openPost) setOpenPost(false);
        return;
      }
      if (e.code === "Space" && tag !== "BUTTON") { e.preventDefault(); play(v => !v); return; }
      if (e.key === "Home") { e.preventDefault(); controlsRef.current?.seek(0); return; }
      if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
        const duration = snapshot.clips[clip]?.duration ?? 0;
        if (!duration) return;
        const step = (e.shiftKey ? 10 : 1) / 24;
        const time = snapshot.time + (e.key === "ArrowRight" ? step : -step);
        e.preventDefault();
        controlsRef.current?.seek(Math.max(0, Math.min(duration, time)));
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [dialog, animationOpen, openPost, clip, snapshot.clips, snapshot.time]);
  const post = Object.keys(overrides).length ? { ...scene.lighting?.post, ...overrides } : scene.lighting?.post;
  const previewLighting = useMemo(() => ({
    ...scene.lighting, ...display, post,
    tone_mapping: display.tone_mapping ?? scene.lighting?.tone_mapping ?? "aces",
  } as const), [display, post, scene.lighting]);

  function resetPost() {
    setOverrides({}); setDisplay({}); setBrowser(defaultBrowserEffects); setOutlined(-1); setPulse(0);
    lutRequest.current++; setLut(null); setLutName("");
    clearOverlay();
  }

  async function openLut(file: File) {
    const request = ++lutRequest.current;
    try {
      if (file.size > 10 * 1024 * 1024) throw Error("Choose a LUT file no larger than 10 MiB.");
      const lookup = parsePreviewLut(await file.text());
      if (request !== lutRequest.current) { lookup.texture.dispose(); return; }
      setLut(lookup); setLutName(file.name); showError("");
    } catch (e) {
      if (request === lutRequest.current) showError(e instanceof Error ? e.message : "Invalid CUBE LUT.");
    }
  }

  function clearOverlay() {
    overlayRequest.current++; setOverlay(null); setOverlayName("");
  }

  async function openOverlay(file: File) {
    if (!["image/png", "image/jpeg", "image/webp"].includes(file.type) || file.size > 10 * 1024 * 1024) {
      showError("Choose a PNG, JPEG or WebP image no larger than 10 MiB.");
      return;
    }
    const request = ++overlayRequest.current;
    const url = URL.createObjectURL(file);
    try {
      const image = await new TextureLoader().loadAsync(url);
      if (request !== overlayRequest.current) { image.dispose(); return; }
      if (Math.max(image.image.width, image.image.height) > 4096) {
        image.dispose();
        throw Error("Choose an overlay no larger than 4096 pixels per side.");
      }
      image.colorSpace = SRGBColorSpace;
      setOverlay(image); setOverlayName(file.name); showError("");
    } catch (e) {
      if (request === overlayRequest.current) showError(e instanceof Error ? e.message : "Could not load the overlay image.");
    } finally {
      URL.revokeObjectURL(url);
    }
  }

  function stop() {
    play(false);
    reload((n) => n + 1);
  }

  function closeModel() {
    modelGeneration.current++;
    motionGeneration.current++;
    setModel(null);
    setSnapshot({clips:[],bones:[],ik:[],face:[],time:0});
    setExtraClips([]);
    setAnimationOpen(false);
    setShowRig(false);
    setClip(0);
    stop();
    home(n => n + 1);
  }

  async function openMotion(file: File) {
    const request = ++motionGeneration.current;
    const current = modelGeneration.current;
    if (!model?.vrm) {showError("Open a VRM avatar before importing a VRMA motion.");return;}
    try {
      const {loadVrmMotion} = await import("./AnimationAsset");
      const clips = await loadVrmMotion(file,model.vrm);
      if (current !== modelGeneration.current || request !== motionGeneration.current) return;
      setExtraClips(clips);
      setClip(model.clips.length);
      setAnimationOpen(true);
      stop();
      showError("");
    } catch(e) {
      if(current===modelGeneration.current&&request===motionGeneration.current)
        showError(e instanceof Error ? e.message : "Could not import the VRMA motion.");
    }
  }

  /** Select a VRM avatar from VRoid Studio or any other VRM 0.x / 1.0 exporter, then build its
   * face key channels and complete body rig (fingers, tails, furry ears and other extensions)
   * in the Animation & Rig panel. VRM 1.0 is the preferred spec; 0.x loads through the same
   * pipeline and is normalized on import. */
  async function selectVrmAvatar(file?: File | null) {
    if (!file) return;
    if (!/\.vrm$/i.test(file.name)) {
      showError("Choose a VRM avatar (.vrm) from VRoid Studio or another VRM 0.x / 1.0 exporter.");
      return;
    }
    await open([file]);
  }

  const [recording, setRecording] = useState(false);
  async function exportWebM() {
    const canvas = document.querySelector('canvas');
    if (!canvas) { showError('No canvas found to record.'); return; }
    if (recording) { stopExportWebM(); return; }
    const stream = (canvas as HTMLCanvasElement).captureStream(60);
    const mime = MediaRecorder.isTypeSupported('video/webm;codecs=vp9') ? 'video/webm;codecs=vp9'
      : MediaRecorder.isTypeSupported('video/webm;codecs=vp8') ? 'video/webm;codecs=vp8'
      : 'video/webm';
    const chunks: BlobPart[] = [];
    const rec = new MediaRecorder(stream, { mimeType: mime, videoBitsPerSecond: 8_000_000 });
    rec.ondataavailable = (e) => { if (e.data.size > 0) chunks.push(e.data); };
    rec.onstop = () => {
      const blob = new Blob(chunks, { type: mime });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url; a.download = `r3f-preview-${Date.now()}.webm`; a.click();
      URL.revokeObjectURL(url);
      setRecording(false);
      push('success', 'Video exported (WebM).');
    };
    rec.start(100);
    setRecording(true);
    push('info', 'Recording WebM... click again to stop (auto-stops in 10s).');
    window.setTimeout(() => { if (rec.state === 'recording') rec.stop(); }, 10000);
    (window as any).__r3fStopRecording = () => { if (rec.state === 'recording') rec.stop(); };
  }
  function stopExportWebM() { const fn = (window as any).__r3fStopRecording; if (fn) fn(); }

  function addDreiItem(id: number, name: string, asset?: PreviewAsset) {
    setDreiItems(items => [...items, {
      id, name, asset, visible: true,
      position: [items.length % 2 === 0 ? -3 : 3, 1 + Math.floor(items.length / 2) * 1.5, 4],
      rotation: [0, 0, 0], scale: [1, 1, 1],
    }]);
    setDreiSelected(id);
    setInspectorOpen(true);
  }

  function patchDreiItem(id: number, patch: Partial<SceneImport>) {
    setDreiItems(items => items.map(item => item.id === id ? { ...item, ...patch } : item));
  }

  function removeDreiItem(id: number) {
    setDreiItems(items => items.filter(item => item.id !== id));
    setDreiSelected(current => current === id ? null : current);
    const asset = sceneItemAssets.current.get(id);
    sceneItemAssets.current.delete(id);
    if (asset) void import("./AnimationAsset").then(({ releaseAsset }) => releaseAsset(asset.scene));
  }

  function clearDreiItems() {
    sceneImportSession.current++;
    const assets = [...sceneItemAssets.current.values()];
    sceneItemAssets.current.clear();
    setDreiItems([]);
    setDreiSelected(null);
    if (assets.length) void import("./AnimationAsset").then(({ releaseAsset }) => {
      for (const asset of assets) releaseAsset(asset.scene);
    });
  }

  async function importDreiAsset(files: File[]) {
    if (!files.length) return;
    const id = ++nextSceneItem.current;
    const session = sceneImportSession.current;
    try {
      const { loadPreviewAsset, previewModelFile, releaseAsset } = await import("./AnimationAsset");
      const models = files.filter(file => previewModelFile.test(file.name));
      if (models.length !== 1) throw Error("Select one GLB, glTF, FBX or VRM file and its matching local resources.");
      const asset = await loadPreviewAsset(models[0], files.filter(file => file !== models[0]), id);
      if (sceneImportSession.current !== session) { releaseAsset(asset.scene); return; }
      sceneItemAssets.current.set(id, asset);
      addDreiItem(id, asset.name, asset);
      push("success", "Imported into scene: " + asset.name);
    } catch (e) {
      if (sceneImportSession.current === session) showError(e instanceof Error ? e.message : "Could not import into this scene.");
    }
  }

  async function open(files: File[]) {
    const mainAsset = files.find(f=>/\.(glb|gltf|vrm|fbx)$/i.test(f.name));
    const file = mainAsset ?? files[0];
    if (!file) return;
    if (/\.vrma$/i.test(file.name)) {await openMotion(file);return;}
    const request = ++modelGeneration.current;
    try {
      if (mainAsset) {
        const {loadPreviewAsset,releaseAsset,previewModelFile} = await import("./AnimationAsset");
        if(files.filter(f=>previewModelFile.test(f.name)).length!==1)
          throw Error("Open one model at a time with its matching local textures or .bin file.");
        const asset = await loadPreviewAsset(file,files.filter(f=>f!==file),request);
        if (modelGeneration.current !== request) {releaseAsset(asset.scene);return;}
        motionGeneration.current++;
        setSnapshot({clips:[],bones:[],ik:[],face:[],time:0});setExtraClips([]);setClip(0);setVfxLab(false);
        setModel(asset);setAnimationOpen(!!asset.clips.length||!!asset.vrm);setShowRig(false);setSpeed(1);
        stop();home(n=>n+1);showError("");
        return;
      }
      if(files.length!==1 || !/\.json$/i.test(file.name)) throw Error("Choose a scene JSON, model, or VRMA motion.");
      if (file.size > 1024 * 1024) throw Error("Scene files must be 1 MiB or smaller.");
      const parsed = schema.safeParse(JSON.parse(await file.text()));
      if (!parsed.success) {
        const issue = parsed.error.issues[0];
        throw Error(issue.path.join(".") + " · " + issue.message);
      }
      if (modelGeneration.current !== request) return;
      clearDreiItems();
      closeModel();
      setScene(parsed.data);
      setVfxLab(false);
      setEnvironment("scene");
      resetPost();
      stop();
      home((n) => n + 1);
      showError("");
    } catch (e) {
      if (modelGeneration.current === request) showError(e instanceof Error ? e.message : "Could not open this file.");
    }
  }

  const fileMenu: MenuItem[] = [
    { kind: "item", label: "Open File…", icon: "folder", shortcut: "Ctrl O", onSelect: () => setDialog("open") },
    { kind: "separator" },
    { kind: "item", label: "Open Scene JSON", icon: "layers", onSelect: () => input.current?.click() },
    { kind: "item", label: "Open Model…", icon: "cube", onSelect: () => modelInput.current?.click() },
    { kind: "item", label: "Open VRM Avatar…", icon: "user", onSelect: () => vrmInput.current?.click() },
    { kind: "item", label: "Import VRMA Motion…", icon: "film", disabled: !model?.vrm, onSelect: () => motionInput.current?.click() },
    { kind: "separator" },
    { kind: "item", label: "Close Model", icon: "close", disabled: !model, onSelect: closeModel },
    { kind: "separator" },
    { kind: "item", label: recording ? "Stop WebM Recording" : "Export WebM (10s, no ffmpeg)", icon: "film", onSelect: () => { if (recording) stopExportWebM(); else void exportWebM(); } },
  ];
  const viewMenu: MenuItem[] = [
    { kind: "item", label: "Animation & Rig", icon: "sliders", disabled: !model, onSelect: () => setAnimationOpen(v => !v) },
    { kind: "item", label: "Post Effects", icon: "sparkles", onSelect: () => setOpenPost(v => !v) },
    { kind: "item", label: "Engine Inspector", icon: "sliders", onSelect: () => setInspectorOpen(v => !v) },
    { kind: "item", label: "VFX Lab", icon: "bolt", disabled: !!model, onSelect: () => setVfxLab(v => !v) },
    { kind: "separator" },
    { kind: "item", label: "PostFX Lab (100% exports)", icon: "sparkles", onSelect: () => setDialog("postfx-lab") },
    { kind: "item", label: "Shader Composer Lab (100% exports)", icon: "bolt", onSelect: () => setDialog("shader-lab") },
    { kind: "item", label: "Composer Suite Lab (100% exports)", icon: "bolt", onSelect: () => setDialog("composer-suite-lab") },
    { kind: "item", label: "Three.js Lab (100% exports)", icon: "grid", onSelect: () => setDialog("three-lab") },
    { kind: "item", label: "Fiber Lab (100% exports)", icon: "bolt", onSelect: () => setDialog("fiber-lab") },
    { kind: "item", label: "Rapier Lab (100% exports)", icon: "bolt", onSelect: () => setDialog("rapier-lab") },
    { kind: "item", label: "VRM Lab (100% exports)", icon: "user", onSelect: () => setDialog("vrm-lab") },
    { kind: "separator" },
    { kind: "item", label: "Leva (12)", icon: "grid", onSelect: () => setDialog("lab-leva") },
    { kind: "item", label: "Zustand (3)", icon: "grid", onSelect: () => setDialog("lab-zustand") },
    { kind: "item", label: "Maath (10)", icon: "grid", onSelect: () => setDialog("lab-maath") },
    { kind: "item", label: "@use-gesture/react (18)", icon: "grid", onSelect: () => setDialog("lab-use-gesture") },
    { kind: "item", label: "Miniplex (4)", icon: "grid", onSelect: () => setDialog("lab-miniplex") },
    { kind: "item", label: "Jotai (11)", icon: "grid", onSelect: () => setDialog("lab-jotai") },
    { kind: "item", label: "Valtio (9)", icon: "grid", onSelect: () => setDialog("lab-valtio") },
    { kind: "item", label: "@react-spring/three (33)", icon: "grid", onSelect: () => setDialog("lab-spring-three") },
    { kind: "item", label: "framer-motion (439)", icon: "grid", onSelect: () => setDialog("lab-framer-motion") },
    { kind: "item", label: "@react-three/gltfjsx (4)", icon: "grid", onSelect: () => setDialog("lab-gltfjsx") },
    { kind: "item", label: "@react-three/csg (8)", icon: "grid", onSelect: () => setDialog("lab-csg") },
    { kind: "item", label: "@react-three/xr (100)", icon: "grid", onSelect: () => setDialog("lab-xr") },
    { kind: "item", label: "@react-three/a11y (8)", icon: "grid", onSelect: () => setDialog("lab-a11y") },
    { kind: "item", label: "@react-three/gpu-pathtracer (10)", icon: "grid", onSelect: () => setDialog("lab-gpu-pathtracer") },
    { kind: "item", label: "@react-three/test-renderer (5)", icon: "grid", onSelect: () => setDialog("lab-test-renderer") },
    { kind: "separator" },
    { kind: "item", label: "Reset Camera", icon: "home", onSelect: () => home(n => n + 1) },
  ];
  const dreiMenu: MenuItem[] = [
    { kind: "item", label: "Import model into scene", icon: "upload", onSelect: () => sceneImportInput.current?.click() },
    { kind: "item", label: "Add rounded cube", icon: "cube", onSelect: () => addDreiItem(++nextSceneItem.current, "Rounded cube") },
    { kind: "item", label: "Scene controls", icon: "sliders", onSelect: () => setInspectorOpen(true) },
  ];
  const helpMenu: MenuItem[] = [
    { kind: "item", label: "Drei examples (reference)", icon: "grid", onSelect: () => setDialog("drei-lab") },
    { kind: "item", label: "Keyboard & Controls", icon: "keyboard", onSelect: () => setDialog("shortcuts") },
    { kind: "item", label: "Studio Settings", icon: "settings", shortcut: "Ctrl ,", onSelect: () => setDialog("settings") },
  ];

  return (
    <main
      onDragEnter={(event) => { event.preventDefault(); dragDepth.current++; setDragActive(true); }}
      onDragOver={(event) => event.preventDefault()}
      onDragLeave={(event) => { event.preventDefault(); dragDepth.current = Math.max(0, dragDepth.current - 1); if (!dragDepth.current) setDragActive(false); }}
      onDrop={(event) => {
        event.preventDefault();
        dragDepth.current = 0; setDragActive(false);
        void open(Array.from(event.dataTransfer.files));
      }}
    >
      {/* Hidden file inputs shared by the toolbar, menus and Open File dialog */}
      <input type="file" ref={input} hidden accept=".json" onChange={(event) => {
        const file = event.currentTarget.files?.[0];
        if (file) void open([file]);
        event.currentTarget.value = "";
      }} />
      <input type="file" ref={modelInput} aria-label="Local GLB file" hidden multiple
        accept=".glb,.gltf,.fbx,.vrm,.bin,.png,.jpg,.jpeg,.webp,.avif,.bmp,.tga"
        onChange={event => { void open(Array.from(event.currentTarget.files ?? [])); event.currentTarget.value = ""; }} />
      <input type="file" ref={sceneImportInput} aria-label="Import model into current scene" hidden multiple
        accept=".glb,.gltf,.fbx,.vrm,.bin,.png,.jpg,.jpeg,.webp,.avif,.bmp,.tga"
        onChange={event => { void importDreiAsset(Array.from(event.currentTarget.files ?? [])); event.currentTarget.value = ""; }} />
      <input type="file" ref={vrmInput} aria-label="VRM avatar file" hidden accept=".vrm"
        title="VRM 1.0 (preferred) or VRM 0.x"
        onChange={event => { const file = event.currentTarget.files?.[0]; event.currentTarget.value = ""; void selectVrmAvatar(file); }} />
      <input type="file" ref={motionInput} aria-label="VRMA motion file" hidden accept=".vrma"
        onChange={event => { const file = event.currentTarget.files?.[0]; event.currentTarget.value = ""; if (file) void openMotion(file); }} />

      <header>
        <div className="ui-appbar">
          <div className="ui-appbar__brand">
            <svg viewBox="0 0 28 30" width="18" height="19" aria-hidden="true">
              <path d="M14 1 27 8 14 15 1 8Z" fill="#56e0b9"/>
              <path d="M1 11 12.5 17V29L1 22.5Z" fill="#248f7d"/>
              <path d="M27 11 15.5 17V29L27 22.5Z" fill="#34c0a3"/>
            </svg>
            R3F <span>ENGINE</span>
          </div>
          <MenuBar menus={[{ label: "File", items: fileMenu }, { label: "View", items: viewMenu }, { label: "Drei", items: dreiMenu }, { label: "Help", items: helpMenu }]} />
          <div className="ui-appbar__doc"><b>{model?.name ?? scene.name}</b></div>
          <div className="ui-appbar__actions">
            <button className="icon-btn" aria-label="Toggle theme"
              title={`Switch to ${theme === "blender" ? "Studio Light" : "Blender Dark"} theme`}
              onClick={() => setTheme(t => t === "blender" ? "light" : "blender")}>
              <Icon name={theme === "blender" ? "sun" : "moon"} small />
            </button>
            <button className="icon-btn" aria-label="Keyboard shortcuts" title="Keyboard & controls"
              onClick={() => setDialog("shortcuts")}><Icon name="keyboard" small /></button>
            <button className="icon-btn" aria-label="Settings" title="Studio settings"
              onClick={() => setDialog("settings")}><Icon name="settings" small /></button>
          </div>
        </div>

        <nav className="ui-toolbar" aria-label="Studio toolbar">
          <div className="ui-tool-group">
            <button onClick={() => input.current?.click()} title="Open a saved scene JSON"><Icon name="layers" small />Open scene</button>
            <button onClick={() => modelInput.current?.click()} title="Open GLB, glTF, FBX or VRM with local resources"><Icon name="cube" small />Open Model</button>
            <button onClick={() => vrmInput.current?.click()}
              title="Open a VRM avatar from VRoid Studio or another VRM 0.x / 1.0 exporter"><Icon name="user" small />Open VRM</button>
          </div>
          <div className="ui-tool-group">
            {model && <select aria-label="Shadow maps" value={shadowMode}
              title="Cached maps reuse the last static shadow; animated playback switches back to live updates."
              onChange={e => setShadowMode(e.currentTarget.value as typeof shadowMode)}>
              <option value="cached">{playing && shadowMode === "cached" ? "Cached (live during playback)" : "Cached shadow maps"}</option>
              <option value="live">Live shadow maps</option>
              <option value="off">Shadows off</option>
            </select>}
            <select aria-label="Viewport environment" value={environment}
              title="Viewport environment. Studio shadows accumulate while paused."
              onChange={e => setEnvironment(e.currentTarget.value as typeof environment)}>
              <option value="scene">Scene environment</option>
              <option value="off">Plain background</option>
              <option value="sky">Drei Sky</option>
              <option value="clouds">Drei Sky + Clouds</option>
              <option value="studio" disabled={!!model}>Drei Studio Shadows</option>
              <option value="contact" disabled={!!model}>Drei Floor Contact Shadows</option>
            </select>
            <select aria-label="Render scale" title="Preview resolution multiplier" value={renderScale}
              onChange={e => setRenderScale(Number(e.currentTarget.value))}>
              <option value={0}>Auto Scale</option><option value={0.75}>75% Scale</option>
              <option value={1}>100% Scale</option><option value={1.5}>150% Scale</option>
            </select>
          </div>
          {model && <div className="ui-tool-group">
            <button className="ui-toggle" onClick={() => setAnimationOpen(!animationOpen)} aria-expanded={animationOpen}>
              <Icon name="sliders" small />Animation &amp; Rig
            </button>
          </div>}
          <div className="ui-tool-group">
            <button className="ui-toggle" onClick={() => setOpenPost(!openPost)} aria-expanded={openPost}>
              <Icon name="sparkles" small />Post Effects
            </button>
            {!model && <button aria-pressed={vfxLab} onClick={() => setVfxLab(on => !on)}
              title="Experimental Composer Suite GPU particles (preview only)"><Icon name="bolt" small />VFX Lab</button>}
          </div>
          <div className="ui-tool-group ui-tool-group--grow">
            <button className="primary" onClick={() => play(!playing)}>
              <Icon name={playing ? "pause" : "play"} small />{playing ? "Pause" : "Play"}
            </button>
            <button onClick={stop}><Icon name="stop" small />Stop</button>
            {model && <button className="danger" onClick={closeModel}><Icon name="close" small />Close Model</button>}
            <button onClick={() => home(n => n + 1)}><Icon name="home" small />Home</button>
          </div>
        </nav>
      </header>

      <div className={inspectorOpen ? "studio-workspace studio-workspace--inspector" : "studio-workspace"}>
      <section className="ui-viewport" aria-label="3D viewport">
        {model && animationOpen && <AnimationPanel snapshot={snapshot} clip={clip} playing={playing} speed={speed} loop={loop}
          showRig={showRig} setClip={setClip} setPlaying={play} setSpeed={setSpeed} setLoop={setLoop} setShowRig={setShowRig}
          seek={t=>controlsRef.current?.seek(t)} pose={(name,axis,degrees)=>controlsRef.current?.pose(name,axis,degrees)}
          resetPose={()=>controlsRef.current?.resetPose()} onMotion={model.vrm ? f=>void openMotion(f) : undefined}
          setIK={(name,enabled)=>controlsRef.current?.setIK(name,enabled)}
          moveIK={(name,axis,value)=>controlsRef.current?.moveIK(name,axis,value)}
          swivelIK={(name,degrees)=>controlsRef.current?.swivelIK(name,degrees)}
          setFace={(name,weight)=>controlsRef.current?.face(name,weight)}
          setFaceKey={name=>controlsRef.current?.setFaceKey(name)}
          clearFaceKeys={name=>controlsRef.current?.clearFaceKeys(name)}
          onClose={()=>setAnimationOpen(false)} />}
        {openPost && <PostPanel scene={scene} post={post} setPost={patch => setOverrides(prev => ({...prev, ...patch}))}
          display={previewLighting ?? {}} setDisplay={patch => setDisplay(prev => ({...prev, ...patch}))}
          browser={browser} setBrowser={setBrowser} outlined={outlined} setOutlined={setOutlined}
          lutName={lutName} openLut={file => void openLut(file)} clearLut={() => { lutRequest.current++; setLut(null); setLutName(""); }}
          actorChoices={!model} overlayName={overlayName} openOverlay={file => void openOverlay(file)} clearOverlay={clearOverlay}
          wave={() => setPulse(n => n + 1)} reset={resetPost} />}
        <Canvas shadows={engineRenderer.shadows && (!model || shadowMode !== "off")} dpr={renderScale || [1, engineRenderer.dpr]} camera={{ near: 0.03, far: 3000 }}>
          {model && !playing && shadowMode === "cached" &&
            <BakeShadows key={model.id + ":" + revision + ":" + clip} />}
          <StageLight settings={previewLighting} skyActive={outdoor} hemi={hemi} beam={beam}
            rays={browser.godRays && post?.enabled !== false} setSun={setSun} />
          {outdoor && <OutdoorSky settings={scene.lighting} withClouds={clouds} />}
          <DreiViewport reset={camera} shot={model ? undefined : scene.shot_camera} model={!!model} options={viewportOpts} />
          {anyDreiExtra && <Suspense fallback={null}><DreiSceneExtras state={dreiExtras} /></Suspense>}
          {(() => {
            const needsSelection = !model && (browser.outline || browser.selectiveBloom) && post?.enabled !== false;
            const sceneContent = (
              <>
                <Suspense fallback={model ? null : <PlainScene scene={scene} outlined={outlined} />}>
                  {model ? <ModelBoundary key={model.id} report={showError}>
                    <AnimatedModel asset={model} extraClips={extraClips} clip={clip} playing={playing} speed={speed} loop={loop}
                      showRig={showRig} revision={revision} publish={setSnapshot} setPlaying={play} controlsRef={controlsRef} />
                  </ModelBoundary> : <Physics key={revision} paused={!playing || enginePhysics.paused} debug={enginePhysics.debug} timeStep={1 / 60} gravity={[0, enginePhysics.gravityY, 0]}>
                    {scene.objects.map((o, index) => needsSelection
                      ? <Select key={index} enabled={index === outlined}><Body object={o} /></Select>
                      : <Body key={index} object={o} />)}
                    {contactShadows && <GroundContactShadows key={revision} scene={scene} />}
                  </Physics>}
                </Suspense>
                <Suspense fallback={<DirectSceneRender />}>
                  <ScenePostEffects lighting={previewLighting} displayTone={previewLighting.tone_mapping !== "none"}
                    browser={model ? {...browser, outline:false, selectiveBloom:false} : browser} lut={lut} overlay={overlay} sun={sun} lights={lights}
                    hasSelection={!model && outlined >= 0} pulse={pulse} />
                </Suspense>
              </>
            );
            return needsSelection ? <Selection enabled>{sceneContent}</Selection> : sceneContent;
          })()}
          {dreiItems.map(item => <SceneImportObject key={item.id} item={item} selected={dreiSelected === item.id}
            mode={dreiMode} select={() => { setDreiSelected(item.id); setInspectorOpen(true); }}
            update={patch => patchDreiItem(item.id, patch)} />)}
          {vfxLab && !model && <Suspense fallback={null}><ComposerVfxLab /></Suspense>}
          {studio && !model && <StudioShadows key={revision} scene={scene} />}
        </Canvas>
        {dragActive && <div className="ui-drag-overlay" aria-hidden="true">
          <div className="ui-drag-overlay__frame">
            <Icon name="upload" />
            <strong>Drop to import</strong>
            <small>Scene JSON · GLB / glTF / FBX / VRM · VRMA motion</small>
          </div>
        </div>}
            </section>
      {inspectorOpen && <aside className="studio-inspector" aria-label="Engine inspector">
        <div className="studio-inspector__head"><span>Engine Inspector</span><button className="icon-btn" onClick={() => setInspectorOpen(false)} title="Close inspector"><Icon name="close" small /></button></div>
        <div className="studio-inspector__body">
          {dreiItems.length > 0 && <DreiScenePanel items={dreiItems} selected={dreiSelected}
            mode={dreiMode} onMode={setDreiMode} onSelect={setDreiSelected} onPatch={patchDreiItem} onRemove={removeDreiItem} />}
          <EngineInspector
            theme={theme}
            display={display}
            setDisplay={(v) => setDisplay(d => ({ ...d, ...v }))}
            browser={browser}
            setBrowser={setBrowser}
            post={overrides}
            setPost={(v) => setOverrides(o => ({ ...o, ...v }))}
            physics={enginePhysics}
            setPhysics={(v) => setEnginePhysics(p => ({ ...p, ...v }))}
            renderer={{...engineRenderer, toneMapping: previewLighting.tone_mapping, exposure: previewLighting.exposure_ev ?? 0}}
            setRenderer={({dpr, shadows, toneMapping, exposure}) => {
              if (dpr !== undefined || shadows !== undefined) setEngineRenderer(p => ({
                dpr: dpr ?? p.dpr, shadows: shadows ?? p.shadows,
              }));
              if (toneMapping !== undefined || exposure !== undefined) setDisplay(d => ({
                ...d, ...(toneMapping !== undefined && {tone_mapping: toneMapping}),
                ...(exposure !== undefined && {exposure_ev: exposure}),
              }));
            }}
            viewport={viewportOpts}
            setViewport={setViewportOpts}
            env={envOpts}
            setEnv={setEnvOpts}
          />
        </div>
      </aside>}
      </div>

<footer className="ui-status">
        <span className="ui-status__live"><i className={`ui-status__dot${playing ? " is-playing" : ""}`} />
          {playing ? "Playing" : "Ready"} · {model ? "Imported model" : scene.objects.length + " objects"}</span>
        <span className="ui-status__hint">Drag to orbit · Right drag to pan · Scroll to zoom</span>
        <span className="ui-status__stats">
          {model
            ? <>{snapshot.clips.length} clips · {snapshot.bones.length} bones{model.vrmRig
              ? ` · ${vrmSpecLabel(model.vrmRig)} · ${snapshot.face.length} face channels` : ""}</>
            : <span className="ui-status__pill">Drop a scene JSON or GLB, glTF, FBX, or VRM here</span>}
        </span>
      </footer>

      <OpenFileModal open={dialog === "open"} onClose={() => setDialog(null)}
        vrmActive={!!model?.vrm} onDropFiles={files => void open(files)}
        onBrowse={kind => { setDialog(null);
          if (kind === "scene") input.current?.click();
          else if (kind === "model") modelInput.current?.click();
          else if (kind === "vrm") vrmInput.current?.click();
          else motionInput.current?.click();
        }} />
      <ShortcutsModal open={dialog === "shortcuts"} onClose={() => setDialog(null)} />
      <SettingsModal open={dialog === "settings"} onClose={() => setDialog(null)}
        theme={theme} setTheme={setTheme} renderScale={renderScale} setRenderScale={setRenderScale}
        shadowMode={shadowMode} setShadowMode={setShadowMode} environment={environment}
        setEnvironment={v => setEnvironment(v as typeof environment)} />
      {dialog === "drei-lab" && <DreiLab onClose={() => setDialog(null)} />}
      {dialog === "postfx-lab" && <PostFxLab onClose={() => setDialog(null)} />}
      {dialog === "shader-lab" && <ShaderLab onClose={() => setDialog(null)} />}
      {dialog === "three-lab" && <ThreeLab onClose={() => setDialog(null)} />}
      {dialog === "fiber-lab" && <FiberLab onClose={() => setDialog(null)} />}
      {dialog === "rapier-lab" && <RapierLab onClose={() => setDialog(null)} />}
      {dialog === "vrm-lab" && <VrmLab onClose={() => setDialog(null)} />}
        {dialog === "composer-suite-lab" && <ComposerSuiteLab onClose={() => setDialog(null)} />}
      {dialog === "lab-leva" && <Lab_leva onClose={() => setDialog(null)} />}
      {dialog === "lab-zustand" && <Lab_zustand onClose={() => setDialog(null)} />}
      {dialog === "lab-maath" && <Lab_maath onClose={() => setDialog(null)} />}
      {dialog === "lab-use-gesture" && <Lab_use_gesture onClose={() => setDialog(null)} />}
      {dialog === "lab-miniplex" && <Lab_miniplex onClose={() => setDialog(null)} />}
      {dialog === "lab-jotai" && <Lab_jotai onClose={() => setDialog(null)} />}
      {dialog === "lab-valtio" && <Lab_valtio onClose={() => setDialog(null)} />}
      {dialog === "lab-spring-three" && <Lab_spring_three onClose={() => setDialog(null)} />}
      {dialog === "lab-framer-motion" && <Lab_framer_motion onClose={() => setDialog(null)} />}
      {dialog === "lab-gltfjsx" && <Lab_gltfjsx onClose={() => setDialog(null)} />}
      {dialog === "lab-csg" && <Lab_csg onClose={() => setDialog(null)} />}
      {dialog === "lab-xr" && <Lab_xr onClose={() => setDialog(null)} />}
      {dialog === "lab-a11y" && <Lab_a11y onClose={() => setDialog(null)} />}
      {dialog === "lab-gpu-pathtracer" && <Lab_gpu_pathtracer onClose={() => setDialog(null)} />}
      {dialog === "lab-test-renderer" && <Lab_test_renderer onClose={() => setDialog(null)} />}
      <DreiExtrasInspector state={dreiExtras} setState={setDreiExtras} />
      <ToastStack toasts={toasts} onDismiss={dismiss} />
    </main>
  );
}

createRoot(document.getElementById("root")!).render(<Preview />);
