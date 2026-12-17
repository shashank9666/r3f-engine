import { AccumulativeShadows, Cloud, Clouds, ContactShadows, RandomizedLight, Sky } from "@react-three/drei";
import { Suspense, useMemo } from "react";
import { MathUtils, MeshBasicMaterial, Vector3 } from "three";
import type { Scene } from "./scene";

// Deterministic locally generated sprite instead of Drei's remote default URL.
let cloudSprite: string | undefined;
function localCloudSprite() {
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

export function OutdoorSky({ settings, withClouds }: { settings: Scene["lighting"]; withClouds: boolean }) {
  const sun = useMemo(() => previewSun(settings), [settings]);
  const cover = settings?.cloud_cover ?? 0.42;
  const brightness = settings?.sky_brightness ?? 1;
  return <>
    <Sky distance={1000} sunPosition={sun} turbidity={5.4}
      rayleigh={MathUtils.clamp(2.4 / Math.max(.1, brightness), .1, 4)}
      mieCoefficient={0.006} mieDirectionalG={0.84} />
    {withClouds && cover > 0 && <Suspense fallback={null}>
      <Clouds texture={localCloudSprite()} material={MeshBasicMaterial} limit={96} frustumCulled={false}>
        {Array.from({length: 8}, (_, i) => {
          const a = i * Math.PI / 4 + 0.3;
          return <Cloud key={i} seed={137 + i * 29} segments={12} bounds={[11, 1.7, 6]}
            position={[Math.sin(a) * 37, 7 + i % 3 * 2.1, Math.cos(a) * 37]}
            volume={7 + cover * 6} smallestVolume={0.45} opacity={cover * 0.66}
            speed={0} growth={0} color="#fff6e9" />;
        })}
      </Clouds>
    </Suspense>}
  </>;
}

/** Planar studio contact only: not per-light contact shadows on arbitrary meshes. */
export function GroundContactShadows({ scene }: { scene: Scene }) {
  const floor = scene.objects.find(o => !o.dynamic && !o.volume && o.shape === "box"
    && o.size[0] >= 4 && o.size[2] >= 4 && o.rotation.every(r => r === 0));
  if (!floor) return null;
  const [x, y, z] = floor.position;
  return <ContactShadows position={[x, y + floor.size[1] * .5 + .015, z]}
    width={floor.size[0]} height={floor.size[2]} scale={1}
    far={1.65} resolution={256} blur={1.8} color="#101721" opacity={0.66}
    frames={2} smooth={false} />;
}

export function StudioShadows({ scene }: { scene: Scene }) {
  const floor = scene.objects.find(o => !o.dynamic && o.shape === "box"
    && o.size[0] >= 4 && o.size[2] >= 4 && o.rotation.every(r => r === 0));
  const [x,y,z] = floor?.position ?? [0,0,0];
  return <AccumulativeShadows temporal frames={12} limit={12} resolution={512}
    position={[x, y + (floor?.size[1] ?? 0) * .5 + .012, z]}
    scale={floor ? Math.min(floor.size[0], floor.size[2]) : 12}
    color="#354055" colorBlend={2} opacity={0.64} alphaTest={0.88}>
    <RandomizedLight amount={3} position={[x - 3, y + 6, z + 3]}
      radius={1.6} intensity={1} ambient={0.45} mapSize={512} size={12} />
  </AccumulativeShadows>;
}
