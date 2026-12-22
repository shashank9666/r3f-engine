import assert from "node:assert/strict";
import test from "node:test";
import { Bone, Object3D, Scene } from "three";
import { describeVrmAvatar, sampleFaceTrack, vrmSpecLabel, writeFaceKey } from "../src/VrmAvatar.ts";

const humanoidParents = {
  spine: "hips", chest: "spine", upperChest: "chest", neck: "upperChest", head: "neck",
  leftEye: "head", rightEye: "head", jaw: "head",
  leftUpperLeg: "hips", leftLowerLeg: "leftUpperLeg", leftFoot: "leftLowerLeg", leftToes: "leftFoot",
  rightUpperLeg: "hips", rightLowerLeg: "rightUpperLeg", rightFoot: "rightLowerLeg", rightToes: "rightFoot",
  leftShoulder: "upperChest", leftUpperArm: "leftShoulder", leftLowerArm: "leftUpperArm", leftHand: "leftLowerArm",
  rightShoulder: "upperChest", rightUpperArm: "rightShoulder", rightLowerArm: "rightUpperArm", rightHand: "rightLowerArm",
};
for (const side of ["left", "right"]) {
  for (const finger of ["Thumb", "Index", "Middle", "Ring", "Little"]) {
    if (finger === "Thumb") {
      humanoidParents[side + "ThumbMetacarpal"] = side + "Hand";
      humanoidParents[side + "ThumbProximal"] = side + "ThumbMetacarpal";
      humanoidParents[side + "ThumbDistal"] = side + "ThumbProximal";
    } else {
      humanoidParents[side + finger + "Proximal"] = side + "Hand";
      humanoidParents[side + finger + "Intermediate"] = side + finger + "Proximal";
      humanoidParents[side + finger + "Distal"] = side + finger + "Intermediate";
    }
  }
}
const humanoidNames = ["hips", ...Object.keys(humanoidParents)];

function bone(name, parent) {
  const created = new Bone();
  created.name = name;
  parent.add(created);
  return created;
}
function node(name, parent) {
  const created = new Object3D();
  created.name = name;
  parent.add(created);
  return created;
}

/** A VRM-shaped stand-in: raw humanoid bones under an armature, a normalized twin hierarchy
 * beside them, plus extension bones (tail, furry ear) that only exist on the raw skeleton. */
function fakeAvatar({ meta, declared = null, tail = 2, ear = 3, duplicateExtra = false } = {}) {
  const scene = new Scene();
  const armature = node("Armature", scene);
  const raw = { hips: bone("J_Bip_C_Hips", armature) };
  for (const name of humanoidNames.slice(1)) raw[name] = bone(name, raw[humanoidParents[name]]);

  const normalizedRoot = node("VRMHumanoidRig", scene);
  const normalized = { hips: node("Normalized_J_Bip_C_Hips", normalizedRoot) };
  for (const name of humanoidNames.slice(1))
    normalized[name] = node("Normalized_" + name, normalized[humanoidParents[name]]);

  const extensions = [];
  const addChain = (names, parent) => {
    let current = parent;
    for (const name of names) { current = bone(name, current); extensions.push(current); }
  };
  addChain(Array.from({ length: tail }, (_, i) => "J_Bip_C_Tail" + (i + 1)), raw.hips);
  addChain(Array.from({ length: ear }, (_, i) => "J_Bip_C_Ear" + (i + 1)), raw.head);
  if (duplicateExtra) { bone("J_Bip_C_Ear1", raw.head); bone("J_Bip_C_Ear1", raw.head); }

  const aa = { expressionName: "aa", isBinary: false };
  const blink = { expressionName: "blink", isBinary: true };
  const custom = { expressionName: "customSmile", isBinary: false };
  const vrm = {
    scene,
    meta,
    humanoid: {
      humanBones: Object.fromEntries(humanoidNames.map(name => [name, { node: raw[name] }])),
      getRawBoneNode: name => raw[name] ?? null,
      getNormalizedBoneNode: name => normalized[name] ?? null,
    },
    expressionManager: { expressions: [aa, blink, custom], presetExpressionMap: { aa, blink } },
  };
  return { vrm, declared };
}

function describe(options = {}) {
  const { vrm, declared } = fakeAvatar(options);
  return describeVrmAvatar(vrm, declared);
}

const groups = (rig, group) => rig.bones.filter(entry => entry.group === group).map(entry => entry.name);
const chainNames = rig => rig.chains.map(chain => chain.name);

test("reports the selected spec version and prefers VRM 1.0 when the meta is unreadable", () => {
  assert.equal(describe({ meta: { metaVersion: "1" } }).spec, "1.0");
  assert.equal(describe({ meta: { metaVersion: "0" } }).spec, "0.x");
  assert.equal(describe({ meta: undefined }).spec, "1.0");
  assert.equal(describe({ meta: {}, declared: "0.x" }).spec, "0.x");
  assert.equal(describe({ meta: {}, declared: "1.0" }).spec, "1.0");
  assert.equal(describe({ meta: { name: "Test Avatar" } }).title, "Test Avatar");
  assert.equal(vrmSpecLabel({ spec: "1.0" }), "VRM 1.0");
  assert.equal(vrmSpecLabel({ spec: "0.x" }), "VRM 0.x → 1.0");
});

