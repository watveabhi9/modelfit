use std::process::Command;
use sysinfo::System;

#[derive(Debug)]
pub struct HardwareProfile {
    pub cpu_brand: String,
    pub physical_cores: usize,
    pub total_ram_gb: f64,
    pub available_ram_gb: f64,
    pub gpu_name: Option<String>,
    pub vram_gb: Option<f64>,
}

pub fn detect_hardware() -> HardwareProfile {
    let mut sys = System::new_all().expect("Failed to initialize system information");
    sys.refresh_all();

    let cpu_brand = sys
        .cpus()
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_else(|| "Unknown CPU".to_string());

    let physical_cores = System::physical_core_count().unwrap_or(1);
    let total_ram_gb = sys.total_memory() as f64 / (1024.0 * 1024.0 * 1024.0);
    let available_ram_gb = sys.available_memory() as f64 / (1024.0 * 1024.0 * 1024.0);

    let (gpu_name, vram_gb) = detect_nvidia_gpu();

    HardwareProfile {
        cpu_brand,
        physical_cores,
        total_ram_gb,
        available_ram_gb,
        gpu_name,
        vram_gb,
    }
}

fn detect_nvidia_gpu() -> (Option<String>, Option<f64>) {
    let output = Command::new("nvidia-smi")
        .args(["--query-gpu=name,memory.total", "--format=csv,noheader,nounits"])
        .output();

    if let Ok(out) = output {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = text.lines().next() {
                let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                if parts.len() == 2 {
                    let vram_mb: f64 = parts[1].parse().unwrap_or(0.0);
                    return (Some(parts[0].to_string()), Some(vram_mb / 1024.0));
                }
            }
        }
    }
    (None, None)
}
