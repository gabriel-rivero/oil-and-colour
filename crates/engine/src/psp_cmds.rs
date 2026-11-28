//! Stub commands for the PSP 7 menu catalog: rows PSP has and PhotoCraft has not implemented yet.
//!
//! The ids and labels come from `crates/ui-egui/src/psp_menu_catalog.rs` (generated from
//! `docs/psp/menu-tree.psp7.md`). Every stub resolves, so menus and the control channel can name
//! it, and its run returns "not implemented yet" instead of "unknown command".
//!
//! `cargo xtask psp-catalog` rewrites the block between the markers below.

use serde_json::Value;

use crate::commands::{CommandSpec, always};
use crate::{EngineError, Result, Session};

fn unsupported(_: &mut Session, _: &Value) -> Result<Value> {
    Err(EngineError::Other("this Paint Shop Pro command is not implemented yet".into()))
}

// BEGIN GENERATED PSP STUBS
#[rustfmt::skip]
static STUBS: &[(&str, &str, &[&str], Option<&str>)] = &[
    ("psp.file.browse", "Browse...", &["File"], None),
    ("psp.file.delete", "Delete", &["File"], None),
    ("psp.file.send", "Send...", &["File"], None),
    ("psp.file.page-setup", "Page Setup...", &["File"], None),
    ("psp.file.print-preview", "Print Preview", &["File"], None),
    ("psp.file.print-multiple-images", "Print Multiple Images...", &["File"], None),
    ("psp.file.batch-conversion", "Batch Conversion...", &["File"], None),
    ("psp.edit.repeat", "Repeat", &["Edit"], None),
    ("psp.edit.command-history", "Command History...", &["Edit"], None),
    ("psp.edit.copy-merged", "Copy Merged", &["Edit"], None),
    ("psp.edit.update-back-to-animation-shop", "Update Back to Animation Shop", &["Edit"], None),
    ("psp.view.full-screen-edit", "Full Screen Edit", &["View"], None),
    ("psp.view.full-screen-preview", "Full Screen Preview", &["View"], None),
    ("psp.view.normal-viewing-1-1", "Normal Viewing (1:1)", &["View"], None),
    ("psp.view.preview-in-web-browser", "Preview In Web Browser...", &["View"], None),
    ("psp.view.change-grid-and-guide-properties", "Change Grid and Guide Properties...", &["View"], None),
    ("psp.view.snap-to-grid", "Snap To Grid", &["View"], None),
    ("psp.view.snap-to-guides", "Snap To Guides", &["View"], None),
    ("psp.view.toolbars", "ToolBars...", &["View"], None),
    ("psp.image.rotate", "Rotate...", &["Image"], None),
    ("psp.image.image-information", "Image Information...", &["Image"], None),
    ("psp.image.arithmetic", "Arithmetic...", &["Image"], None),
    ("psp.image.add-borders", "Add Borders...", &["Image"], None),
    ("psp.image.picture-frame", "Picture Frame...", &["Image"], None),
    ("psp.effects.effect-browser", "Effect Browser...", &["Effects"], None),
    ("psp.effects.user-defined", "User Defined...", &["Effects"], None),
    ("psp.effects.use-last-plug-in-again", "Use last plug-in again", &["Effects"], None),
    ("psp.colors.colorize", "Colorize...", &["Colors"], None),
    ("psp.colors.grey-scale", "Grey Scale", &["Colors"], None),
    ("psp.colors.negative-image", "Negative Image", &["Colors"], None),
    ("psp.colors.posterize", "Posterize...", &["Colors"], None),
    ("psp.colors.solarize", "Solarize...", &["Colors"], None),
    ("psp.colors.edit-palette", "Edit Palette...", &["Colors"], None),
    ("psp.colors.load-palette", "Load Palette...", &["Colors"], None),
    ("psp.colors.save-palette", "Save Palette...", &["Colors"], None),
    ("psp.colors.set-palette-transparency", "Set Palette Transparency...", &["Colors"], None),
    ("psp.colors.view-palette-transparency", "View Palette Transparency", &["Colors"], None),
    ("psp.colors.count-colors-used", "Count Colors Used", &["Colors"], None),
    ("psp.layers.new-raster-layer", "New Raster Layer...", &["Layers"], None),
    ("psp.layers.new-vector-layer", "New Vector Layer...", &["Layers"], None),
    ("psp.layers.duplicate", "Duplicate", &["Layers"], None),
    ("psp.layers.delete", "Delete", &["Layers"], None),
    ("psp.layers.properties", "Properties...", &["Layers"], None),
    ("psp.layers.convert-to-raster-layer", "Convert to Raster Layer", &["Layers"], None),
    ("psp.layers.promote-to-layer", "Promote to Layer", &["Layers"], None),
    ("psp.objects.group", "Group", &["Objects"], None),
    ("psp.objects.ungroup", "UnGroup", &["Objects"], None),
    ("psp.objects.fit-text-to-path", "Fit Text to Path", &["Objects"], None),
    ("psp.selections.from-mask", "From Mask", &["Selections"], None),
    ("psp.selections.from-vector-object", "From Vector Object", &["Selections"], None),
    ("psp.selections.hide-marquee", "Hide Marquee", &["Selections"], None),
    ("psp.selections.convert-to-seamless-pattern", "Convert to Seamless Pattern", &["Selections"], None),
    ("psp.selections.promote-to-layer", "Promote To Layer", &["Selections"], None),
    ("psp.selections.load-from-disk", "Load From Disk...", &["Selections"], None),
    ("psp.selections.load-from-alpha-channel", "Load From Alpha Channel...", &["Selections"], None),
    ("psp.selections.save-to-disk", "Save To Disk...", &["Selections"], None),
    ("psp.selections.save-to-alpha-channel", "Save To Alpha Channel...", &["Selections"], None),
    ("psp.selections.float", "Float", &["Selections"], None),
    ("psp.selections.defloat", "Defloat", &["Selections"], None),
    ("psp.masks.delete", "Delete", &["Masks"], None),
    ("psp.masks.invert", "Invert", &["Masks"], None),
    ("psp.masks.edit", "Edit", &["Masks"], None),
    ("psp.masks.view-mask", "View Mask", &["Masks"], None),
    ("psp.masks.load-from-disk", "Load From Disk...", &["Masks"], None),
    ("psp.masks.load-from-alpha-channel", "Load From Alpha Channel...", &["Masks"], None),
    ("psp.masks.save-to-disk", "Save To Disk...", &["Masks"], None),
    ("psp.masks.save-to-alpha-channel", "Save To Alpha Channel...", &["Masks"], None),
    ("psp.window.cascade", "Cascade", &["Window"], None),
    ("psp.window.tile-horizontally", "Tile Horizontally", &["Window"], None),
    ("psp.window.tile-vertically", "Tile Vertically", &["Window"], None),
    ("psp.window.fit-to-image", "Fit to Image", &["Window"], None),
    ("psp.help.tip-of-the-day", "Tip of the Day...", &["Help"], None),
    ("psp.help.context-help", "Context Help...", &["Help"], None),
    ("psp.help.help-topics", "Help Topics...", &["Help"], None),
    ("psp.help.product-tour", "Product Tour", &["Help"], None),
    ("psp.help.tutorials", "Tutorials", &["Help"], None),
];
// END GENERATED PSP STUBS

pub fn specs() -> Vec<CommandSpec> {
    STUBS
        .iter()
        .map(|&(id, label, menu, shortcut)| CommandSpec { id, label, menu, shortcut, params: "{}", enabled: always, run: unsupported, journal: false })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_stub_resolves_and_reports_unsupported() {
        let specs = specs();
        let first = specs.first().expect("the catalog has PSP stubs");
        assert!(first.id.starts_with("psp."), "{}", first.id);
        let mut session = Session::new();
        let err = session.execute(first.id, json!({})).expect_err("a stub does not run");
        assert!(err.to_string().contains("not implemented"), "{err}");
    }
}
