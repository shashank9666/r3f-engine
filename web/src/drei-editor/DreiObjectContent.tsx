import * as D from "@react-three/drei";
import { createPortal, useFrame, useThree } from "@react-three/fiber";
import { DefaultLoadingManager } from "three";
import basisJs from "three/examples/jsm/libs/basis/basis_transcoder.js?url";
import basisWasm from "three/examples/jsm/libs/basis/basis_transcoder.wasm?url";
import localFont from "three/examples/fonts/ttf/kenpixel.ttf?url";
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ComponentRef, type ReactNode } from "react";
import { CameraHelper, CatmullRomCurve3, Color, DoubleSide, IcosahedronGeometry, Mesh, Scene, Shape, type Material, Vector2, Vector3, type Camera, type PositionalAudio, type VideoTexture } from "three";
import type { SceneImport } from "./SceneImports";
import font from "three/examples/fonts/helvetiker_regular.typeface.json?url";

const basisPrefix = new URL(import.meta.env.BASE_URL + "__local_basis__/", window.location.href).href;
let mappedBasis = false;
function installBasisAssets() {
  if (mappedBasis) return;
  mappedBasis = true;
  // Resolve only the loader's private sentinel prefix; all other URLs retain
  // their original form. Vite fingerprints both bundled transcoder files.
  DefaultLoadingManager.setURLModifier(url => url === basisPrefix + "basis_transcoder.js" ? basisJs :
    url === basisPrefix + "basis_transcoder.wasm" ? basisWasm : url);
}
const p = (x: number, y: number, z = 0) => new Vector3(x,y,z);
const path = [p(-1.5,0), p(-0.7,1.05,0.3), p(0.1,0.5,-0.2), p(0.7,1), p(1.5,0.15)];
const tubePath = new CatmullRomCurve3(path);
const outline = new Shape();
outline.moveTo(-0.7,-0.6); outline.lineTo(0.7,-0.6); outline.lineTo(0.85,0.08);
outline.lineTo(0,0.85); outline.lineTo(-0.85,0.08); outline.closePath();
const profile = [[0,0],[0.55,0],[0.65,0.2],[0.4,0.55],[0.46,1.03],[0.5,1.1]].map(([x,y]) => new Vector2(x,y));
const ico = new IcosahedronGeometry(1);
const polyVerts = [...ico.attributes.position.array];
const polyFaces = polyVerts.filter((_,i) => i % 3 === 0).map((_,i) => i);
ico.dispose();
const vertices = new Float32Array(Array.from({length:100}, (_,i) => [Math.cos(i * 2.4), i/55-0.9, Math.sin(i*2.4)]).flat());

function KtxPlane({ source }: {source:string}) {
  installBasisAssets();
  return <mesh><planeGeometry args={[2.6,1.65]} /><D.Ktx2 input={source} basisPath={basisPrefix}>{texture =>
    <meshBasicMaterial map={texture as import("three").Texture} side={DoubleSide} transparent />
  }</D.Ktx2></mesh>;
}

function VideoSurface({ texture, visible }: {texture:VideoTexture; visible:boolean}) {
  useEffect(() => {
    const video = texture.image as HTMLVideoElement;
    if (visible) void video.play().catch(() => {});
    return () => video.pause();
  }, [texture,visible]);
  return <meshBasicMaterial map={texture} toneMapped={false} side={DoubleSide} />;
}
function VideoPlane({ source, visible = true, width=2.8, height=1.575 }: {source:string | MediaStream; visible?:boolean;width?:number;height?:number}) {
  return <mesh><planeGeometry args={[width,height]} /><D.VideoTexture src={source} start={false} muted loop>{texture =>
    <VideoSurface texture={texture} visible={visible} />
  }</D.VideoTexture></mesh>;
}

function CameraMonitor({ target }: {target?: number}) {
  const texture = D.useFBO(384,216,{samples:0});
  const plane = useRef<Mesh>(null);
  const frame = useRef(0);
  useFrame(({gl,scene,camera}) => {
    if (!plane.current || !target || ++frame.current % 5 !== 0) return;
    let cam: Camera | undefined;
    scene.traverse(o => { if (o.userData.editorDreiId === target) o.traverse(child => {
      if ("isCamera" in child && child.isCamera) cam = child as Camera;
    }); });
    if (!cam) return;
    const previous = gl.getRenderTarget();
    const visible = plane.current.visible;
    plane.current.visible = false;
    try {
      gl.setRenderTarget(texture);
      gl.clear();
      gl.render(scene,cam);
    } finally { gl.setRenderTarget(previous); plane.current.visible = visible; }
  });
  return <mesh ref={plane}><planeGeometry args={[2.8,1.575]} />
    <meshBasicMaterial side={DoubleSide} map={target ? texture.texture : null} color={target ? "white" : "#18242c"} />
  </mesh>;
}

