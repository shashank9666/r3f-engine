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

## Drei scene tools

- **Drei → Import model into scene** adds a GLB, glTF, FBX or VRM object beside the existing scene; select any matching local textures or .bin with the model. **Open Model** still opens the dedicated animation preview.
- **Drei → Add rounded cube** places real Drei geometry in the scene. Select an item in the viewport or inspector to move, rotate, scale, hide, or remove it. Added objects live in the current browser session and are not serialized to scene JSON.
- **Help → Drei examples (reference)** contains isolated examples, not editor options.
- The web preview defaults to ACES Filmic when a scene does not specify a tone mapper. Explicit scene settings and viewport overrides take precedence.
