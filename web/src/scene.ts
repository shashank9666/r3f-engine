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
}).refine(
  (o) => o.shape !== "sphere" || o.size.every((d) => d === o.size[0]),
  "A sphere needs three equal diameters",
);

export const schema = z.strictObject({
  version: z.literal(1),
  name,
  objects: z.array(object).max(256),
});

export type Scene = z.infer<typeof schema>;
export type SceneObject = z.infer<typeof object>;
