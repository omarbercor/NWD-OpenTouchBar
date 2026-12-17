use super::KeySpec;

/// Parses a human-readable key name into a Win32 virtual key specification.
pub fn parse_key(name: &str) -> Option<KeySpec> {
    let trimmed = name.trim();
    if trimmed.len() == 1 {
        let ch = trimmed.chars().next()?.to_ascii_uppercase();
        if ch.is_ascii_alphanumeric() {
            return Some(KeySpec { vk: ch as u16, extended: false });
        }
    }

    let upper = trimmed.to_ascii_uppercase();
    match upper.as_str() {
        "CTRL" | "CONTROL" | "LCTRL" => Some(KeySpec { vk: 0x11, extended: false }),
        "RCTRL" | "RCONTROL" => Some(KeySpec { vk: 0xA3, extended: true }),
        "SHIFT" | "LSHIFT" => Some(KeySpec { vk: 0x10, extended: false }),
        "RSHIFT" => Some(KeySpec { vk: 0xA1, extended: false }),
        "ALT" | "MENU" | "LALT" => Some(KeySpec { vk: 0x12, extended: false }),
        "RALT" | "RMENU" => Some(KeySpec { vk: 0xA5, extended: true }),
        "WIN" | "LWIN" | "META" | "SUPER" => Some(KeySpec { vk: 0x5B, extended: true }),
        "RWIN" => Some(KeySpec { vk: 0x5C, extended: true }),
        "TAB" => Some(KeySpec { vk: 0x09, extended: false }),
        "ENTER" | "RETURN" => Some(KeySpec { vk: 0x0D, extended: false }),
        "ESC" | "ESCAPE" => Some(KeySpec { vk: 0x1B, extended: false }),
        "SPACE" => Some(KeySpec { vk: 0x20, extended: false }),
        "BACKSPACE" | "BS" => Some(KeySpec { vk: 0x08, extended: false }),
        "INSERT" | "INS" => Some(KeySpec { vk: 0x2D, extended: true }),
        "DELETE" | "DEL" => Some(KeySpec { vk: 0x2E, extended: true }),
        "PRINTSCREEN" | "PRTSC" | "SNAPSHOT" => Some(KeySpec { vk: 0x2C, extended: true }),
        "PAUSE" | "BREAK" => Some(KeySpec { vk: 0x13, extended: false }),
        "CAPSLOCK" | "CAPS" => Some(KeySpec { vk: 0x14, extended: false }),
        "SCROLLLOCK" => Some(KeySpec { vk: 0x91, extended: false }),
        "NUMLOCK" => Some(KeySpec { vk: 0x90, extended: true }),
        "LEFT" => Some(KeySpec { vk: 0x25, extended: true }),
        "UP" => Some(KeySpec { vk: 0x26, extended: true }),
        "RIGHT" => Some(KeySpec { vk: 0x27, extended: true }),
        "DOWN" => Some(KeySpec { vk: 0x28, extended: true }),
        "HOME" => Some(KeySpec { vk: 0x24, extended: true }),
        "END" => Some(KeySpec { vk: 0x23, extended: true }),
        "PAGEUP" | "PGUP" => Some(KeySpec { vk: 0x21, extended: true }),
        "PAGEDOWN" | "PGDN" => Some(KeySpec { vk: 0x22, extended: true }),
        "SLASH" | "/" => Some(KeySpec { vk: 0xBF, extended: false }),
        "BACKTICK" | "GRAVE" | "`" => Some(KeySpec { vk: 0xC0, extended: false }),
        "PERIOD" | "." => Some(KeySpec { vk: 0xBE, extended: false }),
        "COMMA" | "," => Some(KeySpec { vk: 0xBC, extended: false }),
        "MINUS" | "-" => Some(KeySpec { vk: 0xBD, extended: false }),
        "EQUAL" | "PLUS" | "=" => Some(KeySpec { vk: 0xBB, extended: false }),
        "SEMICOLON" | ";" => Some(KeySpec { vk: 0xBA, extended: false }),
        "APOSTROPHE" | "QUOTE" | "'" => Some(KeySpec { vk: 0xDE, extended: false }),
        "LBRACKET" | "[" => Some(KeySpec { vk: 0xDB, extended: false }),
        "RBRACKET" | "]" => Some(KeySpec { vk: 0xDD, extended: false }),
        "BACKSLASH" | "\\" => Some(KeySpec { vk: 0xDC, extended: false }),
        "NUMPAD_MULTIPLY" | "MULTIPLY" | "*" => Some(KeySpec { vk: 0x6A, extended: false }),
        "NUMPAD_ADD" | "ADD" => Some(KeySpec { vk: 0x6B, extended: false }),
        "NUMPAD_SUBTRACT" | "SUBTRACT" => Some(KeySpec { vk: 0x6D, extended: false }),
        "NUMPAD_DECIMAL" | "DECIMAL" => Some(KeySpec { vk: 0x6E, extended: false }),
        "NUMPAD_DIVIDE" | "DIVIDE" => Some(KeySpec { vk: 0x6F, extended: true }),
        "MEDIA_PLAY_PAUSE" | "MEDIAPLAYPAUSE" => Some(KeySpec { vk: 0xB3, extended: true }),
        "MEDIA_NEXT" | "MEDIANEXT" => Some(KeySpec { vk: 0xB0, extended: true }),
        "MEDIA_PREV" | "MEDIAPREV" => Some(KeySpec { vk: 0xB1, extended: true }),
        "MEDIA_STOP" | "MEDIASTOP" => Some(KeySpec { vk: 0xB2, extended: true }),
        "VOLUME_MUTE" | "VOLUMEMUTE" => Some(KeySpec { vk: 0xAD, extended: true }),
        "VOLUME_DOWN" | "VOLUMEDOWN" => Some(KeySpec { vk: 0xAE, extended: true }),
        "VOLUME_UP" | "VOLUMEUP" => Some(KeySpec { vk: 0xAF, extended: true }),
        _ => parse_function_key(&upper).or_else(|| parse_numpad_digit(&upper)),
    }
}

fn parse_function_key(upper: &str) -> Option<KeySpec> {
    let rest = upper.strip_prefix('F')?;
    let num: u16 = rest.parse().ok()?;
    (1..=24).contains(&num).then_some(KeySpec { vk: 0x6F + num, extended: false })
}

fn parse_numpad_digit(upper: &str) -> Option<KeySpec> {
    let rest = upper.strip_prefix("NUMPAD").or_else(|| upper.strip_prefix("NUM"))?;
    if rest.len() == 1 {
        let digit = rest.chars().next()?.to_digit(10)? as u16;
        return Some(KeySpec { vk: 0x60 + digit, extended: false });
    }
    None
}
