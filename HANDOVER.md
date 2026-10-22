# Handover

Last updated: **2026-10-21** (evening, desktop).
Read this first, then `VISION.md`, then `docs/roadmap.md` section "Immediate backlog".

## 1. Where the work stands

Phase: end of investigation, start of the fork. **No PSP-specific code has been written yet.**
Everything is documentation plus staged tooling.

Decided (see `docs/decisions.md`):

- Fork **PhotoCraft** (Apache-2.0) rather than build from scratch (D1).
- Behaviour spec is **PSP 7.04**, PSP 9 manual as tie-breaker (D2).
- Our licence: **Apache-2.0** (D3).
- Base pinned at **`38bc5e91`** (2026-10-21) (D4).
- Public name **Oil & Colour** (slug `oil-and-colour`); internal `paintshop-rs` (D6).
- Every menu item is an **engine command** (D7).
- **Browser + Workspaces before effects** (D8).
- Read PSP formats broadly, write PSP 7-compatible narrowly (D11).

## 2. Machine state

### Desktop (this machine, Windows, `DESKTOP\gabri`, tailnet `100.94.212.71`)

Project directory: `C:\Users\gabri\projects\paintshop-rs\`

| Item | State |
|---|---|
| Rust | rustup **1.99.1** (msvc), `%USERPROFILE%\.cargo` -- installed 2026-10-21 |
| C++ linker | **VS 2022 Build Tools** 17.14.42, VCTools / MSVC 14.44.35207 -- installed 2026-10-21 |
| PhotoCraft clone | `vendor/photocraft` @ `38bc5e916c4d0d8536d8d81f2a4d3f2950b4c749`, clean, 1,929 files |
| Reference PDFs | `docs/reference/` (3 specs + 2 manuals), gitignored |
| Build status | **Blocked, then fixed, pending reboot** -- see below |

**The blocker:** Smart App Control was **on** (`VerifiedAndReputablePolicyState = 1`). Every
locally compiled binary was refused with `An Application Control policy has blocked this file.
(os error 4551)`; CodeIntegrity log 3033/3077 named `build-script-build.exe`. No exclusions exist.
It was also blocking ComfyUI's embedded Python. Registry set to `0` with elevation on 2026-10-21;
**a reboot is required before it stops enforcing**. This is one-way: SAC cannot be re-enabled
without resetting Windows. Details: `docs/dependencies.md`, section "Windows desktop".

After reboot, verify with:

```powershell
cd C:\Users\gabri\projects\paintshop-rs\vendor\photocraft
$env:PATH="$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo check --workspace --all-targets
```

If it still reports os error 4551, SAC did not take effect: check
`(Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\CI\Policy').VerifiedAndReputablePolicyState`
(expect `0`) and reboot again.

### Server (`gabriel-server`, Intel N250, 4c/16 GB, no dGPU)

`ssh grivero@gabriel-server` (tailnet `100.76.61.107`; Tailscale must be up -- it was stuck
"starting" on the desktop at one point, `tailscale up` fixed it).

- Project copy: `~/projects/paintshop-rs/` (README, docs, spec PDFs, `vendor/photocraft` source only)
- **Verified there on 2026-10-21:** `cargo check --workspace --all-targets` PASS, zero errors,
  ~6m50s; `cargo build --release -p photocraft-engine -p photocraft-psd` PASS, ~6m.
- Toolchain was **removed** after verification (rustup uninstalled, apt rustc/cargo removed,
  `target/` deleted) to hand the desktop clean. Do not assume cargo exists there.
- No GPU: GUI only via llvmpipe/Vulkan, slow. Real UI work belongs on the desktop.

### GitHub

Private repo: <https://github.com/gabriel-rivero/oil-and-colour> (created 2026-10-21, branch `main`).
First push: `619631b` -- docs only, 12 files. `vendor/` and the reference PDFs are gitignored;
they get re-cloned or re-rooted per D5. Auth comes from the stored `git` credential for
`gabriel-rivero` (token scopes: `repo`, `workflow`).

### Obsidian

`ObsidianMainVault/Projects/Paintshop-RS.md` is the index note; it points here and records the
handover chain (server -> desktop).

## 3. What is verified vs assumed

Verified:

- Upstream builds and passes `cargo check` on Linux.
- Upstream's release build of engine + psd succeeds.
- Our desktop toolchain is complete except for the SAC reboot.
- The PSP format has public specs v3-v8; v5, v6, v7, v8 PDFs are on disk.
- No Rust crate exists for the PSP image format (crates.io, 2026-10-21).
- PSP 2023 is the last release, Windows-only, dormant per Corel support (Mar 2025).

Assumed / not yet verified:

- That wgpu/DX12 runs on this desktop's GPU (no GUI launch yet).
- The full `cargo test --workspace` suite on any machine (upstream says ~8,040 tests; slow).
- That our planned `.psp` writer output opens in real PSP 7 (needs a VM).
- Any performance number on this hardware.
- The exact PSP 7 menu tree (extraction from the PSP 9 PDF is still TODO).

## 4. Next actions, in order

1. **Reboot**. Re-run `cargo check --workspace --all-targets`; expect a clean pass (~5-10 min).
2. `cargo run --release -p photocraft` -- confirm a window appears and the canvas works. Capture a
   screenshot through the control channel (`docs/development.md` upstream, `--control`) as the
   visual baseline before we change anything.
3. `cargo test --workspace` -- record pass/fail and wall time in this file.
4. Re-root the repo as a fork (D5): move `Cargo.toml`, `crates/`, `apps/`, etc. to
   `C:\Users\gabri\projects\paintshop-rs\`, add `upstream` remote, commit the current docs.
5. Extract the PSP 9 menu tree from `docs/reference/psp9-user-guide.pdf` (no PDF text extractor is
   installed; `python` is the Windows Store stub, `pdftotext` absent). Options: install poppler,
   `cargo install pdftotext`, or parse the PDF with a Rust crate in a throwaway binary. Output: a
   machine-readable list -> first draft of `psp_menu_catalog.rs`.
6. Create `crates/psp-format` skeleton: signature/header parsing, block walker, tests from the
   spec, register in `xtask/src/layers.rs` as L0.
7. Start corpus collection: post in the PSP community for donated `.psp` files with written
   permission; meanwhile generate fixtures from the spec.
8. Set up CI on the fork (check, layers, tests, wasm, snapshot) once a remote exists.

## 5. Gotchas learned the hard way

- **Smart App Control** is the single biggest Windows landmine: it silently blocks every unsigned
  binary, including cargo build scripts, and there are no exclusions. Check it first on any fresh
  Windows machine.
- **Tailscale can be "Running" but not connected.** `tailscale status` said "starting"; `tailscale
  up` brought the tailnet back and `gabriel-server` resolved again. `ssh gabriel-server` fails
  until then.
- **The vault note existed only on the server.** The desktop vault had no `Paintshop-RS.md`; it
  was copied over scp. If the vault and the server disagree, the project dir on the server is the
  older copy -- the desktop is now ahead.
- **Upstream is early alpha and moves daily.** Never build against `main` without pinning; the
  pinned `craft-libs` git revisions in `Cargo.toml` matter as much as the photocraft commit.
- **`cargo check` still needs the linker** (build scripts are executables). "No linker" does not
  look like a linker error on Windows; it looks like os error 4551 under SAC.
- **The Corel PSP specs are copyrighted.** Keep them in `docs/reference/` (gitignored), cite
  facts, never copy text into shipped docs.

## 6. Open questions for Gabriel

1. ~~**Public name.**~~ **Resolved 2026-10-21: Oil & Colour** (`oil-and-colour`). The Victorian
   trade term for the pigment-and-oils shop; free on GitHub, crates.io, npm and PyPI at check time;
   no overlap with Corel marks or the Craft suite. Registrar check and trademark search still owed
   before launch. See `VISION.md` -> "Chosen name" and D6.

2. **GitHub.** Private repo: <https://github.com/gabriel-rivero/oil-and-colour> (created
   2026-10-21). Auth works through the stored `git` credential for `gabriel-rivero`; the token has
   `repo` + `workflow` scopes. Push from this directory with `git push`.
2. **Repo hosting.** Private GitHub repo now, or keep it local until the fork is re-rooted?
3. **Target hardware floor.** "Runs on a 2015 laptop with Intel HD" vs "modern integrated GPU"?
   This sets the performance budget and the GPU fallback work.
4. **Corpus sourcing.** Are you comfortable asking the PSP community for donated files, or do we
   generate everything in a VM from the archive.org PSP 7 ISO?
5. **Scope of "nearly identical".** Do we reproduce PSP's 256-colour toolbar artwork era look, or
   a modern flat take on the same layout? (Recommendation: same layout and behaviour, modern
   rendering, our own icons.)
6. **Time budget.** Part-time solo (roadmap estimates assume ~20 h/week), or is this meant to be
   an agent-driven sprint?

## 7. File map

```
paintshop-rs/
  README.md                 project overview + quick start
  VISION.md                 why, who, what "nearly identical" means, naming/IP
  HANDOVER.md               this file
  .gitignore
  docs/
    landscape.md            market + prior art + format ecosystem (2026-10-21)
    psp-features.md         feature inventory, status tags, priorities
    architecture.md         fork architecture, new crates, rebase, budgets
    roadmap.md              M0-M8, exit criteria, immediate backlog
    decisions.md            ADRs D1-D12
    investigation.md        original server research log (historical)
    dependencies.md         what was installed on each machine, how to remove it
    reference/              copyrighted PDFs (gitignored) + README
  vendor/photocraft/        upstream clone @ 38bc5e91 (staging until D5 re-root)
```
