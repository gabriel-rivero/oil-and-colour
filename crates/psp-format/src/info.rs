//! Typed access to the fixed prefixes of the general image attributes, image
//! and layer blocks.
//!
//! Only fields that sit at a fixed offset in a documented chunk are decoded
//! here. Everything that needs a decoder (channel bitmaps, palettes, vector
//! shapes, adjustment parameters, art media tiles) stays available as raw bytes
//! through [`crate::Block::payload`] / the `trailing` fields, so no half-parsed
//! guess is ever presented as a typed value.

use crate::block::{Block, BlockKind};
use crate::error::Error;
use crate::header::Version;
use crate::reader::Cursor;

/// A `RECT` from the specification: four `LONG`s, upper-left x/y followed by
/// lower-right x/y.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    /// Left edge (x of the upper-left corner).
    pub left: i32,
    /// Top edge (y of the upper-left corner).
    pub top: i32,
    /// Right edge (x of the lower-right corner).
    pub right: i32,
    /// Bottom edge (y of the lower-right corner).
    pub bottom: i32,
}

impl Rect {
    /// `right - left`, widened so a hostile pair cannot overflow.
    #[must_use]
    pub fn width(self) -> i64 {
        i64::from(self.right) - i64::from(self.left)
    }

    /// `bottom - top`, widened so a hostile pair cannot overflow.
    #[must_use]
    pub fn height(self) -> i64 {
        i64::from(self.bottom) - i64::from(self.top)
    }

    /// Whether the stored edges describe a positive-area rectangle.
    #[must_use]
    pub fn is_positive(self) -> bool {
        self.width() > 0 && self.height() > 0
    }
}

/// Channel compression, `PSPCompression` (format 3.0 §4.3, 7.0 §5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Compression {
    /// `PSP_COMP_NONE`: stored raw.
    Uncompressed,
    /// `PSP_COMP_RLE`: run-length encoded.
    Rle,
    /// `PSP_COMP_LZ77`: PNG-style LZ77 without filters.
    Lz77,
    /// `PSP_COMP_JPEG`: only valid for composite images and thumbnails.
    Jpeg,
    /// A value the specification does not define.
    Unknown(u16),
}

impl Compression {
    /// Maps the stored word to its documented meaning, preserving unknowns.
    #[must_use]
    pub const fn from_raw(raw: u16) -> Self {
        match raw {
            0 => Self::Uncompressed,
            1 => Self::Rle,
            2 => Self::Lz77,
            3 => Self::Jpeg,
            other => Self::Unknown(other),
        }
    }
}

/// Resolution unit, `PSP_METRIC` (format 3.0 §4.3, 7.0 §5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResolutionMetric {
    /// `PSP_METRIC_UNDEFINED`: the unit is unknown.
    Undefined,
    /// `PSP_METRIC_INCH`: pixels per inch.
    Inches,
    /// `PSP_METRIC_CM`: pixels per centimetre.
    Centimetres,
    /// A value the specification does not define.
    Unknown(u8),
}

impl ResolutionMetric {
    /// Maps the stored byte to its documented meaning, preserving unknowns.
    #[must_use]
    pub const fn from_raw(raw: u8) -> Self {
        match raw {
            0 => Self::Undefined,
            1 => Self::Inches,
            2 => Self::Centimetres,
            other => Self::Unknown(other),
        }
    }
}

/// One flag of the general image attributes "graphic contents" bitfield,
/// `PSPGraphicContents` (format 7.0 §5.3; also format 6.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GraphicContents {
    /// `keGCRasterLayers`: the document has at least one raster layer.
    RasterLayers,
    /// `keGCVectorLayers`: at least one vector layer.
    VectorLayers,
    /// `keGCAdjustmentLayers`: at least one adjustment layer.
    AdjustmentLayers,
    /// `keGCGroupLayers`: at least one group layer.
    GroupLayers,
    /// `keGCMaskLayers`: at least one mask layer.
    MaskLayers,
    /// `keGCArtMediaLayers`: at least one art media layer (format 7.0).
    ArtMediaLayers,
    /// `keGCMergedCache`: a merged cache is present.
    MergedCache,
    /// `keGCThumbnail`: a thumbnail is present.
    Thumbnail,
    /// `keGCThumbnailTransparency`: the thumbnail has a transparency mask.
    ThumbnailTransparency,
    /// `keGCComposite`: a composite image is present.
    Composite,
    /// `keGCCompositeTransparency`: the composite image has a transparency mask.
    CompositeTransparency,
    /// `keGCFlatImage`: the document is a single background image.
    FlatImage,
    /// `keGCSelection`: a selection is stored.
    Selection,
    /// `keGCFloatingSelectionLayer`: a floating selection layer is present.
    FloatingSelectionLayer,
    /// `keGCAlphaChannels`: at least one alpha channel is present.
    AlphaChannels,
}

