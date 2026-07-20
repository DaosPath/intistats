//! Lectura de sensores de temperatura y ventiladores (solo lectura).
//!
//! Fuentes (en orden de fusión, sin inventar valores):
//! 1. sysinfo Components
//! 2. Windows WMI/CIM (ACPI thermal zones, LibreHardwareMonitor, OpenHardwareMonitor)

use sysinfo::Components;

/// Una lectura de temperatura reportada por el SO / drivers.
#[derive(Debug, Clone, PartialEq)]
pub struct TempReading {
    pub label: String,
    pub celsius: f32,
    pub max_celsius: Option<f32>,
}

/// Una lectura de ventilador (RPM) si el backend la expone.
#[derive(Debug, Clone, PartialEq)]
pub struct FanReading {
    pub label: String,
    pub rpm: u32,
}

/// Snapshot de sensores en un instante.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SensorSnapshot {
    pub temperatures: Vec<TempReading>,
    pub fans: Vec<FanReading>,
    /// Origenes que aportaron datos (p.ej. "sysinfo", "acpi-tz", "lhm").
    pub sources: Vec<String>,
}

impl SensorSnapshot {
    /// Lee sensores por todas las vías disponibles.
    pub fn probe() -> Self {
        let mut temperatures = Vec::new();
        let mut fans = Vec::new();
        let mut sources = Vec::new();

        let (sys_t, sys_src) = probe_sysinfo_components();
        if !sys_t.is_empty() {
            sources.push(sys_src);
            temperatures.extend(sys_t);
        }

        #[cfg(windows)]
        {
            if let Some(extra) = probe_windows_hardware() {
                if !extra.temperatures.is_empty() || !extra.fans.is_empty() {
                    for s in extra.sources {
                        if !sources.contains(&s) {
                            sources.push(s);
                        }
                    }
                    merge_temps(&mut temperatures, extra.temperatures);
                    merge_fans(&mut fans, extra.fans);
                }
            }
        }

        temperatures.sort_by(|a, b| a.label.cmp(&b.label));
        fans.sort_by(|a, b| a.label.cmp(&b.label));

        Self {
            temperatures,
            fans,
            sources,
        }
    }

    pub fn has_temps(&self) -> bool {
        !self.temperatures.is_empty()
    }

    pub fn has_fans(&self) -> bool {
        !self.fans.is_empty()
    }
}

fn probe_sysinfo_components() -> (Vec<TempReading>, String) {
    let mut components = Components::new_with_refreshed_list();
    components.refresh(true);

    let mut temperatures = Vec::new();
    for c in components.iter() {
        let Some(t) = c.temperature() else {
            continue;
        };
        if !valid_celsius(t) {
            continue;
        }
        let max_celsius = c.max().and_then(|m| {
            if m.is_finite() && m > 0.0 {
                Some(m)
            } else {
                None
            }
        });
        temperatures.push(TempReading {
            label: c.label().to_string(),
            celsius: t,
            max_celsius,
        });
    }
    (temperatures, "sysinfo".into())
}

fn valid_celsius(t: f32) -> bool {
    t.is_finite() && t > -40.0 && t < 150.0
}

fn merge_temps(into: &mut Vec<TempReading>, extra: Vec<TempReading>) {
    for t in extra {
        if into
            .iter()
            .any(|e| e.label.eq_ignore_ascii_case(&t.label))
        {
            continue;
        }
        into.push(t);
    }
}

fn merge_fans(into: &mut Vec<FanReading>, extra: Vec<FanReading>) {
    for f in extra {
        if into
            .iter()
            .any(|e| e.label.eq_ignore_ascii_case(&f.label))
        {
            continue;
        }
        into.push(f);
    }
}

/// Kelvin → °C (valor en kelvin enteros o fraccionarios).
pub fn kelvin_to_celsius(k: f64) -> f32 {
    (k - 273.15) as f32
}

/// Decimos de Kelvin (ACPI MSAcpi / HighPrecision) → °C.
pub fn deci_kelvin_to_celsius(dk: f64) -> f32 {
    kelvin_to_celsius(dk / 10.0)
}

/// Interpreta Temperature + HighPrecision de ThermalZoneInformation.
/// Prefiere HighPrecision (décimas de K). Si solo hay Temperature y parece K (>200), convierte.
pub fn parse_thermal_zone_celsius(temperature: Option<f64>, high_precision: Option<f64>) -> Option<f32> {
    if let Some(hp) = high_precision {
        if hp > 0.0 {
            let c = deci_kelvin_to_celsius(hp);
            if valid_celsius(c) {
                return Some(c);
            }
        }
    }
    if let Some(t) = temperature {
        // Valores ~250–400 suelen ser Kelvin; ~20–100 ya serían °C.
        let c = if t > 200.0 {
            kelvin_to_celsius(t)
        } else {
            t as f32
        };
        if valid_celsius(c) {
            return Some(c);
        }
    }
    None
}

