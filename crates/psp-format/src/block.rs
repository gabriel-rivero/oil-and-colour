//! Block types and the block walker.
//!
//! A PSP file is a header followed by a flat sequence of "main" blocks
//! (format 3.0 §4.4, 4.0 §5.4.1, 6.0 and 7.0 §5.4.1). Every block starts with
//! the same header:
//!
//! | bytes | field |
//! |---|---|
//! | 4 | identifier `b"~BK\0"` |
//! | 2 | block identifier (`PSPBlockID`) |
//! | 4 | total block length, header excluded (format 4.0 and later) |
//! | 4 | *initial data chunk length*, format 3.0 only, before the total length |
//!
//! The declared length counts the payload only, so the next block starts at
//! `payload_offset + length`. The specifications define no padding or alignment
//! for blocks: an odd length is legal and the next block begins immediately.
//! Sub-blocks use the same header.

use crate::error::Error;
use crate::header::Version;

/// The four bytes that introduce every block header: `b"~BK\0"`.
pub const BLOCK_SIGNATURE: [u8; 4] = *b"~BK\0";

/// What a block identifier means for the file's format version.
///
/// The identifiers are one cumulative enum in the specification. The table in
/// format 7.0 §5.3 is the most complete one; the earlier specs assign the same
/// numbers for the types they define. Two version-dependent cases exist and are
/// resolved here rather than at the call site:
///
/// * identifier 9 is the thumbnail block in format 3.0 (§4.3) and the composite
///   image block from format 4.0 on (§5.4.6.2);
/// * identifiers 19 to 27 are documented by the 6.0 and 7.0 specs and are
///   accepted from format 5.0 onward: the enum only ever grows, so a 5.0 file
///   that uses one of those numbers is using the same numbering (no 5.0
///   specification PDF is on hand to quote it directly). Art media, 28 to 31,
///   appears only in format 7.0.
///
/// Any identifier outside the version's table resolves to
/// [`BlockKind::Unknown`] and keeps its payload addressable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BlockKind {
    /// 0, `PSP_IMAGE_BLOCK`: general image attributes.
    ImageAttributes,
    /// 1, `PSP_CREATOR_BLOCK`: creator/document metadata fields.
    Creator,
    /// 2, `PSP_COLOR_BLOCK`: global colour palette.
    ColorPalette,
    /// 3, `PSP_LAYER_START_BLOCK`: the layer bank.
    LayerBank,
    /// 4, `PSP_LAYER_BLOCK`: one layer inside the layer bank.
    Layer,
    /// 5, `PSP_CHANNEL_BLOCK`: one bitmap channel.
    Channel,
    /// 6, `PSP_SELECTION_BLOCK`: the stored selection mask.
    Selection,
    /// 7, `PSP_ALPHA_BANK_BLOCK`: the alpha channel bank.
    AlphaBank,
    /// 8, `PSP_ALPHA_CHANNEL_BLOCK`: one alpha channel.
    AlphaChannel,
    /// 9 in format 4.0 and later, `PSP_COMPOSITE_IMAGE_BLOCK`.
    CompositeImage,
    /// 9 in format 3.0 only, `PSP_THUMBNAIL_BLOCK` (a different layout from the
    /// later composite image block).
    Thumbnail,
    /// 10, `PSP_EXTENDED_DATA_BLOCK`: keyword/value extended data.
    ExtendedData,
    /// 11, `PSP_TUBE_BLOCK`: picture tube data.
    TubeData,
    /// 12, `PSP_ADJUSTMENT_EXTENSION_BLOCK` (format 4.0 and later).
    AdjustmentExtension,
    /// 13, `PSP_VECTOR_EXTENSION_BLOCK` (format 4.0 and later).
    VectorExtension,
    /// 14, `PSP_SHAPE_BLOCK` (format 4.0 and later).
    Shape,
    /// 15, `PSP_PAINTSTYLE_BLOCK` (format 4.0 and later).
    PaintStyle,
    /// 16, `PSP_COMPOSITE_IMAGE_BANK_BLOCK` (format 4.0 and later).
    CompositeImageBank,
    /// 17, `PSP_COMPOSITE_ATTRIBUTES_BLOCK` (format 4.0 and later).
    CompositeAttributes,
    /// 18, `PSP_JPEG_BLOCK` (format 4.0 and later).
    JpegImage,
    /// 19, `PSP_LINESTYLE_BLOCK` (format 5.0 and later).
    LineStyle,
    /// 20, `PSP_TABLE_BANK_BLOCK` (format 5.0 and later).
    TableBank,
    /// 21, `PSP_TABLE_BLOCK` (format 5.0 and later).
    Table,
    /// 22, `PSP_PAPER_BLOCK` (format 5.0 and later).
    Paper,
    /// 23, `PSP_PATTERN_BLOCK` (format 5.0 and later).
    Pattern,
    /// 24, `PSP_GRADIENT_BLOCK` (format 5.0 and later; the spec marks it unused).
    Gradient,
    /// 25, `PSP_GROUP_EXTENSION_BLOCK` (format 5.0 and later).
    GroupExtension,
    /// 26, `PSP_MASK_EXTENSION_BLOCK` (format 5.0 and later).
    MaskExtension,
    /// 27, `PSP_BRUSH_BLOCK` (format 5.0 and later).
    Brush,
    /// 28, `PSP_ART_MEDIA_BLOCK` (format 7.0 only).
    ArtMedia,
    /// 29, `PSP_ART_MEDIA_MAP_BLOCK` (format 7.0 only).
    ArtMediaMap,
    /// 30, `PSP_ART_MEDIA_TILE_BLOCK` (format 7.0 only).
    ArtMediaTile,
    /// 31, `PSP_ART_MEDIA_TEXTURE_BLOCK` (format 7.0 only).
    ArtMediaTexture,
    /// Any identifier this crate has no name for. The block is still walked.
    Unknown(u16),
}

