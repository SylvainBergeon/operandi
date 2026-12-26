# Clicking in a Wireframe view

A plain click on vertices and edges, and the highlight before it, follow
WFP-01..10, 13 and 14 (`viewport/wireframe_click.rs`, 2026-12-26).

- **WFP-Q01 (open).** Shift+click and Ctrl+click on vertices and edges:
  do they add or remove everything within reach? Until it's measured they
  pick only what faces you.
- **WFP-Q02 (measured, WFP-20..22; waits for the maintainer).** In Wireframe
  the reference picks polygons by their wires, and the middle of a face picks
  nothing. Not built: a click still picks the front polygon.
- **WFP-Q03 (measured, WFP-11; waits for the maintainer).** In solid views a
  click takes every visible vertex within reach. Not built: it still takes
  the nearest one.
- **WFP-Q04 (open).** How far must a press move before it paints, and does
  the stroke take every edge within reach or only the closest? Until it's
  measured any movement paints, and takes every edge within reach.
- **WFP-Q05 (open).** Polygon Selection decides the click's reach (WFP-10).
  Does it decide the paint stroke's too? Until it's measured a stroke in
  Wireframe always reaches the far side.
- **WFP-Q06 (open).** At a corner several edges are the same distance from
  the pointer. WFP-05 is read literally: all of them are selected.
