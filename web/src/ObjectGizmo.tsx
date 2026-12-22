import { TransformControls } from "@react-three/drei";
import { useThree } from "@react-three/fiber";
import { useEffect, useRef } from "react";
import { Euler, MathUtils, Object3D, Quaternion, Vector2, Vector3 } from "three";
import type { SceneTool } from "./drei-editor/SceneImports";

export function isEditingField(target: EventTarget | null) {
  return target instanceof HTMLElement &&
    (target.isContentEditable || !!target.closest("input,textarea,select,[role='dialog']"));
}

/** Shared by authored Rapier actors and editor-only objects. Dragging the
 * gizmo and Blender-style hotkeys both commit through the same state path. */
export function ObjectGizmo({ target, mode, commit, uniform=false, show=true }: {
  target: Object3D; mode: SceneTool; commit: () => void; uniform?: boolean; show?: boolean;
}) {
  const {camera,gl,controls} = useThree();
  const callbacks = useRef({commit,uniform,mode});
  callbacks.current = {commit,uniform,mode};
  const originalScale = useRef(1);
  useEffect(() => {
    const canvas=gl.domElement;
    type Axis = "x"|"y"|"z";
    type Operation = {
      mode:SceneTool; start:Vector2; position:Vector3; scale:Vector3; rotation:Quaternion;
      axis?:Axis; usedPointer:boolean; wasEnabled?:boolean;
    };
    let operation: Operation | null=null;
    let pointer: Vector2 | null=null;
    const nav = controls as {enabled?:boolean} | null;
    function move(e:PointerEvent) {
      if (!pointer) pointer = new Vector2();
      pointer.set(e.clientX,e.clientY);
      if (!operation) return;
      const op = operation;
      op.usedPointer = true;
      const dx=pointer.x-op.start.x, dy=pointer.y-op.start.y;
      const axis = op.axis ? new Vector3(op.axis==="x"?1:0,op.axis==="y"?1:0,op.axis==="z"?1:0) : null;
      const rect=canvas.getBoundingClientRect();
      const pivot=target.parent ? target.parent.localToWorld(op.position.clone()) : op.position.clone();
      const right = new Vector3(1,0,0).applyQuaternion(camera.getWorldQuaternion(new Quaternion()));
      const up = new Vector3(0,1,0).applyQuaternion(camera.getWorldQuaternion(new Quaternion()));
      if (op.mode === "translate") {
        const ndc=pivot.clone().project(camera);
        const screen = ndc.clone().add(new Vector3(2*dx/rect.width,-2*dy/rect.height,0)).unproject(camera);
        const offset=screen.sub(pivot);
        if (axis) {
          const unitScreen=pivot.clone().add(axis).project(camera).sub(ndc);
          unitScreen.x*=rect.width/2;unitScreen.y*=-rect.height/2;unitScreen.z=0;
          const amount=unitScreen.lengthSq()>1 ? (dx*unitScreen.x+dy*unitScreen.y)/unitScreen.lengthSq() : offset.dot(axis);
          offset.copy(axis.multiplyScalar(amount));
        }
        const next=pivot.add(offset);
        target.position.copy(target.parent ? target.parent.worldToLocal(next) : next);
      } else if (op.mode === "rotate") {
        const normal=axis ?? right.cross(up).normalize();
        if (target.parent) normal.applyQuaternion(target.parent.getWorldQuaternion(new Quaternion()).invert());
        target.quaternion.copy(op.rotation).premultiply(new Quaternion().setFromAxisAngle(normal,MathUtils.degToRad((dx-dy)*0.45)));
      } else {
        const factor=MathUtils.clamp(Math.exp((dx-dy)/165),0.02,50);
        target.scale.copy(op.scale);
        if (op.axis && !callbacks.current.uniform) target.scale[op.axis]*=factor;
        else target.scale.multiplyScalar(factor);
      }
      target.updateMatrixWorld(true);
    }
    function finish(save:boolean) {
      if (!operation) return;
      const op=operation; operation=null;
      if (nav && op.wasEnabled !== undefined) nav.enabled=op.wasEnabled;
      canvas.classList.remove("is-hot-transform");
      if (save && op.usedPointer) callbacks.current.commit();
      else { target.position.copy(op.position);target.quaternion.copy(op.rotation);target.scale.copy(op.scale); }
    }
    function key(e:KeyboardEvent) {
      if (isEditingField(e.target) || e.ctrlKey || e.altKey || e.metaKey) return;
      const k=e.key.toLowerCase();
      if (operation) {
        if (k==="escape" || k==="enter") {e.preventDefault();finish(k==="enter");return;}
        if (k==="x" || k==="y" || k==="z") { e.preventDefault(); operation.axis=operation.axis===k?undefined:k; return; }
        return;
      }
      if (e.repeat || e.shiftKey || !["g","r","s"].includes(k)) return;
      const rect=canvas.getBoundingClientRect();
      const start=pointer?.clone() ?? new Vector2(rect.x+rect.width/2,rect.y+rect.height/2);
      if (start.x<rect.left||start.x>rect.right||start.y<rect.top||start.y>rect.bottom) return;
      const nextMode=k==="g"?"translate":k==="r"?"rotate":"scale";
      e.preventDefault();
      operation={mode:nextMode,start,position:target.position.clone(),rotation:target.quaternion.clone(),
        scale:target.scale.clone(),usedPointer:false,wasEnabled:nav?.enabled};
      if (nav) nav.enabled=false;
      canvas.classList.add("is-hot-transform");
    }
    function click(e:PointerEvent) {
      if (!operation || e.target !== canvas || (e.button!==0 && e.button!==2)) return;
      e.preventDefault();e.stopImmediatePropagation();finish(e.button===0);
    }
    window.addEventListener("pointermove",move);
    window.addEventListener("pointerdown",click,true);
    window.addEventListener("keydown",key);
    return ()=>{window.removeEventListener("pointermove",move);window.removeEventListener("pointerdown",click,true);
      window.removeEventListener("keydown",key);finish(false);};
  },[target,camera,gl,controls]);
  return show ? <TransformControls object={target} mode={mode} size={0.95} space={mode === "scale" ? "local" : "world"}
    onMouseDown={() => { originalScale.current=target.scale.x; }}
    onObjectChange={() => {
      if (!uniform || mode!=="scale") return;
      const prev=originalScale.current;
      const all=target.scale.toArray();
      const value=all.reduce((a,b)=> Math.abs(b-prev)>Math.abs(a-prev)?b:a,prev);
      target.scale.setScalar(Math.max(.001,value));
      originalScale.current=target.scale.x;
    }}
    onMouseUp={commit} /> : null;
}

export function eulerTuple(object: Object3D): [number,number,number] {
  const angle = new Euler().setFromQuaternion(object.getWorldQuaternion(new Quaternion()),"XYZ");
  return [angle.x,angle.y,angle.z];
}
