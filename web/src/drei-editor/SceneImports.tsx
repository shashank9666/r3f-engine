import { Center, Cloud, Clouds, Decal, Edges, Outlines, Resize, RoundedBox, Trail, Wireframe } from "@react-three/drei";
import { createPortal, useFrame, useThree } from "@react-three/fiber";
import { Fragment, lazy, Suspense, useEffect, useMemo, useRef, useState } from "react";
import { CanvasTexture, Mesh, MeshBasicMaterial, Object3D, Raycaster, SRGBColorSpace, Vector2, Vector3, type Group } from "three";
import { ObjectGizmo } from "../ObjectGizmo";
import { localCloudSprite } from "../DreiEnvironment";
import { DreiObjectContent } from "./DreiObjectContent";
import type { DreiKind } from "./AddCatalog";
import { ActorStripEditor } from "../ui/ActorStripEditor";
import { defaultActorTrack, type ActorTrack } from "../ActorTrack";
import { SceneActorMotion } from "../SceneActorMotion";
import type { PreviewAsset } from "../AnimationAsset";

const ParticleEmitter = lazy(() => import("../ComposerVfxLab"));

export type SceneImport = {
  id: number;
  name: string;
  position: [number, number, number];
  rotation: [number, number, number];
  scale: [number, number, number];
  visible: boolean;
  asset?: PreviewAsset;
  track?: ActorTrack;
  kind?: DreiKind | "emitter";
  source?: string;
  color?: string;
  strength?: number;
  text?: string;
  playMedia?: boolean;
  cameraData?: {near?:number; far?:number; zoom?:number; aspect?:number; lockAspect?:boolean;
    filmGauge?:number; filmOffset?:number; helper?:boolean; resolution?:number};
  settings?: Record<string,number>;
  stream?: MediaStream;
  feedCamera?: number;
  surfaceGuide?: "edges" | "outline" | "wireframe" | "none";
  centerGeometry?: boolean;
  unitSize?: boolean;
  trail?: boolean;
  cloud?: { color: string; opacity: number; density: number };
  decal?: DecalPlacement;
  decalSize?: number;
};
export type SceneTool = "translate" | "rotate" | "scale";
export type SceneTransform = Pick<SceneImport, "position" | "rotation" | "scale">;

export function SceneImportObject({ item, selected, mode, select, update, cameraActive, showGizmo, hideGuides, actorTime }: {
  item: SceneImport; selected: boolean; mode: SceneTool; select: () => void;
  update: (patch: SceneTransform) => void;
  cameraActive?: boolean; showGizmo?: boolean; hideGuides?: boolean; actorTime:()=>number;
}) {
  const [group, setGroup] = useState<Group | null>(null);
  function commitTransform() {
    const object = group;
    if (!object) return;
    update({ position: object.position.toArray(),
      rotation: [object.rotation.x, object.rotation.y, object.rotation.z], scale: object.scale.toArray() });
  }
  if (item.decal) return <SceneDecal item={item} placement={item.decal} />;
  let node = item.kind === "emitter" ? <Suspense fallback={null}><ParticleEmitter count={item.settings?.count} speed={item.settings?.speed} tint={item.color} /></Suspense> : item.asset ? <SceneActorMotion asset={item.asset} track={item.track} time={actorTime} />
    : item.kind ? <Suspense fallback={null}><DreiObjectContent item={item} cameraActive={cameraActive} hideGuides={hideGuides} /></Suspense>
    : item.cloud ? <Suspense fallback={null}>
      <Clouds texture={localCloudSprite()} material={MeshBasicMaterial} limit={64} frustumCulled={false}>
        <Cloud seed={item.id + 38} segments={item.settings?.segments ?? 14} speed={item.settings?.speed ?? 0}
          bounds={[item.settings?.width ?? 1.45,item.settings?.height ?? .6,item.settings?.depth ?? .85]} volume={item.cloud.density}
          smallestVolume={0.45} opacity={item.cloud.opacity} color={item.cloud.color} fade={5} />
      </Clouds>
    </Suspense>
    : <RoundedBox args={[1.3, 1.3, 1.3]} radius={0.17} smoothness={4} castShadow receiveShadow>
      <meshStandardMaterial color="#62ceb7" roughness={0.42} />
    </RoundedBox>;
  if (item.centerGeometry) node = <Center>{node}</Center>;
  if (item.unitSize) node = <Resize scale={1}>{node}</Resize>;
  const content = <group ref={setGroup} name={item.name} position={item.position} rotation={item.rotation}
    scale={item.scale} visible={item.visible} userData={{editorDreiId:item.id}}
    onClick={e => { if (!item.visible || e.delta > 4) return; e.stopPropagation(); select(); }}>
    {node}
    {item.surfaceGuide && item.surfaceGuide !== "none" && group && <SurfaceGuide root={group} mode={item.surfaceGuide} />}
    {item.trail && item.visible && group && <Trail target={{current:group}} color="#6ce6d1" width={0.32} length={6} local={false} />}
  </group>;

  // Keep the object mounted when selection changes to preserve resources and pose.
  return <>
    {content}
    {selected && item.visible && group && <ObjectGizmo target={group} mode={mode} show={showGizmo} commit={commitTransform} />}
  </>;
}

