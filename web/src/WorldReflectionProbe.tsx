import { useEffect, useRef } from "react";
import { useFrame } from "@react-three/fiber";
import { CubeCamera, HalfFloatType, NoToneMapping, UnsignedByteType, WebGLCubeRenderTarget, type Scene, type Texture } from "three";
import type { ReflectionProbeSettings } from "./ReflectionProbeSettings";

export function WorldReflectionProbe({ settings, revision, paused, onStatus }: {
  settings: ReflectionProbeSettings; revision: number; paused: boolean; onStatus: (message: string) => void;
}) {
  const attempted = useRef<number | null>(null);
  const active = useRef<{
    cube: WebGLCubeRenderTarget; scene: Scene; previous: Texture | null; intensity: number;
  } | null>(null);

  useEffect(() => () => {
    const old = active.current;
    if (old) {
      if (old.scene.environment === old.cube.texture) {
        old.scene.environment = old.previous;
        old.scene.environmentIntensity = old.intensity;
      }
      old.cube.dispose();
    }
    active.current = null;
    attempted.current = null;
  }, []);

  useFrame(({ scene, gl }) => {
    const old = active.current;
    if (old && scene.environment === old.cube.texture) scene.environmentIntensity = settings.strength;
    if (!paused || attempted.current === revision) return;
    attempted.current = revision;
    const cube = new WebGLCubeRenderTarget(settings.resolution, {
      type: gl.extensions.has("EXT_color_buffer_float") ? HalfFloatType : UnsignedByteType,
    });
    const camera = new CubeCamera(0.05, 500, cube);
    camera.position.fromArray(settings.position);
    const environment = scene.environment;
    const intensity = scene.environmentIntensity;
    const owned = old && environment === old.cube.texture;
    const previous = owned ? old.previous : environment;
    const previousIntensity = owned ? old.intensity : intensity;
    const hidden: import("three").Object3D[] = [];
    scene.traverseVisible(object => {
      if (object.userData.reflectionGuide || object.type === "TransformControlsRoot") hidden.push(object);
    });
    const toneMapping = gl.toneMapping;
    const exposure = gl.toneMappingExposure;
    try {
      // Capture the original lighting, never the previous probe's output.
      scene.environment = previous;
      scene.environmentIntensity = previousIntensity;
      for (const object of hidden) object.visible = false;
      gl.toneMapping = NoToneMapping;
      gl.toneMappingExposure = 1;
      camera.update(gl, scene);
    } catch {
      cube.dispose();
      onStatus("World reflection capture failed on this renderer.");
      return;
    } finally {
      scene.environment = environment;
      scene.environmentIntensity = intensity;
      gl.toneMapping = toneMapping;
      gl.toneMappingExposure = exposure;
      for (const object of hidden) object.visible = true;
    }
    scene.environment = cube.texture;
    scene.environmentIntensity = settings.strength;
    old?.cube.dispose();
    active.current = { cube, scene, previous, intensity: previousIntensity };
    onStatus("World reflection baked. Re-bake after changing the set.");
  });
  return null;
}
