import { useAnimations, useGLTF } from "@react-three/drei";
import { useThree } from "@react-three/fiber";
import { Component, useEffect, useMemo, useRef, type ReactNode } from "react";
import { Box3, LoadingManager, Mesh, Vector3, type Group } from "three";
import type { GLTFLoader } from "three-stdlib";

const embeddedData = /^data:(?:application\/(?:octet-stream|gltf-buffer)|image\/(?:png|jpeg|webp|avif));base64,/i;

export async function inspectLocalGlb(file: File) {
  if (file.size < 20) throw Error("Choose a valid glTF 2.0 binary (.glb) file.");
  const view = new DataView(await file.slice(0,20).arrayBuffer());
  if (view.getUint32(0, true) !== 0x46546c67 || view.getUint32(4, true) !== 2
    || view.getUint32(8, true) !== file.size || view.getUint32(16, true) !== 0x4e4f534a) {
    throw Error("Choose a valid glTF 2.0 binary (.glb) file.");
  }
  const jsonSize = view.getUint32(12, true);
  if (!jsonSize || jsonSize > file.size - 20 || jsonSize % 4 !== 0)
    throw Error("The GLB metadata length is invalid.");
  const metadata = await file.slice(20,20+jsonSize).arrayBuffer();
  const json: unknown = JSON.parse(new TextDecoder("utf-8", {fatal:true}).decode(metadata));
  if (!json || typeof json !== "object" || Array.isArray(json)) throw Error("Invalid GLB metadata.");
  // Iterative walk avoids recursion on untrusted nested JSON. The load-manager guard independently
  // blocks all requests other than local blobs and explicitly allowed embedded resources.
  const stack: unknown[] = [json];
  while (stack.length) {
    const value = stack.pop();
    if (!value || typeof value !== "object") continue;
    for (const [key, child] of Object.entries(value)) {
      if (key === "uri") {
        if (typeof child !== "string" || !embeddedData.test(child))
          throw Error("This GLB references an external or unsupported resource. Export a self-contained GLB.");
      } else if (child && typeof child === "object") stack.push(child);
    }
  }
  const extensions = (json as {extensionsRequired?: unknown}).extensionsRequired;
  if (Array.isArray(extensions) && extensions.some(name =>
    name === "KHR_draco_mesh_compression" || name === "KHR_texture_basisu")) {
    throw Error("Export the GLB without required Draco geometry or KTX2/Basis textures for offline preview.");
  }
  return URL.createObjectURL(file);
}

function localOnly(loader: GLTFLoader) {
  loader.manager = new LoadingManager().setURLModifier(url => {
    if (url.startsWith("blob:") || embeddedData.test(url)) return url;
    throw Error("External model resources are blocked.");
  });
}

export function releaseLocalGlb(url: string) {
  useGLTF.clear(url);
  URL.revokeObjectURL(url);
}

export class ModelBoundary extends Component<{ report: (message: string) => void; children: ReactNode }, { failed: boolean }> {
  state = { failed: false };
  static getDerivedStateFromError() { return {failed:true}; }
  componentDidCatch() { this.props.report("This GLB could not be rendered. Try exporting it with standard geometry and embedded PNG/JPEG textures."); }
  render() { return this.state.failed ? null : this.props.children; }
}

export function LocalGlbModel({ url, clip, playing, revision, publish }: {
  url: string; clip: number; playing: boolean; revision: number; publish: (names: string[]) => void;
}) {
  const { scene, animations } = useGLTF(url, false, true, localOnly);
  const gl = useThree(state => state.gl);
  const root = useRef<Group>(null);
  const { mixer } = useAnimations(animations, root);
  const fit = useMemo(() => {
    const box = new Box3().setFromObject(scene);
    const extent = box.getSize(new Vector3());
    const largest = Math.max(extent.x, extent.y, extent.z);
    const scale = !Number.isFinite(largest) || largest < 1e-7 ? 1 : 7 / largest;
    if (box.isEmpty() || !Number.isFinite(largest)) return {scale, offset: new Vector3()};
    const center = box.getCenter(new Vector3()).multiplyScalar(-scale);
    center.y = -box.min.y * scale;
    scene.traverse(o => { if (o instanceof Mesh) {o.castShadow = true; o.receiveShadow = true;} });
    return {scale, offset: center};
  }, [scene]);
  useEffect(() => { publish(animations.map((a, i) => a.name || "Clip " + (i + 1))); }, [animations, publish]);
  useEffect(() => {
    const action = animations[clip] && root.current ? mixer.clipAction(animations[clip], root.current) : undefined;
    action?.reset().play();
    return () => { action?.stop(); };
  }, [animations, clip, mixer, revision]);
  useEffect(() => { mixer.timeScale = playing ? 1 : 0; }, [mixer, playing]);
  // The GLB can resolve after the cache has initialized; refresh after the real
  // model or its preview pose mounts, but not for camera/effect changes.
  useEffect(() => { gl.shadowMap.needsUpdate = true; }, [gl, scene, clip, playing, revision]);
  return <group position={fit.offset} scale={fit.scale}><group ref={root}><primitive object={scene} /></group></group>;
}
