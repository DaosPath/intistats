//! Estado live del monitor: muestras, historial, picos, I/O.

use crate::format::bytes;
use crate::gpu::GpuSnapshot;
use crate::logic::{evaluate_alerts, AlertFlags, AlertThresholds, SortKey, ThemeId};
use crate::sensors::SensorSnapshot;
use crate::snapshot::{probe_battery, BatterySnap, PeaksSnap};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use sysinfo::{Disks, Networks, Pid, System};

pub const HISTORY: usize = 180; // ~3 min @ 1s

#[derive(Debug, Clone)]
pub struct ProcRow {
    pub pid: String,
    pub cpu: f32,
    pub mem: u64,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct DiskRow {
    pub mount: String,
    pub used: u64,
    pub total: u64,
    pub pct: f32,
    pub read_rate: f64,
    pub write_rate: f64,
}

#[derive(Debug, Clone)]
pub struct NetRow {
    pub name: String,
    pub rx_total: u64,
    pub tx_total: u64,
    pub rx_rate: f64,
    pub tx_rate: f64,
}

#[derive(Debug)]
pub struct AppState {
    pub host: String,
    pub os: String,
    pub kernel: String,
    pub uptime: String,
    pub cpu_brand: String,
    pub cpu_global: f32,
    pub cpu_cores: Vec<f32>,
    pub mem_used: u64,
    pub mem_total: u64,
    pub mem_pct: f32,
    pub swap_used: u64,
    pub swap_total: u64,
    pub swap_pct: f32,
    pub disks: Vec<DiskRow>,
    /// Lista completa de procesos (sin top_n) para filtrar/scroll.
    pub procs: Vec<ProcRow>,
    pub nets: Vec<NetRow>,
    pub sensors: SensorSnapshot,
    pub gpu: GpuSnapshot,
    pub battery: BatterySnap,
    pub cpu_history: VecDeque<f64>,
    pub mem_history: VecDeque<f64>,
    /// % uso GPU (0–100) para trend.
    pub gpu_util_history: VecDeque<f64>,
    /// % VRAM usada (0–100) para trend.
    pub gpu_vram_history: VecDeque<f64>,
    pub tick: u64,
    pub top_n: usize,
    pub peaks: PeaksSnap,
    pub alerts: AlertFlags,
    pub thresholds: AlertThresholds,
    pub disk_read_rate: f64,
    pub disk_write_rate: f64,
    pub theme: ThemeId,
    pub lang: crate::i18n::Lang,
    pub sort: SortKey,
    pub filter: String,
    pub selected: usize,
    pub paused: bool,
    pub show_help: bool,
    pub kill_confirm: Option<String>, // pid
    pub splash_frames: u8,
    pub profile_name: String,
    last_net: Option<(Instant, Vec<(String, u64, u64)>)>,
    last_disk_io: Option<(Instant, u64, u64)>,
    last_gpu_probe: Instant,
    last_sensor_probe: Instant,
}

impl AppState {
    pub fn new(top_n: usize, theme: ThemeId, lang: crate::i18n::Lang, splash: bool, profile: &str) -> Self {
        Self {
            host: String::new(),
            os: String::new(),
            kernel: String::new(),
            uptime: String::new(),
            cpu_brand: String::new(),
            cpu_global: 0.0,
            cpu_cores: Vec::new(),
            mem_used: 0,
            mem_total: 0,
            mem_pct: 0.0,
            swap_used: 0,
            swap_total: 0,
            swap_pct: 0.0,
            disks: Vec::new(),
            procs: Vec::new(),
            nets: Vec::new(),
            sensors: SensorSnapshot::default(),
            gpu: GpuSnapshot::default(),
            battery: BatterySnap {
                available: false,
                percent: None,
                state: "n/a".into(),
            },
            cpu_history: VecDeque::with_capacity(HISTORY),
            mem_history: VecDeque::with_capacity(HISTORY),
            gpu_util_history: VecDeque::with_capacity(HISTORY),
            gpu_vram_history: VecDeque::with_capacity(HISTORY),
            tick: 0,
            top_n,
            peaks: PeaksSnap::default(),
            alerts: AlertFlags::default(),
            thresholds: AlertThresholds::default(),
            disk_read_rate: 0.0,
            disk_write_rate: 0.0,
            theme,
            lang,
            sort: SortKey::Cpu,
            filter: String::new(),
            selected: 0,
            paused: false,
            show_help: false,
            kill_confirm: None,
            splash_frames: if splash { 3 } else { 0 },
            profile_name: profile.to_string(),
            last_net: None,
            last_disk_io: None,
            last_gpu_probe: Instant::now() - Duration::from_secs(60),
            last_sensor_probe: Instant::now() - Duration::from_secs(60),
        }
    }

