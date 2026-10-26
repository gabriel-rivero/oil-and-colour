//! Synthetic `.psp` containers, built byte by byte from the specifications.
//!
//! There is no `.psp` corpus yet, so every fixture here is generated: the
//! signature, the version words, block headers and the fixed chunk prefixes come
//! from the Jasc/Corel specs (3.0, 4.0, 6.0 and 7.0), not from any real file.

use psp_format::{
    parse, BlockKind, CompositeImageInfo, Compression, Error, GeneralImageAttributes,
    GraphicContents, JpegImageInfo, LayerInfo, LayerInfoV3, ResolutionMetric, Version, FILE_HEADER_LEN,
    MAX_BLOCKS, SIGNATURE,
};

// ---------------------------------------------------------------- fixtures

fn header(major: u16, minor: u16) -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    out.extend_from_slice(&major.to_le_bytes());
    out.extend_from_slice(&minor.to_le_bytes());
    out
}

fn push_rect(out: &mut Vec<u8>, left: i32, top: i32, right: i32, bottom: i32) {
    out.extend_from_slice(&left.to_le_bytes());
    out.extend_from_slice(&top.to_le_bytes());
    out.extend_from_slice(&right.to_le_bytes());
    out.extend_from_slice(&bottom.to_le_bytes());
}

/// Appends a block with the header the format version uses.
fn push_block(out: &mut Vec<u8>, major: u16, raw_type: u16, payload: &[u8]) {
    push_block_with_initial(out, major, raw_type, 0, payload);
}

fn push_block_with_initial(
    out: &mut Vec<u8>,
    major: u16,
    raw_type: u16,
    initial_chunk_len: u32,
    payload: &[u8],
) {
    out.extend_from_slice(b"~BK\0");
    out.extend_from_slice(&raw_type.to_le_bytes());
    if major == 3 {
        out.extend_from_slice(&initial_chunk_len.to_le_bytes());
    }
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
}

