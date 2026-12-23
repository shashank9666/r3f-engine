import test from "node:test";
import assert from "node:assert/strict";
import {shotProjectSchema,validateShotClips} from "../src/ShotProject.ts";

const camera={id:1,name:"Wide",kind:"perspective",position:[0,2,4],rotation:[0,0,0],scale:[1,1,1],visible:true};
const state={kind:"shot-project",version:1,reflectionProbe:null,cameras:[camera],
  tracks:[{clip:0,cuts:[{frame:0,cameraId:1},{frame:12,cameraId:1}]}],clip:0,activeCamera:1,
  previewCuts:true,environment:"scene",model:true,motion:false};

test("a saved shot project keeps portable camera references and exact cut frames",()=>{
  assert.deepEqual(shotProjectSchema.parse(JSON.parse(JSON.stringify(state))),state);
  assert.doesNotThrow(()=>validateShotClips(state,[{duration:.5}]));
  assert.throws(()=>validateShotClips(state,[{duration:.49}]),/outside its source clip/);
  assert.throws(()=>validateShotClips({...state,clip:3},[{duration:1}]),/saved clip is missing/);
});
test("invalid camera IDs, repeated frames, bad lenses and unsupported state fail before scene restore",()=>{
  const accepts=v=>shotProjectSchema.safeParse({...state,...v}).success;
  assert.equal(accepts({cameras:[camera,camera]}),false);
  assert.equal(accepts({activeCamera:99}),false);
  assert.equal(accepts({cameras:[{...camera,cameraData:{near:5,far:3}}]}),false);
  assert.equal(accepts({tracks:[{clip:0,cuts:[{frame:1,cameraId:99}]}]}),false);
  assert.equal(accepts({tracks:[{clip:0,cuts:[{frame:1,cameraId:1},{frame:1,cameraId:1}]}]}),false);
  assert.equal(accepts({model:false}),false);
  assert.equal(accepts({version:2}),false);
});
