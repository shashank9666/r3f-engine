import * as _pkg from "maath";
export type TypeNamespace = typeof import("maath");
export const runtime: Record<string, unknown> = {
  "buffer": (_pkg as any)["buffer"],
  "easing": (_pkg as any)["easing"],
  "geometry": (_pkg as any)["geometry"],
  "matrix": (_pkg as any)["matrix"],
  "misc": (_pkg as any)["misc"],
  "random": (_pkg as any)["random"],
  "three": (_pkg as any)["three"],
  "triangle": (_pkg as any)["triangle"],
  "vector2": (_pkg as any)["vector2"],
  "vector3": (_pkg as any)["vector3"],
};
export const runtimeNames = Object.keys(runtime) as string[];
export const runtimeCount = runtimeNames.length;
