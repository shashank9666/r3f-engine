
import { useThree } from "@react-three/fiber";
import {
  Bloom,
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
import { useEffect, useMemo } from "react";
import { BlendFunction, Effect, ToneMappingMode } from "postprocessing";
import { HalfFloatType, Uniform, UnsignedByteType } from "three";
import type { Scene } from "./scene";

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

export function ScenePostEffects({ lighting }: { lighting: Scene["lighting"] }) {
  const gl = useThree((state) => state.gl);
  const settings = lighting?.post?.enabled === false ? undefined : lighting?.post;
  const depthAvailable = "drawBuffers" in gl.getContext();
  const hdrAvailable = depthAvailable && gl.extensions.has("EXT_color_buffer_float");
  const ao = hdrAvailable ? (settings?.ambient_occlusion ?? 0) : 0;
  const dof = hdrAvailable ? (settings?.dof_strength ?? 0) : 0;
  const bloom = hdrAvailable ? (settings?.bloom_intensity ?? 0) : 0;
  const grain = settings?.film_grain ?? 0;
  const fringing = settings?.chromatic_aberration ?? 0;
  const sharpen = settings?.sharpen ?? 0;
  const distortion = (settings?.lens_distortion ?? 0) * 0.12;
  const fxaa = settings?.fxaa ?? false;
  const vignette = settings?.vignette_intensity ?? 0;
  const saturation = (settings?.saturation ?? 1) - 1;
  const contrast = (settings?.contrast ?? 1) - 1;
  const toneMode = lighting?.tone_mapping === "aces"
    ? ToneMappingMode.ACES_FILMIC
    : lighting?.tone_mapping === "neutral"
      ? ToneMappingMode.NEUTRAL
      : ToneMappingMode.LINEAR;

  return (
    <EffectComposer
      frameBufferType={hdrAvailable ? HalfFloatType : UnsignedByteType}
      multisampling={hdrAvailable && !fxaa ? Math.min(gl.capabilities.maxSamples, 2) : 0}
      enableNormalPass={ao > 0}
      resolutionScale={ao > 0 ? 0.5 : undefined}
      mergeMode="none"
    >
      {ao > 0 && (
        <SSAO samples={12} rings={5} radius={0.09} intensity={1.8 * ao} bias={0.015}
          luminanceInfluence={0.3} worldDistanceThreshold={65} worldDistanceFalloff={20}
          worldProximityThreshold={1.4} worldProximityFalloff={1.1} />
      )}
      {dof > 0 && (
        <DepthOfField focusDistance={settings?.focus_distance ?? 20}
          focusRange={settings?.focus_range ?? 4} bokehScale={8 * dof} resolutionScale={0.5} />
      )}
      {bloom > 0 && (
        <Bloom intensity={bloom} luminanceThreshold={settings?.bloom_threshold ?? 1}
          luminanceSmoothing={0.2} mipmapBlur />
      )}
      {(lighting || saturation !== 0 || contrast !== 0 || vignette > 0) && (
        <EffectGroup>
          {/* Display tone mapping remains in place even when cosmetic post-processing is bypassed. */}
          {lighting && <ToneMapping mode={toneMode} />}
          {saturation !== 0 && <HueSaturation saturation={saturation} />}
          {contrast !== 0 && <BrightnessContrast contrast={contrast} />}
          {vignette > 0 && <SceneVignette intensity={vignette}
            radius={settings?.vignette_radius ?? 0.55} softness={settings?.vignette_softness ?? 0.45} />}
        </EffectGroup>
      )}
      {distortion !== 0 && <LensDistortion distortion={[distortion, distortion]} />}
      {fringing > 0 && <ChromaticAberration offset={[0.006 * fringing, 0.003 * fringing]}
        radialModulation modulationOffset={0.15} />}
      {sharpen > 0 && <Sharpness sharpness={sharpen} radius={1} />}
      {fxaa && <FXAA />}
      {grain > 0 && <Noise blendFunction={BlendFunction.SOFT_LIGHT} opacity={0.4 * grain} />}
    </EffectComposer>
  );
}
