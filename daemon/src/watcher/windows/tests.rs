use std::collections::VecDeque;
use std::sync::Mutex;

use super::*;

struct MockWindowProvider {
    snapshots: Mutex<VecDeque<Vec<OpenWindow>>>,
}

impl WindowListProvider for MockWindowProvider {
    fn list_open_windows(&self) -> Vec<OpenWindow> {
        self.snapshots
            .lock()
            .ok()
            .and_then(|mut q| q.pop_front())
            .unwrap_or_default()
    }

    fn focus_window(&self, _hwnd: u64) -> Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn window_list_watcher_deduplicates_identical_snapshots() {
    let win = OpenWindow {
        hwnd: 10,
        exe_name: "opera.exe".to_string(),
        title: "Opera".to_string(),
        is_active: true,
        icon_asset: None,
        icon_hash: None,
        has_audio: false,
        audio_muted: false,
    };
    let provider = Arc::new(MockWindowProvider {
        snapshots: Mutex::new(VecDeque::from([
            vec![win.clone()],
            vec![win.clone()],
            vec![
                win,
                OpenWindow {
                    hwnd: 20,
                    exe_name: "Code.exe".to_string(),
                    title: "VS Code".to_string(),
                    is_active: false,
                    icon_asset: None,
                    icon_hash: None,
                    has_audio: false,
                    audio_muted: false,
                },
            ],
        ])),
    });

    let (tx, mut rx) = watch::channel(Vec::new());
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let handle = tokio::spawn(run_window_list_watcher(
        provider,
        Duration::from_millis(10),
        tx,
        shutdown_rx,
    ));

    rx.changed().await.expect("first list");
    assert_eq!(rx.borrow().len(), 1);

    rx.changed().await.expect("second list after change");
    assert_eq!(rx.borrow().len(), 2);

    let _ = shutdown_tx.send(true);
    let _ = handle.await;
}

#[cfg(windows)]
#[test]
fn win32_window_provider_lists_without_crashing() {
    use crate::assets::{AssetManager, Win32WallpaperSource};
    let assets = Arc::new(AssetManager::new(Arc::new(Win32WallpaperSource), None));
    let provider = Win32WindowListProvider::new(assets);
    let first = provider.list_open_windows();
    let second = provider.list_open_windows();
    assert_eq!(first.len(), second.len());
}
