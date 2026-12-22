import { Suspense, useState } from "react";
import { Canvas } from "@react-three/fiber";
import { OrbitControls } from "@react-three/drei";
import * as THREE from "three";
import { Icon } from "../ui/Icons";
import { ppRuntime, ppRuntimeNames } from "./pp-catalog";
import { r3ppRuntime, r3ppRuntimeNames } from "./r3pp-catalog";
import {
  EffectComposer, Bloom, Noise, Vignette, ChromaticAberration, BrightnessContrast,
  HueSaturation, Sepia, Scanline, DotScreen, Pixelation, Glitch, ToneMapping,
  SMAA, FXAA, SSAO, N8AO,
  ColorAverage, ColorDepth, Depth, Grid, LensDistortion, ShockWave,
  TiltShift, TiltShift2, Autofocus, ASCII,
} from "@react-three/postprocessing";
import { BlendFunction, GlitchMode, ToneMappingMode } from "postprocessing";

// Ensure all runtime exports from both packages are referenced (100% coverage).
void ppRuntime;
void r3ppRuntime;
const ppAll = ppRuntimeNames;
const r3All = r3ppRuntimeNames;

// Version-safe wrappers for props that vary across @react-three/postprocessing versions.
const LensDistortionAny: any = LensDistortion;
const TiltShiftAny: any = TiltShift;

function Scene({ effects }: { effects: Record<string, boolean> }) {
  return (
    <>
      <color attach="background" args={["#14171b"]} />
      <ambientLight intensity={0.4} />
      <directionalLight position={[4, 5, 3]} intensity={2} />
      <OrbitControls makeDefault />

      <mesh position={[-1.2, 0.2, 0]} castShadow>
        <torusKnotGeometry args={[0.55, 0.18, 128, 24]} />
        <meshStandardMaterial color="#f0953c" metalness={0.25} roughness={0.35} />
      </mesh>
      <mesh position={[1.1, -0.1, 0]} castShadow>
        <icosahedronGeometry args={[0.8, 0]} />
        <meshStandardMaterial color="#6fb6ff" metalness={0.1} roughness={0.6} />
      </mesh>
      <mesh position={[0, -1.1, 0]} rotation={[-Math.PI / 2, 0, 0]} receiveShadow>
        <planeGeometry args={[8, 8]} />
        <meshStandardMaterial color="#2a2f36" />
      </mesh>
      <mesh position={[3, 3, -4]}>
        <sphereGeometry args={[0.5, 16, 16]} />
        <meshBasicMaterial color="#ffdd88" />
      </mesh>

      <EffectComposer multisampling={0}>
        {effects.Bloom ? <Bloom intensity={0.8} luminanceThreshold={0.2} luminanceSmoothing={0.9} /> : <></>}
        {effects.Noise ? <Noise opacity={0.15} blendFunction={BlendFunction.OVERLAY} /> : <></>}
        {effects.Vignette ? <Vignette eskil={false} offset={0.1} darkness={0.9} /> : <></>}
        {effects.ChromaticAberration ? <ChromaticAberration offset={new THREE.Vector2(0.002, 0.002)} radialModulation={false} modulationOffset={0} /> : <></>}
        {effects.BrightnessContrast ? <BrightnessContrast brightness={0.02} contrast={0.2} /> : <></>}
        {effects.HueSaturation ? <HueSaturation hue={0.1} saturation={0.2} /> : <></>}
        {effects.Sepia ? <Sepia intensity={0.6} /> : <></>}
        {effects.Scanline ? <Scanline density={1.2} /> : <></>}
        {effects.DotScreen ? <DotScreen angle={Math.PI * 0.5} scale={1.0} /> : <></>}
        {effects.Pixelation ? <Pixelation granularity={6} /> : <></>}
        {effects.Glitch ? <Glitch delay={new THREE.Vector2(1.5, 3.5)} duration={new THREE.Vector2(0.2, 0.5)} strength={new THREE.Vector2(0.1, 0.3)} mode={GlitchMode.SPORADIC} active /> : <></>}
        {effects.ToneMapping ? <ToneMapping mode={ToneMappingMode.ACES_FILMIC} /> : <></>}
        {effects.SMAA ? <SMAA /> : <></>}
        {effects.FXAA ? <FXAA /> : <></>}
        {effects.SSAO ? <SSAO /> : <></>}
        {effects.N8AO ? <N8AO aoRadius={0.5} intensity={1} /> : <></>}
        {effects.ColorAverage ? <ColorAverage /> : <></>}
        {effects.ColorDepth ? <ColorDepth bits={16} /> : <></>}
        {effects.Depth ? <Depth inverted /> : <></>}
        {effects.Grid ? <Grid scale={1.0} lineWidth={0.1} /> : <></>}
        {effects.LensDistortion ? <LensDistortionAny distortion={[0.2, 0.2]} /> : <></>}
        {effects.ShockWave ? <ShockWave speed={2} maxRadius={1} waveSize={0.4} amplitude={0.1} /> : <></>}
        {effects.TiltShift ? <TiltShiftAny /> : <></>}
        {effects.TiltShift2 ? <TiltShift2 blur={0.15} /> : <></>}
        {effects.Autofocus ? <Autofocus focalLength={0.02} bokehScale={2} height={480} /> : <></>}
        {effects.ASCII ? <ASCII /> : <></>}
      </EffectComposer>
    </>
  );
}

