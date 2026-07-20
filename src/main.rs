mod config;
mod format;
mod gpu;
mod i18n;
mod logic;
mod report;
mod sensors;
mod snapshot;
mod state;
mod theme;
mod tui;

use clap::{Parser, Subcommand};
use config::resolve;
use report::SystemReport;
use snapshot::{collect_snapshot, to_json_pretty, PeaksSnap};
use std::time::Duration;
use sysinfo::{Disks, Networks, System};
use tui::LiveOptions;

/// intistats — live system vitals dashboard
#[derive(Parser, Debug)]
#[command(name = "intistats")]
#[command(version, about = "System vitals CLI dashboard: CPU, RAM, disks, sensors, GPU, and processes", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Process limit (table / snapshot)
    #[arg(short = 'n', long, global = true)]
    top: Option<usize>, // default 24 via config

    /// Refresh interval for live dashboard (seconds)
    #[arg(short = 'i', long, global = true)]
    interval: Option<f64>,

    /// Live frame limit before exiting (0 = infinite)
    #[arg(short = 'c', long = "iterations", global = true, default_value_t = 0)]
    iterations: u64,

    /// Theme: inti | matrix | ice | 8bit | neon | ember | high-contrast
    #[arg(long, global = true)]
    theme: Option<String>,

    /// Language: en | es
    #[arg(short = 'l', long = "lang", global = true)]
    lang: Option<String>,

    /// Profile: default | game | minimal
    #[arg(long, global = true)]
    profile: Option<String>,

    /// Disable startup splash screen
    #[arg(long, global = true, default_value_t = false)]
    no_splash: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Fullscreen live dashboard (default)
    Live,
    /// Text snapshot
    Once {
        /// JSON output to stdout
        #[arg(long, default_value_t = false)]
        json: bool,
    },
    /// Alias of once
    All,
    /// JSON snapshot (shortcut)
    Json,
    /// CPU usage (text)
    Cpu,
    /// Memory usage (text)
    Mem,
    /// Processes (text)
    Procs,
    /// Disks (text)
    Disks,
    /// Network (text)
    Net,
    /// Sensors (text)
    Sensors,
    /// GPU usage (text)
    Gpu,
    /// Show config path and sample file
    Config,
    /// Text watch mode (logs)
    Watch {
        #[arg(short = 'i', long, default_value_t = 1.0)]
        interval: f64,
        #[arg(short = 'c', long = "iterations", default_value_t = 0)]
        iterations: u64,
        #[arg(long, default_value_t = false)]
        no_sensors: bool,
        #[arg(long, default_value_t = false)]
        no_gpu: bool,
    },
}

fn main() {
    let cli = Cli::parse();
    let settings = resolve(
        cli.interval,
        cli.top,
        cli.theme.as_deref(),
        cli.lang.as_deref(),
        cli.profile.as_deref(),
        if cli.no_splash { Some(false) } else { None },
    );

    match cli.command {
        None | Some(Commands::Live) => {
            let opts = LiveOptions {
                interval: Duration::from_secs_f64(settings.interval.max(0.1)),
                iterations: cli.iterations,
                top_n: settings.top,
                theme: settings.theme,
                lang: settings.lang,
                splash: settings.splash && cli.iterations == 0,
                profile_name: settings.profile.name().into(),
                probe_gpu: true,
                probe_sensors: true,
                dense: settings.dense,
            };
            // Finite mode skips long splash for automation
            if let Err(e) = tui::run_live(opts) {
                eprintln!("intistats: dashboard error: {e}");
                std::process::exit(1);
            }
        }
        Some(Commands::Once { json }) => {
            if json {
                print_json(settings.top);
            } else {
                let (sys, disks, networks) = collect(true);
                SystemReport::new(&sys, &disks, &networks, settings.lang).print_all(settings.top);
            }
        }
        Some(Commands::All) => {
            let (sys, disks, networks) = collect(true);
            SystemReport::new(&sys, &disks, &networks, settings.lang).print_all(settings.top);
        }
        Some(Commands::Json) => print_json(settings.top),
        Some(Commands::Cpu) => {
            let (sys, disks, networks) = collect(false);
            SystemReport::new(&sys, &disks, &networks, settings.lang).print_cpu();
        }
        Some(Commands::Mem) => {
            let (sys, disks, networks) = collect(false);
            SystemReport::new(&sys, &disks, &networks, settings.lang).print_mem();
        }
        Some(Commands::Procs) => {
            let (sys, disks, networks) = collect(true);
            SystemReport::new(&sys, &disks, &networks, settings.lang).print_procs(settings.top);
        }
        Some(Commands::Disks) => {
            let (sys, disks, networks) = collect(false);
            SystemReport::new(&sys, &disks, &networks, settings.lang).print_disks();
        }
        Some(Commands::Net) => {
            let (sys, disks, networks) = collect(false);
            SystemReport::new(&sys, &disks, &networks, settings.lang).print_net();
        }
        Some(Commands::Sensors) => {
            let (sys, disks, networks) = collect(false);
            SystemReport::new(&sys, &disks, &networks, settings.lang).print_sensors();
        }
        Some(Commands::Gpu) => {
            let (sys, disks, networks) = collect(false);
            SystemReport::new(&sys, &disks, &networks, settings.lang).print_gpu();
        }
        Some(Commands::Config) => {
            let config_label = match settings.lang {
                i18n::Lang::Es => "Ruta de config",
                i18n::Lang::En => "Config path",
            };
            println!("{}: {}", config_label, config::config_path().display());
            println!();
            print!("{}", config::example_toml());
        }
        Some(Commands::Watch {
            interval,
            iterations,
            no_sensors,
            no_gpu,
        }) => {
            run_text_watch(settings.top, interval, iterations, !no_sensors, !no_gpu, settings.lang);
        }
    }
}

fn print_json(top: usize) {
    let snap = collect_snapshot(top, PeaksSnap::default());
    match to_json_pretty(&snap) {
        Ok(s) => println!("{s}"),
        Err(e) => {
            eprintln!("intistats: json error: {e}");
            std::process::exit(1);
        }
    }
}

fn collect(need_procs: bool) -> (System, Disks, Networks) {
    let mut sys = System::new_all();
    sys.refresh_all();
    std::thread::sleep(Duration::from_millis(200));
    sys.refresh_cpu_all();
    sys.refresh_memory();
    if need_procs {
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    }
    let disks = Disks::new_with_refreshed_list();
    let networks = Networks::new_with_refreshed_list();
    (sys, disks, networks)
}

fn run_text_watch(top: usize, interval_secs: f64, iterations: u64, sensors: bool, gpu: bool, lang: i18n::Lang) {
    let interval = Duration::from_secs_f64(interval_secs.max(0.1));
    let finite = iterations > 0;
    let mut tick: u64 = 0;

    loop {
        tick += 1;
        println!("========== intistats watch tick {tick} ==========");
        println!();
        let (sys, disks, networks) = collect(true);
        SystemReport::new(&sys, &disks, &networks, lang).print_all_with_extras(top, sensors, gpu);

        if finite && tick >= iterations {
            break;
        }
        std::thread::sleep(interval);
    }
}
