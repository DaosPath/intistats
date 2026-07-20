# intistats

```
  ██╗███╗   ██╗████████╗██╗
  ██║████╗  ██║╚══██╔══╝██║
  ██║██╔██╗ ██║   ██║   ██║
  ██║██║╚██╗██║   ██║   ██║
  ██║██║ ╚████║   ██║   ██║
  ╚═╝╚═╝  ╚═══╝   ╚═╝   ╚═╝
         ███████╗████████╗ █████╗ ████████╗███████╗
         ██╔════╝╚══██╔══╝██╔══██╗╚══██╔══╝██╔════╝
         ███████╗   ██║   ███████║   ██║   ███████╗
         ╚════██║   ██║   ██╔══██║   ██║   ╚════██║
         ███████║   ██║   ██║  ██║   ██║   ███████║
         ╚══════╝   ╚═╝   ╚═╝  ╚═╝   ╚═╝   ╚══════╝
```

**Live system vitals dashboard** in your terminal.  
CPU · RAM · Disks · Network · Sensors · GPU · Processes — featuring multi-language support (English / Spanish) and **Inti** solar/amber aesthetics.

[![Spanish README](https://img.shields.io/badge/README-Español-orange)](README.es.md)
[![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows-0078D6?logo=windows)](https://github.com/DaosPath/intistats)
[![Version](https://img.shields.io/badge/version-0.2.2-brightgreen)](Cargo.toml)

> Crafted with ☀️ by **Hijos del Sol**

---

## Features

| | |
|---|---|
| **Multi-language (i18n)** | English primary/default, Spanish support via `--lang es` or `config.toml` |
| **Fullscreen Dashboard** | Gauges, multi-color trends, real-time alerts, and session peak statistics |
| **7 Themes** | `inti` · `matrix` · `ice` · `8bit` · `neon` · `ember` · `high-contrast` |
| **Processes** | Top N, fuzzy filtering, sorting by CPU/memory/name, safe kill with confirmation |
| **GPU** | Utilization, VRAM, temp & trend history (via `nvidia-smi`) |
| **Sensors** | sysinfo, ACPI/WMI, and optional LibreHardwareMonitor / OpenHardwareMonitor |
| **CLI & JSON** | Snapshots, text watch mode, and clean JSON stdout output for automation |
| **Config** | `config.toml` support in `%APPDATA%\intistats\` |

---

## Installation

### Prerequisites

- [Rust](https://rustup.rs/) (stable)
- Windows (Windows Terminal recommended)
- Optional: `nvidia-smi` in PATH for NVIDIA GPU metrics
- Optional: [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) for extended CPU package temps & fan speeds

### From Source

```powershell
git clone https://github.com/DaosPath/intistats.git
cd intistats
cargo install --path . --force
```

### Running

```powershell
intistats
```

To run with Spanish language interface:

```powershell
intistats --lang es
```

Exit dashboard: **`q`** or **`Esc`**.

---

## Controls & Keybindings

| Key | Action |
|:-----:|--------|
| `q` / `Esc` | Quit |
| `Space` | Pause / resume live dashboard |
| `p` | Sort processes by **CPU usage** |
| `m` | Sort processes by **Memory usage** |
| `n` | Sort processes by **Process Name** |
| `/` | Filter processes by name (`Enter` applies, `Esc` cancels) |
| `↑` `↓` | Navigate process table selection |
| `PgUp` `PgDn` | Page jump selection |
| `k` | Kill selected process (**confirms `y`/`n`**) |
| `t` | Cycle theme |
| `?` / `h` | On-screen help modal |

---

## Themes

| Theme | Vibe |
|-------|------|
| `inti` | Sun / amber *(default)* |
| `matrix` | Hacker terminal green |
| `ice` | Cool cyan/blue, bold borders |
| `8bit` | Retro NES, double frames, `[ CAPS ]` titles |
| `neon` | Synthwave magenta / cyan |
| `ember` | Lava orange |
| `high-contrast` | Maximum accessibility contrast |

```powershell
intistats --theme 8bit
intistats --theme neon
intistats --theme matrix
```

---

## CLI Usage

```text
intistats                      # Fullscreen live TUI (English default)
intistats --lang es            # Fullscreen live TUI in Spanish
intistats -i 0.5               # Refresh interval in seconds
intistats -c 2                 # Render 2 frames and exit (for automation)
intistats -n 20                # Display top 20 processes
intistats --theme 8bit         # Launch with 8bit retro theme
intistats --profile game       # Gaming profile density (CPU/GPU/RAM focus)
intistats --no-splash          # Skip startup splash banner

intistats once                 # Plain text snapshot (English default)
intistats once --lang es       # Plain text snapshot in Spanish
intistats once --json          # JSON snapshot to stdout
intistats json                 # Shortcut for JSON snapshot
intistats cpu|mem|procs|disks|net|sensors|gpu
intistats config               # Print config path and sample configuration
intistats watch -c 3           # Continuous text watch mode
```

### JSON Export (Scripts)

```powershell
intistats json > snapshot.json
```

Available JSON keys include: `host`, `cpu.usage_percent`, `memory.total_bytes`, `gpu`, `sensors`, `battery`, `peaks`, etc.

---

## Configuration

Default location on Windows: **`%APPDATA%\intistats\config.toml`**

```toml
interval = 1.0
top = 12
theme = "inti"       # inti | matrix | ice | 8bit | neon | ember | high-contrast
lang = "en"          # en | es
# profile = "game"   # default | game | minimal
splash = true
```

View embedded example:

```powershell
intistats config
```

---

## Dashboard Sections

- **Header** — version, theme, active profile, session max peaks, visual alerts (CPU / RAM / GPU temp / Disk ≥ 80%)
- **CPU** — global gauge, per-core meters, and load-colored trend sparkline
- **RAM / Swap** — used/total metrics and memory usage trend
- **Disks** — mount usage gauges and I/O read/write throughput
- **Network** — active network interface transfer rates
- **GPU** — utilization, VRAM usage, temperature, and trend graphs (ideal for local LLM monitoring)
- **Processes** — Top N processes (default 24), search filtering, and safe process kill workflow

---

## Sensors & GPU Architecture

Temperatures and fans are retrieved across multiple reliable sources (no fake or placeholder values):

1. **sysinfo** components
2. **ACPI / WMI** (`ThermalZoneInformation`, `MSAcpi_ThermalZoneTemperature`)
3. **LibreHardwareMonitor** or **OpenHardwareMonitor** WMI bridge if running in the background

NVIDIA GPU stats are gathered directly via **`nvidia-smi`**.

### Extended Sensors (Optional)

If you only see `ACPI \_TZ.TZ00` and want full CPU package temperatures and fan RPMs:

1. Install [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor)
2. Launch LibreHardwareMonitor in the background (enables WMI interface)
3. Relaunch `intistats` → LHM sensors will be automatically detected

Diagnostic helper script included:

```powershell
.\scripts\probe-temps.ps1
```

---

## Development

```powershell
cargo build
cargo run
cargo test
cargo build --release
```

Release binary artifact: `target\release\intistats.exe`

---

## Security & Privacy

- **Process Termination** requires explicit user confirmation with `y`. No process is terminated without user input.
- Zero network tracking or remote metric telemetry. All metrics remain local.

---

## License

[MIT](LICENSE) © Hijos del Sol / DaosPath

---

<p align="center">
  <sub>intistats · system vitals · Hijos del Sol ☀️</sub>
</p>
