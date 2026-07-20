//! Lógica pura: ordenar/filtrar procesos, umbrales de alerta, temas.

use crate::state::ProcRow;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortKey {
    #[default]
    Cpu,
    Mem,
    Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeId {
    Inti,
    Matrix,
    Ice,
    EightBit,
    Neon,
    Ember,
    HighContrast,
}

impl ThemeId {
    pub const ALL: [ThemeId; 7] = [
        ThemeId::Inti,
        ThemeId::Matrix,
        ThemeId::Ice,
        ThemeId::EightBit,
        ThemeId::Neon,
        ThemeId::Ember,
        ThemeId::HighContrast,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ThemeId::Inti => "inti",
            ThemeId::Matrix => "matrix",
            ThemeId::Ice => "ice",
            ThemeId::EightBit => "8bit",
            ThemeId::Neon => "neon",
            ThemeId::Ember => "ember",
            ThemeId::HighContrast => "high-contrast",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ThemeId::Inti => ThemeId::Matrix,
            ThemeId::Matrix => ThemeId::Ice,
            ThemeId::Ice => ThemeId::EightBit,
            ThemeId::EightBit => ThemeId::Neon,
            ThemeId::Neon => ThemeId::Ember,
            ThemeId::Ember => ThemeId::HighContrast,
            ThemeId::HighContrast => ThemeId::Inti,
        }
    }

    pub fn from_str_cfg(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "inti" | "amber" | "solar" => Some(ThemeId::Inti),
            "matrix" | "green" => Some(ThemeId::Matrix),
            "ice" | "cyan" | "blue" => Some(ThemeId::Ice),
            "8bit" | "eightbit" | "eight-bit" | "nes" | "retro" => Some(ThemeId::EightBit),
            "neon" | "synth" | "synthwave" | "vapor" => Some(ThemeId::Neon),
            "ember" | "fire" | "lava" => Some(ThemeId::Ember),
            "high-contrast" | "hc" | "contrast" => Some(ThemeId::HighContrast),
            _ => None,
        }
    }
}

/// Umbrales de alerta (porcentaje o °C).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlertThresholds {
    pub cpu_high: f32,
    pub mem_high: f32,
    pub gpu_temp_high: f32,
    pub disk_high: f32,
}

impl Default for AlertThresholds {
    fn default() -> Self {
        Self {
            cpu_high: 90.0,
            mem_high: 90.0,
            // GPU caliente: aviso desde 80 °C (feedback: 83 °C sin warning)
            gpu_temp_high: 80.0,
            // Disco: warning visual desde 80 %; “crítico” UI usa 90 % en el draw
            disk_high: 80.0,
        }
    }
}

/// Severidad de disco para UI: normal / warn (≥80) / critical (≥90).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskSeverity {
    Ok,
    Warn,
    Critical,
}

pub fn disk_severity(max_disk_pct: f32, th: AlertThresholds) -> DiskSeverity {
    if max_disk_pct >= 90.0 {
        DiskSeverity::Critical
    } else if max_disk_pct >= th.disk_high {
        DiskSeverity::Warn
    } else {
        DiskSeverity::Ok
    }
}

/// Color semántico de temp GPU/CPU: cool <75, warm 75–80, hot ≥80.
pub fn thermal_level(celsius: f32) -> u8 {
    if celsius < 75.0 {
        0
    } else if celsius < 80.0 {
        1
    } else {
        2
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AlertFlags {
    pub cpu: bool,
    pub mem: bool,
    pub gpu_temp: bool,
    pub disk: bool,
}

impl AlertFlags {
    pub fn any(self) -> bool {
        self.cpu || self.mem || self.gpu_temp || self.disk
    }
}

pub fn evaluate_alerts(
    cpu_pct: f32,
    mem_pct: f32,
    gpu_temp_c: Option<f32>,
    max_disk_pct: f32,
    th: AlertThresholds,
) -> AlertFlags {
    AlertFlags {
        cpu: cpu_pct >= th.cpu_high,
        mem: mem_pct >= th.mem_high,
        gpu_temp: gpu_temp_c.is_some_and(|t| t >= th.gpu_temp_high),
        disk: max_disk_pct >= th.disk_high,
    }
}

/// Filtra por subcadena en el nombre (case-insensitive).
pub fn filter_procs<'a>(procs: &'a [ProcRow], query: &str) -> Vec<&'a ProcRow> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return procs.iter().collect();
    }
    procs
        .iter()
        .filter(|p| p.name.to_ascii_lowercase().contains(&q))
        .collect()
}

