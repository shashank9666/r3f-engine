import { useState } from "react";
import { Icon, type IconName } from "./Icons";
import { Modal } from "./Modal";

type ImportKind = "scene" | "model" | "vrm" | "vrma";

const importOptions: { kind: ImportKind; title: string; desc: string; formats: string; icon: IconName; hint: string }[] = [
  { kind: "scene", title: "Scene JSON", desc: "Open a saved R3F Engine scene", formats: ".json · max 1 MiB", icon: "layers", hint: "Native scene blueprint" },
  { kind: "model", title: "3D Model", desc: "GLB, glTF, FBX or VRM with local resources", formats: ".glb .gltf .fbx .vrm .bin .png .jpg", icon: "cube", hint: "Embedded clips play automatically" },
  { kind: "vrm", title: "VRM Avatar", desc: "VRoid Studio or other VRM 0.x / 1.0 avatar", formats: ".vrm", icon: "user", hint: "VRM 1.0 preferred · full rig + face keys" },
  { kind: "vrma", title: "VRMA Motion", desc: "Retarget a VRM Animation onto the open avatar", formats: ".vrma · max 48 MiB", icon: "film", hint: "Requires an open VRM avatar" },
];

export function OpenFileModal({ open, onClose, onBrowse, onDropFiles, vrmActive }: {
  open: boolean; onClose: () => void; onBrowse: (kind: ImportKind) => void;
  onDropFiles: (files: File[]) => void; vrmActive: boolean;
}) {
  const [dragOver, setDragOver] = useState(false);
  return (
    <Modal open={open} onClose={onClose} title="Open File" icon="folder" size="lg"
      subtitle="Choose an import type, or drop a file anywhere in the viewport.">
      <div className={`ui-dropzone${dragOver ? " is-over" : ""}`}
        onDragOver={e => { e.preventDefault(); setDragOver(true); }}
        onDragLeave={() => setDragOver(false)}
        onDrop={e => {
          e.preventDefault(); setDragOver(false);
          const files = Array.from(e.dataTransfer.files);
          if (files.length) { onClose(); onDropFiles(files); }
        }}>
        <Icon name="upload" />
        <strong>Drop a file here or pick a source below</strong>
        <small>Everything is processed locally in your browser · nothing is uploaded</small>
      </div>
      <div className="ui-card-grid">
        {importOptions.map(opt => {
          const disabled = opt.kind === "vrma" && !vrmActive;
          return (
            <button className="ui-import-card" key={opt.kind} disabled={disabled}
              onClick={() => onBrowse(opt.kind)}>
              <span className="ui-import-card__icon"><Icon name={opt.icon} /></span>
              <span className="ui-import-card__body">
                <strong>{opt.title}</strong>
                <span>{opt.desc}</span>
                <small>{disabled ? "Open a VRM avatar first" : opt.formats}</small>
              </span>
              <Icon name="chevron" small />
            </button>
          );
        })}
      </div>
    </Modal>
  );
}

