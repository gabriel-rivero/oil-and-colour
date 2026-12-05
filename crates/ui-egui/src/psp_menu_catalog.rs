//! The Paint Shop Pro 7.04 menu catalog: every item of every menu, in order.
//!
//! Transcribed from the real application's menus (`docs/psp/menu-tree.psp7.md`, captured in the
//! Windows XP reference guest). Labels, shortcuts, kinds, separators and the greyed state of the
//! capture are facts read off those screenshots.
//!
//! `id` names the command the item will run. Items whose behaviour already exists in the engine or
//! the shell use its id (`file.save`); the rest carry a `psp.<menu>.<item>` stub so the shell can
//! render them disabled with a reason until they are implemented (M1 in `docs/psp/roadmap.md`).
//! The test at the bottom re-reads the transcription and fails when the two disagree, so this file
//! cannot drift from the observed menu tree.

/// What an item is, as the capture shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A plain menu entry.
    Action,
    /// A checked/unchecked toggle.
    Checkbox,
    /// One of a set of radio entries.
    Radio,
    /// An entry that opens a flyout.
    Submenu,
    /// A divider line.
    Separator,
    /// One of the open documents the Window menu lists at its end.
    WindowEntry,
}

/// One row of one menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    /// Top-level menu label, exactly as PSP prints it.
    pub menu: &'static str,
    /// Position in the menu, separators included, as the transcription numbers them.
    pub number: u16,
    /// Label as printed, without accelerator underlines; `"---"` for a separator.
    pub label: &'static str,
    /// Shortcut text as PSP prints it (`Shift+Ctrl+...`), when the item has one.
    pub shortcut: Option<&'static str>,
    /// Item kind.
    pub kind: Kind,
    /// Greyed in the transcribed capture.
    pub disabled: bool,
    /// Engine or shell command to run, or a `psp.` stub id.
    pub id: &'static str,
}

