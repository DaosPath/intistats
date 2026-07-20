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

**Dashboard live de vitales del sistema** en la terminal.  
CPU · RAM · discos · red · sensores · GPU · procesos — con temas estilo **Inti** (sol/ámbar).

[![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows-0078D6?logo=windows)](https://github.com/DaosPath/intistats)
[![Version](https://img.shields.io/badge/version-0.2.2-brightgreen)](Cargo.toml)

> Hecho con ☀️ por **Hijos del Sol**

---

## Características

| | |
|---|---|
| **Dashboard fullscreen** | Gauges, trends multi-color, alertas y picos de sesión |
| **7 temas** | `inti` · `matrix` · `ice` · `8bit` · `neon` · `ember` · `high-contrast` |
| **Procesos** | Top N, filtro, orden por CPU/mem/nombre, kill con confirmación |
| **GPU** | Uso, VRAM, temp + historial (vía `nvidia-smi`) |
| **Sensores** | sysinfo, ACPI/WMI y LibreHardwareMonitor / OHM |
| **CLI + JSON** | Snapshots, watch en texto y salida JSON para scripts |
| **Config** | `config.toml` en `%APPDATA%\intistats\` |

---

## Instalación

### Requisitos

- [Rust](https://rustup.rs/) (stable)
- Windows (Windows Terminal recomendada)
- Opcional: `nvidia-smi` en PATH para GPU
- Opcional: [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) para más temps y fans

### Desde el código

```powershell
git clone https://github.com/DaosPath/intistats.git
cd intistats
cargo install --path . --force
```

### Ejecutar

```powershell
intistats
```

Salir: **`q`** o **`Esc`**.

---

## Controles

| Tecla | Acción |
|:-----:|--------|
| `q` / `Esc` | Salir |
| `Space` | Pausar / reanudar live |
| `p` | Ordenar procesos por **CPU** |
| `m` | Ordenar por **memoria** |
| `n` | Ordenar por **nombre** |
| `/` | Filtrar por nombre (`Enter` aplica, `Esc` cancela) |
| `↑` `↓` | Mover selección de proceso |
| `PgUp` `PgDn` | Saltar selección |
| `k` | Matar proceso seleccionado (**confirma `y`/`n`**) |
| `t` | Ciclar tema |
| `?` / `h` | Ayuda en pantalla |

---

## Temas

| Tema | Vibe |
|------|------|
| `inti` | Sol / ámbar *(default)* |
| `matrix` | Verde terminal hacker |
| `ice` | Azul frío, bordes gruesos |
| `8bit` | Retro NES, dobles marcos, títulos `[ CAPS ]` |
| `neon` | Synthwave magenta / cyan |
| `ember` | Lava naranja |
| `high-contrast` | Máximo contraste (accesibilidad) |

```powershell
intistats --theme 8bit
intistats --theme neon
intistats --theme matrix
```

---

## CLI

```text
intistats                      # live fullscreen
intistats -i 0.5               # intervalo de refresco
intistats -c 2                 # 2 frames y sale (scripts)
intistats -n 20                # más procesos
intistats --theme 8bit         # tema al arrancar
intistats --profile game       # densidad gaming (CPU/GPU/RAM)
intistats --no-splash          # sin splash de arranque

intistats once                 # snapshot texto
intistats once --json          # snapshot JSON
intistats json                 # atajo JSON
intistats cpu|mem|procs|disks|net|sensors|gpu
intistats config               # ruta + ejemplo de config.toml
intistats watch -c 3           # live en texto
```

### JSON (scripts)

```powershell
intistats json > snapshot.json
```

Campos útiles: `host`, `cpu.usage_percent`, `memory.total_bytes`, `gpu`, `sensors`, `battery`, `peaks`, …

---

## Configuración

Ruta en Windows: **`%APPDATA%\intistats\config.toml`**

```toml
interval = 1.0
top = 12
theme = "inti"       # inti | matrix | ice | 8bit | neon | ember | high-contrast
# profile = "game"   # default | game | minimal
splash = true
```

Ver ejemplo embebido:

```powershell
intistats config
```

---

## Qué muestra el dashboard

- **Header** — versión, tema, picos de sesión, alertas (CPU / RAM / GPU° / disco ≥ 80%)
- **CPU** — gauge + cores + trend multi-color por carga
- **RAM / swap** — uso + trend coloreado
- **Discos** — gauge y alerta en header (`DISK!`)
- **Red** — tasas de bajada / subida
- **GPU** — uso, VRAM, temperatura e historiales (útil para LLM locales)
- **Procesos** — top 24 por defecto (ajustable con `-n`), scroll y kill seguro

---

## Sensores y GPU

Las temperaturas se leen por varias vías (sin inventar valores):

1. **sysinfo**
2. **ACPI / WMI** (`ThermalZoneInformation`, `MSAcpi_ThermalZoneTemperature`)
3. **LibreHardwareMonitor** u **OpenHardwareMonitor** si están en background (mejores temps CPU + fans)

GPU vía **`nvidia-smi`**.

### Más temps / fans (opcional)

Si solo ves `ACPI \_TZ.TZ00` y quieres package CPU + ventiladores:

1. Instala [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor)
2. Ábrelo y déjalo corriendo (expone WMI)
3. Reinicia `intistats` → deberían aparecer sensores LHM

Script de diagnóstico incluido:

```powershell
.\scripts\probe-temps.ps1
```

---

## Desarrollo

```powershell
cargo build
cargo run
cargo test
cargo build --release
```

Binario release: `target\release\intistats.exe`

---

## Seguridad

- **Kill de procesos** requiere confirmación explícita con `y`. No mata nada sin ella.
- No se almacenan credenciales ni se envían datos fuera de la máquina.

---

## Licencia

[MIT](LICENSE) © Hijos del Sol / DaosPath

---

<p align="center">
  <sub>intistats · vitales del sistema · Hijos del Sol ☀️</sub>
</p>