function SpatialSound({ item }: { item: SceneImport }) {
  const sound = useRef<PositionalAudio>(null);
  useEffect(() => {
    const s = sound.current;
    if (!s) return;
    s.setVolume(item.strength ?? 0.65);
    if (item.playMedia && item.visible) void s.context.resume().then(() => {
      if (sound.current === s && !s.isPlaying && s.buffer) s.play();
    }).catch(() => {});
    return () => { if (s.isPlaying) s.stop(); };
  }, [item.playMedia,item.visible,item.strength]);
  return <><D.PositionalAudio ref={sound} url={item.source!} distance={item.settings?.distance??5} />
    <mesh><octahedronGeometry args={[0.35]} /><meshBasicMaterial color="#ffa366" wireframe /></mesh></>;
}

function EditorCamera({ item, active, hideGuides }: { item: SceneImport; active: boolean; hideGuides?:boolean }) {
  const ref = useRef<Camera>(null!);
  const data=item.cameraData??{};
  D.useHelper(active || hideGuides || data.helper===false ? false : ref, CameraHelper);
  const clips={near:data.near??.1,far:data.far??250,userData:{r3fShotId:item.id}};
  return item.kind === "orthographic"
    ? <D.OrthographicCamera ref={v => { if (v) ref.current = v; }} makeDefault={active} {...clips} zoom={item.strength ?? 46} />
    : <D.PerspectiveCamera ref={v => { if (v) ref.current = v; }} makeDefault={active} {...clips} fov={item.strength ?? 50} zoom={data.zoom??1} filmGauge={data.filmGauge??35} filmOffset={data.filmOffset??0} {...(data.lockAspect ? {manual:true,aspect:data.aspect??16/9} : {})} />;
}

function SceneShadow({ color, strength }: { color: string; strength: number }) {
  return <D.ContactShadows color={color} opacity={strength} blur={2.4} far={4} scale={18} resolution={512} />;
}

/** ProgressiveLightMap temporarily rewrites all mesh materials. Isolate that
 * pass from the actual scene, its grid shaders, and editor transform handles. */
function BakedShadow({ item, color, strength }: {item:SceneImport; color:string; strength:number}) {
  const scene = useThree(s => s.scene);
  const bake = useMemo(() => new Scene(), []);
  const catcher = useRef<ComponentRef<typeof D.AccumulativeShadows>>(null);
  const [material, setMaterial] = useState<Material|null>(null);
  useLayoutEffect(() => {
    scene.updateMatrixWorld(true);
    const proxies: Mesh[] = [];
    scene.traverse(o => {
      if (!(o instanceof Mesh) || !o.castShadow || !o.visible || "isSkinnedMesh" in o || "isInstancedMesh" in o) return;
      for (let parent = o.parent; parent && parent !== scene; parent = parent.parent) if (!parent.visible) return;
      const proxy = new Mesh(o.geometry,o.material);
      proxy.matrixAutoUpdate = false;
      proxy.matrix.copy(o.matrixWorld);
      proxy.castShadow = true;
      proxies.push(proxy);
    });
    bake.add(...proxies);
    setMaterial(catcher.current?.getMesh().material as Material ?? null);
    return () => { if (proxies.length) bake.remove(...proxies); };
  }, [scene, bake, item.position, item.rotation, item.scale]);
  return <>
    {createPortal(<group position={item.position} rotation={item.rotation} scale={item.scale}>
      <D.AccumulativeShadows ref={catcher} temporal frames={24} resolution={512} scale={12} opacity={strength} color={color}>
        <D.RandomizedLight amount={5} radius={3.4} ambient={0.42} position={[5,7,4]} intensity={1} mapSize={512} />
      </D.AccumulativeShadows>
    </group>,bake)}
    {material && <mesh rotation-x={-Math.PI/2} scale={12}>
      <planeGeometry /><primitive attach="material" object={material} dispose={null} />
    </mesh>}
  </>;
}

