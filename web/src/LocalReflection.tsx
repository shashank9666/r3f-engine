import { useEffect, useRef } from "react";
import { useFrame } from "@react-three/fiber";
import {
  Box3, CubeCamera, HalfFloatType, NoToneMapping, UnsignedByteType, Vector3,
  WebGLCubeRenderTarget, type Mesh, type MeshStandardMaterial, type Object3D,
} from "three";

export type ReflectionTarget = { kind: "actor" | "item"; id: number };
export type ReflectionRequest = { target: ReflectionTarget; capture: number };

function matches(object: Object3D, target: ReflectionTarget) {
  const key = target.kind === "actor" ? "sceneActorKey" : "editorDreiId";
  return object.userData[key] === target.id;
}

/** A single, on-demand specular probe. Scene geometry is captured, not just a sky image. */
export function LocalReflection({ request, onStatus }: { request: ReflectionRequest; onStatus: (message: string) => void }) {
  const done = useRef<ReflectionRequest | null>(null);
  const release = useRef<(() => void) | null>(null);
  const liveRoot = useRef<Object3D | null>(null);
  useEffect(() => () => { release.current?.(); release.current = null; liveRoot.current = null; done.current = null; }, []);
  useFrame(({ gl, scene }) => {
    if (liveRoot.current && !scene.getObjectById(liveRoot.current.id)) {
      release.current?.();
      release.current = null;
      liveRoot.current = null;
      onStatus("Reflection target removed.");
    }
    if (done.current === request) return;
    done.current = request;

    let subject: Object3D | undefined;
    scene.traverseVisible(object => { if (!subject && matches(object, request.target)) subject = object; });
    if (!subject) { onStatus("Select a visible mesh and try again."); return; }
    release.current?.();
    release.current = null;
    liveRoot.current = null;

    const target = subject as Object3D;
    scene.updateMatrixWorld(true);
    const center = new Box3().setFromObject(target).getCenter(new Vector3());
    const surfaces: Mesh[] = [];
    target.traverseVisible(object => {
      const mesh = object as Mesh;
      if (mesh.isMesh && (Array.isArray(mesh.material) ? mesh.material : [mesh.material])
        .some(material => (material as MeshStandardMaterial | undefined)?.isMeshStandardMaterial)) surfaces.push(mesh);
    });
    if (!surfaces.length) { onStatus("This item has no standard 3D material to reflect its surroundings."); return; }

    const cube = new WebGLCubeRenderTarget(128, {
      type: gl.extensions.has("EXT_color_buffer_float") ? HalfFloatType : UnsignedByteType,
    });
    const camera = new CubeCamera(0.04, 500, cube);
    camera.position.copy(center);
    const hidden: Object3D[] = [target];
    scene.traverseVisible(object => {
      if (object !== target && (object.userData.reflectionGuide || object.type === "TransformControlsRoot")) hidden.push(object);
    });
    const toneMapping = gl.toneMapping;
    const exposure = gl.toneMappingExposure;
    try {
      for (const object of hidden) object.visible = false;
      gl.toneMapping = NoToneMapping;
      gl.toneMappingExposure = 1;
      camera.update(gl, scene);
    } catch {
      cube.dispose();
      onStatus("Reflection capture failed on this renderer.");
      return;
    } finally {
      gl.toneMapping = toneMapping;
      gl.toneMappingExposure = exposure;
      for (const object of hidden) object.visible = true;
    }

    const cleanup: (() => void)[] = [];
    for (const mesh of surfaces) {
      const original = mesh.material;
      const clones: MeshStandardMaterial[] = [];
      const mapped = (Array.isArray(original) ? original : [original]).map(material => {
        if (!(material as MeshStandardMaterial).isMeshStandardMaterial) return material;
        const copy = (material as MeshStandardMaterial).clone();
        copy.envMap = cube.texture;
        copy.envMapIntensity = 1;
        clones.push(copy);
        return copy;
      });
      const active = Array.isArray(original) ? mapped : mapped[0];
      mesh.material = active;
      cleanup.push(() => {
        if (mesh.material === active) mesh.material = original;
        for (const clone of clones) clone.dispose();
      });
    }
    liveRoot.current = target;
    release.current = () => { cleanup.forEach(undo => undo()); cube.dispose(); };
    onStatus("Reflection captured. Re-bake after changing the surroundings.");
  });
  return null;
}