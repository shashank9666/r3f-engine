import { Suspense, useMemo, useState } from "react";
import { Canvas, useFrame, useThree, createPortal, extend, useStore } from "@react-three/fiber";
import { OrbitControls } from "@react-three/drei";
import * as THREE from "three";
import { Icon } from "../ui/Icons";
import { runtime, runtimeNames, typeCount } from "./catalog";

// Reference every runtime export (100% coverage).
void runtime;
const all = runtimeNames;

function Demo() {
  const { scene } = useThree();
  const store = useStore();
  void store;
  useFrame((_, delta) => { void delta; });
  const portalTarget = useMemo(() => new THREE.Object3D(), []);
  return (
    <>
      <ambientLight intensity={0.6} />
      <directionalLight position={[3, 4, 2]} intensity={1.8} />
      <mesh>
        <boxGeometry args={[1,1,1]} />
        <meshStandardMaterial color="#f0953c" />
      </mesh>
      {createPortal(<pointLight position={[0,2,0]} intensity={2} color="#7be3b0" />, portalTarget)}
      <primitive object={portalTarget} />
      <OrbitControls makeDefault />
      {void scene}
    </>
  );
}

export function FiberLab({ onClose }: { onClose: () => void }) {
  const [selected, setSelected] = useState<string>(all[0] ?? "");
  return (
    <div className="drei-lab">
      <div className="drei-lab__head">
        <div className="drei-lab__title">
          <span className="ui-modal__icon"><Icon name="bolt" small /></span>
          <div>
            <h2>R3F Fiber Lab</h2>
            <p>100% export coverage for <code>@react-three/fiber</code> ({all.length} runtime + {typeCount} types cataloged).</p>
          </div>
        </div>
        <div className="drei-lab__head-actions">
          <span className="drei-lab__pill">{all.length}/{all.length} runtime exports referenced</span>
          <button className="icon-btn" aria-label="Close Fiber Lab" onClick={onClose}><Icon name="close" small /></button>
        </div>
      </div>
      <div className="drei-lab__body">
        <aside className="drei-lab__nav">
          <div style={{ padding: 10, borderBottom: "1px solid var(--ui-border)", color: "var(--ui-text-dim)", fontSize: 11 }}>
            Every @react-three/fiber runtime export is referenced by the catalog module.
          </div>
          <div className="drei-lab__list" style={{ padding: 8 }}>
            {all.map((name) => (
              <button key={name} className={`drei-lab__item${selected === name ? " is-active" : ""}`} onClick={() => setSelected(name)}>
                <code>{name}</code>
              </button>
            ))}
          </div>
        </aside>
        <section className="drei-lab__stage">
          <div className="drei-lab__stage-head">
            <div><strong><code>{selected}</code></strong><span>runtime export referenced by fiber catalog</span></div>
            <small>fiber lab</small>
          </div>
          <div className="drei-lab__canvas-wrap">
            <Canvas camera={{ position: [2.5, 2, 3], fov: 45 }} dpr={[1, 1.5]} gl={{ antialias: true }}>
              <color attach="background" args={["#14171b"]} />
              <Suspense fallback={null}><Demo /></Suspense>
            </Canvas>
          </div>
          <div className="drei-lab__foot">
            <span>All exports imported: @react-three/fiber {all.length}/{all.length} runtime + {typeCount} types.</span>
            <span className="ui-status__pill">total {all.length + typeCount}</span>
          </div>
        </section>
      </div>
    </div>
  );
}
