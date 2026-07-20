//! GPU best-effort: nvidia-smi si existe; si no, mensaje honesto.

use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
pub struct GpuReading {
    pub name: String,
    pub utilization_percent: Option<f32>,
    pub memory_used_mib: Option<u64>,
    pub memory_total_mib: Option<u64>,
    pub temperature_c: Option<f32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GpuSnapshot {
    pub devices: Vec<GpuReading>,
    /// Origen de los datos, o razón de no disponibilidad.
    pub note: String,
}

impl GpuSnapshot {
    pub fn probe() -> Self {
        match probe_nvidia_smi() {
            Ok(devices) if !devices.is_empty() => Self {
                devices,
                note: "nvidia-smi".into(),
            },
            Ok(_) => Self {
                devices: Vec::new(),
                note: "nvidia-smi no reportó GPUs".into(),
            },
            Err(reason) => Self {
                devices: Vec::new(),
                note: reason,
            },
        }
    }

    pub fn available(&self) -> bool {
        !self.devices.is_empty()
    }
}

fn probe_nvidia_smi() -> Result<Vec<GpuReading>, String> {
    let output = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,utilization.gpu,memory.used,memory.total,temperature.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "GPU: no disponible (nvidia-smi no encontrado; solo NVIDIA vía nvidia-smi en este build)".into()
            } else {
                format!("GPU: no disponible (error al ejecutar nvidia-smi: {e})")
            }
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "GPU: no disponible (nvidia-smi falló: {})",
            stderr.trim().chars().take(120).collect::<String>()
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut devices = Vec::new();
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        if parts.is_empty() {
            continue;
        }
        let name = parts[0].to_string();
        let utilization_percent = parts.get(1).and_then(|s| s.parse().ok());
        let memory_used_mib = parts.get(2).and_then(|s| s.parse().ok());
        let memory_total_mib = parts.get(3).and_then(|s| s.parse().ok());
        let temperature_c = parts.get(4).and_then(|s| s.parse().ok());
        devices.push(GpuReading {
            name,
            utilization_percent,
            memory_used_mib,
            memory_total_mib,
            temperature_c,
        });
    }
    Ok(devices)
}

/// Texto de sección GPU (testeable sin hardware).
pub fn format_gpu_section(snap: &GpuSnapshot) -> String {
    let mut out = String::from("── GPU ──────────────────────────────────────\n");
    if snap.available() {
        for (i, g) in snap.devices.iter().enumerate() {
            out.push_str(&format!("  GPU{i}  {}\n", g.name));
            if let Some(u) = g.utilization_percent {
                out.push_str(&format!("        Uso     {u:.0}%\n"));
            }
            match (g.memory_used_mib, g.memory_total_mib) {
                (Some(u), Some(t)) => {
                    out.push_str(&format!("        VRAM    {u} / {t} MiB\n"));
                }
                _ => {}
            }
            if let Some(t) = g.temperature_c {
                out.push_str(&format!("        Temp    {t:.0} °C\n"));
            }
        }
        out.push_str(&format!("  (fuente: {})\n", snap.note));
    } else {
        out.push_str(&format!("  {}\n", snap.note));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_unavailable_is_explicit() {
        let snap = GpuSnapshot {
            devices: Vec::new(),
            note: "GPU: no disponible (nvidia-smi no encontrado; solo NVIDIA vía nvidia-smi en este build)"
                .into(),
        };
        let text = format_gpu_section(&snap);
        assert!(text.contains("GPU"));
        assert!(text.contains("no disponible"));
    }

    #[test]
    fn format_with_device() {
        let snap = GpuSnapshot {
            devices: vec![GpuReading {
                name: "Test GPU".into(),
                utilization_percent: Some(55.0),
                memory_used_mib: Some(1024),
                memory_total_mib: Some(8192),
                temperature_c: Some(62.0),
            }],
            note: "nvidia-smi".into(),
        };
        let text = format_gpu_section(&snap);
        assert!(text.contains("Test GPU"));
        assert!(text.contains("55"));
        assert!(text.contains("1024"));
        assert!(text.contains("62"));
    }

    #[test]
    fn probe_does_not_panic() {
        let _ = GpuSnapshot::probe();
    }
}
