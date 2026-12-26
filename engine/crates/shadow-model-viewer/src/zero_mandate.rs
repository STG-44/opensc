//! Standalone campaign. The OpenSC front end and media player are not linked.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

include!("map_modules.rs");

fn main() {
    if let Err(error) = training::run() {
        eprintln!("Zero Mandate: {error}");
        std::process::exit(1);
    }
}
