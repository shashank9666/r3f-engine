import { useEffect, useRef, useState, type RefObject } from "react";
import { useFrame } from "@react-three/fiber";
import { Modal } from "./ui/Modal";
import { portraitCrop } from "./ProductionPlan";

type Writable = { write(chunk: Blob): Promise<void>; close(): Promise<void>; abort(): Promise<void> };
type PickerWindow = Window & {
  showSaveFilePicker?: (options: {suggestedName:string; types:{description:string;accept:Record<string,string[]>}[]}) =>
    Promise<{createWritable():Promise<Writable>}>;
};
export type VideoOptions = {
  duration: number | null; fps: number; bitrate: number; disk: boolean;
  startPlayback: boolean; hideGuides: boolean; aspect?: "viewport" | "portrait"; audio?: File;
};
const defaultOptions:VideoOptions={duration:null,fps:30,bitrate:12_000_000,disk:false,startPlayback:true,hideGuides:true};
const acceptedMime = ["video/webm;codecs=vp9","video/webm;codecs=vp8","video/webm"];

export function VideoExportDialog({ open, close, start, preset }: {
  open:boolean;close:()=>void;start:(options:VideoOptions)=>void;preset?:Partial<VideoOptions>;
}) {
  const canWrite=!!(window as PickerWindow).showSaveFilePicker;
  const [opts,setOpts]=useState({...defaultOptions,disk:canWrite});
  useEffect(()=>{if(open)setOpts({...defaultOptions,disk:canWrite,...preset});},[open,canWrite,preset]);
  return <Modal open={open} onClose={close} title="Render Video" subtitle="Record the same Rendered view and post effects shown in the editor." icon="film" size="sm">
    <form className="video-export-options" onSubmit={e=>{e.preventDefault();start(opts);}}>
      <label>Length <select aria-label="Video length" value={opts.duration===null?"manual":"timed"}
        onChange={e=>setOpts({...opts,duration:e.currentTarget.value==="manual"?null:30})}>
        <option value="manual">Until I stop</option><option value="timed">Set duration</option>
      </select></label>
      {opts.duration!==null && <label>Duration (seconds)<input aria-label="Duration (seconds)" type="number" min=".25" step="any" required
        value={Number.isNaN(opts.duration)?"":opts.duration} onChange={e=>setOpts({...opts,duration:e.currentTarget.valueAsNumber})}/></label>}
      <label>Frame rate <select aria-label="Video frame rate" value={opts.fps} onChange={e=>setOpts({...opts,fps:Number(e.currentTarget.value)})}>
        <option>24</option><option>30</option><option>60</option>
      </select></label>
      <label>Video bitrate <select aria-label="Video bitrate" value={opts.bitrate} onChange={e=>setOpts({...opts,bitrate:Number(e.currentTarget.value)})}>
        <option value={6_000_000}>6 Mbps</option><option value={12_000_000}>12 Mbps</option><option value={24_000_000}>24 Mbps</option>
      </select></label>
      <label><input type="checkbox" checked={opts.startPlayback} onChange={e=>setOpts({...opts,startPlayback:e.currentTarget.checked})} /> Start playback with recording</label>
      <label><input type="checkbox" checked={opts.hideGuides} onChange={e=>setOpts({...opts,hideGuides:e.currentTarget.checked})} /> Hide editor guides</label>
      {canWrite && <label><input type="checkbox" checked={opts.disk} onChange={e=>setOpts({...opts,disk:e.currentTarget.checked})} /> Stream to a file (recommended for long videos)</label>}
      <label>Frame <select aria-label="Video framing" value={opts.aspect??"viewport"} onChange={e=>setOpts({...opts,aspect:e.currentTarget.value==="portrait"?"portrait":"viewport"})}>
        <option value="viewport">Full viewport</option><option value="portrait">Portrait 9:16 center crop</option>
      </select></label>
      <label>Mastered audio (optional)<input aria-label="Mastered export audio" type="file" accept="audio/*,.wav,.mp3,.ogg,.m4a,.flac" onChange={e=>setOpts({...opts,audio:e.currentTarget.files?.[0]})}/></label>
      <small>{opts.audio ? "Using local audio: "+opts.audio.name : "No audio track selected."} Recorded in real time. Portrait is center-cropped, not stretched.</small>
      <div className="video-export-actions"><button type="button" onClick={close}>Cancel</button><button className="primary" type="submit">Start Recording</button></div>
    </form>
  </Modal>;
}

