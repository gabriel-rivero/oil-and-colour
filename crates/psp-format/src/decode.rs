//! Pixel decoding: channel decompression, the composite image bank, and the layer
//! bank.
//!
//! Spec sections used here (Jasc/Corel format specifications in `docs/psp/reference`):
//!
//! * format 4.0 §5.4.3 (colour palette), §5.4.6 (composite image attributes),
//!   §5.4.7 (composite image), §5.4.8 (channel and compression), §6.7 (composite
//!   image bank), §6.10 (layer bank);
//! * format 5.0 to 7.0 §5.4.3, §5.4.6, §5.4.7, §5.4.8, §6.7, §6.10.
//!
//! What is decoded:
//!
//! * Channel compression: none, RLE and LZ77 (the PNG variant of deflate, with no
//!   filters). JPEG composite images are not decoded here.
//! * Channel bitmaps at 1, 4 and 8 bits per sample: paletted, greyscale and the
//!   three 8-bit channels of a 24-bit bitmap are turned into straight RGBA8.
//!   Rows are read on the 4-byte boundary the specification requires
//!   (7.0 §5.4.8).
//! * Every raster layer's colour bitmap, its transparency mask (folded into
//!   alpha) and its user mask.
//!
//! What is not decoded: JPEG composite images, vector, adjustment, group, mask
//! and art media layers (they are reported with `rgba: None`, never guessed at),
//! layer extension sub-blocks, and format 3.0 layer banks. Each of those is a
//! clear [`Error`], never a panic and never an allocation sized from a declared
//! length without a cap.

use std::io::Read;

use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;

use crate::File;
use crate::block::{Block, BlockKind};
use crate::error::Error;
use crate::header::Version;
use crate::info::{Compression, LayerInfo, LayerType, Rect};
use crate::reader::Cursor;

/// Largest bitmap, in pixels, any single channel or image may decode to.
///
/// Paint Shop Pro 7's documents are far smaller; the cap keeps a hostile header
/// from asking for an allocation the machine cannot serve.
pub const MAX_PIXELS: u64 = 1 << 26;

/// `PSPCompositeImageType::PSP_IMAGE_COMPOSITE`.
const COMPOSITE_TYPE: u16 = 0;

/// `PSPDIBType` values the decoder distinguishes.
const DIB_IMAGE: u16 = 0;
const DIB_TRANS_MASK: u16 = 1;
const DIB_USER_MASK: u16 = 2;
const DIB_COMPOSITE: u16 = 8;
const DIB_COMPOSITE_TRANS_MASK: u16 = 9;

/// `PSPChannelType` values.
const CHANNEL_COMPOSITE: u16 = 0;
const CHANNEL_RED: u16 = 1;
const CHANNEL_GREEN: u16 = 2;
const CHANNEL_BLUE: u16 = 3;

/// A decoded composite image: the merged document, straight RGBA8, row-major.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedComposite {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Bit depth as stored in the composite attributes (1, 4, 8 or 24).
    pub bit_depth: u16,
    /// `width * height * 4` bytes, RGBA, not premultiplied.
    pub rgba: Vec<u8>,
}

/// A decoded user mask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedMask {
    /// Document position of the mask samples.
    pub rect: Rect,
    /// One 8-bit sample per pixel, row-major, `rect` sized.
    pub samples: Vec<u8>,
}

/// One stored alpha channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedAlphaChannel {
    /// Name as stored (lossy UTF-8 for display).
    pub name: String,
    /// Document position of the channel samples.
    pub rect: Rect,
    /// One 8-bit sample per pixel, row-major, `rect` sized.
    pub samples: Vec<u8>,
}

/// One decoded layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedLayer {
    /// Layer name as stored (lossy UTF-8 for display).
    pub name: String,
    /// Layer type as stored.
    pub layer_type: LayerType,
    /// Document position of the layer's stored pixels.
    pub rect: Rect,
    /// Overall opacity, 0 to 255.
    pub opacity: u8,
    /// Blending mode as stored, one of the specification's `PSPBlendModes`.
    pub blend_mode: u8,
    /// Whether the layer is visible.
    pub visible: bool,
    /// `rect`-sized RGBA8 pixels, or `None` for a layer type with no colour
    /// bitmap (vector, adjustment, group, mask, art media).
    pub rgba: Option<Vec<u8>>,
    /// The layer's user mask, when one is stored.
    pub mask: Option<DecodedMask>,
}

impl DecodedLayer {
    /// Pixel dimensions of [`Self::rgba`] and [`Self::mask`].
    #[must_use]
    pub fn dimensions(&self) -> Option<(u32, u32)> {
        let width = u32::try_from(self.rect.width()).ok()?;
        let height = u32::try_from(self.rect.height()).ok()?;
        Some((width, height))
    }
}

