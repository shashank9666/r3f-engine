export const shotFramesPerSecond=24;
export type ShotCut={frame:number;cameraId:number};
export function putShotCut(cuts:readonly ShotCut[],cut:ShotCut):ShotCut[] {
  if(!Number.isSafeInteger(cut.frame)||cut.frame<0||!Number.isSafeInteger(cut.cameraId)||cut.cameraId<0)
    throw Error("A shot cut needs a valid frame and camera.");
  return [...cuts.filter(c=>c.frame!==cut.frame),cut].sort((a,b)=>a.frame-b.frame);
}
export function shotCameraAt(cuts:readonly ShotCut[],seconds:number):number|null {
  if(!cuts.length)return null;
  const frame=Math.floor(seconds*shotFramesPerSecond+1e-8);
  let selected=cuts[0].cameraId;
  for(const cut of cuts) {
    if(cut.frame>frame)break;
    selected=cut.cameraId;
  }
  return selected;
}
