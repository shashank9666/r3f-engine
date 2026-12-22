// @ts-expect-error - package ships no type declarations
import * as _pkg from "@react-three/gltfjsx";
export type TypeNamespace = unknown;
export const runtime: Record<string, unknown> = {
  "default": (_pkg as any)["default"],
  "parse": (_pkg as any)["parse"],
  "exports": (_pkg as any)["exports"],
  "COLORS": (_pkg as any)["COLORS"],
  "Triangle": (_pkg as any)["Triangle"],
};
export const runtimeNames = Object.keys(runtime) as string[];
export const runtimeCount = runtimeNames.length;