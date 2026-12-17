mod adb;

use std::path::Path;

use serde::Serialize;

use adb::{find_adb_exe, find_apk_path, parse_adb_devices_state, run_adb, AdbDeviceState};

const TABLET_COMPONENT: &str = "com.nwd.opentouchbar/com.phoenixdeck.client.ui.MainActivity";

/// Result returned to OpenTouchBar Studio for USB ADB connect/install operations.
#[derive(Debug, Clone, Serialize)]
pub struct TabletCommandResult {
    pub ok: bool,
    pub status: String,
    pub message: String,
}

fn res(ok: bool, status: &str, message: impl Into<String>) -> TabletCommandResult {
    TabletCommandResult { ok, status: status.to_string(), message: message.into() }
}

fn check_ready_device(adb: &Path) -> Result<(), TabletCommandResult> {
    let out = run_adb(adb, &["devices"]).map_err(|e| res(false, "adb_error", format!("Error ejecutando ADB: {e}")))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    match parse_adb_devices_state(&stdout) {
        AdbDeviceState::Ready => Ok(()),
        AdbDeviceState::Unauthorized => Err(res(false, "unauthorized", "Desbloquea tu tablet y acepta 'Permitir depuración USB'.")),
        AdbDeviceState::OfflineOrNone => Err(res(false, "no_device", "No se detectó ninguna tablet USB con Depuración USB activa.")),
    }
}

pub fn bind_port_from_addr(bind_addr: &str) -> &str {
    bind_addr.rsplit(':').next().filter(|p| !p.is_empty()).unwrap_or("9120")
}

/// Ensures `adb reverse tcp:<port> tcp:<port>` silently when a USB tablet is attached.
pub fn ensure_usb_reverse_if_ready(bind_addr: &str) -> bool {
    let Some(adb) = find_adb_exe() else { return false };
    if check_ready_device(&adb).is_err() {
        return false;
    }
    let spec = format!("tcp:{}", bind_port_from_addr(bind_addr));
    run_adb(&adb, &["reverse", &spec, &spec]).is_ok_and(|o| o.status.success())
}

/// Sets up USB ADB reverse and launches NWD: OpenTouchBar on the tablet with its pairing token.
pub fn connect_usb_tablet(bind_addr: &str, token: &str) -> TabletCommandResult {
    let Some(adb) = find_adb_exe() else {
        return res(false, "adb_missing", "No se encontró adb.exe en tools\\ ni en Android SDK.");
    };
    if let Err(err) = check_ready_device(&adb) {
        return err;
    }
    let spec = format!("tcp:{}", bind_port_from_addr(bind_addr));
    if let Err(e) = run_adb(&adb, &["reverse", &spec, &spec]) {
        return res(false, "reverse_failed", format!("No se pudo abrir el túnel USB: {e}"));
    }
    let _ = run_adb(&adb, &["shell", "input", "keyevent", "KEYCODE_WAKEUP"]);
    let out = run_adb(&adb, &["shell", "am", "start", "-n", TABLET_COMPONENT, "--es", "token", token]);
    match out {
        Ok(o) if o.status.success() => res(true, "connected", "Tablet conectada e iniciada por USB."),
        Ok(o) => {
            let err_txt = String::from_utf8_lossy(&o.stderr).trim().to_string();
            let detail = if err_txt.is_empty() { "Asegúrate de haber instalado primero el APK en la tablet." } else { &err_txt };
            res(false, "launch_failed", format!("No se pudo abrir la app en la tablet: {detail}"))
        }
        Err(e) => res(false, "launch_failed", format!("Error lanzando la app Android: {e}")),
    }
}

/// Installs the bundled APK onto the connected USB tablet and launches it paired.
pub fn install_tablet_apk(bind_addr: &str, token: &str) -> TabletCommandResult {
    let Some(adb) = find_adb_exe() else {
        return res(false, "adb_missing", "No se encontró adb.exe en tools\\ ni en Android SDK.");
    };
    let Some(apk) = find_apk_path() else {
        return res(false, "apk_missing", "No se encontró el archivo APK en android\\.");
    };
    if let Err(err) = check_ready_device(&adb) {
        return err;
    }
    let apk_str = apk.to_string_lossy().to_string();
    match run_adb(&adb, &["install", "-r", &apk_str]) {
        Ok(o) if o.status.success() => {
            let launched = connect_usb_tablet(bind_addr, token);
            if launched.ok {
                res(true, "installed", "APK instalado y tablet conectada por USB.")
            } else {
                res(true, "installed", format!("APK instalado. {}", launched.message))
            }
        }
        Ok(o) => {
            let msg = String::from_utf8_lossy(&o.stderr).trim().to_string();
            res(false, "install_failed", if msg.is_empty() { "Falló adb install.".to_string() } else { msg })
        }
        Err(e) => res(false, "install_failed", format!("Error ejecutando adb install: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::adb::{parse_adb_devices_state, AdbDeviceState};
    use super::bind_port_from_addr;

    #[test]
    fn parses_adb_devices_states_cleanly() {
        assert_eq!(parse_adb_devices_state("List of devices attached\n\n"), AdbDeviceState::OfflineOrNone);
        assert_eq!(parse_adb_devices_state("List of devices attached\nHA0VR6AR\tunauthorized\n"), AdbDeviceState::Unauthorized);
        assert_eq!(parse_adb_devices_state("List of devices attached\nHA0VR6AR\tdevice\n"), AdbDeviceState::Ready);
        assert_eq!(bind_port_from_addr("127.0.0.1:9120"), "9120");
    }
}
