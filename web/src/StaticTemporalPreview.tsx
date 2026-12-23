import { useLayoutEffect, useMemo } from "react";
import { Pass, RenderPass, ShaderPass } from "postprocessing";
import {
  Matrix4, NoBlending, ShaderMaterial, Uniform, WebGLRenderTarget,
  type Camera, type Scene, type Texture, type TextureDataType, type WebGLRenderer,
} from "three";
import { temporalJitter, TemporalPreviewPolicy } from "./TemporalPreviewPolicy";

const vert = `
  varying vec2 vUv;
  void main() { vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }
`;
const sampleCount = temporalJitter.length;
type Frame = ReturnType<TemporalPreviewPolicy["step"]>;
type Shared = { policy: TemporalPreviewPolicy; allowed: boolean; epoch: unknown; frame: Frame };
class JitteredPreviewRender extends RenderPass {
  private original = new Matrix4();
  private inverse = new Matrix4();
  constructor(scene: Scene, private readonly shot: Camera, private readonly history: Shared) {
    super(scene, shot);
    history.policy.reset();
  }
  override render(gl: WebGLRenderer, input: WebGLRenderTarget, out: WebGLRenderTarget, delta?: number, stencil?: boolean) {
    const cam = this.shot;
    cam.updateWorldMatrix(true, false);
    const { allowed, epoch, policy } = this.history;
    const frame = this.history.frame = policy.step({ allowed: allowed && !gl.xr.isPresenting &&
      (cam as Camera & { isPerspectiveCamera?: boolean }).isPerspectiveCamera === true,
      width: input.width, height: input.height, epoch, view: cam.matrixWorld.elements,
      projection: cam.projectionMatrix.elements });
    const offset = frame.collect ? temporalJitter[frame.index] : undefined;
    if (!offset || (!offset[0] && !offset[1])) return super.render(gl, input, out);
    this.original.copy(cam.projectionMatrix);
    this.inverse.copy(cam.projectionMatrixInverse);
    cam.projectionMatrix.elements[8] -= 2 * offset[0] / input.width;
    cam.projectionMatrix.elements[9] -= 2 * offset[1] / input.height;
    cam.projectionMatrixInverse.copy(cam.projectionMatrix).invert();
    try { super.render(gl, input, out); }
    finally {
      cam.projectionMatrix.copy(this.original);
      cam.projectionMatrixInverse.copy(this.inverse);
    }
  }
}

class TemporalResolvePass extends Pass {
  private pair: [WebGLRenderTarget, WebGLRenderTarget];
  private write = 0;
  private historyTexture = new Uniform<Texture | null>(null);
  private weight = new Uniform(0);
  private accumulate = new ShaderPass(new ShaderMaterial({
    uniforms: { inputBuffer: new Uniform(null), historyBuffer: this.historyTexture, historyWeight: this.weight },
    vertexShader: vert, fragmentShader: `
      varying vec2 vUv;
      uniform sampler2D inputBuffer, historyBuffer;
      uniform float historyWeight;
      void main() {
        vec4 now = texture2D(inputBuffer, vUv);
        gl_FragColor = historyWeight > 0.0
          ? mix(now, texture2D(historyBuffer, vUv), historyWeight)
          : now;
      }
    `, depthTest: false, depthWrite: false, blending: NoBlending, toneMapped: false,
  }));
  private copy = new ShaderPass(new ShaderMaterial({
    uniforms: { inputBuffer: new Uniform(null) },
    vertexShader: vert,
    fragmentShader: `varying vec2 vUv; uniform sampler2D inputBuffer;
      void main() { gl_FragColor = texture2D(inputBuffer, vUv); }`,
    depthTest: false, depthWrite: false, blending: NoBlending, toneMapped: false,
  }));
  constructor(private readonly history: Shared, type: TextureDataType) {
    super("Static temporal resolve");
    this.pair = [0, 1].map(() => new WebGLRenderTarget(1, 1, { type, depthBuffer: false, stencilBuffer: false })) as
      [WebGLRenderTarget, WebGLRenderTarget];
  }
  override render(gl: WebGLRenderer, input: WebGLRenderTarget, output: WebGLRenderTarget) {
    const frame = this.history.frame;
    this.needsSwap = frame.collect;
    if (!frame.collect) return;
    const size = this.pair[0];
    if (size.width !== input.width || size.height !== input.height) {
      for (const buffer of this.pair) buffer.setSize(input.width, input.height);
      this.write = 0;
    }
    if (frame.index < sampleCount) {
      this.weight.value = frame.index / (frame.index + 1);
      this.historyTexture.value = this.pair[1 - this.write].texture;
      this.accumulate.render(gl, input, this.pair[this.write]);
      this.write = 1 - this.write;
    }
    this.copy.renderToScreen = this.renderToScreen;
    this.copy.render(gl, this.pair[1 - this.write], output);
  }
  override dispose() {
    for (const buffer of this.pair) buffer.dispose();
    // Pass.dispose releases the two ShaderPass members and their materials.
    super.dispose();
  }
}

export function useStaticTemporalPreview(active: boolean, epoch: unknown, type: TextureDataType) {
  const history = useMemo<Shared>(() => ({
    policy: new TemporalPreviewPolicy(), allowed: false, epoch: undefined, frame: { collect: false, index: 0 },
  }), []);
  useLayoutEffect(() => {
    history.allowed = active;
    history.epoch = epoch;
    // Composer dependencies may rebuild buffers without a camera move.
    history.policy.reset();
  }, [active, epoch, type, history]);
  const renderPass = useMemo(() => active ? (scene: Scene, cam: Camera) => new JitteredPreviewRender(scene, cam, history) : undefined,
    [active, history]);
  const resolve = useMemo(() => active ? new TemporalResolvePass(history, type) : null, [active, history, type]);
  useLayoutEffect(() => () => resolve?.dispose(), [resolve]);
  return { renderPass, resolve };
}
