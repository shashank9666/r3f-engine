import { z } from "zod";

function vector(min: number, max: number) {
  const value = z.number().min(min).max(max);
  return z.tuple([value, value, value]);
}

const byte = z.int().min(0).max(255);
const name = z.string().refine(
  (value) => value.trim().length > 0 && Array.from(value).length <= 64 && !/\p{Cc}/u.test(value),
  "Expected a name with 1–64 printable characters",
);
const fraction = z.number().min(0).max(1);
const key = z.strictObject({
  frame: z.int().min(0).max(36000),
  position: vector(-1000, 1000),
  rotation: vector(-360, 360),
  size: vector(0.05, 100),
});
const object = z.strictObject({
  name,
  shape: z.enum(["sphere", "box"]),
  position: vector(-1000, 1000),
  rotation: vector(-360, 360),
  size: vector(0.05, 100),
  color: z.tuple([byte, byte, byte]),
  dynamic: z.boolean(),
  friction: fraction,
  restitution: fraction,
  keys: z.array(key).optional(),
}).refine(
  (o) => o.shape !== "sphere" || [o.size, ...(o.keys ?? []).map((k) => k.size)]
    .every((size) => size.every((d) => d === size[0])),
  "A sphere needs three equal diameters",
).refine(
  (o) => !o.keys || o.keys.every((k, i, keys) => i === 0 || k.frame > keys[i - 1].frame),
  "Keyframes must have unique frames in ascending order",
);

export const schema = z.strictObject({
  version: z.literal(1),
  name,
  objects: z.array(object).max(256),
  lighting: z.strictObject({
    tone_mapping: z.enum(["none", "aces", "neutral"]).optional(),
    exposure_ev: z.number().min(-6).max(6).optional(),
    sky_brightness: z.number().min(0).max(4).optional(),
    sun_azimuth: z.number().min(-180).max(180).optional(),
    sun_elevation: z.number().min(-90).max(90).optional(),
  }).optional(),
  shot_camera: z.strictObject({
    focus: vector(-10000, 10000),
    yaw: z.number().min(-3.1415927410125732).max(3.1415927410125732),
    pitch: z.number().min(-1.571000099182129).max(1.571000099182129),
    radius: z.number().min(0.4).max(750),
  }).nullable().optional(),
});

export type Scene = z.infer<typeof schema>;
export type SceneObject = z.infer<typeof object>;
