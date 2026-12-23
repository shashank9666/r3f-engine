import { AdaptiveEvents, ArcballControls, CameraControls, FlyControls, GizmoHelper, GizmoViewport, GizmoViewcube, Grid, MapControls, OrbitControls, Stats, StatsGl, TrackballControls } from "@react-three/drei";
import { useThree } from "@react-three/fiber";
import { useLayoutEffect, useRef, type ComponentRef } from "react";
import { MathUtils, PerspectiveCamera, Vector3 } from "three";
import type { Scene } from "./scene";

const homeTarget = [0, 1.12, 0] as const;
const homeEye = [9.6, 10.22, 15.66] as const;

export type OrbitOptions = {
  enableDamping: boolean; dampingFactor: number; minDistance: number; maxDistance: number;
  enablePan: boolean; enableZoom: boolean; enableRotate: boolean;
  minPolarAngle: number; maxPolarAngle: number; minAzimuthAngle: number; maxAzimuthAngle: number;
  panSpeed: number; rotateSpeed: number; zoomSpeed: number; autoRotate: boolean; autoRotateSpeed: number;
};
export type GridOptions = {
  cellSize: number; cellThickness: number; cellColor: string;
  sectionSize: number; sectionThickness: number; sectionColor: string;
  fadeDistance: number; fadeStrength: number; infiniteGrid: boolean;
};
export type GizmoOptions = {
  alignment: "top-left" | "top-right" | "bottom-left" | "bottom-right";
  marginX: number; marginY: number; axisColors: [string, string, string]; labelColor: string;
};
export type Navigation = "orbit" | "map" | "trackball" | "arcball" | "smooth" | "fly";
export type ViewportOptions = { navigation?: Navigation; diagnostics?: "fps" | "gpu"; viewCube?: boolean; adaptiveEvents?: boolean; orbit: OrbitOptions; grid: GridOptions; gizmo: GizmoOptions; showGrid: boolean; showGizmo: boolean };
export const defaultViewportOptions: ViewportOptions = {
  orbit: { enableDamping: false, dampingFactor: 0.05, minDistance: 0.4, maxDistance: 750, enablePan: true, enableZoom: true, enableRotate: true, minPolarAngle: 0, maxPolarAngle: Math.PI, minAzimuthAngle: -Infinity, maxAzimuthAngle: Infinity, panSpeed: 1, rotateSpeed: 1, zoomSpeed: 1, autoRotate: false, autoRotateSpeed: 2 },
  grid: { cellSize: 1, cellThickness: 0.7, cellColor: "#647e98", sectionSize: 10, sectionThickness: 1.15, sectionColor: "#7590a6", fadeDistance: 80, fadeStrength: 1.4, infiniteGrid: false },
  gizmo: { alignment: "top-right", marginX: 62, marginY: 58, axisColors: ["#ed6757", "#9ac962", "#6196eb"], labelColor: "white" },
  showGrid: true, showGizmo: true,
};

function PreviewOrbit({ shot, model, options }: { shot: Scene["shot_camera"]; model: boolean; options: OrbitOptions }) {
  const { camera, size } = useThree();
  const orbit = useRef<ComponentRef<typeof OrbitControls>>(null);

  useLayoutEffect(() => {
    const controls = orbit.current;
    if (!controls || camera.userData.r3fShotId!==undefined) return;
    controls.target.fromArray(shot?.focus ?? (model ? [0, 3.1, 0] : homeTarget));
    if (shot) {
      const offset = new Vector3(
        Math.sin(shot.yaw) * Math.cos(shot.pitch),
        Math.sin(shot.pitch),
        Math.cos(shot.yaw) * Math.cos(shot.pitch),
      ).multiplyScalar(shot.radius);
      camera.position.copy(controls.target).add(offset);
    } else {
      camera.position.fromArray(model ? [8.5, 8.1, 15.4] : homeEye);
    }
    controls.update();
  }, [camera, shot, model]);

  useLayoutEffect(() => {
    if (camera instanceof PerspectiveCamera && camera.userData.r3fShotId===undefined) {
      camera.fov = MathUtils.radToDeg(2 * Math.atan(0.505 / Math.min(1.30, size.width / size.height)));
      camera.updateProjectionMatrix();
    }
  }, [camera, size]);

  if(camera.userData.r3fShotId!==undefined)return null;
  return <OrbitControls ref={orbit} makeDefault enableDamping={options.enableDamping} dampingFactor={options.dampingFactor}
    minDistance={options.minDistance} maxDistance={options.maxDistance}
    enablePan={options.enablePan} enableZoom={options.enableZoom} enableRotate={options.enableRotate}
    minPolarAngle={options.minPolarAngle} maxPolarAngle={options.maxPolarAngle}
    minAzimuthAngle={options.minAzimuthAngle === -Infinity ? undefined : options.minAzimuthAngle}
    maxAzimuthAngle={options.maxAzimuthAngle === Infinity ? undefined : options.maxAzimuthAngle}
    panSpeed={options.panSpeed} rotateSpeed={options.rotateSpeed} zoomSpeed={options.zoomSpeed}
    autoRotate={options.autoRotate} autoRotateSpeed={options.autoRotateSpeed} />;
}