export function DreiScenePanel({ items, selected, mode, onMode, onSelect, onPatch, onRemove, activeCamera, viewCamera, capture, importActorMotion, locked }: {
  items: SceneImport[]; selected: number | null; mode: SceneTool; onMode: (v: SceneTool) => void;
  onSelect: (id: number) => void; onPatch: (id: number, patch: Partial<SceneImport>) => void;
  onRemove: (id: number) => void;
  activeCamera: number | null; viewCamera: (id: number | null) => void; capture: (item: SceneImport) => void; importActorMotion:(id:number)=>void; locked:boolean;
}) {
  const item = items.find(x => x.id === selected);
  return <section className="drei-scene-panel" aria-label="Drei scene objects">
    <b>{item?.name ?? "Scene object"}</b>
    <small>{item?.asset || item?.kind==="perspective" || item?.kind==="orthographic" ? "Included when you save the project folder." : "Changes are local to this session."}</small>
    <select aria-label="Drei scene object" value={item?.id ?? ""} onChange={e => onSelect(Number(e.currentTarget.value))}>
      {!item && <option value="" disabled>Select a scene object</option>}
      {items.map(entry => <option key={entry.id} value={entry.id}>{entry.name}</option>)}
    </select>
    {item && <div className="drei-scene-panel__actions">
      {!item.decal && <select aria-label="Drei transform tool" value={mode} onChange={e => onMode(e.currentTarget.value as SceneTool)}>
        <option value="translate">Move</option><option value="rotate">Rotate</option><option value="scale">Scale</option>
      </select>}
      {!item.decal && <TransformFields transform={item} onCommit={patch => onPatch(item.id,patch)} />}
      <label><input type="checkbox" checked={item.visible} onChange={e => onPatch(item.id,{visible:e.currentTarget.checked})} /> Visible</label>
      <button onClick={() => onRemove(item.id)}>Remove</button>
      {(item.kind || item.asset) && <>
        <label>Name <input aria-label="Object name" value={item.name} onChange={e => onPatch(item.id,{name:e.currentTarget.value})} /></label>
        {item.color && <label>Color <input aria-label="Object color" type="color" value={item.color}
          onChange={e => onPatch(item.id,{color:e.currentTarget.value})} /></label>}
        {item.text !== undefined && <label>Text <input aria-label="Object text" value={item.text}
          onChange={e => onPatch(item.id,{text:e.currentTarget.value})} /></label>}
        {item.strength !== undefined && item.kind !== "perspective" && item.kind !== "orthographic" && <label>{item.kind === "sprite" ? "Frames across strip" : item.kind === "audio" ? "Volume" : "Strength"}
          <input aria-label="Object strength" type="range" min={item.kind === "sprite" ? "1" : "0.05"}
            max={item.kind === "sprite" ? "64" : item.kind === "audio" || item.kind === "contact" || item.kind === "accumulative" ? "1" : "2.5"}
            step={item.kind === "sprite" ? "1" : "0.05"}
            value={item.strength} onChange={e => onPatch(item.id,{strength:Number(e.currentTarget.value)})} /></label>}
        {(item.kind === "screenFeed" || item.kind === "webcamFeed") &&
          <button disabled={!item.visible} onClick={() => capture(item)}>{item.stream ? "Stop capture" : item.kind === "screenFeed" ? "Share screen…" : "Start webcam…"}</button>}
        {item.kind === "monitor" && <label>Source camera <select aria-label="Source camera" value={item.feedCamera ?? ""}
          onChange={e => onPatch(item.id,{feedCamera:Number(e.currentTarget.value) || undefined})}>
          <option value="">Select a camera</option>
          {items.filter(i => i.kind === "perspective" || i.kind === "orthographic").map(i => <option key={i.id} value={i.id}>{i.name}</option>)}
        </select></label>}
        {(item.kind === "perspective" || item.kind === "orthographic" || item.kind === "reflection") &&
          <CameraDataPanel item={item} onLens={strength=>onPatch(item.id,{strength})} onChange={cameraData => onPatch(item.id,{cameraData})} />}
        {item.kind === "audio" && <button onClick={() => onPatch(item.id,{playMedia:!item.playMedia})}>{item.playMedia ? "Stop audio" : "Play audio"}</button>}
        {(item.kind === "perspective" || item.kind === "orthographic") &&
          <button onClick={() => viewCamera(activeCamera === item.id ? null : item.id)} disabled={!item.visible}>
            {activeCamera === item.id ? "Return to viewport" : "View through camera"}
          </button>}
      </>}
      {(item.asset?.vrm||!!item.asset?.clips.length) && <details className="property-box" open>
        <summary>Actor Animation</summary>
        {item.asset?.vrm && <button disabled={locked} onClick={()=>importActorMotion(item.id)}>Import Actor VRMA</button>}
        {!item.track?.strips&&<fieldset disabled={locked}>
        <label>Actor clip <select aria-label="Actor clip" value={item.track?.clip ?? ""} onChange={e=>{
          const value=e.currentTarget.value;
          const current=item.track??defaultActorTrack;
          const clip=Number(value);
          onPatch(item.id,{track:value===""?undefined:{...current,clip,
            blend:current.blend?.clip===clip?undefined:current.blend}});
        }}>
          <option value="">Rest pose</option>
          {item.asset?.clips.map((clip,i)=><option key={i} value={i}>{clip.name||"Clip "+(i+1)}</option>)}
        </select></label>
        {item.track && <div className="property-box__fields">
          <NumberProperty label="Actor start frame (24 fps)" value={item.track.startFrame+1} min={1} max={1000001} step={1}
            onChange={n=>{
              const track=item.track!,startFrame=Math.round(n)-1;
              onPatch(item.id,{track:{...track,startFrame,blend:track.blend?
                {...track.blend,startFrame:Math.max(startFrame,track.blend.startFrame)}:undefined}});
            }} />
          <NumberProperty label="Actor playback speed" value={item.track.speed} min={.05} max={8} step={.05}
            onChange={n=>onPatch(item.id,{track:{...item.track!,speed:n}})} />
          <label><input type="checkbox" checked={item.track.loop}
            onChange={e=>onPatch(item.id,{track:{...item.track!,loop:e.currentTarget.checked}})} /> Loop actor clip</label>
          {(item.asset?.clips.length??0)>1&&<label>Blend to clip <select aria-label="Actor blend clip"
            value={item.track.blend?.clip??""} onChange={e=>{
              const track=item.track!,value=e.currentTarget.value;
              onPatch(item.id,{track:{...track,blend:value===""?undefined:{
                startFrame:track.blend?.startFrame??track.startFrame,frames:track.blend?.frames??12,clip:Number(value)}}});
            }}>
            <option value="">No transition</option>
            {item.asset?.clips.map((clip,i)=>i===item.track?.clip?null:<option key={i} value={i}>{clip.name||"Clip "+(i+1)}</option>)}
          </select></label>}
          {item.track.blend&&<>
            <NumberProperty label="Actor blend start frame" value={item.track.blend.startFrame+1} min={item.track.startFrame+1} max={1000001} step={1}
              onChange={n=>onPatch(item.id,{track:{...item.track!,blend:{...item.track!.blend!,startFrame:Math.round(n)-1}}})} />
            <NumberProperty label="Actor blend duration (frames)" value={item.track.blend.frames} min={1} max={240} step={1}
              onChange={n=>onPatch(item.id,{track:{...item.track!,blend:{...item.track!.blend!,frames:Math.round(n)}}})} />
          </>}
        </div>}
        </fieldset>}
        {item.track&&item.asset&&<ActorStripEditor key={item.id} track={item.track} clips={item.asset.clips}
          change={track=>onPatch(item.id,{track})} locked={locked} />}
      </details>}
      <TypeSpecificFields item={item} onChange={settings => onPatch(item.id,{settings})} />
      {canModifyDreiObject(item) && <details className="drei-object-mods">
        <summary>Geometry &amp; overlays</summary>
        <label>Surface overlay <select aria-label="Surface overlay" value={item.surfaceGuide ?? "none"}
          onChange={e => onPatch(item.id,{surfaceGuide:e.currentTarget.value as SceneImport["surfaceGuide"]})}>
          <option value="none">None</option><option value="edges">Edges</option><option value="outline">Outline</option><option value="wireframe">Wireframe</option>
        </select></label>
        <label><input type="checkbox" checked={!!item.centerGeometry} onChange={e => onPatch(item.id,{centerGeometry:e.currentTarget.checked})} /> Center geometry</label>
        <label><input type="checkbox" checked={!!item.unitSize} onChange={e => onPatch(item.id,{unitSize:e.currentTarget.checked})} /> Fit to unit size</label>
        <label><input type="checkbox" checked={!!item.trail} onChange={e => onPatch(item.id,{trail:e.currentTarget.checked})} /> Motion trail</label>
      </details>}
      {item.cloud && <>
        <label>Color <input aria-label="Cloud color" type="color" value={item.cloud.color}
          onChange={e => onPatch(item.id,{cloud:{...item.cloud!,color:e.currentTarget.value}})} /></label>
        <label>Opacity <input aria-label="Cloud opacity" type="range" min="0.05" max="1" step="0.05"
          value={item.cloud.opacity} onChange={e => onPatch(item.id,{cloud:{...item.cloud!,opacity:Number(e.currentTarget.value)}})} /></label>
        <label>Volume <input aria-label="Cloud volume" type="range" min="0.3" max="2.8" step="0.1"
          value={item.cloud.density} onChange={e => onPatch(item.id,{cloud:{...item.cloud!,density:Number(e.currentTarget.value)}})} /></label>
      </>}
      {item.decal && <label>Size <input aria-label="Decal size" type="range" min="0.2" max="2" step="0.05"
        value={item.decalSize ?? 0.85} onChange={e => onPatch(item.id,{decalSize:Number(e.currentTarget.value)})} /></label>}
    </div>}
  </section>;
}

