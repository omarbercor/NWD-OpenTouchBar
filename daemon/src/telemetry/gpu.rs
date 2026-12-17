use std::collections::BTreeMap;

use super::TelemetryProvider;

/// Collects NVIDIA GPU temperature, core utilization, and VRAM usage via `nvml.dll`.
/// Falls back silently if no NVIDIA driver/NVML library is present.
pub struct GpuCollector {
    inner: Option<platform::NvmlSession>,
}

impl GpuCollector {
    pub fn new() -> Self {
        Self { inner: platform::NvmlSession::try_open() }
    }
}

impl Default for GpuCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryProvider for GpuCollector {
    fn name(&self) -> &'static str {
        "gpu_nvml"
    }

    fn collect(&mut self, out: &mut BTreeMap<String, f64>) {
        if let Some(session) = &self.inner {
            session.collect(out);
        }
    }
}

#[cfg(windows)]
mod platform {
    use std::collections::BTreeMap;
    use std::ffi::{c_int, c_void};

    use tracing::info;
    use windows::core::{s, w};
    use windows::Win32::Foundation::{FreeLibrary, HMODULE};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    const NVML_SUCCESS: c_int = 0;
    const NVML_TEMPERATURE_GPU: u32 = 0;

    #[repr(C)]
    #[derive(Default)]
    struct NvmlUtilization {
        gpu: u32,
        memory: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct NvmlMemory {
        total: u64,
        free: u64,
        used: u64,
    }

    type NvmlInitFn = unsafe extern "C" fn() -> c_int;
    type NvmlShutdownFn = unsafe extern "C" fn() -> c_int;
    type NvmlGetHandleFn = unsafe extern "C" fn(u32, *mut *mut c_void) -> c_int;
    type NvmlGetTempFn = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> c_int;
    type NvmlGetUtilFn = unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> c_int;
    type NvmlGetMemFn = unsafe extern "C" fn(*mut c_void, *mut NvmlMemory) -> c_int;

    struct ModuleGuard(Option<HMODULE>);
    impl Drop for ModuleGuard {
        fn drop(&mut self) {
            if let Some(module) = self.0.take() {
                unsafe { let _ = FreeLibrary(module); }
            }
        }
    }

    pub struct NvmlSession {
        module: HMODULE,
        device: *mut c_void,
        shutdown_fn: NvmlShutdownFn,
        get_temp_fn: Option<NvmlGetTempFn>,
        get_util_fn: Option<NvmlGetUtilFn>,
        get_mem_fn: Option<NvmlGetMemFn>,
    }

    // SAFETY: `NvmlSession` is owned inside `TelemetryHub` under a `Mutex` and only accessed on blocking tasks.
    unsafe impl Send for NvmlSession {}

    impl NvmlSession {
        pub fn try_open() -> Option<Self> {
            let raw_module = unsafe { LoadLibraryW(w!("nvml.dll")) }.ok()?;
            let mut guard = ModuleGuard(Some(raw_module));

            let init_fn: NvmlInitFn = unsafe { resolve_fn(raw_module, s!("nvmlInit_v2")) }?;
            let shutdown_fn: NvmlShutdownFn =
                unsafe { resolve_fn(raw_module, s!("nvmlShutdown")) }?;
            let get_handle_fn: NvmlGetHandleFn =
                unsafe { resolve_fn(raw_module, s!("nvmlDeviceGetHandleByIndex_v2")) }?;

            if unsafe { init_fn() } != NVML_SUCCESS {
                info!("NVML present but initialization failed; GPU telemetry disabled");
                return None;
            }

            let mut device: *mut c_void = std::ptr::null_mut();
            if unsafe { get_handle_fn(0, &mut device) } != NVML_SUCCESS || device.is_null() {
                info!("NVML found no primary NVIDIA GPU; GPU telemetry disabled");
                unsafe { let _ = shutdown_fn(); }
                return None;
            }

            let get_temp_fn = unsafe { resolve_fn(raw_module, s!("nvmlDeviceGetTemperature")) };
            let get_util_fn = unsafe { resolve_fn(raw_module, s!("nvmlDeviceGetUtilizationRates")) };
            let get_mem_fn = unsafe { resolve_fn(raw_module, s!("nvmlDeviceGetMemoryInfo")) };

            let module = guard.0.take()?;
            info!("NVIDIA NVML GPU telemetry enabled");
            Some(Self { module, device, shutdown_fn, get_temp_fn, get_util_fn, get_mem_fn })
        }

        pub fn collect(&self, out: &mut BTreeMap<String, f64>) {
            if let Some(get_temp) = self.get_temp_fn {
                let mut temp = 0u32;
                if unsafe { get_temp(self.device, NVML_TEMPERATURE_GPU, &mut temp) } == NVML_SUCCESS {
                    out.insert("gpu_temp_c".to_string(), f64::from(temp));
                }
            }
            if let Some(get_util) = self.get_util_fn {
                let mut util = NvmlUtilization::default();
                if unsafe { get_util(self.device, &mut util) } == NVML_SUCCESS {
                    out.insert("gpu_percent".to_string(), f64::from(util.gpu));
                }
            }
            if let Some(get_mem) = self.get_mem_fn {
                let mut mem = NvmlMemory::default();
                if unsafe { get_mem(self.device, &mut mem) } == NVML_SUCCESS && mem.total > 0 {
                    let vram_pct =
                        ((mem.used as f64 / mem.total as f64 * 100.0) * 10.0).round() / 10.0;
                    out.insert("vram_percent".to_string(), vram_pct);
                }
            }
        }
    }

    impl Drop for NvmlSession {
        fn drop(&mut self) {
            unsafe {
                let _ = (self.shutdown_fn)();
                let _ = FreeLibrary(self.module);
            }
        }
    }

    unsafe fn resolve_fn<T: Copy>(module: HMODULE, symbol: windows::core::PCSTR) -> Option<T> {
        let addr = GetProcAddress(module, symbol)?;
        Some(std::mem::transmute_copy(&addr))
    }
}

#[cfg(not(windows))]
mod platform {
    use std::collections::BTreeMap;

    pub struct NvmlSession;

    impl NvmlSession {
        pub fn try_open() -> Option<Self> { None }
        pub fn collect(&self, _out: &mut BTreeMap<String, f64>) {}
    }
}

#[cfg(test)]
#[path = "gpu_tests.rs"]
mod tests;
