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
import { DreiViewport } from "./DreiViewport";
import { fractureGeometry } from "./FractureMesh";
import { ScenePostEffects, defaultBrowserEffects, type BrowserEffects } from "./PostEffects";
import { Select, Selection } from "@react-three/postprocessing";
import { parsePreviewLut, type PreviewLut } from "./PreviewLut";
import { PostPanel, type DisplayOverrides, type PostOverrides } from "./PostPanel";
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

function Body({ object }: { object: SceneObject }) {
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
  const contact = { friction: object.friction, restitution: object.restitution };
  if (object.volume) {
    if (object.volume.kind !== "blocking") return null;
    return <RigidBody type="fixed" position={object.position} rotation={[rx,ry,rz]} colliders={false}>
      <CuboidCollider args={[x / 2,y / 2,z / 2]} {...contact} />
    </RigidBody>;
  }
  return (
    <RigidBody
      type={object.dynamic ? "dynamic" : "fixed"}
      position={object.position}
      rotation={[rx, ry, rz]}
      ccd={object.dynamic}
      colliders={false}
    >
      {object.collision_shape === "box_bounds" && sign
        ? <CuboidCollider args={[x / 4, y / 4, z / 4]} position={[sign * x / 16, y / 16, z / 16]} {...contact} />
        : object.collision_shape === "box_bounds"
        ? <CuboidCollider args={[x / 2, y / 2, z / 2]} {...contact} />
        : shard
        ? <ConvexHullCollider args={[shard.hull]} {...contact} />
        : sphere ? <BallCollider args={[x / 2]} {...contact} />
        : <CuboidCollider args={[x / 2, y / 2, z / 2]} {...contact} />}
      <mesh castShadow receiveShadow name={object.name}>
        {shard
          ? <primitive object={shard.geometry} attach="geometry" />
          : sphere ? <sphereGeometry args={[x / 2, 48, 32]} />
          : <boxGeometry args={object.size} />}
        <meshStandardMaterial attach={fracture ? "material-0" : "material"} color={color} roughness={mat?.roughness ?? 0.46}
          metalness={mat?.metallic ?? 0} emissive={mat ? new Color().setRGB(...mat.emission) : undefined} />
        {cutColor && <meshStandardMaterial attach="material-1" color={cutColor} roughness={.85} />}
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
  const [error, showError] = useState("");
  const input = useRef<HTMLInputElement>(null);
  const modelInput = useRef<HTMLInputElement>(null);
  const [model, setModel] = useState<PreviewAsset | null>(null);
  const [shadowMode, setShadowMode] = useState<"live" | "cached" | "off">("cached");
  const [snapshot, setSnapshot] = useState<AnimationSnapshot>({clips:[],bones:[],ik:[],time:0});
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
  const post = Object.keys(overrides).length ? { ...scene.lighting?.post, ...overrides } : scene.lighting?.post;
  const hasDisplayOverride = Object.keys(display).length > 0;
  const previewLighting = useMemo(() => !hasDisplayOverride && post === scene.lighting?.post
    ? scene.lighting : { ...scene.lighting, ...display, post }, [display, hasDisplayOverride, post, scene.lighting]);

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
    setSnapshot({clips:[],bones:[],ik:[],time:0});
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
        setSnapshot({clips:[],bones:[],ik:[],time:0});setExtraClips([]);setClip(0);setVfxLab(false);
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

  return (
    <main
      onDragOver={(event) => event.preventDefault()}
      onDrop={(event) => {
        event.preventDefault();
        void open(Array.from(event.dataTransfer.files));
      }}
    >
      <header>
        <div className="brand">
          <svg viewBox="0 0 28 30" width="29" height="30" aria-hidden="true">
            <path d="M14 1 27 8 14 15 1 8Z" fill="#56e0b9"/>
            <path d="M1 11 12.5 17V29L1 22.5Z" fill="#248f7d"/>
            <path d="M27 11 15.5 17V29L27 22.5Z" fill="#34c0a3"/>
          </svg>
          R3F <span>ENGINE</span>
        </div>
        <strong>{model?.name ?? scene.name}</strong>
        {(scene.blueprints || scene.objects.some((o) => o.volume && o.volume.kind !== "blocking")) && <small>Blueprints and volume effects run in the native editor only.</small>}
        {!model && scene.objects.some(o=>o.fracture_bond) && <small>Fracture bonds are native-only. This preview simulates loose chunks.</small>}
        <nav>
          <input type="file" ref={input} hidden accept=".json" onChange={(event) => {
            const file = event.currentTarget.files?.[0];
            if (file) void open([file]);
            event.currentTarget.value = "";
          }} />
          <button onClick={() => input.current?.click()}>Open scene</button>
          <input type="file" ref={modelInput} aria-label="Local GLB file" hidden multiple
            accept=".glb,.gltf,.fbx,.vrm,.bin,.png,.jpg,.jpeg,.webp,.avif,.bmp,.tga"
            onChange={event=>{void open(Array.from(event.currentTarget.files ?? []));event.currentTarget.value="";}} />
          <button onClick={() => modelInput.current?.click()}>Open Model</button>
          {model && <>
            <select aria-label="Shadow maps" value={shadowMode}
              title="Cached maps reuse the last static shadow; animated playback switches back to live updates."
              onChange={e => setShadowMode(e.currentTarget.value as typeof shadowMode)}>
              <option value="cached">{playing && shadowMode === "cached" ? "Cached (live during playback)" : "Cached shadow maps"}</option>
              <option value="live">Live shadow maps</option>
              <option value="off">Shadows off</option>
            </select>
            <button onClick={()=>setAnimationOpen(!animationOpen)} aria-expanded={animationOpen}>Animation &amp; Rig</button>
            <button onClick={closeModel}>Close Model</button>
          </>}
          <button onClick={() => home((n) => n + 1)}>Home</button>
          <button onClick={() => setOpenPost(!openPost)} aria-expanded={openPost}>Post Effects</button>
          <button className="play" onClick={() => play(!playing)}>{playing ? "Pause" : "Play"}</button>
          <button onClick={stop}>Stop</button>
          {!model && <button aria-pressed={vfxLab} onClick={() => setVfxLab(on => !on)}
            title="Experimental Composer Suite GPU particles (preview only)">VFX Lab</button>}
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
            onChange={e=>setRenderScale(Number(e.currentTarget.value))}>
            <option value={0}>Auto Scale</option><option value={0.75}>75% Scale</option>
            <option value={1}>100% Scale</option><option value={1.5}>150% Scale</option>
          </select>
        </nav>
      </header>
      {error && <aside role="alert">{error} <button onClick={() => showError("")}>Dismiss</button></aside>}
      <section aria-label="3D viewport">
        {model && animationOpen && <AnimationPanel snapshot={snapshot} clip={clip} playing={playing} speed={speed} loop={loop}
          showRig={showRig} setClip={setClip} setPlaying={play} setSpeed={setSpeed} setLoop={setLoop} setShowRig={setShowRig}
          seek={t=>controlsRef.current?.seek(t)} pose={(name,axis,degrees)=>controlsRef.current?.pose(name,axis,degrees)}
          resetPose={()=>controlsRef.current?.resetPose()} onMotion={model.vrm ? f=>void openMotion(f) : undefined}
          setIK={(name,enabled)=>controlsRef.current?.setIK(name,enabled)}
          moveIK={(name,axis,value)=>controlsRef.current?.moveIK(name,axis,value)}
          swivelIK={(name,degrees)=>controlsRef.current?.swivelIK(name,degrees)}
          onClose={()=>setAnimationOpen(false)} />}
        {openPost && <PostPanel scene={scene} post={post} setPost={patch => setOverrides(prev => ({...prev, ...patch}))}
          display={previewLighting ?? {}} setDisplay={patch => setDisplay(prev => ({...prev, ...patch}))}
          browser={browser} setBrowser={setBrowser} outlined={outlined} setOutlined={setOutlined}
          lutName={lutName} openLut={file => void openLut(file)} clearLut={() => { lutRequest.current++; setLut(null); setLutName(""); }}
          actorChoices={!model} overlayName={overlayName} openOverlay={file => void openOverlay(file)} clearOverlay={clearOverlay}
          wave={() => setPulse(n => n + 1)} reset={resetPost} />}
        <Canvas shadows={!model || shadowMode !== "off"} dpr={renderScale || [1, 1.5]} camera={{ near: 0.03, far: 3000 }}>
          {model && !playing && shadowMode === "cached" &&
            <BakeShadows key={model.id + ":" + revision + ":" + clip} />}
          <StageLight settings={previewLighting} skyActive={outdoor} hemi={hemi} beam={beam}
            rays={browser.godRays && post?.enabled !== false} setSun={setSun} />
          {outdoor && <OutdoorSky settings={scene.lighting} withClouds={clouds} />}
          <DreiViewport reset={camera} shot={model ? undefined : scene.shot_camera} model={!!model} />
          <Selection enabled={!model && (browser.outline || browser.selectiveBloom) && post?.enabled !== false}>
          <Suspense fallback={null}>
            {model ? <ModelBoundary key={model.id} report={showError}>
              <AnimatedModel asset={model} extraClips={extraClips} clip={clip} playing={playing} speed={speed} loop={loop}
                showRig={showRig} revision={revision} publish={setSnapshot} setPlaying={play} controlsRef={controlsRef} />
            </ModelBoundary> : <Physics key={revision} paused={!playing} timeStep={1 / 60} gravity={[0, scene.gravity_y ?? -9.81, 0]}>
              {scene.objects.map((o, index) => <Select key={index} enabled={index === outlined}>
                <Body object={o} />
              </Select>)}
              {contactShadows && <GroundContactShadows key={revision} scene={scene} />}
            </Physics>}
          </Suspense>
          <Suspense fallback={null}>
            <ScenePostEffects lighting={previewLighting} displayTone={!!scene.lighting || hasDisplayOverride}
              browser={model ? {...browser, outline:false, selectiveBloom:false} : browser} lut={lut} overlay={overlay} sun={sun} lights={lights}
              hasSelection={!model && outlined >= 0} pulse={pulse} />
          </Suspense>
          </Selection>
          {vfxLab && !model && <Suspense fallback={null}><ComposerVfxLab /></Suspense>}
          {studio && !model && <StudioShadows key={revision} scene={scene} />}
        </Canvas>
      </section>
      <footer>
        <b>{playing ? "Playing" : "Preview"} · {model ? "Imported model" : scene.objects.length + " objects"}</b>
        <span>Drag to orbit · Right drag to pan · Scroll to zoom</span>
        {model
          ? <span>{snapshot.clips.length} clips · {snapshot.bones.length} bones</span>
          : <span>Drop a scene JSON or GLB, glTF, FBX, or VRM here</span>}
      </footer>
    </main>
  );
}

createRoot(document.getElementById("root")!).render(<Preview />);