/// General image attributes chunk (3.0 §5.3, 4.0+ §6.3).
fn general_info(
    major: u16,
    width: i32,
    height: i32,
    bit_depth: u16,
    compression: u16,
    graphic_contents: u32,
) -> Vec<u8> {
    let chunk_size: u32 = if major == 3 { 42 } else { 46 };
    let mut out = Vec::with_capacity(chunk_size as usize);
    out.extend_from_slice(&chunk_size.to_le_bytes());
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.extend_from_slice(&72.5f64.to_le_bytes());
    out.push(1); // PSP_METRIC_INCH
    out.extend_from_slice(&compression.to_le_bytes());
    out.extend_from_slice(&bit_depth.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // plane count
    out.extend_from_slice(&(1u32 << bit_depth).to_le_bytes());
    out.push(0); // greyscale flag
    out.extend_from_slice(&7u32.to_le_bytes()); // total image size
    out.extend_from_slice(&0i32.to_le_bytes()); // active layer
    out.extend_from_slice(&2u16.to_le_bytes()); // layer count
    if major >= 4 {
        out.extend_from_slice(&graphic_contents.to_le_bytes());
    }
    out
}

/// Five source/destination blend-range pairs, 40 opaque bytes.
fn push_blend_ranges(out: &mut Vec<u8>) {
    for pair in 0..5u8 {
        out.extend_from_slice(&[pair, pair, pair, pair]);
        out.extend_from_slice(&[pair.wrapping_add(1), 0, 0, 0]);
    }
}

/// Format 4.0+ layer information chunk (7.0 §6.10 "Layer Information Chunk").
fn layer_info(major: u16, name: &[u8], layer_type: u8, flags: u8) -> Vec<u8> {
    assert!(major >= 4);
    let chunk_size = 126 + name.len();
    let mut out = Vec::with_capacity(chunk_size);
    out.extend_from_slice(&(chunk_size as u32).to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(name);
    out.push(layer_type);
    push_rect(&mut out, 0, 0, 64, 48);
    push_rect(&mut out, 1, 2, 63, 47);
    out.push(200); // opacity
    out.push(0); // blend mode
    out.push(flags);
    out.push(0); // transparency protected
    out.push(3); // link group
    push_rect(&mut out, 2, 3, 62, 45);
    push_rect(&mut out, 4, 5, 60, 44);
    out.push(1); // mask linked
    out.push(0); // mask disabled
    out.push(1); // invert mask
    out.extend_from_slice(&1u16.to_le_bytes()); // blend range count
    push_blend_ranges(&mut out);
    out.push(1); // use highlight colour
    out.extend_from_slice(&0x00FF_8040u32.to_le_bytes());
    assert_eq!(out.len(), chunk_size);
    out
}

/// Format 3.0 layer information chunk (3.0 §5.9): fixed 256-byte name.
fn layer_info_v3(name: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(375);
    let mut name_field = [0u8; 256];
    let copied = name.len().min(name_field.len());
    name_field[..copied].copy_from_slice(&name[..copied]);
    out.extend_from_slice(&name_field);
    out.push(1); // keGLTRaster
    push_rect(&mut out, 0, 0, 64, 48);
    push_rect(&mut out, 1, 2, 63, 47);
    out.push(255); // opacity
    out.push(0); // blend mode
    out.push(1); // visibility flag
    out.push(0); // transparency protected
    out.push(0); // link group
    push_rect(&mut out, 0, 0, 0, 0);
    push_rect(&mut out, 0, 0, 0, 0);
    out.push(0); // mask linked
    out.push(0); // mask disabled
    out.push(0); // invert mask
    out.extend_from_slice(&3u16.to_le_bytes()); // blend range count
    push_blend_ranges(&mut out);
    out.extend_from_slice(&1u16.to_le_bytes()); // bitmap count
    out.extend_from_slice(&3u16.to_le_bytes()); // channel count
    assert_eq!(out.len(), 375);
    out
}

/// Composite image information chunk (4.0 §5.4.7.2, 7.0 §5.4.7.2).
fn composite_info(bitmap_count: u16, channel_count: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(8);
    out.extend_from_slice(&8u32.to_le_bytes());
    out.extend_from_slice(&bitmap_count.to_le_bytes());
    out.extend_from_slice(&channel_count.to_le_bytes());
    out
}

/// JPEG image information chunk (4.0 §5.4.7.1, 7.0 §5.4.7.1).
fn jpeg_info(compressed: u32, uncompressed: u32, image_type: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(14);
    out.extend_from_slice(&14u32.to_le_bytes());
    out.extend_from_slice(&compressed.to_le_bytes());
    out.extend_from_slice(&uncompressed.to_le_bytes());
    out.extend_from_slice(&image_type.to_le_bytes());
    out
}

/// A channel information chunk prefix plus some content (not decoded here).
fn channel_payload() -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&16u32.to_le_bytes()); // chunk size
    out.extend_from_slice(&4u32.to_le_bytes()); // compressed length
    out.extend_from_slice(&4u32.to_le_bytes()); // uncompressed length
    out.extend_from_slice(&0u16.to_le_bytes()); // bitmap type
    out.extend_from_slice(&0u16.to_le_bytes()); // channel type
    out.extend_from_slice(&[1, 2, 3, 4]); // channel content
    out
}

/// A complete, valid sample document with a little of everything.
fn sample_file(major: u16) -> Vec<u8> {
    let mut out = header(major, 0);
    push_block(&mut out, major, 0, &general_info(major, 64, 48, 24, 1, 0x0400_0000));
    push_block(&mut out, major, 1, b"creator\0field");
    push_block(&mut out, major, 2, &[0x10, 0x20, 0x30, 0x00]);
    if major == 3 {
        push_block(&mut out, major, 9, &[0u8; 12]); // thumbnail block (not decoded)
    } else {
        push_block(&mut out, major, 9, &composite_info(2, 3));
        push_block(&mut out, major, 17, &[0u8; 6]); // composite attributes
        push_block(&mut out, major, 18, &jpeg_info(10, 400, 8));
    }

    // Layer bank: two layers, each with an info chunk and one channel.
    let mut bank = Vec::new();
    for index in 0..2u8 {
        let name = if index == 0 { b"Background".as_slice() } else { b"layer 2".as_slice() };
        if major == 3 {
            let info = layer_info_v3(name);
            let initial = info.len() as u32;
            push_block_with_initial(&mut bank, major, 4, initial, &info);
        } else {
            let info = layer_info(major, name, 1, if index == 0 { 0b11 } else { 0b01 });
            push_block(&mut bank, major, 4, &info);
        }
        push_block(&mut bank, major, 5, &channel_payload());
    }
    push_block(&mut out, major, 3, &bank);

    push_block(&mut out, major, 6, &[0xFF; 5]); // selection
    push_block(&mut out, major, 7, &[0x00; 2]); // alpha bank
    push_block(&mut out, major, 10, &[0x7E, 0x46]); // extended data
    out
}

