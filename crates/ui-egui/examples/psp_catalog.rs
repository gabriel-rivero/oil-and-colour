//! Regenerate `src/psp_menu_catalog.rs` and the engine's `psp_cmds.rs` stub table from the
//! transcribed PSP 7 menu tree.
//!
//! ```sh
//! cargo run -p photocraft-ui-egui --example psp_catalog -- [--check]
//! ```
//! Usually run through `cargo xtask psp-catalog`; `--check` fails when either file is stale.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use photocraft_ui_egui::psp_menu_catalog::{Entry, PspKind, parse, render};

const CATALOG_BEGIN: &str = "// BEGIN GENERATED CATALOG";
const CATALOG_END: &str = "// END GENERATED CATALOG";
const STUBS_BEGIN: &str = "// BEGIN GENERATED PSP STUBS";
const STUBS_END: &str = "// END GENERATED PSP STUBS";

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
    let entries = parse(&tree)?;

    let targets = [
        (manifest.join("src/psp_menu_catalog.rs"), render(&entries), CATALOG_BEGIN, CATALOG_END),
        (root.join("crates/engine/src/psp_cmds.rs"), render_stubs(&entries), STUBS_BEGIN, STUBS_END),
    ];
    let mut stale = Vec::new();
    for (path, block, begin, end) in targets {
        let source = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let updated = replace_block(&source, &block, begin, end)?;
        if updated == source {
            continue;
        }
        if check {
            stale.push(display(&path));
            continue;
        }
        fs::write(&path, updated).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("wrote {}", display(&path));
    }
    if stale.is_empty() { Ok(()) } else { Err(format!("{} stale; run `cargo xtask psp-catalog`", stale.join(", "))) }
}

/// The engine stubs for action, checkbox and radio rows that have no exact command yet.
fn render_stubs(entries: &[Entry]) -> String {
    let mut out = String::from("#[rustfmt::skip]\nstatic STUBS: &[(&str, &str, &[&str], Option<&str>)] = &[\n");
    for e in entries {
        if !e.id.starts_with("psp.") || !matches!(e.kind, PspKind::Action | PspKind::Checkbox | PspKind::Radio) {
            continue;
        }
        out.push_str(&format!("    ({:?}, {:?}, &[{:?}], None),\n", e.id, e.label, e.menu));
    }
    out.push_str("];\n");
    out
}

/// Replaces the text between the marker lines, keeping both markers in place.
fn replace_block(source: &str, block: &str, begin: &str, end: &str) -> Result<String, String> {
    let after_begin = source.find(begin).ok_or_else(|| format!("missing `{begin}`"))? + begin.len();
    let body_start = source[after_begin..].find('\n').map(|i| after_begin + i + 1).ok_or("marker has no line end")?;
    let body_end = source[body_start..].find(end).map(|i| body_start + i).ok_or_else(|| format!("missing `{end}`"))?;
    let mut out = String::with_capacity(source.len() + block.len());
    out.push_str(&source[..body_start]);
    out.push_str(block);
    out.push_str(&source[body_end..]);
    Ok(out)
}

fn display(path: &Path) -> String {
    path.display().to_string()
}
