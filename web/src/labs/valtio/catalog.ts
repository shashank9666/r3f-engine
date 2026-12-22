import * as _pkg from "valtio";
export type TypeNamespace = typeof import("valtio");
export const runtime: Record<string, unknown> = {
  "getVersion": (_pkg as any)["getVersion"],
  "proxy": (_pkg as any)["proxy"],
  "ref": (_pkg as any)["ref"],
  "snapshot": (_pkg as any)["snapshot"],
  "subscribe": (_pkg as any)["subscribe"],
  "unstable_enableOp": (_pkg as any)["unstable_enableOp"],
  "unstable_getInternalStates": (_pkg as any)["unstable_getInternalStates"],
  "unstable_replaceInternalFunction": (_pkg as any)["unstable_replaceInternalFunction"],
  "useSnapshot": (_pkg as any)["useSnapshot"],
};
export const runtimeNames = Object.keys(runtime) as string[];
export const runtimeCount = runtimeNames.length;
