import { z } from "zod";
import { shotFramesPerSecond } from "./ShotCuts.ts";

const frame=z.number().int().min(0).max(1_000_000);
export const actorStripSchema=z.strictObject({
  clip:z.number().int().min(0).max(4095), startFrame:frame,
  inFrame:frame, outFrame:frame.optional(), speed:z.number().min(.05).max(8),
  fade:z.number().int().min(0).max(240),
}).refine(s=>s.outFrame===undefined||s.outFrame>=s.inFrame,"Source Out must not precede In");
export type ActorStrip=z.infer<typeof actorStripSchema>;
export const actorStripsSchema=z.array(actorStripSchema).min(1).max(64).superRefine((strips,ctx)=>{
  strips.forEach((strip,i)=>{
    const previous=strips[i-1];
    if((!previous&&strip.fade!==0)||(previous&&(strip.startFrame<=previous.startFrame||strip.startFrame<previous.startFrame+previous.fade)))
      ctx.addIssue({code:"custom",path:[i],message:"Strips need distinct starts and transitions must not overlap"});
  });
});

export const actorTrackSchema=z.strictObject({
  clip:z.number().int().min(0).max(4095),
  startFrame:z.number().int().min(0).max(1_000_000),
  speed:z.number().min(.05).max(8),
  loop:z.boolean(),
  strips:actorStripsSchema.optional(),
  blend:z.strictObject({
    clip:z.number().int().min(0).max(4095),
    startFrame:z.number().int().min(0).max(1_000_000),
    frames:z.number().int().min(1).max(240),
  }).optional(),
}).refine(track=>!track.blend||track.blend.clip!==track.clip&&track.blend.startFrame>=track.startFrame,
  "Blend needs another clip and cannot start before the first clip");
export type ActorTrack=z.infer<typeof actorTrackSchema>;
export const defaultActorTrack:ActorTrack={clip:0,startFrame:0,speed:1,loop:false};

export function actorSampleTime(track:ActorTrack,seconds:number,duration:number) {
  if(!Number.isFinite(seconds)||!Number.isFinite(duration)||duration<=0)return 0;
  const elapsed=Math.max(0,(seconds-track.startFrame/shotFramesPerSecond)*track.speed);
  return track.loop?elapsed%duration:Math.min(elapsed,duration);
}

export function actorBlendWeight(track:ActorTrack,seconds:number) {
  if(!track.blend||!Number.isFinite(seconds))return 0;
  const t=Math.max(0,Math.min(1,(seconds*shotFramesPerSecond-track.blend.startFrame)/track.blend.frames));
  return t*t*(3-2*t);
}

export function validateActorStripSources(strips:readonly ActorStrip[], clips:ReadonlyArray<{duration:number}>) {
  for(const strip of strips){
    const duration=clips[strip.clip]?.duration;
    const end=Math.floor(duration*shotFramesPerSecond+1e-8);
    if(!(duration>0)||strip.inFrame>end||(strip.outFrame!==undefined&&strip.outFrame>end))
      throw Error("A strip references a missing clip or an out-of-range source frame.");
  }
}

export function actorStripSpan(strip:ActorStrip,duration:number) {
  const end=strip.outFrame===undefined?duration:strip.outFrame/shotFramesPerSecond;
  return Math.max(1,Math.ceil((end*shotFramesPerSecond-strip.inFrame)/strip.speed-1e-8));
}

/** One acting lane: use trimmed sample times, hold the last pose through gaps, and blend only two adjacent strips. */
export function sampleActorStrips(strips:readonly ActorStrip[],clips:ReadonlyArray<{duration:number}>,seconds:number) {
  if(!strips.length||!Number.isFinite(seconds))return [];
  const frame=seconds*shotFramesPerSecond;
  let i=0;
  while(i+1<strips.length&&strips[i+1].startFrame<=frame+1e-8)i++;
  function sample(index:number,weight:number) {
    const s=strips[index];
    const duration=clips[s.clip]?.duration??0;
    const end=Math.min(duration,(s.outFrame??Infinity)/shotFramesPerSecond);
    const t=(s.inFrame+Math.max(0,frame-s.startFrame)*s.speed)/shotFramesPerSecond;
    return {index,seconds:Math.min(end,t),weight};
  }
  const strip=strips[i];
  if(!i||!strip.fade||frame>=strip.startFrame+strip.fade)return [sample(i,1)];
  const t=Math.max(0,(frame-strip.startFrame)/strip.fade);
  const weight=t*t*(3-2*t);
  return weight===0?[sample(i-1,1)]:[sample(i-1,1-weight),sample(i,weight)];
}
