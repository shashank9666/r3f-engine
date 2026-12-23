import { useState } from "react";
import { actorStripsSchema, actorStripSpan, validateActorStripSources, type ActorStrip, type ActorTrack } from "../ActorTrack";

export function ActorStripEditor({track,clips,change,locked}:{track:ActorTrack;
  clips:ReadonlyArray<{name:string;duration:number}>;change:(value:ActorTrack)=>void;locked:boolean}) {
  const [source,setSource]=useState(track.clip);
  const [error,setError]=useState("");
  const frameMax=1_000_000;
  const strips=track.strips??[];
  function commit(next:ActorStrip[]){
    const sorted=[...next].sort((a,b)=>a.startFrame-b.startFrame).map((s,i)=>i===0?{...s,fade:0}:s);
    try {
      const parsed=actorStripsSchema.parse(sorted);
      validateActorStripSources(parsed,clips);
      setError("");
      change({...track,strips:parsed});
    }catch(e){
      setError(e instanceof Error&&"issues" in e?"Use distinct start frames, non-overlapping transitions, and valid source trims.":String(e instanceof Error?e.message:e));
    }
  }
  function edit(i:number,patch:Partial<ActorStrip>){
    commit(strips.map((s,j)=>j===i?{...s,...patch}:s));
  }
  function value(label:string,n:number,min:number,max:number,step:number,apply:(v:number)=>void) {
    return <label className="object-number"><span>{label}</span>
      <input key={n} aria-label={label} type="number" defaultValue={n} min={min} max={max} step={step} onBlur={event=>{
        const input=event.currentTarget;
        const next=input.valueAsNumber;
        input.value=String(n);
        if(Number.isFinite(next)&&next>=min&&next<=max&&next!==n&&(step!==1||Number.isInteger(next)))apply(next);
      }} onKeyDown={e=>{if(e.key==="Enter")e.currentTarget.blur();}} />
    </label>;
  }
  if(!track.strips)return <button disabled={locked||!(clips[track.clip]?.duration>0)} onClick={()=>{
    const first={clip:track.clip,startFrame:track.startFrame,inFrame:0,speed:track.speed,fade:0};
    const blend=track.blend;
    // A lane needs distinct start frames. Keep the legacy track untouched for switching back.
    commit(blend&&clips[blend.clip]?.duration>0?[first,{
      clip:blend.clip,startFrame:Math.max(first.startFrame+1,blend.startFrame),inFrame:0,speed:track.speed,fade:blend.frames
    }]:[first]);
  }}>Enable Clip Strips</button>;
  const options=clips.map((clip,i)=>clip.duration>0?<option key={i} value={i}>{clip.name||"Clip "+(i+1)}</option>:null);
  return <fieldset className="actor-strip-editor" disabled={locked} aria-label="Actor clip strips">
    <small>Frames are one-based at 24 fps. Between strips, the prior pose holds.</small>
    <label>Add clip <select aria-label="Source clip for new strip" value={source} onChange={e=>setSource(Number(e.currentTarget.value))}>{options}</select></label>
    <button disabled={strips.length>=64||!(clips[source]?.duration>0)} onClick={()=>{
      const end=strips.at(-1)!;
      commit([...strips,{clip:source,startFrame:Math.min(frameMax,end.startFrame+Math.max(end.fade,actorStripSpan(end,clips[end.clip].duration))),
        inFrame:0,speed:1,fade:0}]);
    }}>Add Clip Strip</button>
    {error&&<small role="alert">{error}</small>}
    {strips.map((strip,i)=>{
      const maxSource=Math.floor(clips[strip.clip].duration*24+1e-8);
      return <details key={strip.startFrame} open>
        <summary>Strip {i+1}: {clips[strip.clip].name||"Clip "+(strip.clip+1)}</summary>
        <label>Source <select aria-label={"Strip "+(i+1)+" source clip"} value={strip.clip} onChange={e=>
          edit(i,{clip:Number(e.currentTarget.value),inFrame:0,outFrame:undefined})}>{options}</select></label>
        {value("Strip "+(i+1)+" start frame",strip.startFrame+1,1,frameMax+1,1,n=>edit(i,{startFrame:n-1}))}
        {value("Strip "+(i+1)+" source in",strip.inFrame+1,1,maxSource+1,1,n=>edit(i,{inFrame:n-1}))}
        {value("Strip "+(i+1)+" source out", (strip.outFrame??maxSource)+1,strip.inFrame+1,maxSource+1,1,n=>edit(i,{outFrame:n-1}))}
        {strip.outFrame!==undefined&&<button onClick={()=>edit(i,{outFrame:undefined})}>Use Full Tail</button>}
        {value("Strip "+(i+1)+" speed",strip.speed,.05,8,.05,n=>edit(i,{speed:n}))}
        {i>0&&value("Strip "+(i+1)+" fade frames",strip.fade,0,240,1,n=>edit(i,{fade:n}))}
        <button aria-label={"Remove strip "+(i+1)} disabled={strips.length<=1} onClick={()=>commit(strips.filter((_,j)=>i!==j))}>Remove Strip</button>
      </details>;
    })}
    <button onClick={()=>{setError("");change({...track,strips:undefined});}}>Return to Single Clip</button>
  </fieldset>;
}
