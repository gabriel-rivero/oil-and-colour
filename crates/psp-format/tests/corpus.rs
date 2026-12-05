//! Corpus smoke test: parse every real `.psp` file under `corpus/psp7`, when it exists.
//!
//! These are the sample documents shipped with Paint Shop Pro 7.04, extracted from the reference
//! guest's disk image (see `docs/psp/HANDOVER.md` section 4). They are copyright Jasc/Corel, live
//! only in the gitignored `corpus/` directory, and are never committed or redistributed.
//!
//! The test skips when the corpus is absent, so a clean checkout stays green. It is the first test
//! that runs the parser against files a real PSP wrote, rather than synthetic fixtures.

use std::path::{Path, PathBuf};

use psp_format::{BlockKind, GeneralImageAttributes, decode_alpha_channels, decode_composite, decode_layers, decode_selection, parse};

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

#[test]
fn real_psp7_files_decode_pixels() {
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
        let first = file.blocks().first().unwrap_or_else(|| panic!("{}: no blocks", path.display()));
        let attributes = GeneralImageAttributes::parse(first, file.version()).unwrap_or_else(|error| panic!("{}: attributes: {error}", path.display()));
        let (width, height) = attributes.dimensions().unwrap_or_else(|| panic!("{}: dimensions", path.display()));

        let composite = decode_composite(&file).unwrap_or_else(|error| panic!("{}: composite: {error}", path.display()));
        let composite = composite.unwrap_or_else(|| panic!("{}: a multi-layer document must store a composite", path.display()));
        assert_eq!((composite.width, composite.height), (width, height), "{}: composite size", path.display());
        assert_eq!(composite.rgba.len(), (width as usize) * (height as usize) * 4, "{}: composite bytes", path.display());
        assert!(composite.rgba.iter().any(|&v| v != 0), "{}: composite is not blank", path.display());

        let layers = decode_layers(&file).unwrap_or_else(|error| panic!("{}: layers: {error}", path.display()));
        assert_eq!(layers.len(), usize::from(attributes.layer_count), "{}: layer count", path.display());
        for layer in &layers {
            let Some(rgba) = &layer.rgba else { continue };
            let (w, h) = layer.dimensions().unwrap_or_else(|| panic!("{}: layer {} dimensions", path.display(), layer.name));
            assert_eq!(rgba.len(), (w as usize) * (h as usize) * 4, "{}: layer {} bytes", path.display(), layer.name);
            assert!(!layer.name.is_empty(), "{}: every stored layer has a name", path.display());
        }

        let channels = decode_alpha_channels(&file).unwrap_or_else(|error| panic!("{}: alpha channels: {error}", path.display()));
        for channel in &channels {
            let area = (channel.rect.width().max(0) as usize).saturating_mul(channel.rect.height().max(0) as usize);
            assert_eq!(channel.samples.len(), area, "{}: alpha channel {} bytes", path.display(), channel.name);
        }
        let selection = decode_selection(&file).unwrap_or_else(|error| panic!("{}: selection: {error}", path.display()));
        if let Some(selection) = selection {
            let area = (selection.rect.width().max(0) as usize).saturating_mul(selection.rect.height().max(0) as usize);
            assert_eq!(selection.samples.len(), area, "{}: selection bytes", path.display());
        }
    }
}
