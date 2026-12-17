import { z } from "zod";
import { validFractureMesh } from "./FractureMesh.ts";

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
const nodeRef = z.int().min(1).max(32).nullable();
const nodeKind = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("color"), rgb: z.tuple([byte, byte, byte]) }),
  z.strictObject({ kind: z.literal("scalar"), value: z.number().min(0).max(16) }),
  z.strictObject({ kind: z.literal("tint"), color: nodeRef, strength: nodeRef }),
  z.strictObject({ kind: z.literal("multiply"), a: nodeRef, b: nodeRef }),
]);
const material = z.strictObject({
  nodes: z.array(z.strictObject({
    id: z.int().min(1).max(32),
    position: z.tuple([z.number().min(-4000).max(4000), z.number().min(-4000).max(4000)]),
    node: nodeKind,
  })).max(32),
  output: z.tuple([nodeRef, nodeRef, nodeRef, nodeRef, nodeRef]),
});
type RGB = [number, number, number];
type MaterialValue = number | RGB;
const linear = (c: RGB): RGB => c.map(v => Math.pow(v / 255, 2.2)) as RGB;
export function materialSurface(g: z.infer<typeof material>, base: RGB) {
  const nodes = new Map(g.nodes.map(n => [n.id, n.node] as const));
  if (nodes.size !== g.nodes.length) throw Error("Duplicate material node IDs.");
  const done = new Map<number, MaterialValue>();
  const active = new Set<number>();
  const rgb = (v: MaterialValue): RGB => {
    if (typeof v === "number") throw Error("Expected a Color pin.");
    return v;
  };
  const scalar = (v: MaterialValue): number => {
    if (typeof v !== "number") throw Error("Expected a Scalar pin.");
    return v;
  };
  function evaluate(id: number): MaterialValue {
    const previous = done.get(id);
    if (previous !== undefined) return previous;
    if (active.has(id)) throw Error("Material graph contains a cycle.");
    const node = nodes.get(id);
    if (!node) throw Error("Material link references a missing node.");
    active.add(id);
    let v: MaterialValue;
    if (node.kind === "scalar") v = node.value;
    else if (node.kind === "color") v = linear(node.rgb);
    else if (node.kind === "tint") {
      const tint = node.color === null ? [1, 1, 1] : rgb(evaluate(node.color));
      const gain = node.strength === null ? 1 : scalar(evaluate(node.strength));
      v = tint.map(c => Math.min(16, c * gain)) as RGB;
    } else {
      const a = node.a === null ? 1 : scalar(evaluate(node.a));
      const b = node.b === null ? 1 : scalar(evaluate(node.b));
      v = Math.min(16, a * b);
    }
    active.delete(id);
    done.set(id, v);
    return v;
  }
  for (const id of nodes.keys()) evaluate(id);
  const col = (i: number, fallback: RGB) => g.output[i] === null ? fallback : rgb(evaluate(g.output[i]!));
  const num = (i: number, fallback: number) => g.output[i] === null ? fallback : scalar(evaluate(g.output[i]!));
  const gain = num(4, 1);
  return {
    color: col(0, linear(base)).map(v => Math.min(1, v)) as RGB,
    metallic: Math.min(1, num(1, 0)),
    roughness: Math.max(0.06, Math.min(1, num(2, 0.5))),
    emission: col(3, [0, 0, 0]).map(v => Math.min(16, v * gain)) as RGB,
  };
}

const postSettings = z.strictObject({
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
      hue_shift_deg: z.number().min(-180).max(180).optional(),
      brightness: z.number().min(-1).max(1).optional(),
      grayscale: fraction.optional(),
      sepia: fraction.optional(),
      gamma: z.number().min(0.25).max(4).optional(),
      color_depth: z.int().min(2).max(8).optional(),
      pixelation: z.number().min(0).max(32).optional(),
      scanlines: fraction.optional(),
      dot_screen: fraction.optional(),
      tilt_shift: fraction.optional(),
      depth_debug: fraction.optional(),
      depth_outline: fraction.optional(),
    });

const volume = z.discriminatedUnion("kind",[
  z.strictObject({kind:z.literal("blocking")}),
  z.strictObject({kind:z.literal("camera_blocking")}),
  z.strictObject({kind:z.literal("physics"),gravity_y:z.number().min(-50).max(50)}),
  z.strictObject({kind:z.literal("trigger")}),
  z.strictObject({kind:z.literal("kill_z")}),
  z.strictObject({kind:z.literal("post_process"),settings:postSettings}),
  z.strictObject({kind:z.literal("cull_distance"),distance_m:z.number().min(1).max(750)}),
]);
const fractureFace = z.strictObject({
  vertices: z.array(vector(-0.5001, 0.5001)).min(3).max(64),
  interior: z.boolean(),
});
const fractureMesh = z.strictObject({faces:z.array(fractureFace).min(4).max(64)})
  .refine(validFractureMesh, "Fracture faces must bound a closed convex solid");
