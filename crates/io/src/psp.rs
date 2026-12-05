//! Paint Shop Pro (`.psp`, `.pspimage`) import.
//!
//! Reads the container with `psp-format` (signature, header, block walker, channel
//! decompression), turns every raster layer's bitmap, transparency mask and user
//! mask into a [`Layer`], and opens a file with no raster layer from its stored
//! composite image. Writing `.psp` is not implemented: a document opened from one
//! is marked import-only, as Paint.NET and Krita imports are.
//!
//! Layer types the reader does not decode yet (vector, adjustment, group, mask and
//! art media) are reported in `warnings`, not silently dropped.

use photocraft_color::{BlendMode, ColorMode, PixelFormat, SampleType};
use photocraft_doc::{AlphaChannel, Document, Layer, LayerContent, LayerMask};
use photocraft_geom::{Rect, Size};
use photocraft_raster::{Interrupt, Surface};

use crate::{ImportResult, IoError};

type Result<T> = std::result::Result<T, IoError>;

/// The 32-byte file signature (7.0 §6.2): `"Paint Shop Pro Image File\n\x1a"`, zero padded.
pub(crate) const SIGNATURE: &[u8] = b"Paint Shop Pro Image File\n\x1a";

/// Extensions File > Open routes to this reader.
pub(crate) const EXTENSIONS: &[&str] = &["psp", "pspimage"];

/// Decoded pixels one import may hold at once: the same 1 GiB ceiling the Paint.NET
/// reader uses.
const MAX_PIXEL_BYTES: usize = 1 << 30;

/// `true` when `bytes` start with the PSP signature.
pub(crate) fn is_psp(bytes: &[u8]) -> bool {
    bytes.starts_with(SIGNATURE)
}

pub(crate) fn import(name: &str, bytes: &[u8], ctl: &Interrupt<'_>) -> Result<ImportResult> {
    let parsed = psp_format::parse(bytes).map_err(|error| invalid(error.to_string()))?;
    let attributes = parsed.image_attributes().map_err(|error| invalid(error.to_string()))?.ok_or_else(|| invalid("the file has no general image attributes block"))?;
    let (width, height) = attributes.dimensions().ok_or_else(|| invalid("the image has a negative dimension"))?;
    if width == 0 || height == 0 {
        return Err(invalid("the image is empty"));
    }
    ctl.check().map_err(|_| IoError::Cancelled)?;

    let mut document = Document::new(name, Size::new(width, height), ColorMode::Rgb, SampleType::U8);
    if let Some(ppi) = attributes.pixels_per_inch() {
        if ppi.is_finite() && ppi > 0.0 {
            document.resolution_dpi = ppi as f32;
        }
    } else if attributes.resolution_metric_kind() == psp_format::ResolutionMetric::Centimetres && attributes.resolution.is_finite() && attributes.resolution > 0.0 {
        document.resolution_dpi = (attributes.resolution * 2.54) as f32;
    }

    let mut warnings = Vec::new();
    let layers = psp_format::decode_layers(&parsed).map_err(|error| invalid(error.to_string()))?;
    let mut total_bytes = 0usize;
    for decoded in &layers {
        ctl.check().map_err(|_| IoError::Cancelled)?;
        let Some(rgba) = &decoded.rgba else {
            warnings.push(format!("layer \"{}\" ({}) stores no raster pixels and was skipped", decoded.name, layer_kind(decoded.layer_type)));
            continue;
        };
        total_bytes = total_bytes.checked_add(rgba.len()).ok_or_else(|| invalid("decoded pixels exceed the 1 GiB limit"))?;
        if total_bytes > MAX_PIXEL_BYTES {
            return Err(invalid("decoded pixels exceed the 1 GiB limit"));
        }
        let Some(rect) = geom_rect(decoded.rect) else {
            warnings.push(format!("layer \"{}\" has an empty or inverted rectangle and was skipped", decoded.name));
            continue;
        };
        let mut layer = Layer::raster(decoded.name.clone(), PixelFormat::RGBA8);
        layer.opacity = f32::from(decoded.opacity) / 255.0;
        layer.visible = decoded.visible;
        layer.blend = blend_mode(decoded.blend_mode);
        let mut surface = Surface::from_interleaved(PixelFormat::RGBA8, rect, rgba);
        surface.prune();
        layer.content = LayerContent::Raster(surface);
        if let Some(mask) = &decoded.mask
            && let Some(mask_rect) = geom_rect(mask.rect)
            && mask.samples.len() == (mask_rect.width() as usize).saturating_mul(mask_rect.height() as usize)
        {
            let mut surface = Surface::with_default(PixelFormat::GRAY8, &[1.0]);
            surface.write_interleaved(mask_rect, &mask.samples);
            surface.prune();
            layer.mask = Some(LayerMask { surface, enabled: true, linked: true, density: 1.0, feather: 0.0 });
        }
        document.layers.push(layer);
    }

    for alpha in psp_format::decode_alpha_channels(&parsed).map_err(|error| invalid(error.to_string()))? {
        let Some(rect) = geom_rect(alpha.rect) else { continue };
        let Some(len) = (rect.width() as usize).checked_mul(rect.height() as usize) else { continue };
        if alpha.samples.len() != len {
            warnings.push(format!("alpha channel \"{}\" has the wrong number of samples and was skipped", alpha.name));
            continue;
        }
        total_bytes = total_bytes.checked_add(len).ok_or_else(|| invalid("decoded pixels exceed the 1 GiB limit"))?;
        if total_bytes > MAX_PIXEL_BYTES {
            return Err(invalid("decoded pixels exceed the 1 GiB limit"));
        }
        let mut surface = Surface::with_default(PixelFormat::GRAY8, &[0.0]);
        surface.write_interleaved(rect, &alpha.samples);
        surface.prune();
        document.channels.push(AlphaChannel::new(alpha.name, surface));
    }
    if let Some(selection) = psp_format::decode_selection(&parsed).map_err(|error| invalid(error.to_string()))?
        && let Some(rect) = geom_rect(selection.rect)
        && selection.samples.len() == (rect.width() as usize).saturating_mul(rect.height() as usize)
    {
        let mut surface = Surface::with_default(PixelFormat::GRAY8, &[0.0]);
        surface.write_interleaved(rect, &selection.samples);
        surface.prune();
        document.selection = Some(surface);
    }

    if document.layers.is_empty() {
        // No raster layer: open the merged picture so the document is still usable.
        match psp_format::decode_composite(&parsed) {
            Ok(Some(composite)) => {
                let rect = Rect::from_xywh(0, 0, composite.width, composite.height);
                let mut surface = Surface::from_interleaved(PixelFormat::RGBA8, rect, &composite.rgba);
                surface.prune();
                let mut layer = Layer::raster("Background", PixelFormat::RGBA8);
                layer.content = LayerContent::Raster(surface);
                document.layers.push(layer);
                warnings.push("no raster layer was read, so the document opened from its composite image".into());
            }
            Ok(None) => return Err(invalid("the file has neither raster layers nor a composite image")),
            Err(error) => return Err(invalid(error.to_string())),
        }
    }

    if attributes.bit_depth != 24 || attributes.greyscale {
        warnings.push("the file stores paletted or greyscale layers; it was opened in RGB".into());
    }

    Ok(ImportResult { document, warnings, source_read_only: true, preview_only: false })
}

