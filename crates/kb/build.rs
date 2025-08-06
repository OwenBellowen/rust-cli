//! Build script for kb CLI.
//! TODO: generate shell completions and man pages.
//! For now, this is a no-op so builds are fast and deterministic.

fn main() {
    // Placeholder: detect OUT_DIR, emit cargo:rerun-if-changed for future templates.
    println!("cargo:rerun-if-changed=build.rs");
    // Future:
    // - Use clap_complete to generate completions into OUT_DIR
    // - Optionally generate a man page using clap_mangen
}