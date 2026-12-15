//! The Paint Shop Pro 7 menu tree as data, generated from `docs/psp/menu-tree.psp7.md`.
//!
//! `cargo xtask psp-catalog` rewrites the block between the markers below and
//! `cargo xtask psp-catalog --check` fails when it is stale. The tests parse the transcribed tree
//! and compare every row (menu, label, shortcut, kind, state), so the document stays the source of
//! truth.
//!
//! An id is the exact engine or shell command when one already matches the PSP row; every other
//! row carries a `psp.<menu>.<slug>` id for the stub that will make it dispatchable.
//! [`PspEntry::template`] is set where PSP's label is dynamic (undo, the layer and window lists);
//! the captured `label` stays alongside it as the oracle.

use std::collections::HashSet;

/// The twelve top-level menus PSP 7 draws, in bar order.
pub const MENUS: [&str; 12] = ["File", "Edit", "View", "Image", "Effects", "Colors", "Layers", "Objects", "Selections", "Masks", "Window", "Help"];

/// What the capture drew on a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PspKind {
    Action,
    Checkbox,
    Radio,
    Submenu,
    Separator,
    WindowListEntry,
}

impl PspKind {
    fn parse(s: &str) -> Result<Self, String> {
        Ok(match s {
            "action" => Self::Action,
            "checkbox" => Self::Checkbox,
            "radio" => Self::Radio,
            "submenu" => Self::Submenu,
            "separator" => Self::Separator,
            "window-list-entry" => Self::WindowListEntry,
            other => return Err(format!("unknown kind `{other}`")),
        })
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Action => "Action",
            Self::Checkbox => "Checkbox",
            Self::Radio => "Radio",
            Self::Submenu => "Submenu",
            Self::Separator => "Separator",
            Self::WindowListEntry => "WindowListEntry",
        }
    }
}

/// One generated catalog row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PspEntry {
    pub menu: &'static str,
    pub label: &'static str,
    pub shortcut: Option<&'static str>,
    pub kind: PspKind,
    pub id: &'static str,
    /// The label with placeholders, for rows PSP fills in at run time.
    pub template: Option<&'static str>,
    /// Greyed in the capture this row was read from.
    pub disabled: bool,
    pub checked: bool,
}

/// A row parsed from the markdown, owned so the generator can render it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub menu: String,
    pub label: String,
    pub shortcut: Option<String>,
    pub kind: PspKind,
    pub id: String,
    pub template: Option<String>,
    pub disabled: bool,
    pub checked: bool,
}

/// Parses the tables of `docs/psp/menu-tree.psp7.md`, in menu order.
///
/// Only the twelve top-level menu sections are read; prose and the Observations section are
/// ignored. The flyout contents stay in the document until a later pass tabulates them.
pub fn parse(markdown: &str) -> Result<Vec<Entry>, String> {
    let mut entries: Vec<Entry> = Vec::new();
    let mut used = HashSet::new();
    let mut menu: Option<&str> = None;
    for (line_no, line) in markdown.lines().enumerate() {
        if let Some(name) = line.strip_prefix("## ") {
            let name = name.trim();
            menu = MENUS.contains(&name).then_some(name);
            continue;
        }
        let Some(menu) = menu else { continue };
        if !line.starts_with("| ") {
            continue;
        }
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // "| 1 | `New...` | Ctrl+N | action | |" splits into
        // ["", "1", "`New...`", "Ctrl+N", "action", "", ""].
        if cells.len() < 6 || cells[1].parse::<u32>().is_err() {
            continue;
        }
        let raw_label = cells[2];
        let label = raw_label.strip_prefix('`').and_then(|s| s.strip_suffix('`')).unwrap_or(raw_label);
        let kind = PspKind::parse(cells[4]).map_err(|e| format!("line {}: {e}", line_no + 1))?;
        let shortcut = (!cells[3].is_empty()).then(|| cells[3].to_string());
        let notes = cells[5];
        let disabled = notes.split(';').any(|token| {
            let token = token.trim().to_ascii_lowercase();
            token.starts_with("disabled") || token.contains("greyed")
        });
        let checked = notes.split(';').any(|token| token.trim().to_ascii_lowercase().starts_with("checked"));
        let (id, template) = if kind == PspKind::Separator {
            ("---".to_string(), None)
        } else {
            let id = match upstream_id(menu, label) {
                Some(id) => id.to_string(),
                None => stub_id(menu, label, entries.len() + 1, &mut used),
            };
            (id, label_template(menu, label).map(str::to_string))
        };
        entries.push(Entry { menu: menu.to_string(), label: label.to_string(), shortcut, kind, id, template, disabled, checked });
    }
    Ok(entries)
}

