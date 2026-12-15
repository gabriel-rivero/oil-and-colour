# Roadmap

Estimates assume one developer plus agent assistance, part-time (~20 h/week). Treat them as
ranges, not commitments. Every milestone has exit criteria; a milestone is done when the criteria
are demonstrated, not when the code is written.

## M0 -- Foundations (in progress)

Exit criteria:

- [x] Fork builds and runs on Windows, macOS and Linux from a clean checkout. *(Windows verified
      2026-10-21; macOS still untested; Linux verified on the server before the re-root.)*
- [ ] `cargo test --workspace` green on at least one machine. *(Windows: 4,798 green, 2 known
      environment-specific GPU-timing failures -- see `HANDOVER.md` 3a.)*
- [x] Repo re-rooted as a fork (decision D5), upstream remote configured.
- [x] Doc set in place (`docs/psp/VISION.md`, `docs/psp/HANDOVER.md`, `docs/psp/*`).
- [x] Control channel screenshot of the unmodified app captured as a baseline (`baseline/`).

Status 2026-10-21 (late): Linux build verified on the server (check + release build of engine/psd).
Windows verified after the Smart App Control reboot: check 3m05s, release app 10m43s, GUI + canvas
confirmed, full test suite run. The fork is re-rooted and `upstream` is configured.

Status 2026-10-22: firmware SVM enabled, so the host side of the PSP 7 reference VM is ready
(`Virtualization Enabled In Firmware: Yes`; VirtualBox 7.2.22 boots accelerated guests). Both install
images were fetched and hash-verified, the VM exists, and Windows 2000 got through text-mode setup
before being powered off mid-wizard -- resume per `docs/psp/vm-plan.md` section 11.4.

Status 2026-10-25: the reference guest is **Windows XP with Jasc Paint Shop Pro 7.04 installed**
(D14; the Windows 2000 install loops in its GUI phase and was abandoned). Snapshot `psp7-installed`
exists, the first capture pass is complete -- 12 menus plus every first-level flyout, the New Image
and About dialogs, and a selection-active pass -- and `docs/psp/menu-tree.psp7.md` transcribes all
of it (152 items, 33 separators). `crates/psp-format` (signature, header, block walker, typed block
prefixes) is in the tree with tests. Two `.psp` files written by PSP itself are waiting to be
extracted as the parser's first real-file oracle.

## M1 -- Identity: it looks and feels like PSP (2-3 weeks)

- PSP menu catalog: full top-level tree and item labels (`psp_menu_catalog.rs`), every item
  either wired or visibly disabled with a reason.
- PSP top-level menus replace Photoshop's; shortcuts remapped to PSP defaults.
- Theme: classic grey chrome, tool palette left, colour palette bottom, layers right, tool options
  panel; egui_dock presets.
- Branding sweep: remove Photoshop/Adobe strings from user-facing text; window title, About,
  settings directory, file associations.
- Splash screen and app icon (our own art).

Exit: a PSP 7 screenshot and ours side by side are recognisably the same application; every menu
item dispatches (or is disabled with a tooltip "not yet implemented").

Status 2026-12-14: **PSP's 12 menus are in the bar.** `crates/ui-egui/src/psp_menu_catalog.rs` is
generated from the transcription by `cargo xtask psp-catalog [--check]` (typed rows: labels,
shortcuts, kinds, separators, greyed state), with tests for tree agreement, live ids and label
templates. Rows whose behaviour already exists map to engine ids (`file.save`, `edit.undo`,
`select.all`, `view.rulers`, ...); the other 76 register as `psp.*` commands in
`crates/engine/src/psp_cmds.rs` and answer "not implemented yet". `cargo xtask psp-parity` reports
33 of 109 actionable rows wired (30.3%). The in-window and macOS menu bars now draw File, Edit,
View, Image, Effects, Colors, Layers, Objects, Selections, Masks, Window and Help in that order,
with the stubs and unwired submenus greyed with a "not implemented yet" tooltip; ten captured
flyouts (Colors > Adjust and Histogram Functions, Effects > Blur/Sharpen/Noise, Layers > New
Adjustment Layer/Matting/Arrange/Merge, Selections > Modify) open their captured rows, wired to
the existing commands. The Layers menu lists the document's layers and selects one; the Window
menu lists the open documents. Photoshop-only commands stay in the command list (shortcut
dialog, palette, actions, control channel) but are not drawn in the PSP menus until a captured
flyout names them. Still open: the remaining flyout tables (still prose in `menu-tree.psp7.md`),
remapping the default shortcuts to PSP's printed ones, then the theme and panels.

