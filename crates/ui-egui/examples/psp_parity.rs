//! Print PSP menu parity and optionally write the Markdown report.
//!
//! ```sh
//! cargo run -p photocraft-ui-egui --example psp_parity -- [--write docs/psp-parity-checklist.md | --check docs/psp-parity-checklist.md]
//! ```
//! Usually run through `cargo xtask psp-parity`.

use std::fs;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let parity = photocraft_ui_egui::psp_parity::compute();
    println!(
        "PSP 7 menu parity: {} / {} wired ({:.1}%), {} stubs, {} unregistered",
        parity.live,
        parity.total,
        parity.percent(),
        parity.stub,
        parity.unregistered
    );
    for menu in &parity.menus {
        println!("  {:<10} {:>3} / {:<3} wired, {:>3} stubs", menu.menu, menu.live, menu.total, menu.stub);
    }
    for flag in ["--write", "--check"] {
        let Some(i) = args.iter().position(|a| a == flag) else { continue };
        let Some(path) = args.get(i + 1) else {
            eprintln!("psp-parity: {flag} needs a path");
            return ExitCode::FAILURE;
        };
        let markdown = parity.to_markdown();
        if flag == "--check" {
            match fs::read_to_string(path) {
                Ok(current) if current == markdown => {}
                Ok(_) => {
                    eprintln!("psp-parity: {path} is stale; run `cargo xtask psp-parity`");
                    return ExitCode::FAILURE;
                }
                Err(e) => {
                    eprintln!("psp-parity: {path}: {e}");
                    return ExitCode::FAILURE;
                }
            }
        } else if let Err(e) = fs::write(path, &markdown) {
            eprintln!("psp-parity: {path}: {e}");
            return ExitCode::FAILURE;
        } else {
            println!("wrote {path}");
        }
    }
    ExitCode::SUCCESS
}
