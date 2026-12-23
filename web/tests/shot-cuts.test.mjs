import test from "node:test";
import assert from "node:assert/strict";
import {putShotCut,shotCameraAt} from "../src/ShotCuts.ts";

test("cuts sort, replace a same-frame cut, and retain the first shot before its mark",()=>{
  let cuts=putShotCut([], {frame:24,cameraId:7});
  cuts=putShotCut(cuts,{frame:8,cameraId:1});
  cuts=putShotCut(cuts,{frame:24,cameraId:2});
  assert.deepEqual(cuts,[{frame:8,cameraId:1},{frame:24,cameraId:2}]);
  assert.equal(shotCameraAt(cuts,0),1);
  assert.equal(shotCameraAt([],1),null);
});
test("selections change at the exact time when export runs at a different fps",()=>{
  const cuts=[{frame:0,cameraId:0},{frame:12,cameraId:2},{frame:24,cameraId:7}];
  assert.equal(shotCameraAt(cuts,14/30),0);
  assert.equal(shotCameraAt(cuts,15/30),2);
  assert.equal(shotCameraAt(cuts,29/30),2);
  assert.equal(shotCameraAt(cuts,30/30),7);
});