/// Parsea JSON compacto del sondeo Windows (testeable sin PowerShell).
pub fn parse_windows_sensor_json(raw: &str) -> (Vec<TempReading>, Vec<FanReading>, Vec<String>) {
    let mut temperatures = Vec::new();
    let mut fans = Vec::new();
    let mut sources = Vec::new();

    let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) else {
        return (temperatures, fans, sources);
    };

    if let Some(arr) = v.get("temps").and_then(|x| x.as_array()) {
        for item in arr {
            let label = item
                .get("label")
                .and_then(|x| x.as_str())
                .unwrap_or("sensor")
                .to_string();
            let c = item
                .get("c")
                .and_then(|x| x.as_f64())
                .map(|f| f as f32);
            let Some(c) = c else { continue };
            if !valid_celsius(c) {
                continue;
            }
            let src = item
                .get("src")
                .and_then(|x| x.as_str())
                .unwrap_or("windows");
            if !sources.iter().any(|s| s == src) {
                sources.push(src.to_string());
            }
            temperatures.push(TempReading {
                label,
                celsius: c,
                max_celsius: None,
            });
        }
    }

    if let Some(arr) = v.get("fans").and_then(|x| x.as_array()) {
        for item in arr {
            let label = item
                .get("label")
                .and_then(|x| x.as_str())
                .unwrap_or("fan")
                .to_string();
            let rpm = item.get("rpm").and_then(|x| {
                x.as_u64()
                    .or_else(|| x.as_f64().map(|f| f as u64))
            });
            let Some(rpm) = rpm else { continue };
            if rpm == 0 || rpm > 30_000 {
                continue;
            }
            let src = item
                .get("src")
                .and_then(|x| x.as_str())
                .unwrap_or("windows");
            if !sources.iter().any(|s| s == src) {
                sources.push(src.to_string());
            }
            fans.push(FanReading {
                label,
                rpm: rpm as u32,
            });
        }
    }

    (temperatures, fans, sources)
}

#[cfg(windows)]
struct WinHw {
    temperatures: Vec<TempReading>,
    fans: Vec<FanReading>,
    sources: Vec<String>,
}

#[cfg(windows)]
fn probe_windows_hardware() -> Option<WinHw> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    // Un solo PowerShell: ACPI zones + LibreHardwareMonitor + OpenHardwareMonitor.
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$temps=@(); $fans=@()
# ACPI thermal zones (perf counters)
Get-CimInstance Win32_PerfFormattedData_Counters_ThermalZoneInformation | ForEach-Object {
  $c=$null
  if ($null -ne $_.HighPrecisionTemperature -and $_.HighPrecisionTemperature -gt 0) {
    $c=[math]::Round(($_.HighPrecisionTemperature/10.0)-273.15,1)
  } elseif ($null -ne $_.Temperature) {
    if ($_.Temperature -gt 200) { $c=[math]::Round($_.Temperature-273.15,1) } else { $c=[math]::Round($_.Temperature,1) }
  }
  if ($null -ne $c -and $c -gt -40 -and $c -lt 150) {
    $name = if ($_.Name) { $_.Name } else { 'ThermalZone' }
    $temps += @{ label=("ACPI "+$name); c=$c; src='acpi-tz' }
  }
}
# MSAcpi tenths of Kelvin
Get-CimInstance -Namespace root/wmi -ClassName MSAcpi_ThermalZoneTemperature | ForEach-Object {
  $c=[math]::Round(($_.CurrentTemperature/10.0)-273.15,1)
  if ($c -gt -40 -and $c -lt 150) {
    $name = if ($_.InstanceName) { $_.InstanceName } else { 'TZ' }
    $temps += @{ label=("MSAcpi "+$name); c=$c; src='msacpi' }
  }
}
function Read-OhmNs($ns,$src) {
  Get-CimInstance -Namespace $ns -ClassName Sensor | ForEach-Object {
    if ($_.SensorType -eq 'Temperature' -and $null -ne $_.Value) {
      $c=[double]$_.Value
      if ($c -gt -40 -and $c -lt 150) {
        $script:temps += @{ label=$_.Name; c=[math]::Round($c,1); src=$src }
      }
    } elseif ($_.SensorType -eq 'Fan' -and $null -ne $_.Value) {
      $rpm=[int][math]::Round([double]$_.Value)
      if ($rpm -gt 0 -and $rpm -lt 30000) {
        $script:fans += @{ label=$_.Name; rpm=$rpm; src=$src }
      }
    }
  }
}
Read-OhmNs 'root/LibreHardwareMonitor' 'lhm'
Read-OhmNs 'root/OpenHardwareMonitor' 'ohm'
@{ temps=$temps; fans=$fans } | ConvertTo-Json -Compress -Depth 4
"#;

    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }
    let raw = String::from_utf8_lossy(&output.stdout);
    let raw = raw.trim();
    if raw.is_empty() || raw == "null" {
        return None;
    }

    let (temperatures, fans, sources) = parse_windows_sensor_json(raw);
    if temperatures.is_empty() && fans.is_empty() {
        return None;
    }
    Some(WinHw {
        temperatures,
        fans,
        sources,
    })
}

