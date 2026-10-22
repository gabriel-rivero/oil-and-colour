# Investigation: PSP-style editor in Rust (paintshop-rs)

Date: 2026-10-21 (research phase)

## 1. Question
Is anyone already building a Rust (or modern) clone of Jasc Paint Shop Pro? If not, what's the best foundation to build one?

**Answer: Nobody is building a PSP clone.** The niche is open. Closest projects clone *other* editors (Photoshop, Paint.NET, Lightroom). PSP users on Linux forums (linuxmint, linuxquestions, askubuntu) consistently report no satisfactory native replacement — people keep PSP 4/7/9 running under Wine or Windows VMs.

## 2. Prior art (found, none is a PSP clone)

| Project | What it is | Stack | Relevance |
|---|---|---|---|
| **PhotoCraft** (storytold/photocraft) | Clean-room Photoshop reimpl, early alpha, ~66k stars, Apache-2.0 | Pure Rust, egui+eframe on wgpu, ~24 crates, ~700-command engine, CoW 256² tiles, CPU oracle + GPU compositor, PSD read/write, WASM build | **Best base.** Engine-first, UI swappable, commands wired to menus — closest architecture to replicate PSP's menu-driven feel |
| paint.software (Univers4craft) | Paint.NET clone for Linux | C++/Qt6 | Wrong target app (Paint.NET ≠ PSP) |
| OpenShop (ronreiter) | Photoshop-like editor, early dev | Rust engine + Qt6/QML via cxx-qt | Alternative base; less mature |
| C-Shop (stubbb) | Personal layer-based editor | Rust + Vulkan, 27 blend modes | Small personal tool |
| Arte Ogre (visorcraft) | Layered editor, "layers keep exact position" | egui + wgpu, sparse tiled CoW, 32-bit float linear, PSD/ORA, WASM+Lua plugins | Strong layer engine ideas |
| Graphite (GraphiteEditor) | Node-graph vector+raster editor | Rust→WASM, web-first, Tauri desktop planned | Different paradigm (nodes, not menus) — UX model conflicts with PSP |
| RapidRAW (CyberTimon) | Lightroom-style RAW editor | Rust+Tauri+WGSL, ~10k stars | Wrong genre (photo library/RAW dev) |
| Pinta / GIMP / Krita | Usual suggestions on forums | — | Users explicitly say "don't cut it" vs PSP |
| Fog Panther | Layer editor, CMYK, PSD | proprietary | Listed on AlternativeTo, paid |

## 3. Why PSP fans are stranded (forum evidence)
- linuxmint thread: PSP 4.15/7 user runs Wine because "GIMP and showFoto just don't cut it"; community answers = GIMP+G'MIC, Pinta, Wine in Flatpak sandbox, Windows VM
- linuxquestions (2004–2007): same story; "GIMP is a Photoshop-class tool, PSP was lighter and menu-simpler"
- askubuntu: heavy PSP users want *Workspaces* (save/reopen a whole session of open images + window layout) — nothing on Linux does this; digiKam/showFoto suggested but no session persistence
- PSP's identity per reviews/tutorials (vtc, pspug, doczz manual): Browser thumbnail manager, Tool Options window, Color Palette with styles+textures (stroke/fill flyout: solid/gradient/texture/null), Picture Tubes, one-click Enhance Photo, Effects menu families, GIF optimizer wizard, image slicing, Autosave, Repeat command, snap-to-grid/guides, red-eye removal, Animation Shop bundling

## 4. PSP file format (official spec acquired)
- Downloaded: `docs/psp/reference/psp-file-format-spec-7.pdf` — Corel "Paint Shop Pro (PSP) File Format Specification", May 2005, file format v7 (app version 9.01), 96 pages. Verified valid PDF.
- Key facts from spec: block-oriented ("~BK" block headers), main blocks = General Image Attributes (required), Extended Data, Tube Data, Creator Data, Composite Image Bank, Table Bank, Color Palette (paletted), Layer Bank (required), Selection, Alpha Channel Bank. Compression: uncompressed / RLE (packets: count>128 → repeat next byte (count-128)×; count<128 → copy count bytes) / LZ77 (PNG-style, no filters, contiguous stream only). Bit depths 1/4/8/24 (+greyscale). Layers ≤ 500. Layer data may include vector data, adjustment data, grouping, masks, alpha, EXIF, thumbnails, composite.
- File signature: `Paint Shop Pro Image File\n\x1a` padded to 32 bytes + 2-byte LE major (3=PSP5, 4=PSP6, 5=PSP7, 6=PSP8, 7=PSP9).
- Also useful: PSP palette `.pal/.psppalette` read/write already documented in AnyPalette.js (jspaint); jspaint (MIT) has palette loading reference code.
- LEADTOOLS docs: PSP v5/6/7 support incl. Vector Shapes layer (rasterized view).

## 5. Recommended architecture (from PhotoCraft's published design)
- Layered crates: engine (pure data document model + command engine) / algo / io+codecs / psd / ui-egui. Build-time layer enforcement.
- Two compositors: CPU reference oracle + wgpu GPU compositor, golden-tested against each other → port PSP's Effects to GPU with CPU oracle tests.
- Copy-on-write 256² sparse tiles → cheap undo, huge canvases (PSP was known for being light).
- egui keeps the "engine first, UI swappable" path open; egui_dock for the PSP-style dockable palettes (tool palette, color palette, layer palette, tool options).
- Command engine (~700 commands in PhotoCraft, every menu item = a command) maps 1:1 onto PSP's menu-driven UX (Effects → 3D/Artistic/Geometric/Illumination/Reflection/Texture; Colors → Adjust…; Image → Resize/Flip/Mirror/Rotate; Enhance Photo one-clicks).

