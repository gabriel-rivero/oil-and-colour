# Vision

## One line

A free, open-source, native image editor that is a near-identical successor to Jasc Paint Shop
Pro 7 -- familiar down to the menu you reach for, the palette that is where you expect it, and the
`.psp` file you can still open -- running on Windows, macOS and Linux, with no subscription, no
account, no telemetry and no web view.

## Why

Paint Shop Pro won a generation of hobbyist retouchers, web-graphic makers and craft/scrapbook
communities because it was *light, cheap, menu-driven and fast*. It was not Photoshop: it did not
try to be a production pipeline, it tried to be a tool you could learn in an afternoon and still be
productive in years later.

That product no longer exists in a healthy form:

- The last release is **PaintShop Pro 2023** (September 2022), Windows-only, sold by Alludo
  (Corel, owned by KKR). In March 2025 Corel support told a customer there were **no plans for
  major new features in 2025**, describing a "shift in corporate strategy"; the official user
  forum closed in February 2024. The product is effectively dormant.
- Users who left Windows run it under Wine, or keep an old Windows VM alive.
- The free alternatives all target a different taste: GIMP (Photoshop-class, heavy), Krita
  (painting-first), Pinta (Paint.NET-minimal), Photopea (web, subscription-adjacent). None offers
  PSP's workflow: Browser, Workspaces, Picture Tubes, one-click Enhance Photo, Effects families.
- Nobody is building a PSP clone. As of October 2026 there is no open-source project, and no Rust
  crate, that reads or writes the PSP file format, let alone reproduces the application.

At the same time the engineering path is finally cheap: PhotoCraft proved a pure-Rust,
engine-first, ~700-command image editor with a CPU oracle and a GPU compositor can reach
Photoshop menu parity in weeks. The hard parts (layers, tiles, undo, colour management, PSD,
compositing, tests) are solved and Apache-2.0. What is missing is the PSP identity, PSP's two
killer workflows, and the PSP file format.

## Who it is for

1. **Stranded PSP users.** People with 10-25 years of muscle memory, `.psp` files on disk, and
   either an old Windows licence or a Linux/macOS machine. They are the reason the project exists
   and the standard every decision is measured against.
2. **Light-touch retouchers.** People fixing photos, making web graphics, banners, thumbnails,
   forum signatures -- users for whom Photoshop is overkill and GIMP is a second job.
3. **The craft/tube/scrapbook community.** PSP's Picture Tubes, picture frames, brushes and
   script ecosystem is a culture of its own. Losing it to a dead product would be a real loss.
4. **Low-power and offline users.** Old laptops, integrated GPUs, no internet, no account.

## What "nearly identical" means

Parity is measured, not vibes. The target is PSP 7.04 behaviour, with PSP 9 as a tie-breaker when
7 is ambiguous (both are Jasc-era and documented in public manuals).

- **Menus and shortcuts.** The same top-level menus (File, Edit, View, Image, Adjust, Effects,
  Selections, Layers, Objects, Window, Help), the same submenu families, the same item names, the
  same default shortcuts. A PSP 7 user should be able to sit down and not read documentation.
- **Layout.** Tool palette on the left, Color palette with stroke/fill styles at the bottom, Layer
  palette on the right, context-sensitive Tool Options window, Overview window, dockable and
  roll-up palettes.
- **Workflows.** Browser (folder thumbnails) and Workspaces (layout *plus* the set of open images)
  are first-class, not an afterthought.
- **Dialogs.** Same parameters, same order, same live preview, same "last used" memory.
- **Files.** Read `.psp`/`.pspimage` (format versions 3-7 at minimum, later versions best-effort),
  write a clean PSP 5-7-compatible file, and handle PSP's satellite formats: `.tub`, `.jbr`,
  `.pspbrush`, `.jsl`, `.pfr`, `.pal`, gradients and masks.
- **Feel.** Fast startup, responsive canvas, small memory footprint. PSP's reputation was "it
  just moves".

"Nearly identical" does **not** mean pixel-identical 1999 chrome. We reproduce workflow and
behaviour; we do not ship Jasc's bitmaps, icons, cursors, tubes or other assets, and we do not
clone their code. See IP stance below.

## Product principles

1. **Familiarity beats novelty.** No node graphs, no ribbon redesigns, no modal workflows borrowed
   from other editors. If PSP did it a certain way, that is the default; improvements are opt-in.
