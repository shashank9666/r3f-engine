import { useEffect, useMemo } from "react";
import { useThree } from "@react-three/fiber";
import { BlendFunction, Effect } from "postprocessing";
import { Color, HalfFloatType, NoColorSpace, NoToneMapping, Uniform, UnsignedIntType, Vector4, WebGLRenderTarget,
  type Mesh, type MeshStandardMaterial, type Object3D, type PerspectiveCamera, type Scene, type WebGLRenderer } from "three";
import { SSRPass } from "three/addons/postprocessing/SSRPass.js";
import type { ReflectionTarget } from "./LocalReflection";

function opaqueStandard(object: Object3D): object is Mesh {
  const mesh = object as Mesh;
  if (!mesh.isMesh) return false;
  const materials = Array.isArray(mesh.material) ? mesh.material : [mesh.material];
  return materials.length > 0 && materials.every(material => {
    const standard = material as MeshStandardMaterial & { transmission?: number };
    return standard.isMeshStandardMaterial && !standard.transparent && !standard.alphaTest && !standard.transmission;
  });
}

class ScreenReflectionEffect extends Effect {
  private result = new WebGLRenderTarget(1, 1, { type: HalfFloatType, depthBuffer: false });
  private enabledValue = new Uniform(0);
  private ssr: SSRPass;
  private priorColor = new Color();
  private size = new Vector4();
  private projection = new Vector4();
  private failed = false;