fn first_block<'f, 'a>(
    file: &'f psp_format::File<'a>,
    kind: BlockKind,
) -> &'f psp_format::Block<'a> {
    file.find(kind).expect("block present")
}

// ------------------------------------------------------------------- tests

#[test]
fn every_supported_version_parses_a_minimal_document() {
    for major in 3..=7u16 {
        let mut bytes = header(major, 0);
        push_block(&mut bytes, major, 0, &general_info(major, 640, 480, 8, 0, 0));
        let file = parse(&bytes).expect("valid file");

        assert_eq!(file.version(), Version::new(major, 0));
        assert_eq!(file.blocks().len(), 1);

        let info = file.image_attributes().expect("accessor").expect("block present");
        assert_eq!(info.dimensions(), Some((640, 480)));
        assert_eq!(info.bit_depth, 8);
        assert_eq!(info.layer_count, 2);
        assert_eq!(info.resolution, 72.5);
        assert_eq!(info.pixels_per_inch(), Some(72.5));
        assert_eq!(info.compression_kind(), Compression::Uncompressed);
        assert_eq!(info.resolution_metric_kind(), ResolutionMetric::Inches);
        assert!(!info.greyscale);
        assert!(info.trailing.is_empty());
        // Format 3.0 has no graphic-contents word.
        assert_eq!(info.graphic_contents.is_some(), major >= 4);
    }
}

#[test]
fn image_attributes_expose_every_fixed_field() {
    let major = 5;
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 0, &general_info(major, 300, 200, 24, 2, 0x8400_0004));
    let file = parse(&bytes).expect("valid file");
    let info = GeneralImageAttributes::parse(first_block(&file, BlockKind::ImageAttributes), file.version())
        .expect("image attributes");

    assert_eq!(info.chunk_size, 46);
    assert_eq!(info.width, 300);
    assert_eq!(info.height, 200);
    assert_eq!(info.resolution, 72.5);
    assert_eq!(info.resolution_metric, 1);
    assert_eq!(info.compression, 2);
    assert_eq!(info.compression_kind(), Compression::Lz77);
    assert_eq!(info.bit_depth, 24);
    assert_eq!(info.plane_count, 1);
    assert_eq!(info.color_count, 1 << 24);
    assert!(!info.greyscale);
    assert_eq!(info.total_image_size, 7);
    assert_eq!(info.active_layer, 0);
    assert_eq!(info.layer_count, 2);
    assert_eq!(info.graphic_contents, Some(0x8400_0004));
    assert_eq!(info.graphic_flag(GraphicContents::Composite), Some(true));
    assert_eq!(info.graphic_flag(GraphicContents::AdjustmentLayers), Some(true));
    assert_eq!(info.graphic_flag(GraphicContents::AlphaChannels), Some(true));
    assert_eq!(info.graphic_flag(GraphicContents::Selection), Some(false));
}

#[test]
fn image_attributes_reject_absurd_and_short_chunks() {
    let major = 5;

    // Chunk size larger than the block payload.
    let mut payload = general_info(major, 1, 1, 8, 0, 0);
    payload[..4].copy_from_slice(&u32::MAX.to_le_bytes());
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 0, &payload);
    let file = parse(&bytes).expect("walk ok");
    let error = GeneralImageAttributes::parse(first_block(&file, BlockKind::ImageAttributes), file.version())
        .expect_err("must reject");
    assert!(matches!(error, Error::ChunkTooLarge { declared: u32::MAX, .. }), "{error}");

    // Chunk size below the fixed layout.
    let mut payload = general_info(major, 1, 1, 8, 0, 0);
    payload[..4].copy_from_slice(&10u32.to_le_bytes());
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 0, &payload);
    let file = parse(&bytes).expect("walk ok");
    let error = GeneralImageAttributes::parse(first_block(&file, BlockKind::ImageAttributes), file.version())
        .expect_err("must reject");
    assert!(matches!(error, Error::ChunkTooSmall { declared: 10, .. }), "{error}");

    // Truncated fixed prefix: 20 bytes where 46 are needed.
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 0, &[0u8; 20]);
    let file = parse(&bytes).expect("walk ok");
    let error = GeneralImageAttributes::parse(first_block(&file, BlockKind::ImageAttributes), file.version())
        .expect_err("must reject");
    assert!(matches!(error, Error::ChunkTooSmall { declared: 0, .. }), "{error}");
}

