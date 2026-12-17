#[cfg(windows)]
mod actions;
#[cfg(windows)]
mod win32;

#[cfg(test)]
mod tests;

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tokio::sync::watch;
use tracing::debug;

use crate::core::models::OpenWindow;

/// Abstraction for enumerating and focusing top-level desktop windows.
pub trait WindowListProvider: Send + Sync {
    fn list_open_windows(&self) -> Vec<OpenWindow>;
    fn focus_window(&self, hwnd: u64) -> Result<()>;
    fn close_window(&self, _hwnd: u64) -> Result<()> {
        Ok(())
    }
}

/// Polls open Windows application windows and publishes updates only when the list changes.
pub async fn run_window_list_watcher(
    provider: Arc<dyn WindowListProvider>,
    poll_interval: Duration,
    windows_tx: watch::Sender<Vec<OpenWindow>>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut ticker = tokio::time::interval(poll_interval);
    let mut last_windows: Option<Vec<OpenWindow>> = None;

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    debug!("Window list watcher shutting down");
                    break;
                }
            }
            _ = ticker.tick() => {
                let prov = Arc::clone(&provider);
                if let Ok(windows) = tokio::task::spawn_blocking(move || prov.list_open_windows()).await {
                    if last_windows.as_ref() != Some(&windows) {
                        let _ = windows_tx.send(windows.clone());
                        last_windows = Some(windows);
                    }
                }
            }
        }
    }
}

#[cfg(windows)]
pub use win32::Win32WindowListProvider;

#[cfg(not(windows))]
mod fallback {
    use anyhow::Result;

    use super::WindowListProvider;
    use crate::core::models::OpenWindow;

    #[derive(Debug, Default)]
    pub struct Win32WindowListProvider;

    impl WindowListProvider for Win32WindowListProvider {
        fn list_open_windows(&self) -> Vec<OpenWindow> {
            Vec::new()
        }

        fn focus_window(&self, _hwnd: u64) -> Result<()> {
            Ok(())
        }
    }
}

#[cfg(not(windows))]
pub use fallback::Win32WindowListProvider;
