use anyhow::{bail, Result};

use crate::core::protocol::TriggerEvent;

pub const MAX_MOVE_DELTA: i32 = 2000;
pub const MAX_SCROLL_DELTA: i32 = 2400;

/// Supported remote mouse buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButtonKind {
    Left,
    Right,
    Middle,
}

/// Clamps relative pointer movement deltas to a safe bounded range.
pub fn clamp_move(v: i32) -> i32 {
    v.clamp(-MAX_MOVE_DELTA, MAX_MOVE_DELTA)
}

/// Clamps wheel scroll deltas to a safe bounded range.
pub fn clamp_scroll(v: i32) -> i32 {
    v.clamp(-MAX_SCROLL_DELTA, MAX_SCROLL_DELTA)
}

/// Parses a mouse button identifier into a `MouseButtonKind`.
pub fn parse_mouse_button(raw: &str) -> Result<MouseButtonKind> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "left" | "l" => Ok(MouseButtonKind::Left),
        "right" | "r" => Ok(MouseButtonKind::Right),
        "middle" | "m" => Ok(MouseButtonKind::Middle),
        other => bail!("unsupported mouse button '{other}'"),
    }
}

/// Moves the Windows cursor relative to its current position.
pub fn move_relative(dx: i32, dy: i32) -> Result<()> {
    let cx = clamp_move(dx);
    let cy = clamp_move(dy);
    if cx == 0 && cy == 0 {
        return Ok(());
    }
    platform::send_move(cx, cy)
}

/// Sends a mouse button press, release, or tap batch.
pub fn send_button(button: &str, event: TriggerEvent) -> Result<()> {
    let kind = parse_mouse_button(button)?;
    platform::send_button(kind, event)
}

/// Sends vertical (`dy`) and/or horizontal (`dx`) mouse wheel scroll events.
pub fn scroll(dx: i32, dy: i32) -> Result<()> {
    let cx = clamp_scroll(dx);
    let cy = clamp_scroll(dy);
    if cx == 0 && cy == 0 {
        return Ok(());
    }
    platform::send_scroll(cx, cy)
}

#[cfg(windows)]
mod platform {
    use anyhow::{bail, Result};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN,
        MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE,
        MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEINPUT,
        MOUSE_EVENT_FLAGS,
    };

    use crate::core::protocol::TriggerEvent;

    use super::MouseButtonKind;

    pub fn send_move(dx: i32, dy: i32) -> Result<()> {
        dispatch(&[mouse_input(dx, dy, 0, MOUSEEVENTF_MOVE)])
    }

    pub fn send_button(kind: MouseButtonKind, event: TriggerEvent) -> Result<()> {
        let (down_flag, up_flag) = match kind {
            MouseButtonKind::Left => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
            MouseButtonKind::Right => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
            MouseButtonKind::Middle => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
        };
        match event {
            TriggerEvent::Tap => dispatch(&[mouse_input(0, 0, 0, down_flag), mouse_input(0, 0, 0, up_flag)]),
            TriggerEvent::Down => dispatch(&[mouse_input(0, 0, 0, down_flag)]),
            TriggerEvent::Up => dispatch(&[mouse_input(0, 0, 0, up_flag)]),
        }
    }

    pub fn send_scroll(dx: i32, dy: i32) -> Result<()> {
        let mut inputs = Vec::with_capacity(2);
        if dy != 0 {
            inputs.push(mouse_input(0, 0, dy as u32, MOUSEEVENTF_WHEEL));
        }
        if dx != 0 {
            inputs.push(mouse_input(0, 0, dx as u32, MOUSEEVENTF_HWHEEL));
        }
        if inputs.is_empty() {
            return Ok(());
        }
        dispatch(&inputs)
    }

    fn mouse_input(dx: i32, dy: i32, data: u32, flags: MOUSE_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT { dx, dy, mouseData: data, dwFlags: flags, time: 0, dwExtraInfo: 0 },
            },
        }
    }

    fn dispatch(inputs: &[INPUT]) -> Result<()> {
        let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            bail!("Win32 mouse SendInput dispatched {sent} of {} events", inputs.len());
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod platform {
    use anyhow::Result;
    use crate::core::protocol::TriggerEvent;
    use super::MouseButtonKind;

    pub fn send_move(_dx: i32, _dy: i32) -> Result<()> { Ok(()) }
    pub fn send_button(_kind: MouseButtonKind, _event: TriggerEvent) -> Result<()> { Ok(()) }
    pub fn send_scroll(_dx: i32, _dy: i32) -> Result<()> { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mouse_buttons_and_clamps_deltas() {
        assert_eq!(parse_mouse_button("left").unwrap(), MouseButtonKind::Left);
        assert_eq!(parse_mouse_button(" R ").unwrap(), MouseButtonKind::Right);
        assert_eq!(parse_mouse_button("Middle").unwrap(), MouseButtonKind::Middle);
        assert!(parse_mouse_button("side").is_err());
        assert_eq!(clamp_move(9999), MAX_MOVE_DELTA);
        assert_eq!(clamp_move(-9999), -MAX_MOVE_DELTA);
        assert_eq!(clamp_scroll(5000), MAX_SCROLL_DELTA);
        assert_eq!(clamp_scroll(-5000), -MAX_SCROLL_DELTA);
    }
}
