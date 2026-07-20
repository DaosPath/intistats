use crate::format::{bar, bytes, format_uptime};
use crate::gpu::{format_gpu_section, GpuSnapshot};
use crate::i18n::{self, Lang};
use crate::sensors::{format_sensors_section, SensorSnapshot};
use comfy_table::{ContentArrangement, Table};
use sysinfo::{Disks, Networks, System};

pub struct SystemReport<'a> {
    sys: &'a System,
    disks: &'a Disks,
    networks: &'a Networks,
    lang: Lang,
}

impl<'a> SystemReport<'a> {
    pub fn new(sys: &'a System, disks: &'a Disks, networks: &'a Networks, lang: Lang) -> Self {
        Self {
            sys,
            disks,
            networks,
            lang,
        }
    }

    pub fn print_all(&self, top_n: usize) {
        self.print_all_with_extras(top_n, true, true);
    }

    pub fn print_all_with_extras(&self, top_n: usize, sensors: bool, gpu: bool) {
        self.header();
        self.print_cpu();
        println!();
        self.print_mem();
        println!();
        self.print_disks();
        println!();
        if sensors {
            self.print_sensors();
            println!();
        }
        if gpu {
            self.print_gpu();
            println!();
        }
        self.print_procs(top_n);
    }

    pub fn print_cpu(&self) {
        println!("{}", i18n::string_report_cpu_header(self.lang));
        let global = self.sys.global_cpu_usage();
        println!("  Global  {}", bar(global, 24));

        if let Some(cpu) = self.sys.cpus().first() {
            println!("  Brand   {}", cpu.brand().trim());
            println!("{}", i18n::string_cores_logical(self.lang, self.sys.cpus().len()));
        }

        for (i, cpu) in self.sys.cpus().iter().enumerate() {
            println!(
                "  CPU{:<3}  {}  {:>7.0} MHz",
                i,
                bar(cpu.cpu_usage(), 16),
                cpu.frequency()
            );
        }
    }

    pub fn print_mem(&self) {
        println!("{}", i18n::string_report_mem_header(self.lang));
        let total = self.sys.total_memory();
        let used = self.sys.used_memory();
        let available = self.sys.available_memory();
        let pct = if total > 0 {
            (used as f64 / total as f64) * 100.0
        } else {
            0.0
        };

        println!("  RAM     {}", bar(pct as f32, 24));
        println!(
            "{}",
            i18n::string_used_of_total(self.lang, &bytes(used), &bytes(total), &bytes(available))
        );

        let swap_total = self.sys.total_swap();
        let swap_used = self.sys.used_swap();
        if swap_total > 0 {
            let swap_pct = (swap_used as f64 / swap_total as f64) * 100.0;
            println!("  Swap    {}", bar(swap_pct as f32, 24));
            println!(
                "{}",
                i18n::string_swap_used_of_total(self.lang, &bytes(swap_used), &bytes(swap_total))
            );
        } else {
            println!("{}", i18n::string_no_swap(self.lang));
        }
    }

    pub fn print_disks(&self) {
        println!("{}", i18n::string_report_disks_header(self.lang));
        if self.disks.list().is_empty() {
            let empty_msg = match self.lang {
                Lang::Es => "  (ningún disco detectado)",
                Lang::En => "  (no disks detected)",
            };
            println!("{empty_msg}");
            return;
        }

        let mut table = Table::new();
        table.set_content_arrangement(ContentArrangement::Dynamic);
        let headers = match self.lang {
            Lang::Es => vec!["Montaje", "FS", "Usado", "Total", "Libre", "%"],
            Lang::En => vec!["Mount", "FS", "Used", "Total", "Free", "%"],
        };
        table.set_header(headers);

        for disk in self.disks.list() {
            let total = disk.total_space();
            let available = disk.available_space();
            let used = total.saturating_sub(available);
            let pct = if total > 0 {
                (used as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            let mount = disk.mount_point().display().to_string();
            let fs = disk.file_system().to_string_lossy().to_string();

            table.add_row(vec![
                mount,
                fs,
                bytes(used),
                bytes(total),
                bytes(available),
                format!("{pct:.1}"),
            ]);
        }

        println!("{table}");
    }

    pub fn print_procs(&self, top_n: usize) {
        let title = match self.lang {
            Lang::Es => format!("── Procesos (top {top_n} por CPU) ───────────────"),
            Lang::En => format!("── Processes (top {top_n} by CPU) ───────────────"),
        };
        println!("{title}");

        let mut procs: Vec<_> = self.sys.processes().values().collect();
        procs.sort_by(|a, b| b.cpu_usage().total_cmp(&a.cpu_usage()));

        let mut table = Table::new();
        table.set_content_arrangement(ContentArrangement::Dynamic);
        let headers = match self.lang {
            Lang::Es => vec!["PID", "CPU %", "Mem", "Nombre"],
            Lang::En => vec!["PID", "CPU %", "Mem", "Name"],
        };
        table.set_header(headers);

        for p in procs.into_iter().take(top_n) {
            let name = p.name().to_string_lossy();
            table.add_row(vec![
                p.pid().to_string(),
                format!("{:.1}", p.cpu_usage()),
                bytes(p.memory()),
                name.to_string(),
            ]);
        }

        println!("{table}");
    }

    pub fn print_net(&self) {
        let title = match self.lang {
            Lang::Es => "── Red (tráfico acumulado desde arranque) ───",
            Lang::En => "── Network (cumulative traffic since boot) ──",
        };
        println!("{title}");
        if self.networks.iter().next().is_none() {
            let empty_msg = match self.lang {
                Lang::Es => "  (ninguna interfaz detectada)",
                Lang::En => "  (no interfaces detected)",
            };
            println!("{empty_msg}");
            return;
        }

        let mut table = Table::new();
        table.set_content_arrangement(ContentArrangement::Dynamic);
        let headers = match self.lang {
            Lang::Es => vec!["Interfaz", "Recibido", "Enviado"],
            Lang::En => vec!["Interface", "Received", "Sent"],
        };
        table.set_header(headers);

        for (name, data) in self.networks.iter() {
            table.add_row(vec![
                name.to_string(),
                bytes(data.total_received()),
                bytes(data.total_transmitted()),
            ]);
        }

        println!("{table}");
    }

    pub fn print_sensors(&self) {
        let snap = SensorSnapshot::probe();
        print!("{}", format_sensors_section(&snap));
    }

    pub fn print_gpu(&self) {
        let snap = GpuSnapshot::probe();
        print!("{}", format_gpu_section(&snap));
    }

    fn header(&self) {
        let unknown = match self.lang {
            Lang::Es => "desconocido",
            Lang::En => "unknown",
        };
        let name = System::name().unwrap_or_else(|| unknown.into());
        let host = System::host_name().unwrap_or_else(|| unknown.into());
        let kernel = System::kernel_version().unwrap_or_else(|| "?".into());
        let os = System::os_version().unwrap_or_else(|| "?".into());
        let uptime = format_uptime(System::uptime());

        let uptime_label = i18n::string_uptime_label(self.lang);
        println!("intistats — {host}");
        println!("  OS      {name} {os}");
        println!("  Kernel  {kernel}");
        println!("  {:<7} {uptime}", uptime_label);
        println!();
    }
}
