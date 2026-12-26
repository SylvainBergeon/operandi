## Build log

- GitHub's Windows check stopped at Clippy on test code that only Unix
  builds use, so its Test step never ran (every main commit looked at since
  7bd6633f0). `tests/kit_worker.rs`, `kits/kit_places_tests.rs` and
  `render/storm_view_tests.rs` now mark that code as Unix only. No change to
  the app.
