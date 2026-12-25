## What's new

- A Material Group's board has the rig's value nodes under Add > Value:
  Math (with an Operation menu), Clamp, Linear Blend and Switch. They are
  saved as standard MaterialX nodes, and a material from another
  MaterialX tool shows its float maths as these nodes.

## Build log

- Plan 3.4 (#1401, NG-271, branch ng-material-values): new
  `nodes/material_values.rs` maps the shared value nodes to MaterialX
  float nodes and back (ports A/B/Min/Max/Blend/Index ↔ in1/in2/low/high,
  bg/fg/mix, which/in1..in10). `NodeEdit::SetOperation` and
  `operandi.nodes.setOperation` change a Math node's operation (one undo
  step). The raw Multiply (Float), Mix (Float), Clamp and Power entries
  left the Add menu. Cycles translates MaterialX `switch` (comparisons and
  mixes). `MathOp.label` gives the rig and materials the same operation
  names. Tests: `material_values` (`ng271_*`), app
  `ng271_the_math_panel_picks_an_operation`. Nothing saved changes format.
