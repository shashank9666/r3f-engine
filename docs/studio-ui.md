# Studio UI (web preview)

The web preview uses a Blender-inspired dark studio shell built on shared CSS custom properties in `web/src/ui/theme.css`. All chrome, floating panels, dialogs and notifications read the same tokens so light/dark themes stay consistent.

## Structure

- `web/src/ui/theme.css` — color, radius, shadow, motion tokens; base button/select/input/range styles; thin scrollbars; reduced-motion support.
- `web/src/ui/ui.css` — app bar, menus, toolbar, status bar, modal/dialog, toast and drag-overlay layout.
- `web/src/ui/Icons.tsx` — inline stroke icon set.
- `web/src/ui/Modal.tsx` — accessible dialog primitive (focus trap, Escape, backdrop click, enter/exit animation) and the top `MenuBar` dropdowns.
- `web/src/ui/Dialogs.tsx` — **Open File** (import cards + drop zone), **Keyboard & Controls**, and **Studio Settings** dialogs.
- `web/src/ui/Toasts.tsx` — notification stack with auto-dismiss for info/success and persistent-until-dismissed errors.
- `web/src/style.css`, `web/src/animation-panel.css` — panel layout on top of the shared tokens.

## Theme

Default is **Blender Dark** (neutral charcoal surfaces, Blender-orange selection/focus accent, mint primary action matching the brand mark). **Studio Light** is available from the top-bar theme button or **Help → Studio Settings**. The choice is persisted in `localStorage` under `r3f-studio-theme`.

## Shortcuts

| Key | Action |
| --- | --- |
| `Space` | Play / pause |
| `←` / `→` | Step one frame (24 fps display grid) |
| `Shift` + `←` / `→` | Step ten frames |
| `Home` | Jump to start |
| `Ctrl` + `O` | Open File dialog |
| `Ctrl` + `,` | Studio Settings |
| `Esc` | Close active dialog or floating panel |

Drag to orbit, right-drag to pan, scroll to zoom. Dropping any supported file anywhere in the viewport shows a full-viewport import overlay and routes to the same import pipeline as the toolbar.

## Layout and scene tools

The web Layout workspace groups the application menus, 3D Viewport header, Outliner, Properties and playback strip. It follows Blender's layout patterns rather than duplicating all Blender workspaces or features.

- **Add → Import model into scene** adds a GLB, glTF, FBX or VRM object alongside the current scene. Pick matching textures or .bin files together with the model. **Open Model** still opens the dedicated animation preview.
- **Add → Rounded Cube** adds a mesh. **Add → Cloud** adds a cloud with editable color, opacity and volume. Select added objects in the Outliner or Properties, then use **Object → Move, Rotate or Scale**.
- **Add → Decal on Surface** enters placement mode. Click a mesh in the opened scene to project the decal onto it; use **Esc** to cancel. Decals follow their target during physics playback and have an adjustable size.
- **Shift+A** opens the viewport Add menu. The former labs are not part of the editor UI.
- Added objects are browser-session edits and are not saved into the source scene JSON.
- The web preview defaults to ACES Filmic unless the loaded scene or viewport override sets a different tone mapper.
