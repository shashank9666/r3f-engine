import { useEffect, useRef } from "react";
import { Leva, useControls } from "leva";
import { defaultsDetail, type BrowserEffects } from "../PostEffects";
import type { DisplayOverrides, PostOverrides } from "../PostPanel";
import type { ViewportOptions } from "../DreiViewport";
import type { EnvironmentOptions } from "../DreiEnvironment";

export type EngineInspectorProps = {
  theme: "blender" | "light";
  display: DisplayOverrides;
  setDisplay: (v: DisplayOverrides) => void;
  browser: BrowserEffects;
  setBrowser: (v: BrowserEffects) => void;
  post: PostOverrides | undefined;
  setPost: (v: PostOverrides) => void;
  physics: { gravityY: number; debug: boolean; paused: boolean; wireframe: boolean; shadows: boolean };
  setPhysics: (v: Partial<EngineInspectorProps["physics"]>) => void;
  renderer: { dpr: number; exposure: number; toneMapping: "none" | "neutral" | "aces"; shadows: boolean };
  setRenderer: (v: Partial<EngineInspectorProps["renderer"]>) => void;
  viewport: ViewportOptions;
  setViewport: (v: ViewportOptions) => void;
  env: EnvironmentOptions;
  setEnv: (v: EnvironmentOptions) => void;
};

