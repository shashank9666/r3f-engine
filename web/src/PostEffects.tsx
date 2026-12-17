
import { useThree } from "@react-three/fiber";
import {
  ASCII,
  Bloom,
  ColorAverage,
  ColorDepth,
  Depth,
  DotScreen,
  Glitch,
  GodRays,
  Grid,
  LUT,
  Outline,
  Pixelation,
  Scanline,
  Sepia,
  SMAA,
  SelectiveBloom,
  Texture as TextureOverlay,
  TiltShift,
  BrightnessContrast,
  ChromaticAberration,
  DepthOfField,
  EffectComposer,
  EffectGroup,
  FXAA,
  HueSaturation,
  LensDistortion,
  Noise,
  Sharpness,
  SSAO,
  ToneMapping,
} from "@react-three/postprocessing";
import { useEffect, useMemo, type RefObject } from "react";
import { BokehEffect, BlendFunction, Effect, EffectAttribute, GlitchMode, LUT1DEffect, RealisticBokehEffect, SMAAPreset, ShockWaveEffect, ToneMappingMode } from "postprocessing";
import { HalfFloatType, type Texture, type Mesh, type Object3D, Uniform, UnsignedByteType, Vector3 } from "three";
import type { Scene } from "./scene";
import type { PreviewLut } from "./PreviewLut";

const vignetteShader =
  "uniform float intensity;\n" +
  "uniform float radius;\n" +
  "uniform float softness;\n" +
  "void mainImage(const in vec4 color, const in vec2 uv, out vec4 result) {\n" +
  "  float distanceFromCenter = length(uv * 2.0 - 1.0) * 0.70710678;\n" +
  "  float edge = smoothstep(radius, radius + softness, distanceFromCenter);\n" +
  "  result = vec4(color.rgb * (1.0 - edge * intensity), color.a);\n" +
  "}";

function SceneVignette({ intensity, radius, softness }: { intensity: number; radius: number; softness: number }) {
  // The library's Vignette has two parameters; this composer effect maps all three native settings.
  const effect = useMemo(() => new Effect("SceneVignette", vignetteShader, {
    blendFunction: BlendFunction.NORMAL,
    uniforms: new Map([
      ["intensity", new Uniform(0)],
      ["radius", new Uniform(0.55)],
      ["softness", new Uniform(0.45)],
    ]),
  }), []);
  useEffect(() => {
    effect.uniforms.get("intensity")!.value = intensity;
    effect.uniforms.get("radius")!.value = radius;
    effect.uniforms.get("softness")!.value = softness;
  }, [effect, intensity, radius, softness]);
  useEffect(() => () => effect.dispose(), [effect]);
  return <primitive object={effect} />;
}

export type BrowserEffects = {
  ascii: boolean; grid: boolean; glitch: boolean; smaa: boolean;
  bokeh: "off" | "simple" | "realistic"; outline: boolean;
  godRays: boolean; selectiveBloom: boolean; overlayOpacity: number;
};
export const defaultBrowserEffects: BrowserEffects = {
  ascii: false, grid: false, glitch: false, smaa: false, bokeh: "off", outline: false,
  godRays: false, selectiveBloom: false, overlayOpacity: 0.45,
};

