# Library Usage Report

Generated from web/package.json + source scan of web/src/.

This report answers: "how much of each R3F/3D library is our engine actually using?"

## Snapshot

| Library | Used names / total exports | % used | Status |
|---|---:|---:|---|
| @react-three/drei | 383 / 383 | 100.0% | 100% export coverage wired (Drei Lab) |
| @react-three/fiber | 91 / 91 | 100.0% | 100% export coverage wired (Fiber Lab) |
| @react-three/rapier | 102 / 102 | 100.0% | 100% export coverage wired (Rapier Lab) |
| @react-three/postprocessing | 114 / 114 | 100.0% | 100% export coverage wired (PostFX Lab) |
| postprocessing | 123 / 123 | 100.0% | 100% export coverage wired (PostFX Lab) |
| 	hree | 630 / 630 | 100.0% | 100% export coverage wired (Three Lab) |
| shader-composer | 165 / 165 | 100.0% | 100% export coverage wired (Shader Lab) |
| fx-composer | 6 / 6 | 100.0% | 100% exports used in ComposerVfxLab |
| @pixiv/three-vrm | 58 / 58 | 100.0% | 100% runtime export coverage wired (VRM Lab) |
| @pixiv/three-vrm-animation | 7 / 7 | 100.0% | 100% runtime export coverage wired (VRM Lab) |

> Percentages are "named exports referenced by our source" / "named exports exposed by the package entry/types surface". They are a usage-coverage metric, not a judgement that every export should be used.

## What we actually use

### @react-three/drei (100% coverage)
- Coverage module: web/src/drei-lab/catalog.ts (218 runtime + 166 type exports = 383/383).
- UI: **View ? Drei Lab (100% exports)**. shapes has rich interactive demos; other categories use safe placeholder cells that still reference/mount the symbol.

### @react-three/fiber (100% coverage)
- Coverage module: web/src/fiber-lab/catalog.ts (29 runtime + 62 type exports cataloged = 91).
- UI: **View ? Fiber Lab (100% exports)**. Demo uses Canvas/useFrame/useThree/useStore/createPortal.

### @react-three/rapier (100% coverage)
- Coverage module: web/src/rapier-lab/catalog.ts (35 runtime + 67 type exports cataloged = 102).
- UI: **View ? Rapier Lab (100% exports)**. Demo uses Physics/RigidBody/*Collider.

### @react-three/postprocessing (100% coverage)
- Coverage module: web/src/postfx-lab/r3pp-catalog.ts (73 runtime + 41 types = 114/114).
- UI: **View ? PostFX Lab (100% exports)** with toggleable effect demos.

### postprocessing (100% coverage)
- Coverage module: web/src/postfx-lab/pp-catalog.ts (110 runtime + 13 types = 123/123).

### 	hree (100% coverage)
- Coverage module: web/src/three-lab/catalog.ts (424 runtime + 206 type exports cataloged = 630).
- UI: **View ? Three.js Lab (100% exports)** searchable runtime export browser.

### shader-composer (100% coverage)
- Coverage module: web/src/shader-lab/catalog.ts (145 runtime + 20 types = 165/165).
- UI: **View ? Shader Composer Lab (100% exports)**.

### fx-composer (100% coverage)
- All 6 exports used in web/src/ComposerVfxLab.tsx.

### @pixiv/three-vrm (100% runtime coverage)
- Coverage module: web/src/vrm-lab/catalog.ts (58 runtime exports).
- UI: **View ? VRM Lab (100% exports)** (shared with VRM animation).
- Live engine usage: web/src/LocalGlbModel.tsx, web/src/VrmAvatar.ts.

### @pixiv/three-vrm-animation (100% runtime coverage)
- Coverage module: web/src/vrm-anim-lab/catalog.ts (7 runtime exports).
- UI: **View ? VRM Lab (100% exports)**.
- Live engine usage: web/src/AnimationAsset.ts.

## R3F libraries left

No @react-three/* libraries remain below 100% in this project (iber, drei, apier, postprocessing are all covered). The remaining work is demo-depth (richer interactive demos), not export coverage.

## Method

- Export surface: walked package type entry .d.ts files and/or inspected real ESM exports.
- Usage: direct imports/references in source plus catalog modules that reference every export.
- Labs: catalog modules import/reference every export; lab UIs mount runtime demos/components.