/// Ordena procesos (descendente para cpu/mem, ascendente nombre).
pub fn sort_procs(mut procs: Vec<ProcRow>, key: SortKey) -> Vec<ProcRow> {
    match key {
        SortKey::Cpu => procs.sort_by(|a, b| b.cpu.total_cmp(&a.cpu)),
        SortKey::Mem => procs.sort_by(|a, b| b.mem.cmp(&a.mem)),
        SortKey::Name => procs.sort_by(|a, b| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
        }),
    }
    procs
}

/// Aplica filtro + sort y devuelve filas propias (para tests y tabla).
pub fn prepare_proc_view(procs: &[ProcRow], query: &str, key: SortKey) -> Vec<ProcRow> {
    let filtered: Vec<ProcRow> = filter_procs(procs, query).into_iter().cloned().collect();
    sort_procs(filtered, key)
}

/// Selección de proceso clampada al rango de la vista.
pub fn clamp_scroll(selected: usize, len: usize) -> usize {
    if len == 0 {
        0
    } else {
        selected.min(len - 1)
    }
}

/// Primer índice visible para que `selected` quede dentro de una ventana de `viewport` filas.
///
/// Con esto la tabla puede scrollear: filas bajo el alto del panel se alcanzan con ↓.
pub fn scroll_offset(selected: usize, len: usize, viewport: usize) -> usize {
    if len == 0 || viewport == 0 {
        return 0;
    }
    let viewport = viewport.min(len);
    let selected = clamp_scroll(selected, len);
    if selected < viewport {
        0
    } else {
        selected + 1 - viewport
    }
}

/// Ventana visible `[start, end)` de la lista.
pub fn visible_range(selected: usize, len: usize, viewport: usize) -> (usize, usize) {
    let start = scroll_offset(selected, len, viewport);
    let end = if len == 0 {
        0
    } else {
        (start + viewport.min(len)).min(len)
    };
    (start, end)
}

/// Cuántos procesos recoger del SO (respeta `-n` / config `top`, con techo de seguridad).
pub fn process_collect_limit(top_n: usize) -> usize {
    top_n.clamp(1, 500)
}

