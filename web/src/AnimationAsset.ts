import { LoadingManager, Mesh, SkinnedMesh, Texture, type Material, type BufferGeometry, type Skeleton, type Object3D, type AnimationClip } from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import type { VRM } from "@pixiv/three-vrm";
import { describeVrmAvatar, type VrmAvatarRig, type VrmSpec } from "./VrmAvatar";

export type PreviewAsset = { id:number; name:string; scene:Object3D; clips:AnimationClip[]; vrm?:VRM; vrmRig?:VrmAvatarRig };
export const previewModelFile = /\.(glb|gltf|vrm|fbx)$/i;
const embedded = /^data:(?:application\/(?:octet-stream|gltf-buffer)|image\/(?:png|jpeg|webp|avif|bmp|x-tga|tga));base64,/i;
const maxBytes = 192 * 1024 * 1024;

function sidecarName(uri:string) {
  let decoded:string;
  try { decoded=decodeURIComponent(uri).replaceAll("\\","/"); }
  catch { throw Error("Invalid companion-file reference."); }
  const segments=decoded.split("/");
  if (/^[a-z][a-z\d+.-]*:/i.test(decoded)||decoded.startsWith("/")||
      /[?#\x00-\x1f]/.test(decoded)||segments.some(p=>!p||p===".."))
    throw Error("Only embedded or explicitly selected local companion files are allowed.");
  return segments.at(-1)!.toLowerCase();
}

function fileResources(files:File[]) {
  const urls=new Map<string,string>();
  function close() { for(const url of urls.values()) URL.revokeObjectURL(url); }
  try {
    for(const file of files) {
      const key=file.name.toLowerCase();
      if(urls.has(key)) throw Error("Companion files must have unique names.");
      if(!/\.(bin|png|jpe?g|webp|avif|bmp|tga)$/i.test(key)) throw Error("Choose only matching .bin or image companions.");
      urls.set(key,URL.createObjectURL(file));
    }
  } catch(e) {close();throw e;}
  function local(uri:string) {
    const url=urls.get(sidecarName(uri));
    if(!url) throw Error("Missing local companion: "+uri.slice(0,160));
    return url;
  }
  const manager=new LoadingManager().setURLModifier(uri=>
    // Parsers create blob URLs for embedded images; source glTF URIs are independently validated.
    uri.startsWith("blob:")||embedded.test(uri)?uri:local(uri));
  return {manager,close,validate(uri:string) { if(!embedded.test(uri)) local(uri); }};
}

type Metadata={asset?:{version?:string};extensionsRequired?:unknown;extensionsUsed?:unknown;extensions?:Record<string,unknown>};
function inspectDocument(data:string,validate:(uri:string)=>void): Metadata {
  const json:unknown=JSON.parse(data);
  if(!json||typeof json!=="object"||Array.isArray(json)) throw Error("Invalid glTF metadata.");
  const metadata=json as Metadata;
  if(metadata.asset?.version!=="2.0") throw Error("Only glTF 2.0 assets are supported.");
  if(Array.isArray(metadata.extensionsRequired)&&metadata.extensionsRequired.some(n=>n==="KHR_draco_mesh_compression"||n==="KHR_texture_basisu"))
    throw Error("Export without required Draco or KTX2/Basis compression for offline preview.");
  const stack:unknown[]=[json];
  while(stack.length) {
    const node=stack.pop();
    if(!node||typeof node!=="object")continue;
    for(const [key,child] of Object.entries(node)) {
      if(key==="uri") {
        if(typeof child!=="string")throw Error("Invalid asset URI.");
        validate(child);
      } else if(child&&typeof child==="object")stack.push(child);
    }
  }
  return metadata;
}

async function gltfInput(file:File,validate:(uri:string)=>void) {
  const decoder=new TextDecoder("utf-8",{fatal:true});
  if(/\.gltf$/i.test(file.name)) {
    if(file.size>24*1024*1024)throw Error("This .gltf JSON is too large. Export as .glb.");
    const data=decoder.decode(await file.arrayBuffer());
    return {data,metadata:inspectDocument(data,validate)};
  }
  if(file.size<20)throw Error("Choose a valid glTF 2.0 binary asset.");
  const head=new DataView(await file.slice(0,20).arrayBuffer());
  const len=head.getUint32(12,true);
  if(head.getUint32(0,true)!==0x46546c67||head.getUint32(4,true)!==2||head.getUint32(8,true)!==file.size||
     head.getUint32(16,true)!==0x4e4f534a||!len||len%4!==0||len>file.size-20||len>24*1024*1024)
    throw Error("Invalid glTF 2.0 binary header or metadata length.");
  const metadata=inspectDocument(decoder.decode(await file.slice(20,20+len).arrayBuffer()),validate);
  return {data:await file.arrayBuffer(),metadata};
}

export function releaseAsset(scene:Object3D) {
  const geometry=new Set<BufferGeometry>(), materials=new Set<Material>();
  const textures=new Set<Texture>(), skeletons=new Set<Skeleton>();
  scene.traverse(o=>{
    if(!(o instanceof Mesh))return;
    geometry.add(o.geometry);
    if(o instanceof SkinnedMesh)skeletons.add(o.skeleton);
    for(const mat of Array.isArray(o.material)?o.material:[o.material]) {
      if(materials.has(mat))continue;
      materials.add(mat);
      for(const value of Object.values(mat))if(value instanceof Texture)textures.add(value);
    }
  });
  textures.forEach(t=>{
    const data=t.source.data;
    t.dispose();
    if(typeof ImageBitmap!=="undefined"&&data instanceof ImageBitmap)data.close();
  });
  materials.forEach(m=>m.dispose());geometry.forEach(g=>g.dispose());skeletons.forEach(s=>s.dispose());
}

export async function loadPreviewAsset(file:File, sidecars:File[], id:number):Promise<PreviewAsset> {
  if(!previewModelFile.test(file.name)||!file.size||file.size+sidecars.reduce((n,f)=>n+f.size,0)>maxBytes)
    throw Error("Choose a GLB, glTF, FBX or VRM with less than 192 MiB of local files.");
  const resources=fileResources(sidecars);
  try{
    if(/\.fbx$/i.test(file.name)){
      const {FBXLoader}=await import("three/addons/loaders/FBXLoader.js");
      const buffer=await file.arrayBuffer();
      const tracker="r3f-preview-fbx";
      let missing=false;
      const done=new Promise<void>(resolve=>{resources.manager.onLoad=resolve;});
      resources.manager.onError=()=>{missing=true;};
      resources.manager.itemStart(tracker);
      let scene:Object3D;
      try{scene=new FBXLoader(resources.manager).parse(buffer,"");}
      finally{resources.manager.itemEnd(tracker);}
      await done;
      if(missing){releaseAsset(scene);throw Error("One or more FBX companion textures could not be read.");}
      return {id,name:file.name,scene,clips:scene.animations};
    }
    const {data,metadata}=await gltfInput(file,resources.validate);
    const loader=new GLTFLoader(resources.manager);
    const extensions=[metadata.extensionsUsed,metadata.extensionsRequired];
    if(extensions.some(list=>Array.isArray(list)&&list.includes("EXT_meshopt_compression"))) {
      const {MeshoptDecoder}=await import("three/addons/libs/meshopt_decoder.module.js");
      loader.setMeshoptDecoder(MeshoptDecoder);
    }
    const declared: VrmSpec | null = metadata.extensions?.VRMC_vrm ? "1.0"
      : metadata.extensions?.VRM ? "0.x" : null;
    const isVrm=/\.vrm$/i.test(file.name)||declared!==null;
    const sdk=isVrm?await import("@pixiv/three-vrm"):null;
    if(sdk)loader.register(parser=>new sdk.VRMLoaderPlugin(parser));
    const gltf=await loader.parseAsync(data,"");
    const vrm=gltf.userData.vrm as VRM|undefined;
    if(isVrm&&!vrm){releaseAsset(gltf.scene);throw Error("This avatar is missing valid VRM metadata.");}
    if(vrm)sdk?.VRMUtils.rotateVRM0(vrm);
    const vrmRig=vrm?describeVrmAvatar(vrm,declared):undefined;
    return {id,name:file.name,scene:gltf.scene,clips:gltf.animations,vrm,vrmRig};
  }finally{resources.close();}
}

export async function loadVrmMotion(file:File,vrm:VRM):Promise<AnimationClip[]>{
  if(!/\.vrma$/i.test(file.name)||file.size>48*1024*1024)
    throw Error("Choose a VRM Animation (.vrma) file no larger than 48 MiB.");
  const resources=fileResources([]);
  try{
    const {data,metadata}=await gltfInput(file,resources.validate);
    if(!metadata.extensions?.VRMC_vrm_animation)throw Error("This file has no VRM Animation extension.");
    const {VRMAnimationLoaderPlugin,createVRMAnimationClip}=await import("@pixiv/three-vrm-animation");
    const loader=new GLTFLoader(resources.manager).register(parser=>new VRMAnimationLoaderPlugin(parser));
    const result=await loader.parseAsync(data,"");
    try{
      const motions=result.userData.vrmAnimations as Parameters<typeof createVRMAnimationClip>[0][]|undefined;
      if(!motions?.length)throw Error("No supported VRMA clips were found.");
      return motions.map((motion,i)=>{
        const clip=createVRMAnimationClip(motion,vrm);
        clip.name=file.name.replace(/\.vrma$/i,"")+(motions.length===1?"":" "+(i+1));
        return clip;
      });
    }finally{releaseAsset(result.scene);}
  }finally{resources.close();}
}
