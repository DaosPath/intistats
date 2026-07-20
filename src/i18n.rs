//! Internationalization (i18n) module supporting English (default) and Spanish.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Es,
}

impl Lang {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "es" | "spanish" | "español" | "esp" => Lang::Es,
            _ => Lang::En,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
        }
    }
}

// ── TUI UI Strings ──

pub fn string_paused(lang: Lang) -> &'static str {
    match lang {
        Lang::En => " [PAUSED] ",
        Lang::Es => " [PAUSADO] ",
    }
}

pub fn string_title(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "intistats — System Vitals Dashboard",
        Lang::Es => "intistats — Dashboard live de vitales del sistema",
    }
}

pub fn string_subtitle(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "System Vitals Live Dashboard",
        Lang::Es => "Dashboard live de vitales del sistema",
    }
}

pub fn string_press_key_to_start(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Press any key to enter dashboard...",
        Lang::Es => "Presiona cualquier tecla para ingresar...",
    }
}

pub fn string_footer_normal(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "q: Quit | Space: Pause | p/m/n: Sort | /: Filter | k: Kill | t: Theme | ?: Help",
        Lang::Es => "q: Salir | Espacio: Pausa | p/m/n: Orden | /: Filtrar | k: Matar | t: Tema | ?: Ayuda",
    }
}

pub fn string_footer_filter(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Type filter string | Enter: Apply | Esc: Cancel",
        Lang::Es => "Escribe filtro | Enter: Aplicar | Esc: Cancelar",
    }
}

pub fn string_footer_paused(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "PAUSED — Press Space to resume live updates",
        Lang::Es => "PAUSADO — Presiona Espacio para reanudar",
    }
}

pub fn string_kill_modal_title(lang: Lang) -> &'static str {
    match lang {
        Lang::En => " CONFIRM KILL PROCESS ",
        Lang::Es => " CONFIRMAR MATAR PROCESO ",
    }
}

pub fn string_kill_confirm_prompt(lang: Lang, pid: u32, name: &str) -> String {
    match lang {
        Lang::En => format!("Are you sure you want to kill process {} ({})?\n\nPress 'y' to confirm or 'n' / 'Esc' to cancel.", pid, name),
        Lang::Es => format!("¿Estás seguro de matar el proceso {} ({})?\n\nPresiona 'y' / 's' para confirmar o 'n' / 'Esc' para cancelar.", pid, name),
    }
}

pub fn string_help_modal_title(lang: Lang) -> &'static str {
    match lang {
        Lang::En => " SHORTCUTS & HELP ",
        Lang::Es => " CONTROLES Y AYUDA ",
    }
}

pub fn string_procs_header_pid(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "PID",
        Lang::Es => "PID",
    }
}

pub fn string_procs_header_name(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Name",
        Lang::Es => "Nombre",
    }
}

pub fn string_procs_header_cpu(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "CPU %",
        Lang::Es => "CPU %",
    }
}

pub fn string_procs_header_mem(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Memory",
        Lang::Es => "Memoria",
    }
}

pub fn string_procs_header_status(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Status",
        Lang::Es => "Estado",
    }
}

pub fn string_no_matching_procs(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "No matching processes",
        Lang::Es => "No hay procesos coincidentes",
    }
}

pub fn string_no_gpu_detected(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "No discrete GPU detected or nvidia-smi unavailable",
        Lang::Es => "No se detectó GPU dedicada o nvidia-smi no está disponible",
    }
}

pub fn string_no_sensors_detected(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "No hardware sensors reported",
        Lang::Es => "No se reportaron sensores de hardware",
    }
}

// ── Report / CLI Strings ──

pub fn string_report_cpu_header(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "── CPU ──────────────────────────────────────",
        Lang::Es => "── CPU ──────────────────────────────────────",
    }
}

pub fn string_report_mem_header(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "── Memory ───────────────────────────────────",
        Lang::Es => "── Memoria ──────────────────────────────────",
    }
}

pub fn string_report_disks_header(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "── Disks ────────────────────────────────────",
        Lang::Es => "── Discos ───────────────────────────────────",
    }
}

pub fn string_report_net_header(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "── Network ──────────────────────────────────",
        Lang::Es => "── Red ──────────────────────────────────────",
    }
}

pub fn string_report_sensors_header(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "── Sensors ──────────────────────────────────",
        Lang::Es => "── Sensores ─────────────────────────────────",
    }
}

pub fn string_report_gpu_header(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "── GPU ──────────────────────────────────────",
        Lang::Es => "── GPU ──────────────────────────────────────",
    }
}

pub fn string_report_procs_header(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "── Top Processes ────────────────────────────",
        Lang::Es => "── Procesos Principales ─────────────────────",
    }
}

pub fn string_used_of_total(lang: Lang, used: &str, total: &str, free: &str) -> String {
    match lang {
        Lang::En => format!("  Used    {}  /  total {}  (free ~{})", used, total, free),
        Lang::Es => format!("  Usada   {}  /  total {}  (libre ~{})", used, total, free),
    }
}

pub fn string_swap_used_of_total(lang: Lang, used: &str, total: &str) -> String {
    match lang {
        Lang::En => format!("  Used    {}  /  total {}", used, total),
        Lang::Es => format!("  Usada   {}  /  total {}", used, total),
    }
}

pub fn string_no_swap(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "  Swap    (no swap or not reported)",
        Lang::Es => "  Swap    (sin swap o no reportado)",
    }
}

pub fn string_cores_logical(lang: Lang, count: usize) -> String {
    match lang {
        Lang::En => format!("  Cores   {} logical", count),
        Lang::Es => format!("  Cores   {} lógicos", count),
    }
}

pub fn string_uptime_label(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Uptime",
        Lang::Es => "Tiempo activo",
    }
}
