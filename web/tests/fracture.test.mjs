import test from "node:test";
import assert from "node:assert/strict";
import { schema } from "../src/scene.ts";
import { fractureGeometry } from "../src/FractureMesh.ts";

const a=[-.5,-.5,-.5], b=[.5,-.5,-.5], c=[-.5,.5,-.5], d=[-.5,-.5,.5];
const faces=[
  {vertices:[a,c,b],interior:false},{vertices:[a,b,d],interior:false},
  {vertices:[a,d,c],interior:false},{vertices:[b,c,d],interior:true},
];
const actor={name:"Wedge",shape:"box",position:[0,4,0],rotation:[0,0,0],size:[2,3,4],color:[255,180,80],
  dynamic:true,friction:.5,restitution:.1};
const scene=objects=>({name:"Fracture",version:1,objects});

test("imports a closed fracture piece with scaled hull, flat normals, and separate cut material",()=>{
  const obj=schema.parse(scene([{...actor,fracture_mesh:{faces}}])).objects[0];
  const {geometry,hull}=fractureGeometry(obj.fracture_mesh,obj.size);
  assert.equal(hull.length,12);
  assert.equal(geometry.getAttribute("position").count,12);
  assert.deepEqual(geometry.groups,[{start:0,count:9,materialIndex:0},{start:9,count:3,materialIndex:1}]);
  assert.equal(geometry.getAttribute("normal").getZ(0),-1);
  geometry.computeBoundingBox();
  assert.deepEqual(geometry.boundingBox.min.toArray(),[-1,-1.5,-2]);
  assert.deepEqual(geometry.boundingBox.max.toArray(),[1,1.5,2]);
});

test("rejects open, flat, backwards, oversized and non-box fracture data but accepts legacy scenes",()=>{
  assert.ok(schema.safeParse(scene([actor])).success);
  for(const invalid of [
    {...actor,fracture_mesh:{faces:faces.map(f=>({...f,vertices:f.vertices.map(([x,y])=>[x,y,0])}))}},
    {...actor,fracture_mesh:{faces:faces.map(f=>({...f,vertices:[...f.vertices].reverse()}))}},
    {...actor,fracture_mesh:{faces:[faces[0],faces[1],faces[2],faces[1]]}},
    {...actor,fracture_mesh:{faces:Array.from({length:65},()=>faces[0])}},
    {...actor,size:[2,2,2],shape:"sphere",fracture_mesh:{faces}},
  ]) assert.equal(schema.safeParse(scene([invalid])).success,false);
});

test("reads native bonds and rejects invalid or inconsistent group thresholds",()=>{
  const chunk={...actor,fracture_mesh:{faces},fracture_bond:{group:2,break_impulse:30}};
  assert.ok(schema.safeParse(scene([chunk,{...chunk,name:"Second chunk"}])).success);
  assert.equal(schema.safeParse(scene([chunk,{...chunk,dynamic:false}])).success,false);
  assert.equal(schema.safeParse(scene([chunk,{...chunk,fracture_bond:{group:2,break_impulse:60}}])).success,false);
});