/// Decodes the full-size composite image, or `None` when the file stores none.
///
/// Thumbnails in the same bank are ignored; when several composite entries are
/// present the largest one wins.
pub fn decode_composite(file: &File<'_>) -> Result<Option<DecodedComposite>, Error> {
    let Some(bank) = file.find(BlockKind::CompositeImageBank) else {
        return Ok(None);
    };
    let version = file.version();
    let pruned = bank_info(bank)?;
    let mut at = pruned.entries_at;
    let mut attributes = Vec::with_capacity(pruned.count);
    for _ in 0..pruned.count {
        let block = Block::parse_at(bank.payload, at, version)?;
        if block.kind != BlockKind::CompositeAttributes {
            return Err(Error::WrongBlockKind { expected: BlockKind::CompositeAttributes, found: block.kind });
        }
        attributes.push(parse_composite_attributes(&block)?);
        at = block.end();
    }
    let mut entries = Vec::with_capacity(pruned.count);
    for _ in 0..pruned.count {
        let block = Block::parse_at(bank.payload, at, version)?;
        if !matches!(block.kind, BlockKind::CompositeImage | BlockKind::JpegImage) {
            return Err(Error::WrongBlockKind { expected: BlockKind::CompositeImage, found: block.kind });
        }
        entries.push(block);
        at = block.end();
    }

    let mut best: Option<DecodedComposite> = None;
    for (attributes, block) in attributes.iter().zip(&entries) {
        if attributes.image_type != COMPOSITE_TYPE {
            continue;
        }
        let decoded = match block.kind {
            BlockKind::CompositeImage => decode_composite_entry(block, attributes, version)?,
            BlockKind::JpegImage => decode_jpeg_composite(block, attributes)?,
            other => return Err(Error::WrongBlockKind { expected: BlockKind::CompositeImage, found: other }),
        };
        let area = u64::from(decoded.width) * u64::from(decoded.height);
        let replace = best.as_ref().is_none_or(|current| area > u64::from(current.width) * u64::from(current.height));
        if replace {
            best = Some(decoded);
        }
    }
    Ok(best)
}

/// Decodes every layer in the layer bank, in file order (bottom layer first).
///
/// Formats before 4.0 store a different layer chunk layout and are refused with
/// [`Error::VersionTooOld`].
pub fn decode_layers(file: &File<'_>) -> Result<Vec<DecodedLayer>, Error> {
    let Some(bank) = file.find(BlockKind::LayerBank) else {
        return Ok(Vec::new());
    };
    let version = file.version();
    if version.major < 4 {
        return Err(Error::VersionTooOld { what: "layer bitmap decoding", required: 4, major: version.major });
    }
    let attributes = file.image_attributes()?.ok_or(Error::Unsupported { what: "layer bank", detail: "the file has no general image attributes block" })?;
    let compression = Compression::from_raw(attributes.compression);
    let palette = image_palette(file, attributes.bit_depth, attributes.greyscale)?;
    let bit_depth = attributes.bit_depth;

    let mut layers = Vec::new();
    let mut at = 0usize;
    while at < bank.payload.len() {
        let block = Block::parse_at(bank.payload, at, version)?;
        at = block.end();
        if block.kind != BlockKind::Layer {
            continue;
        }
        let info = LayerInfo::parse(&block, version)?;
        layers.push(decode_layer(&block, &info, compression, bit_depth, palette.as_deref(), version)?);
    }
    Ok(layers)
}

/// Decodes the stored selection mask, when the file has one (7.0 §6.11).
///
/// Selections are 8-bit greyscale bitmaps: 255 is selected, 0 is not.
pub fn decode_selection(file: &File<'_>) -> Result<Option<DecodedMask>, Error> {
    let Some(block) = file.find(BlockKind::Selection) else {
        return Ok(None);
    };
    let version = file.version();
    if version.major < 4 {
        return Err(Error::VersionTooOld { what: "selection decoding", required: 4, major: version.major });
    }
    const WHAT: &str = "selection information chunk";
    let compression = general_compression(file)?;
    let mut cursor = Cursor::new(block.payload, WHAT);
    let chunk_size = cursor.u32()?;
    check_chunk(WHAT, chunk_size, block.payload.len(), 36)?;
    let selection_rect = cursor.rect()?;
    let saved_rect = cursor.rect()?;
    let (width, height) =
        positive_dimensions("selection", saved_rect.width().try_into().unwrap_or(i32::MIN), saved_rect.height().try_into().unwrap_or(i32::MIN))?;

    let bitmap_at = usize::try_from(chunk_size).unwrap_or(usize::MAX);
    let bitmap = block.payload.get(bitmap_at..).ok_or(Error::Unsupported { what: WHAT, detail: "the selection chunk ends past its block" })?;
    let mut bitmap_cursor = Cursor::new(bitmap, "selection channel chunk");
    let bitmap_chunk_size = bitmap_cursor.u32()?;
    let _bitmap_count = bitmap_cursor.u16()?;
    let _channel_count = bitmap_cursor.u16()?;
    check_chunk("selection channel chunk", bitmap_chunk_size, bitmap.len(), 8)?;

    let at = bitmap_at.saturating_add(usize::try_from(bitmap_chunk_size).unwrap_or(usize::MAX));
    let channel = Block::parse_at(block.payload, at, version)?;
    if channel.kind != BlockKind::Channel {
        return Err(Error::WrongBlockKind { expected: BlockKind::Channel, found: channel.kind });
    }
    let decoded = decode_channel(&channel, compression, width, height, 8, "selection")?;
    Ok(Some(DecodedMask { rect: placed(selection_rect, saved_rect), samples: decoded.samples }))
}

