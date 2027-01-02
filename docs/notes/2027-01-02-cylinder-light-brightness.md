## What's new

- **Cylinder lights** light a scene as strongly as their **Radiance** says.
  They were twice as bright in Cycles renders, so scenes that use them
  render darker now. Double the **Radiance** to get the old look back.

## Build log

- A cylinder light's tube glows on its outside only (#3247, branch
  cylinder-light-brightness). Its near wall casts no shadow, so the far
  wall's glowing inside lit the scene a second time. `operandi-cycles`
  `emitter_shader`; `cylinder_tube` keeps its outside out under a negative
  scale. Tests: `cylinder_light_tests.rs`. No Cycles interface change.
