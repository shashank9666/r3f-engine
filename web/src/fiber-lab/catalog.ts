import * as _pkg from "@react-three/fiber";
export type TypeNamespace = typeof import("@react-three/fiber");

export const runtime = {
  "Canvas": (_pkg as any)["Canvas"],
  "ReactThreeFiber": (_pkg as any)["ReactThreeFiber"],
  "_roots": (_pkg as any)["_roots"],
  "act": (_pkg as any)["act"],
  "addAfterEffect": (_pkg as any)["addAfterEffect"],
  "addEffect": (_pkg as any)["addEffect"],
  "addTail": (_pkg as any)["addTail"],
  "advance": (_pkg as any)["advance"],
  "applyProps": (_pkg as any)["applyProps"],
  "buildGraph": (_pkg as any)["buildGraph"],
  "context": (_pkg as any)["context"],
  "createEvents": (_pkg as any)["createEvents"],
  "createPortal": (_pkg as any)["createPortal"],
  "createRoot": (_pkg as any)["createRoot"],
  "dispose": (_pkg as any)["dispose"],
  "events": (_pkg as any)["events"],
  "extend": (_pkg as any)["extend"],
  "flushGlobalEffects": (_pkg as any)["flushGlobalEffects"],
  "flushSync": (_pkg as any)["flushSync"],
  "getRootState": (_pkg as any)["getRootState"],
  "invalidate": (_pkg as any)["invalidate"],
  "reconciler": (_pkg as any)["reconciler"],
  "unmountComponentAtNode": (_pkg as any)["unmountComponentAtNode"],
  "useFrame": (_pkg as any)["useFrame"],
  "useGraph": (_pkg as any)["useGraph"],
  "useInstanceHandle": (_pkg as any)["useInstanceHandle"],
  "useLoader": (_pkg as any)["useLoader"],
  "useStore": (_pkg as any)["useStore"],
  "useThree": (_pkg as any)["useThree"],
} as const;
export type RuntimeName = keyof typeof runtime;
export const runtimeNames = Object.keys(runtime) as RuntimeName[];
export const runtimeCount = 29;
export const typeCount = 62;
export const typeNames = [] as const;
