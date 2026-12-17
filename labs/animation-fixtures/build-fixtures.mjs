
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { spawnSync } from "node:child_process";

const out=resolve(process.argv[2] ?? "target/animation-fixtures");
mkdirSync(out,{recursive:true});
const b=(a, indices=false)=>Buffer.from((indices?new Uint16Array(a):new Float32Array(a)).buffer);
function make(){
 const data={asset:{version:"2.0",generator:"R3F original synthetic fixture"},scene:0,scenes:[{nodes:[0]}],nodes:[],buffers:[{byteLength:0}],bufferViews:[],accessors:[]};
 const chunks=[];
 function add(values,type,count,min,max,indices=false){
   const bytes=b(values,indices);
   const id=data.accessors.length;
   data.bufferViews.push({buffer:0,byteOffset:data.buffers[0].byteLength,byteLength:bytes.length});
   data.accessors.push({bufferView:id,componentType:indices?5123:5126,count,type,...(min?{min,max}:{})});
   const pad=(4-bytes.length%4)%4;chunks.push(bytes,Buffer.alloc(pad));data.buffers[0].byteLength+=bytes.length+pad;return id;
 }
 function save(file){
   const bin=Buffer.concat(chunks);
   if(file.endsWith(".gltf")) {
    const json=structuredClone(data);json.buffers[0].uri="data:application/octet-stream;base64,"+bin.toString("base64");
    return writeFileSync(resolve(out,file),JSON.stringify(json,null,2));
   }
   const js=Buffer.from(JSON.stringify(data));const n=(js.length+3)&~3;
   const header=Buffer.alloc(20);header.writeUInt32LE(0x46546c67);header.writeUInt32LE(2,4);header.writeUInt32LE(28+n+bin.length,8);header.writeUInt32LE(n,12);header.writeUInt32LE(0x4e4f534a,16);
   const binHeader=Buffer.alloc(8);binHeader.writeUInt32LE(bin.length);binHeader.writeUInt32LE(0x004e4942,4);
   writeFileSync(resolve(out,file),Buffer.concat([header,js,Buffer.alloc(n-js.length,32),binHeader,bin]));
 }
 return {data,add,save};
}
function mesh(f){
 const {data,add}=f;
 const p=add([-.45,0,0,.45,0,0,0,.85,0],"VEC3",3,[-.45,0,0],[.45,.85,0]);
 const i=add([0,1,2],"SCALAR",3,undefined,undefined,true);
 data.meshes=[{primitives:[{attributes:{POSITION:p},indices:i,material:0}]}];
 data.materials=[{doubleSided:true,pbrMetallicRoughness:{baseColorFactor:[.13,.72,.82,1],metallicFactor:0,roughnessFactor:.65}}];
}
function animate(f,target,path,values){
 const {data,add}=f;
 const time=add([0,1],"SCALAR",2,[0],[1]);
 const valuesId=add(values,path==="rotation"?"VEC4":"VEC3",2);
 data.animations=[{name:path==="rotation"?"Arm Sweep":"Slide X",samplers:[{input:time,output:valuesId,interpolation:"LINEAR"}],channels:[{sampler:0,target:{node:target,path}}]}];
}
{
 const f=make();mesh(f);
 f.data.nodes=[{name:"Sliding Triangle",mesh:0}];animate(f,0,"translation",[0,0,0,1,0,0]);
 f.save("animated.gltf");f.save("animated.glb");
}
const rig=[
 ["hips",null,[0,1,0]],["spine","hips",[0,.2,0]],["chest","spine",[0,.26,0]],["neck","chest",[0,.2,0]],["head","neck",[0,.15,0]],
 ["leftUpperArm","chest",[.22,.14,0]],["leftLowerArm","leftUpperArm",[.25,0,0]],["leftHand","leftLowerArm",[.23,0,0]],
 ["rightUpperArm","chest",[-.22,.14,0]],["rightLowerArm","rightUpperArm",[-.25,0,0]],["rightHand","rightLowerArm",[-.23,0,0]],
 ["leftUpperLeg","hips",[.11,-.1,0]],["leftLowerLeg","leftUpperLeg",[0,-.38,0]],["leftFoot","leftLowerLeg",[0,-.38,.07]],
 ["rightUpperLeg","hips",[-.11,-.1,0]],["rightLowerLeg","rightUpperLeg",[0,-.38,0]],["rightFoot","rightLowerLeg",[0,-.38,.07]],
];
function skeleton(f,withMesh){
 const nodes=rig.map(([name,parent,translation])=>({name,translation}));
 const bones=Object.fromEntries(rig.map(([name],node)=>[name,{node}]));
 for(const [name,parent] of rig){
   if(parent)(nodes[bones[parent].node].children??=[]).push(bones[name].node);
 }
 if(withMesh){
  mesh(f);
  // Node-attached visual proxy: follows the humanoid bone without requiring skinning.
  nodes[bones.leftLowerArm.node].children.push(nodes.length);
  nodes.push({name:"Visible Arm Marker",mesh:0,translation:[.1,0,0],scale:[.28,.28,.28]});
  nodes[bones.hips.node].children.push(nodes.length);
  nodes.push({name:"Torso Marker",mesh:0,translation:[0,-.3,0],scale:[.48,.8,.48]});
 }
 f.data.nodes=nodes;
 return bones;
}
{
 const f=make();const bones=skeleton(f,true);
 f.data.extensionsUsed=["VRMC_vrm"];
 f.data.extensions={VRMC_vrm:{specVersion:"1.0",meta:{name:"R3F Synthetic Avatar",authors:["R3F Fixture"],licenseUrl:"https://vrm.dev/licenses/1.0/"},humanoid:{humanBones:bones}}};
 f.save("avatar.vrm");
}
{
 const f=make();const bones=skeleton(f,false);
 f.data.extensionsUsed=["VRMC_vrm_animation"];
 f.data.extensions={VRMC_vrm_animation:{specVersion:"1.0",humanoid:{humanBones:bones}}};
 animate(f,bones.leftUpperArm.node,"rotation",[0,0,0,1,0,0,Math.SQRT1_2,Math.SQRT1_2]);
 f.save("motion.vrma");
}
// Skinned glTF uses actual Three Bone and SkinnedMesh objects for rig UI checks.
{
 const f=make();const {data,add}=f;
 data.scenes[0].nodes=[0,3];
 data.nodes=[
  {name:"RigRoot",children:[1]},
  {name:"Arm_Joint",translation:[0,.65,0],children:[2]},
  {name:"Hand_Joint",translation:[.58,0,0]},
  {name:"RigMesh",mesh:0,skin:0},
 ];
 const p=add([-.1,0,0,.12,0,0,.64,.82,0,.45,.82,0],"VEC3",4,[-.1,0,0],[.64,.82,0]);
 const i=add([0,1,2,0,2,3],"SCALAR",6,undefined,undefined,true);
 const j=add([0,0,0,0,0,0,0,0,2,0,0,0,1,0,0,0],"VEC4",4,undefined,undefined,true);
 const w=add([1,0,0,0,1,0,0,0,1,0,0,0,1,0,0,0],"VEC4",4);
 const id=(x=0,y=0)=>[1,0,0,0,0,1,0,0,0,0,1,0,x,y,0,1];
 const ib=add([...id(),...id(0,-.65),...id(-.58,-.65)],"MAT4",3);
 data.skins=[{skeleton:0,joints:[0,1,2],inverseBindMatrices:ib}];
 data.meshes=[{primitives:[{attributes:{POSITION:p,JOINTS_0:j,WEIGHTS_0:w},indices:i,material:0}]}];
 data.materials=[{doubleSided:true,pbrMetallicRoughness:{baseColorFactor:[.76,.36,.13,1]}}];
 animate(f,1,"rotation",[0,0,0,1,0,0,Math.SQRT1_2,Math.SQRT1_2]);
 f.save("rigged.glb");f.save("rigged.gltf");
}
const blender=process.env.R3F_BLENDER_EXE ?? "C:/Program Files/Blender Foundation/Blender 5.3/blender.exe";
const py=[
 "import bpy",
 "bpy.ops.wm.read_factory_settings(use_empty=True)",
 "bpy.ops.mesh.primitive_cube_add(size=1)",
 "obj=bpy.context.object",
 'obj.name="Sliding Cube"',
 "bpy.context.scene.render.fps=24",
 "bpy.context.scene.frame_start=1",
 "bpy.context.scene.frame_end=25",
 "obj.keyframe_insert(data_path='location',frame=1)",
 "obj.location.x=1",
 "obj.keyframe_insert(data_path='location',frame=25)",
 "bpy.context.scene.frame_set(1)",
 "bpy.ops.export_scene.fbx(filepath="+JSON.stringify(resolve(out,"animated.fbx").replaceAll("\\","/"))+",use_selection=True,bake_anim=True,bake_anim_use_nla_strips=False,bake_anim_use_all_actions=False,add_leaf_bones=False)",
 "bpy.ops.wm.read_factory_settings(use_empty=True)",
 "arm=bpy.data.armatures.new('FixtureSkeleton')",
 "rig=bpy.data.objects.new('FixtureRig',arm)",
 "bpy.context.collection.objects.link(rig)",
 "bpy.context.view_layer.objects.active=rig",
 "rig.select_set(True)",
 "bpy.ops.object.mode_set(mode='EDIT')",
 "upper=arm.edit_bones.new('Upper')",
 "upper.head=(0,0,0)",
 "upper.tail=(0,0,1)",
 "lower=arm.edit_bones.new('Lower')",
 "lower.head=(0,0,1)",
 "lower.tail=(1,0,1)",
 "lower.parent=upper",
 "lower.use_connect=True",
 "hand=arm.edit_bones.new('Tip')",
 "hand.head=(1,0,1)",
 "hand.tail=(1.4,0,1)",
 "hand.parent=lower",
 "hand.use_connect=True",
 "bpy.ops.object.mode_set(mode='OBJECT')",
 "bpy.ops.mesh.primitive_cube_add(size=1,location=(1,0,1))",
 "skin=bpy.context.object",
 "skin.name='TipMarkerSkin'",
 "weights=skin.vertex_groups.new(name='Tip')",
 "weights.add(list(range(8)),1,'REPLACE')",
 "modifier=skin.modifiers.new('Fixture deformation','ARMATURE')",
 "modifier.object=rig",
 "rig.select_set(True)",
 "bpy.ops.export_scene.fbx(filepath="+JSON.stringify(resolve(out,"rigged.fbx").replaceAll("\\","/"))+",use_selection=True,bake_anim=False,add_leaf_bones=False)"
].join("\n");
const run=spawnSync(blender,["--factory-startup","-b","--python-exit-code","1","--python-expr",py],{stdio:"inherit",windowsHide:true});
if(run.status!==0) throw (run.error ?? new Error("Fixture FBX export failed: "+run.status));
console.log(out);
