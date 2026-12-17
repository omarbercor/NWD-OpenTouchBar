#[cfg(windows)]
mod autostart;
#[cfg(windows)]
mod icon;
#[cfg(windows)]
mod menu;

use tokio::sync::watch;

/// Opens OpenTouchBar Studio (`http://<bind_addr>`) in the user's default web browser.
pub fn open_studio_in_browser(bind_addr: &str) {
    #[cfg(windows)]
    {
        use windows::core::{w, PCWSTR};
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let url = format!("http://{bind_addr}");
        let mut wide: Vec<u16> = url.encode_utf16().collect();
        wide.push(0);
        unsafe {
            ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOWNORMAL);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = bind_addr;
    }
}

/// Spawns the Windows System Tray icon thread if running on Windows.
pub fn spawn_tray(
    bind_addr: String,
    token: String,
    shutdown_tx: watch::Sender<bool>,
    shutdown_rx: watch::Receiver<bool>,
) -> Option<std::thread::JoinHandle<()>> {
    #[cfg(windows)]
    {
        Some(std::thread::spawn(move || {
            win_tray::run_tray_loop(bind_addr, token, shutdown_tx, shutdown_rx);
        }))
    }
    #[cfg(not(windows))]
    {
        let _ = (bind_addr, token, shutdown_tx, shutdown_rx);
        None
    }
}

#[cfg(windows)]
mod win_tray {
    use std::mem::size_of;
    use tokio::sync::watch;
    use windows::core::w;
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyWindow, DispatchMessageW, GetMessageW,
        GetWindowLongPtrW, PostMessageW, PostQuitMessage, RegisterClassW, SetWindowLongPtrW,
        TranslateMessage, GWLP_USERDATA, HICON, MSG, WINDOW_EX_STYLE, WM_APP, WM_CLOSE,
        WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WNDCLASSW, WS_OVERLAPPED,
    };

    use super::icon::create_opentouchbar_tray_icon;
    use super::menu::show_popup_menu;
    use super::open_studio_in_browser;

    const WM_TRAY_CALLBACK: u32 = WM_APP + 1;

    struct TrayContext {
        bind_addr: String,
        token: String,
        shutdown_tx: watch::Sender<bool>,
    }

    pub fn run_tray_loop(
        bind_addr: String,
        token: String,
        shutdown_tx: watch::Sender<bool>,
        mut shutdown_rx: watch::Receiver<bool>,
    ) {
        unsafe {
            let hmod = GetModuleHandleW(None).unwrap_or_default();
            let hinst = HINSTANCE::from(hmod);
            let class_name = w!("NWDOpenTouchBarTrayWnd");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(tray_wnd_proc),
                hInstance: hinst,
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassW(&wc);

            let Ok(hwnd) = CreateWindowExW(
                WINDOW_EX_STYLE::default(), class_name, w!("NWD OpenTouchBar"),
                WS_OVERLAPPED, 0, 0, 0, 0, None, None, hinst, None,
            ) else { return };

            let ctx = Box::new(TrayContext { bind_addr, token, shutdown_tx });
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(ctx) as isize);

            let hicon = create_opentouchbar_tray_icon();
            let mut nid = build_nid(hwnd, hicon);
            let _ = Shell_NotifyIconW(NIM_ADD, &nid);

            let hwnd_val = hwnd.0 as usize;
            std::thread::spawn(move || {
                if let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_time().build() {
                    rt.block_on(async {
                        while !*shutdown_rx.borrow() {
                            if shutdown_rx.changed().await.is_err() { break; }
                        }
                    });
                }
                let _ = PostMessageW(HWND(hwnd_val as *mut _), WM_CLOSE, WPARAM(0), LPARAM(0));
            });

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let _ = Shell_NotifyIconW(NIM_DELETE, &mut nid);
            if let Some(ic) = hicon { let _ = DestroyIcon(ic); }
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayContext;
            if !ptr.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
            }
        }
    }

    fn build_nid(hwnd: HWND, hicon: Option<HICON>) -> NOTIFYICONDATAW {
        let mut nid = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_TIP | if hicon.is_some() { NIF_ICON } else { Default::default() },
            uCallbackMessage: WM_TRAY_CALLBACK,
            hIcon: hicon.unwrap_or_default(),
            ..Default::default()
        };
        let tip: Vec<u16> = "NWD: OpenTouchBar (Beta)".encode_utf16().collect();
        let n = tip.len().min(nid.szTip.len().saturating_sub(1));
        nid.szTip[..n].copy_from_slice(&tip[..n]);
        nid
    }

    unsafe extern "system" fn tray_wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match msg {
            WM_TRAY_CALLBACK => {
                let ev = lparam.0 as u32;
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayContext;
                if !ptr.is_null() {
                    let ctx = &*ptr;
                    if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                        open_studio_in_browser(&ctx.bind_addr);
                    } else if ev == WM_RBUTTONUP {
                        show_popup_menu(hwnd, &ctx.bind_addr, &ctx.token, &ctx.shutdown_tx);
                    }
                }
                LRESULT(0)
            }
            WM_CLOSE => { let _ = DestroyWindow(hwnd); LRESULT(0) }
            WM_DESTROY => { PostQuitMessage(0); LRESULT(0) }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}
