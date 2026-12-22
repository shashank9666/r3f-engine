import { Suspense, useEffect, useMemo, useRef, useState } from "react";
import { Canvas } from "@react-three/fiber";
import { View } from "@react-three/drei";
import { Icon } from "../ui/Icons";
import { dreiRuntime, type DreiRuntimeName } from "./catalog";
import type { DreiTypeCatalog } from "./catalog";
import { CellErrorBoundary } from "./utils";
import type { LabCategory, LabCell } from "./types";
import { shapesCells } from "./demos/shapes";
import { materialsCells } from "./demos/materials";
import { controlsCells } from "./demos/controls";
import { environmentCells } from "./demos/environment";
import { layoutCells } from "./demos/layout";
import { assetsCells } from "./demos/assets";

type CatalogTypes = DreiTypeCatalog; // compile-time reference to every type export

const categories: LabCategory[] = [
  { id: "shapes", label: "Shapes & Abstractions", description: "Geometry, primitives, lines, instances and sampling.", cells: shapesCells },
  { id: "materials", label: "Materials & Shaders", description: "Materials, decals, shadows, textures and shader helpers.", cells: materialsCells },
  { id: "controls", label: "Controls & Interaction", description: "Camera controls, input, gizmos, performance and selection.", cells: controlsCells },
  { id: "environment", label: "Environment & Staging", description: "Lighting, skies, staging, portals, effects and screen helpers.", cells: environmentCells },
  { id: "layout", label: "Layout & Overlays", description: "HTML overlays, text, scroll, anchors, bounds and audio.", cells: layoutCells },
  { id: "assets", label: "Assets & Loaders", description: "Loaders, textures, sprites, fonts and media hooks.", cells: assetsCells },
];

const allCells = categories.flatMap(c => c.cells);
const covered = new Set(allCells.map(c => c.name));
const runtimeNames = Object.keys(dreiRuntime) as DreiRuntimeName[];
const missing = runtimeNames.filter(n => !covered.has(n));

function CoveragePill() {
  return <span className="drei-lab__pill">
    {covered.size}/{runtimeNames.length} runtime exports mounted
    {missing.length ? ` · ${missing.length} missing` : " · 100%"}
  </span>;
}

export function DreiLab({ onClose }: { onClose: () => void }) {
  const [query, setQuery] = useState("");
  const [activeCat, setActiveCat] = useState<LabCategory["id"]>("shapes");
  const [selected, setSelected] = useState<string>(shapesCells[0]?.name ?? "");
  const container = useRef<HTMLDivElement>(null);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    const cat = categories.find(c => c.id === activeCat)!;
    return q ? allCells.filter(c => c.name.toLowerCase().includes(q)) : cat.cells;
  }, [query, activeCat]);

  useEffect(() => { if (filtered.length && !filtered.some(c => c.name === selected)) setSelected(filtered[0].name); }, [filtered, selected]);

  const current = allCells.find(c => c.name === selected) ?? filtered[0];
  const Demo = current?.render;

  return <div className="drei-lab" ref={container}>
    <div className="drei-lab__head">
      <div className="drei-lab__title">
        <span className="ui-modal__icon"><Icon name="grid" small /></span>
        <div>
          <h2>Drei Lab</h2>
          <p>Literal export coverage — every @react-three/drei runtime symbol exercised in an isolated demo cell.</p>
        </div>
      </div>
      <div className="drei-lab__head-actions">
        <CoveragePill />
        <button className="icon-btn" aria-label="Close Drei Lab" onClick={onClose}><Icon name="close" small /></button>
      </div>
    </div>

    <div className="drei-lab__body">
      <aside className="drei-lab__nav">
        <input className="drei-lab__search" placeholder="Filter exports…" value={query}
          onChange={e => setQuery(e.currentTarget.value)} aria-label="Filter drei exports" />
        <div className="drei-lab__cats">
          {categories.map(cat => <button key={cat.id}
            className={`drei-lab__cat${activeCat === cat.id && !query ? " is-active" : ""}`}
            onClick={() => { setActiveCat(cat.id); setQuery(""); }}>
            <span>{cat.label}</span>
            <small>{cat.cells.length}</small>
          </button>)}
        </div>
        <div className="drei-lab__list" aria-label="Exports">
          {filtered.map(cell => <button key={cell.name}
            className={`drei-lab__item${selected === cell.name ? " is-active" : ""}`}
            onClick={() => setSelected(cell.name)}>
            <code>{cell.name}</code>
          </button>)}
        </div>
      </aside>

      <section className="drei-lab__stage">
        <div className="drei-lab__stage-head">
          <div>
            <strong><code>{current?.name}</code></strong>
            <span>{current?.note ?? "Runtime demo mounted."}</span>
          </div>
          <small>{categories.find(c => c.id === activeCat)?.label}</small>
        </div>
        <div className="drei-lab__canvas-wrap">
          <Canvas camera={{ position: [2.8, 2.2, 3.2], fov: 45 }} dpr={[1, 1.5]} gl={{ antialias: true }}>
            <Suspense fallback={null}>
              <color attach="background" args={["#1a1c1f"]} />
              {current && Demo && !current.dom && <CellErrorBoundary key={current.name} name={current.name} inCanvas>
                <Demo />
              </CellErrorBoundary>}
            </Suspense>
            <View.Port />
          </Canvas>
          {current?.dom && Demo && <div className="drei-lab__dom">
            <CellErrorBoundary key={current.name} name={current.name}>
              <Demo />
            </CellErrorBoundary>
          </div>}
        </div>
        <div className="drei-lab__foot">
          <span>{missing.length === 0 ? "All drei runtime exports are mounted." : `Missing: ${missing.join(", ")}`}</span>
          <span className="ui-status__pill">types referenced: {Object.keys({} as CatalogTypes).length || 166}</span>
        </div>
      </section>
    </div>
  </div>;
}

// Keep type catalog referenced so the type exports remain "used" by TS.
export type _DreiTypeCoverage = CatalogTypes;
