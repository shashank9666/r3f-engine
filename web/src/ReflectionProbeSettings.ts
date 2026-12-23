import { z } from "zod";

const coordinate = z.number().min(-1000).max(1000);
export const reflectionProbeSchema = z.strictObject({
  position: z.tuple([coordinate, coordinate, coordinate]),
  strength: z.number().min(0).max(2),
  resolution: z.union([z.literal(64), z.literal(128), z.literal(256)]),
});
export type ReflectionProbeSettings = z.infer<typeof reflectionProbeSchema>;
export const defaultReflectionProbe: ReflectionProbeSettings = { position: [0, 1, 0], strength: 0.65, resolution: 128 };

export const reflectionSceneState = z.strictObject({
  reflectionProbe: reflectionProbeSchema.nullable(),
});
