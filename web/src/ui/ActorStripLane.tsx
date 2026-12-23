import { actorStripSpan } from "../ActorTrack";
import { shotFramesPerSecond } from "../ShotCuts";
import type { SceneImport } from "../drei-editor/SceneImports";

export function ActorStripLane({items,duration,time,locked,selected,seek}:{items:SceneImport[];duration:number;time:number;
  locked:boolean;selected:number|null;seek:(id:number,seconds:number)=>void}) {
  const frames=Math.max(1,Math.floor(duration*shotFramesPerSecond+1e-8)+1);
  const percent=(n:number)=>100*n/frames+"%";
  return <section className="actor-strip-lane" aria-label="Actor clip lanes">
    {items.filter(item=>item.asset&&item.track?.strips).map(item=><div key={item.id} className="actor-strip-lane__row">
      <span title={item.name}>{item.name}</span>
      <div className="actor-strip-lane__bar">
        <i style={{left:percent(time*shotFramesPerSecond)}} aria-hidden="true" />
        {item.track!.strips!.map((strip,i,lane)=>{
          if(strip.startFrame>=frames)return null;
          const clip=item.asset!.clips[strip.clip];
          if(!clip)return null;
          const untilNext=(lane[i+1]?.startFrame??frames)-strip.startFrame;
          const span=Math.min(frames-strip.startFrame,untilNext,Math.max(strip.fade,actorStripSpan(strip,clip.duration)));
          const name=clip.name||"Clip "+(strip.clip+1);
          return <button key={strip.startFrame} style={{left:percent(strip.startFrame),width:percent(span)}}
            type="button" disabled={locked} aria-label={item.name+": "+name+" at frame "+(strip.startFrame+1)}
            className={item.id===selected?"is-selected":""} title={name+" • frame "+(strip.startFrame+1)+" • "+strip.fade+" fade frames"}
            onClick={()=>seek(item.id,strip.startFrame/shotFramesPerSecond)}>{name}</button>;
        })}
      </div>
    </div>)}
  </section>;
}
