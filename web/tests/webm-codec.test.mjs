import assert from "node:assert/strict";
import test from "node:test";
import { chooseWebmCodec } from "../src/WebmCodec.ts";

test("prefers VP8 over VP9 for a canvas recording, with Opus for audio", () => {
  assert.equal(chooseWebmCodec(() => true, false), "video/webm;codecs=vp8");
  assert.equal(chooseWebmCodec(() => true, true), "video/webm;codecs=vp8,opus");
});

test("supports VP9 and generic WebM on clients that do not advertise VP8", () => {
  assert.equal(chooseWebmCodec(m => m.includes("vp9"), false), "video/webm;codecs=vp9");
  assert.equal(chooseWebmCodec(m => m === "video/webm", true), "video/webm");
  assert.equal(chooseWebmCodec(() => false, false), undefined);
});