function AlternateNavigation({ shot, model, mode }: { shot: Scene["shot_camera"]; model: boolean; mode: Exclude<Navigation,"orbit"> }) {
  const camera = useThree(s => s.camera);
  const target = shot?.focus ?? (model ? [0,3.1,0] as const : homeTarget);
  useLayoutEffect(() => {
    if(camera.userData.r3fShotId!==undefined)return;
    camera.position.fromArray(model ? [8.5,8.1,15.4] : homeEye);
    camera.lookAt(target[0], target[1], target[2]);
  }, [camera,model,shot]);
  if(camera.userData.r3fShotId!==undefined)return null;
  const pivot: [number,number,number] = [...target];
  if (mode === "map") return <MapControls makeDefault target={pivot} enableDamping />;
  if (mode === "trackball") return <TrackballControls makeDefault target={pivot} />;
  if (mode === "arcball") return <ArcballControls makeDefault target={pivot} />;
  if (mode === "fly") return <FlyControls movementSpeed={7} rollSpeed={0.55} dragToLook />;
  return <CameraControls makeDefault ref={controls => {
    if (controls) void controls.setLookAt(camera.position.x,camera.position.y,camera.position.z,...pivot,false);
  }} />;
}

/** Unlit editor guides only; no external environment textures or font requests. */
export function DreiViewport({ reset, shot, model = false, options = defaultViewportOptions, cameraLocked = false }: { reset: number; shot: Scene["shot_camera"]; model?: boolean; options?: ViewportOptions; cameraLocked?: boolean }) {
  const g = options.grid;
  const gz = options.gizmo;
  return <>
    {!cameraLocked && (!options.navigation || options.navigation === "orbit"
      ? <PreviewOrbit key={reset} shot={shot} model={model} options={options.orbit} />
      : <AlternateNavigation key={reset + ":" + options.navigation} shot={shot} model={model} mode={options.navigation} />)}
    {options.diagnostics === "fps" && <Stats className="r3f-view-stats" />}
    {options.diagnostics === "gpu" && <StatsGl className="r3f-view-stats" trackGPU />}
    {options.adaptiveEvents && <AdaptiveEvents />}
    {options.showGrid && <Grid userData={{reflectionGuide:true}} args={[100, 100]} position-y={-0.679}
      cellSize={g.cellSize} cellThickness={g.cellThickness} cellColor={g.cellColor}
      sectionSize={g.sectionSize} sectionThickness={g.sectionThickness} sectionColor={g.sectionColor}
      fadeDistance={g.fadeDistance} fadeStrength={g.fadeStrength} infiniteGrid={g.infiniteGrid} />}
    {/* Draw the orientation overlay after the scene composer. */}
    {options.showGizmo && !cameraLocked && <GizmoHelper alignment={gz.alignment} margin={[gz.marginX, gz.marginY]} renderPriority={2}>
      {options.viewCube ? <GizmoViewcube /> : <GizmoViewport axisColors={gz.axisColors} labelColor={gz.labelColor} />}
    </GizmoHelper>}
  </>;
}
