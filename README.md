# R3F Engine

An early 3D editor for Windows, with a native runtime and a React Three Fiber preview. The long-term goal is a full game creation toolchain. The first milestone is a small, usable editor for building a scene, testing its physics and sharing it between renderers.

## Architecture

- **Desktop** uses Rust, egui, OpenGL and Rapier. The Windows executable runs directly, without a browser, Node.js, Electron or a WebView.
- **Web** uses React Three Fiber, Three.js, React Three Rapier and React Three Postprocessing. The web preview is optional.
- **Scenes** are versioned JSON. Both runtimes consume the same editable objects, dimensions, transforms, materials and physics settings.

## Roadmap

1. **Scene sandbox** · selection, transforms, play and stop, rigid bodies, save and load.
2. **Content** · glTF import, asset browser, textures and physically based materials.
3. **Level design** · transform gizmos, snapping, parented objects and prefabs.
4. **Gameplay** · input bindings, scripts, animation and a standalone game export.
5. **Larger scenes** · profiling, culling, level of detail and streaming.

This is an independent project at the beginning of development. The roadmap describes ambitions, not shipped features.