## M2 -- Open the archive: `.psp` read (3-4 weeks)

- `psp-format` crate: header, blocks, palette, layers, masks, alpha, RLE + LZ77 + raw.
- Corpus: 30+ real files across PSP 5-9 (donated or generated in a VM), plus synthetic fixtures.
  Started 2026-10-30 with the twelve PSP 7.04 samples shipped with the application, all parsing.
- Open `.psp` from File > Open and the CLI; composite + layer list correct in the UI.
- Round-trip test against our own writer once it exists.

Exit: a real PSP 7 file with layers/masks opens with correct pixels (compared against a reference
render), no panic on truncated/fuzzed input, and the crate passes `cargo xtask layers`.

Status 2026-12-05: **pixels decode and `.psp` opens in the app.** `psp-format` decodes the
full-size composite (LZ77, RLE and JPEG; 1/4/8/24-bit samples, palette expansion), every raster
layer's colour, transparency and user-mask channels, and the stored selection and alpha channels.
All twelve corpus files open through `photocraft-io` (`File > Open`, `photocraft-cli convert/info`)
with their layers, names, opacity, blend modes and visibility, plus their alpha channels; composites
were checked by eye against PSP's own rendering (Guitar, Collage). Still open for M2's exit: masks
and palette/16-bit files are untested against real documents (no such file in the corpus yet),
vector/adjustment layers are skipped with a warning, and PSP export is M3.

## M3 -- Save like it is 2001: `.psp` write (2-3 weeks)

- Spec-compliant PSP 5-7 writer: composite + layers, raw and RLE first, LZ77 if needed.
- Verify the output opens in real PSP 7 (VM/Wine) and in GIMP's PSP plug-in.
- Save/Save As/Save a Copy behave like PSP; unknown-block preservation policy documented.

Exit: create in our app -> save -> open in PSP 7 -> save -> reopen in our app, pixels and layer
structure intact.

## M4 -- The two killer features (2-3 weeks)

- **Browser**: folder tree + thumbnail grid, background scan, cache, open/rename/delete/info.
- **Workspaces**: save/load layout *and* open documents (paths, zoom, scroll, active), recovery
  policy for unsaved docs, default workspaces.
- Recent images list, drag-and-drop into the canvas.

Exit: an editing session of 10 images can be saved, closed, reopened next day, and continues where
it left off; Browser opens a 2,000-image folder without blocking the UI.

## M5 -- PSP tools and palettes (3-4 weeks)

- Stroke/fill styles (solid/gradient/texture/null) with per-tool locking.
- Picture Tubes: `.tub` reader + tube tool (place, step, scale, rotate, selection).
- Tool Options semantics: per-tool settings, lock, reset.
- Picture frames (`.pfr`), custom brushes (`.jbr`/`.pspbrush`), palettes (`.pal`), gradients.
- Overview window, histogram palette, rulers/grid/guides/snap.

Exit: a PSP user can do a tube-based banner and a framed photo without touching a menu we have not
implemented.

## M6 -- Adjust and Effects (6-8 weeks, parallelisable)

- Adjust menu: one-step fix, automatic colour/contrast/saturation, fade correction, fill flash,
  backlight, clarify, red-eye, JPEG artifact removal, moire removal, scratch removal, curves,
  levels, HSL, channel mixer.
