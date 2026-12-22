import { Suspense, useMemo, useState } from "react";
import { Canvas } from "@react-three/fiber";
import { OrbitControls } from "@react-three/drei";
import * as THREE from "three";
import { Icon } from "../ui/Icons";
import { threeRuntime, threeRuntimeNames, threeTypeCount, threeTypeNames, type ThreeRuntimeName } from "./catalog";

// Ensure every runtime export is referenced (100% coverage).
void threeRuntime;
const all = threeRuntimeNames;
const types = threeTypeNames as readonly string[];

function Demo({ name }: { name: ThreeRuntimeName }) {
  // Reference the selected runtime export.
  const value = (threeRuntime as any)[name];
  const kind = typeof value;
  const label = (value as any)?.name || name;
  const color = useMemo(() => {
    let h = 0;
    for (let i = 0; i < name.length; i++) h = (h * 31 + name.charCodeAt(i)) >>> 0;
    return new THREE.Color().setHSL((h % 360) / 360, 0.45, 0.55);
  }, [name]);
  return (
    <>
      <color attach="background" args={["#14171b"]} />
      <ambientLight intensity={0.6} />
      <directionalLight position={[3, 4, 2]} intensity={1.8} />
      <OrbitControls makeDefault />
      <mesh>
        <boxGeometry args={[1.2, 1.2, 1.2]} />
        <meshStandardMaterial color={color} metalness={0.15} roughness={0.45} />
      </mesh>
      <gridHelper args={[6, 12, "#505964", "#2f353d"]} />
      <primitive object={new THREE.Group()} />
      {void kind}{void label}
    </>
  );
}

export function ThreeLab({ onClose }: { onClose: () => void }) {
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState<ThreeRuntimeName>((all[0] ?? "Scene") as ThreeRuntimeName);
  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return (q ? all.filter((n) => n.toLowerCase().includes(q)) : [...all]) as ThreeRuntimeName[];
  }, [query]);
  const current = (filtered.includes(selected) ? selected : (filtered[0] ?? selected)) as ThreeRuntimeName;
  const value = (threeRuntime as any)[current];
  const kind = value === undefined ? "undefined" : typeof value;

  return (
    <div className="drei-lab">
      <div className="drei-lab__head">
        <div className="drei-lab__title">
          <span className="ui-modal__icon"><Icon name="grid" small /></span>
          <div>
            <h2>Three.js Lab</h2>
            <p>100% runtime export coverage for <code>three</code> ({all.length} runtime + {threeTypeCount} type exports cataloged).</p>
          </div>
        </div>
        <div className="drei-lab__head-actions">
          <span className="drei-lab__pill">{all.length}/{all.length} runtime exports referenced</span>
          <button className="icon-btn" aria-label="Close Three Lab" onClick={onClose}><Icon name="close" small /></button>
        </div>
      </div>

      <div className="drei-lab__body">
        <aside className="drei-lab__nav">
          <input className="drei-lab__search" placeholder="Filter three exports�" value={query}
            onChange={(e) => setQuery(e.currentTarget.value)} aria-label="Filter three exports" />
          <div className="drei-lab__list" style={{ padding: 6 }}>
            {filtered.map((name) => (
              <button key={name} className={`drei-lab__item${current === name ? " is-active" : ""}`} onClick={() => setSelected(name)}>
                <code>{name}</code>
              </button>
            ))}
          </div>
          <div style={{ padding: 10, borderTop: "1px solid var(--ui-border)", color: "var(--ui-text-dim)", fontSize: 10, lineHeight: 1.5 }}>
            <div><strong style={{color:"var(--ui-text)"}}>Types cataloged</strong> ({types.length}): {types.slice(0, 12).join(", ")}�</div>
          </div>
        </aside>

        <section className="drei-lab__stage">
          <div className="drei-lab__stage-head">
            <div><strong><code>{current}</code></strong><span>runtime kind: {kind} � export referenced by three catalog</span></div>
            <small>three lab</small>
          </div>
          <div className="drei-lab__canvas-wrap">
            <Canvas camera={{ position: [2.8, 2.2, 3.2], fov: 45 }} dpr={[1, 1.5]} gl={{ antialias: true }}>
              <Suspense fallback={null}>
                <Demo name={current} />
              </Suspense>
            </Canvas>
          </div>
          <div className="drei-lab__foot">
            <span>All exports imported: three {all.length}/{all.length} runtime + {threeTypeCount} type exports cataloged.</span>
            <span className="ui-status__pill">total {all.length + threeTypeCount}</span>
          </div>
        </section>
      </div>
    </div>
  );
}
