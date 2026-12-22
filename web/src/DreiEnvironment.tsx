import { AccumulativeShadows, Cloud, Clouds, ContactShadows, RandomizedLight, Sky } from "@react-three/drei";
import { Suspense, useMemo } from "react";
import { MathUtils, MeshBasicMaterial, Vector3 } from "three";
import type { Scene } from "./scene";

export type SkyOptions = { distance: number; turbidity: number; rayleigh: number; mieCoefficient: number; mieDirectionalG: number; };
export type CloudLayerOptions = { seed: number; segments: number; boundsX: number; boundsY: number; boundsZ: number; volume: number; smallestVolume: number; opacity: number; speed: number; color: string; fade: number; growth: number; };
export type CloudsOptions = { limit: number; range: number; };
export type ContactShadowOptions = { opacity: number; blur: number; far: number; resolution: number; frames: number; smooth: boolean; color: string; scale: number; };
export type AccShadowOptions = { temporal: boolean; frames: number; limit: number; resolution: number; scale: number; color: string; colorBlend: number; opacity: number; alphaTest: number; };
export type RandomLightOptions = { amount: number; radius: number; intensity: number; ambient: number; bias: number; mapSize: number; size: number; position: [number, number, number]; };
export type EnvironmentOptions = { sky: SkyOptions; clouds: CloudsOptions; cloud: CloudLayerOptions; contact: ContactShadowOptions; accum: AccShadowOptions; randomLight: RandomLightOptions; };
export const defaultEnvironmentOptions: EnvironmentOptions = {
  sky: { distance: 1000, turbidity: 5.4, rayleigh: 2.4, mieCoefficient: 0.006, mieDirectionalG: 0.84 },
  clouds: { limit: 96, range: 0 },
  cloud: { seed: 137, segments: 12, boundsX: 11, boundsY: 1.7, boundsZ: 6, volume: 7, smallestVolume: 0.45, opacity: 0.66, speed: 0, color: "#fff6e9", fade: 10, growth: 0 },
  contact: { opacity: 0.66, blur: 1.8, far: 1.65, resolution: 256, frames: 2, smooth: false, color: "#101721", scale: 1 },
  accum: { temporal: true, frames: 12, limit: 12, resolution: 512, scale: 12, color: "#354055", colorBlend: 2, opacity: 0.64, alphaTest: 0.88 },
  randomLight: { amount: 3, radius: 1.6, intensity: 1, ambient: 0.45, bias: 0.001, mapSize: 512, size: 12, position: [-3, 6, 3] },
};

// Deterministic locally generated sprite instead of Drei's remote default URL.
let cloudSprite: string | undefined;
export function localCloudSprite() {
  if (cloudSprite) return cloudSprite;
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 128;
  const context = canvas.getContext("2d")!;
  const puffs = [[64, 63, 48], [41, 71, 33], [86, 69, 33], [55, 47, 31], [76, 43, 34]];
  for (const [x, y, radius] of puffs) {
    const gradient = context.createRadialGradient(x, y, 0, x, y, radius);
    gradient.addColorStop(0, "rgba(255,255,255,.88)");
    gradient.addColorStop(0.45, "rgba(255,255,255,.62)");
    gradient.addColorStop(0.79, "rgba(255,255,255,.17)");
    gradient.addColorStop(1, "rgba(255,255,255,0)");
    context.fillStyle = gradient;
    context.fillRect(x - radius, y - radius, radius * 2, radius * 2);
  }
  return cloudSprite = canvas.toDataURL();
}

export function previewSun(settings: Scene["lighting"]) {
  const baseSun = new Vector3(-0.56, 0.86, 0.35).normalize();
  const az = settings?.sun_azimuth === undefined
    ? Math.atan2(baseSun.x, baseSun.z) : MathUtils.degToRad(settings.sun_azimuth);
  const el = settings?.sun_elevation === undefined
    ? Math.asin(baseSun.y) : MathUtils.degToRad(settings.sun_elevation);
  return new Vector3(Math.sin(az) * Math.cos(el), Math.sin(el), Math.cos(az) * Math.cos(el));
}

