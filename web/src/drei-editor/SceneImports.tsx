import { Center, Cloud, Clouds, Decal, Edges, Outlines, Resize, RoundedBox, Trail, TransformControls, Wireframe } from "@react-three/drei";
import { createPortal, useFrame, useThree } from "@react-three/fiber";
import { Fragment, Suspense, useEffect, useMemo, useRef, useState } from "react";
import { CanvasTexture, Mesh, MeshBasicMaterial, Object3D, Raycaster, SRGBColorSpace, Vector2, Vector3, type Group } from "three";
import { localCloudSprite } from "../DreiEnvironment";
import { DreiObjectContent } from "./DreiObjectContent";
import type { DreiKind } from "./AddCatalog";
import type { PreviewAsset } from "../AnimationAsset";

export type SceneImport = {
  id: number;
  name: string;
  position: [number, number, number];
  rotation: [number, number, number];
  scale: [number, number, number];
  visible: boolean;
  asset?: PreviewAsset;
  kind?: DreiKind;
  source?: string;
  color?: string;
  strength?: number;
  text?: string;
  playMedia?: boolean;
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

export function SceneImportObject({ item, selected, mode, select, update, cameraActive }: {
  item: SceneImport; selected: boolean; mode: SceneTool; select: () => void;
  update: (patch: SceneTransform) => void;
  cameraActive?: boolean;
}) {
  const [group, setGroup] = useState<Group | null>(null);
  function commitTransform() {
    const object = group;
    if (!object) return;
    update({ position: object.position.toArray(),
      rotation: [object.rotation.x, object.rotation.y, object.rotation.z], scale: object.scale.toArray() });
  }
  if (item.decal) return <SceneDecal item={item} placement={item.decal} />;
  let node = item.asset ? <primitive object={item.asset.scene} dispose={null} />
    : item.kind ? <Suspense fallback={null}><DreiObjectContent item={item} cameraActive={cameraActive} /></Suspense>
    : item.cloud ? <Suspense fallback={null}>
      <Clouds texture={localCloudSprite()} material={MeshBasicMaterial} limit={16} frustumCulled={false}>
        <Cloud seed={item.id + 38} segments={14} bounds={[1.45, 0.6, 0.85]} volume={item.cloud.density}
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
    {selected && item.visible && group && <TransformControls object={group} mode={mode} size={0.85} onMouseUp={commitTransform} />}
  </>;
}

export function DreiScenePanel({ items, selected, mode, onMode, onSelect, onPatch, onRemove, activeCamera, viewCamera, capture }: {
  items: SceneImport[]; selected: number | null; mode: SceneTool; onMode: (v: SceneTool) => void;
  onSelect: (id: number) => void; onPatch: (id: number, patch: Partial<SceneImport>) => void;
  onRemove: (id: number) => void;
  activeCamera: number | null; viewCamera: (id: number | null) => void; capture: (item: SceneImport) => void;
}) {
  const item = items.find(x => x.id === selected);
  return <section className="drei-scene-panel" aria-label="Drei scene objects">
    <b>Drei scene objects</b>
    <small>Session only. Imports do not modify the saved scene JSON.</small>
    <select aria-label="Drei scene object" value={item?.id ?? ""} onChange={e => onSelect(Number(e.currentTarget.value))}>
      {!item && <option value="" disabled>Select a scene object</option>}
      {items.map(entry => <option key={entry.id} value={entry.id}>{entry.name}</option>)}
    </select>
    {item && <div className="drei-scene-panel__actions">
      {!item.decal && <select aria-label="Drei transform tool" value={mode} onChange={e => onMode(e.currentTarget.value as SceneTool)}>
        <option value="translate">Move</option><option value="rotate">Rotate</option><option value="scale">Scale</option>
      </select>}
      <label><input type="checkbox" checked={item.visible} onChange={e => onPatch(item.id,{visible:e.currentTarget.checked})} /> Visible</label>
      <button onClick={() => onRemove(item.id)}>Remove</button>
      {item.kind && <>
        <label>Name <input aria-label="Object name" value={item.name} onChange={e => onPatch(item.id,{name:e.currentTarget.value})} /></label>
        {item.color && <label>Color <input aria-label="Object color" type="color" value={item.color}
          onChange={e => onPatch(item.id,{color:e.currentTarget.value})} /></label>}
        {item.text !== undefined && <label>Text <input aria-label="Object text" value={item.text}
          onChange={e => onPatch(item.id,{text:e.currentTarget.value})} /></label>}
        {item.strength !== undefined && <label>{item.kind === "sprite" ? "Frames across strip" : item.kind === "perspective" ? "Field of view" : item.kind === "orthographic" ? "Zoom" : item.kind === "audio" ? "Volume" : "Strength"}
          <input aria-label="Object strength" type="range" min={item.kind === "sprite" ? "1" : item.kind === "perspective" || item.kind === "orthographic" ? "12" : "0.05"}
            max={item.kind === "sprite" ? "64" : item.kind === "perspective" || item.kind === "orthographic" ? "95" : item.kind === "audio" || item.kind === "contact" || item.kind === "accumulative" ? "1" : "2.5"}
            step={item.kind === "sprite" || item.kind === "perspective" || item.kind === "orthographic" ? "1" : "0.05"}
            value={item.strength} onChange={e => onPatch(item.id,{strength:Number(e.currentTarget.value)})} /></label>}
        {(item.kind === "screenFeed" || item.kind === "webcamFeed") &&
          <button disabled={!item.visible} onClick={() => capture(item)}>{item.stream ? "Stop capture" : item.kind === "screenFeed" ? "Share screen…" : "Start webcam…"}</button>}
        {item.kind === "monitor" && <label>Source camera <select aria-label="Source camera" value={item.feedCamera ?? ""}
          onChange={e => onPatch(item.id,{feedCamera:Number(e.currentTarget.value) || undefined})}>
          <option value="">Select a camera</option>
          {items.filter(i => i.kind === "perspective" || i.kind === "orthographic").map(i => <option key={i.id} value={i.id}>{i.name}</option>)}
        </select></label>}
        {item.kind === "audio" && <button onClick={() => onPatch(item.id,{playMedia:!item.playMedia})}>{item.playMedia ? "Stop audio" : "Play audio"}</button>}
        {(item.kind === "perspective" || item.kind === "orthographic") &&
          <button onClick={() => viewCamera(activeCamera === item.id ? null : item.id)} disabled={!item.visible}>
            {activeCamera === item.id ? "Return to viewport" : "View through camera"}
          </button>}
      </>}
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

function canModifyDreiObject(item: SceneImport) {
  return !item.cloud && !item.decal && !item.source && !["perspective","orthographic","sky","stars","environment","contact","accumulative","shadow","grid","spot","lightformer","reflection","crystal","mirror","monitor","screenFeed","webcamFeed","label","screenLabel","sizedLabel","sprite","points","sparkle","instances","sampled","line","segments","quadratic","cubic","spline","text","text3d","billboard","metaballs"].includes(item.kind ?? "");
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
