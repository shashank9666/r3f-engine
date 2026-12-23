/** Probe MIME support, but prefer VP8: Windows Chrome can advertise VP9 while
 * returning an empty canvas recording. Keep VP9 as a compatibility fallback. */
export function chooseWebmCodec(supports: (mime: string) => boolean, audio: boolean) {
  const codecs = audio ? ["vp8,opus", "vp9,opus"] : ["vp8", "vp9"];
  return [...codecs.map(codec => "video/webm;codecs=" + codec), "video/webm"].find(supports);
}
