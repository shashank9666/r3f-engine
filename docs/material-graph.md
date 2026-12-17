# Material Graph

Select an actor and choose **Window → Material Graph…** (or open it from Static Mesh Editor). The graph is a draft until **Apply to Actor**. Apply participates in scene Undo/Redo; Save persists the graph with the actor. **Remove from Actor** restores the legacy actor-color renderer.

- Click a source pin and then a same-type input. Right-click an input to disconnect it. Invalid connections, including cycles, leave the graph unchanged.
- Use Color, Scalar, Tint, and Multiply nodes. Missing Tint and Multiply inputs use identity defaults. Surface Output has Base Color, Metallic, Roughness, Emissive Color and Emissive Strength.
- Drag node titles to arrange them and middle-drag to pan. Drag in the preview to orbit, or scroll to zoom; choose Sphere or Cube. Preview uses the same material uniform values and shader as the native viewport with separate camera/render history.
- The native graph evaluates its constant expressions into linear surface parameters. The object shader uses a GGX direct term, environment sky fill and emissive output. The browser evaluates the same graph constants for its own MeshStandardMaterial; rendered pixels and lighting are not expected to match native precisely.

Materials are actor-local, not shared reusable asset instances. There are no texture, UV, normal-map, translucent, post-process, or custom shader-code nodes yet.