/// Decodes every stored alpha channel (7.0 §6.12), in file order.
pub fn decode_alpha_channels(file: &File<'_>) -> Result<Vec<DecodedAlphaChannel>, Error> {
    let Some(bank) = file.find(BlockKind::AlphaBank) else {
        return Ok(Vec::new());
    };
    let version = file.version();
    if version.major < 4 {
        return Err(Error::VersionTooOld { what: "alpha channel decoding", required: 4, major: version.major });
    }
    let compression = general_compression(file)?;
    const WHAT: &str = "alpha bank information chunk";
    let mut cursor = Cursor::new(bank.payload, WHAT);
    let chunk_size = cursor.u32()?;
    let count = cursor.u16()?;
    check_chunk(WHAT, chunk_size, bank.payload.len(), 6)?;

    let mut channels = Vec::new();
    let mut at = usize::try_from(chunk_size).unwrap_or(usize::MAX);
    for _ in 0..count {
        let block = Block::parse_at(bank.payload, at, version)?;
        if block.kind != BlockKind::AlphaChannel {
            return Err(Error::WrongBlockKind { expected: BlockKind::AlphaChannel, found: block.kind });
        }
        at = block.end();
        channels.push(decode_alpha_channel(&block, compression, version)?);
    }
    Ok(channels)
}

fn decode_alpha_channel(block: &Block<'_>, compression: Compression, version: Version) -> Result<DecodedAlphaChannel, Error> {
    const WHAT: &str = "alpha channel information chunk";
    let mut cursor = Cursor::new(block.payload, WHAT);
    let chunk_size = cursor.u32()?;
    let name_len = cursor.u16()?;
    let name = cursor.take(usize::from(name_len))?;
    let rect = cursor.rect()?;
    let saved_rect = cursor.rect()?;
    check_chunk(WHAT, chunk_size, block.payload.len(), 44)?;
    let (width, height) =
        positive_dimensions("alpha channel", saved_rect.width().try_into().unwrap_or(i32::MIN), saved_rect.height().try_into().unwrap_or(i32::MIN))?;

    let bitmap_at = usize::try_from(chunk_size).unwrap_or(usize::MAX);
    let bitmap = block.payload.get(bitmap_at..).ok_or(Error::Unsupported { what: WHAT, detail: "the alpha channel chunk ends past its block" })?;
    let mut bitmap_cursor = Cursor::new(bitmap, "alpha channel chunk");
    let bitmap_chunk_size = bitmap_cursor.u32()?;
    let _bitmap_count = bitmap_cursor.u16()?;
    let _channel_count = bitmap_cursor.u16()?;
    check_chunk("alpha channel chunk", bitmap_chunk_size, bitmap.len(), 8)?;

    let at = bitmap_at.saturating_add(usize::try_from(bitmap_chunk_size).unwrap_or(usize::MAX));
    let channel = Block::parse_at(block.payload, at, version)?;
    if channel.kind != BlockKind::Channel {
        return Err(Error::WrongBlockKind { expected: BlockKind::Channel, found: channel.kind });
    }
    let decoded = decode_channel(&channel, compression, width, height, 8, "alpha channel")?;
    Ok(DecodedAlphaChannel { name: String::from_utf8_lossy(name).into_owned(), rect: placed(rect, saved_rect), samples: decoded.samples })
}

/// The compression every document channel except the composite images uses.
fn general_compression(file: &File<'_>) -> Result<Compression, Error> {
    let attributes =
        file.image_attributes()?.ok_or(Error::Unsupported { what: "channel compression", detail: "the file has no general image attributes block" })?;
    Ok(Compression::from_raw(attributes.compression))
}

/// Where the bank info chunk ends and how many entries follow.
struct BankInfo {
    count: usize,
    entries_at: usize,
}

fn bank_info(bank: &Block<'_>) -> Result<BankInfo, Error> {
    const WHAT: &str = "composite image bank information chunk";
    let mut cursor = Cursor::new(bank.payload, WHAT);
    let chunk_size = cursor.u32()?;
    let count = cursor.u32()?;
    if usize::try_from(chunk_size).unwrap_or(usize::MAX) < 8 {
        return Err(Error::ChunkTooSmall { what: WHAT, declared: chunk_size, minimum: 8 });
    }
    if usize::try_from(chunk_size).unwrap_or(usize::MAX) > bank.payload.len() {
        return Err(Error::ChunkTooLarge { what: WHAT, declared: chunk_size, available: bank.payload.len() });
    }
    Ok(BankInfo { count: usize::try_from(count).unwrap_or(usize::MAX), entries_at: usize::try_from(chunk_size).unwrap_or(usize::MAX) })
}

/// Composite image attributes chunk (7.0 §5.4.6).
struct CompositeAttributes {
    width: i32,
    height: i32,
    bit_depth: u16,
    compression: u16,
    image_type: u16,
}

