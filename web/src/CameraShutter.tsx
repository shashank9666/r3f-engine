import { useThree } from "@react-three/fiber";
import { useEffect, useMemo } from "react";
import { BlendFunction, Effect, EffectAttribute } from "postprocessing";
import { Matrix4, Quaternion, Uniform, Vector3, type Camera, type WebGLRenderer, type WebGLRenderTarget } from "three";

// Camera-only shutter: reproject the current depth into the previous view.
// Object animation needs motion vectors and is explicitly outside this effect.
class CameraShutterEffect extends Effect {
  private current = new Matrix4();
  private previous = new Matrix4();
  private previousProjection = new Matrix4();
  private transform = new Matrix4();
  private position = new Vector3();
  private priorPosition = new Vector3();
  private orientation = new Quaternion();
  private priorOrientation = new Quaternion();
  private ready = false;
  private active = new Uniform(0);
  private strengthValue = new Uniform(0);

  constructor(private camera: Camera) {
    // Uniform instances are linked after super(), before the pass compiles.
    super("R3FCameraShutter", `
      uniform mat4 previousFromCurrent;
      uniform float shutterStrength;
      uniform float shutterActive;
      void mainImage(const in vec4 color, const in vec2 uv, const in float depth, out vec4 result) {
        result = color;
        if (shutterActive < 0.5 || depth >= 0.99998) return;
        vec4 prev = previousFromCurrent * vec4(uv * 2.0 - 1.0, depth * 2.0 - 1.0, 1.0);
        if (prev.w <= 0.00001) return;
        vec2 travel = (prev.xy / prev.w * 0.5 + 0.5 - uv) * (0.72 * shutterStrength);
        float amount = length(travel);
        if (amount < 0.00035) return;
        travel *= min(1.0, 0.026 / amount);
        vec3 sum = color.rgb;
        float weights = 1.0;
        for (int j = 1; j <= 6; ++j) {
          float t = float(j) / 6.0;
          vec2 at = uv + travel * t;
          if (any(lessThan(at, vec2(0.0))) || any(greaterThan(at, vec2(1.0)))) continue;
          float d = readDepth(at);
          float allowance = max(0.000025, (1.0 - depth) * 0.23);
          float w = (1.0 - 0.65 * t) * (1.0 - smoothstep(allowance, allowance * 3.0, abs(depth - d)));
          sum += texture2D(inputBuffer, at).rgb * w;
          weights += w;
        }
        result = vec4(sum / weights, color.a);
      }
    `, { blendFunction: BlendFunction.NORMAL, attributes: EffectAttribute.DEPTH | EffectAttribute.CONVOLUTION });
    this.uniforms.set("previousFromCurrent", new Uniform(this.transform));
    this.uniforms.set("shutterStrength", this.strengthValue);
    this.uniforms.set("shutterActive", this.active);
  }

  setStrength(value: number) { this.strengthValue.value = value; }
  override setSize(_width: number, _height: number) { this.ready = false; }
  override update(_renderer: WebGLRenderer, _inputBuffer: WebGLRenderTarget, dt: number) {
    const camera = this.camera;
    this.current.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
    camera.getWorldPosition(this.position);
    camera.getWorldQuaternion(this.orientation);
    const moved = this.position.distanceToSquared(this.priorPosition);
    const alignment = Math.abs(this.orientation.dot(this.priorOrientation));
    this.active.value = Number(this.ready && dt <= 0.15
      && (moved > 1e-9 || alignment < 0.9999999)
      && moved < 25 && alignment > 0.985
      && this.previousProjection.equals(camera.projectionMatrix));
    if (this.active.value) this.transform.copy(this.current).invert().premultiply(this.previous);
    this.previous.copy(this.current);
    this.previousProjection.copy(camera.projectionMatrix);
    this.priorPosition.copy(this.position);
    this.priorOrientation.copy(this.orientation);
    this.ready = true;
  }
}

export function CameraShutter({ strength }: { strength: number }) {
  const camera = useThree(state => state.camera);
  const effect = useMemo(() => new CameraShutterEffect(camera), [camera]);
  useEffect(() => { effect.setStrength(strength); }, [effect, strength]);
  useEffect(() => () => effect.dispose(), [effect]);
  return <primitive object={effect} />;
}