2. **Fast and light.** Cold start under one second on an SSD, 50 MP documents editable on an
   integrated GPU, no background indexers. Performance is a feature with budgets, not a hope.
3. **Local-first, offline, private.** No account, no cloud, no telemetry, no generative-AI calls
   home. Everything works on a plane.
4. **Native, no web view.** Rust all the way down; egui/wgpu desktop shell. No Electron, no Tauri.
   A wasm build may exist as a bonus, never as the product.
5. **Open formats, no lock-in.** PSP files read and written; PSD/TIFF/PNG/JPEG/WebP/GIF/ORA
   import and export. Our own native format, if any, must be documented.
6. **Nothing is lost.** Autosave, crash-safe writes, unlimited* undo (*memory-bounded), and a
   command log that can be replayed. Losing a user's work is the only unforgivable bug.
7. **Everything is a command.** Every menu item, tool action and dialog is an engine command with
   an id. That gives us scripting, batch processing, keyboard remapping and agent automation for
   free -- and it is how parity gets measured.
8. **Cross-platform parity.** Windows, macOS and Linux are all first-class. A feature that only
   works on one platform is unfinished.
9. **Clean room.** Behaviour and look studied from public manuals and observation. Code, shaders,
   assets and text are ours or permissively licensed. The Corel/Jasc file-format specs are public
   documents; we implement from them and cite them.

## Differentiators (why anyone switches)

| Feature | Why it matters | Base status |
|---|---|---|
| **Browser** | PSP's folder thumbnail grid: browse, open, rename, delete, get info without leaving the editor. GIMP and Krita still do not have it. | Not in PhotoCraft; build |
| **Workspaces** | Save and restore a whole session: window layout *and* the open images, at their zoom and scroll. PhotoCraft has layout-only workspaces; extend to documents. | Partial; extend |
| **Picture Tubes** | Click-to-spray multi-cell image stamps (`.tub`), the backbone of PSP's craft community. | Not in base; build |
| **Stroke/Fill styles** | Per-tool foreground/background with solid, gradient, texture or null, plus per-tool locking. | Not in base; build |
| **Enhance Photo one-clicks** | Fade correction, clarify, backlight, fill flash, red-eye, JPEG-artifact removal, moire removal, scratch removal, automatic colour/contrast/saturation. | Algorithms partially in base; expose as PSP commands |
| **PSP file format** | Open the archive, save back to it. Nobody else does this. | Not in base; build `psp-format` |
| **Light footprint** | Runs well on the hardware PSP users actually have. | Base is efficient; keep budgets |

## Non-goals (for v1)

- Photoshop plugin (`.8bf`) compatibility, Adobe Camera Raw pipeline parity, CMYK print
  production workflows beyond what PSP 7 offered.
- Cloud libraries, asset marketplaces, accounts, subscriptions.
- Generative AI features. Optional local filters are acceptable later; nothing that requires an
  account or sends images anywhere.
- Animation Shop (frame animation) -- deferred; GIF export and a simple frame tool only.
- Video editing, RAW developing suites, DAM/organizer features beyond the Browser.
- Pixel-perfect 1999 chrome, Jasc icons, or bundled Corel content.

## Success criteria

Near-term (v0.1, "it is PSP-shaped"):

- [ ] Builds and runs on Windows, macOS and Linux from a clean checkout.
- [ ] PSP menu tree present and every item wired to a command (target: 100% of the PSP 7 tree).
- [ ] PSP layout, theme and tool options in place.
- [ ] `.psp` round-trip for PSP 5-7 files with a real-file corpus.
- [ ] Browser and Workspaces usable end-to-end for a real editing session.
- [ ] Crash-free on the command fuzz suite; autosave verified.

Long-term (v1.0, "you can delete PSP"):

- [ ] A PSP 7 user completes their normal workflow for a week without opening Windows.
- [ ] 95%+ feature parity against the PSP 9 manual, with the gaps documented.
- [ ] Round-trip fidelity on 99%+ of corpus files; unreadable files degrade with a clear error.
- [ ] Startup < 1 s, 24 MP document open < 2 s, 24 MP Gaussian blur < 500 ms on integrated GPU.
- [ ] Packages for Windows (signed installer), macOS (notarized .dmg), Linux (Flatpak + AppImage).
- [ ] Documentation and a migration guide ("your PSP habits, mapped").

## Naming and IP stance

- **Trademarks.** "Paint Shop Pro", "PaintShop", "Jasc", "Animation Shop" belong to Corel/Alludo.
  We never use them in the product name, logo, domain, package id or installer. Descriptive use
  ("opens Paint Shop Pro files", "PSP-compatible") is fine and honest.
