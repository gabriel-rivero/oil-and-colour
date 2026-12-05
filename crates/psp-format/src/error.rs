//! Errors produced while parsing a PSP container.

use crate::block::BlockKind;

/// Everything that can go wrong while reading the container structure of a
/// `.psp` / `.pspimage` file.
///
/// Every variant is reachable from untrusted input: the crate never panics, it
/// reports what is wrong and where.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The 32-byte file signature does not match the one the specification
    /// requires (format 3.0 §5.2, 4.0 §6.2, 6.0 and 7.0 §6.2).
    #[error("not a PSP file: the 32-byte file signature does not match")]
    BadSignature,

    /// The file ends inside the fixed 36-byte file header (32-byte signature
    /// plus the two version words).
    #[error("truncated PSP file header: found {found} bytes, need {needed}")]
    TruncatedHeader {
        /// Bytes required for the whole file header.
        needed: usize,
        /// Bytes actually available.
        found: usize,
    },

    /// The major version is outside the range this crate implements
    /// (3 through 7, i.e. Paint Shop Pro 5 through 9).
    #[error("unsupported PSP file format version {major}.{minor}: supported major versions are 3 through 7")]
    UnsupportedVersion {
        /// Major version word as stored in the file.
        major: u16,
        /// Minor version word as stored in the file.
        minor: u16,
    },

    /// A block header is cut off by the end of the file.
    #[error("truncated block header at file offset {offset}: found {found} bytes, need {needed}")]
    TruncatedBlockHeader {
        /// File offset where the block header should start.
        offset: usize,
        /// Header size for this format version (10 or 14 bytes).
        needed: usize,
        /// Bytes actually available.
        found: usize,
    },

    /// Bytes remain after the previous block but they do not start with the
    /// block identifier `b"~BK\0"` (format 3.0 §4.4, 4.0 §5.4.1, 7.0 §5.4.1).
    #[error("bad block signature at file offset {offset}: a block starts with b\"~BK\\0\"")]
    BadBlockSignature {
        /// File offset where the block header should start.
        offset: usize,
    },

    /// A block declares more payload bytes than the file contains.
    #[error("block at file offset {offset} declares {declared} payload bytes but only {available} remain in the file")]
    BlockOverrunsFile {
        /// File offset of the block header.
        offset: usize,
        /// Total block length as declared by the file.
        declared: u32,
        /// Payload bytes left after this block header.
        available: usize,
    },

    /// The block walker reached its hard cap. A file with more main blocks than
    /// this is treated as hostile rather than walked.
    #[error("too many blocks: the walker stops after {limit} main blocks")]
    TooManyBlocks {
        /// Maximum number of main blocks [`crate::parse`] accepts.
        limit: usize,
    },

    /// A typed accessor was handed a block of another type.
    #[error("expected a {expected} block, found {found}")]
    WrongBlockKind {
        /// The block type the accessor reads.
        expected: BlockKind,
        /// The block type it was given.
        found: BlockKind,
    },

    /// A fixed field of a chunk runs past the end of its block payload.
    #[error("truncated {what}: found {found} bytes at payload offset {offset}, need {needed}")]
    Truncated {
        /// Human-readable name of the chunk being read.
        what: &'static str,
        /// Offset inside the block payload where the field starts.
        offset: usize,
        /// Bytes the field needs.
        needed: usize,
        /// Bytes actually left in the payload.
        found: usize,
    },

    /// A chunk's own size field claims more bytes than its block contains.
    #[error("{what}: declared chunk size {declared} exceeds the {available} payload bytes available")]
    ChunkTooLarge {
        /// Human-readable name of the chunk being read.
        what: &'static str,
        /// Chunk size as declared by the file.
        declared: u32,
        /// Payload bytes actually available.
        available: usize,
    },

    /// A chunk is smaller than the fixed prefix this crate parses.
    #[error("{what}: declared chunk size {declared} is smaller than the {minimum}-byte fixed layout")]
    ChunkTooSmall {
        /// Human-readable name of the chunk being read.
        what: &'static str,
        /// Chunk size as declared by the file.
        declared: u32,
        /// Size of the fixed prefix for this chunk.
        minimum: usize,
    },

    /// The fixed fields plus a variable-length field (a name) end past the
    /// chunk's declared size, so the chunk is shorter than its own contents.
    #[error("{what}: fixed fields end at payload offset {end}, past the declared chunk size {declared}")]
    ChunkOverrun {
        /// Human-readable name of the chunk being read.
        what: &'static str,
        /// Payload offset reached while reading the fixed fields.
        end: usize,
        /// Chunk size as declared by the file.
        declared: u32,
    },

    /// A chunk layout this crate implements for a newer format version was
    /// requested for an older file.
    #[error("{what} needs file format version {required} or later, this file is version {major}")]
    VersionTooOld {
        /// Human-readable name of the chunk being read.
        what: &'static str,
        /// First major version whose specification defines the layout.
        required: u16,
        /// Major version of the file being read.
        major: u16,
    },

    /// A legacy-only chunk layout was requested for a file whose version uses a
    /// different layout.
    #[error("{what} is only defined for file format version {maximum}, this file is version {major}")]
    VersionTooNew {
        /// Human-readable name of the chunk being read.
        what: &'static str,
        /// Last major version whose specification defines the layout.
        maximum: u16,
        /// Major version of the file being read.
        major: u16,
    },

    /// A documented feature this crate does not decode was requested.
    #[error("{what}: {detail}")]
    Unsupported {
        /// Human-readable name of the part being decoded.
        what: &'static str,
        /// What is missing, in one short phrase.
        detail: &'static str,
    },

    /// A compressed stream is malformed (a truncated RLE packet, a bad zlib
    /// stream, ...).
    #[error("{what}: corrupt compressed data")]
    CorruptCompressed {
        /// Human-readable name of the part being decoded.
        what: &'static str,
    },

    /// A stream decompressed to a different size than its chunk declares.
    #[error("{what}: decompressed to {actual} bytes, expected {expected}")]
    DecompressedSize {
        /// Human-readable name of the part being decoded.
        what: &'static str,
        /// Byte count the chunk or the row layout requires.
        expected: usize,
        /// Byte count actually produced.
        actual: usize,
    },

    /// An image is larger than [`crate::MAX_PIXELS`], or a rectangle overflows.
    #[error("{what}: {width}x{height} exceeds the decodable image limit")]
    ImageTooLarge {
        /// Human-readable name of the part being decoded.
        what: &'static str,
        /// Width in pixels as stored.
        width: u32,
        /// Height in pixels as stored.
        height: u32,
    },

    /// A layer or composite bit depth this crate does not decode.
    #[error("{what}: bitmap depth {bits} is not supported (1, 4, 8 and 24 are)")]
    UnsupportedDepth {
        /// Human-readable name of the part being decoded.
        what: &'static str,
        /// Bit depth as stored.
        bits: u16,
    },

    /// A 24-bit bitmap is missing one of its colour channels.
    #[error("{what}: missing the {channel} channel")]
    MissingChannel {
        /// Human-readable name of the part being decoded.
        what: &'static str,
        /// Which colour channel is absent.
        channel: &'static str,
    },
}
