# R3F Engine

Build a small 3D scene on Windows, run it through Rapier physics, then open the same scene in React Three Fiber.

**[Download the Windows x64 editor](https://github.com/shashank9666/r3f-engine/releases/download/v0.2.0/r3f-engine.exe)** · [Release notes and checksums](https://github.com/shashank9666/r3f-engine/releases/tag/v0.2.0) · [Scene format](docs/scene-format.md) · [Editor roadmap](docs/roadmap.md)

![R3F Engine editing the Drop Yard scene with the orange impact ball selected](docs/editor.png)

## Try the first scene

1. Run `r3f-engine.exe` on 64-bit Windows with an OpenGL 3.3 graphics driver. The editor is a portable, unsigned early build. It starts offline in **Project Manager** after renderer initialization. Create a **Basic Outdoor** or **Blank** project, or open an existing scene. **Open Drop Yard** in the File menu loads the embedded demo.
2. Press **Space** to drop the orange ball onto the stack. Press **Space** again to pause or **Step** to advance a single physics tick.
3. Press **Esc** to restore the original layout. Select the ball, drag the green arrow upward, change **Restitution** and replay the drop.
4. Use **File → Save Level As** to write a JSON scene. Open it in the desktop editor or drop it onto the optional web preview.

## New projects and Basic Outdoor

**New Project** creates a new folder with a validated `scene.json` and refuses to overwrite existing folders. **Recent Projects** remembers successful opens locally. Use **Browse** or paste a scene path to open an existing level. The executable can also open a scene or its project folder directly.

The **Basic Outdoor** template starts with a pale, rugged 96 m basin and a flat center at (0, 0, 0), with 16 independently rendered terrain chunks. Near chunks use the sculpt mesh; distant chunks and their trees use simpler geometry. Chunk edges retain the sculpt vertices to avoid gaps when detailed and proxy meshes meet. The physics and brush-picking shape stays full resolution. The Outliner separates **HLOD → Terrain Proxies**, **Lighting**, and **Landscape**. Click a terrain/proxy row to frame it. In **Landscape Mode → Manage**, choose 8–512 m square size, adjust the component grid (1×1, 2×2, 4×4 or 8×8), tune proxy distance, and import/export grayscale PNG heightmaps. **Sculpt** holds the existing brushes. This is in-memory, distance-based terrain/foliage LOD, not Unreal-style world streaming or GPU-instanced HLOD actors.

In **World Settings → Color & Environment**, adjust sun intensity, azimuth/elevation, color temperature, visible disk and source angle, sky fill, height haze, cloud cover, exposure and tone mapping. Press G for the terrain-aligned grid and tile boundaries. Clouds are procedural sky shading, not volumetric. **Post Processing → Camera Motion Blur** is opt-in and only blurs opaque geometry during perspective camera movement; it uses the viewport depth and does not blur independent object or character motion.

Hold **RMB** and use **WASD** to fly, **Q/E** to descend/ascend, and **Shift** to boost. Right-drag looks around, left-drag orbits, and middle-drag pans. Fly controls are for the perspective editor.

## How it works

The Windows executable uses Rust, egui, OpenGL and native Rapier. It draws into its own window and needs no browser, WebView, JavaScript runtime or local server. It supports box and sphere creation, selection, move, rotate and scale handles, numeric transforms, material colors, dynamic and fixed bodies, undo and redo, and scene files.

The optional web preview uses Three.js, `@react-three/fiber`, `@react-three/rapier` and `@react-three/postprocessing`. The shared JSON format keeps the two renderers independent. Lighting and collision outcomes can vary between builds.

## Editor layout

The viewport fills the center. The toolbar mode picker opens a resizable tools panel on the left for Landscape, Foliage, Modeling, Fracture, or Animation. Selection Mode returns the space to the viewport. Toggle the bottom Sequencer independently from the toolbar or Window menu. Use the **Outliner** on the right to search actors, toggle visibility with the eye or double-click a row to frame it. **Layers** groups objects by mobility. Hidden actors still participate in physics.

The **Details** tab edits the selected actor. Select **World Settings** to rename the level, change camera speed or show the grid. Drag the divider to resize the dock. Reopen closed panels from **Window**.

The **Content Drawer** offers cube and sphere primitives, the built-in example and a file picker. The **Output Log** shows editor actions. Try `wireframe`, `lit` or `focus` in **Cmd**. Press **F1** for the command list.

## Lighting, Shot Camera, and animation

- In **World Settings → Color & Environment**, select ACES Filmic, Neutral, or None. Exposure is measured in stops. Sky brightness changes both the backdrop and the ambient fill; Sun Azimuth and Elevation change the sun and its shadows together. Existing levels keep their original defaults.
- In the **Perspective** menu, choose **Save view as Shot Camera**, then **Pilot Shot Camera**. Hold the right mouse button to look around and move with WASD/Q/E. Releasing the button saves one undoable camera move. **Eject to free view** returns to the previous editor view.
- Toggle **Animation controls** in the **Perspective** menu, or press **K** to set the selected object's transform key. Use **Edit pose** to author the actor, set the frame with the numeric field, then **Set key**. Scrub or use **Play keys** to preview. One key holds its full transform at every frame; multiple keys interpolate. Animation preview is separate from physics.

## Viewport type and bookmarks

Use **Perspective** on the viewport toolbar to choose Top, Bottom, Front, Back, Left, or Right (orthographic), or return to Perspective. Drag to pan in orthographic views; scroll to zoom. The perspective **Field of View** override affects the free viewport, not the shot lens. **Bookmarks** stores up to nine numbered level views with their projection and framing. Use **Set**, the saved view button, or **Clear**; save the level to keep them.

**Game View** hides the editor grid, axes, handles, brush previews, and selection highlighting without changing scene lighting. **Window → Show Viewport Toolbar** or **Ctrl+Shift+T** toggles the toolbar. The [detailed UE5 menu inventory](docs/ue5-menu-inventory.md) records the reference shown in the video, including work that remains open.

## Post processing

Open **Window → Post Processing** or select the right-dock **Post Processing** tab. Lighting & Glow contains HDR highlight bloom and depth-based contact AO. Camera & Focus contains manual focus distance/range, depth of field and camera motion blur. Color Grade and Lens & Finishing contain saturation, contrast, vignette, film grain, chromatic aberration, sharpen, signed radial distortion, and FXAA. Click **Exposure / Tone Mapping** to open those controls. Saved values are neutral by default. The viewport Preview toggle is a temporary A/B switch and does not change saved settings or exposure.

The desktop uses native OpenGL. The optional browser scene viewer uses actual React Three Postprocessing components for its equivalent effects where available; it does not implement native camera motion blur. See [post-processing reference and limitations](docs/post-processing.md) and the [UE5 recording checklist](docs/ue5-recording-checklist.md).

## Animation meets physics

Open **File → Open Motion Lab**, then press **Space**. The blue keyed pusher moves the orange ball across the deck. When the ball touches the purple beacon, the beacon turns green. Open **Window → Diagnostics** to see the tick where contact began. **Esc** restores the scene; play again to replay the same run.

In an actor's **Details → Physics**, enable **Animate in Physics** to run position and rotation keys as a kinematic collider at 60 Hz. Use a constant size across the keys. **Contact Signal** latches green after that actor's first contact. Playback never changes the authored scene. These are native simulation features; the optional web preview opens the same files but does not yet replay the animated colliders or signals.

## Landscape, foliage, modeling, and fracture

1. Open **File → Open Landscape Lab**, or enter **Landscape Mode → Create Landscape**. The landscape is a 32 m square and uses the same triangles for picking, rendering, and physics.
2. In **Landscape Mode**, choose **Raise**, **Lower**, **Smooth**, or **Flatten**, then drag on the landscape. Flatten levels to the height at the start of the stroke. Switch to **Foliage Mode** for **Paint Trees** and **Erase Trees**. Trees follow the terrain when you sculpt; they do not have colliders.
3. Select **Fracture Block**. In **Modeling Mode**, split the box on a local axis or mirror-duplicate across a world plane. In **Fracture Mode**, split a box into 8 or 12 dynamic box pieces or a sphere into 8 curved pieces with capped interiors and convex collision. Press **Space** to simulate. Imported meshes and re-fracturing sphere shards are not supported. Splitting and fracturing replace one actor; the new pieces do not inherit that actor's transform track or contact signal.

Landscape strokes and primitive operations undo as single edits and persist in level saves. Sculpting and trees are native features; the browser preview can open the scene but does not currently show or simulate the landscape.

In **Modeling Mode**, Split and Mirror offer an actor picker when the selection does not support the chosen axis. Split requires a visible intact box, while Mirror works on visible mesh actors. To make a rectangular landscape, edit **Depth (Z)** directly; this unlocks the square footprint. Landscape and Foliage show an action to return to editing if playback or a piloted camera has locked the brushes.

## Animation Dope Sheet

Open **File → Open Animation Lab** for an object, shot camera, and articulated practice rig with sample keys. **Animation Mode** opens the bottom Sequencer with the Dope Sheet. Click a diamond to select that key or Shift/Ctrl-click to select more. Drag the selection to move it in time without overwriting other keys. Use the ruler to scrub, and the inspector to type values or set the selected keys' outgoing easing: Linear, Smooth, Hold, Ease In, Ease Out, or Ease In/Out.

Object rows edit position, XYZ rotation, and size together on each transform key. The camera row edits focus, yaw, pitch, and distance. **Key options → Key visible camera** captures the view on screen. Use **Aim viewport camera instead** there to leave shot preview and frame a new key. **Add Practice Rig** in the same menu gives you an FK hierarchy. Select a joint row while scrubbing and click **Key and edit joint here** to key its sampled rotation without changing its rest pose. Imported skinning, IK, and per-axis key timing are not available yet.

## Desktop controls

| Action | Input |
| --- | --- |
| Orbit, pan, zoom | Drag the view, middle-drag, scroll |
| Select, move, rotate, scale | **Q**, **W**, **E**, **R**. Drag the colored handle or ring |
| Snap move, rotation or scale | Set the three increments independently above the viewport |
| Toggle the Content Drawer | **Ctrl+Space** |
| Show keyboard shortcuts and commands | **F1** |
| Focus, reset camera, toggle grid | **F**, **Home**, **G** |
| Toggle immersive view | **F11** |
| Wireframe, unlit, lit, world normals | **Alt+2**, **Alt+3**, **Alt+4**, **Alt+5** |
| Edit a number | Drag the field or click and type |
| Duplicate, delete | **Ctrl+D**, **Delete** |
| Undo, redo | **Ctrl+Z**, **Ctrl+Y** |
| New, open, save, save as | **Ctrl+N**, **Ctrl+O**, **Ctrl+S**, **Ctrl+Shift+S** |
| Play or pause, stop | **Space**, **Esc** |

## Build the editor

Install stable Rust with Cargo and a Windows native toolchain. The release was built with Windows GNU x64 and MinGW-w64, including `windres`. The default Rust MSVC toolchain uses Visual Studio C++ Build Tools and the Windows SDK instead.

```powershell
git clone https://github.com/shashank9666/r3f-engine.git
Set-Location r3f-engine
cargo test --locked --release
cargo build --locked --release
.\target\release\r3f-engine.exe
```

Pass a file path to open a scene directly. Add `--play` before the path to start the simulation immediately. Use `--immersive` for the expanded viewport or `--wireframe` to inspect mesh triangles.

```powershell
.\target\release\r3f-engine.exe --play --immersive .\scenes\drop-yard.json
```

To open a cinematic view directly, add `--shot-camera` and optionally `--preview-frame=24` (requires authored keys to change the pose).

## Run the optional preview

With Node.js 22.12+ or 24 and npm installed, run these commands from the repository root.

```powershell
Set-Location web
npm ci
npm run dev
```

Open the local URL printed by Vite. **Open scene** and drag-and-drop load files locally. Use **Play**, **Pause** and **Stop** to test physics. Run `npm run build` in `web` to type-check and build the static viewer.

## Roadmap

Version 0.2.0 is a scene editor and physics sandbox with a limit of 256 objects. The EXE runs the editor itself. Exporting a standalone game is a future milestone.

The [editor roadmap](docs/roadmap.md) covers level layout, model import, materials, terrain sculpting, camera animation, procedural placement and gameplay. Each milestone includes a hands-on test.

This project is independent. The long-term goal is a full game creation toolchain.

Production Studio: [six creative workflows](docs/production-workflows.md).
