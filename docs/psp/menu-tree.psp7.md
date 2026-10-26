# The Paint Shop Pro 7 menu tree, transcribed

Every top-level menu of **Jasc Paint Shop Pro 7.04** (10th Anniversary Edition, the build from the
`psp-704-ae` ISO, i.e. `PSP704_AE.iso`), item by item, including separators, as it appears in real
screenshots. The build ran on Windows XP in VirtualBox; the captures were taken on 2026-10-25.

Labels, their order, the printed shortcut text, enabled/greyed state and submenu membership are
facts read off the captures. Jasc's menu artwork (icons, bitmaps) is **not** reproduced here, and no
text is copied from the manuals or format specs.

The PNGs are in the gitignored `docs/psp/reference/psp7-ui/` (index: `docs/psp/psp7-ui-index.md`);
each section cites the capture it was read from.

## Conventions used below

- One row per menu item, separators included, numbered in menu order.
- `Label` is printed as PSP prints it. `...` is PSP's three-dot ellipsis; `---` is a separator row.
  Accelerator underlines are not recorded.
- `Shortcut` is the printed text, PSP's order (`Shift+Ctrl+...`, not `Ctrl+Shift+...`).
- `Kind`: action | checkbox | radio | submenu | separator | window-list-entry.
- `Notes`: `disabled` = greyed in that capture; `checked` = check mark drawn; for a submenu the
  flyout contents are inlined. A greyed item draws no flyout arrow, so a greyed submenu is marked
  `disabled` even though its arrow is missing.
- Document state in every capture: a 300x300 image, 16.7M colours (24 bit), one layer, window title
  `Jasc Paint Shop Pro - Image2`, status bar `Image: 300 x 300 x 16 Million - 352.6 KBytes`
  (`menu-00-bar-with-doc.png`). `dialog-new-image.png` shows the New Image defaults behind that:
  300 x 300 pixels, 28.000 Pixels/cm, background Transparent, 16.7 Million Colors (24 Bit),
  Memory Required 352.6 KBytes.

## File

