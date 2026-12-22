//! Behavior state machines.

use crate::VTClass;
use crate::bindings::cModel::Behavior::BAB::NPC;
use crate::bindings::cModel::Behavior::StateMachine::{
    FlightStateNPC, IsStateMachineContextChildClass, StateMachineContext, StateMachineContextNPC,
    StateMachineNode,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    FlightStateNPC_RemoveNpcAndFlightUnit, StateMachineNode_PropagateUpdateToChildren,
};
use crate::hooks::class_order_of_vtable;

impl StateMachineContext {
    /// This context as `T` when its class is `T` or derives from it.
    pub fn downcast_mut<T: IsStateMachineContextChildClass + VTClass>(&mut self) -> Option<&mut T> {
        let vtable = unsafe { *(&raw const *self).cast::<usize>() };
        let is_a = match (T::CLASS_ORDER, class_order_of_vtable(vtable)) {
            (Some((first, last)), Some(order)) => first <= order && order <= last,
            _ => vtable == T::vtable_address(),
        };
        is_a.then(|| unsafe { &mut *(&raw mut *self).cast::<T>() })
    }
}

impl StateMachineContextNPC {
    /// The NPC this context belongs to, `None` while it holds none.
    pub fn npc(&self) -> Option<&'static mut NPC> {
        unsafe { self.npc.as_mut() }?.downcast_mut::<NPC>()
    }
}

impl StateMachineNode {
    /// Ticks this node's first child and its next sibling, adds the frame time of `context` to the node's time in its state and returns 1.
    #[allow(deprecated)]
    pub fn propagate_update_to_children(&mut self, context: &mut StateMachineContext) -> i32 {
        i32::from(unsafe { StateMachineNode_PropagateUpdateToChildren(self, context) }.get())
    }
}

impl FlightStateNPC {
    /// Removes the flight unit this state spawned and the NPC of `context` from the world.
    #[allow(deprecated)]
    pub fn remove_npc_and_flight_unit(&mut self, context: &mut StateMachineContext) {
        unsafe { FlightStateNPC_RemoveNpcAndFlightUnit(self, context) }
    }
}