fn parse_composite_attributes(block: &Block<'_>) -> Result<CompositeAttributes, Error> {
    const WHAT: &str = "composite image attributes chunk";
    let mut cursor = Cursor::new(block.payload, WHAT);
    let chunk_size = cursor.u32()?;
    check_chunk(WHAT, chunk_size, block.payload.len(), 24)?;
    let width = cursor.i32()?;
    let height = cursor.i32()?;
    let bit_depth = cursor.u16()?;
    let compression = cursor.u16()?;
    let _planes = cursor.u16()?;
    let _color_count = cursor.u32()?;
    let image_type = cursor.u16()?;
    Ok(CompositeAttributes { width, height, bit_depth, compression, image_type })
}

fn decode_composite_entry(block: &Block<'_>, attributes: &CompositeAttributes, version: Version) -> Result<DecodedComposite, Error> {
    const WHAT: &str = "composite image";
    let (width, height) = positive_dimensions(WHAT, attributes.width, attributes.height)?;
    let bits = channel_bits(WHAT, attributes.bit_depth)?;

    let mut cursor = Cursor::new(block.payload, "composite image information chunk");
    let chunk_size = cursor.u32()?;
    let _bitmap_count = cursor.u16()?;
    let _channel_count = cursor.u16()?;
    check_chunk("composite image information chunk", chunk_size, block.payload.len(), 8)?;

    let mut channels = Vec::new();
    let mut palette = None;
    let mut at = usize::try_from(chunk_size).unwrap_or(usize::MAX);
    while at < block.payload.len() {
        let sub = Block::parse_at(block.payload, at, version)?;
        at = sub.end();
        match sub.kind {
            BlockKind::Channel => channels.push(decode_channel(&sub, Compression::from_raw(attributes.compression), width, height, bits, WHAT)?),
            BlockKind::ColorPalette => palette = Some(parse_palette(&sub)?),
            _ => {}
        }
    }

    let rgba = assemble_rgba(WHAT, width, height, attributes.bit_depth, &channels, palette.as_deref(), DIB_COMPOSITE)?;
    Ok(DecodedComposite { width, height, bit_depth: attributes.bit_depth, rgba })
}

/// JPEG composite image sub-block (7.0 §5.4.7.1): a JPEG stream for the merged image.
fn decode_jpeg_composite(block: &Block<'_>, attributes: &CompositeAttributes) -> Result<DecodedComposite, Error> {
    const WHAT: &str = "JPEG composite image";
    let (width, height) = positive_dimensions(WHAT, attributes.width, attributes.height)?;
    let mut cursor = Cursor::new(block.payload, "jpeg information chunk");
    let chunk_size = cursor.u32()?;
    let compressed_size = cursor.u32()?;
    let _uncompressed_size = cursor.u32()?;
    let _image_type = cursor.u16()?;
    check_chunk("jpeg information chunk", chunk_size, block.payload.len(), 14)?;
    let start = usize::try_from(chunk_size).unwrap_or(usize::MAX);
    let end = start
        .checked_add(usize::try_from(compressed_size).unwrap_or(usize::MAX))
        .ok_or(Error::Unsupported { what: WHAT, detail: "the JPEG length overflows" })?;
    let stream = block.payload.get(start..end).ok_or(Error::Unsupported { what: WHAT, detail: "the JPEG claims more bytes than its block holds" })?;

    let options = DecoderOptions::default().set_strict_mode(false).set_max_width(65535).set_max_height(65535);
    let mut decoder = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(stream), options);
    decoder.decode_headers().map_err(|_| Error::CorruptCompressed { what: WHAT })?;
    let colorspace = decoder.input_colorspace().unwrap_or(ColorSpace::RGB);
    let target = match colorspace {
        ColorSpace::Luma | ColorSpace::LumaA => ColorSpace::Luma,
        _ => ColorSpace::RGB,
    };
    decoder.set_options(decoder.options().jpeg_set_out_colorspace(target));
    let samples = decoder.decode().map_err(|_| Error::CorruptCompressed { what: WHAT })?;
    let pixels = usize::try_from(u64::from(width) * u64::from(height)).map_err(|_| Error::Unsupported { what: WHAT, detail: "image size overflows" })?;
    let mut rgba = vec![255u8; pixels.checked_mul(4).ok_or(Error::Unsupported { what: WHAT, detail: "image size overflows" })?];
    if target == ColorSpace::Luma {
        for (i, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let value = samples.get(i).copied().unwrap_or(0);
            pixel[0] = value;
            pixel[1] = value;
            pixel[2] = value;
        }
    } else {
        for (i, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let at = i.saturating_mul(3);
            pixel[0] = samples.get(at).copied().unwrap_or(0);
            pixel[1] = samples.get(at.saturating_add(1)).copied().unwrap_or(0);
            pixel[2] = samples.get(at.saturating_add(2)).copied().unwrap_or(0);
        }
    }
    Ok(DecodedComposite { width, height, bit_depth: attributes.bit_depth, rgba })
}

