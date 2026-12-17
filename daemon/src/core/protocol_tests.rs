use super::*;

#[test]
fn client_hello_roundtrip() {
    let msg = ClientMessage::Hello {
        protocol_version: PROTOCOL_VERSION,
        token: "abc123".to_string(),
        device_id: "lenovo-01".to_string(),
        device_model: "Lenovo TB-7504X".to_string(),
        android_sdk: 24,
        screen: "1024x600".to_string(),
    };

    let json = serde_json::to_string(&msg).expect("serialize hello");
    assert!(json.contains("\"type\":\"HELLO\""));
    let decoded: ClientMessage = serde_json::from_str(&json).expect("deserialize hello");
    assert_eq!(msg, decoded);
}

#[test]
fn client_trigger_defaults_to_tap() {
    let raw = r#"{"type":"TRIGGER_ACTION","profile_id":"aoe4","item_id":"btn_1"}"#;
    let decoded: ClientMessage = serde_json::from_str(raw).expect("deserialize trigger");
    assert_eq!(
        decoded,
        ClientMessage::TriggerAction {
            profile_id: "aoe4".to_string(),
            item_id: "btn_1".to_string(),
            event: TriggerEvent::Tap,
        }
    );
}

#[test]
fn server_switch_profile_roundtrip() {
    let msg = ServerMessage::SwitchProfile {
        profile_id: "vscode".to_string(),
        profile_name: "VS Code".to_string(),
        active_exe: "Code.exe".to_string(),
        window_title: "main.rs - PhoenixDeck".to_string(),
    };

    let json = serde_json::to_string(&msg).expect("serialize switch_profile");
    assert!(json.contains("\"type\":\"SWITCH_PROFILE\""));
    let decoded: ServerMessage = serde_json::from_str(&json).expect("deserialize switch_profile");
    assert_eq!(msg, decoded);
}

#[test]
fn set_value_and_system_state_roundtrip() {
    let client_msg = ClientMessage::SetValue {
        profile_id: "default".to_string(),
        item_id: "slider_master_vol".to_string(),
        value: 72.0,
    };
    let raw_client = serde_json::to_string(&client_msg).expect("serialize set_value");
    assert!(raw_client.contains("\"type\":\"SET_VALUE\""));
    let parsed_client: ClientMessage =
        serde_json::from_str(&raw_client).expect("deserialize set_value");
    assert_eq!(client_msg, parsed_client);

    let srv_msg = ServerMessage::SystemState {
        master_volume_pct: 72,
        master_muted: false,
        mic_muted: true,
    };
    let raw_srv = serde_json::to_string(&srv_msg).expect("serialize system_state");
    assert!(raw_srv.contains("\"type\":\"SYSTEM_STATE\""));
    let parsed_srv: ServerMessage =
        serde_json::from_str(&raw_srv).expect("deserialize system_state");
    assert_eq!(srv_msg, parsed_srv);
}

#[test]
fn focus_window_and_open_windows_roundtrip() {
    let focus = ClientMessage::FocusWindow { hwnd: 123456 };
    let raw_focus = serde_json::to_string(&focus).expect("serialize focus");
    assert!(raw_focus.contains("\"type\":\"FOCUS_WINDOW\""));
    assert_eq!(
        serde_json::from_str::<ClientMessage>(&raw_focus).expect("deserialize focus"),
        focus
    );

    let list = ServerMessage::OpenWindows {
        windows: vec![OpenWindow {
            hwnd: 123456,
            exe_name: "chrome.exe".to_string(),
            title: "PhoenixDeck".to_string(),
            is_active: true,
            icon_asset: None,
            icon_hash: None,
            has_audio: true,
            audio_muted: false,
        }],
    };
    let raw_list = serde_json::to_string(&list).expect("serialize list");
    assert!(raw_list.contains("\"type\":\"OPEN_WINDOWS\""));
    assert_eq!(
        serde_json::from_str::<ServerMessage>(&raw_list).expect("deserialize list"),
        list
    );

    let close = ClientMessage::CloseWindow { hwnd: 999 };
    let raw_close = serde_json::to_string(&close).expect("serialize close");
    assert!(raw_close.contains("\"type\":\"CLOSE_WINDOW\""));
    assert_eq!(serde_json::from_str::<ClientMessage>(&raw_close).expect("deser close"), close);

    let mute = ClientMessage::ToggleAppMute { exe_name: "chrome.exe".to_string() };
    let raw_mute = serde_json::to_string(&mute).expect("serialize mute");
    assert!(raw_mute.contains("\"type\":\"TOGGLE_APP_MUTE\""));
    assert_eq!(serde_json::from_str::<ClientMessage>(&raw_mute).expect("deser mute"), mute);
}

