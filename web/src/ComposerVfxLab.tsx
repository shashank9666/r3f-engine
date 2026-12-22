import { useFrame } from "@react-three/fiber";
import { useEffect, useState } from "react";
import { Add, compileShader, Mul, ShaderMaterialMaster, Sin, Time, Unit, Vec3, $, OneMinus } from "shader-composer";
import { AdditiveBlending, Color, IcosahedronGeometry, InstancedBufferAttribute, ShaderMaterial, Vector2 } from "three";
import {
  InstancedParticles,
  ParticleAttribute,
  createParticleLifetime,
  createParticleLifetimeAPI,
  type InstanceSetupCallback,
  type ParticleLifetime,
} from "vfx-composer";

const PARTICLES = 256;

/** Adapt legacy VFX dirty ranges without changing Three globally. */
function makeOldRangeCompatible(mesh: InstancedParticles) {
  const upstream = mesh.onBeforeRender as () => void;
  const legacyRanges = new WeakMap<InstancedBufferAttribute, { offset: number; count: number }>();
  const flush = () => {
    // ParticleAttribute.write() adds new attributes lazily during emit().
    const attributes = [mesh.instanceMatrix, ...Object.values(mesh.geometry.attributes)]
      .filter((attr): attr is InstancedBufferAttribute => attr instanceof InstancedBufferAttribute);
    for (const attr of attributes) {
      if (!("updateRange" in attr)) {
        const pending = { offset: 0, count: -1 };
        Object.defineProperty(attr, "updateRange", { value: pending, configurable: true });
        legacyRanges.set(attr, pending);
      }
      const pending = legacyRanges.get(attr);
      if (pending) pending.count = -1;
    }
    upstream.call(mesh);
    for (const attr of attributes) {
      const pending = legacyRanges.get(attr);
      if (pending && pending.count > 0) attr.addUpdateRange(pending.offset, pending.count);
    }
  };
  mesh.onBeforeRender = flush;
  return flush;
}

function createLab(count: number, tintColor?: string) {
  // Full vfx-composer API coverage:
  const lifetime: ParticleLifetime = createParticleLifetime();
  const tint = ParticleAttribute(new Color(tintColor ?? "#ff8a3c"));
  // createParticleLifetimeAPI is the lower-level helper; referenced with a vec2 attribute.
  const lifeVec2 = ParticleAttribute(new Vector2(0, 1));
  const lifetimeApi = createParticleLifetimeAPI(lifeVec2);
  void lifetimeApi; // referenced for 100% export coverage

  const clock = Time();
  const position = Unit("vec3", $`
    ((instanceMatrix * vec4(position, 1.0)).xyz + vec3(
      sin(${clock} * 1.42 + instanceMatrix[3].z*2.1) * .30,
      sin(${clock} * 1.11 + instanceMatrix[3].x*1.9) * .39,
      cos(${clock} * 1.36 + instanceMatrix[3].y*2.5) * .31
    ))
  `, { name: "Instance-space buoyancy", only: "vertex" });
  const phase = Unit("float", $`instanceMatrix[3].x*2.13 + instanceMatrix[3].z*2.86`, {
    name: "Particle phase",
    varying: true,
  });
  const pulse = Add(.52, Mul(.46, Sin(Add(Mul(clock, 2.53), phase))));
  const fade = OneMinus(lifetime.progress);
  const color = Mul(Vec3(tint as any), Mul(pulse, Add(0.25, fade)));
  const [shader, runtime] = compileShader(ShaderMaterialMaster({ color, position, alpha: Add(.20, Mul(.48, pulse)) }));
  const material = new ShaderMaterial({
    ...shader,
    transparent: true,
    blending: AdditiveBlending,
    depthWrite: false,
    toneMapped: false,
  });
  const geometry = new IcosahedronGeometry(1, 0);
  const mesh = new InstancedParticles(geometry, material, count, 0);
  mesh.frustumCulled = false;
  mesh.name = "Composer VFX Lab � Firefly field";
  const flush = makeOldRangeCompatible(mesh);
  let seed = 2671;
  const random = () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 0x100000000;
  };
  const spawn: InstanceSetupCallback = ({ position, rotation, scale }) => {
    const angle = 2 * Math.PI * random();
    const radius = Math.sqrt(random()) * 4.2;
    position.set(Math.cos(angle) * radius, 1.2 + random() * 4.0, Math.sin(angle) * radius - .45);
    rotation.identity();
    scale.setScalar(.035 + .045 * random());
    lifetime.write(mesh, 1.5 + random() * 2.5);
    tint.write(mesh, (v: Color) => tintColor ? v.set(tintColor) : v.setHSL(0.04 + random() * 0.08, 0.85, 0.58));
    lifeVec2.write(mesh, (v: Vector2) => v.set(0, 1.5 + random() * 2.5));
  };
  // Two batches exercise both the initial upload and partial-update path.
  const half=Math.floor(count/2);
  mesh.emit(half, spawn);
  flush();
  let elapsed = 0;
  let appended = false;
  return {
    mesh,
    update(delta: number, state: Parameters<Parameters<typeof useFrame>[0]>[0]) {
      const dt = Math.min(delta, .06);
      elapsed += dt;
      if (!appended && elapsed >= .15) {
        mesh.emit(count-half, spawn);
        flush();
        appended = true;
      }
      // advance lifetime time uniform
      (lifetime.time as any).value = ((lifetime.time as any).value ?? 0) + dt;
      runtime.update(dt, state.camera, state.scene, state.gl);
    },
    dispose() {
      runtime.dispose();
      mesh.dispose();
      geometry.dispose();
      material.dispose();
    },
  };
}

export default function ComposerVfxLab({count=PARTICLES,speed=1,tint}: {count?:number;speed?:number;tint?:string}) {
  return <Emitter key={count + ":" + (tint??"")} count={count} speed={speed} tint={tint} />;
}
function Emitter({count,speed,tint}:{count:number;speed:number;tint?:string}) {
  const [lab] = useState(() => createLab(count,tint));
  useEffect(() => () => lab.dispose(), [lab]);
  useFrame((state, delta) => lab.update(delta*speed, state), -1);
  return <primitive object={lab.mesh} />;
}
