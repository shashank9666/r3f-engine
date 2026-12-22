import { RoundedBox, TransformControls } from "@react-three/drei";
import { useState } from "react";
import type { Group } from "three";
import type { PreviewAsset } from "../AnimationAsset";

export type SceneImport = {
  id: number;
  name: string;
  position: [number, number, number];
  rotation: [number, number, number];
  scale: [number, number, number];
  visible: boolean;
  asset?: PreviewAsset;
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
  const content = <group ref={setGroup} name={item.name} position={item.position} rotation={item.rotation}
    scale={item.scale} visible={item.visible}
    onClick={e => { if (!item.visible || e.delta > 4) return; e.stopPropagation(); select(); }}>
    {item.asset ? <primitive object={item.asset.scene} dispose={null} />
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
      <select aria-label="Drei transform tool" value={mode} onChange={e => onMode(e.currentTarget.value as SceneTool)}>
        <option value="translate">Move</option><option value="rotate">Rotate</option><option value="scale">Scale</option>
      </select>
      <label><input type="checkbox" checked={item.visible} onChange={e => onPatch(item.id,{visible:e.currentTarget.checked})} /> Visible</label>
      <button onClick={() => onRemove(item.id)}>Remove</button>
    </div>}
  </section>;
}
