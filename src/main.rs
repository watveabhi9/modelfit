mod hardware;
mod mode;
mod modelfile;
mod recommender;

fn main() {
    let selected_mode = mode::parse_mode_from_args();
    let hw = hardware::detect_hardware();
    let rec = recommender::recommend(&hw);

    println!("=== Shantadurga Hardware Tuner (Mode: {:?}) ===", selected_mode);
    println!("CPU:            {} ({} physical cores)", hw.cpu_brand, hw.physical_cores);
    println!("RAM:            {:.1} GB total / {:.1} GB available", hw.total_ram_gb, hw.available_ram_gb);

    match (&hw.gpu_name, hw.vram_gb) {
        (Some(name), Some(vram)) => println!("GPU:            {} ({:.1} GB VRAM)", name, vram),
        _ => println!("GPU:            None / Integrated"),
    }

    recommender::print_mode_report(selected_mode, &hw, &rec);

    match modelfile::write_modelfile("Modelfile", &hw, &rec) {
        Ok(()) => println!("\n[MODELFILE]     Wrote ./Modelfile (run: ollama create shantadurga-tuned -f Modelfile)"),
        Err(err) => eprintln!("\n[MODELFILE]     Failed to write Modelfile: {}", err),
    }
}
