import type { BrowserEffects } from "./PostEffects";
import type { Scene } from "./scene";

type Post = NonNullable<NonNullable<Scene["lighting"]>["post"]>;
export type PostOverrides = Partial<Post>;
type Range = { field: Exclude<keyof Post, "enabled" | "fxaa">; label: string; min: number; max: number; step?: number; fallback?: number };
const ranges: Range[] = [
  {field:"hue_shift_deg",label:"Hue Shift (°)",min:-180,max:180,step:1},
  {field:"brightness",label:"Brightness",min:-1,max:1},
  {field:"grayscale",label:"Color Average",min:0,max:1},
  {field:"sepia",label:"Sepia",min:0,max:1},
  {field:"gamma",label:"Gamma",min:0.25,max:4,fallback:1},
  {field:"color_depth",label:"Color Depth (bits/channel)",min:2,max:8,step:1,fallback:8},
  {field:"pixelation",label:"Pixelation (px)",min:0,max:32,step:1},
  {field:"scanlines",label:"Scanlines",min:0,max:1},
  {field:"dot_screen",label:"Dot Screen",min:0,max:1},
  {field:"tilt_shift",label:"Tilt Shift",min:0,max:1},
  {field:"depth_debug",label:"Depth Debug",min:0,max:1},
  {field:"depth_outline",label:"Depth Edges",min:0,max:1},
];
export function PostPanel({scene, post, setPost, browser, setBrowser, outlined, setOutlined, lutName,
  openLut, clearLut, overlayName, openOverlay, clearOverlay, actorChoices = true, wave, reset}: {
  scene:Scene; post:Post|undefined; setPost: (v:PostOverrides)=>void; browser:BrowserEffects;
  setBrowser:(v:BrowserEffects)=>void; outlined:number; setOutlined:(i:number)=>void; lutName:string;
  actorChoices?:boolean; overlayName:string; openOverlay:(f:File)=>void; clearOverlay:()=>void;
  openLut:(f:File)=>void; clearLut:()=>void; wave:()=>void; reset:()=>void;
}) {
  return <div className="post-panel">
    <div className="post-head"><b>Post Processing</b><button onClick={reset}>Reset Preview</button></div>
    <label><input type="checkbox" checked={post?.enabled !== false}
      onChange={e => setPost({enabled:e.target.checked})} /> Enable effects</label>
    <small>Preview changes do not edit the source level.</small>
    <fieldset disabled={post?.enabled === false}>
      <legend>Scene Effects</legend>
      {ranges.map(({field,label,min,max,step,fallback}) => {
        const value=post?.[field] ?? fallback ?? 0;
        return <label className="post-slider" key={field}>{label}
          <input type="range" min={min} max={max} step={step ?? .01} value={value}
            onChange={e => setPost({[field]:Number(e.target.value)})} />
          <output>{value.toFixed(step === 1 ? 0 : 2)}</output>
        </label>;
      })}
    </fieldset>
    <fieldset disabled={post?.enabled === false}>
      <legend>Browser Effects</legend>
      {(["ascii","grid","glitch","smaa","outline","selectiveBloom","godRays"] as const).filter(key => actorChoices || (key !== "outline" && key !== "selectiveBloom")).map((key) =>
        <label key={key}><input type="checkbox" checked={browser[key]}
          onChange={e=>setBrowser({...browser,[key]:e.target.checked})} />
          {{ascii:"ASCII",grid:"Screen Grid",glitch:"Glitch",smaa:"SMAA (High)",outline:"Actor Outline",selectiveBloom:"Selective Bloom",godRays:"Sun God Rays"}[key]}
        </label>)}
      {actorChoices && (browser.outline || browser.selectiveBloom) && <label>Effect Actor <select value={outlined} onChange={e=>setOutlined(Number(e.target.value))}>
        <option value={-1}>Choose actor...</option>
        {scene.objects.map((o,i) => !o.volume && <option key={i} value={i}>{o.name}</option>)}
      </select></label>}
      {browser.godRays && <small>Orbit toward the sun. Rays are visible when the sun is in front of the camera.</small>}
      <label>Texture overlay <input type="file" accept="image/png,image/jpeg,image/webp" onChange={e=>{
        const f=e.target.files?.[0]; if(f) openOverlay(f); e.target.value="";
      }} /></label>
      {overlayName && <>
        <label>{overlayName}<button onClick={clearOverlay}>Remove image</button></label>
        <label className="post-slider">Overlay Opacity <input type="range" min={0} max={1} step={0.01}
          value={browser.overlayOpacity} onChange={e=>setBrowser({...browser,overlayOpacity:Number(e.target.value)})} />
          <output>{browser.overlayOpacity.toFixed(2)}</output>
        </label>
      </>}
      <label>Bokeh <select value={browser.bokeh}
        onChange={e=>setBrowser({...browser,bokeh:e.target.value as BrowserEffects["bokeh"]})}>
        <option value="off">Use Scene DOF</option><option value="simple">Simple</option><option value="realistic">Realistic</option>
      </select></label>
      <label>Color LUT (1D or 3D .cube) <input type="file" accept=".cube" onChange={e=>{
        const f=e.target.files?.[0]; if(f) openLut(f); e.target.value="";
      }} /></label>
      {lutName && <label>{lutName}<button onClick={clearLut}>Remove</button></label>}
      <button onClick={wave}>Trigger Shock Wave at Stage Center</button>
    </fieldset>
  </div>;
}
