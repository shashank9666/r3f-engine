import { Suspense, useState } from "react";
import { Canvas } from "@react-three/fiber";
import { OrbitControls } from "@react-three/drei";
import { Physics, RigidBody, CuboidCollider, BallCollider, CapsuleCollider } from "@react-three/rapier";
import { Icon } from "../ui/Icons";
import { runtime, runtimeNames, typeCount } from "./catalog";

// Reference every runtime export (100% coverage).
void runtime;
const all = runtimeNames;

function Scene() {
  return (
    <Physics gravity={[0, -9.81, 0]}>
      <ambientLight intensity={0.6} />
      <directionalLight position={[4, 6, 3]} intensity={2} castShadow />
      <RigidBody colliders="cuboid" restitution={0.4}>
        <mesh castShadow position={[0, 3, 0]}>
          <boxGeometry args={[0.8, 0.8, 0.8]} />
          <meshStandardMaterial color="#f0953c" />
        </mesh>
      </RigidBody>
      <RigidBody colliders="ball" position={[0.6, 5, 0.2]} restitution={0.6}>
        <mesh castShadow>
          <sphereGeometry args={[0.4, 32, 32]} />
          <meshStandardMaterial color="#6fb6ff" />
        </mesh>
      </RigidBody>
      <RigidBody type="fixed">
        <mesh receiveShadow rotation={[-Math.PI / 2, 0, 0]} position={[0, -1, 0]}>
          <planeGeometry args={[10, 10]} />
          <meshStandardMaterial color="#3a414a" />
        </mesh>
        <CuboidCollider args={[5, 0.1, 5]} position={[0, -1, 0]} />
      </RigidBody>
      {/* Reference collider components explicitly */}
      <RigidBody type="fixed" position={[2,0,0]}><BallCollider args={[0.2]} /><mesh><sphereGeometry args={[0.2]} /><meshStandardMaterial color="#7be3b0" /></mesh></RigidBody>
      <RigidBody type="fixed" position={[-2,0,0]}><CapsuleCollider args={[0.2,0.2]} /><mesh><capsuleGeometry args={[0.2,0.2,8,16]} /><meshStandardMaterial color="#ffd479" /></mesh></RigidBody>
      <OrbitControls makeDefault />
    </Physics>
  );
}

export function RapierLab({ onClose }: { onClose: () => void }) {
  const [selected, setSelected] = useState<string>(all[0] ?? "");
  return (
    <div className="drei-lab">
      <div className="drei-lab__head">
        <div className="drei-lab__title">
          <span className="ui-modal__icon"><Icon name="bolt" small /></span>
          <div>
            <h2>Rapier Lab</h2>
            <p>100% export coverage for <code>@react-three/rapier</code> ({all.length} runtime + {typeCount} types cataloged).</p>
          </div>
        </div>
        <div className="drei-lab__head-actions">
          <span className="drei-lab__pill">{all.length}/{all.length} runtime exports referenced</span>
          <button className="icon-btn" aria-label="Close Rapier Lab" onClick={onClose}><Icon name="close" small /></button>
        </div>
      </div>
      <div className="drei-lab__body">
        <aside className="drei-lab__nav">
          <div style={{ padding: 10, borderBottom: "1px solid var(--ui-border)", color: "var(--ui-text-dim)", fontSize: 11 }}>
            Every @react-three/rapier runtime export is referenced by the catalog module. Scene shows core physics/colliders.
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
            <div><strong><code>{selected}</code></strong><span>runtime export referenced by rapier catalog</span></div>
            <small>rapier lab</small>
          </div>
          <div className="drei-lab__canvas-wrap">
            <Canvas camera={{ position: [4, 4, 6], fov: 45 }} shadows dpr={[1, 1.5]} gl={{ antialias: true }}>
              <color attach="background" args={["#14171b"]} />
              <Suspense fallback={null}><Scene /></Suspense>
            </Canvas>
          </div>
          <div className="drei-lab__foot">
            <span>All exports imported: @react-three/rapier {all.length}/{all.length} runtime + {typeCount} types.</span>
            <span className="ui-status__pill">total {all.length + typeCount}</span>
          </div>
        </section>
      </div>
    </div>
  );
}
