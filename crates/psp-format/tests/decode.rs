//! Synthetic PSP 5 documents that exercise the pixel decoder: 24-bit layers with
//! transparency and a user mask, and a paletted layer at 4 bits per pixel.
//!
//! Every byte is built from the format 7.0 specification (which documents format
//! 5.0), the same way `tests/synthetic.rs` builds the container fixtures.

use psp_format::{BlockKind, decode_alpha_channels, decode_composite, decode_layers, decode_selection, parse};

const WIDTH: i32 = 2;
const HEIGHT: i32 = 2;
const MAJOR: u16 = 5;

fn header() -> Vec<u8> {
    let mut out = psp_format::SIGNATURE.to_vec();
    out.extend_from_slice(&MAJOR.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn push_block(out: &mut Vec<u8>, raw_type: u16, payload: &[u8]) {
    out.extend_from_slice(b"~BK\0");
    out.extend_from_slice(&raw_type.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
}

fn push_rect(out: &mut Vec<u8>, left: i32, top: i32, right: i32, bottom: i32) {
    for value in [left, top, right, bottom] {
        out.extend_from_slice(&value.to_le_bytes());
    }
}

fn general_info(bit_depth: u16, greyscale: bool, layer_count: u16) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&46u32.to_le_bytes());
    out.extend_from_slice(&WIDTH.to_le_bytes());
    out.extend_from_slice(&HEIGHT.to_le_bytes());
    out.extend_from_slice(&72.0f64.to_le_bytes());
    out.push(1); // PSP_METRIC_INCH
    out.extend_from_slice(&0u16.to_le_bytes()); // PSP_COMP_NONE
    out.extend_from_slice(&bit_depth.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // plane count
    out.extend_from_slice(&(1u32 << bit_depth.min(24)).to_le_bytes());
    out.push(u8::from(greyscale));
    out.extend_from_slice(&0u32.to_le_bytes()); // total image size (unused)
    out.extend_from_slice(&0i32.to_le_bytes()); // active layer
    out.extend_from_slice(&layer_count.to_le_bytes());
    out.extend_from_slice(&0x0400_0000u32.to_le_bytes()); // keGCComposite
    out
}

/// Format 5.0 layer information chunk (121 bytes plus the name; no highlight colour).
fn layer_info(name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&((121 + name.len()) as u32).to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(name.as_bytes());
    out.push(1); // keGLTRaster
    push_rect(&mut out, 0, 0, WIDTH, HEIGHT); // image rect
    push_rect(&mut out, 0, 0, WIDTH, HEIGHT); // saved image rect
    out.push(255); // opacity
    out.push(0); // normal
    out.push(0b11); // visible + mask present
    out.push(0); // transparency not protected
    out.push(0); // link group
    push_rect(&mut out, 0, 0, WIDTH, HEIGHT); // mask rect
    push_rect(&mut out, 0, 0, WIDTH, HEIGHT); // saved mask rect
    out.push(1); // mask linked
    out.push(0); // mask enabled
    out.push(0); // not inverted
    out.extend_from_slice(&0u16.to_le_bytes()); // blend range count
    out.extend_from_slice(&[0u8; 40]); // five stored range pairs
    assert_eq!(out.len(), 121 + name.len());
    out
}

fn channel(bitmap_type: u16, channel_type: u16, content: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&16u32.to_le_bytes()); // chunk size
    out.extend_from_slice(&(content.len() as u32).to_le_bytes());
    // The real files write an unreliable size here; the decoder must not trust it.
    out.extend_from_slice(&999_999u32.to_le_bytes());
    out.extend_from_slice(&bitmap_type.to_le_bytes());
    out.extend_from_slice(&channel_type.to_le_bytes());
    out.extend_from_slice(content);
    let mut block = Vec::new();
    push_block(&mut block, 5, &out);
    block
}

fn layer_block(name: &str, channels: &[Vec<u8>]) -> Vec<u8> {
    let mut payload = layer_info(name);
    payload.extend_from_slice(&8u32.to_le_bytes()); // layer bitmap chunk size
    payload.extend_from_slice(&1u16.to_le_bytes()); // bitmap count
    payload.extend_from_slice(&(channels.len() as u16).to_le_bytes());
    for channel in channels {
        payload.extend_from_slice(channel);
    }
    let mut block = Vec::new();
    push_block(&mut block, 4, &payload);
    block
}

fn layer_bank(layers: &[Vec<u8>]) -> Vec<u8> {
    let mut payload = Vec::new();
    for layer in layers {
        payload.extend_from_slice(layer);
    }
    let mut block = Vec::new();
    push_block(&mut block, 3, &payload);
    block
}

fn document(attributes: Vec<u8>, extra: &[u8], layers: &[Vec<u8>]) -> Vec<u8> {
    let mut out = header();
    push_block(&mut out, 0, &attributes);
    out.extend_from_slice(extra);
    out.extend_from_slice(&layer_bank(layers));
    out
}

#[test]
fn rgba_layer_folds_transparency_into_alpha_and_keeps_the_user_mask() {
    // Two pixels a row, stored tight (2 bytes a row, no 4-byte padding).
    let red = [255u8, 0, 10, 20];
    let green = [0u8, 255, 30, 40];
    let blue = [0u8, 0, 255, 50];
    let transparency = [255u8, 128, 0, 255];
    let mask_samples = [0u8, 64, 128, 255];
    let layer = layer_block(
        "Layer 1",
        &[
            channel(0, 1, &red),
            channel(0, 2, &green),
            channel(0, 3, &blue),
            channel(1, 0, &transparency),
            channel(2, 0, &mask_samples),
        ],
    );
    let bytes = document(general_info(24, false, 1), &[], &[layer]);
    let file = parse(&bytes).expect("parse");

    let layers = decode_layers(&file).expect("decode layers");
    assert_eq!(layers.len(), 1);
    let layer = &layers[0];
    assert_eq!((layer.rect.left, layer.rect.top, layer.rect.right, layer.rect.bottom), (0, 0, 2, 2));
    let rgba = layer.rgba.as_ref().expect("pixels");
    assert_eq!(rgba.as_slice(), &[255, 0, 0, 255, 0, 255, 0, 128, 10, 30, 255, 0, 20, 40, 50, 255]);
    let mask = layer.mask.as_ref().expect("user mask");
    assert_eq!(mask.samples, mask_samples);
    assert_eq!((mask.rect.width(), mask.rect.height()), (i64::from(WIDTH), i64::from(HEIGHT)));
}

#[test]
fn paletted_layer_expands_through_the_colour_palette() {
    let mut palette = Vec::new();
    palette.extend_from_slice(&8u32.to_le_bytes()); // chunk size
    palette.extend_from_slice(&4u32.to_le_bytes()); // entry count
    for [r, g, b] in [[0u8, 0, 0], [255, 0, 0], [0, 255, 0], [0, 0, 255]] {
        palette.extend_from_slice(&[b, g, r, 0]); // RGBQUAD: blue, green, red, reserved
    }
    let mut palette_block = Vec::new();
    push_block(&mut palette_block, 2, &palette);

    // 2x2, 4 bits a pixel, packed most significant nibble first, one byte a row.
    let indices = [0x21u8, 0x30];
    let layer = layer_block("Paletted", &[channel(0, 0, &indices)]);
    let bytes = document(general_info(4, false, 1), &palette_block, &[layer]);
    let file = parse(&bytes).expect("parse");

    let layers = decode_layers(&file).expect("decode layers");
    let rgba = layers[0].rgba.as_ref().expect("pixels");
    // Index 2 is green, 1 red, 3 blue, 0 black.
    assert_eq!(rgba.as_slice(), &[0, 255, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255, 0, 0, 0, 255]);
}

#[test]
fn a_file_without_a_composite_has_no_composite_image() {
    let layer = layer_block("Only", &[channel(0, 1, &[1, 2, 3, 4]), channel(0, 2, &[5, 6, 7, 8]), channel(0, 3, &[9, 10, 11, 12])]);
    let bytes = document(general_info(24, false, 1), &[], &[layer]);
    let file = parse(&bytes).expect("parse");
    assert_eq!(decode_composite(&file).expect("composite"), None);
    assert!(file.blocks().iter().any(|block| block.kind == BlockKind::LayerBank));
}

#[test]
fn hostile_input_never_panics_the_decoder() {
    fn exercise(bytes: &[u8]) {
        if let Ok(file) = parse(bytes) {
            let _ = decode_composite(&file);
            let _ = decode_layers(&file);
            let _ = decode_selection(&file);
            let _ = decode_alpha_channels(&file);
        }
    }

    let layer = layer_block(
        "Mutated",
        &[
            channel(0, 1, &[1, 2, 3, 4]),
            channel(0, 2, &[5, 6, 7, 8]),
            channel(0, 3, &[9, 10, 11, 12]),
            channel(1, 0, &[255, 0, 128, 64]),
        ],
    );
    let base = document(general_info(24, false, 1), &[], &[layer]);
    for at in 0..base.len() {
        let mut bytes = base.clone();
        bytes[at] ^= 0xFF;
        exercise(&bytes);
    }

    // Deterministic pseudo-random buffers, some with a valid signature.
    let mut state = 0x1234_5678u32;
    for length in [0usize, 1, 36, 64, 512, 4096] {
        let mut bytes = Vec::with_capacity(length);
        for _ in 0..length {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            bytes.push((state >> 24) as u8);
        }
        exercise(&bytes);
        if length >= 36 {
            bytes[..psp_format::SIGNATURE.len()].copy_from_slice(&psp_format::SIGNATURE);
            exercise(&bytes);
        }
    }
}

#[test]
fn rle_layer_channels_decode() {
    // Build a document whose general compression is RLE: 131 repeats 0 seven times,
    // then two literals.
    let mut attributes = general_info(24, false, 1);
    // The compression word follows the chunk size, width, height, resolution and metric.
    let compression_at = 4 + 4 + 4 + 8 + 1;
    attributes[compression_at..compression_at + 2].copy_from_slice(&1u16.to_le_bytes());
    let rle = [131u8, 0, 2, 7, 9];
    let rle_channel = |channel_type: u16| {
        let mut payload = Vec::new();
        payload.extend_from_slice(&16u32.to_le_bytes());
        payload.extend_from_slice(&(rle.len() as u32).to_le_bytes());
        payload.extend_from_slice(&(rle.len() as u32).to_le_bytes());
        payload.extend_from_slice(&0u16.to_le_bytes());
        payload.extend_from_slice(&channel_type.to_le_bytes());
        payload.extend_from_slice(&rle);
        let mut block = Vec::new();
        push_block(&mut block, 5, &payload);
        block
    };
    let mut payload = layer_info("RLE");
    payload.extend_from_slice(&8u32.to_le_bytes());
    payload.extend_from_slice(&1u16.to_le_bytes());
    payload.extend_from_slice(&3u16.to_le_bytes());
    payload.extend_from_slice(&rle_channel(1));
    payload.extend_from_slice(&rle_channel(2));
    payload.extend_from_slice(&rle_channel(3));
    let mut block = Vec::new();
    push_block(&mut block, 4, &payload);

    let bytes = document(attributes, &[], &[block]);
    let file = parse(&bytes).expect("parse");
    let layers = decode_layers(&file).expect("decode layers");
    let rgba = layers[0].rgba.as_ref().expect("pixels");
    // Red channel is 0,0,0,7,9; green and blue are missing, so they are 0.
    let reds: Vec<u8> = rgba.iter().step_by(4).copied().collect();
    assert_eq!(reds, [0, 0, 0, 7]);
}