impl GraphicContents {
    /// The bit this flag occupies in the stored bitfield.
    #[must_use]
    pub const fn bit(self) -> u32 {
        match self {
            Self::RasterLayers => 0x0000_0001,
            Self::VectorLayers => 0x0000_0002,
            Self::AdjustmentLayers => 0x0000_0004,
            Self::GroupLayers => 0x0000_0008,
            Self::MaskLayers => 0x0000_0010,
            Self::ArtMediaLayers => 0x0000_0020,
            Self::MergedCache => 0x0080_0000,
            Self::Thumbnail => 0x0100_0000,
            Self::ThumbnailTransparency => 0x0200_0000,
            Self::Composite => 0x0400_0000,
            Self::CompositeTransparency => 0x0800_0000,
            Self::FlatImage => 0x1000_0000,
            Self::Selection => 0x2000_0000,
            Self::FloatingSelectionLayer => 0x4000_0000,
            Self::AlphaChannels => 0x8000_0000,
        }
    }
}

/// `PSPLayerType` (format 3.0 §4.3, 7.0 §5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LayerType {
    /// `keGLTUndefined`: no type recorded.
    Undefined,
    /// `keGLTRaster`: a standard raster layer.
    Raster,
    /// `keGLTFloatingRasterSelection`: a floating raster selection.
    FloatingRasterSelection,
    /// `keGLTVector`: a vector layer.
    Vector,
    /// `keGLTAdjustment`: an adjustment layer.
    Adjustment,
    /// `keGLTGroup`: a group layer.
    Group,
    /// `keGLTMask`: a mask layer.
    Mask,
    /// `keGLTArtMedia`: an art media layer (format 7.0).
    ArtMedia,
    /// A value the specification does not define.
    Unknown(u8),
}

impl LayerType {
    /// Maps the stored byte to its documented meaning, preserving unknowns.
    #[must_use]
    pub const fn from_raw(raw: u8) -> Self {
        match raw {
            0 => Self::Undefined,
            1 => Self::Raster,
            2 => Self::FloatingRasterSelection,
            3 => Self::Vector,
            4 => Self::Adjustment,
            5 => Self::Group,
            6 => Self::Mask,
            7 => Self::ArtMedia,
            other => Self::Unknown(other),
        }
    }
}

/// One source/destination blend-range pair from the layer information chunk.
///
/// The specification stores each value as an opaque 4-byte `B_ARRAY`; no
/// interpretation is defined, so the bytes are kept verbatim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BlendRange {
    /// Source blend range, four opaque bytes.
    pub source: [u8; 4],
    /// Destination blend range, four opaque bytes.
    pub destination: [u8; 4],
}

/// Size of the fixed part of the general image attributes chunk, format 3.0.
const GENERAL_INFO_FIXED_V3: usize = 42;
/// Size of the fixed part of the general image attributes chunk, format 4.0+.
const GENERAL_INFO_FIXED_V4: usize = 46;

/// The fixed prefix of the general image attributes block (`PSP_IMAGE_BLOCK`),
/// format 3.0 §5.3, 4.0 §6.3, 6.0 §6.3 and 7.0 §6.3.
///
/// Format 3.0 has no trailing "graphic contents" word; from format 4.0 the word
/// is present. The `chunk_size` field counts itself, as every PSP chunk length
/// does (format 7.0 §5.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeneralImageAttributes<'a> {
    /// Chunk size as declared, including this word.
    pub chunk_size: u32,
    /// Image width in pixels (`LONG`, so it may be negative in a malformed
    /// file; see [`Self::dimensions`]).
    pub width: i32,
    /// Image height in pixels (`LONG`; see [`Self::dimensions`]).
    pub height: i32,
    /// Resolution value: pixels per [`Self::resolution_metric`].
    pub resolution: f64,
    /// Resolution metric as stored, one of `PSP_METRIC`.
    pub resolution_metric: u8,
    /// Compression of the layer channels as stored, one of `PSPCompression`.
    pub compression: u16,
    /// Colour bit depth of each layer: the specification allows 1, 4, 8 and 24.
    /// Kept as stored rather than validated.
    pub bit_depth: u16,
    /// Plane count; the specification requires 1.
    pub plane_count: u16,
    /// Colour count, documented as `2^bit_depth`.
    pub color_count: u32,
    /// Greyscale flag: 0 means colour, 1 means greyscale.
    pub greyscale: bool,
    /// Sum of the sizes of all layer colour bitmaps, as stored.
    pub total_image_size: u32,
    /// Index of the layer that was active when the file was written.
    pub active_layer: i32,
    /// Number of layers in the document.
    pub layer_count: u16,
    /// The `PSPGraphicContents` bitfield. `None` for format 3.0 files, which
    /// have no such field.
    pub graphic_contents: Option<u32>,
    /// Everything after the fixed fields inside the block payload: the
    /// specification's expansion field or data a future version may add.
    pub trailing: &'a [u8],
}

