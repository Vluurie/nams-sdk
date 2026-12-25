//! Plain-English type aliases for world navigation graphs and route cursors.

#![forbid(unsafe_code)]

use nierbindings::bindings::Hw::NavigationManager as NativeNavigationManager;
use nierbindings::bindings::cModel::Route::{
    NavRouteCursor as NativeNavRouteCursor, RouteEdge as NativeRouteEdge,
    RouteGraph as NativeRouteGraph, RouteNodeGraph, WaypointNode as NativeWaypointNode,
};
pub use nierbindings::gameext::world::navigation::*;

/// Global navigation graph and pathfinding job manager (`NavigationManager`).
pub type NavigationManager = NativeNavigationManager;

/// Directed waypoint navigation graph (`RouteGraph`).
pub type RouteGraph = NativeRouteGraph;

/// Waypoint node in a navigation graph (`RouteNodeGraph`).
pub type RouteNode = RouteNodeGraph;

/// Directed passability edge between navigation nodes (`RouteEdge`).
pub type RouteEdge = NativeRouteEdge;

/// Indexed waypoint descriptor entry in a navigation graph (`WaypointNode`).
pub type WaypointNode = NativeWaypointNode;

/// Per-actor route cursor and active path state (`NavRouteCursor`).
pub type NavRouteCursor = NativeNavRouteCursor;
