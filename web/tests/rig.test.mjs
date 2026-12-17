import assert from "node:assert/strict";
import test from "node:test";
import { Bone, Group, Quaternion, Vector3 } from "three";
import { TwoBoneIK } from "../src/TwoBoneIK.ts";

function rig(upper=1, lower=1) {
  const model=new Group(), root=new Bone(), middle=new Bone(), end=new Bone();
  model.add(root); root.add(middle); middle.add(end);
  middle.position.x=upper; end.position.x=lower;
  return {model,root,middle,end};
}
const world=joint=>joint.getWorldPosition(new Vector3());
const rotation=joint=>joint.getWorldQuaternion(new Quaternion());
const close=(a,b,tolerance=1e-6)=>assert.ok(Math.abs(a-b)<tolerance,"Expected "+a+" to equal "+b);
function near(a,b) { close(a.distanceTo(b),0); }

test("reaches a world target on a fitted, rotated and uniformly scaled model",()=>{
  const chain=rig(1.2,.8), solver=new TwoBoneIK();
  chain.model.position.set(1,2,3); chain.model.rotation.set(.15,-.45,.62);
  chain.model.scale.setScalar(2.3); chain.middle.rotation.z=.6; chain.end.rotation.y=.3;
  const goal=world(chain.root).add(new Vector3(1.2,2.5,-.3));
  const pole=new Vector3(), endQ=rotation(chain.end), before=solver.measure(chain);
  const restored=new Map();
  assert.equal(solver.capturePole(chain,pole),true);
  close(solver.solve(chain,goal,pole,32,b=>restored.set(b,b.quaternion.clone())),0);
  near(world(chain.end),goal);
  close(rotation(chain.end).angleTo(endQ),0);
  close(solver.measure(chain).upper,before.upper);
  close(solver.measure(chain).lower,before.lower);
  const solved=world(chain.middle);
  for(const [bone,q] of restored)bone.quaternion.copy(q);
  solver.solve(chain,goal,pole,32,()=>{});
  near(world(chain.middle),solved);
});

test("swivel changes the elbow plane, not the end target",()=>{
  const chain=rig(), solver=new TwoBoneIK();
  const goal=new Vector3(1,0,0),pole=new Vector3(0,1,0);
  solver.solve(chain,goal,pole,0,()=>{});
  const elbow=world(chain.middle);
  close(elbow.y,Math.sqrt(.75));
  solver.solve(chain,goal,pole,90,()=>{});
  near(world(chain.end),goal);
  close(world(chain.middle).z,Math.sqrt(.75));
});

test("clamps to maximum and minimum reach without stretching or flipping to NaN",()=>{
  const chain=rig(1.5,.5),solver=new TwoBoneIK(),pole=new Vector3(0,0,1);
  close(solver.solve(chain,new Vector3(0,4,0),pole,0,()=>{}),2);
  near(world(chain.end),new Vector3(0,2,0));
  close(solver.solve(chain,new Vector3(0,.1,0),pole,0,()=>{}),.9);
  near(world(chain.end),new Vector3(0,1,0));
});

test("straight, folded and unsupported chains fail safely",()=>{
  const chain=rig(),solver=new TwoBoneIK(),pole=new Vector3();
  assert.ok(solver.capturePole(chain,pole));
  close(pole.length(),1);close(pole.x,0);
  close(solver.solve(chain,new Vector3(),pole,0,()=>{}),0);
  chain.root.scale.set(1,2,1);
  assert.equal(solver.solve(chain,new Vector3(),pole,0,()=>assert.fail("must not modify pose")),null);
  chain.root.scale.set(-1,1,1);
  assert.equal(solver.measure(chain),null);
  chain.root.scale.set(1,1,1);
  chain.middle.position.setScalar(0);
  assert.equal(solver.measure(chain),null);
});