impl<'a> GeneralImageAttributes<'a> {
    /// Reads the block's fixed prefix.
    ///
    /// Requires the block to be the general image attributes block. The declared
    /// chunk size must cover the fixed layout and must not exceed the block
    /// payload; no bytes are allocated.
    pub fn parse(block: &Block<'a>, version: Version) -> Result<Self, Error> {
        const WHAT: &str = "general image attributes chunk";
        if block.kind != BlockKind::ImageAttributes {
            return Err(Error::WrongBlockKind { expected: BlockKind::ImageAttributes, found: block.kind });
        }

        let mut cursor = Cursor::new(block.payload, WHAT);
        let chunk_size = cursor.u32()?;
        let minimum = if version.major == 3 { GENERAL_INFO_FIXED_V3 } else { GENERAL_INFO_FIXED_V4 };
        check_chunk_size(WHAT, chunk_size, block.payload.len(), minimum)?;

        let width = cursor.i32()?;
        let height = cursor.i32()?;
        let resolution = cursor.f64()?;
        let resolution_metric = cursor.u8()?;
        let compression = cursor.u16()?;
        let bit_depth = cursor.u16()?;
        let plane_count = cursor.u16()?;
        let color_count = cursor.u32()?;
        let greyscale = cursor.u8()? != 0;
        let total_image_size = cursor.u32()?;
        let active_layer = cursor.i32()?;
        let layer_count = cursor.u16()?;
        let graphic_contents = if version.major >= 4 { Some(cursor.u32()?) } else { None };

        Ok(Self {
            chunk_size,
            width,
            height,
            resolution,
            resolution_metric,
            compression,
            bit_depth,
            plane_count,
            color_count,
            greyscale,
            total_image_size,
            active_layer,
            layer_count,
            graphic_contents,
            trailing: cursor.rest(),
        })
    }

    /// Documented meaning of [`Self::compression`].
    #[must_use]
    pub const fn compression_kind(&self) -> Compression {
        Compression::from_raw(self.compression)
    }

    /// Documented meaning of [`Self::resolution_metric`].
    #[must_use]
    pub const fn resolution_metric_kind(&self) -> ResolutionMetric {
        ResolutionMetric::from_raw(self.resolution_metric)
    }

    /// Image size in pixels, or `None` if either stored dimension is negative.
    #[must_use]
    pub fn dimensions(&self) -> Option<(u32, u32)> {
        let width = u32::try_from(self.width).ok()?;
        let height = u32::try_from(self.height).ok()?;
        Some((width, height))
    }

    /// Resolution in pixels per inch, if the file stores it in inches.
    #[must_use]
    pub fn pixels_per_inch(&self) -> Option<f64> {
        matches!(self.resolution_metric_kind(), ResolutionMetric::Inches).then_some(self.resolution)
    }

    /// Whether a `PSPGraphicContents` bit is set. `None` for format 3.0 files,
    /// which do not store the bitfield.
    #[must_use]
    pub fn graphic_flag(&self, flag: GraphicContents) -> Option<bool> {
        self.graphic_contents.map(|bits| bits & flag.bit() != 0)
    }
}