/// Texto de ayuda del dashboard (también para tests estructurales).
/// Texto de ayuda del dashboard (también para tests estructurales).
pub fn help_text(lang: crate::i18n::Lang) -> &'static str {
    match lang {
        crate::i18n::Lang::En => "\
INTISTATS — SHORTCUTS\n\
  q / Esc     Quit\n\
  Space       Pause / resume live dashboard\n\
  p           Sort processes by CPU\n\
  m           Sort processes by Memory\n\
  n           Sort processes by Name\n\
  /           Filter processes\n\
  Enter       Apply filter (in filter mode)\n\
  Esc         Cancel filter / close help\n\
  ↑ ↓         Navigate process selection\n\
  PgUp/PgDn   Page up / page down selection\n\
  k           Kill selected process (confirms y/n)\n\
  t           Cycle theme (inti/matrix/ice/8bit/neon/ember/hc)\n\
  ? / h       Toggle this help modal\n\
",
        crate::i18n::Lang::Es => "\
INTISTATS — ATAJOS\n\
  q / Esc     Salir\n\
  Space       Pausar / reanudar live\n\
  p           Ordenar por CPU\n\
  m           Ordenar por memoria\n\
  n           Ordenar por nombre\n\
  /           Filtrar procesos\n\
  Enter       Aplicar filtro (modo filtro)\n\
  Esc         Cancelar filtro / cerrar ayuda\n\
  ↑ ↓         Mover selección de proceso\n\
  PgUp/PgDn   Saltar selección\n\
  k           Matar proceso seleccionado (confirma y/n)\n\
  t           Ciclar tema (inti/matrix/ice/8bit/neon/ember/hc)\n\
  ? / h       Mostrar esta ayuda\n\
",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<ProcRow> {
        vec![
            ProcRow {
                pid: "1".into(),
                cpu: 10.0,
                mem: 100,
                name: "chrome.exe".into(),
            },
            ProcRow {
                pid: "2".into(),
                cpu: 50.0,
                mem: 50,
                name: "llama-server.exe".into(),
            },
            ProcRow {
                pid: "3".into(),
                cpu: 5.0,
                mem: 200,
                name: "Code.exe".into(),
            },
        ]
    }

    #[test]
    fn sort_by_cpu_desc() {
        let v = sort_procs(sample(), SortKey::Cpu);
        assert_eq!(v[0].pid, "2");
        assert!(v[0].cpu >= v[1].cpu);
    }

    #[test]
    fn sort_by_mem_desc() {
        let v = sort_procs(sample(), SortKey::Mem);
        assert_eq!(v[0].pid, "3");
        assert!(v[0].mem >= v[1].mem);
    }

    #[test]
    fn filter_case_insensitive() {
        let s = sample();
        let f = filter_procs(&s, "CHROME");
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].name, "chrome.exe");
        assert!(filter_procs(&s, "zzz").is_empty());
        assert_eq!(filter_procs(&s, "").len(), 3);
    }

    #[test]
    fn prepare_combines_filter_and_sort() {
        let v = prepare_proc_view(&sample(), "exe", SortKey::Mem);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].pid, "3");
    }

    #[test]
    fn alerts_threshold() {
        let th = AlertThresholds::default();
        let a = evaluate_alerts(95.0, 50.0, Some(90.0), 50.0, th);
        assert!(a.cpu && !a.mem && a.gpu_temp && !a.disk && a.any());
        let b = evaluate_alerts(10.0, 10.0, None, 40.0, th);
        assert!(!b.any());
        let d = evaluate_alerts(10.0, 10.0, None, 82.0, th);
        assert!(d.disk && d.any());
        // 83 °C GPU debe alertar con umbral 80
        let g = evaluate_alerts(10.0, 10.0, Some(83.0), 10.0, th);
        assert!(g.gpu_temp);
        assert_eq!(disk_severity(82.0, th), DiskSeverity::Warn);
        assert_eq!(disk_severity(91.0, th), DiskSeverity::Critical);
        assert_eq!(thermal_level(83.0), 2);
        assert_eq!(thermal_level(76.0), 1);
    }

    #[test]
    fn theme_cycle() {
        assert_eq!(ThemeId::Inti.next(), ThemeId::Matrix);
        assert_eq!(ThemeId::Ice.next(), ThemeId::EightBit);
        assert_eq!(ThemeId::HighContrast.next(), ThemeId::Inti);
        assert_eq!(ThemeId::from_str_cfg("matrix"), Some(ThemeId::Matrix));
        assert_eq!(ThemeId::from_str_cfg("8bit"), Some(ThemeId::EightBit));
        assert_eq!(ThemeId::from_str_cfg("neon"), Some(ThemeId::Neon));
        let h_en = help_text(crate::i18n::Lang::En);
        let h_es = help_text(crate::i18n::Lang::Es);
        assert!(h_en.contains("Sort processes"));
        assert!(h_es.contains("Ordenar por CPU"));
    }

    #[test]
    fn clamp_scroll_edges() {
        assert_eq!(clamp_scroll(0, 0), 0);
        assert_eq!(clamp_scroll(99, 5), 4);
    }

    #[test]
    fn scroll_keeps_selected_in_view() {
        // 20 rows, viewport 5
        assert_eq!(scroll_offset(0, 20, 5), 0);
        assert_eq!(scroll_offset(4, 20, 5), 0);
        assert_eq!(scroll_offset(5, 20, 5), 1);
        assert_eq!(scroll_offset(19, 20, 5), 15);
        let (start, end) = visible_range(19, 20, 5);
        assert_eq!((start, end), (15, 20));
        assert!(start <= 19 && 19 < end);
        // empty / tiny
        assert_eq!(scroll_offset(0, 0, 5), 0);
        assert_eq!(visible_range(0, 3, 10), (0, 3));
    }

    #[test]
    fn process_collect_limit_respects_top_n() {
        assert_eq!(process_collect_limit(12), 12);
        assert_eq!(process_collect_limit(1), 1);
        assert_eq!(process_collect_limit(0), 1);
        assert_eq!(process_collect_limit(9999), 500);
    }
}
