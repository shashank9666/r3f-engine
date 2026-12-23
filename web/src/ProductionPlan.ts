export const profiles = {
  film: { label: "Film workprint", fps:24, aspect:"viewport", bitrate:6_000_000 },
  instagram: { label: "Instagram Reels", fps:30, aspect:"portrait", bitrate:12_000_000 },
  youtube: { label: "YouTube Shorts", fps:30, aspect:"portrait", bitrate:12_000_000 },
} as const;
export type ProductionProfile = keyof typeof profiles;
export const productionSteps = [
 {id:"anyscene", title:"Build the set", summary:"Block a human-scale set first, then add motivated lights, a hero camera and licensed GLB/glTF props."},
 {id:"make-the-film", title:"Make a workprint", summary:"Get a complete timed cut at preview quality. Check the opening, both sides of cuts and the final frame before the master."},
 {id:"blender-animation-rigging", title:"Actors and rigs", summary:"Import a VRM avatar or baked Blender GLB. Inspect bones, face channels and keyframes; use VRMA for compatible VRM motion."},
 {id:"real-sound", title:"Sound and credits", summary:"Lock cues to picture; use licensed recordings and a mastered local audio file. Keep sources and credits with the edit."},
 {id:"instagram-agent-skill", title:"Instagram Reels", summary:"Use a legible visual hook, a useful caption and an intentional cover. Preview the vertical crop before publishing manually."},
 {id:"youtube-agent-skill", title:"YouTube Shorts", summary:"Make the first beat fulfill the title; keep the subject readable in the vertical crop. Review the retention and edit plan before publishing manually."},
] as const;
const clean=(value:string,max:number)=>String(value??"").trim().slice(0,max);
export function buildProductionPlan(input:{title:string;hook:string;caption:string;credits:string;seconds:number;profile:ProductionProfile}){
  const profile=profiles[input.profile];
  if(!profile||!Number.isFinite(input.seconds)||input.seconds<.25)throw new Error("Choose a valid profile and duration.");
  return {
    schema:"r3f-production-v1", title:clean(input.title,120)||"Untitled",
    hook:clean(input.hook,240), draftCaption:clean(input.caption,3000),
    soundCredits:clean(input.credits,4500), durationSeconds:input.seconds,
    render:{...profile}, publishing:"manual", steps:productionSteps.map(({id,summary})=>({id,summary})),
  };
}
export function portraitCrop(w:number,h:number){
  if(!Number.isFinite(w)||!Number.isFinite(h)||w<2||h<2)throw new Error("Viewport is too small.");
  const unit=Math.floor(Math.min(w/9,h/16)/2)*2;
  if(unit<2)throw new Error("Resize the viewport before recording vertical video.");
  const width=unit*9,height=unit*16;
  return {x:Math.floor((w-width)/2),y:Math.floor((h-height)/2),width,height};
}