type NumericOption = [key:string, label:string, value:number, min:number, max:number, step:number];
const commonMesh: NumericOption[] = [
  ["roughness","Roughness",.45,0,1,.01],["metalness","Metalness",0,0,1,.01],
];
const kindSettings: Partial<Record<NonNullable<SceneImport["kind"]>, NumericOption[]>> = {
  box:[["width","Width",1.35,.02,50,.05],["height","Height",1.35,.02,50,.05],["depth","Depth",1.35,.02,50,.05]],
  sphere:[["radius","Radius",.75,.01,50,.05],["segments","Segments",40,8,96,1]],
  circle:[["radius","Radius",.85,.01,50,.05],["segments","Segments",48,8,96,1]],
  plane:[["width","Width",2,.02,50,.05],["height","Height",2,.02,50,.05]],
  cone:[["radius","Radius",.75,.01,50,.05],["height","Height",1.6,.02,50,.05],["segments","Segments",36,8,96,1]],
  cylinder:[["radius","Top radius",.62,.01,50,.05],["bottom","Bottom radius",.62,.01,50,.05],["height","Height",1.6,.02,50,.05],["segments","Segments",36,8,96,1]],
  capsule:[["radius","Radius",.48,.01,50,.05],["height","Length",.8,.02,50,.05]],
  torus:[["radius","Major radius",.65,.02,25,.05],["tube","Tube radius",.21,.01,10,.01]],
  torusKnot:[["radius","Radius",.65,.02,25,.05],["tube","Tube radius",.18,.01,10,.01]],
  ring:[["radius","Outer radius",.82,.03,25,.05],["inner","Inner radius",.47,.01,24,.05]],
  tube:[["radius","Tube radius",.11,.01,3,.01],["segments","Segments",48,8,96,1]],
  extrude:[["depth","Extrusion depth",.32,.01,20,.05],["bevel","Bevel size",.06,0,.5,.01]],
  lathe:[["segments","Segments",48,8,96,1]],
  sky:[["elevation","Sun elevation",39,-5,90,1],["azimuth","Sun azimuth",77,0,360,1],["rayleigh","Rayleigh scattering",2,0,6,.1]],
  spot:[["angle","Beam angle",20,1,80,1],["distance","Distance",18,1,100,1],["penumbra","Penumbra",.65,0,1,.05]],
  sparkle:[["count","Particle count",90,1,300,1],["speed","Particle speed",.6,0,5,.05]],
  stars:[["count","Star count",2000,100,6000,50],["radius","Radius",110,15,300,5]],
  emitter:[["count","Particle count",256,16,512,2],["speed","Animation speed",1,0,4,.05]],
  audio:[["distance","Reference distance",5,.1,60,.1]],
  text:[["maxWidth","Wrap width",6,.25,50,.25],["outline","Outline width",0,0,.2,.01]],
  text3d:[["depth","Extrusion depth",.12,.01,2,.01],["bevel","Bevel size",.017,0,.25,.005]],
  image:[["width","Width",2.6,.1,20,.1],["height","Height",1.65,.1,20,.1],["opacity","Opacity",1,0,1,.05]],
  video:[["width","Width",2.8,.1,20,.1],["height","Height",1.575,.1,20,.1]],
  screenFeed:[["width","Width",2.8,.1,20,.1],["height","Height",1.575,.1,20,.1]],
  webcamFeed:[["width","Width",2.8,.1,20,.1],["height","Height",1.575,.1,20,.1]],
  grid:[["cell","Cell size",.5,.1,6,.1],["section","Section size",2,.25,12,.25]],
  glass:[["roughness","Roughness",.05,0,1,.01]],
  mirror:[["roughness","Roughness",.22,0,1,.01]],
};
const cloudSettings:NumericOption[] = [
  ["width","Cloud width",1.45,.1,12,.05],["height","Cloud height",.6,.1,8,.05],["depth","Cloud depth",.85,.1,12,.05],
  ["segments","Cloud puffs",14,1,64,1],["speed","Cloud animation speed",0,0,2,.05],
];
export function NumberProperty({ label, value, min, max, step, onChange }: { label:string; value:number; min:number; max:number; step:number; onChange:(n:number)=>void }) {
  return <label className="object-number"><span>{label}</span><input aria-label={label} type="number" key={value} defaultValue={value} min={min} max={max} step={step}
    onBlur={e => {
      const n=e.currentTarget.valueAsNumber;
      if (!Number.isFinite(n)) { e.currentTarget.value=String(value);return; }
      const clamped=Math.min(max,Math.max(min,n));e.currentTarget.value=String(clamped);if(clamped!==value)onChange(clamped);
    }} onKeyDown={e=>{if(e.key==="Enter")e.currentTarget.blur();}} /></label>;
}
function TypeSpecificFields({ item,onChange }: {item:SceneImport;onChange:(settings:SceneImport["settings"])=>void}) {
  const k=item.kind;
  const standard = k && ["box","sphere","plane","circle","cone","cylinder","capsule","torus","torusKnot","ring","tetrahedron","octahedron","icosahedron","dodecahedron","polyhedron","shape","extrude","lathe","tube","metaballs","backdrop","text3d","edges","outline","wireframe","floating","instances","sampled","reflection"].includes(k);
  const fields = item.cloud ? cloudSettings : [...(k ? kindSettings[k] ?? [] : []),...(standard ? commonMesh : [])];
  if (!fields.length) return null;
  return <details className="property-box" open><summary>{item.cloud ? "Cloud Shape" : item.kind === "emitter" ? "Particles" : "Object Data"}</summary>
    <div className="property-box__fields">{fields.map(([key,label,value,min,max,step]) => <NumberProperty key={key} label={label}
      value={item.settings?.[key] ?? value} min={min} max={max} step={step} onChange={n=>onChange({...item.settings,[key]:step===1 ? Math.round(n) : n})} />)}</div>
  </details>;
}
function CameraDataPanel({item,onChange,onLens}:{item:SceneImport;onChange:(settings:SceneImport["cameraData"])=>void;onLens:(n:number)=>void}) {
  const data=item.cameraData ?? {};
  const update=(patch:SceneImport["cameraData"])=>onChange({...data,...patch});
  const perspective=item.kind==="perspective";
  const probe=item.kind==="reflection";
  const near=data.near??.1, far=data.far??250;
  return <details className="property-box" open><summary>{probe ? "Probe Data" : "Camera Data"}</summary><div className="property-box__fields">
    <NumberProperty label="Clip Start" value={near} min={.01} max={Math.max(.01,far-.01)} step={.01} onChange={near=>update({near})} />
    <NumberProperty label="Clip End" value={far} min={near+.01} max={10000} step={1} onChange={far=>update({far})} />
    {probe ? <label>Capture resolution <select aria-label="Capture resolution" value={data.resolution??128}
      onChange={e=>update({resolution:Number(e.currentTarget.value)})}><option>64</option><option>128</option><option>256</option><option>512</option></select></label> :
      <label><input type="checkbox" checked={data.helper??true} onChange={e=>update({helper:e.currentTarget.checked})} /> Show camera frustum</label>}
    {!probe && <NumberProperty label={perspective ? "Field of view (°)" : "Orthographic zoom"} value={item.strength??(perspective?50:46)} min={perspective?2:1} max={perspective?155:300} step={1} onChange={onLens} />}
    {perspective && <>
      <NumberProperty label="Lens zoom" value={data.zoom??1} min={.1} max={10} step={.05} onChange={zoom=>update({zoom})} />
      <NumberProperty label="Sensor width (mm)" value={data.filmGauge??35} min={1} max={120} step={.5} onChange={filmGauge=>update({filmGauge})} />
      <NumberProperty label="Horizontal shift (mm)" value={data.filmOffset??0} min={-35} max={35} step={.1} onChange={filmOffset=>update({filmOffset})} />
      <label><input type="checkbox" checked={!!data.lockAspect} onChange={e=>update({lockAspect:e.currentTarget.checked})} /> Lock aspect ratio</label>
      {data.lockAspect && <NumberProperty label="Aspect ratio" value={data.aspect??16/9} min={.2} max={5} step={.01} onChange={aspect=>update({aspect})} />}
    </>}
  </div></details>;
}

