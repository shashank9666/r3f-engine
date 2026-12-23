import { Suspense, useEffect, useMemo, useRef, useState, type RefObject } from "react";
import { createRoot } from "react-dom/client";
import { Canvas, createPortal, useThree } from "@react-three/fiber";
import { AsciiRenderer, BakeShadows } from "@react-three/drei";
import { Physics, RigidBody, BallCollider, CuboidCollider, ConvexHullCollider, useAfterPhysicsStep } from "@react-three/rapier";
import { BufferGeometry, Float32BufferAttribute, Color, MathUtils, PCFShadowMap, Vector3, SRGBColorSpace, TextureLoader, type Texture, type Mesh, type HemisphereLight, type DirectionalLight, type AnimationClip } from "three";
import { OutdoorSky, StudioShadows, GroundContactShadows, previewSun } from "./DreiEnvironment";
import { AnimatedModel, ModelBoundary, type PreviewRigActions } from "./LocalGlbModel";
import { AnimationPanel, type AnimationSnapshot } from "./AnimationPanel";
import type { PreviewAsset } from "./AnimationAsset";
import { vrmSpecLabel } from "./VrmAvatar";
import { DreiViewport, defaultViewportOptions, type Navigation, type ViewportOptions } from "./DreiViewport";

import { defaultEnvironmentOptions, type EnvironmentOptions } from "./DreiEnvironment";
import { DreiScenePanel, PlaceSceneDecal, SceneImportObject, TransformFields, type SceneTransform, type DecalPlacement, type SceneImport, type SceneTool } from "./drei-editor/SceneImports";
import { dreiAddCatalog, dreiLabel, mediaAccept, type DreiKind } from "./drei-editor/AddCatalog";
import { fractureGeometry } from "./FractureMesh";
import { DirectSceneRender, ScenePostEffects, defaultBrowserEffects, type BrowserEffects } from "./PostEffects";
import { Select, Selection } from "@react-three/postprocessing";
import { parsePreviewLut, type PreviewLut } from "./PreviewLut";
import { PostPanel, type DisplayOverrides, type PostOverrides } from "./PostPanel";
import { ObjectGizmo, eulerTuple, isEditingField } from "./ObjectGizmo";
import { CommandSearch } from "./ui/CommandSearch";
import { ProductionStudio } from "./ProductionStudio";
import { LocalReflection, type ReflectionRequest, type ReflectionTarget } from "./LocalReflection";
import { WorldReflectionProbe } from "./WorldReflectionProbe";
import { defaultReflectionProbe, reflectionSceneState, type ReflectionProbeSettings } from "./ReflectionProbeSettings";
import { openStudioProjectFolder, saveStudioProjectFolder, supportsStudioProjectFolders, type StudioProjectAsset } from "./StudioProject";
import { shotProjectSchema, validateShotClips } from "./ShotProject";
import { profiles } from "./ProductionPlan";
import { RenderedFrameObserver, VideoExportDialog, useVideoCapture, type VideoOptions } from "./VideoCapture";
import { canExportFrameSequence, FrameSequenceDialog, SequenceFramePass, useFrameSequenceExport } from "./FrameSequenceExport";
import { shadingLabel, shadingModes, WorkbenchRender, type ShadingMode } from "./WorkbenchRender";
import { EditorTimeline } from "./ui/EditorTimeline";
import { ActorStripLane } from "./ui/ActorStripLane";
import { validateActorStripSources } from "./ActorTrack";
import { ShotCutEditor } from "./ui/ShotCutEditor";
import { putShotCut, shotCameraAt, shotFramesPerSecond, type ShotCut } from "./ShotCuts";
import { Icon } from "./ui/Icons";
import { MenuBar, type MenuItem } from "./ui/Modal";
import { OpenFileModal, SettingsModal, ShortcutsModal } from "./ui/Dialogs";
import { ToastStack, useToasts } from "./ui/Toasts";
import { EngineInspector } from "./ui/EngineInspector";
import example from "../../scenes/drop-yard.json";
import { materialSurface, schema, type SceneObject, type Scene } from "./scene";
import "./style.css";

