use std::cmp::Ordering;

/// Supported browser process categories for UI Automation navigation inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserNavKind {
    Back,
    Forward,
}

/// Returns `true` if `exe` belongs to a desktop browser whose Back/Forward buttons we inspect.
pub fn is_supported_browser_exe(exe: &str) -> bool {
    matches!(
        exe.trim().to_ascii_lowercase().as_str(),
        "firefox.exe"
            | "waterfox.exe"
            | "librewolf.exe"
            | "zen.exe"
            | "chrome.exe"
            | "msedge.exe"
            | "brave.exe"
            | "opera.exe"
            | "opera_gx.exe"
            | "vivaldi.exe"
            | "arc.exe"
    )
}

/// Returns `true` if `exe` belongs to the Firefox/Gecko browser family (`Ctrl+Shift+P` private window).
pub fn is_firefox_family(exe: &str) -> bool {
    matches!(
        exe.trim().to_ascii_lowercase().as_str(),
        "firefox.exe" | "waterfox.exe" | "librewolf.exe" | "zen.exe"
    )
}

/// Classifies a browser toolbar button from its UI Automation Name and AutomationId.
pub fn classify_browser_nav_button(name: &str, auto_id: &str) -> Option<BrowserNavKind> {
    let aid = auto_id.trim().to_ascii_lowercase();
    if aid == "back-button" || aid == "backbutton" || aid == "idc_back" {
        return Some(BrowserNavKind::Back);
    }
    if aid == "forward-button" || aid == "forwardbutton" || aid == "idc_forward" {
        return Some(BrowserNavKind::Forward);
    }

    let n = name.trim().to_ascii_lowercase();
    if n.is_empty() || n.contains("feedback") || n.contains("background") {
        return None;
    }
    if n == "back"
        || n == "anterior"
        || n == "atrás"
        || n == "atras"
        || n.starts_with("go back")
        || n.starts_with("volver")
        || n.starts_with("retroceder")
        || n.starts_with("click to go back")
        || n.starts_with("ir hacia atrás")
    {
        return Some(BrowserNavKind::Back);
    }
    if n == "forward"
        || n == "siguiente"
        || n == "adelante"
        || n.starts_with("go forward")
        || n.starts_with("avanzar")
        || n.starts_with("click to go forward")
        || n.starts_with("ir hacia adelante")
    {
        return Some(BrowserNavKind::Forward);
    }
    let _ = Ordering::Equal;
    None
}

/// Reads live `(can_go_back, can_go_forward)` from the foreground browser's toolbar via UIA.
pub fn read_browser_nav_state(active_exe: &str) -> (Option<bool>, Option<bool>) {
    if !is_supported_browser_exe(active_exe) {
        return (None, None);
    }
    os::query_foreground_browser_nav(is_firefox_family(active_exe))
}