export function OutdoorSky({ settings, withClouds, options }: { settings: Scene["lighting"]; withClouds: boolean; options?: EnvironmentOptions["sky"] & { clouds?: CloudsOptions; cloud?: CloudLayerOptions } }) {
  const sun = useMemo(() => previewSun(settings), [settings]);
  const cover = settings?.cloud_cover ?? 0.42;
  const brightness = settings?.sky_brightness ?? 1;
  const sky = options ?? defaultEnvironmentOptions.sky;
  const clouds = options?.clouds ?? defaultEnvironmentOptions.clouds;
  const cloud = options?.cloud ?? defaultEnvironmentOptions.cloud;
  return <>
    <Sky distance={sky.distance} sunPosition={sun} turbidity={sky.turbidity}
      rayleigh={MathUtils.clamp((sky.rayleigh) / Math.max(.1, brightness), .1, 20)}
      mieCoefficient={sky.mieCoefficient} mieDirectionalG={sky.mieDirectionalG} />
    {withClouds && cover > 0 && <Suspense fallback={null}>
      <Clouds texture={localCloudSprite()} material={MeshBasicMaterial} limit={clouds.limit} frustumCulled={false} range={clouds.range || undefined}>
        {Array.from({length: 8}, (_, i) => {
          const a = i * Math.PI / 4 + 0.3;
          return <Cloud key={i} seed={cloud.seed + i * 29} segments={cloud.segments} bounds={[cloud.boundsX, cloud.boundsY, cloud.boundsZ]}
            position={[Math.sin(a) * 37, 7 + i % 3 * 2.1, Math.cos(a) * 37]}
            volume={cloud.volume + cover * 6} smallestVolume={cloud.smallestVolume} opacity={cover * cloud.opacity}
            speed={cloud.speed} growth={cloud.growth} color={cloud.color} fade={cloud.fade} />;
        })}
      </Clouds>
    </Suspense>}
  </>;
}

/** Planar studio contact only: not per-light contact shadows on arbitrary meshes. */
export function GroundContactShadows({ scene, options }: { scene: Scene; options?: ContactShadowOptions }) {
  const floor = scene.objects.find(o => !o.dynamic && !o.volume && o.shape === "box"
    && o.size[0] >= 4 && o.size[2] >= 4 && o.rotation.every(r => r === 0));
  if (!floor) return null;
  const [x, y, z] = floor.position;
  const o = options ?? defaultEnvironmentOptions.contact;
  return <ContactShadows position={[x, y + floor.size[1] * .5 + .015, z]}
    width={floor.size[0]} height={floor.size[2]} scale={o.scale}
    far={o.far} resolution={o.resolution} blur={o.blur} color={o.color} opacity={o.opacity}
    frames={o.frames} smooth={o.smooth} />;
}

export function StudioShadows({ scene, options, light }: { scene: Scene; options?: AccShadowOptions; light?: RandomLightOptions }) {
  const floor = scene.objects.find(o => !o.dynamic && o.shape === "box"
    && o.size[0] >= 4 && o.size[2] >= 4 && o.rotation.every(r => r === 0));
  const [x,y,z] = floor?.position ?? [0,0,0];
  const o = options ?? defaultEnvironmentOptions.accum;
  const l = light ?? defaultEnvironmentOptions.randomLight;
  return <AccumulativeShadows temporal={o.temporal} frames={o.frames} limit={o.limit} resolution={o.resolution}
    position={[x, y + (floor?.size[1] ?? 0) * .5 + .012, z]}
    scale={floor ? Math.min(floor.size[0], floor.size[2]) : o.scale}
    color={o.color} colorBlend={o.colorBlend} opacity={o.opacity} alphaTest={o.alphaTest}>
    <RandomizedLight amount={l.amount} position={[x + l.position[0], y + l.position[1], z + l.position[2]]}
      radius={l.radius} intensity={l.intensity} ambient={l.ambient} bias={l.bias} mapSize={l.mapSize} size={l.size} />
  </AccumulativeShadows>;
}