function StudioEnvironment({ strength }: { strength: number }) {
  // Local light cards instead of a network HDR preset.
  return <D.Environment frames={1} resolution={128} environmentIntensity={strength}>
    <D.Lightformer form="rect" position={[0,5,4]} target={[0,0,0]} scale-x={5} scale-y={4} color="#fff4df" intensity={4} />
    <D.Lightformer form="rect" position={[-4,2,-3]} target={[0,0,0]} scale-x={3} scale-y={5} color="#bfdcff" intensity={2} />
  </D.Environment>;
}

export function DreiObjectContent({ item, cameraActive = false, hideGuides }: { item: SceneImport; cameraActive?: boolean; hideGuides?:boolean }): ReactNode {
  const color = item.color ?? "#73c9bb";
  const strength = item.strength ?? 1;
  const text = item.text ?? "Text";
  const v=(key:string,fallback:number)=>item.settings?.[key]??fallback;
  const screenSize={width:v("width",2.8),height:v("height",1.575)};
  const sunPhi=Math.PI * v("elevation",39)/180, sunTheta=Math.PI * v("azimuth",77)/180;
  const material = <meshStandardMaterial color={color} roughness={v("roughness",.45)} metalness={v("metalness",0)} side={DoubleSide} />;
  const shapeProps = {castShadow:true, receiveShadow:true, children:material};
  const stroke = {color, lineWidth: Math.max(1, strength * 2)};
  switch (item.kind) {
    case "box": return <D.Box args={[v("width",1.35),v("height",1.35),v("depth",1.35)]} {...shapeProps} />;
    case "sphere": return <D.Sphere args={[v("radius",.75),v("segments",40),24]} {...shapeProps} />;
    case "plane": return <D.Plane args={[v("width",2),v("height",2)]} rotation-x={-Math.PI/2} {...shapeProps} />;
    case "circle": return <D.Circle args={[v("radius",.85),v("segments",48)]} {...shapeProps} />;
    case "cone": return <D.Cone args={[v("radius",.75),v("height",1.6),v("segments",36)]} {...shapeProps} />;
    case "cylinder": return <D.Cylinder args={[v("radius",.62),v("bottom",.62),v("height",1.6),v("segments",36)]} {...shapeProps} />;
    case "capsule": return <D.Capsule args={[v("radius",.48),v("height",.8),12,24]} {...shapeProps} />;
    case "torus": return <D.Torus args={[v("radius",.65),v("tube",.21),18,60]} {...shapeProps} />;
    case "torusKnot": return <D.TorusKnot args={[v("radius",.65),v("tube",.18),100,16]} {...shapeProps} />;
    case "ring": return <D.Ring args={[Math.min(v("inner",.47),v("radius",.82)-.01),v("radius",.82),48]} {...shapeProps} />;
    case "tetrahedron": return <D.Tetrahedron args={[0.9]} {...shapeProps} />;
    case "octahedron": return <D.Octahedron args={[0.93]} {...shapeProps} />;
    case "icosahedron": return <D.Icosahedron args={[0.85,1]} {...shapeProps} />;
    case "dodecahedron": return <D.Dodecahedron args={[0.85]} {...shapeProps} />;
    case "polyhedron": return <D.Polyhedron args={[polyVerts,polyFaces,0.85,0]} {...shapeProps} />;
    case "shape": return <D.Shape args={[outline]} {...shapeProps} />;
    case "extrude": return <D.Extrude args={[outline,{depth:v("depth",.32),bevelEnabled:v("bevel",.06)>0,bevelSize:v("bevel",.06),bevelThickness:0.03}]} {...shapeProps} />;
    case "lathe": return <D.Lathe args={[profile,v("segments",48)]} {...shapeProps} />;
    case "metaballs": return <D.MarchingCubes resolution={28} maxPolyCount={14000} scale={1.25}>
      <D.MarchingCube position={[-0.27,0,0]} strength={0.65 * strength} /><D.MarchingCube position={[0.27,0,0]} strength={0.65 * strength} />
      <D.MarchingCube position={[0.1,0.43,0]} strength={0.5 * strength} />{material}
    </D.MarchingCubes>;
    case "line": return <D.Line points={path} {...stroke} />;
    case "quadratic": return <D.QuadraticBezierLine start={path[0]} mid={p(0,2.4)} end={path[4]} {...stroke} />;
    case "cubic": return <D.CubicBezierLine start={path[0]} midA={p(-0.9,2.3)} midB={p(0.8,-1.2)} end={path[4]} {...stroke} />;
    case "spline": return <D.CatmullRomLine points={path} {...stroke} />;
    case "tube": return <D.Tube args={[tubePath,v("segments",48),v("radius",.11),10,false]} {...shapeProps} />;
    case "segments": return <D.Segments limit={4} lineWidth={stroke.lineWidth}>{path.slice(1).map((end,i) => <D.Segment key={i} start={path[i]} end={end} color={color} />)}</D.Segments>;
    case "text": return <D.Text font={localFont} fontSize={0.48 * strength} color={color} maxWidth={v("maxWidth",6)} outlineWidth={v("outline",0)} anchorY="middle">{text}</D.Text>;
    case "text3d": return <D.Center><D.Text3D font={font} size={0.48 * strength} height={v("depth",.12)} bevelEnabled={v("bevel",.017)>0} bevelSize={v("bevel",.017)} bevelThickness={0.017}>{text}{material}</D.Text3D></D.Center>;
    case "label": return <D.Html center distanceFactor={10} style={{color,background:"#15191ee8",padding:"5px 10px",borderRadius:4,whiteSpace:"nowrap",pointerEvents:"none"}}>{text}</D.Html>;
    case "billboard": return <D.Billboard><D.Text font={localFont} fontSize={0.48 * strength} color={color} maxWidth={6}>{text}</D.Text></D.Billboard>;
    case "screenLabel": return <D.ScreenSpace depth={2}><D.Text font={localFont} position={[0,0.58,0]} fontSize={strength * 0.13} color={color}>{text}</D.Text></D.ScreenSpace>;
    case "sizedLabel": return <D.ScreenSizer scale={strength * 0.045}><D.Billboard><D.Text font={localFont} color={color} fontSize={8}>{text}</D.Text></D.Billboard></D.ScreenSizer>;
    case "sprite": return <D.SpriteAnimator key={item.strength} textureImageURL={item.source} numberOfFrames={Math.round(item.strength ?? 4)}
      fps={10} loop autoPlay play={item.visible} asSprite />;
    case "ktx2": return <KtxPlane source={item.source!} />;
    case "image": return <D.Image url={item.source!} scale={[v("width",2.6),v("height",1.65)]} opacity={v("opacity",1)} transparent side={DoubleSide} />;
    case "svg": return <D.Center><D.Resize scale={2}><D.Svg src={item.source!} /></D.Resize></D.Center>;
    case "video": return <VideoPlane source={item.source!} visible={item.visible} {...screenSize} />;
    case "screenFeed": case "webcamFeed": return item.visible && item.stream ? <VideoPlane source={item.stream} {...screenSize} /> :
      <D.Plane args={[2.8,1.575]}><meshBasicMaterial color="#18242c" side={DoubleSide} /></D.Plane>;
    case "audio": return <SpatialSound item={item} />;
    case "splat": return <D.Splat src={item.source!} />;
    case "sky": return <D.Sky distance={650} sunPosition={[Math.sin(sunTheta)*Math.cos(sunPhi),Math.sin(sunPhi),Math.cos(sunTheta)*Math.cos(sunPhi)]} turbidity={strength * 2} rayleigh={v("rayleigh",2)} />;
    case "stars": return <D.Stars radius={v("radius",110)} depth={60} count={v("count",2000)} factor={strength * 5} saturation={0.22} fade />;
    case "backdrop": return <D.Backdrop floor={0.35} segments={24} scale={[12,5,8]} receiveShadow>{material}</D.Backdrop>;
    case "spot": return <D.SpotLight position={[0,2,0]} color={color} distance={v("distance",18)} angle={v("angle",20)*Math.PI/180} penumbra={v("penumbra",.65)} opacity={0.35} intensity={strength * 25} attenuation={9} />;
    case "lightformer": return <D.Lightformer color={color} intensity={strength * 3} form="rect" scale={[1.8,1,1]} light={{intensity:strength * 16,distance:12,color}} />;
    case "hdri": return item.visible ? <D.Environment files={item.source!} environmentIntensity={strength} /> : null;
    case "environment": return item.visible ? <StudioEnvironment strength={strength} /> : null;
    case "accumulative": return item.visible ? <BakedShadow item={item} color={color} strength={strength} /> : null;
    case "contact": return item.visible ? <SceneShadow color={color} strength={strength} /> : null;
    case "shadow": return <D.Shadow color={color} scale={2} opacity={Math.min(1,strength * 0.65)} />;
    case "grid": return <D.Grid args={[12,12]} sectionColor={color} cellColor={color} cellSize={v("cell",.5)} sectionSize={v("section",2)} fadeDistance={35} />;
    case "perspective": case "orthographic": return <EditorCamera item={item} active={cameraActive && item.visible} hideGuides={hideGuides} />;
    case "monitor": return item.visible ? <CameraMonitor target={item.feedCamera} /> : null;
    case "reflection": return <D.CubeCamera key={JSON.stringify(item.cameraData)} frames={1} resolution={item.cameraData?.resolution??128} near={item.cameraData?.near??.1} far={item.cameraData?.far??250}>{env => <D.Sphere args={[0.65,32,24]}><meshStandardMaterial envMap={env} color={color} metalness={1} roughness={0.1} /></D.Sphere>}</D.CubeCamera>;
    case "sparkle": return <D.Sparkles key={v("count",90)} count={v("count",90)} scale={[2.8,2.8,2.8]} size={strength * 4} speed={v("speed",.6)} color={color} />;
    case "points": return <D.Points positions={vertices} stride={3}><D.PointMaterial size={strength * 0.095} color={color} depthWrite={false} transparent /></D.Points>;
    case "instances": return <D.Instances limit={36}><boxGeometry args={[0.17,0.17,0.17]} />{material}
      {Array.from({length:36}, (_,i) => <D.Instance key={i} position={[(i%6-2.5)*0.35,Math.sin(i*0.7)*0.27,(Math.floor(i/6)-2.5)*0.35]} />)}</D.Instances>;
    case "sampled": return <D.Sampler count={96} transform={({dummy,position}) => {dummy.position.copy(position); dummy.scale.setScalar(0.075);}}>
      <D.Sphere args={[0.75,24,16]}><meshStandardMaterial color={color} transparent opacity={0.25} depthWrite={false} /></D.Sphere>
      <instancedMesh args={[undefined,undefined,96]}><tetrahedronGeometry />{material}</instancedMesh>
    </D.Sampler>;
    case "wobble": return <D.Sphere args={[0.77,48,32]}><D.MeshWobbleMaterial color={color} speed={1.2} factor={strength * 0.55} /></D.Sphere>;
    case "distort": return <D.Sphere args={[0.78,48,32]}><D.MeshDistortMaterial color={color} distort={strength * 0.36} speed={1.5} /></D.Sphere>;
    case "glass": return <D.Sphere args={[0.73,32,24]}><D.MeshTransmissionMaterial color={color} samples={4} resolution={256} transmission={1} thickness={strength * 0.55} roughness={v("roughness",.05)} /></D.Sphere>;
    case "crystal": return <D.CubeCamera frames={1} resolution={128}>{env =>
      <D.Octahedron args={[0.78]}><D.MeshRefractionMaterial envMap={env} color={color} ior={1.45 + strength * 0.4} bounces={2} /></D.Octahedron>
    }</D.CubeCamera>;
    case "mirror": return <D.Plane args={[3,2]}><D.MeshReflectorMaterial color={color} resolution={256} mirror={0.8} mixStrength={strength} roughness={v("roughness",.22)} /></D.Plane>;
    case "gradient": return <D.Plane args={[2.2,1.4]}><meshBasicMaterial side={DoubleSide}><D.GradientTexture stops={[0,0.55,1]} colors={["#172334",color,"#fff1b0"]} /></meshBasicMaterial></D.Plane>;
    case "edges": return <D.Box args={[1.35,1.35,1.35]}>{material}<D.Edges color="#f6e5d0" threshold={15} /></D.Box>;
    case "outline": return <D.Sphere args={[0.72,32,20]}>{material}<D.Outlines thickness={0.042 * strength} color="#101921" /></D.Sphere>;
    case "wireframe": return <D.Icosahedron args={[0.88,1]}>{material}<D.Wireframe stroke={new Color("#ffffff")} thickness={0.05 * strength} /></D.Icosahedron>;
    case "floating": return <D.Float floatIntensity={strength} rotationIntensity={0.45}><D.TorusKnot args={[0.56,0.15,80,10]} {...shapeProps} /></D.Float>;
    default: return null;
  }
}