export function TransformFields({ transform, onCommit, dimensions = false, disabled = false }: {
  transform: SceneTransform; onCommit: (value: SceneTransform) => void; dimensions?: boolean; disabled?: boolean;
}) {
  const rows = [
    ["position","Location",1,-1000,1000,0.1],
    ["rotation","Rotation",180/Math.PI,-360,360,1],
    ["scale",dimensions ? "Dimensions" : "Scale",1,dimensions ? 0.05 : 0.01,100,0.05],
  ] as const;
  return <div className="object-transforms">
    {rows.map(([key,label,factor,min,max,step]) => <fieldset key={key} disabled={disabled}>
      <legend>{label}</legend>
      {(["X","Y","Z"] as const).map((axis,i) => {
        const value = Number((transform[key][i] * factor).toFixed(4));
        return <label key={axis}><span>{axis}</span><input key={value} aria-label={label + " " + axis} type="number"
          defaultValue={value} min={min} max={max} step={step}
          onBlur={e => {
            const n = e.currentTarget.valueAsNumber;
            if (!Number.isFinite(n)) { e.currentTarget.value = String(value); return; }
            const clamped = Math.min(max,Math.max(min,n));
            if (clamped === value) { e.currentTarget.value = String(value); return; }
            const next: SceneTransform[typeof key] = [...transform[key]]; next[i] = clamped / factor;
            onCommit({...transform,[key]:next});
          }} onKeyDown={e => { if (e.key === "Enter") e.currentTarget.blur(); }} /></label>;
      })}
    </fieldset>)}
  </div>;
}

