//! Work handed to the right thread.
//!
//! Two threads matter. The main thread runs the game update, and the render thread owns the D3D
//! immediate context, which is not free threaded: touching it from the update races the renderer
//! inside the driver. Each has a queue of its own, filled from anywhere and drained on the thread
//! that may do the work. The main queue is drained once per frame from NAMS's frame callback, the
//! render queue from the present hook, which hands the device and the context to each task.
//!
//! ```text
//!   any thread ──► main queue ───► drained in the frame callback, on the game thread
//!   any thread ──► render queue ─► drained in the present hook, with device and context
//! ```

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread::{sleep, spawn};
use std::time::Duration;

use arc_swap::ArcSwapOption;
use crossbeam_queue::SegQueue;
use windows::Win32::Graphics::Direct3D11::{ID3D11Device, ID3D11DeviceContext};

static QUEUED_TASKS: SegQueue<Box<dyn FnOnce() + Send>> = SegQueue::new();

/// Work that must run on the thread that owns the D3D immediate context.
///
/// The context is not free threaded: touching it from the game update, as anything reading a
/// texture back would, races the renderer inside the driver. Tasks queued here are drained from
/// the present hook and handed the device and context to use.
pub type RenderTask = Box<dyn FnOnce(&ID3D11Device, &ID3D11DeviceContext) + Send>;

static QUEUED_RENDER_TASKS: SegQueue<RenderTask> = SegQueue::new();

/// Queues work to run on the render thread with the game's device and context.
pub fn queue_render(task: impl FnOnce(&ID3D11Device, &ID3D11DeviceContext) + Send + 'static) {
    QUEUED_RENDER_TASKS.push(Box::new(task));
}

/// True while tasks queued with `queue_render` wait to run.
pub fn has_pending_render_tasks() -> bool {
    !QUEUED_RENDER_TASKS.is_empty()
}

/// Runs every queued render task. Call only from the thread that owns the immediate context.
#[doc(hidden)]
pub fn drain_render_tasks(device: &ID3D11Device, context: &ID3D11DeviceContext) {
    let count = QUEUED_RENDER_TASKS.len();
    for _ in 0..count {
        match QUEUED_RENDER_TASKS.pop() {
            Some(task) => task(device, context),
            None => break,
        }
    }
}

#[doc(hidden)]
pub fn drain_main_tasks() {
    let count = QUEUED_TASKS.len();
    for _ in 0..count {
        if let Some(task) = QUEUED_TASKS.pop() {
            task();
        }
    }
}

/// Drops every queued main-thread task without running it.
#[doc(hidden)]
pub fn clear_main_tasks() {
    while let Some(task) = QUEUED_TASKS.pop() {
        drop(task);
    }
}


/// Runs `callback` once, on the main queue at its first drain after `milliseconds` have passed; the wait is counted on a new thread spawned for it.
pub fn set_timeout(milliseconds: u64, callback: impl Fn() + Send + 'static) {
    let timeout = Duration::from_millis(milliseconds);
    let callback = Arc::new(Mutex::new(Some(callback)));
    let callback_clone = Arc::clone(&callback);

    spawn(move || {
        sleep(timeout);
        queue_main(move || {
            if let Some(callback) = callback_clone.lock().unwrap().take() {
                callback();
            }
        });
    });
}

/// Queues `param_task` to run once at the next drain of the main queue, on the scene task each frame before the pre-update handlers.
pub fn queue_main(param_task: impl FnOnce() + Send + 'static) {
    QUEUED_TASKS.push(Box::new(param_task));
}

/// One-shot completion signal returned by [`queue_main_await`].
pub struct TaskNotify {
    done: AtomicBool,
    waker: ArcSwapOption<Waker>,
}

/// Future resolving once its [`TaskNotify`] has been signalled.
pub struct Notified<'a>(&'a TaskNotify);

impl TaskNotify {
    fn new() -> Self {
        Self {
            done: AtomicBool::new(false),
            waker: ArcSwapOption::const_empty(),
        }
    }

    fn notify_one(&self) {
        self.done.store(true, Ordering::SeqCst);
        if let Some(waker) = self.waker.swap(None) {
            waker.wake_by_ref();
        }
    }

    /// Returns a future that resolves once the queued task finishes.
    pub fn notified(&self) -> Notified<'_> {
        Notified(self)
    }
}

impl Future for Notified<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0.done.load(Ordering::Acquire) {
            return Poll::Ready(());
        }
        self.0.waker.store(Some(Arc::new(cx.waker().clone())));
        if self.0.done.load(Ordering::SeqCst) {
            return Poll::Ready(());
        }
        Poll::Pending
    }
}

/// Queues a task to run at the start of the next frame and returns a completion signal.
pub fn queue_main_await(param_task: impl FnOnce() + Send + 'static) -> Arc<TaskNotify> {
    let signal = Arc::new(TaskNotify::new());
    let signal_clone = signal.clone();
    QUEUED_TASKS.push(Box::new(move || {
        param_task();
        signal_clone.notify_one();
    }));
    signal
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::pin::pin;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Poll, Waker};

    use super::{drain_main_tasks, queue_main_await};

    #[test]
    fn queued_completion_survives_registration_order() {
        let runs = Arc::new(AtomicUsize::new(0));
        let mut context = Context::from_waker(Waker::noop());

        for (index, complete_before_registration) in [true, false].into_iter().enumerate() {
            let completed = runs.clone();
            let notification = queue_main_await(move || {
                completed.fetch_add(1, Ordering::SeqCst);
            });
            if complete_before_registration {
                drain_main_tasks();
            }

            let mut waiting = pin!(notification.notified());
            if !complete_before_registration {
                assert_eq!(waiting.as_mut().poll(&mut context), Poll::Pending);
                drain_main_tasks();
            }
            assert_eq!(waiting.as_mut().poll(&mut context), Poll::Ready(()));
            assert_eq!(runs.load(Ordering::SeqCst), index + 1);
        }
    }
}
