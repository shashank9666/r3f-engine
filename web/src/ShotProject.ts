import { z } from "zod";
import { reflectionProbeSchema } from "./ReflectionProbeSettings.ts";
import { actorTrackSchema } from "./ActorTrack.ts";
import { shotFramesPerSecond } from "./ShotCuts.ts";

const id=z.number().int().min(0).max(1_000_000_000);
const vector=z.tuple([z.number(),z.number(),z.number()]);
const positive=z.number().positive();
const cameraData=z.strictObject({
  near:positive.optional(),far:positive.optional(),zoom:positive.optional(),
  aspect:positive.optional(),lockAspect:z.boolean().optional(),
  filmGauge:positive.optional(),filmOffset:z.number().optional(),
  helper:z.boolean().optional(),resolution:positive.optional(),
}).refine(data=>(data.far??250)>(data.near??.1),"Invalid camera clipping range");
const camera=z.strictObject({
  id,name:z.string().max(256),kind:z.enum(["perspective","orthographic"]),
  position:vector,rotation:vector,scale:vector,visible:z.boolean(),
  strength:positive.optional(),cameraData:cameraData.optional(),
}).refine(c=>c.kind!=="perspective"||(c.strength??50)<180,"Invalid perspective field of view");
const actor=z.strictObject({
  id,name:z.string().max(256),position:vector,rotation:vector,scale:vector,visible:z.boolean(),
  motionCount:z.number().int().min(1).max(32).optional(),
  track:actorTrackSchema.optional(),centerGeometry:z.boolean().optional(),unitSize:z.boolean().optional(),
  trail:z.boolean().optional(),surfaceGuide:z.enum(["edges","outline","wireframe","none"]).optional(),
});
const cut=z.strictObject({frame:id,cameraId:id});
const track=z.strictObject({clip:id,cuts:z.array(cut).max(10000)});
export const shotProjectSchema=z.strictObject({
  kind:z.literal("shot-project"),version:z.literal(1),
  reflectionProbe:reflectionProbeSchema.nullable(),
  actors:z.array(actor).max(64).optional(),
  cameras:z.array(camera).max(512),tracks:z.array(track).max(1024),
  clip:id,activeCamera:id.nullable(),previewCuts:z.boolean(),
  environment:z.enum(["scene","off","sky","clouds","studio","contact"]),
  model:z.boolean(),motion:z.boolean(),
}).superRefine((data,ctx)=>{
  const fail=(message:string)=>ctx.addIssue({code:"custom",message});
  const cameras=new Map(data.cameras.map(c=>[c.id,c]));
  const ids=new Set([...data.cameras,...(data.actors??[])].map(item=>item.id));
  if(ids.size!==data.cameras.length+(data.actors?.length??0)) fail("Duplicate scene object IDs");
  if(data.activeCamera!==null&&!cameras.get(data.activeCamera)?.visible) fail("Invalid active camera");
  if(!data.model&&(data.motion||data.tracks.length||data.clip!==0)) fail("Animation requires a model");
  const clips=new Set<number>();
  for(const t of data.tracks){
    if(clips.has(t.clip)) fail("Duplicate camera track");
    clips.add(t.clip);
    let previous=-1;
    for(const c of t.cuts){
      if(!cameras.has(c.cameraId)||c.frame<=previous){fail("Invalid camera reference or cut order");break;}
      previous=c.frame;
    }
  }
});
export type ShotProjectState=z.infer<typeof shotProjectSchema>;

/** Validate against the actual source clip durations after loading the bundled assets. */
export function validateShotClips(state:ShotProjectState, clips:ReadonlyArray<{duration:number}>) {
  if((clips.length>0&&state.clip>=clips.length)||(!clips.length&&state.clip!==0))
    throw Error("The saved clip is missing from the model.");
  for(const track of state.tracks){
    const duration=clips[track.clip]?.duration;
    if(!Number.isFinite(duration)||duration<=0||track.cuts.some(c=>c.frame>Math.floor(duration*shotFramesPerSecond+1e-8)))
      throw Error("A saved camera cut is outside its source clip.");
  }
}
