use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::core::models::DeckItemType;

struct CountingShortcutPlugin(Arc<AtomicUsize>);

impl ActionPlugin for CountingShortcutPlugin {
    fn kind(&self) -> &'static str {
        "shortcut"
    }
    fn execute(&self, _action: &ActionConfig) -> Result<()> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn registry_dispatches_and_rejects_unconfigured_items() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut reg = ActionRegistry::default();
    reg.register(Arc::new(CountingShortcutPlugin(Arc::clone(&calls))));

    let button = DeckItem {
        id: "btn_test".to_string(),
        preset: None,
        page: 0,
        row: 0,
        col: 0,
        row_span: 1,
        col_span: 1,
        item_type: DeckItemType::Button,
        label: Some("TEST".to_string()),
        icon: None,
        icon_hash: None,
        action: Some(ActionConfig::Shortcut {
            keys: vec!["Ctrl".to_string(), "T".to_string()],
        }),
        feedback: None,
        metrics: Vec::new(),
        control: None,
        min: None,
        max: None,
    };
    reg.execute_item(&button).expect("execute shortcut");
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    let no_action = DeckItem { action: None, ..button };
    assert!(reg.execute_item(&no_action).is_err());
}

#[test]
fn builtins_register_all_catalog_actions_and_deserialize() {
    let reg = ActionRegistry::with_builtins();
    for kind in [
        "shortcut",
        "macro",
        "media",
        "audio",
        "audio_output",
        "display",
        "launch_app",
        "explorer",
        "power",
        "radio",
        "open_url",
        "system",
    ] {
        assert!(reg.plugins.contains_key(kind), "missing builtin plugin {kind}");
    }

    let payloads = [
        r#"{"kind":"audio_output","operation":"cycle","devices":["USB","Headphones"]}"#,
        r#"{"kind":"display","mode":"cycle","modes":["extend","internal"]}"#,
        r#"{"kind":"display","mode":"extend"}"#,
        r#"{"kind":"launch_app","target":"notepad.exe"}"#,
        r#"{"kind":"explorer","path":"downloads"}"#,
        r#"{"kind":"power","operation":"sleep"}"#,
        r#"{"kind":"radio","target":"bluetooth","operation":"toggle"}"#,
        r#"{"kind":"open_url","url":"https://github.com"}"#,
        r#"{"kind":"system","operation":"open_settings","page":"sound"}"#,
        r#"{"kind":"system","operation":"search"}"#,
    ];
    for raw in payloads {
        let parsed: ActionConfig = serde_json::from_str(raw).expect("parse catalog action");
        assert!(reg.plugins.contains_key(action_kind(&parsed)));
    }
}