/// Renders the generated block that sits between the catalog markers.
pub fn render(entries: &[Entry]) -> String {
    let mut out = String::from("#[rustfmt::skip]\npub static PSP_CATALOG: &[PspEntry] = &[\n");
    for e in entries {
        out.push_str(&format!(
            "    PspEntry {{ menu: {:?}, label: {:?}, shortcut: {}, kind: PspKind::{}, id: {:?}, template: {}, disabled: {}, checked: {} }},\n",
            e.menu,
            e.label,
            opt(e.shortcut.as_deref()),
            e.kind.as_str(),
            e.id,
            opt(e.template.as_deref()),
            e.disabled,
            e.checked
        ));
    }
    out.push_str("];\n");
    out
}

fn opt(value: Option<&str>) -> String {
    match value {
        Some(s) => format!("Some({s:?})"),
        None => "None".to_string(),
    }
}

/// The exact command a PSP row already has, if any. Submenus are left as stubs: their flyout
/// items, not the parent, are the commands.
fn upstream_id(menu: &str, label: &str) -> Option<&'static str> {
    Some(match (menu, label) {
        ("File", "New...") => "file.new",
        ("File", "Open...") => "file.open",
        ("File", "Save") => "file.save",
        ("File", "Save As...") => "file.saveAs",
        ("File", "Save Copy As...") => "file.saveACopy",
        ("File", "Revert...") => "file.revert",
        ("File", "Close") => "file.close",
        ("File", "Print...") => "file.print",
        ("File", "Exit") => "file.exit",
        ("Edit", "Undo Unavailable") => "edit.undo",
        ("Edit", "Redo") => "edit.redo",
        ("Edit", "Cut") => "edit.cut",
        ("Edit", "Copy") => "edit.copy",
        ("Edit", "Clear") => "edit.clear",
        ("View", "Zoom In By 1" | "Zoom In By 5") => "view.zoomIn",
        ("View", "Zoom Out By 1" | "Zoom Out By 5") => "view.zoomOut",
        ("View", "Rulers") => "view.rulers",
        ("View", "Grid") => "view.show.grid",
        ("View", "Guides") => "view.show.guides",
        ("Image", "Flip") => "image.imageRotation.flipCanvasVertical",
        ("Image", "Mirror") => "image.imageRotation.flipCanvasHorizontal",
        ("Image", "Crop to Selection") => "image.crop",
        ("Image", "Canvas Size...") => "image.canvasSize",
        ("Image", "Resize...") => "image.imageSize",
        ("Selections", "Select All") => "select.all",
        ("Selections", "Select None") => "select.deselect",
        ("Selections", "Invert") => "select.inverse",
        ("Window", "New Window") => "window.newWindowForDocument",
        ("Window", "Close All") => "file.closeAll",
        ("Window", "Duplicate") => "image.duplicate",
        ("Help", "About Paint Shop Pro...") => "help.about",
        _ => return None,
    })
}

fn label_template(menu: &str, label: &str) -> Option<&'static str> {
    match (menu, label) {
        ("Edit", "Undo Unavailable") => Some("Undo {action}"),
        ("Edit", "Redo") => Some("Redo {action}"),
        ("Edit", "Repeat") => Some("Repeat {action}"),
        ("Layers", _) if label.starts_with("Layer ") => Some("Layer {n} - \"{name}\""),
        ("Window", _) if label.as_bytes().first().is_some_and(u8::is_ascii_digit) => Some("{n} {file} [{zoom}] ({layer})"),
        _ => None,
    }
}

