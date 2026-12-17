use tracing::debug;

use crate::actions::{keys, mouse};
use crate::core::protocol::TriggerEvent;

pub(super) fn handle_mouse_move(device_id: &str, dx: i32, dy: i32) -> bool {
    if let Err(err) = mouse::move_relative(dx, dy) {
        debug!(device_id = %device_id, error = %err, "MOUSE_MOVE failed");
    }
    true
}

pub(super) fn handle_mouse_button(device_id: &str, button: &str, event: TriggerEvent) -> bool {
    if let Err(err) = mouse::send_button(button, event) {
        debug!(device_id = %device_id, button, error = %err, "MOUSE_BUTTON failed");
    }
    true
}

pub(super) fn handle_mouse_scroll(device_id: &str, dx: i32, dy: i32) -> bool {
    if let Err(err) = mouse::scroll(dx, dy) {
        debug!(device_id = %device_id, error = %err, "MOUSE_SCROLL failed");
    }
    true
}

pub(super) fn handle_text_input(device_id: &str, text: &str) -> bool {
    if let Err(err) = keys::send_unicode_text(text) {
        debug!(device_id = %device_id, error = %err, "TEXT_INPUT failed");
    }
    true
}

pub(super) fn handle_key_input(device_id: &str, key: &str, modifiers: &[String]) -> bool {
    if let Err(err) = keys::send_key_input(key, modifiers) {
        debug!(device_id = %device_id, key, error = %err, "KEY_INPUT failed");
    }
    true
}
