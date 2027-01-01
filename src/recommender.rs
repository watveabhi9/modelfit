use crate::hardware::HardwareProfile;
use crate::mode::Mode;

pub struct Recommendation {
    pub model_tier: &'static str,
    pub quantization: &'static str,
    pub threads: usize,
    pub gpu_layers_note: &'static str,
    pub context_size: usize,
}

pub fn recommend(hw: &HardwareProfile) -> Recommendation {
    // Keep V1 rule: VRAM if >= 4 GB, else ~65% of available RAM
    let effective_gb = match hw.vram_gb {
        Some(vram) if vram >= 4.0 => vram,
        _ => hw.available_ram_gb * 0.65,
    };

    let (model_tier, quantization, context_size) = if effective_gb >= 12.0 {
        ("14B class (e.g., qwen2.5-coder:14b)", "Q4_K_M / Q5_K_M", 8192)
    } else if effective_gb >= 6.0 {
        ("7B-8B class (e.g., llama3.1:8b)", "Q4_K_M", 4096)
    } else if effective_gb >= 3.0 {
        ("3B class (e.g., llama3.2:3b)", "Q4_K_M", 4096)
    } else {
        ("1.5B class (e.g., qwen2.5-coder:1.5b)", "Q4_K_M / Q4_0", 2048)
    };

    let gpu_layers_note = match hw.vram_gb {
        Some(vram) if vram >= 4.0 => "Use full GPU offload (-ngl 99 in llama.cpp)",
        Some(_) => "Low VRAM: use partial offload or CPU-only",
        None => "No NVIDIA GPU detected: CPU-only mode",
    };

    Recommendation {
        model_tier,
        quantization,
        threads: hw.physical_cores,
        gpu_layers_note,
        context_size,
    }
}

pub fn print_mode_report(mode: Mode, hw: &HardwareProfile, rec: &Recommendation) {
    match mode {
        Mode::Novice => {
            println!("\n[NOVICE MODE - Simple Setup]");
            println!("  Starter model:  {} ({})", rec.model_tier, rec.quantization);
            println!("  Keep context:   ~{} tokens for everyday chats", rec.context_size);
            println!("  Quick habit:    Plug into AC power & close heavy browser tabs");
            if hw.available_ram_gb < 4.0 {
                println!("  Heads-up:       Low free RAM ({:.1} GB) - expect slower responses", hw.available_ram_gb);
            }
        }
        Mode::Pro => {
            println!("\n[PRO MODE - Runtime & Memory Flags]");
            println!("  llama.cpp:      -t {} -c {} ({})", rec.threads, rec.context_size, rec.gpu_layers_note);
            println!("  Ollama env:     OLLAMA_FLASH_ATTENTION=1 OLLAMA_KV_CACHE_TYPE=q8_0");
            println!("  VRAM check:     {:.1} GB free RAM available for spillover/KV cache", hw.available_ram_gb);
            println!("  Tip:            Enable flash attention before using quantized KV caches");
        }
        Mode::All => {
            print_mode_report(Mode::Novice, hw, rec);
            print_mode_report(Mode::Pro, hw, rec);
        }
    }
}
