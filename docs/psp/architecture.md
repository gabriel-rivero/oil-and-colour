# Architecture: forking PhotoCraft into a PSP editor

## 1. Strategy

We do not write an image editor from scratch. PhotoCraft already solved the expensive,
undifferentiated parts (tiles, undo, compositing, colour, PSD, tests, command registry). We take
that engine and **replace its identity layer**: menus, shortcuts, layout, dialogs, terminology,
file formats and workflows.

The dividing line:

- **Upstream code** (`geom`, `cms`, `color`, `raster`, `doc`, `ops`, `paint`, `algo`, `compose`,
  `gpu`, `psd`, `codecs`, `io`, `engine`, `ui-egui`, `apps/*`): kept as close to upstream as
  possible, patched only where PSP needs a seam.
- **Our code**: new crates (`psp-format`, `psp-tubes`, `psp-browser`), our PSP menu catalog, theme
  tokens, layout presets, and a thin `psp/` adapter module. Everything we own is namespaced so a
  rebase is a small conflict surface.

## 2. Repository shape (decision D5, **done 2026-10-21**)

PhotoCraft 38bc5e91 is now the repo root; our files sit in paths upstream does not touch
(`crates/psp-*`, `psp/`, `docs/psp/`). Two shapes were considered:

1. **Vendored base (staging, retired).** `paintshop-rs/vendor/photocraft` plus our docs at the root.
   Simple to inspect, painful to rebase: two histories, patches carried as a diff.
2. **Fork in place (chosen).** `paintshop-rs` *is* the PhotoCraft fork: repo root has
   `Cargo.toml`, `crates/`, `apps/`, and our additions. `upstream` remote tracks
   `storytold/photocraft`; releases are plain merges.

## 3. Crate map and new layers

Upstream layering is enforced by `cargo xtask layers`; a new crate must be registered in
`xtask/src/layers.rs`. Planned additions:

| New crate | Layer | Purpose |
|---|---|---|
| `psp-format` | L0 (no workspace deps, publishable) | `.psp`/`.pspimage` reader/writer. Block parser, RLE, PNG-style LZ77, layers, masks, alpha, palette. Standalone like `photocraft-psd`. |
| `psp-tubes` | L0 | `.tub` picture tubes, `.jbr`/`.pspbrush` brushes, `.jsl` shapes, `.pfr` frames, `.pal` palettes, gradients, masks. Pure parsing; no `doc` dependency. |
| `psp-browser` | L4/L6 split | L4: folder scan, thumbnail extraction, cache. L6: the egui Browser panel. Keep the model testable without egui. |

Everything else is upstream crates with PSP-facing seams:

- `ui-egui/src/menu_catalog.rs` -> our `psp_menu_catalog.rs`: the same role (menu, label,
  shortcut, command id), with the captured kind and enabled/checked state and label templates for
  PSP's dynamic rows.
- `engine/src/psp_cmds.rs`: the PSP rows without an upstream command, generated from the same
  catalog as `psp.*` stubs that resolve and report "not implemented yet".
- `ui-egui/src/menus.rs::menu_bar` -> PSP top-level menus.
- `ui-egui/src/theme.rs` -> PSP palette/tokens (grey chrome, 16x16-ish tool icons, classic
  Windows 9x/2000 feel, but not a pixel copy of Jasc assets).
- `ui-egui/src/state.rs` -> PSP-named panels and workspace presets (serde, so the control channel
  can drive it).
- `engine/src/commands.rs` -> PSP command ids for new features; existing ids stay where the
  semantics match (e.g. `image.resize`).

## 4. The engine/UI seam we rely on

From `docs/architecture.md` upstream:

- `Session`: commands in, events out. UI never mutates the document directly.
- `CommandRegistry`: id, label, menu path, shortcut, params schema, `enabled`, `run`. The UI, CLI,
  control channel and MCP all dispatch by id.
- Tools: pointer events in, ops/overlays out.
- Viewport: document -> pixels.

This gives us three things for free: automated parity testing (dispatch every id), screenshots via
the control protocol, and a scripting/batch path that PSP users expect (PSP had scripts and batch
conversion).

**Rule we keep:** every PSP menu item must be a command. A menu item that only opens a dialog is
still a command; a dialog that edits pixels must end in an engine op so it is undoable and
scriptable. No UI-only features.

## 5. PSP UI reproduction

- **Docking:** `egui_dock` is already the panel system; PSP layout becomes a set of presets
  (Tool palette left, Color bottom, Layers right, Tool Options as a floating/docked context panel).
- **Theme:** tokens in `theme.rs` (chrome colour, border widths, radii, spacing) so the whole app
  can switch between "PhotoCraft" and "PSP classic" during transition. Icons: our own, simple
  monochrome glyphs; no Jasc bitmaps.
- **Dialogs:** upstream has a dialog framework (`filter_dialog.rs`, `adjust_editors.rs`). PSP
  dialogs need: live preview toggle, last-used memory, reset, and the same parameter order.
- **Shortcuts:** PSP defaults in the catalog; a compatibility mode so Photoshop muscle memory is
  not forced on anyone.