const object = z.strictObject({
  name,
  shape: z.enum(["sphere", "box", "sphere_octant", "sphere_octant_mirrored"]),
  position: vector(-1000, 1000),
  rotation: vector(-360, 360),
  size: vector(0.05, 100),
  color: z.tuple([byte, byte, byte]),
  dynamic: z.boolean(),
  material: material.optional(),
  animate_in_physics: z.boolean().optional(),
  collision_shape: z.enum(["automatic", "box_bounds"]).optional(),
  fracture_mesh: fractureMesh.optional(),
  fracture_bond: z.strictObject({
    group:z.int().min(1).max(4294967295), break_impulse:z.number().min(.01).max(10_000_000),
  }).optional(),
  contact_signal: z.boolean().optional(),
  blueprint: z.int().min(1).max(4294967295).nullable().optional(),
  volume: volume.nullable().optional(),
  friction: fraction,
  restitution: fraction,
  keys: z.array(key).optional(),
}).superRefine((o, ctx) => {
  if (o.fracture_mesh && (o.shape!=="box" || o.volume))
    ctx.addIssue({code:"custom",path:["fracture_mesh"],message:"A fracture mesh needs a solid box-derived actor"});
  if (o.fracture_bond && (!o.fracture_mesh || !o.dynamic || o.animate_in_physics))
    ctx.addIssue({code:"custom",path:["fracture_bond"],message:"Only dynamic fracture chunks can be bonded"});
  if (!o.material) return;
  try { materialSurface(o.material, o.color); }
  catch (error) { ctx.addIssue({code: "custom", path: ["material"], message: String(error)}); }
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

// Graphs remain native-only. Validate their data shape so web can preview the same level geometry without executing its logic.
const bpId = z.int().min(1).max(4294967295);
const coordinate = z.number().min(-10000).max(10000);
const blueprintOp = z.discriminatedUnion("kind", [
  z.strictObject({kind:z.literal("begin_play")}),
  z.strictObject({kind:z.literal("tick")}),
  z.strictObject({kind:z.literal("begin_overlap")}),
  z.strictObject({kind:z.literal("end_overlap")}),
  z.strictObject({kind:z.literal("print"),text:z.string()}),
  z.strictObject({kind:z.literal("set_gravity"),y:z.number().min(-50).max(50)}),
  z.strictObject({kind:z.literal("impulse"),xyz:vector(-1000,1000)}),
]);
const blueprintGraph = z.strictObject({
  nodes:z.array(z.strictObject({id:bpId,at:z.tuple([coordinate,coordinate]),op:blueprintOp})),
  links:z.array(z.strictObject({from:bpId,to:bpId})),
});
const blueprintLibrary = z.strictObject({
  classes:z.array(z.strictObject({id:bpId,name,kind:z.enum(["actor","game_mode"]),template:object.nullable().optional(),graph:blueprintGraph})),
  level:blueprintGraph,
  project_mode:bpId.nullable(),
  world_mode:bpId.nullable(),
});

export const schema = z.strictObject({
  version: z.literal(1),
  name,
  objects: z.array(object).max(256),
  gravity_y: z.number().min(-50).max(50).nullable().optional(),
  blueprints: blueprintLibrary.optional(),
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
    cloud_base_m: z.number().min(45).max(650).optional(),
    weather: z.strictObject({
      precipitation: z.enum(["off","rain","snow","hail","dust","sleet"]).optional(),
      rate: z.number().min(0).max(1).optional(),
      particle_scale: z.number().min(0.25).max(3).optional(),
      wind_mps: z.number().min(0).max(45).optional(),
      wind_azimuth: z.number().min(-180).max(180).optional(),
      gust: z.number().min(0).max(1).optional(),
      lightning: z.number().min(0).max(1).optional(),
      wetness: z.number().min(0).max(1).optional(),
      tornado: z.number().min(0).max(1).optional(),
      tornado_x: z.number().min(-512).max(512).optional(),
      tornado_z: z.number().min(-512).max(512).optional(),
    }).optional(),
    post: postSettings.optional(),
  }).optional(),
  landscape: z.strictObject({
    heights: z.array(z.number().min(-8).max(14)).length(1089),
    size_m: z.number().min(8).max(512).optional(),
    depth_m: z.number().min(8).max(512).nullable().optional(),
    cliff_depth_m: z.number().min(0.25).max(24).nullable().optional(),
    components: z.int().refine((v) => [1, 2, 4, 8].includes(v)).optional(),
    pale_basin: z.boolean().optional(),
    surface: z.strictObject({
      checker_size_m: z.number().min(0.02).max(8).optional(),
      grid_step_m: z.number().min(0.1).max(16).optional(),
      light_srgb: z.tuple([byte,byte,byte]).optional(),
      dark_srgb: z.tuple([byte,byte,byte]).optional(),
    }).optional(),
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
}).superRefine((scene,ctx)=>{
  const groups=new Map<number,number>();
  scene.objects.forEach((actor,i)=>{
    const bond=actor.fracture_bond;
    if(!bond) return;
    if(groups.has(bond.group) && groups.get(bond.group)!==bond.break_impulse)
      ctx.addIssue({code:"custom",path:["objects",i,"fracture_bond"],message:"All chunks in a group need the same break impulse"});
    groups.set(bond.group,bond.break_impulse);
  });
});

export type Scene = z.infer<typeof schema>;
export type SceneObject = z.infer<typeof object>;
