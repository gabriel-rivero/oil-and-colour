//! Regenerate `src/psp_menu_catalog.rs`'s catalog block from the transcribed PSP 7 menu tree.
//!
//! ```sh
//! cargo run -p photocraft-ui-egui --example psp_catalog -- [--check]
//! ```
//! Usually run through `cargo xtask psp-catalog`; `--check` fails when the file is stale.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use photocraft_ui_egui::psp_menu_catalog::{parse, render};

const BEGIN: &str = "// BEGIN GENERATED CATALOG";
const END: &str = "// END GENERATED CATALOG";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("psp-catalog: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let check = std::env::args().any(|arg| arg == "--check");
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.parent().and_then(Path::parent).ok_or("no repository root above the crate")?;
    let tree_path = root.join("docs/psp/menu-tree.psp7.md");
    let tree = fs::read_to_string(&tree_path).map_err(|e| format!("{}: {e}", tree_path.display()))?;
    let block = render(&parse(&tree)?);
    let catalog_path = manifest.join("src/psp_menu_catalog.rs");
    let source = fs::read_to_string(&catalog_path).map_err(|e| format!("{}: {e}", catalog_path.display()))?;
    let updated = replace_block(&source, &block)?;
    if updated == source {
        return Ok(());
    }
    if check {
        return Err(format!("{} is stale; run `cargo xtask psp-catalog`", display(&catalog_path)));
    }
    fs::write(&catalog_path, updated).map_err(|e| format!("{}: {e}", catalog_path.display()))?;
    println!("wrote {}", display(&catalog_path));
    Ok(())
}

/// Replaces the text between the marker lines, keeping both markers in place.
fn replace_block(source: &str, block: &str) -> Result<String, String> {
    let after_begin = source.find(BEGIN).ok_or("missing BEGIN GENERATED CATALOG")? + BEGIN.len();
    let body_start = source[after_begin..].find('\n').map(|i| after_begin + i + 1).ok_or("BEGIN marker has no line end")?;
    let body_end = source[body_start..].find(END).map(|i| body_start + i).ok_or("missing END GENERATED CATALOG")?;
    let mut out = String::with_capacity(source.len() + block.len());
    out.push_str(&source[..body_start]);
    out.push_str(block);
    out.push_str(&source[body_end..]);
    Ok(out)
}

fn display(path: &Path) -> String {
    PathBuf::from(path).display().to_string()
}