Screenshot: `menu-01-file.png`. Present: with and without a document.

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `New...` | Ctrl+N | action | |
| 2 | `Open...` | Ctrl+O | action | |
| 3 | `Browse...` | Ctrl+B | action | |
| 4 | `Close` | | action | |
| 5 | `Revert...` | | action | disabled |
| 6 | --- | | separator | |
| 7 | `Save` | Ctrl+S | action | |
| 8 | `Save As...` | F12 | action | |
| 9 | `Save Copy As...` | Ctrl+F12 | action | |
| 10 | `Workspace` | | submenu | flyout in `menu-01-file-workspace.png`: Load... (Shift+Alt+L), Save... (Shift+Alt+S), Delete... (Shift+Alt+D), ---, Recent Workspace (submenu, disabled, no arrow drawn) |
| 11 | `Delete` | Ctrl+Del | action | disabled |
| 12 | `Send...` | | action | enabled; OEM-style entry, see Observations |
| 13 | --- | | separator | |
| 14 | `Import` | | submenu | flyout in `menu-01-file-import.png`: Screen Capture, TWAIN, Digital Camera, Plug-in Import — all four are submenus with no capture of their own |
| 15 | `Export` | | submenu | flyout in `menu-01-file-export.png`: Image Slicer..., Image Mapper..., ---, JPEG Optimizer..., GIF Optimizer..., PNG Optimizer..., ---, Picture Tube..., Shape... (disabled), StudioAvenue.com..., Plug-in Export (submenu) |
| 16 | --- | | separator | |
| 17 | `Page Setup...` | | action | |
| 18 | `Print Preview` | | action | |
| 19 | `Print...` | Ctrl+P | action | |
| 20 | `Print Multiple Images...` | | action | OEM-style entry, see Observations |
| 21 | --- | | separator | |
| 22 | `Jasc Software Products` | | submenu | flyout in `menu-01-file-jasc.png`: Launch Animation Shop, Launch Image Robot (disabled), Launch Media Center Plus, Launch Jasc WebDraw (disabled) |
| 23 | `Batch Conversion...` | | action | |
| 24 | `Preferences` | | submenu | flyout in `menu-01-file-preferences.png`: General Program Preferences..., CMYK Conversion Preferences..., File Format Preferences..., File Format Associations..., File Locations..., Color Management..., Monitor Gamma..., Autosave Settings... |
| 25 | --- | | separator | |
| 26 | `Recent File` | | submenu | empty list: greyed, and no arrow is drawn. With entries, PSP replaces this row with the files themselves, inline and numbered (`menu-01-file-recent.png`: `1 rgbtest`, `2 C:\corpus'rgb-300`, each a plain action; the machine's own file list, not a fixed label) |
| 27 | --- | | separator | |
| 28 | `Exit` | | action | |

Without a document (`menu-01-file-nodoc.png`) the menu has 14 rows and 4 of the 6 separators:
`New...` (Ctrl+N), `Open...` (Ctrl+O), `Browse...` (Ctrl+B), `Workspace` >, ---, `Import` >, ---,
`Jasc Software Products` >, `Batch Conversion...`, `Preferences` >, ---, `Recent File` (disabled), ---,
`Exit`. Absent in that state: `Close`, `Revert...`, `Save`, `Save As...`, `Save Copy As...`,
`Delete`, `Send...`, `Export`, `Page Setup...`, `Print Preview`, `Print...`,
`Print Multiple Images...`.

> **Capture note:** `menu-01-file-recent.png` shows the File menu *after* a document was saved, so
> the recent-file list is populated and drawn inline (see row 26). With an empty list the same menu
> shows a single greyed `Recent File` row and no arrow (`menu-01-file.png`).
>
> **Capture gap:** the four `File > Import` flyouts (Screen Capture, TWAIN, Digital Camera,
> Plug-in Import) and `File > Export > Plug-in Export` are not captured; only their parent rows are
> visible, with flyout arrows.

## Edit

Screenshot: `menu-02-edit.png`. Present: in the bar in both states; no capture exists of this menu without a document, so the table below is the state with one open.

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `Undo Unavailable` | Ctrl+Z | action | disabled; the label itself reads "Undo Unavailable" |
| 2 | `Redo` | Ctrl+Alt+Z | action | disabled |
| 3 | `Repeat` | Ctrl+Y | action | disabled |
| 4 | `Command History...` | Shift+Ctrl+Z | action | disabled |
| 5 | --- | | separator | |
| 6 | `Cut` | Ctrl+X | action | |
| 7 | `Copy` | Ctrl+C | action | |
| 8 | `Copy Merged` | Shift+Ctrl+C | action | disabled |
| 9 | `Paste` | | submenu | flyout in `menu-02-edit-paste.png`: As New Image (Ctrl+V), As New Layer (Ctrl+L, disabled), As New Selection (Ctrl+E, disabled), As Transparent Selection (Shift+Ctrl+E, disabled), Into Selection (Shift+Ctrl+L, disabled), AS Animation as Multiple Images (disabled), As New Vector Selection (Ctrl+G, disabled) |
| 10 | `Clear` | Del | action | |
| 11 | `Update Back to Animation Shop` | | action | disabled |
| 12 | --- | | separator | |
| 13 | `Empty` | | submenu | flyout in `menu-02-edit-empty.png`: Clipboard (disabled), Command History (disabled) |

`menu-02-edit-empty.png` and `menu-02-edit-paste.png` are the same Edit menu with the `Empty` and
`Paste` flyouts open; no Edit items differ between the three captures.

## View

Screenshot: `menu-03-view.png`. Present: in the bar in both states; no capture exists of this menu without a document, so the table below is the state with one open.

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `Full Screen Edit` | Shift+A | action | |
| 2 | `Full Screen Preview` | Shift+Ctrl+A | action | |
| 3 | `Normal Viewing (1:1)` | Ctrl+Alt+N | action | disabled |
| 4 | `Zoom In By 1` | | action | |
| 5 | `Zoom In By 5` | | action | |
| 6 | `Zoom Out By 1` | | action | |
| 7 | `Zoom Out By 5` | | action | |
| 8 | `Preview In Web Browser...` | | action | |
| 9 | --- | | separator | |
| 10 | `Rulers` | Ctrl+Alt+R | checkbox | no check mark drawn |
| 11 | `Grid` | Ctrl+Alt+G | checkbox | no check mark drawn |
| 12 | `Guides` | | checkbox | no check mark drawn |
| 13 | `Change Grid and Guide Properties...` | | action | |
| 14 | --- | | separator | |
| 15 | `Snap To Grid` | | checkbox | disabled; no check mark drawn |
| 16 | `Snap To Guides` | | checkbox | disabled; no check mark drawn |
| 17 | --- | | separator | |
| 18 | `ToolBars...` | | action | |

## Image

Screenshot: `menu-04-image.png`. Present: with a document only (absent from `menu-00-bar.png`).

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `Flip` | Ctrl+I | action | |
| 2 | `Mirror` | Ctrl+M | action | |
| 3 | `Rotate...` | Ctrl+R | action | |
| 4 | `Crop to Selection` | Shift+R | action | disabled (no selection active) |
| 5 | `Canvas Size...` | | action | |
| 6 | `Resize...` | Shift+S | action | |
| 7 | --- | | separator | |
| 8 | `Image Information...` | Shift+I | action | |
| 9 | --- | | separator | |
| 10 | `Arithmetic...` | | action | |
| 11 | `Add Borders...` | | action | |
| 12 | `Picture Frame...` | | action | |
| 13 | `Watermarking` | | submenu | flyout in `menu-04-image-watermarking.png`: Embed Watermark..., Read Watermark... |

## Effects

Screenshot: `menu-05-effects.png`. Present: with a document only (absent from `menu-00-bar.png`).

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `Effect Browser...` | | action | |
| 2 | --- | | separator | |
| 3 | `Blur` | | submenu | flyout in `menu-05-effects-blur.png`: Average..., Blur, Blur More, Gaussian Blur..., Motion Blur..., Soften, Soften More |
| 4 | `Sharpen` | | submenu | flyout in `menu-05-effects-sharpen.png`: Sharpen, Sharpen More, Unsharp Mask... |
| 5 | `Edge` | | submenu | flyout in `menu-05-effects-edge.png`: Dilate, Enhance, Enhance More, Erode, Find All, Find Horizontal, Find Vertical, Trace Contour |
| 6 | `Noise` | | submenu | flyout in `menu-05-effects-noise.png`: Add..., Despeckle, Edge Preserving Smooth..., Median Filter..., Salt And Pepper Filter..., Texture Preserving Smooth... |
| 7 | `Enhance Photo` | | submenu | flyout in `menu-05-effects-enhance-photo.png`: Automatic Color Balance..., Automatic Contrast Enhancement..., Automatic Saturation Enhancement..., ---, Deinterlace..., JPEG Artifact Removal..., Moiré Pattern Removal..., ---, Automatic Small Scratch Removal..., Clarify..., Fade Correction..., Manual Color Correction..., Red-eye Removal... |
| 8 | --- | | separator | |
| 9 | `3D Effects` | | submenu | flyout in `menu-05-effects-3d.png`: Buttonize..., Chisel..., Cutout..., Drop Shadow..., Inner Bevel..., Outer Bevel... (disabled) |
| 10 | `Artistic Effects` | | submenu | flyout in `menu-05-effects-artistic.png`: Aged Newspaper..., Black Pencil..., Brush Strokes..., Charcoal..., Chrome..., Colored Chalk..., Colored Edges..., Colored Foil..., Colored Pencil..., Contours..., Enamel..., Glowing Edges..., Hot Wax Coating, Neon Glow..., Pencil..., Sepia..., Topography... |
| 11 | `Geometric Effects` | | submenu | flyout in `menu-05-effects-geometric.png`: Circle, CurlyQs..., Cylinder - Horizontal..., Cylinder - Vertical..., Page Curl..., Pentagon, Perspective - Horizontal..., Perspective - Vertical..., Pinch..., Pixelate..., Punch..., Ripple..., Skew..., Spiky Halo..., Twirl..., Warp..., Wave..., Wind... |
| 12 | `Illumination Effects` | | submenu | flyout in `menu-05-effects-illumination.png`: Sunburst..., Lights... |
| 13 | `Reflection Effects` | | submenu | flyout in `menu-05-effects-reflection.png`: Feedback..., Kaleidoscope..., Pattern..., Rotating Mirror... |
| 14 | `Texture Effects` | | submenu | flyout in `menu-05-effects-texture.png`: Blinds..., Emboss, Fine Leather..., Fur..., Mosaic - Antique..., Mosaic - Glass..., Polished Stone..., Rough Leather..., Sandstone..., Sculpture..., Soft Plastic..., Straw-wall..., Texture..., Tiles..., Weave... |
| 15 | --- | | separator | |
| 16 | `User Defined...` | | action | |
| 17 | `Use last plug-in again` | | action | disabled |
| 18 | `Plug-in Filters` | | submenu | flyout in `menu-05-effects-plugins.png`: Eye Candy 3.1, Eye Candy 4000, Eye Candy 4000 Demo, Flaming Pear, Virtual Painter, Virtual Painter (Demo) — six submenus, all enabled |

The four long flyouts (Artistic with 17 entries, Geometric with 18, Texture with 15, Enhance Photo
with 13) end at their last item with no scroll arrow above or below it, so the captures show those
lists complete.

> **Capture gap:** `Effects > Plug-in Filters` nests one more level per vendor (Eye Candy 3.1,
> Eye Candy 4000, Eye Candy 4000 Demo, Flaming Pear, Virtual Painter, Virtual Painter (Demo)); none
> of those six flyouts is captured. The six names are installed third-party plug-ins on this VM, not
> Jasc effects.

## Colors

Screenshot: `menu-06-colors.png`. Present: with a document only (absent from `menu-00-bar.png`).

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `Adjust` | | submenu | flyout in `menu-06-colors-adjust.png`: Brightness/Contrast... (Shift+B), Channel Mixer..., Color Balance..., Curves..., Gamma Correction... (Shift+G), Highlight/Midtone/Shadow... (Shift+M), Hue/Saturation/Lightness... (Shift+H), Hue Map..., Levels..., Red/Green/Blue... (Shift+U), Threshold... |
| 2 | `Colorize...` | Shift+L | action | |
| 3 | `Grey Scale` | | action | |
| 4 | `Histogram Functions` | | submenu | flyout in `menu-06-colors-histogram.png`: Equalize (Shift+E), Histogram Adjustment... (Shift+Ctrl+H), Stretch (Shift+T) |
| 5 | `Negative Image` | | action | |
| 6 | `Posterize...` | Shift+Z | action | |
| 7 | `Solarize...` | | action | |
| 8 | --- | | separator | |
| 9 | `Split Channel` | | submenu | flyout in `menu-06-colors-split.png`: Split to RGB, Split to HSL, Split to CMYK |
| 10 | `Combine Channel` | | submenu | flyout in `menu-06-colors-combine.png`: Combine from RGB..., Combine from HSL..., Combine from CMYK... |
| 11 | --- | | separator | |
| 12 | `Edit Palette...` | Shift+P | action | disabled |
| 13 | `Load Palette...` | Shift+O | action | |
| 14 | `Save Palette...` | | action | disabled |
| 15 | `Set Palette Transparency...` | Shift+Ctrl+V | action | |
| 16 | `View Palette Transparency` | Shift+V | action | disabled |
| 17 | --- | | separator | |
| 18 | `Count Colors Used` | | action | |
| 19 | `Decrease Color Depth` | | submenu | flyout in `menu-06-colors-decrease-depth.png`: 2 Colors (1 bit)... (Shift+Ctrl+1), 16 Colors (4 bit)... (Shift+Ctrl+2), 256 Colors (8 bit)... (Shift+Ctrl+3), 32K Colors (24 bit)... (Shift+Ctrl+4), 64K Colors (24 bit)... (Shift+Ctrl+5), ---, X Colors (4/8 bit)... (Shift+Ctrl+6) |
| 20 | `Increase Color Depth` | | submenu | flyout in `menu-06-colors-increase-depth.png`: 16 Colors (4 bit) (Shift+Ctrl+8), 256 Colors (8 bit) (Shift+Ctrl+9), 16 Million Colors (24 bit) (Shift+Ctrl+0) |

`32K Colors (24 bit)...` and `64K Colors (24 bit)...` are printed exactly like that (both say
24 bit). The last `Decrease Color Depth` entry begins with the glyph `X`, printed without a digit.

## Layers

Screenshot: `menu-07-layers.png`. Present: with a document only (absent from `menu-00-bar.png`).

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `New Raster Layer...` | | action | |
| 2 | `New Vector Layer...` | | action | |
| 3 | `New Adjustment Layer` | | submenu | flyout in `menu-07-layers-new-adjustment.png`: Brightness/Contrast..., Channel Mixer..., Color Balance..., Curves..., Hue/Saturation/Lightness..., Invert..., Levels..., Posterize..., Threshold... |
| 4 | --- | | separator | |
| 5 | `Duplicate` | | action | |
| 6 | `Delete` | | action | disabled; the document has a single layer |
| 7 | `Properties...` | | action | |
| 8 | `Matting` | | submenu | flyout in `menu-07-layers-matting.png`: Defringe..., Remove Black Matte, Remove White Matte — all enabled |
| 9 | --- | | separator | |
| 10 | `Arrange` | | submenu | flyout in `menu-07-layers-arrange.png`: Bring to Top, Move Up, Move Down, Send to Bottom — all four disabled |
| 11 | `View` | | submenu | flyout in `menu-07-layers-view.png`: Current Only (radio, disabled), All (radio), None (radio), Invert (radio), Show Group (disabled), Hide Group (disabled); no radio dot is drawn |
| 12 | `Merge` | | submenu | flyout in `menu-07-layers-merge.png`: Merge All (Flatten), Merge Visible (disabled) |
| 13 | --- | | separator | |
| 14 | `Convert to Raster Layer` | | action | disabled |
| 15 | `Promote to Layer` | | action | disabled |
| 16 | --- | | separator | |
| 17 | `Layer 1 - "Layer1"` | Ctrl+1 | window-list-entry | checked (the active layer); label ends with the layer name in double quotes |

Row 17 is the layer list inside the menu: one row per layer, check mark on the current one, with the
document's numbering (`Layer 1`) and the layer's own name (`"Layer1"`).

## Objects

Screenshot: `menu-08-objects.png`. Present: with a document only (absent from `menu-00-bar.png`).

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `Align` | | submenu | flyout in `menu-08-objects-align.png`: Top, Bottom, Left, Right, Vertical Center, Horizontal Center, Center in Canvas, Horz. Center in Canvas, Vert. Center in Canvas — all nine disabled |
| 2 | `Distribute` | | submenu | enabled; flyout not captured |
| 3 | `Make Same Size` | | submenu | enabled; flyout not captured |
| 4 | `Arrange` | | submenu | flyout in `menu-08-objects-arrange.png`: Bring to Top, Move Up, Move Down, Send to Bottom — all four disabled |
| 5 | `Group` | | action | disabled |
| 6 | `UnGroup` | | action | disabled; capital `G` as printed |
| 7 | --- | | separator | |
| 8 | `Fit Text to Path` | | action | disabled |
| 9 | `Convert Text to Curves` | | submenu | flyout in `menu-08-objects-text-to-curves.png`: As Single Shape (disabled), As Character Shapes (disabled) |

> **Capture gap:** no flyout capture for `Objects > Distribute` or `Objects > Make Same Size`.

## Selections

Screenshot: `menu-09-selections.png`. Present: with a document only (absent from `menu-00-bar.png`).

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `Select All` | Ctrl+A | action | |
| 2 | `Select None` | Ctrl+D | action | disabled |
| 3 | `From Mask` | Shift+Ctrl+S | action | disabled |
| 4 | `From Vector Object` | Shift+Ctrl+B | action | disabled |
| 5 | `Invert` | Shift+Ctrl+I | action | disabled |
| 6 | `Matting` | | submenu | flyout in `menu-09-selections-matting.png`: Defringe... (disabled), Remove Black Matte (disabled), Remove White Matte (disabled) |
| 7 | `Modify` | | submenu | flyout in `menu-09-selections-modify.png`: Contract... (disabled), Expand... (disabled), Feather... (Ctrl+H, disabled), Grow Selection (disabled), Select Similar (disabled), Transparent Color... (Ctrl+T, disabled) |
| 8 | `Hide Marquee` | Shift+Ctrl+M | action | |
| 9 | --- | | separator | |
| 10 | `Convert to Seamless Pattern` | | action | disabled |
| 11 | `Promote To Layer` | Shift+Ctrl+P | action | disabled; capital `T` as printed |
| 12 | --- | | separator | |
| 13 | `Load From Disk...` | | action | |
| 14 | `Load From Alpha Channel...` | | action | |
| 15 | `Save To Disk...` | | action | disabled |
| 16 | `Save To Alpha Channel...` | | action | disabled |
| 17 | --- | | separator | |
| 18 | `Float` | Ctrl+F | action | disabled |
| 19 | `Defloat` | Shift+Ctrl+F | action | disabled |

## Masks

Screenshot: `menu-10-masks.png`. Present: with a document only (absent from `menu-00-bar.png`).

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `New` | | submenu | flyout in `menu-10-masks-new.png`: Hide All (Shift+Y), Show All, ---, Hide Selection (disabled), Show Selection (disabled), ---, From Image... |
| 2 | `Delete` | | action | disabled |
| 3 | `Invert` | Shift+K | action | disabled |
| 4 | `Edit` | Ctrl+K | action | disabled |
| 5 | `View Mask` | Ctrl+Alt+V | action | |
| 6 | --- | | separator | |
| 7 | `Load From Disk...` | | action | |
| 8 | `Load From Alpha Channel...` | | action | |
| 9 | `Save To Disk...` | | action | disabled |
| 10 | `Save To Alpha Channel...` | | action | disabled |

## Window

Screenshot: `menu-11-window.png`. Present: with a document only (absent from `menu-00-bar.png`).

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `New Window` | Shift+W | action | |
| 2 | --- | | separator | |
| 3 | `Cascade` | | action | |
| 4 | `Tile Horizontally` | | action | |
| 5 | `Tile Vertically` | | action | |
| 6 | `Close All` | | action | |
| 7 | --- | | separator | |
| 8 | `Duplicate` | Shift+D | action | |
| 9 | `Fit to Image` | Ctrl+W | action | |
| 10 | --- | | separator | |
| 11 | `1 Image2 [1:1] (Layer1)` | | window-list-entry | checked (active window); printed as document number, file name, zoom in brackets, active layer in parentheses |

## Help

Screenshot: `menu-12-help.png`. Present: in the bar in both states; the capture is with a document open.

| # | Label | Shortcut | Kind | Notes |
|---|---|---|---|---|
| 1 | `Tip of the Day...` | | action | |
| 2 | --- | | separator | |
| 3 | `Context Help...` | Shift+F1 | action | |
| 4 | `Help Topics...` | | action | |
| 5 | `Product Tour` | | action | |
| 6 | `Tutorials` | | action | |
| 7 | `Jasc Software Online` | | submenu | flyout in `menu-12-help-online.png`: Jasc Software Web Site, Support Center, Jasc StudioAvenue.com, Register product online, Check for Updates, Email Technical Support... |
| 8 | --- | | separator | |
| 9 | `About Paint Shop Pro...` | | action | |

`menu-00-bar.png` (pass A) shows `File Edit View Help` in the bar, so this menu also exists without a
document; the contents below are transcribed from `menu-12-help.png`, captured with the document
open.

## Observations

**Menu bar.** With a document (`menu-00-bar-with-doc.png`) the bar is, in order: File, Edit, View,
Image, Effects, Colors, Layers, Objects, Selections, Masks, Window, Help — 12 menus. Without a
document (`menu-00-bar.png`) it is File, Edit, View, Help — 4 menus.

**Menus that exist only with a document:** Image, Effects, Colors, Layers, Objects, Selections,
Masks, Window (8 of the 12). They are absent from the bar entirely, not greyed; none of the four
remaining top-level items is greyed in either state. File is captured in both states and keeps the
same items except for the rows listed below; Help appears in the bar without a document
(`menu-00-bar.png`) but was only opened with one (`menu-12-help.png`).

**File shrinks from 28 rows to 14** without a document, and the 12 dropped rows are exactly the
document-scoped commands: Close, Revert..., Save, Save As..., Save Copy As..., Delete, Send...,
Export, Page Setup..., Print Preview, Print..., Print Multiple Images.... Import, Workspace,
Preferences, the Jasc block, Recent File and Exit stay. The separator layout changes with them, so
the no-document menu keeps only 4 separators against 6.

**OEM-ish entries.** `File > Send...` (row 12, enabled) and `File > Print Multiple Images...`
(row 20, enabled) sit inline in Jasc's groups, without any separator or other marker setting them
apart: Send... follows `Delete` and precedes the Import/Export separator; Print Multiple Images...
follows `Print...` and precedes the separator before the Jasc block. Their glyphs (a small device/fax
and a multi-page printer) are unlike the rest of Jasc's menu icons. `File > Export >
StudioAvenue.com...` and the `Jasc Software Products` flyout's four "Launch ..." entries are the same
kind of bundled external products.

**Ordering.** Effects and Colors are grouped by separators into command families, and the flyouts of
those families are alphabetical: Blur, Sharpen, Edge, Noise and Geometric/Artistic/Texture effect
names, plus `Layers > New Adjustment Layer` and `Colors > Adjust`. Three exceptions are visible: the
third group of `Effects > Enhance Photo` (Automatic Small Scratch Removal..., Clarify..., Fade
Correction..., Manual Color Correction..., Red-eye Removal...) is not alphabetical; `Colors > Adjust`
prints `Hue/Saturation/Lightness...` before `Hue Map...`; and `Effects > Illumination Effects` lists
Sunburst... before Lights....

**Repeated names, different contents.** `Matting` exists in both Layers and Selections with the same
three entries (Defringe..., Remove Black Matte, Remove White Matte): in Layers all three are enabled,
in Selections all three are greyed. `Arrange` exists in both Layers and Objects with the same four
entries (Bring to Top, Move Up, Move Down, Send to Bottom), all eight greyed in this state. Both
`Objects > Align` and `Selections > Modify` are greyed in full.

**Greyed submenu, no arrow.** `File > Recent File` and `File > Workspace > Recent Workspace` are
both greyed and drawn without the flyout triangle, which is how PSP draws a disabled submenu.

**Check marks.** A check mark is drawn on exactly two rows in the whole tree: `Layers` row 17
(`Layer 1 - "Layer1"`, Ctrl+1) and `Window` row 11 (`1 Image2 [1:1] (Layer1)`). No check mark appears
on `View > Rulers`, `Grid`, `Guides`, `Snap To Grid` or `Snap To Guides`, and the `Layers > View`
modes carry only bitmap icons in the marker column, so the on/off state of those items cannot be
read from these captures.

**Labels to be careful with when wiring commands:** `Undo Unavailable` (the undo item when nothing
is undoable), `AS Animation as Multiple Images` (capital `AS`), `UnGroup`, `Promote To Layer`,
`Moiré Pattern Removal...`, `32K Colors (24 bit)...` / `64K Colors (24 bit)...`,
`X Colors (4/8 bit)...`, `Layer 1 - "Layer1"`, `Preview In Web Browser...`, `Grey Scale`.

**Dynamic labels.** The undo items are not fixed words: with everything selected, Edit's first row
reads `Undo Select All` (Ctrl+Z) and the third `Repeat Select All` (see `menu-01-file-recent.png`,
which happens to show the Edit menu). `Undo Unavailable` in `menu-02-edit.png` is the same row with
nothing to undo. Any catalog entry must therefore carry a label *template*, not a literal.

**Recent files are inline.** `File > Recent File` is a greyed, arrowless row only while the list is
empty. Once files exist the row disappears and the files are listed in its place, numbered from 1,
each a plain action (`menu-01-file-recent.png`, taken after saving a document).

**State changes with a selection.** The `*-selection.png` set (pass C2, everything selected) differs
from this set in item enabling only: `Image > Crop To Selection` is enabled with a selection and
greyed without one. Compare the two files per menu before writing an `enabled` predicate; do not
assume the disabled states in the tables above hold when a selection exists.

**Capture inventory note.** Every listed PNG was used except `menu-01-file-recent.png`, which shows
the File menu with a populated recent list rather than a `Recent File` flyout, and
`dialog-new-image.png`, a dialog quoted in the header for the default values. `menu-02-edit.png`,
`menu-02-edit-paste.png` and `menu-02-edit-empty.png` show the same Edit menu, differing only in
which flyout is open.