fn stub_id(menu: &str, label: &str, row: usize, used: &mut HashSet<String>) -> String {
    let menu = slug(menu);
    let label = slug(label);
    let base = if label.is_empty() { format!("psp.{menu}.{row}") } else { format!("psp.{menu}.{label}") };
    let mut id = base.clone();
    let mut n = row;
    while !used.insert(id.clone()) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

fn slug(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

// BEGIN GENERATED CATALOG
#[rustfmt::skip]
pub static PSP_CATALOG: &[PspEntry] = &[
    PspEntry { menu: "File", label: "New...", shortcut: Some("Ctrl+N"), kind: PspKind::Action, id: "file.new", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Open...", shortcut: Some("Ctrl+O"), kind: PspKind::Action, id: "file.open", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Browse...", shortcut: Some("Ctrl+B"), kind: PspKind::Action, id: "psp.file.browse", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Close", shortcut: None, kind: PspKind::Action, id: "file.close", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Revert...", shortcut: None, kind: PspKind::Action, id: "file.revert", template: None, disabled: true, checked: false },
    PspEntry { menu: "File", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Save", shortcut: Some("Ctrl+S"), kind: PspKind::Action, id: "file.save", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Save As...", shortcut: Some("F12"), kind: PspKind::Action, id: "file.saveAs", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Save Copy As...", shortcut: Some("Ctrl+F12"), kind: PspKind::Action, id: "file.saveACopy", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Workspace", shortcut: None, kind: PspKind::Submenu, id: "psp.file.workspace", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Delete", shortcut: Some("Ctrl+Del"), kind: PspKind::Action, id: "psp.file.delete", template: None, disabled: true, checked: false },
    PspEntry { menu: "File", label: "Send...", shortcut: None, kind: PspKind::Action, id: "psp.file.send", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Import", shortcut: None, kind: PspKind::Submenu, id: "psp.file.import", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Export", shortcut: None, kind: PspKind::Submenu, id: "psp.file.export", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Page Setup...", shortcut: None, kind: PspKind::Action, id: "psp.file.page-setup", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Print Preview", shortcut: None, kind: PspKind::Action, id: "psp.file.print-preview", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Print...", shortcut: Some("Ctrl+P"), kind: PspKind::Action, id: "file.print", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Print Multiple Images...", shortcut: None, kind: PspKind::Action, id: "psp.file.print-multiple-images", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Jasc Software Products", shortcut: None, kind: PspKind::Submenu, id: "psp.file.jasc-software-products", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Batch Conversion...", shortcut: None, kind: PspKind::Action, id: "psp.file.batch-conversion", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Preferences", shortcut: None, kind: PspKind::Submenu, id: "psp.file.preferences", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Recent File", shortcut: None, kind: PspKind::Submenu, id: "psp.file.recent-file", template: None, disabled: true, checked: false },
    PspEntry { menu: "File", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "File", label: "Exit", shortcut: None, kind: PspKind::Action, id: "file.exit", template: None, disabled: false, checked: false },
    PspEntry { menu: "Edit", label: "Undo Unavailable", shortcut: Some("Ctrl+Z"), kind: PspKind::Action, id: "edit.undo", template: Some("Undo {action}"), disabled: true, checked: false },
    PspEntry { menu: "Edit", label: "Redo", shortcut: Some("Ctrl+Alt+Z"), kind: PspKind::Action, id: "edit.redo", template: Some("Redo {action}"), disabled: true, checked: false },
    PspEntry { menu: "Edit", label: "Repeat", shortcut: Some("Ctrl+Y"), kind: PspKind::Action, id: "psp.edit.repeat", template: Some("Repeat {action}"), disabled: true, checked: false },
    PspEntry { menu: "Edit", label: "Command History...", shortcut: Some("Shift+Ctrl+Z"), kind: PspKind::Action, id: "psp.edit.command-history", template: None, disabled: true, checked: false },
    PspEntry { menu: "Edit", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Edit", label: "Cut", shortcut: Some("Ctrl+X"), kind: PspKind::Action, id: "edit.cut", template: None, disabled: false, checked: false },
    PspEntry { menu: "Edit", label: "Copy", shortcut: Some("Ctrl+C"), kind: PspKind::Action, id: "edit.copy", template: None, disabled: false, checked: false },
    PspEntry { menu: "Edit", label: "Copy Merged", shortcut: Some("Shift+Ctrl+C"), kind: PspKind::Action, id: "psp.edit.copy-merged", template: None, disabled: true, checked: false },
    PspEntry { menu: "Edit", label: "Paste", shortcut: None, kind: PspKind::Submenu, id: "psp.edit.paste", template: None, disabled: false, checked: false },
    PspEntry { menu: "Edit", label: "Clear", shortcut: Some("Del"), kind: PspKind::Action, id: "edit.clear", template: None, disabled: false, checked: false },
    PspEntry { menu: "Edit", label: "Update Back to Animation Shop", shortcut: None, kind: PspKind::Action, id: "psp.edit.update-back-to-animation-shop", template: None, disabled: true, checked: false },
    PspEntry { menu: "Edit", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Edit", label: "Empty", shortcut: None, kind: PspKind::Submenu, id: "psp.edit.empty", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Full Screen Edit", shortcut: Some("Shift+A"), kind: PspKind::Action, id: "psp.view.full-screen-edit", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Full Screen Preview", shortcut: Some("Shift+Ctrl+A"), kind: PspKind::Action, id: "psp.view.full-screen-preview", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Normal Viewing (1:1)", shortcut: Some("Ctrl+Alt+N"), kind: PspKind::Action, id: "psp.view.normal-viewing-1-1", template: None, disabled: true, checked: false },
    PspEntry { menu: "View", label: "Zoom In By 1", shortcut: None, kind: PspKind::Action, id: "view.zoomIn", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Zoom In By 5", shortcut: None, kind: PspKind::Action, id: "view.zoomIn", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Zoom Out By 1", shortcut: None, kind: PspKind::Action, id: "view.zoomOut", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Zoom Out By 5", shortcut: None, kind: PspKind::Action, id: "view.zoomOut", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Preview In Web Browser...", shortcut: None, kind: PspKind::Action, id: "psp.view.preview-in-web-browser", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Rulers", shortcut: Some("Ctrl+Alt+R"), kind: PspKind::Checkbox, id: "view.rulers", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Grid", shortcut: Some("Ctrl+Alt+G"), kind: PspKind::Checkbox, id: "view.show.grid", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Guides", shortcut: None, kind: PspKind::Checkbox, id: "view.show.guides", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Change Grid and Guide Properties...", shortcut: None, kind: PspKind::Action, id: "psp.view.change-grid-and-guide-properties", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "Snap To Grid", shortcut: None, kind: PspKind::Checkbox, id: "psp.view.snap-to-grid", template: None, disabled: true, checked: false },
    PspEntry { menu: "View", label: "Snap To Guides", shortcut: None, kind: PspKind::Checkbox, id: "psp.view.snap-to-guides", template: None, disabled: true, checked: false },
    PspEntry { menu: "View", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "View", label: "ToolBars...", shortcut: None, kind: PspKind::Action, id: "psp.view.toolbars", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "Flip", shortcut: Some("Ctrl+I"), kind: PspKind::Action, id: "image.imageRotation.flipCanvasVertical", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "Mirror", shortcut: Some("Ctrl+M"), kind: PspKind::Action, id: "image.imageRotation.flipCanvasHorizontal", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "Rotate...", shortcut: Some("Ctrl+R"), kind: PspKind::Action, id: "psp.image.rotate", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "Crop to Selection", shortcut: Some("Shift+R"), kind: PspKind::Action, id: "image.crop", template: None, disabled: true, checked: false },
    PspEntry { menu: "Image", label: "Canvas Size...", shortcut: None, kind: PspKind::Action, id: "image.canvasSize", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "Resize...", shortcut: Some("Shift+S"), kind: PspKind::Action, id: "image.imageSize", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "Image Information...", shortcut: Some("Shift+I"), kind: PspKind::Action, id: "psp.image.image-information", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "Arithmetic...", shortcut: None, kind: PspKind::Action, id: "psp.image.arithmetic", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "Add Borders...", shortcut: None, kind: PspKind::Action, id: "psp.image.add-borders", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "Picture Frame...", shortcut: None, kind: PspKind::Action, id: "psp.image.picture-frame", template: None, disabled: false, checked: false },
    PspEntry { menu: "Image", label: "Watermarking", shortcut: None, kind: PspKind::Submenu, id: "psp.image.watermarking", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Effect Browser...", shortcut: None, kind: PspKind::Action, id: "psp.effects.effect-browser", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Blur", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.blur", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Sharpen", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.sharpen", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Edge", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.edge", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Noise", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.noise", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Enhance Photo", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.enhance-photo", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "3D Effects", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.3d-effects", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Artistic Effects", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.artistic-effects", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Geometric Effects", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.geometric-effects", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Illumination Effects", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.illumination-effects", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Reflection Effects", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.reflection-effects", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Texture Effects", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.texture-effects", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "User Defined...", shortcut: None, kind: PspKind::Action, id: "psp.effects.user-defined", template: None, disabled: false, checked: false },
    PspEntry { menu: "Effects", label: "Use last plug-in again", shortcut: None, kind: PspKind::Action, id: "psp.effects.use-last-plug-in-again", template: None, disabled: true, checked: false },
    PspEntry { menu: "Effects", label: "Plug-in Filters", shortcut: None, kind: PspKind::Submenu, id: "psp.effects.plug-in-filters", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Adjust", shortcut: None, kind: PspKind::Submenu, id: "psp.colors.adjust", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Colorize...", shortcut: Some("Shift+L"), kind: PspKind::Action, id: "psp.colors.colorize", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Grey Scale", shortcut: None, kind: PspKind::Action, id: "psp.colors.grey-scale", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Histogram Functions", shortcut: None, kind: PspKind::Submenu, id: "psp.colors.histogram-functions", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Negative Image", shortcut: None, kind: PspKind::Action, id: "psp.colors.negative-image", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Posterize...", shortcut: Some("Shift+Z"), kind: PspKind::Action, id: "psp.colors.posterize", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Solarize...", shortcut: None, kind: PspKind::Action, id: "psp.colors.solarize", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Split Channel", shortcut: None, kind: PspKind::Submenu, id: "psp.colors.split-channel", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Combine Channel", shortcut: None, kind: PspKind::Submenu, id: "psp.colors.combine-channel", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Edit Palette...", shortcut: Some("Shift+P"), kind: PspKind::Action, id: "psp.colors.edit-palette", template: None, disabled: true, checked: false },
    PspEntry { menu: "Colors", label: "Load Palette...", shortcut: Some("Shift+O"), kind: PspKind::Action, id: "psp.colors.load-palette", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Save Palette...", shortcut: None, kind: PspKind::Action, id: "psp.colors.save-palette", template: None, disabled: true, checked: false },
    PspEntry { menu: "Colors", label: "Set Palette Transparency...", shortcut: Some("Shift+Ctrl+V"), kind: PspKind::Action, id: "psp.colors.set-palette-transparency", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "View Palette Transparency", shortcut: Some("Shift+V"), kind: PspKind::Action, id: "psp.colors.view-palette-transparency", template: None, disabled: true, checked: false },
    PspEntry { menu: "Colors", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Count Colors Used", shortcut: None, kind: PspKind::Action, id: "psp.colors.count-colors-used", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Decrease Color Depth", shortcut: None, kind: PspKind::Submenu, id: "psp.colors.decrease-color-depth", template: None, disabled: false, checked: false },
    PspEntry { menu: "Colors", label: "Increase Color Depth", shortcut: None, kind: PspKind::Submenu, id: "psp.colors.increase-color-depth", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "New Raster Layer...", shortcut: None, kind: PspKind::Action, id: "psp.layers.new-raster-layer", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "New Vector Layer...", shortcut: None, kind: PspKind::Action, id: "psp.layers.new-vector-layer", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "New Adjustment Layer", shortcut: None, kind: PspKind::Submenu, id: "psp.layers.new-adjustment-layer", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "Duplicate", shortcut: None, kind: PspKind::Action, id: "psp.layers.duplicate", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "Delete", shortcut: None, kind: PspKind::Action, id: "psp.layers.delete", template: None, disabled: true, checked: false },
    PspEntry { menu: "Layers", label: "Properties...", shortcut: None, kind: PspKind::Action, id: "psp.layers.properties", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "Matting", shortcut: None, kind: PspKind::Submenu, id: "psp.layers.matting", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "Arrange", shortcut: None, kind: PspKind::Submenu, id: "psp.layers.arrange", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "View", shortcut: None, kind: PspKind::Submenu, id: "psp.layers.view", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "Merge", shortcut: None, kind: PspKind::Submenu, id: "psp.layers.merge", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "Convert to Raster Layer", shortcut: None, kind: PspKind::Action, id: "psp.layers.convert-to-raster-layer", template: None, disabled: true, checked: false },
    PspEntry { menu: "Layers", label: "Promote to Layer", shortcut: None, kind: PspKind::Action, id: "psp.layers.promote-to-layer", template: None, disabled: true, checked: false },
    PspEntry { menu: "Layers", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Layers", label: "Layer 1 - \"Layer1\"", shortcut: Some("Ctrl+1"), kind: PspKind::WindowListEntry, id: "psp.layers.layer-1-layer1", template: Some("Layer {n} - \"{name}\""), disabled: false, checked: true },
    PspEntry { menu: "Objects", label: "Align", shortcut: None, kind: PspKind::Submenu, id: "psp.objects.align", template: None, disabled: false, checked: false },
    PspEntry { menu: "Objects", label: "Distribute", shortcut: None, kind: PspKind::Submenu, id: "psp.objects.distribute", template: None, disabled: false, checked: false },
    PspEntry { menu: "Objects", label: "Make Same Size", shortcut: None, kind: PspKind::Submenu, id: "psp.objects.make-same-size", template: None, disabled: false, checked: false },
    PspEntry { menu: "Objects", label: "Arrange", shortcut: None, kind: PspKind::Submenu, id: "psp.objects.arrange", template: None, disabled: false, checked: false },
    PspEntry { menu: "Objects", label: "Group", shortcut: None, kind: PspKind::Action, id: "psp.objects.group", template: None, disabled: true, checked: false },
    PspEntry { menu: "Objects", label: "UnGroup", shortcut: None, kind: PspKind::Action, id: "psp.objects.ungroup", template: None, disabled: true, checked: false },
    PspEntry { menu: "Objects", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Objects", label: "Fit Text to Path", shortcut: None, kind: PspKind::Action, id: "psp.objects.fit-text-to-path", template: None, disabled: true, checked: false },
    PspEntry { menu: "Objects", label: "Convert Text to Curves", shortcut: None, kind: PspKind::Submenu, id: "psp.objects.convert-text-to-curves", template: None, disabled: false, checked: false },
    PspEntry { menu: "Selections", label: "Select All", shortcut: Some("Ctrl+A"), kind: PspKind::Action, id: "select.all", template: None, disabled: false, checked: false },
    PspEntry { menu: "Selections", label: "Select None", shortcut: Some("Ctrl+D"), kind: PspKind::Action, id: "select.deselect", template: None, disabled: true, checked: false },
    PspEntry { menu: "Selections", label: "From Mask", shortcut: Some("Shift+Ctrl+S"), kind: PspKind::Action, id: "psp.selections.from-mask", template: None, disabled: true, checked: false },
    PspEntry { menu: "Selections", label: "From Vector Object", shortcut: Some("Shift+Ctrl+B"), kind: PspKind::Action, id: "psp.selections.from-vector-object", template: None, disabled: true, checked: false },
    PspEntry { menu: "Selections", label: "Invert", shortcut: Some("Shift+Ctrl+I"), kind: PspKind::Action, id: "select.inverse", template: None, disabled: true, checked: false },
    PspEntry { menu: "Selections", label: "Matting", shortcut: None, kind: PspKind::Submenu, id: "psp.selections.matting", template: None, disabled: false, checked: false },
    PspEntry { menu: "Selections", label: "Modify", shortcut: None, kind: PspKind::Submenu, id: "psp.selections.modify", template: None, disabled: false, checked: false },
    PspEntry { menu: "Selections", label: "Hide Marquee", shortcut: Some("Shift+Ctrl+M"), kind: PspKind::Action, id: "psp.selections.hide-marquee", template: None, disabled: false, checked: false },
    PspEntry { menu: "Selections", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Selections", label: "Convert to Seamless Pattern", shortcut: None, kind: PspKind::Action, id: "psp.selections.convert-to-seamless-pattern", template: None, disabled: true, checked: false },
    PspEntry { menu: "Selections", label: "Promote To Layer", shortcut: Some("Shift+Ctrl+P"), kind: PspKind::Action, id: "psp.selections.promote-to-layer", template: None, disabled: true, checked: false },
    PspEntry { menu: "Selections", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Selections", label: "Load From Disk...", shortcut: None, kind: PspKind::Action, id: "psp.selections.load-from-disk", template: None, disabled: false, checked: false },
    PspEntry { menu: "Selections", label: "Load From Alpha Channel...", shortcut: None, kind: PspKind::Action, id: "psp.selections.load-from-alpha-channel", template: None, disabled: false, checked: false },
    PspEntry { menu: "Selections", label: "Save To Disk...", shortcut: None, kind: PspKind::Action, id: "psp.selections.save-to-disk", template: None, disabled: true, checked: false },
    PspEntry { menu: "Selections", label: "Save To Alpha Channel...", shortcut: None, kind: PspKind::Action, id: "psp.selections.save-to-alpha-channel", template: None, disabled: true, checked: false },
    PspEntry { menu: "Selections", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Selections", label: "Float", shortcut: Some("Ctrl+F"), kind: PspKind::Action, id: "psp.selections.float", template: None, disabled: true, checked: false },
    PspEntry { menu: "Selections", label: "Defloat", shortcut: Some("Shift+Ctrl+F"), kind: PspKind::Action, id: "psp.selections.defloat", template: None, disabled: true, checked: false },
    PspEntry { menu: "Masks", label: "New", shortcut: None, kind: PspKind::Submenu, id: "psp.masks.new", template: None, disabled: false, checked: false },
    PspEntry { menu: "Masks", label: "Delete", shortcut: None, kind: PspKind::Action, id: "psp.masks.delete", template: None, disabled: true, checked: false },
    PspEntry { menu: "Masks", label: "Invert", shortcut: Some("Shift+K"), kind: PspKind::Action, id: "psp.masks.invert", template: None, disabled: true, checked: false },
    PspEntry { menu: "Masks", label: "Edit", shortcut: Some("Ctrl+K"), kind: PspKind::Action, id: "psp.masks.edit", template: None, disabled: true, checked: false },
    PspEntry { menu: "Masks", label: "View Mask", shortcut: Some("Ctrl+Alt+V"), kind: PspKind::Action, id: "psp.masks.view-mask", template: None, disabled: false, checked: false },
    PspEntry { menu: "Masks", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Masks", label: "Load From Disk...", shortcut: None, kind: PspKind::Action, id: "psp.masks.load-from-disk", template: None, disabled: false, checked: false },
    PspEntry { menu: "Masks", label: "Load From Alpha Channel...", shortcut: None, kind: PspKind::Action, id: "psp.masks.load-from-alpha-channel", template: None, disabled: false, checked: false },
    PspEntry { menu: "Masks", label: "Save To Disk...", shortcut: None, kind: PspKind::Action, id: "psp.masks.save-to-disk", template: None, disabled: true, checked: false },
    PspEntry { menu: "Masks", label: "Save To Alpha Channel...", shortcut: None, kind: PspKind::Action, id: "psp.masks.save-to-alpha-channel", template: None, disabled: true, checked: false },
    PspEntry { menu: "Window", label: "New Window", shortcut: Some("Shift+W"), kind: PspKind::Action, id: "window.newWindowForDocument", template: None, disabled: false, checked: false },
    PspEntry { menu: "Window", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Window", label: "Cascade", shortcut: None, kind: PspKind::Action, id: "psp.window.cascade", template: None, disabled: false, checked: false },
    PspEntry { menu: "Window", label: "Tile Horizontally", shortcut: None, kind: PspKind::Action, id: "psp.window.tile-horizontally", template: None, disabled: false, checked: false },
    PspEntry { menu: "Window", label: "Tile Vertically", shortcut: None, kind: PspKind::Action, id: "psp.window.tile-vertically", template: None, disabled: false, checked: false },
    PspEntry { menu: "Window", label: "Close All", shortcut: None, kind: PspKind::Action, id: "file.closeAll", template: None, disabled: false, checked: false },
    PspEntry { menu: "Window", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Window", label: "Duplicate", shortcut: Some("Shift+D"), kind: PspKind::Action, id: "image.duplicate", template: None, disabled: false, checked: false },
    PspEntry { menu: "Window", label: "Fit to Image", shortcut: Some("Ctrl+W"), kind: PspKind::Action, id: "psp.window.fit-to-image", template: None, disabled: false, checked: false },
    PspEntry { menu: "Window", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Window", label: "1 Image2 [1:1] (Layer1)", shortcut: None, kind: PspKind::WindowListEntry, id: "psp.window.1-image2-1-1-layer1", template: Some("{n} {file} [{zoom}] ({layer})"), disabled: false, checked: true },
    PspEntry { menu: "Help", label: "Tip of the Day...", shortcut: None, kind: PspKind::Action, id: "psp.help.tip-of-the-day", template: None, disabled: false, checked: false },
    PspEntry { menu: "Help", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Help", label: "Context Help...", shortcut: Some("Shift+F1"), kind: PspKind::Action, id: "psp.help.context-help", template: None, disabled: false, checked: false },
    PspEntry { menu: "Help", label: "Help Topics...", shortcut: None, kind: PspKind::Action, id: "psp.help.help-topics", template: None, disabled: false, checked: false },
    PspEntry { menu: "Help", label: "Product Tour", shortcut: None, kind: PspKind::Action, id: "psp.help.product-tour", template: None, disabled: false, checked: false },
    PspEntry { menu: "Help", label: "Tutorials", shortcut: None, kind: PspKind::Action, id: "psp.help.tutorials", template: None, disabled: false, checked: false },
    PspEntry { menu: "Help", label: "Jasc Software Online", shortcut: None, kind: PspKind::Submenu, id: "psp.help.jasc-software-online", template: None, disabled: false, checked: false },
    PspEntry { menu: "Help", label: "---", shortcut: None, kind: PspKind::Separator, id: "---", template: None, disabled: false, checked: false },
    PspEntry { menu: "Help", label: "About Paint Shop Pro...", shortcut: None, kind: PspKind::Action, id: "help.about", template: None, disabled: false, checked: false },
];
// END GENERATED CATALOG

#[cfg(test)]
mod tests {
    use super::*;

    const TREE: &str = include_str!("../../../docs/psp/menu-tree.psp7.md");

    #[test]
    fn catalog_matches_the_transcribed_tree() {
        let parsed = parse(TREE).expect("the transcribed tree parses");
        assert_eq!(parsed.len(), PSP_CATALOG.len(), "catalog is stale; run `cargo xtask psp-catalog`");
        for (got, want) in PSP_CATALOG.iter().zip(&parsed) {
            assert_eq!(got.menu, want.menu.as_str(), "menu of `{}`", want.label);
            assert_eq!(got.label, want.label.as_str());
            assert_eq!(got.shortcut, want.shortcut.as_deref(), "shortcut of `{}`", want.label);
            assert_eq!(got.kind, want.kind, "kind of `{}`", want.label);
            assert_eq!(got.id, want.id, "id of `{}`", want.label);
            assert_eq!(got.template, want.template.as_deref(), "template of `{}`", want.label);
            assert_eq!(got.disabled, want.disabled, "disabled state of `{}`", want.label);
            assert_eq!(got.checked, want.checked, "checked state of `{}`", want.label);
        }
    }

    #[test]
    fn command_rows_resolve() {
        for entry in PSP_CATALOG {
            if entry.id == "---" || matches!(entry.kind, PspKind::Submenu | PspKind::WindowListEntry) {
                continue;
            }
            let live =
                photocraft_engine::commands::find(entry.id).is_some() || photocraft_engine::shell_commands::SHELL_COMMANDS.iter().any(|c| c.0 == entry.id);
            assert!(live, "`{}` ({}) is not a command", entry.id, entry.label);
        }
    }

    #[test]
    fn dynamic_labels_carry_a_template() {
        for entry in PSP_CATALOG {
            if entry.kind == PspKind::WindowListEntry || matches!((entry.menu, entry.label), ("Edit", "Undo Unavailable" | "Redo" | "Repeat")) {
                assert!(entry.template.is_some(), "`{}` needs a label template", entry.label);
            }
        }
    }
}
