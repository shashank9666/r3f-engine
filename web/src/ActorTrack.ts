import { z } from "zod";
import { shotFramesPerSecond } from "./ShotCuts.ts";

export const actorTrackSchema=z.strictObject({
  clip:z.number().int().min(0).max(4095),
  startFrame:z.number().int().min(0).max(1_000_000),
  speed:z.number().min(.05).max(8),
  loop:z.boolean(),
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