fn decode_layer(
    block: &Block<'_>,
    info: &LayerInfo,
    compression: Compression,
    bit_depth: u16,
    palette: Option<&[[u8; 4]]>,
    version: Version,
) -> Result<DecodedLayer, Error> {
    const WHAT: &str = "layer";
    // The saved rectangle is relative to the image rectangle (7.0 §6.10), so the
    // layer's pixels sit at the image rectangle's origin.
    let rect = placed(info.image_rect, info.saved_image_rect);
    let mut layer = DecodedLayer {
        name: info.name_lossy().into_owned(),
        layer_type: info.layer_type_kind(),
        rect,
        opacity: info.opacity,
        blend_mode: info.blend_mode,
        visible: info.is_visible(),
        rgba: None,
        mask: None,
    };
    if !matches!(layer.layer_type, LayerType::Raster | LayerType::FloatingRasterSelection) {
        return Ok(layer);
    }
    let (width, height) =
        positive_dimensions(WHAT, info.saved_image_rect.width().try_into().unwrap_or(i32::MIN), info.saved_image_rect.height().try_into().unwrap_or(i32::MIN))?;
    let bits = channel_bits(WHAT, bit_depth)?;

    let mut channels = Vec::new();
    let mut at = usize::try_from(info.chunk_size).unwrap_or(usize::MAX);
    // The layer bitmap chunk (7.0 §6.10) separates the layer information chunk from the channels.
    let bitmap = block.payload.get(at..).ok_or(Error::Unsupported { what: WHAT, detail: "the layer information chunk ends past its block" })?;
    let mut cursor = Cursor::new(bitmap, "layer bitmap chunk");
    let bitmap_chunk_size = cursor.u32()?;
    let _bitmap_count = cursor.u16()?;
    let _channel_count = cursor.u16()?;
    check_chunk("layer bitmap chunk", bitmap_chunk_size, bitmap.len(), 8)?;
    at = at.saturating_add(usize::try_from(bitmap_chunk_size).unwrap_or(usize::MAX));
    while at < block.payload.len() {
        let sub = Block::parse_at(block.payload, at, version)?;
        at = sub.end();
        if sub.kind == BlockKind::Channel {
            channels.push(decode_channel(&sub, compression, width, height, bits, WHAT)?);
        }
    }

    layer.rgba = Some(assemble_rgba(WHAT, width, height, bit_depth, &channels, palette, DIB_IMAGE)?);
    if let Some(channel) = channels.iter().find(|channel| channel.bitmap_type == DIB_USER_MASK) {
        layer.mask = Some(DecodedMask { rect: placed(info.mask_rect, info.saved_mask_rect), samples: channel.samples.clone() });
    }
    Ok(layer)
}

/// Places a saved rectangle inside its parent rectangle, as the format stores it.
///
/// The layer ("saved image") and mask ("saved mask") rectangles hold the data's
/// size with an origin relative to the image or mask rectangle
/// (7.0 §6.10), so a layer's pixels start at `parent.left + saved.left`.
fn placed(parent: Rect, saved: Rect) -> Rect {
    let left = i64::from(parent.left).saturating_add(i64::from(saved.left));
    let top = i64::from(parent.top).saturating_add(i64::from(saved.top));
    let right = left.saturating_add(saved.width());
    let bottom = top.saturating_add(saved.height());
    let clamp = |value: i64| i32::try_from(value.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).unwrap_or(0);
    Rect { left: clamp(left), top: clamp(top), right: clamp(right), bottom: clamp(bottom) }
}

/// The file's global colour palette, for paletted and greyscale documents.
fn image_palette(file: &File<'_>, bit_depth: u16, greyscale: bool) -> Result<Option<Vec<[u8; 4]>>, Error> {
    if bit_depth == 24 || (bit_depth == 8 && greyscale) {
        return Ok(None);
    }
    let Some(block) = file.find(BlockKind::ColorPalette) else {
        return Err(Error::Unsupported { what: "paletted image", detail: "the file has no colour palette block" });
    };
    parse_palette(block).map(Some)
}

/// Colour palette sub-block (7.0 §5.4.3): RGBQUAD entries.
fn parse_palette(block: &Block<'_>) -> Result<Vec<[u8; 4]>, Error> {
    const WHAT: &str = "colour palette chunk";
    let mut cursor = Cursor::new(block.payload, WHAT);
    let chunk_size = cursor.u32()?;
    let count = cursor.u32()?;
    check_chunk(WHAT, chunk_size, block.payload.len(), 8)?;
    let count = usize::try_from(count).unwrap_or(usize::MAX);
    let bytes = count.checked_mul(4).ok_or(Error::Unsupported { what: WHAT, detail: "palette entry count overflows" })?;
    let rest = cursor.rest();
    if rest.len() < bytes {
        return Err(Error::Truncated { what: WHAT, offset: cursor.position(), needed: bytes, found: rest.len() });
    }
    let mut palette = Vec::with_capacity(count.min(1024));
    for entry in rest.as_chunks::<4>().0.iter().take(count) {
        let (b, g, r) = (entry.first().copied().unwrap_or(0), entry.get(1).copied().unwrap_or(0), entry.get(2).copied().unwrap_or(0));
        palette.push([r, g, b, 255]);
    }
    Ok(palette)
}

/// One decompressed channel bitmap.
struct DecodedChannel {
    bitmap_type: u16,
    channel_type: u16,
    /// One 8-bit sample per pixel, row-major, un-strided.
    samples: Vec<u8>,
}