test("lists body, face and finger bones from the normalized humanoid", () => {
  const rig = describe();
  assert.ok(groups(rig, "body").includes("hips"));
  assert.ok(groups(rig, "body").includes("leftUpperArm"));
  assert.deepEqual(groups(rig, "face"), ["leftEye", "rightEye", "jaw"]);
  assert.equal(groups(rig, "fingers").length, 30);
  assert.ok(groups(rig, "fingers").includes("leftIndexProximal"));
  // Normalized twins are not Bones, and raw humanoid nodes are posed through their twin.
  assert.ok(!rig.bones.some(entry => entry.name.startsWith("Normalized_")));
  assert.ok(!rig.bones.some(entry => entry.name === "J_Bip_C_Hips"));
});

test("adopts tails, furry ears and other extensions as extras", () => {
  const rig = describe({ duplicateExtra: true });
  assert.deepEqual([...groups(rig, "extras")].sort(), [
    "J_Bip_C_Ear1", "J_Bip_C_Ear1 (2)", "J_Bip_C_Ear1 (3)", "J_Bip_C_Ear2", "J_Bip_C_Ear3",
    "J_Bip_C_Tail1", "J_Bip_C_Tail2",
  ]);
  assert.equal(rig.bones.length, groups(rig, "body").length + groups(rig, "face").length
    + groups(rig, "fingers").length + groups(rig, "extras").length);
});

test("builds limb, finger and extension IK chains, and skips chains it cannot hold", () => {
  const rig = describe();
  for (const name of ["leftHand", "rightHand", "leftFoot", "rightFoot"])
    assert.ok(chainNames(rig).includes(name), name);
  for (const side of ["left", "right"])
    for (const finger of ["Thumb", "Index", "Middle", "Ring", "Little"])
      assert.ok(chainNames(rig).includes(side + finger), side + finger);
  for (const chain of rig.chains) {
    assert.equal(chain.middle.parent, chain.root, chain.name);
    assert.equal(chain.end.parent, chain.middle, chain.name);
  }
  // The two-bone tail hangs off a humanoid bone, so vrm.update() would rewrite its root.
  assert.ok(!chainNames(rig).includes("J_Bip_C_Tail2"));
  // The three-bone ear is all extras, so it solves.
  assert.ok(chainNames(rig).includes("J_Bip_C_Ear3"));
});

test("describes preset and custom face channels", () => {
  assert.deepEqual(describe().expressions, [
    { name: "aa", label: "Mouth A", preset: true, binary: false },
    { name: "blink", label: "Blink", preset: true, binary: true },
    { name: "customSmile", label: "customSmile", preset: false, binary: false },
  ]);
  assert.deepEqual(describe({ meta: { metaVersion: "0" } }).expressions.map(channel => channel.name),
    ["aa", "blink", "customSmile"]);
});

test("samples a face track between, before and after its keys", () => {
  const keys = [{ t: 0, v: 0 }, { t: 1, v: 1 }, { t: 2, v: 1 }, { t: 3, v: 0 }];
  assert.equal(sampleFaceTrack([], 1), 0);
  assert.equal(sampleFaceTrack(keys, -5), 0);
  assert.equal(sampleFaceTrack(keys, 0.5), 0.5);
  assert.equal(sampleFaceTrack(keys, 2), 1);
  assert.equal(sampleFaceTrack(keys, 2.5), 0.5);
  assert.equal(sampleFaceTrack(keys, 9), 0);
  assert.equal(sampleFaceTrack(keys, Number.NaN), 0);
});

test("writes face keys on the frame grid, replacing a key on the same frame", () => {
  assert.deepEqual(writeFaceKey([], 0, 1), [{ t: 0, v: 1 }]);
  const atHalf = writeFaceKey([], 0.5, 0.25);
  assert.deepEqual(atHalf, [{ t: 0.5, v: 0.25 }]);
  const replaced = writeFaceKey(atHalf, 0.51, 0.75);
  assert.equal(replaced.length, 1);
  assert.equal(replaced[0].v, 0.75);
  const ordered = writeFaceKey(replaced, 2, 0.5);
  assert.deepEqual(writeFaceKey(ordered, 1, 1).map(key => key.t), [0.5, 1, 2]);
  assert.deepEqual(writeFaceKey([], 0, 5), [{ t: 0, v: 1 }]);
  assert.deepEqual(writeFaceKey([], -1, -5), [{ t: 0, v: 0 }]);
  assert.deepEqual(writeFaceKey([], Number.NaN, Number.NaN), [{ t: 0, v: 0 }]);
});
