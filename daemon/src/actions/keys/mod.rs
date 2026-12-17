mod unicode;
mod vk_map;

use anyhow::{bail, Result};

use crate::core::models::MacroStep;

pub use unicode::{send_key_input, send_unicode_text};
pub use vk_map::parse_key;

/// Resolved Win32 virtual key and extended-key flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySpec {
    pub vk: u16,
    pub extended: bool,
}

/// Sends a keyboard shortcut chord (presses all keys in order, then releases in reverse).
pub fn send_shortcut(keys: &[String]) -> Result<()> {
    if keys.is_empty() {
        bail!("shortcut keys list is empty");
    }
    let mut specs = Vec::with_capacity(keys.len());
    for key in keys {
        let Some(spec) = parse_key(key) else {
            bail!("unsupported shortcut key: '{key}'");
        };
        specs.push(spec);
    }
    platform::send_chord(&specs)
}

/// Sends a timed macro sequence using hardware scan codes.
pub fn send_macro(steps: &[MacroStep]) -> Result<()> {
    if steps.is_empty() {
        bail!("macro steps list is empty");
    }
    for step in steps {
        let Some(spec) = parse_key(&step.key) else {
            bail!("unsupported macro key: '{}'", step.key);
        };
        match step.event.to_ascii_lowercase().as_str() {
            "tap" => {
                platform::send_scancode_key(spec, false)?;
                std::thread::sleep(std::time::Duration::from_millis(12));
                platform::send_scancode_key(spec, true)?;
            }
            "down" => platform::send_scancode_key(spec, false)?,
            "up" => platform::send_scancode_key(spec, true)?,
            other => bail!("unsupported macro event '{other}'"),
        }
        if step.delay_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(step.delay_ms));
        }
    }
    Ok(())
}

/// Sends a standard Windows media or volume transport key.
pub fn send_media(operation: &str) -> Result<()> {
    let key_name = match operation.trim().to_ascii_lowercase().as_str() {
        "play_pause" => "MEDIA_PLAY_PAUSE",
        "next" => "MEDIA_NEXT",
        "prev" | "previous" => "MEDIA_PREV",
        "stop" => "MEDIA_STOP",
        "volume_mute" => "VOLUME_MUTE",
        "volume_up" => "VOLUME_UP",
        "volume_down" => "VOLUME_DOWN",
        other => bail!("unsupported media operation '{other}'"),
    };
    send_shortcut(&[key_name.to_string()])
}

#[cfg(windows)]
mod platform {
    use anyhow::{bail, Result};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
        KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MAPVK_VK_TO_VSC, VIRTUAL_KEY,
    };

    use super::KeySpec;

    pub fn send_chord(specs: &[KeySpec]) -> Result<()> {
        let mut inputs = Vec::with_capacity(specs.len() * 2);
        for spec in specs {
            inputs.push(vk_input(*spec, false));
        }
        for spec in specs.iter().rev() {
            inputs.push(vk_input(*spec, true));
        }
        dispatch_inputs(&inputs)
    }

    pub fn send_scancode_key(spec: KeySpec, key_up: bool) -> Result<()> {
        let scan = unsafe { MapVirtualKeyW(u32::from(spec.vk), MAPVK_VK_TO_VSC) } as u16;
        if scan == 0 {
            return dispatch_inputs(&[vk_input(spec, key_up)]);
        }
        let mut flags = KEYEVENTF_SCANCODE;
        if spec.extended {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if key_up {
            flags |= KEYEVENTF_KEYUP;
        }
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        dispatch_inputs(&[input])
    }

    fn vk_input(spec: KeySpec, key_up: bool) -> INPUT {
        let mut flags = KEYBD_EVENT_FLAGS(0);
        if spec.extended {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if key_up {
            flags |= KEYEVENTF_KEYUP;
        }
        let scan = unsafe { MapVirtualKeyW(u32::from(spec.vk), MAPVK_VK_TO_VSC) } as u16;
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(spec.vk),
                    wScan: scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn dispatch_inputs(inputs: &[INPUT]) -> Result<()> {
        let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            bail!("Win32 SendInput dispatched {sent} of {} events", inputs.len());
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod platform {
    use anyhow::Result;
    use super::KeySpec;

    pub fn send_chord(_specs: &[KeySpec]) -> Result<()> { Ok(()) }
    pub fn send_scancode_key(_spec: KeySpec, _key_up: bool) -> Result<()> { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_letters_modifiers_and_navigation_keys() {
        assert_eq!(parse_key("a"), Some(KeySpec { vk: b'A' as u16, extended: false }));
        assert_eq!(parse_key("Ctrl"), Some(KeySpec { vk: 0x11, extended: false }));
        assert_eq!(parse_key("Win"), Some(KeySpec { vk: 0x5B, extended: true }));
        assert_eq!(parse_key("Left"), Some(KeySpec { vk: 0x25, extended: true }));
        assert_eq!(parse_key("Backtick"), Some(KeySpec { vk: 0xC0, extended: false }));
        assert_eq!(parse_key("F12"), Some(KeySpec { vk: 0x7B, extended: false }));
        assert_eq!(parse_key("F24"), Some(KeySpec { vk: 0x87, extended: false }));
        assert_eq!(parse_key("Numpad0"), Some(KeySpec { vk: 0x60, extended: false }));
        assert_eq!(parse_key("Num9"), Some(KeySpec { vk: 0x69, extended: false }));
        assert_eq!(parse_key("Insert"), Some(KeySpec { vk: 0x2D, extended: true }));
        assert_eq!(parse_key("RShift"), Some(KeySpec { vk: 0xA1, extended: false }));
        assert_eq!(parse_key(";"), Some(KeySpec { vk: 0xBA, extended: false }));
        assert_eq!(parse_key("'"), Some(KeySpec { vk: 0xDE, extended: false }));
        assert_eq!(parse_key("["), Some(KeySpec { vk: 0xDB, extended: false }));
        assert_eq!(parse_key("]"), Some(KeySpec { vk: 0xDD, extended: false }));
        assert_eq!(parse_key("\\"), Some(KeySpec { vk: 0xDC, extended: false }));
        assert_eq!(parse_key("PrintScreen"), Some(KeySpec { vk: 0x2C, extended: true }));
        assert_eq!(parse_key("NonExistentKey"), None);
    }
}
