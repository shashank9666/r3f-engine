import * as _pkg from "@react-three/csg";
export type TypeNamespace = typeof import("@react-three/csg");
export const runtime: Record<string, unknown> = {
  "Addition": (_pkg as any)["Addition"],
  "Base": (_pkg as any)["Base"],
  "Difference": (_pkg as any)["Difference"],
  "Geometry": (_pkg as any)["Geometry"],
  "Intersection": (_pkg as any)["Intersection"],
  "ReverseSubtraction": (_pkg as any)["ReverseSubtraction"],
  "Subtraction": (_pkg as any)["Subtraction"],
  "useCSG": (_pkg as any)["useCSG"],
};
export const runtimeNames = Object.keys(runtime) as string[];
export const runtimeCount = runtimeNames.length;