#[test]
fn typed_accessors_reject_the_wrong_block() {
    let major = 5;
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 1, b"creator");
    let file = parse(&bytes).expect("valid file");
    let creator = first_block(&file, BlockKind::Creator);

    for error in [
        GeneralImageAttributes::parse(creator, file.version()).unwrap_err(),
        CompositeImageInfo::parse(creator, file.version()).unwrap_err(),
        JpegImageInfo::parse(creator, file.version()).unwrap_err(),
        LayerInfo::parse(creator, file.version()).unwrap_err(),
        LayerInfoV3::parse(creator, Version::new(3, 0)).unwrap_err(),
    ] {
        assert!(matches!(error, Error::WrongBlockKind { .. }), "{error}");
    }
}

#[test]
fn block_walker_visits_every_block_in_order() {
    let major = 5;
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 0, &general_info(major, 8, 8, 8, 0, 0));
    push_block(&mut bytes, major, 1, &[1, 2, 3]); // odd payload, no padding
    push_block(&mut bytes, major, 0x1234, &[9; 7]); // unknown type
    push_block(&mut bytes, major, 10, &[]); // empty payload
    push_block(&mut bytes, major, 2, &[4, 5]);

    let file = parse(&bytes).expect("valid file");
    let blocks = file.blocks();
    assert_eq!(blocks.len(), 5);

    let kinds: Vec<BlockKind> = blocks.iter().map(|block| block.kind).collect();
    assert_eq!(
        kinds,
        vec![
            BlockKind::ImageAttributes,
            BlockKind::Creator,
            BlockKind::Unknown(0x1234),
            BlockKind::ExtendedData,
            BlockKind::ColorPalette,
        ]
    );

    assert_eq!(blocks[0].offset, FILE_HEADER_LEN);
    assert_eq!(blocks[0].payload_offset(), FILE_HEADER_LEN + 10);
    assert_eq!(blocks[1].offset, FILE_HEADER_LEN + 10 + 46);
    assert_eq!(blocks[1].payload, &[1, 2, 3][..]);
    assert_eq!(blocks[2].raw_type, 0x1234);
    assert_eq!(blocks[2].payload.len(), 7);
    assert!(blocks[3].is_empty());
    assert_eq!(blocks[3].len(), 10);
    assert_eq!(blocks[4].payload, &[4, 5][..]);

    // The walk consumes exactly the file: every block ends where the next starts.
    let mut expected = FILE_HEADER_LEN;
    for block in blocks {
        assert_eq!(block.offset, expected);
        expected = block.end();
    }
    assert_eq!(expected, bytes.len());
}

#[test]
fn odd_payload_lengths_are_not_padded() {
    // The specifications define no alignment between blocks, so a block with an
    // odd payload is followed immediately by the next block header.
    let major = 6;
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 1, &[0xAA]); // one byte
    push_block(&mut bytes, major, 2, &[0xBB, 0xCC, 0xDD]); // three bytes
    push_block(&mut bytes, major, 10, &[0xEE]);

    let file = parse(&bytes).expect("valid file");
    assert_eq!(file.blocks().len(), 3);
    assert_eq!(file.blocks()[0].payload.len(), 1);
    assert_eq!(file.blocks()[1].payload.len(), 3);
    assert_eq!(file.blocks()[1].offset, FILE_HEADER_LEN + 11);
    assert_eq!(file.blocks()[2].offset, FILE_HEADER_LEN + 11 + 13);
}