#[cfg(windows)]
mod os {
    use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, S_FALSE, S_OK};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
    };
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationCondition, IUIAutomationElement,
        TreeScope_Descendants, UIA_AutomationIdPropertyId, UIA_ButtonControlTypeId,
        UIA_ControlTypePropertyId, UIA_ToolBarControlTypeId,
    };
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    use windows_core::VARIANT;

    use super::{classify_browser_nav_button, BrowserNavKind};

    struct ComGuard(bool);
    impl ComGuard {
        fn enter() -> Option<Self> {
            let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            if hr == S_OK || hr == S_FALSE {
                Some(Self(true))
            } else if hr == RPC_E_CHANGED_MODE {
                Some(Self(false))
            } else {
                None
            }
        }
    }
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    pub fn query_foreground_browser_nav(firefox_family: bool) -> (Option<bool>, Option<bool>) {
        let Some(_com) = ComGuard::enter() else {
            return (None, None);
        };
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            return (None, None);
        }
        let Ok(uia): Result<IUIAutomation, _> =
            (unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) })
        else {
            return (None, None);
        };
        let Ok(root) = (unsafe { uia.ElementFromHandle(hwnd) }) else {
            return (None, None);
        };

        if firefox_family {
            let back = find_enabled_by_auto_id(&uia, &root, "back-button");
            let fwd = find_enabled_by_auto_id(&uia, &root, "forward-button");
            (back, fwd)
        } else {
            query_chromium_toolbars(&uia, &root)
        }
    }

    fn find_enabled_by_auto_id(
        uia: &IUIAutomation,
        root: &IUIAutomationElement,
        id: &str,
    ) -> Option<bool> {
        let cond: IUIAutomationCondition =
            unsafe { uia.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from(id)) }
                .ok()?;
        let elem = unsafe { root.FindFirst(TreeScope_Descendants, &cond) }.ok()?;
        unsafe { elem.CurrentIsEnabled() }.ok().map(|b| b.as_bool())
    }

    fn query_chromium_toolbars(
        uia: &IUIAutomation,
        root: &IUIAutomationElement,
    ) -> (Option<bool>, Option<bool>) {
        let Ok(tb_cond) = (unsafe {
            uia.CreatePropertyCondition(
                UIA_ControlTypePropertyId,
                &VARIANT::from(UIA_ToolBarControlTypeId.0),
            )
        }) else {
            return (None, None);
        };
        let Ok(btn_cond) = (unsafe {
            uia.CreatePropertyCondition(
                UIA_ControlTypePropertyId,
                &VARIANT::from(UIA_ButtonControlTypeId.0),
            )
        }) else {
            return (None, None);
        };
        let Ok(toolbars) = (unsafe { root.FindAll(TreeScope_Descendants, &tb_cond) }) else {
            return (None, None);
        };
        let tb_len = unsafe { toolbars.Length() }.unwrap_or(0).min(8);
        let (mut back, mut fwd) = (None, None);

        for t in 0..tb_len {
            let Ok(tb) = (unsafe { toolbars.GetElement(t) }) else { continue };
            let Ok(buttons) = (unsafe { tb.FindAll(TreeScope_Descendants, &btn_cond) }) else {
                continue;
            };
            let btn_len = unsafe { buttons.Length() }.unwrap_or(0).min(48);
            for i in 0..btn_len {
                let Ok(btn) = (unsafe { buttons.GetElement(i) }) else { continue };
                let name = unsafe { btn.CurrentName() }.map(|s| s.to_string()).unwrap_or_default();
                let aid =
                    unsafe { btn.CurrentAutomationId() }.map(|s| s.to_string()).unwrap_or_default();
                match classify_browser_nav_button(&name, &aid) {
                    Some(BrowserNavKind::Back) if back.is_none() => {
                        back = unsafe { btn.CurrentIsEnabled() }.ok().map(|b| b.as_bool());
                    }
                    Some(BrowserNavKind::Forward) if fwd.is_none() => {
                        fwd = unsafe { btn.CurrentIsEnabled() }.ok().map(|b| b.as_bool());
                    }
                    _ => {}
                }
                if back.is_some() && fwd.is_some() {
                    return (back, fwd);
                }
            }
        }
        (back, fwd)
    }
}

#[cfg(not(windows))]
mod os {
    pub fn query_foreground_browser_nav(_firefox_family: bool) -> (Option<bool>, Option<bool>) {
        (None, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_firefox_and_chromium_buttons_and_skips_noise() {
        assert_eq!(classify_browser_nav_button("Anterior", "back-button"), Some(BrowserNavKind::Back));
        assert_eq!(classify_browser_nav_button("Siguiente", "forward-button"), Some(BrowserNavKind::Forward));
        assert_eq!(classify_browser_nav_button("Click to go back", ""), Some(BrowserNavKind::Back));
        assert_eq!(classify_browser_nav_button("Click to go forward", ""), Some(BrowserNavKind::Forward));
        assert_eq!(classify_browser_nav_button("Back", ""), Some(BrowserNavKind::Back));
        assert_eq!(classify_browser_nav_button("Atrás", ""), Some(BrowserNavKind::Back));
        assert_eq!(classify_browser_nav_button("Adelante", ""), Some(BrowserNavKind::Forward));
        assert_eq!(classify_browser_nav_button("Positive feedback", ""), None);
        assert_eq!(classify_browser_nav_button("Background", ""), None);
    }

    #[test]
    fn identifies_browser_families() {
        assert!(is_supported_browser_exe("Firefox.exe"));
        assert!(is_firefox_family("firefox.exe"));
        assert!(is_supported_browser_exe("chrome.exe"));
        assert!(!is_firefox_family("chrome.exe"));
        assert!(!is_supported_browser_exe("notepad.exe"));
    }
}
