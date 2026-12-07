//! # psp-format
//!
//! Reader for Paint Shop Pro image files: the 32-byte signature, the fixed file
//! header, the walker for the `~BK` block sequence that follows it, and the pixel
//! decoder for the composite image and the raster layers.
//!
//! Everything here is derived from the public Jasc/Corel Paint Shop Pro file
//! format specifications and nothing else. Spec versions are cited per item:
//!
//! | format version | written by | sections used here |
//! |---|---|---|
//! | 3.0 | Paint Shop Pro 5 | §4.3 type tables, §4.4 block header, §5.2 file header, §5.3 general image attributes, §5.9 layer bank |
//! | 4.0 | Paint Shop Pro 6 | §5.3 type tables, §5.4.1 block header, §6.2 file header, §6.3 general image attributes, §6.9 layer bank |
//! | 5.0 | Paint Shop Pro 7 | as 4.0; the 7.0 document below describes formats 5.0 to 7.0 together |
//! | 6.0 | Paint Shop Pro 8 | §5.3, §5.4.1, §6.2, §6.3, §6.10 |
//! | 7.0 | Paint Shop Pro 9 | §5.3, §5.4.1, §6.2, §6.3, §6.10 |
//!
//! ## What is implemented
//!
//! * [`parse`] validates the signature and version, then walks every top-level
//!   block, borrowing each payload from the input. Unknown block types are kept
//!   (as [`BlockKind::Unknown`]) instead of being dropped, so a newer file stays
//!   partially readable, as the specifications require.
//! * [`GeneralImageAttributes`] reads the fixed prefix of the general image
//!   attributes block, which is where dimensions, resolution, compression, bit
//!   depth and layer count live.
//! * [`CompositeImageInfo`] and [`JpegImageInfo`] read the fixed prefix of the
//!   two composite image sub-block kinds.
//! * [`LayerInfo`] (format 4.0 and later) and [`LayerInfoV3`] (format 3.0) read
//!   the fixed prefix of a layer information chunk: name, rectangles, opacity,
//!   blending, flags, mask fields and blend ranges.
//! * [`decode_composite`] returns the full-size merged image as straight RGBA8,
//!   and [`decode_layers`] returns every raster layer with its transparency
//!   folded into alpha and its user mask kept apart. [`decode_selection`] and
//!   [`decode_alpha_channels`] return the document's stored selection and alpha
//!   channels. Channel streams are decompressed (none, RLE, PNG-style LZ77) and
//!   JPEG composites are decoded with `zune-jpeg`.
//!
//! ## What is deliberately not implemented
//!
//! * No writer, no `.pspimage`-specific handling beyond the shared format, and no
//!   main-block ordering enforcement (the specifications mandate that the
//!   general image attributes block comes first and the composite image bank
//!   before the layer bank; this crate reports what is there).
//! * No vector, adjustment, group, mask or art media layer decoding: those layers
//!   are reported with `rgba: None` and their extension sub-blocks stay raw.
//! * No selection, alpha-channel, palette-table or text interpretation beyond the
//!   colour palette a paletted bitmap needs.
//! * No nested sub-block iterator exposed publicly: sub-block positions depend on
//!   the chunks that precede them, so callers position [`Block::parse_at`]
//!   themselves once they know where the sub-blocks start.
//!
//! ## Block lengths
//!
//! A block header's length word counts the payload only, header excluded
//! (3.0 §4.4, 4.0 §5.4.1). The specifications define no padding or alignment
//! between blocks, so an odd length is legal and the next block starts
//! immediately after the declared payload; this crate applies the length
//! literally.
//!
//! ## Robustness
//!
//! Nothing index-based touches input-derived numbers, arithmetic on offsets is
//! checked or saturating, a block that overruns the file is an error, and a file
//! with more than [`MAX_BLOCKS`] top-level blocks is rejected instead of
//! walked. Untrusted input yields [`Error`], never a panic and never an
//! allocation sized from a declared length.
//!
//! ```
//! use psp_format::{parse, BlockKind};
//!
//! // A format 5.0 (Paint Shop Pro 7) file with one 3-byte block payload.
//! let mut file = psp_format::SIGNATURE.to_vec();
//! file.extend_from_slice(&5u16.to_le_bytes());
//! file.extend_from_slice(&0u16.to_le_bytes());
//! file.extend_from_slice(b"~BK\0");
//! file.extend_from_slice(&10u16.to_le_bytes()); // PSP_EXTENDED_DATA_BLOCK
//! file.extend_from_slice(&3u32.to_le_bytes());
//! file.extend_from_slice(&[1, 2, 3]);
//!
//! let parsed = parse(&file)?;
//! assert_eq!(parsed.version().major, 5);
//! let block = parsed.blocks().first().expect("one block");
//! assert_eq!(block.kind, BlockKind::ExtendedData);
//! assert_eq!(block.payload, &[1, 2, 3][..]);
//! assert_eq!(block.payload_offset(), 36 + 10);
//! # Ok::<(), psp_format::Error>(())
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

mod block;
mod decode;
mod error;
mod header;
mod info;
mod reader;

pub use block::{BLOCK_SIGNATURE, Block, BlockKind};
pub use decode::{
    DecodedAlphaChannel, DecodedComposite, DecodedLayer, DecodedMask, MAX_PIXELS, decode_alpha_channels, decode_composite, decode_layers, decode_selection,
};
pub use error::Error;
pub use header::{FILE_HEADER_LEN, FileHeader, SIGNATURE, SIGNATURE_LEN, Version};
pub use info::{
    BlendRange, CompositeImageInfo, Compression, GeneralImageAttributes, GraphicContents, JpegImageInfo, LayerInfo, LayerInfoV3, LayerType, Rect,
    ResolutionMetric,
};

