# Landscape: market, prior art, formats

Research date: 2026-10-21. Supersedes the market sections of `investigation.md` (which is kept as
the original server-side research log). Everything below is either linked or explicitly marked
as unverified.

## 1. Where Paint Shop Pro stands

| Fact | Detail |
|---|---|
| Origin | 1990, "Paint Shop" by Robert Voit / Jasc Software; became Paint Shop Pro when painting tools arrived |
| Peak era | PSP 5 (1998), 6 (1999), 7 (2000) -- the Jasc years the project targets |
| Ownership | Corel acquired Jasc in October 2004; Corel is now Alludo, owned by KKR |
| Last release | **PaintShop Pro 2023**, released 9 September 2022 |
| Platform | Windows only (64-bit; 32-bit dropped in 2023) |
| Activation | Requires internet to install and authenticate |
| Development signal | Corel support, March 2025: "We do not currently have plans to release major new features and tools in 2025 for PaintShop Pro due to a shift in corporate strategy" |
| Community signal | Official PSP forum closed February 2024; the community moved to a ProBoards forum; users ask whether 2023 is the last version |
| Business model | Perpetual licence (~USD 99 Pro / ~130 Ultimate list, frequently discounted) plus an App Store subscription edition |

Sources: [Wikipedia: PaintShop Pro](https://en.wikipedia.org/wiki/Paint_Shop_Pro),
[PaintShop Pro old brands page](https://www.paintshoppro.com/en/pages/old-brands/jasc-paintshop-pro),
[Corel support reply, Mar 2025](https://psp-vs-forums.freeforums.net/thread/311/psp-2023-discontinued?page=2),
[DPReview thread, 2024-2025](https://www.dpreview.com/forums/threads/what-happened-to-paint-shop-pro-and-corel.4766322).

**Interpretation.** The product is not dead (it is still sold and patched occasionally) but it is
dormant, Windows-only and closed. Its users are on borrowed time: an aging 2022 build, online
activation, no Linux or macOS path, and no successor with the same workflow.

## 2. Demand evidence (users stranded)

- **Linux Mint forum, Dec 2024:** user installs Wine specifically to run PSP; the only issues
  discussed are display scaling, not whether to switch. [thread](https://forums.linuxmint.com/viewtopic.php?t=436035)
- **WineHQ, 2018:** "She likes it better than GIMP" -- a PSP 5 user keeping a Windows app alive
  under Wine rather than switching editors. [thread](https://forum.winehq.org/viewtopic.php?t=30659)
- **ProBoards PSP forum, Mar 2025:** long-time user: "Paint Shop Pro has the best user interface,
  is easiest to learn, has the most features for the price"; another suggests crowdfunding a
  purchase of PSP from Corel to open-source it. [thread](https://psp-vs-forums.freeforums.net/thread/311/psp-2023-discontinued?page=2)
- **AskUbuntu / linuxquestions (older but consistent):** the recurring ask is not "more features"
  but *Workspaces* -- saving a whole session of open images and window layout, which no Linux
  editor does.
- **DPReview, 2024:** users leaving PSP for Affinity Photo while noting they still miss PSP's UI.

No quantitative market data exists (no public install numbers). The qualitative pattern is
consistent across 20 years and three platforms: people stay on PSP for the workflow, and the
workflow has nowhere else to go.

## 3. Prior art

| Project | What it is | Stack / licence | Relationship to us |
|---|---|---|---|
| **PhotoCraft** (storytold/photocraft) | Clean-room Photoshop reimplementation, engine-first | Rust, Apache-2.0, ~70.6k stars, 12.4k forks, 28 crates, active (pushed Oct 2026) | **Fork base.** 631/631 Photoshop menu items wired, ~700 commands, CPU oracle + wgpu compositor, CoW tiles |
| paint.software (Univers4craft) | Paint.NET clone for Linux | C++/Qt6, MIT | Wrong target app; proves the "clone a specific editor" niche is viable |
| OpenShop (ronreiter) | Photoshop-like, early | Rust engine + Qt/QML | Alternative base; less mature than PhotoCraft |
| Arte Ogre (visorcraft) | Layered editor, sparse CoW tiles | egui + wgpu | Good layer-engine ideas if PhotoCraft's churn becomes a problem |
| Graphite | Node-graph vector + raster, web-first | Rust/WASM | Wrong paradigm for a menu-driven PSP clone |
| GIMP | Photoshop-class editor, has a read-only PSP plug-in | C/GTK, GPL | The thing PSP users explicitly reject as too heavy |
| Krita | Painting-first | C++/Qt, GPL | Different genre (brush engines, not photo retouch menus) |
| Pinta | Paint.NET-minimal | C#/.NET | Too small; validates demand for "simple but layered" |
| RapidRAW | Lightroom-style RAW developer | Rust/Tauri | Wrong genre |
| Fog Panther | Layer editor, CMYK, PSD | Proprietary | Commercial, not a base |

**No PSP clone exists.** Searches of GitHub, crates.io and general web in October 2026 found
nothing reproducing PSP's UI, and **no Rust crate reads or writes the PSP image format**
(crates.io `psp`, `paintshoppro`, `paint shop pro` all return unrelated results or nothing).

Sources: [PhotoCraft](https://github.com/storytold/photocraft),
[paint.software](https://github.com/Univers4craft/paint.software).

## 4. PhotoCraft as a base: what we inherit

From the repo at `38bc5e91` (2026-10-21) and its own docs:

- **Layered workspace, enforced by CI** (`cargo xtask layers`): L0 foundation (geom, cms, colour,
  raster, psd, codecs) -> L1 document model -> L2 ops/paint/algo/text/vector -> L3 compositors
  (CPU oracle, wgpu, native format) -> L4 io/plugins -> L5 engine (Session + command registry) ->
  L6 ui-egui/automation.
- **Everything is a command.** Every menu item maps to an engine command id, with params docs,
  `enabled` and `run`; the UI, CLI, control channel (TCP JSON) and MCP server all dispatch by id.
- **Parity culture.** `docs/parity-checklist.md` is generated from `menu_catalog.rs`; currently
  631/631 Photoshop menu items live. `docs/target-app-parity.md` scores every dimension.
- **Two compositors.** CPU reference oracle and a wgpu GPU compositor are golden-tested against
  each other -- exactly the harness we need for PSP Effects.
- **Copy-on-write 256x256 tiles**, so undo, huge canvases and cheap edits come for free.
- **Format coverage already:** PSD/PSB, its own `.pcraft`, XCF, ORA, KRA, PDN, TIFF, PNG, JPEG,
  WebP, GIF, EXR, camera RAW (via a separate pipeline), plus a corpus testing setup.
- **Tests:** ~8,040 test functions workspace-wide; `panic_hunt` fuzzes every command with
  adversarial params; `never crash` is a first-class rule (no `unwrap`/`expect`/`panic` in
  non-test code, no `unsafe` outside one isolated tablet crate).
- **Workspaces already exist, but Photoshop-style:** `Window > Workspace` saves panel layout and
  named presets (`Essentials`, `Photography`, `Painting`, ...). It does **not** reopen documents.
  PSP's Workspaces do both -- that is our extension.
- **No file browser.** Searches for a folder-thumbnail browser find nothing; there is file open
  and a recent list, but no PSP-style Browser. That is our build.

## 5. PSP file format and satellite formats

The format is block-oriented (`~BK` block headers), documented publicly by Jasc/Corel. File format
versions and application versions map as follows (from the archiveteam wiki and the specs):

| PSP version | Format version | PRONOM |
|---|---|---|
| 5 | 3 | x-fmt/233 |
| 6 | 4 | x-fmt/377 |
| 7 | 5 | x-fmt/234 |
| 8 | 6 | x-fmt/297 |
| 9 | 7 | x-fmt/298 |
| 10 (X) | 8 | x-fmt/376 |
| 11 (XI) | 9 | fmt/348 |
| 12-X3 | 10 | fmt/349 |
| X4-X7 | 12 | -- |
| X8-2021 | 13 | -- |
| 2022 | 14 | -- |
| 2023 | 15 | -- |

Compression: uncompressed, RLE (run packets), and PNG-style LZ77 (no filters, contiguous stream),
plus JPEG in later versions. Bit depths 1/4/8/24 (+greyscale); up to 500 layers; blocks include
General Image Attributes, Extended Data, Tube Data, Creator Data, Composite Image Bank, Table
Bank, Color Palette, Layer Bank, Selection, Alpha Channel Bank.

Specs (public, copyright Jasc/Corel -- local reference only):

- v3 (PSP 5): <http://www.telegraphics.net/svn/pspformat/trunk/psp5spec.pdf>  *(named by format
  version; v3 spec is the PSP 5 one)*
- v4: archiveteam links a v4 spec (not mirrored on telegraphics as of this writing)
- v5 (PSP 7): `docs/psp/reference/psp5spec.pdf`
- v6 (PSP 8): `docs/psp/reference/psp6spec.pdf`
- v7 (PSP 9): `docs/psp/reference/psp-file-format-spec-7.pdf` (96 pages, the most complete)
- v8 (PSP X): `docs/psp/reference/psp8spec.pdf`
- Index: <http://fileformats.archiveteam.org/wiki/PaintShop_Pro>

Satellite formats we must eventually handle:

| Extension | Meaning | Notes |
|---|---|---|
| `.psp`, `.pspimage` | Native layered image | `.pspimage` from X4 onward |
| `.tub` | Picture Tube | cell grid, placement mode, step size; XnView/IrfanView/TubeEx can convert |
| `.jbr`, `.pspbrush` | Brushes | Jasc brush vs later PSP brush |
| `.jsl` | Shapes (vector) | |
| `.pfr` | Picture frames | |
| `.pal`, `*Gradient`, `*Mask` | Palettes, gradients, masks | `.PspGradient`, `.PspMask` naming in PSP 8+ |
| `.jbf` (`pspbrwse.jbf`) | Browser thumbnail cache | Reverse-engineered: [jbfinspect](https://github.com/0x09/jbfinspect) |

Third-party evidence the format is implementable: LEADTOOLS reads/writes PSP v5-7 including
layers and all compression types ([docs](https://www.leadtools.com/help/sdk/v22/main/clib/paint-shop-pro-format-psp.html));
ExifTool parses PSP metadata ([docs](https://metacpan.org/pod/Image::ExifTool::PSP)); GIMP ships a
read-only PSP plug-in; XnView reads PSP and tubes.

Sample files: the archiveteam wiki lists dexvert samples for `image/paintShopPro` and sample
picture tubes. We have not downloaded them yet (dexvert.net did not resolve from this machine on
2026-10-21). Alternative corpus sources: files exported by users, PSP 7 ISO from archive.org
(run in a VM or Wine strictly to generate test documents -- never redistribute the ISO or its
assets), and synthetic files generated from the spec by our own writer.

## 6. Manuals (behaviour oracle)

- PSP 9 User Guide (2004, 5.4 MB): <http://www.corel.com/6763/psp_downloads/pub/en/psp900enug.pdf>
  -> saved as `docs/psp/reference/psp9-user-guide.pdf`
- PSP 8 Getting Started Guide (2003, 6.4 MB): <http://www.corel.com/6763/psp_downloads/pub/psp8gid.pdf>
  -> saved as `docs/psp/reference/psp8-getting-started.pdf`

These are the authoritative source for menus, dialogs, defaults and terminology. They are
copyright Jasc/Corel: reference only, never committed or redistributed.

## 7. Open questions

- Exact PSP 7 vs PSP 9 differences in the menu tree (7 is the target; 9 is the best-documented).
  Needs a systematic extraction from the manuals (no PDF text extractor installed yet).
- Whether "Picture Tube" and "Workspace" are usable as generic terms. Picture Tube is very likely
  a Jasc mark; treat it as descriptive and rename the UI feature if a lawyer says so.
- Which modern format versions (>= 12) are worth supporting; they add blocks we can skip, but
  colour and layer semantics may differ.
- Real-world corpus licensing: user-donated files with explicit permission is the clean route.
- Whether the PSP community would promote a project with a non-PSP name. Likely yes if it is
  honest about compatibility.
