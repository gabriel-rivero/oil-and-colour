# Dependencies installed for paintshop-rs testing

Purpose: evaluate whether PhotoCraft (fork base candidate) builds/tests on THIS server (Intel N250, 4 cores, 16 GB RAM, no discrete GPU). Log everything installed so it can be removed when the project moves to the desktop.

## System packages (apt, sudo) — 2026-10-21

| Package | Version | Why | Remove with |
|---|---|---|---|
| rustc | 1.93.1-1ubuntu1 | initial attempt via apt | `sudo apt-get remove --auto-remove rustc cargo` |
| cargo | 1.93.1-1ubuntu1 | same | (included above) |

NOTE: apt rustc 1.93.1 is TOO OLD for PhotoCraft (workspace needs rust-version = 1.95, edition 2024). Kept apt rustc installed only because removal is trivial; the actual toolchain used is rustup's (below). If you want a fully clean system: `sudo apt-get remove --auto-remove rustc cargo`.

## User-local (rustup, no sudo) — 2026-10-21

| What | Where | Why | Remove with |
|---|---|---|---|
| rustup + stable toolchain (rustc/cargo 1.99.1) | ~/.rustup, ~/.cargo | PhotoCraft needs ≥1.95 | `rustup self uninstall -y` (removes both dirs) |
| Cargo registry cache + sources | ~/.cargo/registry | deps fetched during build | removed by same uninstall |
| Build target dir | ~/projects/paintshop-rs/vendor/photocraft/target (~GB-scale) | build/test artifacts | `rm -rf vendor/photocraft/target` |

## Already present on system (NOT installed by us — do not remove)

- mesa-vulkan-drivers 26.0.8 (incl. lavapipe/lvp_icd.json — software Vulkan via llvmpipe) → GUI-grade wgpu can run on this server, slowly, without a GPU
- git 2.55.0

## CLEANUP COMPLETED — 2026-10-21

All removed and verified:
- `rustup self uninstall -y` → ~/.cargo, ~/.rustup gone ✓
- `sudo apt-get remove --auto-remove rustc cargo` → `which rustc cargo` empty ✓
- `rm -rf vendor/photocraft/target` → gone ✓

Remaining on disk (intentional): `~/projects/paintshop-rs/` (README, docs, spec PDF, vendor/photocraft clone ~source only, no build artifacts).

## Windows desktop (gabriel-desktop, DESKTOP\gabri) — 2026-10-21

Project dir on the desktop: `C:\Users\gabri\projects\paintshop-rs\` — **since 2026-10-21 evening the
repo is the fork itself** (PhotoCraft at the root, our docs in `docs/psp/`); the `vendor/photocraft`
staging clone is gone.

| What | Where / version | Why | Remove with |
|---|---|---|---|
| rustup + stable-msvc toolchain | `%USERPROFILE%\.rustup`, `.cargo`; rustc/cargo **1.99.1** | PhotoCraft needs ≥1.95, edition 2024 | `rustup self uninstall -y` |
| VS 2022 Build Tools (VCTools workload, MSVC 14.44.35207) | `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools` | MSVC linker for the msvc host target; none was installed before | VS Installer → uninstall, or `winget uninstall Microsoft.VisualStudio.2022.BuildTools` |
| PhotoCraft base | repo root (`Cargo.toml`, `crates/`, `apps/`) @ `38bc5e91` | fork base, now re-rooted (D5); `upstream` remote tracks storytold/photocraft | it *is* the repo |
| VirtualBox 7.2.22 (`VBoxManage` in `C:\Program Files\Oracle\VirtualBox`) | installed 2026-10-21 via winget (`Oracle.VirtualBox`) | PSP 7 reference VM (`docs/psp/vm-plan.md`) | `winget uninstall Oracle.VirtualBox` |
| AMD-V / SVM enabled in UEFI | firmware setting, changed 2026-10-22 (was `Virtualization Enabled In Firmware: No`) | VirtualBox needs hardware virtualization; verified with a scratch headless VM | UEFI → SVM Mode → Disabled (VBS/Hyper-V must stay off either way) |

**Gotcha — Smart App Control blocks every locally built binary.** Default Windows 11 install had SAC **on** (`HKLM\SYSTEM\CurrentControlSet\Control\CI\Policy\VerifiedAndReputablePolicyState = 1`). Symptom: build scripts die with `An Application Control policy has blocked this file. (os error 4551)` and CodeIntegrity event 3033/3077 naming `build-script-build.exe`. No exclusions exist; unsigned dev binaries cannot run while SAC enforces. Fixed by setting `VerifiedAndReputablePolicyState = 0` (elevated) — takes effect **after a reboot**. Turning SAC off is one-way: it cannot be re-enabled without resetting Windows. Also affects other local tooling (ComfyUI's embedded Python was already being blocked).

## Reference documents (not installed software)

`docs/psp/reference/` now holds the copyrighted oracles, all gitignored: `psp9-user-guide.pdf` (5.4 MB,
corel.com), `psp8-getting-started.pdf` (6.4 MB, corel.com), and file-format specs v5 (PSP 7),
v6 (PSP 8), v7 (PSP 9, pre-existing) and v8 (PSP X) from the telegraphics.net mirror. They are
documentation only -- nothing to uninstall; delete the directory if you want the space back.

## Hardware fit notes (for desktop handoff)

- Full workspace `cargo check --all-targets`: PASSED clean, ~6m50s wall on 4 cores (N250). CPU-bound, fine.
- Release build of engine+psd crates: ~5m40s. Fine.
- Release test compile of engine+psd+algo: long (>10 min compile before tests execute) — the 3-pack test run needs a patient window or the desktop.
- 16 GB RAM + 314 GB free disk: adequate for check/build/test; full `cargo test --workspace` (~8,040 #[test] fns) recommended on desktop.
- GUI runtime: should work under llvmpipe (software Vulkan) for a smoke test; expect slow compositing. Real UI evaluation belongs on the desktop with the dGPU.
