use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct WakeWordDetector {
    pub enabled: Arc<AtomicBool>,
}

impl WakeWordDetector {
    pub fn new() -> Self {
        Self {
            enabled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn start(&self) {
        self.enabled.store(true, Ordering::Relaxed);
    }

    pub fn stop(&self) {
        self.enabled.store(false, Ordering::Relaxed);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }
}
