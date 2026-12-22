import * as _pkg from "@react-three/gpu-pathtracer";
export type TypeNamespace = typeof import("@react-three/gpu-pathtracer");
export const runtime: Record<string, unknown> = {
  "FogVolumeMaterial": (_pkg as any)["FogVolumeMaterial"],
  "FogVolumeMaterialImpl": (_pkg as any)["FogVolumeMaterialImpl"],
  "Pathtracer": (_pkg as any)["Pathtracer"],
  "PhysicalCamera": (_pkg as any)["PhysicalCamera"],
  "PhysicalCameraImpl": (_pkg as any)["PhysicalCameraImpl"],
  "PhysicalSpotLight": (_pkg as any)["PhysicalSpotLight"],
  "PhysicalSpotLightImpl": (_pkg as any)["PhysicalSpotLightImpl"],
  "ShapedAreaLight": (_pkg as any)["ShapedAreaLight"],
  "ShapedAreaLightImpl": (_pkg as any)["ShapedAreaLightImpl"],
  "usePathtracer": (_pkg as any)["usePathtracer"],
};
export const runtimeNames = Object.keys(runtime) as string[];
export const runtimeCount = runtimeNames.length;