/// Fixed prefix of the composite image information chunk (`PSP_COMPOSITE_IMAGE_BLOCK`),
/// format 4.0 §5.4.6.2 and 7.0 §5.4.7.2.
///
/// Format 3.0 has no composite image block: identifier 9 is its thumbnail block
/// there, with an unrelated layout, so this accessor is version 4.0 and later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompositeImageInfo<'a> {
    /// Chunk size as declared, including this word.
    pub chunk_size: u32,
    /// Number of bitmaps that follow: 1 without a transparency mask, 2 with one.
    pub bitmap_count: u16,
    /// Number of channels that follow.
    pub channel_count: u16,
    /// Everything after the fixed fields inside the block payload.
    pub trailing: &'a [u8],
}

impl<'a> CompositeImageInfo<'a> {
    /// Reads the block's fixed prefix (`chunk size`, bitmap count, channel
    /// count).
    pub fn parse(block: &Block<'a>, version: Version) -> Result<Self, Error> {
        const WHAT: &str = "composite image information chunk";
        if version.major < 4 {
            return Err(Error::VersionTooOld { what: WHAT, required: 4, major: version.major });
        }
        if block.kind != BlockKind::CompositeImage {
            return Err(Error::WrongBlockKind { expected: BlockKind::CompositeImage, found: block.kind });
        }

        let mut cursor = Cursor::new(block.payload, WHAT);
        let chunk_size = cursor.u32()?;
        check_chunk_size(WHAT, chunk_size, block.payload.len(), 8)?;
        let bitmap_count = cursor.u16()?;
        let channel_count = cursor.u16()?;

        Ok(Self { chunk_size, bitmap_count, channel_count, trailing: cursor.rest() })
    }
}

/// Fixed prefix of the JPEG image information chunk (`PSP_JPEG_BLOCK`),
/// format 4.0 §5.4.6.1 and 7.0 §5.4.7.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JpegImageInfo<'a> {
    /// Chunk size as declared, including this word.
    pub chunk_size: u32,
    /// Size of the JPEG stream that follows.
    pub compressed_size: u32,
    /// Size of the image once decoded.
    pub uncompressed_size: u32,
    /// Bitmap type as stored, one of `PSPDIBType`.
    pub image_type: u16,
    /// Everything after the fixed fields: the JPEG stream and any expansion
    /// data.
    pub trailing: &'a [u8],
}

impl<'a> JpegImageInfo<'a> {
    /// Reads the block's fixed prefix (`chunk size`, compressed size,
    /// uncompressed size, bitmap type).
    ///
    /// The JPEG stream itself is left in [`Self::trailing`]; this crate does not
    /// decode pixels.
    pub fn parse(block: &Block<'a>, version: Version) -> Result<Self, Error> {
        const WHAT: &str = "jpeg image information chunk";
        if version.major < 4 {
            return Err(Error::VersionTooOld { what: WHAT, required: 4, major: version.major });
        }
        if block.kind != BlockKind::JpegImage {
            return Err(Error::WrongBlockKind { expected: BlockKind::JpegImage, found: block.kind });
        }

        let mut cursor = Cursor::new(block.payload, WHAT);
        let chunk_size = cursor.u32()?;
        check_chunk_size(WHAT, chunk_size, block.payload.len(), 14)?;
        let compressed_size = cursor.u32()?;
        let uncompressed_size = cursor.u32()?;
        let image_type = cursor.u16()?;

        Ok(Self { chunk_size, compressed_size, uncompressed_size, image_type, trailing: cursor.rest() })
    }
}