#[test]
fn format3_block_headers_are_fourteen_bytes() {
    let major = 3;
    let mut bytes = header(major, 0);
    push_block_with_initial(&mut bytes, major, 1, 3, &[1, 2, 3]);
    push_block_with_initial(&mut bytes, major, 2, 0, &[]);

    let file = parse(&bytes).expect("valid file");
    assert_eq!(file.blocks().len(), 2);
    assert_eq!(file.blocks()[0].header_len, 14);
    assert_eq!(file.blocks()[0].initial_chunk_len, Some(3));
    assert_eq!(file.blocks()[0].payload, &[1, 2, 3][..]);
    assert_eq!(file.blocks()[1].offset, FILE_HEADER_LEN + 17);
    assert_eq!(file.blocks()[1].header_len, 14);
}

#[test]
fn truncated_block_header_is_rejected() {
    let mut bytes = header(5, 0);
    bytes.extend_from_slice(b"~BK\0\x00\x01");
    let error = parse(&bytes).expect_err("must reject");
    assert!(matches!(error, Error::TruncatedBlockHeader { needed: 10, found: 6, .. }), "{error}");
}

#[test]
fn block_overrunning_the_file_is_rejected() {
    let mut bytes = header(5, 0);
    bytes.extend_from_slice(b"~BK\0");
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&5u32.to_le_bytes());
    bytes.extend_from_slice(&[0; 4]);
    let error = parse(&bytes).expect_err("must reject");
    assert!(matches!(error, Error::BlockOverrunsFile { declared: 5, available: 4, .. }), "{error}");
}

#[test]
fn absurd_block_lengths_are_rejected() {
    for declared in [u32::MAX, u32::MAX - 1, 0x7FFF_FFFF] {
        let mut bytes = header(5, 0);
        bytes.extend_from_slice(b"~BK\0");
        bytes.extend_from_slice(&10u16.to_le_bytes());
        bytes.extend_from_slice(&declared.to_le_bytes());
        let error = parse(&bytes).expect_err("must reject");
        assert!(
            matches!(error, Error::BlockOverrunsFile { declared: d, .. } if d == declared),
            "{error}"
        );
    }
}

#[test]
fn bad_block_signature_is_rejected() {
    let mut bytes = header(5, 0);
    bytes.extend_from_slice(b"~BL\0");
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    let error = parse(&bytes).expect_err("must reject");
    assert!(matches!(error, Error::BadBlockSignature { offset: FILE_HEADER_LEN }), "{error}");
}

#[test]
fn too_many_blocks_are_rejected_before_unbounded_growth() {
    let mut bytes = header(5, 0);
    for _ in 0..=MAX_BLOCKS {
        push_block(&mut bytes, 5, 10, &[]);
    }
    let error = parse(&bytes).expect_err("must reject");
    assert!(matches!(error, Error::TooManyBlocks { limit } if limit == MAX_BLOCKS), "{error}");
}

#[test]
fn bad_signature_and_short_input_are_rejected() {
    assert!(matches!(parse(&[]), Err(Error::TruncatedHeader { .. })));
    assert!(matches!(parse(b"Paint Shop Pro Image File\n\x1a"), Err(Error::TruncatedHeader { .. })));

    let mut bytes = header(5, 0);
    bytes[0] = b'p';
    assert_eq!(parse(&bytes), Err(Error::BadSignature));

    let mut bytes = header(5, 0);
    bytes[26] = 1; // signature padding is part of the signature
    assert_eq!(parse(&bytes), Err(Error::BadSignature));
}

#[test]
fn composite_image_info_reads_its_prefix() {
    let major = 7;
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 9, &composite_info(2, 3));
    let file = parse(&bytes).expect("valid file");
    let info = CompositeImageInfo::parse(first_block(&file, BlockKind::CompositeImage), file.version())
        .expect("composite info");
    assert_eq!(info.chunk_size, 8);
    assert_eq!(info.bitmap_count, 2);
    assert_eq!(info.channel_count, 3);
    assert!(info.trailing.is_empty());
}

#[test]
fn block_nine_is_a_thumbnail_in_format3_and_a_composite_image_later() {
    let mut legacy = header(3, 0);
    push_block(&mut legacy, 3, 9, &[0u8; 12]);
    let file = parse(&legacy).expect("valid file");
    assert_eq!(file.blocks()[0].kind, BlockKind::Thumbnail);

    // The composite image layout does not exist in format 3.0.
    let error = CompositeImageInfo::parse(file.blocks().first().expect("block"), file.version())
        .expect_err("must reject");
    assert!(matches!(error, Error::VersionTooOld { required: 4, .. }), "{error}");
}

