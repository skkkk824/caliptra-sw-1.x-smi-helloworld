// Licensed under the Apache-2.0 license

use std::path::Path;

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let rom_ld = Path::new(&manifest_dir)
        .join("../../test-harness/scripts/rom.ld");
    println!("cargo:rerun-if-changed={}", rom_ld.display());
    let rom_ld = rom_ld.canonicalize().unwrap_or_else(|_| {
        panic!(
            "rom.ld not found at {} (expected repo test-harness/scripts/rom.ld)",
            rom_ld.display()
        )
    });
    println!("cargo:rustc-link-arg=-T{}", rom_ld.display());
}