    pub fn refresh(
        &mut self,
        sys: &mut System,
        disks: &mut Disks,
        networks: &mut Networks,
        probe_gpu: bool,
        probe_sensors: bool,
    ) {
        if self.paused {
            return;
        }
        sys.refresh_cpu_all();
        sys.refresh_memory();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        disks.refresh(true);
        networks.refresh(true);

        self.tick = self.tick.saturating_add(1);
        if self.splash_frames > 0 {
            self.splash_frames = self.splash_frames.saturating_sub(1);
        }

        self.host = System::host_name().unwrap_or_else(|| "host".into());
        let name = System::name().unwrap_or_else(|| "?".into());
        let ver = System::os_version().unwrap_or_else(|| "".into());
        self.os = format!("{name} {ver}").trim().to_string();
        self.kernel = System::kernel_version().unwrap_or_else(|| "?".into());
        self.uptime = crate::format::format_uptime(System::uptime());

        self.cpu_global = sys.global_cpu_usage();
        self.cpu_cores = sys.cpus().iter().map(|c| c.cpu_usage()).collect();
        self.cpu_brand = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .unwrap_or_default();

        self.mem_total = sys.total_memory();
        self.mem_used = sys.used_memory();
        self.mem_pct = pct(self.mem_used, self.mem_total);
        self.swap_total = sys.total_swap();
        self.swap_used = sys.used_swap();
        self.swap_pct = pct(self.swap_used, self.swap_total);

        push_hist(&mut self.cpu_history, self.cpu_global as f64);
        push_hist(&mut self.mem_history, self.mem_pct as f64);

        // Peaks
        if self.cpu_global > self.peaks.max_cpu_percent {
            self.peaks.max_cpu_percent = self.cpu_global;
        }
        if self.mem_pct > self.peaks.max_mem_percent {
            self.peaks.max_mem_percent = self.mem_pct;
        }

        // Disk usage + aggregate process disk I/O rates
        let mut total_read = 0u64;
        let mut total_write = 0u64;
        for p in sys.processes().values() {
            let du = p.disk_usage();
            total_read = total_read.saturating_add(du.total_read_bytes);
            total_write = total_write.saturating_add(du.total_written_bytes);
        }
        let now = Instant::now();
        if let Some((prev_t, pr, pw)) = self.last_disk_io {
            let dt = now.duration_since(prev_t).as_secs_f64().max(0.001);
            self.disk_read_rate = total_read.saturating_sub(pr) as f64 / dt;
            self.disk_write_rate = total_write.saturating_sub(pw) as f64 / dt;
        }
        self.last_disk_io = Some((now, total_read, total_write));

        self.disks.clear();
        for d in disks.list() {
            let total = d.total_space();
            let avail = d.available_space();
            let used = total.saturating_sub(avail);
            self.disks.push(DiskRow {
                mount: d.mount_point().display().to_string(),
                used,
                total,
                pct: pct(used, total),
                read_rate: self.disk_read_rate,
                write_rate: self.disk_write_rate,
            });
        }

        let mut procs: Vec<_> = sys.processes().values().collect();
        procs.sort_by(|a, b| b.cpu_usage().total_cmp(&a.cpu_usage()));
        // Respeta CLI/config/profile `-n` / top (techo 500).
        let limit = crate::logic::process_collect_limit(self.top_n);
        self.procs = procs
            .into_iter()
            .take(limit)
            .map(|p| ProcRow {
                pid: p.pid().to_string(),
                cpu: p.cpu_usage(),
                mem: p.memory(),
                name: p.name().to_string_lossy().into_owned(),
            })
            .collect();
        // Mantener selección dentro de la vista filtrada actual.
        let view_len = crate::logic::prepare_proc_view(&self.procs, &self.filter, self.sort).len();
        self.selected = crate::logic::clamp_scroll(self.selected, view_len);

        // Network rates
        let current: Vec<(String, u64, u64)> = networks
            .iter()
            .map(|(n, d)| (n.to_string(), d.total_received(), d.total_transmitted()))
            .collect();

        self.nets.clear();
        if let Some((prev_t, prev)) = &self.last_net {
            let dt = now.duration_since(*prev_t).as_secs_f64().max(0.001);
            for (name, rx, tx) in &current {
                let (prx, ptx) = prev
                    .iter()
                    .find(|(n, _, _)| n == name)
                    .map(|(_, a, b)| (*a, *b))
                    .unwrap_or((*rx, *tx));
                self.nets.push(NetRow {
                    name: name.clone(),
                    rx_total: *rx,
                    tx_total: *tx,
                    rx_rate: rx.saturating_sub(prx) as f64 / dt,
                    tx_rate: tx.saturating_sub(ptx) as f64 / dt,
                });
            }
        } else {
            for (name, rx, tx) in &current {
                self.nets.push(NetRow {
                    name: name.clone(),
                    rx_total: *rx,
                    tx_total: *tx,
                    rx_rate: 0.0,
                    tx_rate: 0.0,
                });
            }
        }
        self.nets
            .sort_by(|a, b| (b.rx_rate + b.tx_rate).total_cmp(&(a.rx_rate + a.tx_rate)));
        if self.nets.len() > 6 {
            self.nets.truncate(6);
        }
        self.last_net = Some((now, current));

        if probe_sensors && self.last_sensor_probe.elapsed() >= Duration::from_secs(2) {
            self.sensors = SensorSnapshot::probe();
            self.last_sensor_probe = Instant::now();
        }
        if probe_gpu && self.last_gpu_probe.elapsed() >= Duration::from_secs(2) {
            self.gpu = GpuSnapshot::probe();
            self.last_gpu_probe = Instant::now();
            if let Some(t) = self.gpu.devices.first().and_then(|g| g.temperature_c) {
                match self.peaks.max_gpu_temp_c {
                    Some(m) if t > m => self.peaks.max_gpu_temp_c = Some(t),
                    None => self.peaks.max_gpu_temp_c = Some(t),
                    _ => {}
                }
            }
        }

        // Historial GPU (cada tick con último valor conocido — útil para LLM locales)
        if let Some(g) = self.gpu.devices.first() {
            let util = g.utilization_percent.unwrap_or(0.0) as f64;
            push_hist(&mut self.gpu_util_history, util.clamp(0.0, 100.0));
            let vram_pct = match (g.memory_used_mib, g.memory_total_mib) {
                (Some(u), Some(t)) if t > 0 => (u as f64 / t as f64) * 100.0,
                _ => 0.0,
            };
            push_hist(&mut self.gpu_vram_history, vram_pct.clamp(0.0, 100.0));
        }

        // Battery occasionally
        if self.tick % 5 == 1 {
            self.battery = probe_battery();
        }

        let gpu_temp = self.gpu.devices.first().and_then(|g| g.temperature_c);
        let max_disk = self
            .disks
            .iter()
            .map(|d| d.pct)
            .fold(0.0_f32, f32::max);
        self.alerts = evaluate_alerts(
            self.cpu_global,
            self.mem_pct,
            gpu_temp,
            max_disk,
            self.thresholds,
        );
    }