impl BlockKind {
    /// Resolves a raw block identifier for a file of `version`.
    #[must_use]
    pub fn from_raw(raw: u16, version: Version) -> Self {
        if raw == 9 {
            return if version.major == 3 { Self::Thumbnail } else { Self::CompositeImage };
        }
        match raw {
            0 => Self::ImageAttributes,
            1 => Self::Creator,
            2 => Self::ColorPalette,
            3 => Self::LayerBank,
            4 => Self::Layer,
            5 => Self::Channel,
            6 => Self::Selection,
            7 => Self::AlphaBank,
            8 => Self::AlphaChannel,
            10 => Self::ExtendedData,
            11 => Self::TubeData,
            12 if version.major >= 4 => Self::AdjustmentExtension,
            13 if version.major >= 4 => Self::VectorExtension,
            14 if version.major >= 4 => Self::Shape,
            15 if version.major >= 4 => Self::PaintStyle,
            16 if version.major >= 4 => Self::CompositeImageBank,
            17 if version.major >= 4 => Self::CompositeAttributes,
            18 if version.major >= 4 => Self::JpegImage,
            19 if version.major >= 5 => Self::LineStyle,
            20 if version.major >= 5 => Self::TableBank,
            21 if version.major >= 5 => Self::Table,
            22 if version.major >= 5 => Self::Paper,
            23 if version.major >= 5 => Self::Pattern,
            24 if version.major >= 5 => Self::Gradient,
            25 if version.major >= 5 => Self::GroupExtension,
            26 if version.major >= 5 => Self::MaskExtension,
            27 if version.major >= 5 => Self::Brush,
            28 if version.major >= 7 => Self::ArtMedia,
            29 if version.major >= 7 => Self::ArtMediaMap,
            30 if version.major >= 7 => Self::ArtMediaTile,
            31 if version.major >= 7 => Self::ArtMediaTexture,
            other => Self::Unknown(other),
        }
    }

    /// Whether this crate knows a name and a documented meaning for the type.
    #[must_use]
    pub const fn is_known(self) -> bool {
        !matches!(self, Self::Unknown(_))
    }
}

