import { useId, useState } from "react";
import "./animation-panel.css";

export type AnimationSnapshot = {
  clips: { name: string; duration: number }[];
  bones: { name: string; group?: string; x: number; y: number; z: number }[];
  ik: { name: string; active: boolean; blocked: boolean; offset: Record<Axis, number>; swivel: number; status: string }[];
  face: { name: string; label: string; preset: boolean; binary: boolean; value: number; keys: number }[];
  time: number;
};

type Axis = "x" | "y" | "z";

export type AnimationPanelProps = {
  snapshot: AnimationSnapshot;
  clip: number;
  playing: boolean;
  speed: number;
  loop: boolean;
  showRig: boolean;
  setClip: (i: number) => void;
  setPlaying: (v: boolean) => void;
  setSpeed: (v: number) => void;
  setLoop: (v: boolean) => void;
  setShowRig: (v: boolean) => void;
  seek: (t: number) => void;
  pose: (name: string, axis: Axis, degrees: number) => void;
  resetPose: () => void;
  setIK: (name:string, enabled:boolean) => void;
  moveIK: (name:string, axis:Axis, percent:number) => void;
  swivelIK: (name:string, degrees:number) => void;
  setFace: (name:string, weight:number) => void;
  setFaceKey: (name:string) => void;
  clearFaceKeys: (name?:string) => void;
  onMotion?: (file: File) => void;
  onClose: () => void;
};

const fps = 24; // Timeline reference only: imported clips are sampled in seconds.
const axes: readonly Axis[] = ["x", "y", "z"];
const speeds = [0.25, 0.5, 1, 1.5, 2];
const boneGroupLabels: Record<string, string> = {
  body: "Body", face: "Face", fingers: "Fingers", extras: "Tail, ears & extras",
};

function clamp(value: number, min: number, max: number) {
  return Math.max(min, Math.min(max, Number.isFinite(value) ? value : min));
}

function formatTime(value: number) {
  const frames = Math.floor(value * fps + 1e-7);
  const minutes = Math.floor(frames / (fps * 60));
  const seconds = Math.floor(frames / fps) % 60;
  return [minutes, seconds, frames % fps].map(n => String(n).padStart(2, "0")).join(":");
}

