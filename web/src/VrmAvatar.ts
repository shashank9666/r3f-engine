import { Bone, Object3D } from "three";
import type { VRM, VRMHumanBoneName } from "@pixiv/three-vrm";

/** Spec version of the selected avatar. VRM 1.0 is the preferred target; 0.x loads through
 * the same pipeline and is normalized (rotation, humanoid names, blendshapes to expressions). */
export type VrmSpec = "1.0" | "0.x";
export type VrmBoneGroup = "body" | "face" | "fingers" | "extras";

export type VrmRigBone = { name: string; node: Object3D; group: VrmBoneGroup };
export type VrmRigChain = { name: string; root: Object3D; middle: Object3D; end: Object3D };
export type VrmFaceChannel = { name: string; label: string; preset: boolean; binary: boolean };

export type VrmAvatarRig = {
  spec: VrmSpec;
  title: string;
  bones: VrmRigBone[];
  chains: VrmRigChain[];
  expressions: VrmFaceChannel[];
};

const maxBones = 256;
const maxChains = 96;

/** Arms and legs: normalized humanoid nodes only, so vrm.update() keeps the solve. */
const limbChains: Record<string, readonly [string, string, string]> = {
  leftHand: ["leftUpperArm", "leftLowerArm", "leftHand"],
  rightHand: ["rightUpperArm", "rightLowerArm", "rightHand"],
  leftFoot: ["leftUpperLeg", "leftLowerLeg", "leftFoot"],
  rightFoot: ["rightUpperLeg", "rightLowerLeg", "rightFoot"],
};

const fingerNames = ["Thumb", "Index", "Middle", "Ring", "Little"] as const;
const faceBoneNames = new Set(["leftEye", "rightEye", "jaw"]);

function fingerBones(side: string, finger: string): [string, string, string] {
  const prefix = side + finger;
  // VRM 0.x maps its thumb proximal/intermediate onto the 1.0 metacarpal/proximal names.
  return finger === "Thumb"
    ? [prefix + "Metacarpal", prefix + "Proximal", prefix + "Distal"]
    : [prefix + "Proximal", prefix + "Intermediate", prefix + "Distal"];
}

function groupOf(name: string): VrmBoneGroup {
  if (faceBoneNames.has(name)) return "face";
  if (/^(?:left|right)(?:Thumb|Index|Middle|Ring|Little)/.test(name)) return "fingers";
  return "body";
}

const presetLabels: Record<string, string> = {
  aa: "Mouth A", ih: "Mouth I", ou: "Mouth U", ee: "Mouth E", oh: "Mouth O",
  blink: "Blink", blinkLeft: "Blink left", blinkRight: "Blink right",
  happy: "Happy", angry: "Angry", sad: "Sorrow", relaxed: "Relaxed",
  lookUp: "Look up", lookDown: "Look down", lookLeft: "Look left", lookRight: "Look right",
  surprised: "Surprised", neutral: "Neutral",
};

/** Describe a loaded avatar once: detected spec version, every poseable bone (humanoid,
 * fingers, and non-humanoid extensions such as tails and furry ears), the IK chains that can
 * be solved on it, and the face expression channels that can be keyed. */
