import { schema as sceneSchema, type Scene } from "./scene.ts";

export const STUDIO_PROJECT_FILENAME = "project.json";
export const STUDIO_PROJECT_VERSION = 1;
const STUDIO_PROJECT_FORMAT = "r3f-studio-project";
const MAX_MANIFEST_BYTES = 32 * 1024 * 1024;
const MAX_BUNDLES = 4096;
const MAX_FILES = 16384;
const folders = {
  model: "models",
  media: "media",
  lut: "luts",
  overlay: "overlays",
  motion: "animations",
} as const;

export type StudioProjectAssetKind = keyof typeof folders;
export type StudioProjectAsset = { id: string; kind: StudioProjectAssetKind; files: File[] };
export type StudioProject<T = unknown> = { name: string; scene: Scene; state: T; assets: StudioProjectAsset[] };

type ManifestFile = { name: string; path: string; bytes: number };
type ManifestAsset = { id: string; kind: StudioProjectAssetKind; files: ManifestFile[] };
type ProjectManifest = { format: string; version: number; name: string; scene: Scene; state: unknown; assets: ManifestAsset[] };
type Picker = { showDirectoryPicker?: (settings: { mode: "read" | "readwrite"; id: string }) => Promise<FileSystemDirectoryHandle> };

export function supportsStudioProjectFolders() {
  return typeof window !== "undefined" && typeof (window as Picker).showDirectoryPicker === "function";
}

async function chooseFolder(mode: "read" | "readwrite") {
  if (!supportsStudioProjectFolders()) {
    throw Error("Project folders require a browser with the File System Access API, such as desktop Chrome or Edge.");
  }
  // Open the picker during the user's click so Chromium's activation is still live.
  return (window as Picker).showDirectoryPicker!({ mode, id: "r3f-studio-project" });
}

function object(value: unknown): Record<string, unknown> | undefined {
  if (value && typeof value === "object" && !Array.isArray(value)) return value as Record<string, unknown>;
  return undefined;
}

function projectName(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0 && value.length <= 128 && !/\p{Cc}/u.test(value);
}