- **Text/tone:** PSP vocabulary everywhere in user-facing strings ("Enhance Photo", "Clarify",
  "Fade Correction", "Picture Tube"), never Photoshop's ("Filter", "Smart Object").

## 6. File format work

`psp-format` is the highest-risk, highest-value crate. Design:

1. **Reader first.** Parse the 32-byte signature, then `~BK` blocks in order; unknown blocks are
   skipped by length (the spec requires this, which also makes newer files partially readable).
   *Implemented (2026-10-25): signature, 36-byte header for format versions 3–7, the block walker
   including the legacy format-3.0 header, and typed prefixes for image attributes, composite, JPEG
   and layer information. No channel decoding yet; see `crates/psp-format/README.md`.*
2. **Layered decode.** General Image Attributes -> palette -> Layer Bank -> per-layer image data
   (raw / RLE / LZ77) -> masks, alpha channels, selection.
3. **Writer second.** Minimal, spec-compliant PSP 5-7 output: single composite + layers, raw or
   RLE (LZ77 optional). Readers must tolerate what we write, and so must PSP itself -- verify in a
   VM/Wine with PSP 7 before claiming write support.
4. **Corpus before claims.** Real `.psp` files (donated with permission, or generated by PSP in a
   VM), plus synthetic generators per spec feature. Round-trip and fuzz tests like `photocraft-psd`.
5. **No panics on hostile input.** Truncated files, absurd layer counts, cyclic block lengths:
   return errors. The upstream "never crash" rules apply unchanged.

Compression notes: RLE is a few dozen lines; LZ77 is PNG deflate without filters and contiguous,
so `flate2`/`miniz_oxide` raw streams should decode it -- validate against real files before
relying on that.

## 7. Browser and Workspaces

**Browser** (new):
- Model: `Folder -> Vec<Entry { path, kind, dimensions, thumb, mtime }>`; background scan with a
  bounded worker pool (upstream has rayon and a background redraw pattern to copy).
- Thumbnails: decode via `photocraft-codecs`, cache by path + mtime + size; optional
  `pspbrwse.jbf` import later.
- UI: tree on the left, grid on the right, actions open / rename / delete / copy / info, double
  click opens into the editor with PSP's default zoom behaviour.

**Workspaces** (extend upstream):
- Upstream saves panel layout. PSP also saves the set of open documents and their view state.
- Implement as a serialisable `Workspace { layout, documents: Vec<DocumentRef { path, zoom, scroll,
  active }> }`. Untitled/modified documents need a policy: prompt to save, or store a recovery
  copy. Do not silently drop unsaved work.

## 8. Rebase and upstream tracking

- Pin the base at commit `38bc5e91` (2026-10-21) in `docs/psp/decisions.md`; record the exact pinned
  `craft-libs` revisions from `Cargo.toml` too, since they are git deps.
- Rebase cadence: weekly merge from `upstream/main` while the fork is young; monthly once stable.
  Keep our diff small; never edit upstream files for style.
- Rule: if a change is generally useful (bug fix, perf, new format), send it upstream instead of
  carrying it. Every carried patch needs a note in `docs/psp/decisions.md`.
- Upstream is early alpha with a moving API (0.12.0, daily activity). Expect breakage; the pinned
  commit is the escape hatch.

## 9. Testing strategy

- **Upstream suites**: `cargo test --workspace` stays green. That is ~8,040 tests; treat
  regressions as blockers.
- **PSP format**: round-trip, synthetic generator, oracle (files produced by real PSP), fuzz,
  truncation tests.
- **Commands**: the `panic_hunt` fuzz must cover our new commands too (it already fuzzes every
  registered id with adversarial params).
- **UI**: offscreen snapshots (`cargo run -p photocraft-ui-egui --example snapshot`) in CI for the
  PSP layout; visual review on each UI change.
- **Parity**: generated checklist from `psp_menu_catalog.rs` vs registry, target 100% wired.
- **Performance**: budgets in `docs/psp/roadmap.md`; benchmark on a 24 MP image in release, record
  before/after in the doc, like upstream does.

## 10. Platforms

- Windows (primary for PSP refugees), macOS (Apple Silicon first), Linux (Flatpak/AppImage).
- `wgpu` gives DX12 / Metal / Vulkan. Small GPUs and software fallback must work; test on Intel
  integrated graphics and llvmpipe.
- The wasm build is inherited from upstream. Keep it compiling (`cargo xtask wasm`) but do not let
  it constrain desktop features.
- Packaging: Windows signed installer, macOS notarized dmg, Flatpak + AppImage. Upstream has a
  release playbook we can mine.

## 11. Performance budgets (v1.0 targets)

| Metric | Target |
|---|---|
| Cold start to usable window | < 1.0 s on SSD, integrated GPU |
| Open 24 MP JPEG | < 1.5 s |
| Open 24 MP layered `.psp` | < 3 s |
| Gaussian blur, 24 MP, release | < 500 ms on integrated GPU |
| Memory, 24 MP 8-bit, 5 layers | < 1.5 GB |
| Undo step, 24 MP | < 50 ms |

Measured, not guessed. If we miss a budget, we either fix it or write down why.