  constructor(renderer: WebGLRenderer, private world: Scene, private camera: PerspectiveCamera, private target: ReflectionTarget) {
    super("R3FScreenReflection", `
      uniform sampler2D screenReflection;
      uniform float screenReflectionActive;
      void mainImage(const in vec4 color, const in vec2 uv, out vec4 result) {
        result = color;
        if (screenReflectionActive < 0.5) return;
        vec4 hit = texture2D(screenReflection, uv);
        vec2 edge = min(uv, 1.0 - uv);
        float fade = smoothstep(0.0, 0.06, min(edge.x, edge.y));
        result.rgb = mix(color.rgb, hit.rgb, clamp(hit.a * fade, 0.0, 0.85));
      }
    `, { blendFunction: BlendFunction.NORMAL });
    this.result.texture.colorSpace = NoColorSpace;
    this.uniforms.set("screenReflection", new Uniform(this.result.texture));
    this.uniforms.set("screenReflectionActive", this.enabledValue);
    this.ssr = new SSRPass({ renderer, scene: world, camera, width: 1, height: 1, selects: [],
      isPerspectiveCamera: true, groundReflector: null });
    this.ssr.output = SSRPass.OUTPUT.SSR;
    this.ssr.opacity = 0.72;
    this.ssr.maxDistance = 12;
    this.ssr.thickness = 0.04;
    if (this.ssr.beautyRenderTarget.depthTexture) this.ssr.beautyRenderTarget.depthTexture.type = UnsignedIntType;
    this.ssr.blur = false;
    // Initialize misses explicitly before any early return in the upstream shader.
    this.ssr.ssrMaterial.fragmentShader = this.ssr.ssrMaterial.fragmentShader.replace(
      /void main\(\)\s*\{/, "void main(){ gl_FragColor = vec4(0.0);").replace(
        "if(i>=totalStep) break;", "if(i>=totalStep) break; if(i<2.0) continue;");
    this.ssr.ssrMaterial.needsUpdate = true;
    this.ssr.fresnel = false;
    this.ssr.distanceAttenuation = true;
  }

  override setSize(width: number, height: number) {
    const scale = Math.min(0.5, 800 / Math.max(1, width, height));
    const w = Math.max(1, Math.round(width * scale));
    const h = Math.max(1, Math.round(height * scale));
    this.result.setSize(w, h);
    this.ssr.setSize(w, h);
  }

  override update(renderer: WebGLRenderer, input: WebGLRenderTarget) {
    this.enabledValue.value = 0;
    if (this.failed || renderer.xr.isPresenting) return;
    const key = this.target.kind === "actor" ? "sceneActorKey" : "editorDreiId";
    const receiver: Mesh[] = [];
    this.world.traverseVisible(object => {
      if (object.userData[key] === this.target.id)
        object.traverseVisible(child => { if (opaqueStandard(child)) receiver.push(child); });
    });
    if (receiver.length === 0) return;
    if (this.ssr.selects?.length !== receiver.length || receiver.some((mesh,i) => mesh !== this.ssr.selects?.[i]))
      this.ssr.selects = receiver;
    this.ssr.ssrMaterial.uniforms.tDiffuse.value = input.texture;
    const camera = this.camera;
    this.ssr.ssrMaterial.uniforms.cameraProjectionMatrix.value.copy(camera.projectionMatrix);
    this.ssr.ssrMaterial.uniforms.cameraInverseProjectionMatrix.value.copy(camera.projectionMatrixInverse);
    this.ssr.ssrMaterial.uniforms.cameraNear.value = camera.near;
    this.ssr.ssrMaterial.uniforms.cameraFar.value = camera.far;

    const target = renderer.getRenderTarget(), face = renderer.getActiveCubeFace();
    const mip = renderer.getActiveMipmapLevel(), alpha = renderer.getClearAlpha();
    const tone = renderer.toneMapping, exposure = renderer.toneMappingExposure;
    const autoClear = renderer.autoClear, scissor = renderer.getScissorTest();
    const shadows = renderer.shadowMap.autoUpdate;
    const background = this.world.background, fog = this.world.fog, overrideMaterial = this.world.overrideMaterial;
    renderer.getClearColor(this.priorColor);
    renderer.getViewport(this.size); renderer.getScissor(this.projection);
    const hidden: Object3D[] = [];
    const objects: (Object3D & { material?: Mesh["material"]; _SSRPassBackupMaterial?: unknown })[] = [];
    this.world.traverseVisible(object => {
      objects.push(object);
      if (object.userData.reflectionGuide || object.type === "TransformControlsRoot") hidden.push(object);
    });
    const materials = objects.map(o => o.material);
    try {
      hidden.forEach(o => { o.visible = false; });
      renderer.setScissorTest(false);
      renderer.shadowMap.autoUpdate = false;
      renderer.toneMapping = NoToneMapping;
      renderer.toneMappingExposure = 1;
      // SSRShader returns early on a miss. Reset RGBA to transparent so misses reveal the existing probe.
      renderer.setClearColor(0, 0);
      renderer.setRenderTarget(this.ssr.ssrRenderTarget);
      renderer.clear(true, false, false);
      this.ssr.render(renderer, this.result, this.result, 0, false);
      this.enabledValue.value = 1;
    } catch (error) {
      this.failed = true;
      console.warn("Experimental screen reflections disabled; base reflections remain active.", error);
    } finally {
      this.world.background = background;
      this.world.fog = fog;
      this.world.overrideMaterial = overrideMaterial;
      objects.forEach((object, i) => {
        if (materials[i] !== undefined) object.material = materials[i];
        else if (Object.hasOwn(object, "material")) delete object.material;
        delete object._SSRPassBackupMaterial;
      });
      hidden.forEach(o => { o.visible = true; });
      renderer.shadowMap.autoUpdate = shadows;
      renderer.toneMapping = tone;
      renderer.toneMappingExposure = exposure;
      renderer.autoClear = autoClear;
      renderer.setClearColor(this.priorColor, alpha);
      renderer.setRenderTarget(target, face, mip);
      if (!target) { renderer.setViewport(this.size); renderer.setScissor(this.projection); }
      renderer.setScissorTest(scissor);
    }
  }

  override dispose() {
    this.ssr.dispose();
    this.result.dispose();
    super.dispose();
  }
}

export function ScreenReflection({ target }: { target: ReflectionTarget }) {
  const { gl, scene, camera } = useThree();
  const effect = useMemo(() => {
    const perspective = camera as PerspectiveCamera;
    return !perspective.isPerspectiveCamera || !gl.extensions.has("EXT_color_buffer_float")
      ? null : new ScreenReflectionEffect(gl, scene, perspective, target);
  }, [gl, scene, camera, target]);
  useEffect(() => () => effect?.dispose(), [effect]);
  return effect ? <primitive object={effect} dispose={null} /> : null;
}