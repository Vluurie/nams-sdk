use std::mem::{offset_of, transmute};
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::bindings::cModel::Behavior::BAB::VTableBehavior;
use crate::bindings::cModel::Behavior::Behavior;
use crate::bindings::func_ptr::vAwake;

use super::base::BehaviorBase;
use super::class::{BehaviorLayout, FreeFn, SpawnFn, base_vtable};
use super::hooks::{BehaviorHooks, InstallHooks};

const _: () = assert!(offset_of!(VTableBehavior, vFree) == 0x0);
const _: () = assert!(offset_of!(VTableBehavior, vOnSpawn) == 0x28);
const _: () = assert!(offset_of!(VTableBehavior, vPreUpdate) == 0x38);
const _: () = assert!(offset_of!(VTableBehavior, vUpdate) == 0x40);

pub(crate) fn build<B>()
where
    B: BehaviorLayout + BehaviorHooks + InstallHooks<B::Base>,
{
    let slots = B::slots();
    unsafe {
        slots.copy_from(
            (base_vtable::<B>() as *const VTableBehavior).cast::<usize>(),
            B::Base::VTABLE_SLOTS,
        );

        let vtable = &mut *slots.get::<VTableBehavior>();
        let free: FreeFn = free::<B>;
        let spawn: SpawnFn = on_spawn::<B>;
        vtable.vFree = free as *mut ();
        vtable.vOnSpawn = transmute::<SpawnFn, vAwake>(spawn);
        vtable.vPreUpdate = pre_update::<B>;
        vtable.vUpdate = update::<B>;
        B::install(&mut *slots.get::<<B::Base as BehaviorBase>::VTable>());
    }
}

unsafe extern "C" fn free<B>(this: *mut Behavior, flags: u32) -> *mut Behavior
where
    B: BehaviorLayout + BehaviorHooks,
{
    unsafe {
        if let Some(behavior) = this.cast::<B>().as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| behavior.on_free()));
            let _ = catch_unwind(AssertUnwindSafe(|| B::drop_fields(behavior)));
        }
        let base_free: FreeFn = transmute(base_vtable::<B>().vFree);
        base_free(this, flags)
    }
}

unsafe extern "C" fn on_spawn<B>(this: *mut Behavior) -> u32
where
    B: BehaviorLayout + BehaviorHooks,
{
    unsafe {
        let base_spawn: SpawnFn = transmute(base_vtable::<B>().vOnSpawn);
        if base_spawn(this) == 0 {
            return 0;
        }
        let spawned = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>().as_mut().is_some_and(B::on_spawn)
        }))
        .unwrap_or(false);
        u32::from(spawned)
    }
}

unsafe extern "C" fn pre_update<B>(this: *mut Behavior)
where
    B: BehaviorLayout + BehaviorHooks,
{
    unsafe {
        (base_vtable::<B>().vPreUpdate)(this);
        if terminated(this) {
            return;
        }
        if let Some(behavior) = this.cast::<B>().as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| behavior.pre_update()));
        }
    }
}

unsafe extern "C" fn update<B>(this: *mut Behavior)
where
    B: BehaviorLayout + BehaviorHooks,
{
    unsafe {
        if terminated(this) {
            return;
        }
        if let Some(behavior) = this.cast::<B>().as_mut() {
            let skip = catch_unwind(AssertUnwindSafe(|| {
                behavior.update();
                behavior.skip_base_update()
            }))
            .unwrap_or(false);
            if skip || terminated(this) {
                return;
            }
        }
        (base_vtable::<B>().vUpdate)(this);
        if terminated(this) {
            return;
        }
        if let Some(behavior) = this.cast::<B>().as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| behavior.after_update()));
        }
    }
}

fn terminated(this: *mut Behavior) -> bool {
    unsafe { this.as_ref() }.is_some_and(|behavior| behavior.is_terminated())
}
