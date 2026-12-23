/** FXAA/SMAA are exclusive with composer MSAA. An explicit MSAA choice must
 * keep the composer alive even when no other post effects are enabled. */
export function previewMsaa({ hdr, bypass, fxaa, smaa, maxSamples, samples, explicit }: {
  hdr: boolean; bypass: boolean; fxaa: boolean; smaa: boolean; maxSamples: number; samples: number; explicit: boolean;
}) {
  const sampleCount = hdr && !fxaa && !smaa ? Math.max(0, Math.min(maxSamples, bypass ? 2 : samples)) : 0;
  return { sampleCount, activateComposer: !bypass && explicit && sampleCount > 0 };
}
