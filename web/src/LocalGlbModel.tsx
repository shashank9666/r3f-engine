import { useFrame, useThree } from "@react-three/fiber";
import { Component, useEffect, useImperativeHandle, useLayoutEffect, useMemo, useRef, useState, type ReactNode, type Ref } from "react";
import { AnimationClip, AnimationMixer, Bone, Box3, Euler, LoopOnce, LoopRepeat, MathUtils, Mesh, Quaternion, SkeletonHelper, Vector3,
  type AnimationAction, type Object3D } from "three";
import type { AnimationSnapshot } from "./AnimationPanel";
import type { PreviewAsset } from "./AnimationAsset";
import { TwoBoneIK, type RigAxis, type RigChain } from "./TwoBoneIK";
import { faceKeyFrame, sampleFaceTrack, writeFaceKey, type FaceKey } from "./VrmAvatar";

type Target = {
  anchor: Vector3; pole: Vector3; reach: number; goal: Vector3;
  offset: Record<RigAxis, number>; swivel: number; error: number|null;
};
const coordinates = ["x", "y", "z"] as const;

function overlaps(a:RigChain,b:RigChain) {
  const ancestor=(node:Object3D, test:Object3D)=> {
    for(let current:Object3D|null=node;current;current=current.parent) if(current===test) return true;
    return false;
  };
  return ancestor(a.root,b.root) || ancestor(b.root,a.root);
}


export interface PreviewRigActions {
  seek: (seconds:number,report?:boolean)=>void;
  time: ()=>number;
  pose: (name:string, axis:"x"|"y"|"z", degrees:number)=>void;
  resetPose: ()=>void;
  setIK: (name:string, active:boolean)=>void;
  moveIK: (name:string, axis:RigAxis, percent:number)=>void;
  swivelIK: (name:string, degrees:number)=>void;
  face: (name:string, weight:number)=>void;
  setFaceKey: (name:string)=>void;
  clearFaceKeys: (name?:string)=>void;
}

export class ModelBoundary extends Component<{ report: (message: string) => void; children: ReactNode }, { failed: boolean }> {
  state = { failed: false };
  static getDerivedStateFromError() { return {failed:true}; }
  componentDidCatch() { this.props.report("This model could not be rendered in the preview."); }
  render() { return this.state.failed ? null : this.props.children; }
}

