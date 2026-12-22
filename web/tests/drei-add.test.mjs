import test from "node:test";
import assert from "node:assert/strict";
import { dreiAddCatalog, dreiLabel, mediaAccept } from "../src/drei-editor/AddCatalog.ts";

const entries = Object.values(dreiAddCatalog).flatMap(group => Object.entries(group));
const keys = new Set(entries.map(([key]) => key));

test("Drei Add exposes unique discoverable scene tools, not lab labels", () => {
  assert.equal(keys.size, entries.length);
  assert.equal(new Set(entries.map(([,label]) => label.toLocaleLowerCase())).size, entries.length);
  for (const [key,label] of entries) {
    assert.equal(dreiLabel(key), label);
    assert.doesNotMatch(label, /\blab\b|demo|exports/i);
  }
});
test("file-based Drei tools declare local pickers and formats", () => {
  for (const [key,label] of entries) assert.equal(label.endsWith("…"), Boolean(mediaAccept[key]));
  for (const key of Object.keys(mediaAccept)) {
    assert.ok(keys.has(key));
    assert.match(mediaAccept[key], /^(\.[a-z0-9]+)(,\.[a-z0-9]+)*$/);
  }
  assert.equal(mediaAccept.splat, ".splat");
  assert.equal(mediaAccept.ktx2, ".ktx2");
  assert.equal(mediaAccept.hdri, ".hdr,.exr");
  assert.equal(mediaAccept.screenFeed, undefined);
  assert.equal(mediaAccept.webcamFeed, undefined);
});