impl std::fmt::Display for BlockKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::ImageAttributes => "PSP_IMAGE_BLOCK",
            Self::Creator => "PSP_CREATOR_BLOCK",
            Self::ColorPalette => "PSP_COLOR_BLOCK",
            Self::LayerBank => "PSP_LAYER_START_BLOCK",
            Self::Layer => "PSP_LAYER_BLOCK",
            Self::Channel => "PSP_CHANNEL_BLOCK",
            Self::Selection => "PSP_SELECTION_BLOCK",
            Self::AlphaBank => "PSP_ALPHA_BANK_BLOCK",
            Self::AlphaChannel => "PSP_ALPHA_CHANNEL_BLOCK",
            Self::CompositeImage => "PSP_COMPOSITE_IMAGE_BLOCK",
            Self::Thumbnail => "PSP_THUMBNAIL_BLOCK",
            Self::ExtendedData => "PSP_EXTENDED_DATA_BLOCK",
            Self::TubeData => "PSP_TUBE_BLOCK",
            Self::AdjustmentExtension => "PSP_ADJUSTMENT_EXTENSION_BLOCK",
            Self::VectorExtension => "PSP_VECTOR_EXTENSION_BLOCK",
            Self::Shape => "PSP_SHAPE_BLOCK",
            Self::PaintStyle => "PSP_PAINTSTYLE_BLOCK",
            Self::CompositeImageBank => "PSP_COMPOSITE_IMAGE_BANK_BLOCK",
            Self::CompositeAttributes => "PSP_COMPOSITE_ATTRIBUTES_BLOCK",
            Self::JpegImage => "PSP_JPEG_BLOCK",
            Self::LineStyle => "PSP_LINESTYLE_BLOCK",
            Self::TableBank => "PSP_TABLE_BANK_BLOCK",
            Self::Table => "PSP_TABLE_BLOCK",
            Self::Paper => "PSP_PAPER_BLOCK",
            Self::Pattern => "PSP_PATTERN_BLOCK",
            Self::Gradient => "PSP_GRADIENT_BLOCK",
            Self::GroupExtension => "PSP_GROUP_EXTENSION_BLOCK",
            Self::MaskExtension => "PSP_MASK_EXTENSION_BLOCK",
            Self::Brush => "PSP_BRUSH_BLOCK",
            Self::ArtMedia => "PSP_ART_MEDIA_BLOCK",
            Self::ArtMediaMap => "PSP_ART_MEDIA_MAP_BLOCK",
            Self::ArtMediaTile => "PSP_ART_MEDIA_TILE_BLOCK",
            Self::ArtMediaTexture => "PSP_ART_MEDIA_TEXTURE_BLOCK",
            Self::Unknown(raw) => return write!(f, "unknown block type 0x{raw:04X}"),
        };
        f.write_str(name)
    }
}

/// One block, borrowed from the file bytes.
///
/// The payload is whatever follows the block header: [`Self::len`] bytes, all of
/// which the block owns. Blocks whose contents this crate does not decode expose
/// their payload unchanged so a caller can parse it later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block<'a> {
    /// Resolved block type.
    pub kind: BlockKind,
    /// Block identifier exactly as stored.
    pub raw_type: u16,
    /// File offset of the block header.
    pub offset: usize,
    /// Size of this block's header: 10 bytes, or 14 for format 3.0.
    pub header_len: usize,
    /// The format-3.0 "initial data chunk length" word, preserved for callers
    /// that need the first chunk boundary. Always `None` for format 4.0 and
    /// later, whose chunks carry their own size fields instead.
    pub initial_chunk_len: Option<u32>,
    /// The block payload, `total block length` bytes long.
    pub payload: &'a [u8],
}

