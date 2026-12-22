//! `hap::ShootingEnemyCurveAction`: the path an enemy of a shooting section flies.

use crate::HasVTable;
use crate::bindings::Math::cVec4;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    CurveMixin_IsCurveClosed, CurveMixin_IsCurveRoundTrip, GetCurvePositionInCreationSpace,
    GetDirTypeForNode, GetEndAttackForNode, GetMoveRadiusForNode, GetMoveSpeedForNode,
    GetMoveTypeForNode, GetNodePositionInCreationSpace, GetRotRateForNode, GetShotIntervalForNode,
    GetShotReloadForNode, GetShotShakeAngleForNode, GetShotShakeRadiusForNode,
    GetShotSpeedScaleForNode, GetShotStrongRateForNode, GetShotTimeForNode, GetShotTypeForNode,
    GetShotWaitForNode, GetSpeedForNode, GetStartAttackForNode, GetStayTimeForNode,
    ProjectPointOntoCurve,
};
use crate::bindings::hap::ShootingEnemy::{
    BezierCurveMixinT_ShootingEnemyCurveAction_MyNode, MyNode,
};
use crate::bindings::hap::{BezierCurveMixin, ShootingEnemyCurveAction, ShootingType};
use crate::zeroed_unchecked;

/// The movement and firing values in force at one path node: the node's own where it sets one,
/// else the action's.
#[derive(Clone, Copy, Debug)]
pub struct NodeShootingParams {
    pub dir_type: i32,
    pub rot_rate: f32,
    pub move_type: i32,
    pub move_speed: f32,
    pub move_radius: f32,
    pub shot_type: ShootingType,
    pub shot_time: f32,
    pub shot_interval: f32,
    pub shot_reload: f32,
    pub shot_wait: f32,
    pub shot_speed_scale: f32,
    pub shot_shake_radius: f32,
    pub shot_shake_angle: f32,
    pub shot_strong_rate: f32,
}

impl BezierCurveMixin {
    /// Whether the curve runs on from its last node to its first.
    #[allow(deprecated)]
    pub fn is_closed(&mut self) -> bool {
        unsafe { CurveMixin_IsCurveClosed(self) }
    }

    /// Whether an open curve is flown back from the end that was reached.
    #[allow(deprecated)]
    pub fn is_round_trip(&mut self) -> bool {
        unsafe { CurveMixin_IsCurveRoundTrip(self) }
    }
}

impl BezierCurveMixinT_ShootingEnemyCurveAction_MyNode {
    /// The number of nodes of the curve.
    pub fn node_count(&mut self) -> usize {
        let count = self.vt().get_node_count;
        unsafe { count(&mut self.base.base) as usize }
    }

    /// Node `index` of the curve, `None` past the last one.
    pub fn node(&mut self, index: usize) -> Option<&mut MyNode> {
        if index >= self.node_count() {
            return None;
        }
        let node = self.vt().get_node;
        unsafe { node(self, index as u64).as_mut() }
    }
}

impl ShootingEnemyCurveAction {
    /// The position of path node `index`, node 0 for an index past the last one. While a shooting
    /// section runs it is relative to the frame the path was laid out in.
    #[allow(deprecated)]
    pub fn node_position(&mut self, index: u64) -> cVec4 {
        let mut out: cVec4 = unsafe { zeroed_unchecked() };
        unsafe { GetNodePositionInCreationSpace(self, &mut out, index) };
        out
    }

    /// The point `distance` along the path from curve parameter `progress`, relative to the frame
    /// the path was laid out in. The whole part of the parameter is the node, the rest the way to
    /// the next one.
    #[allow(deprecated)]
    pub fn curve_position(&mut self, distance: f32, progress: f32) -> cVec4 {
        let mut out: cVec4 = unsafe { zeroed_unchecked() };
        unsafe { GetCurvePositionInCreationSpace(self, &mut out, distance, progress) };
        out
    }

    /// The curve parameter that `point`, given relative to the frame the path was laid out in,
    /// projects to between the nodes `node_from` and `node_to`.
    #[allow(deprecated)]
    pub fn project_onto_curve(&mut self, point: &mut cVec4, node_from: i32, node_to: i32) -> f32 {
        let mut on_curve: cVec4 = unsafe { zeroed_unchecked() };
        unsafe { ProjectPointOntoCurve(self, &mut on_curve, point, node_from, node_to) }
    }

    /// Whether the enemy starts to attack at path node `node`.
    #[allow(deprecated)]
    pub fn start_attack_for_node(&mut self, node: i32) -> bool {
        unsafe { GetStartAttackForNode(self, node) }
    }

    /// Whether the enemy stops attacking at path node `node`.
    #[allow(deprecated)]
    pub fn end_attack_for_node(&mut self, node: i32) -> bool {
        unsafe { GetEndAttackForNode(self, node) }
    }

    /// The flying speed from path node `node` on: the node's own when it is above 0, else the
    /// action's.
    #[allow(deprecated)]
    pub fn speed_for_node(&mut self, node: i32) -> f32 {
        unsafe { GetSpeedForNode(self, node) }
    }

    /// The time to wait at path node `node`: the node's own when it is above 0, else the action's.
    #[allow(deprecated)]
    pub fn stay_time_for_node(&mut self, node: i32) -> f32 {
        unsafe { GetStayTimeForNode(self, node) }
    }

    /// The movement and firing values in force at path node `node`.
    #[allow(deprecated)]
    pub fn shooting_params_for_node(&mut self, node: i32) -> NodeShootingParams {
        unsafe {
            NodeShootingParams {
                dir_type: GetDirTypeForNode(self, node),
                rot_rate: GetRotRateForNode(self, node),
                move_type: GetMoveTypeForNode(self, node),
                move_speed: GetMoveSpeedForNode(self, node),
                move_radius: GetMoveRadiusForNode(self, node),
                shot_type: GetShotTypeForNode(self, node),
                shot_time: GetShotTimeForNode(self, node),
                shot_interval: GetShotIntervalForNode(self, node),
                shot_reload: GetShotReloadForNode(self, node),
                shot_wait: GetShotWaitForNode(self, node),
                shot_speed_scale: GetShotSpeedScaleForNode(self, node),
                shot_shake_radius: GetShotShakeRadiusForNode(self, node),
                shot_shake_angle: GetShotShakeAngleForNode(self, node),
                shot_strong_rate: GetShotStrongRateForNode(self, node),
            }
        }
    }
}
