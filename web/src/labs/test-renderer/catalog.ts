import * as _pkg from "@react-three/test-renderer";
export type TypeNamespace = typeof import("@react-three/test-renderer");
export const runtime: Record<string, unknown> = {
  "ReactThreeTest": (_pkg as any)["ReactThreeTest"],
  "act": (_pkg as any)["act"],
  "create": (_pkg as any)["create"],
  "default": (_pkg as any)["default"],
  "waitFor": (_pkg as any)["waitFor"],
};
export const runtimeNames = Object.keys(runtime) as string[];
export const runtimeCount = runtimeNames.length;
