## What's new

- **Element Move** has **Always Raycast**. Untick it to grab points and edges
  on the far side of the model in Wireframe views. Ticked, the tool works as
  it did before.

## Build log

- Always Raycast (EMV-01..09, branch element-move-always-raycast):
  `viewport/tweak_view.rs` `element_pick_among`; Mode Polygon on a wire grabs
  the polygons round it (`TweakElement::PolygonsAtVertex` / `PolygonsAtEdge`).
  Meshes that aren't active never block Element Move (EMV-09). Tests:
  `deformers/always_raycast_tests.rs`. Open cases:
  `docs/questions/element-move-always-raycast.md`. Not hand-checked.
