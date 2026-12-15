# Oil & Colour

A free, open-source, native image editor that aims to be a near-identical successor to classic
Jasc Paint Shop Pro (the PSP 5-7 era, 1998-2001) -- same menus, same palettes, same tools, same
file formats, same speed -- on Windows, macOS and Linux.

> Oil & Colour -- a Paint Shop Pro-compatible editor, built on PhotoCraft.

The name is the Victorian trade term for the pigment-and-oils shop (*oil and colour shop*,
*oil and colourman*), which is what sold paint before "paint shop" existed. The repository
directory is still `paintshop-rs`; the product name is Oil & Colour.

## Status

Pre-alpha. The fork is re-rooted, the reference application runs in a VM we can drive, and the app
already opens real Paint Shop Pro documents with their layers.

| What | State |
|---|---|
| Market / prior-art research | Done (`docs/psp/landscape.md`) |
| Fork base chosen | PhotoCraft, Apache-2.0, pinned at `38bc5e91` (`docs/psp/decisions.md` D1/D4) |
| Repo shape | Re-rooted fork: PhotoCraft at the root, our work in `crates/psp-*`, `psp/`, `docs/psp/` (D5) |
| Build verified | Linux (gabriel-server): `cargo check --workspace --all-targets` and release build of engine+psd PASS |
| Build verified | Windows (desktop): check PASS in 3m 05s, release app PASS in 10m 43s |
| GUI smoke test | Done on Windows: window, canvas and painting work; baselines in `baseline/` |
| Test suite | 4,798 passed, 54 ignored, 2 known environment-specific GPU-timing failures (`docs/psp/HANDOVER.md` 3a) |
| Feature inventory | First pass (`docs/psp/psp-features.md`) |
| Reference application | **PSP 7.04 running in a Windows XP VirtualBox guest**, snapshot `psp7-installed`, driven from the host (`docs/psp/vm-plan.md` section 12) |
| Menu tree | **Captured and transcribed** from the real application: 12 menus, 153 items (`docs/psp/menu-tree.psp7.md`); **swapped into the app** (File, Edit, View, Image, Effects, Colors, Layers, Objects, Selections, Masks, Window, Help), with 10 captured flyouts wired |
| Code so far | `crates/psp-format`: `.psp` container, RLE/LZ77/JPEG channel decoding, composite and raster-layer pixels, masks (48 tests plus 12-file real corpus); `crates/io/src/psp.rs` opens `.psp` with its layers |
| PSP import | **Works:** File > Open and `photocraft-cli` read `.psp`, keeping raster layers, names, opacity, blend modes, visibility and masks; vector/adjustment layers are skipped with a warning. Export is not implemented yet |
| CI | Fork failures fixed and inherited nightlies removed; **blocked on the private-repo Actions minute quota** (`docs/psp/HANDOVER.md` 4a) |

## Quick start (developer)

Prerequisites: Rust >= 1.95 (edition 2024), a C++ linker (MSVC Build Tools on Windows), git.

```bash
# from this directory (the repo *is* the fork)
cargo check --workspace --all-targets
cargo run --release -p photocraft        # desktop app (wgpu: DX12 on Windows, Vulkan on Linux)
cargo test --workspace                   # ~8,000 tests, slow to compile

# keep the base current
git fetch upstream && git merge upstream/main
```

Windows notes: install rustup and "Build Tools for Visual Studio" with the C++ workload; see
`docs/psp/dependencies.md`. Smart App Control must be off or no locally built binary will run.
Launch the desktop app detached (`Start-Process -RedirectStandardOutput ...`): a closed stderr pipe
makes it panic.

## Docs

| File | What it is |
|---|---|
| `docs/psp/VISION.md` | Why this project exists, who it is for, what "nearly identical" means, non-goals, naming/IP stance |
| `docs/psp/HANDOVER.md` | Where the work stands right now, machine state, blockers, exact next steps |
| `docs/psp/landscape.md` | Market and prior-art research: PSP's status, demand evidence, competing projects, format/ecosystem map |
| `docs/psp/psp-features.md` | PSP feature inventory and parity plan (what exists in the base, what we adapt, what we build) |
| `docs/psp/architecture.md` | Fork architecture: crate map, engine/UI seam, new crates, rebase strategy |
| `docs/psp/roadmap.md` | Milestones v0.1 -> v1.0 with exit criteria and the immediate backlog |
| `docs/psp/decisions.md` | Decision log (ADRs) |
| `docs/psp/investigation.md` | Original 2026-10-21 investigation on the server (historical; superseded by `landscape.md` for market data) |
| `docs/psp/dependencies.md` | Everything installed on each machine, why, and how to remove it |
| `docs/psp/reference/` | Copyrighted reference PDFs (Corel/Jasc manuals and file-format specs). Local only, gitignored |

## Upstream base

PhotoCraft (storytold/photocraft): clean-room Photoshop reimplementation in pure Rust, Apache-2.0,
~70k stars, 28 crates, ~700-command engine, 631/631 Photoshop menu items wired, CPU reference
compositor plus wgpu GPU compositor, CoW tiles, PSD/XCF/ORA/PDN/KRA support. We fork it for the
engine, document model and test culture and replace the Photoshop identity with PSP's.

See `docs/psp/decisions.md` D1 for why, and D4 for how we track upstream.

## License

Our code: Apache-2.0 (same as the base; obligations are simplest and the patent grant is useful).
PhotoCraft's `NOTICE`, `LICENSE-APACHE`, `LICENSE-MIT` and `ATTRIBUTION.md` must be preserved in any
fork. We ship no Corel/Jasc code or assets -- only clean-room implementations from public specs.

## Trademark

"Paint Shop Pro", "PaintShop", "Jasc" and "Animation Shop" are trademarks of Corel/Alludo and are
used here only descriptively, to state what this software is compatible with. See `docs/psp/VISION.md`.

## Tools

The current tool set is inherited from PhotoCraft and asserted against `Tool::ALL` by
`crates/ui-egui/src/state.rs::readme_tool_list_matches_tool_all`. It still carries Photoshop names; the
PSP tool palette replaces it in M1, and this list moves with the code until then.

<h4>🧰 67 tools</h4>
Move · Artboard · Rectangular and Elliptical Marquee · Single Row Marquee · Single Column Marquee · Lasso · Polygonal Lasso · Magnetic Lasso · Object Selection · Quick Selection · Magic Wand · Crop · Perspective Crop · Slice · Slice Select · Frame · Eyedropper · Color Sampler · Ruler · Note · Count · Remove · Spot Healing Brush · Healing Brush · Patch · Content-Aware Move · Red Eye · Brush · Pencil · Mixer Brush · Color Replacement · Clone Stamp · Pattern Stamp · History Brush · Eraser · Background Eraser · Magic Eraser · Gradient · Paint Bucket · Blur · Sharpen · Smudge · Dodge · Burn · Sponge · Pen · Freeform Pen · Curvature Pen · Add Anchor Point · Delete Anchor Point · Convert Point · Horizontal and Vertical Type · Horizontal and Vertical Type Mask · Path Selection · Direct Selection · Rectangle · Ellipse · Triangle · Polygon · Line · Custom Shape · Hand · Rotate View · Zoom
