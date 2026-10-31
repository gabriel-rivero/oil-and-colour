# Decision log

Short ADRs. Newest last. Status: accepted | proposed | superseded.

---

## D1 -- Fork PhotoCraft instead of building from scratch

**Status:** accepted (2026-10-21)

**Context.** We need layers, tiles, undo, compositing (CPU + GPU), colour management, file I/O,
dialogs, a command engine and a test culture. Writing those again is 1-2 years before the first
PSP-specific feature. PhotoCraft has them, is Apache-2.0, is engine-first with a UI-swap seam, and
its menu-driven architecture is the closest thing to PSP's.

**Decision.** Fork PhotoCraft and replace its identity layer (menus, shortcuts, theme, layout,
terminology, formats, workflows). Keep upstream code close to upstream.

**Consequences.** We inherit early-alpha churn and a large codebase to learn. We gain ~700
commands, 631 wired menu items, both compositors and ~8,040 tests on day one. We must preserve
NOTICE/ATTRIBUTION and never call the result PhotoCraft or Photoshop.

---

## D2 -- Target Paint Shop Pro 7.04 as the behavioural spec

**Status:** accepted

**Context.** PSP 5-9 are all candidates. 7 is the version the community treats as the peak (last
"pure Jasc" era design, huge tube/script ecosystem); 9 is the best documented and the last Jasc
release.

**Decision.** Target PSP 7.04 behaviour. Use PSP 9's manual as the tie-breaker when 7 is ambiguous
or undocumented. Where 8/9 changed something for the better, note it and prefer 7 unless it is a
bug.

**Consequences.** Menu tree, shortcuts and defaults come from 7. The PSP 9 PDF is our primary
written oracle; we still need a PSP 7 manual and, ideally, a 7.04 install in a VM for screenshots
and dialog reference.

---

## D3 -- Licence our code Apache-2.0

**Status:** accepted

**Context.** PhotoCraft is `MIT OR Apache-2.0` in Cargo metadata and Apache-2.0 on GitHub. We want
one clear licence, patent grant included, compatible with the base.

**Decision.** Apache-2.0 for the fork and new crates. Keep `LICENSE-APACHE`, `LICENSE-MIT`,
`NOTICE` and `ATTRIBUTION.md` from upstream.

**Consequences.** Downstream distributions must preserve notices. Any new asset needs a row in
ATTRIBUTION.md in the same change, exactly as upstream requires.

---

## D4 -- Pin upstream at 38bc5e91 and merge, do not float

**Status:** accepted

**Context.** Upstream commits daily and its API is moving (0.12.0).

**Decision.** Base the fork on commit `38bc5e916c4d0d8536d8d81f2a4d3f2950b4c749` (2026-10-21) and
the `craft-libs` git revisions pinned in `Cargo.toml`. Track `upstream/main` as a remote and merge
weekly while the diff is small, monthly later. Every carried patch that is not PSP-specific goes
upstream instead.

**Consequences.** Builds are reproducible. Rebases are merges, not diffs. Upgrading upstream is a
deliberate task with tests, never a side effect.

---

## D5 -- Repository shape: fork in place, not vendored

