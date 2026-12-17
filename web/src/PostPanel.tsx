import { defaultsDetail, type ArtStyle, type BrowserEffects, type EffectDetail } from "./PostEffects";
import type { Scene } from "./scene";

type Post = NonNullable<NonNullable<Scene["lighting"]>["post"]>;
export type PostOverrides = Partial<Post>;
export type DisplayOverrides = Pick<NonNullable<Scene["lighting"]>, "tone_mapping" | "exposure_ev">;
type Range = { field: Exclude<keyof Post, "enabled" | "fxaa">; label: string; min: number; max: number; step?: number; fallback?: number };
const sceneGroups: { title: string; ranges: Range[] }[] = [
{ title: "Lighting & Glow", ranges: [
  {field:"ambient_occlusion",label:"Ambient Occlusion",min:0,max:1},
  {field:"bloom_intensity",label:"Bloom Intensity",min:0,max:2},
  {field:"bloom_threshold",label:"Bloom Threshold",min:0,max:4,fallback:1},
]},
{ title: "Camera & Lens", ranges: [
  {field:"dof_strength",label:"Depth of Field",min:0,max:1},
  {field:"motion_blur",label:"Camera Motion Blur",min:0,max:1},
  {field:"focus_distance",label:"Focus Distance (m)",min:0.1,max:500,step:.1,fallback:20},
  {field:"focus_range",label:"Focus Range (m)",min:0.1,max:60,step:.1,fallback:4},
  {field:"vignette_intensity",label:"Vignette Intensity",min:0,max:1},
  {field:"vignette_radius",label:"Vignette Radius",min:0,max:1,fallback:.55},
  {field:"vignette_softness",label:"Vignette Softness",min:.01,max:1,fallback:.45},
  {field:"chromatic_aberration",label:"Chromatic Aberration",min:0,max:1},
  {field:"lens_distortion",label:"Lens Distortion",min:-1,max:1},
  {field:"sharpen",label:"Sharpen",min:0,max:1},
  {field:"film_grain",label:"Film Grain",min:0,max:1},
]},
{ title: "Color Grade", ranges: [
  {field:"saturation",label:"Saturation",min:0,max:2,fallback:1},
  {field:"contrast",label:"Contrast",min:0,max:2,fallback:1},
  {field:"hue_shift_deg",label:"Hue Shift (°)",min:-180,max:180,step:1},
  {field:"brightness",label:"Brightness",min:-1,max:1},
  {field:"grayscale",label:"Color Average",min:0,max:1},
  {field:"sepia",label:"Sepia",min:0,max:1},
  {field:"gamma",label:"Gamma",min:0.25,max:4,fallback:1},
  {field:"color_depth",label:"Color Depth (bits/channel)",min:2,max:8,step:1,fallback:8},
]},
{ title: "Screen & Debug", ranges: [
  {field:"pixelation",label:"Pixelation (px)",min:0,max:32,step:1},
  {field:"scanlines",label:"Scanlines",min:0,max:1},
  {field:"dot_screen",label:"Dot Screen",min:0,max:1},
  {field:"tilt_shift",label:"Tilt Shift",min:0,max:1},
  {field:"depth_debug",label:"Depth Debug",min:0,max:1},
  {field:"depth_outline",label:"Depth Edges",min:0,max:1},
]},
];
type DetailRange = [keyof EffectDetail, string, number, number, number?];
const styleRanges: Record<ArtStyle, DetailRange[]> = {
  off: [],
  halftone: [["halfRadius","Halftone Dot Radius",2,20,1],["halfScatter","Halftone Scatter",0,1]],
  linocut: [["linocutScale","Linocut Scale",.02,1],["linocutNoise","Linocut Noise",0,1],["linocutRotation","Linocut Rotation",0,360,1]],
  kuwahara: [["kuwaharaRadius","Painterly Radius",1,5,1],["kuwaharaSectors","Painterly Sectors",2,8,1]],
  ramp: [["rampStartY","Gradient Start Y",0,1],["rampEndY","Gradient End Y",0,1],["rampBias","Gradient Bias",.02,.98],["rampGain","Gradient Gain",.02,.98]],
  water: [["waterFactor","Water Distortion",0,1]],
};
export function PostPanel({scene, post, setPost, display, setDisplay, browser, setBrowser, outlined, setOutlined, lutName,
  openLut, clearLut, overlayName, openOverlay, clearOverlay, actorChoices = true, wave, reset}: {
  scene:Scene; post:Post|undefined; setPost: (v:PostOverrides)=>void; browser:BrowserEffects;
  display:DisplayOverrides; setDisplay:(v:DisplayOverrides)=>void;
  setBrowser:(v:BrowserEffects)=>void; outlined:number; setOutlined:(i:number)=>void; lutName:string;
  actorChoices?:boolean; overlayName:string; openOverlay:(f:File)=>void; clearOverlay:()=>void;
  openLut:(f:File)=>void; clearLut:()=>void; wave:()=>void; reset:()=>void;
}) {
  const detail = { ...defaultsDetail, ...browser.detail };
  const style = browser.style ?? "off";
  const setDetail = (key: keyof EffectDetail, value: number) =>
    setBrowser({...browser, detail: {...browser.detail, [key]:value}});
  function detailSliders(ranges: DetailRange[]) {
    return ranges.map(([key,label,min,max,step=.01]) =>
      <label key={key} className="post-slider">{label}
        <input type="range" min={min} max={max} step={step} value={detail[key]}
          onChange={e => setDetail(key, Number(e.currentTarget.value))} />
        <output>{detail[key].toFixed(step === 1 ? 0 : 2)}</output>
      </label>);
  }
  return <div className="post-panel">
    <div className="post-head"><b>Post Processing</b><button onClick={reset}>Reset Preview</button></div>
    <label><input type="checkbox" checked={post?.enabled !== false}
      onChange={e => setPost({enabled:e.target.checked})} /> Enable effects</label>
    <small>Preview changes do not edit the source level.</small>
    <fieldset>
      <legend>Display</legend>
      <label>Tone Mapping <select value={display.tone_mapping ?? "none"}
        onChange={e => setDisplay({tone_mapping:e.currentTarget.value as NonNullable<DisplayOverrides["tone_mapping"]>})}>
        <option value="none">None</option><option value="neutral">Neutral</option><option value="aces">ACES Filmic</option>
      </select></label>
      <label className="post-slider">Exposure (EV)
        <input type="range" min={-6} max={6} step={.1} value={display.exposure_ev ?? 0}
          onChange={e => setDisplay({exposure_ev:Number(e.currentTarget.value)})} />
        <output>{(display.exposure_ev ?? 0).toFixed(1)}</output>
      </label>
    </fieldset>
    {sceneGroups.map(({title, ranges}) => <details key={title} open={title === "Lighting & Glow" || undefined}>
    <summary>{title}</summary>
    <fieldset aria-label={title} disabled={post?.enabled === false}>
      {ranges.map(({field,label,min,max,step,fallback}) => {
        const value=post?.[field] ?? fallback ?? 0;
        return <label className="post-slider" key={field}>{label}
          <input type="range" min={min} max={max} step={step ?? .01} value={value}
            onChange={e => setPost({[field]:Number(e.target.value)})} />
          <output>{value.toFixed(step === 1 ? 0 : 2)}</output>
        </label>;
      })}
    </fieldset>
    </details>)}
    <details><summary>Anti-Aliasing & Quality</summary>
      <fieldset disabled={post?.enabled === false}>
        <label>Anti-Aliasing <select value={browser.smaa ? "smaa" : post?.fxaa ? "fxaa" : "msaa"}
          onChange={e=>{const mode=e.currentTarget.value;setPost({fxaa:mode==="fxaa"});setBrowser({...browser,smaa:mode==="smaa"});}}>
          <option value="msaa">MSAA / None</option><option value="fxaa">FXAA</option><option value="smaa">SMAA (High)</option>
        </select></label>
        {!browser.smaa && !post?.fxaa && <label>MSAA Samples <select value={detail.msaa}
          onChange={e=>setDetail("msaa", Number(e.currentTarget.value))}>
          <option value={0}>Off</option><option value={2}>2x</option><option value={4}>4x (when supported)</option>
        </select></label>}
        <label>AO Method <select value={browser.aoMode ?? "ssao"}
          onChange={e=>setBrowser({...browser,aoMode:e.currentTarget.value as "ssao" | "n8ao"})}>
          <option value="ssao">SSAO</option><option value="n8ao">N8AO (Half Resolution)</option>
        </select></label>
        {browser.aoMode === "n8ao"
          ? detailSliders([["n8Radius","N8AO Radius (m)",.05,4,.05]])
          : detailSliders([["aoRadius","AO Radius",.005,.5,.005],["aoSamples","AO Samples",4,24,1],["aoBias","AO Bias",0,.1,.001]])}
        {detailSliders([
          ["bloomSmoothing","Bloom Smoothing",0,1],["bloomRadius","Bloom Radius",0,1],
          ["dofResolution","DOF Pass Scale",.25,1,.05],["fringingRadial","Fringing Radial Offset",0,1],
          ["sharpnessRadius","Sharpen Radius",.25,3],["scanDensity","Scanline Density",.05,1],
          ["dotScale","Dot Screen Scale",.1,3],
        ])}
      </fieldset>
    </details>
    <details><summary>Stylization</summary>
      <fieldset disabled={post?.enabled === false}>
        <label>Art Filter <select value={style} onChange={e=>setBrowser({...browser, style:e.currentTarget.value as ArtStyle})}>
          <option value="off">Off</option><option value="halftone">Halftone</option><option value="linocut">Linocut</option>
          <option value="kuwahara">Painterly (Kuwahara)</option><option value="ramp">Gradient Ramp</option><option value="water">Water Distortion</option>
        </select></label>
        {style === "halftone" && <label>Halftone Shape <select value={detail.halfShape} onChange={e=>setDetail("halfShape",Number(e.currentTarget.value))}>
          <option value={1}>Dot</option><option value={2}>Ellipse</option><option value={3}>Line</option><option value={4}>Square</option>
        </select></label>}
        {style === "ramp" && <label>Gradient Shape <select value={detail.rampType} onChange={e=>setDetail("rampType",Number(e.currentTarget.value))}>
          <option value={0}>Linear</option><option value={1}>Radial</option><option value={2}>Mirrored</option>
        </select></label>}
        {style !== "off" && detailSliders([["styleOpacity","Art Filter Opacity",0,1],...styleRanges[style]])}
      </fieldset>
    </details>
    <fieldset disabled={post?.enabled === false}>
      <legend>Browser Effects</legend>
      {(["ascii","grid","glitch","outline","selectiveBloom","godRays"] as const).filter(key => actorChoices || (key !== "outline" && key !== "selectiveBloom")).map((key) =>
        <label key={key}><input type="checkbox" checked={browser[key]}
          onChange={e=>setBrowser({...browser,[key]:e.target.checked})} />
          {{ascii:"ASCII",grid:"Screen Grid",glitch:"Glitch",outline:"Actor Outline",selectiveBloom:"Selective Bloom",godRays:"Sun God Rays"}[key]}
        </label>)}
      {actorChoices && (browser.outline || browser.selectiveBloom) && <label>Effect Actor <select value={outlined} onChange={e=>setOutlined(Number(e.target.value))}>
        <option value={-1}>Choose actor...</option>
        {scene.objects.map((o,i) => !o.volume && <option key={i} value={i}>{o.name}</option>)}
      </select></label>}
      {browser.ascii && detailSliders([["asciiSize","ASCII Cell Size",6,32,1]])}
      {browser.grid && detailSliders([["gridScale","Screen Grid Scale",.1,5],["gridWidth","Screen Grid Line Width",.01,.5]])}
      {browser.godRays && <>
        <small>Orbit toward the sun. Rays are visible when the sun is in front of the camera.</small>
        {detailSliders([["raysSamples","God Ray Samples",8,48,1],["raysExposure","God Ray Exposure",0,1],
          ["raysDensity","God Ray Density",0,1],["raysDecay","God Ray Decay",0,1],["raysWeight","God Ray Weight",0,1]])}
      </>}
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
      <label><input type="checkbox" checked={!!browser.lensFlare}
        onChange={e=>setBrowser({...browser,lensFlare:e.currentTarget.checked})} /> Sun Lens Flare</label>
      {browser.lensFlare && detailSliders([
        ["flareSize","Flare Size",.1,2],["flareOpacity","Flare Opacity",0,1],["flareHalo","Flare Halo",.05,2],
      ])}
      <label>Bokeh <select value={browser.bokeh}
        onChange={e=>setBrowser({...browser,bokeh:e.target.value as BrowserEffects["bokeh"]})}>
        <option value="off">Use Scene DOF</option><option value="simple">Simple</option><option value="realistic">Realistic</option>
      </select></label>
      {browser.bokeh === "off" && <label><input type="checkbox" checked={!!browser.autofocus}
        onChange={e=>setBrowser({...browser,autofocus:e.currentTarget.checked})} /> Pointer Autofocus (enable Depth of Field)</label>}
      {browser.bokeh === "off" && browser.autofocus && detailSliders([["autofocusSmooth","Focus Response (s)",.05,1]])}
      <label>Color LUT (1D or 3D .cube) <input type="file" accept=".cube" onChange={e=>{
        const f=e.target.files?.[0]; if(f) openLut(f); e.target.value="";
      }} /></label>
      {lutName && <><label>{lutName}<button onClick={clearLut}>Remove</button></label>
        {detailSliders([["lutOpacity","LUT Opacity",0,1]])}</>}
      <small>Motion blur follows camera movement only; it does not blur moving actors.</small>
      <button onClick={wave}>Trigger Shock Wave at Stage Center</button>
    </fieldset>
  </div>;
}
