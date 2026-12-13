# `nierbindings::gameext::hapExt`

_Generated from the comments in the source._

## `nierbindings::gameext::hapExt::scriptaction::scriptaction`

Source: [scriptaction.rs](../../../../nams/nierbindings/src/gameext/hapExt/scriptaction/scriptaction.rs)

| Item | What it does |
| --- | --- |
| `fn ScriptAction::add_action_variable<T: IsActionChildClass>(&mut self, name: &str, action: &mut T)` | Adds a variable that references any Action-like object. |
| `fn ScriptAction::add_layout_variable(&mut self, name: &str, layout: &mut EntityLayout)` | Adds a variable that references an EntityLayout object. |
| `fn ScriptAction::add_hap_variable(&mut self, name: &str, hap: &mut Hap)` | Adds a variable that references a Hap object. |
| `unsafe fn ScriptAction::override_source_code(&mut self, source_code: &'static str)` | Overrides the source code for this ScriptAction and triggers a reload. Safety: `self` must be a live action accessed exclusively on the scene thread with the string pool initialized. |
| `unsafe fn ScriptAction::set_source_code(&mut self, source_code: &str)` | Overrides the source code for this ScriptAction and triggers a reload, copying `source_code` into the string pool. Safety: `self` must be a live action accessed exclusively on the scene thread with the string pool initialized. |
| `unsafe fn ScriptLibraryAction::override_source_code(&mut self, source_code: &'static str)` | Overrides the source code for this ScriptLibraryAction and triggers a reload. Safety: `self` must be a live action accessed exclusively on the scene thread with the string pool initialized. |
| `unsafe fn ScriptLibraryAction::set_source_code(&mut self, source_code: &str)` | Overrides the source code for this ScriptLibraryAction and triggers a reload, copying `source_code` into the string pool. Safety: `self` must be a live action accessed exclusively on the scene thread with the string pool initialized. |

## `nierbindings::gameext::hapExt::shootingenemycurveaction::shootingenemycurveaction`

`hap::ShootingEnemyCurveAction`: the path an enemy of a shooting section flies.

Source: [shootingenemycurveaction.rs](../../../../nams/nierbindings/src/gameext/hapExt/shootingenemycurveaction/shootingenemycurveaction.rs)

| Item | What it does |
| --- | --- |
| `struct NodeShootingParams` | The movement and firing values in force at one path node: the node's own where it sets one, else the action's. |
| `fn BezierCurveMixin::is_closed(&mut self) -> bool` | Whether the curve runs on from its last node to its first. |
| `fn BezierCurveMixin::is_round_trip(&mut self) -> bool` | Whether an open curve is flown back from the end that was reached. |
| `fn BezierCurveMixinT_ShootingEnemyCurveAction_MyNode::node_count(&mut self) -> usize` | The number of nodes of the curve. |
| `fn BezierCurveMixinT_ShootingEnemyCurveAction_MyNode::node(&mut self, index: usize) -> Option<&mut MyNode>` | Node `index` of the curve, `None` past the last one. |
| `fn ShootingEnemyCurveAction::node_position(&mut self, index: u64) -> cVec4` | The position of path node `index`, node 0 for an index past the last one. While a shooting section runs it is relative to the frame the path was laid out in. |
| `fn ShootingEnemyCurveAction::curve_position(&mut self, distance: f32, progress: f32) -> cVec4` | The point `distance` along the path from curve parameter `progress`, relative to the frame the path was laid out in. The whole part of the parameter is the node, the rest the way to the next one. |
| `fn ShootingEnemyCurveAction::project_onto_curve(&mut self, point: &mut cVec4, node_from: i32, node_to: i32) -> f32` | The curve parameter that `point`, given relative to the frame the path was laid out in, projects to between the nodes `node_from` and `node_to`. |
| `fn ShootingEnemyCurveAction::start_attack_for_node(&mut self, node: i32) -> bool` | Whether the enemy starts to attack at path node `node`. |
| `fn ShootingEnemyCurveAction::end_attack_for_node(&mut self, node: i32) -> bool` | Whether the enemy stops attacking at path node `node`. |
| `fn ShootingEnemyCurveAction::speed_for_node(&mut self, node: i32) -> f32` | The flying speed from path node `node` on: the node's own when it is above 0, else the action's. |
| `fn ShootingEnemyCurveAction::stay_time_for_node(&mut self, node: i32) -> f32` | The time to wait at path node `node`: the node's own when it is above 0, else the action's. |
| `fn ShootingEnemyCurveAction::shooting_params_for_node(&mut self, node: i32) -> NodeShootingParams` | The movement and firing values in force at path node `node`. |
