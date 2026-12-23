import { useEffect, useMemo } from "react";
import { createRoot } from "react-dom/client";
import { Canvas, useFrame, useThree } from "@react-three/fiber";
import { CanvasTexture } from "three";
import { ScenePostEffects, defaultBrowserEffects } from "../../src/PostEffects";

const params = new URLSearchParams(location.search);
const mode = params.get("aa") || "off";
type Result = { gpu: string; gpuMs: number[]; intervalsMs: number[]; canvas: [number, number]; mode: string };
declare global {
  interface Window {
    aaBench?: { seek(t: number): void; grab(t: number): Promise<string>; measure(): Promise<Result> };
  }
}
function CameraSlide() {
  const { camera, gl } = useThree();
  const clock = useMemo(() => ({ t: 0, index: 0, gpuMs: [] as number[], intervalsMs: [] as number[],
    last: 0, active: null as WebGLQuery | null, pending: [] as WebGLQuery[],
    resolve: null as ((r: Result) => void) | null, grab: null as ((data: string) => void) | null }), []);
  const context = gl.getContext() as WebGL2RenderingContext;
  const timer = context.getExtension("EXT_disjoint_timer_query_webgl2");
  const adapter = context.getExtension("WEBGL_debug_renderer_info");
  const gpu = String(context.getParameter(adapter?.UNMASKED_RENDERER_WEBGL ?? context.RENDERER));
  useEffect(() => {
    window.aaBench = {
      seek: t => { clock.t = t; },
      grab: t => new Promise(resolve => {clock.t=t; clock.grab=resolve;}),
      measure: () => new Promise(resolve => {
        if (clock.resolve) return;
        clock.index = clock.last = 0;
        clock.gpuMs.length = clock.intervalsMs.length = 0;
        clock.resolve = resolve;
      }),
    };
    return () => { delete window.aaBench; clock.pending.forEach(q => context.deleteQuery(q)); };
  }, [gl, clock]);
  useFrame(() => {
    if (clock.resolve && clock.index < 96) {
      clock.t = clock.index / 95;
      const now = performance.now();
      if (clock.index >= 24 && clock.last) clock.intervalsMs.push(now - clock.last);
      clock.last = now;
      if (clock.index >= 24 && timer && clock.pending.length < 12) {
        clock.active = context.createQuery();
        if (clock.active) context.beginQuery(timer.TIME_ELAPSED_EXT, clock.active);
      }
      clock.index++;
    }
    const s = clock.t;
    camera.position.set(-1.1 + 2.2 * s, 2.25, 7.4 - 1.1 * s);
    camera.lookAt(0.25, 0.95, -1.6);
    camera.updateMatrixWorld();
  }, -10);
  useFrame(() => {
    if (clock.grab) {
      const grab=clock.grab; clock.grab=null; grab(gl.domElement.toDataURL());
    }
    if (!clock.resolve) return;
    if (timer && clock.active) {
      context.endQuery(timer.TIME_ELAPSED_EXT);
      clock.pending.push(clock.active);
      clock.active = null;
    }
    if (timer && context.getParameter(timer.GPU_DISJOINT_EXT)) {
      clock.pending.forEach(q => context.deleteQuery(q)); clock.pending.length = clock.gpuMs.length = 0;
    }
    while (clock.pending[0] && context.getQueryParameter(clock.pending[0], context.QUERY_RESULT_AVAILABLE)) {
      const q = clock.pending.shift()!;
      clock.gpuMs.push(Number(context.getQueryParameter(q, context.QUERY_RESULT)) / 1e6);
      context.deleteQuery(q);
    }
    if (clock.index >= 96 && !clock.pending.length) {
      clock.resolve({ gpu, gpuMs: [...clock.gpuMs], intervalsMs: [...clock.intervalsMs],
        canvas: [gl.domElement.width, gl.domElement.height], mode });
      clock.resolve = null;
    }
  }, 5);
  return null;
}

const staticEpoch = {};

function Set() {
  const leaves = useMemo(() => {
    const c = document.createElement("canvas");
    c.width = c.height = 128;
    const g = c.getContext("2d")!;
    for (let i = 1; i <= 110; ++i) {
      g.fillStyle = ["#6ca24b", "#a7bc55", "#436641"][i % 3];
      g.beginPath();
      g.ellipse((i * 53) % 128, (i * i * 7 + i * 13) % 128, 2 + i % 5, 1 + i % 4, i, 0, Math.PI * 2);
      g.fill();
    }
    return new CanvasTexture(c);
  }, []);
  useEffect(() => () => leaves.dispose(), [leaves]);
  return <>
    <color attach="background" args={["#c0d8f0"]}/>
    <ambientLight intensity={0.48}/>
    <directionalLight intensity={2.7} position={[3,6,4]}/>
    <mesh position={[0,-.08,-4]}><boxGeometry args={[35,.14,37]}/><meshStandardMaterial color="#586653"/></mesh>
    {[0,1,2].map(i => <mesh key={i} position={[-2.6+i*.36,.32+i*.17,-4]} rotation={[0,-.17,0]}>
      <boxGeometry args={[.028,.026,17]}/><meshStandardMaterial color="#d9dee4"/>
    </mesh>)}
    {Array.from({length:48}, (_,i) => <mesh key={i} position={[-1.95,.48,-8+i*.27]}>
      <boxGeometry args={[.025,.95,.025]}/><meshStandardMaterial color="#343e49"/>
    </mesh>)}
    {Array.from({length:15}, (_,i) => <mesh key={i} position={[i%3*.85 + .55,1.1+(i%4)*.16,-1.4-i*.48]} rotation={[0,(i%5-2)*.24,0]}>
      <planeGeometry args={[1.6,1.8]}/><meshBasicMaterial map={leaves} alphaTest={.5} side={2}/>
    </mesh>)}
  </>;
}
createRoot(document.getElementById("root")!).render(
  <Canvas gl={{ antialias: false, powerPreference: "high-performance" }} dpr={1} camera={{ near:.2, far:100, fov:45 }}>
    <Set/><CameraSlide/>
    <ScenePostEffects lighting={{tone_mapping:"aces", exposure_ev:0, post:{fxaa:mode === "fxaa"}}}
      temporalScene={staticEpoch}
      browser={{...defaultBrowserEffects,smaa:mode === "smaa",staticTemporal:mode === "temporal",detail:{composerMerge:2,msaa:mode === "msaa4" ? 4 : 0}}}/>
  </Canvas>);
