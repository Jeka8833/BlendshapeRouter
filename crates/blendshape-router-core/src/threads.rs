//! Threads of a router: counting them, so that a shutdown can wait, and the one for callbacks.
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Counts the running threads.
#[derive(Clone, Debug, Default)]
pub(crate) struct Threads(Arc<(Mutex<usize>, Condvar)>);

/// Belongs to a running thread.
#[derive(Debug)]
struct Running(Threads);

impl Drop for Running {
    fn drop(&mut self) {
        *lock(&self.0.0.0) -= 1;
        self.0.0.1.notify_all();
    }
}

impl Threads {
    fn enter(&self) -> Running {
        *lock(&self.0.0) += 1;
        Running(self.clone())
    }

    /// Starts a thread that a shutdown waits for.
    pub(crate) fn start(
        &self,
        name: &str,
        body: impl FnOnce() + Send + 'static,
    ) -> std::io::Result<()> {
        let running = self.enter();
        let body = move || {
            let _running = running;
            body();
        };
        std::thread::Builder::new().name(name.into()).spawn(body).map(|_| ())
    }

    /// Waits until all threads have ended, but not longer than `limit`.
    pub(crate) fn wait(&self, limit: Duration) {
        let count = lock(&self.0.0);
        let _ = self.0.1.wait_timeout_while(count, limit, |count| *count > 0);
    }

    /// The thread for callbacks. Jobs run one by one and never at the same time. While the code of
    /// the application runs, a shutdown does not wait for it.
    pub(crate) fn start_callbacks(&self) -> std::io::Result<Sender<Job>> {
        let (sender, jobs) = channel::<Job>();
        let threads = self.clone();
        let running = self.enter();
        let body = move || {
            let mut running = Some(running);
            for job in jobs {
                drop(running.take());
                job();
                running = Some(threads.enter());
            }
        };
        std::thread::Builder::new().name("BlendshapeRouter callbacks".into()).spawn(body)?;
        Ok(sender)
    }
}

/// Something to do once.
pub type Job = Box<dyn FnOnce() + Send>;