#[test]
fn item_states_roundtrip() {
    use crate::core::models::ItemVisualState;

    let mut states = BTreeMap::new();
    states.insert(
        "btn_audio_output".to_string(),
        ItemState {
            state: ItemVisualState::Normal,
            subtitle: Some("USB Audio".to_string()),
            icon_override: None,
        },
    );
    states.insert(
        "btn_play_pause".to_string(),
        ItemState {
            state: ItemVisualState::SubtleActive,
            subtitle: None,
            icon_override: Some("pause".to_string()),
        },
    );
    let msg = ServerMessage::ItemStates { states };
    let json = serde_json::to_string(&msg).expect("serialize item_states");
    assert!(json.contains("\"type\":\"ITEM_STATES\""));
    assert!(json.contains("\"state\":\"subtle_active\""));
    assert!(json.contains("\"subtitle\":\"USB Audio\""));
    assert!(json.contains("\"icon_override\":\"pause\""));
    let decoded: ServerMessage = serde_json::from_str(&json).expect("deserialize item_states");
    assert_eq!(msg, decoded);
}

#[test]
fn telemetry_roundtrip() {
    let mut metrics = BTreeMap::new();
    metrics.insert("cpu_percent".to_string(), 32.5);
    metrics.insert("ram_percent".to_string(), 58.0);
    metrics.insert("gpu_temp_c".to_string(), 67.0);

    let mut levels = BTreeMap::new();
    levels.insert("cpu_percent".to_string(), TelemetrySeverity::Normal);
    levels.insert("ram_percent".to_string(), TelemetrySeverity::Normal);
    levels.insert("gpu_temp_c".to_string(), TelemetrySeverity::Warn);

    let msg = ServerMessage::Telemetry { metrics, levels };
    let json = serde_json::to_string(&msg).expect("serialize telemetry");
    assert!(json.contains("\"type\":\"TELEMETRY\""));
    assert!(json.contains("\"gpu_temp_c\":\"warn\""));
    let decoded: ServerMessage = serde_json::from_str(&json).expect("deserialize telemetry");
    assert_eq!(msg, decoded);
}

#[test]
fn media_state_roundtrip() {
    let msg = ServerMessage::MediaState {
        title: Some("Age of Empires IV OST".to_string()),
        artist: Some("YouTube".to_string()),
        playing: true,
    };
    let json = serde_json::to_string(&msg).expect("serialize media state");
    let decoded: ServerMessage = serde_json::from_str(&json).expect("deserialize media state");
    assert_eq!(msg, decoded);
}

#[test]
fn deck_item_page_defaults_to_zero_and_roundtrips() {
    let raw = r#"{"id":"b1","row":0,"col":1,"type":"button"}"#;
    let legacy: crate::core::models::DeckItem = serde_json::from_str(raw).expect("legacy item");
    assert_eq!(legacy.page, 0);

    let paged_raw = r#"{"id":"b2","page":2,"row":1,"col":3,"type":"button"}"#;
    let paged: crate::core::models::DeckItem = serde_json::from_str(paged_raw).expect("paged item");
    assert_eq!(paged.page, 2);
}

#[test]
fn remote_mouse_and_keyboard_messages_roundtrip() {
    let mv: ClientMessage = serde_json::from_str(r#"{"type":"MOUSE_MOVE","dx":-12,"dy":8}"#).unwrap();
    assert_eq!(mv, ClientMessage::MouseMove { dx: -12, dy: 8 });
    let btn: ClientMessage = serde_json::from_str(r#"{"type":"MOUSE_BUTTON","button":"left"}"#).unwrap();
    assert_eq!(btn, ClientMessage::MouseButton { button: "left".to_string(), event: TriggerEvent::Tap });
    let scr: ClientMessage = serde_json::from_str(r#"{"type":"MOUSE_SCROLL","dy":-120}"#).unwrap();
    assert_eq!(scr, ClientMessage::MouseScroll { dx: 0, dy: -120 });
    let txt = ClientMessage::TextInput { text: "Hola ñáéíóú!".to_string() };
    let txt_json = serde_json::to_string(&txt).unwrap();
    assert_eq!(serde_json::from_str::<ClientMessage>(&txt_json).unwrap(), txt);
    let key: ClientMessage = serde_json::from_str(r#"{"type":"KEY_INPUT","key":"Tab"}"#).unwrap();
    assert_eq!(key, ClientMessage::KeyInput { key: "Tab".to_string(), modifiers: vec![] });
}
