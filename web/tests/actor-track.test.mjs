import test from "node:test";
import assert from "node:assert/strict";
import {actorTrackSchema,actorSampleTime,actorBlendWeight,defaultActorTrack} from "../src/ActorTrack.ts";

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