export function ShortcutsModal({ open, onClose }: { open: boolean; onClose: () => void }) {
  const rows: { keys: string[]; label: string }[] = [
    { keys: ["F3"], label: "Search available editor commands" },
    { keys: ["Shift","A"], label: "Open Add menu" },
    { keys: ["G","R","S"], label: "Move, rotate, or scale selected object" },
    { keys: ["X","Y","Z"], label: "Constrain a transform to one axis" },
    { keys: ["Enter","Esc"], label: "Confirm or cancel a transform" },
    { keys: ["Ctrl","Z"], label: "Undo last transform (add Shift to redo)" },
    { keys: ["Alt","A"], label: "Deselect all" },
    { keys: ["Delete"], label: "Remove selected added object" },
    { keys: ["T","N"], label: "Toggle tools or Properties" },
    { keys: ["Ctrl","Space"], label: "Maximize or restore the viewport" },
    { keys: ["Numpad 0"], label: "Switch between scene camera and viewport" },
    { keys: ["Space"], label: "Play / pause simulation or animation" },
    { keys: ["←", "→"], label: "Step one frame (24 fps display grid)" },
    { keys: ["Shift", "← / →"], label: "Step ten frames" },
    { keys: ["Home"], label: "Reset viewport view, or jump to start in model preview" },
    { keys: ["Ctrl", "O"], label: "Open file dialog" },
    { keys: ["Ctrl", ","], label: "Settings" },
    { keys: ["Esc"], label: "Close active dialog or panel" },
    { keys: ["Drag"], label: "Orbit the viewport" },
    { keys: ["Right drag"], label: "Pan the viewport" },
    { keys: ["Scroll"], label: "Zoom the viewport" },
  ];
  return (
    <Modal open={open} onClose={onClose} title="Keyboard & Controls" icon="keyboard" size="sm"
      subtitle="Studio shortcuts and viewport navigation.">
      <div className="ui-shortcuts">
        {rows.map(row => (
          <div className="ui-shortcuts__row" key={row.label}>
            <span>{row.label}</span>
            <span className="ui-shortcuts__keys">{row.keys.map(k => <kbd className="ui-key" key={k}>{k}</kbd>)}</span>
          </div>
        ))}
      </div>
    </Modal>
  );
}

export function SettingsModal({ open, onClose, theme, setTheme, renderScale, setRenderScale,
  shadowMode, setShadowMode, environment, setEnvironment }: {
  open: boolean; onClose: () => void;
  theme: "blender" | "light"; setTheme: (v: "blender" | "light") => void;
  renderScale: number; setRenderScale: (v: number) => void;
  shadowMode: "cached" | "live" | "off"; setShadowMode: (v: "cached" | "live" | "off") => void;
  environment: string; setEnvironment: (v: string) => void;
}) {
  return (
    <Modal open={open} onClose={onClose} title="Studio Settings" icon="settings" size="sm"
      subtitle="Appearance and viewport defaults. Saved locally in this browser.">
      <div className="ui-settings">
        <div className="ui-settings__field">
          <label>Theme</label>
          <div className="ui-segmented" role="group" aria-label="Color theme">
            <button aria-pressed={theme === "blender"} onClick={() => setTheme("blender")}>
              <Icon name="moon" small /> Blender Dark
            </button>
            <button aria-pressed={theme === "light"} onClick={() => setTheme("light")}>
              <Icon name="sun" small /> Studio Light
            </button>
          </div>
        </div>
        <div className="ui-settings__field">
          <label htmlFor="settings-scale">Render scale</label>
          <select id="settings-scale" value={renderScale} onChange={e => setRenderScale(Number(e.currentTarget.value))}>
            <option value={0}>Auto Scale</option><option value={0.75}>75% Scale</option>
            <option value={1}>100% Scale</option><option value={1.5}>150% Scale</option>
          </select>
        </div>
        <div className="ui-settings__field">
          <label htmlFor="settings-shadows">Shadow maps</label>
          <select id="settings-shadows" value={shadowMode} onChange={e => setShadowMode(e.currentTarget.value as typeof shadowMode)}>
            <option value="cached">Cached shadow maps</option>
            <option value="live">Live shadow maps</option>
            <option value="off">Shadows off</option>
          </select>
        </div>
        <div className="ui-settings__field">
          <label htmlFor="settings-env">Viewport environment</label>
          <select id="settings-env" value={environment} onChange={e => setEnvironment(e.currentTarget.value)}>
            <option value="scene">Scene environment</option>
            <option value="off">Plain background</option>
            <option value="sky">Drei Sky</option>
            <option value="clouds">Drei Sky + Clouds</option>
            <option value="studio">Drei Studio Shadows</option>
            <option value="contact">Drei Floor Contact Shadows</option>
          </select>
        </div>
      </div>
    </Modal>
  );
}