function canModifyDreiObject(item: SceneImport) {
  return !item.cloud && !item.decal && !item.source && !["emitter","perspective","orthographic","sky","stars","environment","contact","accumulative","shadow","grid","spot","lightformer","reflection","crystal","mirror","monitor","screenFeed","webcamFeed","label","screenLabel","sizedLabel","sprite","points","sparkle","instances","sampled","line","segments","quadratic","cubic","spline","text","text3d","billboard","metaballs"].includes(item.kind ?? "");
}

function SurfaceGuide({ root, mode }: { root: Group; mode: "edges" | "outline" | "wireframe" }) {
  const meshes = useMemo(() => {
    const out: Mesh[] = [];
    root.traverse(o => { if (o instanceof Mesh && !o.userData.editorGuide && o.geometry.index && !("isInstancedMesh" in o)) out.push(o); });
    return out;
  }, [root]);
  return <>{meshes.map(mesh => <Fragment key={mesh.uuid}>{createPortal(
    mode === "edges" ? <Edges color="#92f4e5" threshold={15} userData={{editorGuide:true}} /> :
    mode === "outline" ? <Outlines color="#141a25" thickness={0.035} /> :
    <Wireframe geometry={mesh.geometry} stroke="#92f4e5" thickness={0.038} />, mesh)}</Fragment>)}</>;
}

