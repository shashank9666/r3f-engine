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
const easing = z.enum(["linear","smooth","hold","ease_in","ease_out","ease_in_out"]).optional();
const increasing = (keys: {frame: number}[]) => keys.every((key,i)=>i===0 || key.frame>keys[i-1].frame);
const frame = z.int().min(0).max(36000);
const camera = z.strictObject({
  focus: vector(-10000, 10000),
  yaw: z.number().min(-3.1415927410125732).max(3.1415927410125732),
  pitch: z.number().min(-1.571000099182129).max(1.571000099182129),
  radius: z.number().min(0.4).max(750),
});
const joint = z.strictObject({
  name,
  parent: z.int().min(0).nullable(),
  offset: vector(-100,100),
  rotation: vector(-360,360),
  part_center: vector(-100,100),
  size: vector(0.05,100),
  color: z.tuple([byte,byte,byte]),
  keys: z.array(z.strictObject({frame,rotation:vector(-360,360),easing})).refine(increasing).optional(),
});
const key = z.strictObject({
  frame: z.int().min(0).max(36000),
  easing,
  position: vector(-1000, 1000),
  rotation: vector(-360, 360),
  size: vector(0.05, 100),
});
const object = z.strictObject({
  name,
  shape: z.enum(["sphere", "box", "sphere_octant", "sphere_octant_mirrored"]),
  position: vector(-1000, 1000),
  rotation: vector(-360, 360),
  size: vector(0.05, 100),
  color: z.tuple([byte, byte, byte]),
  dynamic: z.boolean(),
  animate_in_physics: z.boolean().optional(),
  contact_signal: z.boolean().optional(),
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
).refine(
  (o) => !o.animate_in_physics || (!o.dynamic && (o.keys ?? []).every(
    (k, _i, keys) => k.size.every((axis, i) => axis === keys[0].size[i]),
  )),
  "An animated collider needs a non-dynamic body and constant size",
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
    sun_strength: z.number().min(0).max(8).optional(),
    use_sun_temperature: z.boolean().optional(),
    sun_temperature_k: z.number().min(1700).max(12000).optional(),
    sun_disk: z.boolean().optional(),
    sun_source_angle_deg: z.number().min(0.1).max(5).optional(),
    fog_density: z.number().min(0).max(0.08).optional(),
    cloud_cover: z.number().min(0).max(1).optional(),
    post: z.strictObject({
      enabled: z.boolean().optional(),
      saturation: z.number().min(0).max(2).optional(),
      contrast: z.number().min(0).max(2).optional(),
      vignette_intensity: z.number().min(0).max(1).optional(),
      vignette_radius: z.number().min(0).max(1).optional(),
      motion_blur: z.number().min(0).max(1).optional(),
      bloom_intensity: z.number().min(0).max(2).optional(),
      bloom_threshold: z.number().min(0).max(4).optional(),
      dof_strength: z.number().min(0).max(1).optional(),
      focus_distance: z.number().min(0.1).max(500).optional(),
      focus_range: z.number().min(0.1).max(60).optional(),
      ambient_occlusion: z.number().min(0).max(1).optional(),
      film_grain: z.number().min(0).max(1).optional(),
      chromatic_aberration: z.number().min(0).max(1).optional(),
      sharpen: z.number().min(0).max(1).optional(),
      lens_distortion: z.number().min(-1).max(1).optional(),
      fxaa: z.boolean().optional(),
      vignette_softness: z.number().min(0.01).max(1).optional(),
    }).optional(),
  }).optional(),
  landscape: z.strictObject({
    heights: z.array(z.number().min(-8).max(14)).length(1089),
    size_m: z.number().min(8).max(512).optional(),
    components: z.int().refine((v) => [1, 2, 4, 8].includes(v)).optional(),
    pale_basin: z.boolean().optional(),
    hlod_distance: z.number().min(10).max(200).nullable().optional(),
    trees: z.array(z.int().min(0).max(575))
      .refine((ids) => ids.every((id, i) => i === 0 || id > ids[i - 1]), "Foliage cells must be sorted and unique")
      .optional(),
  }).nullable().optional(),
  shot_camera: camera.nullable().optional(),
  bookmarks: z.array(z.strictObject({
    slot: z.int().min(1).max(9),
    camera,
    projection: z.enum(["perspective", "top", "bottom", "front", "back", "left", "right"]),
    fov_deg: z.number().min(15).max(110).nullable().optional(),
  })).max(9).refine(marks => marks.every((mark,i) => i === 0 || marks[i-1].slot < mark.slot)).optional(),
  camera_keys: z.array(z.strictObject({frame,camera,easing})).refine(increasing).optional(),
  rig: z.strictObject({
    name, position: vector(-1000,1000),
    joints: z.array(joint).min(1).max(64).refine(
      (joints)=>joints.every((j,i)=>i===0 ? j.parent===null : j.parent!==null && j.parent<i),
      "Expected a single parent-first rig hierarchy"),
  }).nullable().optional(),
});

export type Scene = z.infer<typeof schema>;
export type SceneObject = z.infer<typeof object>;
