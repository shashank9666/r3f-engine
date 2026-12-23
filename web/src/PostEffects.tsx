
import { useFrame, useThree } from "@react-three/fiber";
import {
  ASCII,
  Autofocus,
  LensFlare,
  N8AO,
  Bloom,
  ColorAverage,
  ColorDepth,
  Depth,
  DotScreen,
  Glitch,
  GodRays,
  Grid,
  Halftone,
  HalftoneShape,
  Kuwahara,
  Linocut,
  Ramp,
  RampType,
  WaterEffect,
  LUT,
  Outline,
  Pixelation,
  Scanline,
  Sepia,
  SMAA,
  SelectiveBloom,
  Texture as TextureOverlay,
  TiltShift,
  TiltShift2,
  BrightnessContrast,
  ChromaticAberration,
  DepthOfField,
  EffectComposer,
  FXAA,
  HueSaturation,
  LensDistortion,
  Noise,
  Sharpness,
  SSAO,
  ToneMapping,
  DepthPicking,
  useDepthPicking,
  Vignette,
} from "@react-three/postprocessing";
import { memo, useEffect, useMemo, useRef, useState, type RefObject } from "react";
import { BokehEffect, BlendFunction, Effect, EffectAttribute, GlitchMode, LUT1DEffect, RealisticBokehEffect, SMAAPreset, ShockWaveEffect, ToneMappingMode, EdgeDetectionMode, PredicationMode, VignetteTechnique } from "postprocessing";
import { ACESFilmicToneMapping, NeutralToneMapping, NoToneMapping, HalfFloatType, type Texture, type Mesh, type Object3D, SRGBColorSpace, TextureLoader, Uniform, UnsignedByteType, Vector3 } from "three";
import type { Scene } from "./scene";
import type { PreviewLut } from "./PreviewLut";
import type { DepthPickingApi } from "@react-three/postprocessing";
import { CameraShutter } from "./CameraShutter";
import { useStaticTemporalPreview } from "./StaticTemporalPreview";
import { previewMsaa } from "./PreviewAntiAliasing";
import { ScreenReflection } from "./ScreenReflection";
import type { ReflectionTarget } from "./LocalReflection";
import { previewSun } from "./DreiEnvironment";

const vignetteShader =
  "uniform float intensity;\n" +
  "uniform float radius;\n" +
  "uniform float softness;\n" +
  "void mainImage(const in vec4 color, const in vec2 uv, out vec4 result) {\n" +
  "  float distanceFromCenter = length(uv * 2.0 - 1.0) * 0.70710678;\n" +
  "  float edge = smoothstep(radius, radius + softness, distanceFromCenter);\n" +
  "  result = vec4(color.rgb * (1.0 - edge * intensity), color.a);\n" +
  "}";

function SceneVignette({ intensity, radius, softness, blendMode }: { intensity: number; radius: number; softness: number; blendMode: BlendFunction }) {
  // The library's Vignette has two parameters; this composer effect maps all three native settings.
  const effect = useMemo(() => new Effect("SceneVignette", vignetteShader, {
    blendFunction: blendMode,
    uniforms: new Map([
      ["intensity", new Uniform(0)],
      ["radius", new Uniform(0.55)],
      ["softness", new Uniform(0.45)],
    ]),
  }), [blendMode]);
  useEffect(() => {
    effect.uniforms.get("intensity")!.value = intensity;
    effect.uniforms.get("radius")!.value = radius;
    effect.uniforms.get("softness")!.value = softness;
  }, [effect, intensity, radius, softness]);
  useEffect(() => () => effect.dispose(), [effect]);
  return <primitive object={effect} />;
}

