export const sequenceRates = [24, 25, 30, 60] as const;
export const maxSequenceFrames = 36_000;
export type SequenceRange = { first: number; last: number; fps: number };
export function validateSequenceRange(range: SequenceRange, duration: number) {
  const {first,last,fps}=range;
  if(!sequenceRates.some(rate=>rate===fps)) throw Error("Choose a supported frame rate.");
  const maxFrame=Math.floor(duration*fps+1e-6);
  if(!Number.isFinite(duration)||duration<=0||!Number.isSafeInteger(first)||!Number.isSafeInteger(last)||
    first<0||last<first||last>maxFrame||last>=1_000_000||last-first+1>maxSequenceFrames) {
    throw Error("Choose a valid inclusive frame range inside the selected clip (up to 36,000 frames).");
  }
  return last-first+1;
}
export function sequenceFrame(frame:number,fps:number) {
  return {frame,seconds:frame/fps,file:"frame_"+String(frame).padStart(6,"0")+".png"};
}
