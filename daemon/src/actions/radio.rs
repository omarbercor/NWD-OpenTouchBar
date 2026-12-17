use anyhow::{bail, Result};

/// Toggles or sets Windows Wi-Fi or Bluetooth wireless radios.
pub fn execute_radio_action(target: &str, operation: &str) -> Result<bool> {
    platform::execute(target, operation)
}

/// Reads current `(wifi_on, bluetooth_on)` radio states when available.
pub fn read_radio_states() -> (Option<bool>, Option<bool>) {
    platform::read_states()
}

/// Computes desired boolean state (`true = On`, `false = Off`) for a radio operation.
pub fn resolve_target_radio_state(current_on: bool, operation: &str) -> Result<bool> {
    match operation.trim().to_ascii_lowercase().as_str() {
        "toggle" | "" => Ok(!current_on),
        "on" | "enable" => Ok(true),
        "off" | "disable" => Ok(false),
        other => bail!("unsupported radio operation '{other}'"),
    }
}

#[cfg(windows)]
mod platform {
    use anyhow::{bail, Context, Result};
    use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
    use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, S_FALSE, S_OK};
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

    use super::resolve_target_radio_state;

    struct ComGuard {
        should_uninit: bool,
    }

    impl ComGuard {
        fn enter() -> Result<Self> {
            let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            if hr == S_OK || hr == S_FALSE {
                return Ok(Self {
                    should_uninit: true,
                });
            }
            if hr == RPC_E_CHANGED_MODE {
                return Ok(Self {
                    should_uninit: false,
                });
            }
            hr.ok().context("CoInitializeEx failed")?;
            Ok(Self {
                should_uninit: false,
            })
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.should_uninit {
                unsafe { CoUninitialize() };
            }
        }
    }

    pub fn execute(target: &str, operation: &str) -> Result<bool> {
        let wanted = match target.trim().to_ascii_lowercase().as_str() {
            "wifi" | "wi-fi" => RadioKind::WiFi,
            "bluetooth" | "bt" => RadioKind::Bluetooth,
            other => bail!("unsupported radio target '{other}'"),
        };

        let _com = ComGuard::enter()?;
        let access = Radio::RequestAccessAsync()
            .context("Radio::RequestAccessAsync")?
            .get()
            .context("awaiting Radio::RequestAccessAsync")?;
        if access != RadioAccessStatus::Allowed {
            bail!("Windows denied wireless radio access ({access:?})");
        }

        let radios = Radio::GetRadiosAsync()
            .context("Radio::GetRadiosAsync")?
            .get()
            .context("awaiting Radio::GetRadiosAsync")?;

        let count = radios.Size().context("radios.Size")?;
        for i in 0..count {
            let radio = radios.GetAt(i)?;
            if radio.Kind()? != wanted {
                continue;
            }
            let current_on = radio.State()? == RadioState::On;
            let next_on = resolve_target_radio_state(current_on, operation)?;
            let next_state = if next_on {
                RadioState::On
            } else {
                RadioState::Off
            };
            radio
                .SetStateAsync(next_state)
                .context("Radio::SetStateAsync")?
                .get()
                .context("awaiting Radio::SetStateAsync")?;
            return Ok(next_on);
        }

        bail!("no wireless radio found for target '{target}'");
    }

    pub fn read_states() -> (Option<bool>, Option<bool>) {
        let Ok(_com) = ComGuard::enter() else {
            return (None, None);
        };
        let Ok(op) = Radio::GetRadiosAsync() else {
            return (None, None);
        };
        let Ok(radios) = op.get() else {
            return (None, None);
        };
        let Ok(count) = radios.Size() else {
            return (None, None);
        };

        let mut wifi_on = None;
        let mut bt_on = None;
        for i in 0..count {
            let Ok(radio) = radios.GetAt(i) else {
                continue;
            };
            let Ok(kind) = radio.Kind() else {
                continue;
            };
            let Ok(state) = radio.State() else {
                continue;
            };
            let is_on = state == RadioState::On;
            if kind == RadioKind::WiFi && wifi_on.is_none() {
                wifi_on = Some(is_on);
            } else if kind == RadioKind::Bluetooth && bt_on.is_none() {
                bt_on = Some(is_on);
            }
        }
        (wifi_on, bt_on)
    }
}

#[cfg(not(windows))]
mod platform {
    use anyhow::Result;
    use super::resolve_target_radio_state;

    pub fn execute(_target: &str, operation: &str) -> Result<bool> {
        resolve_target_radio_state(false, operation)
    }

    pub fn read_states() -> (Option<bool>, Option<bool>) {
        (None, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_toggle_on_off_states() {
        assert!(resolve_target_radio_state(false, "toggle").unwrap());
        assert!(!resolve_target_radio_state(true, "toggle").unwrap());
        assert!(resolve_target_radio_state(false, "on").unwrap());
        assert!(!resolve_target_radio_state(true, "off").unwrap());
        assert!(resolve_target_radio_state(true, "bogus").is_err());
    }
}
