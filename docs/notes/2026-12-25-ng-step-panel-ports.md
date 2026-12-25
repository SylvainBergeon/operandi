## What's new

- On a Mesh Stack step, right-click a value in **Properties** or the **Channels** list and choose **Add Node Port In** / **Add Node Port Out**: the value becomes a port on the step's node, as the step's **+** does.

## Build log

- Node graph plan 4.11 (#1859; NG-178c, NG-288c). `form/node_ports.rs` `map_line` sends a step value (`op<id>.<key>`) to `graph.map level:stack:<mesh> node:op:<id>`, and `port_target` groups a value's parts as `op<id>.<value>`. Test `rigging/stack_ports_tests.rs` `ng288c_a_step_value_maps_on_its_step_from_the_panels_menus`. Built on branch ng-rig-mesh-wires (#2456). Not hand-checked.
