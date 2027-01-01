## What's new

- In the UV view, the colors of **Islands**, **Overlap**, **Flipped**, **Distortion** and selected polygons now stay inside many-sided polygons such as letters. **Overlap** no longer marks a polygon that only sits in another one's notch.

## Build log

- UV view fills and the Overlap search cut concave polygons into triangles
  that stay inside them (#3209, branch uv-view-fills): core
  `uv/uv_triangles.rs`, used by `uv_gpu.rs` `Fills::polygon`, the painter's
  fill and `overlapping` in `uv_view.rs`. All three fanned from the first
  corner. The projections themselves were right. Tests:
  `uv_triangles.rs`, `a_concave_polygon_fills_only_its_own_shape`,
  `overlap_and_seams`. Not hand-checked.
