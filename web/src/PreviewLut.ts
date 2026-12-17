import { DataTexture, LinearFilter, RedFormat, UnsignedByteType, type Texture } from "three";
import { LUTCubeLoader } from "postprocessing";

export type PreviewLut = { kind: "curve" | "cube"; texture: Texture };

export function parsePreviewLut(source: string): PreviewLut {
  const one = /^\s*LUT_1D_SIZE[ \t]+(\d+)[ \t]*(?:#.*)?\r?$/m.exec(source);
  const three = /^\s*LUT_3D_SIZE[ \t]+(\d+)[ \t]*(?:\r?$)/m.exec(source);
  if (!one) {
    const edge = Number(three?.[1]);
    if (!Number.isInteger(edge) || edge < 2 || edge > 64) throw Error("Choose a 3D .cube LUT with 2-64 entries per axis or a single-curve 1D .cube LUT.");
    return { kind: "cube", texture: new LUTCubeLoader().parse(source) };
  }
  if (three) throw Error("Combined shaper and 3D LUTs are not supported.");
  const length = Number(one[1]);
  if (!Number.isInteger(length) || length < 2 || length > 4096)
    throw Error("Choose a 1D .cube LUT with 2-4096 entries.");
  const curve: number[] = [];
  let sizeCount = 0;
  for (const raw of source.split(/\r?\n/)) {
    const line = raw.replace(/#.*$/, "").trim();
    if (!line || /^TITLE[ \t]+/.test(line)) continue;
    const [key, ...args] = line.split(/\s+/);
    if (key === "LUT_1D_SIZE") {
      if (++sizeCount !== 1) throw Error("The 1D LUT declares multiple sizes.");
      continue;
    }
    if (key === "DOMAIN_MIN" || key === "DOMAIN_MAX" || key === "LUT_1D_INPUT_RANGE") {
      const expected = key === "LUT_1D_INPUT_RANGE" ? [0, 1] : Array(3).fill(key === "DOMAIN_MIN" ? 0 : 1);
      if (args.length !== expected.length || args.some((value,i) => Number(value) !== expected[i]))
        throw Error("The 1D LUT must use the standard 0-1 input domain.");
      continue;
    }
    const rgb = line.split(/\s+/).map(Number);
    if (rgb.length !== 3 || rgb.some(v => !Number.isFinite(v) || v < 0 || v > 1))
      throw Error("The 1D LUT must provide three finite 0-1 values per entry.");
    if (rgb.some(v => Math.abs(v - rgb[0]) > 1e-6))
      throw Error("This 1D effect needs the same curve for red, green and blue. Use a 3D LUT for independent channels.");
    if (curve.length >= length) throw Error("The 1D LUT has more entries than declared.");
    curve.push(rgb[0]);
  }
  if (curve.length !== length) throw Error("The 1D LUT entry count does not match its declared size.");

  // The pmndrs shader samples at normalized input values. Resampling at texture
  // centers avoids a half-texel bias when Three linearly filters the curve.
  const width = Math.max(1024, length);
  const samples = Uint8Array.from({length: width}, (_, i) => {
    const position = (i + .5) / width * (length - 1);
    const lo = Math.floor(position);
    return Math.round(255 * (curve[lo] + (curve[lo + 1] - curve[lo]) * (position - lo)));
  });
  const texture = new DataTexture(samples, width, 1, RedFormat, UnsignedByteType);
  texture.minFilter = texture.magFilter = LinearFilter;
  texture.needsUpdate = true;
  return { kind: "curve", texture };
}
