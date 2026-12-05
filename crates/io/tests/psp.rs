//! Real Paint Shop Pro files open through `photocraft-io`, when the corpus is present.
//!
//! `corpus/psp7/` holds the twelve sample images shipped with Paint Shop Pro 7.04, extracted
//! from the reference guest's disk image (see `docs/psp/HANDOVER.md`). They are copyright
//! Jasc/Corel, live only in the gitignored `corpus/` directory, and are never committed. The
//! test skips when the directory is absent, so a clean checkout stays green.

use std::path::{Path, PathBuf};

use photocraft_io::import;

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
fn real_psp7_files_open_as_documents() {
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
        let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let imported = import(&name, &bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let document = imported.document;

        assert!(document.size.width > 0 && document.size.height > 0, "{}: empty document", path.display());
        assert!(!document.layers.is_empty(), "{}: no layers imported", path.display());
        assert!(imported.source_read_only, "{}: a .psp source is import-only until the writer exists", path.display());
        for layer in &document.layers {
            assert!(!layer.name.is_empty(), "{}: layer without a name", path.display());
            assert!(layer.surface().is_some(), "{}: layer \"{}\" has no pixels", path.display(), layer.name);
        }
    }
}

#[test]
fn landscape_with_tree_keeps_its_alpha_channels() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/psp7/Archivos de programa/Jasc Software Inc/Paint Shop Pro 7/Images/Landscape with Tree.psp");
    if !path.is_file() {
        eprintln!("skipping: {} is absent", path.display());
        return;
    }
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    let imported = import("Landscape with Tree.psp", &bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    assert_eq!(imported.document.channels.len(), 8);
    assert_eq!(imported.document.channels[0].name, "Transparency");
    assert_eq!(imported.document.channels[7].name, "Alpha Channel 4");
}

#[test]
fn collage_psp_keeps_its_raster_layers() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/psp7/Archivos de programa/Jasc Software Inc/Paint Shop Pro 7/Images/Collage.psp");
    if !path.is_file() {
        eprintln!("skipping: {} is absent", path.display());
        return;
    }
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    let imported = import("Collage.psp", &bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    assert_eq!(imported.document.size.width, 461);
    assert_eq!(imported.document.size.height, 692);
    // Eight bitmap layers and one adjustment layer; the adjustment is skipped with a warning.
    assert_eq!(imported.document.layers.len(), 8);
    assert!(imported.warnings.iter().any(|warning| warning.contains("adjustment")), "{:?}", imported.warnings);
    // The bank stores the bottom layer first.
    assert_eq!(imported.document.layers[0].name, "Vine");
    assert!(imported.document.layers[0].visible);
    assert_eq!(imported.document.layers[7].name, "Shadow");
    // Water drops is a Hard Light drop at 100 % opacity.
    assert_eq!(imported.document.layers[6].name, "Water drops");
    assert_eq!(imported.document.layers[6].blend, photocraft_color::BlendMode::HardLight);
}
