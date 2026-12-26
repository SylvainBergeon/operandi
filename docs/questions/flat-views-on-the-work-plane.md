# Flat views turned onto a fixed work plane

- **WP-Q12 (open).** Snapping's Use Fixed Grid in a turned flat view: do its
  squares count from the scene's origin or along the work plane? WP-97 only
  measured the view's own grid. Until it's measured they count along the
  plane, from its centre, in those views; Perspective keeps the scene's
  (`grid_hit` in `snapping.rs`, `fixed_grid_overlay.rs`, 2026-12-26).
- **WP-Q13 (open).** Which axes do the tools that start on one of the
  scene's own planes (Bend, Slice from a click, the deformers) take from a
  click in a turned flat view? Until it's measured they start on the scene
  plane nearest to facing the view (`world_plane`, 2026-12-26).
- **WP-Q14 (open).** A centre placed by a press is stored on a 5 mm step
  along the scene's axes (RBQ-3). Is the step along the plane's axes in a
  turned view? Unchanged until it's measured.
- **WP-Q15 (open).** WP-90 gives Bottom -X to the right and -Z up. Ours has
  always shown +X to the right and +Z up, half a turn round, with or without
  a work plane. Should the plain Bottom view change? It would move what
  people see there today, so it stays until the maintainer decides; a turned
  Bottom keeps ours too.
