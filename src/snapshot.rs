//! Snapshot serializable (JSON) reutilizable por `once --json` y export.

use crate::format::format_uptime;
use crate::gpu::GpuSnapshot;
use crate::sensors::SensorSnapshot;
use serde::Serialize;
use sysinfo::{Disks, Networks, System};

#[derive(Debug, Serialize, Clone)]
pub struct Snapshot {
    pub version: String,
    pub host: String,
    pub os: String,
    pub kernel: String,
    pub uptime_secs: u64,
    pub uptime: String,
    pub cpu: CpuSnap,
    pub memory: MemSnap,
    pub disks: Vec<DiskSnap>,
    pub network: Vec<NetSnap>,
    pub processes: Vec<ProcSnap>,
    pub gpu: Vec<GpuSnap>,
    pub sensors: SensorsSnap,
    pub battery: BatterySnap,
    pub peaks: PeaksSnap,
}

#[derive(Debug, Serialize, Clone)]
pub struct CpuSnap {
    pub brand: String,
    pub usage_percent: f32,
    pub cores: usize,
    pub per_core: Vec<f32>,
}

#[derive(Debug, Serialize, Clone)]
pub struct MemSnap {
    pub used_bytes: u64,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_percent: f32,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
}

#[derive(Debug, Serialize, Clone)]
pub struct DiskSnap {
    pub mount: String,
    pub file_system: String,
    pub used_bytes: u64,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_percent: f32,
}

#[derive(Debug, Serialize, Clone)]
pub struct NetSnap {
    pub name: String,
    pub received_bytes: u64,
    pub transmitted_bytes: u64,
}

#[derive(Debug, Serialize, Clone)]
pub struct ProcSnap {
    pub pid: String,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
}

#[derive(Debug, Serialize, Clone)]
pub struct GpuSnap {
    pub name: String,
    pub utilization_percent: Option<f32>,
    pub memory_used_mib: Option<u64>,
    pub memory_total_mib: Option<u64>,
    pub temperature_c: Option<f32>,
}

#[derive(Debug, Serialize, Clone)]
pub struct SensorsSnap {
    pub temperatures: Vec<TempSnap>,
    pub fans: Vec<FanSnap>,
    pub available: bool,
}

#[derive(Debug, Serialize, Clone)]
pub struct TempSnap {
    pub label: String,
    pub celsius: f32,
}

#[derive(Debug, Serialize, Clone)]
pub struct FanSnap {
    pub label: String,
    pub rpm: u32,
}

#[derive(Debug, Serialize, Clone)]
pub struct BatterySnap {
    pub available: bool,
    pub percent: Option<f32>,
    pub state: String,
}

#[derive(Debug, Serialize, Clone, Default)]
pub struct PeaksSnap {
    pub max_cpu_percent: f32,
    pub max_mem_percent: f32,
    pub max_gpu_temp_c: Option<f32>,
}