function fileName(value: unknown): value is string {
  return typeof value === "string" && value.length > 0 && value.length <= 255 &&
    value !== "." && value !== ".." && !/[\\/:*?"<>|\p{Cc}]/u.test(value);
}

function assetId(value: unknown): value is string {
  return typeof value === "string" && /^[a-z0-9][a-z0-9._:-]{0,127}$/i.test(value);
}

function assetKind(value: unknown): value is StudioProjectAssetKind {
  return typeof value === "string" && Object.hasOwn(folders, value);
}

function safeLabel(name: string, fallback: string) {
  const clean = name.normalize("NFKD").replace(/\p{M}/gu, "").replace(/[^a-z0-9._-]+/gi, "-")
    .replace(/^[.-]+|[.-]+$/g, "").slice(0, 68).replace(/[.-]+$/g, "");
  return clean || fallback;
}

function diskPath(kind: StudioProjectAssetKind, bundleIndex: number, fileIndex: number, name: string) {
  const dot = name.lastIndexOf(".");
  const ext = dot >= 1 && /^[a-z0-9]{1,16}$/i.test(name.slice(dot + 1)) ? name.slice(dot) : "";
  const stem = safeLabel(ext ? name.slice(0, -ext.length) : name, "asset");
  return folders[kind] + "/" + String(bundleIndex + 1).padStart(4, "0") + "/" +
    String(fileIndex + 1).padStart(3, "0") + "-" + stem + ext;
}

function checkedManifest(value: unknown): ProjectManifest {
  const record = object(value);
  if (!record || record.format !== STUDIO_PROJECT_FORMAT || record.version !== STUDIO_PROJECT_VERSION)
    throw Error("This folder does not contain a supported R3F Studio project.");
  if (!projectName(record.name) || !Array.isArray(record.assets) || record.assets.length > MAX_BUNDLES || !Object.hasOwn(record, "state"))
    throw Error("Invalid project name, state, or asset list.");
  const scene = sceneSchema.safeParse(record.scene);
  if (!scene.success) {
    const issue = scene.error.issues[0];
    throw Error("Invalid project scene: " + (issue?.path.join(".") || "scene") + " (" + (issue?.message || "schema mismatch") + ").");
  }
  const assetIds = new Set<string>();
  let fileCount = 0;
  const assets = record.assets.map((candidate, bundleIndex): ManifestAsset => {
    const row = object(candidate);
    if (!row || !assetId(row.id) || assetIds.has(row.id) || !assetKind(row.kind) ||
      !Array.isArray(row.files) || row.files.length === 0 || row.files.length > MAX_FILES - fileCount)
      throw Error("Invalid project asset bundle at position " + (bundleIndex + 1) + ".");
    const { id, kind } = row;
    assetIds.add(id);
    fileCount += row.files.length;
    const names = new Set<string>();
    const files = row.files.map((candidateFile, fileIndex): ManifestFile => {
      const file = object(candidateFile);
      if (!file || !fileName(file.name) || names.has(file.name.toLowerCase()) || typeof file.bytes !== "number" ||
        !Number.isSafeInteger(file.bytes) || file.bytes < 0 || file.path !== diskPath(kind, bundleIndex, fileIndex, file.name))
        throw Error("Invalid file in project asset " + id + ".");
      names.add(file.name.toLowerCase());
      return { name: file.name, path: file.path, bytes: file.bytes };
    });
    return { id, kind, files };
  });
  return { format: STUDIO_PROJECT_FORMAT, version: STUDIO_PROJECT_VERSION, name: record.name, scene: scene.data, state: record.state, assets };
}

async function tryExists(folder: FileSystemDirectoryHandle, name: string) {
  try { await folder.getDirectoryHandle(name); return true; }
  catch (e) {
    if (e instanceof DOMException && e.name === "NotFoundError") return false;
    if (e instanceof DOMException && e.name === "TypeMismatchError") return true;
    throw e;
  }
}

async function createProjectDirectory(parent: FileSystemDirectoryHandle, name: string) {
  // Save As, not overwrite: a new subdirectory is created in the user-selected parent.
  const basename = safeLabel(name, "Untitled") + ".r3f-project";
  let candidate = basename;
  while (await tryExists(parent, candidate)) {
    candidate = basename.replace(/\.r3f-project$/, "") + "-" + crypto.randomUUID().slice(0, 8) + ".r3f-project";
  }
  return parent.getDirectoryHandle(candidate, { create: true });
}

async function writeFile(root: FileSystemDirectoryHandle, path: string, data: Blob) {
  const segments = path.split("/");
  const name = segments.pop()!;
  let folder = root;
  for (const segment of segments) folder = await folder.getDirectoryHandle(segment, { create: true });
  const handle = await folder.getFileHandle(name, { create: true });
  const writable = await handle.createWritable();
  try { await writable.write(data); await writable.close(); }
  catch (e) { await writable.abort().catch(() => {}); throw e; }
}

async function readFile(root: FileSystemDirectoryHandle, path: string) {
  const segments = path.split("/");
  const name = segments.pop()!;
  let folder = root;
  for (const segment of segments) folder = await folder.getDirectoryHandle(segment);
  return (await folder.getFileHandle(name)).getFile();
}

/** Saves a fresh, editable project beneath the selected parent; it never overwrites another project. */
export async function saveStudioProjectFolder<T>(project: StudioProject<T>): Promise<void> {
  const parent = await chooseFolder("readwrite");
  const manifest = checkedManifest({
    format: STUDIO_PROJECT_FORMAT,
    version: STUDIO_PROJECT_VERSION,
    name: project.name,
    scene: project.scene,
    state: project.state ?? null,
    assets: project.assets.map(({ id, kind, files }, bundleIndex) => ({
      id, kind, files: files.map((file, fileIndex) => ({
        name: file.name, bytes: file.size, path: diskPath(kind, bundleIndex, fileIndex, file.name),
      })),
    })),
  });
  const json = JSON.stringify(manifest, (_key, value: unknown) => {
    if (value instanceof Blob || typeof value === "function" ||
      (typeof value === "number" && !Number.isFinite(value))) throw Error("Project settings must be JSON data; store source files in asset bundles.");
    return value;
  }, 2);
  const manifestBlob = new Blob([json + "\n"], { type: "application/json" });
  if (manifestBlob.size > MAX_MANIFEST_BYTES) throw Error("Project metadata is too large.");
  const root = await createProjectDirectory(parent, manifest.name);
  for (const [i, bundle] of manifest.assets.entries()) {
    for (const [j, file] of bundle.files.entries()) await writeFile(root, file.path, project.assets[i].files[j]);
  }
  // A failed/partial save does not advertise a complete project.
  await writeFile(root, STUDIO_PROJECT_FILENAME, manifestBlob);
}

/** Opens only the selected project directory, validating paths before reading its bundled files. */
export async function openStudioProjectFolder<T = unknown>(): Promise<StudioProject<T>> {
  const root = await chooseFolder("read");
  let file: File;
  try { file = await readFile(root, STUDIO_PROJECT_FILENAME); }
  catch (e) {
    if (e instanceof DOMException && e.name === "NotFoundError")
      throw Error("Select the .r3f-project directory that contains project.json, not its parent.");
    throw e;
  }
  if (file.size > MAX_MANIFEST_BYTES) throw Error("Project metadata is too large.");
  let raw: unknown;
  try { raw = JSON.parse(await file.text()); }
  catch { throw Error("project.json is not valid JSON."); }
  const manifest = checkedManifest(raw);
  const assets: StudioProjectAsset[] = [];
  for (const asset of manifest.assets) {
    const files: File[] = [];
    for (const entry of asset.files) {
      let data: File;
      try { data = await readFile(root, entry.path); }
      catch (e) {
        if (e instanceof DOMException && e.name === "NotFoundError")
          throw Error("Project asset is missing: " + entry.path);
        throw e;
      }
      if (data.size !== entry.bytes) throw Error("Project asset size does not match: " + entry.path);
      files.push(new File([data], entry.name, { type: data.type, lastModified: data.lastModified }));
    }
    assets.push({ id: asset.id, kind: asset.kind, files });
  }
  return { name: manifest.name, scene: manifest.scene, state: manifest.state as T, assets };
}