export type ArtStyle = "off" | "halftone" | "linocut" | "kuwahara" | "ramp" | "water";
export const defaultsDetail = {
  aoRadius: 0.09, aoSamples: 12, aoBias: 0.015, n8Radius: 0.65, autofocusSmooth: 0.28,
  flareSize: 0.8, flareOpacity: 0.5, flareHalo: 0.8,
  bloomSmoothing: 0.2, bloomRadius: 0.85, bloomMipmapBlur: 1, bloomLevels: 8, bloomResolutionScale: 0.5,
  dofResolution: 0.5, raysSamples: 32, raysExposure: 0.34,
  raysDensity: 0.9, raysDecay: 0.93, raysWeight: 0.65, raysClampMax: 1, raysBlur: 1,
  fringingRadial: 0.15, sharpnessRadius: 1, scanDensity: 0.55,
  dotScale: 0.8, gridScale: 1.5, gridWidth: 0.08, asciiSize: 14,
  lutOpacity: 1, msaa: 2, styleOpacity: 0.8, halfShape: 1, halfRadius: 7,
  halfScatter: 0, linocutScale: 0.5, linocutNoise: 0,
  linocutRotation: 0, kuwaharaRadius: 3, kuwaharaSectors: 4,
  rampType: 0, rampStartY: 0, rampEndY: 1, rampBias: 0.5, rampGain: 0.5,
  waterFactor: 0.25,
  // extra post options
  noisePremultiply: 0,
  glitchDelayMin: 1.5, glitchDelayMax: 3.5, glitchDurationMin: 0.2, glitchDurationMax: 0.5,
  glitchStrengthMin: 0.1, glitchStrengthMax: 0.3, glitchColumns: 0.05, glitchRatio: 0.85,
  ssaoRings: 5, ssaoLuminanceInfluence: 0.3, ssaoDistanceThreshold: 0.65, ssaoDistanceFalloff: 0.1,
  ssaoRangeThreshold: 0.01, ssaoRangeFalloff: 0.005, ssaoIntensity: 1.8, ssaoWorldDistanceThreshold: 65,
  ssaoWorldDistanceFalloff: 20, ssaoWorldProximityThreshold: 1.4, ssaoWorldProximityFalloff: 1.1,
  ssaoMinRadiusScale: 0.1, ssaoFade: 0.01, ssaoDepthAwareUpsampling: 1,
  smaaPreset: 2,
  outlineEdgeStrength: 3, outlinePulseSpeed: 0, outlineXRay: 0, outlineResolutionScale: 0.75,
  tiltShiftFocusArea: 0.4, tiltShiftFeather: 0.3,
  tiltShift2Blur: 0, tiltShift2Taper: 0.5, tiltShift2StartX: 0.5, tiltShift2StartY: 0.0, tiltShift2EndX: 0.5, tiltShift2EndY: 1.0, tiltShift2Samples: 10,
  shockSpeed: 1.25, shockMaxRadius: 1.2, shockWaveSize: 0.16, shockAmplitude: 0.12,
  flareStarPoints: 6, flareStarBurst: 0, flareAnimated: 0, flareAnamorphic: 0, flareSecondaryGhosts: 1, flareAditionalStreaks: 0, flareGhostScale: 0.3, flareSpeed: 0.01,
  selectiveBloomIntensity: 1.65, selectiveBloomThreshold: 0.25, selectiveBloomSmoothing: 0.2, selectiveBloomIgnoreBackground: 1, selectiveBloomInverted: 0,
  bloomOpacity: 1, bloomWidth: 0, bloomHeight: 0,
  chromaOffsetX: 0.006, chromaOffsetY: 0.003,
  dofFocalLength: 0.02, dofBokehScale: 8, dofWidth: 0, dofHeight: 0,
  autofocusFocalLength: 0.02, autofocusBokehScale: 8, autofocusWidth: 0, autofocusHeight: 0, autofocusDebug: 0, autofocusMouse: 1,
  glitchMode: 1, glitchDtSize: 64,
  godRaysWidth: 0, godRaysHeight: 0,
  lensSkew: 0, lensPrincipalX: 0, lensPrincipalY: 0, lensFocalX: 1, lensFocalY: 1,
  flareColorGainR: 70, flareColorGainG: 70, flareColorGainB: 70,
  outlineVisibleR: 86, outlineVisibleG: 224, outlineVisibleB: 185, outlineHiddenR: 33, outlineHiddenG: 61, outlineHiddenB: 50, outlineKernelSize: 3,
  smaaEdgeDetectionMode: 2, smaaPredicationMode: 0,
  ssaoResolutionScale: 0.5,
  n8aoQuality: 1, n8aoHalfRes: 1, n8aoDepthAwareUpsampling: 1, n8aoAoSamples: 16, n8aoDenoiseSamples: 4, n8aoDenoiseRadius: 12, n8aoDistanceFalloff: 1, n8aoScreenSpaceRadius: 0,
  toneMappingAdaptive: 0, toneMappingResolution: 256, toneMappingMiddleGrey: 0.6, toneMappingMaxLuminance: 16, toneMappingAverageLuminance: 1, toneMappingAdaptationRate: 1,
  textureBlendFunction: 25,
  tiltShift2DirectionX: 0, tiltShift2DirectionY: 0,
  bloomBlend: 2, chromaBlend: 25, dofBlend: 25, glitchBlend: 25, godRaysBlend: 2, gridBlend: 25,
  // Outline emits black off-edge; SCREEN preserves the scene behind it.
  lensDistortionBlend: 25, lensFlareBlend: 2, noiseBlend: 31, outlineBlend: 30, pixelationBlend: 25,
  scanlineBlend: 23, sepiaBlend: 25, smaaBlend: 25, ssaoBlend: 23, toneMappingBlend: 25,
  brightnessContrastBlend: 25, hueSaturationBlend: 25, colorAverageBlend: 25, colorDepthBlend: 25,
  vignetteBlend: 25, lutBlend: 25, dotScreenBlend: 25, asciiBlend: 25, tiltShiftBlend: 25, tiltShift2Blend: 25,
  glitchChromaticAberrationOffsetX: 0, glitchChromaticAberrationOffsetY: 0, glitchActive: 1,
  gridLineWidth: 0, gridSizeWidth: 0, gridSizeHeight: 0,
  flareColorGainX: 70, flareColorGainY: 70, flareColorGainZ: 70, flareDirtTexture: "", flareScreenResX: 0, flareScreenResY: 0,
  outlinePatternUrl: "", outlinePatternScale: 60,
  depthPickingEnabled: 0, depthPickingX: 0.5, depthPickingY: 0.5,
  lutTetrahedral: 0,
  toneMapOperator: 0, toneMappingMinLuminance: 0.01, toneMappingOpacity: 1,
  composerMerge: 0, composerBuffer: 0, composerDepth: 1, composerStencil: 0,
  vignetteTechnique: 0,
  depthOpacity: 1, depthInverted: 0, depthBlend: 25,
  sharpnessBlend: 25, chromaRadial: 1, noiseOpacity: 1, asciiOpacity: 1, gridOpacity: 0.4,
  colorDepthOpacity: 1, colorAverageOpacity: 1, sepiaOpacity: 1,
  bloomKernelSize: 2, selectiveBloomRadius: 0.85, selectiveBloomMipmap: 1, selectiveBloomLevels: 6,
  selectiveBloomOpacity: 1, selectiveBloomBlend: 30, selectiveBloomResolution: 0.5,
  ssaoOpacity: 1, ssaoWidth: 0, ssaoHeight: 0, ssaoTint: "#000000", ssaoColor: 0,
  n8aoRenderMode: 0, n8aoColor: "#000000", n8aoIntensity: 2,
  dofOpacity: 1, autoFocusTargetX: 0, autoFocusTargetY: 1.1, autoFocusTargetZ: 0,
  outlineBlur: 1, outlineOpacity: 1, outlineWidth: 0, outlineHeight: 0,
  tiltShiftOffset: 0, tiltShiftRotation: 0, tiltShiftKernel: 2, tiltShiftResolution: 0.5, tiltShiftWidth: 0, tiltShiftHeight: 0,
  shockX: 0, shockY: 1.1, shockZ: 0, shockBlend: 25,
  halftoneBlend: 25, linocutBlend: 25, kuwaharaBlend: 25, rampBlend: 25, waterBlend: 25,
  rampStartX: 0.5, rampEndX: 0.501,
  overlayScaleX: 1, overlayScaleY: 1, overlayOffsetX: 0, overlayOffsetY: 0, overlayRotation: 0,
  glitchOpacity: 1, glitchMapUrl: "",
};
export type EffectDetail = typeof defaultsDetail;
export const blendModes = [
  "SKIP","SET","ADD","ALPHA","AVERAGE","COLOR","COLOR_BURN","COLOR_DODGE","DARKEN","DIFFERENCE","DIVIDE","DST","EXCLUSION","HARD_LIGHT","HARD_MIX","HUE","INVERT","INVERT_RGB","LIGHTEN","LINEAR_BURN","LINEAR_DODGE","LINEAR_LIGHT","LUMINOSITY","MULTIPLY","NEGATION","NORMAL","OVERLAY","PIN_LIGHT","REFLECT","SATURATION","SCREEN","SOFT_LIGHT","SRC","SUBTRACT","VIVID_LIGHT"
] as const;
export function blend(n: number): BlendFunction {
  const name = blendModes[Math.max(0, Math.min(blendModes.length - 1, Math.round(n)))] as keyof typeof BlendFunction;
  return (BlendFunction[name] ?? BlendFunction.NORMAL) as BlendFunction;
}
const glitchModes = [GlitchMode.DISABLED, GlitchMode.SPORADIC, GlitchMode.CONSTANT_MILD, GlitchMode.CONSTANT_WILD];
const edgeModes = [EdgeDetectionMode.DEPTH, EdgeDetectionMode.LUMA, EdgeDetectionMode.COLOR];
const predModes = [PredicationMode.DISABLED, PredicationMode.DEPTH, PredicationMode.CUSTOM];
export type BrowserEffects = {
  ascii: boolean; grid: boolean; glitch: boolean; smaa: boolean; staticTemporal?: boolean;
  bokeh: "off" | "simple" | "realistic"; outline: boolean;
  godRays: boolean; selectiveBloom: boolean; overlayOpacity: number;
  style?: ArtStyle; detail?: Partial<EffectDetail>;
  aoMode?: "ssao" | "n8ao"; autofocus?: boolean; lensFlare?: boolean; probeRequest?:number;
};
export const defaultBrowserEffects: BrowserEffects = {
  ascii: false, grid: false, glitch: false, smaa: false, bokeh: "off", style: "off", outline: false,
  godRays: false, selectiveBloom: false, overlayOpacity: 0.45,
};