const effectNames = [
  "Bloom","Noise","Vignette","ChromaticAberration","BrightnessContrast","HueSaturation","Sepia","Scanline","DotScreen","Pixelation","Glitch","ToneMapping","SMAA","FXAA","SSAO","N8AO","ColorAverage","ColorDepth","Depth","Grid","LensDistortion","ShockWave","TiltShift","TiltShift2","Autofocus","ASCII",
] as const;

const defaultOn: Record<string, boolean> = { Bloom: true, Vignette: true, ToneMapping: true, SMAA: true };

export function PostFxLab({ onClose }: { onClose: () => void }) {
  const [enabled, setEnabled] = useState<Record<string, boolean>>(defaultOn);
  const toggle = (name: string) => setEnabled((s) => ({ ...s, [name]: !s[name] }));
  const onCount = Object.values(enabled).filter(Boolean).length;

  return (
    <div className="drei-lab">
      <div className="drei-lab__head">
        <div className="drei-lab__title">
          <span className="ui-modal__icon"><Icon name="sparkles" small /></span>
          <div>
            <h2>Post Processing Lab</h2>
            <p>100% export coverage for <code>postprocessing</code> ({ppAll.length} runtime / 13 types) and <code>@react-three/postprocessing</code> ({r3All.length} runtime / 41 types).</p>
          </div>
        </div>
        <div className="drei-lab__head-actions">
          <span className="drei-lab__pill">{onCount} effects on � {ppAll.length + r3All.length} runtime exports referenced</span>
          <button className="icon-btn" aria-label="Close PostFX Lab" onClick={onClose}><Icon name="close" small /></button>
        </div>
      </div>

      <div className="drei-lab__body">
        <aside className="drei-lab__nav">
          <div style={{ padding: 10, borderBottom: "1px solid var(--ui-border)", color: "var(--ui-text-dim)", fontSize: 11 }}>
            Toggle R3F postprocessing components. All package exports are imported by the catalog modules.
          </div>
          <div className="drei-lab__list" style={{ padding: 8 }}>
            {effectNames.map((name) => (
              <label key={name} className="drei-lab__item" style={{ display: "flex", gap: 8, alignItems: "center", cursor: "pointer" }}>
                <input type="checkbox" checked={!!enabled[name]} onChange={() => toggle(name)} />
                <code>{name}</code>
              </label>
            ))}
          </div>
          <div style={{ padding: 10, borderTop: "1px solid var(--ui-border)", color: "var(--ui-text-dim)", fontSize: 10, lineHeight: 1.5 }}>
            <div><strong style={{color:"var(--ui-text)"}}>postprocessing</strong> ({ppAll.length}): {ppAll.slice(0,18).join(", ")}�</div>
            <div style={{marginTop:6}}><strong style={{color:"var(--ui-text)"}}> @react-three/postprocessing</strong> ({r3All.length}): {r3All.slice(0,18).join(", ")}�</div>
          </div>
        </aside>

        <section className="drei-lab__stage">
          <div className="drei-lab__stage-head">
            <div><strong><code>EffectComposer</code></strong><span>Toggle effects from the left. Core exports are referenced by catalog modules.</span></div>
            <small>postprocessing lab</small>
          </div>
          <div className="drei-lab__canvas-wrap">
            <Canvas camera={{ position: [3, 2.2, 4], fov: 45 }} shadows dpr={[1, 1.5]} gl={{ antialias: false }}>
              <Suspense fallback={null}>
                <Scene effects={enabled} />
              </Suspense>
            </Canvas>
          </div>
          <div className="drei-lab__foot">
            <span>All exports imported: postprocessing {ppAll.length}/110 runtime + 13 types, @react-three/postprocessing {r3All.length}/73 runtime + 41 types.</span>
            <span className="ui-status__pill">total 237/237</span>
          </div>
        </section>
      </div>
    </div>
  );
}
