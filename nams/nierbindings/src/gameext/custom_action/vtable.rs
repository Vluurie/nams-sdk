use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::bindings::funcgen::Funcs::_purecall;
use crate::bindings::hap::hapArea::HapActionNode;
use crate::bindings::hap::{Action, ActionUpdateContext, State};
use crate::bindings::lib::TypeId;
use crate::bindings::lib::Archive;
use crate::gameext::threads::ActionTick;

use super::base::ActionBase;
use super::class::{CustomAction, base_vtable, new_by_parse};
use super::create_mixin::NewByParse;
use super::field::ParseError;
use super::tick::Tick;

pub(crate) fn build<A: CustomAction>() {
    let slots = A::slots();
    unsafe {
        slots
            .vtable
            .copy_from(base_vtable::<A>().cast::<usize>(), A::Base::VTABLE_SLOTS);

        let vtable = &mut *slots.vtable_ptr();
        vtable.isKindOf = is_kind_of::<A>;
        vtable.getTypeId = get_type_id::<A>;
        vtable.vFree = free::<A>;
        vtable.getClassNode = get_class_node::<A>;
        vtable.parse = parse::<A>;
        vtable.onReset = on_reset::<A>;
        vtable.onClear = on_clear::<A>;
        vtable.onExecute = on_execute::<A>;
        vtable.update = update::<A>;
        vtable.forceCheckUpdate = force_check_update::<A>;
        vtable.onEnable = on_enable::<A>;
        vtable.onDisable = on_disable::<A>;
        vtable.onSuspend = on_suspend::<A>;
    }
}

pub(crate) fn factory<A: CustomAction>() -> NewByParse {
    new_by_parse::<A>
}

fn base<A: CustomAction>() -> &'static crate::bindings::hap::VTHapAction {
    unsafe { &*base_vtable::<A>() }
}

/// Runs the hook with a `Tick` around `ctx`.
fn with_tick<R>(ctx: &mut ActionUpdateContext, hook: impl FnOnce(&mut Tick<'_, '_>) -> R) -> R {
    // SAFETY: actions are updated by the HAP tick, which runs inside the scene task outside its
    // parallel phases; the hook is the only token holder for its duration.
    unsafe { ActionTick::with(|token| hook(&mut Tick::new(ctx, token))) }
}

unsafe extern "C" fn is_kind_of<A: CustomAction>(this: *mut Action, type_id: TypeId) -> bool {
    if u32::from(type_id) == A::TYPE_ID {
        return true;
    }
    unsafe { (base::<A>().isKindOf)(this, type_id) }
}

unsafe extern "C" fn get_type_id<A: CustomAction>(_this: *mut Action) -> TypeId {
    unsafe { TypeId::new_unchecked(A::TYPE_ID) }
}

/// The deleting destructor: drops the Rust fields, then lets the base destruct and, when `flags`
/// asks for it, free the action.
unsafe extern "C" fn free<A: CustomAction>(this: *mut Action, flags: u32) -> *mut Action {
    unsafe {
        if !this.is_null() {
            let _ = catch_unwind(AssertUnwindSafe(|| A::drop_fields(this.cast::<A>())));
        }
        (base::<A>().vFree)(this, flags)
    }
}

unsafe extern "C" fn get_class_node<A: CustomAction>(_this: *mut Action) -> *mut HapActionNode {
    A::slots().node.get()
}

/// Reads the action, or writes it while the archive writes. Only a read records the parse error
/// and runs `on_parsed`.
unsafe extern "C" fn parse<A: CustomAction>(
    this: *mut Action,
    archive: *mut Archive,
) -> bool {
    // SAFETY: `parse` runs on an action built by `new_by_parse` with a live archive;
    // the base reference is not used once the whole action is borrowed.
    catch_unwind(AssertUnwindSafe(|| unsafe {
        let (Some(base), Some(archive)) = (this.cast::<A::Base>().as_mut(), archive.as_mut())
        else {
            return false;
        };
        if !archive.has_data() {
            return base.parse(archive) && (*this.cast::<A>()).parse_fields(archive).is_ok();
        }
        if !base.parse(archive) {
            A::slots().set_parse_error(None);
            return false;
        }
        let action = &mut *this.cast::<A>();
        let failed = action.parse_fields(archive).err().map(|ParseError { field }| field);
        A::slots().set_parse_error(failed);
        failed.is_none() && action.on_parsed()
    }))
    .unwrap_or(false)
}

unsafe extern "C" fn on_reset<A: CustomAction>(this: *mut Action, state: *mut State) {
    unsafe {
        (base::<A>().onReset)(this, state);
        if let (Some(action), Some(state)) = ((this as *mut A).as_mut(), state.as_mut()) {
            let _ = catch_unwind(AssertUnwindSafe(|| action.on_reset(state)));
        }
    }
}

unsafe extern "C" fn on_clear<A: CustomAction>(this: *mut Action) {
    unsafe {
        (base::<A>().onClear)(this);
        if let Some(action) = (this as *mut A).as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| action.on_clear()));
        }
    }
}

/// Skips the base when it leaves the slot abstract.
unsafe extern "C" fn on_execute<A: CustomAction>(this: *mut Action, ctx: *mut ActionUpdateContext) {
    unsafe {
        let base_execute = base::<A>().onExecute;
        if base_execute as usize != _purecall.address() {
            base_execute(this, ctx);
        }
        if let (Some(action), Some(ctx)) = ((this as *mut A).as_mut(), ctx.as_mut()) {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                with_tick(ctx, |tick| action.on_execute(tick));
            }));
        }
    }
}

/// Skips the base when it leaves the slot abstract.
unsafe extern "C" fn update<A: CustomAction>(this: *mut Action, ctx: *mut ActionUpdateContext) {
    unsafe {
        let base_update = base::<A>().update;
        if base_update as usize != _purecall.address() {
            base_update(this, ctx);
        }
        if let (Some(action), Some(ctx)) = ((this as *mut A).as_mut(), ctx.as_mut()) {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                with_tick(ctx, |tick| action.update(tick));
            }));
        }
    }
}

unsafe extern "C" fn force_check_update<A: CustomAction>(
    this: *mut Action,
    ctx: *mut ActionUpdateContext,
) {
    unsafe {
        (base::<A>().forceCheckUpdate)(this, ctx);
        if let (Some(action), Some(ctx)) = ((this as *mut A).as_mut(), ctx.as_mut()) {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                with_tick(ctx, |tick| action.force_check_update(tick));
            }));
        }
    }
}

unsafe extern "C" fn on_enable<A: CustomAction>(this: *mut Action) {
    unsafe {
        (base::<A>().onEnable)(this);
        if let Some(action) = (this as *mut A).as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| action.on_enable()));
        }
    }
}

unsafe extern "C" fn on_disable<A: CustomAction>(this: *mut Action) {
    unsafe {
        (base::<A>().onDisable)(this);
        if let Some(action) = (this as *mut A).as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| action.on_disable()));
        }
    }
}

unsafe extern "C" fn on_suspend<A: CustomAction>(this: *mut Action, suspend: bool) {
    unsafe {
        (base::<A>().onSuspend)(this, suspend);
        if let Some(action) = (this as *mut A).as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| action.on_suspend(suspend)));
        }
    }
}