/// Every menu item, in menu and screen order.
pub static CATALOG: &[Item] = &[
    Item { menu: "File", number: 1, label: "New...", shortcut: Some("Ctrl+N"), kind: Kind::Action, disabled: false, id: "file.new" },
    Item { menu: "File", number: 2, label: "Open...", shortcut: Some("Ctrl+O"), kind: Kind::Action, disabled: false, id: "file.open" },
    Item { menu: "File", number: 3, label: "Browse...", shortcut: Some("Ctrl+B"), kind: Kind::Action, disabled: false, id: "psp.file.browse" },
    Item { menu: "File", number: 4, label: "Close", shortcut: None, kind: Kind::Action, disabled: false, id: "file.close" },
    Item { menu: "File", number: 5, label: "Revert...", shortcut: None, kind: Kind::Action, disabled: true, id: "file.revert" },
    Item { menu: "File", number: 6, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.file.item" },
    Item { menu: "File", number: 7, label: "Save", shortcut: Some("Ctrl+S"), kind: Kind::Action, disabled: false, id: "file.save" },
    Item { menu: "File", number: 8, label: "Save As...", shortcut: Some("F12"), kind: Kind::Action, disabled: false, id: "file.saveAs" },
    Item { menu: "File", number: 9, label: "Save Copy As...", shortcut: Some("Ctrl+F12"), kind: Kind::Action, disabled: false, id: "file.saveACopy" },
    Item { menu: "File", number: 10, label: "Workspace", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.file.workspace" },
    Item { menu: "File", number: 11, label: "Delete", shortcut: Some("Ctrl+Del"), kind: Kind::Action, disabled: true, id: "psp.file.delete" },
    Item { menu: "File", number: 12, label: "Send...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.file.send" },
    Item { menu: "File", number: 13, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.file.item-2" },
    Item { menu: "File", number: 14, label: "Import", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.file.import" },
    Item { menu: "File", number: 15, label: "Export", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.file.export" },
    Item { menu: "File", number: 16, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.file.item-3" },
    Item { menu: "File", number: 17, label: "Page Setup...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.file.page-setup" },
    Item { menu: "File", number: 18, label: "Print Preview", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.file.print-preview" },
    Item { menu: "File", number: 19, label: "Print...", shortcut: Some("Ctrl+P"), kind: Kind::Action, disabled: false, id: "file.print" },
    Item { menu: "File", number: 20, label: "Print Multiple Images...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.file.print-multiple-images" },
    Item { menu: "File", number: 21, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.file.item-4" },
    Item { menu: "File", number: 22, label: "Jasc Software Products", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.file.jasc-software-products" },
    Item { menu: "File", number: 23, label: "Batch Conversion...", shortcut: None, kind: Kind::Action, disabled: false, id: "file.automate.batch" },
    Item { menu: "File", number: 24, label: "Preferences", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.file.preferences" },
    Item { menu: "File", number: 25, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.file.item-5" },
    Item { menu: "File", number: 26, label: "Recent File", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.file.recent-file" },
    Item { menu: "File", number: 27, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.file.item-6" },
    Item { menu: "File", number: 28, label: "Exit", shortcut: None, kind: Kind::Action, disabled: false, id: "file.exit" },
    Item { menu: "Edit", number: 1, label: "Undo Unavailable", shortcut: Some("Ctrl+Z"), kind: Kind::Action, disabled: true, id: "psp.edit.undo-unavailable" },
    Item { menu: "Edit", number: 2, label: "Redo", shortcut: Some("Ctrl+Alt+Z"), kind: Kind::Action, disabled: true, id: "edit.redo" },
    Item { menu: "Edit", number: 3, label: "Repeat", shortcut: Some("Ctrl+Y"), kind: Kind::Action, disabled: true, id: "psp.edit.repeat" },
    Item { menu: "Edit", number: 4, label: "Command History...", shortcut: Some("Shift+Ctrl+Z"), kind: Kind::Action, disabled: true, id: "psp.edit.command-history" },
    Item { menu: "Edit", number: 5, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.edit.item" },
    Item { menu: "Edit", number: 6, label: "Cut", shortcut: Some("Ctrl+X"), kind: Kind::Action, disabled: false, id: "edit.cut" },
    Item { menu: "Edit", number: 7, label: "Copy", shortcut: Some("Ctrl+C"), kind: Kind::Action, disabled: false, id: "edit.copy" },
    Item { menu: "Edit", number: 8, label: "Copy Merged", shortcut: Some("Shift+Ctrl+C"), kind: Kind::Action, disabled: true, id: "psp.edit.copy-merged" },
    Item { menu: "Edit", number: 9, label: "Paste", shortcut: None, kind: Kind::Submenu, disabled: true, id: "edit.paste" },
    Item { menu: "Edit", number: 10, label: "Clear", shortcut: Some("Del"), kind: Kind::Action, disabled: false, id: "edit.clear" },
    Item { menu: "Edit", number: 11, label: "Update Back to Animation Shop", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.edit.update-back-to-animation-shop" },
    Item { menu: "Edit", number: 12, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.edit.item-2" },
    Item { menu: "Edit", number: 13, label: "Empty", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.edit.empty" },
    Item { menu: "View", number: 1, label: "Full Screen Edit", shortcut: Some("Shift+A"), kind: Kind::Action, disabled: false, id: "psp.view.full-screen-edit" },
    Item { menu: "View", number: 2, label: "Full Screen Preview", shortcut: Some("Shift+Ctrl+A"), kind: Kind::Action, disabled: false, id: "psp.view.full-screen-preview" },
    Item { menu: "View", number: 3, label: "Normal Viewing (1:1)", shortcut: Some("Ctrl+Alt+N"), kind: Kind::Action, disabled: true, id: "psp.view.normal-viewing-1-1" },
    Item { menu: "View", number: 4, label: "Zoom In By 1", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.view.zoom-in-by-1" },
    Item { menu: "View", number: 5, label: "Zoom In By 5", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.view.zoom-in-by-5" },
    Item { menu: "View", number: 6, label: "Zoom Out By 1", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.view.zoom-out-by-1" },
    Item { menu: "View", number: 7, label: "Zoom Out By 5", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.view.zoom-out-by-5" },
    Item { menu: "View", number: 8, label: "Preview In Web Browser...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.view.preview-in-web-browser" },
    Item { menu: "View", number: 9, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.view.item" },
    Item { menu: "View", number: 10, label: "Rulers", shortcut: Some("Ctrl+Alt+R"), kind: Kind::Checkbox, disabled: false, id: "view.rulers" },
    Item { menu: "View", number: 11, label: "Grid", shortcut: Some("Ctrl+Alt+G"), kind: Kind::Checkbox, disabled: false, id: "view.grid" },
    Item { menu: "View", number: 12, label: "Guides", shortcut: None, kind: Kind::Checkbox, disabled: false, id: "view.guides" },
    Item { menu: "View", number: 13, label: "Change Grid and Guide Properties...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.view.change-grid-and-guide-properties" },
    Item { menu: "View", number: 14, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.view.item-2" },
    Item { menu: "View", number: 15, label: "Snap To Grid", shortcut: None, kind: Kind::Checkbox, disabled: true, id: "psp.view.snap-to-grid" },
    Item { menu: "View", number: 16, label: "Snap To Guides", shortcut: None, kind: Kind::Checkbox, disabled: true, id: "psp.view.snap-to-guides" },
    Item { menu: "View", number: 17, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.view.item-3" },
    Item { menu: "View", number: 18, label: "ToolBars...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.view.toolbars" },
    Item { menu: "Image", number: 1, label: "Flip", shortcut: Some("Ctrl+I"), kind: Kind::Action, disabled: false, id: "psp.image.flip" },
    Item { menu: "Image", number: 2, label: "Mirror", shortcut: Some("Ctrl+M"), kind: Kind::Action, disabled: false, id: "psp.image.mirror" },
    Item { menu: "Image", number: 3, label: "Rotate...", shortcut: Some("Ctrl+R"), kind: Kind::Action, disabled: false, id: "psp.image.rotate" },
    Item { menu: "Image", number: 4, label: "Crop to Selection", shortcut: Some("Shift+R"), kind: Kind::Action, disabled: true, id: "psp.image.crop-to-selection" },
    Item { menu: "Image", number: 5, label: "Canvas Size...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.image.canvas-size" },
    Item { menu: "Image", number: 6, label: "Resize...", shortcut: Some("Shift+S"), kind: Kind::Action, disabled: false, id: "psp.image.resize" },
    Item { menu: "Image", number: 7, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.image.item" },
    Item { menu: "Image", number: 8, label: "Image Information...", shortcut: Some("Shift+I"), kind: Kind::Action, disabled: false, id: "psp.image.image-information" },
    Item { menu: "Image", number: 9, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.image.item-2" },
    Item { menu: "Image", number: 10, label: "Arithmetic...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.image.arithmetic" },
    Item { menu: "Image", number: 11, label: "Add Borders...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.image.add-borders" },
    Item { menu: "Image", number: 12, label: "Picture Frame...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.image.picture-frame" },
    Item { menu: "Image", number: 13, label: "Watermarking", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.image.watermarking" },
    Item { menu: "Effects", number: 1, label: "Effect Browser...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.effects.effect-browser" },
    Item { menu: "Effects", number: 2, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.effects.item" },
    Item { menu: "Effects", number: 3, label: "Blur", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.effects.blur" },
    Item { menu: "Effects", number: 4, label: "Sharpen", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.effects.sharpen" },
    Item { menu: "Effects", number: 5, label: "Edge", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.effects.edge" },
    Item { menu: "Effects", number: 6, label: "Noise", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.effects.noise" },
    Item { menu: "Effects", number: 7, label: "Enhance Photo", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.effects.enhance-photo" },
    Item { menu: "Effects", number: 8, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.effects.item-2" },
    Item { menu: "Effects", number: 9, label: "3D Effects", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.effects.3d-effects" },
    Item { menu: "Effects", number: 10, label: "Artistic Effects", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.effects.artistic-effects" },
    Item { menu: "Effects", number: 11, label: "Geometric Effects", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.effects.geometric-effects" },
    Item { menu: "Effects", number: 12, label: "Illumination Effects", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.effects.illumination-effects" },
    Item { menu: "Effects", number: 13, label: "Reflection Effects", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.effects.reflection-effects" },
    Item { menu: "Effects", number: 14, label: "Texture Effects", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.effects.texture-effects" },
    Item { menu: "Effects", number: 15, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.effects.item-3" },
    Item { menu: "Effects", number: 16, label: "User Defined...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.effects.user-defined" },
    Item { menu: "Effects", number: 17, label: "Use last plug-in again", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.effects.use-last-plug-in-again" },
    Item { menu: "Effects", number: 18, label: "Plug-in Filters", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.effects.plug-in-filters" },
    Item { menu: "Colors", number: 1, label: "Adjust", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.colors.adjust" },
    Item { menu: "Colors", number: 2, label: "Colorize...", shortcut: Some("Shift+L"), kind: Kind::Action, disabled: false, id: "psp.colors.colorize" },
    Item { menu: "Colors", number: 3, label: "Grey Scale", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.colors.grey-scale" },
    Item { menu: "Colors", number: 4, label: "Histogram Functions", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.colors.histogram-functions" },
    Item { menu: "Colors", number: 5, label: "Negative Image", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.colors.negative-image" },
    Item { menu: "Colors", number: 6, label: "Posterize...", shortcut: Some("Shift+Z"), kind: Kind::Action, disabled: false, id: "psp.colors.posterize" },
    Item { menu: "Colors", number: 7, label: "Solarize...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.colors.solarize" },
    Item { menu: "Colors", number: 8, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.colors.item" },
    Item { menu: "Colors", number: 9, label: "Split Channel", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.colors.split-channel" },
    Item { menu: "Colors", number: 10, label: "Combine Channel", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.colors.combine-channel" },
    Item { menu: "Colors", number: 11, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.colors.item-2" },
    Item { menu: "Colors", number: 12, label: "Edit Palette...", shortcut: Some("Shift+P"), kind: Kind::Action, disabled: true, id: "psp.colors.edit-palette" },
    Item { menu: "Colors", number: 13, label: "Load Palette...", shortcut: Some("Shift+O"), kind: Kind::Action, disabled: false, id: "psp.colors.load-palette" },
    Item { menu: "Colors", number: 14, label: "Save Palette...", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.colors.save-palette" },
    Item { menu: "Colors", number: 15, label: "Set Palette Transparency...", shortcut: Some("Shift+Ctrl+V"), kind: Kind::Action, disabled: false, id: "psp.colors.set-palette-transparency" },
    Item { menu: "Colors", number: 16, label: "View Palette Transparency", shortcut: Some("Shift+V"), kind: Kind::Action, disabled: true, id: "psp.colors.view-palette-transparency" },
    Item { menu: "Colors", number: 17, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.colors.item-3" },
    Item { menu: "Colors", number: 18, label: "Count Colors Used", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.colors.count-colors-used" },
    Item { menu: "Colors", number: 19, label: "Decrease Color Depth", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.colors.decrease-color-depth" },
    Item { menu: "Colors", number: 20, label: "Increase Color Depth", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.colors.increase-color-depth" },
    Item { menu: "Layers", number: 1, label: "New Raster Layer...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.layers.new-raster-layer" },
    Item { menu: "Layers", number: 2, label: "New Vector Layer...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.layers.new-vector-layer" },
    Item { menu: "Layers", number: 3, label: "New Adjustment Layer", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.layers.new-adjustment-layer" },
    Item { menu: "Layers", number: 4, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.layers.item" },
    Item { menu: "Layers", number: 5, label: "Duplicate", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.layers.duplicate" },
    Item { menu: "Layers", number: 6, label: "Delete", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.layers.delete" },
    Item { menu: "Layers", number: 7, label: "Properties...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.layers.properties" },
    Item { menu: "Layers", number: 8, label: "Matting", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.layers.matting" },
    Item { menu: "Layers", number: 9, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.layers.item-2" },
    Item { menu: "Layers", number: 10, label: "Arrange", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.layers.arrange" },
    Item { menu: "Layers", number: 11, label: "View", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.layers.view" },
    Item { menu: "Layers", number: 12, label: "Merge", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.layers.merge" },
    Item { menu: "Layers", number: 13, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.layers.item-3" },
    Item { menu: "Layers", number: 14, label: "Convert to Raster Layer", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.layers.convert-to-raster-layer" },
    Item { menu: "Layers", number: 15, label: "Promote to Layer", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.layers.promote-to-layer" },
    Item { menu: "Layers", number: 16, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.layers.item-4" },
    Item { menu: "Layers", number: 17, label: "Layer 1 - \"Layer1\"", shortcut: Some("Ctrl+1"), kind: Kind::WindowEntry, disabled: false, id: "psp.layers.layer-1-layer1" },
    Item { menu: "Objects", number: 1, label: "Align", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.objects.align" },
    Item { menu: "Objects", number: 2, label: "Distribute", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.objects.distribute" },
    Item { menu: "Objects", number: 3, label: "Make Same Size", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.objects.make-same-size" },
    Item { menu: "Objects", number: 4, label: "Arrange", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.objects.arrange" },
    Item { menu: "Objects", number: 5, label: "Group", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.objects.group" },
    Item { menu: "Objects", number: 6, label: "UnGroup", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.objects.ungroup" },
    Item { menu: "Objects", number: 7, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.objects.item" },
    Item { menu: "Objects", number: 8, label: "Fit Text to Path", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.objects.fit-text-to-path" },
    Item { menu: "Objects", number: 9, label: "Convert Text to Curves", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.objects.convert-text-to-curves" },
    Item { menu: "Selections", number: 1, label: "Select All", shortcut: Some("Ctrl+A"), kind: Kind::Action, disabled: false, id: "psp.selections.select-all" },
    Item { menu: "Selections", number: 2, label: "Select None", shortcut: Some("Ctrl+D"), kind: Kind::Action, disabled: true, id: "psp.selections.select-none" },
    Item { menu: "Selections", number: 3, label: "From Mask", shortcut: Some("Shift+Ctrl+S"), kind: Kind::Action, disabled: true, id: "psp.selections.from-mask" },
    Item { menu: "Selections", number: 4, label: "From Vector Object", shortcut: Some("Shift+Ctrl+B"), kind: Kind::Action, disabled: true, id: "psp.selections.from-vector-object" },
    Item { menu: "Selections", number: 5, label: "Invert", shortcut: Some("Shift+Ctrl+I"), kind: Kind::Action, disabled: true, id: "psp.selections.invert" },
    Item { menu: "Selections", number: 6, label: "Matting", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.selections.matting" },
    Item { menu: "Selections", number: 7, label: "Modify", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.selections.modify" },
    Item { menu: "Selections", number: 8, label: "Hide Marquee", shortcut: Some("Shift+Ctrl+M"), kind: Kind::Action, disabled: false, id: "psp.selections.hide-marquee" },
    Item { menu: "Selections", number: 9, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.selections.item" },
    Item { menu: "Selections", number: 10, label: "Convert to Seamless Pattern", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.selections.convert-to-seamless-pattern" },
    Item { menu: "Selections", number: 11, label: "Promote To Layer", shortcut: Some("Shift+Ctrl+P"), kind: Kind::Action, disabled: true, id: "psp.selections.promote-to-layer" },
    Item { menu: "Selections", number: 12, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.selections.item-2" },
    Item { menu: "Selections", number: 13, label: "Load From Disk...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.selections.load-from-disk" },
    Item { menu: "Selections", number: 14, label: "Load From Alpha Channel...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.selections.load-from-alpha-channel" },
    Item { menu: "Selections", number: 15, label: "Save To Disk...", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.selections.save-to-disk" },
    Item { menu: "Selections", number: 16, label: "Save To Alpha Channel...", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.selections.save-to-alpha-channel" },
    Item { menu: "Selections", number: 17, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.selections.item-3" },
    Item { menu: "Selections", number: 18, label: "Float", shortcut: Some("Ctrl+F"), kind: Kind::Action, disabled: true, id: "psp.selections.float" },
    Item { menu: "Selections", number: 19, label: "Defloat", shortcut: Some("Shift+Ctrl+F"), kind: Kind::Action, disabled: true, id: "psp.selections.defloat" },
    Item { menu: "Masks", number: 1, label: "New", shortcut: None, kind: Kind::Submenu, disabled: true, id: "psp.masks.new" },
    Item { menu: "Masks", number: 2, label: "Delete", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.masks.delete" },
    Item { menu: "Masks", number: 3, label: "Invert", shortcut: Some("Shift+K"), kind: Kind::Action, disabled: true, id: "psp.masks.invert" },
    Item { menu: "Masks", number: 4, label: "Edit", shortcut: Some("Ctrl+K"), kind: Kind::Action, disabled: true, id: "psp.masks.edit" },
    Item { menu: "Masks", number: 5, label: "View Mask", shortcut: Some("Ctrl+Alt+V"), kind: Kind::Action, disabled: false, id: "psp.masks.view-mask" },
    Item { menu: "Masks", number: 6, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.masks.item" },
    Item { menu: "Masks", number: 7, label: "Load From Disk...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.masks.load-from-disk" },
    Item { menu: "Masks", number: 8, label: "Load From Alpha Channel...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.masks.load-from-alpha-channel" },
    Item { menu: "Masks", number: 9, label: "Save To Disk...", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.masks.save-to-disk" },
    Item { menu: "Masks", number: 10, label: "Save To Alpha Channel...", shortcut: None, kind: Kind::Action, disabled: true, id: "psp.masks.save-to-alpha-channel" },
    Item { menu: "Window", number: 1, label: "New Window", shortcut: Some("Shift+W"), kind: Kind::Action, disabled: false, id: "window.newWindow" },
    Item { menu: "Window", number: 2, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.window.item" },
    Item { menu: "Window", number: 3, label: "Cascade", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.window.cascade" },
    Item { menu: "Window", number: 4, label: "Tile Horizontally", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.window.tile-horizontally" },
    Item { menu: "Window", number: 5, label: "Tile Vertically", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.window.tile-vertically" },
    Item { menu: "Window", number: 6, label: "Close All", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.window.close-all" },
    Item { menu: "Window", number: 7, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.window.item-2" },
    Item { menu: "Window", number: 8, label: "Duplicate", shortcut: Some("Shift+D"), kind: Kind::Action, disabled: false, id: "psp.window.duplicate" },
    Item { menu: "Window", number: 9, label: "Fit to Image", shortcut: Some("Ctrl+W"), kind: Kind::Action, disabled: false, id: "psp.window.fit-to-image" },
    Item { menu: "Window", number: 10, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.window.item-3" },
    Item { menu: "Window", number: 11, label: "1 Image2 [1:1] (Layer1)", shortcut: None, kind: Kind::WindowEntry, disabled: false, id: "psp.window.1-image2-1-1-layer1" },
    Item { menu: "Help", number: 1, label: "Tip of the Day...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.help.tip-of-the-day" },
    Item { menu: "Help", number: 2, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.help.item" },
    Item { menu: "Help", number: 3, label: "Context Help...", shortcut: Some("Shift+F1"), kind: Kind::Action, disabled: false, id: "psp.help.context-help" },
    Item { menu: "Help", number: 4, label: "Help Topics...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.help.help-topics" },
    Item { menu: "Help", number: 5, label: "Product Tour", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.help.product-tour" },
    Item { menu: "Help", number: 6, label: "Tutorials", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.help.tutorials" },
    Item { menu: "Help", number: 7, label: "Jasc Software Online", shortcut: None, kind: Kind::Submenu, disabled: false, id: "psp.help.jasc-software-online" },
    Item { menu: "Help", number: 8, label: "---", shortcut: None, kind: Kind::Separator, disabled: false, id: "psp.help.item-2" },
    Item { menu: "Help", number: 9, label: "About Paint Shop Pro...", shortcut: None, kind: Kind::Action, disabled: false, id: "psp.help.about-paint-shop-pro" },
];

/// The top-level menus in PSP order.
pub static MENUS: &[&str] = &["File", "Edit", "View", "Image", "Effects", "Colors", "Layers", "Objects", "Selections", "Masks", "Window", "Help"];

#[cfg(test)]
mod tests {
    use super::*;

    /// The transcription, parsed the same way a reader would read the tables.
    fn transcribed() -> Vec<(String, u16, String, Option<String>, String, bool)> {
        let text = include_str!("../../../docs/psp/menu-tree.psp7.md");
        let mut section = String::new();
        let mut rows = Vec::new();
        for line in text.lines() {
            if let Some(heading) = line.strip_prefix("## ") {
                section = heading.trim().to_string();
                continue;
            }
            let Some(row) = line.strip_prefix('|') else { continue };
            let cells: Vec<&str> = row.trim().trim_matches('|').split('|').map(str::trim).collect();
            if cells.len() != 5 || cells[0] == "#" || cells[0].chars().all(|c| c == '-' || c == ':') {
                continue;
            }
            let number: u16 = match cells[0].parse() {
                Ok(number) => number,
                Err(_) => continue,
            };
            let separator = cells[1] == "---";
            let label = if separator { "---".to_string() } else { cells[1].trim_matches('`').to_string() };
            let shortcut = (!cells[2].is_empty()).then(|| cells[2].to_string());
            let kind = if separator { "separator".to_string() } else { cells[3].to_string() };
            let disabled = cells[4].contains("disabled");
            rows.push((section.clone(), number, label, shortcut, kind, disabled));
        }
        rows
    }

    fn kind_name(kind: Kind) -> &'static str {
        match kind {
            Kind::Action => "action",
            Kind::Checkbox => "checkbox",
            Kind::Radio => "radio",
            Kind::Submenu => "submenu",
            Kind::Separator => "separator",
            Kind::WindowEntry => "window-list-entry",
        }
    }

    #[test]
    fn the_catalog_matches_the_transcribed_menu_tree() {
        let rows = transcribed();
        assert!(rows.len() >= 150, "the transcription should hold every menu item, found {}", rows.len());
        assert_eq!(rows.len(), CATALOG.len(), "catalog has {} items, the transcription {}", CATALOG.len(), rows.len());
        for (row, item) in rows.iter().zip(CATALOG) {
            let (section, number, label, shortcut, kind, disabled) = row;
            assert_eq!(&item.menu, section);
            assert_eq!(item.number, *number);
            assert_eq!(item.label, label);
            assert_eq!(item.shortcut.map(str::to_string), *shortcut);
            assert_eq!(kind_name(item.kind), *kind);
            assert_eq!(item.disabled, *disabled);
            assert!(!item.id.is_empty());
        }
    }

    #[test]
    fn every_menu_from_the_capture_is_listed() {
        for menu in MENUS {
            assert!(CATALOG.iter().any(|item| item.menu == *menu), "{menu} has no items");
        }
    }

    #[test]
    fn ids_are_unique() {
        let mut ids = std::collections::HashSet::new();
        for item in CATALOG.iter().filter(|item| item.kind != Kind::Separator) {
            assert!(ids.insert(item.id), "duplicate command id {}", item.id);
        }
    }
}
