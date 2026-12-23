import assert from "node:assert/strict";
import test from "node:test";
import { TemporalPreviewPolicy, temporalJitter } from "../src/TemporalPreviewPolicy.ts";
const mat = () => Array.from({length:16}, (_, i) => Number(i % 5 === 0));
const input = () => ({ allowed:true, width:1920, height:1080, epoch:1, view:mat(), projection:mat() });

test("does not collect on the cut frame, then caps history at eight samples", () => {
  const p = new TemporalPreviewPolicy(), f = input();
  assert.deepEqual(p.step(f), {collect:false,index:0});
  for(let i=0;i<temporalJitter.length+3;i++)
    assert.deepEqual(p.step(f), {collect:true,index:Math.min(i,temporalJitter.length)});
  f.view[12] = 4;
  assert.equal(p.step(f).collect,false);
  assert.deepEqual(p.step(f),{collect:true,index:0});
});

test("view motion, projection, resize and content changes discard history", () => {
  const p = new TemporalPreviewPolicy(), f = input();
  assert.equal(p.step(f).collect,false);
  assert.equal(p.step(f).collect,true);
  for(const change of [
    () => {f.view[12] += .001;}, () => {f.projection[0] += .01;}, () => {f.width = 1280;}, () => {f.epoch++;},
  ]) {
    change();
    assert.equal(p.step(f).collect,false);
    assert.deepEqual(p.step(f),{collect:true,index:0});
  }
  f.allowed=false;
  assert.equal(p.step(f).collect,false);
  f.allowed=true;
  assert.equal(p.step(f).collect,false);
});

test("settled jitter is centered and starts with an unshifted frame",()=>{
  assert.deepEqual(temporalJitter[0],[0,0]);
  assert.equal(temporalJitter.reduce((s,[x])=>s+x,0),0);
  assert.equal(temporalJitter.reduce((s,[,y])=>s+y,0),0);
});
