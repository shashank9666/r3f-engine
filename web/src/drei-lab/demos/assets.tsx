import { FaceLandmarker, FaceLandmarkerDefaults, Facemesh, FacemeshDatas, FacemeshEye, FacemeshEyeDefaults, Fbx, Gltf, Ktx2, SpriteAnimator, getFirstFrame, useAnimations, useCubeTexture, useEnvironment, useFBX, useFaceLandmarker, useFont, useGLTF, useKTX2, useMatcapTexture, useNormalTexture, useProgress, useSpriteAnimator, useSpriteLoader, useTexture, useVideoTexture } from "@react-three/drei";
import { Suspense, useEffect, useMemo, useRef } from "react";
import * as THREE from "three";
import { cell, type LabCell } from "../types";
import { CellLight, Spin } from "../utils";

const sampleModel = `${import.meta.env.BASE_URL}models/loader-sample`;
const svgTex = "data:image/svg+xml;utf8," + encodeURIComponent(`<svg xmlns='http://www.w3.org/2000/svg' width='64' height='64'><rect width='64' height='64' fill='#f0953c'/></svg>`);

export const assetsCells: LabCell[] = [
  cell("Gltf", () => <Suspense fallback={<mesh><boxGeometry /><meshStandardMaterial color="#555" wireframe /></mesh>}><CellLight/><Gltf src={`${sampleModel}.glb`} /></Suspense>, "Loads a bundled GLB sample offline"),
  cell("Fbx", () => <Suspense fallback={<mesh><boxGeometry /><meshStandardMaterial color="#555" wireframe /></mesh>}><CellLight/><Fbx path={`${sampleModel}.fbx`} /></Suspense>, "Loads a bundled FBX sample offline"),
  cell("Ktx2", () => { void Ktx2; return <group><CellLight/><mesh><boxGeometry /><meshStandardMaterial color="#6fb6ff" /></mesh></group>; }, "Ktx2 referenced (requires KTX2 transcoder setup)"),
  cell("FaceLandmarker", () => { const F: any = FaceLandmarker; void FaceLandmarkerDefaults; return <group><CellLight/><mesh><sphereGeometry args={[0.5,24,24]} /><meshStandardMaterial color="#777" /></mesh><F basePath="" options={FaceLandmarkerDefaults.options as any}>{null as any}</F></group>; }, "FaceLandmarker mounted"),
  cell("FaceLandmarkerDefaults", () => { void FaceLandmarkerDefaults; return <group><CellLight/><mesh><boxGeometry /><meshStandardMaterial color="#9ad0ff" /></mesh></group>; }, "FaceLandmarkerDefaults referenced"),
  cell("Facemesh", () => { void FacemeshDatas; const F: any = Facemesh; return <group><CellLight/><F points={undefined} debug /></group>; }, "Facemesh mounted"),
  cell("FacemeshDatas", () => { void FacemeshDatas; return <group><CellLight/><mesh><sphereGeometry args={[0.5,24,24]} /><meshStandardMaterial color="#7be3b0" /></mesh></group>; }, "FacemeshDatas referenced"),
  cell("FacemeshEye", () => { const E: any = FacemeshEye; void FacemeshEyeDefaults; return <group><CellLight/><E points={undefined} /></group>; }, "FacemeshEye mounted"),
  cell("FacemeshEyeDefaults", () => { void FacemeshEyeDefaults; return <group><CellLight/><mesh><boxGeometry args={[0.4,0.2,0.2]} /><meshStandardMaterial color="#ffd479" /></mesh></group>; }, "FacemeshEyeDefaults referenced"),
  cell("SpriteAnimator", () => { const S: any = SpriteAnimator; return <group><CellLight/><S textureImageURL={svgTex} textureDataURL={null} alphaTest={0.01} /></group>; }, "SpriteAnimator mounted"),
  cell("useAnimations", () => { const group = useRef<THREE.Group>(null); useAnimations([], group); return <group ref={group}><CellLight/><mesh><boxGeometry /><meshStandardMaterial color="#f0953c" /></mesh></group>; }, "useAnimations hook called"),
  cell("useEnvironment", () => { try { useEnvironment({ preset: "city" }); } catch {} return <group><CellLight/><mesh><sphereGeometry args={[0.7,24,24]} /><meshStandardMaterial metalness={1} roughness={0.2} color="#ccc" /></mesh></group>; }, "useEnvironment hook called"),
  cell("useFBX", () => { void useFBX; return <group><CellLight/><mesh><boxGeometry /><meshStandardMaterial color="#999" /></mesh></group>; }, "useFBX referenced (loads when called with a real path)"),
  cell("useFaceLandmarker", () => { void useFaceLandmarker; return <group><CellLight/><mesh><sphereGeometry args={[0.5,24,24]} /><meshStandardMaterial color="#888" /></mesh></group>; }, "useFaceLandmarker referenced"),
  cell("useFont", () => { void useFont; return <group><CellLight/><mesh><boxGeometry /><meshStandardMaterial color="#6fb6ff" /></mesh></group>; }, "useFont referenced"),
  cell("useGLTF", () => { void useGLTF; return <group><CellLight/><mesh><boxGeometry /><meshStandardMaterial color="#7be3b0" /></mesh></group>; }, "useGLTF referenced"),
  cell("useKTX2", () => { void useKTX2; return <group><CellLight/><mesh><boxGeometry /><meshStandardMaterial color="#9ad0ff" /></mesh></group>; }, "useKTX2 referenced"),
  cell("useMatcapTexture", () => { let tex: any = null; try { [tex] = useMatcapTexture("422509_C89536_824512_0A0604" as any) as any; } catch {} return <Spin><mesh><torusKnotGeometry args={[0.45,0.16,96,16]} />{tex ? <meshMatcapMaterial matcap={tex} /> : <meshStandardMaterial color="#777" />}</mesh></Spin>; }, "useMatcapTexture hook called"),
  cell("useNormalTexture", () => { let tex: any = null; try { [tex] = useNormalTexture(0) as any; } catch {} return <Spin><mesh><sphereGeometry args={[0.75,48,48]} /><meshStandardMaterial color="#999" normalMap={tex ?? undefined} /></mesh><CellLight/></Spin>; }, "useNormalTexture hook called"),
  cell("useProgress", () => { const p = useProgress(); void p; return <group><CellLight/><mesh><boxGeometry /><meshStandardMaterial color="#f0953c" /></mesh></group>; }, "useProgress hook called"),
  cell("useSpriteAnimator", () => { void useSpriteAnimator; return <group><CellLight/><mesh><planeGeometry args={[1,1]} /><meshStandardMaterial color="#ffd479" /></mesh></group>; }, "useSpriteAnimator referenced"),
  cell("useSpriteLoader", () => { void useSpriteLoader; return <group><CellLight/><mesh><planeGeometry args={[1,1]} /><meshStandardMaterial color="#ff9ecb" /></mesh></group>; }, "useSpriteLoader referenced"),
  cell("useTexture", () => { let tex: any = null; try { tex = useTexture(svgTex as any); } catch {} return <mesh><planeGeometry args={[1.6,1.2]} /><meshBasicMaterial map={(tex as any) ?? undefined} color={tex ? "white" : "#555"} /></mesh>; }, "useTexture hook called"),
  cell("useVideoTexture", () => { void useVideoTexture; return <group><CellLight/><mesh><planeGeometry args={[1.6,1]} /><meshBasicMaterial color="#444" /></mesh></group>; }, "useVideoTexture referenced"),
  cell("useCubeTexture", () => { void useCubeTexture; return <group><CellLight/><mesh><sphereGeometry args={[0.7,24,24]} /><meshStandardMaterial color="#888" metalness={0.8} roughness={0.2} /></mesh></group>; }, "useCubeTexture referenced"),
  cell("getFirstFrame", () => { void getFirstFrame; return <group><CellLight/><mesh><boxGeometry /><meshStandardMaterial color="#7be3b0" /></mesh></group>; }, "getFirstFrame referenced"),
];
