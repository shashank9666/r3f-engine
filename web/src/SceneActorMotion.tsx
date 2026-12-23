import { useFrame } from "@react-three/fiber";
import { useLayoutEffect, useMemo, useRef } from "react";
import { AnimationMixer, LoopOnce, type AnimationAction } from "three";
import type { PreviewAsset } from "./AnimationAsset";
import { actorBlendWeight, actorSampleTime, sampleActorStrips, type ActorTrack } from "./ActorTrack";

function LegacyActorMotion({asset,track,time}:{asset:PreviewAsset;track?:ActorTrack;time:()=>number}) {
  const mixer=useMemo(()=>new AnimationMixer(asset.scene),[asset.scene]);
  const first=track===undefined?undefined:asset.clips[track.clip];
  const second=track?.blend===undefined?undefined:asset.clips[track.blend.clip];
  const actions=useRef<{first:AnimationAction;second?:AnimationAction}|null>(null);
  const sampled=useRef<{track:ActorTrack;seconds:number}|null>(null);
  useLayoutEffect(()=>{
    if(!first)return;
    const create=(clip:typeof first)=>{
      const motion=mixer.clipAction(clip);
      motion.setLoop(LoopOnce,1).reset().play();
      motion.clampWhenFinished=true;
      motion.paused=true;
      return motion;
    };
    const primary=create(first), next=second?create(second):undefined;
    sampled.current=null;
    actions.current={first:primary,second:next};
    return ()=>{
      actions.current=null;
      primary.stop();
      mixer.uncacheAction(first);
      if(next&&second){next.stop();mixer.uncacheAction(second);}
      asset.vrm?.update(0);
    };
  },[first,second,mixer,asset.vrm]);
  useFrame(({gl})=>{
    const motion=actions.current;
    if(!motion||!first||!track)return;
    const seconds=time();
    if(sampled.current?.track===track&&sampled.current.seconds===seconds)return;
    sampled.current={track,seconds};
    const weight=motion.second&&second?actorBlendWeight(track,seconds):0;
    motion.first.time=actorSampleTime(track,seconds,first.duration);
    motion.first.setEffectiveWeight(1-weight);
    if(motion.second&&second&&track.blend){
      motion.second.time=actorSampleTime({...track,startFrame:track.blend.startFrame},seconds,second.duration);
      motion.second.setEffectiveWeight(weight);
    }
    mixer.update(0);
    asset.vrm?.update(0);
    gl.shadowMap.needsUpdate=true;
  });
  return <primitive object={asset.scene} dispose={null} />;
}

function StripActorMotion({asset,strips,time}:{asset:PreviewAsset;strips:NonNullable<ActorTrack["strips"]>;time:()=>number}) {
  const mixer=useMemo(()=>new AnimationMixer(asset.scene),[asset.scene]);
  const actions=useRef(new Map<number,AnimationAction>());
  const last=useRef<number|undefined>(undefined);
  useLayoutEffect(()=>{
    last.current=undefined;
    return ()=>{
      for(const action of actions.current.values()){
        action.stop();
        mixer.uncacheAction(action.getClip());
      }
      actions.current.clear();
      asset.vrm?.update(0);
    };
  },[mixer,strips,asset.vrm]);
  useFrame(({gl})=>{
    const seconds=time();
    if(seconds===last.current)return;
    last.current=seconds;
    const samples=sampleActorStrips(strips,asset.clips,seconds);
    for(const action of actions.current.values())action.setEffectiveWeight(0);
    for(const sample of samples){
      const source=asset.clips[strips[sample.index].clip];
      if(!source)continue;
      let action=actions.current.get(sample.index);
      if(!action){
        // Two strips can use the same source and still sample different times during an overlap.
        const clip=source.clone();
        action=mixer.clipAction(clip).setLoop(LoopOnce,1).play();
        action.paused=true;
        action.clampWhenFinished=true;
        actions.current.set(sample.index,action);
      }
      action.time=sample.seconds;
      action.setEffectiveWeight(sample.weight);
    }
    mixer.update(0);
    asset.vrm?.update(0);
    gl.shadowMap.needsUpdate=true;
  });
  return <primitive object={asset.scene} dispose={null} />;
}

export function SceneActorMotion(props:{asset:PreviewAsset;track?:ActorTrack;time:()=>number}) {
  return props.track?.strips
    ? <StripActorMotion asset={props.asset} strips={props.track.strips} time={props.time} />
    : <LegacyActorMotion {...props} />;
}
