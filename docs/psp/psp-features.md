# PSP feature inventory and parity plan

Target behaviour: **Jasc Paint Shop Pro 7.04** (2001), with PSP 9 as tie-breaker when 7 is
ambiguous. This file is the working checklist. Status tags:

- **[base]** PhotoCraft already has it; reskin/rename only.
- **[adapt]** Exists in the base but behaves like Photoshop; needs PSP semantics.
- **[build]** Not in the base; we implement it.
- **[defer]** Out of v1 scope.

Priority: **P0** = v0.1 must have; **P1** = v0.x; **P2** = v1.0 / later.

> The item-by-item menu tree is now **observed, not extracted from the manual**: see
> `docs/psp/menu-tree.psp7.md` (12 menus, 152 items, from PSP 7.04 running in the reference VM).
> The tables below stay family-level and deliberately generous: every row is a work item.

## 1. Application shell and workspace

| Feature | PSP behaviour | Status | Prio |
|---|---|---|---|
| Menu bar | File, Edit, View, Image, Adjust, Effects, Selections, Layers, Objects, Window, Help | [adapt] replace catalog | P0 |
| Tool palette | Vertical strip, left; tool groups with flyouts | [adapt] | P0 |
| Color palette | Foreground/background swatches, stroke and fill style flyouts (solid / gradient / texture / null) | [build] | P0 |
| Layer palette | Right dock; blend mode, opacity, lock, visibility, groups, masks | [base] restyle | P0 |
| Tool Options window | Context-sensitive per-tool settings, "lock" per setting | [adapt] | P0 |
| Overview window | Small navigator with viewport rectangle | [build] | P1 |
| Histogram palette | Live histogram, channel selector | [base] | P1 |
| Dockable / roll-up palettes | Palettes dock, collapse to title bar, float | [base] egui_dock | P0 |
| Status bar | Cursor position, selection size, zoom, memory, hints | [base] | P1 |
| Rulers, grid, guides | Toggle, snap to grid/guides/objects | [base] | P1 |
| Full screen preview | Ctrl+Shift+A, any key returns | [build] | P1 |
| Keyboard shortcuts | PSP defaults, remappable | [adapt] | P0 |
| Splash / About | PSP-style, our branding | [adapt] | P2 |

## 2. Signature workflows (the differentiators)

| Feature | PSP behaviour | Status | Prio |
|---|---|---|---|
| **Browser** | File > Browse: folder tree + thumbnail grid, open/rename/delete/copy/info, thumbnail cache | [build] | P0 |
| Browser cache | `pspbrwse.jbf` semantics (optional import/export) | [build] | P2 |
| **Workspaces** | Save/load layout *and* open documents with zoom/scroll; default workspaces | [adapt] extend layout-only | P0 |
| Recent files/images | Menu list, clear | [base] | P1 |
| Picture Tubes | `.tub` cell grids, click/spray placement, step size, scale, rotation, selection mode | [build] | P1 |
| Stroke/fill styles | Per-tool, lockable, gradient/texture/null | [build] | P1 |
| Picture frames | `.pfr` frames applied around an image | [build] | P2 |
| Scripts | PSP's Python-ish scripting; we expose the command engine + a script runner | [adapt] | P2 |
| Batch conversion | Folder batch with presets, rename rules | [base] CLI/batch exists | P1 |

## 3. Tools

| Group | Items | Status | Prio |
|---|---|---|---|
| Selection | Rectangle, ellipse, freehand lasso, point-to-point lasso, magic wand, moving marquee, selection from mask/channel | [base] | P0 |
| Painting | Paint brush, airbrush, pencil, eraser, flood fill, dropper, clone brush, retouch (smudge, push, lighten/darken, saturation up/down, emboss, soften, sharpen) | [base] partial | P0 |
| Drawing | Line, rectangle, ellipse, polygon, curve, vector shapes/text | [base] | P0 |
| Text | Floating, antialias, stroke + fill, vector text layer | [base] | P1 |
| Navigation | Pan, zoom, zoom marquee, overview | [base] | P0 |
| Other | Deformation (mesh warp), perspective correction, crop, straighten, red-eye, scratch remover, picture tube | [base] partial | P1 |
| Pen/tablet | Pressure, tilt, barrel button | [base] isolated tablet crate | P1 |

## 4. Menus (target tree, family level)

### File
New, Open, Open Recent, **Browse**, Save, Save As, Save Copy As, Revert, Close, Close All,
Workspace (Save / Load), Preferences (General, File Locations, File Format Preferences, File
Format Associations, Autosave, Undo, Transparency Grid, View), Import (scanner, camera), Export
(JPEG Optimizer, GIF Optimizer, PNG Optimizer, Picture Tube, Image Slicer, frames), Print / Print
Setup, Batch Conversion, Exit. **[adapt] + [build] for optimizers/slicer/browser.**

### Edit
Undo, Redo, History, Cut, Copy, Copy Merged, Paste (as new image / as new layer / into selection),
Clear, Fill, Stroke, Repeat last command, Empty clipboard, Preferences. **[adapt]**

### View
Zoom in/out/to fit/actual, Full screen preview, Rulers, Grid, Guides, Snap, Toolbars, Palettes
(Layer, Tool Options, Color, Histogram, Overview, Script Output), Transparency grid, Show
selection. **[adapt] + [build]**

