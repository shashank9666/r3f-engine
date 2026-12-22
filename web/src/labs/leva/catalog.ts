import * as _pkg from "leva";
export type TypeNamespace = typeof import("leva");
export const runtime: Record<string, unknown> = {
  "Leva": (_pkg as any)["Leva"],
  "LevaInputs": (_pkg as any)["LevaInputs"],
  "LevaPanel": (_pkg as any)["LevaPanel"],
  "LevaStoreProvider": (_pkg as any)["LevaStoreProvider"],
  "button": (_pkg as any)["button"],
  "buttonGroup": (_pkg as any)["buttonGroup"],
  "folder": (_pkg as any)["folder"],
  "levaStore": (_pkg as any)["levaStore"],
  "monitor": (_pkg as any)["monitor"],
  "useControls": (_pkg as any)["useControls"],
  "useCreateStore": (_pkg as any)["useCreateStore"],
  "useStoreContext": (_pkg as any)["useStoreContext"],
};
export const runtimeNames = Object.keys(runtime) as string[];
export const runtimeCount = runtimeNames.length;