- **Assets.** No Jasc/Corel icons, cursors, splash art, tubes, brushes, frames, gradients,
  scripts, manuals or sample images are redistributed. Reference PDFs stay local and gitignored.
- **Code.** Clean-room from public specifications and observed behaviour. Where we fork
  PhotoCraft we keep its licence, NOTICE and attribution.

### Evaluated and rejected: "Paint Shop Craft" (2026-10-21)

The idea was to honour both lineages at once: PSP's "Paint Shop" plus PhotoCraft's "{Function}Craft"
pattern. Two independent problems kill it:

1. **"Paint Shop" is itself a trademark, not just part of one.** The PSP 8 manual's trademark page
   states: *"Animation Shop, ImageCommander, Media Center Plus, Paint Shop and the Jasc orbit logo
   are trademarks of Jasc Software, Inc. Jasc, Paint Shop Pro, and The Power to Create are
   registered trademarks of Jasc Software, Inc."* Corel's corporate boilerplate likewise lists
   "Paint Shop" as a Corel mark. A suffix does not create a distinct commercial impression in the
   same class of goods (image-editing software), so "Paint Shop Craft" reads as a variant of the
   mark. This is the exact fact pattern trademark oppositions are made of.
2. **"Craft" is now someone else's family name.** PhotoCraft ships alongside ArtCraft, VectorCraft,
   FilmCraft, LightCraft, EffectCraft, DesignCraft and others; their site presents the set as the
   "Craft Apps" suite. "PaintCraft" is also already a shipped Android app (PaintCraft: Pixel
   Studio, 100k+ downloads). Apache-2.0 grants no trademark rights (section 6), so we can say
   "built on PhotoCraft" factually but should not join the family by name.

**Honour the shoulders in the subtitle, not the brand.** The pattern that works:

> **<DistinctName>** -- a Paint Shop Pro-compatible editor, built on PhotoCraft.

That is nominative, factual, credits the base, and stays clear of both marks. The About box and
README can say "in the spirit of Jasc Paint Shop Pro 7" and thank the PhotoCraft project by name;
neither phrase may imply endorsement or affiliation.

### Chosen name: **Oil & Colour** (2026-10-21)

Display name **Oil & Colour**; slug and repo `oil-and-colour`.

Why this one:

- **It is the real ancestor of the paint shop.** In Victorian Britain the trade was the *oil and
  colour shop* / *oil and colourman* -- the shop that ground pigments, sold oils, varnishes and
  brushes to painters before "paint shop" was a phrase. Advertisements and trade directories from
  the 1770s-1900s use it constantly ("Mount Pleasant Oil and Colour Store", Liverpool, 1844;
  "oil and colour merchant", Plymouth, 1822; Sennelier opened as a *colour shop* in Paris in 1887).
  It is not a coined homage, it is the thing itself, one century earlier.
- **Three words, zero overlap with the marks.** It contains neither "Paint", "Shop" nor "Craft",
  so it side-steps the Corel mark and the ArtCraft family pattern entirely. "Colour" is a
  descriptive term for pigment, not a brand.
- **Available where it matters** (checked 2026-10-21): free as a GitHub namespace, crates.io crate,
  npm package and PyPI project; `oilandcolour.com/.app/.dev/.org` had no A records at check time.
  A registrar/whois check and a proper trademark search (USPTO/TSDR + EUIPO) are still required
  before launch -- "Oil & Colour" is descriptive for art materials, so it is a weak mark by nature,
  which cuts both ways.
- **It sets the tone.** The product is called after a shop that sold pigment, not after the
  software category. That matches the goal: a small, honest, craft-scale tool.

Usage:

> **Oil & Colour** -- a Paint Shop Pro-compatible editor, built on PhotoCraft.

The ampersand is part of the display name; in prose and package names use "Oil and Colour"
(`oil-and-colour`). Avoid "Oil & Colour Pro", "Oil & Colour Studio" and similar suffixes that
recreate the PSP naming pattern.

- **Name criteria for any future rename:** two syllables or fewer, pronounceable, searchable,
  no trademark conflict in software, available namespaces, and it must not imply it *is* Paint
  Shop Pro or part of the Craft suite. **Decision owner: Gabriel.**
- Internal names (`paintshop-rs`, crate prefixes, directory names) stay as they are for now; the
  crate prefix is revisited at the fork re-root (D5).
