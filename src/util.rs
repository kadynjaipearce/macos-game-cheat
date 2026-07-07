use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

struct Thread {
    handle: Option<thread::JoinHandle<()>>,
    is_running: Arc<AtomicBool>,
}

impl Thread {
    fn new<F>(interval: Duration, mut task: F) -> Self
    where
        F: FnMut() + Send + 'static,
    {
        let is_running = Arc::new(AtomicBool::new(true));
        let keep_running = Arc::clone(&is_running);

        let handle = thread::spawn(move || {
            while keep_running.load(Ordering::Relaxed) {
                task();
                thread::sleep(interval);
            }
        });

        Self {
            handle: Some(handle),
            is_running,
        }
    }

    fn stop(&mut self) {
        self.is_running.store(false, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for Thread {
    fn drop(&mut self) {
        self.stop();
    }
}

pub struct FastThread(Thread);

pub struct SlowThread(Thread);

impl FastThread {
    pub fn new<F>(task: F) -> Self
    where
        F: FnMut() + Send + 'static,
    {
        Self(Thread::new(Duration::from_micros(2), task)) // 500hz
    }
}

impl SlowThread {
    pub fn new<F>(task: F) -> Self
    where
        F: FnMut() + Send + 'static,
    {
        Self(Thread::new(Duration::from_micros(500), task)) // 2hz
    }
}