export function AnimatedModel({ asset, extraClips, clip, playing, speed, loop, showRig, revision, publish, setPlaying, controlsRef }: {
  asset:PreviewAsset; extraClips:AnimationClip[]; clip:number; playing:boolean; speed:number;
  loop:boolean; showRig:boolean; revision:number; publish:(value:AnimationSnapshot)=>void; setPlaying:(value:boolean)=>void;
  controlsRef:Ref<PreviewRigActions>;
}) {
  const gl = useThree(state=>state.gl);
  const {scene,vrm} = asset;
  const rig = asset.vrmRig;
  const mixer = useMemo(()=>new AnimationMixer(scene), [scene]);
  const action = useRef<AnimationAction|null>(null);
  const faceChannels = useMemo(()=>rig?.expressions ?? [], [rig]);
  // A track-free clip that only exists to give the face keys a transport and a duration.
  const faceClip = useMemo(()=>{
    if(!faceChannels.length) return null;
    const longest = Math.max(0, ...[...asset.clips, ...extraClips].map(clip=>clip.duration));
    const clip = new AnimationClip("Face keys", Math.max(1, longest), []);
    clip.userData.faceKeys = true;
    return clip;
  },[faceChannels,asset.clips,extraClips]);
  const clips = useMemo(()=>[...asset.clips, ...extraClips, ...(faceClip?[faceClip]:[])],
    [asset.clips,extraClips,faceClip]);
  const faceValues = useRef(new Map<string,number>());
  const faceTracks = useRef(new Map<string,FaceKey[]>());
  const facePreview = useRef(new Set<string>());
  // Expression channels animated by the current clip must not be reset by the face-key layer.
  const drivenCache = useRef<{clip:AnimationClip|null;names:Set<string>}>({clip:null,names:new Set()});
  function drivenFaces() {
    const clip = action.current?.getClip() ?? null;
    if(drivenCache.current.clip===clip) return drivenCache.current.names;
    const names = new Set<string>();
    const manager = vrm?.expressionManager;
    if(clip && manager) for(const channel of faceChannels) {
      const trackName = manager.getExpressionTrackName(channel.name);
      if(trackName && clip.tracks.some(track=>track.name===trackName)) names.add(channel.name);
    }
    drivenCache.current = {clip,names};
    return names;
  }
  function faceValue(name:string,time:number) {
    const track = faceTracks.current.get(name);
    if(track?.length) return sampleFaceTrack(track,time);
    if(drivenFaces().has(name) && !facePreview.current.has(name))
      return vrm?.expressionManager?.getExpression(name)?.weight ?? 0;
    return faceValues.current.get(name) ?? 0;
  }
  const original = useRef(new Map<Object3D,Quaternion>());
  const offsets = useRef(new Map<string,{x:number;y:number;z:number}>());
  const scratch = useMemo(()=>({ q:new Quaternion(), e:new Euler() }),[]);
  const lastReport = useRef(0);
  const justFinished = useRef(false);
  const solver = useMemo(()=>new TwoBoneIK(),[]);
  const targets = useRef(new Map<string, Target>());
  const [markers,setMarkers] = useState<{name:string;position:Vector3}[]>([]);
  const bones = useMemo(()=>{
    const names = new Map<string,Object3D>();
    if (rig) for (const bone of rig.bones) names.set(bone.name,bone.node);
    else scene.traverse(object=>{
      if (!(object instanceof Bone) || names.size>=256) return;
      const base = object.name || "Unnamed Bone";
      let label=base;
      for(let i=2;names.has(label);i++) label=base+" ("+i+")";
      names.set(label,object);
    });
    return names;
  },[scene,rig]);
  const boneGroups = useMemo(()=>new Map((rig?.bones ?? []).map(bone=>[bone.name,bone.group])),[rig]);
  const chains = useMemo(()=>{
    const result = new Map<string,RigChain>();
    if (rig) {
      for (const chain of rig.chains) result.set(chain.name,{root:chain.root,middle:chain.middle,end:chain.end});
    } else {
      const listed=new Set(bones.values());
      for(const [name,end] of bones) {
        const middle=end.parent, root=middle?.parent;
        if(middle && root && listed.has(middle) && listed.has(root)) result.set(name,{root,middle,end});
      }
    }
    return result;
  },[rig,bones]);
  const helper = useMemo(()=>{
    if (!showRig || !bones.size) return null;
    const helper=new SkeletonHelper(scene);
    helper.renderOrder=5;
    for (const mat of Array.isArray(helper.material) ? helper.material : [helper.material]) mat.depthTest=false;
    return helper;
  },[scene,showRig,bones]);
  useEffect(()=>()=>{helper?.dispose();},[helper]);

  const fit = useMemo(()=>{
    const box = new Box3().setFromObject(scene);
    const extent = box.getSize(new Vector3());
    const largest = Math.max(extent.x, extent.y, extent.z);
    const scale = !Number.isFinite(largest) || largest < 1e-7 ? 1 : 7 / largest;
    const offset = box.isEmpty() || !Number.isFinite(largest) ? new Vector3() : box.getCenter(new Vector3()).multiplyScalar(-scale);
    if (!box.isEmpty() && Number.isFinite(box.min.y)) offset.y = -box.min.y*scale;
    scene.traverse(o=>{if(o instanceof Mesh) {o.castShadow=true;o.receiveShadow=true;}});
    return {scale,offset};
  },[scene]);

  function clearApplied() {
    for (const [bone,q] of original.current) bone.quaternion.copy(q);
    original.current.clear();
  }
  function remember(bone:Object3D) {
    if(!original.current.has(bone)) original.current.set(bone,bone.quaternion.clone());
  }
  function applyPose() {
    for(const [name,angles] of offsets.current) {
      const bone=bones.get(name);
      if(!bone) continue;
      remember(bone);
      scratch.e.set(MathUtils.degToRad(angles.x),MathUtils.degToRad(angles.y),MathUtils.degToRad(angles.z));
      bone.quaternion.multiply(scratch.q.setFromEuler(scratch.e));
    }
    for(const [name,t] of targets.current) {
      const chain=chains.get(name);
      t.error=chain ? solver.solve(chain,t.goal,t.pole,t.swivel,remember) : null;
    }
  }
  function faceTime() { return action.current?.time ?? 0; }
  function applyFace(time:number) {
    const manager = vrm?.expressionManager;
    if(!manager || !faceChannels.length) return;
    const driven = drivenFaces();
    for(const channel of faceChannels) {
      if(driven.has(channel.name) && !facePreview.current.has(channel.name)
        && !faceTracks.current.get(channel.name)?.length) continue;
      manager.setValue(channel.name, faceValue(channel.name,time));
    }
  }
  function extendFaceClip(time:number) {
    if(faceClip && time+faceKeyFrame > faceClip.duration) faceClip.duration = time+faceKeyFrame;
  }
  function editRig(updateMarkers=false) {
    clearApplied(); applyPose(); applyFace(faceTime()); vrm?.update(0);
    if(updateMarkers) setMarkers([...targets.current].map(([name,t])=>({name,position:t.goal.clone()})));
    gl.shadowMap.needsUpdate=true;
    sync();
  }
  function sync() {
    const time = action.current?.time ?? 0;
    publish({ clips:clips.map((c,i)=>({name:c.name||"Clip "+(i+1),duration:c.duration})),
      bones:[...bones.keys()].map(name=>({name,
        ...(boneGroups.get(name)?{group:boneGroups.get(name)!}:{}),
        ...(offsets.current.get(name)||{x:0,y:0,z:0})})),
      face:faceChannels.map(channel=>{
        const track=faceTracks.current.get(channel.name);
        return {...channel, keys:track?.length ?? 0, value:faceValue(channel.name,time)};
      }),
      ik:[...chains].map(([name,chain])=>{
        const t=targets.current.get(name);
        const blocked=[...targets.current.keys()].some(key=>key!==name && overlaps(chain,chains.get(key)!));
        return { name, active:!!t, blocked, offset:t?.offset ?? {x:0,y:0,z:0}, swivel:t?.swivel ?? 0,
          status:t ? t.error===null ? "Unsupported pose" : t.error>t.reach*.003 ? "Outside reach" : "Target reached"
            : blocked ? "Overlapping chain" : targets.current.size>=16 ? "Pin limit reached"
              : solver.measure(chain) ? "Ready" : "Unsupported pose" };
      }),
      time: time });
  }
  useLayoutEffect(()=>{
    clearApplied();
    facePreview.current.clear();
    const selected = clips[clip];
    const current = selected ? mixer.clipAction(selected) : null;
    action.current = current;
    current?.reset().play();
    mixer.update(0);
    applyPose();
    applyFace(faceTime());
    vrm?.update(0);
    gl.shadowMap.needsUpdate=true;
    sync();
    return ()=>{
      clearApplied();
      current?.stop();
      if(selected) mixer.uncacheAction(selected);
      action.current=null;
    };
  // Props affecting playback are handled separately; changing speed does not select the clip again.
  },[clips,clip,revision,mixer,vrm,gl]);

  useLayoutEffect(()=>{
    const current=action.current;
    if(!current)return;
    current.clampWhenFinished=!loop;
    current.setLoop(loop ? LoopRepeat : LoopOnce, loop ? Infinity : 1);
    if(playing && current.time>=current.getClip().duration-1e-6) current.reset().play();
    if(playing) current.paused=false;
    gl.shadowMap.needsUpdate=true;
  },[clips,clip,revision,loop,playing,gl]);

  useEffect(()=>{
    const finish=()=>{justFinished.current=true;setPlaying(false);};
    mixer.addEventListener("finished",finish);
    return ()=>{mixer.removeEventListener("finished",finish);};
  },[mixer,clips,bones,setPlaying]);

  useImperativeHandle(controlsRef,()=>({
    time:faceTime,
    seek(seconds,report=true) {
      const current=action.current;
      if(!current || !Number.isFinite(seconds))return;
      clearApplied();
      current.enabled=true;
      current.time=MathUtils.clamp(seconds,0,current.getClip().duration);
      mixer.update(0);
      applyPose();
      applyFace(faceTime());
      vrm?.update(0);
      gl.shadowMap.needsUpdate=true;
      if(report)sync();
    },
    pose(name,axis,degrees) {
      if(!bones.has(name)||!Number.isFinite(degrees))return;
      const value={...(offsets.current.get(name)||{x:0,y:0,z:0}),[axis]:MathUtils.clamp(degrees,-180,180)};
      if(value.x===0&&value.y===0&&value.z===0) offsets.current.delete(name);
      else offsets.current.set(name,value);
      editRig();
    },
    resetPose() {
      offsets.current.clear();targets.current.clear();editRig(true);
    },
    setIK(name,active) {
      if(!active) { targets.current.delete(name);editRig(true);return; }
      const chain=chains.get(name);
      if(!chain || targets.current.size>=16 || targets.current.has(name) ||
        [...targets.current.keys()].some(key=>overlaps(chain,chains.get(key)!))) return;
      const measure=solver.measure(chain);
      const pole=new Vector3();
      if(!measure || !solver.capturePole(chain,pole)) return;
      const anchor=chain.end.getWorldPosition(new Vector3());
      targets.current.set(name,{anchor,goal:anchor.clone(),pole,reach:measure.upper+measure.lower,
        offset:{x:0,y:0,z:0},swivel:0,error:null});
      editRig(true);
    },
    moveIK(name,axis,percent) {
      const t=targets.current.get(name);
      if(!t || !Number.isFinite(percent)) return;
      t.offset={...t.offset,[axis]:MathUtils.clamp(percent,-100,100)};
      for(const k of coordinates) t.goal[k]=t.anchor[k]+t.offset[k]*.01*t.reach;
      editRig(true);
    },
    swivelIK(name,degrees) {
      const t=targets.current.get(name);
      if(!t || !Number.isFinite(degrees)) return;
      t.swivel=MathUtils.clamp(degrees,-180,180);editRig();
    },
    face(name,weight) {
      if(!faceChannels.some(channel=>channel.name===name) || !Number.isFinite(weight)) return;
      const value=MathUtils.clamp(weight,0,1);
      faceValues.current.set(name,value);
      facePreview.current.add(name);
      const track=faceTracks.current.get(name);
      // With keys present the slider edits the channel at the playhead; without them it previews.
      if(track?.length) {
        const time=faceTime();
        faceTracks.current.set(name,writeFaceKey(track,time,value));
        extendFaceClip(time);
      }
      editRig();
    },
    setFaceKey(name) {
      if(!faceChannels.some(channel=>channel.name===name)) return;
      const time=faceTime();
      const track=faceTracks.current.get(name) ?? [];
      const value=track.length ? sampleFaceTrack(track,time) : faceValues.current.get(name) ?? 0;
      faceTracks.current.set(name,writeFaceKey(track,time,value));
      extendFaceClip(time);
      editRig();
    },
    clearFaceKeys(name) {
      if(name) { faceTracks.current.delete(name); faceValues.current.delete(name); facePreview.current.delete(name); }
      else { faceTracks.current.clear(); faceValues.current.clear(); facePreview.current.clear(); }
      editRig();
    },
  }));

  useFrame((state,delta)=>{
    if(!playing)return;
    clearApplied();
    const dt=Math.min(.1,delta);
    mixer.update(dt*speed);
    applyPose();
    applyFace(faceTime());
    vrm?.update(dt);
    if(justFinished.current || state.clock.elapsedTime-lastReport.current>.1) {
      justFinished.current=false;
      lastReport.current=state.clock.elapsedTime;
      sync();
    }
  },-0.25); // Advance the primary clip before scene actors sample its time.

  return <>
    <group position={fit.offset} scale={fit.scale}><primitive object={scene} dispose={null}/></group>
    {helper && <primitive object={helper} dispose={null}/>}
    {markers.map(({name,position})=><mesh key={name} name={"IK target: "+name} position={position}
      renderOrder={6} raycast={()=>null}>
      <octahedronGeometry args={[.12]}/>
      <meshBasicMaterial color="#ffc96d" depthTest={false} depthWrite={false} toneMapped={false} />
    </mesh>)}
  </>;
}
