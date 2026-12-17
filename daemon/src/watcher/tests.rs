use std::collections::VecDeque;
use std::fs;
use std::sync::Mutex;

use tempfile::TempDir;

use super::*;

struct MockProvider {
    sequence: Mutex<VecDeque<ForegroundApp>>,
}

impl ForegroundProvider for MockProvider {
    fn current_foreground(&self) -> Option<ForegroundApp> {
        self.sequence.lock().ok()?.pop_front()
    }
}

#[tokio::test]
async fn watcher_switches_profiles_and_deduplicates() {
    let dir = TempDir::new().expect("temp dir");
    fs::write(
        dir.path().join("default.json"),
        r##"{"schema_version":1,"id":"default","name":"Default","grid":{"rows":2,"cols":4},"theme":{"accent_color":"#FF5A1F"}}"##,
    )
    .expect("write default");
    fs::write(
        dir.path().join("vscode.json"),
        r##"{"schema_version":1,"id":"vscode","name":"VS Code","target_exe":"Code.exe","grid":{"rows":2,"cols":4},"theme":{"accent_color":"#007ACC"}}"##,
    )
    .expect("write vscode");

    let profiles = Arc::new(RwLock::new(
        ProfileStore::load_from_dir(dir.path()).expect("load profiles"),
    ));
    let provider = Arc::new(MockProvider {
        sequence: Mutex::new(VecDeque::from([
            ForegroundApp {
                exe_name: "Code.exe".to_string(),
                window_title: "lib.rs".to_string(),
            },
            ForegroundApp {
                exe_name: "Code.exe".to_string(),
                window_title: "main.rs".to_string(),
            },
            ForegroundApp {
                exe_name: "notepad.exe".to_string(),
                window_title: "Untitled".to_string(),
            },
        ])),
    });

    let (tx, mut rx) = watch::channel(ActiveContext::default());
    let (_profiles_rev_tx, profiles_rev_rx) = watch::channel(0u64);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let handle = tokio::spawn(run_watcher_loop(
        provider,
        profiles,
        Duration::from_millis(10),
        tx,
        profiles_rev_rx,
        shutdown_rx,
    ));

    rx.changed().await.expect("first switch");
    assert_eq!(rx.borrow().profile_id, "vscode");
    assert_eq!(rx.borrow().exe_name, "Code.exe");

    rx.changed().await.expect("second switch");
    assert_eq!(rx.borrow().profile_id, "default");
    assert_eq!(rx.borrow().exe_name, "notepad.exe");

    let _ = shutdown_tx.send(true);
    let _ = handle.await;
}