**Status:** accepted and **done 2026-10-21** (re-rooted at `753c9f0`'s child commit)

**Context.** Current staging is `paintshop-rs/vendor/photocraft` plus our docs at the root. That is
easy to inspect but awful to rebase: two histories, our patches live as an external diff.

**Decision.** Re-root: `paintshop-rs` becomes the fork itself (`Cargo.toml`, `crates/`, `apps/` at
the root, `upstream` remote). Our files live in paths upstream does not touch: `crates/psp-*`,
`psp/`, `docs/psp/`.

**Consequences.** Normal `git merge upstream/main`. We inherit upstream's CI configs and must
adapt them. The staging `vendor/` clone was deleted (Gabriel's call, 2026-10-21); it is
re-creatable from GitHub at the pinned commit. Our docs moved to `docs/psp/` and the root
`README.md` stays ours (upstream's is preserved as `docs/psp/upstream-readme.md`).

---

## D6 -- Name: **Oil & Colour**, internal `paintshop-rs`

**Status:** accepted (2026-10-21)

**Context.** "Paint Shop Pro", "PaintShop", "Jasc" and "Animation Shop" are Corel/Alludo marks;
"Paint Shop" alone is also a Jasc/Corel trademark, and "Craft" is the ArtCraft/PhotoCraft suite's
family pattern (with "PaintCraft" already shipping as an Android app). A proposed "Paint Shop
Craft" was rejected for those reasons.

**Decision.** Public display name **Oil & Colour**, slug/repo `oil-and-colour`. It is the Victorian
trade term for the pigment-and-oils shop (*oil and colour shop* / *oil and colourman*), contains
none of the marks, and was free on GitHub, crates.io, npm and PyPI at check time. Keep
`paintshop-rs` for directories, crate prefixes and the repo until the fork is re-rooted.

**Consequences.** Descriptive compatibility ("a Paint Shop Pro-compatible editor") and factual
attribution ("built on PhotoCraft") are used in the subtitle and About box, never in the name.
A registrar check and a trademark search are still required before any public launch. No "Pro",
"Studio" or "Craft" suffixes.

---

## D7 -- Every user-visible action is an engine command

**Status:** accepted (inherited from upstream, kept deliberately)

**Context.** PSP's value is its menu tree, and we need parity to be measurable and automatable.

**Decision.** Every menu item, tool action and dialog is a command in the engine registry with id,
label, menu path, shortcut, params schema, `enabled` and `run`. UI-only state (zoom, panel layout)
stays in the shell. Dialogs that edit pixels must commit through an engine op.

**Consequences.** Parity = registry coverage; scripts, batch and agent control come free; the
`panic_hunt` fuzz covers new features automatically. Any feature that cannot be expressed as a
command is a design smell.

---

## D8 -- Build Browser and Workspaces before fancy effects

**Status:** accepted

**Context.** The stranded-user research says the two things people miss are folder browsing and
whole-session workspaces. Effects can be added incrementally; workflows are what make the app
usable daily.

**Decision.** M4 in the roadmap, before the Effects families.

**Consequences.** Early releases are useful for real work even with a thin effects set. We must
extend upstream's layout-only workspaces to reopen documents, including a policy for unsaved ones.

---

## D9 -- Windows, macOS and Linux are all first-class

**Status:** accepted

**Context.** PSP refugees are mostly on Windows today, but the loudest demand is from Linux/macOS
users who cannot run PSP at all.

**Decision.** All three ship from v0.1 onward. No platform-only features. wgpu backends (DX12,
Metal, Vulkan) with software fallback tested.

**Consequences.** CI needs three runners eventually. Tablet input is the known platform-specific
pain (upstream isolates it in one crate).

---

## D10 -- Local-first, offline, no accounts, no telemetry

**Status:** accepted

**Context.** PSP 2023 requires online activation; users are tired of it. Our audience values
offline tools.

**Decision.** No network calls in the product except explicit user actions (open URL, check for
updates if enabled). No analytics. No generative-AI services.

**Consequences.** Crash reports are opt-in and file-based. Update checks are an explicit setting,
off by default in portable builds.

---

## D11 -- Format policy: read broadly, write narrowly

**Status:** accepted

**Context.** PSP format versions 3-15 exist (PSP 5 through 2023). Writing every version is
unnecessary; reading the user's archive is essential.

**Decision.** Read v3-v7 fully, v8+ best-effort by skipping unknown blocks. Write a clean v5
(PSP 7) file. Satellite formats (`.tub`, `.jbr`, `.pal`, ...) are read-only until a writer is
needed.

**Consequences.** We can claim "opens your PSP files" early. Save compatibility is verified against
real PSP 7 in a VM before we advertise it. Round-trip of newer files may drop features PSP 2023
added; document that.

---

## D12 -- Clean room: specs and observation, never code or assets

**Status:** accepted

**Context.** We want behavioural fidelity without legal exposure.

**Decision.** Implement from the public Jasc/Corel format specs and from observing PSP in a VM.
Never copy Corel/Jasc code, shaders, icons, cursors, tubes, brushes, frames, gradients, scripts,
manuals or sample images into the repo. Reference PDFs stay in `docs/psp/reference/` and are
gitignored. PhotoCraft's clean-room rules apply unchanged.

**Consequences.** Slightly slower UI work (we draw our own icons). No legal ambiguity about assets.
Compatibility claims are factual, not implied endorsement.

---

## D13 -- Agent-first development (99.9% AI-driven)

**Status:** accepted (2026-10-21)

**Context.** The project is executed almost entirely by AI agents under human direction. Agents
start cold, lose context, and cannot ask a colleague at the next desk. The bottleneck is context,
not typing.

**Decision.** Build the project so an agent can pick it up from the repository alone:

- docs/psp/HANDOVER.md is the entry point for every session and is updated at the end of every session.
- Docs are the memory: decisions, rationale and gotchas are written down the moment they are
  learned, never left in a chat log.
- The command engine is the automation API; the control protocol (TCP JSON + screenshots) is how
  agents drive and verify the UI.
- Tests are the contract: a change is done when the suite (including panic_hunt and parity
  checks) is green, not when the code compiles.
- Work is sliced into PR-sized tasks with explicit exit criteria (see docs/psp/roadmap.md), so a
  session can finish something rather than starting five things.
- CI must be runnable non-interactively, and generated artefacts (parity checklist, snapshots)
  must be reproducible from the repo.

**Consequences.** Documentation upkeep is part of the definition of done, not an afterthought.
Every reusable procedure becomes a skill or a script in scripts/. The human's job is direction
and taste (naming, scope, trade-offs), not implementation. When docs and code disagree, the docs
are treated as a bug report against the code or against themselves -- never silently ignored.

---

## D14 -- The reference guest is Windows XP, not Windows 2000

**Status:** accepted (2026-10-25)

**Context.** The Windows 2000 guest installs but its GUI setup phase never completes: after
"Installing Components" it re-enters "Installing Devices" and "Regional Settings" forever, while
the disk itself is finished (`boot.ini` rewritten to the final entry, ~5,300 files copied,
`setuperr.log` clean apart from benign certificate noise). Diagnosing that is Windows setup
archaeology with no value to us. PSP 7.04 shipped for Windows XP as well as 2000, and XP renders
the same classic Win32 controls.

**Decision.** Use the `Windows XP` VirtualBox guest as the reference machine. Capture with the
committed host-side helpers in `docs/psp/vm-tools/`. Keep the Windows 2000 VM and section 11 of
`docs/psp/vm-plan.md` as a record of the failure, not as a plan.

**Consequences.** The guest's own Windows UI is Spanish while PSP's is English: never transcribe a
Windows dialog's wording as if it were PSP's. Captures are 952x727 (the guest framebuffer), not
1024x768.

---

## D15 -- CI policy for the fork: no schedules, manual platform jobs

**Status:** accepted (2026-10-30)

**Context.** The fork inherited PhotoCraft's workflow set, including nightlies for FreeBSD (a VM
build of one to several hours), perf and Windows ARM64, plus SonarCloud, Nix, mdBook and packaging
lint on every push. Every scheduled run failed here, and the minutes they burned exhausted the
private repository's Actions quota -- after which every job was created and failed in two seconds
with zero steps.

**Decision.** No schedule: triggers in this repository. CI runs on push and pull requests only;
FreeBSD, perf and Windows ARM64 stay as workflow_dispatch (plus their packaging-path PR
triggers). SonarCloud, Nix, Documentation and Packaging lint are disabled as workflows until
there is a reason and a secret for them. Dependabot stays under review while minutes are scarce.

**Consequences.** The fork is not woken up daily by jobs it cannot pass. Platform coverage is
deliberate, not ambient. When the repository goes public, free standard runners make a wider
matrix affordable again -- revisit this then, but still without nightlies unless a result actually
changes what we do.