export type FrameClock = RefObject<null | ((now:number)=>void)>;
export function RenderedFrameObserver({ clock }:{clock:FrameClock}) {
  // Called after the shared base/composer render and any optional gizmo pass.
  useFrame(()=>clock.current?.(performance.now()),3);
  return null;
}

type CaptureSession={ stop:()=>void; cancel:()=>void };
export function useVideoCapture({ canvas, clock, prepare, notify }: {
  canvas:RefObject<HTMLCanvasElement|null>; clock:FrameClock;
  prepare:(options:VideoOptions|null)=>void; notify:(kind:"success"|"error"|"info",message:string)=>void;
}) {
  const active=useRef<CaptureSession|null>(null);
  const launching=useRef(false);
  const alive=useRef(true);
  const [busy,setBusy]=useState(false);
  const [time,setTime]=useState(0);
  useEffect(()=>{
    alive.current=true;
    return ()=>{alive.current=false; active.current?.cancel(); clock.current=null;};
  },[clock]);

  async function start(opts:VideoOptions) {
    if(active.current || launching.current)return;
    if(opts.duration!==null && (!Number.isFinite(opts.duration)||opts.duration<.25)){
      notify("error","Enter a duration of at least 0.25 seconds.");return;
    }
    const surface=canvas.current;
    const mime=typeof MediaRecorder!=="undefined" && (opts.audio ? ["video/webm;codecs=vp8,opus","video/webm;codecs=vp9,opus","video/webm"] : acceptedMime).find(m=>MediaRecorder.isTypeSupported(m));
    if(!surface?.captureStream || !mime){notify("error","This browser cannot record a WebM from the viewport.");return;}
    launching.current=true;
    let writer:Writable|undefined;
    let media:MediaStream|undefined;
    let rec:MediaRecorder|undefined;
    let audioContext:AudioContext|undefined;
    let audioSource:AudioBufferSourceNode|undefined;
    let audioResume:Promise<void>|undefined;
    let portraitSurface:HTMLCanvasElement|undefined;
    try{
      if(opts.audio){
        if(opts.audio.size>80*1024*1024)throw Error("Choose an audio master smaller than 80 MiB.");
        audioContext=new AudioContext();
        audioResume=audioContext.resume();
        void audioResume.catch(()=>{});
      }
      const fileName="r3f-render-"+Date.now()+".webm";
      const picker=(window as PickerWindow).showSaveFilePicker;
      if(opts.disk && picker){
        const handle=await picker.call(window,{suggestedName:fileName,types:[{description:"WebM video",accept:{"video/webm":[".webm"]}}]});
        writer=await handle.createWritable();
      }
      if(!alive.current){await writer?.abort();if(audioContext)void audioContext.close().catch(()=>{});return;}
      let captureSurface=surface;
      let drawFrame:()=>void=()=>{};
      if(opts.aspect==="portrait"){
        const first=portraitCrop(surface.width,surface.height);
        captureSurface=document.createElement("canvas");
        portraitSurface=captureSurface;
        captureSurface.setAttribute("aria-hidden","true");
        captureSurface.style.cssText="position:fixed;left:0;top:0;width:1px;height:1px;opacity:0;pointer-events:none";
        document.body.appendChild(captureSurface);
        captureSurface.width=first.width;captureSurface.height=first.height;
        const dst=captureSurface.getContext("2d");
        if(!dst)throw Error("Could not allocate the portrait capture surface.");
        const w=first.width,h=first.height;
        drawFrame=()=>{
          if(surface.width<2||surface.height<2)return;
          const sw=Math.min(surface.width,surface.height*9/16),sh=sw*16/9;
          dst.drawImage(surface,(surface.width-sw)/2,(surface.height-sh)/2,sw,sh,0,0,w,h);
        };
        drawFrame();
      }
      media=captureSurface.captureStream(portraitSurface?0:opts.fps);
      const portraitTrack=portraitSurface?media.getVideoTracks()[0] as CanvasCaptureMediaStreamTrack:undefined;
      if(portraitTrack&&typeof portraitTrack.requestFrame!=="function")throw Error("This browser cannot capture the portrait frame surface.");
      const stream=media;
      if(audioContext&&opts.audio){
        await audioResume;
        const decoded=await audioContext.decodeAudioData(await opts.audio.arrayBuffer());
        const dest=audioContext.createMediaStreamDestination();
        audioSource=audioContext.createBufferSource();
        audioSource.buffer=decoded;audioSource.connect(dest);
        for(const track of dest.stream.getAudioTracks())stream.addTrack(track);
      }
      rec=new MediaRecorder(stream,{mimeType:mime,videoBitsPerSecond:opts.bitrate,...(opts.audio?{audioBitsPerSecond:128000}:{})});
      const controller=rec;
      const chunks:BlobPart[]=[];
      let bytes=0;
      let stopped=false;
      let cancelled=false;
      let failure:unknown;
      let writeQueue=Promise.resolve();
      let startAt=0;
      let watchdog:number|undefined;
      let limiter:number|undefined;
      const cleanup=()=>{
        clock.current=null;
        active.current=null;
        stream.getTracks().forEach(track=>track.stop());
        portraitSurface?.remove();
        if(audioContext)void audioContext.close().catch(()=>{});
        if(watchdog!==undefined)window.clearTimeout(watchdog);
        if(limiter!==undefined)window.clearInterval(limiter);
        if(alive.current){setBusy(false);prepare(null);}
      };
      const stop=()=>{
        if(stopped)return;
        stopped=true;
        if(controller.state!=="inactive")controller.stop();
        else void finish();
      };
      async function finish(){
        cleanup();
        try{
          await writeQueue;
          if(cancelled||failure||!bytes){
            await writer?.abort();
            if(!cancelled) throw failure ?? Error("No frames were captured.");
            return;
          }
          if(writer)await writer.close();
          else {
            const url=URL.createObjectURL(new Blob(chunks,{type:mime as string}));
            const link=document.createElement("a");
            link.href=url;link.download=fileName;
            document.body.appendChild(link);link.click();link.remove();
            window.setTimeout(()=>URL.revokeObjectURL(url),30000);
          }
          if(alive.current)notify("success","Video saved as "+fileName+".");
        }catch(e){if(alive.current)notify("error",e instanceof Error?e.message:"Video could not be saved.");}
      }
      controller.ondataavailable=event=>{
        if(!event.data.size||cancelled)return;
        bytes+=event.data.size;
        if(writer)writeQueue=writeQueue.then(async()=>{if(!failure)await writer!.write(event.data);}).catch(e=>{failure=e;stop();});
        else chunks.push(event.data);
      };
      controller.onstop=()=>void finish();
      controller.onerror=()=>{failure=Error("The browser stopped encoding. Keep the editor tab visible during recording.");stop();};
      active.current={stop,cancel:()=>{cancelled=true;stop();}};
      setTime(0);setBusy(true);
      let lastUi=-1;
      // Wait for the first frame rendered with the export's viewport mode and guides.
      let frames=0, nextPortraitFrame=0;
      const portraitInterval=1000/opts.fps;
      clock.current=now=>{
        if(portraitTrack && (!startAt || now>=nextPortraitFrame)){
          try{
            if(startAt)portraitTrack.requestFrame();
            drawFrame();
          }catch(e){failure=e;stop();return;}
          nextPortraitFrame=nextPortraitFrame ? Math.max(nextPortraitFrame+portraitInterval,now) : now+portraitInterval;
        }
        if(!startAt){
          if(++frames<2)return;
          startAt=now;
          try{controller.start(1000);audioSource?.start();portraitTrack?.requestFrame();}
          catch(e){failure=e;stop();return;}
        }
        const seconds=(now-startAt)/1000;
        if(Math.floor(seconds)!==lastUi){lastUi=Math.floor(seconds);setTime(lastUi);}
        if(opts.duration!==null&&seconds>=opts.duration)stop();
      };
      watchdog=window.setTimeout(()=>{if(!startAt){failure=Error("The Rendered viewport did not produce a frame.");stop();}},8000);
      if(opts.duration!==null)limiter=window.setInterval(()=>{
        if(startAt&&performance.now()-startAt>=opts.duration!*1000)stop();
      },100);
      prepare(opts);
    }catch(e){
      portraitSurface?.remove();
      media?.getTracks().forEach(track=>track.stop());
      if(audioContext)void audioContext.close().catch(()=>{});
      if(rec&&rec.state!=="inactive")rec.stop();
      try{await writer?.abort();}catch{/* picker or handle already closed */}
      if(!(e instanceof DOMException&&e.name==="AbortError")&&alive.current)
        notify("error",e instanceof Error?e.message:"Could not start video recording.");
    }finally{launching.current=false;}
  }
  return {recording:busy,elapsed:time,start,stop:()=>active.current?.stop()};
}
