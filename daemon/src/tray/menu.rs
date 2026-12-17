use phoenixdeck_daemon::tablet::{connect_usb_tablet, install_tablet_apk};
use tokio::sync::watch;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, PostQuitMessage, SetForegroundWindow,
    TrackPopupMenu, MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, TPM_BOTTOMALIGN,
    TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD,
};

use super::autostart::{is_autostart_enabled, set_autostart_enabled};
use super::open_studio_in_browser;

const CMD_OPEN_STUDIO: usize = 1001;
const CMD_CONNECT_TABLET: usize = 1002;
const CMD_INSTALL_APK: usize = 1003;
const CMD_AUTOSTART: usize = 1004;
const CMD_EXIT: usize = 1005;

pub unsafe fn show_popup_menu(
    hwnd: HWND,
    bind_addr: &str,
    token: &str,
    shutdown_tx: &watch::Sender<bool>,
) {
    let Ok(menu) = CreatePopupMenu() else { return };
    let auto_flag = if is_autostart_enabled() { MF_CHECKED } else { MF_UNCHECKED };
    let _ = AppendMenuW(menu, MF_STRING, CMD_OPEN_STUDIO, w!("Abrir OpenTouchBar Studio"));
    let _ = AppendMenuW(menu, MF_STRING, CMD_CONNECT_TABLET, w!("Iniciar / Conectar Tablet USB"));
    let _ = AppendMenuW(menu, MF_STRING, CMD_INSTALL_APK, w!("Instalar APK en Tablet USB"));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING | auto_flag, CMD_AUTOSTART, w!("Iniciar con Windows"));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, CMD_EXIT, w!("Salir"));

    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(
        menu,
        TPM_BOTTOMALIGN | TPM_LEFTALIGN | TPM_NONOTIFY | TPM_RETURNCMD,
        pt.x,
        pt.y,
        0,
        hwnd,
        None,
    );
    let _ = DestroyMenu(menu);

    match cmd.0 as usize {
        CMD_OPEN_STUDIO => open_studio_in_browser(bind_addr),
        CMD_CONNECT_TABLET => {
            let (addr, tok) = (bind_addr.to_string(), token.to_string());
            std::thread::spawn(move || { let _ = connect_usb_tablet(&addr, &tok); });
        }
        CMD_INSTALL_APK => {
            let (addr, tok) = (bind_addr.to_string(), token.to_string());
            std::thread::spawn(move || { let _ = install_tablet_apk(&addr, &tok); });
        }
        CMD_AUTOSTART => { let _ = set_autostart_enabled(!is_autostart_enabled()); }
        CMD_EXIT => { let _ = shutdown_tx.send(true); PostQuitMessage(0); }
        _ => {}
    }
}
