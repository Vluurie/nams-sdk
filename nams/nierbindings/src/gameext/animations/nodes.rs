//! Nodes: the tree an animation manager plays.
//!
//! Every clip or blend an animation manager plays is a node under 1 root that plays all its
//! children at the same time. A play node plays 1 clip; a grid or ring blend node holds clips of
//! its own and weights them by a blend point. A node is created by a play call, stays in the tree
//! while it plays or fades, and is freed when it is stopped without fade or has faded out. Its
//! class is told by its vtable.

use crate::{
    CCharArrayExt, VTClass,
    bindings::{
        Animation::Motion::{Node, NodeGridBlend, NodeParallel, NodePlay, NodeRingBlend},
        funcgen::Funcs::Animation_Motion_Node_Destroy,
    },
};

/// A node as the class it was created as.
pub enum NodeDowncast<'a> {
    /// A plain node, or a class without a variant here.
    Node,
    NodePlay(&'a NodePlay),
    NodeParallel(&'a NodeParallel),
    NodeGridBlend(&'a NodeGridBlend),
    NodeRingBlend(&'a NodeRingBlend),
}

/// Mutable [`NodeDowncast`].
pub enum NodeDowncastMut<'a> {
    /// A plain node, or a class without a variant here.
    Node,
    NodePlay(&'a mut NodePlay),
    NodeParallel(&'a mut NodeParallel),
    NodeGridBlend(&'a mut NodeGridBlend),
    NodeRingBlend(&'a mut NodeRingBlend),
}

/// The class a node was created as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    /// A plain node, or a class without a variant here.
    Node,
    Play,
    Parallel,
    GridBlend,
    RingBlend,
}

impl Node {
    /// The class this node was created as, told by its vtable.
    pub fn kind(&self) -> NodeKind {
        match self.downcast() {
            NodeDowncast::Node => NodeKind::Node,
            NodeDowncast::NodePlay(_) => NodeKind::Play,
            NodeDowncast::NodeParallel(_) => NodeKind::Parallel,
            NodeDowncast::NodeGridBlend(_) => NodeKind::GridBlend,
            NodeDowncast::NodeRingBlend(_) => NodeKind::RingBlend,
        }
    }

    /// The name the node was played or created under; empty when it is not text.
    pub fn name(&self) -> &str {
        self.node_name.to_str().unwrap_or_default()
    }

    /// Removes this node from its tree and frees it. The node must not be used afterwards.
    #[inline(always)]
    pub fn destroy(&mut self) {
        unsafe {
            Animation_Motion_Node_Destroy(self, self);
        }
    }

    /// This node as the class it was created as, told by its vtable.
    pub fn downcast(&self) -> NodeDowncast<'_> {
        let vt = self.vt as usize;
        let node: *const Node = self;
        unsafe {
            if vt == NodePlay::vtable_address() {
                NodeDowncast::NodePlay(&*node.cast())
            } else if vt == NodeParallel::vtable_address() {
                NodeDowncast::NodeParallel(&*node.cast())
            } else if vt == NodeGridBlend::vtable_address() {
                NodeDowncast::NodeGridBlend(&*node.cast())
            } else if vt == NodeRingBlend::vtable_address() {
                NodeDowncast::NodeRingBlend(&*node.cast())
            } else {
                NodeDowncast::Node
            }
        }
    }

    /// Mutable [`Self::downcast`].
    pub fn downcast_mut(&mut self) -> NodeDowncastMut<'_> {
        let vt = self.vt as usize;
        let node: *mut Node = self;
        unsafe {
            if vt == NodePlay::vtable_address() {
                NodeDowncastMut::NodePlay(&mut *node.cast())
            } else if vt == NodeParallel::vtable_address() {
                NodeDowncastMut::NodeParallel(&mut *node.cast())
            } else if vt == NodeGridBlend::vtable_address() {
                NodeDowncastMut::NodeGridBlend(&mut *node.cast())
            } else if vt == NodeRingBlend::vtable_address() {
                NodeDowncastMut::NodeRingBlend(&mut *node.cast())
            } else {
                NodeDowncastMut::Node
            }
        }
    }
}
