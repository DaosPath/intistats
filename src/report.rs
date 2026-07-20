use crate::format::{bar, bytes, format_uptime};
use crate::gpu::{format_gpu_section, GpuSnapshot};
use crate::sensors::{format_sensors_section, SensorSnapshot};
use comfy_table::{ContentArrangement, Table};
use sysinfo::{Disks, Networks, System};

pub struct SystemReport<'a> {
    sys: &'a System,
    disks: &'a Disks,
    networks: &'a Networks,
}

impl<'a> SystemReport<'a> {
    pub fn new(sys: &'a System, disks: &'a Disks, networks: &'a Networks) -> Self {
        Self {
            sys,
            disks,
            networks,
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
        println!("── CPU ──────────────────────────────────────");
        let global = self.sys.global_cpu_usage();
        println!("  Global  {}", bar(global, 24));

        if let Some(cpu) = self.sys.cpus().first() {
            println!("  Brand   {}", cpu.brand().trim());
            println!("  Cores   {} lógicos", self.sys.cpus().len());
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
        println!("── Memoria ──────────────────────────────────");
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
            "  Usada   {}  /  total {}  (libre ~{})",
            bytes(used),
            bytes(total),
            bytes(available)
        );

        let swap_total = self.sys.total_swap();
        let swap_used = self.sys.used_swap();
        if swap_total > 0 {
            let swap_pct = (swap_used as f64 / swap_total as f64) * 100.0;
            println!("  Swap    {}", bar(swap_pct as f32, 24));
            println!(
                "  Usada   {}  /  total {}",
                bytes(swap_used),
                bytes(swap_total)
            );
        } else {
            println!("  Swap    (sin swap o no reportado)");
        }
    }

    pub fn print_disks(&self) {
        println!("── Discos ───────────────────────────────────");
        if self.disks.list().is_empty() {
            println!("  (ningún disco detectado)");
            return;
        }

        let mut table = Table::new();
        table.set_content_arrangement(ContentArrangement::Dynamic);
        table.set_header(vec!["Montaje", "FS", "Usado", "Total", "Libre", "%"]);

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
        println!("── Procesos (top {top_n} por CPU) ───────────────");

        let mut procs: Vec<_> = self.sys.processes().values().collect();
        procs.sort_by(|a, b| b.cpu_usage().total_cmp(&a.cpu_usage()));

        let mut table = Table::new();
        table.set_content_arrangement(ContentArrangement::Dynamic);
        table.set_header(vec!["PID", "CPU %", "Mem", "Nombre"]);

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
        println!("── Red (tráfico acumulado desde arranque) ───");
        if self.networks.iter().next().is_none() {
            println!("  (ninguna interfaz detectada)");
            return;
        }

        let mut table = Table::new();
        table.set_content_arrangement(ContentArrangement::Dynamic);
        table.set_header(vec!["Interfaz", "Recibido", "Enviado"]);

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
        let name = System::name().unwrap_or_else(|| "desconocido".into());
        let host = System::host_name().unwrap_or_else(|| "desconocido".into());
        let kernel = System::kernel_version().unwrap_or_else(|| "?".into());
        let os = System::os_version().unwrap_or_else(|| "?".into());
        let uptime = format_uptime(System::uptime());

        println!("intistats — {host}");
        println!("  SO      {name} {os}");
        println!("  Kernel  {kernel}");
        println!("  Uptime  {uptime}");
        println!();
    }
}