/// Hard cap on the number of top-level blocks a file may contain.
///
/// Real documents hold a handful of main blocks plus their layers and alpha
/// channels (writers are limited to 500 layers, format 7.0 §3); anything past
/// this cap is treated as a hostile or corrupt file rather than walked.
pub const MAX_BLOCKS: usize = 65_536;

/// A parsed PSP container: the file header plus every top-level block, all
/// borrowed from the input bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File<'a> {
    header: FileHeader,
    blocks: Vec<Block<'a>>,
}

impl<'a> File<'a> {
    /// Parses the file header and walks the top-level blocks.
    ///
    /// Stops cleanly at the end of the input. Anything left over that is not a
    /// complete block header is an error.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, Error> {
        let header = FileHeader::parse(bytes)?;
        let mut blocks = Vec::with_capacity(bytes.len().saturating_div(10).min(64));
        let mut offset = FILE_HEADER_LEN;
        while offset < bytes.len() {
            if blocks.len() >= MAX_BLOCKS {
                return Err(Error::TooManyBlocks { limit: MAX_BLOCKS });
            }
            let block = Block::parse_at(bytes, offset, header.version)?;
            offset = block.end();
            blocks.push(block);
        }
        Ok(Self { header, blocks })
    }

    /// The file header (signature and version).
    #[must_use]
    pub fn header(&self) -> FileHeader {
        self.header
    }

    /// The file format version.
    #[must_use]
    pub fn version(&self) -> Version {
        self.header.version
    }

    /// Every top-level block, in file order.
    #[must_use]
    pub fn blocks(&self) -> &[Block<'a>] {
        &self.blocks
    }

    /// The first block of `kind`, if present.
    ///
    /// Useful for the singular main blocks (image attributes, layer bank,
    /// selection, ...). Sub-blocks are not searched: only top-level blocks are
    /// walked.
    #[must_use]
    pub fn find(&self, kind: BlockKind) -> Option<&Block<'a>> {
        self.blocks.iter().find(|block| block.kind == kind)
    }

    /// Every block of `kind`, in file order.
    pub fn blocks_of(&self, kind: BlockKind) -> impl Iterator<Item = &Block<'a>> + '_ {
        self.blocks.iter().filter(move |block| block.kind == kind)
    }

    /// The parsed general image attributes block, if the file has one.
    ///
    /// Returns `Ok(None)` when the block is absent and an error when it is
    /// present but malformed.
    pub fn image_attributes(&self) -> Result<Option<GeneralImageAttributes<'a>>, Error> {
        self.find(BlockKind::ImageAttributes).map(|block| GeneralImageAttributes::parse(block, self.header.version)).transpose()
    }
}

/// Parses a PSP file: header validation plus the top-level block walk.
///
/// ```
/// # use psp_format::parse;
/// assert!(matches!(parse(b"not a psp file"), Err(psp_format::Error::TruncatedHeader { .. })));
/// ```
pub fn parse(bytes: &[u8]) -> Result<File<'_>, Error> {
    File::parse(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_file(major: u16) -> Vec<u8> {
        let mut bytes = SIGNATURE.to_vec();
        bytes.extend_from_slice(&major.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes
    }

    #[test]
    fn header_only_file_has_no_blocks() {
        for major in Version::MIN_SUPPORTED_MAJOR..=Version::MAX_SUPPORTED_MAJOR {
            let bytes = minimal_file(major);
            let file = parse(&bytes).expect("parse");
            assert_eq!(file.version(), Version::new(major, 0));
            assert!(file.blocks().is_empty());
            assert_eq!(file.image_attributes().expect("accessor"), None);
        }
    }

    #[test]
    fn unsupported_versions_are_reported_with_their_numbers() {
        for major in [0u16, 1, 2, 8, 9, 0xFFFF] {
            let bytes = minimal_file(major);
            let error = parse(&bytes).expect_err("must reject");
            assert!(matches!(error, Error::UnsupportedVersion { major: m, .. } if m == major));
        }
    }

    #[test]
    fn trailing_partial_block_header_is_an_error() {
        let mut bytes = minimal_file(5);
        bytes.extend_from_slice(b"~BK\0\0");
        let error = parse(&bytes).expect_err("must reject");
        assert!(matches!(error, Error::TruncatedBlockHeader { .. }), "{error}");
    }

    #[test]
    fn legacy_block_header_keeps_the_initial_chunk_length() {
        let mut bytes = minimal_file(3);
        bytes.extend_from_slice(b"~BK\0");
        bytes.extend_from_slice(&10u16.to_le_bytes());
        bytes.extend_from_slice(&7u32.to_le_bytes()); // initial chunk length
        bytes.extend_from_slice(&9u32.to_le_bytes()); // total block length
        bytes.extend_from_slice(&[0xAA; 9]);

        let file = parse(&bytes).expect("parse");
        let block = file.blocks().first().expect("one block");
        assert_eq!(block.header_len, 14);
        assert_eq!(block.initial_chunk_len, Some(7));
        assert_eq!(block.payload.len(), 9);
        assert_eq!(block.offset, FILE_HEADER_LEN);
    }

    #[test]
    fn newer_block_headers_have_no_initial_chunk_length() {
        let mut bytes = minimal_file(4);
        bytes.extend_from_slice(b"~BK\0");
        bytes.extend_from_slice(&10u16.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        let file = parse(&bytes).expect("parse");
        let block = file.blocks().first().expect("one block");
        assert_eq!(block.header_len, 10);
        assert_eq!(block.initial_chunk_len, None);
        assert!(block.is_empty());
        assert_eq!(block.len(), 10);
    }
}
