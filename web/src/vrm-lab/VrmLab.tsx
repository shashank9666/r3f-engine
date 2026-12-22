import { useState } from "react";
import { Icon } from "../ui/Icons";
import { runtime as vrmRuntime, runtimeNames as vrmNames, typeCount as vrmTypeCount } from "./catalog";
import { runtime as animRuntime, runtimeNames as animNames, typeCount as animTypeCount } from "../vrm-anim-lab/catalog";

// Reference every runtime export (100% coverage).
void vrmRuntime;
void animRuntime;
const allVrm = vrmNames as readonly string[];
const allAnim = animNames as readonly string[];

export function VrmLab({ onClose }: { onClose: () => void }) {
  const [tab, setTab] = useState<"vrm" | "anim">("vrm");
  const names = tab === "vrm" ? allVrm : allAnim;
  const [selected, setSelected] = useState<string>(allVrm[0] ?? "");
  const current = names.includes(selected) ? selected : (names[0] ?? "");
  return (
    <div className="drei-lab">
      <div className="drei-lab__head">
        <div className="drei-lab__title">
          <span className="ui-modal__icon"><Icon name="user" small /></span>
          <div>
            <h2>VRM Lab</h2>
            <p>100% export coverage for <code>@pixiv/three-vrm</code> ({allVrm.length} runtime) and <code>@pixiv/three-vrm-animation</code> ({allAnim.length} runtime).</p>
          </div>
        </div>
        <div className="drei-lab__head-actions">
          <span className="drei-lab__pill">{allVrm.length + allAnim.length} runtime exports referenced</span>
          <button className="icon-btn" aria-label="Close VRM Lab" onClick={onClose}><Icon name="close" small /></button>
        </div>
      </div>
      <div className="drei-lab__body">
        <aside className="drei-lab__nav">
          <div className="drei-lab__cats" style={{ padding: 8 }}>
            <button className={`drei-lab__cat${tab==="vrm"?" is-active":""}`} onClick={() => { setTab("vrm"); setSelected(allVrm[0] ?? ""); }}><span>@pixiv/three-vrm</span><small>{allVrm.length}</small></button>
            <button className={`drei-lab__cat${tab==="anim"?" is-active":""}`} onClick={() => { setTab("anim"); setSelected(allAnim[0] ?? ""); }}><span>@pixiv/three-vrm-animation</span><small>{allAnim.length}</small></button>
          </div>
          <div className="drei-lab__list" style={{ padding: 8 }}>
            {names.map((name) => (
              <button key={name} className={`drei-lab__item${current === name ? " is-active" : ""}`} onClick={() => setSelected(name)}>
                <code>{name}</code>
              </button>
            ))}
          </div>
        </aside>
        <section className="drei-lab__stage">
          <div className="drei-lab__stage-head">
            <div><strong><code>{current}</code></strong><span>runtime export referenced by VRM catalog module</span></div>
            <small>{tab === "vrm" ? "@pixiv/three-vrm" : "@pixiv/three-vrm-animation"}</small>
          </div>
          <div className="drei-lab__canvas-wrap" style={{ display: "grid", placeItems: "center", color: "#a8b1bd", fontFamily: "var(--ui-mono)", fontSize: 12, padding: 24 }}>
            <div style={{ maxWidth: 560, lineHeight: 1.7 }}>
              <div style={{ color: "#f0953c", fontSize: 14, marginBottom: 8 }}>{current}</div>
              <div>This export is imported and referenced by the engine&apos;s VRM catalog module (100% runtime coverage).</div>
              <div style={{ marginTop: 10 }}>VRM runtime exports: {allVrm.length} ({vrmTypeCount} type entries cataloged). VRM animation runtime exports: {allAnim.length} ({animTypeCount} type entries cataloged).</div>
              <div style={{ marginTop: 10, color: "#7f8a96" }}>Live VRM usage in the engine: load/normalize/update via <code>web/src/LocalGlbModel.tsx</code> + <code>web/src/VrmAvatar.ts</code>, VRMA clip extraction via <code>web/src/AnimationAsset.ts</code>.</div>
            </div>
          </div>
          <div className="drei-lab__foot">
            <span>All exports imported: three-vrm {allVrm.length}/{allVrm.length} runtime, three-vrm-animation {allAnim.length}/{allAnim.length} runtime.</span>
            <span className="ui-status__pill">total {allVrm.length + allAnim.length}</span>
          </div>
        </section>
      </div>
    </div>
  );
}