function CurveLut({ texture, opacity, blendMode }: { texture: Texture; opacity: number; blendMode: BlendFunction }) {
  const effect = useMemo(() => new LUT1DEffect(texture, {blendFunction:blendMode}), [texture,blendMode]);
  useEffect(() => { effect.blendMode.opacity.value = opacity; }, [effect, opacity]);
  useEffect(() => () => effect.dispose(), [effect]);
  return <primitive object={effect} />;
}

export const toneOperators = [
  ["Scene default", null], ["Linear", ToneMappingMode.LINEAR], ["Reinhard", ToneMappingMode.REINHARD],
  ["Reinhard 2", ToneMappingMode.REINHARD2], ["Reinhard 2 Adaptive", ToneMappingMode.REINHARD2_ADAPTIVE],
  ["Uncharted 2", ToneMappingMode.UNCHARTED2], ["Cineon", ToneMappingMode.CINEON],
  ["ACES Filmic", ToneMappingMode.ACES_FILMIC], ["AgX", ToneMappingMode.AGX], ["Neutral", ToneMappingMode.NEUTRAL],
] as const;

/** The compositor disables Three's material tone mapper, including its EV
 * multiplier. Apply exposure to the linear scene before the tone effect. */
function ComposerExposure({ev}:{ev:number}) {
  const effect=useMemo(()=>new Effect("SceneExposure", `
    uniform float exposureGain;
    void mainImage(const in vec4 inputColor, const in vec2 uv, out vec4 outputColor) {
      outputColor = vec4(inputColor.rgb * exposureGain, inputColor.a);
    }`, {blendFunction:BlendFunction.SET,uniforms:new Map([["exposureGain",new Uniform(1)]])}),[]);
  useEffect(()=>{effect.uniforms.get("exposureGain")!.value=2**ev;},[effect,ev]);
  useEffect(()=>()=>effect.dispose(),[effect]);
  return <primitive object={effect} />;
}

/** A depth probe is a diagnostic, not a color effect. Keep its result out
 * of the GL canvas so it does not appear in exported video. */
function SceneDepthProbe({x,y,request}:{x:number;y:number;request:number}) {
  const pass=useRef<DepthPickingApi>(null);
  const pick=useDepthPicking(pass);
  useEffect(()=>{
    if(!request)return;
    let active=true;
    const timer=requestAnimationFrame(()=>{
      void pick(2*x-1,1-2*y).then(point=>{
        if(active) window.dispatchEvent(new CustomEvent("studio-depth-probe", {
          detail:point ? {point:point.toArray()} : {point:null}
        }));
      }).catch(()=>{
        if(active) window.dispatchEvent(new CustomEvent("studio-depth-probe",{detail:{point:null}}));
      });
    });
    return ()=>{active=false;cancelAnimationFrame(timer);};
  },[x,y,request,pick]);
  return <DepthPicking ref={pass} />;
}

function SceneTextureOverlay({source,opacity,blendMode,sx,sy,ox,oy,rotation}:{
  source:Texture;opacity:number;blendMode:BlendFunction;sx:number;sy:number;ox:number;oy:number;rotation:number;
}) {
  const texture=useMemo(()=>{const clone=source.clone();clone.needsUpdate=true;return clone;},[source]);
  useEffect(()=>{
    texture.repeat.set(sx,sy);texture.offset.set(ox,oy);texture.center.set(.5,.5);
    texture.rotation=rotation*Math.PI/180;texture.updateMatrix();
  },[texture,sx,sy,ox,oy,rotation]);
  useEffect(()=>()=>texture.dispose(),[texture]);
  return <TextureOverlay texture={texture} opacity={opacity} blendFunction={blendMode} />;
}

