import { useState } from "react";
import { Modal } from "./ui/Modal";
import { buildProductionPlan, productionSteps, profiles, type ProductionProfile } from "./ProductionPlan";
export function ProductionStudio({open,close,sceneName,hasAvatar,rig,addSet,importProp,render}:{
  open:boolean;close:()=>void;sceneName:string;hasAvatar:boolean;rig:()=>void;addSet:()=>void;importProp:()=>void;
  render:(profile:ProductionProfile,seconds:number,audio?:File)=>void;
}){
  const [title,setTitle]=useState("");
  const [hook,setHook]=useState("");
  const [caption,setCaption]=useState("");
  const [credits,setCredits]=useState("");
  const [seconds,setSeconds]=useState(15);
  const [profile,setProfile]=useState<ProductionProfile>("film");
  const [audio,setAudio]=useState<File>();
  const valid=Number.isFinite(seconds)&&seconds>=.25;
  function save(){
    const payload=buildProductionPlan({title:title||sceneName,hook,caption,credits,seconds,profile});
    const url=URL.createObjectURL(new Blob([JSON.stringify(payload,null,2)],{type:"application/json"}));
    const a=document.createElement("a");a.href=url;a.download="r3f-production-plan.json";a.click();
    window.setTimeout(()=>URL.revokeObjectURL(url),1000);
  }
  return <Modal open={open} onClose={close} title="Production Studio"
    subtitle="From scene and rig to workprint, sound and social drafts." icon="film" size="lg">
    <div className="production-workflows">
      {productionSteps.map((s,i)=><section key={s.id}>
        <small>{s.id}</small><b>{s.title}</b><p>{s.summary}</p>
        {i===0&&<div><button type="button" onClick={addSet}>Add starter set</button> <button type="button" onClick={importProp}>Import set asset</button></div>}
        {i===1&&<button type="button" onClick={()=>setProfile("film")}>Use workprint preset</button>}
        {i===2&&<button type="button" onClick={rig}>{hasAvatar?"Open rig controls":"Import avatar"}</button>}
        {i===3&&<label>Optional mastered track<input aria-label="Mastered audio track" type="file" accept="audio/*,.wav,.mp3,.ogg,.m4a,.flac" onChange={e=>setAudio(e.currentTarget.files?.[0])}/></label>}
        {i===4&&<button type="button" onClick={()=>setProfile("instagram")}>Use Reels preset</button>}
        {i===5&&<button type="button" onClick={()=>setProfile("youtube")}>Use Shorts preset</button>}
      </section>)}
    </div>
    <div className="production-fields">
      <label>Title<input value={title} placeholder={sceneName} maxLength={120} onChange={e=>setTitle(e.target.value)}/></label>
      <label>Opening hook<input value={hook} maxLength={240} onChange={e=>setHook(e.target.value)}/></label>
      <label>Caption / description<textarea value={caption} maxLength={3000} onChange={e=>setCaption(e.target.value)}/></label>
      <label>Sound source and license credits<textarea value={credits} maxLength={4500} onChange={e=>setCredits(e.target.value)}/></label>
      <label>Export profile<select aria-label="Production profile" value={profile} onChange={e=>setProfile(e.target.value as ProductionProfile)}>
        {Object.entries(profiles).map(([k,p])=><option key={k} value={k}>{p.label}</option>)}
      </select></label>
      <label>Duration (seconds)<input type="number" min=".25" step="any" value={Number.isNaN(seconds)?"":seconds} onChange={e=>setSeconds(e.target.valueAsNumber)}/></label>
    </div>
    <p className="production-note">{profile==="film"?"Uses the full Rendered viewport.":"Records the center 9:16 crop, without stretching. Center your subject before recording."} {audio?"A local audio master is attached for this export.":""} No accounts, uploads, or paid generation are triggered.</p>
    <div className="video-export-actions"><button type="button" disabled={!valid} onClick={save}>Download production plan</button>
      <button type="button" className="primary" disabled={!valid} onClick={()=>render(profile,seconds,audio)}>Review render settings</button></div>
  </Modal>;
}
