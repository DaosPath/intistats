# intistats (Español)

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
CPU · RAM · discos · red · sensores · GPU · procesos — con soporte multi-idioma (Inglés / Español) y temas estilo **Inti** (sol/ámbar).

[![English README](https://img.shields.io/badge/README-English-blue)](README.md)
[![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows-0078D6?logo=windows)](https://github.com/DaosPath/intistats)
[![Version](https://img.shields.io/badge/version-0.2.2-brightgreen)](Cargo.toml)

> Hecho con ☀️ por **Hijos del Sol**

---

## Características

| | |
|---|---|
| **Multi-idioma** | Inglés por defecto, Español soportado vía `--lang es` o `config.toml` |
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

Para forzar interfaz en español:

```powershell
intistats --lang es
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

---

## CLI

```text
intistats                      # live fullscreen (inglés por defecto)
intistats --lang es            # live fullscreen en español
intistats -i 0.5               # intervalo de refresco
intistats -c 2                 # 2 frames y sale (scripts)
intistats -n 20                # más procesos
intistats --theme 8bit         # tema al arrancar
intistats --profile game       # densidad gaming (CPU/GPU/RAM)
intistats --no-splash          # sin splash de arranque

intistats once                 # snapshot texto (inglés por defecto)
intistats once --lang es       # snapshot texto en español
intistats once --json          # snapshot JSON
intistats json                 # atajo JSON
intistats cpu|mem|procs|disks|net|sensors|gpu
intistats config               # ruta + ejemplo de config.toml
intistats watch -c 3           # live en texto
```

---

## Configuración

Ruta en Windows: **`%APPDATA%\intistats\config.toml`**

```toml
interval = 1.0
top = 12
theme = "inti"       # inti | matrix | ice | 8bit | neon | ember | high-contrast
lang = "es"          # en | es
# profile = "game"   # default | game | minimal
splash = true
```

---

## Licencia

[MIT](LICENSE) © Hijos del Sol / DaosPath
