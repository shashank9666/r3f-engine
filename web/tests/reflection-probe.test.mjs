import assert from "node:assert/strict";
import test from "node:test";
import { defaultReflectionProbe, reflectionSceneState } from "../src/ReflectionProbeSettings.ts";

test("world reflection settings survive serialization and may be disabled", () => {
  const state = { reflectionProbe: { ...defaultReflectionProbe, position: [1.25, 2, -4], resolution: 256 } };
  assert.deepEqual(reflectionSceneState.parse(JSON.parse(JSON.stringify(state))), state);
  assert.deepEqual(reflectionSceneState.parse({ reflectionProbe: null }), { reflectionProbe: null });
});

test("world reflection probe rejects unbounded positions, strength and texture sizes", () => {
  for (const patch of [{ position: [0, 2000, 0] }, { position: [0, 1] }, { strength: NaN },
    { strength: -1 }, { resolution: 4096 }, { resolution: 127 }, { captureEveryFrame: true }]) {
    assert.equal(reflectionSceneState.safeParse({ reflectionProbe: { ...defaultReflectionProbe, ...patch } }).success, false);
  }
});