/// Fixed prefix of a layer information chunk (`PSP_LAYER_BLOCK`), format 4.0
/// §6.9 and 6.0 / 7.0 §6.10.
///
/// The name is a variable-length string chunk (format 7.0 §5.4.2): a `WORD`
/// character count followed by that many characters, with no terminating NUL.
/// The specification does not say which encoding the characters use, so they are
/// exposed as bytes; [`Self::name_lossy`] gives a lossy view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerInfo<'a> {
    /// Size of the layer information chunk, including this word.
    pub chunk_size: u32,
    /// Layer name as stored, without the length prefix.
    pub name: &'a [u8],
    /// Layer type as stored, one of `PSPLayerType`.
    pub layer_type: u8,
    /// Image rectangle: the layer's border in the document.
    pub image_rect: Rect,
    /// Saved image rectangle: the part of the image rectangle that has data.
    pub saved_image_rect: Rect,
    /// Overall layer opacity, 0 to 255.
    pub opacity: u8,
    /// Blending mode as stored, one of `PSPBlendModes`.
    pub blend_mode: u8,
    /// `PSPLayerProperties` flags. Bit 0 is `keVisibleFlag`, bit 1 is
    /// `keMaskPresenceFlag`.
    pub flags: u8,
    /// Whether transparency is protected (a truth value in the file).
    pub transparency_protected: bool,
    /// Link group identifier.
    pub link_group: u8,
    /// User mask rectangle.
    pub mask_rect: Rect,
    /// Saved part of the user mask rectangle.
    pub saved_mask_rect: Rect,
    /// Whether the mask is linked to the layer.
    pub mask_linked: bool,
    /// Whether the mask is disabled.
    pub mask_disabled: bool,
    /// Whether the mask is inverted when the layer is merged.
    pub invert_mask: bool,
    /// Number of valid blend-range pairs that follow.
    pub blend_range_count: u16,
    /// Five stored blend-range pairs, valid according to `blend_range_count`.
    pub blend_ranges: [BlendRange; 5],
    /// Whether the highlight colour is used in the layer palette (format 6.0+;
    /// always `false` for format 4.0 and 5.0 files, which do not store it).
    pub use_highlight_color: bool,
    /// Highlight colour as a packed RGB value, as stored (format 6.0+; 0 for
    /// format 4.0 and 5.0 files).
    pub highlight_color: u32,
    /// Everything after the fixed fields inside the block payload: the layer
    /// extension sub-blocks, the layer bitmap chunk, channel sub-blocks and any
    /// expansion data.
    pub trailing: &'a [u8],
}

/// Size of the fixed part of a layer information chunk with an empty name, format
/// 4.0 and 5.0 (no highlight-colour fields; the format 4.0 specification's layer
/// information chunk ends at the blend ranges).
const LAYER_INFO_FIXED_V4: usize = 121;
/// Size of the fixed part of a layer information chunk with an empty name, format
/// 6.0 and later (adds the "use highlight colour" byte and the colour word).
const LAYER_INFO_FIXED_V6: usize = 126;

impl<'a> LayerInfo<'a> {
    /// Reads the block's fixed prefix (name chunk, type, rectangles, blending
    /// and mask fields, blend ranges, highlight colour).
    ///
    /// Only the formats documented by the 4.0 and later specifications use this
    /// layout; format 3.0 has a fixed 256-byte name and a separate visibility
    /// byte instead (see [`LayerInfoV3`]).
    pub fn parse(block: &Block<'a>, version: Version) -> Result<Self, Error> {
        const WHAT: &str = "layer information chunk";
        if version.major < 4 {
            return Err(Error::VersionTooOld { what: WHAT, required: 4, major: version.major });
        }
        if block.kind != BlockKind::Layer {
            return Err(Error::WrongBlockKind { expected: BlockKind::Layer, found: block.kind });
        }

        let mut cursor = Cursor::new(block.payload, WHAT);
        let chunk_size = cursor.u32()?;
        let minimum = if version.major >= 6 { LAYER_INFO_FIXED_V6 } else { LAYER_INFO_FIXED_V4 };
        check_chunk_size(WHAT, chunk_size, block.payload.len(), minimum)?;

        let name_len = cursor.u16()?;
        let name = cursor.take(usize::from(name_len))?;
        let layer_type = cursor.u8()?;
        let image_rect = cursor.rect()?;
        let saved_image_rect = cursor.rect()?;
        let opacity = cursor.u8()?;
        let blend_mode = cursor.u8()?;
        let flags = cursor.u8()?;
        let transparency_protected = cursor.u8()? != 0;
        let link_group = cursor.u8()?;
        let mask_rect = cursor.rect()?;
        let saved_mask_rect = cursor.rect()?;
        let mask_linked = cursor.u8()? != 0;
        let mask_disabled = cursor.u8()? != 0;
        let invert_mask = cursor.u8()? != 0;
        let blend_range_count = cursor.u16()?;
        let mut blend_ranges = [BlendRange::default(); 5];
        for range in &mut blend_ranges {
            range.source = cursor.array::<4>()?;
            range.destination = cursor.array::<4>()?;
        }
        let use_highlight_color = if version.major >= 6 { cursor.u8()? != 0 } else { false };
        let highlight_color = if version.major >= 6 { cursor.u32()? } else { 0 };

        check_cursor_within_chunk(WHAT, &cursor, chunk_size)?;

        Ok(Self {
            chunk_size,
            name,
            layer_type,
            image_rect,
            saved_image_rect,
            opacity,
            blend_mode,
            flags,
            transparency_protected,
            link_group,
            mask_rect,
            saved_mask_rect,
            mask_linked,
            mask_disabled,
            invert_mask,
            blend_range_count,
            blend_ranges,
            use_highlight_color,
            highlight_color,
            trailing: cursor.rest(),
        })
    }