function StageLight({ settings, skyActive, hemi, beam, rays, setSun, shadowRadius }: {
  settings: Scene["lighting"]; skyActive: boolean; shadowRadius: number; hemi: RefObject<HemisphereLight | null>;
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
      shadow-mapSize={[2048, 2048]} shadow-radius={shadowRadius} shadow-bias={-0.0002} shadow-normalBias={0.015}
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

function BodyMesh({ object, actorKey }: { object: SceneObject; actorKey: number }) {
  const v = useBodyVisual(object);
  if (object.volume?.kind === "blocking") return null;
  return (
    <mesh castShadow receiveShadow name={object.name} userData={{sceneActorKey:actorKey}} position={object.position} rotation={[v.rx, v.ry, v.rz]}>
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
  return <>{scene.objects.map((o, index) => <BodyMesh key={index} object={o} actorKey={index} />)}</>;
}

function Body({ object, actorKey, pick, tool, edit, showGizmo }: {
  object: SceneObject; actorKey: number; pick?: () => void; tool?: SceneTool; edit?: (transform: SceneTransform) => void; showGizmo?:boolean;
}) {
  const editorScene = useThree(s => s.scene);
  const [mesh,setMesh] = useState<Mesh | null>(null);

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
      <mesh ref={setMesh} castShadow receiveShadow name={object.name} userData={{sceneActorKey:actorKey}}
        onClick={event => { if (!pick || event.delta > 4) return; event.stopPropagation(); pick(); }}>
        {v.shard
          ? <primitive object={v.shard.geometry} attach="geometry" />
          : v.sphere ? <sphereGeometry args={[v.x / 2, 48, 32]} />
          : <boxGeometry args={object.size} />}
        <meshStandardMaterial attach={v.fracture ? "material-0" : "material"} color={v.color} roughness={v.mat?.roughness ?? 0.46}
          metalness={v.mat?.metallic ?? 0} emissive={v.mat ? new Color().setRGB(...v.mat.emission) : undefined} />
        {v.cutColor && <meshStandardMaterial attach="material-1" color={v.cutColor} roughness={.85} />}
      </mesh>
      {mesh && tool && edit && createPortal(<ObjectGizmo target={mesh} mode={tool} show={showGizmo}
        uniform={object.shape === "sphere"} commit={() => {
          edit({position:mesh.getWorldPosition(new Vector3()).toArray(), rotation:eulerTuple(mesh),
            scale:object.size.map((n,i) => n * mesh.scale.getComponent(i)) as SceneTransform["scale"]});
        }} />,editorScene)}
    </RigidBody>
  );
}

function TrackSimulation({ clock }:{clock:RefObject<number>}) {
  useAfterPhysicsStep(()=>{clock.current++;});
  return null;
}
function Preview() {
  const [scene, setScene] = useState<Scene>(() => schema.parse(example));
  const [revision, reload] = useState(0);
  const [camera, home] = useState(0);
  const [playing, play] = useState(false);

  const [environment, setEnvironment] = useState<"scene" | "off" | "sky" | "clouds" | "studio" | "contact">("scene");
  const outdoor = environment === "sky" || environment === "clouds"
    || (environment === "scene" && scene.lighting?.cloud_cover !== undefined);
  const clouds = environment !== "sky";
  const studio = environment === "studio" && !playing;
  const { toasts, push, dismiss } = useToasts();
  const showError = (text: string) => { if (text) push("error", text); };
  const [theme, setTheme] = useState<"blender" | "light">(() =>
    localStorage.getItem("r3f-studio-theme") === "light" ? "light" : "blender");
  const [dialog, setDialog] = useState<"open" | "shortcuts" | "settings" | "commands" | "video" | "frames" | "production" | null>(null);
  const [productionPreset,setProductionPreset] = useState<Partial<VideoOptions>>();
  const [workspace,setWorkspace] = useState<"Layout"|"Modeling"|"Animation"|"Rendering">("Layout");
  const [dragActive, setDragActive] = useState(false);
  const dragDepth = useRef(0);
  const input = useRef<HTMLInputElement>(null);
  const modelInput = useRef<HTMLInputElement>(null);
  const vrmInput = useRef<HTMLInputElement>(null);
  const motionInput = useRef<HTMLInputElement>(null);
  const sceneImportInput = useRef<HTMLInputElement>(null);
  const mediaInput = useRef<HTMLInputElement>(null);
  const pendingDreiMedia = useRef<DreiKind | null>(null);
  const sceneMediaSources = useRef(new Map<number,string>());
  const streams = useRef(new Map<number,MediaStream>());
  const pendingCaptures = useRef(new Map<number,symbol>());
  const [asciiView, setAsciiView] = useState(false);
  const [shading,setShading] = useState<ShadingMode>("rendered");
  const [exportGuides,setExportGuides] = useState(false);
  const renderSurface=useRef<HTMLCanvasElement|null>(null);
  const frameClock=useRef<null|((now:number)=>void)>(null);
  const previousShading=useRef<{mode:ShadingMode;ascii:boolean}|null>(null);
  const video=useVideoCapture({
    canvas:renderSurface,clock:frameClock,notify:(kind,message)=>push(kind,message),
    begin:(options:VideoOptions)=>{if(options.startPlayback)play(true);},
    prepare:(options:VideoOptions|null)=>{
      if(options){
        previousShading.current={mode:shading,ascii:asciiView};
        setShading("rendered");setAsciiView(false);setExportGuides(options.hideGuides);
        setDialog(null);
      }else{
        const old=previousShading.current;previousShading.current=null;
        if(old){setShading(old.mode);setAsciiView(old.ascii);}
        setExportGuides(false);
      }
    },
  });
  const previousSequence=useRef<{mode:ShadingMode;ascii:boolean;playing:boolean;time:number}|null>(null);
  const pngSequence=useFrameSequenceExport({
    notify:(kind,message)=>push(kind,message),
    prepare:()=>{
      previousSequence.current={mode:shading,ascii:asciiView,playing,time:controlsRef.current?.time()??0};
      play(false);setShading("rendered");setAsciiView(false);setExportGuides(true);setDialog(null);
    },
    restore:()=>{
      const old=previousSequence.current;previousSequence.current=null;
      if(old){
        // Restore the original transport position and viewport mode.
        controlsRef.current?.seek(old.time);
        setShading(old.mode);setAsciiView(old.ascii);play(old.playing);
      }
      setExportGuides(false);setExportShotCamera(null);
    },
  });
  const exportingFrames=!!pngSequence.progress;
  const recording=video.recording || exportingFrames;
  const renderedViewport=shading==="rendered"&&!asciiView;
  const [dreiCamera, setDreiCamera] = useState<number | null>(null);
  const [exportShotCamera,setExportShotCamera]=useState<number|null>(null);
  const [previewShotCuts,setPreviewShotCuts]=useState(false);
  const [allShotCuts,setAllShotCuts]=useState<Record<string,ShotCut[]>>({});
  const [dreiItems, setDreiItems] = useState<SceneImport[]>([]);
  const [dreiSelected, setDreiSelected] = useState<number | null>(null);
  const [actorSelected, setActorSelected] = useState<number | null>(null);
  const [propertiesTab,setPropertiesTab] = useState<"object"|"world">("object");
  const pickedActor = actorSelected === null ? undefined : scene.objects[actorSelected];
  const actorEditable = !!pickedActor && !pickedActor.volume && !playing && dreiCamera === null;
  const [dreiMode, setDreiMode] = useState<SceneTool>("translate");
  const [showObjectGizmo,setShowObjectGizmo] = useState(true);
  const [showTools,setShowTools] = useState(true);
  const [maxViewport,setMaxViewport] = useState(false);
  const [outlinerSearch,setOutlinerSearch] = useState("");
  const simulationClock = useRef(0);
  type TransformChange = {type:"actor"|"added";id:number; before:SceneTransform;after:SceneTransform};
  const undoTransforms=useRef<TransformChange[]>([]);
  const redoTransforms=useRef<TransformChange[]>([]);
  const [,refreshHistory] = useState(0);
  const [placingDecal, setPlacingDecal] = useState(false);
  const lastDecalPlacement = useRef(-Infinity);
  const nextSceneItem = useRef(0);
  const sceneImportSession = useRef(0);
  const actorMotionInput = useRef<HTMLInputElement>(null);
  const pendingActorMotionId = useRef<number|null>(null);
  const loadingActorMotion = useRef(new Set<number>());
  const sceneActorMotions = useRef(new Map<number,File[]>());
  const sceneItemFiles = useRef(new Map<number,File[]>());
  const sceneItemAssets = useRef(new Map<number, PreviewAsset>());
  useEffect(() => () => {
    sceneImportSession.current++;
    for (const stream of streams.current.values()) stream.getTracks().forEach(track => track.stop());
    streams.current.clear();
    pendingCaptures.current.clear();
    for (const url of sceneMediaSources.current.values()) URL.revokeObjectURL(url);
    sceneMediaSources.current.clear();
    const assets = [...sceneItemAssets.current.values()];
    sceneItemAssets.current.clear();
    sceneItemFiles.current.clear();
    sceneActorMotions.current.clear();
    if (assets.length) void import("./AnimationAsset").then(({ releaseAsset }) => {
      for (const asset of assets) releaseAsset(asset.scene);
    });
  }, []);
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem("r3f-studio-theme", theme);
  }, [theme]);
  const [model, setModel] = useState<PreviewAsset | null>(null);
  const modelFiles = useRef<File[]>([]);
  const motionFile = useRef<File|null>(null);
  const [shadowMode, setShadowMode] = useState<"live" | "cached" | "off">("cached");
  const [snapshot, setSnapshot] = useState<AnimationSnapshot>({clips:[],bones:[],ik:[],face:[],time:0});
  const [extraClips, setExtraClips] = useState<AnimationClip[]>([]);
  const [clip, setClip] = useState(0);
  const [speed, setSpeed] = useState(1);
  const [loop, setLoop] = useState(true);
  const [showRig, setShowRig] = useState(false);
  const [animationOpen, setAnimationOpen] = useState(false);
  const controlsRef = useRef<PreviewRigActions>(null);
  const frameSource=useRef<{asset:PreviewAsset|null;clip:number}>({asset:null,clip:0});
  frameSource.current={asset:model,clip};
  const cutKey=model?model.id+":"+clip:"";
  const availableShotCameras=dreiItems.filter(item=>item.visible&&(item.kind==="perspective"||item.kind==="orthographic"));
  const shotCuts=(allShotCuts[cutKey]??[]).filter(cut=>availableShotCameras.some(camera=>camera.id===cut.cameraId));
  const activeViewCamera=exportingFrames ? (exportShotCamera??dreiCamera) :
    ((previewShotCuts&&model?shotCameraAt(shotCuts,snapshot.time):null)??dreiCamera);
  const modelGeneration = useRef(0);
  const motionGeneration = useRef(0);
  useEffect(() => () => {
    if (model) void import("./AnimationAsset").then(s => s.releaseAsset(model.scene));
  }, [model]);
  const [openPost, setOpenPost] = useState(false);
  const [display, setDisplay] = useState<DisplayOverrides>({});
  const [renderScale, setRenderScale] = useState(0);
  const [reflection, setReflection] = useState<ReflectionRequest | null>(null);
  const [reflectionStatus, setReflectionStatus] = useState("");
  const [screenReflection, setScreenReflection] = useState<ReflectionTarget | null>(null);
  const [worldProbe, setWorldProbe] = useState<ReflectionProbeSettings | null>(null);
  const [worldProbeBake, setWorldProbeBake] = useState(0);
  const [worldProbeStatus, setWorldProbeStatus] = useState("");
  const customEnvironment = dreiItems.some(item => item.visible && (item.kind === "environment" || item.kind === "hdri"));
  const [shadowSoftness, setShadowSoftness] = useState(0);
  const [floorContacts, setFloorContacts] = useState(false);
  const [engineRenderer, setEngineRenderer] = useState({ dpr: 1.5, shadows: true });
  const [enginePhysics, setEnginePhysics] = useState({ gravityY: scene.gravity_y ?? -9.81, debug: false, paused: false, wireframe: false, shadows: true });
  const [viewportOpts, setViewportOpts] = useState<ViewportOptions>(defaultViewportOptions);
  const [envOpts, setEnvOpts] = useState<EnvironmentOptions>(defaultEnvironmentOptions);
  const [inspectorOpen, setInspectorOpen] = useState(true);
  const contactShadows = environment === "contact" && !model && !playing && !dreiItems.some(item=>item.kind === "emitter" && item.visible);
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
      if (dialog || e.defaultPrevented || e.repeat || isEditingField(e.target)) return;
      const target = e.target as HTMLElement | null;
      const tag = target?.tagName;
      if (tag === "INPUT" || tag === "SELECT" || tag === "TEXTAREA") return;
      const mod = e.ctrlKey || e.metaKey;
      if (mod && e.key.toLowerCase() === "o") { e.preventDefault(); setDialog("open"); return; }
      if (mod && e.key === ",") { e.preventDefault(); setDialog("settings"); return; }
      if (mod) return;
      if (e.key === "Escape") {
        if (document.querySelector(".is-hot-transform")) return;
        if (placingDecal) setPlacingDecal(false);
        else if (animationOpen) setAnimationOpen(false);
        else if (openPost) setOpenPost(false);
        return;
      }
      if (e.code === "Space" && tag !== "BUTTON") { e.preventDefault(); play(v => !v); return; }
      if (e.key === "Home" && model) { e.preventDefault(); controlsRef.current?.seek(0); return; }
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
  }, [dialog, animationOpen, openPost, clip, snapshot.clips, snapshot.time, placingDecal, model]);
  const sourcePost=scene.lighting?.post;
  const post = useMemo(() => Object.keys(overrides).length ? { ...sourcePost, ...overrides } : sourcePost, [sourcePost,overrides]);
  const previewLighting = useMemo(() => ({
    ...scene.lighting, ...display, post,
    tone_mapping: display.tone_mapping ?? scene.lighting?.tone_mapping ?? "aces",
  } as const), [display, post, scene.lighting]);

  const temporalScene = useMemo(() => {
    if (playing || recording || model || outdoor || studio || contactShadows || floorContacts ||
        dreiItems.length || reflection || worldProbe || actorSelected !== null || dreiSelected !== null ||
        viewportOpts.navigation && viewportOpts.navigation !== "orbit") return undefined;
    return { scene, camera, revision, lighting:previewLighting, grid:viewportOpts.showGrid };
  }, [scene,camera,revision,previewLighting,playing,recording,model,outdoor,studio,contactShadows,floorContacts,
    dreiItems,reflection,worldProbe,actorSelected,dreiSelected,viewportOpts.navigation,viewportOpts.showGrid]);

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

  function selectDreiObject(id: number) {
    setActorSelected(null);
    setOutlined(-1);
    setDreiSelected(id);
    setPropertiesTab("object");
    setInspectorOpen(true);
  }

  function selectActor(index:number) {
    if (placingDecal || performance.now() - lastDecalPlacement.current < 160) return;
    setDreiSelected(null);
    setActorSelected(index);
    setOutlined(index);
    setPropertiesTab("object");
    setInspectorOpen(true);
  }

  function actorTransform(actor:SceneObject):SceneTransform {
    return {position:[...actor.position],rotation:actor.rotation.map(MathUtils.degToRad) as SceneTransform["rotation"],scale:[...actor.size]};
  }
  function recordTransform(entry:TransformChange) {
    if (JSON.stringify(entry.before)===JSON.stringify(entry.after)) return;
    undoTransforms.current.push(entry);
    if (undoTransforms.current.length>80) undoTransforms.current.shift();
    redoTransforms.current=[];
    refreshHistory(n=>n+1);
  }
  function transformHistory(redo:boolean) {
    if(playing)return;
    const from=redo?redoTransforms.current:undoTransforms.current;
    const to=redo?undoTransforms.current:redoTransforms.current;
    const change=from.pop();if(!change)return;
    const value=redo?change.after:change.before;
    if(change.type==="actor")changeActor(change.id,value,false);else patchDreiItem(change.id,value,false);
    to.push(change);refreshHistory(n=>n+1);
  }
  function changeActor(index:number, transform:SceneTransform, record=true) {
    if (playing || !scene.objects[index]) return;
    if (record) recordTransform({type:"actor",id:index,before:actorTransform(scene.objects[index]),after:transform});
    const clamp = (n:number,min:number,max:number) => Math.min(max,Math.max(min,n));
    const tuple = (values:number[],min:number,max:number) => values.map(n=>clamp(n,min,max)) as [number,number,number];
    setScene(current => ({...current, objects:current.objects.map((actor,i) => {
      if (i !== index) return actor;
      const size = tuple(transform.scale,.05,100);
      if (actor.shape === "sphere") {
        const deviations = size.map(n => Math.abs(n - actor.size[0]));
        size.fill(size[deviations.indexOf(Math.max(...deviations))]);
      }
      return {...actor, position:tuple(transform.position,-1000,1000),
        rotation:tuple(transform.rotation.map(MathUtils.radToDeg),-360,360), size};
    })}));
    // The live drag previews the mesh; rebuilding commits the matching collider.
    reload(n=>n+1);
  }

  function stop() {
    simulationClock.current=0;
    play(false);
    reload((n) => n + 1);
  }

  function closeModel() {
    modelGeneration.current++;
    motionGeneration.current++;
    modelFiles.current=[];
    motionFile.current=null;
    setAllShotCuts({});
    setPreviewShotCuts(false);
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
      motionFile.current=file;
      setAllShotCuts(all=>Object.fromEntries(Object.entries(all).filter(([key])=>
        !key.startsWith(model.id+":")||Number(key.split(":")[1])<model.clips.length)));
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

  function addDreiItem(id: number, name: string, asset?: PreviewAsset, extra?: Partial<Omit<SceneImport, "id"|"name"|"asset">>) {
    setDreiItems(items => [...items, {
      id, name, asset, visible: true,
      position: [items.length % 2 === 0 ? -3 : 3, 1 + Math.floor(items.length / 2) * 1.5, 4],
      rotation: [0, 0, 0], scale: [1, 1, 1], ...extra,
      ...(extra?.cloud ? { position: [0, 6.8 + items.length * 0.45, -2.5] as [number, number, number] } : {}),
    }]);
    selectDreiObject(id);
  }

  function addDreiKind(kind: DreiKind, file?: File) {
    const accept = mediaAccept[kind];
    if (accept && !file) {
      pendingDreiMedia.current = kind;
      if (mediaInput.current) {
        mediaInput.current.accept = accept;
        mediaInput.current.click();
      }
      return;
    }
    if (file && !accept?.split(",").some(ext => file.name.toLowerCase().endsWith(ext))) {
      showError("Choose a supported file for " + dreiLabel(kind).replace("…","") + ".");
      return;
    }
    if (["environment","hdri","contact","sky","accumulative"].includes(kind)) {
      const existing = dreiItems.find(item => item.kind === kind);
      if (existing) { setDreiSelected(existing.id); setInspectorOpen(true); return; }
    }
    const id = ++nextSceneItem.current;
    const extra: Partial<SceneImport> = {kind};
    if (file) {
      const url = URL.createObjectURL(file);
      sceneMediaSources.current.set(id,url);
      extra.source = kind === "hdri" ? url + "#asset." + file.name.split(".").pop()!.toLowerCase() : url;
    }
    if (!["sky","stars","environment","perspective","orthographic","audio","image","video","svg","splat","ktx2","monitor","screenFeed","webcamFeed","hdri"].includes(kind))
      extra.color = kind === "contact" || kind === "accumulative" || kind === "shadow" ? "#17232d" : kind === "spot" || kind === "lightformer" ? "#fff1d7" : "#73c9bb";
    if (!["box","sphere","circle","cone","cylinder","capsule","plane","torus","torusKnot","ring","tetrahedron","octahedron","icosahedron","dodecahedron","polyhedron","shape","extrude","lathe","tube","label","image","video","svg","splat","grid","backdrop","reflection","edges","gradient","instances","sampled","ktx2","screenFeed","webcamFeed","monitor"].includes(kind))
      extra.strength = kind === "perspective" ? 50 : kind === "orthographic" ? 46 : kind === "sprite" ? 4 : kind === "contact" || kind === "accumulative" || kind === "audio" ? 0.65 : 1;
    if (["text","text3d","billboard","label","screenLabel","sizedLabel"].includes(kind)) extra.text = kind === "label" ? "Label" : "Text";
    if (["environment","hdri","sky","stars","shadow","contact","accumulative","grid"].includes(kind)) extra.position = [0, kind === "environment" || kind === "sky" || kind === "stars" ? 0 : 0.02, 0];
    if (kind === "backdrop") extra.position = [0,-0.7,-5];
    if (kind === "spot" || kind === "lightformer") extra.position = [-2,3,1];
    if (kind === "perspective" || kind === "orthographic") {
      extra.position = [7,5,11];
      extra.rotation = [-0.31,0.55,0];
    }
    if (kind === "monitor") extra.feedCamera = dreiItems.find(item => item.kind === "perspective" || item.kind === "orthographic")?.id;
    if (kind === "hdri" || kind === "environment") {
      const other = dreiItems.find(item => item.kind === "environment" || item.kind === "hdri");
      if (other) removeDreiItem(other.id);
    }
    addDreiItem(id, file?.name ?? dreiLabel(kind), undefined, extra);
  }

  function placeDecal(decal: DecalPlacement) {
    lastDecalPlacement.current = performance.now();
    setPlacingDecal(false);
    addDreiItem(++nextSceneItem.current, "Surface decal", undefined, {decal});
  }

  function stopCapture(id:number) {
    pendingCaptures.current.delete(id);
    const stream = streams.current.get(id);
    streams.current.delete(id);
    stream?.getTracks().forEach(track => track.stop());
  }

  async function captureDreiMedia(item:SceneImport) {
    if (streams.current.has(item.id)) {
      stopCapture(item.id); patchDreiItem(item.id,{stream:undefined}); return;
    }
    if (pendingCaptures.current.has(item.id)) return;
    const request = Symbol();
    pendingCaptures.current.set(item.id,request);
    try {
      const stream = item.kind === "screenFeed" ? await navigator.mediaDevices.getDisplayMedia({video:true,audio:false})
        : await navigator.mediaDevices.getUserMedia({video:true,audio:false});
      if (pendingCaptures.current.get(item.id) !== request) { stream.getTracks().forEach(track => track.stop()); return; }
      streams.current.set(item.id,stream);
      for (const track of stream.getVideoTracks()) track.addEventListener("ended", () => {
        if (streams.current.get(item.id) === stream) { stopCapture(item.id); patchDreiItem(item.id,{stream:undefined}); }
      },{once:true});
      patchDreiItem(item.id,{stream});
    } catch (error) {
      if (pendingCaptures.current.get(item.id) === request) showError(error instanceof Error ? error.message : "Capture was not started.");
    } finally { if (pendingCaptures.current.get(item.id) === request) pendingCaptures.current.delete(item.id); }
  }

  function patchDreiItem(id:number, patch:Partial<SceneImport>, record=true) {
    const item=dreiItems.find(o=>o.id===id);
    if (record && item && (patch.position||patch.rotation||patch.scale)) {
      const before={position:item.position,rotation:item.rotation,scale:item.scale};
      const after={position:patch.position??item.position,rotation:patch.rotation??item.rotation,scale:patch.scale??item.scale};
      recordTransform({type:"added",id,before,after});
    }
    if (patch.visible === false) {
      setDreiCamera(cameraId => cameraId === id ? null : cameraId);
      stopCapture(id);
      patch = {...patch,stream:undefined};
    }
    setDreiItems(items => items.map(item => item.id === id ? { ...item, ...patch } : item));
  }

  function removeDreiItem(id: number) {
    setAllShotCuts(all=>Object.fromEntries(Object.entries(all).map(([key,cuts])=>
      [key,cuts.filter(cut=>cut.cameraId!==id)])));
    setScreenReflection(target => target?.kind === "item" && target.id === id ? null : target);
    undoTransforms.current=undoTransforms.current.filter(change=>change.type!=="added" || change.id!==id);
    redoTransforms.current=redoTransforms.current.filter(change=>change.type!=="added" || change.id!==id);
    stopCapture(id);
    setDreiItems(items => items.filter(item => item.id !== id).map(item => item.feedCamera === id ? {...item,feedCamera:undefined} : item));
    setDreiCamera(cameraId => cameraId === id ? null : cameraId);
    const url = sceneMediaSources.current.get(id);
    sceneMediaSources.current.delete(id);
    if (url) URL.revokeObjectURL(url);
    setDreiSelected(current => current === id ? null : current);
    const asset = sceneItemAssets.current.get(id);
    sceneItemAssets.current.delete(id);
    sceneItemFiles.current.delete(id);
    sceneActorMotions.current.delete(id);
    if (asset) void import("./AnimationAsset").then(({ releaseAsset }) => releaseAsset(asset.scene));
  }

  function clearDreiItems() {
    undoTransforms.current=[];redoTransforms.current=[];
    setPlacingDecal(false);
    setDreiCamera(null);
    for (const id of [...streams.current.keys(),...pendingCaptures.current.keys()]) stopCapture(id);
    for (const url of sceneMediaSources.current.values()) URL.revokeObjectURL(url);
    sceneMediaSources.current.clear();
    sceneImportSession.current++;
    const assets = [...sceneItemAssets.current.values()];
    sceneItemAssets.current.clear();
    sceneItemFiles.current.clear();
    sceneActorMotions.current.clear();
    setDreiItems([]);
    setDreiSelected(null);
    setActorSelected(null);
    if (assets.length) void import("./AnimationAsset").then(({ releaseAsset }) => {
      for (const asset of assets) releaseAsset(asset.scene);
    });
  }

  async function importActorMotion(id:number,file:File) {
    const asset=sceneItemAssets.current.get(id);
    if(!asset?.vrm||loadingActorMotion.current.has(id))return;
    const session=sceneImportSession.current;
    const files=sceneActorMotions.current.get(id)??[];
    if(files.length>=32){showError("This actor already has 32 VRMA files.");return;}
    loadingActorMotion.current.add(id);
    try {
      const {loadVrmMotion}=await import("./AnimationAsset");
      const clips=await loadVrmMotion(file,asset.vrm);
      if(sceneImportSession.current!==session||sceneItemAssets.current.get(id)!==asset)return;
      const next={...asset,clips:[...asset.clips,...clips]};
      sceneItemAssets.current.set(id,next);
      sceneActorMotions.current.set(id,[...files,file]);
      setDreiItems(items=>items.map(item=>item.id===id?{...item,asset:next,
        track:item.track??{clip:asset.clips.length,startFrame:0,speed:1,loop:false}}:item));
      push("success","Imported actor motion: "+file.name);
    } catch(error) {
      if(sceneImportSession.current===session&&sceneItemAssets.current.get(id)===asset)
        showError(error instanceof Error?error.message:"Could not import actor motion.");
    } finally { loadingActorMotion.current.delete(id); }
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
      sceneItemFiles.current.set(id,files);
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
        modelFiles.current=files;
        motionFile.current=null;
        setAllShotCuts({});
        setPreviewShotCuts(false);
        setSnapshot({clips:[],bones:[],ik:[],face:[],time:0});setExtraClips([]);setClip(0);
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
      loadBaseScene(parsed.data);
    } catch (e) {
      if (modelGeneration.current === request) showError(e instanceof Error ? e.message : "Could not open this file.");
    }
  }

  function loadBaseScene(next: Scene, probe: ReflectionProbeSettings | null = null) {
    clearDreiItems();
    closeModel();
    setReflection(null); setReflectionStatus(""); setScreenReflection(null);
    setWorldProbe(probe); setWorldProbeBake(n => n + 1);
    setWorldProbeStatus(probe ? "Restoring the world reflection..." : "");
    setScene(next);
    setEnvironment("scene");
    resetPost();
    stop();
    home(n => n + 1);
    showError("");
  }

  async function saveProject() {
    try {
      if (dreiItems.some(item=>!item.asset&&item.kind!=="perspective"&&item.kind!=="orthographic"))
        throw Error("Shot projects support imported scene models and cameras. Other added objects cannot be saved yet.");
      if (lut||overlay||reflection||screenReflection)
        throw Error("Shot projects do not currently save custom LUTs, overlays or local surface reflections.");
      const cameras=dreiItems.filter(item=>!item.asset).map(({id,name,kind,position,rotation,scale,visible,strength,cameraData})=>
        ({id,name,kind,position,rotation,scale,visible,strength,cameraData}));
      const tracks=model?[...model.clips,...extraClips].flatMap((_,index)=>{
        const cuts=allShotCuts[model.id+":"+index]??[];
        return cuts.length?[{clip:index,cuts}]:[];
      }):[];
      const assets:StudioProjectAsset[]=[];
      if(model) assets.push({id:"preview-model",kind:"model",files:modelFiles.current});
      if(motionFile.current) assets.push({id:"preview-motion",kind:"motion",files:[motionFile.current]});
      const actors=dreiItems.filter(item=>!!item.asset).map(({id,name,position,rotation,scale,visible,track,centerGeometry,unitSize,trail,surfaceGuide})=>{
        const files=sceneItemFiles.current.get(id);
        if(!files?.length)throw Error("Missing source files for "+name+".");
        assets.push({id:"actor-"+id,kind:"model",files});
        const motions=sceneActorMotions.current.get(id)??[];
        motions.forEach((file,i)=>assets.push({id:"actor-"+id+"-motion-"+i,kind:"motion",files:[file]}));
        return {id,name,position,rotation,scale,visible,track,centerGeometry,unitSize,trail,surfaceGuide,
          ...(motions.length?{motionCount:motions.length}:{})};
      });
      const state=shotProjectSchema.parse({
        kind:"shot-project",version:1,reflectionProbe:worldProbe,cameras,tracks,...(actors.length?{actors}:{}),
        clip,activeCamera:dreiCamera,previewCuts:previewShotCuts,environment,
        model:!!model,motion:!!motionFile.current,
      });
      validateShotClips(state,[...(model?.clips??[]),...extraClips]);
      await saveStudioProjectFolder({name:scene.name,scene:{...scene,lighting:previewLighting},state,assets});
      push("success","Saved project folder with models, cameras, and cuts.");
    } catch (e) {
      if (!(e instanceof DOMException && e.name === "AbortError"))
        showError(e instanceof Error ? e.message : "Could not save the project folder.");
    }
  }

  async function openProject() {
    const request=++modelGeneration.current;
    let loaded:PreviewAsset|null=null;
    const stagedActors:{item:SceneImport;files:File[];asset:PreviewAsset;motionFiles:File[]}[]=[];
    let actorsMounted=false;
    let dispose:((scene:PreviewAsset["scene"])=>void)|undefined;
    try {
      const project=await openStudioProjectFolder();
      if(request!==modelGeneration.current) return;
      const legacy=reflectionSceneState.safeParse(project.state);
      if(legacy.success&&!project.assets.length){
        loadBaseScene(project.scene,legacy.data.reflectionProbe);
        return;
      }
      const parsed=shotProjectSchema.safeParse(project.state);
      if(!parsed.success) throw Error("Invalid shot project: "+parsed.error.issues[0]?.message);
      const state=parsed.data;
      const files=project.assets.find(a=>a.id==="preview-model"&&a.kind==="model")?.files;
      const motion=project.assets.find(a=>a.id==="preview-motion"&&a.kind==="motion")?.files;
      if(state.model!==!!files||state.motion!==!!motion||project.assets.length!==Number(state.model)+Number(state.motion)+(state.actors??[]).reduce((n,a)=>n+1+(a.motionCount??0),0)||
          (motion&&(motion.length!==1||!/\.vrma$/i.test(motion[0].name))))
        throw Error("The project is missing the expected model or motion bundle.");
      let motions:AnimationClip[]=[];
      if(files){
        const {loadPreviewAsset,loadVrmMotion,previewModelFile,releaseAsset}=await import("./AnimationAsset");
        dispose=releaseAsset;
        const models=files.filter(f=>previewModelFile.test(f.name));
        if(models.length!==1) throw Error("A shot project needs exactly one preview model.");
        loaded=await loadPreviewAsset(models[0],files.filter(f=>f!==models[0]),request);
        if(request!==modelGeneration.current) return;
        if(motion){
          if(!loaded.vrm) throw Error("A project with VRMA motion needs a VRM model.");
          motions=await loadVrmMotion(motion[0],loaded.vrm);
        }
      }
      if(request!==modelGeneration.current) return;
      validateShotClips(state,[...(loaded?.clips??[]),...motions]);
      if(state.actors?.length){
        const {loadPreviewAsset,loadVrmMotion,previewModelFile,releaseAsset}=await import("./AnimationAsset");
        dispose=releaseAsset;
        for(const actor of state.actors){
          const files=project.assets.find(a=>a.id==="actor-"+actor.id&&a.kind==="model")?.files;
          const models=files?.filter(file=>previewModelFile.test(file.name));
          if(!files||models?.length!==1)throw Error("Missing source model for "+actor.name+".");
          const asset=await loadPreviewAsset(models[0],files.filter(f=>f!==models[0]),actor.id);
          const motionFiles:File[]=[];
          const {motionCount,...data}=actor;
          stagedActors.push({item:{...data,asset},files,asset,motionFiles});
          if(request!==modelGeneration.current)return;
          for(let i=0;i<(motionCount??0);i++){
            const bundle=project.assets.find(a=>a.id==="actor-"+actor.id+"-motion-"+i&&a.kind==="motion")?.files;
            if(!asset.vrm||bundle?.length!==1)throw Error("Missing VRMA motion for "+actor.name+".");
            const imported=await loadVrmMotion(bundle[0],asset.vrm);
            if(request!==modelGeneration.current)return;
            asset.clips.push(...imported);
            motionFiles.push(bundle[0]);
          }
          if(actor.track?.strips)validateActorStripSources(actor.track.strips,asset.clips);
          else if(actor.track&&(!(asset.clips[actor.track.clip]?.duration>0)||
              (actor.track.blend&&!(asset.clips[actor.track.blend.clip]?.duration>0))))
            throw Error("The saved clip for "+actor.name+" is missing.");
        }
      }
      loadBaseScene(project.scene,state.reflectionProbe);
      setEnvironment(state.environment);
      const restored=[...state.cameras,...stagedActors.map(a=>a.item)];
      for(const {item,files,asset,motionFiles} of stagedActors){
        if(motionFiles.length)sceneActorMotions.current.set(item.id,motionFiles);
        sceneItemFiles.current.set(item.id,files);
        sceneItemAssets.current.set(item.id,asset);
      }
      setDreiItems(restored);
      actorsMounted=true;
      nextSceneItem.current=Math.max(nextSceneItem.current,...restored.map(c=>c.id));
      setDreiCamera(state.activeCamera);
      setPreviewShotCuts(state.previewCuts);
      if(loaded){
        const asset=loaded;
        setAllShotCuts(Object.fromEntries(state.tracks.map(t=>[asset.id+":"+t.clip,t.cuts])));
        modelFiles.current=files??[];
        motionFile.current=motion?.[0]??null;
        setExtraClips(motions);
        setClip(state.clip);
        setModel(asset);
        loaded=null; // The mounted preview now owns the asset.
        setAnimationOpen(!!(asset.clips.length||motions.length||asset.vrm));
        setSpeed(1);
      }
      push("success","Opened project folder.");
    } catch (e) {
      if (request===modelGeneration.current&&!(e instanceof DOMException&&e.name==="AbortError"))
        showError(e instanceof Error ? e.message : "Could not open the project folder.");
    } finally {
      if(loaded) dispose?.(loaded.scene);
      if(!actorsMounted)for(const {asset} of stagedActors)dispose?.(asset.scene);
    }
  }

  const fileMenu: MenuItem[] = [
    { kind: "item", label: "Open File…", icon: "folder", shortcut: "Ctrl O", onSelect: () => setDialog("open") },
    { kind: "separator" },
    { kind: "item", label: "Open Scene JSON", icon: "layers", onSelect: () => input.current?.click() },
    { kind: "item", label: "Open Project Folder", icon: "folder", disabled: recording || !supportsStudioProjectFolders(), onSelect: () => void openProject() },
    { kind: "item", label: "Save Project Folder", icon: "folder", disabled: recording || !supportsStudioProjectFolders(), onSelect: () => void saveProject() },
    { kind: "item", label: "Open Model…", icon: "cube", onSelect: () => modelInput.current?.click() },
    { kind: "item", label: "Open VRM Avatar…", icon: "user", onSelect: () => vrmInput.current?.click() },
    { kind: "item", label: "Import VRMA Motion…", icon: "film", disabled: !model?.vrm, onSelect: () => motionInput.current?.click() },
    { kind: "separator" },
    { kind: "item", label: "Close Model", icon: "close", disabled: !model, onSelect: closeModel },
    { kind: "separator" },
    { kind: "item", label: video.recording ? "Stop Recording" : "Export Video…", icon: "film", disabled:exportingFrames, onSelect: () => { if (video.recording) video.stop(); else {setProductionPreset(undefined);setDialog("video");} } },
  ];
  const editMenu: MenuItem[] = [
    {kind:"item",label:"Undo Transform",shortcut:"Ctrl Z",disabled:playing || !undoTransforms.current.length,onSelect:()=>transformHistory(false)},
    {kind:"item",label:"Redo Transform",shortcut:"Ctrl Shift Z",disabled:playing || !redoTransforms.current.length,onSelect:()=>transformHistory(true)},
    {kind:"separator"},
    { kind: "item", label: "Preferences", icon: "settings", shortcut: "Ctrl ,", onSelect: () => setDialog("settings") },
  ];
  const framesClip=snapshot.clips[clip];
  const canRenderFrames=canExportFrameSequence()&&!!model&&!!framesClip?.duration;
  const renderMenu: MenuItem[] = [
    { kind: "item", label: "Color management and effects", icon: "sparkles", onSelect: () => setOpenPost(v => !v) },
    { kind: "item", label: video.recording ? "Stop Recording" : "Render Video…", icon: "film",
      disabled:exportingFrames, onSelect: () => { if (video.recording) video.stop(); else {setProductionPreset(undefined);setDialog("video");} } },
    { kind:"item",label:"Export PNG Sequence…",icon:"film",disabled:recording||!canRenderFrames,onSelect:()=>setDialog("frames") },
  ];
  const windowMenu: MenuItem[] = [
    { kind: "item", label: "Outliner and Properties", icon: "sliders", onSelect: () => setInspectorOpen(v => !v) },
    { kind: "item", label: "Animation and Rig", icon: "film", disabled: !model, onSelect: () => setAnimationOpen(v => !v) },
  ];
  const viewportMenu: MenuItem[] = [
    {kind:"heading",label:"Viewport Shading"},
    ...shadingModes.map((mode):MenuItem=>({kind:"item",label:shadingLabel[mode],disabled:recording,
      onSelect:()=>{setAsciiView(false);setShading(mode);}})),
    { kind:"item",label:"Toolbar",shortcut:"T",onSelect:()=>setShowTools(v=>!v) },
    { kind:"item",label:"Properties",shortcut:"N",onSelect:()=>setInspectorOpen(v=>!v) },
    { kind:"item",label:"Toggle Maximize Area",shortcut:"Ctrl Space",onSelect:()=>setMaxViewport(v=>!v) },
    { kind:"item",label:"Camera View",shortcut:"Numpad 0",onSelect:cameraShortcut },
    { kind: "item", label: "Reset view", icon: "home", onSelect: () => { setDreiCamera(null); home(n => n + 1); } },
    { kind: "item", label: viewportOpts.showGrid ? "Hide grid" : "Show grid", icon: "grid",
      onSelect: () => setViewportOpts(v => ({...v,showGrid:!v.showGrid})) },
    { kind: "item", label: viewportOpts.viewCube ? "Use axis gizmo" : "Use view cube",
      onSelect: () => setViewportOpts(v => ({...v,showGizmo:true,viewCube:!v.viewCube})) },
    { kind: "item", label: asciiView ? "Use shaded viewport" : "Use ASCII viewport",
      disabled:recording,onSelect: () => setAsciiView(v => !v) },
    { kind: "heading", label: "Navigation" },
    ...([["orbit","Orbit"],["map","Map navigation"],["trackball","Trackball"],["arcball","Arcball"],["smooth","Smooth camera"],["fly","Fly (WASD)"]] as const).map(([kind,label]): MenuItem => ({
      kind:"item",label: (viewportOpts.navigation ?? "orbit") === kind ? label + " ✓" : label,
      onSelect:() => { setDreiCamera(null); setViewportOpts(v => ({...v,navigation:kind as Navigation})); },
    })),
    { kind:"heading", label:"Diagnostics" },
    { kind:"item", label:viewportOpts.diagnostics === "fps" ? "Hide FPS panel" : "Show FPS panel",
      onSelect:() => setViewportOpts(v => ({...v,diagnostics:v.diagnostics === "fps" ? undefined : "fps"})) },
    { kind:"item", label:viewportOpts.diagnostics === "gpu" ? "Hide GPU stats" : "Show GPU stats",
      onSelect:() => setViewportOpts(v => ({...v,diagnostics:v.diagnostics === "gpu" ? undefined : "gpu"})) },
    { kind:"item", label:viewportOpts.adaptiveEvents ? "Disable adaptive picking" : "Enable adaptive picking",
      onSelect:() => setViewportOpts(v => ({...v,adaptiveEvents:!v.adaptiveEvents})) },
  ];
  const addMenu: MenuItem[] = [
    { kind: "item", label: "Import model into scene", icon: "upload", onSelect: () => sceneImportInput.current?.click() },
    { kind: "separator" },
    { kind: "item", label: "Rounded Cube", icon: "cube", onSelect: () => addDreiItem(++nextSceneItem.current, "Rounded cube") },
    { kind: "item", label: "Cloud", icon: "layers", onSelect: () => addDreiItem(++nextSceneItem.current, "Cloud", undefined, {cloud:{color:"#fff6e9",opacity:0.82,density:1.35}}) },
    { kind: "item", label: placingDecal ? "Cancel Decal Placement" : "Decal on Surface", icon: "grid",
      disabled: !!model, onSelect: () => setPlacingDecal(v => !v) },
    { kind: "item", label: "Particle Emitter", icon: "bolt", onSelect: () => addDreiItem(++nextSceneItem.current, "Particle Emitter", undefined, {kind:"emitter",position:[0,0,-1],color:"#ff8a3c"}) },
    ...Object.entries(dreiAddCatalog).flatMap(([group,items]): MenuItem[] => [
      {kind:"heading",label:group},
      ...Object.entries(items).map(([kind,label]): MenuItem => ({
        kind:"item",label,onSelect:() => addDreiKind(kind as DreiKind),
      })),
    ]),
  ];
  function deselectAll() {setActorSelected(null);setDreiSelected(null);setOutlined(-1);}
  function chooseTransform(mode:SceneTool) {setDreiMode(mode);setShowObjectGizmo(true);}
  function cycleSelection(backwards:boolean) {
    const list:{type:"actor"|"added";id:number}[] = [
      ...(!model ? scene.objects.flatMap((o,index)=>o.volume?[]:[{type:"actor" as const,id:index}]) : []),
      ...dreiItems.map(o=>({type:"added" as const,id:o.id})),
    ];
    if (!list.length) return;
    const cursor=list.findIndex(o=>o.type==="actor"?o.id===actorSelected:o.id===dreiSelected);
    const next=list[(cursor+(backwards?-1:1)+list.length)%list.length];
    if(next.type==="actor")selectActor(next.id);else selectDreiObject(next.id);
  }
  const selectMenu:MenuItem[] = [
    {kind:"item",label:"None",shortcut:"Alt A",onSelect:deselectAll},
    {kind:"item",label:"Next Object",onSelect:()=>cycleSelection(false)},
    {kind:"item",label:"Previous Object",onSelect:()=>cycleSelection(true)},
  ];
  function cameraShortcut() {
    if (dreiCamera !== null) {setDreiCamera(null);return;}
    const cameraItem=dreiItems.find(item=>item.visible&&item.id===dreiSelected&&(item.kind==="perspective"||item.kind==="orthographic"))
      ?? dreiItems.find(item=>item.visible&&(item.kind==="perspective"||item.kind==="orthographic"));
    if(cameraItem)setDreiCamera(cameraItem.id);
  }
  useEffect(()=>{
    const onKey=(e:KeyboardEvent)=>{
      if(e.defaultPrevented||isEditingField(e.target)||dialog||e.repeat)return;
      if((e.ctrlKey||e.metaKey)&&!e.altKey&&e.code==="KeyZ"){e.preventDefault();transformHistory(e.shiftKey);return;}
      if(e.ctrlKey && !e.altKey && e.code==="Space") {e.preventDefault();setMaxViewport(v=>!v);return;}
      if(e.altKey && !e.ctrlKey && e.code==="KeyA") {e.preventDefault();deselectAll();return;}
      if(e.ctrlKey||e.altKey||e.metaKey||e.shiftKey)return;
      if(e.code==="F3"){e.preventDefault();setDialog("commands");}
      else if(e.code==="KeyT"){e.preventDefault();setShowTools(v=>!v);}
      else if(e.code==="KeyN"){e.preventDefault();setInspectorOpen(v=>!v);}
      else if(e.code==="Numpad0"){e.preventDefault();cameraShortcut();}
      else if(e.code==="Space" && !(e.target instanceof HTMLButtonElement)){e.preventDefault();play(v=>!v);}
      else if(e.code==="Home"){e.preventDefault();setDreiCamera(null);home(v=>v+1);}
      else if(e.code==="Delete" && dreiSelected!==null){e.preventDefault();removeDreiItem(dreiSelected);}
    };
    window.addEventListener("keydown",onKey);
    return ()=>window.removeEventListener("keydown",onKey);
  });
  const objectMenu: MenuItem[] = [
    ...(["translate","rotate","scale"] as const).map((mode): MenuItem => ({
      kind: "item", label: mode === "translate" ? "Move" : mode === "rotate" ? "Rotate" : "Scale", icon: "cube",
      shortcut:mode === "translate" ? "G" : mode === "rotate" ? "R" : "S",
      disabled: !actorEditable && !dreiItems.some(item => item.id === dreiSelected && item.visible && !item.decal), onSelect: () => chooseTransform(mode),
    })),
    { kind: "item", label: "Delete Added Object", icon: "trash", shortcut:"Delete", disabled: dreiSelected === null,
      onSelect: () => { if (dreiSelected !== null) removeDreiItem(dreiSelected); } },
  ];
  const helpMenu: MenuItem[] = [
    { kind: "item", label: "Keyboard & Controls", icon: "keyboard", onSelect: () => setDialog("shortcuts") },
    { kind: "item", label: "Studio Settings", icon: "settings", shortcut: "Ctrl ,", onSelect: () => setDialog("settings") },
  ];

  const appMenus: {label:string;items:MenuItem[]}[] = [{ label:"File",items:fileMenu },{ label:"Edit",items:editMenu },{ label:"Render",items:renderMenu },
    { label:"Production",items:[{kind:"item",label:"Production Studio",icon:"film",disabled:recording,onSelect:()=>setDialog("production")}] },
    { label:"Window",items:windowMenu },{ label:"Help",items:helpMenu }];
  const viewMenus = [{label:"View",items:viewportMenu},{label:"Select",items:selectMenu},{label:"Add",items:addMenu},{label:"Object",items:objectMenu}];
  function switchWorkspace(next:typeof workspace) {
    setWorkspace(next);
    setMaxViewport(false);
    setOpenPost(next==="Rendering");
    setAnimationOpen(next==="Animation" && !!model);
    setInspectorOpen(true);
    setPropertiesTab(next==="Rendering"?"world":"object");
    setShowTools(next==="Layout"||next==="Modeling");
    if(next==="Modeling")setShowObjectGizmo(true);
  }

  return (
    <main className={maxViewport ? "blender-layout blender-layout--max" : "blender-layout"}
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
      <input type="file" ref={actorMotionInput} aria-label="Scene actor VRMA file" hidden accept=".vrma"
        onChange={event=>{
          const file=event.currentTarget.files?.[0],id=pendingActorMotionId.current;
          pendingActorMotionId.current=null;event.currentTarget.value="";
          if(file&&id!==null&&!recording)void importActorMotion(id,file);
        }} />
      <input type="file" ref={mediaInput} aria-label="Import Drei media into scene" hidden onChange={event => {
        const file = event.currentTarget.files?.[0], kind = pendingDreiMedia.current;
        event.currentTarget.value = ""; pendingDreiMedia.current = null;
        if (kind && file) addDreiKind(kind,file);
      }} />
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
          <MenuBar menus={appMenus} />
          <div className="blender-workspaces" aria-label="Workspaces">
            {(["Layout","Modeling","Animation","Rendering"] as const).map(name=>
              <button key={name} className="blender-workspace-tab" aria-pressed={workspace===name} onClick={()=>switchWorkspace(name)}>{name}</button>)}
          </div>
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

        <nav className="ui-toolbar blender-viewport-header" aria-label="3D viewport header">
          <span className="viewport-mode"><Icon name="cube" small /> Object Mode</span>
          <MenuBar menus={viewMenus} />
          <div className="viewport-spacer" />
          <div className="viewport-shading" role="group" aria-label="Viewport Shading">
            {shadingModes.map((mode,i)=><button key={mode} type="button" aria-label={shadingLabel[mode]}
              title={"Viewport Shading: "+shadingLabel[mode]} disabled={recording} aria-pressed={!asciiView&&shading===mode}
              onClick={()=>{setAsciiView(false);setShading(mode);}}>
              <svg width="15" height="15" viewBox="0 0 16 16" aria-hidden="true">
                <circle cx="8" cy="8" r="6" fill={i===1?"currentColor":"none"} stroke="currentColor"/>
                {i===0?<><ellipse cx="8" cy="8" rx="3" ry="6" fill="none" stroke="currentColor"/><path d="M2 8h12M4 4h8M4 12h8" stroke="currentColor"/></>:
                  i>1?<path d="M8 2a6 6 0 0 0 0 12Z" fill="currentColor"/>:null}
                {i===3&&<path d="m10 4 2 2-1 2-2-2Z" fill="currentColor"/>}
              </svg>
            </button>)}
          </div>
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
          </div>
        </nav>
      </header>

      <div className={inspectorOpen ? "studio-workspace studio-workspace--inspector" : "studio-workspace"}>
      <section className={placingDecal ? "ui-viewport blender-decal-mode" : "ui-viewport"} aria-label="3D viewport">
        {showTools && <div className="viewport-tools" aria-label="Viewport tools">
          <button aria-label="Select tool" title="Select" aria-pressed={!showObjectGizmo} onClick={()=>setShowObjectGizmo(false)}><Icon name="cursor" /></button>
          {(["translate","rotate","scale"] as const).map(mode=>{
            const label=mode==="translate"?"Move":mode==="rotate"?"Rotate":"Scale";
            return <button key={mode} aria-label={label+" tool"} title={label+" ("+({translate:"G",rotate:"R",scale:"S"}[mode])+")"}
              aria-pressed={showObjectGizmo && dreiMode===mode} onClick={()=>chooseTransform(mode)}>
              <Icon name={mode==="translate"?"move":mode} /></button>;
          })}
          <button aria-label="Toggle camera view" title="Camera View (Numpad 0)" onClick={cameraShortcut}><Icon name="camera" /></button>
          <button aria-label="Toggle viewport grid" title="Toggle viewport grid" aria-pressed={viewportOpts.showGrid}
            onClick={()=>setViewportOpts(v=>({...v,showGrid:!v.showGrid}))}><Icon name="grid" /></button>
        </div>}
        <div className="viewport-label">{dreiCamera !== null ? "Camera View" : "User Perspective"}
          {(pickedActor?.name ?? dreiItems.find(x=>x.id===dreiSelected)?.name) && <><br />{pickedActor?.name ?? dreiItems.find(x=>x.id===dreiSelected)?.name}</>}
        </div>
        {placingDecal && <div className="blender-tool-hint" role="status">Click a scene mesh to place the decal. Esc to cancel.</div>}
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
        <Canvas onCreated={({gl})=>{renderSurface.current=gl.domElement;}} shadows={engineRenderer.shadows && (!model || shadowMode !== "off") ? (shadowSoftness > 0 ? {type:PCFShadowMap} : true) : false} dpr={renderScale || [1, engineRenderer.dpr]} camera={{ near: 0.03, far: 3000 }}>
          {model && !playing && shadowMode === "cached" &&
            <BakeShadows key={model.id + ":" + revision + ":" + clip} />}
          <StageLight settings={previewLighting} shadowRadius={Math.max(1,shadowSoftness)} skyActive={outdoor} hemi={hemi} beam={beam}
            rays={browser.godRays && post?.enabled !== false} setSun={setSun} />
          {outdoor && <OutdoorSky settings={scene.lighting} withClouds={clouds} />}
          <DreiViewport reset={camera} shot={model ? undefined : scene.shot_camera} model={!!model} options={{...viewportOpts,showGrid:!exportGuides&&viewportOpts.showGrid,showGizmo:!asciiView&&!exportGuides&&viewportOpts.showGizmo}} cameraLocked={activeViewCamera !== null} />
          {(() => {
            const needsSelection = renderedViewport && !model && (browser.outline || browser.selectiveBloom) && post?.enabled !== false;
            const sceneContent = (
              <>
                <Suspense fallback={model ? null : <PlainScene scene={scene} outlined={outlined} />}>
                  {model ? <ModelBoundary key={model.id} report={showError}>
                    <AnimatedModel asset={model} extraClips={extraClips} clip={clip} playing={playing&&!exportingFrames} speed={speed} loop={loop}
                      showRig={showRig&&!exportGuides} revision={revision} publish={setSnapshot} setPlaying={play} controlsRef={controlsRef} />
                  </ModelBoundary> : <Physics key={revision} paused={!playing || enginePhysics.paused} debug={enginePhysics.debug} timeStep={1 / 60} gravity={[0, enginePhysics.gravityY, 0]}>
                    <TrackSimulation clock={simulationClock} />
                    {worldProbe && !customEnvironment && <WorldReflectionProbe settings={worldProbe} revision={worldProbeBake}
                      paused={renderedViewport && !playing && !recording} onStatus={setWorldProbeStatus} />}
                    {scene.objects.map((o,index) => {
                      const editable = actorEditable && actorSelected === index && !placingDecal && !exportGuides;
                      const body = <Body key={index} object={o} actorKey={index} pick={() => selectActor(index)}
                        showGizmo={showObjectGizmo} tool={editable ? dreiMode : undefined} edit={editable ? value => changeActor(index,value) : undefined} />;
                      return needsSelection ? <Select key={index} enabled={index === outlined}>{body}</Select> : body;
                    })}
                    {(contactShadows || (floorContacts && engineRenderer.shadows && !playing && renderedViewport && !studio)) && <GroundContactShadows key={revision} scene={scene} options={floorContacts ? {...defaultEnvironmentOptions.contact, opacity:.30, far:.75} : undefined} />}
                  </Physics>}
                </Suspense>
                {asciiView ? <AsciiRenderer color bgColor="#121820" resolution={0.12} /> : shading !== "rendered" ?
                  <WorkbenchRender mode={shading} lighting={previewLighting} /> : <Suspense fallback={<DirectSceneRender lighting={previewLighting} />}>
                  <ScenePostEffects lighting={previewLighting} displayTone={previewLighting.tone_mapping !== "none"}
                    browser={model ? {...browser, outline:false, selectiveBloom:false} : browser} lut={lut} overlay={overlay} sun={sun} lights={lights}
                    hasSelection={!model && outlined >= 0} pulse={pulse} screenReflection={!model ? screenReflection : null} temporalScene={temporalScene} />
                </Suspense>}
              </>
            );
            return needsSelection ? <Selection enabled>{sceneContent}</Selection> : sceneContent;
          })()}
          {placingDecal && !model && <PlaceSceneDecal place={placeDecal} />}
          {dreiItems.map(item => <ModelBoundary key={item.id} report={() => {
            setDreiCamera(id => id === item.id ? null : id);
            showError("Could not render " + item.name + ". Other scene objects are unchanged.");
          }}><SceneImportObject item={item} cameraActive={activeViewCamera === item.id} actorTime={()=>model?(controlsRef.current?.time()??0):simulationClock.current/60} selected={!exportGuides && activeViewCamera === null && dreiSelected === item.id} hideGuides={exportGuides}
            mode={dreiMode} showGizmo={showObjectGizmo} select={() => { if (placingDecal || performance.now() - lastDecalPlacement.current < 160) return; selectDreiObject(item.id); }}
            update={patch => patchDreiItem(item.id, patch)} /></ModelBoundary>)}
          {studio && !model && <StudioShadows key={revision} scene={scene} />}
          {!model && reflection && <LocalReflection request={reflection} onStatus={setReflectionStatus} />}
          <RenderedFrameObserver clock={frameClock} />
          <SequenceFramePass step={pngSequence.step} enabled={exportingFrames&&!playing&&renderedViewport&&exportGuides} />
        </Canvas>
        {dragActive && <div className="ui-drag-overlay" aria-hidden="true">
          <div className="ui-drag-overlay__frame">
            <Icon name="upload" />
            <strong>Drop to import</strong>
            <small>Scene JSON · GLB / glTF / FBX / VRM · VRMA motion</small>
          </div>
        </div>}
            </section>
      {inspectorOpen && <aside className="blender-right" aria-label="Outliner and Properties">
        <section className="blender-outliner" aria-label="Outliner">
          <div className="studio-inspector__head"><Icon name="layers" small /><b>Outliner</b>
            <label className="outliner-search"><Icon name="search" small /><input aria-label="Search Outliner" placeholder="Search" value={outlinerSearch} onChange={e=>setOutlinerSearch(e.currentTarget.value)} /></label>
          </div>
          <div className="blender-outliner__tree">
            <details open><summary>{model?.name ?? scene.name}</summary>
              {dreiItems.filter(o=>o.name.toLowerCase().includes(outlinerSearch.trim().toLowerCase())).map(item => <button key={item.id} className="blender-outliner__row"
                aria-pressed={dreiSelected === item.id} onClick={() => selectDreiObject(item.id)}>
                <Icon name={item.kind === "emitter" ? "bolt" : item.cloud ? "layers" : item.decal ? "grid" : "cube"} small />{item.name}{!item.visible && " (hidden)"}
              </button>)}
              {!model && scene.objects.map((actor,index) => !actor.name.toLowerCase().includes(outlinerSearch.trim().toLowerCase()) ? null : <button key={index} className="blender-outliner__row"
                aria-pressed={actorSelected === index}
                onClick={() => selectActor(index)}><Icon name="cube" small />{actor.name}</button>)}
            </details>
          </div>
        </section>
        <section className="studio-inspector" aria-label="Properties">
        <div className="studio-inspector__head"><span>{propertiesTab === "object" ? "Object Properties" : "World Settings"}</span>
          <button className="icon-btn" onClick={() => setInspectorOpen(false)} title="Close inspector"><Icon name="close" small /></button></div>
        <div className="properties-editor">
          <div className="property-tabs" aria-label="Property category">
            <button aria-label="Object Properties" title="Object Properties" aria-pressed={propertiesTab === "object"} onClick={() => setPropertiesTab("object")}><Icon name="cube" small /></button>
            <button aria-label="World Settings" title="World Settings" aria-pressed={propertiesTab === "world"} onClick={() => setPropertiesTab("world")}><Icon name="globe" small /></button>
          </div>
          <div className="studio-inspector__body">
          {propertiesTab === "object" && pickedActor && actorSelected !== null && <section className="drei-scene-panel" aria-label="Scene object">
            <b>{pickedActor.name}</b>
            <small>{playing ? "Stop playback to edit this object's transform." : pickedActor.volume ? "Scene volume" : "Drag a viewport handle, or enter exact values."}</small>
            <select aria-label="Object transform tool" value={dreiMode} onChange={e=>chooseTransform(e.currentTarget.value as SceneTool)} disabled={!actorEditable}>
              <option value="translate">Move</option><option value="rotate">Rotate</option><option value="scale">Scale</option>
            </select>
            <TransformFields dimensions disabled={!actorEditable} transform={actorTransform(pickedActor)}
              onCommit={value=>changeActor(actorSelected,value)} />
          </section>}
          {propertiesTab === "object" && !pickedActor && dreiSelected === null &&
            <section className="drei-scene-panel"><small>Select an object in the Outliner or viewport.</small></section>}
          {propertiesTab === "object" && dreiSelected !== null && dreiItems.length > 0 && <DreiScenePanel items={dreiItems} selected={dreiSelected}
            mode={dreiMode} onMode={chooseTransform} onSelect={selectDreiObject} onPatch={patchDreiItem} onRemove={removeDreiItem} activeCamera={activeViewCamera} viewCamera={id=>{setPreviewShotCuts(false);setDreiCamera(id);}} capture={item => void captureDreiMedia(item)}
            locked={recording} importActorMotion={id=>{if(recording)return;pendingActorMotionId.current=id;actorMotionInput.current?.click();}} />}
          {propertiesTab === "object" && !model && (pickedActor || dreiSelected !== null || reflection) && <section className="drei-scene-panel" aria-label="Local surface reflection">
            <b>Local Surface Reflection</b>
            <small>Capture nearby objects and surfaces for the selected material. Preview and video only; not saved with the project.</small>
            <button disabled={!renderedViewport || playing || (!pickedActor && dreiSelected === null)} onClick={() => {
              const target = actorSelected !== null ? {kind:"actor" as const,id:actorSelected} :
                dreiSelected !== null ? {kind:"item" as const,id:dreiSelected} : null;
              if (!target) return;
              setReflectionStatus("Capturing reflections...");
              setReflection(current => ({target,capture:(current?.capture ?? 0)+1}));
            }}>Bake Local Reflection</button>
            {reflection && <button onClick={() => {setReflection(null);setReflectionStatus("");}}>Clear Local Reflection</button>}
            {reflectionStatus && <small role="status">{reflectionStatus}</small>}
          </section>}
          {propertiesTab === "object" && !model && (pickedActor || dreiSelected !== null || screenReflection) &&
            <section className="drei-scene-panel" aria-label="Experimental screen-space reflection">
              <b>Screen-Space Reflection (Experimental)</b>
              <button disabled={!renderedViewport || !(pickedActor && !pickedActor.volume || dreiSelected !== null)} onClick={() => {
                if (actorSelected !== null) setScreenReflection({kind:"actor",id:actorSelected});
                else if (dreiSelected !== null) setScreenReflection({kind:"item",id:dreiSelected});
              }}>Use Selected Mesh for SSR</button>
              {screenReflection && <button onClick={() => setScreenReflection(null)}>Disable SSR</button>}
              <small>One opaque PBR object in perspective Rendered view. Uses the existing reflection (if any) where screen tracing misses. Preview setting is not saved.</small>
            </section>}
          {propertiesTab === "world" && !model && <section className="drei-scene-panel" aria-label="World Reflection Probe">
            <b>World Reflection Probe</b>
            <small>One static 360° capture for PBR materials without their own environment map. No per-frame capture.</small>
            <label><input type="checkbox" checked={!!worldProbe} onChange={e => {
              setWorldProbe(e.currentTarget.checked ? defaultReflectionProbe : null);
              setWorldProbeStatus(e.currentTarget.checked ? "Waiting to capture in paused Rendered view..." : "");
              setWorldProbeBake(n => n + 1);
            }} /> Enable world reflection probe</label>
            {worldProbe && <>
              {(["X", "Y", "Z"] as const).map((axis, i) => <label key={axis}>Probe {axis}
                <input aria-label={"Probe " + axis} type="number" min="-1000" max="1000" step="0.25"
                  value={worldProbe.position[i]} onChange={e => {
                    const v = e.currentTarget.valueAsNumber;
                    if (!Number.isFinite(v)) return;
                    setWorldProbe(current => current && ({...current, position: current.position.map((x,j) =>
                      j === i ? Math.max(-1000, Math.min(1000, v)) : x) as ReflectionProbeSettings["position"]}));
                    setWorldProbeStatus("Probe moved. Re-bake to apply.");
                  }} /></label>)}
              <label>Resolution <select aria-label="Probe resolution" value={worldProbe.resolution} onChange={e => {
                const resolution = Number(e.currentTarget.value) as ReflectionProbeSettings["resolution"];
                setWorldProbe(current => current && ({...current, resolution}));
                setWorldProbeStatus("Resolution changed. Re-bake to apply.");
              }}><option value={64}>64 px</option><option value={128}>128 px</option><option value={256}>256 px</option></select></label>
              <label>Strength <input aria-label="Probe strength" type="range" min="0" max="2" step="0.05" value={worldProbe.strength}
                onChange={e => {const strength = e.currentTarget.valueAsNumber; setWorldProbe(current => current && ({...current,strength}));}} /> {worldProbe.strength}</label>
              <button disabled={!renderedViewport || playing || recording || customEnvironment} onClick={() => {
                setWorldProbeStatus("Capturing world reflections...");
                setWorldProbeBake(n => n + 1);
              }}>Bake World Reflection</button>
              <small role="status">{customEnvironment ? "Hide the Environment or HDRI in the Outliner to use the world probe." : worldProbeStatus}</small>
              <small>File → Save Scene + Probe Folder saves the base scene and probe settings, not added items or viewport overrides.</small>
            </>}
          </section>}
          {propertiesTab === "world" && <section className="drei-scene-panel" aria-label="Shadow Quality">
            <b>Shadow Quality</b>
            <label>Sun shadow softness <input aria-label="Sun shadow softness" type="range" min="0" max="8" step="1" value={shadowSoftness} onChange={e=>setShadowSoftness(Number(e.currentTarget.value))} /> {shadowSoftness === 0 ? "Default" : shadowSoftness}</label>
            <label><input type="checkbox" checked={floorContacts} onChange={e=>setFloorContacts(e.currentTarget.checked)} /> Floor contact shadows</label>
            <small>Contact shadows apply to wide, flat floors in paused scenes. These preview settings are not saved with the project.</small>
          </section>}
          {propertiesTab === "world" && <EngineInspector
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
          />}
          </div>
        </div>
        </section>
      </aside>}
      </div>

        {!!model&&!!framesClip?.duration&&dreiItems.some(item=>item.track?.strips)&&
          <ActorStripLane items={dreiItems} duration={framesClip.duration} time={snapshot.time}
            locked={recording} selected={dreiSelected} seek={(id,t)=>{
              selectDreiObject(id);controlsRef.current?.seek(t);
            }} />}
        {!!model&&!!framesClip?.duration&&<ShotCutEditor time={snapshot.time} duration={framesClip.duration}
          cameras={availableShotCameras} cuts={shotCuts} preview={previewShotCuts} setPreview={setPreviewShotCuts} locked={recording}
          onAdd={cut=>setAllShotCuts(all=>({...all,[cutKey]:putShotCut(all[cutKey]??[],cut)}))}
          onRemove={frame=>setAllShotCuts(all=>({...all,[cutKey]:(all[cutKey]??[]).filter(c=>c.frame!==frame)}))}
          seek={t=>controlsRef.current?.seek(t)} />}
      <div className="blender-transport" aria-label="Playback">
        <span>{model ? "Animation" : "Simulation"}</span>
          <div className="ui-tool-group">
            <button className="primary" onClick={() => play(!playing)}>
              <Icon name={playing ? "pause" : "play"} small />{playing ? "Pause" : "Play"}
            </button>
            <button onClick={stop}><Icon name="stop" small />Stop</button>
            {model && <button className="danger" onClick={closeModel}><Icon name="close" small />Close Model</button>}
            <button onClick={() => home(n => n + 1)}><Icon name="home" small />Home</button>
          </div>
        <EditorTimeline playing={playing} clock={simulationClock} revision={revision}
          animation={!!model} duration={snapshot.clips[clip]?.duration ?? 0} time={snapshot.time}
          seek={t=>controlsRef.current?.seek(t)} />
      </div>

<footer className="ui-status">
        {video.recording && <button className="recording-indicator" onClick={video.stop}>● Stop recording · {video.elapsed}s</button>}
        {pngSequence.progress && <button className="recording-indicator" onClick={pngSequence.stop}>Stop PNG export · {pngSequence.progress.done}/{pngSequence.progress.total}</button>}
        <span className="ui-status__live"><i className={`ui-status__dot${playing ? " is-playing" : ""}`} />
          {playing ? "Playing" : "Ready"} · {model ? "Imported model" : (scene.objects.length + dreiItems.length) + " objects"}</span>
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
      <ProductionStudio open={dialog==="production"} close={()=>setDialog(null)}
        sceneName={model?.name ?? scene.name} hasAvatar={!!model?.vrm}
        rig={()=>{setDialog(null);if(model?.vrm){switchWorkspace("Animation");setShowRig(true);}else vrmInput.current?.click();}}
        importProp={()=>{setDialog(null);sceneImportInput.current?.click();}}
        addSet={()=>{
          if(dreiItems.some(item=>item.name==="Production Floor")){push("info","This scene already has the production starter set.");return;}
          addDreiItem(++nextSceneItem.current,"Production Floor",undefined,{kind:"box",position:[0,-.14,0],scale:[12,.2,10],color:"#455359"});
          addDreiItem(++nextSceneItem.current,"Production Backdrop",undefined,{kind:"box",position:[0,2.3,-4.5],scale:[12,4.7,.15],color:"#354347"});
          addDreiItem(++nextSceneItem.current,"Production Key",undefined,{kind:"spot",position:[-3,6,4],strength:12,color:"#ffe1b3"});
          addDreiItem(++nextSceneItem.current,"Production Camera",undefined,{kind:"perspective",position:[6,3.4,9],rotation:[-.24,.56,0],strength:45});
          setDialog(null);push("success","Added an editable floor, backdrop, key light and camera.");
        }}
        render={(profile,duration,audio)=>{const {aspect,bitrate,fps}=profiles[profile];setProductionPreset({aspect,bitrate,fps,duration,audio});setDialog("video");}}/>
      <FrameSequenceDialog open={dialog==="frames"} close={()=>setDialog(null)}
        duration={framesClip?.duration??0} clipName={framesClip?.name??"No clip selected"} hasCuts={!!shotCuts.length}
        start={(range,useCuts)=>{
          if(!framesClip||!controlsRef.current||recording)return;
          const source=frameSource.current;
          void pngSequence.start(range,framesClip,t=>{
            if(!controlsRef.current||frameSource.current.asset!==source.asset||frameSource.current.clip!==source.clip)
              throw Error("The selected clip changed during export.");
            controlsRef.current.seek(t,false);
          },useCuts?{
            fps:shotFramesPerSecond,
            cuts:shotCuts.map(cut=>({...cut,cameraName:availableShotCameras.find(c=>c.id===cut.cameraId)!.name})),
            choose:seconds=>{
              const id=shotCameraAt(shotCuts,seconds);
              setExportShotCamera(id);
              return id;
            },
          }:undefined);
        }} />
      <VideoExportDialog open={dialog==="video"} preset={productionPreset} close={()=>setDialog(null)} start={opts=>void video.start(opts)} />
      {dialog==="commands" && <CommandSearch onClose={()=>setDialog(null)} menus={[...appMenus,...viewMenus]} />}
      <ShortcutsModal open={dialog === "shortcuts"} onClose={() => setDialog(null)} />
      <SettingsModal open={dialog === "settings"} onClose={() => setDialog(null)}
        theme={theme} setTheme={setTheme} renderScale={renderScale} setRenderScale={setRenderScale}
        shadowMode={shadowMode} setShadowMode={setShadowMode} environment={environment}
        setEnvironment={v => setEnvironment(v as typeof environment)} />
      <ToastStack toasts={toasts} onDismiss={dismiss} />
    </main>
  );
}

createRoot(document.getElementById("root")!).render(<Preview />);
