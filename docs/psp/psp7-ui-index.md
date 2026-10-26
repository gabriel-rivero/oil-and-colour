# PSP 7 UI capture index

Screenshots of **Jasc Paint Shop Pro 7.04** (the build from `PSP704_AE.iso`, see
`docs/psp/vm-images.md`) running in the `Windows XP` VirtualBox guest on
2026-10-25. They are the evidence behind `docs/psp/menu-tree.psp7.md`, which is
the file we commit; the PNGs themselves stay in this gitignored tree because
they show Jasc's artwork (see `docs/psp/vm-plan.md` section 9).

Captured from the host with `VBoxManage controlvm "Windows XP" screenshotpng`,
no Guest Additions and no in-guest tool. Guest display 1024x768; every capture
is 952x727 because that is the framebuffer size.

## State per pass

| Pass | Guest state | Files |
|---|---|---|
| A | No document open, Tip of the Day dismissed | `menu-00-bar.png`, `menu-01-file-nodoc.png` |
| B | 300x300 image, 16.7M colours (24 bit), transparent, one layer (`Image2`) | `menu-00-bar-with-doc.png`, `menu-01..12-*.png` |
| C | Same, submenus opened | `menu-XX-*-<flyout>.png` |
| C2 | Same document with everything selected (marching ants) | `menu-00-bar-with-selection.png`, `menu-01..12-*-selection.png` |
| D | Dialogs | `dialog-new-image.png`, `dialog-about.png` |

Pass C2 exists because PSP greys items differently depending on whether a selection
is active: with a full selection, Image > Crop To Selection goes from greyed to
enabled, and Selections gains Cut/Copy-adjacent entries. Compare B and C2 per menu to
derive an `enabled` predicate instead of guessing one.

## Naming

```
menu-00-bar.png                 menu bar only (pass A)
menu-00-bar-with-doc.png        menu bar only (pass B: all menus present)
menu-NN-<menu>.png              a top-level menu open
menu-NN-<menu>-<flyout>.png     a submenu open (the parent menu is visible too)
dialog-<name>.png               a dialog
```

`NN` is the menu bar order: 01 File, 02 Edit, 03 View, 04 Image, 05 Effects,
06 Colors, 07 Layers, 08 Objects, 09 Selections, 10 Masks, 11 Window, 12 Help.

## What is not captured yet

- Tool Options palettes for every tool; toolbar customisation; palette menus.
- Dialog interiors beyond New and About (Preferences, Image Size, Resize,
  Canvas Size, Colour Depth, Adjust/*, Effects/*, Layers/*, Selection/*).
- Window metrics (menu font size, item height, palette chrome) — needs pixel
  measurement on the captures, not more screenshots.

The per-item transcription and these gaps are tracked in
`docs/psp/menu-tree.psp7.md`.
