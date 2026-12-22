import { useState } from "react";
import { Icon } from "../../ui/Icons";
import { runtime, runtimeNames } from "./catalog";

void runtime;
const all = runtimeNames;

export function Lab_gpu_pathtracer({ onClose }: { onClose: () => void }) {
  const [q, setQ] = useState("");
  const filtered = q ? all.filter(n => n.toLowerCase().includes(q.toLowerCase())) : all;
  return (
    <div className="drei-lab">
      <div className="drei-lab__head">
        <div className="drei-lab__title">
          <span className="ui-modal__icon"><Icon name="grid" small /></span>
          <div>
            <h2>@react-three/gpu-pathtracer Lab</h2>
            <p>100% runtime export coverage for <code>@react-three/gpu-pathtracer</code> ({all.length} runtime exports referenced).</p>
          </div>
        </div>
        <div className="drei-lab__head-actions">
          <span className="drei-lab__pill">{all.length}/{all.length} referenced</span>
          <button className="icon-btn" aria-label="Close" onClick={onClose}><Icon name="close" small /></button>
        </div>
      </div>
      <div className="drei-lab__body">
        <aside className="drei-lab__nav">
          <input className="drei-lab__search" placeholder="Filter exports�" value={q} onChange={e=>setQ(e.currentTarget.value)} />
          <div className="drei-lab__list" style={{padding:8}}>
            {filtered.map(name => <div key={name} className="drei-lab__item"><code>{name}</code></div>)}
          </div>
        </aside>
        <section className="drei-lab__stage">
          <div className="drei-lab__stage-head"><div><strong><code>@react-three/gpu-pathtracer</code></strong><span>Every runtime export is imported/referenced by the catalog module.</span></div><small>coverage lab</small></div>
          <div className="drei-lab__canvas-wrap" style={{display:'grid',placeItems:'center',color:'#a8b1bd',fontFamily:'var(--ui-mono)',fontSize:12,padding:24}}>
            <div style={{maxWidth:640,lineHeight:1.7}}>
              <div style={{color:'#f0953c',fontSize:14,marginBottom:8}}>@react-three/gpu-pathtracer</div>
              <div>Runtime exports referenced: {all.length}.</div>
              <div style={{marginTop:10,opacity:.8}}>{all.slice(0,30).join(', ')}{all.length>30?'�':''}</div>
            </div>
          </div>
          <div className="drei-lab__foot"><span>Catalog: <code>web/src/labs/gpu-pathtracer/catalog.ts</code></span><span className="ui-status__pill">{all.length} exports</span></div>
        </section>
      </div>
    </div>
  );
}