    /// Documented meaning of [`Self::layer_type`].
    #[must_use]
    pub const fn layer_type_kind(&self) -> LayerType {
        LayerType::from_raw(self.layer_type)
    }

    /// `keVisibleFlag` (bit 0) of [`Self::flags`].
    #[must_use]
    pub const fn is_visible(&self) -> bool {
        self.flags & 0b0000_0001 != 0
    }

    /// `keMaskPresenceFlag` (bit 1) of [`Self::flags`].
    #[must_use]
    pub fn has_mask(&self) -> bool {
        self.flags & 0b0000_0010 != 0
    }

    /// The name with invalid UTF-8 replaced, for display only. PSP does not
    /// document the name encoding, so [`Self::name`] stays the source of truth.
    #[must_use]
    pub fn name_lossy(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(self.name)
    }
}

/// Size of a format 3.0 layer information chunk: a fixed 256-byte name plus the
/// fixed fields and the bitmap/channel counts.
const LAYER_INFO_FIXED_V3: usize = 375;

/// Fixed prefix of a layer information chunk in format 3.0 (Paint Shop Pro 5),
/// format 3.0 §5.9.
///
/// The format 3.0 layout differs from every later version: the name is a fixed
/// 256-byte field with no length prefix, visibility is its own byte instead of a
/// bit in a flags byte, there is no highlight-colour tail, and the bitmap and
/// channel counts end the chunk. The chunk has no size word of its own; its
/// length is the block header's "initial data chunk length".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerInfoV3<'a> {
    /// Layer name: the 256-byte field with trailing NUL padding removed.
    pub name: &'a [u8],
    /// Layer type as stored, one of `PSPLayerType`.
    pub layer_type: u8,
    /// Image rectangle.
    pub image_rect: Rect,
    /// Saved image rectangle.
    pub saved_image_rect: Rect,
    /// Overall layer opacity, 0 to 255.
    pub opacity: u8,
    /// Blending mode as stored.
    pub blend_mode: u8,
    /// The stored visibility flag (a truth value).
    pub visible: bool,
    /// Whether transparency is protected.
    pub transparency_protected: bool,
    /// Link group identifier.
    pub link_group: u8,
    /// User mask rectangle.
    pub mask_rect: Rect,
    /// Saved part of the user mask rectangle.
    pub saved_mask_rect: Rect,
    /// Whether the mask is linked to the layer.
    pub mask_linked: bool,
    /// Whether the mask is disabled.
    pub mask_disabled: bool,
    /// Whether the mask is inverted when the layer is merged.
    pub invert_mask: bool,
    /// Number of valid blend-range pairs that follow.
    pub blend_range_count: u16,
    /// Five stored blend-range pairs.
    pub blend_ranges: [BlendRange; 5],
    /// Number of bitmaps that follow.
    pub bitmap_count: u16,
    /// Number of channels that follow.
    pub channel_count: u16,
    /// Everything after the fixed fields inside the block payload: the channel
    /// sub-blocks and any expansion data.
    pub trailing: &'a [u8],
}

