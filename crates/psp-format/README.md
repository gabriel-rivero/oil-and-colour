# psp-format

Container-level reader primitives for Paint Shop Pro image files (`.psp`, and
the `.pspimage` name PSP 8 used for the same format). Standalone L0 crate: no
workspace dependencies, no UI, no pixels.

This is the first slice of the `.psp` support described in
`docs/psp/architecture.md`. It parses the file structure only; nothing here
decodes an image.

## Implemented

| Item | What it does | Spec |
|---|---|---|
| `SIGNATURE`, `SIGNATURE_LEN`, `FILE_HEADER_LEN` | the 32-byte signature (26-byte string plus zero padding) and the 36-byte file header | 3.0 §5.2; 4.0 §6.2; 6.0 §6.2; 7.0 §6.2 |
| `Version`, `FileHeader` | major/minor words, the release each major version belongs to, and whether the version uses the legacy block header | 3.0 §5.2; 4.0 §6.2; 6.0 §6.2; 7.0 §6.2 |
| `parse`, `File`, `Block`, `BlockKind`, `MAX_BLOCKS` | walks every top-level `~BK` block, borrowing payloads; unknown identifiers are preserved; 10-byte block headers, 14-byte (format 3.0) with the legacy initial chunk length | 3.0 §4.4; 4.0 §5.4.1; 6.0 §5.4.1; 7.0 §5.4.1 |
| `GeneralImageAttributes` | fixed prefix of the required first block: dimensions, resolution and its metric, compression, bit depth, plane and colour counts, greyscale flag, total image size, active layer, layer count, and (format 4.0+) the graphic-contents bitfield with `GraphicContents` flag helpers | 3.0 §5.3; 4.0 §6.3; 6.0 §6.3; 7.0 §6.3 |
| `CompositeImageInfo` | fixed prefix of a composite image sub-block: chunk size, bitmap count, channel count (format 4.0+) | 4.0 §5.4.6.2; 7.0 §5.4.7.2 |
| `JpegImageInfo` | fixed prefix of a JPEG composite sub-block: chunk size, compressed and uncompressed sizes, bitmap type; the JPEG stream stays raw in `trailing` | 4.0 §5.4.6.1; 7.0 §5.4.7.1 |
| `LayerInfo` | fixed prefix of a layer information chunk (format 4.0+): variable-length name, type, image/saved rectangles, opacity, blend mode, layer flags, transparency and link fields, mask rectangles and flags, five blend-range pairs, highlight colour | 4.0 §6.9; 6.0 §6.10; 7.0 §6.10 |
| `LayerInfoV3` | the format 3.0 layer information chunk, which differs: fixed 256-byte name, a separate visibility byte, no highlight-colour tail, and bitmap/channel counts inside the chunk | 3.0 §5.9 |
| `Rect`, `Compression`, `ResolutionMetric`, `LayerType`, `BlendRange` | the small value types those accessors need | 3.0 §4.2/§4.3; 7.0 §5.2/§5.3 |

Every parsed block also exposes `offset`, `header_len`, `payload_offset()`,
`end()`, `raw_type` and the raw `payload`, so a caller can keep walking
structure this crate does not interpret.

## Deliberately out of scope

* **No pixel or channel decoding.** RLE, PNG-style LZ77 and JPEG streams are not
  decoded; channel payloads stay `&[u8]`. The "each scanline starts on a 4-byte
  boundary" rule (7.0 §5.4.8) belongs to the decoder.
* **No palette, vector, adjustment, art-media, selection, alpha-channel or text
  interpretation.** Their blocks are walked and their payloads exposed.
* **No thumbnail layout.** In format 3.0 identifier 9 is a thumbnail with its own
  attributes chunk; it is recognised as `BlockKind::Thumbnail` but not parsed.
* **No writer**, no round-trip guarantee, no `.pspimage`-only handling.
* **No main-block ordering enforcement.** The specs require the general image
  attributes block first and the composite image bank before the layer bank;
  this crate reports what is present instead of rejecting unusual orderings.
