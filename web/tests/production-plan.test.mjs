import assert from "node:assert/strict";
import test from "node:test";
import {buildProductionPlan,portraitCrop,productionSteps} from "../src/ProductionPlan.ts";
test("all six workflows ship in a manual draft with crop and recording presets",()=>{
 const plan=buildProductionPlan({title:" Final Cut ",hook:"The light goes out",caption:"A film",credits:"CC0 room tone",seconds:15,profile:"instagram"});
 assert.equal(plan.title,"Final Cut");assert.equal(plan.render.aspect,"portrait");
 assert.equal(plan.publishing,"manual");assert.equal(plan.soundCredits,"CC0 room tone");
 assert.equal(new Set(plan.steps.map(x=>x.id)).size,6);
 assert.equal(productionSteps.length,6);
});
test("portrait capture center-crops at a true 9:16, with even dimensions",()=>{
 for(const [w,h] of [[1920,1080],[1080,1920],[1019,517]]){
  const c=portraitCrop(w,h);assert.equal(c.width*16,c.height*9);
  assert.equal(c.width%2,0);assert.equal(c.height%2,0);
  assert.ok(c.x>=0&&c.y>=0&&c.x+c.width<=w&&c.y+c.height<=h);
  assert.ok(Math.abs(w-2*c.x-c.width)<2);
 }
 assert.throws(()=>portraitCrop(2,2));
});
test("rejects invalid runtime before generating metadata",()=>{
 assert.throws(()=>buildProductionPlan({title:"",hook:"",caption:"",credits:"",seconds:NaN,profile:"film"}));
});
