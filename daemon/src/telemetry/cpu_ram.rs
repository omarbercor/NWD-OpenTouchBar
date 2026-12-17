use std::collections::BTreeMap;

use super::TelemetryProvider;

/// Raw cumulative CPU ticks sampled from the OS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuTicks {
    pub idle: u64,
    pub kernel: u64,
    pub user: u64,
}

/// Computes overall CPU busy percentage from two consecutive OS tick snapshots.
///
/// On Windows `GetSystemTimes`, `kernel` includes `idle`, so total elapsed time
/// is `d_kernel + d_user` and busy time is `total - d_idle`.
pub fn compute_cpu_percent(prev: CpuTicks, curr: CpuTicks) -> Option<f64> {
    let d_idle = curr.idle.saturating_sub(prev.idle);
    let d_kernel = curr.kernel.saturating_sub(prev.kernel);
    let d_user = curr.user.saturating_sub(prev.user);
    let total = d_kernel.saturating_add(d_user);
    if total == 0 {
        return None;
    }
    let busy = total.saturating_sub(d_idle);
    let pct = (busy as f64 / total as f64 * 100.0).clamp(0.0, 100.0);
    Some((pct * 10.0).round() / 10.0)
}

/// Collects system-wide CPU utilization and physical RAM usage via Win32 APIs.
pub struct CpuRamCollector {
    prev_ticks: Option<CpuTicks>,
}

impl CpuRamCollector {
    pub fn new() -> Self {
        Self {
            prev_ticks: platform::read_cpu_ticks(),
        }
    }
}

impl Default for CpuRamCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryProvider for CpuRamCollector {
    fn name(&self) -> &'static str {
        "cpu_ram"
    }

    fn collect(&mut self, out: &mut BTreeMap<String, f64>) {
        if let Some(curr) = platform::read_cpu_ticks() {
            if let Some(prev) = self.prev_ticks {
                if let Some(pct) = compute_cpu_percent(prev, curr) {
                    out.insert("cpu_percent".to_string(), pct);
                }
            }
            self.prev_ticks = Some(curr);
        }

        if let Some((ram_pct, ram_used_gb)) = platform::read_memory_usage() {
            out.insert("ram_percent".to_string(), ram_pct);
            out.insert("ram_used_gb".to_string(), ram_used_gb);
        }
    }
}

#[cfg(windows)]
mod platform {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows::Win32::System::Threading::GetSystemTimes;

    use super::CpuTicks;

    fn filetime_to_u64(ft: FILETIME) -> u64 {
        (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime)
    }

    pub fn read_cpu_ticks() -> Option<CpuTicks> {
        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
        Some(CpuTicks {
            idle: filetime_to_u64(idle),
            kernel: filetime_to_u64(kernel),
            user: filetime_to_u64(user),
        })
    }

    pub fn read_memory_usage() -> Option<(f64, f64)> {
        let mut status = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        unsafe { GlobalMemoryStatusEx(&mut status) }.ok()?;
        let used_bytes = status.ullTotalPhys.saturating_sub(status.ullAvailPhys);
        let used_gb = ((used_bytes as f64 / (1024.0 * 1024.0 * 1024.0)) * 10.0).round() / 10.0;
        Some((f64::from(status.dwMemoryLoad), used_gb))
    }
}

#[cfg(not(windows))]
mod platform {
    use super::CpuTicks;

    pub fn read_cpu_ticks() -> Option<CpuTicks> {
        None
    }

    pub fn read_memory_usage() -> Option<(f64, f64)> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_cpu_percent_from_tick_deltas() {
        let prev = CpuTicks {
            idle: 100,
            kernel: 200,
            user: 100,
        };

        // 0% busy: all 100 elapsed ticks were idle.
        let idle_curr = CpuTicks {
            idle: 200,
            kernel: 300,
            user: 100,
        };
        assert_eq!(compute_cpu_percent(prev, idle_curr), Some(0.0));

        // 50% busy: +100 total (+50 kernel, +50 user), +50 idle.
        let half_curr = CpuTicks {
            idle: 150,
            kernel: 250,
            user: 150,
        };
        assert_eq!(compute_cpu_percent(prev, half_curr), Some(50.0));

        // 100% busy: +100 total, +0 idle.
        let full_curr = CpuTicks {
            idle: 100,
            kernel: 250,
            user: 150,
        };
        assert_eq!(compute_cpu_percent(prev, full_curr), Some(100.0));

        // Zero delta returns None.
        assert_eq!(compute_cpu_percent(prev, prev), None);
    }

    #[cfg(windows)]
    #[test]
    fn windows_collector_reads_ram_without_panicking() {
        let mut collector = CpuRamCollector::new();
        std::thread::sleep(std::time::Duration::from_millis(30));
        let mut out = BTreeMap::new();
        collector.collect(&mut out);
        assert!(out.contains_key("ram_percent"));
        assert!(out.contains_key("ram_used_gb"));
    }
}