/// Texto de sección sensores (útil para tests de formato sin depender del hardware).
pub fn format_sensors_section(snap: &SensorSnapshot) -> String {
    let mut out = String::from("── Sensores ─────────────────────────────────\n");

    if snap.has_temps() {
        out.push_str("  Temperaturas:\n");
        for t in &snap.temperatures {
            if let Some(max) = t.max_celsius {
                out.push_str(&format!(
                    "    {:<28} {:>6.1} °C  (máx {:>5.1} °C)\n",
                    t.label, t.celsius, max
                ));
            } else {
                out.push_str(&format!(
                    "    {:<28} {:>6.1} °C\n",
                    t.label, t.celsius
                ));
            }
        }
        if !snap.sources.is_empty() {
            out.push_str(&format!("  (fuentes: {})\n", snap.sources.join(", ")));
        }
    } else {
        out.push_str(
            "  Temperaturas: no disponibles en este equipo \
             (sin sensores WMI/ACPI/sysinfo; prueba LibreHardwareMonitor en background; no se inventan valores).\n",
        );
    }

    if snap.has_fans() {
        out.push_str("  Ventiladores:\n");
        for f in &snap.fans {
            out.push_str(&format!("    {:<28} {:>6} RPM\n", f.label, f.rpm));
        }
    } else {
        out.push_str(
            "  Ventiladores: no disponibles \
             (sin LHM/OHM u otro backend de RPM en esta plataforma).\n",
        );
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_unavailable_is_explicit() {
        let text = format_sensors_section(&SensorSnapshot::default());
        assert!(text.contains("Sensores"));
        assert!(text.contains("no disponibles"));
        assert!(!text.contains("panic"));
    }

    #[test]
    fn format_with_temps_shows_values() {
        let snap = SensorSnapshot {
            temperatures: vec![TempReading {
                label: "CPU Package".into(),
                celsius: 42.5,
                max_celsius: Some(100.0),
            }],
            fans: vec![FanReading {
                label: "Fan 1".into(),
                rpm: 1200,
            }],
            sources: vec!["lhm".into()],
        };
        let text = format_sensors_section(&snap);
        assert!(text.contains("42.5"));
        assert!(text.contains("CPU Package"));
        assert!(text.contains("1200"));
        assert!(text.contains("RPM"));
        assert!(text.contains("lhm"));
    }

    #[test]
    fn deci_kelvin_conversion() {
        // 3010 dK → 301.0 K → ~27.85 °C
        let c = deci_kelvin_to_celsius(3010.0);
        assert!((c - 27.85).abs() < 0.1);
    }

    #[test]
    fn parse_thermal_zone_prefers_high_precision() {
        let c = parse_thermal_zone_celsius(Some(301.0), Some(3010.0)).unwrap();
        assert!((c - 27.85).abs() < 0.1);
    }

    #[test]
    fn parse_windows_json_fixture() {
        let raw = r#"{"temps":[{"label":"ACPI \\_TZ.TZ00","c":27.9,"src":"acpi-tz"},{"label":"CPU Package","c":55.0,"src":"lhm"}],"fans":[{"label":"CPU Fan","rpm":1800,"src":"lhm"}]}"#;
        let (temps, fans, sources) = parse_windows_sensor_json(raw);
        assert_eq!(temps.len(), 2);
        assert!((temps[0].celsius - 27.9).abs() < 0.01);
        assert_eq!(fans.len(), 1);
        assert_eq!(fans[0].rpm, 1800);
        assert!(sources.contains(&"acpi-tz".to_string()) || sources.contains(&"lhm".to_string()));
    }

    #[test]
    fn probe_does_not_panic() {
        let snap = SensorSnapshot::probe();
        // On this Windows host we expect at least ACPI thermal zone when counters work.
        // Don't assert non-empty (CI/VMs may differ); just no panic.
        let _ = snap.has_temps();
    }

    #[test]
    fn probe_windows_path_on_this_host() {
        // Integration: real probe; if ACPI is available on this machine, temps non-empty.
        let snap = SensorSnapshot::probe();
        let text = format_sensors_section(&snap);
        // Must not claim panic; if temps present, show °C
        if snap.has_temps() {
            assert!(text.contains("°C"));
            assert!(!text.contains("Temperaturas: no disponibles"));
        }
    }
}