/// Parses a channel sub-block and decompresses its content (7.0 §5.4.8).
fn decode_channel(block: &Block<'_>, compression: Compression, width: u32, height: u32, bits: u16, what: &'static str) -> Result<DecodedChannel, Error> {
    const CHANNEL: &str = "channel information chunk";
    let mut cursor = Cursor::new(block.payload, CHANNEL);
    let chunk_size = cursor.u32()?;
    let compressed_len = cursor.u32()?;
    let _uncompressed_len = cursor.u32()?;
    let bitmap_type = cursor.u16()?;
    let channel_type = cursor.u16()?;
    check_chunk(CHANNEL, chunk_size, block.payload.len(), 16)?;

    let content_at = usize::try_from(chunk_size).unwrap_or(usize::MAX);
    let declared = usize::try_from(compressed_len).unwrap_or(usize::MAX);
    let end = content_at.checked_add(declared).ok_or(Error::Unsupported { what, detail: "channel length overflows" })?;
    let content = block.payload.get(content_at..end).ok_or(Error::Unsupported { what, detail: "a channel claims more bytes than its block holds" })?;

    let tight_len = row_layout(width, height, bits, what)?;
    let data = decompress(compression, content)?;
    let stride = stride_for(data.len(), width, height, bits)?;
    if data.len() < tight_len {
        return Err(Error::DecompressedSize { what, expected: tight_len, actual: data.len() });
    }
    let samples = unstride(&data, width, height, bits, stride, what)?;
    Ok(DecodedChannel { bitmap_type, channel_type, samples })
}

/// Turns the three (or one) colour channels and the alpha channel into RGBA8.
fn assemble_rgba(
    what: &'static str,
    width: u32,
    height: u32,
    bit_depth: u16,
    channels: &[DecodedChannel],
    palette: Option<&[[u8; 4]]>,
    color_bitmap_type: u16,
) -> Result<Vec<u8>, Error> {
    let pixels = usize::try_from(u64::from(width) * u64::from(height)).map_err(|_| Error::Unsupported { what, detail: "image size overflows" })?;
    let mut rgba = vec![0u8; pixels.checked_mul(4).ok_or(Error::Unsupported { what, detail: "image size overflows" })?];
    let alpha = alpha_channel(channels, color_bitmap_type);

    if bit_depth == 24 {
        let red = color_channel(channels, CHANNEL_RED, what)?;
        let green = color_channel(channels, CHANNEL_GREEN, what)?;
        let blue = color_channel(channels, CHANNEL_BLUE, what)?;
        for (i, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            pixel[0] = red.samples.get(i).copied().unwrap_or(0);
            pixel[1] = green.samples.get(i).copied().unwrap_or(0);
            pixel[2] = blue.samples.get(i).copied().unwrap_or(0);
            pixel[3] = alpha.and_then(|a| a.samples.get(i).copied()).unwrap_or(255);
        }
        return Ok(rgba);
    }

    // A single sample per pixel: a palette index or a grey level.
    let color = channels
        .iter()
        .find(|channel| channel.channel_type == CHANNEL_COMPOSITE && channel.bitmap_type == color_bitmap_type)
        .or_else(|| channels.iter().find(|channel| channel.channel_type == CHANNEL_COMPOSITE))
        .ok_or(Error::MissingChannel { what, channel: "colour" })?;
    let table: Option<&[[u8; 4]]> = if palette.is_some() { palette } else { None };
    for (i, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let sample = color.samples.get(i).copied().unwrap_or(0);
        match table.and_then(|table| table.get(usize::from(sample))) {
            Some(entry) => {
                pixel[0] = entry[0];
                pixel[1] = entry[1];
                pixel[2] = entry[2];
            }
            None => {
                pixel[0] = sample;
                pixel[1] = sample;
                pixel[2] = sample;
            }
        }
        pixel[3] = alpha.and_then(|a| a.samples.get(i).copied()).unwrap_or(255);
    }
    Ok(rgba)
}

fn color_channel<'a>(channels: &'a [DecodedChannel], kind: u16, what: &'static str) -> Result<&'a DecodedChannel, Error> {
    channels.iter().find(|channel| channel.channel_type == kind).ok_or(Error::MissingChannel {
        what,
        channel: match kind {
            CHANNEL_RED => "red",
            CHANNEL_GREEN => "green",
            _ => "blue",
        },
    })
}

fn alpha_channel(channels: &[DecodedChannel], color_bitmap_type: u16) -> Option<&DecodedChannel> {
    let transparency = if color_bitmap_type == DIB_COMPOSITE { DIB_COMPOSITE_TRANS_MASK } else { DIB_TRANS_MASK };
    channels.iter().find(|channel| channel.bitmap_type == transparency)
}

/// Bytes in one packed row before padding. Bits are packed most significant first.
fn tight_row(width: u32, bits: u16) -> Result<usize, Error> {
    let bits_per_row = u64::from(width).checked_mul(u64::from(bits)).ok_or(Error::Unsupported { what: "channel", detail: "row size overflows" })?;
    usize::try_from(bits_per_row.div_ceil(8)).map_err(|_| Error::Unsupported { what: "channel", detail: "row size overflows" })
}

