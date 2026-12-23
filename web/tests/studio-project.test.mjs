import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { openStudioProjectFolder, saveStudioProjectFolder, STUDIO_PROJECT_FILENAME, supportsStudioProjectFolders } from "../src/StudioProject.ts";

const scene = JSON.parse(await readFile(new URL("../../scenes/drop-yard.json", import.meta.url), "utf8"));

class Folder {
  dirs = new Map();
  files = new Map();

  async getDirectoryHandle(name, { create = false } = {}) {
    if (this.files.has(name)) throw new DOMException("File is not a directory", "TypeMismatchError");
    if (!this.dirs.has(name)) {
      if (!create) throw new DOMException("Directory not found", "NotFoundError");
      this.dirs.set(name, new Folder());
    }
    return this.dirs.get(name);
  }

  async getFileHandle(name, { create = false } = {}) {
    if (this.dirs.has(name)) throw new DOMException("Directory is not a file", "TypeMismatchError");
    if (!this.files.has(name) && !create) throw new DOMException("File not found", "NotFoundError");
    return {
      getFile: async () => new File([this.files.get(name)], name),
      createWritable: async () => {
        let data;
        return {
          write: async value => { data = value; },
          abort: async () => { data = undefined; },
          close: async () => { this.files.set(name, data); },
        };
      },
    };
  }
}

function picker(t, target) {
  const old = globalThis.window;
  t.after(() => { if (old === undefined) delete globalThis.window; else globalThis.window = old; });
  const request = [];
  globalThis.window = { showDirectoryPicker: async options => { request.push(options); return target.current; } };
  return request;
}

test("project folder round-trips scene, state, grouped source files, names and bytes", async t => {
  const parent = new Folder();
  const target = { current: parent };
  const pickerCalls = picker(t, target);
  const state = { viewport: "rendered", effects: { bloom: 0.7 }, items: [{ id: 1, name: "Model" }] };
  const project = {
    name: "Drop Yard 1",
    scene,
    state,
    assets: [
      { id: "model:1", kind: "model", files: [new File(["model"], "shapes.gltf"), new File(["bytes"], "mesh data.bin")] },
      { id: "source:1", kind: "media", files: [new File(["frame"], "Frame 1.png")] },
      { id: "grade", kind: "lut", files: [new File(["lut"], "look.cube")] },
      { id: "title", kind: "overlay", files: [new File(["overlay"], "Title.png")] },
      { id: "motion", kind: "motion", files: [new File(["motion"], "Dance.vrma")] },
    ],
  };
  assert.equal(supportsStudioProjectFolders(), true);
  await saveStudioProjectFolder(project);
  const root = parent.dirs.get("Drop-Yard-1.r3f-project");
  assert.ok(root.files.has(STUDIO_PROJECT_FILENAME));
  assert.deepEqual(new Set(root.dirs.keys()), new Set(["models", "media", "luts", "overlays", "animations"]));
  assert.deepEqual([...root.dirs.get("models").dirs.get("0001").files.keys()], ["001-shapes.gltf", "002-mesh-data.bin"]);
  target.current = root;
  const opened = await openStudioProjectFolder();
  assert.equal(opened.name, project.name);
  assert.equal(opened.scene.name, scene.name);
  assert.deepEqual(opened.state, state);
  assert.deepEqual(opened.assets.map(x => [x.kind, x.files.map(f => f.name)]), project.assets.map(x => [x.kind, x.files.map(f => f.name)]));
  assert.equal(await opened.assets[0].files[1].text(), "bytes");
  assert.deepEqual(pickerCalls.map(x => x.mode), ["readwrite", "read"]);

  target.current = parent;
  await saveStudioProjectFolder({ ...project, assets: [], state: {} });
  assert.equal(parent.dirs.size, 2);
  assert.equal((await root.files.get(STUDIO_PROJECT_FILENAME).text()).includes("Frame 1.png"), true);
});

test("rejects traversal entries, wrong level, and missing asset payloads", async t => {
  const parent = new Folder();
  const target = { current: parent };
  picker(t, target);
  const assets = [{ id: "thing", kind: "model", files: [new File(["model"], "person.glb")] }];
  await saveStudioProjectFolder({ scene, name: "scene", state: {}, assets });
  await assert.rejects(openStudioProjectFolder(), /contains project.json/);
  const root = parent.dirs.get("scene.r3f-project");
  target.current = root;
  const saved = root.files.get(STUDIO_PROJECT_FILENAME);
  const manifest = JSON.parse(await saved.text());
  manifest.assets[0].files[0].path = "../unrelated.glb";
  root.files.set(STUDIO_PROJECT_FILENAME, new Blob([JSON.stringify(manifest)]));
  await assert.rejects(openStudioProjectFolder(), /Invalid file/);
  root.files.set(STUDIO_PROJECT_FILENAME, saved);
  root.dirs.get("models").dirs.get("0001").files.clear();
  await assert.rejects(openStudioProjectFolder(), /is missing/);
});
