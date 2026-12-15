//! Read views for world navigation graphs, waypoint nodes, and route cursors.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;
use std::slice::from_raw_parts;

use crate::bindings::Hw::{NavigationManager, cVec3};
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Route::{
    NavRouteCursor, RouteEdge, RouteGraph, RouteNodeGraph, WaypointNode,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    RouteGraph_FindEnabledNodeById, RouteGraph_FindNearestNode,
};
use crate::game_globals;
use crate::gameext::threads::Scene;

/// Read view of the navigation manager, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct NavigationManagerRef<'t> {
    ptr: NonNull<NavigationManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> NavigationManagerRef<'t> {
    /// Borrows the navigation manager for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_NavigationManager),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t NavigationManager {
        // SAFETY: `&Scene` excludes concurrent scene task updates to the navigation manager for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Underlying navigation manager reference for the borrowed lifetime.
    pub fn inner(self) -> &'t NavigationManager {
        self.mgr()
    }

    /// Whether navigation resources have completed startup initialization.
    pub fn is_initialized(self) -> bool {
        self.mgr().is_initialized()
    }

    /// Default navigation graph used when a negative layer index is requested.
    pub fn default_graph(self) -> &'t RouteGraph {
        self.mgr().default_graph()
    }

    /// Navigation graph for layer index (`< 0` default, `0..=3` standard layers, `4` special).
    pub fn graph(self, index: i32) -> Option<&'t RouteGraph> {
        self.mgr().graph(index)
    }

    /// Special-layer navigation graph.
    pub fn special_graph(self) -> &'t RouteGraph {
        self.mgr().special_graph()
    }

    /// Number of pathfinding jobs currently running.
    pub fn running_job_count(self) -> i64 {
        self.mgr().running_job_count()
    }

    /// Number of route cursors queued waiting for a pathfinding job slot.
    pub fn queued_route_count(self) -> i64 {
        self.mgr().queued_route_count()
    }
}

impl NavigationManager {
    /// Whether navigation resources have completed startup initialization.
    pub fn is_initialized(&self) -> bool {
        self.bInitialized.get()
    }

    /// Default navigation graph used for negative layer indices.
    pub fn default_graph(&self) -> &RouteGraph {
        &self.defaultGraph
    }

    /// Navigation graph for `index` (`< 0` default, `0..=3` standard layers, `4` special).
    pub fn graph(&self, index: i32) -> Option<&RouteGraph> {
        if index < 0 {
            Some(&self.defaultGraph)
        } else if index == 4 {
            Some(&self.specialGraph)
        } else {
            self.graphs.get(index as usize)
        }
    }

    /// Special-layer navigation graph.
    pub fn special_graph(&self) -> &RouteGraph {
        &self.specialGraph
    }

    /// Number of pathfinding jobs currently running.
    pub fn running_job_count(&self) -> i64 {
        self.nRunningCount
    }

    /// Number of route cursors queued waiting for a pathfinding job slot.
    pub fn queued_route_count(&self) -> i64 {
        self.nRouteQueueCount
    }
}

impl RouteNodeGraph {
    /// World position of this navigation node.
    pub fn position(&self) -> cVec3 {
        cVec3::new(self.x, self.y, self.z)
    }

    /// Node identifier used for pathfinding start and goal lookups.
    pub fn id(&self) -> i32 {
        self.nId
    }

    /// Arrival radius in world units around this node.
    pub fn arrival_radius(&self) -> f32 {
        self.flRadius
    }

    /// Whether this navigation node is currently disabled.
    pub fn is_disabled(&self) -> bool {
        self.dwFlags & 0x8000_0000 != 0
    }

    /// Raw node flag bitmask.
    pub fn flags(&self) -> u32 {
        self.dwFlags
    }

    /// Group bit index checked against the owning graph's enabled group mask.
    pub fn group_index(&self) -> i16 {
        self.wGroup
    }

    /// Filter tag assigned to this navigation node.
    pub fn tag(&self) -> i16 {
        self.wTag
    }

    /// Indices into the owning graph's edge pool for outgoing edges from this node.
    pub fn edge_indices(&self) -> &[u16] {
        let len = (self.wEdgeCount as usize).min(self.wEdgeIdx.len());
        &self.wEdgeIdx[..len]
    }
}

impl RouteEdge {
    /// Destination node identifier reached by this directed edge.
    pub fn to_node_id(&self) -> i32 {
        self.nToNodeId
    }

    /// Maximum passable agent radius along this edge.
    pub fn passable_radius(&self) -> f32 {
        self.flPassableRadius
    }

    /// Whether this edge is enabled and unobstructed for pathfinding.
    pub fn is_passable(&self) -> bool {
        self.dwFlags & 0xa000_0000 == 0
    }

    /// Raw edge flag bitmask.
    pub fn flags(&self) -> u32 {
        self.dwFlags
    }

    /// Base traversal cost of this edge.
    pub fn cost(&self) -> f32 {
        self.flCost
    }
}

impl WaypointNode {
    /// Underlying graph node referenced by this waypoint entry, if linked.
    pub fn node(&self) -> Option<&RouteNodeGraph> {
        // SAFETY: `pNode` is null or points to a live `RouteNodeGraph` owned by the graph.
        unsafe { self.pNode.as_ref() }
    }

    /// Outgoing edge indices linked to this waypoint entry.
    pub fn link_edge_indices(&self) -> &[u16] {
        if self.links.pItems.is_null() || self.links.nCount == 0 {
            return &[];
        }
        // SAFETY: `links.pItems` holds `links.nCount` initialized edge indices.
        unsafe { from_raw_parts(self.links.pItems, self.links.nCount as usize) }
    }
}