* **No sub-block iterator.** Sub-blocks do not always start at payload offset 0
  (a layer payload begins with an information chunk, then extension blocks, then
  channels), so callers position `Block::parse_at` themselves once they know the
  boundary.

## Version coverage

Major versions 3 through 7 (Paint Shop Pro 5 through 9) are accepted; anything
else is `Error::UnsupportedVersion`. 3, 4, 5 and 6 are documented by the four
specification PDFs on hand (`psp5spec`, `psp6spec`, `psp-file-format-spec-7`,
`psp8spec`); version 5 is described by the format 7.0 document, which also
documents 6 and 7 and is the newest specification available here. **There is no
version 8 specification in this repository**, so version 8 files are rejected
rather than guessed at.

Block identifier 9 changes meaning at version 4: thumbnail in 3.0, composite
image from 4.0 on. Identifiers 12–18 are named from 4.0 (the 4.0 spec lists
them). Identifiers 19–27 are documented by the 6.0 and 7.0 specs and are
accepted from 5.0 onward: the enum only grows, so a 5.0 file that contains one
of those numbers is using the same numbering — but no 5.0 specification PDF is
on hand, so that one step is an inference rather than a quotation. Identifiers
28–31 (art media) exist only in 7.0. A file from an older version that contains
an identifier its format does not define reports `BlockKind::Unknown`, which
keeps the payload addressable without claiming a meaning the specification does
not give it.

## Ambiguities and honest limits

* **Block lengths are taken literally.** The specifications define no padding or
  alignment between blocks and no odd-length adjustment: the length word counts
  the payload, header excluded, and the next block starts immediately after it.
  An odd length is therefore accepted and a test pins that behaviour. If a real
  file ever shows a different convention, it needs a corpus and a spec citation
  before it becomes a rule.
* **The signature is validated including its zero padding**, because the specs
  say a file that does not begin with those 32 bytes is not a PSP file.
* **Layer names are bytes, not text.** The specs do not state an encoding, so
  `name` is `&[u8]` and `name_lossy()` is for display only.
* **Truth values become `bool`** (`raw != 0`), enumerations become enums with an
  `Unknown(u16/u8)` arm, and everything the spec does not define stays raw
  (`blend_mode`, `flags`, `image_type`, bit depth, colour counts).
* **Not validated here:** that the first block really is the general image
  attributes block, that `layer_count` matches the layer bank, that
  `total_image_size` matches the layers, or that a channel's declared lengths
  agree with the image size. Those are document-level checks for the layer that
  builds a document model.

## Tests

`cargo test -p psp-format` runs unit tests per module plus
`tests/synthetic.rs`, which builds every fixture from the spec: one minimal
document per supported version, each rejection path (short signature, wrong
padding, truncation at every length, bad block signature, overrunning and absurd
block lengths, chunk-size abuse, wrong block kinds, version-gated layouts), a
multi-block walk with odd and empty payloads, and mutation loops that assert
hostile input always yields `Ok`/`Err` and never a panic.

## Corpus

`corpus/psp7/` holds the twelve sample images shipped with Paint Shop Pro 7.04,
extracted straight from the reference guest's VDI with 7-Zip (no guest password,
no boot: `7z x "Windows XP-disk001.vdi" -r -ir!*.psp`). They are copyright
Jasc/Corel: the directory is gitignored and they are never committed or
redistributed. `tests/corpus.rs` parses all twelve and skips when the directory
is absent, so a clean checkout stays green.

All twelve are format 5.0. Observed shape: general image attributes, extended
data and creator blocks first; composite image bank; then zero or more table
banks and layer banks; some files add an alpha channel bank. Compression is
PNG-style LZ77 on every sample, layer counts run 1-17, and the files exercise
both bitmap and vector layers. That makes them the first real oracle for the
layer and channel decoder, not just the container.

The `blocks` example prints the same structure for any file:

```text
cargo run -p psp-format --example blocks -- corpus/psp7/.../Images/Logo.psp
```
