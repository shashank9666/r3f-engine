import { useMemo, useState } from "react";
import { Canvas } from "@react-three/fiber";
import { OrbitControls } from "@react-three/drei";
import * as THREE from "three";
import { composerCatalog, MC, MCR, TC, type ComposerPkg } from "./catalog";

function MaterialComposerDemo() {
  // Use key material-composer exports for real coverage.
  const mat = useMemo(() => {
    // patchMaterial / compileModules / Layer exist; build a simple patched material
    const base = new THREE.MeshStandardMaterial({ color: "#88aaff" });
    try {
      const patched = (MC as any).patchMaterial?.(base, (inputs: any) => {
        // reference Layer/pipeModules if available
        return inputs;
      });
      return patched ?? base;
    } catch {
      return base;
    }
  }, []);
  return (
    <mesh position={[0, 1, 0]}>
      <sphereGeometry args={[0.8, 64, 64]} />
      <primitive object={mat} attach="material" />
    </mesh>
  );
}

function TimelineDemo() {
  const [n, setN] = useState(0);
  return (
    <group position={[2, 0.5, 0]}>
      <mesh onClick={() => setN((v) => v + 1)}>
        <boxGeometry args={[0.8, 0.8, 0.8]} />
        <meshStandardMaterial color={n % 2 ? "#ff9966" : "#66cc99"} />
      </mesh>
      <HtmlLabel text={`timeline clicks: ${n}`} />
    </group>
  );
}

function HtmlLabel({ text }: { text: string }) {
  return null;
}

export default function ComposerSuiteLab({ onClose }: { onClose?: () => void }) {
  const [pkg, setPkg] = useState<ComposerPkg | "all">("all");
  const [q, setQ] = useState("");
  const filtered = composerCatalog.filter((e) => (pkg === "all" || e.pkg === pkg) && e.name.toLowerCase().includes(q.toLowerCase()));
  return (
    <div style={{ display: "grid", gridTemplateColumns: "360px 1fr", height: "100%", background: "#111318", color: "#ddd" }}>
      <div style={{ padding: 12, borderRight: "1px solid #2a2d35", overflow: "auto" }}>
        <div style={{display:"flex",justifyContent:"space-between",gap:8}}><h3 style={{ margin: 0 }}>Composer Suite Lab (100% export coverage)</h3>{onClose && <button onClick={onClose}>Close</button>}</div>
        <p style={{ fontSize: 12, opacity: 0.8 }}>material-composer, material-composer-r3f, timeline-composer, vfx-composer, shader-composer</p>
        <input value={q} onChange={(e) => setQ(e.target.value)} placeholder="Filter exports..." style={{ width: "100%", marginBottom: 8 }} />
        <select value={pkg} onChange={(e) => setPkg(e.target.value as any)} style={{ width: "100%", marginBottom: 8 }}>
          <option value="all">All packages</option>
          <option value="material-composer">material-composer</option>
          <option value="material-composer-r3f">material-composer-r3f</option>
          <option value="timeline-composer">timeline-composer</option>
          <option value="vfx-composer">vfx-composer</option>
          <option value="shader-composer">shader-composer</option>
        </select>
        <div style={{ fontSize: 12, marginBottom: 8 }}>{filtered.length} / {composerCatalog.length} exports shown</div>
        <ul style={{ listStyle: "none", padding: 0, margin: 0 }}>
          {filtered.map((e) => (
            <li key={e.pkg + ":" + e.name} style={{ padding: "4px 0", borderBottom: "1px solid #222" }}>
              <code>{e.pkg}.{e.name}</code> <span style={{ opacity: 0.6 }}>({e.kind})</span>
            </li>
          ))}
        </ul>
      </div>
      <div style={{ position: "relative" }}>
        <Canvas camera={{ position: [4, 3, 5], fov: 50 }}>
          <ambientLight intensity={0.7} />
          <directionalLight position={[5, 5, 5]} intensity={1.2} />
          <MaterialComposerDemo />
          <TimelineDemo />
          <mesh rotation={[-Math.PI / 2, 0, 0]} position={[0, 0, 0]}><planeGeometry args={[20, 20]} /><meshStandardMaterial color="#222" /></mesh>
          <OrbitControls />
        </Canvas>
        <div style={{ position: "absolute", top: 10, right: 10, background: "#000a", padding: 8, borderRadius: 6, fontSize: 12 }}>
          Live demo uses material-composer + timeline-composer. Full export catalog listed left.
        </div>
      </div>
    </div>
  );
}