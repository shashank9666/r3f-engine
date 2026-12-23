import test from "node:test";
import assert from "node:assert/strict";
import {actorTrackSchema,actorSampleTime,actorBlendWeight,actorStripsSchema,actorStripSpan,sampleActorStrips,validateActorStripSources,defaultActorTrack} from "../src/ActorTrack.ts";

test("actors share time but apply their own frame offset, speed, and end behavior",()=>{
  const a={...defaultActorTrack};
  const b={...a,startFrame:12,speed:2};
  assert.equal(actorSampleTime(a,.25,1),.25);
  assert.equal(actorSampleTime(b,.25,1),0);
  assert.equal(actorSampleTime(b,.5,1),0);
  assert.equal(actorSampleTime(b,.75,1),.5);
  assert.equal(actorSampleTime(b,3,1),1);
  assert.equal(actorSampleTime({...b,loop:true},1.125,1),.25);
  assert.equal(actorSampleTime(b,Infinity,1),0);
});
test("actor track manifest rejects invalid indices and time settings",()=>{
  for(const patch of [{clip:-1},{startFrame:1.5},{speed:0},{loop:"yes"}])
    assert.equal(actorTrackSchema.safeParse({...defaultActorTrack,...patch}).success,false);
});

test("crossfade weights are deterministic at pre-roll, exact boundaries and the midpoint",()=>{
  const track={...defaultActorTrack,blend:{clip:1,startFrame:12,frames:12}};
  assert.equal(actorBlendWeight(track,.49),0);
  assert.equal(actorBlendWeight(track,.5),0);
  assert.equal(actorBlendWeight(track,.75),.5);
  assert.equal(actorBlendWeight(track,1),1);
  assert.equal(actorBlendWeight(track,1.4),1);
  assert.equal(actorTrackSchema.safeParse({...track,blend:{...track.blend,clip:0}}).success,false);
  assert.equal(actorTrackSchema.safeParse({...track,startFrame:13}).success,false);
});

const strips=[
  {clip:0,startFrame:0,inFrame:6,outFrame:12,speed:1,fade:0},
  {clip:0,startFrame:24,inFrame:0,speed:2,fade:6},
  {clip:1,startFrame:48,inFrame:12,outFrame:24,speed:1,fade:0},
];
const clips=[{duration:2},{duration:1}];
test("three strips sample exactly across gaps, fades, hard cuts, and backwards seeks",()=>{
  assert.equal(actorStripSpan(strips[0],2),6);
  assert.deepEqual(sampleActorStrips(strips,clips,.75),[{index:0,seconds:.5,weight:1}]);
  assert.deepEqual(sampleActorStrips(strips,clips,1),[{index:0,seconds:.5,weight:1}]);
  assert.deepEqual(sampleActorStrips(strips,clips,1.125),[{index:0,seconds:.5,weight:.5},{index:1,seconds:.25,weight:.5}]);
  assert.deepEqual(sampleActorStrips(strips,clips,1.25),[{index:1,seconds:.5,weight:1}]);
  assert.deepEqual(sampleActorStrips(strips,clips,2),[{index:2,seconds:.5,weight:1}]);
  assert.deepEqual(sampleActorStrips(strips,clips,0),[{index:0,seconds:.25,weight:1}]);
});
test("strip projects reject duplicate starts, triple fades and source frames outside the clip",()=>{
  assert.equal(actorStripsSchema.safeParse(strips).success,true);
  assert.equal(actorStripsSchema.safeParse([strips[0],strips[1],{...strips[2],startFrame:24}]).success,false);
  assert.equal(actorStripsSchema.safeParse([strips[0],strips[1],{...strips[2],startFrame:29}]).success,false);
  assert.throws(()=>validateActorStripSources(strips,[{duration:2},{duration:.9}]),/out-of-range/);
});
