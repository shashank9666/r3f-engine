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
        <output>{(detail[key] as number).toFixed(step === 1 ? 0 : 2)}</output>
      </label>);
  }
  const BLEND = ["SKIP","SET","ADD","ALPHA","AVERAGE","COLOR","COLOR_BURN","COLOR_DODGE","DARKEN","DIFFERENCE","DIVIDE","DST","EXCLUSION","HARD_LIGHT","HARD_MIX","HUE","INVERT","INVERT_RGB","LIGHTEN","LINEAR_BURN","LINEAR_DODGE","LINEAR_LIGHT","LUMINOSITY","MULTIPLY","NEGATION","NORMAL","OVERLAY","PIN_LIGHT","REFLECT","SATURATION","SCREEN","SOFT_LIGHT","SRC","SUBTRACT","VIVID_LIGHT"];
  function blendSelect(key: keyof EffectDetail, label: string) {
    return <label key={String(key)}>{label} <select value={Math.round(detail[key] as number)} onChange={e=>setDetail(key, Number(e.currentTarget.value))}>{BLEND.map((n,i)=><option key={n} value={i}>{i} {n}</option>)}</select></label>;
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
        <label>Anti-Aliasing <select value={browser.staticTemporal ? "static-temporal" : browser.smaa ? "smaa" : post?.fxaa ? "fxaa" : "msaa"}
          onChange={e=>{const mode=e.currentTarget.value;setPost({fxaa:mode==="fxaa"});setBrowser({...browser,smaa:mode==="smaa",staticTemporal:mode==="static-temporal"});}}>
          <option value="msaa">MSAA / None</option><option value="fxaa">FXAA</option><option value="smaa">SMAA (High)</option><option value="static-temporal">Static temporal (Experimental)</option>
        </select></label>
        {browser.staticTemporal && <small>Accumulates only in a paused, still base scene. Motion, recording and depth effects use SMAA.</small>}
        {!browser.staticTemporal && !browser.smaa && !post?.fxaa && <label>MSAA Samples <select value={browser.detail?.msaa ?? "auto"}
          onChange={e=>{
            if (e.currentTarget.value !== "auto") return setDetail("msaa", Number(e.currentTarget.value));
            const next = {...browser.detail};
            delete next.msaa;
            setBrowser({...browser,detail:next});
          }}>
          <option value="auto">Auto (2x with post effects)</option>
          <option value={0}>Off</option><option value={2}>2x</option><option value={4}>4x (when supported)</option>
        </select></label>}
        <label>AO Method <select value={browser.aoMode ?? "ssao"}
          onChange={e=>setBrowser({...browser,aoMode:e.currentTarget.value as "ssao" | "n8ao"})}>
          <option value="ssao">SSAO</option><option value="n8ao">N8AO (Half Resolution)</option>
        </select></label>
        {browser.smaa && <>{detailSliders([["smaaPreset","SMAA Preset (0 low-3 ultra)",0,3,1]])}
          {detailSliders([["smaaEdgeDetectionMode","SMAA Edge Detection (0 depth,1 luma,2 color)",0,2,1],["smaaPredicationMode","SMAA Predication (0 off,1 depth,2 custom)",0,2,1]])}
          {blendSelect("smaaBlend","SMAA Blend Function")}</>}
        {browser.aoMode === "n8ao"
          ? detailSliders([["n8Radius","N8AO Radius (m)",.05,4,.05]])
          : detailSliders([["aoRadius","AO Radius",.005,.5,.005],["aoSamples","AO Samples",4,24,1],["aoBias","AO Bias",0,.1,.001],["ssaoRings","SSAO Rings",1,16,1],["ssaoIntensity","SSAO Intensity",0,5,.1],["ssaoLuminanceInfluence","SSAO Luminance Influence",0,1],["ssaoDistanceThreshold","SSAO Distance Threshold",0,2,.01],["ssaoDistanceFalloff","SSAO Distance Falloff",0,1,.01],["ssaoRangeThreshold","SSAO Range Threshold",0,.1,.001],["ssaoRangeFalloff","SSAO Range Falloff",0,.1,.001],["ssaoWorldDistanceThreshold","SSAO World Dist Threshold",0,200,1],["ssaoWorldDistanceFalloff","SSAO World Dist Falloff",0,100,1],["ssaoWorldProximityThreshold","SSAO World Prox Threshold",0,10,.1],["ssaoWorldProximityFalloff","SSAO World Prox Falloff",0,10,.1],["ssaoMinRadiusScale","SSAO Min Radius Scale",0,1,.01],["ssaoFade","SSAO Fade",0,.1,.001],["ssaoDepthAwareUpsampling","SSAO Depth-Aware Upsampling (0/1)",0,1,1]])}
        {detailSliders([
          ["bloomSmoothing","Bloom Smoothing",0,1],["bloomRadius","Bloom Radius",0,1],["bloomLevels","Bloom Levels",1,9,1],["bloomResolutionScale","Bloom Resolution Scale",.1,1,.05],["bloomMipmapBlur","Bloom Mipmap Blur (0/1)",0,1,1],
          ["dofResolution","DOF Pass Scale",.25,1,.05],["fringingRadial","Fringing Radial Offset",0,1],
          ["sharpnessRadius","Sharpen Radius",.25,3],["scanDensity","Scanline Density",.05,1],
          ["dotScale","Dot Screen Scale",.1,3],
          ["noisePremultiply","Noise Premultiply (0/1)",0,1,1],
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
      {browser.grid && <>{detailSliders([["gridScale","Screen Grid Scale",.1,5],["gridWidth","Screen Grid Line Width",.01,.5],["gridLineWidth","Grid Line Width (alt)",0,2,.01],["gridSizeWidth","Grid Size Width (0=auto)",0,4096,1],["gridSizeHeight","Grid Size Height (0=auto)",0,4096,1]])}{blendSelect("gridBlend","Grid Blend Function")}</>}
      {browser.glitch && <>{detailSliders([["glitchDelayMin","Glitch Delay Min (s)",0,10],["glitchDelayMax","Glitch Delay Max (s)",0,10],["glitchDurationMin","Glitch Duration Min (s)",0,2],["glitchDurationMax","Glitch Duration Max (s)",0,2],["glitchStrengthMin","Glitch Strength Min",0,1],["glitchStrengthMax","Glitch Strength Max",0,1],["glitchDtSize","Glitch dtSize",8,256,1],["glitchChromaticAberrationOffsetX","Glitch Chroma Offset X",0,0.1,.001],["glitchChromaticAberrationOffsetY","Glitch Chroma Offset Y",0,0.1,.001],["glitchMode","Glitch Mode (0 off,1 sporadic,2 mild,3 wild)",0,3,1],["glitchActive","Glitch Active (0/1)",0,1,1]])}
        {blendSelect("glitchBlend","Glitch Blend Function")}</>}
      {browser.outline && <>{detailSliders([["outlineEdgeStrength","Outline Edge Strength",0,10],["outlinePulseSpeed","Outline Pulse Speed",0,2],["outlineResolutionScale","Outline Resolution Scale",.25,1],["outlineXRay","Outline X-Ray (0/1)",0,1,1]])}
        <label>Outline Pattern URL <input value={(detail.outlinePatternUrl as any) || ""} onChange={e=>setBrowser({...browser, detail:{...browser.detail, outlinePatternUrl: e.currentTarget.value as any}})} placeholder="https://...png (optional)" /></label>
        {detailSliders([["outlinePatternScale","Outline Pattern Scale",1,200,1]])}
        {blendSelect("outlineBlend","Outline Blend Function")}</>}
      {browser.selectiveBloom && detailSliders([["selectiveBloomIntensity","Selective Bloom Intensity",0,5],["selectiveBloomThreshold","Selective Bloom Threshold",0,1],["selectiveBloomSmoothing","Selective Bloom Smoothing",0,1],["selectiveBloomIgnoreBackground","Ignore Background (0/1)",0,1,1],["selectiveBloomInverted","Inverted (0/1)",0,1,1]])}
      {browser.godRays && <>
        <small>Orbit toward the sun. Rays are visible when the sun is in front of the camera.</small>
        {detailSliders([["raysSamples","God Ray Samples",8,48,1],["raysExposure","God Ray Exposure",0,1],
          ["raysDensity","God Ray Density",0,1],["raysDecay","God Ray Decay",0,1],["raysWeight","God Ray Weight",0,1],["raysClampMax","God Ray Clamp Max",0,2],["raysBlur","God Ray Blur (0/1)",0,1,1]])}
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
      {browser.lensFlare && <>{detailSliders([
        ["flareSize","Flare Size",.1,2],["flareOpacity","Flare Opacity",0,1],["flareHalo","Flare Halo",.05,2],
        ["flareStarPoints","Flare Star Points",2,12,1],["flareGhostScale","Flare Ghost Scale",0,1],["flareSpeed","Flare Speed",0,.1],
        ["flareStarBurst","Star Burst (0/1)",0,1,1],["flareAnimated","Animated (0/1)",0,1,1],["flareAnamorphic","Anamorphic (0/1)",0,1,1],["flareSecondaryGhosts","Secondary Ghosts (0/1)",0,1,1],["flareAditionalStreaks","Additional Streaks (0/1)",0,1,1],
        ["flareColorGainX","Flare Color Gain R",0,255,1],["flareColorGainY","Flare Color Gain G",0,255,1],["flareColorGainZ","Flare Color Gain B",0,255,1],
        ["flareScreenResX","Flare Screen Res X (0=auto)",0,4096,1],["flareScreenResY","Flare Screen Res Y (0=auto)",0,4096,1],
      ])}
      <label>Lens Dirt Texture URL <input value={(detail.flareDirtTexture as any) || ""} onChange={e=>setBrowser({...browser, detail:{...browser.detail, flareDirtTexture: e.currentTarget.value as any}})} placeholder="https://...png (optional)" /></label>
      {blendSelect("lensFlareBlend","Lens Flare Blend Function")}</>}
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
        {detailSliders([["lutOpacity","LUT Opacity",0,1],["lutTetrahedral","LUT Tetrahedral Filter (0/1)",0,1,1]])}{blendSelect("lutBlend","LUT Blend Function")}</>}
      <small>Motion blur follows camera movement only; it does not blur moving actors.</small>
      <details><summary>More Post FX Options</summary>
        {detailSliders([["bloomOpacity","Bloom Opacity",0,1],["bloomWidth","Bloom Width (0=auto)",0,2048,1],["bloomHeight","Bloom Height (0=auto)",0,2048,1]])}
        {detailSliders([["chromaOffsetX","Chroma Offset X",0,0.02,.0005],["chromaOffsetY","Chroma Offset Y",0,0.02,.0005],["fringingRadial","Chroma Radial Modulation (0/1)",0,1,1]])}
        {detailSliders([["dofFocalLength","DOF Focal Length",0.001,.2,.001],["dofBokehScale","DOF Bokeh Scale",0,10,.1],["dofWidth","DOF Width (0=auto)",0,2048,1],["dofHeight","DOF Height (0=auto)",0,2048,1]])}
        {detailSliders([["autofocusFocalLength","Autofocus Focal Length",0.001,.2,.001],["autofocusBokehScale","Autofocus Bokeh Scale",0,10,.1],["autofocusWidth","Autofocus Width (0=auto)",0,2048,1],["autofocusHeight","Autofocus Height (0=auto)",0,2048,1],["autofocusMouse","Autofocus Mouse (0/1)",0,1,1],["autofocusDebug","Autofocus Debug (0/1)",0,1,1]])}
        {detailSliders([["lensSkew","Lens Skew",-1,1],["lensPrincipalX","Lens Principal X",-1,1],["lensPrincipalY","Lens Principal Y",-1,1],["lensFocalX","Lens Focal X",.1,2],["lensFocalY","Lens Focal Y",.1,2]])}
        {detailSliders([["outlineVisibleR","Outline Visible R",0,255,1],["outlineVisibleG","Outline Visible G",0,255,1],["outlineVisibleB","Outline Visible B",0,255,1],["outlineHiddenR","Outline Hidden R",0,255,1],["outlineHiddenG","Outline Hidden G",0,255,1],["outlineHiddenB","Outline Hidden B",0,255,1],["outlineKernelSize","Outline Kernel (0-4)",0,4,1]])}
        {detailSliders([["n8aoQuality","N8AO Quality (0-4)",0,4,1],["n8aoHalfRes","N8AO Half Res (0/1)",0,1,1],["n8aoDepthAwareUpsampling","N8AO Depth Aware Upsampling (0/1)",0,1,1],["n8aoAoSamples","N8AO AO Samples",1,64,1],["n8aoDenoiseSamples","N8AO Denoise Samples",1,16,1],["n8aoDenoiseRadius","N8AO Denoise Radius",1,24,1],["n8aoDistanceFalloff","N8AO Distance Falloff",0,5,.1],["n8aoScreenSpaceRadius","N8AO Screen Space Radius (0/1)",0,1,1]])}
        {detailSliders([["ssaoResolutionScale","SSAO Resolution Scale",.1,1,.05]])}
        {detailSliders([["toneMappingAdaptive","ToneMapping Adaptive (0/1)",0,1,1],["toneMappingResolution","ToneMapping Resolution",64,512,1],["toneMappingMiddleGrey","ToneMapping Middle Grey",0,2,.01],["toneMappingMaxLuminance","ToneMapping Max Luminance",1,64,1],["toneMappingAverageLuminance","ToneMapping Avg Luminance",0.01,4,.01],["toneMappingAdaptationRate","ToneMapping Adaptation Rate",0.01,5,.01]])}
        {detailSliders([["textureBlendFunction","Texture Blend (0 normal..5 soft light)",0,5,1]])}
        {detailSliders([["godRaysWidth","GodRays Width (0=auto)",0,2048,1],["godRaysHeight","GodRays Height (0=auto)",0,2048,1]])}
      </details>
      <details><summary>Shock Wave / TiltShift2 / Extra</summary>
        {detailSliders([["shockSpeed","Shock Speed",0,5],["shockMaxRadius","Shock Max Radius",0,5],["shockWaveSize","Shock Wave Size",0,2],["shockAmplitude","Shock Amplitude",0,1]])}
        {detailSliders([["tiltShiftFocusArea","TiltShift Focus Area",0,1],["tiltShiftFeather","TiltShift Feather",0,1]])}
        {detailSliders([["tiltShift2Blur","TiltShift2 Blur",0,1],["tiltShift2Taper","TiltShift2 Taper",0,2],["tiltShift2StartX","TiltShift2 Start X",0,1],["tiltShift2StartY","TiltShift2 Start Y",0,1],["tiltShift2EndX","TiltShift2 End X",0,1],["tiltShift2EndY","TiltShift2 End Y",0,1],["tiltShift2Samples","TiltShift2 Samples",2,20,1]])}
      </details>
      <details><summary>Depth Picking</summary>
        <label><input type="checkbox" checked={!!detail.depthPickingEnabled} onChange={e=>setDetail("depthPickingEnabled", e.currentTarget.checked ? 1 : 0)} /> Enable DepthPicking pass</label>
        {detailSliders([["depthPickingX","Pick X (0-1)",0,1,.001],["depthPickingY","Pick Y (0-1)",0,1,.001]])}
        <small>DepthPicking pass is mounted for engine coverage; use the DepthPicking API/ref in code for readouts.</small>
      </details>
      <details><summary>Blend Functions (all effects)</summary>
        {blendSelect("bloomBlend","Bloom")}
        {blendSelect("chromaBlend","Chromatic Aberration")}
        {blendSelect("dofBlend","Depth Of Field / Autofocus")}
        {blendSelect("glitchBlend","Glitch")}
        {blendSelect("godRaysBlend","God Rays")}
        {blendSelect("gridBlend","Grid")}
        {blendSelect("lensDistortionBlend","Lens Distortion")}
        {blendSelect("lensFlareBlend","Lens Flare")}
        {blendSelect("noiseBlend","Noise / Grain")}
        {blendSelect("outlineBlend","Outline")}
        {/* Pixelation r3pp wrapper has no blendFunction prop */}
        {blendSelect("scanlineBlend","Scanline")}
        {blendSelect("sepiaBlend","Sepia")}
        {blendSelect("smaaBlend","SMAA")}
        {blendSelect("ssaoBlend","SSAO")}
        {blendSelect("toneMappingBlend","Tone Mapping")}
        {blendSelect("brightnessContrastBlend","Brightness/Contrast")}
        {blendSelect("hueSaturationBlend","Hue/Saturation")}
        {blendSelect("colorAverageBlend","Color Average")}
        {blendSelect("colorDepthBlend","Color Depth")}
        {/* Vignette is a custom shader effect (no blendFunction prop) */}
        {blendSelect("lutBlend","LUT")}
        {blendSelect("dotScreenBlend","Dot Screen")}
        {blendSelect("asciiBlend","ASCII")}
        {blendSelect("tiltShiftBlend","TiltShift")}
        {blendSelect("tiltShift2Blend","TiltShift2")}
        {blendSelect("textureBlendFunction","Texture Overlay")}
      </details>
      <button onClick={wave}>Trigger Shock Wave at Stage Center</button>
    </fieldset>
  </div>;
}
