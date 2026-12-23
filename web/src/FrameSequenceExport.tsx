import { useFrame } from "@react-three/fiber";
import { useEffect, useRef, useState, type RefObject } from "react";
import { Modal } from "./ui/Modal";
import { sequenceFrame, sequenceRates, validateSequenceRange, type SequenceRange } from "./FrameSequence";

type Step = {seconds:number; sampled:boolean; cameraId:number|null; readyTicks:number; read:(canvas:HTMLCanvasElement)=>void; fail:(reason:unknown)=>void; seek:(seconds:number)=>void};
type StepRef = RefObject<Step|null>;
type PickerWindow = Window & {showDirectoryPicker?: (options:{mode:"readwrite";id:string})=>Promise<FileSystemDirectoryHandle>};
export const canExportFrameSequence = () => !!(window as PickerWindow).showDirectoryPicker;

export function SequenceFramePass({step,enabled}:{step:StepRef;enabled:boolean}) {
  useFrame(({camera})=>{
    const frame=step.current;
    if(!enabled||!frame||frame.sampled)return;
    if(frame.cameraId!==null){
      if(camera.userData.r3fShotId!==frame.cameraId){frame.readyTicks=0;return;}
      // Let the composer see the newly selected camera before sampling.
      if(++frame.readyTicks<2)return;
    }
    try {frame.seek(frame.seconds);frame.sampled=true;}
    catch(error){step.current=null;frame.fail(error);}
  },-0.5);
  useFrame(({gl})=>{
    const frame=step.current;
    if(!enabled||!frame?.sampled)return;
    step.current=null;
    frame.read(gl.domElement);
  },3);
  return null;
}

async function writeFile(dir:FileSystemDirectoryHandle,name:string,data:Blob|string) {
  const writer=await (await dir.getFileHandle(name,{create:true})).createWritable();
  try{await writer.write(data);await writer.close();}
  catch(error){await writer.abort().catch(()=>{});throw error;}
}

export function useFrameSequenceExport({prepare,restore,notify}:{
  prepare:()=>void;restore:()=>void;notify:(kind:"success"|"error"|"info",message:string)=>void;
}) {
  const step=useRef<Step|null>(null);
  const active=useRef<AbortController|null>(null);
  const alive=useRef(true);
  const [progress,setProgress]=useState<{done:number;total:number}|null>(null);
  useEffect(()=>{alive.current=true;return()=>{alive.current=false;active.current?.abort();};},[]);

  async function start(range:SequenceRange,clip:{name:string;duration:number},seek:(seconds:number)=>void, shots?:{
    choose:(seconds:number)=>number|null; cuts:readonly {frame:number;cameraId:number;cameraName:string}[]; fps:number;
  }) {
    if(active.current)return;
    const controller=new AbortController();
    active.current=controller;
    let prepared=false;
    let folderName:string|undefined;
    let done=0;
    const signal=controller.signal;
    try {
      const total=validateSequenceRange(range,clip.duration);
      if(!canExportFrameSequence())throw Error("Use desktop Chrome or Edge to export a PNG folder.");
      const parent=await (window as PickerWindow).showDirectoryPicker!({mode:"readwrite",id:"r3f-frame-sequence"});
      signal.throwIfAborted();
      folderName="r3f-frames-"+crypto.randomUUID();
      const output=await parent.getDirectoryHandle(folderName,{create:true});
      const copy=document.createElement("canvas");
      const context=copy.getContext("2d",{alpha:false});
      if(!context)throw Error("Could not allocate the capture canvas.");
      let width=0,height=0;
      const capture=(seconds:number)=>new Promise<Blob>((resolve,reject)=>{
        signal.throwIfAborted();
        const cameraId=shots?.choose(seconds)??null;
        const abort=()=>finish(signal.reason);
        const timeout=window.setTimeout(()=>finish(Error("The rendered viewport did not supply a frame.")),20000);
        const finish=(error:unknown,blob?:Blob)=>{
          window.clearTimeout(timeout);
          signal.removeEventListener("abort",abort);
          if(step.current===request)step.current=null;
          if(blob)resolve(blob);else reject(error);
        };
        const request:Step={seconds,seek,sampled:false,cameraId,readyTicks:0,fail:finish,read:surface=>{
          try {
            if(!width){width=copy.width=surface.width;height=copy.height=surface.height;}
            if(width<2||height<2||width!==surface.width||height!==surface.height){
              throw Error("The viewport changed size during export. Keep its size fixed and try again.");
            }
            // Copy before the browser presents the completed WebGL frame.
            context.clearRect(0,0,width,height);
            context.drawImage(surface,0,0);
            copy.toBlob(blob=>blob?finish(null,blob):finish(Error("Could not encode the viewport frame.")),"image/png");
          }catch(error){finish(error);}
        }};
        signal.addEventListener("abort",abort,{once:true});
        step.current=request;
      });
      prepare();prepared=true;setProgress({done,total});
      for(let frame=range.first;frame<=range.last;frame++){
        const sample=sequenceFrame(frame,range.fps);
        const blob=await capture(sample.seconds);
        signal.throwIfAborted();
        await writeFile(output,sample.file,blob);
        done++;
        if(done===total||done%4===0)setProgress({done,total});
      }
      signal.throwIfAborted();
      await writeFile(output,"sequence.json",JSON.stringify({
        format:"r3f-png-sequence",version:1,clip:clip.name,firstFrame:range.first,lastFrame:range.last,
        frameCount:total,framesPerSecond:range.fps,width,height,timeOrigin:"clip",filenamePattern:"frame_%06d.png",audio:false,
        ...(shots?{cameraCutFramesPerSecond:shots.fps,cameraCuts:shots.cuts}:{})
      },null,2)+"\n");
      if(alive.current)notify("success",`Saved ${total} PNG frames and sequence.json in ${folderName}.`);
    }catch(error){
      if(!alive.current)return;
      const message=error instanceof Error?error.message:"PNG sequence export failed.";
      if(signal.aborted)notify("info",`Export stopped after ${done} frames.${folderName?" Partial folder: "+folderName:""}`);
      else if(!(error instanceof DOMException && error.name==="AbortError"))
        notify("error",message+(folderName?` Partial folder: ${folderName}`:""));
    }finally{
      active.current=null;
      if(prepared&&alive.current){restore();setProgress(null);}
    }
  }
  return {step,progress,start,stop:()=>active.current?.abort()};
}