/// The tight row length and the pixel bytes a channel must hold.
///
/// 7.0 §5.4.8 says scanlines sit on a 4-byte boundary, but Paint Shop Pro 7
/// writes 8-bit layer and composite channels packed tight: a 459-pixel-wide
/// layer in the real corpus stores 459 bytes a row, not 460. Both layouts are
/// accepted, decided by how many bytes the stream decompressed to.
fn row_layout(width: u32, height: u32, bits: u16, what: &'static str) -> Result<usize, Error> {
    let tight = tight_row(width, bits)?;
    let rows = usize::try_from(height).map_err(|_| Error::Unsupported { what, detail: "channel size overflows" })?;
    tight.checked_mul(rows).ok_or(Error::Unsupported { what, detail: "channel size overflows" })
}

/// The row stride the decompressed stream uses: padded when it is long enough
/// for padded rows, otherwise tight.
fn stride_for(len: usize, width: u32, height: u32, bits: u16) -> Result<usize, Error> {
    let tight = tight_row(width, bits)?;
    let padded = tight.checked_add(3).ok_or(Error::Unsupported { what: "channel", detail: "row size overflows" })? & !3;
    let rows = usize::try_from(height).map_err(|_| Error::Unsupported { what: "channel", detail: "channel size overflows" })?;
    if padded != tight && len >= padded.saturating_mul(rows) { Ok(padded) } else { Ok(tight) }
}

/// Removes the row padding and expands 1- and 4-bit samples to one byte each.
fn unstride(data: &[u8], width: u32, height: u32, bits: u16, stride: usize, what: &'static str) -> Result<Vec<u8>, Error> {
    if bits == 8 {
        let row = usize::try_from(width).map_err(|_| Error::Unsupported { what, detail: "row size overflows" })?;
        let mut out = Vec::with_capacity(row.saturating_mul(usize::try_from(height).unwrap_or(0)));
        for line in data.chunks_exact(stride) {
            out.extend_from_slice(line.get(..row).unwrap_or(line));
        }
        out.truncate(row.saturating_mul(usize::try_from(height).unwrap_or(0)));
        return Ok(out);
    }
    let row = usize::try_from(width).map_err(|_| Error::Unsupported { what, detail: "row size overflows" })?;
    let mut out = Vec::with_capacity(row.saturating_mul(usize::try_from(height).unwrap_or(0)));
    let per_byte = usize::from(8 / bits.max(1));
    let mask = (1u16 << bits.min(8)).saturating_sub(1);
    for line in data.chunks_exact(stride) {
        let mut produced = 0usize;
        'row: for byte in line {
            for slot in 0..per_byte {
                let shift = 8u32.saturating_sub(u32::from(bits) * (slot as u32 + 1));
                let sample = (u16::from(*byte) >> shift) & mask;
                // 1-bit samples are expanded so black and white keep their ends of the range.
                let value = if bits == 1 { if sample == 0 { 0 } else { 255 } } else { u8::try_from(sample).unwrap_or(0) };
                out.push(value);
                produced = produced.saturating_add(1);
                if produced >= row {
                    break 'row;
                }
            }
        }
    }
    Ok(out)
}

/// Decompresses one channel stream (`PSP_COMP_NONE`, `PSP_COMP_RLE`, `PSP_COMP_LZ77`).
///
/// Output is capped at [`MAX_PIXELS`] plus a row, so a hostile stream cannot ask
/// for more memory than one maximal channel holds.
fn decompress(compression: Compression, data: &[u8]) -> Result<Vec<u8>, Error> {
    let cap = usize::try_from(MAX_PIXELS).unwrap_or(usize::MAX).saturating_add(1 << 20);
    match compression {
        Compression::Uncompressed => {
            if data.len() > cap {
                return Err(Error::ImageTooLarge { what: "channel", width: 0, height: 0 });
            }
            Ok(data.to_vec())
        }
        Compression::Rle => decode_rle(data, cap),
        Compression::Lz77 => decode_lz77(data, cap),
        Compression::Jpeg => Err(Error::Unsupported { what: "channel", detail: "JPEG composite images are not decoded" }),
        Compression::Unknown(_) => Err(Error::Unsupported { what: "channel", detail: "unknown channel compression" }),
    }
}

/// PSP's RLE variant (7.0 §5.4.8): a count above 128 repeats the next byte, a
/// count below 128 copies that many literal bytes.
fn decode_rle(data: &[u8], cap: usize) -> Result<Vec<u8>, Error> {
    let mut out = Vec::with_capacity(cap.min(1 << 20));
    let mut at = 0usize;
    while at < data.len() {
        let count = data.get(at).copied().unwrap_or(0);
        at = at.saturating_add(1);
        if count > 128 {
            let value = data.get(at).copied().ok_or(Error::CorruptCompressed { what: "channel" })?;
            at = at.saturating_add(1);
            let repeat = usize::from(count - 128);
            if out.len().saturating_add(repeat) > cap {
                return Err(Error::DecompressedSize { what: "channel", expected: cap, actual: out.len().saturating_add(repeat) });
            }
            out.extend(std::iter::repeat_n(value, repeat));
        } else if count < 128 {
            let taken = data.get(at..at.saturating_add(usize::from(count))).ok_or(Error::CorruptCompressed { what: "channel" })?;
            if out.len().saturating_add(taken.len()) > cap {
                return Err(Error::DecompressedSize { what: "channel", expected: cap, actual: out.len().saturating_add(taken.len()) });
            }
            out.extend_from_slice(taken);
            at = at.saturating_add(usize::from(count));
        }
    }
    Ok(out)
}