#[test]
fn jpeg_image_info_reads_its_prefix() {
    let major = 5;
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 18, &jpeg_info(1200, 480_000, 5));
    let file = parse(&bytes).expect("valid file");
    let info = JpegImageInfo::parse(first_block(&file, BlockKind::JpegImage), file.version())
        .expect("jpeg info");
    assert_eq!(info.chunk_size, 14);
    assert_eq!(info.compressed_size, 1200);
    assert_eq!(info.uncompressed_size, 480_000);
    assert_eq!(info.image_type, 5);
    assert!(info.trailing.is_empty());
}

#[test]
fn layer_info_rejects_the_layer_bank_block() {
    let major = 5;
    let mut bank = Vec::new();
    push_block(&mut bank, major, 4, &layer_info(major, b"Layer 1", 1, 0b11));
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 3, &bank);

    let file = parse(&bytes).expect("valid file");
    let error = LayerInfo::parse(first_block(&file, BlockKind::LayerBank), file.version())
        .expect_err("the layer bank is not a layer block");
    assert!(matches!(error, Error::WrongBlockKind { .. }), "{error}");
}

#[test]
fn layer_info_fields_are_decoded() {
    let major = 5;
    let mut bank = Vec::new();
    push_block(&mut bank, major, 4, &layer_info(major, b"Layer 1", 1, 0b11));
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 3, &bank);

    let file = parse(&bytes).expect("valid file");
    let bank = first_block(&file, BlockKind::LayerBank);
    let nested = psp_format::Block::parse_at(bank.payload, 0, file.version()).expect("layer block");
    assert_eq!(nested.kind, BlockKind::Layer);

    let info = LayerInfo::parse(&nested, file.version()).expect("layer info");
    assert_eq!(info.name, b"Layer 1");
    assert_eq!(info.name_lossy(), "Layer 1");
    assert_eq!(info.layer_type_kind(), psp_format::LayerType::Raster);
    assert_eq!(info.image_rect.width(), 64);
    assert_eq!(info.image_rect.height(), 48);
    assert_eq!(info.saved_image_rect, psp_format::Rect { left: 1, top: 2, right: 63, bottom: 47 });
    assert_eq!(info.opacity, 200);
    assert_eq!(info.blend_mode, 0);
    assert_eq!(info.flags, 0b11);
    assert!(info.is_visible());
    assert!(info.has_mask());
    assert!(!info.transparency_protected);
    assert_eq!(info.link_group, 3);
    assert!(info.mask_linked);
    assert!(!info.mask_disabled);
    assert!(info.invert_mask);
    assert_eq!(info.blend_range_count, 1);
    assert_eq!(info.blend_ranges[0].source, [0, 0, 0, 0]);
    assert_eq!(info.blend_ranges[0].destination, [1, 0, 0, 0]);
    assert_eq!(info.blend_ranges[4].source, [4, 4, 4, 4]);
    assert!(info.use_highlight_color);
    assert_eq!(info.highlight_color, 0x00FF_8040);
    assert!(info.trailing.is_empty());
    assert_eq!(info.chunk_size as usize, 126 + b"Layer 1".len());
}

