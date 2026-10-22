# VM install media manifest

Committed on purpose: the images themselves live in `docs/psp/reference/vm/` (gitignored, never
redistributed -- see `docs/psp/vm-plan.md` section 9), so this file is the only durable record of
*which* build the PSP 7 observations came from. Keep it in step with what is actually on disk.

Images are placed here, not downloaded by the agent without Gabriel's say-so:

```
docs/psp/reference/vm/            install ISOs (gitignored)
docs/psp/reference/vm/disks/      VDI disks (gitignored)
```

Record one row per image as soon as it lands. Hash from the host:

```powershell
Get-FileHash 'docs\psp\reference\vm\<file>' -Algorithm SHA256
```

## Current images

Status 2026-10-22: **none present** -- `docs/psp/reference/vm/` is empty (only an empty `disks/`).
Acquiring Windows 2000 Pro SP4 and PSP 7.04 is the open gate before the guest can be installed.

| Role | File (in `docs/psp/reference/vm/`) | Size (bytes) | SHA-256 | Source | Notes |
|---|---|---|---|---|---|
| Guest OS -- Windows 2000 Professional SP4 | _none yet_ | | | WinWorld / archive.org | Licence must cover this use. |
| PSP 7.04 (10th Anniversary) | _none yet_ | | | archive.org `psp-704-ae` (mirror `jasc-paint-shop-pro-704`) | D2 pins 7.04 as the behavioural spec. |
| Optional: Windows 98SE | _none yet_ | | | WinWorld | Only if the authentic 9x look matters. |

## Rules

- Never commit an image, a disk or a captured screenshot of the guest: only labels, menu order and
  geometry numbers get transcribed (`docs/psp/menu-tree.psp7.md`).
- Verify an image boots and its installer runs before building anything on top of it.
- When an image is replaced or removed, update its row here in the same change -- a stale hash is
  worse than none.