/// Construye un snapshot del sistema real (misma fuente que el dashboard).
pub fn collect_snapshot(top_n: usize, peaks: PeaksSnap) -> Snapshot {
    let mut sys = System::new_all();
    sys.refresh_all();
    std::thread::sleep(std::time::Duration::from_millis(200));
    sys.refresh_cpu_all();
    sys.refresh_memory();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let disks = Disks::new_with_refreshed_list();
    let networks = Networks::new_with_refreshed_list();
    let sensors = SensorSnapshot::probe();
    let gpu = GpuSnapshot::probe();
    let battery = probe_battery();

    let brand = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_default();
    let per_core: Vec<f32> = sys.cpus().iter().map(|c| c.cpu_usage()).collect();
    let cpu_usage = sys.global_cpu_usage();

    let mem_total = sys.total_memory();
    let mem_used = sys.used_memory();
    let mem_pct = if mem_total == 0 {
        0.0
    } else {
        mem_used as f32 / mem_total as f32 * 100.0
    };

    let mut procs: Vec<_> = sys.processes().values().collect();
    procs.sort_by(|a, b| b.cpu_usage().total_cmp(&a.cpu_usage()));
    let processes: Vec<ProcSnap> = procs
        .into_iter()
        .take(top_n)
        .map(|p| ProcSnap {
            pid: p.pid().to_string(),
            name: p.name().to_string_lossy().into_owned(),
            cpu_percent: p.cpu_usage(),
            memory_bytes: p.memory(),
        })
        .collect();

    let disk_rows: Vec<DiskSnap> = disks
        .list()
        .iter()
        .map(|d| {
            let total = d.total_space();
            let available = d.available_space();
            let used = total.saturating_sub(available);
            let used_percent = if total == 0 {
                0.0
            } else {
                used as f32 / total as f32 * 100.0
            };
            DiskSnap {
                mount: d.mount_point().display().to_string(),
                file_system: d.file_system().to_string_lossy().into_owned(),
                used_bytes: used,
                total_bytes: total,
                available_bytes: available,
                used_percent,
            }
        })
        .collect();

    let network: Vec<NetSnap> = networks
        .iter()
        .map(|(n, d)| NetSnap {
            name: n.to_string(),
            received_bytes: d.total_received(),
            transmitted_bytes: d.total_transmitted(),
        })
        .collect();

    let gpu_rows: Vec<GpuSnap> = gpu
        .devices
        .iter()
        .map(|g| GpuSnap {
            name: g.name.clone(),
            utilization_percent: g.utilization_percent,
            memory_used_mib: g.memory_used_mib,
            memory_total_mib: g.memory_total_mib,
            temperature_c: g.temperature_c,
        })
        .collect();

    let temps: Vec<TempSnap> = sensors
        .temperatures
        .iter()
        .map(|t| TempSnap {
            label: t.label.clone(),
            celsius: t.celsius,
        })
        .collect();
    let fans: Vec<FanSnap> = sensors
        .fans
        .iter()
        .map(|f| FanSnap {
            label: f.label.clone(),
            rpm: f.rpm,
        })
        .collect();

    let host = System::host_name().unwrap_or_else(|| "unknown".into());
    let os_name = System::name().unwrap_or_else(|| "?".into());
    let os_ver = System::os_version().unwrap_or_default();
    let uptime_secs = System::uptime();

    Snapshot {
        version: env!("CARGO_PKG_VERSION").into(),
        host,
        os: format!("{os_name} {os_ver}").trim().into(),
        kernel: System::kernel_version().unwrap_or_else(|| "?".into()),
        uptime_secs,
        uptime: format_uptime(uptime_secs),
        cpu: CpuSnap {
            brand,
            usage_percent: cpu_usage,
            cores: per_core.len(),
            per_core,
        },
        memory: MemSnap {
            used_bytes: mem_used,
            total_bytes: mem_total,
            available_bytes: sys.available_memory(),
            used_percent: mem_pct,
            swap_used_bytes: sys.used_swap(),
            swap_total_bytes: sys.total_swap(),
        },
        disks: disk_rows,
        network,
        processes,
        gpu: gpu_rows,
        sensors: SensorsSnap {
            available: sensors.has_temps() || sensors.has_fans(),
            temperatures: temps,
            fans,
        },
        battery,
        peaks,
    }
}

pub fn to_json_pretty(snap: &Snapshot) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(snap)
}

/// Best-effort battery. sysinfo 0.35 no expone Batteries de forma portable;
/// en Windows intentamos WMIC una vez (silencioso si falla).
pub fn probe_battery() -> BatterySnap {
    try_windows_battery().unwrap_or(BatterySnap {
        available: false,
        percent: None,
        state: "n/a".into(),
    })
}

fn try_windows_battery() -> Option<BatterySnap> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let output = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance -ClassName Win32_Battery -ErrorAction SilentlyContinue | Select-Object -First 1 EstimatedChargeRemaining,BatteryStatus | ConvertTo-Json -Compress)",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let raw = String::from_utf8_lossy(&output.stdout);
        let raw = raw.trim();
        if raw.is_empty() || raw == "null" {
            return Some(BatterySnap {
                available: false,
                percent: None,
                state: "n/a".into(),
            });
        }
        let v: serde_json::Value = serde_json::from_str(raw).ok()?;
        let percent = v
            .get("EstimatedChargeRemaining")
            .and_then(|x| x.as_f64().or_else(|| x.as_u64().map(|u| u as f64)))
            .map(|p| p as f32);
        let status = v
            .get("BatteryStatus")
            .and_then(|x| x.as_u64())
            .unwrap_or(0);
        // 1=discharging, 2=AC, 3-6 charging variants, etc.
        let state = match status {
            1 => "discharging",
            2 => "ac",
            3..=6 | 8 | 9 => "charging",
            7 => "unknown",
            _ => "n/a",
        };
        return Some(BatterySnap {
            available: percent.is_some(),
            percent,
            state: state.into(),
        });
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_json_has_core_fields() {
        let snap = collect_snapshot(3, PeaksSnap::default());
        let json = to_json_pretty(&snap).expect("serialize");
        let v: serde_json::Value = serde_json::from_str(&json).expect("parse");
        assert!(v.get("host").and_then(|h| h.as_str()).is_some_and(|s| !s.is_empty()));
        assert!(v.get("cpu").and_then(|c| c.get("usage_percent")).is_some());
        assert!(v.get("memory").and_then(|m| m.get("total_bytes")).is_some());
        let total = v["memory"]["total_bytes"].as_u64().unwrap_or(0);
        assert!(total > 0, "total memory should be real system value");
        assert!(v.get("cpu").and_then(|c| c.get("cores")).and_then(|c| c.as_u64()).unwrap_or(0) > 0);
    }

    #[test]
    fn battery_probe_no_panic() {
        let _ = probe_battery();
    }
}
