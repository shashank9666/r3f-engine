import * as _pkg from "zustand";
export type TypeNamespace = typeof import("zustand");
export const runtime: Record<string, unknown> = {
  "create": (_pkg as any)["create"],
  "createStore": (_pkg as any)["createStore"],
  "useStore": (_pkg as any)["useStore"],
};
export const runtimeNames = Object.keys(runtime) as string[];
export const runtimeCount = runtimeNames.length;
