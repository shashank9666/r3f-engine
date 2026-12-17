# Fracture Mode

For a quick drop test, open `scenes/fracture-lab.json` and select **Painted Stone** in the Outliner. Or place an intact **Box** above any solid floor and select it. Open **Fracture Mode → Voronoi**. **Solid pieces** sets the number of chunks (2–24, default 12), and **Seed** changes the pattern without moving the box. Raise **Explode Amount** to inspect the cut surfaces. Click **Apply Fracture**, then **Play** to watch the pieces fall and collide. **Stop** returns the scene to its authored transforms; **Undo** restores the intact box after stopping.

- Voronoi splits the entire box volume into irregular, closed convex chunks. Each piece keeps the original exterior material and shows a separate darker material on the new interior faces. The default Rapier collider follows the actual chunk instead of filling its bounding box.
- **Uniform Grid**, **Planar**, **Slice**, and **Brick** produce rectangular blocks with closed interior faces. **Octants** splits a sphere into eight curved, capped pieces.
- **Explode Amount**, **Highlight Selected**, and **Hide Unselected** only change the preview. Select pieces in the viewport or statistics list; Ctrl+click toggles multiple pieces. **Apply Fracture** always commits all pieces at the assembled positions, including unselected pieces. **Reset** or **Escape** discards the preview.
- This uses [UE5 Fracture Mode](https://dev.epicgames.com/documentation/en-us/unreal-engine/fracturing-geometry-collections-user-guide) as a workflow reference. Pieces here are independent dynamic bodies from the start of Play, not a bonded Chaos Geometry Collection with damage thresholds. Arbitrary imported-mesh fracture, embedded parts, hierarchy, and impact-triggered cluster breakage are not implemented.

The browser preview can open a scene saved by Fracture Mode and simulate its saved solids. Fracture authoring stays in the native editor.