- Effects: start with Drop Shadow, Buttonize, Inner/Outer Bevel, Emboss, Kaleidoscope, Ripple,
  Twirl, Wave, Weave, Gaussian/Motion/Radial blur, Unsharp Mask, Add Noise, Despeckle.
- Each effect: CPU oracle implementation + GPU shader where it pays, golden tests, live preview
  dialog with PSP parameter names and ranges.
- Enhance Photo family grouped exactly as PSP groups it.

Exit: 25+ effects/adjustments at parity, each with oracle tests and a screenshot in the docs; a
24 MP blur stays inside budget.

## M7 -- Output and wizards (3 weeks)

- JPEG Optimizer, GIF Optimizer (palette, dither, transparency, size estimate), PNG options.
- Image Slicer + HTML export; batch conversion with presets; print.
- Autosave and crash recovery verified end-to-end.

Exit: a user can produce a web-ready GIF/JPEG and a sliced table without leaving the app; killing
the process mid-edit loses at most the autosave interval.

## M8 -- v1.0 hardening (4 weeks)

- Full parity sweep against the PSP 9 manual; everything missing is documented in
  `docs/gaps.md` with a reason.
- Localisation scaffolding (at least en + es; PSP had many localisations).
- Installers: Windows signed, macOS notarized, Flatpak/AppImage; auto-update policy.
- Performance budgets measured and recorded; accessibility pass (keyboard-only operation).
- Security review of file parsers; fuzz corpus archived.
- Migration guide: "your PSP habits, mapped"; sample workspaces and tubes shipped with permission
  or made from scratch.

Exit: a PSP 7 user can install on a clean machine and complete a week of normal work; the release
notes state exactly what is and is not at parity.

## Immediate backlog (next session, in order)

1. ~~Reboot; confirm Smart App Control no longer blocks builds~~ **Done 2026-10-21.**
2. ~~`cargo check --workspace --all-targets` on Windows~~ **Done: clean, 3m 05s.**
3. ~~`cargo run --release -p photocraft`: confirm wgpu/DX12, capture the visual baseline~~
   **Done: DX12 on the RTX 4060 Ti, baselines in `baseline/`.**
4. ~~`cargo test --workspace`: record pass/fail and wall time~~ **Done: 4,798 pass / 2 known
   GPU-timing failures.**
5. ~~Re-root as a fork (D5)~~ **Done: `upstream` remote, docs in `docs/psp/`, `vendor/` deleted.**
6. **PSP 7 reference VM -- done 2026-10-25, on Windows XP.** The Windows 2000 guest never finished
   its GUI phase (it loops; `docs/psp/vm-plan.md` section 12.1), so the reference machine is the
   `Windows XP` VM: PSP 7.04 installed from `PSP704_AE.iso`, snapshot `psp7-installed`, driven from
   the host by `docs/psp/vm-tools/`. Capture pass 1 is complete (menu bar with and without a
   document, all 12 menus, every first-level flyout, New Image and About); index in
   `docs/psp/psp7-ui-index.md`. Still to do on the same VM: the selection pass, tool options,
   palettes, dialogs, window metrics, and the generated corpus matrix (the shipped samples are
   already out; see item 9).
7. ~~Stand up the `psp-format` skeleton~~ **Done 2026-10-25.** `crates/psp-format` (standalone L0,
   registered in `xtask/src/layers.rs`): 32-byte signature + 36-byte header for format versions
   3-7, the `~BK` block walker with the legacy 3.0 header, typed prefixes for image attributes,
   composite/JPEG info and layer info; 48 tests (47 + a 12-file real corpus), clippy/layers/wasm
   green. **2026-12-05:** pixel decoding, layer masks, selection and alpha channels landed.
