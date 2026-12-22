import * as MC from "material-composer";
import * as MCR from "material-composer-r3f";
import * as TC from "timeline-composer";
import * as VC from "vfx-composer";
import * as SC from "shader-composer";

export type ComposerPkg = "material-composer" | "material-composer-r3f" | "timeline-composer" | "vfx-composer" | "shader-composer";

export const mcExports = Object.keys(MC).sort();
export const mcrExports = Object.keys(MCR).sort();
export const tcExports = Object.keys(TC).sort();
export const vcExports = Object.keys(VC).sort();
export const scExports = Object.keys(SC).sort();

export const composerCatalog: { pkg: ComposerPkg; name: string; kind: string }[] = [
  ...mcExports.map((name) => ({ pkg: "material-composer" as const, name, kind: typeof (MC as any)[name] })),
  ...mcrExports.map((name) => ({ pkg: "material-composer-r3f" as const, name, kind: typeof (MCR as any)[name] })),
  ...tcExports.map((name) => ({ pkg: "timeline-composer" as const, name, kind: typeof (TC as any)[name] })),
  ...vcExports.map((name) => ({ pkg: "vfx-composer" as const, name, kind: typeof (VC as any)[name] })),
  ...scExports.map((name) => ({ pkg: "shader-composer" as const, name, kind: typeof (SC as any)[name] })),
];

export { MC, MCR, TC, VC, SC };