import { useEffect, useState, type RefObject } from "react";

export function EditorTimeline({playing,clock,revision,animation,duration,time,seek}:{
  playing:boolean;clock:RefObject<number>;revision:number;animation:boolean;duration:number;time:number;seek:(t:number)=>void;
}) {
  const [step,setStep]=useState(0);
  useEffect(()=>{
    setStep(clock.current);
    if(!playing || animation)return;
    const timer=window.setInterval(()=>setStep(clock.current),75);
    return ()=>{window.clearInterval(timer);setStep(clock.current);};
  },[playing,clock,animation,revision]);
  const fps=animation?24:60;
  const current=animation?Math.round(time*fps)+1:step+1;
  const end=animation?Math.max(1,Math.round(duration*fps)+1):Math.max(250,Math.ceil(current/120)*120);
  const marks=Array.from({length:11},(_,i)=>1+Math.floor(i*(end-1)/10));
  function jump(frame:number){seek(Math.min(duration,Math.max(0,(frame-1)/fps)));}
  return <div className="editor-timeline" aria-label="Timeline">
    <div className="editor-timeline__controls">
      {animation && duration>0 && <div className="timeline-step">
        <button aria-label="First frame" title="First frame" onClick={()=>jump(1)}>«</button>
        <button aria-label="Previous frame" title="Previous frame" onClick={()=>jump(current-1)}>‹</button>
        <button aria-label="Next frame" title="Next frame" onClick={()=>jump(current+1)}>›</button>
        <button aria-label="Last frame" title="Last frame" onClick={()=>jump(end)}>»</button>
      </div>}
      <span title={animation ? "Animation frames at 24 FPS" : "Rapier simulation steps at 60 Hz"}>Frame <output aria-label="Current frame">{current}</output></span>
      <span className="timeline-bound">Start <b>1</b></span>
      <span className="timeline-bound">{animation ? "End" : "Display range"} <b>{end}</b></span>
    </div>
    <div className="editor-timeline__ruler">
      {animation && duration>0 && <input className="timeline-scrub" aria-label="Timeline time" type="range" min="0" max={duration}
          step={1/24} value={time} onChange={e=>seek(Number(e.currentTarget.value))} />}
      <div className="timeline-marks" aria-hidden="true">{marks.map((n,i)=><span key={i}>{n}</span>)}</div>
      <i aria-hidden="true" className="timeline-playhead" style={{left:(100*(current-1)/Math.max(1,end-1))+"%"}} />
    </div>
  </div>;
}