function Gamma({ value }: { value: number }) {
  // Current Three shaders no longer export the legacy LinearToGamma helper
  // referenced by pmndrs' GammaCorrectionEffect. Preserve RGB curve and alpha.
  const effect = useMemo(() => new Effect("PreviewGamma", `
    uniform float gammaValue;
    void mainImage(const in vec4 color, const in vec2 uv, out vec4 result) {
      result = vec4(pow(max(color.rgb, vec3(0.0)), vec3(1.0 / gammaValue)), color.a);
    }
  `, { blendFunction: BlendFunction.NORMAL, uniforms: new Map([["gammaValue", new Uniform(1)]]) }), []);
  useEffect(() => { effect.uniforms.get("gammaValue")!.value = value; }, [effect, value]);
  useEffect(() => () => effect.dispose(), [effect]);
  return <primitive object={effect} />;
}

class CompatibleRealisticBokeh extends RealisticBokehEffect {
  constructor(focus: number) {
    super({ focus, focalLength: 50, fStop: 1.4, maxBlur: 0.8 });
    // The upstream shader calls a legacy Three luminance helper without
    // declaring it. Use linear Rec.709 luminance explicitly.
    this.setFragmentShader(this.getFragmentShader()
      .replace("linearToRelativeLuminance(c)", "dot(c, vec3(0.2126, 0.7152, 0.0722))"));
  }
}

function AdditionalBokeh({ mode, focus }: { mode: BrowserEffects["bokeh"]; focus: number }) {
  const effect = useMemo(() => mode === "simple"
    ? new BokehEffect({ focus: 0.992, dof: 0.001, aperture: 0.03, maxBlur: 0.6 })
    : new CompatibleRealisticBokeh(focus), [mode, focus]);
  useEffect(() => () => effect.dispose(), [effect]);
  return <primitive object={effect} />;
}

function useUrlTexture(url?: string) {
  const [loaded, setLoaded] = useState<{url:string;texture:Texture} | null>(null);
  useEffect(() => {
    if (!url) { setLoaded(null); return; }
    let alive = true;
    const loader = new TextureLoader();
    const texture=loader.load(url, (t) => { if (alive) { t.colorSpace = SRGBColorSpace; setLoaded({url,texture:t}); } }, undefined, () => { if (alive) setLoaded(null); });
    return () => { alive = false; texture.dispose(); };
  }, [url]);
  return loaded?.url===url ? loaded?.texture ?? null : null;
}

function Wave({ pulse, speed, maxRadius, waveSize, amplitude,x,y,z,blendMode }: { pulse: number; speed: number; maxRadius: number; waveSize: number; amplitude: number;x:number;y:number;z:number;blendMode:BlendFunction }) {
  const camera = useThree((state) => state.camera);
  const effect = useMemo(() => new ShockWaveEffect(camera, new Vector3(x,y,z), {
    speed, maxRadius, waveSize, amplitude,
  }), [camera, speed, maxRadius, waveSize, amplitude,x,y,z]);
  useEffect(()=>{effect.blendMode.blendFunction=blendMode;},[effect,blendMode]);
  useEffect(() => { if (pulse) effect.explode(); }, [pulse, effect]);
  useEffect(() => () => effect.dispose(), [effect]);
  return <primitive object={effect} />;
}

function DepthEdges({ opacity }: { opacity: number }) {
  const effect = useMemo(() => new Effect("R3FDepthEdges", `
    void mainImage(const in vec4 color, const in vec2 uv, const in float depth, out vec4 result) {
      float d = max(abs(depth - readDepth(clamp(uv + vec2(texelSize.x, 0.0), 0.0, 1.0))),
                    abs(depth - readDepth(clamp(uv + vec2(0.0, texelSize.y), 0.0, 1.0))));
      float edge = smoothstep(0.00018, 0.0016, d);
      result = vec4(color.rgb * (1.0 - edge * 0.85), color.a);
    }
  `, { attributes: EffectAttribute.DEPTH, blendFunction: BlendFunction.NORMAL }), []);
  useEffect(() => { effect.blendMode.opacity.value = opacity; }, [effect, opacity]);
  useEffect(() => () => effect.dispose(), [effect]);
  return <primitive object={effect} />;
}

// The priority-2 orientation gizmo suppresses Fiber's implicit scene render.
// Keep one explicit base pass when the composer is absent or still loading.
export function DirectSceneRender({ lighting }: { lighting?: Scene["lighting"] }) {
  const toneMapping = lighting?.tone_mapping === "aces" ? ACESFilmicToneMapping
    : lighting?.tone_mapping === "neutral" ? NeutralToneMapping : NoToneMapping;
  useFrame(({ gl, scene, camera }) => {
    const { autoClear, toneMapping: previousTone, toneMappingExposure, outputColorSpace } = gl;
    gl.autoClear = true;
    gl.toneMapping = toneMapping;
    gl.toneMappingExposure = 2 ** (lighting?.exposure_ev ?? 0);
    gl.outputColorSpace = SRGBColorSpace;
    try {
      gl.render(scene, camera);
    } finally {
      gl.autoClear = autoClear;
      gl.toneMapping = previousTone;
      gl.toneMappingExposure = toneMappingExposure;
      gl.outputColorSpace = outputColorSpace;
    }
  }, 1);
  return null;
}