    pub fn try_kill_selected(&self, sys: &mut System) -> Result<String, String> {
        let view = crate::logic::prepare_proc_view(&self.procs, &self.filter, self.sort);
        let row = view
            .get(self.selected)
            .ok_or_else(|| match self.lang {
                crate::i18n::Lang::En => "no process selected".to_string(),
                crate::i18n::Lang::Es => "sin proceso seleccionado".to_string(),
            })?;
        let pid_num: u32 = row
            .pid
            .parse()
            .map_err(|_| match self.lang {
                crate::i18n::Lang::En => format!("invalid pid {}", row.pid),
                crate::i18n::Lang::Es => format!("pid inválido {}", row.pid),
            })?;
        let pid = Pid::from_u32(pid_num);
        match sys.process(pid) {
            Some(p) => {
                if p.kill() {
                    Ok(match self.lang {
                        crate::i18n::Lang::En => format!("kill sent to {} ({})", row.name, row.pid),
                        crate::i18n::Lang::Es => format!("kill enviado a {} ({})", row.name, row.pid),
                    })
                } else {
                    Err(match self.lang {
                        crate::i18n::Lang::En => format!("could not kill {} ({})", row.name, row.pid),
                        crate::i18n::Lang::Es => format!("no se pudo matar {} ({})", row.name, row.pid),
                    })
                }
            }
            None => Err(match self.lang {
                crate::i18n::Lang::En => format!("process {} no longer exists", row.pid),
                crate::i18n::Lang::Es => format!("proceso {} ya no existe", row.pid),
            }),
        }
    }

    pub fn mem_label(&self) -> String {
        format!(
            "{} / {}  ({:.1}%)",
            bytes(self.mem_used),
            bytes(self.mem_total),
            self.mem_pct
        )
    }

    pub fn swap_label(&self) -> String {
        if self.swap_total == 0 {
            "sin swap".into()
        } else {
            format!(
                "{} / {}  ({:.1}%)",
                bytes(self.swap_used),
                bytes(self.swap_total),
                self.swap_pct
            )
        }
    }
}

fn pct(used: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (used as f64 / total as f64 * 100.0) as f32
    }
}

fn push_hist(q: &mut VecDeque<f64>, v: f64) {
    if q.len() >= HISTORY {
        q.pop_front();
    }
    q.push_back(v);
}
