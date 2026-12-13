use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};

use nierbindings::abi::Abi;

use crate::events::{BackBufferView, PresentFrame};

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderTaskError {
    UnsupportedBackend,
    Unavailable,
    QueueFull,
    Cancelled,
    Rejected(u32),
}

/// Work handed to NAMS to run on one of its two threads.
///
/// The main thread runs the update; a task queued with `add_task` runs at the start of the next
/// frame, before any plugin callback of that frame. The render thread presents the frame; a task
/// queued with `add_render_task` runs during presentation on either D3D11 or D3D12 and receives
/// a [`BackBufferView`] valid during the call.
/// Both queues are drained whether or not the plugin registered a frame or render callback.
///
/// ```no_run
/// use nams_sdk::services::host_services;
///
/// fn from_a_worker_thread(hp: i32) {
///     host_services().tasks.add_task(move || {
///         // runs on the game thread next frame
///     });
/// }
/// ```
#[repr(C)]
#[derive(Clone, Abi)]
pub struct TaskApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub add_task: extern "C" fn(
        run: extern "C" fn(context: *mut c_void),
        cancel: extern "C" fn(context: *mut c_void),
        context: *mut c_void,
    ) -> bool,
    #[doc(hidden)]
    pub add_render_task: extern "C" fn(
        run: extern "C" fn(context: *mut c_void, frame: *const PresentFrame),
        cancel: extern "C" fn(context: *mut c_void),
        context: *mut c_void,
    ) -> u32,
}

extern "C" fn run_task<F: FnOnce()>(context: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if context.is_null() {
            return;
        }
        let task = unsafe { Box::from_raw(context.cast::<F>()) };
        task();
    }));
}

extern "C" fn drop_task<F>(context: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if context.is_null() {
            return;
        }
        drop(unsafe { Box::from_raw(context.cast::<F>()) });
    }));
}

extern "C" fn run_render_task<F: FnOnce(&BackBufferView)>(
    context: *mut c_void,
    frame: *const PresentFrame,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if context.is_null() {
            return;
        }
        let task = unsafe { Box::from_raw(context.cast::<F>()) };
        if let Some(view) = unsafe { BackBufferView::from_present_frame(frame) } {
            task(&view);
        }
    }));
}

extern "C" fn drop_render_task<F>(context: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if context.is_null() {
            return;
        }
        drop(unsafe { Box::from_raw(context.cast::<F>()) });
    }));
}

impl TaskApi {
    /// Runs `task` once on the main thread at the start of the next frame.
    pub fn add_task<F: FnOnce() + Send + 'static>(&self, task: F) {
        let context = Box::into_raw(Box::new(task)).cast::<c_void>();
        if !(self.add_task)(run_task::<F>, drop_task::<F>, context) {
            drop_task::<F>(context);
        }
    }

    /// Runs `task` once on the render thread during presentation (D3D11 or D3D12) with the
    /// active frame's [`BackBufferView`].
    pub fn add_render_task<F: FnOnce(&BackBufferView) + Send + 'static>(
        &self,
        task: F,
    ) -> Result<(), RenderTaskError> {
        let context = Box::into_raw(Box::new(task)).cast::<c_void>();
        let status = (self.add_render_task)(run_render_task::<F>, drop_render_task::<F>, context);
        if status == 0 {
            return Ok(());
        }
        drop_render_task::<F>(context);
        Err(match status {
            1 => RenderTaskError::UnsupportedBackend,
            2 => RenderTaskError::Unavailable,
            3 => RenderTaskError::QueueFull,
            4 => RenderTaskError::Cancelled,
            other => RenderTaskError::Rejected(other),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::c_void;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::{RenderTaskError, TaskApi};
    use crate::PresentFrame;
    use crate::services::{ServiceId, host_services, offered_service};

    #[test]
    fn task_service_is_offered_as_v1() {
        let services = host_services();
        assert_eq!(
            offered_service(services, ServiceId::TASKS, 1),
            std::ptr::from_ref(services.tasks).cast()
        );
        assert!(offered_service(services, ServiceId::TASKS, 2).is_null());
    }

    struct Probe(Arc<AtomicUsize>);

    impl Drop for Probe {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    extern "C" fn main_task(
        _: extern "C" fn(*mut c_void),
        _: extern "C" fn(*mut c_void),
        _: *mut c_void,
    ) -> bool {
        false
    }

    extern "C" fn reject(
        _: extern "C" fn(*mut c_void, *const PresentFrame),
        _: extern "C" fn(*mut c_void),
        _: *mut c_void,
    ) -> u32 {
        1
    }

    extern "C" fn accept_then_cancel(
        _: extern "C" fn(*mut c_void, *const PresentFrame),
        cancel: extern "C" fn(*mut c_void),
        context: *mut c_void,
    ) -> u32 {
        cancel(context);
        0
    }

    #[test]
    fn rejected_main_task_drops_capture_without_running_it() {
        let api = TaskApi {
            size: std::mem::size_of::<TaskApi>() as u32,
            add_task: main_task,
            add_render_task: reject,
        };
        let dropped = Arc::new(AtomicUsize::new(0));
        let probe = Probe(Arc::clone(&dropped));
        api.add_task(move || {
            drop(probe);
            panic!("rejected main task executed");
        });
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn rejected_render_task_drops_capture_without_running_it() {
        let api = TaskApi {
            size: std::mem::size_of::<TaskApi>() as u32,
            add_task: main_task,
            add_render_task: reject,
        };
        let dropped = Arc::new(AtomicUsize::new(0));
        let probe = Probe(Arc::clone(&dropped));
        assert_eq!(
            api.add_render_task(move |_| {
                drop(probe);
                panic!("unsupported task executed");
            }),
            Err(RenderTaskError::UnsupportedBackend)
        );
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn accepted_render_task_can_release_capture_before_submit_returns() {
        let api = TaskApi {
            size: std::mem::size_of::<TaskApi>() as u32,
            add_task: main_task,
            add_render_task: accept_then_cancel,
        };
        let dropped = Arc::new(AtomicUsize::new(0));
        let probe = Probe(Arc::clone(&dropped));
        assert_eq!(
            api.add_render_task(move |_| {
                drop(probe);
                panic!("cancelled task executed");
            }),
            Ok(())
        );
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }
}
