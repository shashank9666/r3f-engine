import { Cloud, Clouds, Decal, RoundedBox, TransformControls } from "@react-three/drei";
import { createPortal, useFrame, useThree } from "@react-three/fiber";
import { Suspense, useEffect, useMemo, useRef, useState } from "react";
import { CanvasTexture, Mesh, MeshBasicMaterial, Object3D, Raycaster, SRGBColorSpace, Vector2, Vector3, type Group } from "three";
import { localCloudSprite } from "../DreiEnvironment";
import type { PreviewAsset } from "../AnimationAsset";

export type SceneImport = {
  id: number;
  name: string;
  position: [number, number, number];
  rotation: [number, number, number];
  scale: [number, number, number];
  visible: boolean;
  asset?: PreviewAsset;
  cloud?: { color: string; opacity: number; density: number };
  decal?: DecalPlacement;
  decalSize?: number;
};
export type SceneTool = "translate" | "rotate" | "scale";
export type SceneTransform = Pick<SceneImport, "position" | "rotation" | "scale">;

export function SceneImportObject({ item, selected, mode, select, update }: {
  item: SceneImport; selected: boolean; mode: SceneTool; select: () => void;
  update: (patch: SceneTransform) => void;
}) {
  const [group, setGroup] = useState<Group | null>(null);
  function commitTransform() {
    const object = group;
    if (!object) return;
    update({ position: object.position.toArray(),
      rotation: [object.rotation.x, object.rotation.y, object.rotation.z], scale: object.scale.toArray() });
  }
  if (item.decal) return <SceneDecal item={item} placement={item.decal} />;
  const content = <group ref={setGroup} name={item.name} position={item.position} rotation={item.rotation}
    scale={item.scale} visible={item.visible}
    onClick={e => { if (!item.visible || e.delta > 4) return; e.stopPropagation(); select(); }}>
    {item.asset ? <primitive object={item.asset.scene} dispose={null} />
      : item.cloud ? <Suspense fallback={null}>
        <Clouds texture={localCloudSprite()} material={MeshBasicMaterial} limit={16} frustumCulled={false}>
          <Cloud seed={item.id + 38} segments={14} bounds={[1.45, 0.6, 0.85]} volume={item.cloud.density}
            smallestVolume={0.45} opacity={item.cloud.opacity} color={item.cloud.color} fade={5} />
        </Clouds>
      </Suspense>
      : <RoundedBox args={[1.3, 1.3, 1.3]} radius={0.17} smoothness={4} castShadow receiveShadow>
          <meshStandardMaterial color="#62ceb7" roughness={0.42} />
        </RoundedBox>}
  </group>;

  // Keep the object mounted when selection changes to preserve resources and pose.
  return <>
    {content}
    {selected && item.visible && group && <TransformControls object={group} mode={mode} size={0.85} onMouseUp={commitTransform} />}
  </>;
}

export function DreiScenePanel({ items, selected, mode, onMode, onSelect, onPatch, onRemove }: {
  items: SceneImport[]; selected: number | null; mode: SceneTool; onMode: (v: SceneTool) => void;
  onSelect: (id: number) => void; onPatch: (id: number, patch: Partial<SceneImport>) => void;
  onRemove: (id: number) => void;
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

export type DecalPlacement = {
  actorKey: number;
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
      const hit = ray.intersectObjects(scene.children, true).find(candidate =>
        candidate.object instanceof Mesh && candidate.object.visible && Number.isInteger(candidate.object.userData.sceneActorKey) && candidate.face);
      if (!hit?.face) return;
      const facing = new Object3D();
      facing.lookAt(hit.face.normal);
      placeRef.current({actorKey: hit.object.userData.sceneActorKey, position: hit.object.worldToLocal(hit.point.clone()).toArray(),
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
    scene.traverse(o => { if (o instanceof Mesh && o.userData.sceneActorKey === placement.actorKey) candidate = o; });
    if (candidate !== mesh) setMesh(candidate);
  });
  const size = item.decalSize ?? 0.85;
  return mesh && item.visible ? createPortal(
    <Decal name={item.name} position={placement.position} rotation={placement.rotation}
      scale={[size, size, Math.min(0.3, size * 0.28)]} depthTest polygonOffsetFactor={-6}>
      <meshBasicMaterial map={tex} transparent depthWrite={false} polygonOffset polygonOffsetFactor={-6} />
    </Decal>, mesh) : null;
}
