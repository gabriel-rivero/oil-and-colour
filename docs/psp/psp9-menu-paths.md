# PSP 9 menu paths: candidates extracted from the user guide

> **Superseded 2026-10-25.** The authoritative PSP 7.04 menu tree now exists, observed from the
> running application: `docs/psp/menu-tree.psp7.md`. Keep this file only as the record of what the
> PDF could and could not tell us -- do not generate anything from it.

**Not authoritative.** Machine-extracted on 2026-10-21 from inline \Menu > Item\ mentions in
\docs/psp/reference/psp9-user-guide.pdf\ (901,698 bytes of text, 19,534 lines). The manual documents
features, not the menu tree: it has no menu-reference chapter and no shortcut appendix, so this is
a seed for \psp_menu_catalog.rs\, not a spec. Known limits:

- inline mentions only: a command the text never names is missing here;
- no submenu structure, no separators, no order, no enable/disable rules;
- prose can leak into a label (e.g. entries ending in a stray word);
- this is PSP 9, and our behavioural spec is PSP 7.04 (D2), so items must be re-checked on PSP 7;
- accent/mojibake: the PDF's curly quotes extract as \?\-substituted text, which can corrupt a label.

The authoritative tree has to come from running PSP 7 (VM, archive.org ISO) or from donated
menu screenshots. Total candidates below: 206 across 11 menus.

## File (31)

- Batch
- Browse
- Close
- Delete
- Exit
- Export
- Export Frames
- Find Name
- Import
- New
- New Template
- Open
- Open Image
- Open Template or
- Preferences
- Preferences CMYK Conversion Preferences to
- Print
- Print Layout
- Print Setup
- Recent Files
- Revert
- Save
- Save As
- Save Copy As
- Save Template
- Script
- Send
- Sort
- Template locations
- Update Thumbnails
- Workspace

## Edit (32)

- Break
- Break (Ctrl+K
- Cell Placement
- Clear
- Close
- Close (Ctrl+Shift+C
- Copy
- Copy Merged
- Copy or
- Cut
- Delete
- Empty Clipboard
- Fill Template
- Invert Selection
- Join
- Merge
- Merge (Ctrl + M
- Paste
- Paste as New Layer
- Redo
- Remove
- Repeat
- Resize
- Select All
- Select None
- Set selected cells
- Set selected cells elliptical
- Undo
- Undo (Ctrl Z
- Undo /
- Undo / Redo
- Update Back

## View (24)

- Change Grid
- Current Only
- Customize
- Customize to
- Docking Options
- Full Screen Edit
- Full Screen Preview
- Grid
- Guides
- Invert
- Layers palette
- Magnifier
- Magnifier again
- Materials palette
- Options
- Palette
- Palettes
- Preview
- Rulers
- Show Grid
- Snap
- Stretch
- Toolbars
- Zoom

## Image (24)

- Add Borders
- Arithmetic
- Canvas Size
- Combine Channel
- Count Image Colors
- Crop
- Decrease Color Depth
- Delete
- Delete Alpha Channel
- Flip
- Grey Scale
- Image Information
- Image Information to
- Increase Color Depth
- Mirror
- Palette
- Picture Frame
- Remove
- Resize
- Resize (Shift + S
- Rotate
- Split
- Split Channel
- Watermarking

## Adjust (17)

- Add/ Remove Noise
- Add/Remove Noise
- Automatic Contrast Enhancement
- Automatic Saturation Enhancement
- Blur
- Brightness
- Brightness and
- Brightness/Contrast
- Color
- Color Balance
- Hue
- Negative Image
- One Step Photo Fix
- Photo Fix
- Red Eye Removal
- Sharpness
- Softness

## Effects (13)

- Art Media Effects
- Artistic
- Artistic Effects
- Distortion Effects
- Edge Effects
- Effect Browser
- Geometric Effects
- Illumination Effects
- Image Effects
- Posterize
- Reflection Effects
- Texture Effects
- User Defined

## Layers (26)

- Arrange
- Convert
- Delete
- Dry Art Media layer
- Duplicate
- Invert Mask/Adjustment
- Load/Save Mask
- Load/Save Masks
- Matting
- Merge
- New
- New Adjustment Layer
- New Art Media layer
- New Layer Group
- New Mask
- New Mask Layer
- New Raster Layer
- New Vector Layer
- Promote
- Promote Background
- Promote Background Layer
- Properties
- Ungroup Layers
- View
- View Overlay
- Wet Art Media layer

## Objects (12)

- Align
- Arrange
- Convert Text
- Detach Object
- Edit
- Fit Text
- Group
- Make Same Size
- Node Type
- Properties
- Transform Selected Nodes
- Ungroup

## Selections (15)

- Clip
- Defloat
- Float
- From Mask
- From Vector Object
- Hide Marquee
- Invert
- Load
- Load/Save Selection
- Load/Save Selections
- Modify
- Promote
- Promote Selection
- Select All
- Select None

## Window (7)

- Cascade
- Close All
- Duplicate
- Fit
- New Window
- Tabbed Documents
- Tile Vertically

## Help (5)

- About Paint Shop Pro
- Check
- Context Help
- Help Topics
- Keyboard Map