export function AnimationPanel({
  snapshot, clip, playing, speed, loop, showRig, setClip, setPlaying, setSpeed,
  setLoop, setShowRig, seek, pose, resetPose, setIK, moveIK, swivelIK, setFace,
  setFaceKey, clearFaceKeys, onMotion, onClose,
}: AnimationPanelProps) {
  const titleId = useId();
  const [boneName, setBoneName] = useState("");
  const [chainName, setChainName] = useState("");
  const chain = snapshot.ik.find(item=>item.name===chainName) ?? snapshot.ik[0];
  const active = snapshot.clips[clip];
  const duration = active ? clamp(active.duration, 0, Number.MAX_SAFE_INTEGER / fps) : 0;
  const time = clamp(snapshot.time, 0, duration);
  const canPlay = Boolean(active && duration > 0);
  const bone = snapshot.bones.find(entry => entry.name === boneName) ?? snapshot.bones[0];
  const groupedBones = snapshot.bones.some(entry => entry.group);
  const boneGroups = new Map<string, typeof snapshot.bones>();
  for (const entry of snapshot.bones) {
    const key = entry.group ?? "";
    const list = boneGroups.get(key);
    if (list) list.push(entry); else boneGroups.set(key, [entry]);
  }
  const faceKeyed = snapshot.face.reduce((count, entry) => count + (entry.keys ? 1 : 0), 0);

  return (
    <section className="anim-panel" aria-labelledby={titleId}>
      <div className="anim-panel__heading">
        <div>
          <p>Preview workspace</p>
          <h2 id={titleId}>Animation &amp; Rig</h2>
        </div>
        <button type="button" className="anim-panel__close" title="Close animation panel"
          aria-label="Close animation panel" onClick={onClose}>×</button>
      </div>

      <div className="anim-panel__group" role="group" aria-label="Clip transport">
        <label className="anim-panel__field">
          <span>Clip</span>
          <select aria-label="Animation clip" value={active ? clip : ""}
            disabled={!snapshot.clips.length} onChange={e => setClip(Number(e.currentTarget.value))}>
            {!active && <option value="">{snapshot.clips.length ? "Select clip" : "No animation clips"}</option>}
            {snapshot.clips.map((entry, i) =>
              <option key={i} value={i}>{entry.name || "Clip " + (i + 1)}</option>
            )}
          </select>
        </label>
        <div className="anim-panel__transport">
          <button type="button" title="Go to the beginning" aria-label="Go to animation start"
            disabled={!canPlay} onClick={() => { setPlaying(false); seek(0); }}>Start</button>
          <button type="button" className="anim-panel__play" aria-pressed={playing}
            disabled={!canPlay} onClick={() => {
              if (!playing && time >= duration) seek(0);
              setPlaying(!playing);
            }}>{playing ? "Pause" : "Play"}</button>
          <label className="anim-panel__inline">
            <span>Speed</span>
            <select aria-label="Playback speed" value={speed} disabled={!canPlay}
              onChange={e => setSpeed(Number(e.currentTarget.value))}>
              {!speeds.includes(speed) && <option value={speed}>{speed}×</option>}
              {speeds.map(value => <option key={value} value={value}>{value}×</option>)}
            </select>
          </label>
          <label className="anim-panel__inline">
            <input type="checkbox" checked={loop} disabled={!canPlay}
              onChange={e => setLoop(e.currentTarget.checked)} />
            <span>Loop</span>
          </label>
        </div>
        <div className="anim-panel__timeline">
          <input type="range" aria-label="Scrub animation" min={0} max={duration || 1}
            step="any" value={time} disabled={!canPlay}
            aria-valuetext={time.toFixed(2) + " seconds"}
            onKeyDown={e => {
              const direction = e.key === "ArrowLeft" || e.key === "ArrowDown" ? -1
                : e.key === "ArrowRight" || e.key === "ArrowUp" ? 1 : 0;
              if (!direction) return;
              e.preventDefault();
              setPlaying(false);
              seek(clamp(time + direction * (e.shiftKey ? 10 : 1) / fps, 0, duration));
            }}
            onChange={e => { setPlaying(false); seek(Number(e.currentTarget.value)); }} />
          <div className="anim-panel__time">
            <span aria-label="Time at 24 frames per second">{formatTime(time)} / {formatTime(duration)}</span>
            <span>Frame {Math.floor(time * fps + 1e-7)} · 24 fps display</span>
          </div>
        </div>
        {onMotion && (
          <label className="anim-panel__motion">
            <span>VRMA motion</span>
            <input type="file" accept=".vrma" aria-label="Import VRMA motion" onChange={e => {
              const input = e.currentTarget;
              const file = input.files?.[0];
              input.value = "";
              if (file) onMotion(file);
            }} />
          </label>
        )}
      </div>

      <div className="anim-panel__group" role="group" aria-label="Rig controls">
        <div className="anim-panel__rig-heading">
          <strong>Rig pose</strong>
          <label className="anim-panel__inline">
            <input type="checkbox" checked={showRig} disabled={!snapshot.bones.length}
              onChange={e => setShowRig(e.currentTarget.checked)} />
            <span>Show skeleton</span>
          </label>
        </div>
        {bone ? (
          <>
            <label className="anim-panel__field">
              <span>Bone</span>
              <select aria-label="Rig bone" value={bone.name} onChange={e => setBoneName(e.currentTarget.value)}>
                {groupedBones
                  ? [...boneGroups].map(([group, entries]) => (
                    <optgroup key={group || "all"} label={boneGroupLabels[group] ?? group}>
                      {entries.map(entry => <option key={entry.name}>{entry.name}</option>)}
                    </optgroup>
                  ))
                  : snapshot.bones.map(entry => <option key={entry.name}>{entry.name}</option>)}
              </select>
            </label>
            <div className="anim-panel__axes">
              {axes.map(axis => (
                <label className="anim-panel__axis" data-axis={axis} key={axis}>
                  <span>{axis.toUpperCase()}</span>
                  <input type="range" aria-label={"Rotate bone " + axis.toUpperCase()} min={-180} max={180}
                    step={1} value={clamp(bone[axis], -180, 180)}
                    onChange={e => pose(bone.name, axis, Number(e.currentTarget.value))} />
                  <span>{Math.round(clamp(bone[axis], -180, 180))}°</span>
                </label>
              ))}
            </div>
            <button type="button" className="anim-panel__reset" onClick={resetPose}>Reset pose</button>
            <p className="anim-panel__hint">Manual rotation offsets are for preview; they do not rewrite the imported clip.</p>
          </>
        ) : <p className="anim-panel__hint">No controllable bones in this asset.</p>}
      </div>
      {snapshot.face.length > 0 && (
        <div className="anim-panel__group" role="group" aria-label="Face keys">
          <div className="anim-panel__rig-heading">
            <strong>Face keys</strong>
            <span className="anim-panel__hint">{faceKeyed} keyed · {formatTime(time)}</span>
          </div>
          <div className="anim-panel__face-list">
            {snapshot.face.map(entry => (
              <div className="anim-panel__face" key={entry.name}>
                <span className="anim-panel__face-name" data-preset={String(entry.preset)}
                  title={entry.name + (entry.binary ? " · binary expression" : "")}>{entry.label}</span>
                <input type="range" min={0} max={1} step={0.01} value={entry.value}
                  aria-label={"Expression " + entry.label}
                  onChange={e => setFace(entry.name, Number(e.currentTarget.value))} />
                <span className="anim-panel__face-value">{entry.value.toFixed(2)}</span>
                <button type="button" className="anim-panel__face-key" aria-pressed={entry.keys > 0}
                  title={"Key " + entry.label + " at frame " + Math.floor(time * fps)}
                  onClick={() => setFaceKey(entry.name)}>●</button>
                <button type="button" className="anim-panel__face-clear" disabled={!entry.keys}
                  title={"Clear keys for " + entry.label}
                  onClick={() => clearFaceKeys(entry.name)}>×</button>
              </div>
            ))}
          </div>
          <div className="anim-panel__rig-heading">
            <button type="button" disabled={!faceKeyed} onClick={() => clearFaceKeys()}>Clear face keys</button>
            <span className="anim-panel__hint">24 fps key grid</span>
          </div>
          <p className="anim-panel__hint">Drag a slider to preview a shape. Once an expression is keyed the slider edits the key at the playhead; scrub or play to review.</p>
        </div>
      )}
      {chain && <details className="anim-panel__group anim-panel__ik">
        <summary>Limb placement (IK){snapshot.ik.some(t=>t.active) ? " • pinned" : ""}</summary>
        <div className="anim-panel__ik-body">
          <label className="anim-panel__field">
            <span>End joint</span>
            <select aria-label="IK end joint" value={chain.name} onChange={e=>setChainName(e.currentTarget.value)}>
              {snapshot.ik.map(item=><option key={item.name} value={item.name}>{item.name}{item.active ? " (pinned)" : ""}</option>)}
            </select>
          </label>
          <div className="anim-panel__rig-heading">
            <button type="button" disabled={!chain.active && (chain.blocked || chain.status!=="Ready")}
              onClick={()=>setIK(chain.name,!chain.active)}>{chain.active ? "Release target" : "Pin at current pose"}</button>
            <span className="anim-panel__hint" aria-label="IK status">{chain.status}</span>
          </div>
          {chain.active && <div className="anim-panel__axes">
            {axes.map(axis=><label className="anim-panel__axis" data-axis={axis} key={axis}>
              <span>{axis.toUpperCase()}</span>
              <input type="range" aria-label={"IK target "+axis.toUpperCase()} min={-100} max={100}
                step={1} value={chain.offset[axis]} onChange={e=>moveIK(chain.name,axis,Number(e.currentTarget.value))} />
              <span>{chain.offset[axis]}%</span>
            </label>)}
            <label className="anim-panel__swivel">Bend
              <input type="range" aria-label="IK bend swivel" min={-180} max={180} step={1}
                value={chain.swivel} onChange={e=>swivelIK(chain.name,Number(e.currentTarget.value))}/>
              <span>{chain.swivel}°</span>
            </label>
          </div>}
          <p className="anim-panel__hint">The yellow marker shows the target. XYZ offsets are a percentage of limb length. Bend rotates the elbow or knee around the target direction.</p>
        </div>
      </details>}
    </section>
  );
}
