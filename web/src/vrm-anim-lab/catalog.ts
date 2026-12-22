import * as _pkg from "@pixiv/three-vrm-animation";
export type TypeNamespace = typeof import("@pixiv/three-vrm-animation");

export const runtime = {
  "VRMAnimation": (_pkg as any)["VRMAnimation"],
  "VRMAnimationLoaderPlugin": (_pkg as any)["VRMAnimationLoaderPlugin"],
  "VRMLookAtQuaternionProxy": (_pkg as any)["VRMLookAtQuaternionProxy"],
  "createVRMAnimationClip": (_pkg as any)["createVRMAnimationClip"],
  "createVRMAnimationExpressionTracks": (_pkg as any)["createVRMAnimationExpressionTracks"],
  "createVRMAnimationHumanoidTracks": (_pkg as any)["createVRMAnimationHumanoidTracks"],
  "createVRMAnimationLookAtTrack": (_pkg as any)["createVRMAnimationLookAtTrack"],
} as const;
export type RuntimeName = keyof typeof runtime;
export const runtimeNames = Object.keys(runtime) as RuntimeName[];
export const runtimeCount = 7;
export const typeCount = 0;
export const typeNames = [] as const;
