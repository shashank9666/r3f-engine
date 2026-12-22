import * as _pkg from "miniplex";
export type TypeNamespace = typeof import("miniplex");
export const runtime: Record<string, unknown> = {
  "Bucket": (_pkg as any)["Bucket"],
  "Query": (_pkg as any)["Query"],
  "World": (_pkg as any)["World"],
  "queue": (_pkg as any)["queue"],
};
export const runtimeNames = Object.keys(runtime) as string[];
export const runtimeCount = runtimeNames.length;
