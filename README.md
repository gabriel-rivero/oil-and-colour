# Oil & Colour

A free, open-source, native image editor that aims to be a near-identical successor to classic
Jasc Paint Shop Pro (the PSP 5-7 era, 1998-2001) -- same menus, same palettes, same tools, same
file formats, same speed -- on Windows, macOS and Linux.

> Oil & Colour -- a Paint Shop Pro-compatible editor, built on PhotoCraft.

The name is the Victorian trade term for the pigment-and-oils shop (*oil and colour shop*,
*oil and colourman*), which is what sold paint before "paint shop" existed. Internal repo name and
directory stay `paintshop-rs` until the fork is re-rooted.

## Status

Pre-alpha. Documentation and fork-base verification.

| What | State |
|---|---|
| Market / prior-art research | Done (`docs/landscape.md`) |
| Fork base chosen | PhotoCraft, Apache-2.0, pinned at `38bc5e91` (`docs/decisions.md` D1/D4) |
| Build verified | Linux (gabriel-server): `cargo check --workspace --all-targets` and release build of engine+psd PASS |
| Build verified | Windows (desktop): **pending** -- Smart App Control was blocking all locally built binaries; disabled, needs reboot (`HANDOVER.md`) |
| GUI smoke test | Not yet run on either machine |
| Feature inventory | First pass (`docs/psp-features.md`) |
| Code changes | None yet -- we are still in the fork/reshape phase |

## Quick start (developer)

Prerequisites: Rust >= 1.95 (edition 2024), a C++ linker (MSVC Build Tools on Windows), git.

```bash
# from this directory
git clone https://github.com/storytold/photocraft.git vendor/photocraft   # already present here
cd vendor/photocraft
cargo check --workspace --all-targets
cargo run --release -p photocraft        # desktop app (wgpu: DX12 on Windows, Vulkan on Linux)
cargo test --workspace                   # ~8,040 tests, slow to compile
```

Windows notes: install rustup and "Build Tools for Visual Studio" with the C++ workload; see
`docs/dependencies.md`. Smart App Control must be off or no locally built binary will run.

## Docs

| File | What it is |
|---|---|
| `VISION.md` | Why this project exists, who it is for, what "nearly identical" means, non-goals, naming/IP stance |
| `HANDOVER.md` | Where the work stands right now, machine state, blockers, exact next steps |
| `docs/landscape.md` | Market and prior-art research: PSP's status, demand evidence, competing projects, format/ecosystem map |
| `docs/psp-features.md` | PSP feature inventory and parity plan (what exists in the base, what we adapt, what we build) |
| `docs/architecture.md` | Fork architecture: crate map, engine/UI seam, new crates, rebase strategy |
| `docs/roadmap.md` | Milestones v0.1 -> v1.0 with exit criteria and the immediate backlog |
| `docs/decisions.md` | Decision log (ADRs) |
| `docs/investigation.md` | Original 2026-10-21 investigation on the server (historical; superseded by `landscape.md` for market data) |
| `docs/dependencies.md` | Everything installed on each machine, why, and how to remove it |
| `docs/reference/` | Copyrighted reference PDFs (Corel/Jasc manuals and file-format specs). Local only, gitignored |

## Upstream base

PhotoCraft (storytold/photocraft): clean-room Photoshop reimplementation in pure Rust, Apache-2.0,
~70k stars, 28 crates, ~700-command engine, 631/631 Photoshop menu items wired, CPU reference
compositor plus wgpu GPU compositor, CoW tiles, PSD/XCF/ORA/PDN/KRA support. We fork it for the
engine, document model and test culture and replace the Photoshop identity with PSP's.

See `docs/decisions.md` D1 for why, and D4 for how we track upstream.

## License

Our code: Apache-2.0 (same as the base; obligations are simplest and the patent grant is useful).
PhotoCraft's `NOTICE`, `LICENSE-APACHE`, `LICENSE-MIT` and `ATTRIBUTION.md` must be preserved in any
fork. We ship no Corel/Jasc code or assets -- only clean-room implementations from public specs.

## Trademark

"Paint Shop Pro", "PaintShop", "Jasc" and "Animation Shop" are trademarks of Corel/Alludo and are
used here only descriptively, to state what this software is compatible with. See `VISION.md`.