### Image
Flip, Mirror, Rotate (90 CW/CCW, 180, free, custom), Resize, Canvas size, Crop to selection,
Image information, Histogram, Greyscale, Increase/Decrease colour depth (16M/256/16/2 colours),
Split channel, Combine channels, Palette (edit, load, save, optimize), Arithmetic. **[base] partial**

### Adjust (PSP's differentiator menu)
Brightness/Contrast, Hue/Saturation/Lightness, Red/Green/Blue, Gamma, Highlight/Midtone/Shadow,
Curves, Levels, Colour balance, Channel mixer, Selective colour, Fade correction, Fill flash,
Backlight, Clarify, One-step photo fix, Automatic colour balance, Automatic contrast enhancement,
Automatic saturation enhancement, JPEG artifact removal, Moire pattern removal, Red-eye removal,
Digital camera noise removal, Manual colour correction. **[base] algorithms + [build] PSP command surface**

### Effects (families)
3D Effects (Buttonize, Chisel, Cutout, Drop Shadow, Inner Bevel, Outer Bevel), Artistic (Aged
Newspaper, Balls and Bubbles, Black Pencil, Brush Strokes, Coloured Chalk, Coloured Pencil,
Contours, Enamel, Fur, Hot Wax, Neon Glow, Oil Paint, Paste, Pen and Ink, Rough Leather,
Topography, Watercolour, Weave), Geometric (Cylinder, Displacement Map, Perspective, Pinch,
Pixelate, Punch, Ripple, Skew, Spiky Halo, Sphere, Twirl, Warp, Wave, Wind), Illumination (Lights,
Sunburst), Reflection (Feedback, Kaleidoscope, Pattern, Rotate, Wave), Texture (Blinds, Emboss,
Fine Leather, Mosaic, Polished Stone, Sandstone, Sculpture, Texture, Weave), Blur (Gaussian,
Motion, Radial, Zoom), Sharpen (Sharpen, Sharpen More, Unsharp Mask), Noise (Add, Despeckle, Edge
Preserving Smooth, Median, Salt and Pepper), Edge (Enhance, Enhance More, Find Edges, Trace
Contour), Photo Effects (Alien Skin-ish one-clicks; verify list). **[adapt] pipeline + [build] each effect; oracle tests**

### Selections
Select All, None, Invert, Modify (expand/contract/feather/smooth), Save to channel, Load from
channel, Selection info. **[base]**

### Layers
New (raster/vector/adjustment), Duplicate, Delete, Merge (down, visible, flatten), Group, Arrange,
Align, Distribute, Blend modes, Opacity, Lock, Mask (add/delete/apply), Layer styles, Rasterize,
Convert to vector. **[base] rename/restyle**

### Objects
PSP's vector objects: shapes and text as objects, property dialogs, arrange, align, convert to
raster, node editing. **[base] vector crate; [adapt] UX**

### Window
New window, Cascade, Tile, Arrange icons, open image list, palette toggles, Save workspace.
**[adapt]**

### Help
Contents, Index, Tutorials, About. **[build]** (our docs)

## 5. File formats

| Format | Read | Write | Prio |
|---|---|---|---|
| `.psp` / `.pspimage` v3-v7 (PSP 5-9) | full: layers, masks, alpha, palette, RLE/LZ77/raw | PSP 5-7 compatible | P0 |
| `.psp` v8+ (PSP X and later) | best effort: skip unknown blocks, read composite + layers when shallow | no | P1 |
| `.tub`, `.jbr`, `.pspbrush`, `.jsl`, `.pfr` | yes | later | P1/P2 |
| `.pal`, gradients, masks | yes | yes | P1 |
| PSD/PSB | [base] | [base] | P1 |
| ORA / KRA / XCF / PDN | [base] | [base] partial | P2 |
| PNG, JPEG, TIFF, WebP, GIF, BMP, PCX, TGA, ICO | [base] most | [base] most | P0 |
| Camera RAW (CR2/NEF/ARW/DNG...) | [base] | no | P2 |
| EXR | [base] | [base] | P2 |
| PDF export | [base] print | P2 |

Status 2026-10-30 for the first row: the **container is read** -- signature, header, block walker
and typed block prefixes pass on twelve real PSP 7.04 files (`crates/psp-format`). Palette, layer
and channel *decoding* (and therefore "full: layers, masks, alpha") is still ahead, so the row
describes the target, not the current state.

## 6. Optimizers and wizards

| Feature | Status | Prio |
|---|---|---|
| JPEG Optimizer (quality, chroma subsampling, progressive, size estimate) | [adapt] export dialog | P1 |
| GIF Optimizer (palette, dithering, transparency, size estimate) | [build] | P1 |
| PNG Optimizer (bit depth, palette, interlace) | [base] partial | P2 |
| Image Slicer (grid/table export + HTML) | [build] | P2 |
| Batch conversion with presets | [base] CLI | P1 |
| Autosave + session recovery | [base] verify | P0 |

## 7. Explicitly deferred

- Animation Shop (multi-frame animation, onion skin, GIF assembly).
- Organizer / photo library, face tagging, cloud sync.
- Pantone/spot colour, CMYK separations beyond PSP 7's model.
- Photoshop plug-in host, Adobe Camera Raw parity.
- Anything requiring an account or network.

## 8. Parity accounting

We will mirror PhotoCraft's approach: a generated checklist (`psp-parity-checklist.md`) built from
our `psp_menu_catalog.rs` plus the command registry, so "how much of PSP do we have?" is a number,
not an opinion. Until that exists, count rows in this file.
