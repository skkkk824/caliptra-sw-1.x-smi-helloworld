// Licensed under the Apache-2.0 license

//! Host binary: ELF → `elf2rom` → `caliptra_hw_model`, wait for UART `hello_world`.

use std::path::{Path, PathBuf};

use caliptra_hw_model::{BootParams, DefaultHwModel, HwModel, InitParams};

fn default_elf_path() -> PathBuf {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let smi_root = manifest_dir.parent().expect("smi_helloworld/host");
    let _repo_root = smi_root.parent().expect("repo root");
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| smi_root.join("target"));
    target_dir.join("riscv32imc-unknown-none-elf/firmware/smi-helloworld-fw")
}

fn main() {
    let elf_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_elf_path);

    let elf_bytes = std::fs::read(&elf_path).unwrap_or_else(|e| {
        eprintln!(
            "Failed to read ELF at {}: {e}\n\
             Build the firmware first:\n\
               cd smi_helloworld && cargo build -p smi-helloworld-fw \\\n\
                 --target riscv32imc-unknown-none-elf --profile firmware",
            elf_path.display()
        );
        std::process::exit(1);
    });

    let rom = caliptra_builder::elf2rom(&elf_bytes).expect("elf2rom");
    let mut model = DefaultHwModel::new(
        InitParams {
            rom: &rom,
            ..Default::default()
        },
        BootParams::default(),
    )
    .expect("hw_model::new");

    model
        .step_until_output_contains("hello_world\n")
        .expect("expected UART output hello_world");
    println!("OK: saw hello_world on simulated UART.");
}
