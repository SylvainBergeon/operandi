## What's new

- In a **Wireframe** view, clicking selects vertices and edges on the far
  side of the mesh too. A click takes every vertex within reach, or the edge
  closest to the pointer, front or back, and what it will take lights up
  first.

## Build log

- WFP-01..10, 13, 14 (measured 2026-12-26): `viewport/wireframe_click.rs`
  `click_hits` (used by `select_at`, the edge double-click and Select
  Through's press) and `rollover_hits`. Polygon Selection now decides a
  click's reach as well; No Raycast reaches through solid views. Tests:
  `wireframe_click_tests.rs`. Not hand-checked. Left out:
  docs/questions/wireframe-clicks.md.
