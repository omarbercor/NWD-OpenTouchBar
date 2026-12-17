use anyhow::{bail, Result};

pub const MAX_TEXT_CHARS: usize = 256;

/// Planned keyboard unit for Win32 Unicode text injection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextUnit {
    VirtualKey(u16),
    Unicode(u16),
}

/// Converts UTF-8 text into virtual-key and UTF-16 Unicode injection units.
pub fn plan_text_units(text: &str) -> Vec<TextUnit> {
    let mut units = Vec::with_capacity(text.len().min(MAX_TEXT_CHARS));
    let mut prev_cr = false;
    for ch in text.chars().take(MAX_TEXT_CHARS) {
        if ch == '\r' {
            units.push(TextUnit::VirtualKey(0x0D));
            prev_cr = true;
            continue;
        }
        if ch == '\n' {
            if !prev_cr {
                units.push(TextUnit::VirtualKey(0x0D));
            }
            prev_cr = false;
            continue;
        }
        prev_cr = false;
        if ch == '\t' {
            units.push(TextUnit::VirtualKey(0x09));
            continue;
        }
        let mut buf = [0u16; 2];
        for &mut code_unit in ch.encode_utf16(&mut buf) {
            units.push(TextUnit::Unicode(code_unit));
        }
    }
    units
}

/// Builds a chord list combining non-empty modifiers with a primary key.
pub fn build_key_chord(key: &str, modifiers: &[String]) -> Result<Vec<String>> {
    let primary = key.trim();
    if primary.is_empty() {
        bail!("key_input key is empty");
    }
    let mut chord = Vec::with_capacity(modifiers.len() + 1);
    for modifier in modifiers {
        let trimmed = modifier.trim();
        if !trimmed.is_empty() {
            chord.push(trimmed.to_string());
        }
    }
    chord.push(primary.to_string());
    Ok(chord)
}

/// Injects Unicode text into the active Windows window independent of keyboard layout.
pub fn send_unicode_text(text: &str) -> Result<()> {
    let units = plan_text_units(text);
    if units.is_empty() {
        return Ok(());
    }
    platform::dispatch_units(&units)
}

/// Sends a single key press or modifier+key combination using the shortcut map.
pub fn send_key_input(key: &str, modifiers: &[String]) -> Result<()> {
    let chord = build_key_chord(key, modifiers)?;
    super::send_shortcut(&chord)
}

#[cfg(windows)]
mod platform {
    use anyhow::{bail, Result};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
        KEYEVENTF_UNICODE, VIRTUAL_KEY,
    };

    use super::TextUnit;

    pub fn dispatch_units(units: &[TextUnit]) -> Result<()> {
        let mut inputs = Vec::with_capacity(units.len() * 2);
        for &unit in units {
            match unit {
                TextUnit::VirtualKey(vk) => {
                    inputs.push(vk_event(vk, KEYBD_EVENT_FLAGS(0)));
                    inputs.push(vk_event(vk, KEYEVENTF_KEYUP));
                }
                TextUnit::Unicode(scan) => {
                    inputs.push(unicode_event(scan, KEYEVENTF_UNICODE));
                    inputs.push(unicode_event(scan, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
                }
            }
        }
        let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            bail!("Win32 text SendInput dispatched {sent} of {} events", inputs.len());
        }
        Ok(())
    }

    fn vk_event(vk: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 },
            },
        }
    }

    fn unicode_event(scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 },
            },
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use anyhow::Result;
    use super::TextUnit;

    pub fn dispatch_units(_units: &[TextUnit]) -> Result<()> { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_unicode_and_control_characters() {
        let units = plan_text_units("Hola ñ!\r\n\t");
        assert_eq!(units[0], TextUnit::Unicode('H' as u16));
        assert_eq!(units[5], TextUnit::Unicode('ñ' as u16));
        assert_eq!(units[6], TextUnit::Unicode('!' as u16));
        assert_eq!(units[7], TextUnit::VirtualKey(0x0D));
        assert_eq!(units[8], TextUnit::VirtualKey(0x09));
        assert_eq!(units.len(), 9);
    }

    #[test]
    fn builds_key_chord_with_and_without_modifiers() {
        assert_eq!(build_key_chord("Tab", &[]).unwrap(), vec!["Tab".to_string()]);
        assert_eq!(
            build_key_chord("c", &["Ctrl".to_string(), "".to_string()]).unwrap(),
            vec!["Ctrl".to_string(), "c".to_string()]
        );
        assert!(build_key_chord("  ", &[]).is_err());
    }
}