export function FrameSequenceDialog({open,close,start,duration,clipName,hasCuts=false}:{
  open:boolean;close:()=>void;start:(range:SequenceRange,useCuts:boolean)=>void;duration:number;clipName:string;hasCuts?:boolean;
}) {
  const [range,setRange]=useState<SequenceRange>({first:0,last:0,fps:24});
  const [useCuts,setUseCuts]=useState(true);
  useEffect(()=>{if(open){setRange({first:0,last:Math.min(35999,Math.floor(duration*24+1e-6)),fps:24});setUseCuts(true);}},[open,duration]);
  let error:string|undefined;
  let total=0;
  try{total=validateSequenceRange(range,duration);}catch(e){error=(e as Error).message;}
  return <Modal open={open} onClose={close} title="Export PNG Sequence" subtitle={clipName} icon="film" size="sm">
    <form className="video-export-options" onSubmit={e=>{e.preventDefault();if(!error)start(range,hasCuts&&useCuts);}}>
      <label>Frame rate <select aria-label="PNG frames per second" value={range.fps} onChange={e=>{
        const fps=Number(e.currentTarget.value);
        setRange({fps,first:0,last:Math.min(35999,Math.floor(duration*fps+1e-6))});
      }}>{sequenceRates.map(rate=><option key={rate}>{rate}</option>)}</select></label>
      <label>First frame <input type="number" min="0" step="1" required value={Number.isNaN(range.first)?"":range.first}
        onChange={e=>setRange({...range,first:e.currentTarget.valueAsNumber})}/></label>
      <label>Last frame <input type="number" min="0" step="1" required value={Number.isNaN(range.last)?"":range.last}
        onChange={e=>setRange({...range,last:e.currentTarget.valueAsNumber})}/></label>
      {hasCuts&&<label><input type="checkbox" checked={useCuts} onChange={e=>setUseCuts(e.currentTarget.checked)}/> Use timeline camera cuts</label>}
      <small>{error??`${total} numbered PNGs at the current viewport resolution. Samples the selected clip at frame / fps, with Rendered view effects and no editor guides. Audio and live simulation are not included.`}</small>
      <div className="video-export-actions"><button type="button" onClick={close}>Cancel</button><button type="submit" className="primary" disabled={!!error}>Choose output folder</button></div>
    </form>
  </Modal>;
}