/// PNG-variant LZ77, i.e. a zlib stream with no filters (7.0 §5.4.8).
fn decode_lz77(data: &[u8], cap: usize) -> Result<Vec<u8>, Error> {
    let decoder = flate2::read::ZlibDecoder::new(data);
    let mut out = Vec::with_capacity(cap.min(1 << 20));
    decoder.take(u64::try_from(cap).unwrap_or(u64::MAX).saturating_add(1)).read_to_end(&mut out).map_err(|_| Error::CorruptCompressed { what: "channel" })?;
    if out.len() > cap {
        return Err(Error::DecompressedSize { what: "channel", expected: cap, actual: out.len() });
    }
    Ok(out)
}

/// Bits per sample for a stored layer or composite bit depth.
fn channel_bits(what: &'static str, bit_depth: u16) -> Result<u16, Error> {
    match bit_depth {
        1 | 4 | 8 => Ok(bit_depth),
        24 => Ok(8),
        other => Err(Error::UnsupportedDepth { what, bits: other }),
    }
}

fn positive_dimensions(what: &'static str, width: i32, height: i32) -> Result<(u32, u32), Error> {
    let (width, height) = match (u32::try_from(width), u32::try_from(height)) {
        (Ok(width), Ok(height)) => (width, height),
        _ => return Err(Error::Unsupported { what, detail: "a rectangle has a negative side" }),
    };
    if width == 0 || height == 0 {
        return Err(Error::Unsupported { what, detail: "a rectangle is empty" });
    }
    if u64::from(width).saturating_mul(u64::from(height)) > MAX_PIXELS {
        return Err(Error::ImageTooLarge { what, width, height });
    }
    Ok((width, height))
}

fn check_chunk(what: &'static str, declared: u32, available: usize, minimum: usize) -> Result<(), Error> {
    if usize::try_from(declared).unwrap_or(usize::MAX) > available {
        return Err(Error::ChunkTooLarge { what, declared, available });
    }
    if usize::try_from(declared).unwrap_or(usize::MAX) < minimum {
        return Err(Error::ChunkTooSmall { what, declared, minimum });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rle_repeats_runs_and_copies_literals() {
        // 128+3 = 131 repeats the next byte three times, then 2 copies two literals.
        let data = [131u8, 7, 2, 9, 8];
        assert_eq!(decode_rle(&data, 1024).expect("decode"), [7, 7, 7, 9, 8]);
    }

    #[test]
    fn rle_rejects_a_truncated_run() {
        assert!(matches!(decode_rle(&[130], 1024), Err(Error::CorruptCompressed { .. })));
    }

    #[test]
    fn rle_stops_at_the_cap() {
        assert!(matches!(decode_rle(&[131, 7], 2), Err(Error::DecompressedSize { .. })));
    }

    #[test]
    fn lz77_reads_a_zlib_stream() {
        use std::io::Write;
        let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&[1u8, 2, 3, 4]).expect("write");
        let stream = encoder.finish().expect("finish");
        assert_eq!(decode_lz77(&stream, 16).expect("decode"), [1, 2, 3, 4]);
        assert!(matches!(decode_lz77(&stream, 3), Err(Error::DecompressedSize { .. })));
    }

    #[test]
    fn tight_rows_pack_bits_without_padding() {
        assert_eq!(tight_row(5, 8).expect("row"), 5);
        assert_eq!(tight_row(4, 8).expect("row"), 4);
        assert_eq!(tight_row(9, 1).expect("row"), 2);
        assert_eq!(tight_row(9, 4).expect("row"), 5);
        // Padded storage is recognised only when the stream is long enough for it.
        assert_eq!(stride_for(16, 5, 2, 8).expect("stride"), 8);
        assert_eq!(stride_for(10, 5, 2, 8).expect("stride"), 5);
    }

    #[test]
    fn unstride_drops_padding_and_expands_packed_samples() {
        // 3 pixels at 4 bpp: two samples in the first byte, the third in the next, then 2 pad bytes.
        let bits4 = [0x12u8, 0x30, 0, 0];
        assert_eq!(unstride(&bits4, 3, 1, 4, 4, "test").expect("unstride"), [1, 2, 3]);
        let bits1 = [0b1010_0000u8, 0, 0, 0];
        assert_eq!(unstride(&bits1, 4, 1, 1, 4, "test").expect("unstride"), [255, 0, 255, 0]);
        let bits8 = [1u8, 2, 3, 0];
        assert_eq!(unstride(&bits8, 3, 1, 8, 4, "test").expect("unstride"), [1, 2, 3]);
    }

    #[test]
    fn dimensions_are_capped() {
        assert!(matches!(positive_dimensions("test", -1, 4), Err(Error::Unsupported { .. })));
        assert!(matches!(positive_dimensions("test", 0, 4), Err(Error::Unsupported { .. })));
        assert!(matches!(positive_dimensions("test", 100_000, 100_000), Err(Error::ImageTooLarge { .. })));
    }
}
