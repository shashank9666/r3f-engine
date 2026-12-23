import {useEffect,useState} from "react";
import {shotFramesPerSecond,type ShotCut} from "../ShotCuts";

export function ShotCutEditor({time,duration,cameras,cuts,preview,setPreview,onAdd,onRemove,seek,locked}:{
  time:number;duration:number;cameras:{id:number;name:string}[];cuts:ShotCut[];preview:boolean;
  setPreview:(value:boolean)=>void;onAdd:(cut:ShotCut)=>void;onRemove:(frame:number)=>void;
  seek:(seconds:number)=>void;locked:boolean;
}) {
  const [camera,setCamera]=useState<number|null>(null);
  const [frame,setFrame]=useState(1);
  useEffect(()=>setFrame(Math.floor(time*shotFramesPerSecond+1e-8)+1),[time]);
  const currentCamera=cameras.find(c=>c.id===camera)??cameras[0];
  const last=Math.floor(duration*shotFramesPerSecond+1e-8)+1;
  const valid=!!currentCamera&&Number.isSafeInteger(frame)&&frame>=1&&frame<=last;
  return <div className="shot-cut-bar" aria-label="Camera cuts">
    <strong>Camera cuts · 24 fps</strong>
    <label>Cut frame <input aria-label="Camera cut frame" type="number" min="1" max={last} step="1" value={Number.isNaN(frame)?"":frame}
      disabled={locked} onChange={e=>setFrame(e.currentTarget.valueAsNumber)}/></label>
    <label>Camera <select aria-label="Cut camera" disabled={locked||!cameras.length} value={currentCamera?.id??""}
      onChange={e=>setCamera(Number(e.currentTarget.value))}>
      {!cameras.length&&<option value="">Add a camera first</option>}
      {cameras.map(c=><option key={c.id} value={c.id}>{c.name}</option>)}
    </select></label>
    <button disabled={locked||!valid} onClick={()=>{if(valid)onAdd({frame:frame-1,cameraId:currentCamera.id});}}>Set cut</button>
    <label><input type="checkbox" checked={preview} disabled={locked||!cuts.length} onChange={e=>setPreview(e.currentTarget.checked)}/> Preview cuts</label>
    <div className="shot-cut-list">{cuts.map(cut=><span key={cut.frame}>
      <button disabled={locked} onClick={()=>seek(cut.frame/shotFramesPerSecond)}>F{cut.frame+1} · {cameras.find(c=>c.id===cut.cameraId)?.name??"Missing camera"}</button>
      <button aria-label={"Remove cut at frame "+(cut.frame+1)} disabled={locked} onClick={()=>onRemove(cut.frame)}>×</button>
    </span>)}</div>
  </div>;
}
