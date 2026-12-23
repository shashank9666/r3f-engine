import assert from "node:assert/strict";
import test from "node:test";
import { previewMsaa } from "../src/PreviewAntiAliasing.ts";

const defaults={hdr:true, bypass:false, fxaa:false, smaa:false, maxSamples:4, samples:2, explicit:false};
test("explicit MSAA enables the otherwise idle composer without changing the default", () => {
  assert.deepEqual(previewMsaa(defaults),{sampleCount:2,activateComposer:false});
  assert.deepEqual(previewMsaa({...defaults, samples:4, explicit:true}),{sampleCount:4,activateComposer:true});
  assert.deepEqual(previewMsaa({...defaults, samples:0, explicit:true}),{sampleCount:0,activateComposer:false});
});
test("MSAA respects capability, bypass and mutually exclusive AA settings", () => {
  assert.equal(previewMsaa({...defaults, maxSamples:2, samples:4}).sampleCount,2);
  assert.equal(previewMsaa({...defaults, bypass:true, explicit:true}).activateComposer,false);
  for(const patch of [{smaa:true},{fxaa:true},{hdr:false},{maxSamples:0}]){
    assert.deepEqual(previewMsaa({...defaults, explicit:true,...patch}),{sampleCount:0,activateComposer:false});
  }
});
