//! Corpus smoke test: parse every real `.psp` file under `corpus/psp7`, when it exists.
//!
//! These are the sample documents shipped with Paint Shop Pro 7.04, extracted from the reference
//! guest's disk image (see `docs/psp/HANDOVER.md` section 4). They are copyright Jasc/Corel, live
//! only in the gitignored `corpus/` directory, and are never committed or redistributed.
//!
//! The test skips when the corpus is absent, so a clean checkout stays green. It is the first test
//! that runs the parser against files a real PSP wrote, rather than synthetic fixtures.

use std::path::{Path, PathBuf};

use psp_format::{BlockKind, GeneralImageAttributes, parse};

fn collect(dir: &Path, found: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => panic!("read_dir {}: {error}", dir.display()),
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => panic!("read_dir entry in {}: {error}", dir.display()),
        };
        let path = entry.path();
        if path.is_dir() {
            collect(&path, found);
        } else if path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("psp")) {
            found.push(path);
        }
    }
}

#[test]
fn real_psp7_files_parse() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/psp7");
    if !root.is_dir() {
        eprintln!("skipping: {} is absent; extract the corpus per docs/psp/HANDOVER.md", root.display());
        return;
    }

    let mut files = Vec::new();
    collect(&root, &mut files);
    assert!(files.len() >= 12, "expected at least the 12 PSP 7.04 samples, found {} in {}", files.len(), root.display());

    for path in &files {
        let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        let file = parse(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()));

        assert_eq!(file.version().major, 5, "{}: the shipped samples are format 5.0 (PSP 7)", path.display());

        let first = file.blocks().first().unwrap_or_else(|| panic!("{}: no blocks", path.display()));
        assert_eq!(first.kind, BlockKind::ImageAttributes, "{}: the general image attributes block must come first", path.display());

        let attributes = GeneralImageAttributes::parse(first, file.version()).unwrap_or_else(|error| panic!("{}: attributes: {error}", path.display()));
        assert!(attributes.width > 0 && attributes.height > 0, "{}: {}x{}", path.display(), attributes.width, attributes.height);
        assert!(attributes.layer_count >= 1, "{}: layer_count {}", path.display(), attributes.layer_count);

        assert!(file.blocks().iter().any(|block| block.kind == BlockKind::LayerBank), "{}: no layer bank", path.display());
        assert!(
            attributes.active_layer < i32::from(attributes.layer_count),
            "{}: active layer {} outside {} layer(s)",
            path.display(),
            attributes.active_layer,
            attributes.layer_count
        );
    }
}