impl<'a> LayerInfoV3<'a> {
    /// Reads the block's fixed prefix for a format 3.0 file.
    ///
    /// Rejects other versions: their layer information chunk uses the layout in
    /// [`LayerInfo`]. When the block header carries the initial chunk length it
    /// is checked against the fixed layout before anything is read.
    pub fn parse(block: &Block<'a>, version: Version) -> Result<Self, Error> {
        const WHAT: &str = "version 3 layer information chunk";
        if version.major != 3 {
            return Err(Error::VersionTooNew { what: WHAT, maximum: 3, major: version.major });
        }
        if block.kind != BlockKind::Layer {
            return Err(Error::WrongBlockKind { expected: BlockKind::Layer, found: block.kind });
        }
        if let Some(declared) = block.initial_chunk_len
            && usize::try_from(declared).unwrap_or(usize::MAX) < LAYER_INFO_FIXED_V3
        {
            return Err(Error::ChunkTooSmall { what: WHAT, declared, minimum: LAYER_INFO_FIXED_V3 });
        }

        let mut cursor = Cursor::new(block.payload, WHAT);
        let name_field = cursor.take(256)?;
        let name = trim_trailing_nul(name_field);
        let layer_type = cursor.u8()?;
        let image_rect = cursor.rect()?;
        let saved_image_rect = cursor.rect()?;
        let opacity = cursor.u8()?;
        let blend_mode = cursor.u8()?;
        let visible = cursor.u8()? != 0;
        let transparency_protected = cursor.u8()? != 0;
        let link_group = cursor.u8()?;
        let mask_rect = cursor.rect()?;
        let saved_mask_rect = cursor.rect()?;
        let mask_linked = cursor.u8()? != 0;
        let mask_disabled = cursor.u8()? != 0;
        let invert_mask = cursor.u8()? != 0;
        let blend_range_count = cursor.u16()?;
        let mut blend_ranges = [BlendRange::default(); 5];
        for range in &mut blend_ranges {
            range.source = cursor.array::<4>()?;
            range.destination = cursor.array::<4>()?;
        }
        let bitmap_count = cursor.u16()?;
        let channel_count = cursor.u16()?;

        Ok(Self {
            name,
            layer_type,
            image_rect,
            saved_image_rect,
            opacity,
            blend_mode,
            visible,
            transparency_protected,
            link_group,
            mask_rect,
            saved_mask_rect,
            mask_linked,
            mask_disabled,
            invert_mask,
            blend_range_count,
            blend_ranges,
            bitmap_count,
            channel_count,
            trailing: cursor.rest(),
        })
    }

    /// Documented meaning of [`Self::layer_type`].
    #[must_use]
    pub const fn layer_type_kind(&self) -> LayerType {
        LayerType::from_raw(self.layer_type)
    }

    /// The name with invalid UTF-8 replaced, for display only.
    #[must_use]
    pub fn name_lossy(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(self.name)
    }
}

/// Validates a chunk size word against the payload and the fixed layout.
fn check_chunk_size(what: &'static str, declared: u32, available: usize, minimum: usize) -> Result<(), Error> {
    if declared > u32::try_from(available).unwrap_or(u32::MAX) {
        return Err(Error::ChunkTooLarge { what, declared, available });
    }
    if usize::try_from(declared).unwrap_or(usize::MAX) < minimum {
        return Err(Error::ChunkTooSmall { what, declared, minimum });
    }
    Ok(())
}

/// Fails when the fixed fields ended past the chunk the size word declares.
fn check_cursor_within_chunk(what: &'static str, cursor: &Cursor<'_>, declared: u32) -> Result<(), Error> {
    if cursor.position() > usize::try_from(declared).unwrap_or(usize::MAX) {
        return Err(Error::ChunkOverrun { what, end: cursor.position(), declared });
    }
    Ok(())
}

/// Removes the NUL padding from a fixed-size name field.
fn trim_trailing_nul(field: &[u8]) -> &[u8] {
    let end = field.iter().rposition(|byte| *byte != 0).map_or(0, |index| index.saturating_add(1));
    field.get(..end).unwrap_or(&[])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_arithmetic_cannot_overflow() {
        let rect = Rect { left: i32::MIN, top: i32::MAX, right: i32::MAX, bottom: i32::MIN };
        assert_eq!(rect.width(), i64::from(i32::MAX) - i64::from(i32::MIN));
        assert!(!rect.is_positive());
    }

    #[test]
    fn trailing_nul_padding_is_trimmed_without_touching_interior_nuls() {
        assert_eq!(trim_trailing_nul(b"Layer\0\0"), b"Layer");
        assert_eq!(trim_trailing_nul(b"A\0B\0"), b"A\0B");
        assert_eq!(trim_trailing_nul(b"\0\0\0"), b"");
    }

    #[test]
    fn enums_preserve_unknown_values() {
        assert_eq!(Compression::from_raw(2), Compression::Lz77);
        assert_eq!(Compression::from_raw(99), Compression::Unknown(99));
        assert_eq!(ResolutionMetric::from_raw(2), ResolutionMetric::Centimetres);
        assert_eq!(ResolutionMetric::from_raw(9), ResolutionMetric::Unknown(9));
        assert_eq!(LayerType::from_raw(4), LayerType::Adjustment);
        assert_eq!(LayerType::from_raw(200), LayerType::Unknown(200));
        assert_eq!(GraphicContents::AlphaChannels.bit(), 0x8000_0000);
    }
}