## 6. PSP7 UI/UX inventory to replicate (from Getting-Started guide, pspug tips, doczz manual)
- Workspace: central canvas, Tool Palette (left), Color Palette + Styles/Textures (bottom), Tool Options window (context-sensitive, per-tool settings, lock option), Layer palette (right), Overview window (high-zoom navigation)
- **Browser**: File > Browse — folder thumbnail grid, open/delete/rename/info; this is PSP's killer feature GIMP lacks
- **Workspaces**: File > save/load workspace arrangement (window layout + open images) — session persistence, askubuntu user's #1 want
- Picture Tubes: click-to-spray preset image cells (.tub, cell grid X×Y, placement mode, step size); File > Export > Picture Tube
- Enhance Photo (one-click): Automatic Color Balance, Auto Contrast, Auto Saturation, Deinterlace, JPEG Artifact Removal, Moire Pattern Removal, Small Scratch Removal, Clarify, Fade Correction, Manual Color Correction, Red Eye Removal
- Effects families: 3D (Buttonize, Drop Shadow, Cutout, Chisel, Inner Bevel, Outer Bevel), Artistic (Aged Newspaper, Balls & Bubbles, Corners, Curl, Emboss?, Fur, Glen, Glowing Neon?), Geometric (Cylinder, Perspective Horizontal/Vertical, Punch, Ripple, Spiky Halo, Twirl, Warp), Illumination (Lights, Sunburst), Reflection (Feedback, Kaleidoscope, Pattern, Wave), Texture (Blind, Emboss, Fine Leather?, Polished Stone?, Sandstone, Sculptures, Texture, Weave)
- Color Palette: Foreground/Background stroke+fill flyouts (solid color / gradient / texture / null), lock styles per-tool or global
- GIF Optimizer + JPEG Optimizer wizards, image slicing, rollovers, preview-in-browser
- Selections: marquee shapes, lasso, magic wand, feather; snap to grid/guides; zoom-marquee
- Text: floating/antialias/stroke+fill, vector text; text as vector layer
- Undo + Autosave + Repeat last command
- Animation Shop integration (PSP shipped with it) — out of scope v1, note as future GIF-frame tool

## 7. Scope for v0.1 (proposal)
1. Fork/copy PhotoCraft (Apache-2.0, keep notices) → rename, strip Photoshop-specific branding
2. Reskin UI to PSP layout (dockable palettes, menu families renamed to PSP's)
3. Implement Browser (folder thumbnails) + Workspaces (session persistence) — the two stranded-user killer features
4. Port Enhance Photo one-clicks (CPU algo first, oracle tests)
5. New crate `pspformat`: read .psp/.pspimage per spec (RLE + LZ77 + uncompressed; layers, masks, alpha); write v5-compatible (PSP7 writer) — readers must skip unknown blocks, so a clean minimal writer is spec-safe
6. Picture Tubes importer (.tub cell grids) + tube tool
7. Effects families (start: Drop Shadow, Buttonize, Emboss, Kaleidoscope, Ripple, Weave — CPU reference + GPU shader)

## 8. Risks / unknowns
- PSP trademark (Corel/Alludo) — name carefully ("paintshop-rs" repo name is fine internally; public name must avoid "Paint Shop Pro"); no Corel assets/code
- LZ77 variant: PNG-style deflate without filters — `fdeflate`/`miniz_oxide` can do raw deflate streams; need contiguous-stream reader, easy with `flate2` Read impls
- RLE variant trivial to implement (~30 lines)
- egui fidelity for 90s-style UI: fine, egui_dock + theming; PSP purists may want exact 256-color toolbar bitmaps — later, cosmetic
- PhotoCraft is early alpha with moving API — pin a commit/tag, maintain patch set
- Alternative: build fresh on Arte Ogre's sparse-tile CoW engine if PhotoCraft churn is too high

## 9. Verified on THIS server (2026-10-21, Intel N250, 4c, 16 GB, llvmpipe)

- Clone: `vendor/photocraft` (depth 1), commit pinned by Cargo git deps to craft-libs rev 3d37da3
- Toolchain: apt rustc 1.93.1 **too old** (workspace needs rust-version 1.95, edition 2024) → rustup stable 1.99.1 used
- `cargo check --workspace --all-targets`: **PASS, zero errors** (~6m50s wall)
- `cargo build --release -p photocraft-engine -p photocraft-psd`: **PASS** (~5m40s)
- `cargo test --release` engine/psd/algo: long release-test compile (~8000 test fns workspace-wide); server adequate but slow — see dependencies.md hardware notes
- Vulkan: mesa 26.0.8 with lavapipe (`lvp_icd.json`) present → wgpu GUI should run under llvmpipe (slow); real UI work belongs on desktop dGPU

## 10. Next actions
- [ ] Read PhotoCraft `docs/architecture.md` + `AGENTS.md` in full (clone repo locally)
- [ ] Verify PhotoCraft builds on this machine (Intel N250, no dGPU — CPU oracle path must compile without Vulkan for dev; check wgpu fallback / llvmpipe)
- [ ] Extract PSP7 menu tree exhaustively from Getting Started PDF (full text, not summary)
- [ ] Draft `docs/psp/psp-features.md` feature parity checklist
- [ ] Decide: fork PhotoCraft vs clean-room borrow of ideas (Apache-2.0 makes fork cheap)
- [ ] Prototype `pspformat` reader standalone crate against spec + sample .psp files (need samples: generate via Wine PSP? find archived .psp test files)
