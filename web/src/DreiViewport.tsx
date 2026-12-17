import { GizmoHelper, GizmoViewport, Grid, OrbitControls } from "@react-three/drei";
import { useThree } from "@react-three/fiber";
import { useLayoutEffect, useRef, type ComponentRef } from "react";
import { MathUtils, PerspectiveCamera, Vector3 } from "three";
import type { Scene } from "./scene";

const homeTarget = [0, 1.12, 0] as const;
const homeEye = [9.6, 10.22, 15.66] as const;

function PreviewOrbit({ shot, model }: { shot: Scene["shot_camera"]; model: boolean }) {
  const { camera, size } = useThree();
  const orbit = useRef<ComponentRef<typeof OrbitControls>>(null);

  useLayoutEffect(() => {
    const controls = orbit.current;
    if (!controls) return;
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
    if (camera instanceof PerspectiveCamera) {
      camera.fov = MathUtils.radToDeg(2 * Math.atan(0.505 / Math.min(1.30, size.width / size.height)));
      camera.updateProjectionMatrix();
    }
  }, [camera, size]);

  return <OrbitControls ref={orbit} makeDefault enableDamping={false} minDistance={0.4} maxDistance={750} />;
}

/** Unlit editor guides only; no external environment textures or font requests. */
export function DreiViewport({ reset, shot, model = false }: { reset: number; shot: Scene["shot_camera"]; model?: boolean }) {
  return <>
    <PreviewOrbit key={reset} shot={shot} model={model} />
    <Grid args={[100, 100]} position-y={-0.679}
      cellSize={1} cellThickness={0.7} cellColor="#647e98"
      sectionSize={10} sectionThickness={1.15} sectionColor="#7590a6"
      fadeDistance={80} fadeStrength={1.4} />
    {/* Draw the orientation overlay after the scene composer. */}
    <GizmoHelper alignment="bottom-right" margin={[66, 66]} renderPriority={2}>
      <GizmoViewport axisColors={["#ed6757", "#9ac962", "#6196eb"]} labelColor="white" />
    </GizmoHelper>
  </>;
}
