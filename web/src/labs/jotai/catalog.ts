import * as _pkg from "jotai";
export type TypeNamespace = typeof import("jotai");
export const runtime: Record<string, unknown> = {
  "INTERNAL_overrideCreateStore": (_pkg as any)["INTERNAL_overrideCreateStore"],
  "Provider": (_pkg as any)["Provider"],
  "atom": (_pkg as any)["atom"],
  "createStore": (_pkg as any)["createStore"],
  "getDefaultStore": (_pkg as any)["getDefaultStore"],
  "useAtom": (_pkg as any)["useAtom"],
  "useAtomValue": (_pkg as any)["useAtomValue"],
  "useAtomValueRaw": (_pkg as any)["useAtomValueRaw"],
  "useAtomValueRawSync": (_pkg as any)["useAtomValueRawSync"],
  "useSetAtom": (_pkg as any)["useSetAtom"],
  "useStore": (_pkg as any)["useStore"],
};
export const runtimeNames = Object.keys(runtime) as string[];
export const runtimeCount = runtimeNames.length;
