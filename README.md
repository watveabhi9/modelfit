# modelfit

Hardware-aware Rust CLI that inspects CPU, RAM, and GPU specs, prints Novice/Pro tuning guidance, and writes an Ollama Modelfile.

## Quick Run

    cargo run -- novice
    cargo run -- pro
    cargo run -- all

## Apply Generated Modelfile

    ollama create modelfit-tuned -f ./Modelfile
    ollama run modelfit-tuned


## Reference Validation
Tested on an Intel Core i5-8300H with a 4 GB GTX 1050 (num_ctx 4096, num_thread 4, num_gpu 35), achieving 100% GPU execution at ~28 tokens/s with llama3.2:3b.