export function EngineInspector(props: EngineInspectorProps) {
  const { browser, setBrowser, post, setPost, physics, setPhysics, renderer, setRenderer, viewport, setViewport, env, setEnv } = props;

  const rendererChange = useRef(setRenderer);
  useEffect(() => { rendererChange.current = setRenderer; }, [setRenderer]);
  const [, syncRendererControls] = useControls("Renderer", () => ({
    dpr: { value: renderer.dpr, min: 0.5, max: 2, step: 0.1, label: "DPR",
      onChange: (v: number, _path, context) => { if (context.fromPanel && !context.initial) rendererChange.current({ dpr: v }); } },
    shadows: { value: renderer.shadows, label: "Shadows",
      onChange: (v: boolean, _path, context) => { if (context.fromPanel && !context.initial) rendererChange.current({ shadows: v }); } },
    toneMapping: { value: renderer.toneMapping, options: ["none", "neutral", "aces"], label: "Tone Mapping",
      onChange: (v: "none" | "neutral" | "aces", _path, context) => { if (context.fromPanel && !context.initial) rendererChange.current({ toneMapping: v }); } },
    exposure: { value: renderer.exposure, min: -6, max: 6, step: 0.1, label: "Exposure EV",
      onChange: (v: number, _path, context) => { if (context.fromPanel && !context.initial) rendererChange.current({ exposure: v }); } },
  }), []);
  useEffect(() => {
    syncRendererControls({
      dpr: renderer.dpr, shadows: renderer.shadows, toneMapping: renderer.toneMapping, exposure: renderer.exposure,
    });
  }, [syncRendererControls, renderer.dpr, renderer.shadows, renderer.toneMapping, renderer.exposure]);

  useControls("Physics (Rapier)", {
    gravityY: { value: physics.gravityY, min: -30, max: 5, step: 0.1, label: "Gravity Y", onChange: (v: number) => setPhysics({ gravityY: v }) },
    debug: { value: physics.debug, label: "Debug", onChange: (v: boolean) => setPhysics({ debug: v }) },
    paused: { value: physics.paused, label: "Paused", onChange: (v: boolean) => setPhysics({ paused: v }) },
  }, [physics.gravityY, physics.debug, physics.paused]);

  const o = viewport.orbit; const g = viewport.grid; const gz = viewport.gizmo;
  useControls("Drei / OrbitControls", {
    enableDamping: { value: o.enableDamping, onChange: (v: boolean) => setViewport({ ...viewport, orbit: { ...o, enableDamping: v } }) },
    dampingFactor: { value: o.dampingFactor, min: 0, max: 0.2, step: 0.01, onChange: (v: number) => setViewport({ ...viewport, orbit: { ...o, dampingFactor: v } }) },
    minDistance: { value: o.minDistance, min: 0.1, max: 100, step: 0.1, onChange: (v: number) => setViewport({ ...viewport, orbit: { ...o, minDistance: v } }) },
    maxDistance: { value: o.maxDistance, min: 1, max: 2000, step: 1, onChange: (v: number) => setViewport({ ...viewport, orbit: { ...o, maxDistance: v } }) },
    enablePan: { value: o.enablePan, onChange: (v: boolean) => setViewport({ ...viewport, orbit: { ...o, enablePan: v } }) },
    enableZoom: { value: o.enableZoom, onChange: (v: boolean) => setViewport({ ...viewport, orbit: { ...o, enableZoom: v } }) },
    enableRotate: { value: o.enableRotate, onChange: (v: boolean) => setViewport({ ...viewport, orbit: { ...o, enableRotate: v } }) },
    panSpeed: { value: o.panSpeed, min: 0.1, max: 5, step: 0.1, onChange: (v: number) => setViewport({ ...viewport, orbit: { ...o, panSpeed: v } }) },
    rotateSpeed: { value: o.rotateSpeed, min: 0.1, max: 5, step: 0.1, onChange: (v: number) => setViewport({ ...viewport, orbit: { ...o, rotateSpeed: v } }) },
    zoomSpeed: { value: o.zoomSpeed, min: 0.1, max: 5, step: 0.1, onChange: (v: number) => setViewport({ ...viewport, orbit: { ...o, zoomSpeed: v } }) },
    autoRotate: { value: o.autoRotate, onChange: (v: boolean) => setViewport({ ...viewport, orbit: { ...o, autoRotate: v } }) },
    autoRotateSpeed: { value: o.autoRotateSpeed, min: -20, max: 20, step: 0.1, onChange: (v: number) => setViewport({ ...viewport, orbit: { ...o, autoRotateSpeed: v } }) },
  }, [viewport]);

  useControls("Drei / Grid", {
    showGrid: { value: viewport.showGrid, onChange: (v: boolean) => setViewport({ ...viewport, showGrid: v }) },
    cellSize: { value: g.cellSize, min: 0.1, max: 10, step: 0.1, onChange: (v: number) => setViewport({ ...viewport, grid: { ...g, cellSize: v } }) },
    cellThickness: { value: g.cellThickness, min: 0.1, max: 5, step: 0.1, onChange: (v: number) => setViewport({ ...viewport, grid: { ...g, cellThickness: v } }) },
    cellColor: { value: g.cellColor, onChange: (v: string) => setViewport({ ...viewport, grid: { ...g, cellColor: v } }) },
    sectionSize: { value: g.sectionSize, min: 1, max: 50, step: 1, onChange: (v: number) => setViewport({ ...viewport, grid: { ...g, sectionSize: v } }) },
    sectionThickness: { value: g.sectionThickness, min: 0.1, max: 5, step: 0.1, onChange: (v: number) => setViewport({ ...viewport, grid: { ...g, sectionThickness: v } }) },
    sectionColor: { value: g.sectionColor, onChange: (v: string) => setViewport({ ...viewport, grid: { ...g, sectionColor: v } }) },
    fadeDistance: { value: g.fadeDistance, min: 10, max: 500, step: 1, onChange: (v: number) => setViewport({ ...viewport, grid: { ...g, fadeDistance: v } }) },
    fadeStrength: { value: g.fadeStrength, min: 0, max: 5, step: 0.1, onChange: (v: number) => setViewport({ ...viewport, grid: { ...g, fadeStrength: v } }) },
    infiniteGrid: { value: g.infiniteGrid, onChange: (v: boolean) => setViewport({ ...viewport, grid: { ...g, infiniteGrid: v } }) },
  }, [viewport]);

  useControls("Drei / Gizmo", {
    showGizmo: { value: viewport.showGizmo, onChange: (v: boolean) => setViewport({ ...viewport, showGizmo: v }) },
    alignment: { value: gz.alignment, options: ["top-left","top-right","bottom-left","bottom-right"] as const, onChange: (v: any) => setViewport({ ...viewport, gizmo: { ...gz, alignment: v } }) },
    marginX: { value: gz.marginX, min: 0, max: 200, step: 1, onChange: (v: number) => setViewport({ ...viewport, gizmo: { ...gz, marginX: v } }) },
    marginY: { value: gz.marginY, min: 0, max: 200, step: 1, onChange: (v: number) => setViewport({ ...viewport, gizmo: { ...gz, marginY: v } }) },
    labelColor: { value: gz.labelColor, onChange: (v: string) => setViewport({ ...viewport, gizmo: { ...gz, labelColor: v } }) },
  }, [viewport]);

  const s = env.sky; const cl = env.clouds; const c = env.cloud;
  useControls("Drei / Sky", {
    distance: { value: s.distance, min: 100, max: 450000, step: 100, onChange: (v: number) => setEnv({ ...env, sky: { ...s, distance: v } }) },
    turbidity: { value: s.turbidity, min: 0, max: 20, step: 0.1, onChange: (v: number) => setEnv({ ...env, sky: { ...s, turbidity: v } }) },
    rayleigh: { value: s.rayleigh, min: 0, max: 10, step: 0.1, onChange: (v: number) => setEnv({ ...env, sky: { ...s, rayleigh: v } }) },
    mieCoefficient: { value: s.mieCoefficient, min: 0, max: 0.1, step: 0.001, onChange: (v: number) => setEnv({ ...env, sky: { ...s, mieCoefficient: v } }) },
    mieDirectionalG: { value: s.mieDirectionalG, min: 0, max: 1, step: 0.01, onChange: (v: number) => setEnv({ ...env, sky: { ...s, mieDirectionalG: v } }) },
  }, [env]);

  useControls("Drei / Clouds", {
    limit: { value: cl.limit, min: 1, max: 200, step: 1, onChange: (v: number) => setEnv({ ...env, clouds: { ...cl, limit: v } }) },
    range: { value: cl.range, min: 0, max: 500, step: 1, onChange: (v: number) => setEnv({ ...env, clouds: { ...cl, range: v } }) },
    segments: { value: c.segments, min: 1, max: 80, step: 1, onChange: (v: number) => setEnv({ ...env, cloud: { ...c, segments: v } }) },
    boundsX: { value: c.boundsX, min: 1, max: 50, step: 0.5, onChange: (v: number) => setEnv({ ...env, cloud: { ...c, boundsX: v } }) },
    boundsY: { value: c.boundsY, min: 0.1, max: 20, step: 0.1, onChange: (v: number) => setEnv({ ...env, cloud: { ...c, boundsY: v } }) },
    boundsZ: { value: c.boundsZ, min: 1, max: 50, step: 0.5, onChange: (v: number) => setEnv({ ...env, cloud: { ...c, boundsZ: v } }) },
    volume: { value: c.volume, min: 0, max: 50, step: 0.5, onChange: (v: number) => setEnv({ ...env, cloud: { ...c, volume: v } }) },
    smallestVolume: { value: c.smallestVolume, min: 0, max: 5, step: 0.05, onChange: (v: number) => setEnv({ ...env, cloud: { ...c, smallestVolume: v } }) },
    opacity: { value: c.opacity, min: 0, max: 1, step: 0.01, onChange: (v: number) => setEnv({ ...env, cloud: { ...c, opacity: v } }) },
    speed: { value: c.speed, min: 0, max: 2, step: 0.01, onChange: (v: number) => setEnv({ ...env, cloud: { ...c, speed: v } }) },
    color: { value: c.color, onChange: (v: string) => setEnv({ ...env, cloud: { ...c, color: v } }) },
    fade: { value: c.fade, min: 0, max: 100, step: 1, onChange: (v: number) => setEnv({ ...env, cloud: { ...c, fade: v } }) },
    growth: { value: c.growth, min: 0, max: 20, step: 0.1, onChange: (v: number) => setEnv({ ...env, cloud: { ...c, growth: v } }) },
  }, [env]);

  const cs = env.contact; const as = env.accum; const rl = env.randomLight;
  useControls("Drei / ContactShadows", {
    opacity: { value: cs.opacity, min: 0, max: 1, step: 0.01, onChange: (v: number) => setEnv({ ...env, contact: { ...cs, opacity: v } }) },
    blur: { value: cs.blur, min: 0, max: 10, step: 0.1, onChange: (v: number) => setEnv({ ...env, contact: { ...cs, blur: v } }) },
    far: { value: cs.far, min: 0.1, max: 20, step: 0.1, onChange: (v: number) => setEnv({ ...env, contact: { ...cs, far: v } }) },
    resolution: { value: cs.resolution, min: 64, max: 1024, step: 64, onChange: (v: number) => setEnv({ ...env, contact: { ...cs, resolution: v } }) },
    frames: { value: cs.frames, min: 1, max: 60, step: 1, onChange: (v: number) => setEnv({ ...env, contact: { ...cs, frames: v } }) },
    smooth: { value: cs.smooth, onChange: (v: boolean) => setEnv({ ...env, contact: { ...cs, smooth: v } }) },
    color: { value: cs.color, onChange: (v: string) => setEnv({ ...env, contact: { ...cs, color: v } }) },
    scale: { value: cs.scale, min: 0.1, max: 20, step: 0.1, onChange: (v: number) => setEnv({ ...env, contact: { ...cs, scale: v } }) },
  }, [env]);

  useControls("Drei / AccumulativeShadows", {
    temporal: { value: as.temporal, onChange: (v: boolean) => setEnv({ ...env, accum: { ...as, temporal: v } }) },
    frames: { value: as.frames, min: 1, max: 120, step: 1, onChange: (v: number) => setEnv({ ...env, accum: { ...as, frames: v } }) },
    limit: { value: as.limit, min: 1, max: 120, step: 1, onChange: (v: number) => setEnv({ ...env, accum: { ...as, limit: v } }) },
    resolution: { value: as.resolution, min: 64, max: 2048, step: 64, onChange: (v: number) => setEnv({ ...env, accum: { ...as, resolution: v } }) },
    scale: { value: as.scale, min: 1, max: 100, step: 1, onChange: (v: number) => setEnv({ ...env, accum: { ...as, scale: v } }) },
    color: { value: as.color, onChange: (v: string) => setEnv({ ...env, accum: { ...as, color: v } }) },
    colorBlend: { value: as.colorBlend, min: 0, max: 10, step: 0.1, onChange: (v: number) => setEnv({ ...env, accum: { ...as, colorBlend: v } }) },
    opacity: { value: as.opacity, min: 0, max: 1, step: 0.01, onChange: (v: number) => setEnv({ ...env, accum: { ...as, opacity: v } }) },
    alphaTest: { value: as.alphaTest, min: 0, max: 1, step: 0.01, onChange: (v: number) => setEnv({ ...env, accum: { ...as, alphaTest: v } }) },
    lightAmount: { value: rl.amount, min: 1, max: 16, step: 1, onChange: (v: number) => setEnv({ ...env, randomLight: { ...rl, amount: v } }) },
    lightRadius: { value: rl.radius, min: 0.1, max: 20, step: 0.1, onChange: (v: number) => setEnv({ ...env, randomLight: { ...rl, radius: v } }) },
    lightIntensity: { value: rl.intensity, min: 0, max: 10, step: 0.1, onChange: (v: number) => setEnv({ ...env, randomLight: { ...rl, intensity: v } }) },
    lightAmbient: { value: rl.ambient, min: 0, max: 2, step: 0.01, onChange: (v: number) => setEnv({ ...env, randomLight: { ...rl, ambient: v } }) },
    lightBias: { value: rl.bias, min: -0.01, max: 0.01, step: 0.0001, onChange: (v: number) => setEnv({ ...env, randomLight: { ...rl, bias: v } }) },
    lightMapSize: { value: rl.mapSize, min: 64, max: 2048, step: 64, onChange: (v: number) => setEnv({ ...env, randomLight: { ...rl, mapSize: v } }) },
    lightSize: { value: rl.size, min: 0.1, max: 50, step: 0.1, onChange: (v: number) => setEnv({ ...env, randomLight: { ...rl, size: v } }) },
  }, [env]);

  useEffect(() => { void post; void setPost; }, [post, setPost]);

  return (
    <div className="engine-inspector-dock">
      <Leva
        fill
        flat
        collapsed={false}
        oneLineLabels
        titleBar={false}
        theme={props.theme === "light" ? { sizes: { rootWidth: "100%" } } : { sizes: { rootWidth: "100%" } }}
      />
    </div>
  );
}
