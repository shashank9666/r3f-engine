import test from "node:test";
import assert from "node:assert/strict";
import {sequenceFrame,validateSequenceRange} from "../src/FrameSequence.ts";

test("ranges are inclusive and sampled from the clip origin",()=>{
  assert.equal(validateSequenceRange({first:24,last:26,fps:24},1.5),3);
  assert.deepEqual(sequenceFrame(25,24),{frame:25,seconds:25/24,file:"frame_000025.png"});
  assert.equal(validateSequenceRange({first:30,last:30,fps:30},1),1);
});
test("limits protect files and reject times outside the clip",()=>{
  for(const range of [
    {first:0,last:25,fps:24},{first:5,last:4,fps:24},{first:-1,last:0,fps:24},
    {first:.5,last:4,fps:24},{first:0,last:2,fps:15},{first:0,last:36000,fps:24}
  ])assert.throws(()=>validateSequenceRange(range,range.last>25?3000:1));
});