export type DecalPlacement = {
  actorKey?: number;
  meshId?: string;
  position: [number, number, number];
  rotation: [number, number, number];
};

export function PlaceSceneDecal({ place }: { place: (point: DecalPlacement) => void }) {
  const { gl, scene, camera } = useThree();
  const placeRef = useRef(place);
  useEffect(() => { placeRef.current = place; }, [place]);
  useEffect(() => {
    const canvas = gl.domElement;
    const ray = new Raycaster();
    const pointer = new Vector2();
    let start: [number, number] | null = null;
    const down = (e: PointerEvent) => { start = e.button === 0 ? [e.clientX, e.clientY] : null; };
    const up = (e: PointerEvent) => {
      const origin = start;
      start = null;
      if (!origin || e.button !== 0 || Math.hypot(e.clientX - origin[0], e.clientY - origin[1]) > 4) return;
      const rect = canvas.getBoundingClientRect();
      if (!rect.width || !rect.height) return;
      pointer.set((e.clientX - rect.left) / rect.width * 2 - 1, 1 - (e.clientY - rect.top) / rect.height * 2);
      ray.setFromCamera(pointer, camera);
      const hit = ray.intersectObjects(scene.children, true).find(candidate => {
        const mesh = candidate.object;
        if (!(mesh instanceof Mesh) || !candidate.face || mesh.userData.editorGuide || "isInstancedMesh" in mesh || "isSkinnedMesh" in mesh) return false;
        if (!mesh.geometry.attributes.position || !mesh.geometry.attributes.normal) return false;
        let node: Object3D | null = mesh;
        let authored = Number.isInteger(mesh.userData.sceneActorKey);
        while (node && node !== scene) {
          if (!node.visible) return false;
          authored ||= Number.isInteger(node.userData.editorDreiId);
          node = node.parent;
        }
        return authored;
      });
      if (!hit?.face) return;
      const facing = new Object3D();
      facing.lookAt(hit.face.normal);
      const actorKey = hit.object.userData.sceneActorKey;
      placeRef.current({actorKey, meshId: actorKey === undefined ? hit.object.uuid : undefined, position: hit.object.worldToLocal(hit.point.clone()).toArray(),
        rotation:[facing.rotation.x, facing.rotation.y, facing.rotation.z]});
    };
    canvas.addEventListener("pointerdown", down);
    canvas.addEventListener("pointerup", up);
    return () => { canvas.removeEventListener("pointerdown", down); canvas.removeEventListener("pointerup", up); };
  }, [gl, scene, camera]);
  return null;
}