export const ScenePostEffects = memo(function ScenePostEffects({ lighting, browser = defaultBrowserEffects, lut, overlay, sun, lights, hasSelection, pulse = 0, displayTone = !!lighting, screenReflection, temporalScene }: {
  lighting: Scene["lighting"]; browser?: BrowserEffects; lut?: PreviewLut | null; pulse?: number; displayTone?: boolean;
  overlay?: Texture | null; sun?: Mesh | null; lights?: RefObject<Object3D | null>[]; hasSelection?: boolean; screenReflection?: ReflectionTarget | null; temporalScene?: object;
}) {
  const gl = useThree((state) => state.gl);
  const flare = useMemo(() => {
    const direction = previewSun(lighting);
    return direction.y > 0 ? direction.multiplyScalar(60) : null;
  }, [lighting?.sun_azimuth, lighting?.sun_elevation]);
  const bypass = lighting?.post?.enabled === false;
  const settings = bypass ? undefined : lighting?.post;
  if (bypass) { browser = defaultBrowserEffects; lut = null; overlay = null; pulse = 0; }
  const detail = { ...defaultsDetail, ...browser.detail };
  const lensDirt = useUrlTexture((detail.flareDirtTexture as string) || undefined);
  const outlinePattern = useUrlTexture((detail.outlinePatternUrl as string) || undefined);
  const glitchMap = useUrlTexture(detail.glitchMapUrl || undefined);
  const depthAvailable = "drawBuffers" in gl.getContext();
  const hdrAvailable = depthAvailable && gl.extensions.has("EXT_color_buffer_float");
  const ao = hdrAvailable ? (settings?.ambient_occlusion ?? 0) : 0;
  const standardAO = ao > 0 && browser.aoMode !== "n8ao";
  const dof = hdrAvailable ? (settings?.dof_strength ?? 0) : 0;
  const bloom = hdrAvailable ? (settings?.bloom_intensity ?? 0) : 0;
  const cameraBlur = depthAvailable ? (settings?.motion_blur ?? 0) : 0;
  const grain = settings?.film_grain ?? 0;
  const fringing = settings?.chromatic_aberration ?? 0;
  const sharpen = settings?.sharpen ?? 0;
  const distortion = (settings?.lens_distortion ?? 0) * 0.12;
  const spatialSmaa = browser.smaa || !!browser.staticTemporal;
  const fxaa = (settings?.fxaa ?? false) && !spatialSmaa;
  const msaa = previewMsaa({ hdr:hdrAvailable, bypass, fxaa, smaa:spatialSmaa,
    maxSamples:gl.capabilities.maxSamples, samples:detail.msaa, explicit:browser.detail?.msaa !== undefined });
  const grayscale = settings?.grayscale ?? 0;
  const sepia = settings?.sepia ?? 0;
  const gamma = settings?.gamma ?? 1;
  const bits = settings?.color_depth ?? 8;
  const pixels = settings?.pixelation ?? 0;
  const scans = settings?.scanlines ?? 0;
  const dots = settings?.dot_screen ?? 0;
  const tilt = settings?.tilt_shift ?? 0;
  const depth = depthAvailable ? settings?.depth_debug ?? 0 : 0;
  const edges = depthAvailable ? settings?.depth_outline ?? 0 : 0;
  const vignette = settings?.vignette_intensity ?? 0;
  const saturation = (settings?.saturation ?? 1) - 1;
  const contrast = (settings?.contrast ?? 1) - 1;
  const hue = (settings?.hue_shift_deg ?? 0) * Math.PI / 180;
  const brightness = settings?.brightness ?? 0;
  const defaultToneMode = lighting?.tone_mapping === "aces"
    ? ToneMappingMode.ACES_FILMIC
    : lighting?.tone_mapping === "neutral"
      ? ToneMappingMode.NEUTRAL
      : ToneMappingMode.LINEAR;
  const overrideTone=toneOperators[Math.max(0,Math.min(toneOperators.length-1,Math.round(detail.toneMapOperator)))][1];
  const toneMode=overrideTone ?? (detail.toneMappingAdaptive ? ToneMappingMode.REINHARD2_ADAPTIVE : defaultToneMode);
  const useTone=displayTone||overrideTone!==null||!!detail.toneMappingAdaptive;
  const ev=lighting?.exposure_ev??0;
  const mergeMode=(["auto","all","none"] as const)[Math.max(0,Math.min(2,Math.round(detail.composerMerge)))];
  const framebuffer=hdrAvailable && detail.composerBuffer!==1 ? HalfFloatType : UnsignedByteType;
  const n8RenderMode=Math.max(0,Math.min(4,Math.round(detail.n8aoRenderMode))) as 0|1|2|3|4;

  const dofOptions = {
    worldFocusDistance: settings?.focus_distance ?? 20,
    worldFocusRange: settings?.focus_range ?? 4,
    blendFunction:blend(detail.dofBlend), opacity:detail.dofOpacity,
    focalLength: detail.dofFocalLength,
    bokehScale: detail.dofBokehScale * dof,
    resolutionScale: detail.dofResolution,
    width: detail.dofWidth || undefined,
    height: detail.dofHeight || undefined,
  };

  const temporal = useStaticTemporalPreview(!!browser.staticTemporal && !!temporalScene && hdrAvailable
    && !ao && !cameraBlur && !dof && !depth && !edges && !detail.depthPickingEnabled && !browser.lensFlare
    && !browser.godRays && !browser.outline && !browser.selectiveBloom && browser.bokeh === "off" && !screenReflection,
    temporalScene, framebuffer);
  const anyFx = msaa.activateComposer || !!screenReflection || cameraBlur > 0 || ao > 0 || (depthAvailable && browser.bokeh !== "off")
    || dof > 0 || bloom > 0 || (browser.godRays && sun && hdrAvailable)
    || (browser.lensFlare && flare && depthAvailable)
    || (browser.selectiveBloom && hasSelection && hdrAvailable) || browser.outline
    || bits < 8 || pixels > 1 || scans > 0 || dots > 0 || tilt > 0 || depth > 0 || edges > 0
    || sharpen > 0 || distortion !== 0 || fringing > 0 || saturation !== 0 || contrast !== 0
    || brightness !== 0 || grain > 0 || hue !== 0 || grayscale > 0 || sepia > 0 || vignette > 0
    || lut?.kind === "curve" || (lut?.kind === "cube" && hdrAvailable)
    || (overlay && browser.overlayOpacity > 0) || gamma !== 1 || fxaa || spatialSmaa
    || browser.ascii || browser.glitch || browser.grid || (detail.styleOpacity > 0 && (browser.style ?? "off") !== "off")
    || pulse > 0 || detail.tiltShift2Blur > 0.001 || detail.depthPickingEnabled > 0
    || overrideTone!==null || !!detail.toneMappingAdaptive || detail.composerBuffer!==0 || detail.composerStencil!==0 || detail.composerMerge!==0;
  if (!anyFx) return <DirectSceneRender lighting={lighting} />;

  return (
    <EffectComposer
      key={standardAO ? "with-normal-pass" : "without-normal-pass"}
      renderPass={temporal.renderPass}
      frameBufferType={framebuffer} mergeMode={mergeMode} depthBuffer={!!detail.composerDepth} stencilBuffer={!!detail.composerStencil}
      multisampling={msaa.sampleCount}
      enableNormalPass={standardAO}
      resolutionScale={standardAO ? detail.ssaoResolutionScale : undefined}
      renderPriority={1}
    >
      {temporal.resolve && <primitive object={temporal.resolve} dispose={null} />}
      {screenReflection && <ScreenReflection target={screenReflection} />}
      {cameraBlur > 0 && <CameraShutter strength={cameraBlur} />}
      {standardAO && (
        <SSAO blendFunction={blend(detail.ssaoBlend)} opacity={detail.ssaoOpacity} color={detail.ssaoColor?detail.ssaoTint:null}
          resolutionScale={detail.ssaoResolutionScale} resolutionX={detail.ssaoWidth||undefined} resolutionY={detail.ssaoHeight||undefined} samples={detail.aoSamples} rings={detail.ssaoRings} radius={detail.aoRadius} intensity={detail.ssaoIntensity * ao} bias={detail.aoBias}
          luminanceInfluence={detail.ssaoLuminanceInfluence} distanceThreshold={detail.ssaoDistanceThreshold} distanceFalloff={detail.ssaoDistanceFalloff}
          rangeThreshold={detail.ssaoRangeThreshold} rangeFalloff={detail.ssaoRangeFalloff}
          worldDistanceThreshold={detail.ssaoWorldDistanceThreshold} worldDistanceFalloff={detail.ssaoWorldDistanceFalloff}
          worldProximityThreshold={detail.ssaoWorldProximityThreshold} worldProximityFalloff={detail.ssaoWorldProximityFalloff}
          minRadiusScale={detail.ssaoMinRadiusScale} fade={detail.ssaoFade} depthAwareUpsampling={!!detail.ssaoDepthAwareUpsampling} />
      )}
      {ao > 0 && !standardAO && <N8AO halfRes={!!detail.n8aoHalfRes} depthAwareUpsampling={!!detail.n8aoDepthAwareUpsampling} quality={["low","medium","high","ultra","performance"][Math.max(0,Math.min(4,Math.round(detail.n8aoQuality)))] as any}
        aoRadius={detail.n8Radius} distanceFalloff={detail.n8aoDistanceFalloff} intensity={detail.n8aoIntensity * ao} color={detail.n8aoColor} renderMode={n8RenderMode} aoSamples={detail.n8aoAoSamples} denoiseSamples={detail.n8aoDenoiseSamples} denoiseRadius={detail.n8aoDenoiseRadius} screenSpaceRadius={!!detail.n8aoScreenSpaceRadius as any} />}
      {browser.bokeh !== "off" && depthAvailable && <AdditionalBokeh mode={browser.bokeh} focus={settings?.focus_distance ?? 20} />}
      {dof > 0 && browser.bokeh === "off" && (
        browser.autofocus ? <Autofocus {...dofOptions} mouse={!!detail.autofocusMouse} debug={detail.autofocusDebug || undefined} target={[detail.autoFocusTargetX,detail.autoFocusTargetY,detail.autoFocusTargetZ]} focalLength={detail.autofocusFocalLength} bokehScale={detail.autofocusBokehScale * dof} width={detail.autofocusWidth || undefined} height={detail.autofocusHeight || undefined} smoothTime={detail.autofocusSmooth} />
          : <DepthOfField {...dofOptions} />
      )}
      {bloom > 0 && (
        <Bloom intensity={bloom} luminanceThreshold={settings?.bloom_threshold ?? 1}
          luminanceSmoothing={detail.bloomSmoothing} radius={detail.bloomRadius} mipmapBlur={!!detail.bloomMipmapBlur}
          levels={detail.bloomLevels} kernelSize={detail.bloomKernelSize} resolutionScale={detail.bloomResolutionScale}
          resolutionX={detail.bloomWidth || undefined} resolutionY={detail.bloomHeight || undefined} opacity={detail.bloomOpacity} blendFunction={blend(detail.bloomBlend)} />
      )}
      {browser.godRays && sun && hdrAvailable && <GodRays sun={sun} samples={detail.raysSamples} resolutionScale={0.5}
        density={detail.raysDensity} decay={detail.raysDecay} weight={detail.raysWeight} exposure={detail.raysExposure}
        clampMax={detail.raysClampMax} blur={!!detail.raysBlur} width={detail.godRaysWidth || undefined} height={detail.godRaysHeight || undefined} blendFunction={blend(detail.godRaysBlend)} />}
      {browser.lensFlare && flare && depthAvailable && <LensFlare lensPosition={flare}
        flareSize={detail.flareSize} opacity={detail.flareOpacity} haloScale={detail.flareHalo}
        starPoints={detail.flareStarPoints} starBurst={!!detail.flareStarBurst} animated={!!detail.flareAnimated}
        anamorphic={!!detail.flareAnamorphic} secondaryGhosts={!!detail.flareSecondaryGhosts}
        aditionalStreaks={!!detail.flareAditionalStreaks} ghostScale={detail.flareGhostScale} flareSpeed={detail.flareSpeed}
        colorGain={[detail.flareColorGainX, detail.flareColorGainY, detail.flareColorGainZ] as any}
        lensDirtTexture={lensDirt ?? undefined}
        screenRes={(detail.flareScreenResX>0 && detail.flareScreenResY>0) ? [detail.flareScreenResX, detail.flareScreenResY] as any : undefined}
        blendFunction={blend(detail.lensFlareBlend)} />}
      {browser.selectiveBloom && hasSelection && hdrAvailable && <SelectiveBloom lights={lights}
        intensity={detail.selectiveBloomIntensity} luminanceThreshold={detail.selectiveBloomThreshold} luminanceSmoothing={detail.selectiveBloomSmoothing}
        ignoreBackground={!!detail.selectiveBloomIgnoreBackground} inverted={!!detail.selectiveBloomInverted}
        mipmapBlur={!!detail.selectiveBloomMipmap} radius={detail.selectiveBloomRadius} levels={detail.selectiveBloomLevels}
        resolutionScale={detail.selectiveBloomResolution} blendFunction={blend(detail.selectiveBloomBlend)} opacity={detail.selectiveBloomOpacity} />}
      {/* With effects enabled the composer owns tone mapping; keep it on the main chain
          so the terminal pass performs the display color conversion exactly once. */}
      {ev!==0 && <ComposerExposure ev={ev} />}
      {useTone && <ToneMapping mode={toneMode} resolution={2**Math.round(Math.log2(detail.toneMappingResolution))}
        middleGrey={detail.toneMappingMiddleGrey} whitePoint={detail.toneMappingMaxLuminance} minLuminance={detail.toneMappingMinLuminance}
        averageLuminance={detail.toneMappingAverageLuminance} adaptationRate={detail.toneMappingAdaptationRate}
        opacity={detail.toneMappingOpacity} blendFunction={blend(detail.toneMappingBlend)} />}
      {(saturation !== 0 || hue !== 0) && <HueSaturation saturation={saturation} hue={hue} blendFunction={blend(detail.hueSaturationBlend)} />}
      {(contrast !== 0 || brightness !== 0) && <BrightnessContrast contrast={contrast} brightness={brightness} blendFunction={blend(detail.brightnessContrastBlend)} />}
      {vignette > 0 && (detail.vignetteTechnique===0
        ? <SceneVignette intensity={vignette} radius={settings?.vignette_radius ?? 0.55}
          softness={settings?.vignette_softness ?? 0.45} blendMode={blend(detail.vignetteBlend)} />
        : <Vignette technique={detail.vignetteTechnique===2?VignetteTechnique.ESKIL:VignetteTechnique.DEFAULT}
          offset={settings?.vignette_radius??0.55} darkness={vignette} blendFunction={blend(detail.vignetteBlend)} />)}
      {distortion !== 0 && <LensDistortion distortion={[distortion, distortion]} skew={detail.lensSkew} principalPoint={[detail.lensPrincipalX, detail.lensPrincipalY] as any} focalLength={[detail.lensFocalX, detail.lensFocalY] as any} blendFunction={blend(detail.lensDistortionBlend)} />}
      {fringing > 0 && <ChromaticAberration offset={[detail.chromaOffsetX * (fringing || 1), detail.chromaOffsetY * (fringing || 1)] as any} radialModulation={!!detail.chromaRadial} modulationOffset={detail.fringingRadial} blendFunction={blend(detail.chromaBlend)} />}
      {sharpen > 0 && <Sharpness sharpness={sharpen} radius={detail.sharpnessRadius} blendFunction={blend(detail.sharpnessBlend)} />}
      {tilt > 0 && <TiltShift opacity={tilt} focusArea={detail.tiltShiftFocusArea} feather={detail.tiltShiftFeather} offset={detail.tiltShiftOffset} rotation={detail.tiltShiftRotation*Math.PI/180}
        kernelSize={detail.tiltShiftKernel} resolutionScale={detail.tiltShiftResolution} resolutionX={detail.tiltShiftWidth||undefined} resolutionY={detail.tiltShiftHeight||undefined} blendFunction={blend(detail.tiltShiftBlend)} />}
      {grayscale > 0 && <ColorAverage opacity={grayscale*detail.colorAverageOpacity} blendFunction={blend(detail.colorAverageBlend)} />}
      {sepia > 0 && <Sepia opacity={sepia*detail.sepiaOpacity} blendFunction={blend(detail.sepiaBlend)} />}
      {gamma !== 1 && <Gamma value={gamma} />}
      {bits < 8 && <ColorDepth bits={bits * 4} opacity={detail.colorDepthOpacity} blendFunction={blend(detail.colorDepthBlend)} />}
      {lut?.kind === "cube" && hdrAvailable && <LUT lut={lut.texture} opacity={detail.lutOpacity} tetrahedralInterpolation={!!detail.lutTetrahedral} blendFunction={blend(detail.lutBlend)} />}
      {lut?.kind === "curve" && <CurveLut texture={lut.texture} opacity={detail.lutOpacity} blendMode={blend(detail.lutBlend)} />}
      {edges > 0 && <DepthEdges opacity={edges} />}
      {browser.outline && <Outline visibleEdgeColor={(Math.round(detail.outlineVisibleR)<<16)|(Math.round(detail.outlineVisibleG)<<8)|Math.round(detail.outlineVisibleB)} hiddenEdgeColor={(Math.round(detail.outlineHiddenR)<<16)|(Math.round(detail.outlineHiddenG)<<8)|Math.round(detail.outlineHiddenB)}
        edgeStrength={detail.outlineEdgeStrength} pulseSpeed={detail.outlinePulseSpeed} blur={!!detail.outlineBlur} xRay={!!detail.outlineXRay} opacity={detail.outlineOpacity} width={detail.outlineWidth||undefined} height={detail.outlineHeight||undefined} resolutionScale={detail.outlineResolutionScale} kernelSize={detail.outlineKernelSize as any} patternTexture={outlinePattern ?? undefined} patternScale={detail.outlinePatternScale} blendFunction={blend(detail.outlineBlend)} />}
      {depth > 0 && <Depth opacity={depth*detail.depthOpacity} inverted={!!detail.depthInverted} blendFunction={blend(detail.depthBlend)} />}
      {overlay && browser.overlayOpacity > 0 && <SceneTextureOverlay source={overlay} opacity={browser.overlayOpacity}
        blendMode={blend(detail.textureBlendFunction)} sx={detail.overlayScaleX} sy={detail.overlayScaleY}
        ox={detail.overlayOffsetX} oy={detail.overlayOffsetY} rotation={detail.overlayRotation} />}
      {pixels > 1 && <Pixelation granularity={pixels} />}
      {scans > 0 && <Scanline opacity={scans} density={detail.scanDensity} blendFunction={blend(detail.scanlineBlend)} />}
      {dots > 0 && <DotScreen opacity={dots} scale={detail.dotScale} blendFunction={blend(detail.dotScreenBlend)} />}
      {browser.grid && <Grid scale={detail.gridScale} lineWidth={detail.gridLineWidth || detail.gridWidth} opacity={detail.gridOpacity} size={(detail.gridSizeWidth > 0 && detail.gridSizeHeight > 0) ? { width: detail.gridSizeWidth, height: detail.gridSizeHeight } : undefined} blendFunction={blend(detail.gridBlend)} />}
      {browser.glitch && <Glitch active={!!detail.glitchActive} mode={glitchModes[Math.max(0, Math.min(glitchModes.length-1, Math.round(detail.glitchMode)))] ?? GlitchMode.SPORADIC}
        delay={[detail.glitchDelayMin, detail.glitchDelayMax] as any}
        duration={[detail.glitchDurationMin, detail.glitchDurationMax] as any}
        strength={[detail.glitchStrengthMin, detail.glitchStrengthMax] as any}
        dtSize={Math.round(detail.glitchDtSize)} opacity={detail.glitchOpacity} columns={detail.glitchColumns} ratio={detail.glitchRatio} perturbationMap={glitchMap||undefined}
        chromaticAberrationOffset={[detail.glitchChromaticAberrationOffsetX, detail.glitchChromaticAberrationOffsetY] as any}
        blendFunction={blend(detail.glitchBlend)} />}
      {browser.ascii && <ASCII cellSize={detail.asciiSize} opacity={detail.asciiOpacity} blendFunction={blend(detail.asciiBlend)} />}
      {detail.styleOpacity > 0 && browser.style === "halftone" && <Halftone
        opacity={detail.styleOpacity} blendFunction={blend(detail.halftoneBlend)} shape={detail.halfShape as HalftoneShape}
        radius={detail.halfRadius} scatter={detail.halfScatter} />}
      {detail.styleOpacity > 0 && browser.style === "linocut" && <Linocut
        opacity={detail.styleOpacity} blendFunction={blend(detail.linocutBlend)} scale={detail.linocutScale}
        noiseScale={detail.linocutNoise} rotation={detail.linocutRotation * Math.PI / 180} />}
      {detail.styleOpacity > 0 && browser.style === "kuwahara" && <Kuwahara
        opacity={detail.styleOpacity} blendFunction={blend(detail.kuwaharaBlend)} radius={detail.kuwaharaRadius} sectorCount={detail.kuwaharaSectors} />}
      {detail.styleOpacity > 0 && browser.style === "ramp" && <Ramp
        opacity={detail.styleOpacity} blendFunction={blend(detail.rampBlend)} rampType={detail.rampType as RampType}
        rampStart={[detail.rampStartX, detail.rampStartY]} rampEnd={[detail.rampEndX, detail.rampEndY]}
        rampBias={detail.rampBias} rampGain={detail.rampGain} />}
      {detail.styleOpacity > 0 && browser.style === "water" && <WaterEffect
        opacity={detail.styleOpacity} blendFunction={blend(detail.waterBlend)} factor={detail.waterFactor} />}
      {pulse > 0 && <Wave pulse={pulse} speed={detail.shockSpeed} maxRadius={detail.shockMaxRadius} waveSize={detail.shockWaveSize} amplitude={detail.shockAmplitude} x={detail.shockX} y={detail.shockY} z={detail.shockZ} blendMode={blend(detail.shockBlend)} />}
      {spatialSmaa && <SMAA preset={([SMAAPreset.LOW,SMAAPreset.MEDIUM,SMAAPreset.HIGH,SMAAPreset.ULTRA] as const)[Math.max(0,Math.min(3,Math.round(detail.smaaPreset)))] ?? SMAAPreset.HIGH} edgeDetectionMode={edgeModes[Math.max(0,Math.min(edgeModes.length-1,Math.round(detail.smaaEdgeDetectionMode)))] as any} predicationMode={predModes[Math.max(0,Math.min(predModes.length-1,Math.round(detail.smaaPredicationMode)))] as any} blendFunction={blend(detail.smaaBlend)} />}
      {fxaa && <FXAA />}
      {detail.tiltShift2Blur > 0.001 && <TiltShift2 blur={detail.tiltShift2Blur} taper={detail.tiltShift2Taper} start={[detail.tiltShift2StartX, detail.tiltShift2StartY] as any} end={[detail.tiltShift2EndX, detail.tiltShift2EndY] as any} samples={Math.round(detail.tiltShift2Samples)} direction={[detail.tiltShift2DirectionX, detail.tiltShift2DirectionY] as any} blendFunction={blend(detail.tiltShift2Blend)} />}
      {detail.depthPickingEnabled > 0 && <SceneDepthProbe x={detail.depthPickingX} y={detail.depthPickingY} request={browser.probeRequest??0} />}
      {grain > 0 && <Noise premultiply={!!detail.noisePremultiply} blendFunction={blend(detail.noiseBlend)} opacity={0.4 * grain * detail.noiseOpacity} />}
    </EffectComposer>
  );
});