fn invalid(message: impl Into<String>) -> IoError {
    IoError::Psp(message.into())
}

fn geom_rect(rect: psp_format::Rect) -> Option<Rect> {
    if !rect.is_positive() {
        return None;
    }
    Some(Rect::new(rect.left, rect.top, rect.right, rect.bottom))
}

/// The layer palette's name for a stored layer type.
fn layer_kind(kind: psp_format::LayerType) -> &'static str {
    match kind {
        psp_format::LayerType::Vector => "vector",
        psp_format::LayerType::Adjustment => "adjustment",
        psp_format::LayerType::Group => "group",
        psp_format::LayerType::Mask => "mask",
        psp_format::LayerType::ArtMedia => "art media",
        _ => "bitmap",
    }
}

/// `PSPBlendModes` to the document's blend modes. The legacy hue, saturation, colour and
/// luminosity modes map to their modern names; the two families differ in transfer curve, not
/// in the blend they name.
fn blend_mode(raw: u8) -> BlendMode {
    match raw {
        1 => BlendMode::Darken,
        2 => BlendMode::Lighten,
        3 | 17 => BlendMode::Hue,
        4 | 18 => BlendMode::Saturation,
        5 | 19 => BlendMode::Color,
        6 | 20 => BlendMode::Luminosity,
        7 => BlendMode::Multiply,
        8 => BlendMode::Screen,
        9 => BlendMode::Dissolve,
        10 => BlendMode::Overlay,
        11 => BlendMode::HardLight,
        12 => BlendMode::SoftLight,
        13 => BlendMode::Difference,
        14 => BlendMode::ColorDodge,
        15 => BlendMode::ColorBurn,
        16 => BlendMode::Exclusion,
        _ => BlendMode::Normal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_and_modern_hue_families_map_to_the_same_mode() {
        for (legacy, modern, mode) in [
            (3, 17, BlendMode::Hue),
            (4, 18, BlendMode::Saturation),
            (5, 19, BlendMode::Color),
            (6, 20, BlendMode::Luminosity),
        ] {
            assert_eq!(blend_mode(legacy), mode);
            assert_eq!(blend_mode(modern), mode);
        }
        assert_eq!(blend_mode(0), BlendMode::Normal);
        assert_eq!(blend_mode(255), BlendMode::Normal);
    }

    #[test]
    fn signature_and_extension_detection() {
        assert!(is_psp(b"Paint Shop Pro Image File\n\x1a\0\0\0\0\0\0\0\0"));
        assert!(!is_psp(b"8BPS"));
    }
}
