import { useFrame, useThree } from "@react-three/fiber";
import { Component, useEffect, useImperativeHandle, useLayoutEffect, useMemo, useRef, useState, type ReactNode, type Ref } from "react";
import { AnimationMixer, Bone, Box3, Euler, LoopOnce, LoopRepeat, MathUtils, Mesh, Quaternion, SkeletonHelper, Vector3,
  type AnimationAction, type AnimationClip, type Object3D } from "three";
import type { VRMHumanBoneName } from "@pixiv/three-vrm";
import type { AnimationSnapshot } from "./AnimationPanel";
import type { PreviewAsset } from "./AnimationAsset";
import { TwoBoneIK, type RigAxis, type RigChain } from "./TwoBoneIK";

type Target = {
  anchor: Vector3; pole: Vector3; reach: number; goal: Vector3;
  offset: Record<RigAxis, number>; swivel: number; error: number|null;
};
const vrmLimbs = {
  leftHand: ["leftUpperArm","leftLowerArm","leftHand"],
  rightHand: ["rightUpperArm","rightLowerArm","rightHand"],
  leftFoot: ["leftUpperLeg","leftLowerLeg","leftFoot"],
  rightFoot: ["rightUpperLeg","rightLowerLeg","rightFoot"],
} as const;
const coordinates = ["x", "y", "z"] as const;

function overlaps(a:RigChain,b:RigChain) {
  const ancestor=(node:Object3D, test:Object3D)=> {
    for(let current:Object3D|null=node;current;current=current.parent) if(current===test) return true;
    return false;
  };
  return ancestor(a.root,b.root) || ancestor(b.root,a.root);
}


export interface PreviewRigActions {
  seek: (seconds:number)=>void;
  pose: (name:string, axis:"x"|"y"|"z", degrees:number)=>void;
  resetPose: ()=>void;
  setIK: (name:string, active:boolean)=>void;
  moveIK: (name:string, axis:RigAxis, percent:number)=>void;
  swivelIK: (name:string, degrees:number)=>void;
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
  const mixer = useMemo(()=>new AnimationMixer(scene), [scene]);
  const action = useRef<AnimationAction|null>(null);
  const clips = useMemo(()=>[...asset.clips, ...extraClips], [asset.clips,extraClips]);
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
    if (vrm) {
      for (const key of Object.keys(vrm.humanoid.humanBones) as VRMHumanBoneName[]) {
        const bone = vrm.humanoid.getNormalizedBoneNode(key);
        if (bone) names.set(key,bone);
      }
    } else scene.traverse(object=>{
      if (!(object instanceof Bone) || names.size>=256) return;
      const base = object.name || "Unnamed Bone";
      let label=base;
      for(let i=2;names.has(label);i++) label=base+" ("+i+")";
      names.set(label,object);
    });
    return names;
  },[scene,vrm]);
  const chains = useMemo(()=>{
    const result = new Map<string,RigChain>();
    if(vrm) {
      for(const [name, names] of Object.entries(vrmLimbs)) {
        const [root,middle,end]=names.map(key=>bones.get(key));
        if(root && middle?.parent===root && end?.parent===middle) result.set(name,{root,middle,end});
      }
    } else {
      const listed=new Set(bones.values());
      for(const [name,end] of bones) {
        const middle=end.parent, root=middle?.parent;
        if(middle && root && listed.has(middle) && listed.has(root)) result.set(name,{root,middle,end});
      }
    }
    return result;
  },[vrm,bones]);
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
  function editRig(updateMarkers=false) {
    clearApplied(); applyPose(); vrm?.update(0);
    if(updateMarkers) setMarkers([...targets.current].map(([name,t])=>({name,position:t.goal.clone()})));
    gl.shadowMap.needsUpdate=true;
    sync();
  }
  function sync() {
    publish({ clips:clips.map((c,i)=>({name:c.name||"Clip "+(i+1),duration:c.duration})),
      bones:[...bones.keys()].map(name=>({name,...(offsets.current.get(name)||{x:0,y:0,z:0})})),
      ik:[...chains].map(([name,chain])=>{
        const t=targets.current.get(name);
        const blocked=[...targets.current.keys()].some(key=>key!==name && overlaps(chain,chains.get(key)!));
        return { name, active:!!t, blocked, offset:t?.offset ?? {x:0,y:0,z:0}, swivel:t?.swivel ?? 0,
          status:t ? t.error===null ? "Unsupported pose" : t.error>t.reach*.003 ? "Outside reach" : "Target reached"
            : blocked ? "Overlapping chain" : targets.current.size>=16 ? "Pin limit reached"
              : solver.measure(chain) ? "Ready" : "Unsupported pose" };
      }),
      time: action.current?.time ?? 0 });
  }
  useLayoutEffect(()=>{
    clearApplied();
    const selected = clips[clip];
    const current = selected ? mixer.clipAction(selected) : null;
    action.current = current;
    current?.reset().play();
    mixer.update(0);
    applyPose();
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
    seek(seconds) {
      const current=action.current;
      if(!current || !Number.isFinite(seconds))return;
      clearApplied();
      current.enabled=true;
      current.time=MathUtils.clamp(seconds,0,current.getClip().duration);
      mixer.update(0);
      applyPose();
      vrm?.update(0);
      gl.shadowMap.needsUpdate=true;
      sync();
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
  }));

  useFrame((state,delta)=>{
    if(!playing)return;
    clearApplied();
    const dt=Math.min(.1,delta);
    mixer.update(dt*speed);
    applyPose();
    vrm?.update(dt);
    if(justFinished.current || state.clock.elapsedTime-lastReport.current>.1) {
      justFinished.current=false;
      lastReport.current=state.clock.elapsedTime;
      sync();
    }
  });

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
