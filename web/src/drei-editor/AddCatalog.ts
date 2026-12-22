/** Placeable tools for the installed Drei version, not an export or demo gallery. */
export const dreiAddCatalog = {
  Mesh: {
    box: "Cube", sphere: "UV Sphere", plane: "Plane", circle: "Circle", cone: "Cone",
    cylinder: "Cylinder", capsule: "Capsule", torus: "Torus", torusKnot: "Torus Knot",
    ring: "Ring", tetrahedron: "Tetrahedron", octahedron: "Octahedron",
    icosahedron: "Icosphere", dodecahedron: "Dodecahedron", polyhedron: "Polyhedron",
    shape: "2D Shape", extrude: "Extruded Shape", lathe: "Lathe", metaballs: "Metaballs",
  },
  Curves: {
    line: "Polyline", quadratic: "Quadratic Bézier", cubic: "Cubic Bézier",
    spline: "Catmull–Rom Spline", tube: "Curve Tube", segments: "Line Segments",
  },
  "Text & Media": {
    text: "Text", text3d: "3D Text", label: "HTML Label", billboard: "Billboard",
    image: "Image Plane…", ktx2: "KTX2 Texture Plane…", svg: "SVG…", video: "Video Plane…",
    audio: "Positional Audio…", screenFeed: "Screen Feed", webcamFeed: "Webcam Feed", splat: "Gaussian Splat…", sprite: "Sprite Strip…",
    screenLabel: "Screen Label", sizedLabel: "Fixed-Size Label",
  },
  "World & Lighting": {
    sky: "Procedural Sky", stars: "Starfield", backdrop: "Studio Backdrop",
    spot: "Volumetric Spotlight", lightformer: "Lightformer", environment: "Studio Environment", hdri: "HDRI Environment…",
    contact: "Contact Shadows", shadow: "Shadow Card", grid: "Grid",
    accumulative: "Accumulated Shadow Catcher",
  },
  "Cameras & Probes": {
    perspective: "Perspective Camera", orthographic: "Orthographic Camera", reflection: "Reflection Probe", monitor: "Camera Monitor",
  },
  "Particles & Instances": {
    sparkle: "Sparkles", points: "Point Cloud", instances: "Instanced Mesh", sampled: "Surface Scatter",
  },
  "Material Objects": {
    wobble: "Wobble Mesh", distort: "Distorted Mesh", glass: "Transmission Glass",
    mirror: "Mirror Plane", crystal: "Refractive Crystal", gradient: "Gradient Plane", edges: "Mesh with Edges",
    outline: "Outlined Mesh", wireframe: "Wireframe Mesh", floating: "Floating Mesh",
  },
} as const;

type Catalog = typeof dreiAddCatalog;
export type DreiKind = { [G in keyof Catalog]: keyof Catalog[G] }[keyof Catalog];
export const mediaAccept: Partial<Record<DreiKind, string>> = {
  image: ".png,.jpg,.jpeg,.webp,.gif,.avif", ktx2: ".ktx2", hdri: ".hdr,.exr", svg: ".svg", video: ".mp4,.webm,.ogv",
  audio: ".wav,.mp3,.ogg,.m4a,.flac", splat: ".splat", sprite: ".png,.webp",
};
export function dreiLabel(kind: DreiKind) {
  for (const group of Object.values(dreiAddCatalog)) {
    const label = (group as Record<string,string>)[kind];
    if (label) return label;
  }
  return kind;
}