#[test]
fn layer_info_rejects_short_chunks_and_overruns() {
    let major = 5;

    // Name longer than the payload.
    let mut payload = layer_info(major, b"x", 1, 0);
    payload[4..6].copy_from_slice(&500u16.to_le_bytes());
    let mut bank = Vec::new();
    push_block(&mut bank, major, 4, &payload);
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 3, &bank);
    let file = parse(&bytes).expect("walk ok");
    let bank = first_block(&file, BlockKind::LayerBank);
    let nested = psp_format::Block::parse_at(bank.payload, 0, file.version()).expect("layer block");
    let error = LayerInfo::parse(&nested, file.version()).expect_err("must reject");
    assert!(matches!(error, Error::Truncated { .. }), "{error}");

    // Fields past the declared chunk size.
    let mut payload = layer_info(major, b"abcdefghij", 1, 0);
    payload[..4].copy_from_slice(&126u32.to_le_bytes());
    let mut bank = Vec::new();
    push_block(&mut bank, major, 4, &payload);
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 3, &bank);
    let file = parse(&bytes).expect("walk ok");
    let bank = first_block(&file, BlockKind::LayerBank);
    let nested = psp_format::Block::parse_at(bank.payload, 0, file.version()).expect("layer block");
    let error = LayerInfo::parse(&nested, file.version()).expect_err("must reject");
    assert!(matches!(error, Error::ChunkOverrun { declared: 126, .. }), "{error}");

    // Chunk size too small for the fixed layout.
    let mut payload = layer_info(major, b"", 1, 0);
    payload[..4].copy_from_slice(&100u32.to_le_bytes());
    let mut bank = Vec::new();
    push_block(&mut bank, major, 4, &payload);
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 3, &bank);
    let file = parse(&bytes).expect("walk ok");
    let bank = first_block(&file, BlockKind::LayerBank);
    let nested = psp_format::Block::parse_at(bank.payload, 0, file.version()).expect("layer block");
    let error = LayerInfo::parse(&nested, file.version()).expect_err("must reject");
    assert!(matches!(error, Error::ChunkTooSmall { declared: 100, .. }), "{error}");
}

#[test]
fn layer_info_layouts_are_version_gated() {
    let major = 3;
    let mut bank = Vec::new();
    let info = layer_info_v3(b"Background");
    push_block_with_initial(&mut bank, major, 4, info.len() as u32, &info);
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 3, &bank);

    let file = parse(&bytes).expect("valid file");
    let bank = first_block(&file, BlockKind::LayerBank);
    let nested = psp_format::Block::parse_at(bank.payload, 0, file.version()).expect("layer block");

    // The modern accessor refuses a format 3.0 file.
    let error = LayerInfo::parse(&nested, file.version()).expect_err("must reject");
    assert!(matches!(error, Error::VersionTooOld { required: 4, .. }), "{error}");

    // And the legacy accessor refuses a modern file.
    let error = LayerInfoV3::parse(&nested, Version::new(5, 0)).expect_err("must reject");
    assert!(matches!(error, Error::VersionTooNew { maximum: 3, .. }), "{error}");
}

#[test]
fn layer_info_v3_fields_are_decoded() {
    let major = 3;
    let info = layer_info_v3(b"Background");
    let mut bank = Vec::new();
    push_block_with_initial(&mut bank, major, 4, info.len() as u32, &info);
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 3, &bank);

    let file = parse(&bytes).expect("valid file");
    let bank = first_block(&file, BlockKind::LayerBank);
    let nested = psp_format::Block::parse_at(bank.payload, 0, file.version()).expect("layer block");
    assert_eq!(nested.initial_chunk_len, Some(375));

    let info = LayerInfoV3::parse(&nested, file.version()).expect("legacy layer info");
    assert_eq!(info.name, b"Background");
    assert_eq!(info.name_lossy(), "Background");
    assert_eq!(info.layer_type_kind(), psp_format::LayerType::Raster);
    assert!(info.visible);
    assert_eq!(info.opacity, 255);
    assert_eq!(info.image_rect.width(), 64);
    assert_eq!(info.blend_range_count, 3);
    assert_eq!(info.bitmap_count, 1);
    assert_eq!(info.channel_count, 3);
    assert!(info.trailing.is_empty());
}

#[test]
fn legacy_layer_chunk_shorter_than_its_fixed_layout_is_rejected() {
    let major = 3;
    let mut bank = Vec::new();
    push_block_with_initial(&mut bank, major, 4, 100, &[0u8; 375]);
    let mut bytes = header(major, 0);
    push_block(&mut bytes, major, 3, &bank);

    let file = parse(&bytes).expect("valid file");
    let bank = first_block(&file, BlockKind::LayerBank);
    let nested = psp_format::Block::parse_at(bank.payload, 0, file.version()).expect("layer block");
    let error = LayerInfoV3::parse(&nested, file.version()).expect_err("must reject");
    assert!(matches!(error, Error::ChunkTooSmall { declared: 100, minimum: 375, .. }), "{error}");
}