function CurveLut({ texture }: { texture: Texture }) {
  const effect = useMemo(() => new LUT1DEffect(texture), [texture]);
  useEffect(() => () => effect.dispose(), [effect]);
  return <primitive object={effect} />;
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

function Wave({ pulse }: { pulse: number }) {
  const camera = useThree((state) => state.camera);
  const effect = useMemo(() => new ShockWaveEffect(camera, new Vector3(0, 1.1, 0), {
    speed: 1.25, maxRadius: 1.2, waveSize: 0.16, amplitude: 0.12,
  }), [camera]);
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

export function ScenePostEffects({ lighting, browser = defaultBrowserEffects, lut, overlay, sun, lights, hasSelection, pulse = 0, displayTone = !!lighting }: {
  lighting: Scene["lighting"]; browser?: BrowserEffects; lut?: PreviewLut | null; pulse?: number; displayTone?: boolean;
  overlay?: Texture | null; sun?: Mesh | null; lights?: RefObject<Object3D | null>[]; hasSelection?: boolean;
}) {
  const gl = useThree((state) => state.gl);
  const bypass = lighting?.post?.enabled === false;
  const settings = bypass ? undefined : lighting?.post;
  if (bypass) { browser = defaultBrowserEffects; lut = null; overlay = null; pulse = 0; }
  const depthAvailable = "drawBuffers" in gl.getContext();
  const hdrAvailable = depthAvailable && gl.extensions.has("EXT_color_buffer_float");
  const ao = hdrAvailable ? (settings?.ambient_occlusion ?? 0) : 0;
  const dof = hdrAvailable ? (settings?.dof_strength ?? 0) : 0;
  const bloom = hdrAvailable ? (settings?.bloom_intensity ?? 0) : 0;
  const grain = settings?.film_grain ?? 0;
  const fringing = settings?.chromatic_aberration ?? 0;
  const sharpen = settings?.sharpen ?? 0;
  const distortion = (settings?.lens_distortion ?? 0) * 0.12;
  const fxaa = (settings?.fxaa ?? false) && !browser.smaa;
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
  const toneMode = lighting?.tone_mapping === "aces"
    ? ToneMappingMode.ACES_FILMIC
    : lighting?.tone_mapping === "neutral"
      ? ToneMappingMode.NEUTRAL
      : ToneMappingMode.LINEAR;

  return (
    <EffectComposer
      key={ao > 0 ? "with-normal-pass" : "without-normal-pass"}
      frameBufferType={hdrAvailable ? HalfFloatType : UnsignedByteType}
      multisampling={hdrAvailable && !fxaa && !browser.smaa ? Math.min(gl.capabilities.maxSamples, 2) : 0}
      enableNormalPass={ao > 0}
      resolutionScale={ao > 0 ? 0.5 : undefined}
      mergeMode="none"
    >
      {ao > 0 && (
        <SSAO samples={12} rings={5} radius={0.09} intensity={1.8 * ao} bias={0.015}
          luminanceInfluence={0.3} worldDistanceThreshold={65} worldDistanceFalloff={20}
          worldProximityThreshold={1.4} worldProximityFalloff={1.1} />
      )}
      {browser.bokeh !== "off" && depthAvailable && <AdditionalBokeh mode={browser.bokeh} focus={settings?.focus_distance ?? 20} />}
      {dof > 0 && browser.bokeh === "off" && (
        <DepthOfField focusDistance={settings?.focus_distance ?? 20}
          focusRange={settings?.focus_range ?? 4} bokehScale={8 * dof} resolutionScale={0.5} />
      )}
      {bloom > 0 && (
        <Bloom intensity={bloom} luminanceThreshold={settings?.bloom_threshold ?? 1}
          luminanceSmoothing={0.2} mipmapBlur />
      )}
      {browser.godRays && sun && hdrAvailable && <GodRays sun={sun} samples={32} resolutionScale={0.5}
        density={0.9} decay={0.93} weight={0.65} exposure={0.34} />}
      {browser.selectiveBloom && hasSelection && hdrAvailable && <SelectiveBloom lights={lights}
        intensity={1.65} luminanceThreshold={0.25} luminanceSmoothing={0.2} ignoreBackground mipmapBlur />}
      {(displayTone || saturation !== 0 || hue !== 0 || contrast !== 0 || brightness !== 0 || vignette > 0) && (
        <EffectGroup>
          {/* Display tone mapping remains in place even when cosmetic post-processing is bypassed. */}
          {displayTone && <ToneMapping mode={toneMode} />}
          {(saturation !== 0 || hue !== 0) && <HueSaturation saturation={saturation} hue={hue} />}
          {(contrast !== 0 || brightness !== 0) && <BrightnessContrast contrast={contrast} brightness={brightness} />}
          {vignette > 0 && <SceneVignette intensity={vignette}
            radius={settings?.vignette_radius ?? 0.55} softness={settings?.vignette_softness ?? 0.45} />}
        </EffectGroup>
      )}
      {distortion !== 0 && <LensDistortion distortion={[distortion, distortion]} />}
      {fringing > 0 && <ChromaticAberration offset={[0.006 * fringing, 0.003 * fringing]}
        radialModulation modulationOffset={0.15} />}
      {sharpen > 0 && <Sharpness sharpness={sharpen} radius={1} />}
      {tilt > 0 && <TiltShift opacity={tilt} focusArea={0.4} feather={0.3} resolutionScale={0.5} />}
      {grayscale > 0 && <ColorAverage opacity={grayscale} />}
      {sepia > 0 && <Sepia opacity={sepia} />}
      {gamma !== 1 && <Gamma value={gamma} />}
      {bits < 8 && <ColorDepth bits={bits * 4} />}
      {lut?.kind === "cube" && hdrAvailable && <LUT lut={lut.texture} />}
      {lut?.kind === "curve" && <CurveLut texture={lut.texture} />}
      {edges > 0 && <DepthEdges opacity={edges} />}
      {browser.outline && <Outline visibleEdgeColor={0x56e0b9} hiddenEdgeColor={0x213d32}
        edgeStrength={3} blur xRay={false} resolutionScale={0.75} />}
      {depth > 0 && <Depth opacity={depth} />}
      {overlay && browser.overlayOpacity > 0 && <TextureOverlay texture={overlay}
        opacity={browser.overlayOpacity} blendFunction={BlendFunction.NORMAL} />}
      {pixels > 1 && <Pixelation granularity={pixels} />}
      {scans > 0 && <Scanline opacity={scans} density={0.55} />}
      {dots > 0 && <DotScreen opacity={dots} scale={0.8} />}
      {browser.grid && <Grid scale={1.5} lineWidth={0.08} opacity={0.4} />}
      {browser.glitch && <Glitch active mode={GlitchMode.SPORADIC} />}
      {browser.ascii && <ASCII cellSize={14} />}
      {pulse > 0 && <Wave pulse={pulse} />}
      {browser.smaa && <SMAA preset={SMAAPreset.HIGH} />}
      {fxaa && <FXAA />}
      {grain > 0 && <Noise blendFunction={BlendFunction.SOFT_LIGHT} opacity={0.4 * grain} />}
    </EffectComposer>
  );
}