impl RouteGraph {
    /// Sorted waypoint descriptor entries registered in this navigation graph.
    pub fn waypoint_nodes(&self) -> &[WaypointNode] {
        if self.pNodes.is_null() || self.nNodeCount == 0 {
            return &[];
        }
        // SAFETY: `pNodes` holds `nNodeCount` initialized `WaypointNode` descriptors.
        unsafe { from_raw_parts(self.pNodes, self.nNodeCount as usize) }
    }

    /// Graph node pool backing this navigation graph.
    pub fn graph_nodes(&self) -> &[RouteNodeGraph] {
        if self.pGraphNodes.is_null() || self.nGraphNodeCount == 0 {
            return &[];
        }
        // SAFETY: `pGraphNodes` holds `nGraphNodeCount` initialized `RouteNodeGraph` nodes.
        unsafe { from_raw_parts(self.pGraphNodes, self.nGraphNodeCount as usize) }
    }

    /// Directed edge pool backing this navigation graph.
    pub fn edges(&self) -> &[RouteEdge] {
        if self.pEdges.is_null() || self.nEdgeCount == 0 {
            return &[];
        }
        // SAFETY: `pEdges` holds `nEdgeCount` initialized `RouteEdge` entries.
        unsafe { from_raw_parts(self.pEdges, self.nEdgeCount as usize) }
    }

    /// Current area identifier loaded into this navigation graph.
    pub fn current_area_id(&self) -> i32 {
        self.nCurrentAreaId
    }

    /// Bitmask of enabled node groups in this graph.
    pub fn enabled_group_mask(&self) -> u32 {
        self.dwEnabledGroupMask
    }

    /// Whether periodic ground validation has finished scanning this graph.
    pub fn is_ground_check_complete(&self) -> bool {
        self.bGroundCheckComplete.get()
    }

    /// Whether periodic ground validation is currently active on this graph.
    pub fn is_ground_check_active(&self) -> bool {
        self.bGroundCheckActive.get()
    }

    /// Enabled graph node with `node_id`, or `None` when absent or its group is disabled.
    #[allow(deprecated)]
    pub fn find_enabled_node_by_id(&self, node_id: i32) -> Option<&RouteNodeGraph> {
        // SAFETY: `self` is a live `RouteGraph` and the callee performs a read-only lookup.
        unsafe { RouteGraph_FindEnabledNodeById((&raw const *self).cast_mut(), node_id).as_ref() }
    }

    /// Nearest enabled graph node to `pos`, optionally filtered by `tag` (`None` matches any tag).
    #[allow(deprecated)]
    pub fn find_nearest_node(&self, pos: cVec3, tag: Option<i16>) -> Option<&RouteNodeGraph> {
        if !pos.is_finite() {
            return None;
        }
        let mut query = cVec4::new(pos.x, pos.y, pos.z, 1.0);
        let filter = tag.unwrap_or(-1);
        // SAFETY: `self` is a live `RouteGraph` and `query` is a valid local vector read by the callee.
        unsafe {
            RouteGraph_FindNearestNode((&raw const *self).cast_mut(), &mut query, filter).as_ref()
        }
    }
}

impl NavRouteCursor {
    /// Active sequence of graph node indices along the solved path.
    pub fn path_node_indices(&self) -> &[i32] {
        let len = (self.nPathLen as usize).min(self.nPathNodeIdx.len());
        &self.nPathNodeIdx[..len]
    }

    /// Current target node identifier along the route, or `None` when unset.
    pub fn current_node_id(&self) -> Option<i32> {
        (self.nCurNodeId >= 0).then_some(self.nCurNodeId)
    }

    /// Previous node identifier along the route, or `None` when unset.
    pub fn previous_node_id(&self) -> Option<i32> {
        (self.nPrevNodeId >= 0).then_some(self.nPrevNodeId)
    }

    /// Current cursor step index within `path_node_indices`.
    pub fn step_index(&self) -> i32 {
        self.nStepIndex
    }

    /// Goal-reached node index, or `None` when cancelled or unset.
    pub fn goal_reached_index(&self) -> Option<i32> {
        (self.nGoalReachedIdx >= 0).then_some(self.nGoalReachedIdx)
    }

    /// Asynchronous pathfinding job state (`0` none, `1` queued, `2` running, `3` complete).
    pub fn job_state(&self) -> i32 {
        self.nJobState
    }

    /// Edge cost scale multiplier applied during pathfinding.
    pub fn cost_scale(&self) -> f32 {
        self.flCostScale
    }

    /// Maximum agent radius constraint applied during pathfinding.
    pub fn max_radius(&self) -> f32 {
        self.flMaxRadius
    }

    /// Navigation graph currently bound to this route cursor, if any.
    pub fn graph(&self) -> Option<&RouteGraph> {
        // SAFETY: `pGraph` is null or points to the bound `RouteGraph`.
        unsafe { self.pGraph.as_ref() }
    }

    /// Start graph node of this route cursor, if set.
    pub fn start_node(&self) -> Option<&RouteNodeGraph> {
        // SAFETY: `pStartNode` is null or points to a live `RouteNodeGraph`.
        unsafe { self.pStartNode.as_ref() }
    }

    /// Goal graph node of this route cursor, if set.
    pub fn goal_node(&self) -> Option<&RouteNodeGraph> {
        // SAFETY: `pGoalNode` is null or points to a live `RouteNodeGraph`.
        unsafe { self.pGoalNode.as_ref() }
    }

    /// Active edge being traversed from the current node, if set.
    pub fn current_edge(&self) -> Option<&RouteEdge> {
        // SAFETY: `pCurEdge` is null or points to a live `RouteEdge`.
        unsafe { self.pCurEdge.as_ref() }
    }
}
