# Native scene Outliner

The Outliner shows the world, real landscape components, lighting settings, and scene actors using separate visibility, favorite, pin, item-label, and type columns. Double-click an actor label to frame it. The eye changes editor visibility; the star is a favorite and the pin moves the actor into a single grouped row at the top. Pins and favorites are per-scene editor-session aids, not world streaming flags; structural undo or redo clears them so markers cannot attach to a different actor.

The filter menu supports All Items, Movable, Static, Visible, Hidden, Favorites, Pinned, and Volumes. Search matches terms across actor names and types; searching opens matching hierarchy branches without changing their saved open/closed view state. The footer counts scene actors, not the folder, settings, or tile rows. In Play it also reports active actors after volume-driven despawns.

- **Lighting:** Click a real lighting entry to open World Settings, including in a scene with no landscape.
- **Landscape:** The Manage row opens Landscape mode. Individual components frame their part of the terrain.
- **HLOD > Foliage Proxies:** Tile rows frame a chunk and show its foliage detail tier. Near and far tiles use the exact same terrain surface. This does not claim Unreal World Partition, a streamed minimap, or a separate data layer system.
- **Layers:** Groups actors by their actual movable/static state. It is not World Data Layers.

The visible columns and hierarchy are inspired by the supplied UE5.9 Outliner reference and the installed Scene Outliner label and pinned-column implementation. R3F uses its own session-local organization behavior.
