use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Counts what is being locked or unlocked right now.
#[derive(Clone, Debug, Default)]
pub struct Work(Arc<AtomicUsize>);

/// Counts as long as it lives.
#[derive(Debug)]
pub struct Working(Work);

impl Work {
    pub fn start(&self) -> Working {
        self.0.fetch_add(1, Ordering::Relaxed);
        Working(self.clone())
    }

    #[cfg(any(test, not(target_os = "android")))]
    pub fn is_going_on(&self) -> bool {
        self.0.load(Ordering::Relaxed) > 0
    }
}

impl Drop for Working {
    fn drop(&mut self) {
        self.0.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Keeps the window open while Arke works, because an end in the middle would leave an unfinished
/// file behind.
#[cfg(not(target_os = "android"))]
pub fn finish_first(window: &tauri::Window, event: &tauri::WindowEvent) {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;

    if let tauri::WindowEvent::CloseRequested { api, .. } = event
        && window.state::<Work>().is_going_on()
    {
        api.prevent_close();
        window
            .dialog()
            .message("Arke is still working. Close it when that is done, so that nothing is left half finished.")
            .title("Arke")
            .parent(window)
            .show(|_| {});
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_counts_until_all_of_it_is_done() {
        let work = Work::default();
        let first = work.start();
        let second = work.start();
        drop(first);
        assert!(work.is_going_on());
        drop(second);
        assert!(!work.is_going_on());
    }
}