function SceneDecal({ item, placement }: { item: SceneImport; placement: DecalPlacement }) {
  const scene = useThree(state => state.scene);
  const [mesh, setMesh] = useState<Mesh | null>(null);
  const tex = useMemo(() => {
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 128;
    const ctx = canvas.getContext("2d")!;
    ctx.strokeStyle = "#ffad50"; ctx.lineWidth = 8;
    ctx.beginPath(); ctx.arc(64, 64, 50, 0, Math.PI * 2); ctx.stroke();
    ctx.strokeStyle = "#fff5ce"; ctx.lineWidth = 8; ctx.lineCap = "round"; ctx.lineJoin = "round";
    ctx.beginPath(); ctx.moveTo(40, 67); ctx.lineTo(58, 84); ctx.lineTo(89, 46); ctx.stroke();
    const image = new CanvasTexture(canvas);
    image.colorSpace = SRGBColorSpace;
    return image;
  }, []);
  useEffect(() => () => tex.dispose(), [tex]);
  useFrame(() => {
    let parent: Object3D | null = mesh;
    while (parent && parent !== scene) parent = parent.parent;
    if (parent === scene) return;
    let candidate: Mesh | null = null;
    scene.traverse(o => {
      if (!(o instanceof Mesh)) return;
      if (placement.meshId ? o.uuid === placement.meshId : o.userData.sceneActorKey === placement.actorKey) candidate = o;
    });
    if (candidate !== mesh) setMesh(candidate);
  });
  const size = item.decalSize ?? 0.85;
  return mesh && item.visible ? createPortal(
    <Decal name={item.name} position={placement.position} rotation={placement.rotation}
      scale={[size, size, Math.min(0.3, size * 0.28)]} depthTest polygonOffsetFactor={-6}>
      <meshBasicMaterial map={tex} transparent depthWrite={false} polygonOffset polygonOffsetFactor={-6} />
    </Decal>, mesh) : null;
}
