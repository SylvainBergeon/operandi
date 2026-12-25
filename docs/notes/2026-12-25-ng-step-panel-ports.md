## What's new

- On a Mesh Stack step, right-click a value in **Properties** or the **Channels** list and choose **Add Node Port In** / **Add Node Port Out**: the value becomes a port on the step's node, as the step's **+** does.
- The wires into a stack's value ports can be selected, deleted and cut with a middle-drag, on the Mesh Stack graph and inside a stack shown open on a rig page.

## Build log

- Node graph plan 4.11 (#1859; NG-178c, NG-288c). `form/node_ports.rs` `map_line` sends a step value (`op<id>.<key>`) to `graph.map level:stack:<mesh> node:op:<id>`, and `port_target` groups a value's parts as `op<id>.<value>`. Test `rigging/stack_ports_tests.rs` `ng288c_a_step_value_maps_on_its_step_from_the_panels_menus`. Built on branch ng-rig-mesh-wires (#2456). Not hand-checked. Value wires inside a frame are segments of their rig link (`stack_frames.rs` `bank_link`, `RigModel::push_segment`); the stack level handles `CanvasEvent::Cut` (disconnect, as Delete) and frame cuts are forwarded to their stack. Tests `ng288c_a_frames_value_wire_inside_stands_for_its_rig_link`, `ng288c_a_cut_across_a_value_wire_removes_its_link`.
