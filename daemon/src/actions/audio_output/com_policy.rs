use anyhow::{Context, Result};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, S_FALSE, S_OK};
use windows::Win32::Media::Audio::{
    eConsole, eRender, DEVICE_STATE_ACTIVE, IMMDeviceEnumerator, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED, STGM_READ,
};
use windows_core::PWSTR;

use crate::core::models::AudioOutputDevice;

#[allow(dead_code)]
mod policy_com {
    use std::ffi::c_void;

    use anyhow::{Context, Result};
    use windows::Win32::Media::Audio::{eCommunications, eConsole, eMultimedia, ERole};
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
    use windows_core::{interface, IUnknown, IUnknown_Vtbl, GUID, HRESULT, PCWSTR};

    const CLSID_POLICY_CONFIG_CLIENT: GUID =
        GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

    #[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
    pub unsafe trait IPolicyConfig: IUnknown {
        fn get_mix_format(&self, device_id: PCWSTR, format: *mut *mut c_void) -> HRESULT;
        fn get_device_format(&self, device_id: PCWSTR, default: i32, format: *mut *mut c_void) -> HRESULT;
        fn reset_device_format(&self, device_id: PCWSTR) -> HRESULT;
        fn set_device_format(
            &self,
            device_id: PCWSTR,
            ep_format: *mut c_void,
            mix_format: *mut c_void,
        ) -> HRESULT;
        fn get_processing_period(
            &self,
            device_id: PCWSTR,
            default: i32,
            default_period: *mut i64,
            min_period: *mut i64,
        ) -> HRESULT;
        fn set_processing_period(&self, device_id: PCWSTR, period: *mut i64) -> HRESULT;
        fn get_share_mode(&self, device_id: PCWSTR, mode: *mut c_void) -> HRESULT;
        fn set_share_mode(&self, device_id: PCWSTR, mode: *mut c_void) -> HRESULT;
        fn get_property_value(&self, device_id: PCWSTR, key: *const c_void, value: *mut c_void) -> HRESULT;
        fn set_property_value(&self, device_id: PCWSTR, key: *const c_void, value: *mut c_void) -> HRESULT;
        fn set_default_endpoint(&self, device_id: PCWSTR, role: ERole) -> HRESULT;
        fn set_endpoint_visibility(&self, device_id: PCWSTR, visible: i32) -> HRESULT;
    }

    pub fn set_default_output(device_id: &str) -> Result<()> {
        let wide: Vec<u16> = device_id.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let policy: IPolicyConfig = CoCreateInstance(&CLSID_POLICY_CONFIG_CLIENT, None, CLSCTX_ALL)
                .context("CoCreateInstance(IPolicyConfig)")?;
            for role in [eConsole, eMultimedia, eCommunications] {
                policy
                    .set_default_endpoint(PCWSTR(wide.as_ptr()), role)
                    .ok()
                    .context("IPolicyConfig::SetDefaultEndpoint")?;
            }
        }
        Ok(())
    }
}

struct ComGuard {
    should_uninit: bool,
}

impl ComGuard {
    fn enter() -> Result<Self> {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if hr == S_OK || hr == S_FALSE {
            return Ok(Self { should_uninit: true });
        }
        if hr == RPC_E_CHANGED_MODE {
            return Ok(Self { should_uninit: false });
        }
        hr.ok().context("CoInitializeEx failed")?;
        Ok(Self { should_uninit: false })
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            unsafe { CoUninitialize() };
        }
    }
}

fn pwstr_to_string_and_free(ptr: PWSTR) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let s = unsafe { ptr.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(ptr.0.cast())) };
    s
}

pub fn list_outputs() -> Result<Vec<AudioOutputDevice>> {
    let _com = ComGuard::enter()?;
    unsafe {
        let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            .context("CoCreateInstance(MMDeviceEnumerator)")?;

        let default_id = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .ok()
            .and_then(|dev| dev.GetId().ok())
            .map(pwstr_to_string_and_free)
            .unwrap_or_default();

        let collection = enumerator
            .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
            .context("EnumAudioEndpoints")?;
        let count = collection.GetCount()?;
        let mut result = Vec::with_capacity(count as usize);

        for idx in 0..count {
            let Ok(device) = collection.Item(idx) else { continue };
            let Ok(id_ptr) = device.GetId() else { continue };
            let id = pwstr_to_string_and_free(id_ptr);
            if id.is_empty() {
                continue;
            }

            let friendly_name = device
                .OpenPropertyStore(STGM_READ)
                .ok()
                .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName).ok())
                .map(|val| val.to_string())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| id.clone());

            result.push(AudioOutputDevice { is_default: id == default_id, id, name: friendly_name });
        }

        Ok(result)
    }
}

pub fn set_default_output(device_id: &str) -> Result<()> {
    let _com = ComGuard::enter()?;
    policy_com::set_default_output(device_id)
}