impl<'a> Block<'a> {
    /// Parses the block header at `offset` and borrows its payload.
    ///
    /// `offset` must be inside `bytes`; a block that claims more payload than
    /// the file holds is an error, never a panic and never an allocation.
    ///
    /// The block header itself carries no flags: the flag words live inside the
    /// general image attributes block (`GraphicContents`) and each layer
    /// information chunk (`LayerInfo::flags`), and are exposed there.
    pub fn parse_at(bytes: &'a [u8], offset: usize, version: Version) -> Result<Self, Error> {
        let header_len = version.block_header_len();
        let rest = bytes.get(offset..).unwrap_or(&[]);
        if rest.len() < header_len {
            return Err(Error::TruncatedBlockHeader { offset, needed: header_len, found: rest.len() });
        }

        if rest.get(..4) != Some(BLOCK_SIGNATURE.as_slice()) {
            return Err(Error::BadBlockSignature { offset });
        }

        let raw_type = read_u16_at(rest, 4).ok_or(Error::TruncatedBlockHeader {
            offset,
            needed: header_len,
            found: rest.len(),
        })?;

        // Format 3.0 stores the first chunk's length between the type and the
        // total block length; later formats dropped it (their chunks size
        // themselves).
        let mut initial_chunk_len = None;
        let mut length_at = 6;
        if version.has_initial_chunk_length() {
            initial_chunk_len = Some(read_u32_at(rest, 6).ok_or(Error::TruncatedBlockHeader {
                offset,
                needed: header_len,
                found: rest.len(),
            })?);
            length_at = 10;
        }

        let total_len = read_u32_at(rest, length_at).ok_or(Error::TruncatedBlockHeader {
            offset,
            needed: header_len,
            found: rest.len(),
        })?;

        let available = rest.len().saturating_sub(header_len);
        let declared = usize::try_from(total_len)
            .map_err(|_| Error::BlockOverrunsFile { offset, declared: total_len, available })?;
        if declared > available {
            return Err(Error::BlockOverrunsFile { offset, declared: total_len, available });
        }

        let payload_end = header_len.checked_add(declared).ok_or(Error::BlockOverrunsFile {
            offset,
            declared: total_len,
            available,
        })?;
        let payload = rest.get(header_len..payload_end).ok_or(Error::BlockOverrunsFile {
            offset,
            declared: total_len,
            available,
        })?;

        Ok(Self {
            kind: BlockKind::from_raw(raw_type, version),
            raw_type,
            offset,
            header_len,
            initial_chunk_len,
            payload,
        })
    }

    /// File offset of the first payload byte.
    #[must_use]
    pub fn payload_offset(&self) -> usize {
        self.offset.saturating_add(self.header_len)
    }

    /// File offset one past the last payload byte, i.e. where the next block
    /// starts (or the end of the walk).
    #[must_use]
    pub fn end(&self) -> usize {
        self.payload_offset().saturating_add(self.payload.len())
    }

    /// Total size of the block including its header.
    #[must_use]
    pub fn len(&self) -> usize {
        self.header_len.saturating_add(self.payload.len())
    }

    /// Whether the block has an empty payload.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.payload.is_empty()
    }
}

/// Reads a little-endian `WORD` at `at`, without panicking on short input.
fn read_u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let end = at.checked_add(2)?;
    let word: [u8; 2] = bytes.get(at..end)?.try_into().ok()?;
    Some(u16::from_le_bytes(word))
}

/// Reads a little-endian `DWORD` at `at`, without panicking on short input.
fn read_u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let end = at.checked_add(4)?;
    let word: [u8; 4] = bytes.get(at..end)?.try_into().ok()?;
    Some(u32::from_le_bytes(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_kinds_resolve_per_version() {
        let v3 = Version::new(3, 0);
        let v4 = Version::new(4, 0);
        let v5 = Version::new(5, 0);
        let v7 = Version::new(7, 0);

        assert_eq!(BlockKind::from_raw(9, v3), BlockKind::Thumbnail);
        assert_eq!(BlockKind::from_raw(9, v4), BlockKind::CompositeImage);
        assert_eq!(BlockKind::from_raw(18, v4), BlockKind::JpegImage);
        assert_eq!(BlockKind::from_raw(19, v4), BlockKind::Unknown(19));
        assert_eq!(BlockKind::from_raw(19, v5), BlockKind::LineStyle);
        assert_eq!(BlockKind::from_raw(27, v5), BlockKind::Brush);
        assert_eq!(BlockKind::from_raw(28, v5), BlockKind::Unknown(28));
        assert_eq!(BlockKind::from_raw(28, v7), BlockKind::ArtMedia);
        assert_eq!(BlockKind::from_raw(31, v7), BlockKind::ArtMediaTexture);
        assert_eq!(BlockKind::from_raw(0x1234, v7), BlockKind::Unknown(0x1234));
        assert_eq!(BlockKind::from_raw(12, v3), BlockKind::Unknown(12));
        assert!(!BlockKind::Unknown(7).is_known());
        assert!(BlockKind::Layer.is_known());
        assert_eq!(BlockKind::Layer.to_string(), "PSP_LAYER_BLOCK");
        assert_eq!(BlockKind::Unknown(0x0042).to_string(), "unknown block type 0x0042");
    }
}