export function describeVrmAvatar(vrm: VRM, declared: VrmSpec | null = null): VrmAvatarRig {
  const meta = vrm.meta as { metaVersion?: string; name?: string } | undefined;
  // An unreadable or absent meta version still prefers the 1.0 reading of the file.
  const spec: VrmSpec = meta?.metaVersion === "0" ? "0.x"
    : meta?.metaVersion === "1" ? "1.0"
    : declared === "0.x" ? "0.x" : "1.0";

  const humanoid = vrm.humanoid;
  const used = new Set<string>();
  const bones: VrmRigBone[] = [];
  const label = (base: string) => {
    const stem = base || "Bone";
    let name = stem;
    for (let i = 2; used.has(name); i++) name = stem + " (" + i + ")";
    used.add(name);
    return name;
  };
  const add = (base: string, node: Object3D, group: VrmBoneGroup) => {
    if (bones.length >= maxBones) return null;
    const entry: VrmRigBone = { name: label(base), node, group };
    bones.push(entry);
    return entry;
  };

  const normalized = new Map<string, Object3D>();
  const rawHuman = new Set<Object3D>();
  for (const key of Object.keys(humanoid.humanBones) as VRMHumanBoneName[]) {
    const raw = humanoid.getRawBoneNode(key);
    if (raw) rawHuman.add(raw);
    const node = humanoid.getNormalizedBoneNode(key);
    if (!node) continue;
    normalized.set(key, node);
    add(key, node, groupOf(key));
  }

  // Extensions live on the raw skeleton: tails, furry ears, hair, accessories. The normalized
  // hierarchy is plain Object3D, and raw humanoid nodes are posed through their normalized
  // twin, so both are left out of this list.
  const extras: VrmRigBone[] = [];
  vrm.scene?.traverse(object => {
    if (!(object instanceof Bone) || rawHuman.has(object) || bones.length >= maxBones) return;
    const entry = add(object.name, object, "extras");
    if (entry) extras.push(entry);
  });

  const chains: VrmRigChain[] = [];
  const solve = (name: string, keys: readonly [string, string, string]) => {
    if (chains.length >= maxChains) return;
    const [root, middle, end] = keys.map(key => normalized.get(key));
    // The solver needs a direct three-joint hierarchy of normalized humanoid nodes.
    if (!root || !middle || !end || middle.parent !== root || end.parent !== middle) return;
    chains.push({ name, root, middle, end });
  };
  for (const [name, keys] of Object.entries(limbChains)) solve(name, keys);
  for (const side of ["left", "right"])
    for (const finger of fingerNames) solve(side + finger, fingerBones(side, finger));

  // Extensions get their own chains when three of them hang together. A chain rooted on a
  // humanoid bone is skipped: vrm.update() rewrites that root from its normalized twin.
  const extraNodes = new Set(extras.map(entry => entry.node));
  for (const entry of extras) {
    if (chains.length >= maxChains) break;
    const middle = entry.node.parent;
    const root = middle?.parent;
    if (!middle || !root || !extraNodes.has(middle) || !extraNodes.has(root)) continue;
    if (chains.some(chain => chain.end === entry.node)) continue;
    chains.push({ name: entry.name, root, middle, end: entry.node });
  }

  const expressions: VrmFaceChannel[] = [];
  const manager = vrm.expressionManager;
  if (manager) {
    const presets = new Set(Object.keys(manager.presetExpressionMap));
    const seen = new Set<string>();
    for (const expression of manager.expressions) {
      const name = expression.expressionName;
      if (!name || seen.has(name)) continue;
      seen.add(name);
      const preset = presets.has(name);
      expressions.push({ name, label: preset ? presetLabels[name] ?? name : name,
        preset, binary: expression.isBinary });
    }
  }

  return { spec, title: meta?.name ?? "", bones, chains, expressions };
}

/** Footer label for the selected avatar, e.g. "VRM 1.0" or "VRM 0.x → 1.0". */
export function vrmSpecLabel(rig: VrmAvatarRig): string {
  return rig.spec === "1.0" ? "VRM 1.0" : "VRM 0.x → 1.0";
}

export type FaceKey = { t: number; v: number };

/** Keys land on the 24 fps display grid; a write within half a frame replaces its neighbour. */
export const faceKeyFrame = 1 / 24;
const faceKeyEpsilon = faceKeyFrame / 2;

/** Linear weight of a keyed expression at a timeline position. */
export function sampleFaceTrack(keys: readonly FaceKey[], time: number): number {
  if (!keys.length || !Number.isFinite(time)) return 0;
  if (time <= keys[0].t) return keys[0].v;
  for (let i = 1; i < keys.length; i++) {
    const previous = keys[i - 1], next = keys[i];
    if (time > next.t) continue;
    const span = next.t - previous.t;
    return span <= 1e-9 ? next.v : previous.v + (next.v - previous.v) * ((time - previous.t) / span);
  }
  return keys[keys.length - 1].v;
}

/** Store a key on the frame grid, replacing a key already sitting on that frame. */
export function writeFaceKey(keys: readonly FaceKey[], time: number, value: number): FaceKey[] {
  const t = Math.max(0, Math.round((Number.isFinite(time) ? time : 0) / faceKeyFrame)) * faceKeyFrame;
  const v = Number.isFinite(value) ? Math.min(1, Math.max(0, value)) : 0;
  const result = keys.filter(key => Math.abs(key.t - t) > faceKeyEpsilon);
  result.push({ t, v });
  result.sort((a, b) => a.t - b.t);
  return result;
}
