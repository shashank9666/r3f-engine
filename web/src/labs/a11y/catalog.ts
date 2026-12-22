import * as _pkg from "@react-three/a11y";
export type TypeNamespace = typeof import("@react-three/a11y");
export const runtime: Record<string, unknown> = {
  "A11y": (_pkg as any)["A11y"],
  "A11yAnnouncer": (_pkg as any)["A11yAnnouncer"],
  "A11yDebuger": (_pkg as any)["A11yDebuger"],
  "A11ySection": (_pkg as any)["A11ySection"],
  "A11yUserPreferences": (_pkg as any)["A11yUserPreferences"],
  "A11yUserPreferencesContext": (_pkg as any)["A11yUserPreferencesContext"],
  "useA11y": (_pkg as any)["useA11y"],
  "useUserPreferences": (_pkg as any)["useUserPreferences"],
};
export const runtimeNames = Object.keys(runtime) as string[];
export const runtimeCount = runtimeNames.length;
