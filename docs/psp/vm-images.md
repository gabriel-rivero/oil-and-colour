# VM install media manifest

Committed on purpose: the images themselves live in `docs/psp/reference/vm/` (gitignored, never
redistributed -- see `docs/psp/vm-plan.md` section 9), so this file is the only durable record of
*which* build the PSP 7 observations came from.

Images are placed here, not fetched automatically:

```
docs/psp/reference/vm/            install ISOs (gitignored)
docs/psp/reference/vm/disks/      guest disk + share disk (gitignored)
```

Record one row per image as soon as it lands. Hash from the host:

```powershell
Get-FileHash 'docs\psp\reference\vm\<file>' -Algorithm SHA256
```

## Current images

Fetched 2026-10-22 from archive.org. Sizes match the items' metadata byte for byte, and both MD5s and
SHA-1s match the values published in the items, so the ISOs are intact.

| Role | File (in `docs/psp/reference/vm/`) | Size (bytes) | SHA-256 | Source | Notes |
|---|---|---|---|---|---|
| Guest OS -- Windows 2000 Professional SP4, en-US | `Win2kProSP4en-US.iso` | 566 077 440 | `ee3f6ec0b699984c3fca7de3e45668a3ae406018c325c8a8c1d58148326d9a42` | archive.org item `Win2k-en-US` (marked Public Domain Mark 1.0) | Item description documents the product keys for each edition; it is a 4-edition set, this is the Professional disc. `MD5 398c575ef5851ce7c9e754b06cadbf1a`, `SHA1 29e6a3e49a56f8302afe0fd3348025d67b3b41de`. **No longer used:** the 2000 guest never finished its GUI setup phase (D14). |
| PSP 7.04 (10th Anniversary Edition) | `PSP704_AE.iso` | 300 079 104 | `d370860d7329d3c7d8bccf70e59dbada971e1707b2a3eb315382d3b122537b8d` | archive.org item `psp-704-ae` (mirror: `jasc-paint-shop-pro-704`) | The item also carries `PSP704_AE.BIN`/`.CUE` (344 622 096 bytes, 2352-byte sectors); the ISO is the 2048-byte-sector image and is what the VM mounts. 1,318 files. `MD5 67d0384ce11f84575403f5dfbb4f4a67`, `SHA1 ccc909bd666c2c65adc4deaa0a120b3f2d39cd9e`. |
| Optional: Windows 98SE | _not fetched_ | | | WinWorld | Only if the authentic 9x look ever matters; the 2000 decision stands (D-rule: one guest). |

## Rules

- Never commit an image, a disk or a captured screenshot of the guest: only labels, menu order and
  geometry numbers get transcribed (`docs/psp/menu-tree.psp7.md`).
- Verify an image boots and its installer runs before building anything on top of it.
- When an image is replaced or removed, update its row here in the same change -- a stale hash is
  worse than none.

## The Windows XP guest (added 2026-10-25)

The live reference guest is `Windows XP` (D14), and its install media were **not recorded**: the
machine was set up outside this workflow, so the XP CD image it came from is unknown. What is known:

| Item | Value |
|---|---|
| Guest | Windows XP Professional SP3, Spanish UI (`guestproperty`: `OS/Product`, `OS/ServicePack`) |
| Guest Additions | 6.1.10 r138449 (older than the 7.2.22 host, working) |
| VM disk | `C:\Users\gabri\VirtualBox VMs\Windows XP\Windows XP-disk001.vdi`, 10 GB |
| CD currently attached | `VBoxGuestAdditions.iso`-style 60 MB image (`sha256 62A0c671...`) |
| PSP | `PSP704_AE.iso`, row above -- the only media that matters for our work |

Do not fabricate a hash for the XP image: if the guest is ever rebuilt, record the real media then.