8. ~~Transcribe the menu tree~~ **Done 2026-10-25**: `docs/psp/menu-tree.psp7.md` (12 menus, 185
   rows: 152 items and 33 separators; flyouts inlined, enabled states measured).
   **Catalog generated 2026-11-27**: `crates/ui-egui/src/psp_menu_catalog.rs` (typed rows, exact
   ids for rows that already have an engine or shell command, `psp.*` ids for the rest, label
   templates for the dynamic rows), regenerated by `cargo xtask psp-catalog [--check]` and guarded
   by three tests (tree agreement, ids live, templates present).
   **Stubs done 2026-11-27**: `crates/engine/src/psp_cmds.rs` registers 76 `psp.*` commands
   (`Action`/`Checkbox`/`Radio` rows without an exact command); each resolves and returns "not
   implemented yet". Still open, and tracked as missing below: the first-level flyout tables (the
   document keeps them as prose) and the menu swap itself.
9. ~~Acquire corpus~~ **Partly done 2026-10-30.** The twelve PSP 7.04 sample images shipped with
   the application were extracted offline from the guest VDI with 7-Zip (no password, no boot) and
   all parse; `tests/corpus.rs` guards them. **2026-12-05:** all twelve also decode (composite,
   raster layers, masks, selection and alpha channels) and open through `photocraft-io`, in the
   CLI and the app. Still open: generate the feature matrix in the guest (16-bit, greyscale,
   palette, masks, alpha, selections, text, tubes) and decide whether to ask the community for
   donated files with written permission.
10. ~~Write `docs/psp-parity-checklist.md` generator~~ **Done 2026-11-27**:
    `cargo xtask psp-parity [--check]` writes the report from `psp_menu_catalog.rs` and the
    command registry. Current: **33 of 109 actionable rows wired (30.3%)**, 76 stubs, 0
    unregistered; 41 submenu groups and 2 list rows are structural. A test keeps the wired count
    from dropping below 33.
11. CI on the fork: workflows exist and the fork-specific failures are fixed (README tool-list
    test, lost exec bits, Linux disk), and the inherited nightly schedules are removed. **Blocked
    on the private-repo Actions minute quota** (2026-10-30), so nothing runs until the monthly
    reset, a spending limit, or a public repo.
12. **Missing after the 2026-11-27 clean install (blocks item 9):** the reference environment is
    absent. VirtualBox is not installed, `docs/psp/reference/` holds only its README (the three
    specs and two manuals were gitignored), and no VM, VDI or `PSP704_AE.iso` survived the NVMe
    upgrade. To resume the corpus matrix: reinstall VirtualBox, re-fetch and hash-verify the ISOs
    (`vm-images.md`), rebuild the Windows XP guest with `docs/psp/vm-setup.ps1`, reinstall PSP 7.04
    and recreate the snapshot.

### Still missing from item 8 (codeable now)

- ~~Menu swap~~ **Done 2026-12-14**: the 12 PSP menus replace Photoshop's in the in-window and
  macOS bars; stubs and unwired submenus are greyed with "not implemented yet"; ten captured
  flyouts are wired (see the M1 status above).
- First-level flyout tables: the catalog is still top-level only; the flyout contents are prose
  in `menu-tree.psp7.md`'s Notes column, and only the ten wired flyouts above have children so far.
- Shortcut remap: the menu rows of live commands still show their existing PhotoCraft defaults,
  not PSP's printed shortcuts (greyed stubs show none so a displayed key never runs another
  command).

## Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Upstream API churn (early alpha) | Constant rebase pain | Pin commit; keep our diff namespaced; send fixes upstream |
| PSP format edge cases (old files, exotic blocks) | Users cannot open their archive | Reader-first, skip unknown blocks, real corpus early, fuzz |
| Trademark objection to the name | Rebrand late = expensive | Decide name with a search before any public release |
| Scope creep into "Photoshop parity" | Never ships | PSP 7 is the spec; non-goals are explicit in docs/psp/VISION.md |
| Single-maintainer burnout | Project dies | Documentation-first, agent-assisted workflow, milestones small enough to finish |
| Effects quality vs PSP | "Not the same" complaints | Oracle tests against PSP output on reference images; publish comparisons |
