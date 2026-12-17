# Fracture Mode

Select a visible, intact box or sphere and switch to Fracture Mode. New starts a draft; choosing a cutter starts a fresh draft for the selected actor. Use Explode Amount, Highlight Selected, and Hide Unselected to inspect the result. Click a piece in the viewport or statistics list to select it; Ctrl+click toggles individual pieces. All, Invert, and None affect only the draft selection. Reset or Escape discards the preview. These display controls never alter scene geometry or colliders.

Boxes support Uniform Grid (per-axis divisions), Planar (local axis and offset), Slice (parallel planes), and Brick (alternate rows staggered by half a brick). Spheres support eight curved, capped octants. Apply Fracture commits the complete cut at its un-exploded rest pose, including unselected pieces. Each resulting actor has its own dynamic collider. Undo restores the intact actor. The statistics show one authored cut level and count its proposed pieces/colliders; they do not imply a simulated cluster hierarchy.

The layout uses the local Unreal Fracture Mode as a workflow reference. Rust pieces are independent scene actors, not Chaos Geometry Collections. Voronoi/mesh cutters, cluster and embed workflows, hierarchical levels, and custom imported-mesh fracturing are not implemented; no placeholder controls are shown for them.
