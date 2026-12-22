// Generates a 10 second looping dance as a VRM Animation (.vrma) that the preview can
// import onto any VRM 1.0 / 0.x avatar. Run:  node tools/make-dance-vrma.mjs [out.vrma]
import { writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const out = resolve(process.argv[2] ?? resolve(dirname(fileURLToPath(import.meta.url)), "../public/dance.vrma"));
const FPS = 60;
const DURATION = 10; // seconds, loops: every motion below repeats over exactly 10 s
const BEATS = 20; // 120 BPM, one beat every 0.5 s

// --- choreography -----------------------------------------------------------
// Euler angles in radians. Every bone of the generated skeleton rests with an
// identity rotation, so these are world-aligned axes: +X lean forward/leg back,
// +Y twist to the character's left, +Z lift the left side / right side down.

const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const S = (f, t, ph = 0) => Math.sin(2 * Math.PI * f * t + ph);

/** Five two-second phrases (4 beats each @120 BPM), blended smoothly at the joins. */
function phraseAt(index, lt) {
  const beat = S(2, lt);                      // 0.5 s bounce
  const half = S(1, lt);                      // 1 s pulse
  const bob = 0.03 * Math.abs(beat);
  const liftL = Math.max(0, half);
  const liftR = Math.max(0, -half);
  const base = {
    hips: [0.04 * beat, 0.12 * half, 0.08 * half],
    hipsTranslation: [0, 1 + bob, 0],
    spine: [-0.03, -0.06 * half, -0.04 * half],
    chest: [-0.04, -0.1 * half, -0.04 * half],
    upperChest: [-0.02, -0.08 * half, -0.03 * half],
    neck: [0.04 * beat, 0.06 * half, 0.05 * half],
    head: [0.07 * beat, 0.1 * half, 0.08 * half],
    leftShoulder: [0, 0, 0], rightShoulder: [0, 0, 0],
    leftUpperArm: [0, 0, 0], leftLowerArm: [0, 0, -0.3],
    leftHand: [0, 0, 0],
    rightUpperArm: [0, 0, 0], rightLowerArm: [0, 0, 0.3],
    rightHand: [0, 0, 0],
    leftUpperLeg: [-0.25 * liftL, 0, 0], leftLowerLeg: [0.5 * liftL + 0.04, 0, 0],
    leftFoot: [-0.22 * liftL, 0, 0],
    rightUpperLeg: [-0.25 * liftR, 0, 0], rightLowerLeg: [0.5 * liftR + 0.04, 0, 0],
    rightFoot: [-0.22 * liftR, 0, 0],
  };
  const p = { ...base };

  if (index === 0) {
    // Alternating overhead arm pumps.
    const pumpL = 0.5 + 0.5 * half;
    const pumpR = 1 - pumpL;
    p.hips[1] = 0.22 * half; p.hips[2] = 0.12 * half;
    p.hipsTranslation[0] = 0.04 * half; p.hipsTranslation[2] = 0.02 * half;
    p.leftUpperArm = [0.1 * beat, 0.25 * half, -1.3 + 3.4 * pumpL];
    p.rightUpperArm = [0.1 * beat, -0.25 * half, 1.3 - 3.4 * pumpR];
    p.leftLowerArm = [0.1 * beat, -0.2 * beat, -(0.35 + 1.3 * pumpL)];
    p.rightLowerArm = [0.1 * beat, 0.2 * beat, 0.35 + 1.3 * pumpR];
    p.leftShoulder[2] = 0.1 * pumpL; p.rightShoulder[2] = -0.1 * pumpR;
    p.head[2] = 0.14 * half;
  } else if (index === 1) {
    // Side-to-side sweep with both arms open and a hip sway.
    const sway = S(1, lt, Math.PI / 2);
    p.hips[2] = 0.2 * sway; p.hips[1] = 0.18 * sway;
    p.hipsTranslation[0] = 0.09 * sway;
    p.spine[2] = -0.12 * sway; p.chest[2] = -0.12 * sway;
    p.head[2] = 0.16 * sway;
    p.leftUpperArm = [0.2 * beat, 0.25 * sway, 0.5 + 0.9 * sway];
    p.rightUpperArm = [0.2 * beat, 0.25 * sway, -0.5 + 0.9 * sway];
    p.leftLowerArm = [0, -0.2, -0.45 - 0.2 * sway];
    p.rightLowerArm = [0, 0.2, 0.45 - 0.2 * sway];
  } else if (index === 2) {
    // Two deep knee dips with arms punching upward on the downbeats.
    const dip = 0.5 - 0.5 * S(1, lt, Math.PI / 2);
    const punch = Math.max(0, S(1, lt, -Math.PI / 2));
    p.hipsTranslation[1] = 1 - 0.14 * dip + bob;
    p.hips[0] = 0.12 * dip; p.spine[0] = 0.16 * dip;
    p.leftUpperLeg = [-0.35 * dip - 0.15, 0, 0.08 * dip];
    p.rightUpperLeg = [-0.35 * dip - 0.15, 0, -0.08 * dip];
    p.leftLowerLeg = [0.95 * dip + 0.18, 0, 0];
    p.rightLowerLeg = [0.95 * dip + 0.18, 0, 0];
    p.leftUpperArm = [-0.55 * punch, 0.15, 0.75 + 1.1 * punch];
    p.rightUpperArm = [-0.55 * punch, -0.15, -0.75 - 1.1 * punch];
    p.leftLowerArm = [0, -0.15, -0.9 + 0.6 * punch];
    p.rightLowerArm = [0, 0.15, 0.9 - 0.6 * punch];
    p.head[0] = -0.12 * punch;
  } else if (index === 3) {
    // Torso twist with one arm raised, one extended low.
    const twist = S(1, lt, Math.PI / 2);
    p.hips[1] = 0.26 * twist; p.spine[1] = -0.22 * twist;
    p.chest[1] = -0.24 * twist; p.head[1] = 0.3 * twist;
    p.leftUpperArm = [0.1 * beat, 0.3 * twist, 1.8 - 0.5 * twist];
    p.rightUpperArm = [0.1 * beat, 0.3 * twist, -1.1 - 0.5 * twist];
    p.leftLowerArm = [0, -0.25 * twist, -0.55];
    p.rightLowerArm = [0, 0.25 * twist, 0.55];
    p.hipsTranslation[2] = 0.04 * twist;
  } else {
    // Finale: big double-arm lift and a jump on the last beat.
    const jump = Math.max(0, S(1, lt, -Math.PI / 2)) ** 3;
    const open = 0.5 - 0.5 * S(1, lt);
    p.hipsTranslation[1] = 1 + bob + 0.1 * jump;
    p.leftUpperArm = [-0.15 * jump, 0.2 * open, 0.8 + 1.5 * open];
    p.rightUpperArm = [-0.15 * jump, -0.2 * open, -0.8 - 1.5 * open];
    p.leftLowerArm = [0, -0.15, -0.4 + 0.25 * open];
    p.rightLowerArm = [0, 0.15, 0.4 - 0.25 * open];
    p.leftUpperLeg = [-0.12 - 0.18 * jump, 0, 0.06 * open];
    p.rightUpperLeg = [-0.12 - 0.18 * jump, 0, -0.06 * open];
    p.leftLowerLeg = [0.18 + 0.5 * jump, 0, 0];
    p.rightLowerLeg = [0.18 + 0.5 * jump, 0, 0];
    p.head[0] = -0.12 * jump;
  }
  return p;
}

function lerpPose(a, b, w) {
  const out = {};
  for (const name of Object.keys(a)) {
    out[name] = a[name].map((v, i) => v + (b[name][i] - v) * w);
  }
  return out;
}

function poseAt(t) {
  const phraseLen = 2;
  const index = Math.min(4, Math.floor(t / phraseLen));
  const lt = t - index * phraseLen;
  const a = phraseAt(index, lt);
  // Cross-fade the last 0.25 s into the next phrase (phrase 4 wraps to 0).
  const blend = clamp((lt - (phraseLen - 0.25)) / 0.25, 0, 1);
  const w = blend * blend * (3 - 2 * blend);
  const p = w > 0 ? lerpPose(a, phraseAt((index + 1) % 5, 0), w) : a;
  // Sing "aa" on the beat, smile through the middle, blink four times.
  p.aa = clamp(0.85 * Math.max(0, S(1, t, -Math.PI / 2)), 0, 1);
  p.happy = clamp(0.15 + 0.55 * (0.5 - 0.5 * S(0.2, t)), 0, 1);
  p.blink = [1.1, 3.4, 5.9, 8.2].reduce(
    (weight, at) => Math.max(weight, Math.max(0, 1 - Math.abs(t - at) / 0.08)), 0);
  return p;
}

// --- skeleton ----------------------------------------------------------------
// Identity rest rotations everywhere, so the importer can retarget the authored
// local rotations straight onto the avatar's normalized humanoid.

const nodes = [
  ["hips", [0, 1, 0], [1, 14, 17]],
  ["spine", [0, 0.1, 0], [2]],
  ["chest", [0, 0.14, 0], [3]],
  ["upperChest", [0, 0.12, 0], [4, 6, 10]],
  ["neck", [0, 0.12, 0], [5]],
  ["head", [0, 0.1, 0], []],
  ["leftShoulder", [0.05, 0.08, 0], [7]],
  ["leftUpperArm", [0.14, 0, 0], [8]],
  ["leftLowerArm", [0.28, 0, 0], [9]],
  ["leftHand", [0.25, 0, 0], []],
  ["rightShoulder", [-0.05, 0.08, 0], [11]],
  ["rightUpperArm", [-0.14, 0, 0], [12]],
  ["rightLowerArm", [-0.28, 0, 0], [13]],
  ["rightHand", [-0.25, 0, 0], []],
  ["leftUpperLeg", [0.09, -0.08, 0], [15]],
  ["leftLowerLeg", [0, -0.42, 0], [16]],
  ["leftFoot", [0, -0.4, 0.06], []],
  ["rightUpperLeg", [-0.09, -0.08, 0], [18]],
  ["rightLowerLeg", [0, -0.42, 0], [19]],
  ["rightFoot", [0, -0.4, 0.06], []],
  ["expr_aa", [0, 0, 0], []],
  ["expr_happy", [0, 0, 0], []],
  ["expr_blink", [0, 0, 0], []],
];
const humanBones = {};
for (let i = 0; i < 20; i++) humanBones[nodes[i][0]] = { node: i };

// --- keyframes ---------------------------------------------------------------
const count = FPS * DURATION + 1;
const times = new Float32Array(count);
for (let i = 0; i < count; i++) times[i] = i / FPS;

const rotationBones = Object.keys(poseAt(0)).filter(name => !["hipsTranslation", "aa", "happy", "blink"].includes(name));
const rotations = {};
for (const name of rotationBones) rotations[name] = new Float32Array(count * 4);
const hipsTranslation = new Float32Array(count * 3);
const weights = { aa: new Float32Array(count * 3), happy: new Float32Array(count * 3), blink: new Float32Array(count * 3) };

for (let i = 0; i < count; i++) {
  const pose = poseAt(i / FPS);
  for (const name of rotationBones) {
    const [x, y, z] = pose[name];
    // three.js Euler 'XYZ': q = qx * qy * qz.
    const c1 = Math.cos(x / 2), s1 = Math.sin(x / 2);
    const c2 = Math.cos(y / 2), s2 = Math.sin(y / 2);
    const c3 = Math.cos(z / 2), s3 = Math.sin(z / 2);
    const o = i * 4;
    rotations[name][o] = s1 * c2 * c3 + c1 * s2 * s3;
    rotations[name][o + 1] = c1 * s2 * c3 - s1 * c2 * s3;
    rotations[name][o + 2] = c1 * c2 * s3 + s1 * s2 * c3;
    rotations[name][o + 3] = c1 * c2 * c3 - s1 * s2 * s3;
  }
  hipsTranslation.set(pose.hipsTranslation, i * 3);
  for (const name of Object.keys(weights)) {
    weights[name][i * 3] = pose[name]; // the importer reads the weight from x
    weights[name][i * 3 + 1] = 0;
    weights[name][i * 3 + 2] = 0;
  }
}

// --- glTF assembly ------------------------------------------------------------
const binary = [];
const bufferViews = [];
const accessors = [];
let byteOffset = 0;

function push(array) {
  const bytes = Buffer.from(array.buffer, array.byteOffset, array.byteLength);
  const padding = (4 - (bytes.length % 4)) % 4;
  const view = { buffer: 0, byteOffset, byteLength: bytes.length };
  bufferViews.push(view);
  binary.push(bytes, Buffer.alloc(padding));
  byteOffset += bytes.length + padding;
  return bufferViews.length - 1;
}

function accessor(array, type, componentCount) {
  const bufferView = push(array);
  const min = Array(componentCount).fill(Infinity);
  const max = Array(componentCount).fill(-Infinity);
  for (let i = 0; i < array.length; i++) {
    const c = i % componentCount;
    if (array[i] < min[c]) min[c] = array[i];
    if (array[i] > max[c]) max[c] = array[i];
  }
  accessors.push({ bufferView, componentType: 5126, count: array.length / componentCount, type, min, max });
  return accessors.length - 1;
}

const timesAccessor = accessor(times, "SCALAR", 1);
const samplers = [];
const channels = [];

function rotationChannel(nodeIndex, name) {
  samplers.push({ input: timesAccessor, output: accessor(rotations[name], "VEC4", 4), interpolation: "LINEAR" });
  channels.push({ sampler: samplers.length - 1, target: { node: nodeIndex, path: "rotation" } });
}
function translationChannel(nodeIndex, array) {
  samplers.push({ input: timesAccessor, output: accessor(array, "VEC3", 3), interpolation: "LINEAR" });
  channels.push({ sampler: samplers.length - 1, target: { node: nodeIndex, path: "translation" } });
}

translationChannel(0, hipsTranslation); // hips bob and sway
for (let i = 0; i < rotationBones.length; i++) rotationChannel(nodes.findIndex(node => node[0] === rotationBones[i]), rotationBones[i]);
for (const name of Object.keys(weights)) translationChannel(nodes.findIndex(node => node[0] === "expr_" + name), weights[name]);

const bufferBytes = Buffer.concat(binary);
const gltf = {
  asset: { version: "2.0", generator: "r3f-engine-preview dance generator" },
  scene: 0,
  scenes: [{ nodes: [0, 20, 21, 22] }],
  nodes: nodes.map(([name, translation, children]) => ({ name, translation, ...(children.length ? { children } : {}) })),
  animations: [{ name: `Dance ${DURATION}s`, samplers, channels }],
  buffers: [{ byteLength: bufferBytes.length }],
  bufferViews,
  accessors,
  extensionsUsed: ["VRMC_vrm_animation"],
  extensions: {
    VRMC_vrm_animation: {
      specVersion: "1.0",
      humanoid: { humanBones },
      expressions: {
        preset: { aa: { node: 20 }, happy: { node: 21 }, blink: { node: 22 } },
      },
    },
  },
};

// --- GLB container -------------------------------------------------------------
const json = Buffer.from(JSON.stringify(gltf), "utf8");
const jsonPad = (4 - (json.length % 4)) % 4;
const binPad = (4 - (bufferBytes.length % 4)) % 4;
const total = 12 + 8 + json.length + jsonPad + 8 + bufferBytes.length + binPad;
const head = Buffer.alloc(12);
head.writeUInt32LE(0x46546c67, 0); // 'glTF'
head.writeUInt32LE(2, 4);
head.writeUInt32LE(total, 8);
const jsonHead = Buffer.alloc(8);
jsonHead.writeUInt32LE(json.length + jsonPad, 0);
jsonHead.writeUInt32LE(0x4e4f534a, 4); // 'JSON'
const binHead = Buffer.alloc(8);
binHead.writeUInt32LE(bufferBytes.length + binPad, 0);
binHead.writeUInt32LE(0x004e4942, 4); // 'BIN\0'

writeFileSync(out, Buffer.concat([
  head, jsonHead, json, Buffer.alloc(jsonPad, 0x20), binHead, bufferBytes, Buffer.alloc(binPad),
]));
console.log(`${out}\n  ${DURATION} s · ${BEATS} beats @120 BPM · ${rotationBones.length} bone tracks + hips translation + 3 expression tracks · ${(total / 1024).toFixed(0)} KiB`);