#[test]
fn find_and_blocks_of_filter_by_kind() {
    let bytes = sample_file(5);
    let file = parse(&bytes).expect("valid file");
    assert!(file.find(BlockKind::ImageAttributes).is_some());
    assert!(file.find(BlockKind::Selection).is_some());
    assert!(file.find(BlockKind::MaskExtension).is_none());
    assert_eq!(file.blocks_of(BlockKind::ImageAttributes).count(), 1);
    assert_eq!(file.blocks_of(BlockKind::Unknown(0x1234)).count(), 0);
}

#[test]
fn image_attributes_absent_from_layer_only_file() {
    let mut bytes = header(5, 0);
    push_block(&mut bytes, 5, 3, &[]);
    let file = parse(&bytes).expect("valid file");
    assert_eq!(file.image_attributes().expect("accessor"), None);
}

#[test]
fn generated_sample_documents_parse_and_walk_fully() {
    for major in 3..=7u16 {
        let bytes = sample_file(major);
        let file = parse(&bytes).expect("sample file must parse");
        assert!(!file.blocks().is_empty());
        let last = file.blocks().last().expect("at least one block");
        assert_eq!(last.end(), bytes.len(), "walk must consume the whole file");
        assert_eq!(file.image_attributes().expect("accessor").expect("present").layer_count, 2);
    }
}

#[test]
fn layer_bank_sub_blocks_walk_to_the_end() {
    // Sub-blocks use the same header, so a payload can be walked with
    // `Block::parse_at` once the caller knows where the sub-blocks start.
    for major in 3..=7u16 {
        let bytes = sample_file(major);
        let file = parse(&bytes).expect("sample file must parse");
        let bank = first_block(&file, BlockKind::LayerBank);
        let expected_header = if major == 3 { 14 } else { 10 };

        let mut offset = 0;
        let mut seen = Vec::new();
        while offset < bank.payload.len() {
            let sub = psp_format::Block::parse_at(bank.payload, offset, file.version())
                .expect("every sub-block parses");
            assert_eq!(sub.header_len, expected_header);
            offset = sub.end();
            seen.push(sub.kind);
        }
        assert_eq!(offset, bank.payload.len(), "version {major}: sub-block walk drifted");
        assert_eq!(seen.iter().filter(|kind| **kind == BlockKind::Layer).count(), 2);
        assert_eq!(seen.iter().filter(|kind| **kind == BlockKind::Channel).count(), 2);
    }
}

// -------------------------------------------------- never panic on garbage

fn xorshift(state: &mut u64) -> u64 {
    let mut value = *state;
    value ^= value << 13;
    value ^= value >> 7;
    value ^= value << 17;
    *state = value;
    value
}

#[test]
fn truncation_never_panics() {
    for major in 3..=7u16 {
        let bytes = sample_file(major);
        for len in 0..=bytes.len() {
            // The only contract for hostile input: a Result, never a panic.
            let _ = parse(&bytes[..len]);
        }
    }
}

#[test]
fn single_byte_mutations_never_panic() {
    let bytes = sample_file(5);
    for index in 0..bytes.len() {
        for value in [0x00u8, 0x01, 0x7F, 0x80, 0xFF] {
            let mut mutated = bytes.clone();
            mutated[index] = value;
            let _ = parse(&mutated);
        }
    }
}

#[test]
fn random_mutations_never_panic() {
    let base = sample_file(5);
    let mut state = 0x5EED_1234_ABCD_0001u64;
    for _ in 0..2_000 {
        let mut mutated = base.clone();
        let count = (xorshift(&mut state) % 4 + 1) as usize;
        for _ in 0..count {
            let index = (xorshift(&mut state) as usize) % mutated.len();
            mutated[index] = xorshift(&mut state) as u8;
        }
        let _ = parse(&mutated);
    }
}

#[test]
fn random_buffers_never_panic() {
    let mut state = 0x1234_5678_9ABC_DEF0u64;
    for length in 0..512usize {
        let mut buffer = vec![0u8; length];
        for byte in &mut buffer {
            *byte = xorshift(&mut state) as u8;
        }
        // Returning at all is the property under test: arbitrary bytes are
        // either rejected or parsed, never a panic.
        let _ = parse(&buffer);
    }
}
